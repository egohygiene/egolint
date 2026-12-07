# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT
"""Prove ownership boundaries independently of optional formatter installations."""

from __future__ import annotations

from copy import deepcopy
import importlib.util
import json
from pathlib import Path
import tempfile
from typing import Any
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "formatter_ownership", ROOT / "scripts/formatter_ownership.py"
)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError("Formatter ownership module is unavailable")
ownership = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ownership)


class FormatterOwnershipTests(unittest.TestCase):
    """Selection, drift, preservation and hostile path/schema controls."""

    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory(prefix="egolint-ownership-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.policy = ownership.load_policy()

    def source(self, name: str, data: str = "sample\n") -> Path:
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(data, encoding="utf-8")
        return path

    def manifest(self, **changes: Any) -> None:
        value = {
            "schema_version": 1,
            "profile": "base",
            "package_path": ".",
            "publication": "private",
            **changes,
        }
        self.source("egolint.javascript-package-quality.json", json.dumps(value))
        directory = (
            value["package_path"]
            if isinstance(value["package_path"], str) and value["package_path"] != "../outside"
            else "."
        )
        if not Path(directory).is_absolute():
            self.source(f"{directory}/package.json", '{"private":true}')

    def resolve(self, name: str) -> dict[str, Any]:
        return ownership.decision(self.root, self.policy, Path(name))

    def test_schema_and_effective_integrations(self) -> None:
        schema = json.loads((ROOT / "schemas/formatter-ownership.schema.json").read_text())
        self.assertTrue(set(schema["required"]).issubset(self.policy))
        self.assertTrue(set(self.policy).issubset(schema["properties"]))
        self.assertEqual(self.policy["precedence"], schema["properties"]["precedence"]["const"])
        overlay_schema = json.loads((ROOT / "schemas/formatter-overlay.schema.json").read_text())
        self.assertTrue(
            set(overlay_schema["required"]).issubset(
                json.loads((ROOT / "egolint.formatters.json").read_text())
            )
        )
        ownership.validate_surfaces(self.policy)

    def test_one_default_covers_the_supported_catalog(self) -> None:
        extensions = [
            extension for item in self.policy["file_classes"] for extension in item["extensions"]
        ]
        self.assertEqual(len(extensions), len(set(extensions)))
        for name, owner in [
            ("a.py", "ruff"),
            ("a.tsx", "prettier"),
            ("a.json", "prettier"),
            ("a.yaml", "prettier"),
            ("a.md", "prettier"),
            ("a.sh", "shfmt"),
            ("a.rs", "rustfmt"),
        ]:
            self.assertEqual(self.resolve(name)["formatter"], owner)
        self.assertEqual(self.resolve("legacy.sass")["state"], "lint_only")

    def test_package_override_has_a_real_nested_scope_and_ignore_precedence(self) -> None:
        self.manifest(package_path="packages/frontend", ignore=["packages/frontend/preserved.json"])
        self.assertEqual(self.resolve("packages/frontend/view.tsx")["formatter"], "biome")
        self.assertEqual(self.resolve("view.tsx")["formatter"], "prettier")
        self.assertEqual(self.resolve("packages/frontend/preserved.json")["state"], "excluded")
        self.assertEqual(self.resolve("packages/frontend/data.json5")["formatter"], "prettier")
        with self.assertRaisesRegex(ownership.OwnershipError, "workspace folder"):
            ownership.editor_files(self.root, self.policy)

    def test_self_preservation_is_an_explicit_consumer_overlay(self) -> None:
        for name in [
            "schemas/authored.json",
            "tests/fixtures/authored.py",
            "vendor/authored.ts",
            "audits/current.md",
        ]:
            self.assertEqual(self.resolve(name)["state"], "selected")
        self.source(
            "egolint.formatters.json",
            json.dumps(
                {
                    "schema_version": 1,
                    "exclusions": [
                        {
                            "patterns": ["tests/fixtures/**"],
                            "reason": "Intentionally preserved fixture bytes",
                        }
                    ],
                }
            ),
        )
        self.assertEqual(self.resolve("tests/fixtures/authored.py")["state"], "excluded")
        self.assertEqual(self.resolve("src/authored.py")["state"], "selected")
        self.assertEqual(self.resolve("node_modules/dependency.js")["state"], "excluded")

    def test_package_ignore_is_slash_aware_and_only_applies_to_owned_classes(self) -> None:
        self.manifest(package_path="web", ignore=["web/*.{js,ts}", "docs/**", "web/*.md"])
        self.assertEqual(self.resolve("web/source.js")["state"], "excluded")
        self.assertEqual(self.resolve("web/nested/source.js")["formatter"], "biome")
        self.assertEqual(self.resolve("docs/source.js")["formatter"], "prettier")
        self.assertEqual(self.resolve("web/README.md")["formatter"], "prettier")
        self.assertFalse(ownership.matches("web/nested/source.js", "web/*.js"))
        self.assertTrue(ownership.matches("web/nested/source.js", "web/**/*.js"))

    def test_manifest_shape_types_and_metadata_match_package_quality(self) -> None:
        for changes in [
            {"schema_version": True},
            {"profile": []},
            {"publication": {}},
            {"package_path": "../outside"},
            {"ignore": [" "]},
            {"ignore": ["folder\\*"]},
            {"ignore": ["../outside"]},
            {"ignore": ["a", "a"]},
        ]:
            with self.subTest(changes=changes):
                self.manifest(**changes)
                with self.assertRaises((ownership.OwnershipError, TypeError)):
                    ownership.package_scope(self.root, self.policy)
        self.manifest(publication="npm")
        with self.assertRaisesRegex(ownership.OwnershipError, "publication"):
            ownership.package_scope(self.root, self.policy)
        (self.root / "package.json").unlink()
        with self.assertRaisesRegex(ownership.OwnershipError, "Missing"):
            ownership.package_scope(self.root, self.policy)

    def test_symlinks_and_traversal_are_refused_but_excluded_links_are_not_read(self) -> None:
        target = self.source("source.py")
        (self.root / "linked.py").symlink_to(target)
        for name in ["linked.py", "../source.py", ".git/config"]:
            with self.assertRaises(ownership.OwnershipError):
                ownership.source_paths(self.root, [name])
        self.source(
            "egolint.formatters.json",
            json.dumps(
                {
                    "schema_version": 1,
                    "exclusions": [{"patterns": ["linked.py"], "reason": "Preserved link"}],
                }
            ),
        )
        self.assertEqual(ownership.source_paths(self.root, ["linked.py"]), [Path("linked.py")])
        self.assertEqual(self.resolve("linked.py")["state"], "excluded")

    def test_editor_generation_preserves_unowned_preferences_and_validates_without_writes(
        self,
    ) -> None:
        self.source(
            "egolint.code-workspace",
            json.dumps(
                {
                    "folders": [{"path": "."}],
                    "settings": {
                        "terminal.integrated.defaultProfile.linux": "bash",
                        "[python]": {"editor.rulers": [100]},
                    },
                }
            ),
        )
        generated = ownership.editor(self.root, self.policy, write=True)
        self.assertTrue(generated["drift"])
        data = json.loads((self.root / "egolint.code-workspace").read_text())
        self.assertEqual(data["settings"]["terminal.integrated.defaultProfile.linux"], "bash")
        self.assertEqual(data["settings"]["[python]"]["editor.rulers"], [100])
        before = {path: path.read_bytes() for path in self.root.rglob("*") if path.is_file()}
        self.assertEqual(ownership.editor(self.root, self.policy, write=False)["drift"], [])
        self.assertEqual(
            before, {path: path.read_bytes() for path in self.root.rglob("*") if path.is_file()}
        )
        settings = self.root / "integrations/vscode/settings.json"
        settings.write_text("{}")
        self.assertIn(
            "integrations/vscode/settings.json",
            ownership.editor(self.root, self.policy, write=False)["drift"],
        )
        self.assertEqual(settings.read_text(), "{}")

    def test_generated_editor_uses_explicit_owned_ignores_and_language_contributions(self) -> None:
        self.manifest()
        self.source("egolint.formatters.json", (ROOT / "egolint.formatters.json").read_text())
        generated = ownership.editor_files(self.root, self.policy)
        self.assertIn("tests/fixtures/**", generated[".egolint-ruff.toml"])
        self.assertIn("tests/fixtures/**", generated[".egolint-prettierignore"])
        self.assertIn("!tests/fixtures/**", generated[".egolint-biome.json"]["files"]["includes"])
        recommendations = generated["integrations/vscode/extensions.json"]["recommendations"]
        self.assertIn("unifiedjs.vscode-mdx", recommendations)
        self.assertIn("mrmlnc.vscode-json5", recommendations)
        self.assertFalse(
            generated["integrations/vscode/settings.json"]["editor.codeActionsOnSave"][
                "source.fixAll"
            ]
            == "always"
        )

    def test_native_only_formatters_are_explicit_execution_errors(self) -> None:
        self.source("query.sql", "select 1")
        code, result = ownership.evaluate(self.root, self.policy, [Path("query.sql")])
        self.assertEqual(code, 3)
        self.assertEqual(result["results"][0]["status"], "execution_error")
        self.assertIn("native adapter unavailable", result["results"][0]["reason"])

    def test_identity_binds_config_manifest_package_metadata_and_overlay(self) -> None:
        self.manifest()
        identity = ownership.policy_identity(self.root, self.policy, [Path("example.js")])
        self.source("package.json", '{"private":true,"version":"2.0.0"}')
        self.assertNotEqual(
            identity, ownership.policy_identity(self.root, self.policy, [Path("example.js")])
        )
        identity = ownership.policy_identity(self.root, self.policy, [Path("example.js")])
        self.source("egolint.formatters.json", '{"schema_version":1,"exclusions":[]}')
        self.assertNotEqual(
            identity, ownership.policy_identity(self.root, self.policy, [Path("example.js")])
        )

    def test_oversized_file_is_rejected_before_reading_payload(self) -> None:
        target = self.source("large.py")
        with target.open("wb") as stream:
            stream.truncate(ownership.MAX_FILE_BYTES + 1)
        code, result = ownership.evaluate(self.root, self.policy, [Path("large.py")])
        self.assertEqual(code, 3)
        self.assertIn("budget", result["results"][0]["reason"])

    def test_atomic_output_never_overwrites_a_hardlinked_source(self) -> None:
        source = self.source("protected.py", "preserve exact source\n")
        artifact = self.root / "artifact.json"
        artifact.hardlink_to(source)
        ownership.atomic_write(artifact, b'{"new":"artifact"}\n')
        self.assertEqual(source.read_text(), "preserve exact source\n")
        self.assertNotEqual(source.stat().st_ino, artifact.stat().st_ino)

    def test_new_preview_invalidates_only_its_fixed_artifacts(self) -> None:
        self.source(".reports/egolint/fixes.patch", "stale success")
        self.source(".reports/egolint/formatter-preview.json", "stale success")
        self.source(".reports/egolint/other-evidence.json", "retain")
        ownership.invalidate_preview(self.root)
        self.assertFalse((self.root / ".reports/egolint/fixes.patch").exists())
        self.assertFalse((self.root / ".reports/egolint/formatter-preview.json").exists())
        self.assertEqual((self.root / ".reports/egolint/other-evidence.json").read_text(), "retain")

    def test_duplicate_default_owners_and_unknown_owners_are_rejected(self) -> None:
        for change in ["duplicate", "unknown"]:
            value = deepcopy(self.policy)
            if change == "duplicate":
                value["file_classes"][1]["extensions"].append(".py")
            else:
                value["file_classes"][0]["formatter"] = "missing-owner"
            target = self.source("ownership.json", json.dumps(value))
            with (
                patch.object(ownership, "POLICY_PATH", target),
                self.assertRaises(ownership.OwnershipError),
            ):
                ownership.load_policy()


if __name__ == "__main__":
    unittest.main()
