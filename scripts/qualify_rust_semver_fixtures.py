#!/usr/bin/env python3
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Verify authored SemVer fixtures, or explicitly regenerate with provisioned Rust.

Generation is a development-only operation. This script installs nothing, runs
no Cargo commands, and is never called by the SemVer adapter.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib
from typing import Any, NoReturn

FIXTURES = Path(__file__).resolve().parents[1] / "tests/fixtures/rust-semver"
VERSION = "1.97.1"
COMMIT = "8bab26f4f68e0e26f0bb7960be334d5b520ea452"
HOST = "x86_64-unknown-linux-gnu"
FORMAT = 57
GENERIC_SYSROOT = Path("/tmp/egolint-qualified-rust-1.97.1")  # noqa: S108 - Validated existing-toolchain symlink, not a writable payload.
NAMES = {"baseline", "nonbreaking", "breaking", "major", "prerelease", "worsened"}


def reject(message: str) -> NoReturn:
    """Reject an invalid fixture or explicitly requested generation boundary."""
    raise ValueError(message)


def digest(path: Path) -> str:
    """Hash exact regular fixture bytes without following a fixture symlink."""
    if path.is_symlink() or not path.is_file():
        reject(f"Expected regular fixture file: {path.name}")
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(fixtures: Path) -> list[dict[str, Any]]:
    """Verify recorded source, manifest and rustdoc identities before any writes."""
    receipt = json.loads((fixtures / "qualification.json").read_text(encoding="utf-8"))
    records = receipt["fixtures"]
    if (
        receipt["toolchain"] != VERSION
        or receipt["rustdoc_commit"] != COMMIT
        or receipt["rustdoc_host"] != HOST
        or len(records) != len(NAMES)
        or {record["name"] for record in records} != NAMES
    ):
        reject("Fixture receipt must describe exactly the qualified Rust tuple and cases")
    for record in records:
        root = fixtures / record["name"]
        for name, key in [
            ("lib.rs.fixture", "source_sha256"),
            ("Cargo.toml.fixture", "manifest_sha256"),
            ("rustdoc.json", "rustdoc_sha256"),
        ]:
            if digest(root / name) != record[key]:
                reject(f"Fixture hash mismatch: {record['name']}/{name}")
        document = json.loads((root / "rustdoc.json").read_text(encoding="utf-8"))
        spans = sorted(
            {item["span"]["filename"] for item in document["index"].values() if item.get("span")}
        )
        if (
            document["format_version"] != FORMAT
            or record["format_version"] != FORMAT
            or spans != ["src/lib.rs"]
            or record["span_filenames"] != spans
        ):
            reject("Expected format57 with workspace-relative src/lib.rs spans")
        manifest = tomllib.loads((root / "Cargo.toml.fixture").read_text(encoding="utf-8"))
        if manifest["package"]["version"] != record["version"]:
            reject("Fixture manifest version differs from receipt")
    return records


def command(argv: list[str], *, cwd: Path | None = None, bootstrap: bool = False) -> str:
    """Run a provisioned compiler directly with a bounded, explicit environment."""
    environment = dict(os.environ)
    for name in [
        "RUSTC_BOOTSTRAP",
        "RUSTFLAGS",
        "RUSTDOCFLAGS",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
    ]:
        environment.pop(name, None)
    environment["CARGO_NET_OFFLINE"] = "true"
    if bootstrap:
        environment["RUSTC_BOOTSTRAP"] = "1"
    result = subprocess.run(  # noqa: S603 - Validated provisioned compiler, fixed fixture arguments.
        argv, cwd=cwd, env=environment, capture_output=True, text=True, check=False, timeout=60
    )
    if result.returncode:
        reject(f"Qualified compiler failed ({result.returncode}): {result.stderr[:2000]}")
    return result.stdout


def toolchain(root: Path) -> tuple[Path, str]:
    """Require the already installed exact compiler, rustdoc commit and host."""
    for name in ["rustc", "rustdoc"]:
        binary = root / "bin" / name
        if not binary.is_file():
            reject("Provision exact Rust1.97.1 separately; this script never installs tools")
        details = command([str(binary), "--version", "--verbose"])
        fields = dict(line.split(": ", 1) for line in details.splitlines() if ": " in line)
        if (fields.get("release"), fields.get("commit-hash"), fields.get("host")) != (
            VERSION,
            COMMIT,
            HOST,
        ):
            reject("Generation requires exact Rust1.97.1 commit and Linuxx86_64 host")
    observed_sysroot = Path(
        command([str(root / "bin/rustc"), "--print", "sysroot"]).strip()
    ).resolve()
    if observed_sysroot != root:
        reject("Compiler sysroot does not match the explicitly provisioned toolchain root")
    return root / "bin/rustdoc", digest(root / "bin/rustdoc")


def generate(
    fixtures: Path, records: list[dict[str, Any]], root: Path, output: Path
) -> dict[str, Any]:
    """Regenerate into a fresh destination and compare every committed JSON hash."""
    if output.exists() or output.is_relative_to(fixtures) or fixtures.is_relative_to(output):
        reject("Output must be a new directory outside the source fixture tree")
    rustdoc, binary_hash = toolchain(root)
    if not GENERIC_SYSROOT.exists() and not GENERIC_SYSROOT.is_symlink():
        GENERIC_SYSROOT.symlink_to(root, target_is_directory=True)
    if not GENERIC_SYSROOT.is_symlink() or GENERIC_SYSROOT.resolve(strict=True) != root:
        reject("Generic qualification sysroot already has a different target; refusing replacement")
    report: dict[str, Any] = {
        "toolchain": VERSION,
        "commit": COMMIT,
        "host": HOST,
        "rustdoc_binary_sha256": binary_hash,
        "format_version": FORMAT,
        "fixtures": [],
    }
    with tempfile.TemporaryDirectory(prefix="egolint-semver-generation-") as temporary:
        stage = Path(temporary)
        for record in records:
            case = stage / record["name"]
            (case / "src").mkdir(parents=True)
            shutil.copyfile(fixtures / record["name"] / "lib.rs.fixture", case / "src/lib.rs")
            shutil.copyfile(fixtures / record["name"] / "Cargo.toml.fixture", case / "Cargo.toml")
            manifest = tomllib.loads((case / "Cargo.toml").read_text(encoding="utf-8"))
            package = manifest["package"]
            argv = [
                str(rustdoc),
                "--sysroot",
                str(GENERIC_SYSROOT),
                "--crate-name",
                package["name"],
                "--crate-type",
                "lib",
                "--edition",
                package["edition"],
                "--crate-version",
                package["version"],
                "-Z",
                "unstable-options",
                "--output-format",
                "json",
                "-o",
                "rustdoc",
                "src/lib.rs",
            ]
            command(argv, cwd=case, bootstrap=True)
            generated = case / "rustdoc" / (package["name"] + ".json")
            observed = digest(generated)
            if observed != record["rustdoc_sha256"]:
                reject(f"Generated JSON differs from committed receipt: {record['name']}")
            report["fixtures"].append(
                {"name": record["name"], "rustdoc_sha256": observed, "matches_committed": True}
            )
        output.mkdir(parents=True)
        for record in records:
            target = output / record["name"]
            target.mkdir()
            shutil.copyfile(
                stage / record["name"] / "rustdoc/semver_fixture.json", target / "rustdoc.json"
            )
        (output / "generation.json").write_text(
            json.dumps(report, indent=2) + "\n", encoding="utf-8"
        )
    return report


def main() -> int:
    """Default to read-only receipt verification; require all generation opt-ins."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fixtures", type=Path, default=FIXTURES)
    parser.add_argument("--generate", action="store_true")
    parser.add_argument(
        "--allow-bootstrap",
        action="store_true",
        help="Explicitly allow RUSTC_BOOTSTRAP=1 for trusted fixture generation only",
    )
    parser.add_argument(
        "--toolchain-root",
        type=Path,
        help="Already provisioned Rust1.97.1 Linuxx86_64 sysroot; no installation",
    )
    parser.add_argument(
        "--output-directory",
        type=Path,
        help="New external directory; committed fixtures are never overwritten",
    )
    options = parser.parse_args()
    try:
        if options.generate and not (
            options.allow_bootstrap and options.toolchain_root and options.output_directory
        ):
            reject("Generation requires --allow-bootstrap, --toolchain-root and --output-directory")
        if not options.generate and (
            options.allow_bootstrap or options.toolchain_root or options.output_directory
        ):
            reject("Generation options require explicit --generate")
        fixtures = options.fixtures.resolve(strict=True)
        records = verify(fixtures)
        result = (
            generate(
                fixtures,
                records,
                options.toolchain_root.resolve(strict=True),
                options.output_directory.resolve(),
            )
            if options.generate
            else {"verified": len(records), "format_version": FORMAT, "source_mutation": False}
        )
    except (ValueError, KeyError, TypeError, OSError, subprocess.SubprocessError) as error:
        print(f"Fixture qualification failed: {error}", file=sys.stderr)
        return 1
    print(json.dumps(result, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
