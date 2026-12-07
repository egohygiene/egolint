#!/usr/bin/env python3
"""Owned normalizer/setup controls; real provider qualification is explicit and offline."""

# Use the repository's stdlib unittest runner without adding a pytest dependency.
# ruff: noqa: PT027
import argparse
import importlib.util
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import time
import unittest
from unittest import mock
import zipfile

ROOT = Path(__file__).resolve().parents[1]


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    loaded = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(loaded)
    return loaded


adapter = module("epub_adapter", ROOT / "scripts/epubcheck_adapter.py")
setup = module("epub_setup", ROOT / "scripts/install_epubcheck.py")
fixtures = module("epub_fixtures", ROOT / "tests/fixtures/epubcheck/build.py")
PIN = ROOT / ".config/toolchain/epubcheck.v1.json"


class NormalizationTests(unittest.TestCase):
    def report(self, path="EPUB/page.xhtml", code="RSC-007"):
        return {
            "checker": {"checkerVersion": "5.4.0", "nFatal": 0, "nError": 1, "nWarning": 0},
            "messages": [
                {
                    "ID": code,
                    "severity": "ERROR",
                    "message": "SECRET PUBLICATION TEXT",
                    "locations": [{"path": path, "line": 7, "column": 12}],
                }
            ],
        }

    def test_public_output_retains_code_and_safe_member_without_content(self):
        diagnostics, findings, _ = adapter.normalize(self.report(), "build/book.epub", "a" * 64)
        self.assertEqual(diagnostics[0]["member"], "EPUB/page.xhtml")
        self.assertEqual(diagnostics[0]["line"], 7)
        self.assertEqual(findings[0]["location"]["path"], "build/book.epub")
        self.assertIsNone(findings[0]["location"]["start_line"])
        self.assertNotIn("SECRET", json.dumps([diagnostics, findings]))

    def test_unsafe_provider_locations_never_become_public_paths(self):
        for location in (
            "../secret",
            "/home/person/book",
            "file:///secret",
            "C:\\secret",
            "a/../b",
            "a\nb",
        ):
            with self.subTest(location=location):
                diagnostics, _, _ = adapter.normalize(self.report(location), "book.epub", "a" * 64)
                self.assertIsNone(diagnostics[0]["member"])
                self.assertIsNone(diagnostics[0]["line"])

    def test_duplicate_nonfinite_and_overflow_json_are_rejected(self):
        for raw in ('{"a":1,"a":2}', '{"a":NaN}', '{"a":Infinity}', '{"a":1e999}'):
            with self.assertRaises(ValueError):
                adapter.parse_json(raw)

    def test_shared_normalized_budget_fails_before_public_envelope_growth(self):
        raw = self.report()
        raw["messages"][0]["locations"] = [
            {"path": "EPUB/page.xhtml", "line": line} for line in range(1, 6)
        ]
        with self.assertRaises(ValueError):
            adapter.normalize(raw, "book.epub", "a" * 64, maximum=4)
        diagnostics, _, _ = adapter.normalize(raw, "book.epub", "a" * 64, maximum=5)
        self.assertEqual(len(diagnostics), 5)

    def test_missing_diagnostics_or_wrong_provider_cannot_pass(self):
        raw = self.report()
        raw["messages"] = []
        with self.assertRaises(ValueError):
            adapter.normalize(raw, "book.epub", "a" * 64)
        raw = self.report()
        raw["checker"]["checkerVersion"] = "5.3.0"
        with self.assertRaises(ValueError):
            adapter.normalize(raw, "book.epub", "a" * 64)

    def test_artifact_reader_rejects_parent_symlink_and_special_file(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "real").mkdir()
            (root / "real/book.epub").write_bytes(b"epub")
            (root / "link").symlink_to(root / "real", target_is_directory=True)
            with self.assertRaises(OSError):
                adapter.read_confined(root, "link/book.epub", 100)
            os.mkfifo(root / "fifo.epub")
            with self.assertRaises(ValueError):
                adapter.read_confined(root, "fifo.epub", 100)
            with self.assertRaises(ValueError):
                adapter.read_confined(root, "../outside.epub", 100)

    def test_provider_inventory_and_every_member_hash_are_required(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            provider, target = root / "provider", root / "target"
            provider.mkdir()
            target.mkdir()
            (provider / "tool.jar").write_bytes(b"good")
            pin = {"files": {"tool.jar": {"bytes": 4, "sha256": adapter.digest(b"good")}}}
            adapter.copy_provider(provider, target, pin)
            self.assertEqual((target / "tool.jar").read_bytes(), b"good")
            (provider / "tool.jar").write_bytes(b"evil")
            with self.assertRaises(adapter.AdapterError) as error:
                adapter.copy_provider(provider, target, pin)
            self.assertEqual(error.exception.reason, "provider_hash_mismatch")
            (provider / "extra.jar").write_bytes(b"extra")
            with self.assertRaises(adapter.AdapterError):
                adapter.copy_provider(provider, target, pin)

    def test_installer_verifies_archive_before_extraction_and_never_clobbers(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            archive = root / "provider.zip"
            with zipfile.ZipFile(archive, "w") as package:
                package.writestr("tool/tool.jar", b"synthetic")
                package.writestr("tool/LICENSE", b"synthetic license")
            data = archive.read_bytes()
            pin = {
                "distribution": {
                    "prefix": "tool/",
                    "bytes": len(data),
                    "sha256": adapter.digest(data),
                },
                "files": {
                    "tool.jar": {"bytes": 9, "sha256": adapter.digest(b"synthetic")},
                    "LICENSE": {"bytes": 17, "sha256": adapter.digest(b"synthetic license")},
                },
            }
            destination = root / "installed"
            setup.install(archive, destination, pin)
            self.assertEqual((destination / "tool.jar").read_bytes(), b"synthetic")
            with self.assertRaises(ValueError):
                setup.install(archive, destination, pin)
            archive.write_bytes(data[:-1] + bytes([data[-1] ^ 1]))
            with self.assertRaises(ValueError):
                setup.install(archive, root / "tampered", pin)
            self.assertFalse((root / "tampered").exists())

    def test_installer_rejects_traversal_and_duplicate_members(self):
        for names in (("tool/../escape",), ("tool/tool.jar", "tool/tool.jar")):
            with self.subTest(names=names), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                archive = root / "provider.zip"
                with zipfile.ZipFile(archive, "w") as package:
                    for name in names:
                        package.writestr(name, b"x")
                data = archive.read_bytes()
                pin = {
                    "distribution": {
                        "prefix": "tool/",
                        "bytes": len(data),
                        "sha256": adapter.digest(data),
                    },
                    "files": {"tool.jar": {"bytes": 1, "sha256": adapter.digest(b"x")}},
                }
                with self.assertRaises(ValueError):
                    setup.install(archive, root / "installed", pin)
                self.assertFalse((root / "escape").exists())

    def test_capture_enforces_combined_output_and_deadline(self):
        with self.assertRaises(adapter.AdapterError) as error:
            adapter.capture(
                ["/usr/bin/python3", "-c", "import time;time.sleep(10)"], time.monotonic() + 0.05
            )
        self.assertEqual(error.exception.state, "timed_out")
        with self.assertRaises(adapter.AdapterError) as error:
            adapter.capture(
                ["/usr/bin/python3", "-c", "import sys;sys.stdout.write('x'*3000000)"],
                time.monotonic() + 5,
            )
        self.assertEqual(error.exception.reason, "provider_output_limit")


@unittest.skipUnless(
    os.environ.get("EGOLINT_EPUBCHECK_QUALIFY_HOME"),
    "explicit offline provider qualification not selected",
)
class RealProviderTests(unittest.TestCase):
    def arguments(self, workspace, artifacts, timeout=120000):
        return argparse.Namespace(
            workspace=workspace,
            artifact=artifacts,
            pin=PIN,
            provider_home=os.environ["EGOLINT_EPUBCHECK_QUALIFY_HOME"],
            timeout_ms=timeout,
        )

    def test_real_fixed_layout_and_invalid_package_reference_with_source_preservation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            variants = ["valid", "missing-package", "broken-reference"]
            for variant in variants:
                fixtures.build(root / (variant + ".epub"), variant)
            before = {p.name: p.read_bytes() for p in root.iterdir()}
            result = adapter.execute(self.arguments(root, [v + ".epub" for v in variants]))
            self.assertEqual(result["tool"]["status"], "failed_findings", result["report"])
            self.assertEqual(result["report"]["isolation"], "linux-network-and-pid-namespaces")
            artifacts = result["report"]["artifacts"]
            self.assertEqual(artifacts[0]["diagnostics"], [])
            self.assertTrue(artifacts[1]["diagnostics"])
            self.assertIn("RSC-007", [d["code"] for d in artifacts[2]["diagnostics"]])
            self.assertEqual(before, {p.name: p.read_bytes() for p in root.iterdir()})
            self.assertNotIn("Synthetic fixed layout", json.dumps(result))

    def test_actual_short_deadline_and_missing_provider_are_not_clean(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fixtures.build(root / "book.epub")
            before = (root / "book.epub").read_bytes()
            args = self.arguments(root, ["book.epub"], 1)
            result = adapter.execute(args)
            self.assertEqual(result["tool"]["status"], "timed_out", result)
            args.provider_home = str(root / "absent")
            args.timeout_ms = 120000
            result = adapter.execute(args)
            self.assertEqual(result["tool"]["status"], "missing_from_image")
            self.assertEqual((root / "book.epub").read_bytes(), before)

    def test_real_provider_tampering_is_rejected_before_java(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            provider = root / "provider"
            shutil.copytree(os.environ["EGOLINT_EPUBCHECK_QUALIFY_HOME"], provider)
            (provider / "epubcheck.jar").chmod(0o644)
            data = (provider / "epubcheck.jar").read_bytes()
            (provider / "epubcheck.jar").write_bytes(bytes([data[0] ^ 1]) + data[1:])
            fixtures.build(root / "book.epub")
            args = self.arguments(root, ["book.epub"])
            args.provider_home = str(provider)
            result = adapter.execute(args)
            self.assertEqual(result["tool"]["status"], "configuration_error")
            self.assertEqual(result["report"]["reason"], "provider_hash_mismatch")

    def test_source_mutation_guard_fails_even_with_successful_provider(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fixtures.build(root / "book.epub")
            calls = 0

            def capture(argv, _deadline):
                nonlocal calls
                calls += 1
                if calls == 1:
                    return 0, b"", b'openjdk version "21.0.1"'
                work = Path(argv[argv.index("--bind") + 1])
                (work / "result-0.json").write_text(
                    json.dumps(
                        {
                            "checker": {
                                "checkerVersion": "5.4.0",
                                "nFatal": 0,
                                "nError": 0,
                                "nWarning": 0,
                            },
                            "messages": [],
                        }
                    )
                )
                (root / "book.epub").write_bytes(b"concurrent source mutation")
                return 0, b"", b""

            with mock.patch.object(adapter, "capture", side_effect=capture):
                result = adapter.execute(self.arguments(root, ["book.epub"]))
            self.assertEqual(result["tool"]["status"], "execution_error")
            self.assertEqual(result["report"]["reason"], "source_changed_during_check")

    def test_exact_sandbox_blocks_host_network_private_files_and_artifact_writes(self):
        with tempfile.TemporaryDirectory() as directory, socket.socket() as listener:
            root = Path(directory)
            provider, work = root / "provider", root / "work"
            provider.mkdir()
            work.mkdir()
            artifact = root / "book.epub"
            artifact.write_bytes(b"unchanged")
            secret = root / "host-private"
            secret.write_bytes(b"private")
            listener.bind(("127.0.0.1", 0))
            listener.listen()
            probe = (
                "import pathlib,socket; s=socket.socket();s.settimeout(.2);"
                f"assert s.connect_ex(('127.0.0.1',{listener.getsockname()[1]})) != 0;"
                f"assert not pathlib.Path({str(secret)!r}).exists();"
                "p=pathlib.Path('/input/book.epub');"
                "exec(\"try:\\n p.write_bytes(b'changed')\\n raise AssertionError('writable input')\\nexcept OSError:\\n pass\")"
            )
            command = adapter.sandbox(
                "/usr/bin/bwrap", "/usr/bin/prlimit", provider, artifact, work, 10000
            )
            output = subprocess.run(  # noqa: S603 -- Exact owned namespace probe argv.
                [*command, "/usr/bin/python3", "-I", "-c", probe],
                capture_output=True,
                timeout=10,
                check=False,
            )
            self.assertEqual(output.returncode, 0, output.stderr)
            self.assertEqual(artifact.read_bytes(), b"unchanged")


if __name__ == "__main__":
    unittest.main()
