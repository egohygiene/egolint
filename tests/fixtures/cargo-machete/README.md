<!-- Copyright 2026 Ego Hygiene -->
<!-- SPDX-License-Identifier: MIT -->

# Cargo-machete authored fixtures

These small synthetic manifests qualify the bounded source-analysis contract.
Run the real pinned provider with `--json --skip-target-dir CASE` on disposable
copies. No registry fetch, Cargo build, `--with-metadata`, or `--fix` is needed.
Dependency version strings are declarations; they are not installed dependencies.

| Case | Expected provider exit | Evidence |
| --- | --- | --- |
| used | 0 | Source refers to declared dependency. |
| unused | 1 | Declared dependency lacks a source reference. |
| workspace-inherited | 0 | Member inherits package version and workspace dependency. |
| build-script | 0 | Build dependency is referenced in build.rs; execution marker must remain absent. |
| feature-gated | 0 | Source reference counts even when the feature is not enabled. |
| generated-code | 1 | Known false positive: generated OUT_DIR source is unavailable before build. |
| metadata-ignored | 0 | Provider suppression has exact separate synthetic review evidence. |
| renamed | 0 | Source refers to the dependency alias from manifest metadata. |

The generated-code fixture intentionally cannot compile before its generated
module exists. A clean provider result proves only this static check, not
compilation, dependency safety, or general absence of unused dependencies.
Ignored dependencies require adapter review-evidence validation separately.
