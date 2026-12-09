#!/usr/bin/env python3
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Plan an unpublished local engine image; build only after explicit --build."""

# Keep bounded refusals beside the invariant they protect.
# ruff: noqa: TRY003

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess  # nosec B404
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[1]
PIN = ".config/release/base-images.v1.json"
MAX_SOURCE_BYTES = 64 * 1024 * 1024
MAX_MEMBERS = 4096
MAX_TAG_LENGTH = 200
ASCII_SPACE = 32
ASCII_DELETE = 127


class PlanError(ValueError):
    """A bounded planning refusal, before Docker execution."""


def git(root: Path, *arguments: str) -> bytes:
    """Read the selected producer without optional hooks or global Git inputs."""
    environment = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
    environment.update(
        GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull, GIT_OPTIONAL_LOCKS="0"
    )
    return subprocess.run(  # noqa: S603 -- Fixed Git executable/operations, no shell.
        [  # noqa: S607 -- Git is the declared runtime.
            "git",
            "-C",
            str(root),
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.hooksPath=/dev/null",
            *arguments,
        ],
        env=environment,
        capture_output=True,
        check=True,
        timeout=60,
    ).stdout


def modified(root: Path) -> bool:
    """Untracked files never enter the committed build snapshot."""
    return bool(git(root, "status", "--porcelain", "--untracked-files=no"))


def create_plan(root: Path, tag: str) -> dict:
    """Use only reviewed full-engine base pins and a local, non-registry tag."""
    if len(tag) > MAX_TAG_LENGTH or not re.fullmatch(
        r"[a-z0-9][a-z0-9_.-]*:[A-Za-z0-9_][A-Za-z0-9_.-]*", tag
    ):
        raise PlanError("tag must be a local lowercase name:tag, without a registry or digest")
    if Path(git(root, "rev-parse", "--show-toplevel").decode().strip()).resolve() != root.resolve():
        raise PlanError("run this helper from a complete EgoLint Git checkout, not a nested bundle")
    revision = git(root, "rev-parse", "--verify", "HEAD^{commit}").decode().strip()
    if not re.fullmatch(r"[0-9a-f]{40}", revision):
        raise PlanError("a full immutable source commit is required")
    pin_path, dockerfile = root / PIN, root / "Dockerfile.full"
    if pin_path.is_symlink() or dockerfile.is_symlink():
        raise PlanError("producer pin and Dockerfile must be regular source files")
    document = json.loads(pin_path.read_bytes())
    if document.get("schema_version") != 1:
        raise PlanError("unsupported base-image pin contract")
    product = document["products"]["egolint-full"]
    names = ["MEGALINTER_IMAGE", "NODE_POLICY_IMAGE"]
    if product["platforms"] != ["linux/amd64"] or set(product["base_images"]) != set(names):
        raise PlanError("the full-engine platform/base-image selection needs explicit review")
    bases = {}
    for name in names:
        entry = document["images"][name]
        reference, digest = entry["reference"], entry["digest"]
        if (
            not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._/:-]*", reference)
            or not re.fullmatch(r"sha256:[0-9a-f]{64}", digest)
            or digest == "sha256:" + "0" * 64
            or "linux/amd64" not in entry["platforms"]
        ):
            raise PlanError("a required base image lacks a reviewed AMD64 digest pin")
        bases[name] = f"{reference}@{digest}"
    command = [
        "docker",
        "build",
        "--platform",
        "linux/amd64",
        "--file",
        "Dockerfile.full",
        "--tag",
        tag,
    ]
    for name, reference in bases.items():
        command.extend(["--build-arg", f"{name}={reference}"])
    command.append(".")
    return {
        "schema_version": 1,
        "operation": "local-engine-build-plan",
        "source_revision": revision,
        "tracked_source_modified": modified(root),
        "untracked_files_included": False,
        "platform": "linux/amd64",
        "tag": tag,
        "base_images": bases,
        "pin_sha256": hashlib.sha256(pin_path.read_bytes()).hexdigest(),
        "dockerfile_sha256": hashlib.sha256(dockerfile.read_bytes()).hexdigest(),
        "context": "temporary committed-source snapshot",
        "argv": command,
        "publishes_image": False,
    }


def unpack_source(archive_path: Path, destination: Path) -> None:
    """Extract bounded regular Git-archive members without links or traversal."""
    total, count, seen = 0, 0, set()
    with tarfile.open(archive_path) as archive:
        for member in archive:
            count += 1
            total += member.size
            relative = PurePosixPath(member.name.rstrip("/"))
            if (
                count > MAX_MEMBERS
                or total > MAX_SOURCE_BYTES
                or member.size < 0
                or relative.is_absolute()
                or ".." in relative.parts
                or ".git" in relative.parts
                or "\\" in member.name
                or any(
                    ord(character) < ASCII_SPACE or ord(character) == ASCII_DELETE
                    for character in member.name
                )
                or not relative.parts
                or str(relative) != member.name.rstrip("/")
                or str(relative) in seen
                or not (member.isfile() or member.isdir())
            ):
                raise PlanError(
                    "source archive contains unsupported, duplicate or oversized members"
                )
            seen.add(str(relative))
            target = destination.joinpath(*relative.parts)
            if member.isdir():
                target.mkdir(parents=True, exist_ok=True)
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            content = archive.extractfile(member)
            if content is None:
                raise PlanError("source archive member is unavailable")
            with content:
                target.write_bytes(content.read())
            target.chmod(0o755 if member.mode & 0o111 else 0o644)


def perform_build(root: Path, plan: dict) -> int:
    """Build the exact committed producer in a disposable context; never push."""
    if plan["tracked_source_modified"] or modified(root):
        raise PlanError("commit or restore tracked source edits before building the trial image")
    with tempfile.TemporaryDirectory(prefix="egolint-engine-build-") as temporary:
        private = Path(temporary)
        archive_path, snapshot = private / "source.tar", private / "source"
        snapshot.mkdir()
        git(root, "archive", "--format=tar", f"--output={archive_path}", plan["source_revision"])
        if archive_path.stat().st_size > MAX_SOURCE_BYTES:
            raise PlanError("committed source archive exceeds the trial build budget")
        unpack_source(archive_path, snapshot)
        for name, field in [(PIN, "pin_sha256"), ("Dockerfile.full", "dockerfile_sha256")]:
            if hashlib.sha256((snapshot / name).read_bytes()).hexdigest() != plan[field]:
                raise PlanError("committed build inputs do not match the inspected plan")
        return subprocess.run(plan["argv"], cwd=snapshot, check=False).returncode  # noqa: S603 -- Validated fixed Docker build argument vector; explicit --build only.


def main() -> int:
    """Print the plan by default; explicit build can download bases/dependencies."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag", default="egolint-full:trial")
    parser.add_argument(
        "--build", action="store_true", help="explicitly download/build; never publishes"
    )
    arguments = parser.parse_args()
    try:
        plan = create_plan(ROOT, arguments.tag)
        print(json.dumps(plan, indent=2, sort_keys=True), flush=True)
        return perform_build(ROOT, plan) if arguments.build else 0
    except PlanError as error:
        parser.exit(2, f"egolint-build: {error}\n")
    except (
        OSError,
        EOFError,
        ValueError,
        KeyError,
        TypeError,
        tarfile.TarError,
        subprocess.SubprocessError,
    ):
        parser.exit(
            2,
            "egolint-build: source/pins unavailable, changed or invalid; inspect a clean trusted source checkout and its base-image pins\n",
        )


if __name__ == "__main__":
    raise SystemExit(main())
