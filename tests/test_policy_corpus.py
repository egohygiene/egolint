# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

from __future__ import annotations

import copy
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import subprocess  # nosec B404
import tempfile
import tomllib
import unittest

import yaml

ROOT = Path(__file__).resolve().parents[1]


def module(name: str):
    spec = importlib.util.spec_from_file_location(name, ROOT / "scripts" / f"{name}.py")
    assert spec is not None
    assert spec.loader is not None
    loaded = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(loaded)
    return loaded


corpus = module("validate_policy_corpus")
renderer = module("render_image_profiles")


class PolicyCorpusTests(unittest.TestCase):
    @unittest.skipUnless(os.name == "posix" and shutil.which("task"), "POSIX Task is not installed")
    def test_task_preview_treats_selected_linter_as_data_without_shell_evaluation(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            marker = root / "must-not-exist"
            capture = root / "argv.json"
            shim = root / "cargo"
            shim.write_text(
                "#!/usr/bin/env python3\nimport json, os, pathlib, sys\n"
                "pathlib.Path(os.environ['CAPTURE']).write_text(json.dumps(sys.argv))\n"
            )
            shim.chmod(0o755)
            payload = f'$(touch "{marker}")"; touch "{marker}"; #'
            environment = os.environ.copy()
            environment["PATH"] = f"{root}{os.pathsep}{environment['PATH']}"
            environment["CAPTURE"] = str(capture)
            result = subprocess.run(  # noqa: S603 -- Real Task with a controlled argv-capture shim.
                [
                    shutil.which("task"),
                    "--taskfile",
                    str(ROOT / "Taskfile.yml"),
                    "lint:fix",
                    f"LINTER={payload}",
                ],
                check=False,
                capture_output=True,
                text=True,
                env=environment,
                cwd=ROOT,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(json.loads(capture.read_text())[-1], payload)
            self.assertFalse(marker.exists())

    def test_complete_historical_ledger_has_no_unexplained_missing_inputs(self):
        ledger = corpus.validate_ledger(ROOT)
        self.assertEqual(ledger["summary"]["file_count"], 230)
        self.assertEqual(ledger["summary"]["dispositions"]["excluded-generated"], 4)
        self.assertEqual(ledger["source"]["surface_file_counts"][".config/lint"], 131)
        self.assertEqual(ledger["source"]["surface_file_counts"][".config/security"], 13)

    def test_current_tools_have_owner_classification_and_no_execution_claim(self):
        inventory = corpus.build_inventory(ROOT, corpus.validate_ledger(ROOT))
        tools = {t["id"]: t for t in inventory["tools"]}
        self.assertEqual(tools["PYTHON_BLACK"]["classification"], "compatibility-only")
        self.assertEqual(tools["PYTHON_RUFF"]["classification"], "adaptive-profile-specific")
        self.assertEqual(tools["reuse"]["classification"], "native-adapter-only")
        self.assertTrue(all(t["owner"] and t["policy_source"] for t in tools.values()))
        self.assertNotIn("passed", {t["qualification"] for t in tools.values()})

    def test_inventory_rejects_duplicate_missing_and_escaping_counterparts(self):
        original = corpus.read_json(ROOT, corpus.LEDGER)
        mutations = [
            lambda x: x["files"].append(copy.deepcopy(x["files"][0])),
            lambda x: x["files"][0].update(canonical_path="../outside"),
            lambda x: x["files"][0].update(canonical_path="missing-input"),
            lambda x: x["files"][0].update(source_sha256="invented"),
        ]
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            for record in original["files"]:
                if record["canonical_path"]:
                    target = root / record["canonical_path"]
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_bytes(b"placeholder")
            ledger_path = root / corpus.LEDGER
            ledger_path.parent.mkdir(parents=True)
            for mutate in mutations:
                value = copy.deepcopy(original)
                mutate(value)
                ledger_path.write_text(json.dumps(value))
                with self.assertRaises(ValueError):  # noqa: PT027 -- The suite uses unittest without pytest.
                    corpus.validate_ledger(root)

    def test_image_projection_discovers_consumer_sources_without_self_exceptions(self):
        source_bytes = (ROOT / ".config/lint/python/ruff.toml").read_bytes()
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            boundary = renderer.consumer_boundary(ROOT)
            for path in [
                *boundary["native_exceptions"],
                ".config/dogfood/consumer-exceptions.json",
            ]:
                target = root / path
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / path, target)
            profiles = root / "profiles"
            profiles.mkdir()
            for name, source in [
                ("holistic.yml", ".mega-linter.yml"),
                ("fast.yml", ".mega-linter.fast.yml"),
                ("security.yml", ".mega-linter.security.yml"),
                ("dependency-debt.yml", ".mega-linter.dependency-debt.yml"),
            ]:
                shutil.copyfile(ROOT / source, profiles / name)
            renderer.render_directory(profiles, root)
            for profile in profiles.iterdir():
                document = yaml.safe_load(profile.read_text())
                self.assertNotIn("EXTENDS", document)
                self.assertEqual(document["APPLY_FIXES"], "none")
                self.assertEqual(document["REPORT_OUTPUT_FOLDER"], ".reports/egolint")
                self.assertTrue(document["JSON_REPORTER"])
                self.assertTrue(document["SARIF_REPORTER"])
                self.assertTrue(document["MARKDOWN_SUMMARY_REPORTER"])
                pattern = re.compile(document["FILTER_REGEX_EXCLUDE"])
                for authored in [
                    "schemas/project.json",
                    "tests/fixtures/valid.py",
                    "assets/identity/handwritten.md",
                    "src/main.py",
                ]:
                    self.assertIsNone(pattern.search(authored), (profile.name, authored))
                for generated in [
                    ".reports/egolint/raw.json",
                    "vendor/pkg/main.py",
                    "nested/node_modules/pkg/index.js",
                ]:
                    self.assertIsNotNone(pattern.search(generated))
                self.assertNotIn("SPELL_CSPELL_FILTER_REGEX_INCLUDE", document)
                self.assertIn(".md", document["SPELL_CSPELL_FILE_EXTENSIONS"])
                for key, value in document.items():
                    if key.endswith("_FILTER_REGEX_EXCLUDE"):
                        self.assertNotIn("tests/fixtures", str(value), key)
                    if key.endswith("_RULES_PATH"):
                        self.assertTrue(str(value).startswith("/opt/egolint/"), (key, value))
            ruff = tomllib.loads((root / ".config/lint/python/ruff.toml").read_text())
            self.assertNotIn("per-file-ignores", ruff["lint"])
            self.assertNotIn("tests/fixtures/negative", ruff["extend-exclude"])
            markdown = (root / ".markdownlintignore").read_text()
            self.assertNotIn("\nCONTINUITY.md\n", markdown)
            self.assertNotIn("\ntests/fixtures/negative/\n", markdown)
            for relative in boundary["native_exceptions"]:
                contents = (root / relative).read_text()
                self.assertNotIn("tests/fixtures/negative", contents, relative)
                if relative.endswith(".toml"):
                    tomllib.loads(contents)
            biome = json.loads(
                (root / ".config/lint/javascript/biome.package-quality.json").read_text()
            )
            self.assertNotIn(
                "!schemas/repository-presentation.schema.json",
                biome["files"]["includes"],
            )
        self.assertEqual((ROOT / ".config/lint/python/ruff.toml").read_bytes(), source_bytes)

    def test_native_projection_rejects_symlink_escape(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            outside = root / "outside"
            outside.mkdir()
            policy = root / "policy"
            policy.mkdir()
            (policy / ".config").symlink_to(outside, target_is_directory=True)
            with self.assertRaises(ValueError):  # noqa: PT027 -- The suite uses unittest without pytest.
                renderer.render_native_policy(
                    policy,
                    {"native_exceptions": {".config/lint/python/ruff.toml": "self-only"}},
                )


if __name__ == "__main__":
    unittest.main()
