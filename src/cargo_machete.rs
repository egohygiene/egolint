//! Pinned, heuristic dependency usage analysis on a disposable Cargo snapshot.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::cargo_projects::CargoSnapshot;
use crate::contracts::{
    Enforcement, EvidenceKind, EvidenceReference, Finding, RuleIdentity, RuleOwnership, Severity,
    SourceLocation, ToolResult, ToolStatus,
};
use crate::error::{EgolintError, Result};
use crate::host_tools::{CaptureFailure, capture};

pub const TOOL_ID: &str = "CARGO_MACHETE";
pub const VERSION: &str = "0.10.1";
pub const PROVIDER: &str = include_str!("../.config/toolchain/cargo-machete.v1.json");
pub const REVIEW_FILE: &str = "egolint.cargo-machete.json";
pub const REPORT_FILE: &str = "cargo-machete.json";
const POLICY: &str = "egolint/cargo-machete/v1";
const OUTPUT_LIMIT: usize = 2 * 1024 * 1024;

/// Supplied review evidence for one exact native metadata exception.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewedException {
    pub manifest: PathBuf,
    pub dependency: String,
    pub reason: String,
    pub evidence: String,
    pub reviewed_by: String,
    pub reviewed_at: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reviews {
    schema_version: u32,
    exceptions: Vec<ReviewedException>,
}

/// Source-bound native observation. A host source result is not an image qualification.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MacheteReport {
    #[schemars(schema_with = "crate::contracts::contract_version_schema")]
    pub schema_version: u32,
    pub tool_version: String,
    pub status: ToolStatus,
    pub reason: String,
    pub provider_exit_code: Option<i32>,
    pub executable_sha256: Option<String>,
    pub source_snapshot_sha256: Option<String>,
    pub policy_sha256: Option<String>,
    pub manifests: BTreeMap<PathBuf, String>,
    pub exceptions: Vec<ReviewedException>,
    pub dependencies: Vec<DependencyObservation>,
    pub duration_ms: u64,
    pub cargo_executed: bool,
    pub network_isolation: String,
}

/// Structured dependency evidence; consumers never need to parse the human diagnostic.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DependencyObservation {
    pub package: String,
    pub manifest: PathBuf,
    pub dependency: String,
    pub tool_version: String,
    pub rule: String,
    pub remediation: String,
    pub fingerprint: String,
}

pub struct MacheteResult {
    pub tool: ToolResult,
    pub findings: Vec<Finding>,
    pub report: MacheteReport,
}

fn invalid(message: &str) -> EgolintError {
    EgolintError::Configuration(message.to_owned())
}
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn dependency_names(value: &toml::Value, names: &mut BTreeSet<String>) {
    if let Some(table) = value.as_table() {
        for (key, value) in table {
            if key == "metadata" || key == "workspace" {
                continue;
            }
            if key == "dependencies" || key.ends_with("-dependencies") {
                if let Some(deps) = value.as_table() {
                    names.extend(deps.keys().cloned());
                }
            } else {
                dependency_names(value, names);
            }
        }
    }
}

fn metadata_ignores(snapshot: &CargoSnapshot) -> Result<BTreeSet<(PathBuf, String)>> {
    let mut ignores = BTreeSet::new();
    let all_names: BTreeSet<_> = snapshot
        .packages
        .iter()
        .flat_map(|package| {
            let mut names = BTreeSet::new();
            dependency_names(&package.document, &mut names);
            names
        })
        .collect();
    for (manifest, bytes) in snapshot
        .inputs
        .iter()
        .filter(|(p, _)| p.file_name().is_some_and(|n| n == "Cargo.toml"))
    {
        let document: toml::Value = toml::from_str(
            std::str::from_utf8(bytes).map_err(|_| invalid("Cargo metadata is not UTF-8"))?,
        )
        .map_err(|_| invalid("invalid selected Cargo metadata"))?;
        for owner in ["package", "workspace"] {
            let Some(metadata) = document
                .get(owner)
                .and_then(|v| v.get("metadata"))
                .and_then(|v| v.get("cargo-machete"))
            else {
                continue;
            };
            let table = metadata
                .as_table()
                .ok_or_else(|| invalid("invalid cargo-machete metadata"))?;
            if table
                .keys()
                .any(|key| !["ignored", "renamed"].contains(&key.as_str()))
            {
                return Err(invalid("unsupported cargo-machete metadata option"));
            }
            let mut names = BTreeSet::new();
            if owner == "workspace" {
                names.clone_from(&all_names);
            } else {
                dependency_names(&document, &mut names);
            }
            if let Some(renamed) = metadata.get("renamed") {
                for (name, alias) in renamed
                    .as_table()
                    .ok_or_else(|| invalid("invalid cargo-machete rename map"))?
                {
                    if !names.contains(name) || !alias.as_str().is_some_and(portable_name) {
                        return Err(invalid(
                            "cargo-machete rename must name a declared dependency",
                        ));
                    }
                }
            }
            if let Some(ignored) = metadata.get("ignored") {
                for dependency in ignored
                    .as_array()
                    .ok_or_else(|| invalid("cargo-machete ignored must be a list"))?
                {
                    let name = dependency
                        .as_str()
                        .filter(|name| portable_name(name) && names.contains(*name))
                        .ok_or_else(|| {
                            invalid("cargo-machete ignore must name an exact declared dependency")
                        })?;
                    if !ignores.insert((manifest.clone(), name.to_owned())) {
                        return Err(invalid("duplicate cargo-machete exception"));
                    }
                }
            }
        }
    }
    Ok(ignores)
}

fn portable_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn reviews(snapshot: &CargoSnapshot) -> Result<Vec<ReviewedException>> {
    let expected = metadata_ignores(snapshot)?;
    let document = snapshot.inputs.get(Path::new(REVIEW_FILE));
    let reviews = if let Some(bytes) = document {
        let reviews: Reviews = serde_json::from_slice(bytes)?;
        if reviews.schema_version != 1 {
            return Err(invalid("unsupported cargo-machete review schema"));
        }
        reviews.exceptions
    } else {
        Vec::new()
    };
    let mut actual = BTreeSet::new();
    for review in &reviews {
        if !portable_name(&review.dependency)
            || review.reason.trim().is_empty()
            || review.reason.len() > 1024
            || review.reviewed_by.trim().is_empty()
            || review.reviewed_by.len() > 256
            || [&review.reason, &review.evidence, &review.reviewed_by]
                .iter()
                .any(|s| s.chars().any(char::is_control))
            || review.evidence.is_empty()
            || review.evidence.len() > 1024
        {
            return Err(invalid(
                "cargo-machete exceptions require bounded reason, reviewer and evidence",
            ));
        }
        crate::contracts::validate_contract_date(&review.reviewed_at)?;
        if !review.evidence.starts_with("https://") {
            let file = review.evidence.split('#').next().unwrap_or("");
            let path = crate::cargo_projects::relative_path(Path::new(""), file)?;
            if !snapshot.inputs.contains_key(&path) {
                return Err(invalid("cargo-machete review evidence is unavailable"));
            }
        }
        if !actual.insert((review.manifest.clone(), review.dependency.clone())) {
            return Err(invalid("duplicate cargo-machete review evidence"));
        }
    }
    if actual != expected {
        return Err(invalid(
            "native cargo-machete ignores require matching exact dependency review evidence",
        ));
    }
    Ok(reviews)
}

/// Hash adapter policy and supplied exception semantics, independently of ordinary source changes.
/// # Errors
/// Rejects unreviewed native metadata and unsafe or malformed Cargo source.
pub fn policy_sha256(snapshot: &CargoSnapshot) -> Result<String> {
    let records = reviews(snapshot)?;
    let mut digest = Sha256::new();
    digest.update(PROVIDER.as_bytes());
    digest.update(serde_json::to_vec(&records)?);
    for review in &records {
        if !review.evidence.starts_with("https://") {
            let path = crate::cargo_projects::relative_path(
                Path::new(""),
                review.evidence.split('#').next().unwrap_or(""),
            )?;
            digest.update(&snapshot.inputs[&path]);
        }
    }
    for (manifest, bytes) in snapshot
        .inputs
        .iter()
        .filter(|(p, _)| p.file_name().is_some_and(|n| n == "Cargo.toml"))
    {
        let document: toml::Value = toml::from_str(
            std::str::from_utf8(bytes).map_err(|_| invalid("Cargo metadata is not UTF-8"))?,
        )
        .map_err(|_| invalid("invalid Cargo metadata"))?;
        digest.update(manifest.to_string_lossy().as_bytes());
        digest.update([0]);
        for owner in ["package", "workspace"] {
            if let Some(metadata) = document
                .get(owner)
                .and_then(|v| v.get("metadata"))
                .and_then(|v| v.get("cargo-machete"))
            {
                digest.update(serde_json::to_vec(metadata)?);
            }
        }
    }
    Ok(format!("{:x}", digest.finalize()))
}

fn executable() -> Result<Option<(String, Vec<u8>)>> {
    let policy: serde_json::Value = serde_json::from_str(PROVIDER)?;
    if policy["version"] != VERSION {
        return Err(invalid(
            "cargo-machete provider pin disagrees with its adapter",
        ));
    }
    let artifact = policy["artifacts"]
        .as_array()
        .and_then(|items| {
            items.iter().find(|item| {
                item["os"] == std::env::consts::OS && item["arch"] == std::env::consts::ARCH
            })
        })
        .ok_or_else(|| invalid("cargo-machete has no qualified artifact for this host"))?;
    let Some(paths) = std::env::var_os("PATH") else {
        return Ok(None);
    };
    for directory in std::env::split_paths(&paths) {
        let candidate = directory.join("cargo-machete");
        let Ok(metadata) = candidate.metadata() else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if metadata.permissions().mode() & 0o111 == 0 {
                continue;
            }
        }
        if metadata.len() > 16 * 1024 * 1024 {
            return Err(invalid("cargo-machete executable exceeds its bound"));
        }
        let bytes = std::fs::read(&candidate)
            .map_err(|_| invalid("cargo-machete executable is unreadable"))?;
        let digest = sha(&bytes);
        if artifact["executable_sha256"] != digest
            || artifact["executable_bytes"].as_u64() != Some(metadata.len())
        {
            return Err(invalid(
                "cargo-machete executable does not match the reviewed artifact",
            ));
        }
        return Ok(Some((digest, bytes)));
    }
    Ok(None)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawReport {
    #[serde(default)]
    crates: Vec<RawCrate>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCrate {
    package_name: String,
    manifest_path: PathBuf,
    unused: Vec<String>,
    ignored_used: Vec<String>,
}

fn normalize(
    snapshot: &CargoSnapshot,
    stage: &Path,
    bytes: &[u8],
    code: Option<i32>,
) -> Result<(Vec<Finding>, Vec<DependencyObservation>)> {
    if bytes.iter().find(|byte| !byte.is_ascii_whitespace()) != Some(&b'{') {
        return Err(invalid(
            "cargo-machete machine evidence must be one JSON object",
        ));
    }
    let raw: RawReport = serde_json::from_slice(bytes)?;
    let mut findings = Vec::new();
    let mut observations = Vec::new();
    let mut seen = BTreeSet::new();
    let mut unused_count = 0;
    for record in raw.crates {
        let manifest = record
            .manifest_path
            .strip_prefix(stage)
            .map_err(|_| invalid("cargo-machete report escapes its staged source"))?;
        let package = snapshot
            .packages
            .iter()
            .find(|p| p.manifest == manifest && p.name == record.package_name)
            .ok_or_else(|| invalid("cargo-machete reported an unselected package"))?;
        let mut names = BTreeSet::new();
        dependency_names(&package.document, &mut names);
        if record.unused.is_empty() {
            return Err(invalid(
                "cargo-machete emitted an unexpected empty package result",
            ));
        }
        unused_count += record.unused.len();
        for (kind, dependencies) in [
            ("unused-dependency", record.unused),
            ("stale-ignore", record.ignored_used),
        ] {
            for dependency in dependencies {
                if !names.contains(&dependency)
                    || !seen.insert((manifest.to_path_buf(), dependency.clone()))
                {
                    return Err(invalid(
                        "cargo-machete emitted duplicate or undeclared dependency evidence",
                    ));
                }
                let identity = sha(format!(
                    "{TOOL_ID}\0{kind}\0{}\0{dependency}",
                    manifest.display()
                )
                .as_bytes());
                observations.push(DependencyObservation {
                    package: package.name.clone(), manifest: manifest.to_path_buf(), dependency: dependency.clone(),
                    tool_version: VERSION.to_owned(), rule: kind.to_owned(),
                    remediation: "Review feature-gated, generated or renamed use; remove only genuinely unused dependencies, or record an exact evidence-backed exception.".to_owned(),
                    fingerprint: identity.clone(),
                });
                findings.push(Finding {
                    schema_version: 1, id: format!("machete-{}", &identity[..24]),
                    rule: RuleIdentity { tool_id: TOOL_ID.to_owned(), rule_id: kind.to_owned() }, severity: Severity::Warning,
                    message: format!("cargo-machete {VERSION}: package {} ({}) reports {kind}: {dependency}. Review generated code, features and rename metadata before changing dependencies.", package.name, manifest.display()),
                    location: Some(SourceLocation { path: manifest.to_path_buf(), start_line: None, start_column: None, end_line: None, end_column: None }),
                    ownership: RuleOwnership { owner: "egolint".to_owned(), policy_source: POLICY.to_owned(), configuration_path: None },
                    fingerprint: Some(identity), evidence: vec![EvidenceReference { schema_version: 1, kind: EvidenceKind::Configuration,
                        path: manifest.to_path_buf(), sha256: Some(sha(&snapshot.inputs[manifest])), description: Some("Exact inspected Cargo manifest".to_owned()) }], suppressed_by: None,
                });
            }
        }
    }
    if !matches!(
        (code, unused_count == 0),
        (Some(0), true) | (Some(1), false)
    ) {
        return Err(invalid("cargo-machete exit and machine findings disagree"));
    }
    findings.sort_by(|a, b| a.id.cmp(&b.id));
    for finding in &findings {
        finding.validate()?;
    }
    observations.sort_by(|a, b| a.fingerprint.cmp(&b.fingerprint));
    Ok((findings, observations))
}

fn command(executable: &Path, stage: &Path, home: &Path) -> Command {
    let mut command = Command::new(executable);
    command
        .env_clear()
        .current_dir(stage)
        .env("HOME", home)
        .env("CARGO_HOME", home)
        .env("CARGO_NET_OFFLINE", "true")
        .env("NO_COLOR", "1")
        .env("RAYON_NUM_THREADS", "2");
    command
}

impl MacheteResult {
    fn initial() -> Self {
        Self { tool: ToolResult { schema_version: 1, tool_id: TOOL_ID.to_owned(), owner: "egolint".to_owned(), policy_source: POLICY.to_owned(),
            status: ToolStatus::Selected, enforcement: Enforcement::Advisory, finding_count: 0, warning_count: 0, duration_ms: None, evidence: Vec::new() },
            findings: Vec::new(), report: MacheteReport { schema_version: 1, tool_version: VERSION.to_owned(), status: ToolStatus::Selected,
                reason: "not yet executed".to_owned(), provider_exit_code: None, executable_sha256: None, source_snapshot_sha256: None,
                policy_sha256: None, manifests: BTreeMap::new(), exceptions: Vec::new(), dependencies: Vec::new(), duration_ms: 0, cargo_executed: false,
                network_isolation: "No metadata, build, registry or network requested; trusted host execution is not an OS network sandbox.".to_owned() } }
    }
    fn finish(mut self, status: ToolStatus, reason: &str, started: Instant) -> Self {
        self.tool.status = status;
        self.report.status = status;
        reason.clone_into(&mut self.report.reason);
        self.report.duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        self.tool.duration_ms = Some(self.report.duration_ms);
        self.tool.finding_count = 0;
        self.tool.warning_count = self.findings.len() as u64;
        if !matches!(
            status,
            ToolStatus::Passed | ToolStatus::PassedWithWarnings | ToolStatus::NotApplicable
        ) {
            self.tool.enforcement = Enforcement::Blocking;
        }
        self
    }
}

/// Capture source and validate exact review evidence before provider launch.
/// # Errors
/// Rejects unsupported, unsafe or unreviewed Cargo inputs.
pub fn select(workspace: &Path) -> Result<Option<CargoSnapshot>> {
    let Some(mut snapshot) = CargoSnapshot::discover(workspace)? else {
        return Ok(None);
    };
    snapshot.include_optional(workspace, Path::new(REVIEW_FILE))?;
    if let Some(bytes) = snapshot.inputs.get(Path::new(REVIEW_FILE)) {
        let supplied: Reviews = serde_json::from_slice(bytes)?;
        for review in supplied.exceptions {
            if !review.evidence.starts_with("https://") {
                let path = crate::cargo_projects::relative_path(
                    Path::new(""),
                    review.evidence.split('#').next().unwrap_or(""),
                )?;
                if path.starts_with(".reports") {
                    return Err(invalid("review evidence cannot use managed output"));
                }
                snapshot.include_optional(workspace, &path)?;
            }
        }
    }
    reviews(&snapshot)?;
    Ok(Some(snapshot))
}

/// Execute one source selection captured before adapter launch.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn run_selected(workspace: &Path, snapshot: &CargoSnapshot) -> MacheteResult {
    let started = Instant::now();
    let deadline = started + Duration::from_secs(30);
    let mut result = MacheteResult::initial();
    if snapshot.verify(workspace).is_err() {
        return result.finish(
            ToolStatus::ExecutionError,
            "Cargo inputs changed after planning",
            started,
        );
    }
    result.report.exceptions = match reviews(snapshot) {
        Ok(reviews) => reviews,
        Err(_) => {
            return result.finish(
                ToolStatus::ConfigurationError,
                "Native cargo-machete exceptions lack exact supplied review evidence",
                started,
            );
        }
    };
    result.report.source_snapshot_sha256 = Some(snapshot.source_sha256());
    result.report.policy_sha256 = match policy_sha256(snapshot) {
        Ok(value) => Some(value),
        Err(_) => {
            return result.finish(
                ToolStatus::ConfigurationError,
                "Cargo policy is invalid",
                started,
            );
        }
    };
    result.report.manifests = snapshot
        .inputs
        .iter()
        .filter(|(p, _)| p.file_name().is_some_and(|n| n == "Cargo.toml"))
        .map(|(path, bytes)| (path.clone(), sha(bytes)))
        .collect();
    let (executable_sha, executable_bytes) = match executable() {
        Ok(Some(value)) => value,
        Ok(None) => {
            return result.finish(
                ToolStatus::MissingFromImage,
                "Pinned cargo-machete host executable is missing",
                started,
            );
        }
        Err(_) => {
            return result.finish(
                ToolStatus::ConfigurationError,
                "cargo-machete host artifact is unsupported, altered or not the reviewed pin",
                started,
            );
        }
    };
    result.report.executable_sha256 = Some(executable_sha.clone());
    let Ok(temporary) = tempfile::tempdir() else {
        return result.finish(
            ToolStatus::ExecutionError,
            "Cannot create isolated Cargo source",
            started,
        );
    };
    let executable = temporary.path().join("cargo-machete");
    if std::fs::write(&executable, &executable_bytes).is_err() {
        return result.finish(
            ToolStatus::ExecutionError,
            "Cannot materialize verified host provider",
            started,
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o500)).is_err() {
            return result.finish(
                ToolStatus::ExecutionError,
                "Cannot set verified provider permissions",
                started,
            );
        }
    }
    let stage = temporary.path().join("source");
    let home = temporary.path().join("home");
    if std::fs::create_dir(&home).is_err() || snapshot.materialize(&stage).is_err() {
        return result.finish(
            ToolStatus::ExecutionError,
            "Cannot materialize bounded Cargo source",
            started,
        );
    }
    let mut version = command(&executable, &stage, &home);
    version.arg("--version");
    let version = match capture(version, deadline, OUTPUT_LIMIT) {
        Ok(value) => value,
        Err(error) => {
            return result.finish(
                capture_status(error),
                "Cannot inspect pinned cargo-machete version",
                started,
            );
        }
    };
    if version.code != Some(0)
        || !version.stderr.is_empty()
        || std::str::from_utf8(&version.stdout).ok().map(str::trim) != Some(VERSION)
    {
        return result.finish(
            ToolStatus::ConfigurationError,
            "cargo-machete version does not match the reviewed pin",
            started,
        );
    }
    let mut scan = command(&executable, &stage, &home);
    scan.args(["--json", "--no-ignore", "--skip-target-dir"])
        .arg(&stage);
    let observation = match capture(scan, deadline, OUTPUT_LIMIT) {
        Ok(value) => value,
        Err(error) => {
            return result.finish(
                capture_status(error),
                "cargo-machete exceeded its execution/output boundary",
                started,
            );
        }
    };
    result.report.provider_exit_code = observation.code;
    if !observation.stderr.is_empty() || !matches!(observation.code, Some(0 | 1)) {
        return result.finish(
            ToolStatus::ExecutionError,
            "cargo-machete diagnostics or failure leave analysis incomplete",
            started,
        );
    }
    let Ok((findings, dependencies)) =
        normalize(snapshot, &stage, &observation.stdout, observation.code)
    else {
        return result.finish(
            ToolStatus::ExecutionError,
            "cargo-machete machine evidence is invalid or contradictory",
            started,
        );
    };
    result.findings = findings;
    result.report.dependencies = dependencies;
    if snapshot.verify(workspace).is_err()
        || snapshot.verify(&stage).is_err()
        || std::fs::read(&executable)
            .ok()
            .is_none_or(|bytes| sha(&bytes) != executable_sha)
    {
        result.findings.clear();
        result.report.dependencies.clear();
        return result.finish(
            ToolStatus::ExecutionError,
            "Cargo source or pinned provider changed during analysis",
            started,
        );
    }
    let status = if result.findings.is_empty() && result.report.exceptions.is_empty() {
        ToolStatus::Passed
    } else {
        ToolStatus::PassedWithWarnings
    };
    result.finish(
        status,
        "Completed pinned heuristic scan; review precision and supplied exceptions",
        started,
    )
}

fn capture_status(error: CaptureFailure) -> ToolStatus {
    match error {
        CaptureFailure::Missing => ToolStatus::MissingFromImage,
        CaptureFailure::TimedOut => ToolStatus::TimedOut,
        CaptureFailure::OutputLimit | CaptureFailure::Io => ToolStatus::ExecutionError,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn snapshot() -> CargoSnapshot {
        CargoSnapshot::from_inputs(
            [
                (
                    PathBuf::from("Cargo.toml"),
                    b"[package]\nname='example'\nversion='1.0.0'\n[dependencies]\nserde='1'\n"
                        .to_vec(),
                ),
                (
                    PathBuf::from("src/lib.rs"),
                    b"pub fn example() {}\n".to_vec(),
                ),
            ]
            .into_iter()
            .collect(),
        )
        .unwrap()
        .unwrap()
    }
    #[test]
    fn documented_empty_object_is_clean_only_with_a_matching_success_exit() {
        let snapshot = snapshot();
        assert!(
            normalize(&snapshot, Path::new("/stage"), b"{}", Some(0))
                .unwrap()
                .0
                .is_empty()
        );
        for bytes in [b"[]".as_slice(), b"{\"unexpected\":[]}", b"not json"] {
            assert!(normalize(&snapshot, Path::new("/stage"), bytes, Some(0)).is_err());
        }
        assert!(normalize(&snapshot, Path::new("/stage"), b"{}", Some(1)).is_err());
        assert!(normalize(&snapshot, Path::new("/stage"), b"{}", Some(2)).is_err());
    }
    #[test]
    fn contradictory_unknown_escaping_and_duplicate_machine_results_fail_closed() {
        let snapshot = snapshot();
        let base = serde_json::json!({"crates":[{"package_name":"example","manifest_path":"/stage/Cargo.toml","unused":["serde"],"ignored_used":[]}]});
        let valid = serde_json::to_vec(&base).unwrap();
        let (findings, records) =
            normalize(&snapshot, Path::new("/stage"), &valid, Some(1)).unwrap();
        assert_eq!(findings.len(), 1);
        assert_eq!(records[0].dependency, "serde");
        assert!(normalize(&snapshot, Path::new("/stage"), &valid, Some(0)).is_err());
        for (key, value) in [
            ("manifest_path", serde_json::json!("/outside/Cargo.toml")),
            ("package_name", serde_json::json!("unknown")),
            ("unused", serde_json::json!(["serde", "serde"])),
            ("unused", serde_json::json!(["undeclared"])),
        ] {
            let mut invalid = base.clone();
            invalid["crates"][0][key] = value;
            assert!(
                normalize(
                    &snapshot,
                    Path::new("/stage"),
                    &serde_json::to_vec(&invalid).unwrap(),
                    Some(1)
                )
                .is_err()
            );
        }
    }
    #[test]
    fn source_changes_do_not_change_policy_but_exact_exception_evidence_does() {
        let mut snapshot = snapshot();
        let original = policy_sha256(&snapshot).unwrap();
        snapshot.inputs.insert(
            PathBuf::from("src/lib.rs"),
            b"pub fn changed() {}\n".to_vec(),
        );
        assert_eq!(policy_sha256(&snapshot).unwrap(), original);
        let manifest = snapshot.inputs.get_mut(Path::new("Cargo.toml")).unwrap();
        manifest.extend_from_slice(b"\n[package.metadata.cargo-machete]\nignored=['serde']\n");
        assert!(
            policy_sha256(&snapshot).is_err(),
            "unreviewed metadata is not permission to suppress"
        );
        snapshot.inputs.insert(PathBuf::from(REVIEW_FILE), serde_json::to_vec(&serde_json::json!({
            "schema_version":1,"exceptions":[{"manifest":"Cargo.toml","dependency":"serde","reason":"fixture generated source", "evidence":"README.md#review", "reviewed_by":"Synthetic test author", "reviewed_at":"2026-12-07"}]})).unwrap());
        snapshot.inputs.insert(
            PathBuf::from("README.md"),
            b"# Review\nSynthetic evidence\n".to_vec(),
        );
        let reviewed = policy_sha256(&snapshot).unwrap();
        assert_ne!(reviewed, original);
        snapshot.inputs.insert(
            PathBuf::from("README.md"),
            b"Changed review evidence\n".to_vec(),
        );
        assert_ne!(policy_sha256(&snapshot).unwrap(), reviewed);
    }
}
