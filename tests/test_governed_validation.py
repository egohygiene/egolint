# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT
"""Real bounded-filesystem and owner-reference controls for governed validation."""

from __future__ import annotations

import copy
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest import mock

from jsonschema import Draft202012Validator, FormatChecker
import yaml

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "governed_validation", ROOT / "scripts/governed_validation.py"
)
GOV = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GOV)
CLOCK = "2026-11-14T00:00:00Z"


class GovernedValidationTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.path = self.root / "docs/diagnostics/one.md"
        self.path.parent.mkdir(parents=True)
        self.declaration = json.loads(
            (
                ROOT / "vendor/hygiene/governed/fixtures/repository-diagnosis/public-summary.json"
            ).read_text()
        )
        self.declaration["observation"] = {
            "state": "not-collected",
            "observed_at": None,
            "source_revision": None,
            "index_generated_at": None,
            "source_digest": None,
        }
        self.declaration["index"]["mode"] = "none"
        template = (
            ROOT
            / "vendor/aether/governed/library/organization/skills/quality/create-diagnosis-record/templates/DIAGNOSIS_RECORD.template.md"
        ).read_text()
        self.metadata = yaml.safe_load(template.split("---", 2)[1])
        self.metadata.update(
            id="diag-20261113-controlled-case",
            created="2026-11-13T00:00:00Z",
            updated="2026-11-13T00:00:00Z",
            sensitivity="public",
        )
        self.metadata["context"]["repository"] = self.declaration["repository"]
        self.body = template.split("---", 2)[2]
        self.save_record()

    def save_record(self):
        self.path.write_text(
            "---\n" + yaml.safe_dump(self.metadata, sort_keys=False) + "---" + self.body
        )

    def run_diagnosis(self, **kwargs):
        (self.root / "selection.json").write_text(json.dumps(self.declaration))
        return GOV.run("diagnosis", self.root, "selection.json", CLOCK, **kwargs)

    def codes(self, result):
        return {row["rule_id"].removeprefix("EGO-GOV-") for row in result["findings"]}

    def test_valid_record_keeps_truth_health_and_publication_independent(self):
        result = self.run_diagnosis()
        self.assertEqual(result["status"], "valid")
        self.assertEqual(result["health"], "unknown")
        self.assertFalse(result["structural_pass_is_truth"])
        self.assertFalse(result["publication_authorized"])
        self.assertEqual(
            set(result["public_summary"]), {"capability", "applicability", "adoption", "freshness"}
        )

    def test_missing_required_headings_and_order_are_distinct_from_valid_prose(self):
        self.body = self.body.replace("## 5. Hypotheses", "## 5. Unrelated heading")
        self.save_record()
        self.assertIn("HEADING_ORDER_INVALID", self.codes(self.run_diagnosis()))

    def test_evidence_and_hypothesis_references_are_not_guessed(self):
        self.body = self.body.replace("| 1 | unknown |", "| 1 | unknown | E-999 H-999")
        self.save_record()
        self.assertIn("EVIDENCE_REFERENCE_MISSING", self.codes(self.run_diagnosis()))

    def test_duplicate_evidence_id_is_rejected(self):
        row = next(line for line in self.body.splitlines() if line.startswith("| E-001 |"))
        self.body = self.body.replace(row, row + "\n" + row, 1)
        self.save_record()
        self.assertIn("DUPLICATE_EVIDENCE_ID", self.codes(self.run_diagnosis()))

    def test_confirmed_root_cause_requires_the_selected_confirmed_hypothesis(self):
        self.metadata["root_cause"] = {"status": "confirmed", "hypothesis_id": "H-001"}
        self.save_record()
        self.assertIn("ROOT_CAUSE_NOT_CONFIRMED", self.codes(self.run_diagnosis()))
        self.body = self.body.replace("| H-001 | proposed |", "| H-001 | confirmed |")
        self.save_record()
        self.assertEqual(self.run_diagnosis()["status"], "valid")

    def test_redaction_marker_requires_disclosure_without_echoing_content(self):
        self.body += "\n[redacted] synthetic-private-marker\n"
        self.save_record()
        result = self.run_diagnosis()
        self.assertIn("REDACTION_DISCLOSURE_REQUIRED", self.codes(result))
        self.assertNotIn("synthetic-private-marker", json.dumps(result))
        self.metadata["redactions"] = "present"
        self.save_record()
        self.assertEqual(self.run_diagnosis()["status"], "valid")

    def test_duplicate_frontmatter_key_and_invalid_schema_do_not_leak_values(self):
        self.path.write_text(
            self.path.read_text().replace(
                "status: open", "status: open\nstatus: synthetic-private-marker"
            )
        )
        result = self.run_diagnosis()
        self.assertIn("DUPLICATE_YAML_MEMBER", self.codes(result))
        self.assertNotIn("synthetic-private-marker", json.dumps(result))

    def test_yaml_aliases_and_malformed_documents_are_bounded(self):
        self.path.write_text("---\nid: &a [*a]\n---\n")
        self.assertIn("YAML_ALIAS_REFUSED", self.codes(self.run_diagnosis()))
        self.path.write_text("---\nid: [unterminated\n---\n")
        self.assertEqual(self.run_diagnosis()["status"], "unavailable")

    def test_supersession_cycles_are_rejected(self):
        original = self.metadata["id"]
        self.metadata["superseded_by"] = ["diag-20261113-second-case"]
        self.save_record()
        second = copy.deepcopy(self.metadata)
        second["id"] = "diag-20261113-second-case"
        second["superseded_by"] = [original]
        self.path.with_name("two.md").write_text(
            "---\n" + yaml.safe_dump(second) + "---" + self.body
        )
        self.assertIn("SUPERSESSION_CYCLE", self.codes(self.run_diagnosis()))

    def test_opted_out_unknown_and_not_applicable_never_scan_records(self):
        self.path.unlink()
        self.path.parent.rmdir()
        for applicability, adoption, expected in [
            ("optional", "opted-out", "opted-out"),
            ("unknown", "undecided", "unavailable"),
            ("not-applicable", "enabled", "not-applicable"),
        ]:
            with self.subTest(applicability=applicability):
                self.declaration["applicability"]["state"] = applicability
                self.declaration["adoption"]["state"] = adoption
                self.assertEqual(self.run_diagnosis()["status"], expected)

    def test_absence_does_not_become_healthy_records(self):
        self.path.unlink()
        result = self.run_diagnosis()
        self.assertEqual(result["status"], "no-records")
        self.assertEqual(result["health"], "unknown")

    @unittest.skipUnless(hasattr(os, "symlink"), "requires filesystem symlinks")
    def test_symlink_directory_or_record_cannot_expose_outside_content(self):
        self.path.unlink()
        outside = self.root / "outside-secret.txt"
        outside.write_text("synthetic-private-marker")
        self.path.symlink_to(outside)
        result = self.run_diagnosis()
        self.assertEqual(result["status"], "unavailable")
        self.assertNotIn("synthetic-private-marker", json.dumps(result))

    @unittest.skipUnless(hasattr(os, "mkfifo"), "requires POSIX FIFO")
    def test_fifo_is_refused_before_any_read(self):
        self.path.unlink()
        os.mkfifo(self.path)
        self.assertEqual(self.run_diagnosis()["status"], "unavailable")

    def test_tracked_index_cannot_be_silently_omitted(self):
        self.declaration["index"]["mode"] = "tracked"
        self.assertIn("TRACKED_INDEX_UNAVAILABLE", self.codes(self.run_diagnosis()))

    def test_source_revision_mismatch_is_visible(self):
        self.assertIn(
            "REPRESENTED_REVISION_MISMATCH",
            self.codes(self.run_diagnosis(source_revision="b" * 40)),
        )

    def test_actual_owner_claim_fixtures_retain_exact_classification(self):
        owner = GOV.reference("claims")
        for name in (
            "compatibility",
            "stale",
            "estimated",
            "benchmark",
            "blocked",
            "provider-reported",
        ):
            with self.subTest(name=name):
                item = json.loads(
                    (ROOT / f"vendor/hygiene/governed/fixtures/claims/{name}.json").read_text()
                )
                (self.root / "claim.json").write_text(json.dumps(item))
                selection = {
                    "schema": "egolint.claim-selection/v1",
                    "claims": ["claim.json"],
                    "projections": [],
                }
                (self.root / "claims.json").write_text(json.dumps(selection))
                expected = owner.assess(item, as_of=CLOCK)
                result = GOV.run("claims", self.root, "claims.json", CLOCK)
                self.assertNotEqual(result["status"], "unavailable", result)
                self.assertTrue(set(expected["diagnostics"]) <= self.codes(result))

    def test_stale_evidence_cannot_preserve_a_current_green_projection(self):
        claim = json.loads(
            (ROOT / "vendor/hygiene/governed/fixtures/claims/stale.json").read_text()
        )
        (self.root / "claim.json").write_text(json.dumps(claim))
        (self.root / "status.md").write_text("synthetic green projection\n")
        projection = {
            "claim": claim["id"],
            "path": "status.md",
            "state": "verified",
            "sha256": hashlib.sha256((self.root / "status.md").read_bytes()).hexdigest(),
        }
        (self.root / "claims.json").write_text(
            json.dumps(
                {
                    "schema": "egolint.claim-selection/v1",
                    "claims": ["claim.json"],
                    "projections": [projection],
                }
            )
        )
        result = GOV.run("claims", self.root, "claims.json", CLOCK)
        self.assertIn("CLAIM_STATE_DRIFT", self.codes(result))
        (self.root / "status.md").write_text("hand edited\n")
        self.assertIn(
            "GENERATED_PROJECTION_DRIFT",
            self.codes(GOV.run("claims", self.root, "claims.json", CLOCK)),
        )

    def test_sensitive_claim_statements_are_not_echoed_on_schema_failure(self):
        (self.root / "bad.json").write_text('{"statement":"synthetic-private-marker"}')
        (self.root / "claims.json").write_text(
            json.dumps(
                {"schema": "egolint.claim-selection/v1", "claims": ["bad.json"], "projections": []}
            )
        )
        result = GOV.run("claims", self.root, "claims.json", CLOCK)
        self.assertEqual(result["status"], "unavailable")
        self.assertNotIn("synthetic-private-marker", json.dumps(result))

    def claim_selection(self, *, projections=None, evidence=None):
        claim = json.loads(
            (ROOT / "vendor/hygiene/governed/fixtures/claims/compatibility.json").read_text()
        )
        selection = {
            "schema": "egolint.claim-selection/v1",
            "claims": ["claim.json"],
            "projections": projections or [],
        }
        if evidence is not None:
            selection["evidence"] = evidence
        (self.root / "claim.json").write_text(json.dumps(claim))
        (self.root / "claims.json").write_text(json.dumps(selection))
        return claim

    def test_invalid_clock_and_revision_are_refused_even_without_records(self):
        (self.root / "claims.json").write_text(
            json.dumps({"schema": "egolint.claim-selection/v1", "claims": [], "projections": []})
        )
        for clock in ("unknown", "2026-02-30T00:00:00Z", "2026-11-14", "2026-11-14T00:00:00"):
            result = GOV.run("claims", self.root, "claims.json", clock)
            self.assertEqual(result["status"], "unavailable")
            self.assertIn("EVALUATION_CLOCK_INVALID", self.codes(result))
        result = GOV.run(
            "claims", self.root, "claims.json", CLOCK, source_revision="synthetic-private-marker"
        )
        self.assertIn("SOURCE_REVISION_INVALID", self.codes(result))
        self.assertNotIn("synthetic-private-marker", json.dumps(result))

    def test_public_evidence_binding_checks_local_bytes_without_changing_owner_dialect(self):
        claim = self.claim_selection(
            evidence=[
                {
                    "claim": "compatibility.fixture-linux",
                    "evidence": "raw-fixture",
                    "path": "raw.txt",
                }
            ]
        )
        raw = b"Synthetic public evidence copy; no actual product measurement.\n"
        (self.root / "raw.txt").write_bytes(raw)
        claim["evidence"][0]["reference"] = {
            "access": "public",
            "locator": "https://example.com/fixture-evidence",
        }
        claim["evidence"][0]["sha256"] = hashlib.sha256(raw).hexdigest()
        (self.root / "claim.json").write_text(json.dumps(claim))
        result = GOV.run("claims", self.root, "claims.json", CLOCK)
        self.assertEqual(result["status"], "valid", result)
        (self.root / "raw.txt").write_text("synthetic-private-marker\n")
        result = GOV.run("claims", self.root, "claims.json", CLOCK)
        self.assertIn("LOCAL_EVIDENCE_DIGEST_MISMATCH", self.codes(result))
        self.assertNotIn("synthetic-private-marker", json.dumps(result))
        self.assertEqual(result["findings"][0]["input_kind"], "evidence")

    def test_restricted_evidence_binding_is_refused_before_opening_any_local_copy(self):
        self.claim_selection(
            evidence=[
                {
                    "claim": "compatibility.fixture-linux",
                    "evidence": "raw-fixture",
                    "path": "does-not-exist",
                }
            ]
        )
        result = GOV.run("claims", self.root, "claims.json", CLOCK)
        self.assertIn("PROTECTED_EVIDENCE_BINDING_REFUSED", self.codes(result))
        self.assertNotIn("INPUT_OR_RUNTIME_UNAVAILABLE", self.codes(result))

    def test_marked_claim_projection_ignores_unrelated_prose_and_detects_exact_drift(self):
        payload = b"\nSynthetic compatibility table.\n"
        projection = {
            "claim": "compatibility.fixture-linux",
            "path": "status.md",
            "state": "verified",
            "sha256": hashlib.sha256(payload).hexdigest(),
            "section": "support",
        }
        self.claim_selection(projections=[projection])
        block = (
            b"<!-- egolint:claim:support:start -->"
            + payload
            + b"<!-- egolint:claim:support:end -->\n"
        )
        (self.root / "status.md").write_bytes(b"Unrelated prose.\n" + block)
        self.assertEqual(GOV.run("claims", self.root, "claims.json", CLOCK)["status"], "valid")
        (self.root / "status.md").write_bytes(b"Changed unrelated prose.\n" + block)
        self.assertEqual(GOV.run("claims", self.root, "claims.json", CLOCK)["status"], "valid")
        (self.root / "status.md").write_bytes(block.replace(b"compatibility", b"hand-edited"))
        result = GOV.run("claims", self.root, "claims.json", CLOCK)
        self.assertIn("GENERATED_PROJECTION_DRIFT", self.codes(result))
        self.assertEqual(result["findings"][0]["input_index"], 0)
        (self.root / "status.md").write_bytes(block + block)
        self.assertIn(
            "PROJECTION_MARKERS_INVALID",
            self.codes(GOV.run("claims", self.root, "claims.json", CLOCK)),
        )

    def test_tracked_index_provenance_has_a_valid_round_trip_and_rejects_drift(self):
        observed = self.run_diagnosis()
        self.declaration["index"]["mode"] = "tracked"
        self.declaration["observation"] = {
            "state": "available",
            "observed_at": CLOCK,
            "source_revision": self.declaration["represented_revision"],
            "index_generated_at": CLOCK,
            "source_digest": observed["source_digest"],
        }
        index = {
            "schema": "egolint.diagnosis-index/v1",
            "source_revision": self.declaration["represented_revision"],
            "source_digest": observed["source_digest"],
            "generated_at": CLOCK,
            "records": [
                {
                    "id": self.metadata["id"],
                    "path": self.path.relative_to(self.root).as_posix(),
                    "sha256": hashlib.sha256(self.path.read_bytes()).hexdigest(),
                }
            ],
        }
        (self.root / "index.json").write_text(json.dumps(index))
        self.assertEqual(self.run_diagnosis(index_path="index.json")["status"], "valid")
        index["source_revision"] = "b" * 40
        (self.root / "index.json").write_text(json.dumps(index))
        self.assertIn(
            "INDEX_SOURCE_MISMATCH", self.codes(self.run_diagnosis(index_path="index.json"))
        )

    def test_report_schema_accepts_observations_and_rejects_publication_promotion(self):
        validator = Draft202012Validator(
            json.loads((ROOT / "schemas/governed-report.v1.schema.json").read_text()),
            format_checker=FormatChecker(),
        )
        result = self.run_diagnosis()
        validator.validate(result)
        self.assertEqual(result["evaluation"], {"as_of": CLOCK, "source_revision": None})
        result["publication_authorized"] = True
        self.assertTrue(list(validator.iter_errors(result)))

    def test_authored_examples_validate_as_synthetic_inputs_with_fixed_clocks(self):
        validator = Draft202012Validator(
            json.loads((ROOT / "schemas/governed-report.v1.schema.json").read_text()),
            format_checker=FormatChecker(),
        )
        for family, declaration, index in (
            (
                "diagnosis",
                "examples/governed/diagnosis-capability.json",
                "examples/governed/diagnosis-index.json",
            ),
            ("claims", "examples/governed/claim-selection.json", None),
        ):
            result = GOV.run(
                family, ROOT, declaration, CLOCK, source_revision="a" * 40, index_path=index
            )
            self.assertEqual(result["status"], "valid", result)
            validator.validate(result)
            self.assertFalse(result["structural_pass_is_truth"])
        stale = GOV.run(
            "claims", ROOT, "examples/governed/claim-selection.json", "2026-12-18T00:00:00Z"
        )
        self.assertIn("CLAIM_STATE_DRIFT", self.codes(stale))

    def test_control_characters_and_byte_limits_cannot_become_report_paths(self):
        for path in ("private\nmarker.md", "private\tmarker.md", "x/" + "é" * 300):
            with self.assertRaises(GOV.RefusalError):  # noqa: PT027 -- This unittest suite has no pytest runtime dependency.
                GOV.parts(path)

    def test_required_format_checkers_cannot_silently_disappear(self):
        available = {
            name: check for name, check in FormatChecker.checkers.items() if name != "date-time"
        }
        with mock.patch.dict(FormatChecker.checkers, available, clear=True):
            result = self.run_diagnosis()
        self.assertEqual(result["status"], "unavailable")
        self.assertIn("FORMAT_CHECKER_UNAVAILABLE", self.codes(result))

    def test_impossible_calendar_dates_fail_the_registered_record_format(self):
        self.metadata["created"] = "2026-02-30T00:00:00Z"
        self.save_record()
        self.assertIn("SCHEMA_INVALID", self.codes(self.run_diagnosis()))


if __name__ == "__main__":
    unittest.main()
