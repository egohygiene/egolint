#!/usr/bin/env python3
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Keep Betterleaks provider payloads private before MegaLinter captures evidence."""

from __future__ import annotations

import contextlib
from dataclasses import dataclass
import hashlib
import json
import os
from pathlib import Path
import re
import selectors
import shlex
import signal
import subprocess
import sys
import tempfile
import time
import tomllib
from urllib.parse import quote

DIRECTORY = Path(__file__).resolve().parent
EXECUTABLE = Path("/usr/bin/betterleaks")
CAPTURE_LIMIT = 2 * 1024 * 1024
REPORT_LIMIT = 16 * 1024 * 1024
DEADLINE_SECONDS = 30
MAX_FINDINGS = 20_000
MAX_PATH_LENGTH = 2048
MIN_PRINTABLE = 32
MAX_POSITION = 10_000_000
PUBLIC_SOURCE_PINS = {
    ".config/security/betterleaks/.betterleaks.toml": (
        "aws-amazon-bedrock-api-key-short-lived",
        "canonical_rules_sha256",
    ),
    ".config/security/betterleaks/upstream.v1.7.3.toml": (
        "aws-amazon-bedrock-api-key-short-lived",
        "upstream_rules_sha256",
    ),
    ".secrets.baseline": ("generic-api-key", "baseline_content_sha256"),
    "integrations/diagram-validation/provider-inventory.json": (
        "generic-api-key",
        "diagram_inventory_content_sha256",
    ),
}
MESSAGE = "Potential credential detected. Rotate it and remove it from the referenced source."


class BoundaryError(Exception):
    """A fixed public reason, never a provider diagnostic or input payload."""


@dataclass(frozen=True)
class Request:
    """Supported MegaLinter invocation, with source and publication kept separate."""

    mode: str
    targets: tuple[str, ...]
    report_format: str | None
    report_path: str | None
    log_options: str | None


@dataclass(frozen=True)
class SourceEvidence:
    workspace: Path
    mode: str
    before: dict
    home: Path
    deadline: float


def _value(arguments: list[str], index: int) -> tuple[str, int]:
    argument = arguments[index]
    if "=" in argument:
        return argument.split("=", 1)[1], index + 1
    if index + 1 >= len(arguments):
        raise BoundaryError("unsupported_arguments")
    return arguments[index + 1], index + 2


def _parse(arguments: list[str]) -> Request:  # noqa: PLR0912 -- Explicit allowlisted CLI state machine.
    mode = None
    targets = []
    report_format = report_path = log_options = None
    index = 0
    while index < len(arguments):
        argument = arguments[index]
        flag = argument.split("=", 1)[0]
        if flag in {
            "--redact",
            "--verbose",
            "--no-banner",
            "--no-color",
            "--ignore-gitleaks-allow",
        }:
            index += 1
            if argument == "--redact" and index < len(arguments) and arguments[index].isdigit():
                index += 1
        elif flag in {
            "-c",
            "--config",
            "-r",
            "--report-path",
            "-f",
            "--report-format",
            "--log-opts",
            "--timeout",
            "--validation",
        }:
            value, index = _value(arguments, index)
            if flag in {"-c", "--config"}:
                if Path(value).resolve() != (DIRECTORY / ".betterleaks.toml").resolve():
                    raise BoundaryError("unowned_configuration")
            elif flag in {"-r", "--report-path"}:
                if report_path is not None:
                    raise BoundaryError("unsupported_arguments")
                report_path = value
            elif flag in {"-f", "--report-format"}:
                if report_format is not None or value not in {"json", "sarif"}:
                    raise BoundaryError("unsupported_report_format")
                report_format = value
            elif flag == "--log-opts":
                if log_options is not None:
                    raise BoundaryError("unsupported_arguments")
                log_options = value
            elif flag == "--validation" and value != "false":
                raise BoundaryError("network_validation_not_authorized")
            elif flag == "--timeout" and not value.isdigit():
                raise BoundaryError("unsupported_arguments")
        elif argument in {"dir", "git"} and mode is None:
            mode = argument
            index += 1
        elif argument.startswith("-") or mode is None:
            raise BoundaryError("unsupported_arguments")
        else:
            targets.append(argument)
            index += 1
    if mode is None or (mode == "git" and len(targets) > 1):
        raise BoundaryError("unsupported_source")
    if (report_format is None) != (report_path is None):
        raise BoundaryError("unsupported_report_format")
    if mode != "git" and log_options is not None:
        raise BoundaryError("unsupported_source")
    workspace = Path.cwd().resolve()
    for target in targets:
        resolved = Path(target).resolve()
        if not resolved.is_relative_to(workspace) or not resolved.exists():
            raise BoundaryError("unsupported_source")
    return Request(mode, tuple(targets or ["."]), report_format, report_path, log_options)


def _git_options(options: str | None) -> str:
    if options is None:
        values = ["--full-history", "--all", "--diff-filter=tuxdb"]
    else:
        values = shlex.split(options)
        allowed = re.compile(
            r"(?:--all|--no-merges|--first-parent|[0-9a-f]{7,64}(?:\^)?\.\.[0-9a-f]{7,64})\Z"
        )
        if not values or any(not allowed.fullmatch(value) for value in values):
            raise BoundaryError("unsupported_history_scope")
    return " ".join([*values, "--no-ext-diff", "--no-textconv", "--no-show-signature"])


def _capture(
    command: list[str], home: Path, deadline: float, report: Path | None = None
) -> tuple[int, bytes, bytes]:
    environment = {
        "PATH": "/usr/bin:/bin",
        "HOME": str(home),
        "TMPDIR": str(home),
        "NO_COLOR": "1",
        "GIT_CONFIG_GLOBAL": "/dev/null",
        "GIT_CONFIG_SYSTEM": "/dev/null",
        "GIT_CONFIG_NOSYSTEM": "1",
        "GIT_OPTIONAL_LOCKS": "0",
        "GIT_TERMINAL_PROMPT": "0",
        "GIT_NO_REPLACE_OBJECTS": "1",
        "GIT_NO_LAZY_FETCH": "1",
        "GIT_CONFIG_COUNT": "3",
        "GIT_CONFIG_KEY_0": "core.fsmonitor",
        "GIT_CONFIG_VALUE_0": "false",
        "GIT_CONFIG_KEY_1": "core.hooksPath",
        "GIT_CONFIG_VALUE_1": "/dev/null",
        "GIT_CONFIG_KEY_2": "log.showSignature",
        "GIT_CONFIG_VALUE_2": "false",
    }
    process = subprocess.Popen(  # noqa: S603 -- Direct owned executable and validated argv; no shell.
        command,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        env=environment,
        start_new_session=True,
    )
    streams = [bytearray(), bytearray()]
    try:
        with selectors.DefaultSelector() as selector:
            for index, stream in enumerate([process.stdout, process.stderr]):
                assert stream is not None  # noqa: S101 -- PIPE establishes this internal invariant.
                os.set_blocking(stream.fileno(), False)
                selector.register(stream, selectors.EVENT_READ, index)
            while selector.get_map() or process.poll() is None:
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    raise BoundaryError("provider_timeout")
                if report is not None and report.exists() and report.stat().st_size > REPORT_LIMIT:
                    raise BoundaryError("provider_output_limit")
                for key, _ in selector.select(min(remaining, 0.05)):
                    chunk = os.read(key.fileobj.fileno(), 65536)
                    if not chunk:
                        selector.unregister(key.fileobj)
                    else:
                        streams[key.data].extend(chunk)
                        if sum(map(len, streams)) > CAPTURE_LIMIT:
                            raise BoundaryError("provider_output_limit")
        return (
            process.wait(timeout=max(0.001, deadline - time.monotonic())),
            bytes(streams[0]),
            bytes(streams[1]),
        )
    finally:
        with contextlib.suppress(ProcessLookupError):
            os.killpg(process.pid, signal.SIGKILL)
        if process.poll() is None:
            process.wait(timeout=1)
        for stream in [process.stdout, process.stderr]:
            if stream is not None:
                stream.close()


def _location(finding: dict, workspace: Path) -> dict:
    path = finding.get("File")
    if (
        not isinstance(path, str)
        or not path
        or len(path) > MAX_PATH_LENGTH
        or "\\" in path
        or any(ord(char) < MIN_PRINTABLE for char in path)
    ):
        raise BoundaryError("invalid_provider_location")
    raw = Path(path)
    if ".." in raw.parts:
        raise BoundaryError("invalid_provider_location")
    absolute = raw if raw.is_absolute() else workspace / raw
    if not absolute.resolve().is_relative_to(workspace):
        raise BoundaryError("invalid_provider_location")
    relative = absolute.relative_to(workspace).as_posix()
    if relative.startswith((".git/", ".reports/")):
        raise BoundaryError("invalid_provider_location")
    numbers = [finding.get(key) for key in ["StartLine", "EndLine", "StartColumn", "EndColumn"]]
    if any(type(number) is not int or not 1 <= number <= MAX_POSITION for number in numbers):
        raise BoundaryError("invalid_provider_location")
    if numbers[1] < numbers[0] or (numbers[1] == numbers[0] and numbers[3] < numbers[2]):
        raise BoundaryError("invalid_provider_location")
    return {
        "path": relative,
        "line": numbers[0],
        "end_line": numbers[1],
        "column": numbers[2],
        "end_column": numbers[3],
    }


def _normalize(payload: bytes, code: int, rules: set[str], workspace: Path) -> list[dict]:
    raw = json.loads(payload)
    # The pinned provider serializes its nil finding slice as JSON null on clean scans.
    if raw is None:
        raw = []
    if not isinstance(raw, list) or len(raw) > MAX_FINDINGS:
        raise BoundaryError("invalid_provider_report")
    normalized = {}
    for finding in raw:
        if (
            not isinstance(finding, dict)
            or finding.get("RuleID") not in rules
            or finding.get("Secret") != "REDACTED"
        ):
            raise BoundaryError("invalid_provider_report")
        row = {"rule_id": finding["RuleID"], **_location(finding, workspace)}
        commit = finding.get("Commit", "")
        if commit:
            if not isinstance(commit, str) or not re.fullmatch(r"[0-9a-f]{40,64}", commit):
                raise BoundaryError("invalid_provider_report")
            row["commit"] = commit
        row["fingerprint"] = hashlib.sha256(json.dumps(row, sort_keys=True).encode()).hexdigest()
        normalized[row["fingerprint"]] = row
    if code not in {0, 1} or bool(raw) != (code == 1):
        raise BoundaryError("incomplete_provider_execution")
    return sorted(
        normalized.values(),
        key=lambda row: (row["path"], row["line"], row["rule_id"], row["fingerprint"]),
    )


def _source_identity(path: Path) -> tuple[str, tuple] | None:
    if not path.is_file() or any(part.is_symlink() for part in [path, *path.parents]):
        return None
    before = path.stat()
    if before.st_size > CAPTURE_LIMIT:
        return None
    with path.open("rb") as source:
        contents = source.read(CAPTURE_LIMIT + 1)
    after = path.stat()
    fields = ("st_dev", "st_ino", "st_mode", "st_size", "st_mtime_ns", "st_ctime_ns")
    identity = tuple(getattr(before, field) for field in fields)
    if len(contents) > CAPTURE_LIMIT or identity != tuple(
        getattr(after, field) for field in fields
    ):
        return None
    return hashlib.sha256(contents).hexdigest(), identity


def _public_sources(
    findings: list[dict],
    pin: dict,
    evidence: SourceEvidence,
) -> tuple[list[dict], list[dict]]:
    """Recognize only reviewed rule/path pairs in four exact, content-addressed source files."""
    retained, public = [], []
    blobs = {}
    for finding in findings:
        path = finding["path"]
        selected = PUBLIC_SOURCE_PINS.get(path)
        expected = pin.get(selected[1]) if selected else None
        observed = None
        if selected and finding["rule_id"] == selected[0] and expected:
            if evidence.mode == "git":
                commit = finding.get("commit")
                if not commit:
                    raise BoundaryError("public_source_commit_missing")
                identity = (commit, path)
                if identity not in blobs:
                    code, contents, stderr = _capture(
                        [
                            "/usr/bin/git",
                            "--no-lazy-fetch",
                            "-C",
                            str(evidence.workspace),
                            "cat-file",
                            "blob",
                            f"{commit}:{path}",
                        ],
                        evidence.home,
                        evidence.deadline,
                    )
                    if code != 0 or stderr:
                        raise BoundaryError("public_source_blob_unavailable")
                    blobs[identity] = hashlib.sha256(contents).hexdigest()
                observed = blobs[identity]
            else:
                after = _source_identity(evidence.workspace / path)
                if after is not None and after == evidence.before.get(path):
                    observed = after[0]
        if observed == expected and observed is not None:
            row = {"path": path, "rule_id": finding["rule_id"], "content_sha256": observed}
            if "commit" in finding:
                row["commit"] = finding["commit"]
            public.append(row)
        else:
            retained.append(finding)
    return retained, public


def _sarif(findings: list[dict], version: str, mode: str) -> dict:
    results = []
    for finding in findings:
        region = {
            "startLine": finding["line"],
            "endLine": finding["end_line"],
            "startColumn": finding["column"],
            "endColumn": finding["end_column"] + 1,
        }
        properties = {"verification": "not_requested", "source_backend": mode}
        if "commit" in finding:
            properties["commit"] = finding["commit"]
        results.append(
            {
                "ruleId": finding["rule_id"],
                "level": "error",
                "message": {"text": MESSAGE},
                "locations": [
                    {
                        "physicalLocation": {
                            "artifactLocation": {"uri": quote(finding["path"], safe="/")},
                            "region": region,
                        }
                    }
                ],
                "partialFingerprints": {"egolintSecretLocation/v1": finding["fingerprint"]},
                "properties": properties,
            }
        )
    return {
        "version": "2.1.0",
        "runs": [
            {
                "tool": {
                    "driver": {
                        "name": "REPOSITORY_BETTERLEAKS",
                        "version": version,
                        "rules": [
                            {"id": rule}
                            for rule in sorted({finding["rule_id"] for finding in findings})
                        ],
                    }
                },
                "invocations": [{"executionSuccessful": True}],
                "results": results,
            }
        ],
    }


def _report_target(path: str | None) -> Path | None:
    if path in {None, "-"}:
        return None
    workspace = Path.cwd().resolve()
    target = Path(path)
    if not target.is_absolute():
        target = workspace / target
    boundary = workspace / ".reports/egolint"
    if ".." in target.parts or not target.is_relative_to(boundary):
        raise BoundaryError("unsafe_report_destination")
    for part in [*target.parents, target]:
        if part.is_symlink() or (part.exists() and part != target and not part.is_dir()):
            raise BoundaryError("unsafe_report_destination")
    if target.exists() and not target.is_file():
        raise BoundaryError("unsafe_report_destination")
    return target


def _publish(path: str, document: dict) -> None:
    contents = (json.dumps(document, sort_keys=True, indent=2) + "\n").encode()
    target = _report_target(path)
    if target is None:
        sys.stdout.write(contents.decode())
        return
    target.parent.mkdir(parents=True, exist_ok=True)
    _report_target(path)
    with tempfile.NamedTemporaryFile(
        dir=target.parent, prefix=".betterleaks-safe-", delete=False
    ) as temporary:
        temporary.write(contents)
        temporary_path = Path(temporary.name)
    try:
        _report_target(path)
        temporary_path.replace(target)
    finally:
        temporary_path.unlink(missing_ok=True)


def _owned_rules(pin: dict) -> tuple[Path, set[str]]:
    configuration = DIRECTORY / ".betterleaks.toml"
    contents = configuration.read_bytes()
    if hashlib.sha256(contents).hexdigest() != pin.get("canonical_rules_sha256"):
        raise BoundaryError("owned_policy_mismatch")
    policy = tomllib.loads(contents.decode())
    return configuration, {rule["id"] for rule in policy["rules"]}


def _run(arguments: list[str], executable: Path) -> int:  # noqa: PLR0912 -- Linear help/version, source-safety and publication boundaries.
    version_only = arguments in [["version"], ["--version"]]
    if not version_only and arguments != ["--help"]:
        request = _parse(arguments)
        target = _report_target(request.report_path)
        if target is not None:
            target.unlink(missing_ok=True)
    pin = json.loads((DIRECTORY / "provider.v1.json").read_bytes())
    version = pin["version"]
    if not isinstance(version, str) or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise BoundaryError("invalid_owned_policy")
    if arguments == ["--help"]:
        sys.stdout.write(
            "EgoLint Betterleaks privacy adapter: dir|git; JSON/SARIF; offline detection only.\n"
        )
        return 0
    if not version_only:
        configuration, rules = _owned_rules(pin)
    deadline = time.monotonic() + DEADLINE_SECONDS
    with tempfile.TemporaryDirectory(
        prefix="egolint-betterleaks-private-", dir="/tmp"
    ) as temporary:
        home = Path(temporary)
        code, stdout, stderr = _capture([str(executable), "version"], home, deadline)
        if code != 0 or stdout.decode().strip() != version or stderr:
            raise BoundaryError("provider_version_mismatch")
        if version_only:
            sys.stdout.write(version + "\n")
            return 0
        workspace = Path.cwd().resolve()
        source_identities = (
            {path: _source_identity(workspace / path) for path in PUBLIC_SOURCE_PINS}
            if request.mode == "dir"
            else {}
        )
        if request.mode == "git":
            code, stdout, stderr = _capture(
                ["/usr/bin/git", "--no-lazy-fetch", "--version"], home, deadline
            )
            if code != 0 or not stdout.startswith(b"git version ") or stderr:
                raise BoundaryError("git_no_lazy_fetch_unavailable")
        raw = home / "raw.json"
        ignored = home / "empty.ignore"
        ignored.write_bytes(b"")
        command = [
            str(executable),
            "--config",
            str(configuration),
            "--validation=false",
            "--redact=100",
            "--no-banner",
            "--no-color",
            "--ignore-gitleaks-allow",
            "--gitleaks-ignore-path",
            str(ignored),
            "--log-level",
            "error",
            "--timeout",
            str(DEADLINE_SECONDS),
            "--report-format",
            "json",
            "--report-path",
            str(raw),
            request.mode,
            *request.targets,
        ]
        if request.mode == "git":
            command.extend(["--log-opts", _git_options(request.log_options)])
        code, stdout, stderr = _capture(command, home, deadline, raw)
        if stdout or stderr or not raw.is_file() or raw.stat().st_size > REPORT_LIMIT:
            raise BoundaryError("incomplete_provider_execution")
        findings = _normalize(raw.read_bytes(), code, rules, workspace)
        findings, public = _public_sources(
            findings,
            pin,
            SourceEvidence(workspace, request.mode, source_identities, home, deadline),
        )
        if request.report_path is not None:
            document = (
                _sarif(findings, version, request.mode)
                if request.report_format == "sarif"
                else {
                    "schema_version": 1,
                    "tool": "REPOSITORY_BETTERLEAKS",
                    "tool_version": version,
                    "source_backend": request.mode,
                    "verification": "not_requested",
                    "finding_count": len(findings),
                    "findings": findings,
                    "known_public_source_matches": public,
                }
            )
            if request.report_format == "sarif":
                document["runs"][0]["properties"] = {"known_public_source_matches": public}
            _publish(request.report_path, document)
        sys.stderr.write(f"leaks found: {len(findings)}\n")
        return int(bool(findings))


def main(argv: list[str] | None = None, *, executable: Path = EXECUTABLE) -> int:
    """Run the fixed image provider; explicit Python injection is for host qualification only."""
    arguments = list(sys.argv[1:] if argv is None else argv)
    try:
        return _run(arguments, executable)
    except BoundaryError as error:
        sys.stderr.write(f"egolint betterleaks: {error}\n")
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError):
        sys.stderr.write("egolint betterleaks: adapter_execution_error\n")
    _publish_failure(arguments)
    return 2


def _publish_failure(arguments: list[str]) -> None:
    # A failed invocation must not masquerade as an empty successful SARIF run.
    # Parse and revalidate again; unsupported/unsafe output declarations never publish.
    with contextlib.suppress(BoundaryError, OSError, ValueError, TypeError):
        request = _parse(arguments)
        if request.report_path is None:
            return
        document = {
            "schema_version": 1,
            "tool": "REPOSITORY_BETTERLEAKS",
            "status": "execution_error",
            "finding_count": 0,
            "reason": "execution_incomplete",
            "verification": "not_requested",
        }
        if request.report_format == "sarif":
            document = {
                "version": "2.1.0",
                "runs": [
                    {
                        "tool": {"driver": {"name": "REPOSITORY_BETTERLEAKS"}},
                        "invocations": [
                            {
                                "executionSuccessful": False,
                                "toolExecutionNotifications": [
                                    {
                                        "descriptor": {
                                            "id": "egolint.betterleaks.execution_incomplete"
                                        },
                                        "level": "error",
                                        "message": {"text": "Secret detection did not complete."},
                                    }
                                ],
                            }
                        ],
                        "results": [],
                    }
                ],
            }
        _publish(request.report_path, document)


if __name__ == "__main__":
    raise SystemExit(main())
