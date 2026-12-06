# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT
"""Qualify real formatter transforms and reviewed native patch application.

These controls never install providers. Normal source discovery reports an
explicit skip if the optional development tools are absent. Set
EGOLINT_REQUIRE_FORMATTERS=1 and EGOLINT_FORMATTER_APPLY_BINARY to require the
complete local qualification rather than treating absent providers as a pass.
"""

from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile
from typing import ClassVar, cast
import unittest

ROOT = Path(__file__).resolve().parents[1]
RUNNER = ROOT / "scripts/formatter_ownership.py"
BIOME = ROOT / "node_modules/@biomejs/biome/bin/biome"
PRETTIER = ROOT / "node_modules/prettier/bin/prettier.cjs"
LINT_STAGED = ROOT / "node_modules/lint-staged/bin/lint-staged.js"


class RealFormatterParityTests(unittest.TestCase):
    """Exercise public runner commands against actual pinned development tools."""

    environment: ClassVar[dict[str, str]]
    apply_binary: ClassVar[str]

    @classmethod
    def setUpClass(cls) -> None:
        cls.environment = dict(os.environ)
        cls.environment.update(CI="false", RUSTUP_TOOLCHAIN="1.85.1")
        cls.apply_binary = cls.environment.get("EGOLINT_FORMATTER_APPLY_BINARY", "")
        missing = [
            name for name in ("node", "ruff", "shfmt", "rustfmt", "git") if not shutil.which(name)
        ]
        missing.extend(
            str(p.relative_to(ROOT)) for p in (BIOME, PRETTIER, LINT_STAGED) if not p.is_file()
        )
        if not cls.apply_binary or not Path(cls.apply_binary).is_file():
            missing.append("EGOLINT_FORMATTER_APPLY_BINARY")
        if missing:
            reason = "Real formatter qualification unavailable: " + ", ".join(missing)
            if cls.environment.get("EGOLINT_REQUIRE_FORMATTERS") == "1":
                raise RuntimeError(reason)
            raise unittest.SkipTest(reason)

    def workspace(self, *, package: bool = False) -> Path:
        temporary = tempfile.TemporaryDirectory(prefix="egolint-real-formatter-")
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name)
        if package:
            (root / "package.json").write_text(
                json.dumps({"name": "formatter-fixture", "version": "0.1.0", "private": True})
            )
            (root / "egolint.javascript-package-quality.json").write_text(
                json.dumps(
                    {
                        "schema_version": 1,
                        "profile": "base",
                        "package_path": ".",
                        "publication": "private",
                    }
                )
            )
        return root

    def invoke(
        self, root: Path, command: str, *paths: str, ci: bool = False
    ) -> tuple[subprocess.CompletedProcess[bytes], dict[str, object]]:
        environment = dict(self.environment)
        environment["CI"] = "true" if ci else "false"
        result = subprocess.run(  # noqa: S603 - Fixed runner and controlled fixture arguments.
            [sys.executable, str(RUNNER), command, "--workspace", str(root), *paths],
            env=environment,
            capture_output=True,
            check=False,
            timeout=90,
        )
        self.assertTrue(result.stdout, result.stderr)
        payload = json.loads(result.stdout)
        self.assertIsInstance(payload, dict, result.stdout)
        return result, cast("dict[str, object]", payload)

    def native(self, root: Path, *arguments: str) -> subprocess.CompletedProcess[bytes]:
        return subprocess.run(  # noqa: S603 - Explicitly supplied shipping binary, fixed apply CLI.
            [self.apply_binary, "--workspace", str(root), "apply-fix", *arguments],
            env=self.environment,
            capture_output=True,
            check=False,
            timeout=90,
        )

    def git(self, root: Path, *arguments: str) -> bytes:
        result = subprocess.run(  # noqa: S603 - Controlled Git operations in a temporary repository.
            [
                shutil.which("git") or "git",
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.autocrlf=false",
                *arguments,
            ],
            cwd=root,
            env=self.environment,
            capture_output=True,
            check=False,
            timeout=60,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout

    @staticmethod
    def snapshot(root: Path, paths: list[str]) -> dict[str, tuple[bytes, int]]:
        return {
            name: ((root / name).read_bytes(), stat.S_IMODE((root / name).stat().st_mode))
            for name in paths
        }

    def provider_output(
        self, root: Path, relative: str, owner: str, source: bytes, *, editor: bool = False
    ) -> bytes:
        path = root / relative
        settings = (
            json.loads((root / "integrations/vscode/settings.json").read_text()) if editor else {}
        )
        if owner == "ruff":
            argv = [
                "ruff",
                "format",
                "--no-cache",
                "--config",
                str(root / settings["ruff.configuration"])
                if editor
                else str(ROOT / ".config/lint/python/ruff.toml"),
                "--stdin-filename",
                str(path),
                "-",
            ]
            if not editor:
                argv[2:2] = ["--no-force-exclude", "--no-respect-gitignore"]
        elif owner == "biome":
            configuration = (
                root / settings["biome.configurationPath"]
                if editor
                else ROOT / ".config/lint/javascript/biome.package-quality.json"
            )
            argv = [
                "node",
                str(BIOME),
                "format",
                "--config-path",
                str(configuration),
                "--stdin-file-path",
                str(path),
            ]
        elif owner == "prettier":
            configuration = (
                Path(settings["prettier.configPath"])
                if editor
                else ROOT / ".config/lint/javascript/prettier.config.mjs"
            )
            argv = [
                "node",
                str(PRETTIER),
                "--ignore-path",
                str(root / settings["prettier.ignorePath"]) if editor else os.devnull,
                "--config",
                str(configuration),
                "--stdin-filepath",
                str(path),
            ]
        elif owner == "shfmt":
            argv = ["shfmt", "--filename", str(path)]
        elif owner == "rustfmt":
            argv = [
                "rustfmt",
                "--edition",
                "2024",
                "--config-path",
                str(ROOT / ".config/lint/rust/rustfmt.toml"),
                "--emit",
                "stdout",
            ]
        else:
            self.fail(f"Unexpected fixture owner {owner}")
        result = subprocess.run(  # noqa: S603 - Explicit real providers and controlled fixture stdin.
            argv,
            cwd=root,
            env=self.environment,
            input=source,
            capture_output=True,
            check=False,
            timeout=60,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout

    def roundtrip(
        self, relative: str, owner: str, source: bytes, *, package: bool = False, mode: int = 0o644
    ) -> None:
        root = self.workspace(package=package)
        target = root / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(source)
        target.chmod(mode)
        expected = self.provider_output(root, relative, owner, source)
        self.assertNotEqual(source, expected, "Fixture must expose real formatting drift")
        before = self.snapshot(root, [relative])
        checked, report = self.invoke(root, "check", relative)
        self.assertEqual(checked.returncode, 1, checked.stdout)
        self.assertFalse(report["source_mutation"])
        results = cast("list[dict[str, object]]", report["results"])
        self.assertEqual(len(results), 1)
        self.assertEqual(results[0]["formatter"], owner)
        self.assertEqual(results[0]["status"], "formatting_required")
        self.assertEqual(self.snapshot(root, [relative]), before)
        written, report = self.invoke(root, "write", relative)
        self.assertEqual(written.returncode, 0, written.stdout)
        self.assertTrue(report["source_mutation"])
        self.assertEqual(target.read_bytes(), expected)
        self.assertEqual(stat.S_IMODE(target.stat().st_mode), mode)
        after = self.snapshot(root, [relative])
        checked, report = self.invoke(root, "check", relative)
        self.assertEqual(checked.returncode, 0, checked.stdout)
        self.assertEqual(cast("list[dict[str, object]]", report["results"])[0]["status"], "passed")
        self.assertEqual(self.snapshot(root, [relative]), after)
        written, report = self.invoke(root, "write", relative)
        self.assertEqual(written.returncode, 0, written.stdout)
        self.assertFalse(report["source_mutation"])
        self.assertEqual(self.snapshot(root, [relative]), after)

    def test_ruff_python_actual_roundtrip(self) -> None:
        self.roundtrip("source.py", "ruff", b"def answer( ):\n return(1+2)\n")

    def test_prettier_javascript_class_actual_roundtrip(self) -> None:
        self.roundtrip("source.js", "prettier", b"const result={items:[1,2]};\n")

    def test_biome_javascript_package_actual_roundtrip(self) -> None:
        self.roundtrip("source.js", "biome", b"const result={items:[1,2]};\n", package=True)

    def test_prettier_json_class_actual_roundtrip(self) -> None:
        self.roundtrip("source.json", "prettier", b'{"answer":42,"items":[1,2]}\n')

    def test_biome_json_package_actual_roundtrip(self) -> None:
        self.roundtrip("source.json", "biome", b'{"answer":42,"items":[1,2]}\n', package=True)

    def test_prettier_yaml_actual_roundtrip(self) -> None:
        self.roundtrip("source.yaml", "prettier", b"name:   example\nitems: [one,two]\n")

    def test_prettier_markdown_actual_roundtrip(self) -> None:
        self.roundtrip("source.md", "prettier", b"# Example\n\n-   one\n-    two\n")

    def test_shfmt_executable_actual_roundtrip(self) -> None:
        self.roundtrip(
            "source.sh", "shfmt", b"#!/usr/bin/env bash\nif true;then\necho hello\nfi\n", mode=0o755
        )

    def test_rustfmt_native_actual_roundtrip(self) -> None:
        self.roundtrip("source.rs", "rustfmt", b"pub fn answer( )->i32{1+2}\n")

    def test_one_invalid_source_prevents_partial_write(self) -> None:
        root = self.workspace()
        (root / "good.py").write_bytes(b"def answer( ):\n return(1+2)\n")
        (root / "invalid.js").write_bytes(b"function invalid( {\n")
        before = self.snapshot(root, ["good.py", "invalid.js"])
        result, report = self.invoke(root, "write", "good.py", "invalid.js")
        self.assertEqual(result.returncode, 3, result.stdout)
        self.assertFalse(report["source_mutation"])
        self.assertEqual(self.snapshot(root, ["good.py", "invalid.js"]), before)

    def test_ci_write_refusal_preserves_real_unformatted_source(self) -> None:
        root = self.workspace()
        (root / "source.py").write_bytes(b"def answer( ):\n return(1+2)\n")
        before = self.snapshot(root, ["source.py"])
        result, report = self.invoke(root, "write", "source.py", ci=True)
        self.assertEqual(result.returncode, 3, result.stdout)
        self.assertIn("CI", cast("str", report["reason"]))
        self.assertEqual(self.snapshot(root, ["source.py"]), before)

    def test_actual_lint_staged_preserves_staged_filename_selection_and_never_writes_source(
        self,
    ) -> None:
        for relative_paths in (False, True):
            with self.subTest(relative_paths=relative_paths):
                root = self.workspace()
                names = ["source with spaces.py", "source's apostrophe.py", "-leading.py"]
                for name in names:
                    (root / name).write_bytes(b"def answer( ):\n return(1+2)\n")
                (root / "unstaged invalid.py").write_bytes(b"def invalid( {\n")
                scripts = root / "scripts"
                scripts.mkdir()
                capture = scripts / "arguments.json"
                captured_report = scripts / "report.json"
                # Observe the public dispatcher argv before delegating to the real
                # runner and its real providers. This is not a formatter substitute.
                (scripts / "formatter_ownership.py").write_text(
                    "import contextlib, io, json, pathlib, runpy, sys\n"
                    f"pathlib.Path({str(capture)!r}).write_text(json.dumps(sys.argv[1:]))\n"
                    "buffer = io.StringIO()\n"
                    "status = 0\n"
                    "with contextlib.redirect_stdout(buffer):\n"
                    "    try:\n"
                    f"        runpy.run_path({str(RUNNER)!r}, run_name='__main__')\n"
                    "    except SystemExit as result:\n"
                    "        status = result.code\n"
                    f"pathlib.Path({str(captured_report)!r}).write_text(buffer.getvalue())\n"
                    "print(buffer.getvalue(), end='')\n"
                    "raise SystemExit(status)\n"
                )
                self.git(root, "init", "--quiet")
                self.git(root, "config", "user.name", "Formatter fixture")
                self.git(root, "config", "user.email", "formatter@example.invalid")
                self.git(root, "add", "--", *names)
                before = self.snapshot(root, [*names, "unstaged invalid.py"])
                index_before = (root / ".git/index").read_bytes()
                arguments = [
                    "node",
                    str(LINT_STAGED),
                    "--cwd",
                    str(root),
                    "--config",
                    str(ROOT / ".config/lint/commits/lint-staged.config.mjs"),
                    "--no-stash",
                    "--no-revert",
                    "--verbose",
                ]
                if relative_paths:
                    arguments.append("--relative")
                result = subprocess.run(  # noqa: S603 - Installed lint-staged CLI, controlled fixtures.
                    arguments,
                    cwd=root,
                    env=self.environment,
                    capture_output=True,
                    check=False,
                    timeout=90,
                )
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertTrue(capture.is_file(), result.stdout + result.stderr)
                received = json.loads(capture.read_text())
                self.assertEqual(received, ["check", "--workspace", ".", "--staged"])
                report = json.loads(captured_report.read_text())
                self.assertCountEqual([item["path"] for item in report["results"]], names)
                self.assertTrue(all(item["formatter"] == "ruff" for item in report["results"]))
                self.assertTrue(
                    all(item["status"] == "formatting_required" for item in report["results"])
                )
                self.assertFalse(report["source_mutation"])
                self.assertIn(b'"formatting_required"', result.stdout + result.stderr)
                self.assertNotIn(
                    b'"configuration_or_execution_error"', result.stdout + result.stderr
                )
                self.assertEqual(self.snapshot(root, [*names, "unstaged invalid.py"]), before)
                self.assertEqual((root / ".git/index").read_bytes(), index_before)

    def test_generated_editor_output_matches_selected_provider_and_validation_is_read_only(
        self,
    ) -> None:
        for package, owner in ((False, "prettier"), (True, "biome")):
            with self.subTest(package=package):
                root = self.workspace(package=package)
                source = b"const result={items:[1,2]};\n"
                (root / "source.js").write_bytes(source)
                generated, report = self.invoke(root, "vscode", "--generate")
                self.assertEqual(generated.returncode, 0, generated.stdout)
                self.assertFalse(
                    (root / ".config").exists(), "Thin consumer needs no copied policy"
                )
                expected = self.provider_output(root, "source.js", owner, source, editor=True)
                written, _ = self.invoke(root, "write", "source.js")
                self.assertEqual(written.returncode, 0, written.stdout)
                self.assertEqual((root / "source.js").read_bytes(), expected)
                valid, _ = self.invoke(root, "vscode")
                self.assertEqual(valid.returncode, 0, valid.stdout)
                settings_path = root / "integrations/vscode/settings.json"
                settings = json.loads(settings_path.read_text())
                settings["[javascript]"]["editor.defaultFormatter"] = "unrelated.example"
                settings_path.write_text(json.dumps(settings))
                before = settings_path.read_bytes()
                invalid, report = self.invoke(root, "vscode")
                self.assertEqual(invalid.returncode, 1, invalid.stdout)
                self.assertIn(
                    "integrations/vscode/settings.json", cast("list[str]", report["drift"])
                )
                self.assertEqual(settings_path.read_bytes(), before)
                refused, _ = self.invoke(root, "vscode", "--generate", ci=True)
                self.assertEqual(refused.returncode, 3, refused.stdout)
                self.assertEqual(settings_path.read_bytes(), before)
                (root / "egolint.formatters.json").write_text(
                    json.dumps(
                        {
                            "schema_version": 1,
                            "exclusions": [
                                {
                                    "patterns": ["tests/fixtures/**"],
                                    "reason": "Preserve authored fixtures",
                                }
                            ],
                        }
                    )
                )
                fixture = root / "tests/fixtures/authored.js"
                fixture.parent.mkdir(parents=True)
                fixture.write_bytes(source)
                fixture_before = self.snapshot(root, ["tests/fixtures/authored.js"])
                generated, _ = self.invoke(root, "vscode", "--generate")
                self.assertEqual(generated.returncode, 0, generated.stdout)
                self.assertEqual(
                    self.provider_output(
                        root, "tests/fixtures/authored.js", owner, source, editor=True
                    ),
                    source,
                )
                excluded, report = self.invoke(root, "write", "tests/fixtures/authored.js")
                self.assertEqual(excluded.returncode, 0, excluded.stdout)
                self.assertFalse(report["source_mutation"])
                self.assertEqual(
                    self.snapshot(root, ["tests/fixtures/authored.js"]), fixture_before
                )

    def test_thin_consumer_generated_ruff_config_obeys_only_owned_exclusions(self) -> None:
        root = self.workspace()
        source = b"def answer( ):\n return(1+2)\n"
        names = ["source.py", "tests/fixtures/authored.py"]
        for name in names:
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(source)
        generated, _ = self.invoke(root, "vscode", "--generate")
        self.assertEqual(generated.returncode, 0, generated.stdout)
        self.assertFalse((root / ".config").exists())
        for name in names:
            with self.subTest(path=name):
                editor_output = self.provider_output(root, name, "ruff", source, editor=True)
                expected = self.provider_output(root, name, "ruff", source)
                self.assertNotEqual(editor_output, source)
                self.assertEqual(editor_output, expected)
                written, _ = self.invoke(root, "write", name)
                self.assertEqual(written.returncode, 0, written.stdout)
                self.assertEqual((root / name).read_bytes(), editor_output)
        (root / "egolint.formatters.json").write_text(
            json.dumps(
                {
                    "schema_version": 1,
                    "exclusions": [
                        {"patterns": ["tests/fixtures/**"], "reason": "Preserve authored fixtures"}
                    ],
                }
            )
        )
        fixture = root / names[1]
        fixture.write_bytes(source)
        before = self.snapshot(root, [names[1]])
        generated, _ = self.invoke(root, "vscode", "--generate")
        self.assertEqual(generated.returncode, 0, generated.stdout)
        self.assertEqual(self.provider_output(root, names[1], "ruff", source, editor=True), source)
        checked, report = self.invoke(root, "write", names[1])
        self.assertEqual(checked.returncode, 0, checked.stdout)
        self.assertFalse(report["source_mutation"])
        self.assertEqual(self.snapshot(root, [names[1]]), before)

    def test_preview_and_editor_hardlinks_preserve_source_and_failure_invalidates_old_proof(
        self,
    ) -> None:
        root = self.workspace()
        sources = {
            "source.py": b"def answer( ):\n return(1+2)\n",
            "victim.txt": b"Preserve tracked victim bytes.\n",
            ".gitignore": b".reports/\n",
        }
        for name, content in sources.items():
            (root / name).write_bytes(content)
        self.git(root, "init", "--quiet")
        self.git(root, "config", "user.name", "Formatter fixture")
        self.git(root, "config", "user.email", "formatter@example.invalid")
        self.git(root, "add", "--all", "--")
        self.git(root, "commit", "--quiet", "-m", "Preview lifecycle baseline")
        artifacts = [
            root / ".reports/egolint/fixes.patch",
            root / ".reports/egolint/formatter-preview.json",
        ]
        artifacts[0].parent.mkdir(parents=True)
        victim = root / "victim.txt"
        for artifact in artifacts:
            artifact.hardlink_to(victim)
        before = self.snapshot(root, list(sources))
        index_before = (root / ".git/index").read_bytes()
        successful, report = self.invoke(root, "preview")
        self.assertEqual(successful.returncode, 0, successful.stdout)
        self.assertFalse(report["source_mutation"])
        self.assertEqual(self.snapshot(root, list(sources)), before)
        self.assertEqual((root / ".git/index").read_bytes(), index_before)
        for artifact in artifacts:
            self.assertTrue(artifact.is_file())
            self.assertNotEqual(artifact.stat().st_ino, victim.stat().st_ino)
        other = artifacts[0].parent / "other-evidence.json"
        other.write_bytes(b"Retain unrelated evidence.\n")
        invalid = root / "egolint.javascript-package-quality.json"
        invalid.write_bytes(b"{ invalid manifest\n")
        self.git(root, "add", "--", invalid.name)
        self.git(root, "commit", "--quiet", "-m", "Malformed consumer manifest")
        before_failure = self.snapshot(root, [*sources, invalid.name])
        failed, _ = self.invoke(root, "preview")
        self.assertEqual(failed.returncode, 3, failed.stdout)
        self.assertTrue(all(not path.exists() for path in artifacts))
        self.assertEqual(other.read_bytes(), b"Retain unrelated evidence.\n")
        self.assertEqual(self.snapshot(root, [*sources, invalid.name]), before_failure)
        editor_root = self.workspace()
        editor_victim = editor_root / "protected.txt"
        editor_victim.write_bytes(b"Preserve editor artifact victim.\n")
        settings = editor_root / "integrations/vscode/settings.json"
        settings.parent.mkdir(parents=True)
        settings.hardlink_to(editor_victim)
        editor_before = self.snapshot(editor_root, [editor_victim.name])
        generated, _ = self.invoke(editor_root, "vscode", "--generate")
        self.assertEqual(generated.returncode, 0, generated.stdout)
        self.assertEqual(self.snapshot(editor_root, [editor_victim.name]), editor_before)
        self.assertNotEqual(settings.stat().st_ino, editor_victim.stat().st_ino)

    def test_preview_preserves_source_and_native_apply_verifies_digest_drift_modes_and_tree(
        self,
    ) -> None:
        root = self.workspace()
        sources = {
            "-source.py": b"def answer( ):\n return(1+2)\n",
            "script.sh": b"#!/bin/sh\nif true;then\necho hello\nfi\n",
            "notes.txt": b"Unrelated source remains unchanged.\n",
            ".gitignore": b".reports/\n",
        }
        for name, content in sources.items():
            (root / name).write_bytes(content)
        (root / "script.sh").chmod(0o755)
        self.git(root, "init", "--quiet", "--object-format=sha1")
        self.git(root, "config", "user.name", "Formatter fixture")
        self.git(root, "config", "user.email", "formatter@example.invalid")
        self.git(root, "config", "core.filemode", "true")
        self.git(root, "add", "--all", "--")
        self.git(root, "commit", "--quiet", "-m", "Synthetic formatter baseline")
        before = self.snapshot(root, list(sources))
        index_before = (root / ".git/index").read_bytes()
        base_tree = self.git(root, "write-tree").decode().strip()
        result, report = self.invoke(root, "preview")
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertFalse(report["source_mutation"])
        self.assertEqual(self.snapshot(root, list(sources)), before)
        self.assertEqual((root / ".git/index").read_bytes(), index_before)
        proof = cast("dict[str, object]", report["preview"])
        patch = root / cast("str", proof["patch_path"])
        self.assertTrue(proof["changed"])
        self.assertEqual(hashlib.sha256(patch.read_bytes()).hexdigest(), proof["patch_sha256"])
        self.assertEqual(self.git(root, "rev-parse", "HEAD").decode().strip(), proof["base_commit"])
        arguments = [
            "--patch-sha256",
            cast("str", proof["patch_sha256"]),
            "--base-commit",
            cast("str", proof["base_commit"]),
            "--post-tree",
            cast("str", proof["post_tree"]),
        ]
        wrong_digest = list(arguments)
        wrong_digest[1] = "0" * 64
        rejected = self.native(root, *wrong_digest)
        self.assertNotEqual(rejected.returncode, 0, rejected.stdout)
        self.assertEqual(self.snapshot(root, list(sources)), before)
        self.assertEqual((root / ".git/index").read_bytes(), index_before)
        (root / "notes.txt").write_bytes(b"Real unrelated source drift.\n")
        drifted = self.snapshot(root, list(sources))
        rejected = self.native(root, *arguments)
        self.assertNotEqual(rejected.returncode, 0, rejected.stdout)
        self.assertEqual(self.snapshot(root, list(sources)), drifted)
        (root / "notes.txt").write_bytes(sources["notes.txt"])
        applied = self.native(root, *arguments)
        self.assertEqual(applied.returncode, 0, applied.stderr)
        self.assertEqual(self.git(root, "write-tree").decode().strip(), proof["post_tree"])
        self.assertEqual(
            (root / "-source.py").read_bytes(),
            self.provider_output(root, "-source.py", "ruff", sources["-source.py"]),
        )
        self.assertEqual(
            (root / "script.sh").read_bytes(),
            self.provider_output(root, "script.sh", "shfmt", sources["script.sh"]),
        )
        # Git binds the executable role (100755), not group/other permission
        # bits; native Git apply honors the caller's secure umask on rewrite.
        self.assertTrue((root / "script.sh").stat().st_mode & stat.S_IXUSR)
        self.assertTrue(
            self.git(root, "ls-files", "--stage", "--", "script.sh").startswith(b"100755 ")
        )
        self.assertEqual((root / "notes.txt").read_bytes(), sources["notes.txt"])
        self.git(root, "apply", "--reverse", "--check", "--index", "--binary", str(patch))
        self.git(root, "apply", "--reverse", "--index", "--binary", str(patch))
        self.assertEqual(self.git(root, "write-tree").decode().strip(), base_tree)
        self.assertEqual({name: (root / name).read_bytes() for name in sources}, sources)
        self.assertTrue((root / "script.sh").stat().st_mode & stat.S_IXUSR)
        self.assertTrue(
            self.git(root, "ls-files", "--stage", "--", "script.sh").startswith(b"100755 ")
        )

    @unittest.skipUnless(os.name == "posix", "Symlink capability is POSIX-specific")
    def test_unsafe_traversal_and_symlink_refusal_preserve_source(self) -> None:
        root = self.workspace()
        (root / "source.py").write_bytes(b"def answer( ):\n return(1+2)\n")
        outside = self.workspace()
        external = outside / "external.py"
        external.write_bytes(b"def outside( ):\n return(1+2)\n")
        (root / "linked.py").symlink_to(external)
        original = external.read_bytes()
        for path in ("../outside.py", str(external), "linked.py"):
            with self.subTest(path=path):
                result, report = self.invoke(root, "write", path)
                self.assertEqual(result.returncode, 3, result.stdout)
                self.assertEqual(report["status"], "configuration_or_execution_error")
                self.assertEqual(external.read_bytes(), original)
                self.assertEqual(
                    (root / "source.py").read_bytes(), b"def answer( ):\n return(1+2)\n"
                )


if __name__ == "__main__":
    unittest.main()
