# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

from __future__ import annotations

import os
from pathlib import Path
import subprocess
import unittest

import yaml

ROOT = Path(__file__).resolve().parents[1]


class ManualTrialTests(unittest.TestCase):
    def setUp(self):
        self.example = ROOT / "integrations/github/manual.example.yml"
        self.workflow = yaml.safe_load(self.example.read_text())
        self.steps = self.workflow["jobs"]["trial"]["steps"]

    def test_example_is_the_owned_manual_only_workflow_with_explicit_report_consent(self):
        self.assertEqual(
            self.example.read_bytes(), (ROOT / ".github/workflows/try-egolint.yml").read_bytes()
        )
        events = self.workflow.get("on", self.workflow.get(True))
        self.assertEqual(set(events), {"workflow_dispatch"})
        inputs = events["workflow_dispatch"]["inputs"]
        self.assertEqual(inputs["execution"]["default"], "native")
        self.assertEqual(inputs["profile"]["default"], "fast")
        self.assertEqual(inputs["enforcement"]["default"], "observe")
        self.assertFalse(inputs["retain_reports"]["default"])
        self.assertEqual(self.workflow["permissions"], {"contents": "read"})

    def test_producer_is_immutable_and_separate_from_the_consumer(self):
        checkouts = [
            step for step in self.steps if str(step.get("uses", "")).startswith("actions/checkout@")
        ]
        self.assertEqual(len(checkouts), 2)
        first, producer = checkouts
        self.assertEqual(first["with"]["path"], "consumer")
        self.assertEqual(first["with"]["fetch-depth"], 0)
        self.assertEqual(producer["with"]["path"], "_egolint")
        self.assertEqual(producer["with"]["repository"], "egohygiene/egolint")
        revision = producer["with"]["ref"]
        self.assertRegex(revision, r"^[a-f0-9]{40}$")
        self.assertNotEqual(revision, "0" * 40)
        self.assertIn(revision, (ROOT / "docs/quickstart.md").read_text())
        for step in checkouts:
            self.assertFalse(step["with"]["persist-credentials"])
            self.assertRegex(step["uses"], r"@[a-f0-9]{40}$")

    def test_engine_build_is_explicit_and_native_action_needs_no_image(self):
        native = next(step for step in self.steps if step.get("id") == "native")
        engine = next(step for step in self.steps if step.get("id") == "engine")
        self.assertEqual(native["uses"], "./_egolint")
        self.assertEqual(native["with"]["command"], "validate")
        self.assertEqual(native["with"]["workspace"], "consumer")
        self.assertNotIn("image", native["with"])
        self.assertEqual(engine["with"]["command"], "lint")
        self.assertEqual(engine["with"]["workspace"], "consumer")
        self.assertEqual(engine["with"]["pull-policy"], "never")
        self.assertEqual(engine["with"]["network"], "none")
        self.assertEqual(engine["with"]["allow-unpinned-image"], "true")
        build = next(step for step in self.steps if "--build" in step.get("run", ""))
        self.assertEqual(build["if"], "inputs.execution == 'engine'")
        self.assertIn("_egolint/scripts/build_trial_image.py", build["run"])
        self.assertLess(self.steps.index(build), self.steps.index(engine))

    def test_direct_modes_forward_the_same_adoption_controls_as_shared_native(self):
        for identifier in ("native", "engine"):
            step = next(step for step in self.steps if step.get("id") == identifier)
            for name, expression in {
                "config": "${{ inputs.config }}",
                "enforcement": "${{ inputs.enforcement }}",
                "evaluation-date": "${{ inputs.evaluation_date }}",
            }.items():
                self.assertEqual(step["with"][name], expression)

    def test_minimal_native_example_is_manual_read_only_and_has_no_engine_or_upload(self):
        workflow = yaml.safe_load((ROOT / "integrations/github/native.example.yml").read_text())
        self.assertEqual(set(workflow.get("on", workflow.get(True))), {"workflow_dispatch"})
        self.assertEqual(workflow["permissions"], {"contents": "read"})
        steps = workflow["jobs"]["native"]["steps"]
        self.assertEqual(len(steps), 2)
        self.assertFalse(steps[0]["with"]["persist-credentials"])
        self.assertRegex(steps[0]["uses"], r"@[a-f0-9]{40}$")
        self.assertRegex(steps[1]["uses"], r"^egohygiene/egolint@[a-f0-9]{40}$")
        self.assertEqual(
            steps[1]["with"],
            {
                "command": "validate",
                "profile": "fast",
                "enforcement": "observe",
                "changed-only": "false",
            },
        )
        self.assertNotIn("secrets", workflow["jobs"]["native"])

    def test_report_upload_is_opt_in_canonical_and_not_a_config_failure_fallback(self):
        upload = next(
            step
            for step in self.steps
            if str(step.get("uses", "")).startswith("actions/upload-artifact@")
        )
        self.assertIn("inputs.retain_reports", upload["if"])
        self.assertIn("always()", upload["if"])
        self.assertNotIn("== '2'", upload["if"])
        self.assertEqual(
            upload["with"]["path"].splitlines(),
            ["consumer/.reports/egolint/run.json", "consumer/.reports/egolint/egolint.sarif"],
        )
        self.assertEqual(upload["with"]["retention-days"], 3)
        self.assertTrue(upload["with"]["include-hidden-files"])

    def test_actual_preflight_refuses_invalid_api_choices(self):
        preflight = self.steps[0]["run"]
        for execution in ["native", "engine"]:
            for profile in ["fast", "holistic", "security", "dependency-debt"]:
                result = subprocess.run(  # noqa: S603 -- Actual bounded workflow preflight, no consumer code.
                    ["/bin/bash", "-c", preflight],
                    env={
                        "PATH": os.environ["PATH"],
                        "TRIAL_EXECUTION": execution,
                        "TRIAL_PROFILE": profile,
                        "TRIAL_ENFORCEMENT": "observe",
                    },
                    capture_output=True,
                    check=False,
                )
                self.assertEqual(result.returncode, 0)
        for execution, profile in [("unknown", "fast"), ("native", "unknown")]:
            result = subprocess.run(  # noqa: S603 -- Actual bounded workflow preflight.
                ["/bin/bash", "-c", preflight],
                env={
                    "PATH": os.environ["PATH"],
                    "TRIAL_EXECUTION": execution,
                    "TRIAL_PROFILE": profile,
                    "TRIAL_ENFORCEMENT": "observe",
                },
                capture_output=True,
                check=False,
            )
            self.assertEqual(result.returncode, 2)

    def test_actual_preflight_rejects_unknown_enforcement_before_checkout(self):
        for mode in ("observe", "manual", "ratchet", "enforce", "unknown"):
            result = subprocess.run(  # noqa: S603 -- Execute only the owned closed-choice preflight.
                ["/bin/bash", "-c", self.steps[0]["run"]],
                env={
                    "PATH": os.environ["PATH"],
                    "TRIAL_EXECUTION": "native",
                    "TRIAL_PROFILE": "fast",
                    "TRIAL_ENFORCEMENT": mode,
                },
                capture_output=True,
                check=False,
            )
            self.assertEqual(result.returncode, 2 if mode == "unknown" else 0)


if __name__ == "__main__":
    unittest.main()
