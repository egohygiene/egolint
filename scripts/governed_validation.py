#!/usr/bin/env python3
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT
"""Bounded local diagnosis/claim validation over immutable owner inputs.

Owner reference code classifies policy; this adapter owns file admission and
record integrity. Reports are local/private. Only public_summary is eligible
for an independently reviewed projection. Nothing is fetched or executed from
the inspected repository, and structural validity is never a truth verdict.
"""

from __future__ import annotations

import argparse
from datetime import datetime
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import stat

ROOT = Path(__file__).resolve().parents[1]
MAX_BYTES = 1024 * 1024
MAX_RECORDS = 128
MAX_PATH_BYTES = 512
MAX_PATH_DEPTH = 16
MAX_YAML_TOKENS = 8192
REDACTION_FIELDS = 6
MAX_TOTAL_BYTES = 8 * MAX_BYTES
HEADINGS = [
    "Fault Symptom",
    "Environment and Scope",
    "Evidence Register",
    "Investigation Trail",
    "Hypotheses",
    "Root Cause",
    "Remediation",
    "Validation",
    "Residual Risk and Unknowns",
    "Related Artifacts",
]


class RefusalError(ValueError):
    """Stable diagnostics never contain an input value or exception payload."""


def require(condition, code):
    if not condition:
        raise RefusalError(code)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def strict_json(data):
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, "DUPLICATE_JSON_MEMBER")
            result[key] = value
        return result

    def constant(_value):
        raise RefusalError("NONFINITE_JSON")

    result = json.loads(data, object_pairs_hook=pairs, parse_constant=constant)
    require(isinstance(result, dict), "OBJECT_REQUIRED")
    # Exponent overflow is also non-finite; reject it before schema handling.
    json.dumps(result, allow_nan=False)
    return result


def parts(relative):
    require(
        isinstance(relative, str) and 0 < len(relative.encode("utf-8")) <= MAX_PATH_BYTES,
        "BOUNDED_PATH_REQUIRED",
    )
    require(
        not any(c in relative for c in "\\:%*?[]#\x00")
        and not re.search(r"[\x00-\x1f\x7f]", relative)
        and not relative.startswith("/")
        and all(p not in ("", ".", "..") and p.casefold() != ".git" for p in relative.split("/")),
        "UNSAFE_PATH",
    )
    value = relative.split("/")
    require(len(value) <= MAX_PATH_DEPTH, "PATH_DEPTH_LIMIT")
    return value


class Files:
    """Directory-handle reads reject symlinks, special files and path escapes."""

    def __init__(self, root):
        require(hasattr(os, "O_NOFOLLOW") and hasattr(os, "O_DIRECTORY"), "PLATFORM_UNAVAILABLE")
        self.root = Path(root).resolve(strict=True)
        self.total = 0

    def directory(self, relative=None):
        descriptor = os.open(self.root, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
        try:
            for component in parts(relative) if relative else []:
                child = os.open(
                    component, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=descriptor
                )
                os.close(descriptor)
                descriptor = child
        except BaseException:
            os.close(descriptor)
            raise
        else:
            return descriptor

    def read(self, relative):
        components = parts(relative)
        descriptor = self.directory("/".join(components[:-1]) if len(components) > 1 else None)
        try:
            source = os.open(
                components[-1], os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=descriptor
            )
        finally:
            os.close(descriptor)
        with os.fdopen(source, "rb") as stream:
            before = os.fstat(stream.fileno())
            require(
                stat.S_ISREG(before.st_mode) and before.st_size <= MAX_BYTES,
                "BOUNDED_REGULAR_FILE_REQUIRED",
            )
            data = stream.read(MAX_BYTES + 1)
            after = os.fstat(stream.fileno())
        require(
            len(data) <= MAX_BYTES
            and len(data) == before.st_size
            and (before.st_size, before.st_mtime_ns, before.st_ctime_ns)
            == (after.st_size, after.st_mtime_ns, after.st_ctime_ns),
            "INPUT_CHANGED",
        )
        self.total += len(data)
        require(self.total <= MAX_TOTAL_BYTES, "TOTAL_BYTE_LIMIT")
        return data

    def records(self, directory, suffix):
        selected = []
        pending = [directory]
        entries = 0
        while pending:
            current = pending.pop()
            descriptor = self.directory(current)
            try:
                with os.scandir(descriptor) as stream:
                    names = sorted(stream, key=lambda item: item.name)
                entries += len(names)
                require(entries <= MAX_PATH_BYTES, "ENTRY_LIMIT")
                for entry in names:
                    require(not entry.is_symlink(), "SYMLINK_REFUSED")
                    relative = current + "/" + entry.name
                    parts(relative)
                    if entry.is_dir(follow_symlinks=False):
                        pending.append(relative)
                    elif entry.name.endswith(suffix):
                        require(entry.is_file(follow_symlinks=False), "SPECIAL_FILE_REFUSED")
                        selected.append(relative)
                        require(len(selected) <= MAX_RECORDS, "RECORD_LIMIT")
            finally:
                os.close(descriptor)
        return sorted(selected)


def owner_inputs():
    selection = strict_json((ROOT / ".config/rules/governed-contracts.v1.json").read_bytes())
    require(
        selection["schema"] == "egolint.governed-inputs/v1" and selection["mode"] == "observe",
        "UNSUPPORTED_SELECTION",
    )
    for relative, expected in selection["files_sha256"].items():
        parts(relative)
        require(digest((ROOT / relative).read_bytes()) == expected, "OWNER_DIGEST_MISMATCH")
    return selection


def reference(name):
    path = ROOT / "vendor/hygiene/governed/tools" / (name + ".py")
    spec = importlib.util.spec_from_file_location("egolint_owner_" + name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def schema(data, relative):
    from jsonschema import (  # noqa: PLC0415 - Optional validation dependency.
        Draft202012Validator,
        FormatChecker,
    )

    document = strict_json((ROOT / relative).read_bytes())
    checker = FormatChecker()

    def local(value):
        if isinstance(value, dict):
            require(
                "$ref" not in value or value["$ref"].startswith("#"), "NONLOCAL_SCHEMA_REFERENCE"
            )
            require(
                "format" not in value or value["format"] in checker.checkers,
                "FORMAT_CHECKER_UNAVAILABLE",
            )
            for item in value.values():
                local(item)
        elif isinstance(value, list):
            for item in value:
                local(item)

    local(document)
    # Do not serialize ValidationError: it can include protected instance values.
    require(
        not any(Draft202012Validator(document, format_checker=checker).iter_errors(data)),
        "SCHEMA_INVALID",
    )


def record(raw):
    import yaml  # noqa: PLC0415 - Optional dependency, admitted inside the safe report boundary.

    class Loader(yaml.SafeLoader):
        pass

    Loader.yaml_implicit_resolvers = {
        key: [
            (tag, expression) for tag, expression in values if tag != "tag:yaml.org,2002:timestamp"
        ]
        for key, values in Loader.yaml_implicit_resolvers.items()
    }

    def mapping(loader, node):
        result = {}
        for key_node, value_node in node.value:
            key = loader.construct_object(key_node)
            require(isinstance(key, str) and key not in result, "DUPLICATE_YAML_MEMBER")
            result[key] = loader.construct_object(value_node)
        return result

    Loader.add_constructor(yaml.resolver.BaseResolver.DEFAULT_MAPPING_TAG, mapping)
    text = raw.decode("utf-8")
    require(text.startswith("---\n"), "FRONTMATTER_REQUIRED")
    front, separator, body = text[4:].partition("\n---\n")
    require(bool(separator), "FRONTMATTER_UNTERMINATED")
    require(len(list(yaml.scan(front))) <= MAX_YAML_TOKENS, "YAML_NODE_LIMIT")
    require(
        not any(
            isinstance(token, (yaml.tokens.AliasToken, yaml.tokens.AnchorToken))
            for token in yaml.scan(front)
        ),
        "YAML_ALIAS_REFUSED",
    )
    data = yaml.load(front, Loader=Loader)  # noqa: S506 - Loader subclasses SafeLoader and rejects aliases.
    schema(data, "vendor/aether/governed/catalog/schemas/aether.diagnosis-record.v1.schema.json")
    require(
        re.findall(r"^## (?:\d+\. )?(.+?)\s*$", body, re.MULTILINE) == HEADINGS,
        "HEADING_ORDER_INVALID",
    )
    evidence, hypotheses = {}, {}
    section = None
    for line in body.splitlines():
        if line.startswith("## "):
            section = re.sub(r"^## (?:\d+\. )?", "", line).strip()
        cells = [cell.strip().strip("`*") for cell in line.strip().strip("|").split("|")]
        if not line.lstrip().startswith("|") or not cells:
            continue
        if re.fullmatch(r"E-[0-9]{3,}", cells[0]) and section in (
            "Evidence Register",
            "Validation",
        ):
            require(cells[0] not in evidence, "DUPLICATE_EVIDENCE_ID")
            evidence[cells[0]] = True
        if re.fullmatch(r"H-[0-9]{3,}", cells[0]) and section == "Hypotheses":
            require(
                cells[0] not in hypotheses and len(cells) >= REDACTION_FIELDS,
                "DUPLICATE_OR_INCOMPLETE_HYPOTHESIS",
            )
            require(
                cells[1]
                in ("proposed", "testing", "supported", "eliminated", "confirmed", "superseded"),
                "HYPOTHESIS_STATE_INVALID",
            )
            require(
                bool(re.search(r"\bE-[0-9]{3,}\b", " ".join(cells[3:]))),
                "HYPOTHESIS_EVIDENCE_REQUIRED",
            )
            hypotheses[cells[0]] = cells[1]
    require(
        set(re.findall(r"\bE-[0-9]{3,}\b", body)) <= evidence.keys(), "EVIDENCE_REFERENCE_MISSING"
    )
    require(
        set(re.findall(r"\bH-[0-9]{3,}\b", body)) <= hypotheses.keys(),
        "HYPOTHESIS_REFERENCE_MISSING",
    )
    selected = data["root_cause"]["hypothesis_id"]
    if selected is not None:
        require(selected in hypotheses, "ROOT_CAUSE_HYPOTHESIS_MISSING")
    if data["root_cause"]["status"] == "confirmed":
        require(hypotheses.get(selected) == "confirmed", "ROOT_CAUSE_NOT_CONFIRMED")
    require(
        not re.search(r"\[(?:redacted|omitted|masked)\]", body, re.IGNORECASE)
        or data["redactions"] == "present",
        "REDACTION_DISCLOSURE_REQUIRED",
    )
    require(data["created"] <= data["updated"], "RECORD_CLOCK_INVALID")
    require(
        not (data["status"] == "superseded" and not data["superseded_by"]),
        "SUPERSESSION_TARGET_REQUIRED",
    )
    return data


def finding(code, path=None, *, input_kind="declaration", input_index=None):
    return {
        "rule_id": "EGO-GOV-" + code,
        "severity": "warning",
        "path": path,
        "input_kind": input_kind,
        "input_index": input_index,
        "message": "Review the selected input against its pinned owner contract.",
        "remediation": "Repair the declared source or retain unavailable evidence; no substantive truth is inferred.",
    }


def diagnosis(files, declaration, clock, source_revision, index_path):
    owner = reference("diagnosis")
    value = strict_json(files.read(declaration))
    schema(value, "vendor/hygiene/governed/schemas/repository-diagnosis-capability.v1.schema.json")
    state = owner.assess(value, as_of=clock)
    report = {
        "applicability": state["applicability"],
        "adoption": state["adoption"],
        "public_summary": owner.public_projection(value, as_of=clock),
        "findings": [],
        "status": "unavailable",
        "health": "unknown",
    }
    report["findings"].extend(finding(code) for code in state["diagnostics"])
    if state["applicability"] == "not-applicable":
        report["status"] = "not-applicable"
        return report
    if state["adoption"] == "opted-out":
        report["status"] = "opted-out"
        return report
    if state["applicability"] in ("unknown", "blocked") or state["adoption"] != "enabled":
        return report
    if source_revision and value["represented_revision"] != source_revision:
        report["findings"].append(finding("REPRESENTED_REVISION_MISMATCH"))
    paths = files.records(value["records_path"], ".md")
    records, inventory = {}, []
    protected = False
    for position, path in enumerate(paths):
        raw = files.read(path)
        try:
            selected = record(raw)
            require(selected["id"] not in records, "DUPLICATE_RECORD_ID")
            require(
                selected["context"]["repository"] == value["repository"],
                "RECORD_REPOSITORY_MISMATCH",
            )
            records[selected["id"]] = selected
            protected |= selected["sensitivity"] != "public"
            inventory.append({"id": selected["id"], "path": path, "sha256": digest(raw)})
        except (RefusalError, ValueError, TypeError, KeyError) as error:
            code = str(error) if isinstance(error, RefusalError) else "RECORD_INVALID"
            # Record paths and IDs may themselves be sensitive.
            report["findings"].append(finding(code, input_kind="record", input_index=position))
    edges = {key: set(value["superseded_by"]) for key, value in records.items()}
    for key, item in records.items():
        for target in item["supersedes"]:
            if target in edges:
                edges[target].add(key)
            else:
                report["findings"].append(finding("SUPERSESSION_REFERENCE_MISSING"))
        if not edges[key] <= records.keys():
            report["findings"].append(finding("SUPERSESSION_REFERENCE_MISSING"))

    def visit(key, pending, complete):
        require(key not in pending, "SUPERSESSION_CYCLE")
        if key in complete:
            return
        pending.add(key)
        for target in edges.get(key, ()):
            visit(target, pending, complete)
        pending.remove(key)
        complete.add(key)

    try:
        complete = set()
        for key in edges:
            visit(key, set(), complete)
    except RefusalError as error:
        report["findings"].append(finding(str(error)))
    source_digest = digest(
        b"".join(
            (row["path"] + "\0" + row["sha256"] + "\n").encode()
            for row in sorted(inventory, key=lambda row: row["path"])
        )
    )
    observation = value["observation"]
    if observation["source_digest"] is not None and observation["source_digest"] != source_digest:
        report["findings"].append(finding("RECORD_SOURCE_DIGEST_MISMATCH"))
    if value["index"]["mode"] == "tracked" and index_path is None:
        report["findings"].append(finding("TRACKED_INDEX_UNAVAILABLE"))
    if index_path is not None:
        index = strict_json(files.read(index_path))
        require(
            set(index) == {"schema", "source_revision", "source_digest", "generated_at", "records"}
            and index["schema"] == "egolint.diagnosis-index/v1",
            "INDEX_CONTRACT_UNSUPPORTED",
        )
        require(
            index["source_revision"] == value["represented_revision"]
            and index["source_digest"] == source_digest
            and index["records"] == inventory,
            "INDEX_SOURCE_MISMATCH",
        )
        require(index["generated_at"] == observation["index_generated_at"], "INDEX_CLOCK_MISMATCH")
    # No records is an observation of absence, never a healthy/valid record verdict.
    report["status"] = (
        "non-conformant" if report["findings"] else "valid" if paths else "no-records"
    )
    report["protected_records"] = "present" if protected else "not-observed"
    report["source_digest"] = source_digest
    return report


def projection_bytes(files, projection):
    """Bind a complete file or an explicitly marked byte range, without interpreting prose."""
    require(
        set(projection)
        in (
            {"claim", "path", "state", "sha256"},
            {"claim", "path", "state", "sha256", "section"},
        )
        and isinstance(projection["sha256"], str)
        and re.fullmatch(r"[a-f0-9]{64}", projection["sha256"]),
        "PROJECTION_INVALID",
    )
    raw = files.read(projection["path"])
    if "section" not in projection:
        return raw
    marker = projection["section"]
    require(
        isinstance(marker, str) and re.fullmatch(r"[a-z0-9][a-z0-9._-]{0,63}", marker),
        "PROJECTION_SECTION_INVALID",
    )
    begin = ("<!-- egolint:claim:" + marker + ":start -->").encode()
    end = ("<!-- egolint:claim:" + marker + ":end -->").encode()
    require(raw.count(begin) == 1 and raw.count(end) == 1, "PROJECTION_MARKERS_INVALID")
    start, stop = raw.index(begin), raw.index(end)
    require(
        start + len(begin) < stop
        and (start == 0 or raw[start - 1 : start] == b"\n")
        and raw[start + len(begin) : start + len(begin) + 1] == b"\n"
        and raw[stop - 1 : stop] == b"\n"
        and (stop + len(end) == len(raw) or raw[stop + len(end) : stop + len(end) + 1] == b"\n"),
        "PROJECTION_MARKERS_INVALID",
    )
    # Exact bytes between the marker strings, including their adjacent line breaks.
    return raw[start + len(begin) : stop]


def local_evidence(files, bindings, sources):
    require(isinstance(bindings, list) and len(bindings) <= MAX_RECORDS, "EVIDENCE_BINDING_LIMIT")
    findings, seen = [], set()
    for position, binding in enumerate(bindings):
        require(set(binding) == {"claim", "evidence", "path"}, "EVIDENCE_BINDING_INVALID")
        require(binding["claim"] in sources, "EVIDENCE_CLAIM_MISSING")
        identity = (binding["claim"], binding["evidence"])
        require(identity not in seen, "DUPLICATE_EVIDENCE_BINDING")
        seen.add(identity)
        matches = [
            item
            for item in sources[binding["claim"]]["evidence"]
            if item["id"] == binding["evidence"]
        ]
        require(len(matches) == 1, "EVIDENCE_REFERENCE_MISSING")
        selected = matches[0]
        # A caller cannot turn an opaque restricted handle into a local/public read.
        require(selected["reference"]["access"] == "public", "PROTECTED_EVIDENCE_BINDING_REFUSED")
        if digest(files.read(binding["path"])) != selected["sha256"]:
            findings.append(
                finding(
                    "LOCAL_EVIDENCE_DIGEST_MISMATCH",
                    binding["path"],
                    input_kind="evidence",
                    input_index=position,
                )
            )
    return findings


def claims(files, declaration, clock, source_revision, _index_path):
    owner = reference("claims")
    value = strict_json(files.read(declaration))
    require(
        {"schema", "claims", "projections"}
        <= set(value)
        <= {"schema", "claims", "projections", "evidence"}
        and value["schema"] == "egolint.claim-selection/v1"
        and isinstance(value["claims"], list)
        and len(value["claims"]) <= MAX_RECORDS,
        "CLAIM_SELECTION_INVALID",
    )
    records, sources, findings = {}, {}, []
    for position, path in enumerate(value["claims"]):
        raw = files.read(path)
        item = owner.parse(raw)
        schema(item, "vendor/hygiene/governed/schemas/claim-provenance.v1.schema.json")
        selected = owner.assess(item, as_of=clock)
        require(item["id"] not in records, "DUPLICATE_CLAIM_ID")
        records[item["id"]] = selected
        sources[item["id"]] = item
        if source_revision and item["subject"]["revision"] != source_revision:
            findings.append(
                finding("CLAIM_REVISION_MISMATCH", input_kind="claim", input_index=position)
            )
        findings.extend(
            finding(code, input_kind="claim", input_index=position)
            for code in selected["diagnostics"]
        )
    findings.extend(local_evidence(files, value.get("evidence", []), sources))
    require(
        isinstance(value["projections"], list) and len(value["projections"]) <= MAX_RECORDS,
        "PROJECTION_LIMIT",
    )
    for position, projection in enumerate(value["projections"]):
        require(projection["claim"] in records, "PROJECTION_CLAIM_MISSING")
        selected = records[projection["claim"]]
        raw = projection_bytes(files, projection)
        if projection["sha256"] != digest(raw):
            findings.append(
                finding(
                    "GENERATED_PROJECTION_DRIFT",
                    projection["path"],
                    input_kind="projection",
                    input_index=position,
                )
            )
        if projection["state"] != selected["effective_state"]:
            findings.append(
                finding(
                    "CLAIM_STATE_DRIFT",
                    projection["path"],
                    input_kind="projection",
                    input_index=position,
                )
            )
    return {
        "status": "non-conformant" if findings else "valid" if records else "no-records",
        "findings": findings,
        "public_summary": None,
        "qualification": "provenance-and-declared-projection-integrity-only",
    }


def run(family, workspace, declaration, clock, source_revision=None, index_path=None):
    report = {
        "schema": "egolint.governed-report/v1",
        "capability": family,
        "rollout": "observe",
        "report_visibility": "local-only",
        "publication_authorized": False,
        "structural_pass_is_truth": False,
        "status": "unavailable",
        "findings": [],
    }
    try:
        selection = owner_inputs()
        report["owner_inputs"] = selection["owners"]
        require(
            isinstance(clock, str)
            and re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z", clock),
            "EVALUATION_CLOCK_INVALID",
        )
        try:
            datetime.strptime(clock, "%Y-%m-%dT%H:%M:%S%z")
        except ValueError:
            raise RefusalError("EVALUATION_CLOCK_INVALID") from None
        require(
            source_revision is None
            or (
                isinstance(source_revision, str) and re.fullmatch(r"[a-f0-9]{40}", source_revision)
            ),
            "SOURCE_REVISION_INVALID",
        )
        require(
            family in ("diagnosis", "claims")
            and not (family == "claims" and index_path is not None),
            "SELECTION_UNSUPPORTED",
        )
        report["evaluation"] = {"as_of": clock, "source_revision": source_revision}
        report.update(
            {"diagnosis": diagnosis, "claims": claims}[family](
                Files(workspace), declaration, clock, source_revision, index_path
            )
        )
    except Exception as error:  # noqa: BLE001 - Do not serialize protected exception values.  # Third-party parser exceptions must never echo protected input.
        code = str(error) if isinstance(error, RefusalError) else "INPUT_OR_RUNTIME_UNAVAILABLE"
        report["findings"].append(finding(code))
    # Stable output includes no wall clock, command output, instance values or absolute paths.
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("family", choices=("diagnosis", "claims"))
    parser.add_argument("--workspace", type=Path, required=True)
    parser.add_argument("--declaration", required=True)
    parser.add_argument("--as-of", required=True)
    parser.add_argument("--source-revision")
    parser.add_argument("--index")
    args = parser.parse_args()
    result = run(
        args.family, args.workspace, args.declaration, args.as_of, args.source_revision, args.index
    )
    print(json.dumps(result, sort_keys=True, allow_nan=False))
    return 2 if result["status"] == "unavailable" else 0


if __name__ == "__main__":
    raise SystemExit(main())
