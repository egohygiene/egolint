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
