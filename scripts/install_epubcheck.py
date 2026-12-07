#!/usr/bin/env python3
"""Explicit, hash-verified EPUBCheck setup; checking never invokes this installer."""

# Setup validation keeps actionable CLI errors at the failing boundary.
# ruff: noqa: TRY003
import argparse
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import shutil
import stat
import tempfile
from urllib.parse import urlsplit
import urllib.request
import zipfile


def install(archive, destination, pin):
    if destination.exists() or destination.is_symlink():
        raise ValueError("destination must not exist")
    expected = pin["distribution"]
    with archive.open("rb") as source:
        data = source.read(expected["bytes"] + 1)
    if len(data) != expected["bytes"] or hashlib.sha256(data).hexdigest() != expected["sha256"]:
        raise ValueError("distribution size/SHA-256 mismatch")
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(
        prefix=".epubcheck-setup-", dir=destination.parent
    ) as temporary:
        staging = Path(temporary) / "provider"
        staging.mkdir()
        with zipfile.ZipFile(io.BytesIO(data)) as package:
            seen = set()
            for entry in package.infolist():
                name = entry.filename
                parts = PurePosixPath(name).parts
                mode = entry.external_attr >> 16
                if (
                    name in seen
                    or not name.startswith(expected["prefix"])
                    or "\\" in name
                    or name.startswith("/")
                    or any(p in (".", "..") for p in parts)
                    or stat.S_IFMT(mode) not in (0, stat.S_IFREG, stat.S_IFDIR)
                ):
                    raise ValueError("unsafe/duplicate distribution entry")
                seen.add(name)
                if entry.is_dir():
                    continue
                relative = name[len(expected["prefix"]) :]
                record = pin["files"].get(relative)
                if not record or entry.file_size != record["bytes"]:
                    raise ValueError("unexpected distribution file")
                with package.open(entry) as source:
                    contents = source.read(record["bytes"] + 1)
                if (
                    len(contents) != record["bytes"]
                    or hashlib.sha256(contents).hexdigest() != record["sha256"]
                ):
                    raise ValueError("distribution member SHA-256 mismatch")
                target = staging / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(contents)
                target.chmod(0o444)
            files = {
                str(path.relative_to(staging)) for path in staging.rglob("*") if path.is_file()
            }
            if files != set(pin["files"]):
                raise ValueError("incomplete distribution")
        # Reserve destination without overwriting another setup, then fill only
        # that newly owned directory. Failure removes only our reservation.
        destination.mkdir()
        try:
            for entry in staging.iterdir():
                shutil.move(str(entry), destination / entry.name)
        except BaseException:
            shutil.rmtree(destination)
            raise


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--archive", type=Path)
    source.add_argument(
        "--download", action="store_true", help="explicitly fetch the one pinned official URL"
    )
    parser.add_argument("--destination", required=True, type=Path)
    parser.add_argument(
        "--pin",
        type=Path,
        default=Path(__file__).resolve().parents[1] / ".config/toolchain/epubcheck.v1.json",
    )
    args = parser.parse_args()
    pin = json.loads(args.pin.read_text())
    if args.download:
        with tempfile.TemporaryDirectory(prefix="epubcheck-download-") as temporary:
            archive = Path(temporary) / "provider.zip"
            address = urlsplit(pin["distribution"]["url"])
            if (
                address.scheme != "https"
                or address.netloc != "github.com"
                or not address.path.startswith("/w3c/epubcheck/releases/download/")
            ):
                raise ValueError("setup requires the pinned official HTTPS release URL")
            request = urllib.request.Request(  # noqa: S310 -- Fixed official HTTPS release validated above.
                pin["distribution"]["url"],
                headers={"User-Agent": "egolint-explicit-provider-setup/1"},
            )
            with (
                urllib.request.urlopen(request, timeout=60) as response,  # noqa: S310 -- Reviewed HTTPS release.
                archive.open("wb") as target,
            ):
                remaining = pin["distribution"]["bytes"] + 1
                while remaining:
                    block = response.read(min(65536, remaining))
                    if not block:
                        break
                    target.write(block)
                    remaining -= len(block)
            install(archive, args.destination, pin)
    else:
        install(args.archive, args.destination, pin)
    print("Installed verified EPUBCheck " + pin["version"] + " at " + str(args.destination))


if __name__ == "__main__":
    main()
