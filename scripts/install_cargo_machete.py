#!/usr/bin/env python3
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Explicitly provision the single reviewed host artifact; never invoked by checking."""

from __future__ import annotations

import argparse
import hashlib
import io
import json
from pathlib import Path
import platform
import tarfile
import tempfile
from urllib.parse import urlsplit
import urllib.request

PIN = Path(__file__).resolve().parents[1] / ".config/toolchain/cargo-machete.v1.json"


def install(prefix: Path, archive: Path | None = None) -> Path:
    """Verify both archive and executable before one atomic installation."""
    policy = json.loads(PIN.read_text(encoding="utf-8"))
    system = platform.system().lower()
    machine = {"amd64": "x86_64"}.get(platform.machine().lower(), platform.machine().lower())
    artifact = next(
        (item for item in policy["artifacts"] if item["os"] == system and item["arch"] == machine),
        None,
    )
    if artifact is None:
        message = "No reviewed cargo-machete host artifact for this platform"
        raise ValueError(message)
    if archive is None:
        # URL is the fixed owner-reviewed release asset, never consumer input.
        address = urlsplit(artifact["url"])
        if (
            address.scheme != "https"
            or address.netloc != "github.com"
            or not address.path.startswith("/bnjbvr/cargo-machete/releases/download/")
        ):
            message = "cargo-machete setup requires the reviewed HTTPS GitHub release asset"
            raise ValueError(message)
        request = urllib.request.Request(artifact["url"], headers={"User-Agent": "EgoLint-setup"})  # noqa: S310 -- Scheme/host checked above.
        with urllib.request.urlopen(request, timeout=30) as response:  # noqa: S310 -- Reviewed HTTPS release pin.
            contents = response.read(artifact["archive_bytes"] + 1)
    else:
        if archive.stat().st_size != artifact["archive_bytes"]:
            message = "cargo-machete archive size does not match the pin"
            raise ValueError(message)
        contents = archive.read_bytes()
    if (
        len(contents) != artifact["archive_bytes"]
        or hashlib.sha256(contents).hexdigest() != artifact["archive_sha256"]
    ):
        message = "cargo-machete archive digest does not match the pin"
        raise ValueError(message)
    with tarfile.open(fileobj=io.BytesIO(contents), mode="r:gz") as package:
        members = [
            member for member in package.getmembers() if Path(member.name).name == "cargo-machete"
        ]
        if (
            len(members) != 1
            or not members[0].isfile()
            or members[0].size != artifact["executable_bytes"]
        ):
            message = "cargo-machete archive has an unexpected executable inventory"
            raise ValueError(message)
        stream = package.extractfile(members[0])
        if stream is None:
            message = "cargo-machete executable is unavailable in the archive"
            raise ValueError(message)
        executable = stream.read(artifact["executable_bytes"] + 1)
    if (
        len(executable) != artifact["executable_bytes"]
        or hashlib.sha256(executable).hexdigest() != artifact["executable_sha256"]
    ):
        message = "cargo-machete executable digest does not match the pin"
        raise ValueError(message)
    prefix.mkdir(parents=True, exist_ok=True)
    target = prefix / "cargo-machete"
    with tempfile.NamedTemporaryFile(
        prefix=".cargo-machete-", dir=prefix, delete=False
    ) as temporary:
        temporary.write(executable)
        temporary_path = Path(temporary.name)
    try:
        temporary_path.chmod(0o755)
        temporary_path.replace(target)
    finally:
        temporary_path.unlink(missing_ok=True)
    return target


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--prefix", required=True, type=Path)
    parser.add_argument(
        "--archive", type=Path, help="Use an already downloaded pinned archive offline."
    )
    options = parser.parse_args()
    try:
        target = install(options.prefix, options.archive)
    except (OSError, ValueError, tarfile.TarError) as error:
        parser.exit(1, f"cargo-machete setup: {error}\n")
    print(f"Installed reviewed cargo-machete at {target}; add its directory to PATH.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
