// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

//! A clean thin consumer exercises actual CLI discovery and native reports.
//! No mocked engine result is interpreted as full-image qualification.

use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;
use tempfile::TempDir;

fn copy_tree(source: &Path, target: &Path) {
    std::fs::create_dir_all(target).unwrap();
    for entry in std::fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let path = target.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &path);
        } else {
            std::fs::copy(entry.path(), path).unwrap();
        }
    }
}

fn consumer() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/consumers/polyglot"),
        root.path(),
    );
    // Cargo omits nested packages from archives. Store the manifest as data,
    // following the existing release-fixture convention, then materialize it.
    std::fs::rename(
        root.path().join("Cargo.toml.fixture"),
        root.path().join("Cargo.toml"),
    )
    .unwrap();
    let output = Command::new("git")
        .args(["init", "--quiet"])
        .arg(root.path())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    root
}

fn cli(root: &Path, arguments: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_egolint"));
    command.env_clear();
    if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    command
        .env("CI", "true")
        .arg("--workspace")
        .arg(root)
        .args(arguments)
        .output()
        .unwrap()
}

fn plan(root: &Path, arguments: &[&str]) -> Value {
    let mut args = vec!["plan", "--format", "json"];
    args.extend_from_slice(arguments);
    let output = cli(root, &args);
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn capability<'a>(plan: &'a Value, id: &str) -> &'a Value {
    plan["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["id"] == id)
        .unwrap()
}

#[test]
fn thin_polyglot_consumer_runs_native_validation_and_emits_bounded_reports() {
    let root = consumer();
    assert!(!root.path().join(".mega-linter.yml").exists());
    assert!(!root.path().join(".config/lint").exists());
    let before = std::fs::read(root.path().join("src/greeting.py")).unwrap();
    let result = cli(root.path(), &["validate"]);
    assert_eq!(result.status.code(), Some(0), "{result:?}");
    let report: Value = serde_json::from_slice(
        &std::fs::read(root.path().join(".reports/egolint/run.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(report["egolint_exit_code"], 0);
    assert_eq!(report["completeness"], "normalized");
    let sarif: Value = serde_json::from_slice(
        &std::fs::read(root.path().join(".reports/egolint/egolint.sarif")).unwrap(),
    )
    .unwrap();
    assert_eq!(sarif["version"], "2.1.0");
    assert_eq!(
        std::fs::read(root.path().join("src/greeting.py")).unwrap(),
        before
    );
    assert!(
        report["tool_results"]
            .as_array()
            .unwrap()
            .iter()
            .all(|tool| { tool["tool_id"] != "PYTHON_RUFF" || tool["status"] != "passed" })
    );
}

#[test]
fn full_fast_and_only_tool_plans_preserve_adaptation_and_exclude_generated_inputs() {
    let root = consumer();
    for directory in ["vendor", "generated", ".reports/egolint"] {
        std::fs::create_dir_all(root.path().join(directory)).unwrap();
        std::fs::write(
            root.path().join(directory).join("hidden.rb"),
            "invalid ruby",
        )
        .unwrap();
    }
    let holistic = plan(root.path(), &["--profile", "holistic"]);
    assert_eq!(capability(&holistic, "RUST_CLIPPY")["state"], "selected");
    assert_eq!(capability(&holistic, "PYTHON_RUFF")["state"], "selected");
    assert_eq!(capability(&holistic, "RUBY_RUBOCOP")["applicable"], false);
    let fast = plan(root.path(), &["--profile", "fast", "--changed-only"]);
    assert_eq!(capability(&fast, "BASH_SHELLCHECK")["state"], "selected");
    assert_ne!(capability(&fast, "RUST_CLIPPY")["state"], "selected");
    let single = plan(root.path(), &["--only-linter", " python_ruff "]);
    let selected: Vec<_> = single["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|tool| tool["provider"] == "megalinter" && tool["state"] == "selected")
        .map(|tool| tool["id"].as_str().unwrap())
        .collect();
    assert_eq!(selected, ["PYTHON_RUFF"]);
    assert_eq!(
        capability(&single, "EGOLINT_PORTABILITY")["state"],
        "selected"
    );
    assert!(!root.path().join(".reports/egolint/run.json").exists());
}

#[test]
fn invalid_single_tool_selection_is_a_configuration_error() {
    let root = consumer();
    for arguments in [
        vec!["plan", "--only-linter", "NOT_A_LINTER"],
        vec![
            "plan",
            "--only-linter",
            "PYTHON_RUFF",
            "--disable-linter",
            "python_ruff",
        ],
        vec![
            "plan",
            "--only-linter",
            "PYTHON_RUFF",
            "--enable-linter",
            "JSON_JSONLINT",
        ],
    ] {
        let output = cli(root.path(), &arguments);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
    }
}

#[test]
fn missing_runtime_doctor_does_not_become_successful_qualification() {
    let root = consumer();
    let output = Command::new(env!("CARGO_BIN_EXE_egolint"))
        .env_clear()
        .env("PATH", "")
        .env("CI", "true")
        .arg("--workspace")
        .arg(root.path())
        .args([
            "doctor",
            "--runtime",
            "docker",
            "--only-linter",
            "PYTHON_RUFF",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert!(!root.path().join(".reports/egolint/run.json").exists());
}

#[cfg(unix)]
#[test]
fn hostile_consumer_policy_cannot_escape_into_an_external_file() {
    let root = consumer();
    let outside = tempfile::tempdir().unwrap();
    let policy = outside.path().join("policy.yml");
    std::fs::write(&policy, "PRE_COMMANDS: ['do-not-execute']\n").unwrap();
    std::os::unix::fs::symlink(&policy, root.path().join("linked.yml")).unwrap();
    let output = cli(
        root.path(),
        &["validate", "--megalinter-config", "linked.yml"],
    );
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("outside the workspace"));
    assert_eq!(
        std::fs::read_to_string(&policy).unwrap(),
        "PRE_COMMANDS: ['do-not-execute']\n"
    );
    assert!(!root.path().join(".reports/egolint/run.json").exists());
}
