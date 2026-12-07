//! Canonical formatter ownership and bounded native package formatting checks.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::capabilities::{CapabilityConfig, CapabilityContext, glob_matches};
use crate::contracts::{
    Enforcement, Finding, RuleIdentity, RuleOwnership, Severity, SourceLocation, ToolResult,
    ToolStatus,
};
use crate::error::{EgolintError, Result};
use crate::plan::Operation;

/// Exact ownership bytes also participate in run/baseline policy identity.
pub const OWNERSHIP: &str = include_str!("../.config/formatters/ownership.v1.json");
const CATALOG: &str = include_str!("../.config/megalinter/v10-catalog.json");
const BIOME_CONFIG: &str = include_str!("../.config/lint/javascript/biome.package-quality.json");
const JS_PROFILE: &str = include_str!("../.config/rules/javascript-package-quality.v1.json");
/// Normalized result identity for the formatting-only host adapter.
pub const TOOL_ID: &str = "EGOLINT_BIOME_FORMAT";
const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;
const MAX_OUTPUT_BYTES: usize = 16 * 1024 * 1024;
const MAX_SOURCE_BYTES: usize = 256 * 1024 * 1024;

/// Validated, immutable selection captured during planning.
#[derive(Debug, Clone)]
pub struct PackageFormatting {
    package: PathBuf,
    excludes: Vec<String>,
    extensions: BTreeSet<String>,
    inputs: BTreeMap<PathBuf, Vec<u8>>,
    absent_inputs: BTreeSet<PathBuf>,
    version: String,
}

/// Actual formatting observation. Selection alone never produces this result.
pub struct FormatterResult {
    pub tool: ToolResult,
    pub findings: Vec<Finding>,
}

fn invalid(message: &str) -> EgolintError {
    EgolintError::Configuration(message.to_owned())
}

fn string_list(value: &Value) -> Result<Vec<String>> {
    value
        .as_array()
        .ok_or_else(|| invalid("invalid formatter ownership list"))?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| invalid("invalid formatter ownership item"))
        })
        .collect()
}

fn safe_relative(workspace: &Path, name: &str) -> Result<PathBuf> {
    let path = Path::new(name);
    if name.trim().is_empty()
        || name.contains('\\')
        || name.chars().any(char::is_control)
        || path.is_absolute()
        || path.components().any(|part| {
            !matches!(part, Component::Normal(_) | Component::CurDir) || part.as_os_str() == ".git"
        })
    {
        return Err(invalid(
            "formatter package path must remain inside the workspace",
        ));
    }
    let mut candidate = workspace.to_path_buf();
    for component in path.components() {
        if component == Component::CurDir {
            continue;
        }
        candidate.push(component);
        if std::fs::symlink_metadata(&candidate)
            .map_err(|error| invalid(&format!("formatter scope is inaccessible: {error}")))?
            .file_type()
            .is_symlink()
        {
            return Err(invalid("formatter scope may not contain symlinks"));
        }
    }
    Ok(candidate)
}

fn read_input(workspace: &Path, name: &str) -> Result<(PathBuf, Vec<u8>)> {
    let path = safe_relative(workspace, name)?;
    let metadata = std::fs::metadata(&path).map_err(|error| invalid(&error.to_string()))?;
    if !metadata.is_file() || metadata.len() > MAX_FILE_BYTES {
        return Err(invalid("formatter input must be a bounded regular file"));
    }
    let bytes = std::fs::read(&path).map_err(|error| invalid(&error.to_string()))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(invalid("formatter input changed beyond its byte budget"));
    }
    Ok((PathBuf::from(name), bytes))
}

fn optional_input(workspace: &Path, name: &str) -> Result<Option<(PathBuf, Vec<u8>)>> {
    match std::fs::symlink_metadata(workspace.join(name)) {
        Ok(_) => read_input(workspace, name).map(Some),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(invalid(&format!(
            "formatter input is inaccessible: {error}"
        ))),
    }
}

fn validate_pattern(pattern: &str) -> Result<()> {
    if pattern.trim().is_empty()
        || pattern.len() > 512
        || pattern.starts_with(['/', '!'])
        || pattern.contains('\\')
        || pattern.chars().any(char::is_control)
        || pattern.split('/').any(|part| part == "..")
    {
        return Err(invalid(
            "formatter exclusions must be portable bounded relative globs",
        ));
    }
    Ok(())
}

fn expand_pattern(pattern: &str) -> Result<Vec<String>> {
    validate_pattern(pattern)?;
    if pattern.contains(['[', ']', '(', ')']) {
        return Err(invalid(
            "formatter globs support only *, **, ?, and bounded brace alternatives",
        ));
    }
    let Some(open) = pattern.find('{') else {
        if pattern.contains('}') {
            return Err(invalid("formatter glob has an unmatched brace"));
        }
        return Ok(vec![pattern.to_owned()]);
    };
    let close = pattern[open..]
        .find('}')
        .map(|index| index + open)
        .ok_or_else(|| invalid("formatter glob has an unmatched brace"))?;
    let choices = &pattern[open + 1..close];
    if choices.contains('{') || !choices.contains(',') {
        return Err(invalid(
            "formatter globs require nonnested comma-separated brace alternatives",
        ));
    }
    let mut expanded = Vec::new();
    for choice in choices.split(',') {
        if choice.is_empty() {
            return Err(invalid(
                "formatter glob brace alternatives may not be empty",
            ));
        }
        expanded.extend(expand_pattern(&format!(
            "{}{choice}{}",
            &pattern[..open],
            &pattern[close + 1..]
        ))?);
        if expanded.len() > 128 {
            return Err(invalid("formatter glob exceeds 128 brace expansions"));
        }
    }
    Ok(expanded)
}

fn package_selection(workspace: &Path, policy: &Value) -> Result<Option<PackageFormatting>> {
    let manifest_name = policy["package_profile"]["manifest"]
        .as_str()
        .ok_or_else(|| invalid("missing formatter manifest name"))?;
    let Some((manifest_path, bytes)) = optional_input(workspace, manifest_name)? else {
        return Ok(None);
    };
    let manifest: Value = serde_json::from_slice(&bytes)?;
    let object = manifest
        .as_object()
        .ok_or_else(|| invalid("formatter package manifest must be an object"))?;
    if object.keys().any(|key| {
        ![
            "$schema",
            "schema_version",
            "profile",
            "package_path",
            "publication",
            "ignore",
        ]
        .contains(&key.as_str())
    }) || object
        .get("$schema")
        .is_some_and(|value| !value.is_string())
        || manifest["schema_version"] != 1
        || !matches!(manifest["profile"].as_str(), Some("base" | "react-library"))
        || !matches!(manifest["publication"].as_str(), Some("private" | "npm"))
    {
        return Err(invalid(
            "invalid JavaScript package-quality formatter manifest",
        ));
    }
    let name = manifest["package_path"]
        .as_str()
        .ok_or_else(|| invalid("formatter package_path must be a string"))?;
    let package = safe_relative(workspace, name)?;
    if !package.is_dir() {
        return Err(invalid("formatter package_path must identify a directory"));
    }
    let relative = package
        .strip_prefix(workspace)
        .map_err(|_| invalid("formatter package escapes workspace"))?
        .to_path_buf();
    let package_name = relative.join("package.json");
    let (metadata_path, metadata_bytes) = read_input(workspace, &package_name.to_string_lossy())?;
    let metadata: Value = serde_json::from_slice(&metadata_bytes)?;
    if !metadata.is_object()
        || (manifest["publication"] == "private") != (metadata["private"] == true)
    {
        return Err(invalid(
            "formatter publication conflicts with package.json private state",
        ));
    }
    let mut inputs = BTreeMap::from([(manifest_path, bytes), (metadata_path, metadata_bytes)]);
    let mut excludes = Vec::new();
    if let Some(ignore) = manifest.get("ignore") {
        let patterns = string_list(ignore)?;
        if patterns.len() > 128 || patterns.iter().collect::<BTreeSet<_>>().len() != patterns.len()
        {
            return Err(invalid(
                "formatter manifest ignore needs at most 128 unique patterns",
            ));
        }
        for pattern in patterns {
            excludes.extend(expand_pattern(&pattern)?);
        }
    }
    append_exclusions(&policy["exclusions"], &mut excludes)?;
    let absent_inputs = read_overlay(workspace, policy, &mut excludes, &mut inputs)?;
    let mut extensions = BTreeSet::new();
    for class in policy["file_classes"]
        .as_array()
        .ok_or_else(|| invalid("invalid formatter file classes"))?
    {
        if class["package_formatter"] == "biome" {
            extensions.extend(string_list(&class["extensions"])?);
        }
    }
    let profile: Value = serde_json::from_str(JS_PROFILE)?;
    let version = profile["adapters"]["biome"]["version"]
        .as_str()
        .ok_or_else(|| invalid("missing pinned Biome version"))?
        .to_owned();
    Ok(Some(PackageFormatting {
        package: relative,
        excludes,
        extensions,
        inputs,
        absent_inputs,
        version,
    }))
}

fn read_overlay(
    workspace: &Path,
    policy: &Value,
    excludes: &mut Vec<String>,
    inputs: &mut BTreeMap<PathBuf, Vec<u8>>,
) -> Result<BTreeSet<PathBuf>> {
    let name = policy["repository_overlay"]
        .as_str()
        .ok_or_else(|| invalid("missing formatter overlay name"))?;
    let Some((path, bytes)) = optional_input(workspace, name)? else {
        return Ok(BTreeSet::from([PathBuf::from(name)]));
    };
    let overlay: Value = serde_json::from_slice(&bytes)?;
    let object = overlay
        .as_object()
        .ok_or_else(|| invalid("invalid formatter overlay"))?;
    if overlay["schema_version"] != 1
        || object
            .keys()
            .any(|key| !["$schema", "schema_version", "exclusions"].contains(&key.as_str()))
    {
        return Err(invalid("invalid repository formatter overlay"));
    }
    append_exclusions(&overlay["exclusions"], excludes)?;
    inputs.insert(path, bytes);
    Ok(BTreeSet::new())
}

fn append_exclusions(value: &Value, patterns: &mut Vec<String>) -> Result<()> {
    for exclusion in value
        .as_array()
        .ok_or_else(|| invalid("invalid formatter exclusions"))?
    {
        let object = exclusion
            .as_object()
            .ok_or_else(|| invalid("invalid formatter exception"))?;
        if object.len() != 2
            || !object.contains_key("patterns")
            || exclusion["reason"]
                .as_str()
                .is_none_or(|reason| reason.trim().is_empty())
        {
            return Err(invalid(
                "formatter exceptions require only patterns and a reason",
            ));
        }
        let additional = string_list(&exclusion["patterns"])?;
        if additional.is_empty() {
            return Err(invalid("formatter exception pattern list may not be empty"));
        }
        for pattern in additional {
            patterns.extend(expand_pattern(&pattern)?);
        }
    }
    Ok(())
}

/// Configure only selected built-in engine formatting. Explicit replacement
/// `MegaLinter` policy remains caller-owned. Fixes are explicit selections and
/// retain separate semantic lint-fix operations without default competition.
///
/// # Errors
/// Invalid relevant manifests, path aliases and competing fixes fail closed.
pub fn configure(
    workspace: &Path,
    operation: Operation,
    requested: &[String],
    built_in_policy: bool,
    native_only: bool,
    environment: &mut BTreeMap<String, String>,
) -> Result<Option<PackageFormatting>> {
    let policy: Value = serde_json::from_str(OWNERSHIP)?;
    let explicit: BTreeSet<_> = requested
        .iter()
        .map(|value| value.to_ascii_uppercase())
        .collect();
    if operation == Operation::Fix {
        validate_fix_selection(&policy, &explicit)?;
    }
    if !built_in_policy || native_only {
        return Ok(None);
    }
    let mut disabled: BTreeSet<String> = environment
        .get("DISABLE_LINTERS")
        .into_iter()
        .flat_map(|value| value.split(','))
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect();
    disabled.extend(
        string_list(&policy["megalinter"]["compatibility_only"])?
            .into_iter()
            .filter(|id| !explicit.contains(id)),
    );
    environment.insert(
        "DISABLE_LINTERS".to_owned(),
        disabled.iter().cloned().collect::<Vec<_>>().join(","),
    );
    let catalog: Value = serde_json::from_str(CATALOG)?;
    let cpp_extensions = string_list(&catalog["tools"]["CPP_CLANG_FORMAT"]["file_extensions"])?;
    environment.insert(
        "CPP_CLANG_FORMAT_FILE_EXTENSIONS".to_owned(),
        cpp_extensions
            .into_iter()
            .filter(|extension| extension != ".h")
            .collect::<Vec<_>>()
            .join(","),
    );
    if operation == Operation::Fix {
        return Ok(None);
    }
    let selected: BTreeSet<_> = environment
        .get("ENABLE_LINTERS")
        .into_iter()
        .flat_map(|value| value.split(','))
        .collect();
    let overlap = string_list(&policy["megalinter"]["package_scope_exclusions"])?;
    if !overlap
        .iter()
        .any(|id| selected.contains(id.as_str()) && !disabled.contains(id))
    {
        return Ok(None);
    }
    let Some(selection) = package_selection(workspace, &policy)? else {
        return Ok(None);
    };
    let prefix = selection.package.to_string_lossy().replace('\\', "/");
    let exclusion = if prefix.is_empty() {
        ".*".to_owned()
    } else {
        let escaped = prefix
            .chars()
            .fold(String::new(), |mut escaped, character| {
                if ".^$*+?()[]{}|\\".contains(character) {
                    escaped.push('\\');
                }
                escaped.push(character);
                escaped
            });
        // Native plans mount this exact workspace at /tmp/lint. Match either
        // engine-relative input or that absolute mount, never an arbitrary
        // later directory with the same package suffix.
        format!("^(?:/tmp/lint/)?(?:\\./)?{escaped}/")
    };
    for id in overlap {
        let key = format!("{id}_FILTER_REGEX_EXCLUDE");
        let combined = environment.get(&key).map_or_else(
            || exclusion.clone(),
            |existing| format!("(?:{existing})|(?:{exclusion})"),
        );
        environment.insert(key, combined);
    }
    Ok(Some(selection))
}

fn validate_fix_selection(policy: &Value, requested: &BTreeSet<String>) -> Result<()> {
    let catalog: Value = serde_json::from_str(CATALOG)?;
    let mut formatters = BTreeSet::new();
    for class in policy["file_classes"]
        .as_array()
        .ok_or_else(|| invalid("invalid formatter classes"))?
    {
        formatters.extend(string_list(&class["megalinter_ids"])?);
    }
    formatters.extend(string_list(&policy["megalinter"]["compatibility_only"])?);
    let mut seen = BTreeMap::new();
    for id in requested {
        // Explicit semantic fixes remain separate operations; they do not
        // become a default layout owner merely because they can rewrite code.
        if !formatters.contains(id) {
            continue;
        }
        for extension in string_list(&catalog["tools"][id]["file_extensions"])? {
            if extension == ".h" && id == "CPP_CLANG_FORMAT" {
                continue;
            }
            if let Some(previous) = seen.insert(extension.clone(), id) {
                return Err(invalid(&format!(
                    "competing fix formatters {previous} and {id} for {extension}; select one canonical owner"
                )));
            }
        }
    }
    Ok(())
}

impl PackageFormatting {
    /// Hash the exact policy, canonical config and validated mutable inputs.
    #[must_use]
    pub fn policy_sha256(&self) -> String {
        let mut digest = Sha256::new();
        digest.update(OWNERSHIP.as_bytes());
        digest.update(BIOME_CONFIG.as_bytes());
        digest.update(JS_PROFILE.as_bytes());
        for (name, bytes) in &self.inputs {
            digest.update(name.to_string_lossy().as_bytes());
            digest.update([0]);
            digest.update(bytes);
            digest.update([0]);
        }
        for name in &self.absent_inputs {
            digest.update(name.to_string_lossy().as_bytes());
            digest.update(b"\0absent\0");
        }
        format!("{:x}", digest.finalize())
    }

    /// Source metadata selecting this native check; selection is not execution.
    #[must_use]
    pub fn decision(&self) -> crate::capabilities::CapabilityDecision {
        use crate::capabilities::{CapabilityDecision, CapabilityState, Placement};
        let available = crate::capabilities::executable_available("biome");
        CapabilityDecision {
            id: TOOL_ID.to_owned(),
            version: self.version.clone(),
            provider: "formatter".to_owned(),
            placement: Placement::Native,
            available,
            applicable: true,
            state: if available {
                CapabilityState::Selected
            } else {
                CapabilityState::Unavailable
            },
            reason: "declared_package_uses_pinned_host_biome_formatting_only".to_owned(),
        }
    }

    fn verify_inputs(&self, workspace: &Path) -> Result<()> {
        for (name, expected) in &self.inputs {
            if read_input(workspace, &name.to_string_lossy())?.1 != *expected {
                return Err(invalid("formatter ownership inputs changed after planning"));
            }
        }
        for name in &self.absent_inputs {
            if optional_input(workspace, &name.to_string_lossy())?.is_some() {
                return Err(invalid("formatter ownership inputs changed after planning"));
            }
        }
        Ok(())
    }

    fn selected_paths(&self, workspace: &Path) -> Result<Vec<PathBuf>> {
        let context = CapabilityContext::discover(workspace, &CapabilityConfig::default())?;
        Ok(context
            .paths
            .into_iter()
            .filter_map(|name| {
                let path = Path::new(&name);
                let extension = format!(".{}", path.extension()?.to_str()?);
                (path.starts_with(&self.package)
                    && self.extensions.contains(&extension)
                    && !self
                        .excludes
                        .iter()
                        .any(|pattern| glob_matches(pattern, &name)))
                .then_some(PathBuf::from(name))
            })
            .collect())
    }

    /// Execute the exact pinned native formatter on bounded stdin. Missing
    /// tools, malformed source and changed inputs produce blocking incomplete
    /// results; a declaration can never create a clean formatting verdict.
    #[must_use]
    pub fn run(&self, workspace: &Path) -> FormatterResult {
        match self.run_checked(workspace) {
            Ok(result) => result,
            Err(error) => {
                let finding = finding(
                    None,
                    "EGO-FORMAT-EXECUTION-001",
                    &format!(
                        "Package formatting was not completed: {error}. Install the pinned Biome toolchain or run the documented formatting task; no clean result is claimed."
                    ),
                );
                FormatterResult {
                    tool: tool(ToolStatus::ExecutionError, 1),
                    findings: vec![finding],
                }
            }
        }
    }

    fn run_checked(&self, workspace: &Path) -> Result<FormatterResult> {
        self.verify_inputs(workspace)?;
        let paths = self.selected_paths(workspace)?;
        if paths.is_empty() {
            return Ok(FormatterResult {
                tool: tool(ToolStatus::NotApplicable, 0),
                findings: vec![],
            });
        }
        let version = execute(workspace, &["--version".to_owned()], &[])?;
        let version = std::str::from_utf8(&version)
            .map_err(|_| invalid("host Biome returned a malformed version"))?
            .trim();
        if version != format!("Version: {}", self.version) && version != self.version {
            return Err(invalid(
                "host Biome version differs from the pinned package-quality profile",
            ));
        }
        let temporary = tempfile::tempdir().map_err(|error| invalid(&error.to_string()))?;
        let config_path = temporary.path().join("biome.json");
        let mut config: Value = serde_json::from_str(BIOME_CONFIG)?;
        config
            .as_object_mut()
            .ok_or_else(|| invalid("invalid pinned Biome config"))?
            .remove("$schema");
        // Stdin selection has already applied the same matrix/manifest scopes.
        // Keep formatting separate from the #13 import-organization assist.
        config["formatter"]["useEditorconfig"] = Value::Bool(false);
        std::fs::write(&config_path, serde_json::to_vec(&config)?)
            .map_err(|error| invalid(&error.to_string()))?;
        let mut findings = Vec::new();
        let mut total = 0;
        let mut source_digests = BTreeMap::new();
        for path in &paths {
            let source = read_input(workspace, &path.to_string_lossy())?.1;
            source_digests.insert(path.clone(), Sha256::digest(&source));
            total += source.len();
            if total > MAX_SOURCE_BYTES {
                return Err(invalid(
                    "native formatter source exceeds its total byte budget",
                ));
            }
            let formatted = execute(
                workspace,
                &[
                    "format".to_owned(),
                    "--colors=off".to_owned(),
                    "--config-path".to_owned(),
                    config_path.to_string_lossy().into_owned(),
                    "--stdin-file-path".to_owned(),
                    workspace.join(path).to_string_lossy().into_owned(),
                ],
                &source,
            )?;
            if read_input(workspace, &path.to_string_lossy())?.1 != source {
                return Err(invalid("source changed during a formatting-only check"));
            }
            if formatted != source {
                findings.push(finding(Some(path.clone()), "EGO-FORMAT-BIOME-001", "Canonical Biome formatting differs; generate and review an isolated formatting preview."));
            }
        }
        self.verify_sources(workspace, &paths, &source_digests)?;
        self.verify_inputs(workspace)?;
        let count = findings.len() as u64;
        Ok(FormatterResult {
            tool: tool(
                if count == 0 {
                    ToolStatus::Passed
                } else {
                    ToolStatus::FailedFindings
                },
                count,
            ),
            findings,
        })
    }

    fn verify_sources(
        &self,
        workspace: &Path,
        paths: &[PathBuf],
        digests: &BTreeMap<PathBuf, sha2::digest::Output<Sha256>>,
    ) -> Result<()> {
        if self.selected_paths(workspace)? != paths {
            return Err(invalid(
                "formatter source inventory changed during execution",
            ));
        }
        for (path, expected) in digests {
            if &Sha256::digest(read_input(workspace, &path.to_string_lossy())?.1) != expected {
                return Err(invalid("formatter source changed during execution"));
            }
        }
        Ok(())
    }
}

fn tool(status: ToolStatus, count: u64) -> ToolResult {
    ToolResult {
        schema_version: 1,
        tool_id: TOOL_ID.to_owned(),
        owner: "egohygiene/egolint".to_owned(),
        policy_source: "egolint/formatter-ownership/v1".to_owned(),
        status,
        enforcement: Enforcement::Blocking,
        finding_count: count,
        warning_count: 0,
        duration_ms: None,
        evidence: Vec::new(),
    }
}

fn finding(path: Option<PathBuf>, rule: &str, message: &str) -> Finding {
    let fingerprint = format!(
        "{:x}",
        Sha256::digest(format!(
            "{rule}:{}",
            path.as_ref()
                .map_or_else(String::new, |path| path.to_string_lossy().into_owned())
        ))
    );
    Finding {
        schema_version: 1,
        id: format!("{rule}-{fingerprint}"),
        rule: RuleIdentity {
            tool_id: TOOL_ID.to_owned(),
            rule_id: rule.to_owned(),
        },
        severity: Severity::Error,
        message: message.to_owned(),
        location: path.map(|path| SourceLocation {
            path,
            start_line: None,
            start_column: None,
            end_line: None,
            end_column: None,
        }),
        ownership: RuleOwnership {
            owner: "egohygiene/egolint".to_owned(),
            policy_source: "egolint/formatter-ownership/v1".to_owned(),
            configuration_path: Some(PathBuf::from(".config/formatters/ownership.v1.json")),
        },
        fingerprint: Some(fingerprint),
        evidence: Vec::new(),
        suppressed_by: None,
    }
}

fn capture(mut stream: impl Read) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut buffer = [0; 8192];
    loop {
        let count = stream.read(&mut buffer)?;
        if count == 0 {
            return Ok(bytes);
        }
        if bytes.len() + count > MAX_OUTPUT_BYTES {
            return Err(std::io::Error::other(
                "formatter output exceeds byte budget",
            ));
        }
        bytes.extend_from_slice(&buffer[..count]);
    }
}

fn execute(workspace: &Path, arguments: &[String], input: &[u8]) -> Result<Vec<u8>> {
    let mut child = Command::new("biome")
        .args(arguments)
        .current_dir(workspace)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| invalid("pinned host Biome executable is unavailable"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| invalid("formatter stdout unavailable"))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| invalid("formatter stderr unavailable"))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| invalid("formatter stdin unavailable"))?;
    let payload = input.to_vec();
    let writer = thread::spawn(move || stdin.write_all(&payload));
    let output = thread::spawn(move || capture(stdout));
    let errors = thread::spawn(move || capture(stderr));
    let deadline = Instant::now() + Duration::from_secs(30);
    let status = loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| invalid(&error.to_string()))?
        {
            break status;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            let _ = writer.join();
            let _ = output.join();
            let _ = errors.join();
            return Err(invalid("native formatter exceeded its execution deadline"));
        }
        thread::sleep(Duration::from_millis(10));
    };
    let written = writer
        .join()
        .map_err(|_| invalid("formatter input worker failed"))?;
    let output = output
        .join()
        .map_err(|_| invalid("formatter output worker failed"))?
        .map_err(|error| invalid(&error.to_string()))?;
    let errors = errors
        .join()
        .map_err(|_| invalid("formatter error worker failed"))?
        .map_err(|error| invalid(&error.to_string()))?;
    if !status.success() {
        // Raw diagnostics may include private source content. Preserve only the
        // status and a useful category in public normalized findings.
        return Err(invalid(&format!(
            "pinned formatter rejected input or configuration (status {}; diagnostic bytes {})",
            status.code().unwrap_or(-1),
            errors.len()
        )));
    }
    written.map_err(|error| invalid(&error.to_string()))?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(workspace: &Path, package: &str) {
        std::fs::create_dir_all(workspace.join(package)).unwrap();
        std::fs::write(
            workspace.join(package).join("package.json"),
            "{\"private\":true}",
        )
        .unwrap();
        std::fs::write(workspace.join("egolint.javascript-package-quality.json"), serde_json::to_vec(&serde_json::json!({"schema_version":1,"profile":"base","package_path":package,"publication":"private","ignore":[]})).unwrap()).unwrap();
    }

    #[test]
    fn formatter_globs_have_bounded_explicit_language_and_slash_semantics() {
        assert_eq!(
            expand_pattern("web/*.{js,ts}").unwrap(),
            ["web/*.js", "web/*.ts"]
        );
        assert!(!glob_matches("web/*.js", "web/nested/input.js"));
        assert!(glob_matches("web/**/*.js", "web/nested/input.js"));
        for pattern in [
            "**/[ab].js",
            "**/@(x|y).js",
            "**/*.{js}",
            "**/*.{a,{b,c}}",
            "**/*.js}",
        ] {
            assert!(expand_pattern(pattern).is_err(), "{pattern}");
        }
        assert!(
            expand_pattern("*.{a,b,c,d,e,f,g,h,i,j,k,l,m}.{a,b,c,d,e,f,g,h,i,j,k,l,m}").is_err()
        );
    }

    #[test]
    #[ignore = "requires the real pinned host Biome toolchain; run explicitly for provider qualification"]
    fn real_pinned_biome_checks_drift_clean_syntax_and_preserves_source() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        package(root, ".");
        let policy = serde_json::from_str(OWNERSHIP).unwrap();
        for name in ["package.json", "egolint.javascript-package-quality.json"] {
            let source = std::fs::read(root.join(name)).unwrap();
            let config = tempfile::tempdir().unwrap();
            let mut canonical: Value = serde_json::from_str(BIOME_CONFIG).unwrap();
            canonical.as_object_mut().unwrap().remove("$schema");
            std::fs::write(
                config.path().join("biome.json"),
                serde_json::to_vec(&canonical).unwrap(),
            )
            .unwrap();
            let formatted = execute(
                root,
                &[
                    "format".to_owned(),
                    "--config-path".to_owned(),
                    config.path().to_string_lossy().into_owned(),
                    "--stdin-file-path".to_owned(),
                    root.join(name).to_string_lossy().into_owned(),
                ],
                &source,
            )
            .unwrap();
            std::fs::write(root.join(name), formatted).unwrap();
        }
        // Rebind the actual formatted manifest/package bytes before checking.
        let selected = package_selection(root, &policy).unwrap().unwrap();
        std::fs::write(root.join("source.js"), "const value={a:1};\n").unwrap();
        let before = std::fs::read(root.join("source.js")).unwrap();
        let drift = selected.run(root);
        assert_eq!(
            drift.tool.status,
            ToolStatus::FailedFindings,
            "{:?}",
            drift.findings
        );
        assert_eq!(drift.tool.finding_count, 1);
        assert_eq!(std::fs::read(root.join("source.js")).unwrap(), before);
        std::fs::write(root.join("source.js"), "const value = { a: 1 };\n").unwrap();
        assert_eq!(selected.run(root).tool.status, ToolStatus::Passed);
        std::fs::write(root.join("source.js"), "const = ;\n").unwrap();
        assert_eq!(selected.run(root).tool.status, ToolStatus::ExecutionError);
        assert_eq!(
            std::fs::read(root.join("source.js")).unwrap(),
            b"const = ;\n"
        );
    }

    #[test]
    fn ownership_relevance_and_explicit_fix_boundaries() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(
            directory
                .path()
                .join("egolint.javascript-package-quality.json"),
            "not json",
        )
        .unwrap();
        let mut unrelated =
            BTreeMap::from([("ENABLE_LINTERS".to_owned(), "PYTHON_BANDIT".to_owned())]);
        assert!(
            configure(
                directory.path(),
                Operation::Check,
                &[],
                true,
                false,
                &mut unrelated
            )
            .unwrap()
            .is_none()
        );
        let mut relevant =
            BTreeMap::from([("ENABLE_LINTERS".to_owned(), "JSON_PRETTIER".to_owned())]);
        assert!(
            configure(
                directory.path(),
                Operation::Check,
                &[],
                true,
                true,
                &mut relevant
            )
            .unwrap()
            .is_none()
        );
        assert!(
            configure(
                directory.path(),
                Operation::Check,
                &[],
                false,
                false,
                &mut relevant
            )
            .unwrap()
            .is_none()
        );
        assert!(
            configure(
                directory.path(),
                Operation::Check,
                &[],
                true,
                false,
                &mut relevant
            )
            .is_err()
        );
        let policy = serde_json::from_str(OWNERSHIP).unwrap();
        assert!(
            validate_fix_selection(&policy, &BTreeSet::from(["PYTHON_RUFF".to_owned()])).is_ok()
        );
        assert!(
            validate_fix_selection(&policy, &BTreeSet::from(["PYTHON_BLACK".to_owned()])).is_ok()
        );
        assert!(
            validate_fix_selection(
                &policy,
                &BTreeSet::from(["PYTHON_BLACK".to_owned(), "PYTHON_RUFF_FORMAT".to_owned()])
            )
            .is_err()
        );
    }

    #[test]
    fn nested_scope_exclusions_and_mutable_identity_are_bound() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        package(root, "packages/app");
        std::fs::write(root.join("packages/app/app.js"), "let x=1").unwrap();
        std::fs::write(root.join("outside.json"), "{}").unwrap();
        let mut env = BTreeMap::from([("ENABLE_LINTERS".to_owned(), "JSON_PRETTIER".to_owned())]);
        let selected = configure(root, Operation::Check, &[], true, false, &mut env)
            .unwrap()
            .unwrap();
        assert_eq!(
            env["JSON_PRETTIER_FILTER_REGEX_EXCLUDE"],
            "^(?:/tmp/lint/)?(?:\\./)?packages/app/"
        );
        let paths = selected.selected_paths(root).unwrap();
        assert!(paths.contains(&PathBuf::from("packages/app/app.js")));
        assert!(!paths.contains(&PathBuf::from("outside.json")));
        let original = selected.policy_sha256();
        std::fs::write(
            root.join("packages/app/package.json"),
            "{\"private\":true,\"name\":\"changed\"}",
        )
        .unwrap();
        assert!(selected.verify_inputs(root).is_err());
        let changed = package_selection(root, &serde_json::from_str(OWNERSHIP).unwrap())
            .unwrap()
            .unwrap();
        assert_ne!(original, changed.policy_sha256());
    }

    #[test]
    fn invalid_manifest_types_and_ignores_fail_closed() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        package(root, ".");
        let path = root.join("egolint.javascript-package-quality.json");
        let original: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        for (key, value) in [
            ("profile", serde_json::json!([])),
            ("publication", serde_json::json!({})),
            ("ignore", serde_json::json!(["../outside/**"])),
            ("ignore", serde_json::json!(["x", "x"])),
            ("ignore", serde_json::json!(["path\\file"])),
        ] {
            let mut mutated = original.clone();
            mutated[key] = value;
            std::fs::write(&path, serde_json::to_vec(&mutated).unwrap()).unwrap();
            assert!(
                package_selection(root, &serde_json::from_str(OWNERSHIP).unwrap()).is_err(),
                "{key}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn dangling_manifest_and_symlink_scopes_are_rejected() {
        use std::os::unix::fs::symlink;
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        symlink(
            "missing.json",
            root.join("egolint.javascript-package-quality.json"),
        )
        .unwrap();
        assert!(package_selection(root, &serde_json::from_str(OWNERSHIP).unwrap()).is_err());
        std::fs::remove_file(root.join("egolint.javascript-package-quality.json")).unwrap();
        package(root, ".");
        std::fs::remove_file(root.join("package.json")).unwrap();
        symlink("missing.json", root.join("package.json")).unwrap();
        assert!(package_selection(root, &serde_json::from_str(OWNERSHIP).unwrap()).is_err());
    }
}
