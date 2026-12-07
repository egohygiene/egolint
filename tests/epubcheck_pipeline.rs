//! Explicit offline EPUB artifact selection and normalized report lifecycle.
use serde_json::Value;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

fn consumer() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    assert!(
        Command::new("git")
            .args(["init", "--quiet"])
            .arg(root.path())
            .status()
            .unwrap()
            .success()
    );
    std::fs::write(root.path().join("README.md"), "Synthetic consumer\n").unwrap();
    root
}
fn cli(root: &Path, args: &[&str], provider: Option<&Path>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_egolint"));
    command
        .env_remove("EGOLINT_EPUBCHECK_HOME")
        .env("CI", "true");
    if let Some(provider) = provider {
        command.env("EGOLINT_EPUBCHECK_HOME", provider);
    }
    command
        .arg("--workspace")
        .arg(root)
        .args(args)
        .output()
        .unwrap()
}
fn report(root: &Path, name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(root.join(".reports/egolint").join(name)).unwrap())
        .unwrap()
}
fn build_fixture(root: &Path, variant: &str) {
    std::fs::create_dir_all(root.join("build")).unwrap();
    assert!(
        Command::new("python3")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/epubcheck/build.py"))
            .arg(root.join("build/book.epub"))
            .arg(variant)
            .status()
            .unwrap()
            .success()
    );
}
#[test]
fn unrelated_sources_do_not_start_java_and_stale_epub_report_is_removed() {
    let root = consumer();
    std::fs::create_dir_all(root.path().join(".reports/egolint")).unwrap();
    std::fs::write(root.path().join(".reports/egolint/epubcheck.json"), "stale").unwrap();
    let result = cli(
        root.path(),
        &["validate", "--profile", "fast"],
        Some(Path::new("/absent/provider")),
    );
    assert_eq!(result.status.code(), Some(0), "{result:?}");
    assert!(!root.path().join(".reports/egolint/epubcheck.json").exists());
    assert!(
        !report(root.path(), "run.json")["tool_results"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["tool_id"] == "EPUBCHECK")
    );
}
#[test]
fn missing_provider_is_partial_blocking_even_in_observe() {
    let root = consumer();
    build_fixture(root.path(), "valid");
    let before = std::fs::read(root.path().join("build/book.epub")).unwrap();
    let result = cli(
        root.path(),
        &[
            "validate",
            "--epub",
            "build/book.epub",
            "--enforcement",
            "observe",
        ],
        None,
    );
    assert_eq!(result.status.code(), Some(3), "{result:?}");
    assert_eq!(report(root.path(), "run.json")["completeness"], "partial");
    assert_eq!(
        report(root.path(), "epubcheck.json")["state"],
        "missing_from_image"
    );
    assert_eq!(
        before,
        std::fs::read(root.path().join("build/book.epub")).unwrap()
    );
}
#[test]
fn explicit_disabled_and_configuration_only_declarations_fail_before_execution() {
    let root = consumer();
    build_fixture(root.path(), "valid");
    let result = cli(
        root.path(),
        &[
            "validate",
            "--epub",
            "build/book.epub",
            "--disable-linter",
            "EPUBCHECK",
        ],
        None,
    );
    assert_eq!(result.status.code(), Some(2), "{result:?}");
    assert!(!root.path().join(".reports/egolint/epubcheck.json").exists());
    std::fs::write(
        root.path().join("egolint.toml"),
        "config-version=1\n[capabilities]\ndeclarations=['EPUBCHECK']\n",
    )
    .unwrap();
    let result = cli(root.path(), &["validate"], None);
    assert_eq!(result.status.code(), Some(2), "{result:?}");
}
#[test]
fn report_boundary_cannot_be_a_selected_artifact_or_alias() {
    let root = consumer();
    std::fs::create_dir_all(root.path().join(".reports/egolint")).unwrap();
    let path = root.path().join(".reports/egolint/epubcheck.json");
    std::fs::write(&path, "keep").unwrap();
    let result = cli(
        root.path(),
        &["validate", "--epub", ".reports/egolint/epubcheck.json"],
        None,
    );
    assert_eq!(result.status.code(), Some(2), "{result:?}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "keep");
}
#[test]
#[ignore = "explicit offline official provider qualification"]
fn actual_provider_has_artifact_hash_findings_sarif_and_timeout() {
    let provider = std::env::var_os("EGOLINT_EPUBCHECK_QUALIFY_HOME").expect("approved setup path");
    let root = consumer();
    build_fixture(root.path(), "valid");
    let valid = cli(
        root.path(),
        &["validate", "--epub", "build/book.epub"],
        Some(Path::new(&provider)),
    );
    assert_eq!(valid.status.code(), Some(0), "{valid:?}");
    let focused = report(root.path(), "epubcheck.json");
    assert_eq!(focused["state"], "passed");
    assert_eq!(
        focused["artifacts"][0]["sha256"].as_str().unwrap().len(),
        64
    );
    build_fixture(root.path(), "broken-reference");
    let before = std::fs::read(root.path().join("build/book.epub")).unwrap();
    let invalid = cli(
        root.path(),
        &["validate", "--epub", "build/book.epub"],
        Some(Path::new(&provider)),
    );
    assert_eq!(invalid.status.code(), Some(1), "{invalid:?}");
    assert_eq!(
        report(root.path(), "epubcheck.json")["artifacts"][0]["diagnostics"][0]["code"],
        "RSC-007"
    );
    let sarif = report(root.path(), "egolint.sarif");
    let rules = sarif["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap();
    assert!(rules.iter().any(|r| r["name"] == "RSC-007"));
    assert!(
        !serde_json::to_string(&sarif)
            .unwrap()
            .contains("Synthetic fixed layout")
    );
    let timeout = cli(
        root.path(),
        &[
            "validate",
            "--epub",
            "build/book.epub",
            "--epub-timeout-ms",
            "1",
        ],
        Some(Path::new(&provider)),
    );
    assert_eq!(timeout.status.code(), Some(3), "{timeout:?}");
    assert_eq!(report(root.path(), "epubcheck.json")["state"], "timed_out");
    assert_eq!(
        before,
        std::fs::read(root.path().join("build/book.epub")).unwrap()
    );
}
