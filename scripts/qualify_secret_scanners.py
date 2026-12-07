#!/usr/bin/env python3
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Compare pinned scanners on authored temporary data; never scan a user repository."""

from __future__ import annotations

import argparse
import ctypes
import errno
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess  # nosec B404
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
CASES = tuple(
    json.loads((ROOT / "tests/fixtures/secret-scanners/cases.v1.json").read_text())["cases"]
)
NETWORK_SYSCALLS = (41, 42, 43, 44, 45, 46, 47, 49, 50, 51, 52, 53, 54, 55, 288, 299, 307)


def deny_network() -> None:
    """Linux x86_64 qualification only: deny network syscalls in this child and descendants."""

    class Filter(ctypes.Structure):
        _fields_ = [
            ("code", ctypes.c_ushort),
            ("jt", ctypes.c_ubyte),
            ("jf", ctypes.c_ubyte),
            ("k", ctypes.c_uint32),
        ]

    class Program(ctypes.Structure):
        _fields_ = [("len", ctypes.c_ushort), ("filter", ctypes.POINTER(Filter))]

    # Architecture guard, native syscall numbers, then explicit allow for everything else.
    instructions = [
        (0x20, 0, 0, 4),
        (0x15, 1, 0, 0xC000003E),
        (0x06, 0, 0, 0x80000000),
        (0x20, 0, 0, 0),
    ]
    for syscall in NETWORK_SYSCALLS:
        instructions.extend([(0x15, 0, 1, syscall), (0x06, 0, 0, 0x00050000 | errno.EPERM)])
    instructions.append((0x06, 0, 0, 0x7FFF0000))
    filters = (Filter * len(instructions))(*(Filter(*entry) for entry in instructions))
    program = Program(len(instructions), filters)
    libc = ctypes.CDLL(None, use_errno=True)
    if libc.prctl(38, 1, 0, 0, 0) != 0 or libc.prctl(22, 2, ctypes.byref(program), 0, 0) != 0:
        raise OSError(ctypes.get_errno(), "qualification network-denial filter unavailable")


def sha(contents: bytes) -> str:
    return hashlib.sha256(contents).hexdigest()


def fixture(root: Path, case: str) -> str:
    """Use a deterministic invented format match, never a valid credential."""
    synthetic = "ghp_" + sha(b"EgoLint issue52 authored noncredential")[:36]
    text = {
        "placeholder": 'github_token = "REPLACE_WITH_RUNTIME_CREDENTIAL"\n',
        "false-positive": 'documented_pattern = "ghp_[A-Za-z0-9]{36}"\n',
    }.get(case, f'github_token = "{synthetic}"\n')
    target = root / {"lockfile": "pnpm-lock.yaml", "nested-test": "tests/authored/token.txt"}.get(
        case, "token.txt"
    )
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(text, encoding="utf-8")
    git = ["git", "-C", str(root)]
    subprocess.run([*git, "init", "--quiet"], check=True, capture_output=True)  # noqa: S603 -- Fixed trusted fixture setup.
    subprocess.run([*git, "add", "."], check=True, capture_output=True)  # noqa: S603 -- Authored temporary fixture only.
    commit = [
        *git,
        "-c",
        "user.name=EgoLint fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "--quiet",
        "-m",
    ]
    subprocess.run(  # noqa: S603 -- Authored temporary metadata; no user source.
        [*commit, "synthetic fixture " + (synthetic if case == "history" else case)],
        check=True,
        capture_output=True,
    )
    if case == "history":
        target.write_text("credential removed\n", encoding="utf-8")
        subprocess.run([*git, "add", "."], check=True, capture_output=True)  # noqa: S603 -- Authored temporary fixture only.
        subprocess.run([*commit, "remove synthetic credential"], check=True, capture_output=True)  # noqa: S603 -- Authored temporary fixture only.
    return synthetic


def inventory(root: Path) -> dict[str, str]:
    return {
        str(p.relative_to(root)): sha(p.read_bytes())
        for p in sorted(root.rglob("*"))
        if p.is_file()
    }


def invoke(
    command: list[str], cwd: Path, private: Path, environment: dict[str, str]
) -> tuple[subprocess.CompletedProcess[bytes], int, int]:
    """Trace authored probes under a qualification-only inherited network syscall denial."""
    trace = private / "trace.log"
    started = time.monotonic_ns()
    result = subprocess.run(  # noqa: S603 -- Explicit provider argv; no shell, authored fixtures only.
        [shutil.which("strace"), "-f", "-qq", "-e", "trace=network", "-o", str(trace), *command],
        cwd=cwd,
        env=environment,
        capture_output=True,
        timeout=40,
        check=False,
        preexec_fn=deny_network,
    )
    elapsed = (time.monotonic_ns() - started) // 1_000_000
    calls = [
        line
        for line in trace.read_text(encoding="utf-8").splitlines()
        if re.search(r"\b[a-z][a-z0-9_]*\(", line)
    ]
    if any("EPERM" not in line for line in calls):
        message = "a network syscall was not denied by the qualification filter"
        raise ValueError(message)
    network = len(calls)
    return result, elapsed, network


def probe(tools: Path, secretlint: Path, secretlint_config: Path) -> dict[str, object]:  # noqa: PLR0912 -- Four independent pinned provider protocols are compared explicitly.
    """Retain counts and hashes; never retain captured provider payloads."""
    pins = json.loads((ROOT / ".config/security/betterleaks/comparison.v1.json").read_text())
    binaries = {
        "betterleaks": tools / "betterleaks-1.7.3",
        "gitleaks": tools / "gitleaks",
        "trufflehog": tools / "trufflehog-3.96.0",
        "secretlint": secretlint,
    }
    for name, path in binaries.items():
        if (
            name != "secretlint"
            and sha(path.read_bytes()) != pins["providers"][name]["binary_sha256"]
        ):
            message = "provider executable does not match the reviewed comparison pin"
            raise ValueError(message)
    observations = []
    for case in CASES:
        for provider, executable in binaries.items():
            if case == "history" and provider == "secretlint":
                observations.append(
                    {
                        "case": case,
                        "provider": provider,
                        "status": "not-applicable",
                        "reason": "File-context provider has no Git-history backend.",
                    }
                )
                continue
            with tempfile.TemporaryDirectory(prefix="egolint-secret-qualification-") as temporary:
                private = Path(temporary)
                source = private / "consumer"
                source.mkdir()
                synthetic = fixture(source, case)
                before = inventory(source)
                report = private / "raw.json"
                mode = "git" if case == "history" else "dir"
                if provider == "betterleaks":
                    command = [
                        str(executable),
                        mode,
                        str(source),
                        "--config",
                        str(ROOT / ".config/security/betterleaks/.betterleaks.toml"),
                        "--validation=false",
                        "--redact=100",
                        "--no-banner",
                        "--timeout=30",
                        "--report-format=json",
                        "--report-path",
                        str(report),
                    ]
                elif provider == "gitleaks":
                    command = [
                        str(executable),
                        mode,
                        str(source),
                        "--redact=100",
                        "--no-banner",
                        "--report-format=json",
                        "--report-path",
                        str(report),
                    ]
                elif provider == "trufflehog":
                    command = [
                        str(executable),
                        "git" if mode == "git" else "filesystem",
                        source.as_uri() if mode == "git" else str(source),
                        "--no-verification",
                        "--no-update",
                        "--json",
                        "--fail",
                        "--fail-on-scan-errors",
                        "--concurrency=2",
                    ]
                else:
                    command = [
                        str(executable),
                        "--secretlintrc",
                        str(secretlint_config),
                        "--no-gitignore",
                        "--no-glob",
                        "--no-color",
                        "--format=json",
                        str(
                            source
                            / {
                                "lockfile": "pnpm-lock.yaml",
                                "nested-test": "tests/authored/token.txt",
                            }.get(case, "token.txt")
                        ),
                    ]
                environment = {
                    "PATH": os.environ["PATH"],
                    "HOME": str(private),
                    "CI": "true",
                    "NO_COLOR": "1",
                    "GIT_CONFIG_NOSYSTEM": "1",
                    "GIT_CONFIG_GLOBAL": "/dev/null",
                    "GIT_OPTIONAL_LOCKS": "0",
                }
                result, elapsed, network = invoke(command, source, private, environment)
                raw = report.read_bytes() if report.exists() else result.stdout
                if provider in {"betterleaks", "gitleaks"}:
                    findings = json.loads(raw)
                    count = len(findings or [])
                elif provider == "trufflehog":
                    count = len([json.loads(line) for line in raw.splitlines() if line.strip()])
                else:
                    count = sum(len(file["messages"]) for file in json.loads(raw))
                if before != inventory(source):
                    message = "scanner changed the authored source or Git inventory"
                    raise ValueError(message)
                observations.append(
                    {
                        "case": case,
                        "provider": provider,
                        "status": "completed",
                        "exit_code": result.returncode,
                        "findings": count,
                        "duration_ms": elapsed,
                        "denied_network_syscalls": network,
                        "successful_network_syscalls": 0,
                        "source_and_git_bytes_unchanged": True,
                        "raw_report_contains_synthetic_value": synthetic.encode() in raw,
                        "stdout_contains_synthetic_value": synthetic.encode() in result.stdout,
                        "stderr_contains_synthetic_value": synthetic.encode() in result.stderr,
                        "raw_report_sha256": sha(raw),
                    }
                )
    return {
        "schema_version": 1,
        "scope": "Actual pinned Linux x86_64 tools on authored invented fixtures under an inherited seccomp network-syscall denial; this qualification harness is not the product runtime sandbox.",
        "providers": pins["providers"],
        "observations": observations,
        "limits": [
            "No real credentials or live API verification were used.",
            "History coverage is limited to available fixture commits; shallow clones cannot establish complete history.",
            "Native provider archives/executables are measured; full-image build and image-size delta were not run.",
            "Raw private provider payloads are discarded; only booleans/counts/hashes are retained.",
        ],
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tools", required=True, type=Path)
    parser.add_argument("--secretlint", required=True, type=Path)
    parser.add_argument("--secretlint-config", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        parser.exit(1, "the qualification network-denial filter supports Linux x86_64 only\n")
    if shutil.which("strace") is None:
        parser.exit(1, "strace is required for explicit offline observation\n")
    result = probe(
        args.tools.resolve(), args.secretlint.absolute(), args.secretlint_config.resolve()
    )
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(
        f"Secret scanner comparison: {len(result['observations'])} bounded observations retained."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
