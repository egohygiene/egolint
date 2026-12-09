# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Exact public detector-source exceptions must bind the bytes that produced a match."""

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

ROOT = Path(__file__).resolve().parents[1]
POLICY = Path(".config/security/betterleaks")
CANONICAL = POLICY / ".betterleaks.toml"
UPSTREAM = POLICY / "upstream.v1.7.3.toml"
RULE = "aws-amazon-bedrock-api-key-short-lived"
SPEC = importlib.util.spec_from_file_location(
    "egolint_betterleaks_public_sources_adapter", ROOT / POLICY / "adapter.py"
)
assert SPEC is not None
assert SPEC.loader is not None
ADAPTER = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = ADAPTER
SPEC.loader.exec_module(ADAPTER)


class BetterleaksPublicSourcesTests(unittest.TestCase):
    """Use the real owned policy and exact pinned provider; never add a synthetic policy."""

    def setUp(self):
        executable = os.environ.get("EGOLINT_TEST_BETTERLEAKS_EXECUTABLE")
        if not executable:
            if os.environ.get("EGOLINT_REQUIRE_BETTERLEAKS") == "1":
                self.fail("EGOLINT_TEST_BETTERLEAKS_EXECUTABLE is required")
            self.skipTest("requires the separately provisioned Betterleaks 1.7.3 artifact")
        self.executable = Path(executable)
        pin = json.loads((ROOT / POLICY / "provider.v1.json").read_bytes())
        self.assertEqual(
            hashlib.sha256(self.executable.read_bytes()).hexdigest(),
            pin["binary_sha256"],
        )
        temporary = tempfile.TemporaryDirectory(prefix="egolint-public-source-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.workspace = self.root / "consumer"
        (self.workspace / POLICY).mkdir(parents=True)
        for path in [CANONICAL, UPSTREAM]:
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
                    ".reports/egolint/public-sources.json",
                ],
                executable=self.executable,
            )
        self.assertEqual(
            self.snapshot(), before, "source and Git bytes/modes must remain unchanged"
        )
        self.assertEqual(stdout.getvalue(), "")
        self.assertIn(code, [0, 1], "actual public-source scan must complete")
        document = json.loads(
            (self.workspace / ".reports/egolint/public-sources.json").read_bytes()
        )
        self.assertNotEqual(document.get("status"), "execution_error")
        return code, document

    def fixture_git(self, arguments):
        outcome = subprocess.run(  # noqa: S603 -- Explicit disposable Git fixture, no shell.
            [  # noqa: S607 -- Git fixture executable.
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

    def test_exact_public_paths_and_complete_bytes_are_visible_reviewed_source_matches(
        self,
    ):
        code, report = self.scan()
        self.assertEqual(code, 0)
        self.assertEqual(report["findings"], [])
        self.assertEqual(report["finding_count"], 0)
        reviewed = report["known_public_source_matches"]
        self.assertEqual(len(reviewed), 2)
        self.assertEqual(
            {row["path"] for row in reviewed},
            {CANONICAL.as_posix(), UPSTREAM.as_posix()},
        )
        for row in reviewed:
            self.assertEqual(row["rule_id"], RULE)
            self.assertEqual(
                row["content_sha256"],
                hashlib.sha256((ROOT / row["path"]).read_bytes()).hexdigest(),
            )

    def test_changed_bytes_or_the_same_public_bytes_at_another_path_remain_findings(
        self,
    ):
        canonical_bytes = (ROOT / CANONICAL).read_bytes()
        copied = self.workspace / "copied-detector.toml"
        for case in ["changed-bytes", "different-path"]:
            with self.subTest(case=case):
                (self.workspace / CANONICAL).write_bytes(canonical_bytes)
                copied.unlink(missing_ok=True)
                if case == "changed-bytes":
                    (self.workspace / CANONICAL).write_bytes(
                        canonical_bytes + b"\n# Authored public-source mutation control.\n"
                    )
                    expected = CANONICAL.as_posix()
                else:
                    copied.write_bytes(canonical_bytes)
                    expected = copied.relative_to(self.workspace).as_posix()
                code, report = self.scan()
                self.assertEqual(code, 1)
                self.assertGreater(report["finding_count"], 0)
                self.assertTrue(
                    any(
                        row["path"] == expected and row["rule_id"] == RULE
                        for row in report["findings"]
                    )
                )
                self.assertFalse(
                    any(row["path"] == expected for row in report["known_public_source_matches"])
                )

    def test_history_exception_hashes_the_matched_commit_blob_instead_of_current_bytes(
        self,
    ):
        canonical_bytes = (ROOT / CANONICAL).read_bytes()
        (self.workspace / CANONICAL).write_bytes(
            canonical_bytes + b"\n# Changed historical source bytes.\n"
        )
        template = self.root / "empty-git-template"
        template.mkdir()
        self.fixture_git(["init", "--quiet", f"--template={template}"])
        self.fixture_git(["add", CANONICAL.as_posix(), UPSTREAM.as_posix()])
        self.fixture_git(["commit", "--quiet", "-m", "add authored changed public detector source"])
        matched_commit = self.fixture_git(["rev-parse", "HEAD"])
        (self.workspace / CANONICAL).write_bytes(canonical_bytes)
        self.fixture_git(["add", CANONICAL.as_posix()])
        self.fixture_git(["commit", "--quiet", "-m", "restore exact public detector source"])
        code, current = self.scan()
        self.assertEqual(code, 0)
        self.assertEqual(current["findings"], [])
        self.assertEqual(len(current["known_public_source_matches"]), 2)
        code, history = self.scan("git")
        self.assertEqual(code, 1)
        self.assertTrue(
            any(
                row["path"] == CANONICAL.as_posix()
                and row["rule_id"] == RULE
                and row.get("commit") == matched_commit
                for row in history["findings"]
            )
        )


if __name__ == "__main__":
    unittest.main()
