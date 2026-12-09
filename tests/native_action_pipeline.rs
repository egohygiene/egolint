// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

//! Exercise the real Action entrypoint and native executable. Only the Cargo
//! provisioning command is doubled; no container engine is needed or launched.

#![cfg(target_os = "linux")]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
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
fn native_action_rejects_workspace_escape_before_build() {
    let runner = Runner::new();
    for value in ["../home", "safe\nforbidden"] {
        let result = runner.run(Some("validate"), &[("INPUT_WORKSPACE", value)]);
        assert_eq!(result.status.code(), Some(2));
        assert!(!runner.home.join("build-environment").exists());
    }
}
