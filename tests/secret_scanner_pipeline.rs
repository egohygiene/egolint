// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

//! Provider metadata is untrusted even when the provider claims redaction.

use std::path::{Path, PathBuf};
use std::process::Command;

use egolint::plan::PlanView;
use egolint::sarif::write_sarif_atomic;
use egolint::{Operation, Profile, ReportCompleteness, RunReport, ToolStatus, normalize_workspace};

#[test]
fn secret_values_and_git_metadata_do_not_cross_normalized_json_or_sarif() {
    let source = tempfile::tempdir().unwrap();
    let reports = source.path().join(".reports/egolint");
    std::fs::create_dir_all(&reports).unwrap();
    let synthetic = "EgoLint-authored-noncredential-canary";
    let raw = serde_json::json!({
        "return_code": 1, "status": "error", "raw_secret": synthetic,
        "linters": [{"name":"REPOSITORY_BETTERLEAKS", "is_active":true,
            "status":"error", "return_code":1, "total_number_errors":1,
            "total_number_warnings":0, "stdout":synthetic}]
    });
    std::fs::write(
        reports.join("mega-linter-report.json"),
        serde_json::to_vec(&raw).unwrap(),
    )
    .unwrap();
    let raw_sarif = serde_json::json!({"version":"2.1.0", "runs":[{
        "tool":{"driver":{"name":"betterleaks", "informationUri":synthetic}},
        "invocations":[{"executionSuccessful":true}],
        "properties":{"git.message":synthetic,"git.author":synthetic},
        "results":[{"ruleId":synthetic,"level":"error", "message":{"text":synthetic},
            "properties":{"Secret":synthetic,"Match":synthetic,"Fragment":synthetic,"Attributes":{"git.message":synthetic}},
            "locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/settings.env"},
                "region":{"startLine":2,"startColumn":3,"snippet":{"text":synthetic}}}}]}]
    }]});
    std::fs::write(
        reports.join("mega-linter-report.sarif"),
        serde_json::to_vec(&raw_sarif).unwrap(),
    )
    .unwrap();
    let normalized = normalize_workspace(source.path(), Profile::Security)
        .unwrap()
        .unwrap();
    assert_eq!(normalized.completeness, ReportCompleteness::Normalized);
    assert_eq!(
        normalized.tool_results[0].status,
        ToolStatus::FailedFindings
    );
    assert_eq!(normalized.findings.len(), 1);
    assert_eq!(
        normalized.findings[0].location.as_ref().unwrap().start_line,
        Some(2)
    );
    let plan = PlanView {
        schema_version: 1,
        operation: Operation::Check,
        profile: Profile::Security,
        runtime: "docker".into(),
        image: "egolint:explicit-normalizer-fixture".into(),
        workspace: source.path().canonicalize().unwrap(),
        report_directory: PathBuf::from(".reports/egolint"),
        config_sources: vec![],
        argv: vec![],
        capabilities: vec![],
        enforcement_mode: egolint::enforcement::EnforcementMode::Enforce,
        invocation: egolint::enforcement::Invocation::Local,
        source: None,
        policy_sha256: "a".repeat(64),
    };
    let mut run = RunReport::from_plan(&plan, Some(1));
    run.set_normalized(
        normalized.tool_results,
        normalized.findings,
        vec![],
        normalized.evidence,
        normalized.completeness,
    )
    .unwrap();
    run.write_atomic(&reports.join("run.json")).unwrap();
    write_sarif_atomic(&run, &reports.join("egolint.sarif")).unwrap();
    for name in ["run.json", "egolint.sarif"] {
        let published = std::fs::read_to_string(reports.join(name)).unwrap();
        assert!(!published.contains(synthetic));
        assert!(!published.contains("git.message"));
        assert!(published.contains("REPOSITORY_BETTERLEAKS"));
    }
}

#[test]
fn flattened_secret_provider_failure_remains_blocking_under_observe() {
    let source = tempfile::tempdir().unwrap();
    let reports = source.path().join(".reports/egolint");
    std::fs::create_dir_all(&reports).unwrap();
    // Pinned MegaLinter Linter.run collapses every project subprocess error to
    // return_code 1 and invents a fallback error count when no count was emitted.
    std::fs::write(
        reports.join("mega-linter-report.json"),
        serde_json::to_vec(&serde_json::json!({
            "return_code":1,"status":"error","linters":[{
                "name":"REPOSITORY_BETTERLEAKS","is_active":true,"status":"error",
                "return_code":1,"total_number_errors":1,"total_number_warnings":0
            }]
        }))
        .unwrap(),
    )
    .unwrap();
    std::fs::write(
        reports.join("mega-linter-report.sarif"),
        serde_json::to_vec(&serde_json::json!({
            "version":"2.1.0","runs":[{"tool":{"driver":{"name":"REPOSITORY_BETTERLEAKS"}},
                "invocations":[{"executionSuccessful":false}],"results":[]}]
        }))
        .unwrap(),
    )
    .unwrap();
    assert_execution_failure_cannot_be_observed(source.path());
    // Failed/unwriteable/missing SARIF envelopes cannot become clean findings.
    for runs in [
        serde_json::json!([]),
        serde_json::json!([{
            "tool":{"driver":{"name":"REPOSITORY_BETTERLEAKS"}},"results":[]
        }]),
    ] {
        std::fs::write(
            reports.join("mega-linter-report.sarif"),
            serde_json::to_vec(&serde_json::json!({"version":"2.1.0","runs":runs})).unwrap(),
        )
        .unwrap();
        assert_execution_failure_cannot_be_observed(source.path());
    }
    std::fs::write(
        reports.join("mega-linter-report.sarif"),
        serde_json::to_vec(&serde_json::json!({"version":"2.1.0","runs":[{
            "tool":{"driver":{"name":"REPOSITORY_BETTERLEAKS"}},
            "invocations":[{"executionSuccessful":false}],"results":[]
        }]}))
        .unwrap(),
    )
    .unwrap();
    for linters in [
        serde_json::json!([]),
        serde_json::json!([{
            "name":"REPOSITORY_BETTERLEAKS","is_active":false,"status":"error",
            "return_code":1,"total_number_errors":1,"total_number_warnings":0
        }]),
    ] {
        std::fs::write(
            reports.join("mega-linter-report.json"),
            serde_json::to_vec(&serde_json::json!({
                "return_code":1,"status":"error","linters":linters
            }))
            .unwrap(),
        )
        .unwrap();
        assert_execution_failure_cannot_be_observed(source.path());
    }
    std::fs::remove_file(reports.join("mega-linter-report.json")).unwrap();
    assert_execution_failure_cannot_be_observed(source.path());
}

fn assert_execution_failure_cannot_be_observed(source: &Path) {
    let normalized = normalize_workspace(source, Profile::Security)
        .unwrap()
        .unwrap();
    assert_eq!(normalized.completeness, ReportCompleteness::Partial);
    assert_eq!(
        normalized.tool_results[0].status,
        ToolStatus::ExecutionError
    );
    assert!(normalized.findings.is_empty());
    let plan = PlanView {
        schema_version: 1,
        operation: Operation::Check,
        profile: Profile::Security,
        runtime: "docker".into(),
        image: "egolint:explicit-incomplete-provider-fixture".into(),
        workspace: source.canonicalize().unwrap(),
        report_directory: PathBuf::from(".reports/egolint"),
        config_sources: vec![],
        argv: vec![],
        capabilities: vec![],
        enforcement_mode: egolint::enforcement::EnforcementMode::Observe,
        invocation: egolint::enforcement::Invocation::Local,
        source: None,
        policy_sha256: "a".repeat(64),
    };
    let mut run = RunReport::from_plan(&plan, Some(1));
    run.set_normalized(
        normalized.tool_results,
        normalized.findings,
        vec![],
        normalized.evidence,
        normalized.completeness,
    )
    .unwrap();
    let config = egolint::enforcement::EnforcementConfig {
        mode: egolint::enforcement::EnforcementMode::Observe,
        ..Default::default()
    };
    let decision = egolint::enforcement::evaluate(
        source,
        &run,
        &config,
        egolint::enforcement::Invocation::Local,
        None,
    )
    .unwrap();
    assert_eq!(decision.effective_exit_code, 3);
}

#[test]
#[ignore = "requires EGOLINT_TEST_BETTERLEAKS_EXECUTABLE pinned Linux host artifact"]
fn actual_wrapper_failure_survives_megalinter_exit_flattening_and_observe() {
    use sha2::{Digest, Sha256};
    let executable = std::env::var_os("EGOLINT_TEST_BETTERLEAKS_EXECUTABLE")
        .expect("set the pinned provider path");
    let provider = std::fs::read(&executable).unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(provider)),
        "9cf0e0e2e1d77a47771a4790dc5c3627dca6276b3d108290ac3062617594d6b0"
    );
    let source = tempfile::tempdir().unwrap();
    // A real local Git-backend invocation against a non-repository fails in the
    // pinned provider. No consumer command or real credential is involved.
    std::fs::write(
        source.path().join("source.txt"),
        "invented harmless source\n",
    )
    .unwrap();
    let report = source
        .path()
        .join(".reports/egolint/mega-linter-report.sarif");
    let program = "import importlib.util,sys; from pathlib import Path; spec=importlib.util.spec_from_file_location('qualified_adapter',sys.argv[1]); m=importlib.util.module_from_spec(spec); sys.modules[spec.name]=m; spec.loader.exec_module(m); sys.exit(m.main(['git','.', '--report-format','sarif','--report-path',sys.argv[3]], executable=Path(sys.argv[2])))";
    let output = Command::new("python3")
        .arg("-c")
        .arg(program)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(".config/security/betterleaks/adapter.py"))
        .arg(executable)
        .arg(&report)
        .current_dir(source.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let failed: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&report).unwrap()).unwrap();
    assert_eq!(
        failed["runs"][0]["invocations"][0]["executionSuccessful"],
        false
    );
    // Source-backed project-mode MegaLinter JSON after its subprocess exit-code flattening.
    std::fs::write(
        report.with_file_name("mega-linter-report.json"),
        serde_json::to_vec(&serde_json::json!({
            "return_code":1,"status":"error","linters":[{"name":"REPOSITORY_BETTERLEAKS",
                "is_active":true,"status":"error","return_code":1,
                "total_number_errors":1,"total_number_warnings":0}]
        }))
        .unwrap(),
    )
    .unwrap();
    assert_execution_failure_cannot_be_observed(source.path());
}
