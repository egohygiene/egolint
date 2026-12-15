#!/usr/bin/env python3
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT
"""Explicit managed-loopback web quality orchestration; raw artifacts stay private."""

from __future__ import annotations

import argparse
from contextlib import contextmanager, suppress
import hashlib
import http.client
import importlib.util
import json
import math
import os
from pathlib import Path
import signal
import socket
import subprocess
import tempfile
import time
from urllib.parse import urlsplit
import uuid

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "governed_validation", ROOT / "scripts/governed_validation.py"
)
GOV = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GOV)
MAX_OUTPUT = 2 * 1024 * 1024
MIN_PORT = 1024
MAX_PORT = 65535
HTTP_OK = 200
HTTP_REDIRECT_MIN = 300
HTTP_REDIRECT_END = 400
MAX_METADATA_BYTES = 4096
MAX_FIELD_BYTES = 512
RESERVED_PORTS = {8000, 8001, 8080, 8081, 8082, 8083, 8085, 9222, 31460, 50002}


def require(value, code):
    GOV.require(value, code)


def stop(process):
    with suppress(ProcessLookupError):
        os.killpg(process.pid, signal.SIGKILL)
    process.wait(timeout=5)


@contextmanager
def process(arguments, workspace, environment):
    require(os.name == "posix", "POSIX_SUPERVISION_UNAVAILABLE")
    with tempfile.TemporaryFile() as output:
        child = subprocess.Popen(  # noqa: S603 - Explicit trusted argv; execution is opt-in.
            arguments,
            cwd=workspace,
            env=environment,
            stdin=subprocess.DEVNULL,
            stdout=output,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        try:
            yield child, output
        finally:
            stop(child)


def heartbeat(child, output, deadline, allow_exit=False):
    require(time.monotonic() < deadline, "EXECUTION_DEADLINE")
    require(os.fstat(output.fileno()).st_size <= MAX_OUTPUT, "PROCESS_OUTPUT_LIMIT")
    require(allow_exit or child.poll() is None, "MANAGED_SERVER_EXITED")


def capture(arguments, workspace, environment, deadline):
    with process(arguments, workspace, environment) as (child, output):
        while child.poll() is None:
            heartbeat(child, output, deadline, allow_exit=True)
            time.sleep(0.02)
        heartbeat(child, output, deadline, allow_exit=True)
        output.seek(0)
        return child.returncode, output.read(MAX_OUTPUT + 1)


def endpoint(value):
    selected = urlsplit(value)
    require(
        selected.scheme == "http"
        and selected.hostname in ("127.0.0.1", "::1")
        and selected.username is None
        and selected.password is None
        and not selected.query
        and not selected.fragment,
        "MANAGED_LOOPBACK_REQUIRED",
    )
    require(
        selected.port is not None
        and MIN_PORT <= selected.port <= MAX_PORT
        and selected.port not in RESERVED_PORTS,
        "LOCAL_PORT_UNAVAILABLE",
    )
    require(
        selected.path.startswith("/")
        and not selected.path.startswith("//")
        and not any(c in selected.path for c in "%\\\r\n"),
        "LOCAL_PATH_REQUIRED",
    )
    return selected


def route(value):
    require(
        isinstance(value, str)
        and value.startswith("/")
        and not value.startswith("//")
        and not any(c in value for c in "%\\?#\r\n")
        and ":" not in value
        and ".." not in value.split("/"),
        "LOCAL_ROUTE_REQUIRED",
    )
    return value


def get(selected, path, read_body=True):
    # A direct literal-loopback connection has no DNS or external redirect path.
    connection = http.client.HTTPConnection(selected.hostname, selected.port, timeout=1)
    try:
        connection.request("GET", path)
        response = connection.getresponse()
        require(
            not HTTP_REDIRECT_MIN <= response.status < HTTP_REDIRECT_END, "LOCAL_REDIRECT_REFUSED"
        )
        data = response.read(4097) if read_body else b""
        require(not read_body or len(data) <= MAX_METADATA_BYTES, "READINESS_RESPONSE_LIMIT")
        return response.status, data
    finally:
        connection.close()


def tool(specification, workspace):
    selected = Path(specification["executable"])
    selected = (selected if selected.is_absolute() else workspace / selected).resolve(strict=True)
    require(
        selected.is_file() and selected.stat().st_size <= MAX_FIELD_BYTES * 1024 * 1024,
        "BOUNDED_TOOL_REQUIRED",
    )
    hashed = hashlib.sha256()
    with selected.open("rb") as stream:
        while True:
            data = stream.read(1024 * 1024)
            if not data:
                break
            hashed.update(data)
    require(hashed.hexdigest() == specification["sha256"], "TOOL_DIGEST_MISMATCH")
    return str(selected)


def measurements(provider, raw, path, budgets):
    values = json.loads(raw)
    output = []
    if provider == "pa11y":
        require(
            isinstance(values, list) and len(values) <= MAX_METADATA_BYTES, "PA11Y_RESULT_INVALID"
        )
        counts = {"error": 0, "warning": 0, "notice": 0}
        for item in values:
            require(
                isinstance(item, dict)
                and item.get("type") in counts
                and isinstance(item.get("code"), str)
                and len(item["code"]) <= MAX_FIELD_BYTES,
                "PA11Y_ISSUE_INVALID",
            )
            counts[item["type"]] += 1
            output.append(
                {
                    "route": path,
                    "audit_id": item["code"],
                    "severity": item["type"],
                    "measured_value": 1,
                    "threshold": 0,
                    "unit": "issue",
                }
            )
        for name, count in counts.items():
            threshold = budgets.get("pa11y." + name, 0)
            output.append(
                {
                    "route": path,
                    "audit_id": "pa11y." + name,
                    "severity": "warning" if count > threshold else "notice",
                    "measured_value": count,
                    "threshold": threshold,
                    "unit": "count",
                }
            )
    else:
        require(
            isinstance(values, dict)
            and isinstance(values.get("audits"), dict)
            and len(values["audits"]) <= MAX_METADATA_BYTES,
            "LIGHTHOUSE_RESULT_INVALID",
        )
        for identifier, item in sorted(values["audits"].items()):
            require(
                isinstance(identifier, str)
                and len(identifier) <= MAX_FIELD_BYTES
                and isinstance(item, dict),
                "LIGHTHOUSE_AUDIT_INVALID",
            )
            measured = item.get("numericValue")
            if measured is None:
                score = item.get("score")
                if score is None:
                    output.append(
                        {
                            "route": path,
                            "audit_id": identifier,
                            "severity": "unavailable",
                            "measured_value": None,
                            "threshold": None,
                            "unit": "unavailable",
                        }
                    )
                    continue
                require(
                    type(score) in (int, float) and math.isfinite(score) and 0 <= score <= 1,
                    "LIGHTHOUSE_SCORE_INVALID",
                )
                threshold = budgets.get("score:" + identifier, 1)
                output.append(
                    {
                        "route": path,
                        "audit_id": identifier,
                        "severity": "warning" if score < threshold else "notice",
                        "measured_value": score,
                        "threshold": threshold,
                        "unit": "score",
                    }
                )
                continue
            require(
                type(measured) in (int, float) and math.isfinite(measured), "NONFINITE_MEASUREMENT"
            )
            threshold = budgets.get(identifier)
            output.append(
                {
                    "route": path,
                    "audit_id": identifier,
                    "severity": "warning"
                    if threshold is not None and measured > threshold
                    else "notice",
                    "measured_value": measured,
                    "threshold": threshold,
                    "unit": item.get("numericUnit")
                    if isinstance(item.get("numericUnit"), str)
                    else "unknown",
                }
            )
        require(
            {key.removeprefix("score:") for key in budgets} <= values["audits"].keys(),
            "BUDGET_AUDIT_UNAVAILABLE",
        )
    require(bool(output), "NO_BROWSER_MEASUREMENTS")
    return output


def run(workspace, manifest, execute=False):
    report = {
        "schema": "egolint.web-runtime-report/v1",
        "capability": "web-runtime",
        "rollout": "observe",
        "report_visibility": "local-only",
        "publication_authorized": False,
        "status": "unavailable",
        "measurements": [],
        "diagnostics": [],
        "browser_network_sandbox": "not-established",
    }
    try:
        files = GOV.Files(workspace)
        try:
            raw = files.read(manifest)
        except FileNotFoundError:
            report.update(status="skipped", diagnostics=["NO_DECLARED_WEB_RUNTIME"])
            return report
        value = GOV.strict_json(raw)
        GOV.schema(value, ".config/web/runtime.v1.schema.json")
        selected = endpoint(value["readiness"]["url"])
        for path in value["routes"]:
            route(path)
        require(len(set(value["routes"])) == len(value["routes"]), "DUPLICATE_ROUTE")
        report["represented_revision"] = value["represented_revision"]
        report["declaration_sha256"] = hashlib.sha256(raw).hexdigest()
        report["artifact_policy"] = "private; no screenshots/traces/public upload selected"
        if not execute:
            report.update(status="planned", diagnostics=["EXPLICIT_EXECUTION_REQUIRED"])
            return report
        workspace = Path(workspace).resolve(strict=True)
        deadline = time.monotonic() + value["limits"]["overall_seconds"]
        environment = dict(os.environ)
        nonce = uuid.uuid4().hex
        environment["EGOLINT_WEB_RUN_NONCE"] = nonce
        provider = tool(value["provider"], workspace)
        browser = tool(value["browser"], workspace)
        for key, executable in (("provider", provider), ("browser", browser)):
            code, observed = capture(
                [executable, "--version"],
                workspace,
                environment,
                min(deadline, time.monotonic() + 10),
            )
            require(
                code == 0 and observed.decode("utf-8").strip() == value[key]["version"],
                "TOOL_VERSION_MISMATCH",
            )
        environment["PUPPETEER_EXECUTABLE_PATH"] = browser
        environment["CHROME_PATH"] = browser
        report["provider"] = {key: value["provider"][key] for key in ("id", "version", "sha256")}
        report["browser"] = {key: value["browser"][key] for key in ("version", "sha256")}
        if value["build"]:
            code, _private_output = capture(
                value["build"],
                workspace,
                environment,
                min(deadline, time.monotonic() + value["limits"]["build_seconds"]),
            )
            require(code == 0, "DECLARED_BUILD_FAILED")
        family = socket.AF_INET6 if selected.hostname == "::1" else socket.AF_INET
        with socket.socket(family, socket.SOCK_STREAM) as probe:
            probe.bind((selected.hostname, selected.port))
        with process(value["serve"], workspace, environment) as (server, log):
            ready_deadline = min(deadline, time.monotonic() + value["limits"]["readiness_seconds"])
            while True:
                heartbeat(server, log, ready_deadline)
                try:
                    status, body = get(selected, selected.path)
                    require(
                        status == HTTP_OK
                        and GOV.strict_json(body).get("egolint_run_nonce") == nonce,
                        "READINESS_OWNER_MISMATCH",
                    )
                    break
                except (ConnectionError, OSError):
                    time.sleep(0.05)
            authority = selected.netloc
            for path in value["routes"]:
                heartbeat(server, log, deadline)
                status, _private_body = get(selected, path, read_body=False)
                require(status == HTTP_OK, "LOCAL_ROUTE_UNAVAILABLE")
                url = "http://" + authority + path
                provider_id = value["provider"]["id"]
                if provider_id == "pa11y":
                    arguments = [provider, "--reporter", "json", "--standard", "WCAG2AA", url]
                else:
                    arguments = [
                        provider,
                        url,
                        "--output=json",
                        "--output-path=stdout",
                        "--quiet",
                        "--chrome-flags=--headless",
                    ]
                code, raw_result = capture(
                    arguments,
                    workspace,
                    environment,
                    min(deadline, time.monotonic() + value["limits"]["route_seconds"]),
                )
                require(
                    code in ((0, 2) if provider_id == "pa11y" else (0,)), "BROWSER_PROVIDER_FAILED"
                )
                report["measurements"].extend(
                    measurements(provider_id, raw_result, path, value["budgets"])
                )
            tool(value["provider"], workspace)
            tool(value["browser"], workspace)
        report["status"] = (
            "findings"
            if any(item["severity"] in ("error", "warning") for item in report["measurements"])
            else "partial"
            if any(item["severity"] == "unavailable" for item in report["measurements"])
            else "passed"
        )
    except Exception as error:  # noqa: BLE001 - Process output and declarations remain private.
        report["diagnostics"].append(
            str(error) if isinstance(error, GOV.RefusalError) else "WEB_RUNTIME_UNAVAILABLE"
        )
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--workspace", type=Path, required=True)
    parser.add_argument("--manifest", default="egolint.web-runtime.json")
    parser.add_argument("--execute", action="store_true")
    args = parser.parse_args()
    report = run(args.workspace, args.manifest, args.execute)
    print(json.dumps(report, sort_keys=True, allow_nan=False))
    return 2 if report["status"] == "unavailable" else 0


if __name__ == "__main__":
    raise SystemExit(main())
