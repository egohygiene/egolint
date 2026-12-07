//! Source-only versus command intent through the existing native rule and exact exceptions.
//!
//! Fixture intent is independently reviewed test evidence, never a role registry
//! or an input that causes the evaluator to infer a source-only exemption.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use egolint::{RunReport, Suppression};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const FIXTURES: &str = "tests/fixtures/shell-entrypoints";
const EXECUTABLE_RULE: &str = "EGO-PORT-EXEC-001";
const EVALUATION_DATE: &str = "2026-12-07";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Corpus {
    schema_version: u32,
    purpose: String,
    producer_baseline: String,
    evaluation_date: String,
    legacy_source_fingerprint: String,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    path: String,
    git_mode: u32,
    intent: String,
    content: String,
    executable_finding: bool,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURES)
}

fn corpus() -> Corpus {
    let corpus: Corpus =
        serde_json::from_slice(&std::fs::read(root().join("cases.v1.json")).unwrap()).unwrap();
    assert_eq!(corpus.schema_version, 1);
    assert!(corpus.purpose.contains("not a role registry"));
    assert_eq!(corpus.producer_baseline.len(), 40);
    assert_eq!(corpus.evaluation_date, EVALUATION_DATE);
    corpus
}

fn write(root: &Path, name: &str, content: impl AsRef<[u8]>) {
    let path = root.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

fn git(root: &Path, arguments: &[&str]) -> String {
    let output = Command::new("git")
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .env("GIT_OPTIONAL_LOCKS", "0")
        .current_dir(root)
        .args(["-c", "core.autocrlf=false", "-c", "core.fsmonitor=false"])
        .args(arguments)
        .output()
        .unwrap();
    assert!(output.status.success(), "Git {arguments:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn consumer(ids: &[&str]) -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    git(directory.path(), &["init", "--quiet", "--template="]);
    write(directory.path(), ".git/info/exclude", ".reports/\n");
    for case in corpus()
        .cases
        .iter()
        .filter(|case| ids.contains(&case.id.as_str()))
    {
        write(directory.path(), &case.path, &case.content);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(
                directory.path().join(&case.path),
                std::fs::Permissions::from_mode(if case.git_mode == 100_755 {
                    0o755
                } else {
                    0o644
                }),
            )
            .unwrap();
        }
    }
    git(directory.path(), &["add", "--all"]);
    for case in corpus()
        .cases
        .iter()
        .filter(|case| ids.contains(&case.id.as_str()))
    {
        git(
            directory.path(),
            &[
                "update-index",
                if case.git_mode == 100_755 {
                    "--chmod=+x"
                } else {
                    "--chmod=-x"
                },
                "--",
                &case.path,
            ],
        );
    }
    directory
}

fn validate(root: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_egolint"))
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("CI", "true")
        .arg("--workspace")
        .arg(root)
        .arg("validate")
        .args(arguments)
        .output()
        .unwrap()
}

fn report(root: &Path) -> Value {
    let bytes = std::fs::read(root.join(".reports/egolint/run.json")).unwrap();
    let typed: RunReport = serde_json::from_slice(&bytes).unwrap();
    typed.validate().unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

fn sarif(root: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(root.join(".reports/egolint/egolint.sarif")).unwrap())
        .unwrap()
}

fn executable_findings(report: &Value) -> Vec<&Value> {
    report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["rule"]["rule_id"] == EXECUTABLE_RULE)
        .collect()
}

fn fixture_suppression() -> Value {
    let value: Value = serde_json::from_slice(
        &std::fs::read(root().join("source-only.suppression.v1.json")).unwrap(),
    )
    .unwrap();
    serde_json::from_value::<Suppression>(value.clone())
        .unwrap()
        .validate()
        .unwrap();
    value
}

fn select_suppression(root: &Path, value: &Value) {
    write(
        root,
        "reviewed-source.json",
        serde_json::to_vec_pretty(value).unwrap(),
    );
    git(root, &["add", "--all"]);
}

fn selected(root: &Path, date: &str) -> Output {
    validate(
        root,
        &[
            "--suppression",
            "reviewed-source.json",
            "--evaluation-date",
            date,
        ],
    )
}

fn assert_exit(output: &Output, expected: i32) {
    assert_eq!(output.status.code(), Some(expected), "{output:?}");
}

#[test]
fn legacy_defaults_do_not_infer_roles_from_names_or_source_guards() {
    let corpus = corpus();
    let ids = corpus
        .cases
        .iter()
        .map(|case| case.id.as_str())
        .collect::<Vec<_>>();
    let directory = consumer(&ids);
    let tree = git(directory.path(), &["write-tree"]);
    let source = std::fs::read(directory.path().join(".shellrc")).unwrap();
    assert_exit(&validate(directory.path(), &[]), 1);
    let report = report(directory.path());
    let findings = executable_findings(&report);
    for case in &corpus.cases {
        assert_eq!(
            findings
                .iter()
                .any(|finding| finding["location"]["path"] == case.path),
            case.executable_finding,
            "{} has independently reviewed intent {}; no role is inferred",
            case.id,
            case.intent,
        );
    }
    let source_finding = findings
        .iter()
        .find(|finding| finding["location"]["path"] == ".shellrc")
        .unwrap();
    assert_eq!(
        source_finding["fingerprint"],
        corpus.legacy_source_fingerprint
    );
    assert_eq!(
        source_finding["message"],
        "shebang script is tracked with Git mode 100644; expected 100755"
    );
    assert_eq!(report["egolint_exit_code"], 1);
    assert_eq!(
        sarif(directory.path())["runs"][0]["invocations"][0]["exitCode"],
        1
    );
    assert_eq!(tree, git(directory.path(), &["write-tree"]));
    assert_eq!(
        source,
        std::fs::read(directory.path().join(".shellrc")).unwrap()
    );
}

#[test]
fn reviewed_source_exception_remains_visible_and_does_not_waive_commands_or_unknowns() {
    let directory = consumer(&[
        "reviewed-source-only",
        "direct-command-missing-mode",
        "unknown-role",
    ]);
    select_suppression(directory.path(), &fixture_suppression());
    // Merely installing the JSON fixture never selects the exception.
    assert_exit(&validate(directory.path(), &[]), 1);
    assert!(
        executable_findings(&report(directory.path()))
            .iter()
            .all(|finding| finding["suppressed_by"].is_null())
    );
    let tree = git(directory.path(), &["write-tree"]);
    assert_exit(&selected(directory.path(), EVALUATION_DATE), 1);
    let report = report(directory.path());
    let findings = executable_findings(&report);
    assert_eq!(findings.len(), 3);
    for finding in findings {
        assert_eq!(
            finding["suppressed_by"].is_string(),
            finding["location"]["path"] == ".shellrc"
        );
    }
    assert_eq!(report["suppressions"][0]["state"], "applied");
    let sarif = sarif(directory.path());
    let results = sarif["runs"][0]["results"].as_array().unwrap();
    assert_eq!(
        results
            .iter()
            .filter(|result| result["suppressions"][0]["status"] == "accepted")
            .count(),
        1
    );
    assert_eq!(tree, git(directory.path(), &["write-tree"]));
}

#[test]
fn source_only_exception_changes_enforcement_without_erasing_the_original_finding() {
    let directory = consumer(&["reviewed-source-only"]);
    assert_exit(&validate(directory.path(), &[]), 1);
    select_suppression(directory.path(), &fixture_suppression());
    let tree = git(directory.path(), &["write-tree"]);
    assert_exit(&selected(directory.path(), EVALUATION_DATE), 0);
    let report = report(directory.path());
    let findings = executable_findings(&report);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["severity"], "error");
    assert_eq!(
        findings[0]["fingerprint"],
        corpus().legacy_source_fingerprint
    );
    assert_eq!(report["suppressions"][0]["state"], "applied");
    let tool = report["tool_results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["tool_id"] == "EGOLINT_PORTABILITY")
        .unwrap();
    assert_eq!(tool["status"], "passed_with_warnings");
    let sarif = sarif(directory.path());
    assert_eq!(sarif["runs"][0]["invocations"][0]["exitCode"], 0);
    let result = sarif["runs"][0]["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|result| result["properties"]["egolintFindingId"] == findings[0]["id"])
        .unwrap();
    assert_eq!(result["suppressions"][0]["status"], "accepted");
    assert_eq!(tree, git(directory.path(), &["write-tree"]));
}

#[test]
fn wrong_path_rule_or_fingerprint_stays_blocking_and_obsoletes_the_exception_visibly() {
    for selector in ["path", "fingerprint", "rule"] {
        let directory = consumer(&["reviewed-source-only"]);
        let mut exception = fixture_suppression();
        match selector {
            "path" => exception["path"] = json!("different.sh"),
            "fingerprint" => exception["fingerprint"] = json!("stale-fingerprint"),
            "rule" => exception["rule"]["rule_id"] = json!("EGO-PORT-EOL-001"),
            _ => unreachable!(),
        }
        select_suppression(directory.path(), &exception);
        assert_exit(&selected(directory.path(), EVALUATION_DATE), 1);
        let report = report(directory.path());
        assert_eq!(report["suppressions"][0]["state"], "unmatched");
        assert!(executable_findings(&report)[0]["suppressed_by"].is_null());
        assert!(
            report["findings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|finding| finding["rule"]["rule_id"] == "EGO-SUPPRESSION-UNMATCHED")
        );
        assert!(
            sarif(directory.path())["runs"][0]["results"]
                .as_array()
                .unwrap()
                .iter()
                .all(|result| result.get("suppressions").is_none())
        );
    }
}

#[test]
fn expiry_boundary_restores_blocking_and_broad_or_unowned_config_is_invalid() {
    let directory = consumer(&["reviewed-source-only"]);
    select_suppression(directory.path(), &fixture_suppression());
    assert_exit(&selected(directory.path(), "2027-03-07"), 0);
    assert_exit(&selected(directory.path(), "2027-03-08"), 1);
    let expired = report(directory.path());
    assert_eq!(expired["suppressions"][0]["state"], "expired");
    assert!(executable_findings(&expired)[0]["suppressed_by"].is_null());
    assert!(
        expired["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| finding["rule"]["rule_id"] == "EGO-SUPPRESSION-EXPIRED")
    );
    for invalid in ["broad", "owner", "evidence", "unknown-rule"] {
        let mut exception = fixture_suppression();
        match invalid {
            "broad" => {
                exception["path"] = Value::Null;
                exception["fingerprint"] = Value::Null;
            }
            "owner" => exception["owner"] = json!(""),
            "evidence" => exception["evidence"] = json!([]),
            "unknown-rule" => exception["rule"]["rule_id"] = json!("EGO-PORT-UNKNOWN"),
            _ => unreachable!(),
        }
        select_suppression(directory.path(), &exception);
        assert_exit(&selected(directory.path(), EVALUATION_DATE), 2);
        assert!(!directory.path().join(".reports/egolint/run.json").exists());
        assert!(
            !directory
                .path()
                .join(".reports/egolint/egolint.sarif")
                .exists()
        );
    }
}

#[test]
fn content_digest_is_review_evidence_not_automatic_source_drift_enforcement() {
    let directory = consumer(&["reviewed-source-only"]);
    let exception = fixture_suppression();
    let source = directory.path().join(".shellrc");
    let reviewed = format!("{:x}", Sha256::digest(std::fs::read(&source).unwrap()));
    assert_eq!(exception["evidence"][0]["sha256"], reviewed);
    select_suppression(directory.path(), &exception);
    assert_exit(&selected(directory.path(), EVALUATION_DATE), 0);
    std::fs::write(
        &source,
        b"#!/usr/bin/env bash\nprintf '%s\\n' 'changed command intent'\n",
    )
    .unwrap();
    assert_ne!(
        format!("{:x}", Sha256::digest(std::fs::read(&source).unwrap())),
        reviewed
    );
    assert_exit(&validate(directory.path(), &[]), 1);
    assert_eq!(
        executable_findings(&report(directory.path()))[0]["fingerprint"],
        corpus().legacy_source_fingerprint
    );
    // Current Suppression v1 cannot authenticate a changed call graph or source.
    // This negative control prevents docs from claiming content-bound waivers.
    assert_exit(&selected(directory.path(), EVALUATION_DATE), 0);
    assert_eq!(
        report(directory.path())["suppressions"][0]["state"],
        "applied"
    );
}

#[test]
fn an_owner_required_executable_is_not_overridden_by_a_portability_exception() {
    let directory = consumer(&["direct-command-missing-mode"]);
    assert_exit(&validate(directory.path(), &[]), 1);
    let before = report(directory.path());
    let mut exception = fixture_suppression();
    exception["path"] = json!("bin/command.sh");
    exception["fingerprint"] = executable_findings(&before)[0]["fingerprint"].clone();
    select_suppression(directory.path(), &exception);
    write(
        directory.path(),
        "command-owner.toml",
        r#"schema-version = 1
id = "synthetic-command-owner"
version = "1.0.0"
profile = "qualification-only"
provisional = true
[source]
repository = "egohygiene/egolint"
revision = "cf63700f9e56a014237d1fc5c5bb8688633fbac4"
revision-kind = "git-commit"
path = "docs/repository-contracts.md"
decision = "https://github.com/egohygiene/egolint/issues/124"
[[requirements]]
id = "real-command"
path = "bin/command.sh"
kind = "file"
ownership = "repository-owned"
executable = true
"#,
    );
    assert_exit(
        &validate(
            directory.path(),
            &[
                "--repository-contract",
                "command-owner.toml",
                "--suppression",
                "reviewed-source.json",
                "--evaluation-date",
                EVALUATION_DATE,
            ],
        ),
        1,
    );
    let report = report(directory.path());
    assert_eq!(report["suppressions"][0]["state"], "applied");
    assert!(report["findings"].as_array().unwrap().iter().any(
        |finding| finding["rule"]["rule_id"] == "EGO-CONTRACT-FILE-001"
            && finding["suppressed_by"].is_null()
    ));
}

#[test]
fn focused_release_checks_remain_independent_and_blocking() {
    let directory = consumer(&["reviewed-source-only"]);
    let release = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/repository-release");
    for (from, to) in [
        ("common/AGENTS.md", "AGENTS.md"),
        ("common/CHANGELOG.md", "CHANGELOG.md"),
        ("common/Taskfile.yml", "Taskfile.yml"),
        (
            "common/release-workflow.yml",
            ".github/workflows/release.yml",
        ),
        ("rust/declaration.json", ".egohygiene/release.json"),
        ("rust/Cargo.toml.fixture", "Cargo.toml"),
    ] {
        write(
            directory.path(),
            to,
            std::fs::read(release.join(from)).unwrap(),
        );
    }
    select_suppression(directory.path(), &fixture_suppression());
    assert_exit(
        &validate(directory.path(), &["--release-adoption-state", "required"]),
        1,
    );
    let focused = || -> Value {
        serde_json::from_slice(
            &std::fs::read(
                directory
                    .path()
                    .join(".reports/egolint/repository-release.json"),
            )
            .unwrap(),
        )
        .unwrap()
    };
    let before = focused();
    assert_eq!(before["state"], "compliant");
    assert_eq!(before["checks"].as_array().unwrap().len(), 7);
    assert!(
        before["checks"]
            .as_array()
            .unwrap()
            .iter()
            .all(|check| check["state"] == "passed")
    );
    assert_exit(
        &validate(
            directory.path(),
            &[
                "--release-adoption-state",
                "required",
                "--suppression",
                "reviewed-source.json",
                "--evaluation-date",
                EVALUATION_DATE,
            ],
        ),
        0,
    );
    assert_eq!(focused()["checks"], before["checks"]);
    let after = report(directory.path());
    assert!(
        !after["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| finding["rule"]["tool_id"] == "EGOLINT_REPOSITORY_RELEASE")
    );
    write(
        directory.path(),
        ".github/workflows/release.yml",
        "name: invalid release fixture\non: push\njobs: {}\n",
    );
    assert_exit(
        &validate(
            directory.path(),
            &[
                "--release-adoption-state",
                "required",
                "--suppression",
                "reviewed-source.json",
                "--evaluation-date",
                EVALUATION_DATE,
            ],
        ),
        1,
    );
    assert_ne!(focused()["state"], "compliant");
    assert!(executable_findings(&report(directory.path()))[0]["suppressed_by"].is_string());
}

#[cfg(unix)]
#[test]
fn actual_bash_source_and_command_controls_have_the_documented_distinct_runtime_roles() {
    let directory = consumer(&[
        "reviewed-source-only",
        "direct-command-missing-mode",
        "direct-command-ready",
    ]);
    let direct = Command::new("bash")
        .args(["--noprofile", "--norc"])
        .arg(directory.path().join(".shellrc"))
        .output()
        .unwrap();
    assert_eq!(direct.status.code(), Some(64));
    let source = Command::new("bash")
        .args([
            "--noprofile",
            "--norc",
            "-c",
            "source \"$1\" && test \"$SOURCE_ONLY_CONTROL\" = ready",
            "control",
        ])
        .arg(directory.path().join(".shellrc"))
        .output()
        .unwrap();
    assert!(source.status.success(), "{source:?}");
    let missing = Command::new(directory.path().join("bin/command.sh"))
        .output()
        .unwrap_err();
    assert_eq!(missing.kind(), std::io::ErrorKind::PermissionDenied);
    let ready = Command::new(directory.path().join("bin/ready.sh"))
        .output()
        .unwrap();
    assert!(ready.status.success());
    assert_eq!(ready.stdout, b"ready control\n");
}
