//! Optional bounded host validation over checksum-pinned governance inputs.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use crate::{EgolintError, Result};
use serde_json::Value;

const INPUTS: &[(&str, &[u8])] = &[
    (
        "scripts/web_runtime.py",
        include_bytes!("../scripts/web_runtime.py"),
    ),
    (
        ".config/web/runtime.v1.schema.json",
        include_bytes!("../.config/web/runtime.v1.schema.json"),
    ),
    (
        "scripts/governed_validation.py",
        include_bytes!("../scripts/governed_validation.py"),
    ),
    (
        ".config/rules/governed-contracts.v1.json",
        include_bytes!("../.config/rules/governed-contracts.v1.json"),
    ),
    (
        "vendor/hygiene/governed/catalog/claim-provenance-policy.json",
        include_bytes!("../vendor/hygiene/governed/catalog/claim-provenance-policy.json"),
    ),
    (
        "vendor/hygiene/governed/schemas/claim-provenance.v1.schema.json",
        include_bytes!("../vendor/hygiene/governed/schemas/claim-provenance.v1.schema.json"),
    ),
    (
        "vendor/hygiene/governed/tools/claims.py",
        include_bytes!("../vendor/hygiene/governed/tools/claims.py"),
    ),
    (
        "vendor/hygiene/governed/catalog/repository-diagnosis-policy.json",
        include_bytes!("../vendor/hygiene/governed/catalog/repository-diagnosis-policy.json"),
    ),
    (
        "vendor/hygiene/governed/schemas/repository-diagnosis-capability.v1.schema.json",
        include_bytes!(
            "../vendor/hygiene/governed/schemas/repository-diagnosis-capability.v1.schema.json"
        ),
    ),
    (
        "vendor/hygiene/governed/tools/diagnosis.py",
        include_bytes!("../vendor/hygiene/governed/tools/diagnosis.py"),
    ),
    (
        "vendor/hygiene/governed/fixtures/claims/compatibility.json",
        include_bytes!("../vendor/hygiene/governed/fixtures/claims/compatibility.json"),
    ),
    (
        "vendor/hygiene/governed/fixtures/claims/stale.json",
        include_bytes!("../vendor/hygiene/governed/fixtures/claims/stale.json"),
    ),
    (
        "vendor/hygiene/governed/fixtures/claims/estimated.json",
        include_bytes!("../vendor/hygiene/governed/fixtures/claims/estimated.json"),
    ),
    (
        "vendor/hygiene/governed/fixtures/claims/benchmark.json",
        include_bytes!("../vendor/hygiene/governed/fixtures/claims/benchmark.json"),
    ),
    (
        "vendor/hygiene/governed/fixtures/claims/blocked.json",
        include_bytes!("../vendor/hygiene/governed/fixtures/claims/blocked.json"),
    ),
    (
        "vendor/hygiene/governed/fixtures/claims/provider-reported.json",
        include_bytes!("../vendor/hygiene/governed/fixtures/claims/provider-reported.json"),
    ),
    (
        "vendor/hygiene/governed/fixtures/repository-diagnosis/public-summary.json",
        include_bytes!(
            "../vendor/hygiene/governed/fixtures/repository-diagnosis/public-summary.json"
        ),
    ),
    (
        "vendor/hygiene/governed/fixtures/repository-diagnosis/private.json",
        include_bytes!("../vendor/hygiene/governed/fixtures/repository-diagnosis/private.json"),
    ),
    (
        "vendor/hygiene/governed/fixtures/repository-diagnosis/opted-out.json",
        include_bytes!("../vendor/hygiene/governed/fixtures/repository-diagnosis/opted-out.json"),
    ),
    (
        "vendor/hygiene/governed/fixtures/repository-diagnosis/public-restricted.json",
        include_bytes!(
            "../vendor/hygiene/governed/fixtures/repository-diagnosis/public-restricted.json"
        ),
    ),
    (
        "vendor/aether/governed/catalog/schemas/aether.diagnosis-record.v1.schema.json",
        include_bytes!(
            "../vendor/aether/governed/catalog/schemas/aether.diagnosis-record.v1.schema.json"
        ),
    ),
    (
        "vendor/aether/governed/library/organization/specs/quality/diagnosis-record.spec.md",
        include_bytes!(
            "../vendor/aether/governed/library/organization/specs/quality/diagnosis-record.spec.md"
        ),
    ),
    (
        "vendor/aether/governed/library/organization/skills/quality/create-diagnosis-record/templates/DIAGNOSIS_RECORD.template.md",
        include_bytes!(
            "../vendor/aether/governed/library/organization/skills/quality/create-diagnosis-record/templates/DIAGNOSIS_RECORD.template.md"
        ),
    ),
];

/// Validate one explicitly selected declaration; repository code is never executed.
///
/// # Errors
/// Rejects unsupported families, unavailable host runtimes, excessive capture and
/// malformed worker output. Raw provider stderr never becomes a public error.
pub fn validate(
    workspace: &Path,
    family: &str,
    declaration: &str,
    as_of: &str,
    source_revision: Option<&str>,
    index: Option<&str>,
    python: &Path,
) -> Result<Value> {
    if !matches!(family, "diagnosis" | "claims") || (family == "claims" && index.is_some()) {
        return Err(EgolintError::Configuration(
            "unsupported governed validation selection".into(),
        ));
    }
    let directory = tempfile::tempdir()
        .map_err(|_| EgolintError::RuntimeExecution("private worker staging unavailable".into()))?;
    stage(directory.path())?;
    let mut command = Command::new(python);
    command
        .arg("-I")
        .arg("-B")
        .arg(directory.path().join("scripts/governed_validation.py"))
        .arg(family)
        .arg("--workspace")
        .arg(workspace)
        .arg(format!("--declaration={declaration}"))
        .arg(format!("--as-of={as_of}"))
        .current_dir(directory.path());
    if let Some(revision) = source_revision {
        command.arg(format!("--source-revision={revision}"));
    }
    if let Some(path) = index {
        command.arg(format!("--index={path}"));
    }
    let captured =
        crate::host_tools::capture(command, Instant::now() + Duration::from_secs(30), 262_144)
            .map_err(|failure| {
                EgolintError::RuntimeUnavailable(format!(
                    "governed host validation unavailable: {failure:?}"
                ))
            })?;
    if !matches!(captured.code, Some(0 | 2)) {
        return Err(EgolintError::RuntimeExecution(
            "governed worker did not return a bounded report".into(),
        ));
    }
    let report: Value = serde_json::from_slice(&captured.stdout).map_err(|_| {
        EgolintError::RuntimeExecution("governed worker returned an invalid report".into())
    })?;
    if report["schema"] != "egolint.governed-report/v1"
        || report["capability"] != family
        || report["rollout"] != "observe"
        || report["publication_authorized"] != false
        || report["report_visibility"] != "local-only"
        || report["structural_pass_is_truth"] != false
        || !matches!(
            report["status"].as_str(),
            Some(
                "valid"
                    | "non-conformant"
                    | "unavailable"
                    | "no-records"
                    | "not-applicable"
                    | "opted-out"
            )
        )
        || (captured.code == Some(2)) != (report["status"] == "unavailable")
    {
        return Err(EgolintError::RuntimeExecution(
            "governed worker report identity differs".into(),
        ));
    }
    Ok(report)
}

/// Prepare only this command's private report; invalidate its prior observation.
///
/// # Errors
/// Refuses unsafe directories, symlinks, non-regular outputs and unavailable filesystems.
pub fn prepare_report(workspace: &Path, family: &str) -> Result<PathBuf> {
    if !matches!(family, "diagnosis" | "claims") {
        return Err(EgolintError::Configuration(
            "unsupported governed report".into(),
        ));
    }
    let workspace = workspace
        .canonicalize()
        .map_err(|source| EgolintError::Filesystem {
            path: workspace.to_path_buf(),
            source,
        })?;
    let directory = workspace.join(crate::plan::REPORT_DIRECTORY);
    crate::plan::validate_report_directory(&workspace, &directory)?;
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .create(&directory)
        .map_err(|source| EgolintError::Filesystem {
            path: directory.clone(),
            source,
        })?;
    crate::plan::validate_report_directory(&workspace, &directory)?;
    let target = directory.join(format!("governed-{family}.json"));
    crate::sarif::validated_report_target(&target)?;
    match std::fs::remove_file(&target) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(source) => {
            return Err(EgolintError::Filesystem {
                path: target,
                source,
            });
        }
    }
    Ok(target)
}

/// Execute an explicitly declared local web runtime, or print its inert plan.
///
/// # Errors
/// Reports unavailable Python, private staging, capture bounds or malformed worker output.
pub fn web(workspace: &Path, manifest: &str, execute: bool, python: &Path) -> Result<Value> {
    let directory = tempfile::tempdir()
        .map_err(|_| EgolintError::RuntimeExecution("private worker staging unavailable".into()))?;
    stage(directory.path())?;
    let mut command = Command::new(python);
    command
        .arg("-I")
        .arg("-B")
        .arg(directory.path().join("scripts/web_runtime.py"))
        .arg("--workspace")
        .arg(workspace)
        .arg("--manifest")
        .arg(manifest)
        .current_dir(directory.path());
    if execute {
        command.arg("--execute");
    }
    let captured =
        crate::host_tools::capture(command, Instant::now() + Duration::from_secs(310), 262_144)
            .map_err(|failure| {
                EgolintError::RuntimeUnavailable(format!(
                    "web runtime capture unavailable: {failure:?}"
                ))
            })?;
    let report: Value = serde_json::from_slice(&captured.stdout).map_err(|_| {
        EgolintError::RuntimeExecution("web worker returned an invalid report".into())
    })?;
    if !matches!(captured.code, Some(0 | 2))
        || report["schema"] != "egolint.web-runtime-report/v1"
        || report["publication_authorized"] != false
    {
        return Err(EgolintError::RuntimeExecution(
            "web worker report identity differs".into(),
        ));
    }
    Ok(report)
}

fn stage(directory: &Path) -> Result<()> {
    for (relative, bytes) in INPUTS {
        let path = directory.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|_| {
                EgolintError::RuntimeExecution("private worker staging unavailable".into())
            })?;
        }
        std::fs::write(path, bytes).map_err(|_| {
            EgolintError::RuntimeExecution("private worker staging unavailable".into())
        })?;
    }
    Ok(())
}
