// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

//! Actual shared metadata-discovery regression; no provider or consumer command executes.
#![cfg(unix)]

use serde_json::Value;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

fn consumer() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("src")).unwrap();
    std::fs::write(
        root.path().join("Cargo.toml"),
        "[package]\nname='example'\nversion='1.0.0'\n",
    )
    .unwrap();
    std::fs::write(root.path().join("src/lib.rs"), "pub fn example() {}\n").unwrap();
    assert!(
        Command::new("git")
            .args(["init", "--quiet"])
            .arg(root.path())
            .status()
            .unwrap()
            .success()
    );
    root
}
fn cli(workspace: &Path, arguments: &[&str], _path: Option<&Path>) -> Output {
    Command::new(env!("CARGO_BIN_EXE_egolint"))
        .env("CI", "true")
        .arg("--workspace")
        .arg(workspace)
        .args(arguments)
        .output()
        .unwrap()
}
fn read(workspace: &Path, name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(workspace.join(".reports/egolint").join(name)).unwrap())
        .unwrap()
}
fn fingerprint(root: &Path) -> Vec<(String, Vec<u8>)> {
    let mut result = Vec::new();
    for name in ["Cargo.toml", "src/lib.rs"] {
        result.push((name.to_owned(), std::fs::read(root.join(name)).unwrap()));
    }
    result
}

#[cfg(unix)]
#[test]
fn git_metadata_observation_never_executes_consumer_fsmonitor_or_clean_filters() {
    use std::os::unix::fs::PermissionsExt;
    let root = consumer();
    let scripts = tempfile::tempdir().unwrap();
    let monitor = scripts.path().join("monitor");
    let marker = scripts.path().join("monitor.marker");
    std::fs::write(
        &monitor,
        "#!/bin/sh\nprintf marker > \"$0.marker\"\nprintf 'token\\000'\n",
    )
    .unwrap();
    std::fs::set_permissions(&monitor, std::fs::Permissions::from_mode(0o755)).unwrap();
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .arg("-C")
            .arg(root.path())
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        output
    };
    git(&["add", "--all"]);
    git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@invalid.example",
        "-c",
        "core.hooksPath=/dev/null",
        "commit",
        "--no-gpg-sign",
        "--quiet",
        "-m",
        "fixture",
    ]);
    git(&["config", "core.fsmonitor", monitor.to_str().unwrap()]);
    git(&["ls-files", "--cached", "--others", "--exclude-standard"]);
    assert!(
        marker.exists(),
        "positive control must execute the unsafe Git hook"
    );
    std::fs::remove_file(&marker).unwrap();
    let source = fingerprint(root.path());
    let index = std::fs::read(root.path().join(".git/index")).unwrap();
    let output = cli(root.path(), &["validate", "--profile", "fast"], None);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(!marker.exists());
    assert_eq!(fingerprint(root.path()), source);
    assert_eq!(
        std::fs::read(root.path().join(".git/index")).unwrap(),
        index
    );

    git(&["config", "--unset", "core.fsmonitor"]);
    let filter = scripts.path().join("filter");
    let filter_marker = scripts.path().join("filter.marker");
    std::fs::write(&filter, "#!/bin/sh\nprintf marker > \"$0.marker\"\ncat\n").unwrap();
    std::fs::set_permissions(&filter, std::fs::Permissions::from_mode(0o755)).unwrap();
    git(&["config", "filter.unsafe.clean", filter.to_str().unwrap()]);
    std::fs::write(
        root.path().join(".gitattributes"),
        "src/lib.rs filter=unsafe\n",
    )
    .unwrap();
    let mut changed = std::fs::read(root.path().join("src/lib.rs")).unwrap();
    changed[0] = b' ';
    std::fs::write(root.path().join("src/lib.rs"), changed).unwrap();
    git(&["status", "--porcelain"]);
    assert!(
        filter_marker.exists(),
        "positive control must exercise filter.clean"
    );
    std::fs::remove_file(&filter_marker).unwrap();
    let index = std::fs::read(root.path().join(".git/index")).unwrap();
    let output = cli(root.path(), &["validate", "--profile", "fast"], None);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(!filter_marker.exists());
    assert_eq!(
        std::fs::read(root.path().join(".git/index")).unwrap(),
        index
    );
    assert!(read(root.path(), "run.json")["source"].is_null());
}
