# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

from __future__ import annotations

import hashlib
import importlib.util
import io
import json
from pathlib import Path
import platform
import tarfile
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "machete_setup", ROOT / "scripts/install_cargo_machete.py"
)
assert SPEC is not None
assert SPEC.loader is not None
setup = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(setup)


class MacheteSetupTests(unittest.TestCase):
    def fixture(self, root: Path, symlink: bool = False):
        payload = b"synthetic fixture bytes; never executed\n"
        buffer = io.BytesIO()
        with tarfile.open(fileobj=buffer, mode="w:gz") as archive:
            member = tarfile.TarInfo("upstream/cargo-machete")
            if symlink:
                member.type = tarfile.SYMTYPE
                member.linkname = "/outside"
            else:
                member.size = len(payload)
            archive.addfile(member, io.BytesIO(payload) if not symlink else None)
        contents = buffer.getvalue()
        source = root / "provider.tar.gz"
        source.write_bytes(contents)
        policy = root / "pin.json"
        machine = {"amd64": "x86_64"}.get(platform.machine().lower(), platform.machine().lower())
        policy.write_text(
            json.dumps(
                {
                    "artifacts": [
                        {
                            "os": platform.system().lower(),
                            "arch": machine,
                            "archive_bytes": len(contents),
                            "archive_sha256": hashlib.sha256(contents).hexdigest(),
                            "executable_bytes": len(payload),
                            "executable_sha256": hashlib.sha256(payload).hexdigest(),
                        }
                    ]
                }
            )
        )
        return source, policy, payload

    def test_only_double_verified_regular_bytes_are_installed_offline(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source, policy, payload = self.fixture(root)
            original = source.read_bytes()
            old_pin = setup.PIN
            try:
                setup.PIN = policy
                target = setup.install(root / "bin", source)
                self.assertEqual(target.read_bytes(), payload)
                self.assertEqual(source.read_bytes(), original)
            finally:
                setup.PIN = old_pin

    def test_tampered_or_linked_archive_never_creates_an_executable(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            old_pin = setup.PIN
            try:
                for symlink in [False, True]:
                    source, policy, _ = self.fixture(root, symlink)
                    setup.PIN = policy
                    if not symlink:
                        data = bytearray(source.read_bytes())
                        data[0] ^= 1
                        source.write_bytes(data)
                    with self.assertRaises(ValueError):  # noqa: PT027 -- unittest-only suite.
                        setup.install(root / "bin", source)
                    self.assertFalse((root / "bin/cargo-machete").exists())
            finally:
                setup.PIN = old_pin


if __name__ == "__main__":
    unittest.main()
