#!/usr/bin/env python3
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Replay small #54 provider controls without installing or adopting a tool."""

from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import platform
import shutil
import subprocess  # nosec B404
import tempfile
import time
from typing import NoReturn


def invalid(message: str) -> NoReturn:
    """Stop a replay whose exact provider or expected observation does not match."""
    raise ValueError(message)


def sha256(contents: bytes) -> str:
    """Bind the selected executable and observed output to exact bytes."""
    return hashlib.sha256(contents).hexdigest()


def snapshot(root: Path) -> dict[str, str]:
    """Inventory fixture contents before and after a read-only provider run."""
    return {
        path.relative_to(root).as_posix(): sha256(path.read_bytes())
        for path in sorted(root.rglob("*"))
        if path.is_file()
    }


def run_case(provider: Path, case: str, root: Path, trace: Path | None) -> dict:
    """Exercise known used, unused and explicitly ignored dependency cases."""
    workspace = root / case
    dependency = workspace / "dependency"
    consumer = workspace / "consumer"
    for directory in (dependency, consumer):
        (directory / "src").mkdir(parents=True)
    (dependency / "Cargo.toml").write_text(
        '[package]\nname = "audit-dependency"\nversion = "0.1.0"\nedition = "2021"\n',
        encoding="utf-8",
    )
    (dependency / "src/lib.rs").write_text("pub fn answer() -> u8 { 42 }\n", encoding="utf-8")
    manifest = (
        '[package]\nname = "audit-consumer"\nversion = "0.1.0"\nedition = "2021"\n'
        '[dependencies]\naudit-dependency = { path = "../dependency" }\n'
    )
    if case == "reviewed-ignore":
        manifest += '[package.metadata.cargo-machete]\nignored = ["audit-dependency"]\n'
    (consumer / "Cargo.toml").write_text(manifest, encoding="utf-8")
    contents = (
        "pub fn answer() -> u8 { audit_dependency::answer() }\n"
        if case == "used-dependency"
        else "pub fn answer() -> u8 { 42 }\n"
    )
    (consumer / "src/lib.rs").write_text(contents, encoding="utf-8")
    before = snapshot(workspace)
    argv = [str(provider), "--json", str(consumer)]
    trace_path = root / f"{case}.network.trace"
    if trace is not None:
        argv = [
            str(trace),
            "-f",
            "-qq",
            "-e",
            "trace=network",
            "-o",
            str(trace_path),
            *argv,
        ]
    started = time.perf_counter()
    result = subprocess.run(  # noqa: S603 -- Explicit provider selected and hashed by the caller.
        argv, capture_output=True, check=False, timeout=15, cwd=workspace
    )
    elapsed_ms = round((time.perf_counter() - started) * 1000, 3)
    expected_exit = 1 if case == "unused-dependency" else 0
    if result.returncode != expected_exit:
        invalid(f"{case}: expected exit {expected_exit}, got {result.returncode}")
    data = json.loads(result.stdout)
    crates = data.get("crates", [])
    unused = sorted(item for crate in crates for item in crate.get("unused", []))
    expected_unused = ["audit-dependency"] if case == "unused-dependency" else []
    if unused != expected_unused:
        invalid(f"{case}: unexpected dependency evidence")
    after = snapshot(workspace)
    if before != after:
        invalid(f"{case}: provider changed fixture contents")
    network_trace = trace_path.read_text(encoding="utf-8") if trace is not None else None
    network_calls = (
        len([line for line in network_trace.splitlines() if "(" in line])
        if network_trace is not None
        else None
    )
    return {
        "id": case,
        "process_exit": result.returncode,
        "unused_dependencies": unused,
        "fixture_file_count": len(before),
        "fixture_contents_unchanged": True,
        "lockfile_created": (consumer / "Cargo.lock").exists(),
        "elapsed_ms": elapsed_ms,
        "network_syscalls_observed": network_calls,
        "stdout_sha256": sha256(result.stdout),
        "stderr_sha256": sha256(result.stderr),
    }


def main() -> None:
    """Print a finite public-safe receipt; callers choose where to retain it."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cargo-machete", required=True, type=Path)
    parser.add_argument("--provider-sha256", required=True)
    arguments = parser.parse_args()
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        invalid("this audit replay qualifies only Linux x86_64")
    provider = arguments.cargo_machete.resolve(strict=True)
    provider_bytes = provider.read_bytes()
    if sha256(provider_bytes) != arguments.provider_sha256:
        invalid("provider executable digest differs from the selected reviewed input")
    version = (
        subprocess.run(  # noqa: S603 -- Exact caller-selected, digest-verified executable.
            [str(provider), "--version"], capture_output=True, check=True, timeout=5
        )
        .stdout.decode()
        .strip()
    )
    if version != "0.10.1":
        invalid("this audit receipt only qualifies cargo-machete 0.10.1")
    trace = shutil.which("strace")
    with tempfile.TemporaryDirectory(prefix="egolint-gap-audit-") as directory:
        cases = [
            run_case(provider, case, Path(directory), Path(trace) if trace else None)
            for case in ("used-dependency", "unused-dependency", "reviewed-ignore")
        ]
    print(
        json.dumps(
            {
                "schema_version": 1,
                "provider": "cargo-machete",
                "version": "0.10.1",
                "executable_sha256": sha256(provider_bytes),
                "executable_bytes": len(provider_bytes),
                "probe_source_sha256": sha256(Path(__file__).read_bytes()),
                "platform": "linux/amd64",
                "invocation": ["cargo-machete", "--json", "<synthetic-consumer>"],
                "network_observation": "strace network syscalls" if trace else "not instrumented",
                "network_isolation": "not established by this probe",
                "cases": cases,
                "limits": [
                    "Three small path-dependency fixtures; not broad precision or scaling proof.",
                    "No --with-metadata, build, fix, registry baseline or consumer code execution.",
                    "Observed network absence is distinct from enforced network isolation.",
                    "No image, non-Linux, release or adoption qualification.",
                ],
            },
            indent=2,
        )
    )


if __name__ == "__main__":
    main()
