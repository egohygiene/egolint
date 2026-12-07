//! Public CLI artifact comparison, applicability and error-state controls.
use egolint::cargo_semver::{Artifact, Comparison, ComparisonInput};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;
fn write(root: &Path, path: &str, bytes: impl AsRef<[u8]>) {
    let path = root.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}
fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/rust-semver")
        .join(name)
}
fn consumer(name: &str) -> TempDir {
    let root = tempfile::tempdir().unwrap();
    let template = tempfile::tempdir().unwrap();
    git(
        root.path(),
        &[
            "init",
            "--quiet",
            &format!("--template={}", template.path().display()),
        ],
    );
    write(
        root.path(),
        "Cargo.toml",
        std::fs::read(fixture(name).join("Cargo.toml.fixture")).unwrap(),
    );
    write(
        root.path(),
        "src/lib.rs",
        std::fs::read(fixture(name).join("lib.rs.fixture")).unwrap(),
    );
    write(root.path(), ".gitignore", b"evidence/\n.reports/\n");
    commit(root.path());
    root
}
fn commit(root: &Path) {
    git(root, &["add", "."]);
    git(
        root,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.test",
            "commit",
            "--quiet",
            "--allow-empty",
            "-m",
            "fixture",
        ],
    );
}
fn descriptor(root: &Path, name: &str) -> ComparisonInput {
    let current_commit = git(root, &["rev-parse", "HEAD"]);
    let artifact = |kind: &str, version: &str, source: String| {
        let bytes = std::fs::read(fixture(kind).join("rustdoc.json")).unwrap();
        let path = format!("evidence/{kind}.json");
        write(root, &path, &bytes);
        Artifact {
            package: "semver_fixture".to_owned(),
            version: version.to_owned(),
            source_commit: source,
            rustdoc: path.into(),
            sha256: format!("{:x}", Sha256::digest(&bytes)),
            rustc: "1.97.1".to_owned(),
            rustc_commit: "8bab26f4f68e0e26f0bb7960be334d5b520ea452".to_owned(),
            target: "x86_64-unknown-linux-gnu".to_owned(),
            features: vec![],
            format_version: 57,
        }
    };
    let input = ComparisonInput {
        schema_version: 1,
        comparisons: vec![Comparison {
            package: "semver_fixture".to_owned(),
            manifest: "Cargo.toml".into(),
            first_release: false,
            current: Some(artifact(
                name,
                if name == "major" {
                    "2.0.0"
                } else if name == "prerelease" {
                    "1.1.0-beta.1"
                } else {
                    "1.0.1"
                },
                current_commit,
            )),
            baseline: Some(artifact("baseline", "1.0.0", "1".repeat(40))),
        }],
    };
    save(root, &input);
    input
}
fn save(root: &Path, input: &ComparisonInput) {
    write(
        root,
        "evidence/comparison.json",
        serde_json::to_vec(input).unwrap(),
    );
}
fn cli_command(root: &Path, extra: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_egolint"));
    command.arg("--workspace").arg(root).arg("validate");
    if !extra.contains(&"--profile") {
        command.args(["--profile", "holistic"]);
    }
    command
        .args(["--cargo-semver-checks", "evidence/comparison.json"])
        .args(extra)
        .env_remove("CI")
        .env_remove("GITHUB_EVENT_NAME");
    command
}
fn cli(root: &Path, extra: &[&str]) -> Output {
    cli_command(root, extra).output().unwrap()
}
fn state(root: &Path) -> String {
    let value: Value = serde_json::from_slice(
        &std::fs::read(root.join(".reports/egolint/rust-semver.json")).unwrap(),
    )
    .unwrap();
    value["packages"][0]["state"].as_str().unwrap().to_owned()
}
#[test]
fn explicit_first_release_private_binary_and_missing_baseline_are_distinct() {
    let root = consumer("nonbreaking");
    let mut input = descriptor(root.path(), "nonbreaking");
    input.comparisons[0].baseline = None;
    save(root.path(), &input);
    let output = cli(root.path(), &["--enforcement", "observe"]);
    assert_eq!(
        output.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(state(root.path()), "baseline_unavailable");
    input.comparisons[0].current = None;
    input.comparisons[0].first_release = true;
    save(root.path(), &input);
    assert_eq!(cli(root.path(), &[]).status.code(), Some(0));
    assert_eq!(state(root.path()), "first_release_declared");
    let manifest = std::fs::read_to_string(root.path().join("Cargo.toml")).unwrap();
    write(
        root.path(),
        "Cargo.toml",
        format!("{manifest}\npublish = false\n"),
    );
    commit(root.path());
    assert_eq!(cli(root.path(), &[]).status.code(), Some(0));
    assert_eq!(state(root.path()), "private_or_unpublished");
    write(root.path(), "Cargo.toml", manifest);
    std::fs::remove_file(root.path().join("src/lib.rs")).unwrap();
    write(root.path(), "src/main.rs", "fn main() {}\n");
    commit(root.path());
    assert_eq!(cli(root.path(), &[]).status.code(), Some(0));
    assert_eq!(state(root.path()), "binary_or_no_library");
}
#[test]
fn lifecycle_and_profile_do_not_run_comparisons_automatically() {
    let root = consumer("nonbreaking");
    descriptor(root.path(), "nonbreaking");
    for args in [
        vec!["--invocation", "schedule"],
        vec!["--profile", "fast"],
        vec!["--enforcement", "manual", "--invocation", "push"],
    ] {
        let output = cli(root.path(), &args);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            !root
                .path()
                .join(".reports/egolint/rust-semver.json")
                .exists()
        );
    }
}
#[test]
#[ignore = "requires separately provisioned SHA-pinned cargo-semver-checks0.52.0 in PATH"]
fn actual_provider_breaking_nonbreaking_major_and_failure_controls() {
    for (name, exit, expected) in [
        ("nonbreaking", 0, "passed"),
        ("breaking", 1, "findings"),
        ("major", 0, "passed"),
    ] {
        let root = consumer(name);
        let mut input = descriptor(root.path(), name);
        let output = cli(root.path(), &[]);
        assert_eq!(
            output.status.code(),
            Some(exit),
            "{name}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(state(root.path()), expected);
        let run: Value = serde_json::from_slice(
            &std::fs::read(root.path().join(".reports/egolint/run.json")).unwrap(),
        )
        .unwrap();
        if name == "breaking" {
            let finding = run["findings"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["rule"]["tool_id"] == "CARGO_SEMVER_CHECKS")
                .unwrap();
            assert_eq!(finding["rule"]["rule_id"], "function_missing");
            assert!(finding["location"].is_null());
            let sarif = std::fs::read_to_string(root.path().join(".reports/egolint/egolint.sarif"))
                .unwrap();
            assert!(sarif.contains("function_missing"));
            assert!(sarif.contains("rust-semver.json"));
        }
        input.comparisons[0].current.as_mut().unwrap().sha256 = "0".repeat(64);
        save(root.path(), &input);
        assert_eq!(
            cli(root.path(), &["--enforcement", "observe"])
                .status
                .code(),
            Some(3)
        );
        assert_eq!(state(root.path()), "artifact_hash_mismatch");
    }
    let root = consumer("prerelease");
    descriptor(root.path(), "prerelease");
    assert_eq!(cli(root.path(), &[]).status.code(), Some(3));
    assert_eq!(state(root.path()), "prerelease_or_version_unsupported");
}

#[test]
#[ignore = "requires separately provisioned SHA-pinned cargo-semver-checks0.52.0 in PATH"]
#[allow(clippy::too_many_lines)] // One stateful public-CLI baseline/adoption transition.
fn actual_provider_adoption_preserves_findings_and_ratchets_new_api_debt() {
    let root = consumer("breaking");
    let mut input = descriptor(root.path(), "breaking");
    let tracked_tree = git(root.path(), &["write-tree"]);
    let source_bytes = std::fs::read(root.path().join("src/lib.rs")).unwrap();
    let read_run = || -> Value {
        serde_json::from_slice(
            &std::fs::read(root.path().join(".reports/egolint/run.json")).unwrap(),
        )
        .unwrap()
    };
    let semver_tool = |run: &Value| {
        run["tool_results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["tool_id"] == "CARGO_SEMVER_CHECKS")
            .unwrap()
            .clone()
    };
    let semver_changes = |run: &Value| -> Vec<Value> {
        run["enforcement"]["changes"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|change| change["finding"]["tool_id"] == "CARGO_SEMVER_CHECKS")
            .cloned()
            .collect()
    };
    for (mode, exit) in [("observe", 0), ("enforce", 1)] {
        let output = cli(root.path(), &["--enforcement", mode]);
        assert_eq!(
            output.status.code(),
            Some(exit),
            "{mode}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let run = read_run();
        assert_eq!(run["status"], "findings");
        assert_eq!(run["completeness"], "normalized");
        assert_eq!(semver_tool(&run)["status"], "failed_findings");
        assert_eq!(state(root.path()), "findings");
    }
    assert_eq!(
        cli(
            root.path(),
            &["--enforcement", "manual", "--invocation", "push"]
        )
        .status
        .code(),
        Some(0)
    );
    let skipped = read_run();
    assert_eq!(skipped["enforcement"]["execution_skipped"], true);
    assert!(
        skipped["tool_results"]
            .as_array()
            .unwrap()
            .iter()
            .all(|tool| tool["tool_id"] != "CARGO_SEMVER_CHECKS")
    );
    assert!(
        !root
            .path()
            .join(".reports/egolint/rust-semver.json")
            .exists()
    );

    // Keep real Git available while withholding the provider. This is a missing
    // prerequisite control, not a provider command double or provider proof.
    let git_only = tempfile::tempdir().unwrap();
    let git_executable = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|directory| directory.join("git"))
        .find(|path| path.is_file())
        .unwrap();
    std::fs::copy(git_executable, git_only.path().join("git")).unwrap();
    let output = cli_command(root.path(), &["--enforcement", "observe"])
        .env("PATH", git_only.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(3));
    let failed = read_run();
    assert_eq!(failed["status"], "execution_error");
    assert_eq!(failed["completeness"], "partial");
    assert_eq!(semver_tool(&failed)["status"], "execution_error");
    assert_eq!(state(root.path()), "provider_missing");

    // Produce the adoption baseline through the public CLI so its producing
    // executable identity is the same as the subsequent Ratchet runs.
    assert_eq!(
        cli(root.path(), &["--enforcement", "observe"])
            .status
            .code(),
        Some(0)
    );
    let output = Command::new(env!("CARGO_BIN_EXE_egolint"))
        .arg("--workspace")
        .arg(root.path())
        .args([
            "baseline",
            "--report",
            ".reports/egolint/run.json",
            "--output",
            "evidence/debt-baseline.json",
            "--repository",
            "egohygiene/semver-review",
            "--evaluation-date",
            "2026-12-07",
            "--expires-on",
            "2027-03-07",
            "--reviewed-by",
            "independent-mode-review",
            "--review-reference",
            "https://github.com/egohygiene/egolint/issues/39",
        ])
        .env_remove("CI")
        .env_remove("GITHUB_EVENT_NAME")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let baseline_sha = format!(
        "{:x}",
        Sha256::digest(std::fs::read(root.path().join("evidence/debt-baseline.json")).unwrap())
    );
    write(
        root.path(),
        "evidence/ratchet.toml",
        format!(
            "config-version = 1\n[enforcement]\nmode = \"ratchet\"\nrepository = \"egohygiene/semver-review\"\nbaseline = \"evidence/debt-baseline.json\"\nbaseline-sha256 = \"{baseline_sha}\"\n"
        ),
    );
    let ratchet_args = [
        "--config",
        "evidence/ratchet.toml",
        "--evaluation-date",
        "2026-12-07",
    ];
    assert_eq!(cli(root.path(), &ratchet_args).status.code(), Some(0));
    let unchanged = read_run();
    assert_eq!(unchanged["status"], "findings");
    assert_eq!(semver_tool(&unchanged)["status"], "failed_findings");
    assert_eq!(unchanged["enforcement"]["baseline_status"], "valid");
    let changes = semver_changes(&unchanged);
    assert!(!changes.is_empty());
    assert!(
        changes
            .iter()
            .all(|change| change["state"] == "unchanged" && change["blocking"] == false)
    );

    // A new commit with identical source is fresh evidence, not a policy change.
    let old_commit = git(root.path(), &["rev-parse", "HEAD"]);
    commit(root.path());
    let new_commit = git(root.path(), &["rev-parse", "HEAD"]);
    assert_ne!(old_commit, new_commit);
    input.comparisons[0].current.as_mut().unwrap().source_commit = new_commit;
    save(root.path(), &input);
    assert_eq!(cli(root.path(), &ratchet_args).status.code(), Some(0));
    let fresh = read_run();
    assert_eq!(fresh["enforcement"]["baseline_status"], "valid");
    assert_eq!(fresh["policy_sha256"], unchanged["policy_sha256"]);
    assert_eq!(semver_changes(&fresh), changes);
    assert_eq!(git(root.path(), &["write-tree"]), tracked_tree);
    assert_eq!(
        std::fs::read(root.path().join("src/lib.rs")).unwrap(),
        source_bytes
    );
    assert!(git(root.path(), &["status", "--porcelain"]).is_empty());

    // This separately generated, real rustdoc fixture removes one additional API.
    write(
        root.path(),
        "src/lib.rs",
        std::fs::read(fixture("worsened").join("lib.rs.fixture")).unwrap(),
    );
    commit(root.path());
    input = descriptor(root.path(), "worsened");
    let worsened_tree = git(root.path(), &["write-tree"]);
    assert_eq!(cli(root.path(), &ratchet_args).status.code(), Some(1));
    let worsened = read_run();
    assert_eq!(worsened["enforcement"]["baseline_status"], "valid");
    assert_eq!(worsened["policy_sha256"], unchanged["policy_sha256"]);
    let changes = semver_changes(&worsened);
    assert!(
        changes
            .iter()
            .any(|change| change["state"] == "unchanged" && change["blocking"] == false)
    );
    assert!(
        changes
            .iter()
            .any(|change| change["state"] == "new" && change["blocking"] == true)
    );

    // Baseline provenance is reviewed policy. Identical artifact bytes with a
    // different declared baseline commit cannot reuse the previous approval.
    input.comparisons[0]
        .baseline
        .as_mut()
        .unwrap()
        .source_commit = "2".repeat(40);
    save(root.path(), &input);
    assert_eq!(cli(root.path(), &ratchet_args).status.code(), Some(3));
    let incompatible = read_run();
    assert_eq!(incompatible["status"], "findings");
    assert_eq!(incompatible["completeness"], "normalized");
    assert_eq!(
        incompatible["enforcement"]["baseline_status"],
        "incompatible"
    );
    assert_ne!(incompatible["policy_sha256"], unchanged["policy_sha256"]);
    assert_eq!(git(root.path(), &["write-tree"]), worsened_tree);
    assert!(git(root.path(), &["status", "--porcelain"]).is_empty());
}

#[test]
fn reserved_nested_artifacts_are_rejected_before_output_invalidation() {
    let root = consumer("nonbreaking");
    let mut input = descriptor(root.path(), "nonbreaking");
    for path in [
        ".reports/egolint/run.json",
        "evidence/../.reports/egolint/run.json",
    ] {
        write(
            root.path(),
            ".reports/egolint/run.json",
            b"selected-artifact-sentinel",
        );
        input.comparisons[0].baseline.as_mut().unwrap().rustdoc = path.into();
        save(root.path(), &input);
        assert_eq!(cli(root.path(), &[]).status.code(), Some(2));
        assert_eq!(
            std::fs::read(root.path().join(".reports/egolint/run.json")).unwrap(),
            b"selected-artifact-sentinel"
        );
    }
}

#[test]
fn renamed_incompatible_nonincreasing_and_dirty_comparisons_are_unavailable() {
    let root = consumer("nonbreaking");
    let input = descriptor(root.path(), "nonbreaking");
    for (field, expected) in [
        ("rename", "renamed_package_unsupported"),
        ("features", "incompatible_artifact_tuple"),
        ("toolchain", "unsupported_rustdoc_toolchain"),
        ("version", "version_not_increased"),
    ] {
        let mut changed = input.clone();
        match field {
            "rename" => {
                changed.comparisons[0].baseline.as_mut().unwrap().package =
                    "old_package".to_owned();
            }
            "features" => {
                changed.comparisons[0].baseline.as_mut().unwrap().features =
                    vec!["extra".to_owned()];
            }
            "toolchain" => {
                changed.comparisons[0].baseline.as_mut().unwrap().rustc = "1.99.1".to_owned();
                changed.comparisons[0].current.as_mut().unwrap().rustc = "1.99.1".to_owned();
            }
            "version" => {
                changed.comparisons[0].baseline.as_mut().unwrap().version = "1.0.1".to_owned();
            }
            _ => unreachable!(),
        }
        save(root.path(), &changed);
        assert_eq!(
            cli(root.path(), &["--enforcement", "observe"])
                .status
                .code(),
            Some(3)
        );
        assert_eq!(state(root.path()), expected);
    }
    save(root.path(), &input);
    write(root.path(), "src/lib.rs", "pub fn changed() {}\n");
    assert_eq!(cli(root.path(), &[]).status.code(), Some(3));
    assert_eq!(state(root.path()), "current_source_revision_unverified");
}

#[test]
fn virtual_workspace_inheritance_and_registry_library_selection_are_explicit() {
    let root = consumer("nonbreaking");
    std::fs::remove_file(root.path().join("src/lib.rs")).unwrap();
    write(
        root.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\"public\",\"private\",\"app\"]\n[workspace.package]\nversion = \"1.0.1\"\npublish = false\n",
    );
    for (name, publish, source) in [
        ("public", "publish = [\"organization\"]", "lib"),
        ("private", "publish.workspace = true", "lib"),
        ("app", "publish = [\"organization\"]", "main"),
    ] {
        write(
            root.path(),
            &format!("{name}/Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion.workspace = true\n{publish}\n"),
        );
        write(
            root.path(),
            &format!("{name}/src/{source}.rs"),
            if source == "main" {
                "fn main() {}\n"
            } else {
                "pub fn api() {}\n"
            },
        );
    }
    commit(root.path());
    let input = ComparisonInput {
        schema_version: 1,
        comparisons: vec![Comparison {
            package: "public".to_owned(),
            manifest: "public/Cargo.toml".into(),
            first_release: true,
            current: None,
            baseline: None,
        }],
    };
    save(root.path(), &input);
    let output = cli(root.path(), &[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(
        &std::fs::read(root.path().join(".reports/egolint/rust-semver.json")).unwrap(),
    )
    .unwrap();
    let states: std::collections::BTreeMap<_, _> = report["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["package"].as_str().unwrap(), p["state"].as_str().unwrap()))
        .collect();
    assert_eq!(states["public"], "first_release_declared");
    assert_eq!(states["private"], "private_or_unpublished");
    assert_eq!(states["app"], "binary_or_no_library");
}

#[test]
#[ignore = "requires separately provisioned SHA-pinned cargo-semver-checks0.52.0 in PATH"]
fn actual_provider_supports_explicit_library_name_independent_of_package_name() {
    let root = consumer("nonbreaking");
    write(
        root.path(),
        "Cargo.toml",
        "[package]\nname = \"published-name\"\nversion = \"1.0.1\"\n[lib]\nname = \"semver_fixture\"\n",
    );
    commit(root.path());
    let mut input = descriptor(root.path(), "nonbreaking");
    input.comparisons[0].package = "published-name".to_owned();
    input.comparisons[0].baseline.as_mut().unwrap().package = "published-name".to_owned();
    input.comparisons[0].current.as_mut().unwrap().package = "published-name".to_owned();
    save(root.path(), &input);
    assert_eq!(cli(root.path(), &[]).status.code(), Some(0));
    assert_eq!(state(root.path()), "passed");
}

#[test]
#[ignore = "requires separately provisioned SHA-pinned cargo-semver-checks0.52.0 in PATH"]
fn actual_provider_api_only_lint_creates_fresh_reports_without_machete() {
    let root = consumer("breaking");
    let mut disabled: Vec<_> = egolint::capabilities::CapabilityRegistry::built_in()
        .unwrap()
        .capabilities
        .into_iter()
        .filter(|tool| tool.provider == "megalinter")
        .map(|tool| tool.id)
        .collect();
    disabled.push("CARGO_MACHETE".to_owned());
    write(
        root.path(),
        "config.toml",
        format!("config-version = 1\n[capabilities]\ndisable = {disabled:?}\n"),
    );
    commit(root.path());
    descriptor(root.path(), "breaking");
    let report_directory = root.path().join(".reports/egolint");
    assert!(!report_directory.exists());
    let tracked_tree = git(root.path(), &["write-tree"]);
    let tracked_bytes: Vec<_> = ["Cargo.toml", "src/lib.rs", ".gitignore", "config.toml"]
        .into_iter()
        .map(|path| (path, std::fs::read(root.path().join(path)).unwrap()))
        .collect();

    // Engine tools and Machete are explicitly disabled; native policy remains.
    // No command double supplies findings: the SHA-pinned real provider runs.
    let output = Command::new(env!("CARGO_BIN_EXE_egolint"))
        .arg("--workspace")
        .arg(root.path())
        .args([
            "--config",
            "config.toml",
            "lint",
            "--profile",
            "holistic",
            "--cargo-semver-checks",
            "evidence/comparison.json",
        ])
        .env_remove("CI")
        .env_remove("GITHUB_EVENT_NAME")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(state(root.path()), "findings");
    let run: Value =
        serde_json::from_slice(&std::fs::read(report_directory.join("run.json")).unwrap()).unwrap();
    assert_eq!(run["status"], "findings");
    assert_eq!(run["completeness"], "normalized");
    let tools = run["tool_results"].as_array().unwrap();
    let semver = tools
        .iter()
        .find(|tool| tool["tool_id"] == "CARGO_SEMVER_CHECKS")
        .unwrap();
    assert_eq!(semver["status"], "failed_findings");
    assert!(tools.iter().all(|tool| tool["tool_id"] != "CARGO_MACHETE"));
    assert!(!report_directory.join("cargo-machete.json").exists());
    assert!(!report_directory.join("mega-linter-adapter.log").exists());
    let focused_bytes = std::fs::read(report_directory.join("rust-semver.json")).unwrap();
    let focused_sha = format!("{:x}", Sha256::digest(focused_bytes));
    assert!(
        semver["evidence"]
            .as_array()
            .unwrap()
            .iter()
            .any(|evidence| {
                evidence["path"] == ".reports/egolint/rust-semver.json"
                    && evidence["sha256"] == focused_sha
            })
    );
    let sarif = std::fs::read_to_string(report_directory.join("egolint.sarif")).unwrap();
    assert!(sarif.contains("function_missing"));
    assert!(sarif.contains("rust-semver.json"));
    assert_eq!(git(root.path(), &["write-tree"]), tracked_tree);
    for (path, bytes) in tracked_bytes {
        assert_eq!(std::fs::read(root.path().join(path)).unwrap(), bytes);
    }
    assert!(git(root.path(), &["status", "--porcelain"]).is_empty());
}
