// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

//! Native CLI coverage; real-provider cases are explicitly invoked with the approved artifact.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

fn copy(source: &Path, target: &Path) {
    std::fs::create_dir_all(target).unwrap();
    for entry in std::fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let name = if entry.file_name() == "Cargo.toml.fixture" {
            "Cargo.toml".into()
        } else {
            entry.file_name()
        };
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target.join(name));
        } else {
            std::fs::copy(entry.path(), target.join(name)).unwrap();
        }
    }
}
fn consumer(name: &str) -> TempDir {
    let root = tempfile::tempdir().unwrap();
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/cargo-machete")
            .join(name),
        root.path(),
    );
    assert!(
        Command::new("git")
            .args(["init", "--quiet"])
            .arg(root.path())
            .status()
            .unwrap()
            .success()
    );
    root
}
fn filtered_path(first: Option<&Path>) -> PathBuf {
    let current = std::env::var_os("PATH").unwrap_or_default();
    let paths = first
        .into_iter()
        .map(Path::to_path_buf)
        .chain(std::env::split_paths(&current).filter(|p| !p.join("cargo-machete").exists()));
    PathBuf::from(std::env::join_paths(paths).unwrap())
}
fn cli(workspace: &Path, arguments: &[&str], path: Option<&Path>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_egolint"));
    command.env_clear().env("CI", "true");
    if let Some(path) = path {
        command.env("PATH", path);
    } else if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    command
        .arg("--workspace")
        .arg(workspace)
        .args(arguments)
        .output()
        .unwrap()
}
fn read(workspace: &Path, name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(workspace.join(".reports/egolint").join(name)).unwrap())
        .unwrap()
}
fn fingerprint(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(base: &Path, root: &Path, output: &mut Vec<(String, Vec<u8>)>) {
        for entry in std::fs::read_dir(root).unwrap() {
            let entry = entry.unwrap();
            if entry.file_name() == ".reports" || entry.file_name() == ".git" {
                continue;
            }
            if entry.file_type().unwrap().is_dir() {
                walk(base, &entry.path(), output);
            } else {
                output.push((
                    entry
                        .path()
                        .strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                    std::fs::read(entry.path()).unwrap(),
                ));
            }
        }
    }
    let mut files = Vec::new();
    walk(root, root, &mut files);
    files.sort();
    files
}

#[test]
fn missing_host_is_incomplete_blocking_and_cannot_be_waived_by_observe() {
    let root = consumer("used");
    let missing = filtered_path(None);
    let output = cli(
        root.path(),
        &[
            "validate",
            "--profile",
            "dependency-debt",
            "--enforcement",
            "observe",
        ],
        Some(&missing),
    );
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    let run = read(root.path(), "run.json");
    assert_eq!(run["completeness"], "partial");
    assert_eq!(
        read(root.path(), "cargo-machete.json")["status"],
        "missing_from_image"
    );
    assert_eq!(read(root.path(), "debt.json")["completeness"], "partial");
}

#[test]
fn fast_and_fixture_only_non_rust_sources_do_not_probe_a_provider() {
    let root = consumer("used");
    std::fs::write(
        root.path().join("egolint.cargo-machete.json"),
        "unrelated malformed review input",
    )
    .unwrap();
    let fast = cli(root.path(), &["validate", "--profile", "fast"], None);
    assert_eq!(fast.status.code(), Some(0), "{fast:?}");
    assert!(
        !root
            .path()
            .join(".reports/egolint/cargo-machete.json")
            .exists()
    );
    let unrelated = tempfile::tempdir().unwrap();
    assert!(
        Command::new("git")
            .args(["init", "--quiet"])
            .arg(unrelated.path())
            .status()
            .unwrap()
            .success()
    );
    std::fs::create_dir_all(unrelated.path().join("tests/fixtures/rust")).unwrap();
    std::fs::write(
        unrelated.path().join("tests/fixtures/rust/Cargo.toml"),
        "malformed TOML!",
    )
    .unwrap();
    let output = cli(
        unrelated.path(),
        &["validate", "--profile", "dependency-debt"],
        None,
    );
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(
        !unrelated
            .path()
            .join(".reports/egolint/cargo-machete.json")
            .exists()
    );
}

#[cfg(unix)]
#[test]
fn altered_host_artifact_is_never_executed() {
    use std::os::unix::fs::PermissionsExt;
    let root = consumer("used");
    let host = tempfile::tempdir().unwrap();
    let marker = host.path().join("executed");
    let binary = host.path().join("cargo-machete");
    std::fs::write(
        &binary,
        format!(
            "#!/bin/sh\ntouch '{}'\nprintf '0.10.1\\n'\n",
            marker.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();
    let output = cli(
        root.path(),
        &["validate", "--profile", "dependency-debt"],
        Some(&filtered_path(Some(host.path()))),
    );
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert_eq!(
        read(root.path(), "cargo-machete.json")["status"],
        "configuration_error"
    );
    assert!(!marker.exists());
}

#[cfg(unix)]
#[test]
fn managed_outputs_cannot_be_review_inputs_or_evidence_before_cleanup() {
    let root = consumer("metadata-ignored");
    let report = root.path().join(".reports/egolint/run.json");
    std::fs::create_dir_all(report.parent().unwrap()).unwrap();
    std::fs::write(&report, b"sentinel").unwrap();
    let review = root.path().join("egolint.cargo-machete.json");
    let original = std::fs::read(&review).unwrap();
    std::fs::remove_file(&review).unwrap();
    std::os::unix::fs::symlink(&report, &review).unwrap();
    let output = cli(
        root.path(),
        &["validate", "--profile", "dependency-debt"],
        None,
    );
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert_eq!(std::fs::read(&report).unwrap(), b"sentinel");
    std::fs::remove_file(&review).unwrap();
    let mut document: Value = serde_json::from_slice(&original).unwrap();
    document["exceptions"][0]["evidence"] = Value::String(".reports/egolint/run.json".into());
    std::fs::write(&review, serde_json::to_vec(&document).unwrap()).unwrap();
    let output = cli(
        root.path(),
        &["validate", "--profile", "dependency-debt"],
        None,
    );
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert_eq!(std::fs::read(&report).unwrap(), b"sentinel");
}

#[test]
#[ignore = "requires the checksum-qualified cargo-machete 0.10.1 host artifact on PATH"]
fn real_provider_cases_preserve_source_and_normalize_findings_and_debt() {
    for (case, warnings) in [
        ("used", 0),
        ("unused", 1),
        ("workspace-inherited", 0),
        ("build-script", 0),
        ("feature-gated", 0),
        ("generated-code", 1),
        ("metadata-ignored", 0),
        ("renamed", 0),
    ] {
        let root = consumer(case);
        let before = fingerprint(root.path());
        let started = std::time::Instant::now();
        let output = cli(
            root.path(),
            &["validate", "--profile", "dependency-debt"],
            None,
        );
        assert_eq!(output.status.code(), Some(0), "{case}: {output:?}");
        assert_eq!(fingerprint(root.path()), before, "{case}");
        assert!(!root.path().join("Cargo.lock").exists());
        assert!(!root.path().join("BUILD_SCRIPT_EXECUTED").exists());
        let run = read(root.path(), "run.json");
        let tool = run["tool_results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["tool_id"] == "CARGO_MACHETE")
            .unwrap();
        assert_eq!(tool["finding_count"], 0);
        assert_eq!(tool["warning_count"], warnings);
        let findings: Vec<_> = run["findings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|f| f["rule"]["tool_id"] == "CARGO_MACHETE")
            .collect();
        assert_eq!(findings.len(), usize::try_from(warnings).unwrap());
        let sarif = read(root.path(), "egolint.sarif");
        assert_eq!(sarif["version"], "2.1.0");
        let debt = read(root.path(), "debt.json");
        assert_eq!(debt["summary"]["unsuppressed"], warnings);
        let receipt = read(root.path(), "cargo-machete.json");
        assert_eq!(
            receipt["dependencies"].as_array().unwrap().len(),
            usize::try_from(warnings).unwrap()
        );
        for dependency in receipt["dependencies"].as_array().unwrap() {
            assert!(!dependency["package"].as_str().unwrap().is_empty());
            assert_eq!(dependency["tool_version"], "0.10.1");
            assert!(!dependency["remediation"].as_str().unwrap().is_empty());
        }
        assert!(receipt["source_snapshot_sha256"].as_str().unwrap().len() == 64);
        assert_eq!(
            receipt["executable_sha256"],
            "f94495fdff51b1d669c286e60e768ed19df1acb9f6929a6f6b954433e375e9b5"
        );
        assert_eq!(receipt["cargo_executed"], false);
        eprintln!(
            "{case}: adapter={}ms total={}ms",
            receipt["duration_ms"],
            started.elapsed().as_millis()
        );
    }
}

#[test]
#[ignore = "requires the checksum-qualified cargo-machete 0.10.1 host artifact on PATH"]
fn actual_provider_partial_error_is_not_misreported_as_clean() {
    let root = consumer("used");
    let manifest = root.path().join("Cargo.toml");
    let contents = std::fs::read_to_string(&manifest)
        .unwrap()
        .replace("[package]", "[package]\nbuild = 42");
    std::fs::write(manifest, contents).unwrap();
    let output = cli(
        root.path(),
        &[
            "validate",
            "--profile",
            "dependency-debt",
            "--enforcement",
            "observe",
        ],
        None,
    );
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    let receipt = read(root.path(), "cargo-machete.json");
    assert_eq!(receipt["provider_exit_code"], 0);
    assert_eq!(receipt["status"], "execution_error");
    assert_eq!(read(root.path(), "run.json")["completeness"], "partial");
}

#[cfg(unix)]
#[test]
#[ignore = "requires the checksum-qualified cargo-machete 0.10.1 host artifact on PATH"]
fn lint_preserves_fresh_engine_evidence_when_publishing_host_findings() {
    use sha2::{Digest, Sha256};
    use std::os::unix::fs::PermissionsExt;

    let root = consumer("used");
    let runtime = tempfile::tempdir().unwrap();
    let reports = root.path().join(".reports/egolint");
    let raw_json = br#"{"return_code":0,"status":"success","linters":[{"descriptor_id":"REPOSITORY","name":"REPOSITORY_SYFT","linter_name":"REPOSITORY_SYFT","is_active":true,"status":"success","return_code":0,"total_number_errors":0,"total_number_warnings":0}]}"#;
    let raw_sarif = br#"{"version":"2.1.0","runs":[{"tool":{"driver":{"name":"REPOSITORY_SYFT"}},"results":[]}]}"#;
    std::fs::write(runtime.path().join("engine.json"), raw_json).unwrap();
    std::fs::write(runtime.path().join("engine.sarif"), raw_sarif).unwrap();
    let docker = runtime.path().join("docker");
    std::fs::write(
        &docker,
        "#!/bin/sh\nset -eu\ncat \"$EGOLINT_ENGINE_JSON\" >\"$EGOLINT_ENGINE_REPORTS/mega-linter-report.json\"\ncat \"$EGOLINT_ENGINE_SARIF\" >\"$EGOLINT_ENGINE_REPORTS/mega-linter-report.sarif\"\nprintf 'fresh engine output retained\\n'\n",
    )
    .unwrap();
    std::fs::set_permissions(&docker, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(std::iter::once(runtime.path().to_path_buf()).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
    ))
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_egolint"))
        .env_clear()
        .env("CI", "true")
        .env("PATH", path)
        .env("EGOLINT_ENGINE_REPORTS", &reports)
        .env("EGOLINT_ENGINE_JSON", runtime.path().join("engine.json"))
        .env("EGOLINT_ENGINE_SARIF", runtime.path().join("engine.sarif"))
        .arg("--workspace")
        .arg(root.path())
        .args([
            "lint",
            "--profile",
            "dependency-debt",
            "--runtime",
            "docker",
            "--image",
            "egolint:explicit-engine-double",
            "--pull-policy",
            "never",
            "--only-linter",
            "REPOSITORY_SYFT",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        std::fs::read(reports.join("mega-linter-report.json")).unwrap(),
        raw_json
    );
    assert_eq!(
        std::fs::read(reports.join("mega-linter-report.sarif")).unwrap(),
        raw_sarif
    );
    assert!(
        std::fs::read_to_string(reports.join("mega-linter-adapter.log"))
            .unwrap()
            .contains("fresh engine output retained")
    );
    let run = read(root.path(), "run.json");
    assert_eq!(run["completeness"], "normalized");
    for id in ["REPOSITORY_SYFT", "CARGO_MACHETE"] {
        assert_eq!(
            run["tool_results"]
                .as_array()
                .unwrap()
                .iter()
                .find(|tool| tool["tool_id"] == id)
                .unwrap()["status"],
            "passed"
        );
    }
    let engine_refs: Vec<_> = run["evidence"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e["path"].as_str())
        .collect();
    assert!(engine_refs.contains(&".reports/egolint/mega-linter-report.json"));
    assert!(engine_refs.contains(&".reports/egolint/mega-linter-report.sarif"));
    let machete = run["tool_results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["tool_id"] == "CARGO_MACHETE")
        .unwrap();
    let evidence = &machete["evidence"][0];
    let focused = std::fs::read(root.path().join(evidence["path"].as_str().unwrap())).unwrap();
    assert_eq!(evidence["sha256"], format!("{:x}", Sha256::digest(focused)));
}

#[test]
#[ignore = "requires the checksum-qualified cargo-machete 0.10.1 host artifact on PATH"]
fn host_only_lint_prepares_its_report_boundary_before_provider_publication() {
    let root = consumer("used");
    let disabled = [
        "REPOSITORY_DUSTILOCK",
        "REPOSITORY_GRYPE",
        "REPOSITORY_OSV_SCANNER",
        "REPOSITORY_SYFT",
        "REPOSITORY_TRIVY",
        "REPOSITORY_TRIVY_SBOM",
    ];
    std::fs::write(
        root.path().join("config.toml"),
        format!("config-version = 1\n[capabilities]\ndisable = {disabled:?}\n"),
    )
    .unwrap();
    let output = cli(
        root.path(),
        &[
            "--config",
            "config.toml",
            "lint",
            "--profile",
            "dependency-debt",
        ],
        None,
    );
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(read(root.path(), "cargo-machete.json")["status"], "passed");
    assert_eq!(read(root.path(), "run.json")["completeness"], "normalized");
    assert!(
        !root
            .path()
            .join(".reports/egolint/mega-linter-adapter.log")
            .exists()
    );
}
