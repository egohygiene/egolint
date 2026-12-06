// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

#![cfg(unix)]

use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn git(workspace: &Path, arguments: &[&str]) -> Output {
    let output = Command::new("git")
        .arg("-C")
        .arg(workspace)
        .args(arguments)
        .output()
        .expect("Git execution");
    assert!(
        output.status.success(),
        "git {arguments:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn output_value<'a>(stdout: &'a str, prefix: &str) -> &'a str {
    stdout
        .lines()
        .find_map(|line| line.strip_prefix(prefix))
        .unwrap_or_else(|| panic!("missing {prefix:?} in {stdout}"))
}

#[test]
// The end-to-end trust-boundary regression is intentionally kept as one linear scenario.
#[allow(clippy::too_many_lines)]
fn cli_fix_preview_and_reviewed_apply_never_copy_live_or_report_data() {
    let temporary = tempfile::tempdir().expect("temporary root");
    let workspace = temporary.path().join("workspace");
    let fake_bin = temporary.path().join("bin");
    let fake_home = temporary.path().join("home");
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::create_dir_all(&fake_bin).expect("fake bin");
    std::fs::create_dir_all(&fake_home).expect("fake home");
    std::fs::write(workspace.join(".gitignore"), ".env\n.reports/\n").expect("gitignore");
    std::fs::write(workspace.join("example.txt"), "before\n").expect("tracked file");
    git(&workspace, &["init", "--quiet"]);
    git(&workspace, &["add", "--all", "--"]);
    git(
        &workspace,
        &[
            "-c",
            "user.name=Egolint Test",
            "-c",
            "user.email=egolint@invalid.example",
            "commit",
            "--quiet",
            "--no-gpg-sign",
            "--message",
            "Fixture",
        ],
    );
    std::fs::write(workspace.join(".env"), "IGNORED_SECRET=never-copy\n").expect("ignored secret");

    let fake_docker = fake_bin.join("docker");
    std::fs::write(
        &fake_docker,
        r#"#!/usr/bin/env bash
set -o errexit
set -o nounset
set -o pipefail
candidate=""
while [[ $# -gt 0 ]]; do
  if [[ $1 == "--mount" ]]; then
    shift
    specification="$1"
    if [[ ${specification} == *"target=/tmp/lint" && ${specification} != *"target=/tmp/lint/.reports/egolint"* ]]; then
      candidate="${specification#*source=}"
      candidate="${candidate%%,target=*}"
    fi
  fi
  shift
done
test -n "${candidate}"
printf 'after\n' >"${candidate}/example.txt"
mkdir -p "${candidate}/.reports/untrusted"
printf 'PRIVATE-RAW-REPORT\n' >"${candidate}/.reports/untrusted/raw.log"
"#,
    )
    .expect("fake Docker");
    std::fs::set_permissions(&fake_docker, std::fs::Permissions::from_mode(0o755))
        .expect("fake Docker mode");
    let test_path = std::env::join_paths(std::iter::once(fake_bin.clone()).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
    ))
    .expect("test PATH");
    let binary = env!("CARGO_BIN_EXE_egolint");
    let preview = Command::new(binary)
        .env("PATH", &test_path)
        .env("HOME", &fake_home)
        .env("CI", "true")
        .args([
            OsStr::new("--workspace"),
            workspace.as_os_str(),
            OsStr::new("fix"),
            OsStr::new("--profile"),
            OsStr::new("holistic"),
            OsStr::new("--runtime"),
            OsStr::new("docker"),
            OsStr::new("--image"),
            OsStr::new("egolint-full:test"),
            OsStr::new("--pull-policy"),
            OsStr::new("never"),
            OsStr::new("--network"),
            OsStr::new("none"),
            OsStr::new("--enable-linter"),
            OsStr::new("PYTHON_RUFF"),
        ])
        .output()
        .expect("fix preview");
    assert!(
        preview.status.success(),
        "preview failed: {}",
        String::from_utf8_lossy(&preview.stderr)
    );
    let stdout = String::from_utf8(preview.stdout).expect("preview stdout");
    let patch_sha256 = output_value(&stdout, "Patch SHA-256: ");
    let base_commit = output_value(&stdout, "Base commit: ");
    let post_tree = output_value(&stdout, "Expected post-tree: ");
    let patch_contents =
        std::fs::read_to_string(workspace.join(".reports/egolint/fixes.patch")).expect("fix patch");
    assert!(patch_contents.contains("+after"));
    assert!(!patch_contents.contains("IGNORED_SECRET"));
    assert!(!patch_contents.contains("PRIVATE-RAW-REPORT"));
    assert!(!patch_contents.contains(".reports/"));
    assert_eq!(
        std::fs::read_to_string(workspace.join("example.txt")).expect("original file"),
        "before\n"
    );

    let apply = Command::new(binary)
        .env("PATH", &test_path)
        .env("HOME", &fake_home)
        .env("CI", "true")
        .args([
            OsStr::new("--workspace"),
            workspace.as_os_str(),
            OsStr::new("apply-fix"),
            OsStr::new("--patch-sha256"),
            OsStr::new(patch_sha256),
            OsStr::new("--base-commit"),
            OsStr::new(base_commit),
            OsStr::new("--post-tree"),
            OsStr::new(post_tree),
        ])
        .output()
        .expect("reviewed apply");
    assert!(
        apply.status.success(),
        "apply failed: {}",
        String::from_utf8_lossy(&apply.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("example.txt")).expect("applied file"),
        "after\n"
    );
    assert_eq!(
        String::from_utf8(git(&workspace, &["diff", "--cached", "--name-only"]).stdout)
            .expect("staged path"),
        "example.txt\n"
    );
}

struct PreviewFixture {
    _root: tempfile::TempDir,
    workspace: PathBuf,
    home: PathBuf,
    bin: PathBuf,
    marker: PathBuf,
}

impl PreviewFixture {
    fn new() -> Self {
        let root = tempfile::tempdir().expect("fixture root");
        let workspace = root.path().join("workspace");
        let home = root.path().join("home");
        let bin = root.path().join("bin");
        let marker = root.path().join("runtime-called");
        for path in [&workspace, &home, &bin] {
            std::fs::create_dir(path).expect("fixture directory");
        }
        write(&workspace, ".gitignore", ".env\n.reports/\n");
        write(&workspace, "example.txt", "before\n");
        git(&workspace, &["init", "--quiet"]);
        git(&workspace, &["config", "core.autocrlf", "false"]);
        git(&workspace, &["config", "core.filemode", "true"]);
        write(&bin, "docker", PREVIEW_RUNTIME);
        std::fs::set_permissions(bin.join("docker"), std::fs::Permissions::from_mode(0o755))
            .expect("runtime executable");
        Self {
            _root: root,
            workspace,
            home,
            bin,
            marker,
        }
    }

    fn commit(&self) {
        git(&self.workspace, &["add", "--all", "--"]);
        self.commit_index();
    }

    fn commit_index(&self) {
        git(
            &self.workspace,
            &[
                "-c",
                "user.name=Egolint Test",
                "-c",
                "user.email=egolint@invalid.example",
                "commit",
                "--quiet",
                "--no-gpg-sign",
                "--message",
                "Fixture",
            ],
        );
    }

    fn command(&self) -> Command {
        let path = std::env::join_paths(std::iter::once(self.bin.clone()).chain(
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
        ))
        .expect("fixture PATH");
        let mut command = Command::new(env!("CARGO_BIN_EXE_egolint"));
        command
            .env_clear()
            .env("PATH", path)
            .env("HOME", &self.home)
            .env("CI", "true")
            .env("EGOLINT_FIX_TEST_MARKER", &self.marker)
            .env(
                "EGOLINT_FIX_TEST_CONFIG",
                "/opt/egolint/profiles/holistic.yml",
            )
            .env("EGOLINT_FIX_TEST_EXECUTABLE", "")
            .env("EGOLINT_FIX_TEST_INHERITED", "")
            .env(
                "EGOLINT_FIX_TEST_TREE",
                String::from_utf8(git(&self.workspace, &["rev-parse", "HEAD^{tree}"]).stdout)
                    .expect("base tree")
                    .trim(),
            )
            .arg("--workspace")
            .arg(&self.workspace)
            .args([
                "fix",
                "--profile",
                "holistic",
                "--runtime",
                "docker",
                "--image",
                "egolint-full:test",
                "--pull-policy",
                "never",
                "--network",
                "none",
                "--enable-linter",
                "PYTHON_RUFF",
            ]);
        command
    }
}

const PREVIEW_RUNTIME: &str = r#"#!/usr/bin/env bash
set -o errexit
set -o nounset
set -o pipefail
candidate=""
configuration=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --mount)
      shift
      if [[ $1 == *"target=/tmp/lint" ]]; then
        candidate="${1#*source=}"
        candidate="${candidate%%,target=*}"
      fi
      ;;
    --env)
      shift
      if [[ $1 == MEGALINTER_CONFIG=* ]]; then configuration="${1#*=}"; fi
      ;;
  esac
  shift
done
test -n "${candidate}"
test "${configuration}" = "${EGOLINT_FIX_TEST_CONFIG}"
test "$(git -C "${candidate}" write-tree)" = "${EGOLINT_FIX_TEST_TREE}"
test ! -e "${candidate}/.env"
if [[ -n ${EGOLINT_FIX_TEST_EXECUTABLE} ]]; then
  test -x "${candidate}/${EGOLINT_FIX_TEST_EXECUTABLE}"
  mode="$(git -C "${candidate}" ls-files --stage -- "${EGOLINT_FIX_TEST_EXECUTABLE}")"
  test "${mode:0:6}" = "100755"
fi
if [[ -n ${EGOLINT_FIX_TEST_INHERITED} ]]; then
  test -f "${candidate}/${EGOLINT_FIX_TEST_INHERITED}"
fi
printf 'called\n' >"${EGOLINT_FIX_TEST_MARKER}"
printf 'after\n' >"${candidate}/example.txt"
"#;

fn write(root: &Path, path: &str, content: &str) {
    let target = root.join(path);
    std::fs::create_dir_all(target.parent().expect("fixture file parent"))
        .expect("fixture file directory");
    std::fs::write(target, content).expect("fixture file");
}

fn assert_unchanged(fixture: &PreviewFixture, index: &[u8], entries: &[u8]) {
    assert_eq!(
        std::fs::read(fixture.workspace.join(".git/index")).expect("original index"),
        index
    );
    assert_eq!(
        git(&fixture.workspace, &["ls-files", "--stage", "-z"]).stdout,
        entries
    );
    assert_eq!(
        std::fs::read_to_string(fixture.workspace.join("example.txt")).unwrap(),
        "before\n"
    );
    git(
        &fixture.workspace,
        &[
            "diff",
            "--exit-code",
            "--no-ext-diff",
            "--no-textconv",
            "--",
        ],
    );
}

#[test]
fn cli_fix_preserves_relative_custom_config_and_tracked_executable_modes() {
    for custom in [false, true] {
        for executable in ["", "tool.sh", "scripts/nested/tool.sh", "-tool.sh"] {
            let fixture = PreviewFixture::new();
            if custom {
                write(
                    &fixture.workspace,
                    "config/override.yml",
                    "EXTENDS: policy.yml\n",
                );
                write(
                    &fixture.workspace,
                    "policy.yml",
                    "VALIDATE_ALL_CODEBASE: true\n",
                );
                write(
                    &fixture.workspace,
                    "egolint.toml",
                    "config-version = 1\nmegalinter-config = \"config/override.yml\"\n",
                );
            }
            if !executable.is_empty() {
                write(&fixture.workspace, executable, "#!/bin/sh\nexit 0\n");
                std::fs::set_permissions(
                    fixture.workspace.join(executable),
                    std::fs::Permissions::from_mode(0o755),
                )
                .expect("consumer executable");
            }
            fixture.commit();
            write(&fixture.workspace, ".env", "IGNORED_SECRET=never-copy\n");
            let index = std::fs::read(fixture.workspace.join(".git/index")).expect("base index");
            let entries = git(&fixture.workspace, &["ls-files", "--stage", "-z"]).stdout;
            let mut command = fixture.command();
            command.env("EGOLINT_FIX_TEST_EXECUTABLE", executable);
            if custom {
                command
                    .env("EGOLINT_FIX_TEST_CONFIG", "/tmp/lint/config/override.yml")
                    .env("EGOLINT_FIX_TEST_INHERITED", "policy.yml");
            }
            let result = command.output().expect("actual fix CLI");
            assert!(
                result.status.success(),
                "custom={custom} executable={executable:?}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            assert!(fixture.marker.is_file(), "runtime must be reached");
            let patch =
                std::fs::read_to_string(fixture.workspace.join(".reports/egolint/fixes.patch"))
                    .expect("preview patch");
            assert!(
                patch.starts_with("diff --git a/example.txt b/example.txt\n"),
                "{patch}"
            );
            assert_eq!(
                patch.matches("diff --git ").count(),
                1,
                "no spurious mode/config changes"
            );
            assert!(patch.contains("+after\n"));
            assert_unchanged(&fixture, &index, &entries);
        }
    }
}

#[test]
fn cli_fix_custom_config_override_is_resolved_in_the_committed_candidate() {
    let fixture = PreviewFixture::new();
    write(&fixture.workspace, "custom.yml", "EXTENDS: inherited.yml\n");
    write(
        &fixture.workspace,
        "inherited.yml",
        "VALIDATE_ALL_CODEBASE: true\n",
    );
    fixture.commit();
    let result = fixture
        .command()
        .args(["--megalinter-config", "custom.yml"])
        .env("EGOLINT_FIX_TEST_CONFIG", "/tmp/lint/custom.yml")
        .env("EGOLINT_FIX_TEST_INHERITED", "inherited.yml")
        .output()
        .expect("custom-config CLI override");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(fixture.marker.is_file());
}

#[test]
fn cli_fix_refuses_escaping_missing_or_uncommitted_policy_before_runtime() {
    for configuration in ["../outside.yml", "missing.yml", "custom.yml"] {
        let fixture = PreviewFixture::new();
        write(&fixture.workspace, "custom.yml", "EXTENDS: ignored.yml\n");
        write(
            &fixture.workspace,
            ".gitignore",
            ".env\n.reports/\nignored.yml\n",
        );
        write(
            fixture.workspace.parent().unwrap(),
            "outside.yml",
            "VALIDATE_ALL_CODEBASE: true\n",
        );
        fixture.commit();
        write(
            &fixture.workspace,
            "ignored.yml",
            "VALIDATE_ALL_CODEBASE: true\n",
        );
        let index = std::fs::read(fixture.workspace.join(".git/index")).unwrap();
        let entries = git(&fixture.workspace, &["ls-files", "--stage", "-z"]).stdout;
        let result = fixture
            .command()
            .args(["--megalinter-config", configuration])
            .output()
            .expect("refused custom configuration");
        assert_eq!(
            result.status.code(),
            Some(2),
            "{configuration}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(!fixture.marker.exists());
        assert!(
            !fixture
                .workspace
                .join(".reports/egolint/fixes.patch")
                .exists()
        );
        assert_unchanged(&fixture, &index, &entries);
    }
}

#[test]
fn cli_fix_retains_symlink_and_gitlink_snapshot_refusals() {
    for gitlink in [false, true] {
        let fixture = PreviewFixture::new();
        if gitlink {
            fixture.commit();
            let commit =
                String::from_utf8(git(&fixture.workspace, &["rev-parse", "HEAD"]).stdout).unwrap();
            git(
                &fixture.workspace,
                &[
                    "update-index",
                    "--add",
                    "--cacheinfo",
                    "160000",
                    commit.trim(),
                    "submodule",
                ],
            );
            std::fs::create_dir(fixture.workspace.join("submodule"))
                .expect("uninitialized gitlink");
            fixture.commit_index();
        } else {
            std::os::unix::fs::symlink("example.txt", fixture.workspace.join("link.txt"))
                .expect("tracked symlink");
            fixture.commit();
        }
        assert!(
            git(&fixture.workspace, &["status", "--porcelain"])
                .stdout
                .is_empty(),
            "hostile fixture must otherwise be clean"
        );
        let index = std::fs::read(fixture.workspace.join(".git/index")).unwrap();
        let entries = git(&fixture.workspace, &["ls-files", "--stage", "-z"]).stdout;
        let result = fixture.command().output().expect("refused snapshot shape");
        assert_eq!(
            result.status.code(),
            Some(2),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            stderr.contains("symlink")
                || stderr.contains("symbolic link")
                || stderr.contains("gitlink"),
            "{stderr}"
        );
        assert!(!fixture.marker.exists());
        assert_unchanged(&fixture, &index, &entries);
    }
}

#[test]
fn cli_fix_retains_exact_base_tree_mismatch_refusal() {
    let fixture = PreviewFixture::new();
    // The original repository disables normalization through local Git data.
    // An immutable copy sees only committed attributes and must refuse the
    // resulting tree mismatch instead of silently changing the reviewed base.
    write(&fixture.workspace, ".gitattributes", "example.txt text\n");
    write(
        &fixture.workspace,
        ".git/info/attributes",
        "example.txt -text\n",
    );
    write(&fixture.workspace, "example.txt", "before\r\n");
    fixture.commit();
    let index = std::fs::read(fixture.workspace.join(".git/index")).unwrap();
    let entries = git(&fixture.workspace, &["ls-files", "--stage", "-z"]).stdout;
    let result = fixture
        .command()
        .output()
        .expect("refused base tree mismatch");
    assert_eq!(
        result.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        String::from_utf8_lossy(&result.stderr)
            .contains("immutable fix snapshot changed the base tree")
    );
    assert!(!fixture.marker.exists());
    assert_eq!(
        std::fs::read(fixture.workspace.join(".git/index")).unwrap(),
        index
    );
    assert_eq!(
        git(&fixture.workspace, &["ls-files", "--stage", "-z"]).stdout,
        entries
    );
    assert_eq!(
        std::fs::read(fixture.workspace.join("example.txt")).unwrap(),
        b"before\r\n"
    );
}
