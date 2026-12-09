# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT
"""Exercise upstream parsing and the real OS boundary independently."""
# Keep qualification dependency-free through Python's standard-library runner.
# ruff: noqa: PT027

from __future__ import annotations

import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "diagram_validation", ROOT / "scripts/diagram_validation.py"
)
assert SPEC
assert SPEC.loader
diagram = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(diagram)
FIXTURES = ROOT / "tests/fixtures/diagram-validation"


class DiagramEnvelopeTests(unittest.TestCase):
    def test_unsupported_format_never_becomes_clean(self) -> None:
        for name in ["sample.puml", "hostile.puml", "sample.excalidraw", "hostile.excalidraw"]:
            with self.subTest(name=name):
                code, report = diagram.validate(FIXTURES, [name])
                self.assertEqual(code, 3)
                self.assertFalse(report["complete"])
                self.assertEqual(report["sources"][0]["results"][0]["state"], "unavailable")

    def test_empty_preserves_separate_state(self) -> None:
        code, report = diagram.validate(FIXTURES, ["empty.mmd"])
        self.assertEqual(code, 3)
        self.assertEqual(report["sources"][0]["results"][0]["state"], "empty")

    def test_duplicate_and_unbounded_selections_fail(self) -> None:
        for names in [[], ["pie.mmd", "pie.mmd"], [f"source-{n}.mmd" for n in range(17)]]:
            with self.assertRaises(diagram.UnavailableError):
                diagram.validate(FIXTURES, names)

    def test_traversal_absolute_and_symlink_inputs_are_unavailable(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "linked.mmd").symlink_to(FIXTURES / "pie.mmd")
            for name in [
                "../pie.mmd",
                str(FIXTURES / "pie.mmd"),
                "linked.mmd",
                ".git/config",
                "bad\nname.mmd",
            ]:
                with self.subTest(name=name):
                    code, report = diagram.validate(root, [name])
                    self.assertEqual(code, 3)
                    self.assertEqual(report["sources"][0]["results"][0]["state"], "unavailable")

    def test_oversized_and_non_utf8_sources_fail_without_parser(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "large.mmd").write_bytes(b"x" * (diagram.MAX_INPUT + 1))
            (root / "binary.mmd").write_bytes(b"\xff")
            code, report = diagram.validate(root, ["large.mmd", "binary.mmd"])
            self.assertEqual(code, 3)
            self.assertEqual(
                [r["results"][0]["state"] for r in report["sources"]], ["truncated", "unavailable"]
            )

    def test_missing_runtime_is_unavailable(self) -> None:
        code, report = diagram.validate(FIXTURES, ["pie.mmd"], node="/unavailable")
        self.assertEqual(code, 3)
        self.assertEqual(report["sources"][0]["results"][0]["state"], "unavailable")

    def test_fifo_is_rejected_without_blocking_the_controller(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            os.mkfifo(root / "pipe.mmd")
            start = time.monotonic()
            code, report = diagram.validate(root, ["pipe.mmd"])
            self.assertEqual(code, 3)
            self.assertLess(time.monotonic() - start, 1)
            self.assertEqual(report["sources"][0]["results"][0]["state"], "unavailable")


class QualifiedDiagramProviderTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        try:
            with diagram.runtime() as (stage, argv):
                result = diagram.isolated(
                    argv, stage, {"format": "mermaid", "source": 'pie\n"A" : 1'}
                )
            if result["results"][0]["state"] != "valid":
                diagram.reject("diagram.positive-control-failed")
        except (ValueError, OSError) as error:
            if os.environ.get("EGOLINT_REQUIRE_DIAGRAM_PROVIDER") == "1":
                reason = "Required actual diagram capability is unavailable"
                raise RuntimeError(reason) from error
            reason = "Optional exact Linux parser/runtime tuple unavailable"
            raise unittest.SkipTest(reason) from error

    def test_five_actual_upstream_kinds_parse_without_rendering(self) -> None:
        names = ["pie.mmd", "info.mmd", "packet.mmd", "architecture.mmd", "gitgraph.mmd"]
        code, report = diagram.validate(FIXTURES, names)
        self.assertEqual(code, 0)
        self.assertTrue(report["complete"])
        self.assertTrue(all(r["results"][0]["state"] == "valid" for r in report["sources"]))

    def test_invalid_source_is_sanitized_and_region_is_stable(self) -> None:
        code, report = diagram.validate(FIXTURES, ["invalid.md", "invalid.mmd"])
        self.assertEqual(code, 1)
        first = report["sources"][0]["results"][0]
        self.assertEqual(first["state"], "invalid")
        self.assertEqual(first["region"]["start"]["line"], 5)
        self.assertEqual(first["rule_id"], "diagram.syntax-rejected")
        self.assertTrue(first["remediation"])
        self.assertNotIn("PRIVATE_SOURCE_SENTINEL", json.dumps(report))
        self.assertNotIn(str(ROOT), json.dumps(report))

    def test_embedded_sources_preserve_unavailable_and_truncated_states(self) -> None:
        code, report = diagram.validate(FIXTURES, ["embedded.md", "truncated.md"])
        self.assertEqual(code, 3)
        self.assertEqual(
            [r["state"] for r in report["sources"][0]["results"]],
            ["valid", "unavailable", "unavailable"],
        )
        self.assertEqual(report["sources"][1]["results"][0]["state"], "truncated")

    def test_unknown_and_consumer_initialization_never_parse_as_valid(self) -> None:
        code, report = diagram.validate(FIXTURES, ["unknown.mmd", "active.mmd"])
        self.assertEqual(code, 3)
        self.assertEqual(
            [r["results"][0]["state"] for r in report["sources"]], ["unknown", "unavailable"]
        )

    def test_markdown_count_and_nested_embedding_bounds(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "many.md").write_text("```mermaid\ninfo\n```\n" * 33)
            (root / "nested.md").write_text("> ```mermaid\n> info\n> ```\n")
            code, report = diagram.validate(root, ["many.md", "nested.md"])
            self.assertEqual(code, 3)
            self.assertEqual(report["sources"][0]["results"][0]["state"], "truncated")
            self.assertEqual(
                report["sources"][1]["results"][0]["reason"], "diagram.embedding-unqualified"
            )

    def test_results_and_source_modes_are_location_independent(self) -> None:
        reports = []
        for _ in range(2):
            with tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                target = root / "source.md"
                shutil.copyfile(FIXTURES / "invalid.md", target)
                target.chmod(0o640)
                before = (target.read_bytes(), target.stat().st_mode)
                reports.append(diagram.validate(root, [target.name]))
                self.assertEqual((target.read_bytes(), target.stat().st_mode), before)
        self.assertEqual(*reports)

    def test_markdown_indentation_restores_columns_and_eof_is_bounded(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "plain.md").write_text('```mermaid\npie\n"A" : nope\n```\n')
            (root / "indent.md").write_text('   ```mermaid\n   pie\n   "A" : nope\n   ```\n')
            (root / "eof.mmd").write_text('pie\n"A" :')
            code, report = diagram.validate(root, ["plain.md", "indent.md", "eof.mmd"])
            self.assertEqual(code, 1)
            positions = [r["results"][0]["region"]["start"] for r in report["sources"]]
            self.assertEqual(positions[1]["column"], positions[0]["column"] + 3)
            self.assertEqual(positions[1]["line"], positions[0]["line"])
            self.assertEqual(positions[2]["line"], 2)

    def probe(self, source: str, payload: dict) -> dict:
        with tempfile.TemporaryDirectory() as tmp:
            worker = Path(tmp) / "probe.mjs"
            worker.write_text(source)
            with diagram.runtime() as (stage, argv):
                return diagram.isolated(argv, stage, payload, worker=worker)

    def test_actual_namespace_denies_host_reads_writes_and_host_network(self) -> None:
        with tempfile.TemporaryDirectory() as tmp, socket.socket() as listener:
            canary = Path(tmp) / "host-private-canary"
            canary.write_text("PRIVATE_HOST_NONCE")
            listener.bind(("127.0.0.1", 0))
            listener.listen(1)
            listener.setblocking(False)
            payload = {
                "source": json.dumps(
                    {
                        "canary": str(canary),
                        "port": listener.getsockname()[1],
                        "host_network": str(Path("/proc/self/ns/net").readlink()),
                    }
                )
            }
            script = r"""import fs from 'node:fs'; import net from 'node:net';
let text=''; for await(const c of process.stdin) text+=c;
const request=JSON.parse(JSON.parse(text).source);
let readDenied=false,writeDenied=false;
try { fs.readFileSync(request.canary); } catch { readDenied=true; }
try { fs.writeFileSync('/provider/node_modules/@mermaid-js/parser/package.json','mutation'); } catch { writeDenied=true; }
const networkDenied=await new Promise(resolve=>{ const s=net.connect({host:'127.0.0.1',port:request.port});s.setTimeout(300);s.on('connect',()=>{s.destroy();resolve(false)});s.on('error',()=>resolve(true));s.on('timeout',()=>{s.destroy();resolve(true)}); });
const isolated=fs.readlinkSync('/proc/self/ns/net')!==request.host_network;
const limits=fs.readFileSync('/proc/self/limits','utf8');
const bounded=/Max cpu time\s+3\s+3/.test(limits)&&/Max address space\s+1073741824\s+1073741824/.test(limits)&&/Max file size\s+0\s+0/.test(limits)&&/Max open files\s+64\s+64/.test(limits);
const valid=readDenied&&writeDenied&&networkDenied&&isolated&&bounded;
process.stdout.write(JSON.stringify({schema_version:1,results:[{state:valid?'valid':'invalid',reason:valid?'diagram.syntax-accepted':'diagram.syntax-rejected',region:{start:{line:1,column:1},end:{line:1,column:1}}}]}));"""
            result = self.probe(script, payload)
            self.assertEqual(result["results"][0]["state"], "valid")
            self.assertEqual(canary.read_text(), "PRIVATE_HOST_NONCE")
            with self.assertRaises(BlockingIOError):
                listener.accept()

    def test_output_and_cpu_and_wall_bounds_are_actual_process_controls(self) -> None:
        for script, reason in [
            ("process.stdout.write('x'.repeat(1048576));", "diagram.provider-output-limit"),
            ("for(;;){}", "diagram.provider-unavailable"),
        ]:
            with self.subTest(script=script), self.assertRaises(diagram.UnavailableError) as caught:
                self.probe(script, {"source": ""})
            self.assertEqual(str(caught.exception), reason)
        start = time.monotonic()
        with (
            patch.object(diagram, "WALL_SECONDS", 0.5),
            self.assertRaises(diagram.UnavailableError) as caught,
        ):
            self.probe("setInterval(()=>{},1000);", {"source": ""})
        self.assertEqual(str(caught.exception), "diagram.provider-timeout")
        self.assertLess(time.monotonic() - start, 3)

    def test_malformed_or_leaky_worker_protocol_cannot_become_clean(self) -> None:
        for output in [
            "{",
            "null",
            "[]",
            '{"schema_version":1,"results":[]}',
            '{"schema_version":1,"results":[{"state":"valid","reason":"PRIVATE_SOURCE_SENTINEL"}]}',
        ]:
            with self.subTest(output=output), self.assertRaises(diagram.UnavailableError):
                self.probe("process.stdout.write(" + json.dumps(output) + ");", {"source": ""})

    def test_public_cli_uses_read_only_closed_report(self) -> None:
        before = {
            p: hashlib.sha256(p.read_bytes()).hexdigest() for p in FIXTURES.iterdir() if p.is_file()
        }
        result = subprocess.run(  # noqa: S603 - Own CLI and authored fixture, no shell.
            [
                sys.executable,
                str(ROOT / "scripts/diagram_validation.py"),
                "--workspace",
                str(FIXTURES),
                "pie.mmd",
            ],
            capture_output=True,
            check=False,
            timeout=15,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(json.loads(result.stdout)["complete"])
        self.assertEqual(before, {p: hashlib.sha256(p.read_bytes()).hexdigest() for p in before})


if __name__ == "__main__":
    unittest.main()
