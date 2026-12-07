#!/usr/bin/env python3
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Validate explicitly selected diagram sources with a frozen, isolated parser.

No dependency acquisition, consumer configuration, source code evaluation, or
report-file writing occurs here. Missing qualification is an unavailable result.
"""

from __future__ import annotations

import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import selectors
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import time
from typing import Any, NoReturn

ROOT = Path(__file__).resolve().parents[1]
PROVIDER = ROOT / "integrations/diagram-validation"
MAX_INPUT = 131072
MAX_SOURCES = 16
MAX_REPORT = 262144
MAX_CHILD_OUTPUT = 32768
MAX_RUNTIME_FILE = 268435456
MAX_RESULTS = 32
MAX_PATH = 4096
UNAVAILABLE_EXIT = 3
WALL_SECONDS = 8
MIN_PYTHON = (3, 12)
STATES = {"valid", "invalid", "unknown", "unavailable", "empty", "truncated"}
REMEDIATION = {
    "diagram.syntax-accepted": "No syntax repair is required within the qualified parser scope.",
    "diagram.syntax-rejected": "Repair syntax at the reported source region using the pinned upstream grammar.",
    "diagram.syntax-unqualified": "Use a qualified Mermaid kind or retain incomplete evidence until an upstream parser is qualified.",
    "diagram.format-unavailable": "Retain unavailable semantics; separately qualify a format-owned validator before enforcement.",
    "diagram.active-content-unavailable": "Remove initialization, callbacks, includes or scripts from this syntax-only input.",
    "diagram.truncated": "Close the Markdown fence and submit the complete source.",
    "diagram.source-count-limit": "Select fewer diagram sources or split the document into bounded inputs.",
    "diagram.empty": "Provide nonempty diagram source.",
    "diagram.no-sources": "Select a standalone source or a labeled, closed Markdown diagram fence.",
    "diagram.embedding-unqualified": "Move the fence to the top level; nested Markdown embeddings require separate qualification.",
}


class UnavailableError(ValueError):
    """A closed, sanitized capability failure code."""


def reject(reason: str) -> NoReturn:
    """Fail without retaining provider prose or host paths."""
    raise UnavailableError(reason)


def sha(path: Path) -> str:
    """Hash provisioned bytes without loading a runtime binary into memory."""
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def verified_copy(source: Path, target: Path, expected: str) -> None:
    """Copy into a private snapshot, then verify the bytes that will be exposed."""
    if not source.is_file() or source.stat().st_size > MAX_RUNTIME_FILE:
        reject("diagram.runtime-unavailable")
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, target)
    if sha(target) != expected:
        reject("diagram.runtime-integrity")
    target.chmod(0o500 if os.access(source, os.X_OK) else 0o400)


@contextmanager
def runtime(node: str | None = None):
    """Expose only checksum-verified runtime snapshots, never a consumer mount."""
    if sys.platform != "linux":
        reject("diagram.isolation-unavailable")
    contract = json.loads((PROVIDER / "runtime.json").read_text())
    inventory = json.loads((PROVIDER / "provider-inventory.json").read_text())
    executable = Path(node or shutil.which("node") or "/unavailable").resolve()
    bubblewrap = Path(shutil.which("bwrap") or "/unavailable").resolve()
    prlimit = Path(shutil.which("prlimit") or "/unavailable").resolve()
    with tempfile.TemporaryDirectory(prefix="egolint-diagram-runtime-") as temporary:
        stage = Path(temporary)
        verified_copy(executable, stage / "node", contract["node_sha256"])
        verified_copy(bubblewrap, stage / "bwrap", contract["bubblewrap_sha256"])
        verified_copy(prlimit, stage / "prlimit", contract["prlimit_sha256"])
        argv = [
            str(stage / "prlimit"),
            "--cpu=3:3",
            "--as=1073741824:1073741824",
            "--fsize=0:0",
            "--nofile=64:64",
            "--core=0:0",
            "--",
            str(stage / "bwrap"),
            "--unshare-all",
            "--die-with-parent",
            "--new-session",
            "--cap-drop",
            "ALL",
            "--clearenv",
            "--setenv",
            "LANG",
            "C.UTF-8",
            "--proc",
            "/proc",
            "--dev",
            "/dev",
            "--size",
            "8388608",
            "--tmpfs",
            "/tmp",  # noqa: S108 - Private, bounded namespace tmpfs; no host mount.
            "--ro-bind",
            str(stage / "node"),
            "/node",
        ]
        for index, (path, digest) in enumerate(contract["libraries"].items()):
            target = stage / "libraries" / str(index)
            verified_copy(Path(path), target, digest)
            argv.extend(["--ro-bind", str(target), path])
        for name, entry in inventory["packages"].items():
            candidates = list((PROVIDER / "node_modules/.pnpm").glob("*/node_modules/" + name))
            source = next(
                (
                    p.resolve()
                    for p in candidates
                    if (p / "package.json").is_file()
                    and json.loads((p / "package.json").read_text()).get("version")
                    == entry["version"]
                ),
                None,
            )
            if source is None:
                reject("diagram.provider-unavailable")
            target = stage / "packages" / name
            for relative, digest in entry["files"].items():
                verified_copy(source / relative, target / relative, digest)
            argv.extend(["--ro-bind", str(target), "/provider/node_modules/" + name])
        yield stage, argv


def isolated(  # noqa: PLR0912, PLR0915 - Keep supervision, bounds and guaranteed cleanup auditable together.
    argv: list[str], stage: Path, payload: dict[str, Any], worker: Path = PROVIDER / "worker.mjs"
) -> dict[str, Any]:
    """Supervise bounded stdin/stdout without a blocking pipe or unbounded capture."""
    snapshot = stage / "worker.mjs"
    shutil.copyfile(worker, snapshot)
    snapshot.chmod(0o400)
    command = [
        *argv,
        "--ro-bind",
        str(snapshot),
        "/worker.mjs",
        "--chdir",
        "/",
        "/node",
        "--jitless",
        "--disable-wasm-trap-handler",
        "--max-old-space-size=128",
        "--no-addons",
        "--disallow-code-generation-from-strings",
        "--disable-proto=throw",
        "/worker.mjs",
    ]
    process = subprocess.Popen(  # noqa: S603 - Frozen executables, private mounts, fixed flags; no shell.
        command,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        env={},
        start_new_session=True,
    )
    output = bytearray()
    errors = bytearray()
    pending = memoryview(json.dumps(payload).encode())
    deadline = time.monotonic() + WALL_SECONDS
    try:
        with selectors.DefaultSelector() as selector:
            for stream, event in [
                (process.stdin, selectors.EVENT_WRITE),
                (process.stdout, selectors.EVENT_READ),
                (process.stderr, selectors.EVENT_READ),
            ]:
                if stream is None:
                    reject("diagram.provider-unavailable")
                os.set_blocking(stream.fileno(), False)
                selector.register(stream, event)
            while selector.get_map():
                if time.monotonic() >= deadline:
                    reject("diagram.provider-timeout")
                for key, event in selector.select(min(0.1, max(0, deadline - time.monotonic()))):
                    stream = key.fileobj
                    if event & selectors.EVENT_WRITE:
                        try:
                            written = os.write(stream.fileno(), pending[:16384])
                            pending = pending[written:]
                        except BrokenPipeError:
                            pending = pending[:0]
                        if not pending:
                            selector.unregister(stream)
                            stream.close()
                    else:
                        chunk = os.read(stream.fileno(), 4096)
                        if not chunk:
                            selector.unregister(stream)
                            stream.close()
                            continue
                        (output if stream is process.stdout else errors).extend(chunk)
                        if len(output) + len(errors) > MAX_CHILD_OUTPUT:
                            reject("diagram.provider-output-limit")
        process.wait(timeout=max(0.1, deadline - time.monotonic()))
        if process.returncode != 0:
            reject("diagram.provider-unavailable")
        try:
            result = json.loads(output)
        except ValueError:
            reject("diagram.provider-protocol")
        if (
            not isinstance(result, dict)
            or set(result) != {"schema_version", "results"}
            or result.get("schema_version") != 1
            or not isinstance(result.get("results"), list)
            or not 1 <= len(result["results"]) <= MAX_RESULTS
        ):
            reject("diagram.provider-protocol")
        for item in result["results"]:
            if (
                not isinstance(item, dict)
                or set(item) - {"format", "source_sha256", "scope", "state", "reason", "region"}
                or not isinstance(item.get("state"), str)
                or not isinstance(item.get("reason"), str)
                or item.get("state") not in STATES
                or item.get("reason") not in REMEDIATION
            ):
                reject("diagram.provider-protocol")
            if (
                not isinstance(item.get("format", "mermaid"), str)
                or not isinstance(item.get("source_sha256", "0" * 64), str)
                or item.get("format", "mermaid") not in {"mermaid", "plantuml", "excalidraw"}
                or item.get("scope", "upstream-syntax-only") != "upstream-syntax-only"
                or not re.fullmatch("[0-9a-f]{64}", item.get("source_sha256", "0" * 64))
            ):
                reject("diagram.provider-protocol")
            region = item.get("region", {})
            if not isinstance(region, dict) or set(region) != {"start", "end"}:
                reject("diagram.provider-protocol")
            for position in region.values():
                if (
                    not isinstance(position, dict)
                    or set(position) != {"line", "column"}
                    or any(
                        type(value) is not int
                        or value < 1
                        or value
                        > (len(payload["source"].split("\n")) + 1 if key == "line" else 65536)
                        for key, value in position.items()
                    )
                ):
                    reject("diagram.provider-protocol")
            if tuple(region["start"][key] for key in ["line", "column"]) > tuple(
                region["end"][key] for key in ["line", "column"]
            ):
                reject("diagram.provider-protocol")
        return result
    finally:
        if process.poll() is None:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait(timeout=2)
        for stream in [process.stdin, process.stdout, process.stderr]:
            if stream is not None:
                stream.close()


def safe_path(name: str) -> bool:
    """Accept only normalized relative source names without hidden Git metadata."""
    path = PurePosixPath(name)
    return bool(
        name
        and len(name) <= MAX_PATH
        and path.parts
        and not path.is_absolute()
        and path.as_posix() == name
        and "\\" not in name
        and all(p not in {".", "..", ".git"} for p in path.parts)
        and all(c.isprintable() for c in name)
    )


def read_source(workspace: Path, name: str) -> bytes:
    """Resolve bounded relative paths using no-follow directory descriptors."""
    path = PurePosixPath(name)
    if not safe_path(name):
        reject("diagram.path-unavailable")
    descriptor = os.open(workspace, os.O_RDONLY | os.O_DIRECTORY)
    try:
        for part in path.parts[:-1]:
            child = os.open(part, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=descriptor)
            os.close(descriptor)
            descriptor = child
        child = os.open(
            path.parts[-1], os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=descriptor
        )
        try:
            info = os.fstat(child)
            if not stat.S_ISREG(info.st_mode):
                reject("diagram.path-unavailable")
            if info.st_size > MAX_INPUT:
                reject("diagram.input-limit")
            content = bytearray()
            while len(content) <= MAX_INPUT:
                chunk = os.read(child, min(16384, MAX_INPUT + 1 - len(content)))
                if not chunk:
                    break
                content.extend(chunk)
            if len(content) > MAX_INPUT:
                reject("diagram.input-limit")
            after = os.fstat(child)
            if (info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns) != (
                after.st_dev,
                after.st_ino,
                after.st_size,
                after.st_mtime_ns,
                after.st_ctime_ns,
            ):
                reject("diagram.source-changed")
            return bytes(content)
        finally:
            os.close(child)
    finally:
        os.close(descriptor)


def incomplete(reason: str, state: str = "unavailable") -> dict[str, Any]:
    """Produce one source-independent diagnostic without exception prose."""
    return {
        "state": state,
        "reason": reason,
        "region": {"start": {"line": 1, "column": 1}, "end": {"line": 1, "column": 1}},
    }


def validate(
    workspace: Path, names: list[str], node: str | None = None
) -> tuple[int, dict[str, Any]]:
    """Keep valid, invalid, unknown, unavailable, empty and truncated distinct."""
    if sys.platform != "linux":
        reject("diagram.isolation-unavailable")
    if sys.version_info < MIN_PYTHON:
        reject("diagram.python-unavailable")
    if len(names) > MAX_SOURCES or len(names) != len(set(names)) or not names:
        reject("diagram.source-count-limit")
    records = []
    for name in names:
        try:
            content = read_source(workspace, name)
            source = content.decode("utf-8", errors="strict")
            suffix = PurePosixPath(name).suffix.lower()
            format_name = {
                ".md": "markdown",
                ".markdown": "markdown",
                ".mmd": "mermaid",
                ".mermaid": "mermaid",
                ".puml": "plantuml",
                ".plantuml": "plantuml",
                ".excalidraw": "excalidraw",
            }.get(suffix, "unknown")
            if not source.strip():
                results = [incomplete("diagram.empty", "empty")]
            elif format_name in {"plantuml", "excalidraw"}:
                results = [incomplete("diagram.format-unavailable")]
            elif format_name == "unknown":
                results = [incomplete("diagram.format-unknown", "unknown")]
            else:
                with runtime(node) as (stage, argv):
                    results = isolated(argv, stage, {"format": format_name, "source": source})[
                        "results"
                    ]
            records.append(
                {
                    "path": name,
                    "source_sha256": hashlib.sha256(content).hexdigest(),
                    "results": results,
                }
            )
        except (
            UnavailableError,
            OSError,
            UnicodeError,
            ValueError,
            KeyError,
            subprocess.SubprocessError,
        ) as error:
            reason = (
                str(error)
                if isinstance(error, UnavailableError)
                else "diagram.input-or-runtime-unavailable"
            )
            records.append(
                {
                    "path": name if safe_path(name) else None,
                    "results": [
                        incomplete(
                            reason,
                            "truncated" if reason == "diagram.input-limit" else "unavailable",
                        )
                    ],
                }
            )
    for record in records:
        for item in record["results"]:
            item["rule_id"] = item["reason"]
            item["remediation"] = REMEDIATION.get(
                item["reason"],
                "Restore the exact qualified runtime or supply a bounded readable source; retain incomplete evidence until it succeeds.",
            )
    states = {item["state"] for record in records for item in record["results"]}
    code = 0 if states == {"valid"} else 1 if states <= {"valid", "invalid"} else 3
    report = {
        "schema_version": 1,
        "capability": "egolint.diagram-syntax/v1",
        "scope": "upstream-syntax-only",
        "source_mutation": False,
        "complete": code != UNAVAILABLE_EXIT,
        "sources": records,
    }
    if len(json.dumps(report).encode()) > MAX_REPORT:
        reject("diagram.report-limit")
    return code, report


def main() -> int:
    """Read explicitly named sources; emit a bounded sanitized JSON report only."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--workspace", type=Path, required=True)
    parser.add_argument("paths", nargs="*")
    options = parser.parse_args()
    try:
        code, report = validate(options.workspace.resolve(strict=True), options.paths)
    except (UnavailableError, OSError) as error:
        code, report = (
            3,
            {
                "schema_version": 1,
                "capability": "egolint.diagram-syntax/v1",
                "scope": "upstream-syntax-only",
                "complete": False,
                "source_mutation": False,
                "sources": [],
                "reason": str(error)
                if isinstance(error, UnavailableError)
                else "diagram.workspace-unavailable",
            },
        )
    print(json.dumps(report, separators=(",", ":")))
    return code


if __name__ == "__main__":
    raise SystemExit(main())
