#!/usr/bin/env python3

# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Render source MegaLinter profiles for the standalone full image."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
from typing import TYPE_CHECKING

import yaml

if TYPE_CHECKING:
    from typing import Any

IMAGE_ROOT = "/opt/egolint"
POLICY_PATH = re.compile(r"(?<![/\\])\.config/(lint|security)(?=/|\s|$)")


def render_profile(contents: str) -> str:
    """Return an image-safe profile while preserving escaped filter patterns."""

    rendered = contents.replace(
        "${GITHUB_WORKSPACE}/.config/",
        f"{IMAGE_ROOT}/.config/",
    )
    rendered = POLICY_PATH.sub(
        rf"{IMAGE_ROOT}/.config/\1",
        rendered,
    )
    rendered = rendered.replace(
        "--ignore-path .markdownlintignore",
        f"--ignore-path {IMAGE_ROOT}/.markdownlintignore",
    )
    rendered = rendered.replace(
        '"node_modules/@',
        f'"{IMAGE_ROOT}/node_modules/@',
    )
    if f"{IMAGE_ROOT}/{IMAGE_ROOT}" in rendered or f"{IMAGE_ROOT}//opt/" in rendered:
        message = "profile rendering produced a duplicated image prefix"
        raise ValueError(message)
    return rendered


def parse_mapping(contents: str, *, profile_name: str) -> dict[str, Any]:
    """Decode one profile and require a top-level mapping."""

    value = yaml.safe_load(contents)
    if not isinstance(value, dict):
        message = f"{profile_name} must contain one top-level YAML mapping"
        raise TypeError(message)
    return value


def flatten_overlay_profile(holistic: str, overlay_contents: str, *, name: str) -> str:
    """Apply MegaLinter's v10 shallow EXTENDS merge at image-build time."""

    base = parse_mapping(holistic, profile_name="holistic.yml")
    overlay = parse_mapping(overlay_contents, profile_name=name)
    extends = overlay.pop("EXTENDS", None)
    if extends not in (".mega-linter.yml", [".mega-linter.yml"]):
        message = f"{name} must extend only the source holistic profile"
        raise ValueError(message)

    append_properties = overlay.get("CONFIG_PROPERTIES_TO_APPEND", [])
    if not isinstance(append_properties, list) or not all(
        isinstance(key, str) for key in append_properties
    ):
        message = "CONFIG_PROPERTIES_TO_APPEND must be a list of strings"
        raise ValueError(message)

    flattened = dict(base)
    for key, value in overlay.items():
        base_value = flattened.get(key)
        if key in append_properties and isinstance(base_value, list) and isinstance(value, list):
            flattened[key] = [*base_value, *value]
        else:
            flattened[key] = value

    return "---\n" + str(yaml.safe_dump(flattened, sort_keys=False))


def flatten_fast_profile(holistic: str, fast: str) -> str:
    """Backward-compatible fast-profile helper used by contract tests."""

    return flatten_overlay_profile(holistic, fast, name="fast.yml")


def consumer_boundary(policy_root: Path) -> dict[str, Any]:
    """Load the source consumer's explicit exception boundary."""

    path = policy_root / ".config/dogfood/consumer-exceptions.json"
    boundary = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(boundary, dict) or boundary.get("schema_version") != 1:
        message = "unsupported consumer-exception boundary"
        raise ValueError(message)
    return boundary


def reusable_profile(contents: str, boundary: dict[str, Any]) -> str:
    """Remove self-dogfood scope restrictions from a reusable profile."""

    profile = parse_mapping(contents, profile_name="source consumer profile")
    for key in boundary["profile_remove"]:
        profile.pop(key, None)
    profile.update(boundary["profile_overrides"])
    return "---\n" + yaml.safe_dump(profile, sort_keys=False)


def render_native_policy(policy_root: Path, boundary: dict[str, Any]) -> None:
    """Strip named self exceptions from the copied image policy, never source."""

    for relative in boundary["native_exceptions"]:
        path = policy_root / relative
        if path.is_symlink() or not path.resolve().is_relative_to(policy_root.resolve()):
            message = "consumer-exception path escapes the copied policy"
            raise ValueError(message)
        contents = path.read_text(encoding="utf-8")
        if relative.endswith("/ruff.toml"):
            contents = re.sub(r"(?ms)^\[lint\.per-file-ignores\]\n.*?(?=^\[|\Z)", "", contents)
            contents = contents.replace('  "tests/fixtures/negative",\n', "")
        elif relative.endswith("/.mypy.ini"):
            contents = (
                "\n".join(
                    line
                    for line in contents.splitlines()
                    if "tests/fixtures/negative" not in line and "tests/__init__" not in line
                )
                + "\n"
            )
        elif relative.endswith("/knip.json"):
            value = json.loads(contents)
            value["ignore"] = [p for p in value["ignore"] if p != "tests/fixtures/**"]
            contents = json.dumps(value, indent=2) + "\n"
        elif relative.endswith("/biome.package-quality.json"):
            value = json.loads(contents)
            value["files"]["includes"] = [
                p
                for p in value["files"]["includes"]
                if p
                not in {
                    "!schemas/repository-presentation.schema.json",
                    "!schemas/repository-presentation-report.schema.json",
                }
            ]
            contents = json.dumps(value, indent=2) + "\n"
        elif relative.endswith(
            (
                "/.rumdl.toml",
                "/.gitleaks.toml",
                "/.secretlintignore",
                "/.trufflehogignore",
            )
        ):
            contents = (
                "\n".join(
                    line for line in contents.splitlines() if "tests/fixtures/negative" not in line
                )
                + "\n"
            )
        elif relative.endswith("/regal.yml"):
            value = parse_mapping(contents, profile_name=relative)
            value["ignore"]["files"] = [
                p for p in value["ignore"]["files"] if p != "tests/fixtures/negative/**"
            ]
            contents = yaml.safe_dump(value, sort_keys=False)
        elif relative == ".markdownlintignore":
            self_paths = {
                "AGENTS.md",
                "CONTINUITY.md",
                "docs/ecosystem/CONTEXT.md",
                "tests/fixtures/remark-lint/",
                "tests/fixtures/negative/",
            }
            contents = (
                "\n".join(line for line in contents.splitlines() if line not in self_paths) + "\n"
            )
        else:
            message = f"unsupported consumer-exception path: {relative}"
            raise ValueError(message)
        path.write_text(contents, encoding="utf-8")


def render_directory(directory: Path, policy_root: Path | None = None) -> None:
    """Render and flatten the image profiles in ``directory`` in place."""

    holistic_path = directory / "holistic.yml"
    holistic = holistic_path.read_text(encoding="utf-8")
    if policy_root is not None:
        boundary = consumer_boundary(policy_root)
        holistic = reusable_profile(holistic, boundary)
        render_native_policy(policy_root, boundary)
    holistic = render_profile(holistic)
    holistic_path.write_text(holistic, encoding="utf-8")
    for profile_name in ("fast.yml", "security.yml", "dependency-debt.yml"):
        profile_path = directory / profile_name
        if not profile_path.exists():
            continue
        overlay = render_profile(profile_path.read_text(encoding="utf-8"))
        profile_path.write_text(
            flatten_overlay_profile(holistic, overlay, name=profile_name),
            encoding="utf-8",
        )


def parse_arguments() -> argparse.Namespace:
    """Parse command-line arguments."""

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--policy-root",
        type=Path,
        help="Copied image policy root; remove source-consumer exceptions from this disposable tree.",
    )
    parser.add_argument(
        "--directory",
        type=Path,
        required=True,
        help="Directory containing holistic.yml and its packaged overlays.",
    )
    return parser.parse_args()


def main() -> int:
    """Render the requested directory."""

    options = parse_arguments()
    if not options.directory.is_dir():
        message = f"profile directory does not exist: {options.directory}"
        raise SystemExit(message)
    render_directory(options.directory, options.policy_root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
