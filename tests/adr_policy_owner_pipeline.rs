//! Exercise owner selection and unchanged consumer inheritance through the native CLI.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;
use sha2::{Digest, Sha256};
use tempfile::TempDir;

fn write(root: &Path, path: &str, content: impl AsRef<[u8]>) {
    let target = root.join(path);
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(target, content).unwrap();
}

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn workspace(owner: bool) -> TempDir {
    let root = tempfile::tempdir().unwrap();
    let empty = tempfile::tempdir().unwrap();
    git(
        root.path(),
        &[
            "init",
            "--quiet",
            &format!("--template={}", empty.path().display()),
        ],
    );
    git(
        root.path(),
        &["config", "core.hooksPath", empty.path().to_str().unwrap()],
    );
    git(root.path(), &["config", "core.autocrlf", "false"]);
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/repository-intelligence");
    for path in [
        "ROADMAP.md",
        "docs/decisions/README.md",
        "docs/decisions/ADR-0001-validation-contract.md",
        "docs/decisions/ADR-0002-legacy-projection.md",
        "docs/decisions/ADR-0003-versioned-projection.md",
    ] {
        write(
            root.path(),
            path,
            std::fs::read(fixtures.join("valid").join(path)).unwrap(),
        );
    }
    let selection = if owner { "policy-owner" } else { "valid" };
    write(
        root.path(),
        "policy.toml",
        std::fs::read(fixtures.join(selection).join("policy.toml")).unwrap(),
    );
    if owner {
        let authority =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor/hygiene/adr-policy-owner");
        for path in [
            "docs/decisions/POLICY.md",
            "docs/decisions/RATIFICATION.md",
            "schemas/architecture-decision.v1.schema.json",
            "schemas/architecture-decision-policy-reference.v1.schema.json",
            "catalog/contracts.yaml",
        ] {
            write(
                root.path(),
                path,
                std::fs::read(authority.join(path)).unwrap(),
            );
        }
    } else {
        write(
            root.path(),
            "docs/decisions/policy-reference.json",
            std::fs::read(fixtures.join("valid/docs/decisions/policy-reference.json")).unwrap(),
        );
    }
    git(root.path(), &["add", "--all"]);
    git(
        root.path(),
        &[
            "-c",
            "user.name=Egolint Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--quiet",
            "--message",
            "docs: add synthetic ADR fixture",
        ],
    );
    root
}

fn source_digests(root: &Path) -> BTreeMap<String, String> {
    git(root, &["ls-files", "-z"])
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(|path| {
            let digest = format!(
                "{:x}",
                Sha256::digest(std::fs::read(root.join(path)).unwrap())
            );
            (path.to_owned(), digest)
        })
        .collect()
}

fn cli(root: &Path) -> (Output, Value) {
    let revision = git(root, &["rev-parse", "--verify", "HEAD"]);
    let output = Command::new(env!("CARGO_BIN_EXE_egolint"))
        .arg("--workspace")
        .arg(root)
        .args([
            "validate",
            "--repository-intelligence",
            "policy.toml",
            "--represented-commit",
            revision.trim(),
        ])
        .output()
        .unwrap();
    let path = root.join(".reports/egolint/repository-intelligence.json");
    let bytes = std::fs::read(path).unwrap_or_else(|error| panic!("{error}: {output:?}"));
    (output, serde_json::from_slice(&bytes).unwrap())
}

#[test]
fn owner_and_ordinary_consumer_emit_valid_reports_without_source_mutation() {
    for owner in [true, false] {
        let root = workspace(owner);
        let before = source_digests(root.path());
        let (output, report) = cli(root.path());
        assert!(output.status.success(), "{output:?}\n{report}");
        assert_eq!(report["status"], "valid");
        assert_eq!(report["schema_version"], 1);
        assert_eq!(report["catalog_version"], "0.1.0-alpha.5");
        assert_eq!(report["summary"]["adrs_inspected"], 3);
        assert_eq!(before, source_digests(root.path()));
        let (_, repeated) = cli(root.path());
        assert_eq!(report, repeated);
        assert!(root.path().join(".reports/egolint/run.json").is_file());
        assert!(root.path().join(".reports/egolint/egolint.sarif").is_file());
    }
}

#[test]
fn modified_owner_authority_blocks_and_remains_unmodified_by_validation() {
    let root = workspace(true);
    write(
        root.path(),
        "docs/decisions/POLICY.md",
        "# Spoofed policy\n",
    );
    let before = source_digests(root.path());
    let (output, report) = cli(root.path());
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(report["status"], "invalid");
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["rule_id"] == "EGO-INTEL-CONTRACT-001"
                && item["location"]["path"] == "docs/decisions/POLICY.md")
    );
    assert_eq!(before, source_digests(root.path()));
}

#[test]
fn missing_consumer_reference_and_unapproved_owner_decision_still_block() {
    let consumer = workspace(false);
    std::fs::remove_file(consumer.path().join("docs/decisions/policy-reference.json")).unwrap();
    let (output, report) = cli(consumer.path());
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["rule_id"] == "EGO-INTEL-ADR-METADATA-001")
    );

    let owner = workspace(true);
    let path = owner
        .path()
        .join("docs/decisions/ADR-0001-validation-contract.md");
    let raw = std::fs::read_to_string(&path).unwrap();
    std::fs::write(path, raw.replace("status: proposed", "status: accepted")).unwrap();
    let before = source_digests(owner.path());
    let (output, report) = cli(owner.path());
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["rule_id"] == "EGO-INTEL-ADR-LIFECYCLE-001")
    );
    assert_eq!(before, source_digests(owner.path()));
}

const ADR_PATH: &str = "docs/decisions/ADR-0001-validation-contract.md";

fn edit(root: &Path, path: &str, transform: impl FnOnce(&str) -> String) {
    let original = std::fs::read_to_string(root.join(path)).unwrap();
    write(root, path, transform(&original));
}

fn metadata(root: &Path, transform: impl FnOnce(&mut serde_yaml::Value)) {
    edit(root, ADR_PATH, |source| {
        let rest = source.strip_prefix("---\n").unwrap();
        let (header, body) = rest.split_once("\n---\n").unwrap();
        let mut value = serde_yaml::from_str(header).unwrap();
        transform(&mut value);
        format!("---\n{}---\n{body}", serde_yaml::to_string(&value).unwrap())
    });
}

fn assert_invalid(root: &Path, rule: &str, path: &str) -> Value {
    let before = source_digests(root);
    let (output, report) = cli(root);
    assert_eq!(output.status.code(), Some(1), "{output:?}\n{report}");
    assert_eq!(report["status"], "invalid");
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| {
                item["rule_id"] == rule
                    && item["location"]["path"] == path
                    && item["location"]["start_line"].as_u64().is_some()
            }),
        "{report}"
    );
    assert_eq!(before, source_digests(root));
    let (_, repeated) = cli(root);
    assert_eq!(report, repeated);
    report
}

fn assert_valid(root: &Path) -> Value {
    let before = source_digests(root);
    let (output, report) = cli(root);
    assert!(output.status.success(), "{output:?}\n{report}");
    assert_eq!(report["status"], "valid");
    assert_eq!(before, source_digests(root));
    report
}

fn literal(source: &str, kind: usize) -> String {
    match kind {
        0 => format!("```markdown\n{source}\n```\n"),
        1 => format!("~~~~markdown\n{source}\n~~~~\n"),
        2 | 3 => {
            let mut result = String::new();
            for line in source.lines() {
                result.push_str(if kind == 2 { "    " } else { "\t" });
                result.push_str(line);
                result.push('\n');
            }
            result
        }
        _ => unreachable!(),
    }
}

#[test]
fn adr_anatomy_ignores_fenced_indented_inline_and_escaped_examples() {
    for kind in 0..4 {
        let root = workspace(false);
        edit(root.path(), ADR_PATH, |source| {
            let (front, body) = source.split_once("\n---\n").unwrap();
            format!("{front}\n---\n\n{}", literal(body, kind))
        });
        assert_invalid(root.path(), "EGO-INTEL-ADR-METADATA-001", ADR_PATH);

        let paired = workspace(false);
        edit(paired.path(), ADR_PATH, |source| {
            format!(
                "{source}\n{}",
                literal(source.split_once("\n---\n").unwrap().1, kind)
            )
        });
        assert_valid(paired.path());
    }
    for replacement in [
        "`## Context`",
        "\\## Context",
        "### Context",
        "## Contextual example",
    ] {
        let root = workspace(false);
        edit(root.path(), ADR_PATH, |source| {
            source.replacen("## Context", replacement, 1)
        });
        assert_invalid(root.path(), "EGO-INTEL-ADR-METADATA-001", ADR_PATH);
    }
    let real = workspace(false);
    edit(real.path(), ADR_PATH, |source| {
        source.replacen("## Context", "   ## Context ##", 1)
    });
    assert_valid(real.path());
}

#[test]
fn real_duplicate_sections_keep_exact_source_locations_after_literal_examples() {
    for blank_before_delimiter in [false, true] {
        let root = workspace(false);
        edit(root.path(), ADR_PATH, |source| {
            let source = if blank_before_delimiter {
                source.replacen("\n---\n", "\n\n---\n", 1)
            } else {
                source.to_owned()
            };
            format!("{source}\nRésumé 🔍\n\n```markdown\n## Context\n```\n\n## Context\n")
        });
        let source = std::fs::read_to_string(root.path().join(ADR_PATH)).unwrap();
        let expected_line = source.lines().count() as u64;
        let report = assert_invalid(root.path(), "EGO-INTEL-ADR-METADATA-001", ADR_PATH);
        let duplicate = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| {
                item["message"]
                    .as_str()
                    .unwrap()
                    .contains("repeats required section Context")
            })
            .unwrap();
        assert_eq!(duplicate["location"]["start_line"], expected_line);
    }
}

#[test]
fn roadmap_literal_records_never_create_steps_duplicates_or_edges() {
    let roadmap = "ROADMAP.md";
    for kind in 0..4 {
        let root = workspace(false);
        edit(root.path(), roadmap, |source| literal(source, kind));
        let report = assert_invalid(root.path(), "EGO-INTEL-ROADMAP-STRUCTURE-001", roadmap);
        assert_eq!(report["summary"]["roadmap_steps_inspected"], 0);

        let paired = workspace(false);
        edit(paired.path(), roadmap, |source| {
            format!("{source}\n\nExamples:\n\n{}", literal(source, kind))
        });
        let report = assert_valid(paired.path());
        assert_eq!(report["summary"]["roadmap_steps_inspected"], 2);
    }
    let root = workspace(false);
    edit(root.path(), roadmap, |source| {
        format!(
            "{source}\n\n`<!-- roadmap-step\nid: EGL-PHANTOM-999\nstatus: active\ndepends_on: [MISSING-001]\n-->`\n\n\\<!-- roadmap-step\nid: EGL-ESCAPED-999\nstatus: active\ndepends_on: [MISSING-002]\n-->\n"
        )
    });
    let report = assert_valid(root.path());
    assert_eq!(report["summary"]["roadmap_steps_inspected"], 2);
}

#[test]
fn roadmap_anatomy_uses_real_headings_fields_and_checklists() {
    for (original, replacement) in [
        (
            "### EGL-RI-001 - Establish native validation",
            "`### EGL-RI-001 - Establish native validation`",
        ),
        (
            "**Outcome:** The native engine exposes stable validation contracts.",
            "`**Outcome:** The native engine exposes stable validation contracts.`",
        ),
        (
            "- [x] The engine emits normalized reports.",
            "```markdown\n- [x] The engine emits normalized reports.\n```",
        ),
        ("**Exit criteria:**", "`**Exit criteria:**`"),
    ] {
        let root = workspace(false);
        edit(root.path(), "ROADMAP.md", |source| {
            source.replacen(original, replacement, 1)
        });
        assert_invalid(root.path(), "EGO-INTEL-ROADMAP-STRUCTURE-001", "ROADMAP.md");
    }
    let state = workspace(false);
    edit(state.path(), "ROADMAP.md", |source| {
        source.replacen(
            "**State:** Complete",
            "`**State:** Complete`\n\n**State:** Active",
            1,
        )
    });
    assert_invalid(state.path(), "EGO-INTEL-ROADMAP-STATE-001", "ROADMAP.md");
    let real = workspace(false);
    edit(real.path(), "ROADMAP.md", |source| {
        source.replacen("**State:** Complete", "**State:** `Complete`", 1)
    });
    assert_valid(real.path());
}

#[test]
fn adr_index_ignores_literal_links_without_phantom_duplicates_or_dangling_records() {
    let path = "docs/decisions/README.md";
    for kind in 0..4 {
        let root = workspace(false);
        edit(root.path(), path, |source| literal(source, kind));
        assert_invalid(root.path(), "EGO-INTEL-ADR-INDEX-001", path);
        let paired = workspace(false);
        edit(paired.path(), path, |source| {
            format!("{source}\n\nExamples:\n\n{}", literal(source, kind))
        });
        assert_valid(paired.path());
    }
    for example in [
        "`[ADR-9999](ADR-9999-phantom.md)`",
        "\\[ADR-9999](ADR-9999-phantom.md)",
        "<!-- [ADR-9999](ADR-9999-phantom.md) -->",
    ] {
        let root = workspace(false);
        edit(root.path(), path, |source| format!("{source}\n{example}\n"));
        assert_valid(root.path());
    }
}

#[test]
fn malformed_github_delivery_links_are_sanitized_offline_findings() {
    for (key, url) in [
        ("issue", "https://github.com//repository/issues/1"),
        ("issue", "https://github.com/owner//issues/1"),
        ("issue", "https://github.com/owner/repository/issues/00"),
        ("pull_request", "https://github.com///pull/1"),
        (
            "pull_request",
            "https://SYNTHETIC-CREDENTIAL@github.com/owner/repository/pull/1",
        ),
    ] {
        let root = workspace(false);
        metadata(root.path(), |value| value[key] = url.into());
        let report = assert_invalid(root.path(), "EGO-INTEL-LINK-001", ADR_PATH);
        assert!(!report.to_string().contains(url));
        assert!(!report.to_string().contains("SYNTHETIC-CREDENTIAL"));
    }
}

#[test]
fn evidence_authorities_and_github_kinds_use_the_same_strict_grammar() {
    for (kind, url, valid) in [
        (
            "issue",
            "https://github.com/egohygiene/.github/issues/1",
            true,
        ),
        (
            "pull_request",
            "https://github.com/owner/repository_name/pull/2",
            true,
        ),
        (
            "commit",
            "https://github.com/owner/repository/commit/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            true,
        ),
        (
            "documentation",
            "https://example.invalid/a%20file#evidence",
            true,
        ),
        ("validation", "http://localhost:8080/result", true),
        ("external", "https://[2001:db8::1]:443/evidence", true),
        ("issue", "https://github.com///issues/1", false),
        ("pull_request", "https://github.com/owner//pull/1", false),
        (
            "commit",
            "https://github.com//repository/commit/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            false,
        ),
        (
            "commit",
            "https://github.com/owner/repository/commit/abc123",
            false,
        ),
        ("external", "https:///example.invalid/evidence", false),
        (
            "documentation",
            "https://example.invalid:invalid/evidence",
            false,
        ),
        (
            "validation",
            "https://SYNTHETIC-CREDENTIAL@example.invalid/evidence",
            false,
        ),
        ("external", "https://example.invalid/%0a", false),
        ("external", "https://example.invalid/has space", false),
        ("external", "https://example.invalid/\\host", false),
    ] {
        let root = workspace(false);
        metadata(root.path(), |value| {
            value["evidence"] = serde_yaml::to_value(serde_json::json!([{"type": kind, "url": url, "description": "Synthetic structural evidence only"}])).unwrap();
        });
        if valid {
            assert_valid(root.path());
        } else {
            let report = assert_invalid(root.path(), "EGO-INTEL-LINK-001", ADR_PATH);
            assert!(!report.to_string().contains("SYNTHETIC-CREDENTIAL"));
        }
    }
}

#[test]
fn roadmap_issue_references_reject_empty_identity_and_zero_targets() {
    for reference in [
        "/repository#1",
        "owner/#1",
        "owner/repository#00",
        "https://github.com//repository/issues/1",
        "https://github.com/owner//issues/1",
    ] {
        let root = workspace(false);
        edit(root.path(), "ROADMAP.md", |source| {
            source.replacen("issues: [20]", &format!("issues: ['{reference}']"), 1)
        });
        assert_invalid(root.path(), "EGO-INTEL-LINK-001", "ROADMAP.md");
    }
    for reference in [
        "owner/repository_name#1",
        "https://github.com/owner/.github/issues/2",
    ] {
        let root = workspace(false);
        edit(root.path(), "ROADMAP.md", |source| {
            source.replacen("issues: [20]", &format!("issues: ['{reference}']"), 1)
        });
        assert_valid(root.path());
    }
}

#[test]
fn valid_http_evidence_cannot_supply_missing_human_authority() {
    let root = workspace(false);
    metadata(root.path(), |value| {
        value["status"] = "accepted".into();
        value["evidence"] = serde_yaml::to_value(serde_json::json!([{"type": "approval", "url": "https://github.com/owner/repository/pull/1", "description": "Synthetic link without human disposition"}])).unwrap();
    });
    assert_invalid(root.path(), "EGO-INTEL-ADR-LIFECYCLE-001", ADR_PATH);
}

#[test]
fn disposition_and_exception_references_share_authority_validation() {
    for (url, valid) in [
        ("https://example.invalid/review", true),
        ("https:///example.invalid/review", false),
    ] {
        let disposition = workspace(false);
        metadata(disposition.path(), |value| {
            value["status"] = "accepted".into();
            value["approval"] = serde_yaml::to_value(serde_json::json!({"date": "2026-08-25", "by": "synthetic-maintainer", "evidence": url})).unwrap();
        });
        let exception = workspace(false);
        metadata(exception.path(), |value| {
            value["exceptions"] = serde_yaml::to_value(serde_json::json!([{"rule": "synthetic-rule", "reason": "Synthetic structural exception", "status": "approved", "owner": "synthetic-maintainer", "approval_evidence": url, "expires": null}])).unwrap();
        });
        let reference = workspace(false);
        let path = "docs/decisions/policy-reference.json";
        edit(reference.path(), path, |source| {
            let mut value: Value = serde_json::from_str(source).unwrap();
            value["exceptions"] = serde_json::json!([{"rule": "synthetic-rule", "reason": "Synthetic structural exception", "status": "approved", "owner": "synthetic-maintainer", "approval_evidence": url, "expires": null}]);
            serde_json::to_string(&value).unwrap()
        });
        if valid {
            assert_valid(disposition.path());
            assert_valid(exception.path());
            assert_valid(reference.path());
        } else {
            assert_invalid(disposition.path(), "EGO-INTEL-ADR-LIFECYCLE-001", ADR_PATH);
            assert_invalid(exception.path(), "EGO-INTEL-ADR-LIFECYCLE-001", ADR_PATH);
            assert_invalid(reference.path(), "EGO-INTEL-ADR-LIFECYCLE-001", path);
        }
    }
}
