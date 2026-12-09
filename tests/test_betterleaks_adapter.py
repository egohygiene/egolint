# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Exercise the pre-MegaLinter privacy boundary with hostile and actual providers."""

from __future__ import annotations

import contextlib
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "egolint_betterleaks_adapter", ROOT / ".config/security/betterleaks/adapter.py"
)
assert SPEC is not None
assert SPEC.loader is not None
ADAPTER = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = ADAPTER
SPEC.loader.exec_module(ADAPTER)
CANARY = "SYNTHETIC_PRIVATE_METADATA_" + "q7Z2b9R5k3M8n4P6"


class BetterleaksAdapterTests(unittest.TestCase):
    """Provider diagnostics and source metadata never cross the evidence boundary."""

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="egolint-betterleaks-test-")
        self.root = Path(self.temporary.name)
        self.workspace = self.root / "consumer"
        self.workspace.mkdir()
        (self.workspace / "source.txt").write_text("synthetic source\n", encoding="utf-8")
        self.policy = self.root / "owned-policy"
        self.policy.mkdir()
        (self.policy / ".betterleaks.toml").write_text(
            'title = "Synthetic adapter contract rule"\n[[rules]]\n'
            'id = "synthetic-token"\nregex = "ego_[A-Za-z0-9]{36}"\nkeywords = ["ego_"]\n',
            encoding="utf-8",
        )
        (self.policy / "provider.v1.json").write_text(
            json.dumps(
                {
                    "version": "1.7.3",
                    "canonical_rules_sha256": hashlib.sha256(
                        (self.policy / ".betterleaks.toml").read_bytes()
                    ).hexdigest(),
                }
            ),
            encoding="utf-8",
        )
        self.previous_directory = ADAPTER.DIRECTORY
        ADAPTER.DIRECTORY = self.policy
        self.addCleanup(setattr, ADAPTER, "DIRECTORY", self.previous_directory)
        self.addCleanup(self.temporary.cleanup)

    def fake_provider(self, rows=None, *, code=0, stderr="", version="1.7.3", body=""):
        provider = self.root / "provider.py"
        provider.write_text(
            "#!/usr/bin/python3\nimport json, pathlib, sys, time\n"
            f"if sys.argv[1:] == ['version']:\n print({version!r}); sys.exit(0)\n"
            "target = pathlib.Path(sys.argv[sys.argv.index('--report-path') + 1])\n"
            f"pathlib.Path({str(self.root / 'private-directory')!r}).write_text(str(target.parent))\n"
            f"target.write_text(json.dumps({rows!r}))\n"
            f"sys.stderr.write({stderr!r})\n{body}\nsys.exit({code})\n",
            encoding="utf-8",
        )
        provider.chmod(0o755)
        return provider

    @staticmethod
    def finding():
        return {
            "RuleID": "synthetic-token",
            "File": "source.txt",
            "StartLine": 1,
            "EndLine": 1,
            "StartColumn": 1,
            "EndColumn": 12,
            "Secret": "REDACTED",
            "Match": CANARY,
            "Fragment": {"Raw": CANARY},
            "Attributes": {"git.message": CANARY, "git.author_email": CANARY},
            "Message": CANARY,
            "Author": CANARY,
            "Email": CANARY,
            "Description": CANARY,
            "CaptureGroups": {"extra": CANARY},
            "Commit": "a" * 40,
        }

    def invoke(self, provider, *, mode="dir", report_format="sarif", extra=()):
        stdout, stderr = io.StringIO(), io.StringIO()
        arguments = [
            "--redact",
            "--verbose",
            "-c",
            str(self.policy / ".betterleaks.toml"),
            "--report-format",
            report_format,
            "--report-path",
            ".reports/egolint/safe.json",
            *extra,
            mode,
            ".",
        ]
        with (
            contextlib.chdir(self.workspace),
            contextlib.redirect_stdout(stdout),
            contextlib.redirect_stderr(stderr),
        ):
            code = ADAPTER.main(arguments, executable=provider)
        return code, stdout.getvalue(), stderr.getvalue()

    def test_metadata_is_whitelisted_and_private_provider_report_is_destroyed(self):
        provider = self.fake_provider([self.finding()], code=1)
        for report_format in ["json", "sarif"]:
            with self.subTest(report_format=report_format):
                code, stdout, stderr = self.invoke(provider, report_format=report_format)
                self.assertEqual(code, 1)
                self.assertEqual(stdout, "")
                self.assertEqual(stderr, "leaks found: 1\n")
                report = (self.workspace / ".reports/egolint/safe.json").read_text()
                self.assertNotIn(CANARY, report)
                self.assertNotIn("REDACTED", report)
                self.assertNotIn("Attributes", report)
                self.assertNotIn('"Secret"', report)
                document = json.loads(report)
                if report_format == "sarif":
                    self.assertEqual(document["runs"][0]["results"][0]["ruleId"], "synthetic-token")
                else:
                    self.assertEqual(document["finding_count"], 1)
                private = Path((self.root / "private-directory").read_text())
                self.assertFalse(private.exists())

    def test_clean_null_protocol_and_exact_version_are_supported(self):
        provider = self.fake_provider()
        code, _, stderr = self.invoke(provider)
        self.assertEqual((code, stderr), (0, "leaks found: 0\n"))
        self.assertTrue(
            json.loads((self.workspace / ".reports/egolint/safe.json").read_bytes())["runs"][0][
                "invocations"
            ][0]["executionSuccessful"]
        )
        stdout = io.StringIO()
        with contextlib.redirect_stdout(stdout):
            self.assertEqual(ADAPTER.main(["version"], executable=provider), 0)
        self.assertEqual(stdout.getvalue(), "1.7.3\n")

    def test_partial_malformed_and_contradictory_results_are_incomplete(self):
        invalid = self.finding()
        invalid["File"] = "../outside.txt"
        for rows, code, stderr in [
            ({}, 0, ""),
            ([{}], 1, ""),
            ([invalid], 1, ""),
            ([self.finding()], 0, ""),
            (None, 1, ""),
            ([self.finding()], 1, CANARY),
        ]:
            with self.subTest(shape=type(rows).__name__, code=code, diagnostic=bool(stderr)):
                status, stdout, diagnostic = self.invoke(
                    self.fake_provider(rows, code=code, stderr=stderr)
                )
                self.assertEqual(status, 2)
                self.assertEqual(stdout, "")
                self.assertNotIn(CANARY, diagnostic)
                self.assert_failed_artifact()

    def test_validation_unowned_config_version_and_unsafe_output_are_rejected(self):
        provider = self.fake_provider()
        code, _, _ = self.invoke(provider, extra=["--validation=true"])
        self.assertEqual(code, 2)
        self.assertFalse((self.root / "private-directory").exists())
        code, _, _ = self.invoke(provider, extra=["--config", str(self.workspace / "unowned.toml")])
        self.assertEqual(code, 2)
        code, _, _ = self.invoke(self.fake_provider(version="9.9.9"))
        self.assertEqual(code, 2)
        reports = self.workspace / ".reports/egolint"
        reports.mkdir(parents=True, exist_ok=True)
        retained = self.root / "sentinel"
        retained.write_text("retained", encoding="utf-8")
        (reports / "safe.json").unlink(missing_ok=True)
        (reports / "safe.json").symlink_to(retained)
        code, _, _ = self.invoke(self.fake_provider())
        self.assertEqual(code, 2)
        self.assertEqual(retained.read_text(), "retained")

    def test_owned_rule_drift_is_rejected_before_any_provider_launch(self):
        with (self.policy / ".betterleaks.toml").open("a", encoding="utf-8") as policy:
            policy.write("\n# drift\n")
        code, stdout, diagnostic = self.invoke(self.root / "missing-provider")
        self.assertEqual(code, 2)
        self.assertEqual(stdout, "")
        self.assertEqual(diagnostic, "egolint betterleaks: owned_policy_mismatch\n")

    def test_failed_provider_runs_invalidate_only_their_prior_declared_safe_artifact(
        self,
    ):
        target = self.workspace / ".reports/egolint/safe.json"
        for failure in ["wrong-version", "missing", "malformed"]:
            with self.subTest(failure=failure):
                self.assertEqual(self.invoke(self.fake_provider())[0], 0)
                self.assertTrue(target.is_file())
                if failure == "wrong-version":
                    provider = self.fake_provider(version="9.9.9")
                elif failure == "missing":
                    provider = self.root / "missing-provider"
                else:
                    provider = self.fake_provider([{}], code=1)
                self.assertEqual(self.invoke(provider)[0], 2)
                self.assert_failed_artifact()
                self.assertEqual((self.workspace / "source.txt").read_text(), "synthetic source\n")

    def assert_failed_artifact(self):
        safe = (self.workspace / ".reports/egolint/safe.json").read_text()
        document = json.loads(safe)
        self.assertFalse(document["runs"][0]["invocations"][0]["executionSuccessful"])
        self.assertEqual(document["runs"][0]["results"], [])
        self.assertNotIn(CANARY, safe)
        self.assertNotIn('"Secret"', safe)

    def test_json_and_stdout_failures_are_explicit_execution_errors(self):
        provider = self.fake_provider(version="9.9.9")
        code, stdout, _ = self.invoke(provider, report_format="json")
        self.assertEqual(code, 2)
        self.assertEqual(stdout, "")
        document = json.loads((self.workspace / ".reports/egolint/safe.json").read_bytes())
        self.assertEqual(document["status"], "execution_error")
        self.assertEqual(document["finding_count"], 0)
        stdout, stderr = io.StringIO(), io.StringIO()
        with (
            contextlib.chdir(self.workspace),
            contextlib.redirect_stdout(stdout),
            contextlib.redirect_stderr(stderr),
        ):
            code = ADAPTER.main(
                ["--report-format", "sarif", "--report-path", "-", "dir", "."],
                executable=provider,
            )
        self.assertEqual(code, 2)
        self.assertFalse(
            json.loads(stdout.getvalue())["runs"][0]["invocations"][0]["executionSuccessful"]
        )

    def test_capture_and_deadline_are_bounded_without_diagnostic_disclosure(self):
        for body in ["sys.stdout.write('x' * (3 * 1024 * 1024))", "time.sleep(2)"]:
            with self.subTest(body=body.split("(")[0]):
                previous = ADAPTER.DEADLINE_SECONDS
                ADAPTER.DEADLINE_SECONDS = 0.15
                started = time.monotonic()
                try:
                    status, stdout, diagnostic = self.invoke(self.fake_provider(body=body))
                finally:
                    ADAPTER.DEADLINE_SECONDS = previous
                self.assertEqual(status, 2)
                self.assertEqual(stdout, "")
                self.assertNotIn("xxx", diagnostic)
                self.assertLess(time.monotonic() - started, 1.5)

    def actual_provider(self):
        executable = os.environ.get("EGOLINT_TEST_BETTERLEAKS_EXECUTABLE")
        if not executable:
            if os.environ.get("EGOLINT_REQUIRE_BETTERLEAKS") == "1":
                self.fail("EGOLINT_TEST_BETTERLEAKS_EXECUTABLE is required")
            self.skipTest("requires the separately provisioned Betterleaks 1.7.3 artifact")
        return Path(executable)

    def direct_report(self, provider):
        target = self.root / "direct-private.json"
        outcome = subprocess.run(  # noqa: S603 -- Explicit pinned-provider qualification API.
            [
                str(provider),
                "dir",
                str(self.workspace),
                "--config",
                str(self.policy / ".betterleaks.toml"),
                "--validation=false",
                "--redact=100",
                "--no-banner",
                "--log-level",
                "error",
                "--report-format",
                "json",
                "--report-path",
                str(target),
            ],
            cwd=self.workspace,
            capture_output=True,
            check=False,
            timeout=5,
        )
        return outcome.returncode, json.loads(target.read_bytes())

    def test_actual_provider_does_not_inherit_native_ignore_or_inline_suppression(self):
        provider = self.actual_provider()
        secret = "ego_" + "a7B9c3D5e8F1g4H6i2J0k9L7m5N3p1Q8r6S4"
        source = self.workspace / "source.txt"
        source.write_text(secret + "\n", encoding="utf-8")
        code, findings = self.direct_report(provider)
        self.assertEqual(code, 1)
        ignored = self.workspace / ".betterleaksignore"
        ignored.write_text(findings[0]["Fingerprint"] + "\n", encoding="utf-8")
        self.assertEqual(self.direct_report(provider)[0], 0)
        self.assertEqual(self.invoke(provider)[0], 1)
        ignored.unlink()
        source.write_text(secret + " # gitleaks:allow\n", encoding="utf-8")
        self.assertEqual(self.direct_report(provider)[0], 0)
        self.assertEqual(self.invoke(provider)[0], 1)

    def fixture_git(self, arguments, *, input_bytes=None):
        outcome = subprocess.run(  # noqa: S603 -- Explicit Git fixture only; captured output remains private.
            ["git", "-c", "core.hooksPath=/dev/null", "-C", str(self.workspace), *arguments],  # noqa: S607 -- Known fixture Git tool.
            input=input_bytes,
            check=False,
            capture_output=True,
            timeout=5,
        )
        self.assertEqual(outcome.returncode, 0, "synthetic Git fixture operation failed")
        return outcome.stdout

    def test_actual_history_never_executes_repository_signature_verifier(self):
        provider = self.actual_provider()
        self.fixture_git(["init", "--quiet"])
        self.fixture_git(["add", "source.txt"])
        tree = self.fixture_git(["write-tree"]).decode().strip()
        commit = (
            f"tree {tree}\n"
            "author Synthetic <synthetic@example.invalid> 1700000000 +0000\n"
            "committer Synthetic <synthetic@example.invalid> 1700000000 +0000\n"
            "gpgsig -----BEGIN PGP SIGNATURE-----\n \n aW52YWxpZA==\n"
            " -----END PGP SIGNATURE-----\n\nSynthetic signature fixture\n"
        ).encode()
        revision = (
            self.fixture_git(["hash-object", "-w", "-t", "commit", "--stdin"], input_bytes=commit)
            .decode()
            .strip()
        )
        self.fixture_git(["update-ref", "HEAD", revision])
        marker = self.root / "signature-executed"
        verifier = self.root / "signature-verifier.sh"
        verifier.write_text(f'#!/bin/sh\nprintf yes > "{marker}"\nexit 1\n', encoding="utf-8")
        verifier.chmod(0o755)
        self.fixture_git(["config", "log.showSignature", "true"])
        self.fixture_git(["config", "gpg.program", str(verifier)])
        self.fixture_git(["log", "-1", "--format=%H"])
        self.assertTrue(marker.exists(), "positive control must execute signature verifier")
        marker.unlink()
        source = self.workspace / "source.txt"
        before = (
            source.read_bytes(),
            source.stat().st_mode,
            (self.workspace / ".git/index").read_bytes(),
        )
        status, stdout, diagnostic = self.invoke(provider, mode="git")
        self.assertEqual(status, 0, diagnostic)
        self.assertEqual(stdout, "")
        self.assertFalse(marker.exists())
        self.assertEqual(
            (
                source.read_bytes(),
                source.stat().st_mode,
                (self.workspace / ".git/index").read_bytes(),
            ),
            before,
        )
        safe = json.loads((self.workspace / ".reports/egolint/safe.json").read_bytes())
        self.assertTrue(safe["runs"][0]["invocations"][0]["executionSuccessful"])

    def test_actual_promisor_missing_blob_never_executes_ssh_or_becomes_clean(self):
        provider = self.actual_provider()
        self.fixture_git(["init", "--quiet"])
        self.fixture_git(["add", "source.txt"])
        self.fixture_git(
            [
                "-c",
                "user.name=Synthetic",
                "-c",
                "user.email=synthetic@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--quiet",
                "-m",
                "Synthetic missing blob fixture",
            ]
        )
        blob = self.fixture_git(["rev-parse", "HEAD:source.txt"]).decode().strip()
        (self.workspace / ".git/objects" / blob[:2] / blob[2:]).unlink()
        marker = self.root / "lazy-fetch-executed"
        transport = self.root / "ssh-marker.sh"
        transport.write_text(f'#!/bin/sh\nprintf yes > "{marker}"\nexit 1\n', encoding="utf-8")
        transport.chmod(0o755)
        for key, value in [
            ("core.repositoryFormatVersion", "1"),
            ("extensions.partialClone", "origin"),
            ("remote.origin.url", "ssh://synthetic-offline.invalid/repository"),
            ("remote.origin.promisor", "true"),
            ("remote.origin.partialCloneFilter", "blob:none"),
            ("core.sshCommand", str(transport)),
        ]:
            self.fixture_git(["config", key, value])
        environment = {
            key: value for key, value in os.environ.items() if not key.startswith("GIT_")
        }
        control = subprocess.run(  # noqa: S603 -- Authored missing-object control; SSH marker performs no network I/O.
            [  # noqa: S607 -- Known fixture Git tool.
                "git",
                "-C",
                str(self.workspace),
                "log",
                "-p",
                "--all",
                "--no-ext-diff",
                "--no-textconv",
            ],
            env=environment,
            capture_output=True,
            check=False,
            timeout=5,
        )
        self.assertNotEqual(control.returncode, 0)
        self.assertTrue(marker.exists(), "positive control must execute lazy-fetch transport")
        marker.unlink()
        source = self.workspace / "source.txt"
        before = (
            source.read_bytes(),
            source.stat().st_mode,
            (self.workspace / ".git/index").read_bytes(),
        )
        status, stdout, diagnostic = self.invoke(provider, mode="git")
        self.assertEqual(status, 2)
        self.assertEqual(stdout, "")
        self.assertFalse(marker.exists())
        self.assertNotIn("synthetic-offline.invalid", diagnostic)
        self.assertEqual(
            (
                source.read_bytes(),
                source.stat().st_mode,
                (self.workspace / ".git/index").read_bytes(),
            ),
            before,
        )
        self.assert_failed_artifact()

    def test_unsupported_git_feature_probe_cannot_launch_provider_scan(self):
        original = ADAPTER._capture
        probes = []

        def unsupported(command, *arguments):
            if command[0] == "/usr/bin/git" and "--no-lazy-fetch" in command:
                probes.append(command)
                return 129, b"", CANARY.encode()
            return original(command, *arguments)

        with patch.object(ADAPTER, "_capture", side_effect=unsupported):
            status, stdout, diagnostic = self.invoke(self.fake_provider(), mode="git")
        self.assertTrue(probes)
        self.assertEqual(status, 2)
        self.assertEqual(stdout, "")
        self.assertNotIn(CANARY, diagnostic)
        self.assertFalse((self.root / "private-directory").exists())
        self.assert_failed_artifact()

    def assert_history_commands_are_isolated(self, provider):
        textconv_marker, external_marker = (
            self.root / "textconv-ran",
            self.root / "external-ran",
        )
        textconv, external = self.root / "textconv.sh", self.root / "external.sh"
        textconv.write_text(
            f'#!/bin/sh\nprintf yes >> "{textconv_marker}"\ncat "$1"\n',
            encoding="utf-8",
        )
        external.write_text(f'#!/bin/sh\nprintf yes >> "{external_marker}"\n', encoding="utf-8")
        textconv.chmod(0o755)
        external.chmod(0o755)
        (self.workspace / ".gitattributes").write_text(
            "source.txt diff=synthetic\n", encoding="utf-8"
        )
        self.fixture_git(["config", "diff.synthetic.textconv", str(textconv)])
        self.fixture_git(["config", "diff.external", str(external)])
        self.fixture_git(["log", "-p", "--all", "--no-ext-diff"])
        self.assertTrue(textconv_marker.exists(), "positive control must execute textconv")
        self.fixture_git(["log", "-p", "--all", "--ext-diff", "--no-textconv"])
        self.assertTrue(external_marker.exists(), "positive control must execute external diff")
        textconv_marker.unlink()
        external_marker.unlink()
        index = (self.workspace / ".git/index").read_bytes()
        source = {
            str(path.relative_to(self.workspace)): path.read_bytes()
            for path in self.workspace.rglob("*")
            if path.is_file()
            and not any(
                part in {".git", ".reports"} for part in path.relative_to(self.workspace).parts
            )
        }
        result = self.invoke(provider, mode="git")
        self.assertFalse(textconv_marker.exists())
        self.assertFalse(external_marker.exists())
        self.assertEqual((self.workspace / ".git/index").read_bytes(), index)
        self.assertEqual(
            {
                str(path.relative_to(self.workspace)): path.read_bytes()
                for path in self.workspace.rglob("*")
                if path.is_file()
                and not any(
                    part in {".git", ".reports"} for part in path.relative_to(self.workspace).parts
                )
            },
            source,
        )
        return result

    def test_actual_provider_detects_files_and_removed_history_without_metadata_leaks(
        self,
    ):
        provider = self.actual_provider()
        secret = "ego_" + "a7B9c3D5e8F1g4H6i2J0k9L7m5N3p1Q8r6S4"
        self.assertEqual(len(secret), 40)
        (self.workspace / "source.txt").write_text(secret + "\n", encoding="utf-8")
        code, stdout, stderr = self.invoke(provider)
        self.assertEqual(code, 1, stderr)
        self.assertNotIn(
            secret,
            stdout + stderr + (self.workspace / ".reports/egolint/safe.json").read_text(),
        )
        commands = [
            ["init", "--quiet"],
            ["add", "source.txt"],
            [
                "-c",
                f"user.name={secret}",
                "-c",
                "user.email=synthetic@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--quiet",
                "-m",
                secret,
            ],
        ]
        for arguments in commands:
            subprocess.run(  # noqa: S603 -- Explicit test Git fixture argv; no shell.
                ["git", "-C", str(self.workspace), *arguments],  # noqa: S607 -- Git fixture.
                check=True,
                capture_output=True,
            )
        (self.workspace / "source.txt").write_text("removed synthetic token\n", encoding="utf-8")
        subprocess.run(  # noqa: S603 -- Explicit test Git fixture argv; no shell.
            [  # noqa: S607 -- Git fixture.
                "git",
                "-C",
                str(self.workspace),
                "-c",
                "user.name=Synthetic",
                "-c",
                "user.email=synthetic@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-am",
                "remove synthetic token",
                "--quiet",
            ],
            check=True,
            capture_output=True,
        )
        code, stdout, stderr = self.assert_history_commands_are_isolated(provider)
        self.assertEqual(code, 1, stderr)
        safe = (self.workspace / ".reports/egolint/safe.json").read_text()
        self.assertNotIn(secret, stdout + stderr + safe)
        self.assertEqual(
            json.loads(safe)["runs"][0]["results"][0]["properties"]["source_backend"],
            "git",
        )


if __name__ == "__main__":
    unittest.main()
