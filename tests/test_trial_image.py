# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

# The repository's dependency-free Python suite uses unittest.
# ruff: noqa: PT027

from __future__ import annotations

import copy
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("trial_image", ROOT / "scripts/build_trial_image.py")
assert SPEC
assert SPEC.loader
BUILDER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BUILDER)


class TrialImageTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="egolint-build-fixture-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name) / "source"
        self.root.mkdir()
        self.pin = json.loads((ROOT / BUILDER.PIN).read_bytes())
        self.pin_path = self.root / BUILDER.PIN
        self.pin_path.parent.mkdir(parents=True)
        self.pin_path.write_text(json.dumps(self.pin))
        (self.root / "Dockerfile.full").write_text("FROM scratch\nCOPY payload.txt /payload.txt\n")
        (self.root / "payload.txt").write_text("committed public build fixture\n")
        self.fixture_git("init", "--quiet")
        self.commit()

    def fixture_git(self, *arguments):
        return subprocess.run(  # noqa: S603 -- Fixed disposable Git fixture, no shell.
            [  # noqa: S607 -- Git is the declared fixture runtime.
                "git",
                "-C",
                str(self.root),
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "user.name=Egolint fixture",
                "-c",
                "user.email=fixture@example.invalid",
                *arguments,
            ],
            check=True,
            capture_output=True,
        ).stdout

    def commit(self):
        self.fixture_git("add", "--all")
        self.fixture_git("commit", "--quiet", "-m", "Authored build fixture")

    def test_plan_uses_immutable_owner_pins_and_never_runs_docker(self):
        with patch.object(BUILDER, "perform_build", side_effect=AssertionError("unexpected build")):
            plan = BUILDER.create_plan(self.root, "egolint-full:trial")
        self.assertFalse(plan["tracked_source_modified"])
        self.assertFalse(plan["publishes_image"])
        self.assertFalse(plan["untracked_files_included"])
        self.assertEqual(plan["platform"], "linux/amd64")
        self.assertEqual(
            plan["source_revision"], self.fixture_git("rev-parse", "HEAD").decode().strip()
        )
        for name, reference in plan["base_images"].items():
            entry = self.pin["images"][name]
            self.assertEqual(reference, entry["reference"] + "@" + entry["digest"])
            self.assertIn(f"{name}={reference}", plan["argv"])
        self.assertNotIn("push", plan["argv"])

    def test_bad_tags_and_unreviewed_pins_are_rejected(self):
        for tag in [
            "registry.invalid/name:tag",
            "--push",
            "Name:tag",
            "local",
            "x:tag\nno",
            "x@sha256:bad",
        ]:
            with self.subTest(tag=tag), self.assertRaises(BUILDER.PlanError):
                BUILDER.create_plan(self.root, tag)
        for value in ["sha256:" + "0" * 64, "mutable", "sha256:" + "a" * 63]:
            changed = copy.deepcopy(self.pin)
            changed["images"]["MEGALINTER_IMAGE"]["digest"] = value
            self.pin_path.write_text(json.dumps(changed))
            with self.assertRaises(BUILDER.PlanError):
                BUILDER.create_plan(self.root, "egolint-full:trial")

    def test_source_edits_are_visible_and_refuse_build(self):
        (self.root / "payload.txt").write_text("uncommitted change\n")
        plan = BUILDER.create_plan(self.root, "egolint-full:trial")
        self.assertTrue(plan["tracked_source_modified"])
        with self.assertRaises(BUILDER.PlanError):
            BUILDER.perform_build(self.root, plan)

    def test_nested_bundle_cannot_select_its_consumer_repository_as_producer(self):
        nested = self.root / "untracked-bundle"
        nested.mkdir()
        with self.assertRaises(BUILDER.PlanError):
            BUILDER.create_plan(nested, "egolint-full:trial")

    def test_build_uses_committed_snapshot_preserves_source_and_returns_engine_status(self):
        (self.root / "ignored-local-secret.txt").write_text("authored untracked control\n")
        plan = BUILDER.create_plan(self.root, "egolint-full:trial")
        source = {
            p: p.read_bytes()
            for p in [self.pin_path, self.root / "payload.txt", self.root / "Dockerfile.full"]
        }
        before_status = self.fixture_git("status", "--porcelain")
        calls = []
        real_run = subprocess.run

        def execute(arguments, **kwargs):
            if arguments[0] != "docker":
                return real_run(arguments, **kwargs)
            snapshot = Path(kwargs["cwd"])
            self.assertNotEqual(snapshot, self.root)
            self.assertEqual(
                (snapshot / "payload.txt").read_bytes(), source[self.root / "payload.txt"]
            )
            self.assertFalse((snapshot / "ignored-local-secret.txt").exists())
            self.assertFalse((snapshot / ".git").exists())
            calls.append((arguments, snapshot))
            return subprocess.CompletedProcess(arguments, 17)

        with patch.object(BUILDER.subprocess, "run", side_effect=execute):
            self.assertEqual(BUILDER.perform_build(self.root, plan), 17)
        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0][0], plan["argv"])
        self.assertFalse(calls[0][1].exists(), "owned snapshot must be cleaned")
        self.assertEqual(before_status, self.fixture_git("status", "--porcelain"))
        for path, contents in source.items():
            self.assertEqual(path.read_bytes(), contents)

    def test_export_ignored_build_input_cannot_use_a_different_working_copy(self):
        (self.root / ".gitattributes").write_text(
            ".config/release/base-images.v1.json export-ignore\n"
        )
        self.commit()
        plan = BUILDER.create_plan(self.root, "egolint-full:trial")
        with self.assertRaises(FileNotFoundError):
            BUILDER.perform_build(self.root, plan)

    def test_archive_rejects_traversal_links_duplicate_and_oversize_members(self):
        for kind in ["traversal", "link", "duplicate", "oversize"]:
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                archive_path, output = root / "bad.tar", root / "out"
                output.mkdir()
                with tarfile.open(archive_path, "w") as archive:
                    member = tarfile.TarInfo("../escape" if kind == "traversal" else "data")
                    if kind == "link":
                        member.type = tarfile.SYMTYPE
                        member.linkname = "../outside"
                    archive.addfile(member, io.BytesIO())
                    if kind == "duplicate":
                        archive.addfile(member, io.BytesIO())
                with (
                    patch.object(BUILDER, "MAX_MEMBERS", 0 if kind == "oversize" else 100),
                    self.assertRaises(BUILDER.PlanError),
                ):
                    BUILDER.unpack_source(archive_path, output)
                self.assertFalse((root / "escape").exists())

    def test_cli_default_prints_plan_and_does_not_invoke_build(self):
        capture = io.StringIO()
        with (
            patch.object(BUILDER, "ROOT", self.root),
            patch.object(sys, "argv", ["build_trial_image.py"]),
            patch("sys.stdout", capture),
            patch.object(
                BUILDER, "perform_build", side_effect=AssertionError("build not requested")
            ),
        ):
            self.assertEqual(BUILDER.main(), 0)
        self.assertEqual(json.loads(capture.getvalue())["operation"], "local-engine-build-plan")


if __name__ == "__main__":
    unittest.main()
