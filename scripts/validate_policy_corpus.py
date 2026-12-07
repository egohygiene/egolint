#!/usr/bin/env python3
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Check the immutable extraction ledger and derive the current policy inventory."""

from __future__ import annotations

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import subprocess  # nosec B404
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from typing import Any, NoReturn

ROOT = Path(__file__).resolve().parents[1]
LEDGER = Path("evidence/policy-corpus/proving-ground.v1.json")
INVENTORY = Path(".config/megalinter/policy-corpus.v1.json")
COMPATIBILITY = {
    "PYTHON_BLACK",
    "PYTHON_FLAKE8",
    "PYTHON_ISORT",
    "JAVASCRIPT_STANDARD",
    "TYPESCRIPT_STANDARD",
    "MARKDOWN_MARKDOWN_TABLE_FORMATTER",
    "CSHARP_DOTNET_FORMAT",
}


def invalid(message: str) -> NoReturn:
    """Reject malformed inventory with a concrete bounded diagnostic."""
    raise ValueError(message)


def digest(contents: bytes) -> str:
    return hashlib.sha256(contents).hexdigest()


def local_path(root: Path, relative: str) -> Path:
    """Reject traversal and symlink aliases in inventory-owned paths."""
    path = PurePosixPath(relative)
    if path.is_absolute() or ".." in path.parts or not path.parts or "\\" in relative:
        invalid(f"unsafe inventory path: {relative}")
    candidate = root
    for part in path.parts:
        candidate = candidate / part
        if candidate.is_symlink():
            invalid(f"symlink in inventory path: {relative}")
    return candidate


def read_json(root: Path, relative: str | Path) -> dict[str, Any]:
    value = json.loads(local_path(root, str(relative)).read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        invalid(f"expected an inventory object: {relative}")
    return value


def git_bytes(repository: Path, *arguments: str) -> bytes:
    """Read immutable objects; never use or repair the source working tree."""
    result = subprocess.run(  # noqa: S603 -- Fixed read-only Git operations; no shell.
        ["git", "-C", str(repository), *arguments],  # noqa: S607 -- Git is the declared runtime.
        check=True,
        capture_output=True,
    )
    return result.stdout


def validate_ledger(root: Path, source: Path | None = None) -> dict[str, Any]:  # noqa: PLR0912 -- Independent closed-record and provenance checks.
    ledger = read_json(root, LEDGER)
    if ledger.get("schema_version") != 1:
        invalid("unsupported extraction-ledger schema")
    revision = ledger["source"]["revision"]
    if not re.fullmatch(r"[a-f0-9]{40}", revision):
        invalid("source provenance requires an immutable Git revision")
    paths = set()
    for entry in ledger["files"]:
        relative = entry["source_path"]
        local_path(root, relative)
        if relative in paths:
            invalid(f"duplicate source provenance: {relative}")
        paths.add(relative)
        if not re.fullmatch(r"[a-f0-9]{40}", entry["source_blob"]):
            invalid(f"invalid source blob: {relative}")
        if not re.fullmatch(r"[a-f0-9]{64}", entry["source_sha256"]):
            invalid(f"invalid source digest: {relative}")
        target = entry["canonical_path"]
        if entry["disposition"] == "excluded-generated":
            if target is not None:
                invalid(f"excluded generated input has a canonical target: {relative}")
        elif entry["disposition"] not in {"adapted", "byte-identical"}:
            invalid(f"unreviewed extraction disposition: {relative}")
        elif not isinstance(target, str) or not local_path(root, target).is_file():
            invalid(f"missing canonical counterpart: {relative}")
        if source is not None:
            contents = git_bytes(source, "show", f"{revision}:{relative}")
            blob = git_bytes(source, "rev-parse", f"{revision}:{relative}").decode().strip()
            if (
                blob != entry["source_blob"]
                or len(contents) != entry["source_bytes"]
                or digest(contents) != entry["source_sha256"]
            ):
                invalid(f"source provenance mismatch: {relative}")
            if target is not None:
                historical = git_bytes(root, "show", f"{ledger['canonical']['revision']}:{target}")
                if digest(historical) != entry["canonical_sha256"]:
                    invalid(f"historical canonical provenance mismatch: {relative}")
    counts = dict(sorted(Counter(e["disposition"] for e in ledger["files"]).items()))
    if ledger["summary"] != {"file_count": len(paths), "dispositions": counts}:
        invalid("extraction summary disagrees with the complete source inventory")
    if source is not None:
        tree = (
            git_bytes(
                source,
                "ls-tree",
                "-r",
                "-z",
                revision,
                "--",
                *ledger["source"]["surfaces"],
            )
            .decode()
            .split("\0")
        )
        objects = {}
        for record in filter(None, tree):
            metadata, name = record.split("\t", 1)
            mode, _, blob = metadata.split()
            objects[name] = (mode, blob)
        if set(objects) != paths:
            invalid("extraction omits or invents source-tree files")
        if any(
            objects[e["source_path"]] != (e["source_mode"], e["source_blob"])
            for e in ledger["files"]
        ):
            invalid("extraction source mode or Git identity mismatch")
    return ledger


def build_inventory(root: Path, ledger: dict[str, Any]) -> dict[str, Any]:
    """Project existing tool owners/defaults; this inventory never executes tools."""
    matrix = read_json(root, ".config/megalinter/tool-matrix.json")
    catalog = read_json(root, ".config/megalinter/v10-catalog.json")
    native = read_json(root, ".config/toolchain/complementary-tools.json")
    tools = []
    for tool in matrix["tools"]:
        selected = any(v == "selected" for v in tool["profiles"].values())
        state = (
            "compatibility-only"
            if tool["id"] in COMPATIBILITY
            else "disabled-deferred"
            if not selected
            else "universal-default"
            if tool["applicability"] == ["complete-repository"]
            else "adaptive-profile-specific"
        )
        tools.append(
            {
                "id": tool["id"],
                "provider": "megalinter",
                "classification": state,
                "owner": tool["owner"],
                "policy_source": tool["policy_source"],
                "configuration": tool["configuration_path"],
                "applicability": tool["applicability"],
                "profiles": tool["profiles"],
                "qualification": "declared-not-executed",
            }
        )
    tools.extend(
        {
            "id": tool["id"],
            "provider": "native-catalog",
            "classification": "native-adapter-only",
            "owner": "egolint",
            "policy_source": ".config/toolchain/complementary-tools.json",
            "configuration": tool.get("configuration_path"),
            "applicability": tool["applicability"],
            "declared_state": tool["state"],
            "qualification": "declared-not-executed",
        }
        for tool in native["tools"]
    )
    tools.extend(
        {
            "id": identifier,
            "provider": "upstream-history",
            "classification": "deprecated",
            "owner": "oxsecurity/megalinter",
            "policy_source": ".config/megalinter/v10-catalog.json",
            "qualification": "removed-not-executable",
        }
        for identifier in catalog["removed_linters"]
    )
    for pin in sorted((root / ".config/toolchain").glob("*.v1.json")):
        provider = read_json(root, pin.relative_to(root))
        if "id" not in provider:
            continue
        tools.append(
            {
                "id": provider["id"],
                "provider": "host-adapter",
                "classification": "native-adapter-only",
                "owner": provider.get("owner", "egolint"),
                "policy_source": pin.relative_to(root).as_posix(),
                "configuration": pin.relative_to(root).as_posix(),
                "version": provider["version"],
                "profiles": provider.get("profiles", []),
                "qualification": "declared-not-executed",
            }
        )
    migrated = {}
    for entry in ledger["files"]:
        if entry["canonical_path"]:
            migrated.setdefault(entry["canonical_path"], []).append(entry["source_path"])
    paths = set()
    for prefix in (".config/lint", ".config/security"):
        paths.update(
            p.relative_to(root).as_posix()
            for p in (root / prefix).rglob("*")
            if p.is_file()
            and "__pycache__" not in p.parts
            and p.suffix not in {".pyc", ".pyo"}
        )
    paths.update(p.relative_to(root).as_posix() for p in root.glob(".mega-linter*.yml"))
    paths.update(
        {
            ".config/dogfood/consumer-exceptions.json",
            "scripts/render_image_profiles.py",
            "scripts/validate_policy_corpus.py",
            "scripts/megalinter.sh",
            "tasks/lint.yml",
            ".markdownlintignore",
            ".config/megalinter/policy.yml",
            ".config/toolchain/complementary-tools.json",
        }
    )
    for optional in (".config/formatters/ownership.v1.json", "egolint.formatters.json"):
        if local_path(root, optional).is_file():
            paths.add(optional)
    paths.update(
        p.relative_to(root).as_posix() for p in (root / ".config/toolchain").glob("*.v1.json")
    )
    if (root / "scripts/install_cargo_machete.py").is_file():
        paths.add("scripts/install_cargo_machete.py")
    assets = []
    for path in sorted(paths):
        content = local_path(root, path).read_bytes()
        assets.append(
            {
                "path": path,
                "sha256": digest(content),
                "owner": "egolint",
                "source_paths": migrated.get(path, []),
                "origin": "proving-ground-adaptation" if path in migrated else "egolint-native",
            }
        )
    return {
        "schema_version": 1,
        "generated_from": [
            str(LEDGER),
            ".config/megalinter/tool-matrix.json",
            ".config/toolchain/complementary-tools.json",
        ],
        "source_revision": ledger["source"]["revision"],
        "megalinter_release": matrix["megalinter_release"],
        "formatter_authority": ".config/formatters/ownership.v1.json",
        "security_authority": ".config/security/scanner-ownership.json",
        "consumer_boundary": ".config/dogfood/consumer-exceptions.json",
        "asset_hash_scope": "source-checkout-before-image-projection",
        "follow_up": {
            "baseline_overlap_audit": "egohygiene/egolint#54 precedes further tool adoption.",
            "security_release": "egohygiene/egolint#5 owns immutable image/release and consumer acceptance; inventory is not a security pass.",
            "legal_and_sbom": "REUSE source compliance and configured SBOM generation do not establish dependency-license adjudication, complete inventory, signed release provenance or publication.",
        },
        "qualification": "Inventory and source integrity are separate from native or full-engine execution evidence.",
        "assets": assets,
        "tools": sorted(tools, key=lambda t: (t["provider"], t["id"])),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    parser.add_argument(
        "--source-repository",
        type=Path,
        help="Optionally verify every inventory entry against immutable local Git objects.",
    )
    options = parser.parse_args()
    try:
        ledger = validate_ledger(ROOT, options.source_repository)
        inventory = build_inventory(ROOT, ledger)
        rendered = json.dumps(inventory, indent=2, sort_keys=True) + "\n"
        output = ROOT / INVENTORY
        if options.write:
            output.write_text(rendered, encoding="utf-8")
        elif not output.is_file() or output.read_text(encoding="utf-8") != rendered:
            invalid("policy corpus inventory is stale; run --write")
    except (
        OSError,
        ValueError,
        KeyError,
        TypeError,
        subprocess.CalledProcessError,
    ) as error:
        parser.exit(1, f"Policy corpus: {error}\n")
    print(
        f"Policy corpus: {len(ledger['files'])} source files, "
        f"{len(inventory['assets'])} owned assets, {len(inventory['tools'])} classified tools."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
