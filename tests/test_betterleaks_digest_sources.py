# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Digest-source exceptions bind exact paths, complete bytes, detector rules and Git blobs."""

from __future__ import annotations

import contextlib
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
POLICY = Path(".config/security/betterleaks")
BASELINE = Path(".secrets.baseline")
INVENTORY = Path("integrations/diagram-validation/provider-inventory.json")
RULE = "generic-api-key"
SPEC = importlib.util.spec_from_file_location(
    "egolint_betterleaks_digest_sources_adapter", ROOT / POLICY / "adapter.py"
)
assert SPEC is not None
assert SPEC.loader is not None
ADAPTER = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = ADAPTER
SPEC.loader.exec_module(ADAPTER)


class BetterleaksDigestSourcesTests(unittest.TestCase):
    """Qualify exact checked-in digest documents with the actual pinned provider."""

    def setUp(self):
        executable = os.environ.get("EGOLINT_TEST_BETTERLEAKS_EXECUTABLE")
        if not executable:
            if os.environ.get("EGOLINT_REQUIRE_BETTERLEAKS") == "1":
                self.fail("EGOLINT_TEST_BETTERLEAKS_EXECUTABLE is required")
            self.skipTest("requires the separately provisioned Betterleaks 1.7.3 artifact")
        self.executable = Path(executable)
        self.pin = json.loads((ROOT / POLICY / "provider.v1.json").read_bytes())
        self.assertEqual(
            hashlib.sha256(self.executable.read_bytes()).hexdigest(),
            self.pin["binary_sha256"],
        )
        temporary = tempfile.TemporaryDirectory(prefix="egolint-digest-source-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.workspace = self.root / "consumer"
        for path in [BASELINE, INVENTORY]:
            (self.workspace / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / path, self.workspace / path)

    def snapshot(self):
        return {
            path.relative_to(self.workspace).as_posix(): (
                path.stat().st_mode,
                hashlib.sha256(path.read_bytes()).hexdigest(),
            )
            for path in self.workspace.rglob("*")
            if path.is_file() and ".reports" not in path.relative_to(self.workspace).parts
        }

    def scan(self, mode="dir"):
        before = self.snapshot()
        stdout, stderr = io.StringIO(), io.StringIO()
        with (
            contextlib.chdir(self.workspace),
            contextlib.redirect_stdout(stdout),
            contextlib.redirect_stderr(stderr),
        ):
            code = ADAPTER.main(
                [
                    mode,
                    ".",
                    "--report-format",
                    "json",
                    "--report-path",
                    ".reports/egolint/digest-sources.json",
                ],
                executable=self.executable,
            )
        self.assertEqual(
            self.snapshot(), before, "source and Git bytes/modes must remain unchanged"
        )
        self.assertEqual(stdout.getvalue(), "")
        self.assertIn(code, [0, 1], "actual digest-source scan must complete")
        document = json.loads(
            (self.workspace / ".reports/egolint/digest-sources.json").read_bytes()
        )
        self.assertNotEqual(document.get("status"), "execution_error")
        return code, document

    def fixture_git(self, arguments):
        outcome = subprocess.run(  # noqa: S603 -- Explicit disposable Git fixture, no shell.
            [  # noqa: S607 -- Known fixture Git tool.
                "git",
                "-C",
                str(self.workspace),
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "user.name=EgoLint synthetic fixture",
                "-c",
                "user.email=fixture@example.invalid",
                *arguments,
            ],
            capture_output=True,
            check=False,
            timeout=10,
        )
        self.assertEqual(outcome.returncode, 0, "synthetic Git fixture setup failed")
        return outcome.stdout.decode().strip()

    def test_exact_digest_documents_are_visible_reviewed_matches(self):
        code, report = self.scan()
        self.assertEqual(code, 0)
        self.assertEqual(report["findings"], [])
        self.assertEqual(report["finding_count"], 0)
        reviewed = report["known_public_source_matches"]
        self.assertEqual(len(reviewed), 25)
        self.assertEqual(
            {row["path"] for row in reviewed},
            {BASELINE.as_posix(), INVENTORY.as_posix()},
        )
        for row in reviewed:
            self.assertEqual(row["rule_id"], RULE)
            self.assertEqual(
                row["content_sha256"],
                hashlib.sha256((ROOT / row["path"]).read_bytes()).hexdigest(),
            )

    def test_mutated_or_relocated_digest_bytes_remain_findings(self):
        copied = self.workspace / "copied-digest-document.json"
        for path in [BASELINE, INVENTORY]:
            original = (ROOT / path).read_bytes()
            for case in ["changed-bytes", "different-path"]:
                with self.subTest(path=path.as_posix(), case=case):
                    for retained in [BASELINE, INVENTORY]:
                        (self.workspace / retained).write_bytes((ROOT / retained).read_bytes())
                    copied.unlink(missing_ok=True)
                    if case == "changed-bytes":
                        (self.workspace / path).write_bytes(original + b"\n ")
                        expected = path.as_posix()
                    else:
                        copied.write_bytes(original)
                        expected = copied.relative_to(self.workspace).as_posix()
                    code, report = self.scan()
                    self.assertEqual(code, 1)
                    self.assertTrue(
                        any(
                            row["path"] == expected and row["rule_id"] == RULE
                            for row in report["findings"]
                        )
                    )
                    self.assertFalse(
                        any(
                            row["path"] == expected for row in report["known_public_source_matches"]
                        )
                    )

    def test_restored_current_baseline_cannot_launder_changed_historical_bytes(self):
        original = (ROOT / BASELINE).read_bytes()
        (self.workspace / BASELINE).write_bytes(original + b"\n ")
        template = self.root / "empty-git-template"
        template.mkdir()
        self.fixture_git(["init", "--quiet", f"--template={template}"])
        self.fixture_git(["add", BASELINE.as_posix(), INVENTORY.as_posix()])
        self.fixture_git(["commit", "--quiet", "-m", "add authored changed digest source"])
        matched_commit = self.fixture_git(["rev-parse", "HEAD"])
        (self.workspace / BASELINE).write_bytes(original)
        self.fixture_git(["add", BASELINE.as_posix()])
        self.fixture_git(["commit", "--quiet", "-m", "restore exact reviewed digest bytes"])
        code, current = self.scan()
        self.assertEqual(code, 0)
        self.assertEqual(current["findings"], [])
        self.assertEqual(len(current["known_public_source_matches"]), 25)
        code, history = self.scan("git")
        self.assertEqual(code, 1)
        self.assertTrue(
            any(
                row["path"] == BASELINE.as_posix()
                and row["rule_id"] == RULE
                and row.get("commit") == matched_commit
                for row in history["findings"]
            )
        )

    def test_matching_reviewed_path_and_digest_do_not_exempt_another_detector_rule(
        self,
    ):
        # The invented token is never verified. Only this private fixture pin is altered.
        token = (
            "ghp_"
            + hashlib.sha256(b"EgoLint authored detector-rule boundary fixture").hexdigest()[:36]
        )
        contents = (json.dumps({"fixture_token": token}) + "\n").encode()
        (self.workspace / BASELINE).write_bytes(contents)
        private_policy = self.root / "private-owned-policy"
        private_policy.mkdir()
        shutil.copy2(ROOT / POLICY / ".betterleaks.toml", private_policy / ".betterleaks.toml")
        private_pin = dict(self.pin)
        private_pin["baseline_content_sha256"] = hashlib.sha256(contents).hexdigest()
        (private_policy / "provider.v1.json").write_text(json.dumps(private_pin), encoding="utf-8")
        with patch.object(ADAPTER, "DIRECTORY", private_policy):
            code, report = self.scan()
        self.assertEqual(code, 1)
        self.assertTrue(
            any(
                row["path"] == BASELINE.as_posix() and row["rule_id"] == "github-pat"
                for row in report["findings"]
            )
        )
        self.assertFalse(
            any(
                row["path"] == BASELINE.as_posix() and row["rule_id"] == "github-pat"
                for row in report["known_public_source_matches"]
            )
        )
        self.assertNotIn(token, json.dumps(report))
        self.assertEqual(json.loads((ROOT / POLICY / "provider.v1.json").read_bytes()), self.pin)


if __name__ == "__main__":
    unittest.main()
