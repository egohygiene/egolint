#!/usr/bin/env python3
"""Owned, bounded Linux EPUBCheck supervisor. Never installs or downloads tools."""

# Boundary validation intentionally keeps stable sanitized error reasons at the
# check site; numeric limits mirror the versioned owner pin.
# ruff: noqa: TRY003, TRY301, PLR2004
import argparse
from contextlib import suppress
import hashlib
import json
import math
import os
import pathlib
import platform
import re
import selectors
import signal
import stat
import subprocess
import sys
import tempfile
import time

LIMIT = 2 * 1024 * 1024
POLICY = ".config/toolchain/epubcheck.v1.json"
JAVA_ARGS = [
    "-Xmx256m",
    "-Xss1m",
    "-XX:ActiveProcessorCount=2",
    "-XX:+UseSerialGC",
    "-XX:MaxMetaspaceSize=128m",
    "-XX:CompressedClassSpaceSize=128m",
    "-XX:ReservedCodeCacheSize=64m",
    "-Duser.home=/tmp",
    "-Dxml.catalog.cacheEnabled=false",
]


class AdapterError(Exception):
    def __init__(self, state, reason):
        self.state, self.reason = state, reason


def digest(data):
    return hashlib.sha256(data).hexdigest()


def pairs(items):
    result = {}
    for key, value in items:
        if key in result:
            raise ValueError("duplicate JSON key")
        result[key] = value
    return result


def parse_json(data):
    def finite(value):
        number = float(value)
        if not math.isfinite(number):
            raise ValueError("nonfinite JSON")
        return number

    return json.loads(
        data,
        object_pairs_hook=pairs,
        parse_float=finite,
        parse_constant=lambda _: (_ for _ in ()).throw(ValueError("nonfinite JSON")),
    )


def relative(value):
    return (
        isinstance(value, str)
        and 0 < len(value) <= 1024
        and not any(ord(c) < 32 or ord(c) == 127 for c in value)
        and not any(c in value for c in "\\:\x00")
        and all(p not in ("", ".", "..") for p in value.split("/"))
        and value.split("/")[0] not in (".git", ".reports")
    )


def read_regular(path, maximum):
    # O_NOFOLLOW and nonblocking open prevent a replaced symlink/FIFO from escaping
    # the intended file boundary or holding the supervisor indefinitely.
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as source:
        info = os.fstat(source.fileno())
        if not stat.S_ISREG(info.st_mode) or info.st_size > maximum:
            raise ValueError("not a bounded regular file")
        data = source.read(maximum + 1)
        if len(data) > maximum:
            raise ValueError("file budget exceeded")
        return data


def confined_path(root, name):
    if not relative(name):
        raise ValueError("unsafe relative path")
    path = root
    for part in name.split("/"):
        path = path / part
        if path.is_symlink():
            raise ValueError("symlink in path")
    if not path.resolve().is_relative_to(root.resolve()):
        raise ValueError("path escaped root")
    return path


def read_confined(root, name, maximum):
    if not relative(name):
        raise ValueError("unsafe relative path")
    descriptors = []
    try:
        current = os.open(root, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
        descriptors.append(current)
        parts = name.split("/")
        for part in parts[:-1]:
            current = os.open(part, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=current)
            descriptors.append(current)
        fd = os.open(parts[-1], os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=current)
        with os.fdopen(fd, "rb") as source:
            info = os.fstat(source.fileno())
            if not stat.S_ISREG(info.st_mode) or info.st_size > maximum:
                raise ValueError("not a bounded regular file")
            data = source.read(maximum + 1)
            if len(data) > maximum:
                raise ValueError("file budget exceeded")
            return data
    finally:
        for descriptor in reversed(descriptors):
            os.close(descriptor)


def copy_provider(root, target, pin):
    if not root.is_dir() or root.is_symlink():
        raise AdapterError("missing_from_image", "provider_missing")
    expected = pin["files"]
    actual = set()
    parents = {
        str(parent)
        for name in expected
        for parent in pathlib.PurePosixPath(name).parents
        if str(parent) != "."
    }
    for directory, dirs, files in os.walk(root, followlinks=False):
        if len(dirs) + len(files) > len(expected) + len(parents):
            raise AdapterError("configuration_error", "provider_inventory_mismatch")
        if any(
            str((pathlib.Path(directory) / name).relative_to(root)) not in parents for name in dirs
        ):
            raise AdapterError("configuration_error", "provider_inventory_mismatch")
        for name in dirs + files:
            entry = pathlib.Path(directory) / name
            if entry.is_symlink():
                raise AdapterError("configuration_error", "provider_symlink")
        actual.update(str((pathlib.Path(directory) / name).relative_to(root)) for name in files)
    if actual != set(expected):
        raise AdapterError("configuration_error", "provider_inventory_mismatch")
    for name, record in expected.items():
        try:
            data = read_confined(root, name, record["bytes"])
            if len(data) != record["bytes"] or digest(data) != record["sha256"]:
                raise ValueError("hash mismatch")
        except (OSError, ValueError) as error:
            raise AdapterError("configuration_error", "provider_hash_mismatch") from error
        destination = target / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(data)
        destination.chmod(0o444)


def capture(argv, deadline):
    if time.monotonic() >= deadline:
        raise AdapterError("timed_out", "deadline_exceeded")
    process = subprocess.Popen(  # noqa: S603 -- Owned direct argv; no shell or consumer commands.
        argv,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        start_new_session=True,
        env={"PATH": "/usr/bin:/bin", "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8"},
    )
    output = [bytearray(), bytearray()]
    selector = selectors.DefaultSelector()
    for index, pipe in enumerate((process.stdout, process.stderr)):
        os.set_blocking(pipe.fileno(), False)
        selector.register(pipe, selectors.EVENT_READ, index)
    try:
        while selector.get_map() or process.poll() is None:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                raise AdapterError("timed_out", "deadline_exceeded")
            for event, _ in selector.select(min(remaining, 0.05)):
                chunk = os.read(event.fileobj.fileno(), 8192)
                if not chunk:
                    selector.unregister(event.fileobj)
                else:
                    output[event.data].extend(chunk)
                    if sum(map(len, output)) > LIMIT:
                        raise AdapterError("execution_error", "provider_output_limit")
        return process.returncode, bytes(output[0]), bytes(output[1])
    finally:
        # Kill the entire supervisor child session on failure and after pipe drain;
        # bubblewrap's PID namespace/die-with-parent also tears down Java descendants.
        with suppress(ProcessLookupError):
            os.killpg(process.pid, signal.SIGKILL)
        process.wait()
        selector.close()
        process.stdout.close()
        process.stderr.close()


def sandbox(bwrap, prlimit, provider, artifact, work, timeout_ms):  # noqa: PLR0913, PLR0917 -- One fixed sandbox argv builder.
    command = [
        prlimit,
        "--fsize=2097152:2097152",
        "--as=2147483648:2147483648",
        "--nofile=256:256",
        "--stack=16777216:16777216",
        f"--cpu={max(1, math.ceil(timeout_ms / 1000))}",
        "--",
        bwrap,
        "--unshare-all",
        "--die-with-parent",
        "--new-session",
        "--clearenv",
    ]
    for path in ("/usr", "/lib", "/lib64", "/etc/alternatives", "/etc/java-21-openjdk"):
        if pathlib.Path(path).exists():
            command += ["--ro-bind", path, path]
    command += [
        "--dev",
        "/dev",
        "--proc",
        "/proc",
        "--size",
        "67108864",
        "--tmpfs",
        "/tmp",  # noqa: S108 -- Private size-limited namespace mount.
        "--ro-bind",
        str(provider),
        "/provider",
        "--ro-bind",
        str(artifact),
        "/input/book.epub",
        "--bind",
        str(work),
        "/work",
        "--chdir",
        "/work",
        "--setenv",
        "LANG",
        "C.UTF-8",
        "--setenv",
        "LC_ALL",
        "C.UTF-8",
        "--",
    ]
    return command


def normalize(raw, artifact, sha256, maximum=4096):  # noqa: PLR0912 -- Defensive bounded upstream-schema boundary.
    if (
        not isinstance(raw, dict)
        or not isinstance(raw.get("checker"), dict)
        or raw["checker"].get("checkerVersion") != "5.4.0"
    ):
        raise ValueError("unexpected provider report")
    checker = raw["checker"]
    counts = [checker.get(k) for k in ("nFatal", "nError", "nWarning")]
    if any(type(c) is not int or c < 0 or c > 10000 for c in counts):
        raise ValueError("invalid counts")
    messages = raw.get("messages")
    if not isinstance(messages, list) or len(messages) > 10000:
        raise ValueError("invalid messages")
    diagnostics = []
    findings = []
    seen = set()
    for message in messages:
        if not isinstance(message, dict):
            raise TypeError("invalid message record")
        code, severity = message.get("ID"), message.get("severity")
        if not isinstance(code, str) or not re.fullmatch(r"[A-Z]{2,8}-[0-9]{3}[a-z]?", code):
            raise ValueError("invalid diagnostic code")
        if severity not in ("FATAL", "ERROR", "WARNING", "INFO", "USAGE", "SUPPRESSED"):
            raise ValueError("invalid diagnostic severity")
        if severity in ("SUPPRESSED", "USAGE"):
            continue
        level = {"FATAL": "critical", "ERROR": "error", "WARNING": "warning", "INFO": "info"}[
            severity
        ]
        locations = message.get("locations", [])
        if not isinstance(locations, list) or len(locations) > 10000:
            raise ValueError("invalid locations")
        for location in locations or [{}]:
            if not isinstance(location, dict):
                raise TypeError("invalid location record")
            member = location.get("path")
            if member in (None, "", "/input/book.epub", "book.epub"):
                member = None
            elif not relative(member):
                # Never copy an unsafe upstream path into a public report.
                member = None
            coords = []
            for key in ("line", "column"):
                value = location.get(key)
                coords.append(
                    value if type(value) is int and 0 < value <= 2**31 - 1 and member else None
                )
            key = (code, level, member, *coords)
            if key in seen:
                continue
            if len(diagnostics) >= maximum:
                raise ValueError("normalized diagnostic limit")
            seen.add(key)
            diagnostics.append(
                {
                    "code": code,
                    "severity": level,
                    "member": member,
                    "line": coords[0],
                    "column": coords[1],
                }
            )
            fingerprint = digest(json.dumps([artifact, *key], separators=(",", ":")).encode())
            findings.append(
                {
                    "schema_version": 1,
                    "id": "epubcheck-" + fingerprint,
                    "rule": {"tool_id": "EPUBCHECK", "rule_id": code},
                    "severity": level,
                    "message": "EPUBCheck reported "
                    + code
                    + "; inspect the declared EPUB artifact.",
                    "location": {
                        "path": artifact,
                        "start_line": None,
                        "start_column": None,
                        "end_line": None,
                        "end_column": None,
                    },
                    "ownership": {
                        "owner": "egolint",
                        "policy_source": POLICY,
                        "configuration_path": None,
                    },
                    "fingerprint": fingerprint,
                    "evidence": [
                        {
                            "schema_version": 1,
                            "kind": "other",
                            "path": artifact,
                            "sha256": sha256,
                            "description": "SHA-256 of the checked private artifact copy.",
                        }
                    ],
                    "suppressed_by": None,
                }
            )
    # A truncated/contradictory message set must not turn errors into a clean run.
    for count, levels in ((counts[0] + counts[1], {"error", "critical"}), (counts[2], {"warning"})):
        if count and not any(d["severity"] in levels for d in diagnostics):
            raise ValueError("count/diagnostic mismatch")
    return diagnostics, findings, counts


def execute(arguments):  # noqa: PLR0912, PLR0915 -- One resource-owned run state machine.
    started = time.monotonic()
    deadline = started + arguments.timeout_ms / 1000
    pin_data = read_regular(arguments.pin, LIMIT)
    pin = parse_json(pin_data)
    report = {
        "schema_version": 1,
        "provider_version": pin["version"],
        "distribution_sha256": pin["distribution"]["sha256"],
        "pin_sha256": digest(pin_data),
        "source_revision": pin["source"]["revision"],
        "isolation": "unavailable",
        "state": "not_applicable",
        "reason": "no_explicit_artifacts",
        "runtime": {},
        "artifacts": [],
    }
    findings = []
    state, reason = "not_applicable", "no_explicit_artifacts"
    originals = []
    try:
        if not arguments.artifact:
            return envelope(report, findings, state, reason, started)
        if not 1 <= arguments.timeout_ms <= 120000 or len(arguments.artifact) > 8:
            raise AdapterError("configuration_error", "invalid_input_budget")
        if (
            platform.system() != "Linux"
            or platform.machine() not in ("x86_64", "amd64")
            or sys.version_info < (3, 11)
        ):
            raise AdapterError("missing_from_image", "unsupported_host_route")
        workspace = arguments.workspace.resolve(strict=True)
        if len(set(arguments.artifact)) != len(arguments.artifact):
            raise AdapterError("configuration_error", "duplicate_artifact")
        # Resolve fixed system paths rather than trusting consumer PATH executables.
        java = pathlib.Path("/usr/bin/java")
        bwrap, prlimit = "/usr/bin/bwrap", "/usr/bin/prlimit"
        if any(not os.access(path, os.X_OK) for path in (java, bwrap, prlimit)):
            raise AdapterError("missing_from_image", "sandbox_or_java_missing")
        java_resolved = java.resolve(strict=True)
        if not java_resolved.is_relative_to("/usr/lib/jvm"):
            raise AdapterError("configuration_error", "unsupported_java_location")
        for name, path in (
            ("java_launcher", java_resolved),
            ("bubblewrap", pathlib.Path(bwrap)),
            ("prlimit", pathlib.Path(prlimit)),
        ):
            report["runtime"][name + "_sha256"] = digest(read_regular(path, 16 * 1024 * 1024))
        with tempfile.TemporaryDirectory(prefix="egolint-epubcheck-") as temporary:
            private = pathlib.Path(temporary)
            provider = private / "provider"
            provider.mkdir()
            if not arguments.provider_home:
                raise AdapterError("missing_from_image", "provider_missing")
            copy_provider(pathlib.Path(arguments.provider_home), provider, pin)
            total = 0
            inputs = []
            for index, name in enumerate(arguments.artifact):
                try:
                    path = confined_path(workspace, name)
                    if path.suffix.lower() != ".epub":
                        raise ValueError("expected epub")
                    data = read_confined(workspace, name, 25 * 1024 * 1024)
                except (OSError, ValueError) as error:
                    raise AdapterError("configuration_error", "invalid_artifact") from error
                total += len(data)
                if total > 64 * 1024 * 1024:
                    raise AdapterError("configuration_error", "input_budget_exceeded")
                sha = digest(data)
                originals.append((name, sha))
                target = private / f"artifact-{index}.epub"
                target.write_bytes(data)
                target.chmod(0o444)
                inputs.append((name, sha, target))
                report["artifacts"].append(
                    {"path": name, "sha256": sha, "bytes": len(data), "diagnostics": []}
                )
            work = private / "work"
            work.mkdir()
            prefix = sandbox(bwrap, prlimit, provider, inputs[0][2], work, arguments.timeout_ms)
            status, stdout, stderr = capture([*prefix, str(java), *JAVA_ARGS, "-version"], deadline)
            version_output = stdout + stderr
            version = re.search(rb'(?:openjdk|java) version "([0-9]+)[^"\r\n]*"', version_output)
            if status != 0 or not version:
                raise AdapterError("missing_from_image", "sandbox_or_java_unavailable")
            if int(version[1]) != 21:
                raise AdapterError("configuration_error", "java_major_must_be_21")
            report["runtime"]["java_major"] = "21"
            report["isolation"] = "linux-network-and-pid-namespaces"
            for index, (name, sha, target) in enumerate(inputs):
                prefix = sandbox(bwrap, prlimit, provider, target, work, arguments.timeout_ms)
                status, _, _ = capture(
                    [
                        *prefix,
                        str(java),
                        *JAVA_ARGS,
                        "-jar",
                        "/provider/epubcheck.jar",
                        "/input/book.epub",
                        "--json",
                        f"/work/result-{index}.json",
                        "--locale",
                        "en",
                        "--quiet",
                    ],
                    deadline,
                )
                if status not in (0, 1):
                    raise AdapterError("execution_error", "provider_exit_error")
                try:
                    raw = parse_json(read_regular(work / f"result-{index}.json", LIMIT))
                    diagnostics, normalized, counts = normalize(
                        raw, name, sha, maximum=4096 - len(findings)
                    )
                    if (status == 0) != (counts[0] + counts[1] == 0):
                        raise ValueError("exit/report mismatch")
                except (OSError, ValueError, KeyError, TypeError, RecursionError) as error:
                    raise AdapterError("execution_error", "invalid_provider_report") from error
                report["artifacts"][index]["diagnostics"] = diagnostics
                findings.extend(normalized)
            state = (
                "failed_findings"
                if any(f["severity"] in ("error", "critical") for f in findings)
                else (
                    "passed_with_warnings"
                    if any(f["severity"] == "warning" for f in findings)
                    else "passed"
                )
            )
            reason = "checked_private_copies"
    except AdapterError as error:
        state, reason = error.state, error.reason
    except (OSError, ValueError, KeyError, TypeError, RecursionError):
        state, reason = "execution_error", "supervisor_error"
    finally:
        for name, sha in originals:
            try:
                current = read_confined(arguments.workspace, name, 25 * 1024 * 1024)
                if digest(current) != sha:
                    raise ValueError("changed")
            except (OSError, ValueError):
                state, reason = "execution_error", "source_changed_during_check"
    return envelope(report, findings, state, reason, started)


def envelope(report, findings, state, reason, started):
    report.update(state=state, reason=reason)
    tool = {
        "schema_version": 1,
        "tool_id": "EPUBCHECK",
        "owner": "egolint",
        "policy_source": POLICY,
        "status": state,
        "enforcement": "blocking",
        "finding_count": len(findings),
        "warning_count": sum(f["severity"] == "warning" for f in findings),
        "duration_ms": int((time.monotonic() - started) * 1000),
        "evidence": [],
    }
    return {"tool": tool, "findings": findings, "report": report}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--workspace", type=pathlib.Path, required=True)
    parser.add_argument("--pin", type=pathlib.Path, required=True)
    parser.add_argument("--provider-home", default=os.environ.get("EGOLINT_EPUBCHECK_HOME"))
    parser.add_argument("--artifact", action="append", default=[])
    parser.add_argument("--timeout-ms", type=int, default=120000)
    result = execute(parser.parse_args())
    sys.stdout.write(
        json.dumps(result, sort_keys=True, separators=(",", ":"), allow_nan=False) + "\n"
    )


if __name__ == "__main__":
    main()
