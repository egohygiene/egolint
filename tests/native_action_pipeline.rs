// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

//! Exercise the real Action entrypoint and native executable. Only the Cargo
//! provisioning command is doubled; no container engine is needed or launched.

#![cfg(target_os = "linux")]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use sha2::{Digest, Sha256};
use tempfile::TempDir;

struct Runner {
    root: TempDir,
    workspace: PathBuf,
    home: PathBuf,
    bin: PathBuf,
}

fn executable(path: &Path, text: &str) {
    std::fs::write(path, text).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

impl Runner {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let workspace = root.path().join("consumer with spaces");
        let home = root.path().join("home");
        let bin = root.path().join("bin");
        for directory in [&workspace, &home, &bin, &root.path().join("runner")] {
            std::fs::create_dir_all(directory).unwrap();
        }
        std::fs::copy(env!("CARGO_BIN_EXE_egolint"), home.join("native-binary")).unwrap();
        executable(
            &bin.join("cargo"),
            r#"#!/usr/bin/env bash
set -euo pipefail
env > "$HOME/build-environment"
pwd > "$HOME/build-cwd"
target=""
while [[ $# -gt 0 ]]; do
  if [[ $1 == --target-dir ]]; then shift; target=$1; fi
  shift
done
test -n "$target"
mkdir -p "$target/release"
cat > "$target/release/egolint" <<'CLI'
#!/usr/bin/env bash
set -euo pipefail
env > "$HOME/run-environment"
printf '%s\n' "$@" > "$HOME/run-arguments"
exec "$HOME/native-binary" "$@"
CLI
chmod 0755 "$target/release/egolint"
"#,
        );
        for name in ["docker", "podman"] {
            executable(
                &bin.join(name),
                "#!/usr/bin/env bash\nprintf 'unexpected engine' > \"$HOME/engine-called\"\nexit 91\n",
            );
        }
        std::fs::write(workspace.join("README.md"), "# Disposable consumer\n").unwrap();
        let status = Command::new("git")
            .args(["init", "--quiet"])
            .arg(&workspace)
            .status()
            .unwrap();
        assert!(status.success());
        Self {
            root,
            workspace,
            home,
            bin,
        }
    }

    fn run(&self, command: Option<&str>, inputs: &[(&str, &str)]) -> Output {
        let mut process = Command::new("bash");
        process
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/github-action.sh"))
            .current_dir(&self.workspace)
            .env_clear()
            .env("PATH", format!("{}:/usr/bin:/bin", self.bin.display()))
            .env("HOME", &self.home)
            .env("GITHUB_ACTION_PATH", env!("CARGO_MANIFEST_DIR"))
            .env("GITHUB_WORKSPACE", &self.workspace)
            .env("GITHUB_OUTPUT", self.root.path().join("outputs"))
            .env("RUNNER_TEMP", self.root.path().join("runner"))
            .env("RUNNER_OS", "Linux")
            .env("INPUT_PROFILE", "fast")
            .env("INPUT_CHANGED_ONLY", "false")
            .env("GITHUB_TOKEN", "authored-noncredential-marker")
            .env("DOCKER_HOST", "must-not-reach-native")
            .env("UNRELATED_SECRET", "authored-noncredential-marker");
        if let Some(value) = command {
            process.env("INPUT_COMMAND", value);
        }
        for (name, value) in inputs {
            process.env(name, value);
        }
        process.output().unwrap()
    }
}

#[test]
fn native_action_runs_without_image_engine_or_inherited_credentials() {
    let runner = Runner::new();
    let readme = std::fs::read(runner.workspace.join("README.md")).unwrap();
    let result = runner.run(Some("validate"), &[]);
    assert_eq!(result.status.code(), Some(0), "{result:?}");
    assert!(!runner.home.join("engine-called").exists());
    for file in ["build-environment", "run-environment"] {
        let environment = std::fs::read_to_string(runner.home.join(file)).unwrap();
        for forbidden in [
            "GITHUB_TOKEN",
            "UNRELATED_SECRET",
            "DOCKER_HOST",
            "authored-noncredential-marker",
        ] {
            assert!(!environment.contains(forbidden), "{file}: {forbidden}");
        }
    }
    assert_eq!(
        std::fs::read_to_string(runner.home.join("build-cwd"))
            .unwrap()
            .trim(),
        env!("CARGO_MANIFEST_DIR")
    );
    let arguments = std::fs::read_to_string(runner.home.join("run-arguments")).unwrap();
    assert!(arguments.lines().any(|line| line == "validate"));
    assert!(
        !arguments
            .lines()
            .any(|line| matches!(line, "lint" | "--image" | "--runtime"))
    );
    let report: Value = serde_json::from_slice(
        &std::fs::read(runner.workspace.join(".reports/egolint/run.json")).unwrap(),
    )
    .unwrap();
    let findings = report["findings"].as_array().unwrap();
    assert!(
        findings
            .iter()
            .all(|finding| finding["severity"] != "error")
    );
    // A new consumer has no release declaration. Preserve its advisory report
    // rather than forcing a not-applicable override to obtain an empty report.
    assert!(
        findings
            .iter()
            .any(|finding| { finding["rule"]["rule_id"] == "EGOLINT_RELEASE_AETHER_DECLARATION" })
    );
    assert!(
        runner
            .workspace
            .join(".reports/egolint/egolint.sarif")
            .is_file()
    );
    let outputs = std::fs::read_to_string(runner.root.path().join("outputs")).unwrap();
    assert!(outputs.contains("exit-code=0"));
    assert!(!outputs.contains("raw-megalinter-"));
    assert_eq!(
        readme,
        std::fs::read(runner.workspace.join("README.md")).unwrap()
    );
}

#[test]
fn native_action_preserves_findings_exit_status_reports_and_index() {
    let runner = Runner::new();
    let source = runner.workspace.join("script.sh");
    std::fs::write(&source, "#!/usr/bin/env bash\nprintf 'fixture\\n'\n").unwrap();
    std::fs::set_permissions(&source, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(
        Command::new("git")
            .arg("-C")
            .arg(&runner.workspace)
            .args(["add", "--", "README.md", "script.sh"])
            .status()
            .unwrap()
            .success()
    );
    let original = std::fs::read(&source).unwrap();
    let index = std::fs::read(runner.workspace.join(".git/index")).unwrap();
    let result = runner.run(Some("validate"), &[]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let report: Value = serde_json::from_slice(
        &std::fs::read(runner.workspace.join(".reports/egolint/run.json")).unwrap(),
    )
    .unwrap();
    assert!(!report["findings"].as_array().unwrap().is_empty());
    assert!(
        std::fs::read_to_string(runner.root.path().join("outputs"))
            .unwrap()
            .contains("exit-code=1")
    );
    assert_eq!(original, std::fs::read(source).unwrap());
    assert_eq!(
        index,
        std::fs::read(runner.workspace.join(".git/index")).unwrap()
    );
    assert!(!runner.home.join("engine-called").exists());
}

#[test]
fn action_refuses_unsupported_commands_and_engine_inputs_before_build() {
    for (command, inputs) in [
        ("fix", vec![]),
        ("validate\ninvalid", vec![]),
        ("validate", vec![("INPUT_IMAGE", "egolint-full:local")]),
        (
            "validate",
            vec![("INPUT_MEGALINTER_CONFIG", ".mega-linter.yml")],
        ),
        ("validate", vec![("INPUT_ALLOW_UNPINNED_IMAGE", "true")]),
        ("validate", vec![("INPUT_NETWORK", "bridge")]),
    ] {
        let runner = Runner::new();
        let result = runner.run(Some(command), &inputs);
        assert_eq!(result.status.code(), Some(2), "{result:?}");
        assert!(!runner.home.join("build-environment").exists());
        assert!(!runner.root.path().join("outputs").exists());
    }
}

#[test]
fn default_engine_action_still_requires_an_explicit_image() {
    let runner = Runner::new();
    let result = runner.run(None, &[]);
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&result.stderr).contains("image' is required"));
    assert!(!runner.home.join("build-environment").exists());
}

#[test]
fn unsupported_profiles_fail_before_cargo_or_report_outputs() {
    for profile in [
        "plausible-but-unknown",
        "FAST",
        "fast/../holistic",
        "private-marker\n::warning::private-marker",
    ] {
        let runner = Runner::new();
        let result = runner.run(Some("validate"), &[("INPUT_PROFILE", profile)]);
        assert_eq!(result.status.code(), Some(2), "{result:?}");
        assert!(!runner.home.join("build-environment").exists());
        assert!(!runner.root.path().join("outputs").exists());
        assert!(!String::from_utf8_lossy(&result.stdout).contains("private-marker"));
        assert!(!String::from_utf8_lossy(&result.stderr).contains("private-marker"));
    }
}

#[test]
fn governed_action_preserves_private_reports_and_emits_only_a_bounded_summary() {
    let runner = Runner::new();
    std::fs::write(runner.workspace.join(".gitignore"), ".reports/\n").unwrap();
    std::fs::write(
        runner.workspace.join("private-marker.json"),
        r#"{"schema":"egolint.claim-selection/v1","claims":[],"projections":[]}"#,
    )
    .unwrap();
    commit_fixture(&runner);
    let index = std::fs::read(runner.workspace.join(".git/index")).unwrap();
    let result = runner.run(
        Some("claims"),
        &[
            ("INPUT_GOVERNED_DECLARATION", "private-marker.json"),
            ("INPUT_GOVERNED_AS_OF", "2026-11-14T00:00:00Z"),
            ("INPUT_GOVERNED_PYTHON", "/usr/bin/python3"),
        ],
    );
    assert_eq!(result.status.code(), Some(0), "{result:?}");
    let target = runner
        .workspace
        .join(".reports/egolint/governed-claims.json");
    let report: Value = serde_json::from_slice(&std::fs::read(&target).unwrap()).unwrap();
    assert_eq!(report["status"], "no-records");
    assert_eq!(report["publication_authorized"], false);
    assert_eq!(report["report_visibility"], "local-only");
    assert_eq!(
        std::fs::metadata(&target).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(!String::from_utf8_lossy(&result.stdout).contains("private-marker"));
    assert!(!String::from_utf8_lossy(&result.stderr).contains("private-marker"));
    assert!(String::from_utf8_lossy(&result.stdout).contains("no-records"));
    let outputs = std::fs::read_to_string(runner.root.path().join("outputs")).unwrap();
    assert!(outputs.contains("governed-report=.reports/egolint/governed-claims.json"));
    assert!(!outputs.contains("run-report="));
    assert!(!outputs.contains("sarif-report="));
    assert_eq!(
        std::fs::read(runner.workspace.join(".git/index")).unwrap(),
        index
    );
    assert!(!runner.home.join("engine-called").exists());
}

#[test]
fn governed_declaration_names_starting_with_a_dash_are_data_and_never_log_content() {
    let runner = Runner::new();
    std::fs::write(
        runner.workspace.join("--private-marker.json"),
        r#"{"schema":"egolint.claim-selection/v1","claims":[],"projections":[]}"#,
    )
    .unwrap();
    let result = runner.run(
        Some("claims"),
        &[
            ("INPUT_GOVERNED_DECLARATION", "--private-marker.json"),
            ("INPUT_GOVERNED_AS_OF", "2026-11-14T00:00:00Z"),
            ("INPUT_GOVERNED_PYTHON", "/usr/bin/python3"),
        ],
    );
    assert_eq!(result.status.code(), Some(0), "{result:?}");
    assert!(!String::from_utf8_lossy(&result.stderr).contains("private-marker"));
    assert!(!String::from_utf8_lossy(&result.stdout).contains("private-marker"));
}

#[test]
fn governed_preflight_refuses_promotion_and_consumer_owned_interpreters_before_building() {
    for mode in ["enforce", "ratchet", "manual"] {
        let runner = Runner::new();
        let result = runner.run(
            Some("diagnosis"),
            &[
                ("INPUT_GOVERNED_DECLARATION", "capability.json"),
                ("INPUT_GOVERNED_AS_OF", "2026-11-14T00:00:00Z"),
                ("INPUT_GOVERNED_PYTHON", "/usr/bin/python3"),
                ("INPUT_ENFORCEMENT", mode),
            ],
        );
        assert_eq!(result.status.code(), Some(2));
        assert!(!runner.home.join("build-environment").exists());
    }
    let runner = Runner::new();
    let python = runner.workspace.join("python");
    std::os::unix::fs::symlink("/usr/bin/python3", &python).unwrap();
    let result = runner.run(
        Some("claims"),
        &[
            ("INPUT_GOVERNED_DECLARATION", "claims.json"),
            ("INPUT_GOVERNED_AS_OF", "2026-11-14T00:00:00Z"),
            ("INPUT_GOVERNED_PYTHON", python.to_str().unwrap()),
        ],
    );
    assert_eq!(result.status.code(), Some(2));
    assert!(!runner.home.join("build-environment").exists());
}

#[test]
fn failed_governed_runtime_cannot_leave_a_prior_successful_private_report() {
    let runner = Runner::new();
    let directory = runner.workspace.join(".reports/egolint");
    std::fs::create_dir_all(&directory).unwrap();
    let target = directory.join("governed-claims.json");
    std::fs::write(&target, r#"{"status":"valid"}"#).unwrap();
    std::fs::write(directory.join("unrelated-private.log"), "retain").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_egolint"))
        .arg("--workspace")
        .arg(&runner.workspace)
        .args([
            "governed",
            "claims",
            "--declaration",
            "claims.json",
            "--as-of",
            "2026-11-14T00:00:00Z",
            "--python",
            "/does-not-exist/python",
            "--write-report",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!target.exists());
    assert_eq!(
        std::fs::read_to_string(directory.join("unrelated-private.log")).unwrap(),
        "retain"
    );
}

#[test]
fn unsafe_governed_boundary_never_advertises_an_old_external_report() {
    let runner = Runner::new();
    let outside = runner.root.path().join("outside");
    std::fs::create_dir_all(outside.join("egolint")).unwrap();
    let old = outside.join("egolint/governed-claims.json");
    std::fs::write(&old, r#"{"status":"valid"}"#).unwrap();
    std::os::unix::fs::symlink(&outside, runner.workspace.join(".reports")).unwrap();
    std::fs::write(
        runner.workspace.join("claims.json"),
        r#"{"schema":"egolint.claim-selection/v1","claims":[],"projections":[]}"#,
    )
    .unwrap();
    let result = runner.run(
        Some("claims"),
        &[
            ("INPUT_GOVERNED_DECLARATION", "claims.json"),
            ("INPUT_GOVERNED_AS_OF", "2026-11-14T00:00:00Z"),
            ("INPUT_GOVERNED_PYTHON", "/usr/bin/python3"),
        ],
    );
    assert!(!result.status.success());
    assert!(
        !std::fs::read_to_string(runner.root.path().join("outputs"))
            .unwrap()
            .contains("governed-report=")
    );
    assert_eq!(
        std::fs::read_to_string(old).unwrap(),
        r#"{"status":"valid"}"#
    );
}

#[test]
fn native_cli_and_action_keep_the_same_findings_modes_source_and_consumer() {
    for (mode, expected) in [("observe", 0), ("enforce", 1), ("manual", 1)] {
        let runner = Runner::new();
        findings_source(&runner);
        std::fs::write(runner.workspace.join(".gitignore"), ".reports/\n").unwrap();
        std::fs::write(
            runner.workspace.join("policy with spaces.toml"),
            include_str!("../examples/egolint.native.toml"),
        )
        .unwrap();
        commit_fixture(&runner);
        let source = std::fs::read(runner.workspace.join("script.sh")).unwrap();
        let index = std::fs::read(runner.workspace.join(".git/index")).unwrap();
        let direct = Command::new(env!("CARGO_BIN_EXE_egolint"))
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &runner.home)
            .env("CI", "true")
            .env("GITHUB_EVENT_NAME", "workflow_dispatch")
            .arg("--workspace")
            .arg(&runner.workspace)
            .args([
                "validate",
                "--profile",
                "fast",
                "--config",
                "policy with spaces.toml",
                "--enforcement",
                mode,
            ])
            .output()
            .unwrap();
        assert_eq!(direct.status.code(), Some(expected), "{direct:?}");
        let canonical = report(&runner);
        assert!(!canonical["findings"].as_array().unwrap().is_empty());
        let wrapped = runner.run(
            Some("validate"),
            &[
                ("INPUT_CONFIG", "policy with spaces.toml"),
                ("INPUT_ENFORCEMENT", mode),
                ("GITHUB_EVENT_NAME", "workflow_dispatch"),
            ],
        );
        assert_eq!(wrapped.status.code(), direct.status.code(), "{wrapped:?}");
        let adapted = report(&runner);
        for field in ["findings", "enforcement", "source", "status"] {
            assert_eq!(canonical[field], adapted[field], "{mode}: {field}");
        }
        assert_eq!(
            source,
            std::fs::read(runner.workspace.join("script.sh")).unwrap()
        );
        assert_eq!(
            index,
            std::fs::read(runner.workspace.join(".git/index")).unwrap()
        );
        assert!(!runner.home.join("engine-called").exists());
    }
}

#[test]
fn native_action_rejects_workspace_escape_before_build() {
    let runner = Runner::new();
    for value in ["../home", "safe\nforbidden"] {
        let result = runner.run(Some("validate"), &[("INPUT_WORKSPACE", value)]);
        assert_eq!(result.status.code(), Some(2));
        assert!(!runner.home.join("build-environment").exists());
    }
}

fn findings_source(runner: &Runner) {
    let source = runner.workspace.join("script.sh");
    std::fs::write(&source, "#!/usr/bin/env bash\nprintf 'fixture\\n'\n").unwrap();
    std::fs::set_permissions(source, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(
        Command::new("git")
            .arg("-C")
            .arg(&runner.workspace)
            .args(["add", "--", "README.md", "script.sh"])
            .status()
            .unwrap()
            .success()
    );
}

fn report(runner: &Runner) -> Value {
    serde_json::from_slice(
        &std::fs::read(runner.workspace.join(".reports/egolint/run.json")).unwrap(),
    )
    .unwrap()
}

#[test]
fn native_action_preserves_configured_mode_and_explicit_override() {
    for (override_mode, expected_code, expected_mode) in
        [("", 0, "observe"), ("enforce", 1, "enforce")]
    {
        let runner = Runner::new();
        findings_source(&runner);
        std::fs::write(
            runner.workspace.join("policy with spaces.toml"),
            "config-version = 1\n[enforcement]\nmode = 'observe'\n",
        )
        .unwrap();
        let result = runner.run(
            Some("validate"),
            &[
                ("INPUT_CONFIG", "policy with spaces.toml"),
                ("INPUT_ENFORCEMENT", override_mode),
                ("GITHUB_EVENT_NAME", "workflow_dispatch"),
            ],
        );
        assert_eq!(result.status.code(), Some(expected_code), "{result:?}");
        let report = report(&runner);
        assert_eq!(report["status"], "findings");
        assert_eq!(report["enforcement"]["mode"], expected_mode);
        assert_eq!(report["enforcement"]["invocation"], "workflow_dispatch");
        assert!(!report["findings"].as_array().unwrap().is_empty());
        assert!(!runner.home.join("engine-called").exists());
    }
}

#[test]
fn native_action_manual_mode_retains_caller_event_without_forwarding_secrets() {
    for (event, invocation, skipped) in [
        ("workflow_dispatch", "workflow_dispatch", false),
        ("pull_request", "pull_request", true),
        ("push", "push", true),
        ("schedule", "schedule", true),
        ("release", "release", true),
        ("unrecognized", "automatic", true),
        ("", "automatic", true),
    ] {
        let runner = Runner::new();
        findings_source(&runner);
        let result = runner.run(
            Some("validate"),
            &[
                ("INPUT_ENFORCEMENT", "manual"),
                ("GITHUB_EVENT_NAME", event),
            ],
        );
        assert_eq!(
            result.status.code(),
            Some(i32::from(!skipped)),
            "{result:?}"
        );
        let report = report(&runner);
        assert_eq!(report["enforcement"]["invocation"], invocation);
        assert_eq!(report["enforcement"]["execution_skipped"], skipped);
        assert_eq!(report["findings"].as_array().unwrap().is_empty(), skipped);
        let environment = std::fs::read_to_string(runner.home.join("run-environment")).unwrap();
        assert!(!environment.contains("GITHUB_TOKEN"));
        assert!(!environment.contains("DOCKER_HOST"));
        if event == "unrecognized" || event.is_empty() {
            assert!(!environment.contains("GITHUB_EVENT_NAME="));
        }
    }
}

#[test]
fn native_action_observe_preserves_configuration_failure() {
    let runner = Runner::new();
    std::fs::write(
        runner.workspace.join("policy.toml"),
        "config-version = 1\nunknown-key = true\n",
    )
    .unwrap();
    let result = runner.run(
        Some("validate"),
        &[
            ("INPUT_CONFIG", "policy.toml"),
            ("INPUT_ENFORCEMENT", "observe"),
            ("GITHUB_EVENT_NAME", "workflow_dispatch"),
        ],
    );
    assert_eq!(result.status.code(), Some(2), "{result:?}");
    assert!(
        std::fs::read_to_string(runner.root.path().join("outputs"))
            .unwrap()
            .contains("exit-code=2")
    );
    assert!(!runner.home.join("engine-called").exists());
}

#[test]
fn action_rejects_invalid_adoption_and_external_config_before_build() {
    for inputs in [
        vec![("INPUT_ENFORCEMENT", "silent")],
        vec![("INPUT_ENFORCEMENT", "observe\nforbidden")],
        vec![("INPUT_CONFIG", "../home/policy.toml")],
        vec![("INPUT_CONFIG", "/outside/policy.toml")],
        vec![("INPUT_CONFIG", "missing.toml")],
        vec![("INPUT_CONFIG", "policy\nforbidden.toml")],
        vec![("INPUT_EVALUATION_DATE", "tomorrow")],
    ] {
        let runner = Runner::new();
        let result = runner.run(Some("validate"), &inputs);
        assert_eq!(result.status.code(), Some(2), "{result:?}");
        assert!(!runner.home.join("build-environment").exists());
    }
    let runner = Runner::new();
    std::fs::write(runner.home.join("policy.toml"), "config-version = 1\n").unwrap();
    std::os::unix::fs::symlink(
        runner.home.join("policy.toml"),
        runner.workspace.join("policy.toml"),
    )
    .unwrap();
    let result = runner.run(Some("validate"), &[("INPUT_CONFIG", "policy.toml")]);
    assert_eq!(result.status.code(), Some(2), "{result:?}");
    assert!(!runner.home.join("build-environment").exists());
}

fn commit_fixture(runner: &Runner) {
    for args in [
        vec!["add", "--all"],
        vec![
            "-c",
            "user.name=Authored fixture",
            "-c",
            "user.email=fixture@example.test",
            "commit",
            "--quiet",
            "--message",
            "Authored fixture",
        ],
    ] {
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(&runner.workspace)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
}

#[test]
fn native_action_ratchet_uses_actual_reviewed_baseline_and_rejects_new_debt() {
    let runner = Runner::new();
    findings_source(&runner);
    let config =
        "config-version = 1\n[enforcement]\nmode = 'observe'\nrepository = 'authored/consumer'\n";
    std::fs::write(runner.workspace.join("policy.toml"), config).unwrap();
    commit_fixture(&runner);
    let inputs = [
        ("INPUT_CONFIG", "policy.toml"),
        ("INPUT_EVALUATION_DATE", "2026-12-09"),
        ("GITHUB_EVENT_NAME", "workflow_dispatch"),
    ];
    let result = runner.run(Some("validate"), &inputs);
    assert_eq!(result.status.code(), Some(0), "{result:?}");
    std::fs::create_dir(runner.workspace.join(".egolint")).unwrap();
    let baseline = Command::new(runner.home.join("native-binary"))
        .current_dir(&runner.workspace)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", &runner.home)
        .env("CI", "true")
        .args([
            "baseline",
            "--report",
            ".reports/egolint/run.json",
            "--output",
            ".egolint/baseline.json",
            "--repository",
            "authored/consumer",
            "--evaluation-date",
            "2026-12-09",
            "--expires-on",
            "2027-01-01",
            "--reviewed-by",
            "fixture-reviewer",
            "--review-reference",
            "authored/consumer#1",
        ])
        .output()
        .unwrap();
    assert!(baseline.status.success(), "{baseline:?}");
    let digest = format!(
        "{:x}",
        Sha256::digest(std::fs::read(runner.workspace.join(".egolint/baseline.json")).unwrap())
    );
    std::fs::write(
        runner.workspace.join("policy.toml"),
        format!("{config}baseline = '.egolint/baseline.json'\nbaseline-sha256 = '{digest}'\n"),
    )
    .unwrap();
    // Report artifacts are outputs, not reviewed source or baseline inputs.
    std::fs::remove_dir_all(runner.workspace.join(".reports")).unwrap();
    commit_fixture(&runner);
    let mut ratchet = inputs.to_vec();
    ratchet.push(("INPUT_ENFORCEMENT", "ratchet"));
    let index = std::fs::read(runner.workspace.join(".git/index")).unwrap();
    let result = runner.run(Some("validate"), &ratchet);
    assert_eq!(result.status.code(), Some(0), "{result:?}");
    assert_eq!(report(&runner)["enforcement"]["mode"], "ratchet");
    assert!(!report(&runner)["findings"].as_array().unwrap().is_empty());
    assert_eq!(
        index,
        std::fs::read(runner.workspace.join(".git/index")).unwrap()
    );
    std::fs::write(
        runner.workspace.join("new.sh"),
        "#!/usr/bin/env bash\nprintf 'new debt\\n'\n",
    )
    .unwrap();
    std::fs::set_permissions(
        runner.workspace.join("new.sh"),
        std::fs::Permissions::from_mode(0o644),
    )
    .unwrap();
    std::fs::remove_dir_all(runner.workspace.join(".reports")).unwrap();
    commit_fixture(&runner);
    let result = runner.run(Some("validate"), &ratchet);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    assert!(
        report(&runner)["enforcement"]["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|change| change["state"] == "new" && change["blocking"] == true)
    );
}
