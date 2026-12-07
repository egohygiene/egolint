#!/usr/bin/env python3
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

"""Project an owned offline policy from an immutable, locally retained rules snapshot."""

from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import tomllib

ROOT = Path(__file__).resolve().parents[1]
POLICY = ROOT / ".config/security/betterleaks"
RULE_COUNT = 412
PREFILTER = r"""prefilter = '''
matchesAny(get(attributes, "path", ""), [
  `(?:^|/)(?:\.git|\.reports|\.cache)(?:/.*)?$`
])
'''"""


def render() -> str:
    """Preserve detector/filter bytes while replacing only the global source exclusion list."""
    pin = json.loads((POLICY / "provider.v1.json").read_text(encoding="utf-8"))
    contents = (POLICY / "upstream.v1.7.3.toml").read_bytes()
    if hashlib.sha256(contents).hexdigest() != pin["upstream_rules_sha256"]:
        message = "immutable Betterleaks rules snapshot digest mismatch"
        raise ValueError(message)
    source = contents.decode("utf-8")
    projected, count = re.subn(r"(?ms)^prefilter = '''.*?'''", lambda _: PREFILTER, source, count=1)
    if count != 1:
        message = "expected one explicit upstream global prefilter"
        raise ValueError(message)
    result = (
        "# EgoLint-owned projection; regenerate with scripts/update_betterleaks_policy.py.\n"
        "# Detector snapshot: Betterleaks 1.7.3, source 82b306a9d338121a6fd087002a94e5c7ab685355.\n"
        "# Keep lockfiles, documentation, tests and examples in scope; only runtime output is excluded.\n"
        "# Live validation is disabled by the adapter, independently of retained rule expressions.\n"
        + projected
    )
    parsed = tomllib.loads(result)
    if parsed.get("extend") or len(parsed["rules"]) != RULE_COUNT:
        message = "owned policy must contain the complete pinned detector set"
        raise ValueError(message)
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    target = POLICY / ".betterleaks.toml"
    result = render()
    if args.check:
        if target.read_text(encoding="utf-8") != result:
            parser.exit(1, "Betterleaks owned policy is stale\n")
    else:
        target.write_text(result, encoding="utf-8")
    print("Betterleaks policy: 412 pinned detectors; live validation disabled by adapter.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
