#!/usr/bin/env python3
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Resolve canonical formatting, validate editor projections and run bounded formatting.

Checks format stdin and compare bytes: the formatter never receives a writable
source file. A preview formats an immutable isolated Git tree and emits evidence
accepted by ``egolint apply-fix``. No command installs tools or runs a shell.
"""

from __future__ import annotations

import argparse
import fnmatch
from functools import cache
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import subprocess
import sys
import tempfile
from typing import Any, NoReturn

POLICY_ROOT = Path(__file__).resolve().parents[1]
POLICY_PATH = POLICY_ROOT / ".config/formatters/ownership.v1.json"
MAX_GLOB_BYTES = 512
MIN_BRACE_ALTERNATIVES = 2
MAX_CONTROL_CHARACTER = 32
MAX_IGNORE_PATTERNS = 128
EXECUTION_ERROR = 3
MAX_FILES = 100_000
MAX_FILE_BYTES = 8 * 1024 * 1024
MAX_TREE_BYTES = 256 * 1024 * 1024
MAX_PATCH_BYTES = 64 * 1024 * 1024
REPORT_DIRECTORY = ".reports/egolint"


class OwnershipError(ValueError):
    """An invalid policy, path or unavailable execution boundary."""


def reject(message: str, *, cause: BaseException | None = None) -> NoReturn:
    """Reject a boundary with a precise diagnostic and optional original cause."""
    raise OwnershipError(message) from cause


def read_object(path: Path) -> dict[str, Any]:
    """Read bounded JSON objects with actionable diagnostics."""
    if path.stat().st_size > MAX_FILE_BYTES:
        reject(f"JSON input exceeds size budget: {path.name}")
    value = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        reject(f"Expected JSON object: {path.name}")
    return value


def load_policy() -> dict[str, Any]:
    """Validate structural ownership invariants before resolving any file."""
    policy = read_object(POLICY_PATH)
    if policy.get("schema_version") != 1 or isinstance(policy.get("schema_version"), bool):
        reject("Unsupported formatter ownership version")
    extensions: set[str] = set()
    identifiers: set[str] = set()
    for item in policy["file_classes"]:
        if item["id"] in identifiers:
            reject(f"Duplicate file class: {item['id']}")
        identifiers.add(item["id"])
        for extension in item["extensions"]:
            if extension in extensions:
                reject(f"Competing default owners for {extension}")
            extensions.add(extension)
        for key in ("formatter", "package_formatter"):
            if item[key] is not None and item[key] not in policy["tools"]:
                reject(f"Unknown {key} in {item['id']}")
        if item["formatter"] in item["compatibility"]:
            reject(f"Canonical owner is also compatibility-only: {item['id']}")
    return policy


def relative_path(workspace: Path, value: str, *, directory: bool = False) -> Path:
    """Reject traversal, aliases and symlinks before touching a source input."""
    candidate = Path(value)
    if candidate.is_absolute():
        try:
            candidate = candidate.relative_to(workspace)
        except ValueError as error:
            reject("Input is outside the workspace", cause=error)
    if not candidate.parts or any(part in {"..", ".git"} for part in candidate.parts):
        if value == "." and directory:
            return Path()
        reject(f"Unsafe repository-relative path: {value}")
    if "\\" in value or any(ord(character) < MAX_CONTROL_CHARACTER for character in value):
        reject("Paths must be portable and contain no control characters")
    current = workspace
    for part in candidate.parts:
        current /= part
        if current.is_symlink():
            reject(f"Symlink input is unsupported: {candidate.as_posix()}")
    if not current.exists() or (not directory and not current.is_file()):
        reject(f"Missing regular input: {candidate.as_posix()}")
    if directory and not current.is_dir():
        reject("Package scope is not a directory")
    return candidate


def matches(path: str, pattern: str) -> bool:
    """Match slash-bounded stars, recursive globstars and brace alternatives."""
    if "{" in pattern:
        opening = pattern.index("{")
        depth = 0
        alternatives = []
        start = opening + 1
        for index in range(opening, len(pattern)):
            character = pattern[index]
            if character == "{":
                depth += 1
            elif character == "}":
                depth -= 1
                if depth == 0:
                    alternatives.append(pattern[start:index])
                    return any(
                        matches(path, pattern[:opening] + alternative + pattern[index + 1 :])
                        for alternative in alternatives
                    )
            elif character == "," and depth == 1:
                alternatives.append(pattern[start:index])
                start = index + 1
    path_parts = PurePosixPath(path).parts
    pattern_parts = PurePosixPath(pattern).parts

    @cache
    def match_at(path_index: int, pattern_index: int) -> bool:
        if pattern_index == len(pattern_parts):
            return path_index == len(path_parts)
        if pattern_parts[pattern_index] == "**":
            return match_at(path_index, pattern_index + 1) or (
                path_index < len(path_parts) and match_at(path_index + 1, pattern_index)
            )
        return (
            path_index < len(path_parts)
            and fnmatch.fnmatchcase(path_parts[path_index], pattern_parts[pattern_index])
            and match_at(path_index + 1, pattern_index + 1)
        )

    return match_at(0, 0)


def valid_glob(pattern: Any) -> bool:
    """Share the #13 portable, nonnegated repository-relative glob boundary."""
    if (
        not isinstance(pattern, str)
        or not pattern.strip()
        or len(pattern) > MAX_GLOB_BYTES
        or pattern.startswith(("/", "!"))
        or any(character in pattern for character in "\\[]()")
        or ".." in PurePosixPath(pattern).parts
        or any(ord(character) < MAX_CONTROL_CHARACTER for character in pattern)
    ):
        return False
    expansions = 1
    remainder = pattern
    while "{" in remainder:
        opening = remainder.index("{")
        if "}" in remainder[:opening] or "}" not in remainder[opening + 1 :]:
            return False
        closing = remainder.index("}", opening + 1)
        alternatives = remainder[opening + 1 : closing].split(",")
        if (
            any(not alternative or "{" in alternative for alternative in alternatives)
            or len(alternatives) < MIN_BRACE_ALTERNATIVES
        ):
            return False
        expansions *= len(alternatives)
        if expansions > MAX_IGNORE_PATTERNS:
            return False
        remainder = remainder[closing + 1 :]
    return "}" not in remainder


def package_scope(workspace: Path, policy: dict[str, Any]) -> tuple[Path, list[str]] | None:
    """Consume the same manifest/profile/package boundary as the #13 adapter."""
    manifest_name = policy["package_profile"]["manifest"]
    manifest_path = workspace / manifest_name
    if not manifest_path.exists() and not manifest_path.is_symlink():
        return None
    relative_path(workspace, manifest_name)
    manifest = read_object(manifest_path)
    allowed = {"$schema", "schema_version", "profile", "package_path", "publication", "ignore"}
    if set(manifest) - allowed:
        reject("Unknown JavaScript package-quality manifest field")
    if manifest.get("schema_version") != 1 or isinstance(manifest.get("schema_version"), bool):
        reject("Invalid JavaScript package-quality manifest version")
    if not isinstance(manifest.get("profile"), str) or manifest["profile"] not in {
        "base",
        "react-library",
    }:
        reject("Unknown JavaScript package-quality profile")
    if not isinstance(manifest.get("publication"), str) or manifest["publication"] not in {
        "private",
        "npm",
    }:
        reject("Invalid JavaScript package-quality publication")
    package = manifest.get("package_path")
    ignores = manifest.get("ignore", [])
    if not isinstance(package, str) or not package.strip() or Path(package).is_absolute():
        reject("package_path must be repository-relative")
    if (
        not isinstance(ignores, list)
        or len(ignores) > MAX_IGNORE_PATTERNS
        or any(not isinstance(item, str) for item in ignores)
        or len(set(ignores)) != len(ignores)
    ):
        reject("Manifest ignore must contain only glob strings")
    for pattern in ignores:
        if not valid_glob(pattern):
            reject("Manifest ignore must be bounded relative exclusion globs")
    package_path = relative_path(workspace, package, directory=True)
    package_json = package_path / "package.json"
    relative_path(workspace, package_json.as_posix())
    metadata = read_object(workspace / package_json)
    if (manifest["publication"] == "private") != (metadata.get("private") is True):
        reject("Package publication mode contradicts package.json private state")
    return package_path, ignores


def exclusions(workspace: Path, policy: dict[str, Any]) -> list[dict[str, Any]]:
    """Keep repository-owned preservation exceptions out of universal defaults."""
    selected = list(policy["exclusions"])
    name = policy["repository_overlay"]
    path = workspace / name
    if path.exists() or path.is_symlink():
        relative_path(workspace, name)
        overlay = read_object(path)
        if (
            overlay.get("schema_version") != 1
            or isinstance(overlay.get("schema_version"), bool)
            or set(overlay) - {"$schema", "schema_version", "exclusions"}
        ):
            reject("Invalid repository formatter overlay")
        for item in overlay.get("exclusions", []):
            if (
                not isinstance(item, dict)
                or set(item) != {"patterns", "reason"}
                or not isinstance(item["reason"], str)
                or not item["reason"].strip()
            ):
                reject("Every formatter exception requires patterns and a reason")
            if not isinstance(item["patterns"], list) or not item["patterns"]:
                reject("Formatter exception patterns must be a nonempty list")
            for pattern in item["patterns"]:
                if not valid_glob(pattern):
                    reject("Formatter exception must be a bounded relative glob")
            selected.append(item)
    return selected


def policy_identity(workspace: Path, policy: dict[str, Any], paths: list[Path]) -> str:
    """Bind mutable policy/config, local exceptions and effective editor inputs."""
    digest = hashlib.sha256()
    inputs = [("ownership", POLICY_PATH), ("runner", Path(__file__))]
    configurations = {
        argument.split("{policy}/", 1)[1]
        for tool in policy["tools"].values()
        for argument in tool["argv"]
        if "{policy}/.config/" in argument
    }
    inputs.extend((f"policy/{name}", POLICY_ROOT / name) for name in sorted(configurations))
    package_relevant = any(
        path.suffix in item["extensions"] and item["package_formatter"]
        for path in paths
        for item in policy["file_classes"]
    )
    names = [policy["repository_overlay"]]
    if package_relevant:
        names.append(policy["package_profile"]["manifest"])
    for name in names:
        if (workspace / name).exists():
            relative_path(workspace, name)
            inputs.append((f"workspace/{name}", workspace / name))
    scope = package_scope(workspace, policy) if package_relevant else None
    if scope:
        inputs.append(
            (f"workspace/{scope[0].as_posix()}/package.json", workspace / scope[0] / "package.json")
        )
    editorconfigs = {Path(".editorconfig")}
    for path in paths:
        editorconfigs.update(parent / ".editorconfig" for parent in path.parents)
    for path in sorted(editorconfigs):
        if (workspace / path).exists():
            relative_path(workspace, path.as_posix())
            inputs.append((f"workspace/{path.as_posix()}", workspace / path))
    for name, path in inputs:
        digest.update(name.encode("utf-8") + b"\0" + path.read_bytes() + b"\0")
    return digest.hexdigest()


def decision(workspace: Path, policy: dict[str, Any], path: Path) -> dict[str, Any]:
    """Resolve exclusions, package overrides, a class default and unsupported files."""
    name = path.as_posix()
    for exclusion in exclusions(workspace, policy):
        if any(matches(name, pattern) for pattern in exclusion["patterns"]):
            return {"path": name, "state": "excluded", "reason": exclusion["reason"]}
    for item in policy["file_classes"]:
        if path.suffix not in item["extensions"]:
            continue
        owner = item["formatter"]
        source = "file-class"
        scope = package_scope(workspace, policy) if item["package_formatter"] else None
        if scope and item["package_formatter"] and path.is_relative_to(scope[0]):
            if any(matches(name, pattern) for pattern in scope[1]):
                return {"path": name, "state": "excluded", "reason": "package manifest ignore"}
            owner = item["package_formatter"]
            source = "package-profile"
        return {
            "path": name,
            "state": "selected" if owner else "lint_only",
            "file_class": item["id"],
            "formatter": owner,
            "source": source,
            "safe_autofix": owner is not None and policy["tools"][owner]["adapter"] == "stdin",
            "compatibility": item["compatibility"],
            "lint_only": item["lint_only"],
        }
    return {"path": name, "state": "unsupported", "reason": "no formatting class is claimed"}


def git(workspace: Path, *arguments: str, data: bytes | None = None) -> bytes:
    """Run deterministic Git plumbing with no external diff, shell or hooks."""
    environment = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}
    environment.update(
        {
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": os.devnull,
            "GIT_ATTR_NOSYSTEM": "1",
            "GIT_NO_REPLACE_OBJECTS": "1",
            "GIT_OPTIONAL_LOCKS": "0",
        }
    )
    argv = ["git"]
    for value in [
        "core.autocrlf=false",
        "core.safecrlf=false",
        "core.quotepath=false",
        "core.fsmonitor=false",
        "core.untrackedCache=false",
        "diff.external=",
        "commit.gpgsign=false",
        f"core.hooksPath={os.devnull}",
        f"core.excludesFile={os.devnull}",
        "user.name=EgoLint",
        "user.email=egolint@example.invalid",
    ]:
        argv.extend(["-c", value])
    result = subprocess.run(  # noqa: S603 - fixed executable and validated argv, no shell
        [*argv, *arguments],
        cwd=workspace,
        env=environment,
        input=data,
        capture_output=True,
        check=False,
        timeout=60,
    )
    if result.returncode:
        reject(f"Git {arguments[0]} failed: {result.stderr.decode(errors='replace')[:500]}")
    return result.stdout


def source_paths(workspace: Path, paths: list[str]) -> list[Path]:
    """Use explicit paths or Git-visible files, never a recursive dependency walk."""
    if not paths:
        raw = git(workspace, "ls-files", "--cached", "--others", "--exclude-standard", "-z")
        paths = [item.decode("utf-8") for item in raw.split(b"\0") if item]
    if len(paths) > MAX_FILES:
        reject("Formatter inventory exceeds file budget")
    policy = load_policy()
    ignored = [pattern for item in exclusions(workspace, policy) for pattern in item["patterns"]]
    selected = set()
    for name in paths:
        path = Path(name)
        if path.is_absolute():
            try:
                path = path.relative_to(workspace)
            except ValueError as error:
                reject("Input is outside the workspace", cause=error)
        if (
            not path.parts
            or any(part in {"..", ".git"} for part in path.parts)
            or "\\" in name
            or any(ord(character) < MAX_CONTROL_CHARACTER for character in name)
        ):
            reject("Unsafe formatter input path")
        if (
            not any(matches(path.as_posix(), pattern) for pattern in ignored)
            and decision(workspace, policy, path)["state"] != "excluded"
        ):
            relative_path(workspace, path.as_posix())
        selected.add(path)
    return sorted(selected)


def format_bytes(workspace: Path, policy: dict[str, Any], selected: dict[str, Any]) -> bytes:
    """Run the actual formatter on stdin; source bytes are never writable argv."""
    owner = selected["formatter"]
    tool = policy["tools"][owner]
    if tool["adapter"] != "stdin":
        reject(f"{owner}: native adapter unavailable; use explicit isolated engine preview")
    source = workspace / selected["path"]
    if source.stat().st_size > MAX_FILE_BYTES:
        reject("Formatter input exceeds file budget")
    argv = [
        part.replace("{policy}", str(POLICY_ROOT))
        .replace("{path}", str(source))
        .replace("{null}", os.devnull)
        for part in tool["argv"]
    ]
    if not shutil.which(argv[0]):
        reject(f"{owner}: missing executable {argv[0]}")
    if owner in {"biome", "prettier"} and not Path(argv[1]).is_file():
        reject(f"{owner}: locked Node toolchain is absent; install frozen dependencies explicitly")
    verify_provider(owner, json.dumps(tool, sort_keys=True))
    result = subprocess.run(  # noqa: S603 - fixed providers, stdin only
        argv, cwd=workspace, input=source.read_bytes(), capture_output=True, check=False, timeout=60
    )
    if result.returncode:
        reject(
            f"{owner} exited {result.returncode}: {result.stderr.decode(errors='replace')[:1000]}"
        )
    if len(result.stdout) > MAX_FILE_BYTES:
        reject("Formatter output exceeds file budget")
    return result.stdout


@cache
def verify_provider(owner: str, serialized: str) -> None:
    """Require the reviewed provider version once per actual process execution."""
    tool = json.loads(serialized)
    argv = [part.replace("{policy}", str(POLICY_ROOT)) for part in tool["version_argv"]]
    result = subprocess.run(  # noqa: S603 - matrix-owned version argv, no shell
        argv, capture_output=True, check=False, timeout=20
    )
    version = result.stdout.decode("utf-8", errors="replace").strip()
    if result.returncode or not (
        version == tool["version_prefix"] or version.startswith(tool["version_prefix"] + " ")
    ):
        reject(f"{owner}: expected pinned provider {tool['version']}, received {version[:200]!r}")


def evaluate(  # noqa: PLR0912 - one linear transform/verify/write boundary
    workspace: Path, policy: dict[str, Any], paths: list[Path], *, write: bool = False
) -> tuple[int, dict[str, Any]]:
    """Report exact selection, non-clean outcomes and reversible explicit writes."""
    results = []
    exit_code = 0
    pending = []
    identity = policy_identity(workspace, policy, paths)
    for path in paths:
        selected = decision(workspace, policy, path)
        if selected["state"] != "selected":
            results.append(selected)
            continue
        try:
            if (workspace / path).stat().st_size > MAX_FILE_BYTES:
                reject("Formatter input exceeds file budget")
            before = (workspace / path).read_bytes()
            after = format_bytes(workspace, policy, selected)
            selected["status"] = "passed" if before == after else "formatting_required"
            if before != after:
                exit_code = max(exit_code, 1)
                pending.append((path, before, after))
        except (OwnershipError, OSError, subprocess.TimeoutExpired) as error:
            selected["status"] = "execution_error"
            selected["reason"] = str(error)
            exit_code = EXECUTION_ERROR
        results.append(selected)
    # Complete all transforms before granting a write; one missing tool cannot
    # leave a partially formatted local tree.
    if policy_identity(workspace, policy, paths) != identity:
        reject("Formatter policy changed during execution")
    if write and exit_code != EXECUTION_ERROR:
        for path, before, _after in pending:
            relative_path(workspace, path.as_posix())
            if (workspace / path).read_bytes() != before:
                reject("Source changed during formatting; no writes allowed")
        completed = []
        try:
            for path, before, after in pending:
                (workspace / path).write_bytes(after)
                completed.append((path, before))
        except OSError:
            for path, before in reversed(completed):
                (workspace / path).write_bytes(before)
            raise
        for result in results:
            if result.get("status") == "formatting_required":
                result["status"] = "formatted"
        exit_code = 0
    return exit_code, {
        "schema_version": 1,
        "policy": policy["id"],
        "policy_version": policy["version"],
        "policy_sha256": identity,
        "mode": "write" if write else "check",
        "source_mutation": write and bool(pending) and exit_code == 0,
        "results": results,
    }


def clean_root(workspace: Path) -> str:
    """Bind preview/apply evidence to one clean repository root and commit."""
    if Path(git(workspace, "rev-parse", "--show-toplevel").decode().strip()).resolve() != workspace:
        reject("Preview requires the Git repository root")
    records = git(workspace, "status", "--porcelain=v1", "--untracked-files=all", "-z").split(b"\0")
    if any(
        record and not (record.startswith(b"?? ") and record[3:].startswith(b".reports/egolint/"))
        for record in records
    ):
        reject("Preview requires a clean Git source tree")
    if (
        git(
            workspace, "config", "--type=bool", "--default=false", "--get", "core.sparseCheckout"
        ).strip()
        == b"true"
    ):
        reject("Preview refuses sparse checkouts")
    if any(
        record and not record.startswith(b"H ")
        for record in git(workspace, "ls-files", "-v", "-z").split(b"\0")
    ):
        reject("Preview refuses assume-unchanged and skip-worktree index flags")
    return git(workspace, "rev-parse", "--verify", "HEAD").decode().strip()


def report_path(workspace: Path, filename: str) -> Path:
    """Create the fixed report directory without following a symlink alias."""
    parent = workspace
    for part in Path(REPORT_DIRECTORY).parts:
        parent /= part
        if parent.is_symlink():
            reject("Report directory may not contain symlinks")
        parent.mkdir(exist_ok=True)
    target = parent / filename
    if target.is_symlink() or (target.exists() and not target.is_file()):
        reject("Report target must be a regular file")
    return target


def invalidate_preview(workspace: Path) -> None:
    """Remove only fixed current-preview artifacts, before policy/tool loading."""
    parent = workspace
    for part in Path(REPORT_DIRECTORY).parts:
        parent /= part
        if parent.is_symlink():
            reject("Report directory may not contain symlinks")
        if not parent.exists():
            return
        if not parent.is_dir():
            reject("Report boundary must be a directory")
    for name in ["fixes.patch", "formatter-preview.json"]:
        path = parent / name
        if path.is_symlink() or (path.exists() and not path.is_file()):
            reject("Preview artifact must be a regular file")
        path.unlink(missing_ok=True)


def atomic_write(target: Path, content: bytes) -> None:
    """Replace artifacts, never overwrite a hardlinked or aliased destination."""
    parent = target.parent
    if parent.resolve() != parent or target.is_symlink():
        reject("Atomic output path contains a symlink alias")
    identity = parent.stat()
    temporary_name = None
    try:
        with tempfile.NamedTemporaryFile(
            dir=parent, prefix=".egolint-format-", delete=False
        ) as temporary:
            temporary_name = temporary.name
            temporary.write(content)
            temporary.flush()
            os.fsync(temporary.fileno())
        current = parent.stat()
        if (
            parent.resolve() != parent
            or (identity.st_dev, identity.st_ino) != (current.st_dev, current.st_ino)
            or target.is_symlink()
        ):
            reject("Atomic output boundary changed before publication")
        Path(temporary_name).replace(target)
        temporary_name = None
    finally:
        if temporary_name:
            Path(temporary_name).unlink(missing_ok=True)


def preview(  # noqa: PLR0912, PLR0915 - auditable snapshot/compare/publication sequence
    workspace: Path, policy: dict[str, Any], names: list[str]
) -> tuple[int, dict[str, Any]]:
    """Format an exact isolated Git snapshot; preserve modes and apply-fix identity."""
    base = clean_root(workspace)
    object_format = git(workspace, "rev-parse", "--show-object-format").decode().strip()
    base_tree = git(workspace, "rev-parse", f"{base}^{{tree}}").decode().strip()
    listing = git(workspace, "ls-tree", "-r", "-z", "--full-tree", base)
    entries = [entry for entry in listing.split(b"\0") if entry]
    if len(entries) > MAX_FILES:
        reject("Preview tree exceeds file budget")
    # Validate shapes before creating or reading payloads. No tar extraction,
    # symlinks, submodules, report files or source metadata enter the candidate.
    parsed = []
    for entry in entries:
        metadata, name = entry.split(b"\t", 1)
        mode, kind, oid = metadata.decode().split()
        path = relative_path(workspace, name.decode("utf-8"))
        if mode not in {"100644", "100755"} or kind != "blob":
            reject("Preview refuses symlinks, submodules and unsupported Git entries")
        if path.is_relative_to(Path(REPORT_DIRECTORY)):
            reject("Preview refuses tracked report files")
        parsed.append((mode, oid, path))
    with tempfile.TemporaryDirectory(prefix="egolint-formatters-") as temporary:
        candidate = Path(temporary) / "candidate"
        comparison = Path(temporary) / "comparison"
        candidate.mkdir()
        comparison.mkdir()
        total = 0
        for mode, oid, path in parsed:
            if int(git(workspace, "cat-file", "-s", oid)) > MAX_FILE_BYTES:
                reject("Preview source exceeds file budget")
            content = git(workspace, "cat-file", "blob", oid)
            total += len(content)
            if len(content) > MAX_FILE_BYTES or total > MAX_TREE_BYTES:
                reject("Preview exceeds byte budget")
            target = candidate / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(content)
            target.chmod(0o755 if mode == "100755" else 0o644)
            trusted = comparison / path
            trusted.parent.mkdir(parents=True, exist_ok=True)
            trusted.write_bytes(content)
            trusted.chmod(0o755 if mode == "100755" else 0o644)
        git(comparison, "init", "--quiet", f"--object-format={object_format}")
        git(comparison, "config", "core.filemode", "true")
        git(comparison, "add", "--force", "--all", "--")
        if git(comparison, "write-tree").decode().strip() != base_tree:
            reject("Isolated snapshot differs from original Git tree")
        # Create a baseline commit solely in the temporary object database;
        # patch output is independently verified against the real base below.
        git(comparison, "commit", "--quiet", "-m", "isolated formatting baseline")
        selected_paths = source_paths(
            candidate, names or [path.as_posix() for _mode, _oid, path in parsed]
        )
        original_identity = policy_identity(workspace, policy, selected_paths)
        code, result = evaluate(candidate, policy, selected_paths, write=True)
        result["mode"] = "preview"
        result["source_mutation"] = False
        if code:
            return code, result
        # The formatter never sees this Git database. Copy only reviewed source
        # paths into the trusted comparison; ignore any candidate .git/config.
        allowed = {
            path
            for path in selected_paths
            if decision(candidate, policy, path)["state"] == "selected"
        }
        for mode, _oid, path in parsed:
            relative_path(candidate, path.as_posix())
            source = candidate / path
            if source.stat().st_size > MAX_FILE_BYTES:
                reject("Formatter produced an oversized source")
            content = source.read_bytes()
            target = comparison / path
            if path not in allowed and content != target.read_bytes():
                reject("Formatter changed a path outside its selected scope")
            target.write_bytes(content)
            # Source executable identity belongs to the immutable snapshot.
            target.chmod(0o755 if mode == "100755" else 0o644)
        git(comparison, "add", "--force", "--all", "--")
        post_tree = git(comparison, "write-tree").decode().strip()
        patch = git(
            comparison,
            "diff",
            "--cached",
            "--binary",
            "--full-index",
            "--no-ext-diff",
            "--no-textconv",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            "--",
        )
        if (
            len(patch) > MAX_PATCH_BYTES
            or clean_root(workspace) != base
            or policy_identity(workspace, policy, selected_paths) != original_identity
        ):
            reject("Source changed or preview exceeds patch budget")
        if patch:
            git(workspace, "apply", "--check", "--index", "--binary", "-", data=patch)
        result["preview"] = {
            "patch_path": f"{REPORT_DIRECTORY}/fixes.patch",
            "patch_sha256": hashlib.sha256(patch).hexdigest(),
            "base_commit": base,
            "post_tree": post_tree,
            "changed": bool(patch),
        }
        target = report_path(workspace, "fixes.patch")
        atomic_write(target, patch)
        atomic_write(
            report_path(workspace, "formatter-preview.json"),
            (json.dumps(result, indent=2) + "\n").encode("utf-8"),
        )
        return 0, result


def editor_files(workspace: Path, policy: dict[str, Any]) -> dict[str, dict[str, Any] | str]:  # noqa: PLR0915 - explicit projection fields remain inspectable together
    """Derive the effective workspace mappings and explicit extension configuration."""
    scope = package_scope(workspace, policy)
    if scope and scope[0] != Path():
        reject(
            "Nested package ownership requires its own VS Code workspace folder; generate at that package boundary"
        )
    source_checkout = workspace == POLICY_ROOT
    policy_prefix = "." if source_checkout else str(POLICY_ROOT)
    runner_path = (
        "${workspaceFolder}/scripts/formatter_ownership.py"
        if source_checkout
        else str(POLICY_ROOT / "scripts/formatter_ownership.py")
    )
    settings: dict[str, Any] = {
        "editor.formatOnSave": False,
        "editor.codeActionsOnSave": {"source.fixAll": "never", "source.organizeImports": "never"},
        "prettier.configPath": policy_prefix + "/.config/lint/javascript/prettier.config.mjs",
        "prettier.ignorePath": ".egolint-prettierignore",
        "biome.configurationPath": ".egolint-biome.json",
        "biome.lsp.bin": policy_prefix + "/node_modules/@biomejs/biome/bin/biome",
        "ruff.configuration": ".egolint-ruff.toml",
        "ruff.organizeImports": False,
        "files.associations": {
            "*.jsonc": "jsonc",
            "*.mdx": "mdx",
            "*.yaml": "yaml",
            "*.yml": "yaml",
        },
    }
    recommendations = set()
    known = set()
    for item in policy["file_classes"]:
        owner = (
            item["package_formatter"] if scope and item["package_formatter"] else item["formatter"]
        )
        tool = policy["tools"].get(owner, {})
        for language in item["editor_language_ids"]:
            known.add(language)
            extension = tool.get("extension")
            if extension and language != "jupyter":
                recommendations.add(extension)
                # Native extension directory exclusions are not uniformly
                # enforceable: keep Rust/C manual to protect generated/fixtures.
                settings[f"[{language}]"] = {
                    "editor.defaultFormatter": extension,
                    "editor.formatOnSave": owner in {"ruff", "biome", "prettier"},
                }
    settings["prettier.requireConfig"] = True
    recommendations.update(policy["language_contributions"].values())
    settings["rust-analyzer.rustfmt.extraArgs"] = [
        "--config-path",
        ("${workspaceFolder}" if source_checkout else policy_prefix)
        + "/.config/lint/rust/rustfmt.toml",
    ]
    settings["ruff.format.args"] = []
    built_in = {
        "javascript",
        "javascriptreact",
        "typescript",
        "typescriptreact",
        "json",
        "jsonc",
        "markdown",
        "css",
        "scss",
        "less",
        "html",
        "python",
        "rust",
        "c",
        "cpp",
        "shellscript",
    }
    if any(
        language not in built_in and language not in policy["language_contributions"]
        for language in settings["files.associations"].values()
    ):
        reject("Unknown language contribution in files.associations")
    biome = read_object(POLICY_ROOT / ".config/lint/javascript/biome.package-quality.json")
    biome.pop("$schema", None)
    biome["formatter"]["useEditorconfig"] = False
    ignores = [
        pattern for exclusion in exclusions(workspace, policy) for pattern in exclusion["patterns"]
    ]
    biome_ignores = ignores + (scope[1] if scope else [])
    biome["files"]["includes"].extend("!" + pattern for pattern in biome_ignores)
    tasks = {
        "version": "2.0.0",
        "tasks": [
            {
                "label": "egolint: formatting check",
                "type": "process",
                "command": "python3",
                "args": [runner_path, "check", "--workspace", "${workspaceFolder}"],
                "problemMatcher": [],
            },
            {
                "label": "egolint: formatting preview",
                "type": "process",
                "command": "python3",
                "args": [runner_path, "preview", "--workspace", "${workspaceFolder}"],
                "problemMatcher": [],
            },
        ],
    }
    ruff_excludes = sorted(set(ignores))
    ruff_projection = (
        "# Generated from .config/formatters/ownership.v1.json\nextend = "
        + json.dumps(policy_prefix + "/.config/lint/python/ruff.toml")
        + "\nforce-exclude = true\nrespect-gitignore = false\nexclude = []\nextend-exclude = "
        + json.dumps(ruff_excludes)
        + "\n"
    )
    workspace_file = workspace / "egolint.code-workspace"
    if workspace_file.exists() or workspace_file.is_symlink():
        relative_path(workspace, "egolint.code-workspace")
        workspace_config = read_object(workspace_file)
    else:
        workspace_config = {"folders": [{"path": "."}]}
    existing_settings = workspace_config.setdefault("settings", {})
    if not isinstance(existing_settings, dict):
        reject("Workspace settings must be an object")
    for name, value in settings.items():
        if name.startswith("[") and isinstance(existing_settings.get(name), dict):
            existing_settings[name] = {**existing_settings[name], **value}
        else:
            existing_settings[name] = value
    workspace_tasks = workspace_config.setdefault("tasks", {"version": "2.0.0", "tasks": []})
    task_labels = {task["label"] for task in tasks["tasks"]}
    workspace_tasks["tasks"] = [
        task for task in workspace_tasks.get("tasks", []) if task.get("label") not in task_labels
    ] + tasks["tasks"]
    workspace_extensions = workspace_config.setdefault("extensions", {})
    workspace_extensions["recommendations"] = sorted(
        set(workspace_extensions.get("recommendations", [])) | recommendations
    )
    return {
        "integrations/vscode/settings.json": settings,
        "integrations/vscode/extensions.json": {"recommendations": sorted(recommendations)},
        ".egolint-biome.json": biome,
        ".egolint-prettierignore": "# Generated from .config/formatters/ownership.v1.json\n"
        + "\n".join(sorted(set(ignores)))
        + "\n",
        "integrations/vscode/formatting.tasks.json": tasks,
        ".egolint-ruff.toml": ruff_projection,
        "egolint.code-workspace": workspace_config,
    }


def editor(workspace: Path, policy: dict[str, Any], *, write: bool) -> dict[str, Any]:
    """Write only explicit projections, or report drift without writing anything."""
    drift = []
    for name, value in editor_files(workspace, policy).items():
        expected = value if isinstance(value, str) else json.dumps(value, indent=2) + "\n"
        target = workspace / name
        if not target.is_file() or target.read_text(encoding="utf-8") != expected:
            drift.append(name)
            if write:
                parent = workspace
                for part in Path(name).parts[:-1]:
                    parent /= part
                    if parent.is_symlink():
                        reject("Editor projection parent is a symlink")
                    parent.mkdir(exist_ok=True)
                if target.is_symlink():
                    reject("Editor projection target is a symlink")
                atomic_write(target, expected.encode("utf-8"))
    return {
        "schema_version": 1,
        "mode": "vscode generate" if write else "vscode validate",
        "drift": drift,
        "generated": write,
    }


def validate_surfaces(policy: dict[str, Any]) -> None:
    """Validate default engine ownership, complete class coverage and staged safety."""
    try:
        import yaml  # noqa: PLC0415 - optional development-only dependency
    except ImportError as error:
        reject(
            "Policy validation needs the repository's pinned PyYAML development dependency",
            cause=error,
        )
    catalog = read_object(POLICY_ROOT / ".config/megalinter/v10-catalog.json")
    covered = {extension for item in policy["file_classes"] for extension in item["extensions"]}
    required = {
        extension
        for tool in catalog["tools"].values()
        for extension in tool["file_extensions"]
        if extension not in {"", "*"}
    }
    if required - covered:
        reject(f"Missing supported file classes: {sorted(required - covered)}")
    compatibility = set(policy["megalinter"]["compatibility_only"])
    for profile in ["fast", "holistic", "security", "dependency-debt"]:
        snapshot = read_object(POLICY_ROOT / f".config/megalinter/snapshots/{profile}.json")
        if compatibility.intersection(snapshot["selected"]):
            reject(f"Competing compatibility formatter selected by {profile}")
    fast = read_object(POLICY_ROOT / ".config/megalinter/snapshots/fast.json")
    if "PYTHON_RUFF_FORMAT" not in fast["selected"]:
        reject("Fast profile omits canonical Python formatting")
    for path in POLICY_ROOT.glob(".mega-linter*.yml"):
        config = yaml.safe_load(path.read_text(encoding="utf-8"))
        if config.get("APPLY_FIXES", "none") != "none":
            reject(f"Default profile grants source mutation: {path.name}")
    hook = (POLICY_ROOT / ".config/lint/commits/lint-staged.config.mjs").read_text(encoding="utf-8")
    if "formatter_ownership.py check" not in hook or any(
        flag in hook for flag in ["--write", "--fix"]
    ):
        reject("Staged formatter hook must dispatch canonical checks only")
    tasks = yaml.safe_load((POLICY_ROOT / "Taskfile.yml").read_text(encoding="utf-8"))["tasks"]
    for name, command in [("check", "check"), ("preview", "preview"), ("write", "write")]:
        if tasks[f"formatters:{name}"]["cmds"] != [
            f"python3 scripts/formatter_ownership.py {command}"
        ]:
            reject(f"Formatter task drift: {name}")


def main(arguments: list[str] | None = None) -> int:  # noqa: PLR0912 - public command dispatcher
    """Keep check, explicit local writes, review previews and editor generation separate."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "command", choices=["plan", "check", "write", "preview", "policy", "vscode"]
    )
    parser.add_argument("--workspace", type=Path, default=Path())
    parser.add_argument(
        "--generate", action="store_true", help="Explicitly regenerate VS Code projections"
    )
    parser.add_argument(
        "--staged",
        action="store_true",
        help="Read staged paths as NUL-delimited Git data, never command text",
    )
    parser.add_argument("paths", nargs="*")
    options = parser.parse_intermixed_args(arguments)
    try:
        workspace = options.workspace.resolve(strict=True)
        if options.command == "preview":
            invalidate_preview(workspace)
        policy = load_policy()
        if options.staged:
            if options.command != "check" or options.paths:
                reject(
                    "--staged is a check-only path source and cannot combine with explicit paths"
                )
            raw = git(
                workspace, "diff", "--cached", "--name-only", "--diff-filter=ACMR", "-z", "--"
            )
            options.paths = [value.decode("utf-8") for value in raw.split(b"\0") if value]
            if not options.paths:
                print(
                    json.dumps(
                        {
                            "schema_version": 1,
                            "mode": "check",
                            "results": [],
                            "source_mutation": False,
                        }
                    )
                )
                return 0
        if options.command == "policy":
            validate_surfaces(policy)
            result, code = (
                {
                    "schema_version": 1,
                    "policy": policy["id"],
                    "version": policy["version"],
                    "state": "valid",
                },
                0,
            )
        elif options.command == "vscode":
            if options.generate and os.environ.get("CI", "").lower() not in {"", "0", "false"}:
                reject("Editor generation is an explicit local operation; CI validates only")
            result = editor(workspace, policy, write=options.generate)
            code = int(bool(result["drift"]) and not options.generate)
        elif options.command == "preview":
            code, result = preview(workspace, policy, options.paths)
        else:
            paths = source_paths(workspace, options.paths)
            if options.command == "plan":
                result = {
                    "schema_version": 1,
                    "policy": policy["id"],
                    "results": [decision(workspace, policy, path) for path in paths],
                }
                code = 0
            else:
                write = options.command == "write"
                if write and os.environ.get("CI", "").lower() not in {"", "0", "false"}:
                    reject("Explicit source writes are forbidden in CI; use check or preview")
                code, result = evaluate(workspace, policy, paths, write=write)
        print(json.dumps(result, indent=2))
        return code  # noqa: TRY300 - every successful command shares one JSON response
    except (
        OwnershipError,
        OSError,
        ValueError,
        KeyError,
        TypeError,
        subprocess.SubprocessError,
    ) as error:
        print(
            json.dumps(
                {
                    "schema_version": 1,
                    "status": "configuration_or_execution_error",
                    "reason": str(error),
                }
            )
        )
        return EXECUTION_ERROR


if __name__ == "__main__":
    sys.exit(main())
