# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

from __future__ import annotations

import importlib.util
import json
import os
from pathlib import Path
import subprocess  # nosec B404
import sys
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


class SecretScannerPolicyTests(unittest.TestCase):
    def test_owned_rules_preserve_detectors_and_remove_mutable_inheritance(self):
        policy = module("update_betterleaks_policy")
        canonical = policy.POLICY / ".betterleaks.toml"
        self.assertEqual(canonical.read_text(), policy.render())
        upstream = tomllib.loads((policy.POLICY / "upstream.v1.7.3.toml").read_text())
        selected = tomllib.loads(canonical.read_text())
        self.assertNotIn("extend", selected)
        self.assertEqual(len(selected["rules"]), policy.RULE_COUNT)
        self.assertEqual(selected["rules"], upstream["rules"])
        self.assertNotIn("lock", selected["prefilter"])
        self.assertNotIn("fixtures", selected["prefilter"])

    def test_default_owner_and_optional_providers_have_explicit_offline_controls(self):
        source = yaml.safe_load((ROOT / ".mega-linter.yml").read_text())
        security = yaml.safe_load((ROOT / ".mega-linter.security.yml").read_text())
        ownership = json.loads((ROOT / ".config/security/scanner-ownership.json").read_text())
        self.assertEqual(
            ownership["capabilities"]["secret_detection"]["primary"], ["REPOSITORY_BETTERLEAKS"]
        )
        for identifier in ["REPOSITORY_SECRETLINT", "REPOSITORY_TRUFFLEHOG"]:
            self.assertIn(identifier, source["DISABLE_LINTERS"])
            self.assertNotIn(identifier, security["ENABLE_LINTERS"])
        self.assertIn("--validation=false", source["REPOSITORY_BETTERLEAKS_ARGUMENTS"])
        self.assertIn("--no-verification", source["REPOSITORY_TRUFFLEHOG_ARGUMENTS"])
        self.assertIn("--no-update", source["REPOSITORY_TRUFFLEHOG_ARGUMENTS"])
        self.assertFalse(source["REPOSITORY_BETTERLEAKS_FORWARD_EXCLUDED_DIRECTORIES"])

    def test_image_projection_resolves_privacy_adapter_inside_owned_policy(self):
        renderer = module("render_image_profiles")
        rendered = yaml.safe_load(renderer.render_profile((ROOT / ".mega-linter.yml").read_text()))
        self.assertEqual(
            rendered["REPOSITORY_BETTERLEAKS_CLI_EXECUTABLE"],
            ["python3", "/opt/egolint/.config/security/betterleaks/adapter.py"],
        )
        self.assertEqual(
            rendered["REPOSITORY_BETTERLEAKS_RULES_PATH"],
            "/opt/egolint/.config/security/betterleaks",
        )

    @unittest.skipUnless(
        sys.platform == "linux" and os.uname().machine == "x86_64",
        "Linux x86_64 qualification filter",
    )
    def test_qualification_network_denial_blocks_real_socket_creation(self):
        probe = module("qualify_secret_scanners")
        result = subprocess.run(
            [
                sys.executable,
                "-c",
                "import socket; socket.socket(socket.AF_INET, socket.SOCK_STREAM)",
            ],
            preexec_fn=probe.deny_network,
            capture_output=True,
            check=False,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b"Operation not permitted", result.stderr)


if __name__ == "__main__":
    unittest.main()
