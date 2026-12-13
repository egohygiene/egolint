// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT
//! Native CLI controls use only explicit synthetic policy and disposable files.

use std::process::Command;

use serde_json::Value;

fn observe(name: Option<&str>, context: &str) -> (std::process::Output, Value) {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(
        root.path().join("candidate.json"),
        include_str!("../integrations/branch-ref/candidate-policy.json"),
    )
    .unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_egolint"));
    command.arg("--workspace").arg(root.path()).args([
        "branch-ref",
        "--policy",
        "candidate.json",
        "--context",
        context,
    ]);
    if let Some(name) = name {
        command.args(["--ref", name]);
    }
    let output = command.output().unwrap();
    let report = serde_json::from_slice(&output.stdout).unwrap();
    (output, report)
}

#[test]
fn prototype_cli_keeps_candidate_authority_and_private_literal_names() {
    let (output, report) = observe(Some("refs/heads/codex/private-marker"), "pr-head");
    assert!(output.status.success());
    assert_eq!(report["status"], "valid");
    assert_eq!(report["authority"], "synthetic");
    assert_eq!(report["canonical_hygiene_policy"], "unavailable");
    assert_eq!(report["rollout"], "observe");
    assert!(!String::from_utf8_lossy(&output.stdout).contains("private-marker"));
}

#[test]
fn nonconformance_is_observed_while_missing_evidence_remains_unavailable() {
    let (output, report) = observe(Some("unselected-prefix/private-marker"), "local-push");
    assert!(output.status.success());
    assert_eq!(report["status"], "non-conformant");
    let (output, report) = observe(None, "detached");
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(report["status"], "insufficient-evidence");
}

#[test]
fn namespace_and_context_errors_do_not_retain_untrusted_values() {
    for (name, context) in [
        ("refs/tags/private-marker", "pr-head"),
        ("codex/valid", "private-marker"),
        ("codex/../private-marker", "local-branch"),
    ] {
        let (output, report) = observe(Some(name), context);
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(report["status"], "invalid-input");
        assert!(!String::from_utf8_lossy(&output.stdout).contains("private-marker"));
    }
}

#[test]
fn oversized_policy_refuses_before_parsing_or_echoing_values() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("too-big.json"), vec![b'x'; 65_537]).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_egolint"))
        .arg("--workspace")
        .arg(root.path())
        .args([
            "branch-ref",
            "--policy",
            "too-big.json",
            "--context",
            "local-branch",
            "--ref",
            "private-marker",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&output.stderr).contains("private-marker"));
}
