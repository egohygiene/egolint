#!/usr/bin/env python3
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Qualify #47's existing REUSE workflow on authored disposable fixtures only.

This is a development evidence replay, not a consumer header scanner or write
adapter. Providers must be provisioned explicitly. Nothing installs or downloads.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import stat
import subprocess
import tempfile
from typing import Any, NoReturn

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "tests/fixtures/header-workflows"
COPYWRITE_SHA256 = "b381bc90b3530410382e145a42dc64ca7463e1ecae48a5062c40ee4ac5a314a4"


def fail(message: str) -> NoReturn:
    """Reject missing or contradictory qualification evidence."""
    raise ValueError(message)


def sha(contents: bytes) -> str:
    """Hash exact public fixture or provider bytes."""
    return hashlib.sha256(contents).hexdigest()


def snapshot(root: Path) -> dict[str, tuple[str, int]]:
    """Capture regular fixture bytes and modes without Git bookkeeping."""
    return {
        path.relative_to(root).as_posix(): (
            sha(path.read_bytes()),
            stat.S_IMODE(path.stat().st_mode),
        )
        for path in sorted(root.rglob("*"))
        if path.is_file() and ".git" not in path.relative_to(root).parts
    }


def run(argv: list[str], root: Path, *, expected: int | None = 0) -> subprocess.CompletedProcess:
    """Run fixed fixture arguments, with no caller Git configuration or credentials."""
    environment = {
        "PATH": os.defpath,
        "HOME": str(root),
        "GIT_CONFIG_NOSYSTEM": "1",
        "GIT_CONFIG_GLOBAL": os.devnull,
        "GIT_OPTIONAL_LOCKS": "0",
        "GIT_AUTHOR_DATE": "2018-01-01T00:00:00Z",
        "GIT_COMMITTER_DATE": "2018-01-01T00:00:00Z",
    }
    result = subprocess.run(  # noqa: S603 - Fixed argv on disposable authored fixtures.
        argv, cwd=root, env=environment, capture_output=True, check=False, timeout=30
    )
    if len(result.stdout) + len(result.stderr) > 2 * 1024 * 1024:
        fail("Fixture provider output exceeded qualification budget")
    if expected is not None and result.returncode != expected:
        fail(f"Unexpected provider exit {result.returncode}; expected {expected}")
    return result


def git(root: Path, arguments: list[str], *, expected: int = 0) -> subprocess.CompletedProcess:
    """Use only disposable fixture Git, without consumer hooks or external diff."""
    return run(
        [
            "git",
            "-c",
            "core.hooksPath=" + os.devnull,
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.filemode=true",
            "-c",
            "user.name=Synthetic Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            *arguments,
        ],
        root,
        expected=expected,
    )


def write(root: Path, path: str, content: bytes) -> None:
    """Materialize an authored fixture in a disposable directory."""
    target = root / path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(content)


def annotate(provider: Path, root: Path, target: str, policy: dict, *, sidecar: bool) -> None:
    """Declare owner, complete year range and license explicitly; never infer any."""
    if not all(policy.get(key) for key in ("copyright_holder", "year", "license")):
        fail("Explicit holder, years and license are required before annotation")
    relative = Path(target)
    if relative.is_absolute() or ".." in relative.parts:
        fail("Qualification annotation must stay inside its disposable root")
    current = root
    for part in relative.parts:
        current /= part
        if current.is_symlink():
            fail("Qualification will not annotate a symlink")
    args = [
        str(provider),
        "--root",
        str(root),
        "annotate",
        "--copyright",
        policy["copyright_holder"],
        "--year",
        policy["year"],
        "--license",
        policy["license"],
    ]
    if sidecar:
        args.append("--force-dot-license")
    run([*args, "--", target], root)


def qualify_reuse_case(provider: Path, root: Path, policy: dict, case: dict) -> dict:
    """Prove one exact annotation, exclusion or unsupported-syntax outcome."""
    target = root / case["target"]
    old = target.read_bytes()
    old_mode = stat.S_IMODE(target.stat().st_mode)
    mode = case["mode"]
    if mode == "excluded":
        return {"case": case["id"], "outcome": "excluded_from_annotation", "unchanged": True}
    if mode == "unsupported":
        failed = run(
            [
                str(provider),
                "--root",
                str(root),
                "annotate",
                "--copyright",
                policy["copyright_holder"],
                "--year",
                policy["year"],
                "--license",
                "MIT",
                "--",
                case["target"],
            ],
            root,
            expected=None,
        )
        if failed.returncode == 0 or target.read_bytes() != old:
            fail("Unsupported syntax was silently rewritten")
        return {
            "case": case["id"],
            "outcome": "unsupported_unchanged",
            "provider_exit": failed.returncode,
        }
    annotate(provider, root, case["target"], policy, sidecar=mode == "sidecar")
    annotated = target.read_bytes()
    notice = (root / (case["target"] + ".license")).read_bytes() if mode == "sidecar" else annotated
    expected = f"SPDX-FileCopyrightText: {policy['year']} {policy['copyright_holder']}".encode()
    if expected not in notice or b"SPDX-License-Identifier: MIT" not in notice:
        fail("Explicit declared metadata did not survive annotation")
    if mode == "sidecar" and annotated != old:
        fail("Sidecar annotation altered original bytes")
    body = b'VALUE = "preserve notice"\n' if case["id"] == "multiowner" else old
    if case["id"] == "shebang":
        body = old.split(b"\n", 1)[1]
    if mode == "inline" and body not in annotated:
        fail("Inline annotation altered the authored source body")
    if case["id"] == "shebang" and not annotated.startswith(b"#!/bin/sh\n"):
        fail("Annotation displaced the executable shebang")
    if case["id"] == "multiowner" and b"2014-2018 Historical Synthetic Owner" not in notice:
        fail("Annotation lost the historical second owner")
    if stat.S_IMODE(target.stat().st_mode) != old_mode:
        fail("Annotation changed executable mode")
    stable = snapshot(root)
    annotate(provider, root, case["target"], policy, sidecar=mode == "sidecar")
    if snapshot(root) != stable:
        fail("Repeated explicit annotation was not idempotent")
    run([str(provider), "--root", str(root), "lint-file", "--", case["target"]], root)
    return {
        "case": case["id"],
        "outcome": "compliant",
        "mode": mode,
        "idempotent": True,
        "original_bytes_preserved": mode == "sidecar",
        "mode_preserved": True,
    }


def check_rejected_selections(provider: Path, root: Path, temporary: Path, policy: dict) -> None:
    """Refuse absent rights declarations and symlink writes before provider launch."""
    for missing in ("copyright_holder", "year", "license"):
        incomplete = dict(policy)
        incomplete.pop(missing)
        try:
            annotate(provider, root, "plain.py", incomplete, sidecar=False)
        except ValueError:
            pass
        else:
            fail("Missing explicit rights metadata reached annotation")
    sentinel = temporary / "outside.py"
    sentinel.write_bytes(b"outside sentinel must stay untouched\n")
    (root / "symlink.py").symlink_to(sentinel)
    try:
        annotate(provider, root, "symlink.py", policy, sidecar=False)
    except ValueError:
        pass
    else:
        fail("Symlink input reached annotation")
    (root / "symlink.py").unlink()
    if sentinel.read_bytes() != b"outside sentinel must stay untouched\n":
        fail("Symlink refusal altered the external fixture")


def check_rollback(root: Path, temporary: Path, original: dict) -> dict:
    """Reverse the actual generated patch and restore explicitly captured permissions."""
    # Preview is an ordinary full-index Git patch from a disposable committed base.
    new_files = [name for name in snapshot(root) if name not in original]
    if new_files:
        git(root, ["add", "--intent-to-add", "--", *new_files])
    patch = git(
        root, ["diff", "--binary", "--full-index", "--no-ext-diff", "--no-textconv", "HEAD"]
    ).stdout
    if not patch:
        fail("Qualification generated no reviewable patch")
    patch_path = temporary / "preview.patch"
    patch_path.write_bytes(patch)
    git(root, ["apply", "--reverse", "--check", str(patch_path)])
    git(root, ["apply", "--reverse", str(patch_path)])
    # Git represents executable bits, not every POSIX permission. A restrictive
    # umask may recreate 0755 as 0700; restore the explicitly saved mode inventory.
    reversed_files = snapshot(root)
    if set(reversed_files) != set(original) or any(
        reversed_files[name][0] != record[0]
        or bool(reversed_files[name][1] & 0o111) != bool(record[1] & 0o111)
        for name, record in original.items()
    ):
        fail("Reverse patch failed to restore bytes or executable bits")
    for name, record in original.items():
        (root / name).chmod(record[1])
    if snapshot(root) != original:
        after = snapshot(root)
        difference = [
            name for name in set(after) | set(original) if after.get(name) != original.get(name)
        ]
        detail = {
            name: {"before": original.get(name), "after": after.get(name)} for name in difference
        }
        fail(f"Reverse patch failed to restore fixture bytes and modes: {detail}")
    return {
        "case": "preview_rollback",
        "outcome": "exact_bytes_and_modes_restored",
        "patch_sha256": sha(patch),
        "mode_restoration": "explicit_saved_posix_modes_after_git_reverse_patch",
    }


def qualify_reuse(provider: Path, temporary: Path) -> list[dict[str, Any]]:
    """Exercise explicit annotations, immutable exclusions, portability data and rollback."""
    policy = json.loads((FIXTURES / "cases.json").read_text(encoding="utf-8"))
    if policy["schema_version"] != 1 or not all(
        policy[key] for key in ("copyright_holder", "year", "license")
    ):
        fail("Qualification requires explicit fixture ownership, years and license")
    root = temporary / "reuse"
    root.mkdir()
    write(root, "LICENSES/MIT.txt", (ROOT / "LICENSES/MIT.txt").read_bytes())
    for case in policy["cases"]:
        write(root, case["target"], (FIXTURES / case["source"]).read_bytes())
    write(
        root,
        "REUSE.toml",
        b'version = 1\n[[annotations]]\npath = ["REUSE.toml", "unknown.opaque", "generated/**", "fixtures/**", "example.lock"]\nSPDX-FileCopyrightText = "2020-2022 Declared Metadata Owner"\nSPDX-License-Identifier = "MIT"\n',
    )
    (root / "script.sh").chmod(0o755)
    git(root, ["init", "--quiet"])
    git(root, ["add", "."])
    git(root, ["commit", "--quiet", "-m", "synthetic initial fixture"])
    original = snapshot(root)
    check_rejected_selections(provider, root, temporary, policy)
    before = run([str(provider), "--root", str(root), "lint", "--json"], root, expected=1)
    json.loads(before.stdout)
    if snapshot(root) != original:
        fail("Read-only REUSE lint altered source bytes or modes")
    results: list[dict[str, Any]] = []
    results = [qualify_reuse_case(provider, root, policy, case) for case in policy["cases"]]
    results.append(
        {
            "case": "hostile_selection",
            "outcome": "missing_rights_and_symlink_refused_before_annotation",
        }
    )
    compliant = run([str(provider), "--root", str(root), "lint", "--json"], root)
    json.loads(compliant.stdout)
    results.append(
        {"case": "reuse_repository_lint", "outcome": "compliant_with_explicit_side_metadata"}
    )
    # A copy or rename carries the original notices; no holder/year is inferred.
    annotated = (root / "plain.py").read_bytes()
    (root / "plain.py").rename(root / "renamed.py")
    shutil.copyfile(root / "renamed.py", root / "copied.py")
    for name in ["renamed.py", "copied.py"]:
        run([str(provider), "--root", str(root), "lint-file", "--", name], root)
        if (root / name).read_bytes() != annotated:
            fail("Read-only lint changed copied or renamed notices")
    (root / "copied.py").unlink()
    (root / "renamed.py").rename(root / "plain.py")
    results.append({"case": "rename_and_copy", "outcome": "notices_preserved_without_inference"})
    results.append(check_rollback(root, temporary, original))
    return results


def qualify_copywrite(provider: Path, temporary: Path) -> list[dict[str, Any]]:
    """Observe actual plan/default write behavior without touching a consumer project."""
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        fail("Copywrite executable qualification covers Linux x86_64 only")
    if sha(provider.read_bytes()) != COPYWRITE_SHA256:
        fail("Copywrite executable does not match the evaluated release")
    root = temporary / "copywrite"
    root.mkdir()
    write(
        root,
        ".copywrite.hcl",
        b'schema_version = 1\nproject {\n license = "MIT"\n header_ignore = ["vendor/**", "generated/**"]\n}\n',
    )
    write(root, "plain.py", b'print("synthetic fixture")\n')
    write(
        root,
        "vendor/imported.py",
        b'# Copyright 2015 Imported Synthetic Owner\n# SPDX-License-Identifier: MIT\nprint("vendor")\n',
    )
    write(
        root,
        "generated/output.go",
        b"// Code generated by fixture; DO NOT EDIT.\npackage fixture\n",
    )
    git(root, ["init", "--quiet"])
    git(root, ["add", "."])
    git(root, ["commit", "--quiet", "-m", "synthetic 2018 fixture"])
    original = snapshot(root)
    run([str(provider), "headers", "--plan"], root, expected=1)
    if snapshot(root) != original:
        fail("Copywrite plan mutated the fixture")
    run([str(provider), "headers"], root)
    updated = snapshot(root)
    changed = sorted(name for name in updated if updated[name] != original.get(name))
    content = (root / "plain.py").read_text(encoding="utf-8")
    if changed != ["plain.py"] or "Copyright IBM Corp. 2018" not in content:
        fail("Copywrite default holder/Git-year observation no longer matches")
    return [
        {"case": "copywrite_plan", "outcome": "missing_header_exit_1_without_mutation"},
        {
            "case": "copywrite_default_write",
            "outcome": "default_holder_and_git_year_inserted",
            "copyright_lines": [line for line in content.splitlines() if "Copyright" in line],
            "changed": changed,
        },
        {"case": "copywrite_configured_exclusions", "outcome": "vendor_and_generated_unchanged"},
    ]


def main() -> int:
    """Require both actual providers and an explicit receipt destination."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reuse", required=True, type=Path)
    parser.add_argument("--copywrite", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    arguments = parser.parse_args()
    reuse = arguments.reuse.resolve(strict=True)
    copywrite = arguments.copywrite.resolve(strict=True)
    fixture_before = snapshot(FIXTURES)
    with tempfile.TemporaryDirectory(prefix="egolint-header-qualification-") as temporary:
        root = Path(temporary)
        reuse_version = run([str(reuse), "--version"], root).stdout.decode()
        copywrite_version = run([str(copywrite), "--version"], root).stdout.decode().strip()
        if (
            reuse_version.splitlines()[0] != "reuse, version 6.2.0"
            or copywrite_version != "copywrite version 0.25.3-b3e6599"
        ):
            fail("Provision the exact evaluated providers separately")
        results = qualify_reuse(reuse, root) + qualify_copywrite(copywrite, root)
    if snapshot(FIXTURES) != fixture_before:
        fail("Qualification altered repository source fixtures")
    receipt = {
        "schema_version": 1,
        "issue": "egohygiene/egolint#47",
        "host": "linux_x86_64",
        "reuse_version": "6.2.0",
        "copywrite_version": "0.25.3",
        "copywrite_sha256": COPYWRITE_SHA256,
        "decision": "reject_copywrite_retain_explicit_reuse_workflow",
        "fixtures": {
            name: {"sha256": record[0], "executable": bool(record[1] & 0o111)}
            for name, record in fixture_before.items()
        },
        "qualifier_sha256": sha(Path(__file__).read_bytes()),
        "checks": results,
        "source_fixtures_unchanged": True,
        "consumer_files_mutated": False,
        "platform_limitations": [
            "Actual execution Linux x86_64 only; CRLF and portable filename cases are data fixtures, not macOS/Windows execution."
        ],
    }
    arguments.output.parent.mkdir(parents=True, exist_ok=True)
    arguments.output.write_text(
        json.dumps(receipt, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(f"Qualified {len(results)} actual-provider controls; consumer files untouched")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
