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

#[cfg(unix)]
#[test]
fn pre_push_observes_destination_names_and_skips_branch_deletions() {
    use std::io::Write;
    use std::process::Stdio;
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("integrations/branch-ref");
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(
        directory.join("candidate-policy.json"),
        include_bytes!("../integrations/branch-ref/candidate-policy.json"),
    )
    .unwrap();
    let bin = root.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_egolint"), bin.join("egolint")).unwrap();
    let mut child = Command::new("/bin/sh")
        .arg(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("integrations/branch-ref/observe-pre-push.sh"),
        )
        .current_dir(root.path())
        .env_clear()
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    write!(child.stdin.take().unwrap(), "refs/heads/codex/source {} refs/heads/unselected/private-marker {}\n(delete) {} refs/heads/unselected/deleted {}\n", "a".repeat(40), "b".repeat(40), "0".repeat(40), "b".repeat(40)).unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["status"], "non-conformant");
    assert_eq!(report["context"], "local-push");
    assert!(!String::from_utf8_lossy(&output.stdout).contains("private-marker"));
}

#[cfg(unix)]
#[test]
fn ci_adapter_uses_explicit_event_refs_and_keeps_missing_or_invalid_contexts_visible() {
    let root = tempfile::tempdir().unwrap();
    let policy = root.path().join("candidate policy.json");
    std::fs::write(
        &policy,
        include_bytes!("../integrations/branch-ref/candidate-policy.json"),
    )
    .unwrap();
    let cases = [
        (
            "pull_request",
            vec![
                ("GITHUB_HEAD_REF", "codex/private-marker"),
                ("GITHUB_BASE_REF", "main"),
            ],
            vec!["pr-head", "pr-base"],
            0,
        ),
        (
            "merge_group",
            vec![(
                "GITHUB_REF",
                "refs/heads/gh-readonly-queue/main/private-marker",
            )],
            vec!["merge-queue"],
            0,
        ),
        (
            "push",
            vec![("GITHUB_REF", "refs/tags/private-marker")],
            vec!["tag"],
            0,
        ),
        (
            "workflow_dispatch",
            vec![("EGOLINT_REF_CONTEXT", "local-branch")],
            vec!["local-branch"],
            2,
        ),
        (
            "workflow_dispatch",
            vec![
                ("EGOLINT_REF_CONTEXT", "--private-marker"),
                ("EGOLINT_REF", "--private-marker"),
            ],
            vec!["unsupported"],
            2,
        ),
    ];
    for (event, inputs, contexts, code) in cases {
        let output = Command::new("/bin/sh")
            .arg(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("integrations/branch-ref/observe-ci.sh"),
            )
            .current_dir(root.path())
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("EGOLINT_BIN", env!("CARGO_BIN_EXE_egolint"))
            .env("EGOLINT_BRANCH_POLICY", &policy)
            .env("GITHUB_EVENT_NAME", event)
            .envs(inputs)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code), "{output:?}");
        let reports: Vec<Value> = serde_json::Deserializer::from_slice(&output.stdout)
            .into_iter::<Value>()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(
            reports
                .iter()
                .map(|r| r["context"].as_str().unwrap())
                .collect::<Vec<_>>(),
            contexts
        );
        assert!(
            reports.iter().all(
                |r| r["rollout"] == "observe" && r["canonical_hygiene_policy"] == "unavailable"
            )
        );
        assert!(!String::from_utf8_lossy(&output.stdout).contains("private-marker"));
        assert!(!String::from_utf8_lossy(&output.stderr).contains("private-marker"));
    }
}
