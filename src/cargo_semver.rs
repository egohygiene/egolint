//! Explicit, artifact-only Rust API `SemVer` comparisons. No consumer Cargo build executes.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::cargo_projects::{CargoPackage, CargoSnapshot};
use crate::contracts::{
    Enforcement, EvidenceKind, EvidenceReference, Finding, RuleIdentity, RuleOwnership, Severity,
    ToolResult, ToolStatus,
};
use crate::error::{EgolintError, Result};
use crate::host_tools::{Capture, CaptureFailure, capture};

pub const TOOL_ID: &str = "CARGO_SEMVER_CHECKS";
pub const VERSION: &str = "0.52.0";
pub const PROVIDER_SHA256: &str =
    "6509a03f829c824bf45d7528944159c95585aed2fa6c5f484c7509c1ab429a66";
pub const REPORT: &str = ".reports/egolint/rust-semver.json";
const POLICY: &str = "egolint/rust-semver/v1";
const PIN: &str = include_str!("../.config/toolchain/cargo-semver-checks.v1.json");
const MAX_ARTIFACT: usize = 16 * 1024 * 1024;

/// Explicit comparison inputs. Missing baselines are execution-unavailable, never clean.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComparisonInput {
    #[schemars(schema_with = "crate::contracts::contract_version_schema")]
    pub schema_version: u32,
    pub comparisons: Vec<Comparison>,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    pub package: String,
    pub manifest: PathBuf,
    #[serde(default)]
    pub first_release: bool,
    pub current: Option<Artifact>,
    pub baseline: Option<Artifact>,
}
/// Hashes and JSON metadata are verified; producer/compiler/source association is declared.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    pub package: String,
    pub version: String,
    pub source_commit: String,
    pub rustdoc: PathBuf,
    pub sha256: String,
    pub rustc: String,
    pub rustc_commit: String,
    pub target: String,
    pub features: Vec<String>,
    pub format_version: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SemverReport {
    #[schemars(schema_with = "crate::contracts::contract_version_schema")]
    pub schema_version: u32,
    pub provider_version: String,
    pub provider_sha256: String,
    pub provider_source_commit: String,
    pub comparison_mode: String,
    pub producer_attestation: String,
    pub packages: Vec<PackageResult>,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PackageResult {
    pub package: String,
    pub manifest: PathBuf,
    pub state: String,
    pub current: Option<Artifact>,
    pub baseline: Option<Artifact>,
    pub diagnostics: Vec<Diagnostic>,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Diagnostic {
    pub rule_id: String,
    pub api: String,
    pub severity: Severity,
    pub required_bump: String,
    pub source_span: Option<ApiSpan>,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApiSpan {
    pub side: String,
    pub path: PathBuf,
    pub start_line: u32,
    pub end_line: u32,
}
pub struct SemverResult {
    pub tool: ToolResult,
    pub findings: Vec<Finding>,
    pub report: SemverReport,
}
fn invalid(message: &str) -> EgolintError {
    EgolintError::Configuration(message.to_owned())
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn hex(value: &str, lengths: &[usize]) -> bool {
    lengths.contains(&value.len())
        && value
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
fn crate_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
}
fn safe_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|c| matches!(c, Component::Normal(part) if part != ".git"))
        && path.as_os_str() == path.components().collect::<PathBuf>().as_os_str()
        && !path.to_string_lossy().contains(['\\', ':'])
        && !path.to_string_lossy().chars().any(char::is_control)
        && !path.starts_with(".git")
        && !path.starts_with(".reports")
}
fn read_bounded_file(path: &Path, budget: usize) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take((budget as u64) + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}
fn read_input(workspace: &Path, relative: &Path, budget: usize) -> Result<Vec<u8>> {
    if !safe_path(relative) {
        return Err(invalid(
            "SemVer input must be a normalized repository-relative path outside report/Git boundaries",
        ));
    }
    let mut path = workspace.to_path_buf();
    for part in relative.components() {
        path.push(part);
        let meta = std::fs::symlink_metadata(&path)
            .map_err(|e| EgolintError::requested_input(relative, e))?;
        if meta.file_type().is_symlink() {
            return Err(invalid("SemVer inputs may not contain symlinks"));
        }
    }
    let meta = std::fs::metadata(&path).map_err(|e| EgolintError::requested_input(relative, e))?;
    if !meta.is_file() || meta.len() > budget as u64 {
        return Err(invalid("SemVer input exceeds its regular-file budget"));
    }
    let bytes =
        read_bounded_file(&path, budget).map_err(|e| EgolintError::requested_input(relative, e))?;
    if bytes.len() > budget {
        return Err(invalid("SemVer input changed beyond its budget"));
    }
    Ok(bytes)
}
impl ComparisonInput {
    /// # Errors
    /// Rejects malformed, duplicate, unbounded or unsafe comparison declarations.
    pub fn load(workspace: &Path, path: &Path) -> Result<Self> {
        Self::load_bound(workspace, path).map(|(input, _)| input)
    }
    /// Capture exact per-run descriptor bytes separately from semantic policy identity.
    /// # Errors
    /// Rejects the same unsafe, malformed or unbounded inputs as `load`.
    pub fn load_bound(workspace: &Path, path: &Path) -> Result<(Self, String)> {
        let bytes = read_input(workspace, path, 256 * 1024)?;
        Ok((Self::from_bytes(&bytes)?, digest(&bytes)))
    }
    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let input: Self = serde_json::from_slice(bytes)?;
        if input.schema_version != 1 || input.comparisons.len() > 32 {
            return Err(invalid(
                "unsupported SemVer comparison schema or comparison budget",
            ));
        }
        let mut seen = BTreeSet::new();
        for item in &input.comparisons {
            if !crate_name(&item.package)
                || !safe_path(&item.manifest)
                || !seen.insert(item.manifest.clone())
            {
                return Err(invalid("SemVer comparisons need unique package manifests"));
            }
            if item.first_release && (item.baseline.is_some() || item.current.is_some()) {
                return Err(invalid(
                    "declared first release cannot also select comparison artifacts",
                ));
            }
            for artifact in [&item.current, &item.baseline].into_iter().flatten() {
                if !crate_name(&artifact.package)
                    || !hex(&artifact.rustc_commit, &[40])
                    || artifact.rustc.len() > 128
                    || artifact.rustc.chars().any(char::is_control)
                    || artifact.target.len() > 128
                    || !artifact
                        .target
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
                    || artifact.version.len() > 128
                    || artifact.version.chars().any(char::is_control)
                    || !safe_path(&artifact.rustdoc)
                    || !hex(&artifact.sha256, &[64])
                    || !hex(&artifact.source_commit, &[40, 64])
                    || artifact.features.len() > 128
                    || artifact.features.iter().any(|f| {
                        f.is_empty()
                            || f.len() > 128
                            || !f
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b"_-+?/".contains(&b))
                    })
                {
                    return Err(invalid(
                        "SemVer artifact requires immutable hashes/revisions and bounded explicit feature identity",
                    ));
                }
                if artifact.features.windows(2).any(|p| p[0] >= p[1]) {
                    return Err(invalid(
                        "SemVer artifact features must be sorted and unique",
                    ));
                }
            }
        }
        Ok(input)
    }
    /// Policy identity excludes candidate artifact/source bytes, which are comparison evidence.
    #[must_use]
    /// # Panics
    /// Only if serialization of these closed scalar input types unexpectedly fails.
    pub fn policy_identity(&self) -> String {
        let contracts: Vec<_> = self
            .comparisons
            .iter()
            .map(|c| {
                (
                    &c.package,
                    &c.manifest,
                    c.first_release,
                    &c.baseline,
                    c.current.as_ref().map(|a| {
                        (
                            &a.rustc,
                            &a.rustc_commit,
                            &a.target,
                            &a.features,
                            a.format_version,
                        )
                    }),
                )
            })
            .collect();
        digest(
            &serde_json::to_vec(&(POLICY, PIN, VERSION, PROVIDER_SHA256, contracts))
                .expect("serializable input"),
        )
    }
}
fn applicability(package: &CargoPackage, snapshot: &CargoSnapshot) -> Option<&'static str> {
    if package
        .publish
        .as_ref()
        .is_some_and(|p| p.as_bool() == Some(false) || p.as_array().is_some_and(Vec::is_empty))
    {
        return Some("private_or_unpublished");
    }
    let base = package.manifest.parent().unwrap_or(Path::new(""));
    let lib = package.document.get("lib");
    let explicit = lib
        .and_then(|v| v.get("path"))
        .and_then(toml::Value::as_str);
    let autolib = package
        .document
        .get("package")
        .and_then(|v| v.get("autolib"))
        .and_then(toml::Value::as_bool)
        .unwrap_or(true);
    let lib_path = explicit.map_or_else(
        || Ok(base.join("src/lib.rs")),
        |p| crate::cargo_projects::relative_path(base, p),
    );
    if (!autolib && lib.is_none()) || !lib_path.is_ok_and(|p| snapshot.inputs.contains_key(&p)) {
        return Some("binary_or_no_library");
    }
    if lib
        .and_then(|l| l.get("crate-type"))
        .and_then(toml::Value::as_array)
        .is_some_and(|types| {
            !types
                .iter()
                .any(|v| matches!(v.as_str(), Some("lib" | "rlib" | "dylib")))
        })
    {
        return Some("no_rust_library_api");
    }
    None
}
fn artifact_bytes(
    workspace: &Path,
    artifact: &Artifact,
    library_name: &str,
) -> std::result::Result<Vec<u8>, &'static str> {
    if artifact.rustc != "1.97.1"
        || artifact.rustc_commit != "8bab26f4f68e0e26f0bb7960be334d5b520ea452"
        || artifact.format_version != 57
        || artifact.target != "x86_64-unknown-linux-gnu"
    {
        return Err("unsupported_rustdoc_toolchain");
    }
    let bytes = read_input(workspace, &artifact.rustdoc, MAX_ARTIFACT)
        .map_err(|_| "artifact_unavailable")?;
    if digest(&bytes) != artifact.sha256 {
        return Err("artifact_hash_mismatch");
    }
    let json: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| "invalid_rustdoc_json")?;
    let root = json
        .get("root")
        .and_then(serde_json::Value::as_u64)
        .ok_or("invalid_rustdoc_root")?
        .to_string();
    if json
        .get("format_version")
        .and_then(serde_json::Value::as_u64)
        != Some(57)
        || json
            .get("crate_version")
            .and_then(serde_json::Value::as_str)
            != Some(&artifact.version)
        || json
            .pointer("/target/triple")
            .and_then(serde_json::Value::as_str)
            != Some(&artifact.target)
        || json
            .get("includes_private")
            .and_then(serde_json::Value::as_bool)
            != Some(false)
        || json
            .get("index")
            .and_then(|v| v.get(&root))
            .and_then(|v| v.get("name"))
            .and_then(serde_json::Value::as_str)
            != Some(library_name)
    {
        return Err("artifact_metadata_mismatch");
    }
    Ok(bytes)
}
fn version_numbers(value: &str) -> Vec<u64> {
    value.split('.').filter_map(|p| p.parse().ok()).collect()
}
fn stable_version(value: &str) -> bool {
    let parts: Vec<_> = value.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| {
            !p.is_empty()
                && (p.len() == 1 || !p.starts_with('0'))
                && p.bytes().all(|b| b.is_ascii_digit())
                && p.parse::<u64>().is_ok()
        })
}
fn command(provider: &Path, temporary: &Path) -> Command {
    let mut cmd = Command::new(provider);
    cmd.current_dir(temporary)
        .env_clear()
        .env("PATH", "")
        .env("CARGO_NET_OFFLINE", "true")
        .env("RUSTUP_AUTO_INSTALL", "0");
    for name in [
        "HOME",
        "USERPROFILE",
        "TMPDIR",
        "TMP",
        "TEMP",
        "CARGO_HOME",
        "RUSTUP_HOME",
    ] {
        cmd.env(name, temporary);
    }
    cmd
}
fn prepare_provider(
    temporary: &Path,
    deadline: Instant,
) -> std::result::Result<PathBuf, &'static str> {
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return Err("unsupported_provider_platform");
    }
    let candidate = std::env::var_os("PATH")
        .and_then(|paths| {
            std::env::split_paths(&paths)
                .map(|p| p.join("cargo-semver-checks"))
                .find(|p| p.is_file())
        })
        .ok_or("provider_missing")?;
    let meta = std::fs::symlink_metadata(&candidate).map_err(|_| "provider_unavailable")?;
    if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > 64 * 1024 * 1024 {
        return Err("provider_not_regular");
    }
    let bytes =
        read_bounded_file(&candidate, 64 * 1024 * 1024).map_err(|_| "provider_unavailable")?;
    if digest(&bytes) != PROVIDER_SHA256 {
        return Err("provider_pin_mismatch");
    }
    let path = temporary.join("cargo-semver-checks");
    std::fs::write(&path, bytes).map_err(|_| "provider_copy_failed")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o500))
            .map_err(|_| "provider_copy_failed")?;
    }
    let mut cmd = command(&path, temporary);
    cmd.arg("--version");
    let output = capture(cmd, deadline, 4096).map_err(|_| "provider_version_unavailable")?;
    if output.code != Some(0)
        || output.stdout != b"cargo-semver-checks 0.52.0\n"
        || !output.stderr.is_empty()
    {
        return Err("provider_version_mismatch");
    }
    Ok(path)
}
fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() < 256
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
fn parse_protocol(output: &Capture) -> std::result::Result<Vec<Diagnostic>, &'static str> {
    let stdout = std::str::from_utf8(&output.stdout).map_err(|_| "invalid_provider_output")?;
    let stderr = std::str::from_utf8(&output.stderr).map_err(|_| "invalid_provider_output")?;
    if !matches!(output.code, Some(0 | 100)) {
        return Err("provider_execution_failed");
    }
    if !stderr
        .lines()
        .any(|l| l.trim_start().starts_with("Checked [") && l.contains(" checks:"))
        || !stderr
            .lines()
            .any(|l| l.trim_start().starts_with("Finished ["))
        || !stderr
            .lines()
            .any(|l| l.trim_start().starts_with("Summary "))
    {
        return Err("unknown_provider_protocol");
    }
    let rules = parse_rule_status(stderr, output.code)?;
    let mut diagnostics = Vec::new();
    let mut current: Option<String> = None;
    let mut represented = BTreeSet::new();
    let mut rest = stdout;
    while !rest.is_empty() {
        let (line, tail) = rest.split_once('\n').unwrap_or((rest, ""));
        let trimmed = line.trim();
        if let Some(header) = trimmed
            .strip_prefix("--- failure ")
            .or_else(|| trimmed.strip_prefix("--- warning "))
        {
            let id = header
                .split(':')
                .next()
                .ok_or("unknown_provider_protocol")?;
            let (severity, _) = rules.get(id).ok_or("unknown_provider_protocol")?;
            if !trimmed.ends_with(" ---")
                || (trimmed.starts_with("--- failure ") != (*severity == Severity::Error))
            {
                return Err("unknown_provider_protocol");
            }
            current = Some(id.to_owned());
        }
        if trimmed.starts_with('{') {
            let id = current.as_ref().ok_or("unknown_provider_protocol")?;
            let start = rest.find('{').ok_or("unknown_provider_protocol")?;
            let mut stream =
                serde_json::Deserializer::from_str(&rest[start..]).into_iter::<serde_json::Value>();
            let object = stream
                .next()
                .ok_or("unknown_provider_protocol")?
                .map_err(|_| "invalid_provider_diagnostic")?;
            if !object.is_object() {
                return Err("invalid_provider_diagnostic");
            }
            diagnostics.push(parse_diagnostic(id, &object, &rules[id])?);
            represented.insert(id.clone());
            if diagnostics.len() > 10_000 {
                return Err("provider_finding_budget");
            }
            rest = &rest[start + stream.byte_offset()..];
        } else {
            rest = tail;
        }
    }
    if represented != rules.keys().cloned().collect()
        || (rules.is_empty() && !stdout.trim().is_empty())
    {
        return Err("incomplete_provider_diagnostics");
    }
    diagnostics.sort_by(|a, b| {
        (&a.rule_id, &a.api, &a.required_bump).cmp(&(&b.rule_id, &b.api, &b.required_bump))
    });
    if diagnostics
        .windows(2)
        .any(|pair| pair[0].rule_id == pair[1].rule_id && pair[0].api == pair[1].api)
    {
        return Err("ambiguous_provider_api_identity");
    }
    Ok(diagnostics)
}
fn parse_rule_status(
    stderr: &str,
    code: Option<i32>,
) -> std::result::Result<BTreeMap<String, (Severity, String)>, &'static str> {
    let mut rules = BTreeMap::new();
    for line in stderr.lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        if matches!(words.first(), Some(&"FAIL" | &"WARN")) {
            let id = *words.last().ok_or("unknown_provider_protocol")?;
            let bump = words
                .iter()
                .find(|w| matches!(**w, "major" | "minor"))
                .ok_or("unknown_provider_protocol")?;
            if !identifier(id)
                || rules
                    .insert(
                        id.to_owned(),
                        (
                            if words[0] == "FAIL" {
                                Severity::Error
                            } else {
                                Severity::Warning
                            },
                            (*bump).to_owned(),
                        ),
                    )
                    .is_some()
            {
                return Err("unknown_provider_protocol");
            }
        }
    }
    if (code == Some(100)) != rules.values().any(|(s, _)| *s == Severity::Error) {
        return Err("contradictory_provider_status");
    }
    Ok(rules)
}
fn parse_diagnostic(
    id: &str,
    object: &serde_json::Value,
    rule: &(Severity, String),
) -> std::result::Result<Diagnostic, &'static str> {
    let (severity, bump) = rule;
    let api = ["path", "importable_path"]
        .iter()
        .find_map(|key| {
            object
                .get(key)
                .and_then(serde_json::Value::as_array)
                .and_then(|items| {
                    items
                        .iter()
                        .map(serde_json::Value::as_str)
                        .collect::<Option<Vec<_>>>()
                })
                .map(|items| items.join("::"))
        })
        .or_else(|| {
            [
                "name",
                "function_name",
                "method_name",
                "type_name",
                "trait_name",
                "struct_name",
                "enum_name",
                "field_name",
                "variant_name",
                "constant_name",
                "static_name",
                "macro_name",
            ]
            .iter()
            .find_map(|key| {
                object
                    .get(key)
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned)
            })
        })
        .ok_or("unsupported_provider_api_identity")?;
    if api.is_empty()
        || api.len() > 2048
        || api.chars().any(char::is_control)
        || api.contains(['/', '\\'])
    {
        return Err("unsafe_provider_api_identity");
    }
    let span = parse_span(id, object)?;
    Ok(Diagnostic {
        rule_id: id.to_owned(),
        api,
        severity: *severity,
        required_bump: bump.clone(),
        source_span: span,
    })
}
fn parse_span(
    id: &str,
    object: &serde_json::Value,
) -> std::result::Result<Option<ApiSpan>, &'static str> {
    Ok(
        match (
            object.get("span_filename"),
            object.get("span_begin_line"),
            object.get("span_end_line"),
        ) {
            (
                Some(serde_json::Value::Null),
                Some(serde_json::Value::Null),
                Some(serde_json::Value::Null),
            )
            | (None, None, None) => None,
            (Some(path), Some(start), Some(end)) => {
                let path = PathBuf::from(path.as_str().ok_or("unsafe_provider_span")?);
                let start_line = u32::try_from(start.as_u64().ok_or("unsafe_provider_span")?)
                    .map_err(|_| "unsafe_provider_span")?;
                let end_line = u32::try_from(end.as_u64().ok_or("unsafe_provider_span")?)
                    .map_err(|_| "unsafe_provider_span")?;
                if !safe_path(&path) || start_line == 0 || end_line < start_line {
                    return Err("unsafe_provider_span");
                }
                Some(ApiSpan {
                    side: if id == "function_missing" {
                        "baseline"
                    } else {
                        "provider_side_unspecified"
                    }
                    .to_owned(),
                    path,
                    start_line,
                    end_line,
                })
            }
            _ => return Err("unsupported_provider_span"),
        },
    )
}
/// Execute selected publishable-library comparisons against prebuilt immutable artifacts.
/// # Errors
/// Returns configuration errors for malformed declared scope, and filesystem publication errors.
pub fn run(plan: &crate::plan::ExecutionPlan, path: &Path) -> Result<SemverResult> {
    let workspace = &plan.view.workspace;
    let descriptor = read_input(workspace, path, 256 * 1024)?;
    let input = ComparisonInput::from_bytes(&descriptor)?;
    if plan.cargo_semver_input_sha256() != Some(digest(&descriptor).as_str()) {
        return Err(invalid("SemVer descriptor bytes changed since planning"));
    }
    if plan.cargo_semver_policy() != Some(input.policy_identity().as_str()) {
        return Err(invalid(
            "SemVer baseline/policy selection changed since planning",
        ));
    }
    let snapshot = CargoSnapshot::discover(workspace)?;
    let source = crate::enforcement::SourceSnapshot::discover(workspace);
    if source != plan.view.source {
        return Err(invalid("SemVer source revision changed since planning"));
    }
    let temporary = tempfile::tempdir().map_err(|e| EgolintError::requested_input(path, e))?;
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut provider = None;
    let mut packages = Vec::new();
    let mut consumed = BTreeMap::new();
    consumed.insert(path.to_path_buf(), descriptor);
    if let Some(snapshot) = &snapshot {
        for comparison in &input.comparisons {
            if !snapshot
                .packages
                .iter()
                .any(|p| p.manifest == comparison.manifest && p.name == comparison.package)
            {
                return Err(invalid(
                    "SemVer comparison selects a package outside the Cargo workspace scope",
                ));
            }
        }
        for package in &snapshot.packages {
            let comparison = input
                .comparisons
                .iter()
                .find(|c| c.manifest == package.manifest);
            let mut result = PackageResult {
                package: package.name.clone(),
                manifest: package.manifest.clone(),
                state: String::new(),
                current: comparison.and_then(|c| c.current.clone()),
                baseline: comparison.and_then(|c| c.baseline.clone()),
                diagnostics: Vec::new(),
            };
            if let Some(reason) = applicability(package, snapshot) {
                reason.clone_into(&mut result.state);
            } else if comparison.is_some_and(|c| c.first_release) {
                "first_release_declared".clone_into(&mut result.state);
            } else {
                result.state = compare_package(
                    workspace,
                    package,
                    &mut result,
                    source.as_ref(),
                    temporary.path(),
                    deadline,
                    &mut provider,
                    &mut consumed,
                )
                .unwrap_or_else(std::borrow::ToOwned::to_owned);
            }
            packages.push(result);
        }
    }
    if let Some(snapshot) = &snapshot {
        snapshot.verify(workspace)?;
    }
    for (path, bytes) in consumed {
        if read_input(workspace, &path, MAX_ARTIFACT)? != bytes {
            return Err(invalid("SemVer input changed during comparison"));
        }
    }
    if crate::enforcement::SourceSnapshot::discover(workspace) != source {
        return Err(invalid("SemVer source revision changed during comparison"));
    }
    let report = SemverReport {
        schema_version: 1,
        provider_version: VERSION.to_owned(),
        provider_sha256: PROVIDER_SHA256.to_owned(),
        provider_source_commit: "7b38a16f0c5d5b51d2bf1f8b0e84d57359bd78f5".to_owned(),
        comparison_mode: "prebuilt_rustdoc_only_no_consumer_build".to_owned(),
        producer_attestation: "not_verified_source_compiler_features_are_declared".to_owned(),
        packages,
    };
    let (tool, findings, bytes) = normalize_report(&report, path)?;
    write_report(plan, &bytes)?;
    Ok(SemverResult {
        tool,
        findings,
        report,
    })
}
fn write_report(plan: &crate::plan::ExecutionPlan, bytes: &[u8]) -> Result<()> {
    let workspace = &plan.view.workspace;
    plan.validate_report_path()?;
    let (target, parent) = crate::sarif::validated_report_target(&workspace.join(REPORT))?;
    let mut output = tempfile::NamedTempFile::new_in(&parent)
        .map_err(|e| EgolintError::requested_input(Path::new(REPORT), e))?;
    output
        .write_all(bytes)
        .and_then(|()| output.as_file_mut().sync_all())
        .map_err(|e| EgolintError::requested_input(Path::new(REPORT), e))?;
    plan.validate_report_path()?;
    let (checked, checked_parent) = crate::sarif::validated_report_target(&target)?;
    if checked != target || checked_parent != parent {
        return Err(invalid(
            "SemVer report destination changed before publication",
        ));
    }
    output
        .persist(&target)
        .map_err(|e| EgolintError::requested_input(Path::new(REPORT), e.error))?;
    Ok(())
}
fn normalize_report(
    report: &SemverReport,
    path: &Path,
) -> Result<(ToolResult, Vec<Finding>, Vec<u8>)> {
    let unavailable = report.packages.iter().any(|p| {
        !matches!(
            p.state.as_str(),
            "passed"
                | "findings"
                | "private_or_unpublished"
                | "binary_or_no_library"
                | "no_rust_library_api"
                | "first_release_declared"
        )
    });
    let applicable = report
        .packages
        .iter()
        .any(|p| matches!(p.state.as_str(), "passed" | "findings"));
    let bytes = serde_json::to_vec_pretty(report)?;
    let evidence=EvidenceReference{schema_version:1,kind:EvidenceKind::Other,path:PathBuf::from(REPORT),sha256:Some(digest(&bytes)),description:Some("Exact artifact hashes, declared producer provenance, baseline API spans and provider-qualified comparison states.".to_owned())};
    let mut findings = Vec::new();
    for package in &report.packages {
        for diagnostic in &package.diagnostics {
            let fingerprint = digest(
                format!(
                    "{}\0{}\0{}\0{}",
                    package.manifest.display(),
                    package.package,
                    diagnostic.rule_id,
                    diagnostic.api
                )
                .as_bytes(),
            );
            findings.push(Finding {
                schema_version: 1,
                id: format!("semver-{}", &fingerprint[..24]),
                rule: RuleIdentity {
                    tool_id: TOOL_ID.to_owned(),
                    rule_id: diagnostic.rule_id.clone(),
                },
                severity: diagnostic.severity,
                message: format!(
                    "{}: API {} requires a {} release relative to the selected baseline",
                    package.package, diagnostic.api, diagnostic.required_bump
                ),
                location: None,
                ownership: RuleOwnership {
                    owner: "egohygiene".to_owned(),
                    policy_source: POLICY.to_owned(),
                    configuration_path: Some(path.to_path_buf()),
                },
                fingerprint: Some(fingerprint),
                evidence: vec![evidence.clone()],
                suppressed_by: None,
            });
        }
    }
    let errors = findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .count() as u64;
    let warnings = findings.len() as u64 - errors;
    let tool = ToolResult {
        schema_version: 1,
        tool_id: TOOL_ID.to_owned(),
        owner: "egohygiene".to_owned(),
        policy_source: POLICY.to_owned(),
        status: if unavailable {
            ToolStatus::ExecutionError
        } else if errors > 0 {
            ToolStatus::FailedFindings
        } else if warnings > 0 {
            ToolStatus::PassedWithWarnings
        } else if applicable {
            ToolStatus::Passed
        } else {
            ToolStatus::NotApplicable
        },
        enforcement: Enforcement::Blocking,
        finding_count: errors,
        warning_count: warnings,
        duration_ms: None,
        evidence: vec![evidence],
    };
    Ok((tool, findings, bytes))
}
#[allow(clippy::too_many_arguments)]
fn compare_package(
    workspace: &Path,
    package: &CargoPackage,
    result: &mut PackageResult,
    source: Option<&crate::enforcement::SourceSnapshot>,
    temporary: &Path,
    deadline: Instant,
    provider: &mut Option<std::result::Result<PathBuf, &'static str>>,
    consumed: &mut BTreeMap<PathBuf, Vec<u8>>,
) -> std::result::Result<String, &'static str> {
    let baseline = result.baseline.as_ref().ok_or("baseline_unavailable")?;
    let current = result
        .current
        .as_ref()
        .ok_or("current_artifact_unavailable")?;
    if baseline.package != package.name || current.package != package.name {
        return Err("renamed_package_unsupported");
    }
    if package.version.as_deref() != Some(&current.version) {
        return Err("current_manifest_version_mismatch");
    }
    if !stable_version(&baseline.version) || !stable_version(&current.version) {
        return Err("prerelease_or_version_unsupported");
    }
    if version_numbers(&current.version) <= version_numbers(&baseline.version) {
        return Err("version_not_increased");
    }
    if baseline.rustc != current.rustc
        || baseline.rustc_commit != current.rustc_commit
        || baseline.target != current.target
        || baseline.features != current.features
        || baseline.format_version != current.format_version
    {
        return Err("incompatible_artifact_tuple");
    }
    if source.is_none_or(|s| s.commit != current.source_commit || s.dirty) {
        return Err("current_source_revision_unverified");
    }
    let library_name = package
        .document
        .get("lib")
        .and_then(|v| v.get("name"))
        .and_then(toml::Value::as_str)
        .map_or_else(|| package.name.replace('-', "_"), str::to_owned);
    let old = artifact_bytes(workspace, baseline, &library_name)?;
    let new = artifact_bytes(workspace, current, &library_name)?;
    let consumed_size = consumed.values().map(Vec::len).sum::<usize>();
    if consumed_size
        .saturating_add(old.len())
        .saturating_add(new.len())
        > 64 * 1024 * 1024
    {
        return Err("artifact_total_budget");
    }
    consumed.insert(baseline.rustdoc.clone(), old.clone());
    consumed.insert(current.rustdoc.clone(), new.clone());
    let provider = provider
        .get_or_insert_with(|| prepare_provider(temporary, deadline))
        .as_ref()
        .map_err(|reason| *reason)?;
    let old_path = temporary.join("baseline.json");
    let new_path = temporary.join("current.json");
    std::fs::write(&old_path, old).map_err(|_| "artifact_copy_failed")?;
    std::fs::write(&new_path, new).map_err(|_| "artifact_copy_failed")?;
    let mut cmd = command(provider, temporary);
    cmd.args(["--baseline-rustdoc"])
        .arg(&old_path)
        .arg("--current-rustdoc")
        .arg(&new_path)
        .args(["--color", "never", "-vv"]);
    let output = capture(cmd, deadline, 2 * 1024 * 1024).map_err(|failure| match failure {
        CaptureFailure::TimedOut => "provider_timed_out",
        CaptureFailure::OutputLimit => "provider_output_budget",
        _ => "provider_execution_failed",
    })?;
    result.diagnostics = parse_protocol(&output)?;
    Ok(if result.diagnostics.is_empty() {
        "passed"
    } else {
        "findings"
    }
    .to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(name: &str) -> Capture {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rust-semver");
        Capture {
            code: Some(if name == "breaking" { 100 } else { 0 }),
            stdout: std::fs::read(root.join(format!("{name}-stdout.txt"))).unwrap(),
            stderr: std::fs::read(root.join(format!("{name}-stderr.txt"))).unwrap(),
            duration_ms: 0,
        }
    }
    #[test]
    fn real_version_qualified_protocol_preserves_api_bump_and_baseline_span() {
        for name in ["nonbreaking", "major"] {
            assert!(parse_protocol(&sample(name)).unwrap().is_empty());
        }
        let values = parse_protocol(&sample("breaking")).unwrap();
        assert_eq!(values.len(), 1);
        assert_eq!(values[0].rule_id, "function_missing");
        assert_eq!(values[0].api, "semver_fixture::removed");
        assert_eq!(values[0].required_bump, "major");
        let span = values[0].source_span.as_ref().unwrap();
        assert_eq!(span.side, "baseline");
        assert_eq!(span.path, Path::new("src/lib.rs"));
        assert_eq!(span.start_line, 2);
    }
    #[test]
    fn incomplete_malformed_unknown_and_contradictory_output_never_pass() {
        let mut value = sample("breaking");
        value.code = Some(0);
        assert!(parse_protocol(&value).is_err());
        let mut value = sample("breaking");
        value.stdout.clear();
        assert!(parse_protocol(&value).is_err());
        let mut value = sample("breaking");
        value.stderr = b"clean".to_vec();
        assert!(parse_protocol(&value).is_err());
        let mut value = sample("breaking");
        value.stdout = String::from_utf8(value.stdout)
            .unwrap()
            .replace("src/lib.rs", "/private/source.rs")
            .into_bytes();
        assert!(parse_protocol(&value).is_err());
        let mut value = sample("breaking");
        value.code = Some(101);
        assert!(parse_protocol(&value).is_err());
        let mut value = sample("breaking");
        value.stdout = String::from_utf8(value.stdout)
            .unwrap()
            .replace("\"path\":", "\"unsupported_field\":")
            .replace("\"name\":", "\"unsupported_name\":")
            .into_bytes();
        assert!(parse_protocol(&value).is_err());
    }
    #[test]
    fn artifact_metadata_hash_and_qualified_tuple_are_independent_checks() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let path = PathBuf::from("tests/fixtures/rust-semver/nonbreaking/rustdoc.json");
        let bytes = std::fs::read(root.join(&path)).unwrap();
        let artifact = Artifact {
            package: "semver_fixture".to_owned(),
            version: "1.0.1".to_owned(),
            source_commit: "1".repeat(40),
            rustdoc: path,
            sha256: digest(&bytes),
            rustc: "1.97.1".to_owned(),
            rustc_commit: "8bab26f4f68e0e26f0bb7960be334d5b520ea452".to_owned(),
            target: "x86_64-unknown-linux-gnu".to_owned(),
            features: Vec::new(),
            format_version: 57,
        };
        assert!(artifact_bytes(root, &artifact, "semver_fixture").is_ok());
        let mut changed = artifact.clone();
        changed.sha256 = "0".repeat(64);
        assert_eq!(
            artifact_bytes(root, &changed, "semver_fixture").unwrap_err(),
            "artifact_hash_mismatch"
        );
        let mut changed = artifact.clone();
        changed.rustc = "1.99.1".to_owned();
        assert_eq!(
            artifact_bytes(root, &changed, "semver_fixture").unwrap_err(),
            "unsupported_rustdoc_toolchain"
        );
        let mut changed = artifact.clone();
        changed.target = "other-target".to_owned();
        assert_eq!(
            artifact_bytes(root, &changed, "semver_fixture").unwrap_err(),
            "unsupported_rustdoc_toolchain"
        );
        let mut changed = artifact;
        changed.version = "2.0.0".to_owned();
        assert_eq!(
            artifact_bytes(root, &changed, "semver_fixture").unwrap_err(),
            "artifact_metadata_mismatch"
        );
    }
    #[test]
    fn candidate_bytes_do_not_change_policy_but_baseline_selection_does() {
        let artifact = Artifact {
            package: "fixture".to_owned(),
            version: "1.0.1".to_owned(),
            source_commit: "1".repeat(40),
            rustdoc: "evidence/current.json".into(),
            sha256: "a".repeat(64),
            rustc: "1.97.1".to_owned(),
            rustc_commit: "8bab26f4f68e0e26f0bb7960be334d5b520ea452".to_owned(),
            target: "x86_64-unknown-linux-gnu".to_owned(),
            features: Vec::new(),
            format_version: 57,
        };
        let mut input = ComparisonInput {
            schema_version: 1,
            comparisons: vec![Comparison {
                package: "fixture".to_owned(),
                manifest: "Cargo.toml".into(),
                first_release: false,
                current: Some(artifact.clone()),
                baseline: Some(artifact),
            }],
        };
        let original = input.policy_identity();
        input.comparisons[0].current.as_mut().unwrap().sha256 = "b".repeat(64);
        input.comparisons[0].current.as_mut().unwrap().source_commit = "2".repeat(40);
        assert_eq!(original, input.policy_identity());
        input.comparisons[0].baseline.as_mut().unwrap().sha256 = "b".repeat(64);
        assert_ne!(original, input.policy_identity());
    }
}
