# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT
"""Actual managed-loopback lifecycle with explicitly synthetic browser providers."""

import copy
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import socket
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("web_runtime", ROOT / "scripts/web_runtime.py")
WEB = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(WEB)

SERVER = """import http.server,json,os,sys
from pathlib import Path
Path('server.pid').write_text(str(os.getpid()))
class Handler(http.server.BaseHTTPRequestHandler):
 def do_GET(self):
  if self.path=='/.well-known/egolint':
   data=json.dumps({'egolint_run_nonce':os.environ['EGOLINT_WEB_RUN_NONCE']}).encode()
  elif self.path=='/redirect':
   self.send_response(302);self.send_header('Location','https://example.invalid/');self.end_headers();return
  else:data=b'<!doctype html>'+b'x'*16384
  self.send_response(200);self.end_headers();self.wfile.write(data)
 def log_message(self,*args):pass
http.server.HTTPServer(('127.0.0.1',int(sys.argv[1])),Handler).serve_forever()
"""
PROVIDER = """import json,sys
from pathlib import Path
if '--version' in sys.argv:print('synthetic-pa11y 0.0.0')
else:
 Path('provider-called').write_text('called')
 print(json.dumps([{'code':'WCAG2AA.synthetic.rule','type':'error','message':'synthetic-private-marker','context':'private markup'}]))
 sys.exit(2)
"""


class WebRuntimeTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        with socket.socket() as probe:
            probe.bind(("127.0.0.1", 0))
            self.port = probe.getsockname()[1]
        (self.root / "server.py").write_text(SERVER)
        self.provider = self.program("provider", PROVIDER, "synthetic-pa11y 0.0.0", "pa11y")
        self.browser = self.program(
            "browser", "print('synthetic Chromium 0.0.0')\n", "synthetic Chromium 0.0.0", "chromium"
        )
        self.value = {
            "schema": "egolint.web-runtime/v1",
            "represented_revision": "a" * 40,
            "build": [],
            "serve": [sys.executable, "server.py", str(self.port)],
            "readiness": {"url": f"http://127.0.0.1:{self.port}/.well-known/egolint"},
            "routes": ["/", "/help"],
            "provider": self.provider,
            "browser": self.browser,
            "budgets": {"pa11y.error": 0},
            "limits": {
                "overall_seconds": 10,
                "build_seconds": 2,
                "readiness_seconds": 3,
                "route_seconds": 3,
            },
        }

    def program(self, name, source, version, identifier):
        selected = self.root / name
        selected.write_text("#!" + sys.executable + "\n" + source)
        selected.chmod(0o700)
        return {
            "id": identifier,
            "executable": name,
            "version": version,
            "sha256": hashlib.sha256(selected.read_bytes()).hexdigest(),
        }

    def run_selected(self, execute=True):
        (self.root / "web.json").write_text(json.dumps(self.value))
        return WEB.run(self.root, "web.json", execute)

    def assert_stopped(self):
        if (self.root / "server.pid").exists():
            with self.assertRaises(ProcessLookupError):
                os.kill(int((self.root / "server.pid").read_text()), 0)

    def test_no_declaration_skips_without_processes_or_network(self):
        self.assertEqual(WEB.run(self.root, "absent.json", True)["status"], "skipped")
        self.assertFalse((self.root / "server.pid").exists())

    def test_plan_is_inert_even_with_missing_runtime_files(self):
        (self.root / "browser").unlink()
        result = self.run_selected(False)
        self.assertEqual(result["status"], "planned")
        self.assertFalse((self.root / "server.pid").exists())
        self.assertFalse((self.root / "provider-called").exists())

    def test_actual_local_server_routes_and_synthetic_findings_are_bounded_and_private(self):
        result = self.run_selected()
        self.assertEqual(result["status"], "findings", result)
        self.assertEqual({item["route"] for item in result["measurements"]}, {"/", "/help"})
        self.assertNotIn("synthetic-private-marker", json.dumps(result))
        self.assertFalse(result["publication_authorized"])
        self.assertEqual(result["browser_network_sandbox"], "not-established")
        self.assert_stopped()

    def test_external_credentials_reserved_ports_and_cross_origin_routes_are_refused_before_start(
        self,
    ):
        original = copy.deepcopy(self.value)
        for url in [
            "https://example.invalid/",
            "http://user:secret@127.0.0.1:4173/",
            "http://127.0.0.1:8000/",
        ]:
            with self.subTest(url=url):
                self.value = copy.deepcopy(original)
                self.value["readiness"]["url"] = url
                self.assertEqual(self.run_selected()["status"], "unavailable")
                self.assertFalse((self.root / "server.pid").exists())
        for value in [
            "//example.invalid/",
            "/../private",
            "/%2f%2fexample.invalid/",
            "/?secret=value",
        ]:
            self.value = copy.deepcopy(original)
            self.value["routes"] = [value]
            self.assertEqual(self.run_selected()["status"], "unavailable")

    def test_existing_listener_is_never_adopted_as_the_managed_application(self):
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", self.port))
            listener.listen()
            self.assertEqual(self.run_selected()["status"], "unavailable")
        self.assertFalse((self.root / "server.pid").exists())

    def test_readiness_requires_this_runs_nonce_and_stops_the_child_on_refusal(self):
        (self.root / "server.py").write_text(
            SERVER.replace("os.environ['EGOLINT_WEB_RUN_NONCE']", "'different-run'")
        )
        result = self.run_selected()
        self.assertIn("READINESS_OWNER_MISMATCH", result["diagnostics"])
        self.assertFalse((self.root / "provider-called").exists())
        self.assert_stopped()

    def test_local_redirect_is_refused_before_browser_navigation(self):
        self.value["routes"] = ["/redirect"]
        result = self.run_selected()
        self.assertIn("LOCAL_REDIRECT_REFUSED", result["diagnostics"])
        self.assertFalse((self.root / "provider-called").exists())
        self.assert_stopped()

    def test_provider_digest_and_version_are_admitted_before_starting_the_app(self):
        self.value["provider"]["sha256"] = "b" * 64
        result = self.run_selected()
        self.assertIn("TOOL_DIGEST_MISMATCH", result["diagnostics"])
        self.assertFalse((self.root / "server.pid").exists())
        self.value["provider"] = dict(
            self.provider,
            version="wrong version",
            sha256=hashlib.sha256((self.root / "provider").read_bytes()).hexdigest(),
        )
        result = self.run_selected()
        self.assertIn("TOOL_VERSION_MISMATCH", result["diagnostics"])

    def test_failed_build_prevents_service_and_provider_execution(self):
        self.value["build"] = [sys.executable, "-c", "raise SystemExit(9)"]
        self.assertIn("DECLARED_BUILD_FAILED", self.run_selected()["diagnostics"])
        self.assertFalse((self.root / "server.pid").exists())

    def test_provider_deadline_cleans_up_service_and_process_group(self):
        self.value["provider"] = self.program(
            "slow-provider",
            PROVIDER.replace(
                "Path('provider-called')", "__import__('time').sleep(5); Path('provider-called')"
            ),
            self.provider["version"],
            "pa11y",
        )
        self.value["limits"]["route_seconds"] = 1
        result = self.run_selected()
        self.assertIn("EXECUTION_DEADLINE", result["diagnostics"])
        self.assert_stopped()

    def test_lighthouse_scores_and_numeric_metrics_remain_independent(self):
        raw = json.dumps(
            {
                "audits": {
                    "contrast": {"score": 0.5},
                    "largest-contentful-paint": {
                        "numericValue": 1200,
                        "numericUnit": "millisecond",
                    },
                    "manual-review": {"score": None},
                },
                "categories": {"performance": {"score": 0.99}},
            }
        ).encode()
        rows = WEB.measurements("lighthouse", raw, "/", {"largest-contentful-paint": 1000})
        self.assertEqual(len(rows), 3)
        self.assertEqual(
            next(row for row in rows if row["audit_id"] == "contrast")["severity"], "warning"
        )
        self.assertEqual(
            next(row for row in rows if row["audit_id"] == "manual-review")["severity"],
            "unavailable",
        )
        self.assertNotIn("performance", {row["audit_id"] for row in rows})

    def test_empty_nonfinite_or_missing_budget_results_cannot_be_green(self):
        for raw, budget in [
            (b'{"audits":{}}', {}),
            (b'{"audits":{"x":{"numericValue":1e999}}}', {}),
            (b'{"audits":{"x":{"numericValue":1}}}', {"not-measured": 10}),
        ]:
            with self.subTest(raw=raw), self.assertRaises(WEB.GOV.RefusalError):
                WEB.measurements("lighthouse", raw, "/", budget)


if __name__ == "__main__":
    unittest.main()
