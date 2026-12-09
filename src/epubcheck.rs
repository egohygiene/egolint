//! Explicit, read-only EPUB validation through the owned offline Linux supervisor.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::contracts::{Enforcement, Finding, ToolResult, ToolStatus};
use crate::host_tools::{CaptureFailure, capture};

pub const TOOL_ID: &str = "EPUBCHECK";
pub const VERSION: &str = "5.4.0";
pub const PROVIDER: &str = include_str!("../.config/toolchain/epubcheck.v1.json");
pub const REPORT: &str = "epubcheck.json";
const SUPERVISOR: &str = include_str!("../scripts/epubcheck_adapter.py");
const POLICY: &str = ".config/toolchain/epubcheck.v1.json";

/// Public artifact metadata excludes publication content and raw provider messages.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EpubReport {
    #[schemars(schema_with = "crate::contracts::contract_version_schema")]
    pub schema_version: u32,
    pub provider_version: String,
    pub distribution_sha256: String,
    pub pin_sha256: String,
    pub source_revision: String,
    pub isolation: String,
    pub state: String,
    pub reason: String,
    /// Launcher/tool hashes identify this run; they do not attest all JVM libraries.
    pub runtime: BTreeMap<String, String>,
    pub artifacts: Vec<ArtifactResult>,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArtifactResult {
    pub path: PathBuf,
    pub sha256: String,
    pub bytes: u64,
    pub diagnostics: Vec<Diagnostic>,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Diagnostic {
    pub code: String,
    pub severity: crate::contracts::Severity,
    /// Safe member inside the ZIP, rather than a host filesystem path.
    pub member: Option<String>,
    pub line: Option<u32>,
    pub column: Option<u32>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EpubResult {
    pub tool: ToolResult,
    pub findings: Vec<Finding>,
    pub report: EpubReport,
}

fn unavailable(status: ToolStatus, reason: &str) -> EpubResult {
    let pin: serde_json::Value = serde_json::from_str(PROVIDER).expect("embedded provider pin");
    EpubResult {
        tool: ToolResult {
            schema_version: 1,
            tool_id: TOOL_ID.to_owned(),
            owner: "egolint".to_owned(),
            policy_source: POLICY.to_owned(),
            status,
            enforcement: Enforcement::Blocking,
            finding_count: 0,
            warning_count: 0,
            duration_ms: None,
            evidence: Vec::new(),
        },
        findings: Vec::new(),
        report: EpubReport {
            schema_version: 1,
            provider_version: VERSION.to_owned(),
            distribution_sha256: pin["distribution"]["sha256"].as_str().unwrap().to_owned(),
            pin_sha256: format!("{:x}", Sha256::digest(PROVIDER.as_bytes())),
            source_revision: pin["source"]["revision"].as_str().unwrap().to_owned(),
            isolation: "unavailable".to_owned(),
            state: serde_json::to_value(status)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned(),
            reason: reason.to_owned(),
            runtime: BTreeMap::new(),
            artifacts: Vec::new(),
        },
    }
}

/// Run only explicitly declared artifacts. Setup/download never occurs here.
#[must_use]
pub fn run(workspace: &Path, artifacts: &[PathBuf], timeout_ms: u64) -> EpubResult {
    if artifacts.is_empty() {
        return unavailable(ToolStatus::NotApplicable, "no_explicit_artifacts");
    }
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return unavailable(ToolStatus::MissingFromImage, "unsupported_host_route");
    }
    let Ok(private) = tempfile::tempdir() else {
        return unavailable(ToolStatus::ExecutionError, "supervisor_temporary_directory");
    };
    let script = private.path().join("supervisor.py");
    let pin = private.path().join("pin.json");
    if std::fs::write(&script, SUPERVISOR).is_err() || std::fs::write(&pin, PROVIDER).is_err() {
        return unavailable(ToolStatus::ExecutionError, "supervisor_temporary_files");
    }
    let mut command = Command::new("python3");
    command
        .args(["-I", "-B"])
        .arg(&script)
        .arg("--workspace")
        .arg(workspace)
        .arg("--pin")
        .arg(&pin)
        .arg("--timeout-ms")
        .arg(timeout_ms.to_string());
    for artifact in artifacts {
        let mut argument = std::ffi::OsString::from("--artifact=");
        argument.push(artifact);
        command.arg(argument);
    }
    // The supervisor removes inherited Java/Python/proxy settings before Java.
    // A hard outer bound also covers preparation and malformed helper output.
    let output = capture(
        command,
        Instant::now() + Duration::from_millis(timeout_ms.saturating_add(5000).min(125_000)),
        8 * 1024 * 1024,
    );
    let result = match output {
        Ok(output) if output.code == Some(0) => {
            serde_json::from_slice::<EpubResult>(&output.stdout).ok()
        }
        Err(CaptureFailure::Missing) => {
            return unavailable(ToolStatus::MissingFromImage, "python3_missing");
        }
        Err(CaptureFailure::TimedOut) => {
            return unavailable(ToolStatus::TimedOut, "supervisor_deadline");
        }
        _ => None,
    };
    match result {
        Some(result)
            if result.tool.validate().is_ok()
                && result.findings.iter().all(|f| f.validate().is_ok()) =>
        {
            result
        }
        _ => unavailable(ToolStatus::ExecutionError, "invalid_supervisor_result"),
    }
}
