// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

//! Safe container execution-plan construction.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::thread;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::capabilities::{
    CapabilityContext, CapabilityDecision, CapabilityRegistry, CapabilityState, Placement,
};
use crate::config::{CONFIG_VERSION, Profile, ResolvedConfig, Runtime};
use crate::contracts::CONTRACT_VERSION;
use crate::error::{EgolintError, Result};

const CONTAINER_WORKSPACE: &str = "/tmp/lint";
/// Fixed workspace-relative location for all engine and Egolint reports.
pub const REPORT_DIRECTORY: &str = ".reports/egolint";
/// Private, bounded adapter output retained for runtime diagnostics.
pub const ADAPTER_LOG: &str = "mega-linter-adapter.log";

const MAX_ADAPTER_STREAM_BYTES: usize = 512 * 1024;

/// Fixed run-owned artifacts that must never survive into a later execution.
///
/// Other files under the reserved report boundary are private diagnostic
/// evidence and may be retained. These names feed Egolint's normalized public
/// contracts, so every report-producing invocation starts by removing them.
const RUN_OWNED_ARTIFACTS: &[&str] = &[
    ADAPTER_LOG,
    "mega-linter.log",
    "mega-linter-report.json",
    "mega-linter-report.sarif",
    "run.json",
    "egolint.sarif",
    "debt.json",
    "debt.md",
    "fixes.patch",
    "formatter-preview.json",
    "repository-continuity.json",
    "repository-intelligence.json",
    "repository-presentation.json",
    "repository-release.json",
    "repository-gitignore.json",
    "cargo-machete.json",
    "rust-semver.json",
    "epubcheck.json",
];

/// Requested lint operation and its workspace write capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    /// Analyze without granting broad workspace writes.
    Check,
    /// Explicitly allow tools to update workspace files.
    Fix,
}

/// Per-run options that do not belong in persistent configuration.
#[derive(Debug, Clone, Default)]
pub struct PlanOptions {
    /// Explicit artifact comparison selection; validation happens before execution.
    pub release_comparison: bool,
    /// Semantic comparison policy captured before execution, excluding candidate bytes.
    pub cargo_semver_policy: Option<String>,
    /// Exact per-run selection freshness, deliberately excluded from policy identity.
    pub cargo_semver_input_sha256: Option<String>,
    /// Native-only validation does not select or require external formatting.
    pub native_only: bool,
    /// Explicit policy inputs whose reviewed bytes bind a ratchet comparison.
    pub policy_inputs: Vec<PathBuf>,
    /// Typed policy decisions independent of mutable source or evaluation dates.
    pub policy_overrides: Vec<String>,
    /// Explicit or observed invocation provenance.
    pub invocation: crate::enforcement::Invocation,
    /// Force changed-file behavior independently of the named profile.
    pub changed_only: bool,
    /// Explicit `MegaLinter` linter selections.
    pub enable_linters: Vec<String>,
    /// Explicit `MegaLinter` linter exclusions.
    pub disable_linters: Vec<String>,
    /// Native policies explicitly selected through typed CLI options.
    pub declared_capabilities: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct BuiltInProfileSnapshot {
    selected: Vec<String>,
}

/// Public, redacted execution plan suitable for JSON output.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub struct PlanView {
    /// Output contract version.
    #[schemars(schema_with = "crate::contracts::contract_version_schema")]
    pub schema_version: u32,
    /// Check or fix capability.
    pub operation: Operation,
    /// Selected named profile.
    pub profile: Profile,
    /// Container runtime executable.
    pub runtime: String,
    /// Immutable or tagged image reference requested by configuration.
    pub image: String,
    /// Canonical host workspace.
    pub workspace: PathBuf,
    /// Workspace-relative report directory.
    pub report_directory: PathBuf,
    /// Ordered configuration provenance.
    pub config_sources: Vec<String>,
    /// Redacted argument vector. This is evidence, not shell syntax.
    pub argv: Vec<String>,
    /// Availability, applicability and selection reasons for compiled capabilities.
    pub capabilities: Vec<CapabilityDecision>,
    /// Adoption mode is independent of the selected profile.
    pub enforcement_mode: crate::enforcement::EnforcementMode,
    pub invocation: crate::enforcement::Invocation,
    pub source: Option<crate::enforcement::SourceSnapshot>,
    /// Effective policy identity excludes adoption-mode/baseline self-references.
    pub policy_sha256: String,
}

/// Internal plan containing both public evidence and unredacted argv.
#[derive(Debug, Clone)]
pub struct ExecutionPlan {
    /// Shareable plan view.
    pub view: PlanView,
    argv: Vec<OsString>,
    report_path: PathBuf,
    formatter: Option<crate::formatters::PackageFormatting>,
    cargo_machete: Option<crate::cargo_projects::CargoSnapshot>,
    cargo_semver_policy: Option<String>,
    cargo_semver_input_sha256: Option<String>,
}

impl ExecutionPlan {
    /// Build a safe plan without invoking a shell.
    ///
    /// # Errors
    ///
    /// Returns an error when configuration is unsafe, a path escapes the
    /// workspace, a requested file is unavailable, or no required runtime is
    /// installed.
    pub fn build(
        workspace: &Path,
        resolved: &ResolvedConfig,
        operation: Operation,
        options: &PlanOptions,
        require_runtime: bool,
    ) -> Result<Self> {
        let workspace = canonical_directory(workspace)?;
        if resolved.config.config_version != CONFIG_VERSION {
            return Err(EgolintError::Configuration(format!(
                "config-version must equal {CONFIG_VERSION}"
            )));
        }
        crate::config::validate_image_reference(&resolved.config.image)?;
        crate::config::validate_adapter_environment(&resolved.config.environment)?;
        let runtime = resolve_runtime(resolved.config.runtime, false)?;
        let report_relative = PathBuf::from(REPORT_DIRECTORY);
        let report_path = workspace.join(&report_relative);
        validate_report_directory(&workspace, &report_path)?;
        let megalinter_config = resolve_megalinter_config(
            &workspace,
            resolved.config.megalinter_config.as_deref(),
            resolved.config.profile,
        )?;

        let container_report = container_relative_path(&report_relative, "report-directory")?;
        let mut environment = build_environment(
            resolved,
            operation,
            options,
            megalinter_config,
            &container_report,
        )?;
        let mut capabilities =
            resolve_capabilities(&workspace, resolved, operation, options, &mut environment)?;
        let formatter =
            configure_formatters(&workspace, resolved, operation, options, &mut environment)?;
        if let Some(formatter) = &formatter {
            capabilities.push(formatter.decision());
        }
        let cargo_machete = configure_cargo_machete(&workspace, operation, &capabilities)?;
        if require_runtime
            && !resolved.config.enforcement.should_skip(options.invocation)
            && (capabilities.is_empty()
                || capabilities.iter().any(|d| {
                    d.placement == Placement::FullImage && d.state == CapabilityState::Selected
                }))
        {
            resolve_runtime(resolved.config.runtime, true)?;
        }
        let workspace_mount = bind_mount(
            &workspace,
            CONTAINER_WORKSPACE,
            operation == Operation::Check,
        )?;
        let report_mount = bind_mount(
            &report_path,
            &format!("{CONTAINER_WORKSPACE}/{container_report}"),
            false,
        )?;
        let argv = build_runtime_argv(
            runtime,
            resolved,
            workspace_mount,
            report_mount,
            &environment,
        );

        let redacted = redact_argv(&argv);
        let view = PlanView {
            schema_version: CONTRACT_VERSION,
            operation,
            profile: resolved.config.profile,
            runtime: runtime.to_owned(),
            image: resolved.config.image.clone(),
            source: crate::enforcement::SourceSnapshot::discover(&workspace),
            policy_sha256: effective_policy_hash(
                &workspace,
                resolved,
                options,
                &capabilities,
                formatter.as_ref(),
                cargo_machete.as_ref(),
            )?,
            workspace,
            report_directory: report_relative,
            config_sources: resolved.sources.clone(),
            argv: redacted,
            capabilities,
            enforcement_mode: resolved.config.enforcement.mode,
            invocation: options.invocation,
        };

        Ok(Self {
            cargo_semver_policy: options.cargo_semver_policy.clone(),
            cargo_semver_input_sha256: options.cargo_semver_input_sha256.clone(),
            view,
            argv,
            report_path,
            formatter,
            cargo_machete,
        })
    }

    /// Execute selected native formatting after planning, without source writes.
    #[must_use]
    pub fn run_formatter_check(&self) -> Option<crate::formatters::FormatterResult> {
        self.formatter
            .as_ref()
            .map(|selection| selection.run(&self.view.workspace))
    }

    /// Execute the captured host Cargo check without source writes or mutable selection.
    #[must_use]
    pub fn run_cargo_machete(&self) -> Option<crate::cargo_machete::MacheteResult> {
        self.cargo_machete
            .as_ref()
            .map(|source| crate::cargo_machete::run_selected(&self.view.workspace, source))
    }

    /// Execute the exact argv plan and return its status.
    ///
    /// # Errors
    ///
    /// Returns an error when the report directory cannot be prepared safely or
    /// when the selected container runtime cannot be started.
    pub fn execute(&self) -> Result<ExitStatus> {
        self.prepare_report_directory()?;

        let executable = self
            .argv
            .first()
            .ok_or_else(|| EgolintError::RuntimeExecution("empty execution plan".to_owned()))?;
        let mut process = Command::new(executable);
        process.args(&self.argv[1..]);
        // Adapter output is untrusted. In particular, GitHub Actions treats
        // specially formatted stdout as workflow commands. MegaLinter's raw
        // diagnostics are captured into a bounded private artifact instead;
        // Egolint emits only normalized findings from the parent process.
        process.stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = process
            .spawn()
            .map_err(|error| EgolintError::RuntimeExecution(error.to_string()))?;
        let stdout = child.stdout.take().ok_or_else(|| {
            EgolintError::RuntimeExecution("adapter stdout pipe was unavailable".to_owned())
        })?;
        let stderr = child.stderr.take().ok_or_else(|| {
            EgolintError::RuntimeExecution("adapter stderr pipe was unavailable".to_owned())
        })?;
        let stdout_reader = thread::spawn(move || capture_stream(stdout));
        let stderr_reader = thread::spawn(move || capture_stream(stderr));
        let status = child
            .wait()
            .map_err(|error| EgolintError::RuntimeExecution(error.to_string()))?;
        let stdout = join_capture(stdout_reader, "stdout")?;
        let stderr = join_capture(stderr_reader, "stderr")?;
        self.write_adapter_log(status, &stdout, &stderr)?;
        Ok(status)
    }

    fn write_adapter_log(
        &self,
        status: ExitStatus,
        stdout: &CapturedStream,
        stderr: &CapturedStream,
    ) -> Result<()> {
        self.validate_report_path()?;
        let path = self.report_path.join(ADAPTER_LOG);
        let (path, parent) = crate::sarif::validated_report_target(&path)?;
        let mut temporary = tempfile::NamedTempFile::new_in(&parent).map_err(|source| {
            EgolintError::Filesystem {
                path: parent.clone(),
                source,
            }
        })?;
        writeln!(temporary, "adapter_exit_status: {status}")
            .and_then(|()| writeln!(temporary, "stdout_truncated: {}", stdout.truncated))
            .and_then(|()| writeln!(temporary, "stderr_truncated: {}", stderr.truncated))
            .and_then(|()| writeln!(temporary, "\n--- stdout ---"))
            .and_then(|()| temporary.write_all(&stdout.bytes))
            .and_then(|()| writeln!(temporary, "\n--- stderr ---"))
            .and_then(|()| temporary.write_all(&stderr.bytes))
            .and_then(|()| temporary.as_file_mut().sync_all())
            .map_err(|source| EgolintError::Filesystem {
                path: path.clone(),
                source,
            })?;
        let (revalidated_path, revalidated_parent) = crate::sarif::validated_report_target(&path)?;
        if revalidated_path != path || revalidated_parent != parent {
            return Err(EgolintError::RuntimeExecution(
                "adapter log destination changed before persistence".to_owned(),
            ));
        }
        temporary
            .persist(&path)
            .map_err(|error| EgolintError::Filesystem {
                path,
                source: error.error,
            })?;
        Ok(())
    }

    /// Prepare a fresh fixed writable evidence boundary without starting a
    /// container. Native rules and isolated-fix previews use the same path
    /// validation and stale-contract cleanup as adapter execution.
    ///
    /// # Errors
    ///
    /// Returns an error when a report-path component is a symlink, canonical
    /// alias, non-directory, or cannot be created beneath the workspace.
    pub fn prepare_report_directory(&self) -> Result<()> {
        validate_report_directory(&self.view.workspace, &self.report_path)?;
        std::fs::create_dir_all(&self.report_path).map_err(|source| EgolintError::Filesystem {
            path: self.report_path.clone(),
            source,
        })?;
        validate_report_directory(&self.view.workspace, &self.report_path)?;
        make_report_directory_container_writable(&self.view.workspace, &self.report_path)?;
        clear_run_artifacts(&self.view.workspace, &self.report_path)
    }

    /// Captured semantic API comparison policy, excluding mutable candidate source.
    #[must_use]
    pub fn cargo_semver_policy(&self) -> Option<&str> {
        self.cargo_semver_policy.as_deref()
    }

    /// Exact descriptor selected for this run, independent of ratchet policy.
    #[must_use]
    pub fn cargo_semver_input_sha256(&self) -> Option<&str> {
        self.cargo_semver_input_sha256.as_deref()
    }

    /// Return the fixed host report directory used by this plan.
    #[must_use]
    pub fn report_path(&self) -> &Path {
        &self.report_path
    }

    /// Revalidate that the report path has not become a symlink or alias.
    ///
    /// # Errors
    ///
    /// Returns an error when any existing component is not the exact expected
    /// directory beneath the canonical workspace.
    pub fn validate_report_path(&self) -> Result<()> {
        validate_report_directory(&self.view.workspace, &self.report_path)
    }

    /// Check whether the selected runtime daemon is responsive.
    ///
    /// # Errors
    ///
    /// Returns an error when the runtime cannot be started or reports an
    /// unhealthy daemon.
    pub fn doctor(&self) -> Result<()> {
        let status = Command::new(&self.view.runtime)
            .arg("info")
            .status()
            .map_err(|error| EgolintError::RuntimeExecution(error.to_string()))?;
        if status.success() {
            Ok(())
        } else {
            Err(EgolintError::RuntimeUnavailable(format!(
                "{} info exited with {}",
                self.view.runtime, status
            )))
        }
    }
}

#[derive(Debug)]
struct CapturedStream {
    bytes: Vec<u8>,
    truncated: bool,
}

fn capture_stream(mut stream: impl Read) -> std::io::Result<CapturedStream> {
    let mut bytes = Vec::with_capacity(MAX_ADAPTER_STREAM_BYTES);
    let mut buffer = [0_u8; 8 * 1024];
    let mut truncated = false;
    loop {
        let count = stream.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        let remaining = MAX_ADAPTER_STREAM_BYTES.saturating_sub(bytes.len());
        let retained = remaining.min(count);
        bytes.extend_from_slice(&buffer[..retained]);
        truncated |= retained < count;
    }
    Ok(CapturedStream { bytes, truncated })
}

fn join_capture(
    reader: thread::JoinHandle<std::io::Result<CapturedStream>>,
    stream_name: &str,
) -> Result<CapturedStream> {
    reader
        .join()
        .map_err(|_| {
            EgolintError::RuntimeExecution(format!("adapter {stream_name} capture thread panicked"))
        })?
        .map_err(|error| {
            EgolintError::RuntimeExecution(format!(
                "could not capture adapter {stream_name}: {error}"
            ))
        })
}

fn configure_formatters(
    workspace: &Path,
    resolved: &ResolvedConfig,
    operation: Operation,
    options: &PlanOptions,
    environment: &mut BTreeMap<String, String>,
) -> Result<Option<crate::formatters::PackageFormatting>> {
    if resolved.config.megalinter_config.is_none() && !environment.contains_key("ENABLE_LINTERS") {
        environment.insert(
            "ENABLE_LINTERS".to_owned(),
            built_in_profile_selection(resolved.config.profile)?
                .into_iter()
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    crate::formatters::configure(
        workspace,
        operation,
        &options.enable_linters,
        resolved.config.megalinter_config.is_none(),
        options.native_only,
        environment,
    )
}

fn configure_cargo_machete(
    workspace: &Path,
    operation: Operation,
    capabilities: &[CapabilityDecision],
) -> Result<Option<crate::cargo_projects::CargoSnapshot>> {
    if operation == Operation::Check
        && capabilities.iter().any(|decision| {
            decision.id == crate::cargo_machete::TOOL_ID
                && decision.applicable
                && matches!(
                    decision.state,
                    CapabilityState::Selected | CapabilityState::Unavailable
                )
        })
    {
        crate::cargo_machete::select(workspace)
    } else {
        Ok(None)
    }
}

fn effective_policy_hash(
    workspace: &Path,
    resolved: &ResolvedConfig,
    options: &PlanOptions,
    capabilities: &[CapabilityDecision],
    formatter: Option<&crate::formatters::PackageFormatting>,
    cargo_machete: Option<&crate::cargo_projects::CargoSnapshot>,
) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut config = serde_json::to_value(&resolved.config)?;
    config
        .as_object_mut()
        .ok_or_else(|| EgolintError::Configuration("invalid resolved policy".to_owned()))?
        .remove("enforcement");
    let mut hash = Sha256::new();
    hash.update(CapabilityRegistry::built_in()?.policy_sha256);
    hash.update(crate::formatters::OWNERSHIP.as_bytes());
    if let Some(formatter) = formatter {
        hash.update(formatter.policy_sha256());
    }
    if let Some(source) = cargo_machete {
        hash.update(crate::cargo_machete::policy_sha256(source)?);
    }
    hash.update(serde_json::to_vec(&config)?);
    hash.update(serde_json::to_vec(&options.enable_linters)?);
    hash.update(serde_json::to_vec(&options.disable_linters)?);
    hash.update(serde_json::to_vec(&options.policy_overrides)?);
    hash_policy_inputs(workspace, resolved, options, capabilities, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}

fn hash_policy_inputs(
    workspace: &Path,
    resolved: &ResolvedConfig,
    options: &PlanOptions,
    capabilities: &[CapabilityDecision],
    hash: &mut sha2::Sha256,
) -> Result<()> {
    use sha2::Digest;
    let mut paths = options.policy_inputs.clone();
    paths.extend(resolved.config.megalinter_config.iter().cloned());
    let release_selected = !resolved.config.capabilities.enabled
        || capabilities.iter().any(|decision| {
            decision.id == "EGOLINT_REPOSITORY_RELEASE"
                && decision.state == CapabilityState::Selected
        });
    if release_selected && workspace.join(".egohygiene/release.json").is_file() {
        paths.push(".egohygiene/release.json".into());
    }
    paths.sort();
    paths.dedup();
    let mut visited = BTreeSet::new();
    while let Some(path) = paths.pop() {
        if !visited.insert(path.clone()) {
            continue;
        }
        if visited.len() > 128 {
            return Err(EgolintError::Configuration(
                "policy input graph exceeds limit".to_owned(),
            ));
        }
        let absolute = workspace.join(&path);
        let metadata = absolute
            .symlink_metadata()
            .map_err(|source| EgolintError::requested_input(&path, source))?;
        if !metadata.is_file()
            || metadata.file_type().is_symlink()
            || metadata.len() > 4 * 1024 * 1024
        {
            return Err(EgolintError::Configuration(
                "policy identity requires bounded regular inputs".to_owned(),
            ));
        }
        let bytes = std::fs::read(&absolute)
            .map_err(|source| EgolintError::requested_input(&path, source))?;
        let label = path
            .strip_prefix(workspace)
            .ok()
            .or_else(|| (!path.is_absolute()).then_some(path.as_path()))
            .map_or_else(
                || "<external-policy>".to_owned(),
                |p| p.to_string_lossy().into_owned(),
            );
        hash.update(serde_json::to_vec(&(
            label,
            format!("{:x}", sha2::Sha256::digest(&bytes)),
        ))?);
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("yml") || e.eq_ignore_ascii_case("yaml"))
        {
            if let Ok(document) = serde_yaml::from_slice::<serde_yaml::Value>(&bytes) {
                if let Some(extends) = document.get("EXTENDS") {
                    let references = extends
                        .as_sequence()
                        .map_or_else(|| vec![extends], |values| values.iter().collect());
                    for reference in references.into_iter().filter_map(serde_yaml::Value::as_str) {
                        // Bundled /opt inputs are bound by the immutable engine image in ratchet.
                        if reference.starts_with("/opt/egolint/") {
                            continue;
                        }
                        // MegaLinter and configuration validation resolve all
                        // repository-local EXTENDS from the workspace root.
                        let nested = workspace.join(reference);
                        let canonical =
                            nested
                                .canonicalize()
                                .map_err(|source| EgolintError::Filesystem {
                                    path: nested,
                                    source,
                                })?;
                        if !canonical.starts_with(workspace) {
                            return Err(EgolintError::Configuration(
                                "extended policy escapes workspace".to_owned(),
                            ));
                        }
                        paths.push(
                            canonical
                                .strip_prefix(workspace)
                                .map_err(|_| {
                                    EgolintError::Configuration(
                                        "invalid extended policy root".to_owned(),
                                    )
                                })?
                                .to_path_buf(),
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

fn resolve_capabilities(
    workspace: &Path,
    resolved: &ResolvedConfig,
    operation: Operation,
    options: &PlanOptions,
    environment: &mut BTreeMap<String, String>,
) -> Result<Vec<CapabilityDecision>> {
    Ok(
        if operation == Operation::Check
            && resolved.config.capabilities.enabled
            && !resolved.config.enforcement.should_skip(options.invocation)
        {
            let registry = CapabilityRegistry::built_in()?;
            let mut context =
                CapabilityContext::discover(workspace, &resolved.config.capabilities)?;
            context
                .declarations
                .extend(options.declared_capabilities.iter().cloned());
            context.network_allowed = resolved.config.network == crate::config::NetworkMode::Bridge;
            context.invocation = options.invocation;
            context.release_comparison = options.release_comparison;
            let decisions = registry.decide(
                workspace,
                &resolved.config.capabilities,
                &context,
                resolved.config.profile,
                &normalize_linter_values(&options.enable_linters)?
                    .into_iter()
                    .collect::<Vec<_>>(),
                &normalize_linter_values(&options.disable_linters)?
                    .into_iter()
                    .collect::<Vec<_>>(),
            )?;
            let selected = decisions
                .iter()
                .filter(|d| d.provider == "megalinter" && d.state == CapabilityState::Selected)
                .map(|d| d.id.as_str())
                .collect::<Vec<_>>();
            let disabled = decisions
                .iter()
                .filter(|d| d.provider == "megalinter" && d.state != CapabilityState::Selected)
                .map(|d| d.id.as_str())
                .collect::<Vec<_>>();
            if resolved.config.megalinter_config.is_none() {
                environment.insert("ENABLE_LINTERS".to_owned(), selected.join(","));
            }
            environment.insert("DISABLE_LINTERS".to_owned(), disabled.join(","));
            decisions
        } else {
            Vec::new()
        },
    )
}

fn build_environment(
    resolved: &ResolvedConfig,
    operation: Operation,
    options: &PlanOptions,
    megalinter_config: String,
    container_report: &str,
) -> Result<BTreeMap<String, String>> {
    let mut environment = resolved.config.environment.clone();
    environment.insert(
        "GITHUB_WORKSPACE".to_owned(),
        CONTAINER_WORKSPACE.to_owned(),
    );
    environment.insert("MEGALINTER_CONFIG".to_owned(), megalinter_config);
    environment.insert(
        "REPORT_OUTPUT_FOLDER".to_owned(),
        format!("{CONTAINER_WORKSPACE}/{container_report}"),
    );
    environment.insert(
        "VALIDATE_ALL_CODEBASE".to_owned(),
        if operation == Operation::Fix {
            // A fix preview is materialized from one immutable Git tree and
            // has no trustworthy changed-file history inside its isolated
            // repository. Always make the bounded explicit linter selection
            // inspect the full snapshot.
            "true"
        } else if options.changed_only || resolved.config.profile == Profile::Fast {
            "false"
        } else {
            "true"
        }
        .to_owned(),
    );
    environment.insert(
        "APPLY_FIXES".to_owned(),
        if operation == Operation::Fix {
            "all"
        } else {
            "none"
        }
        .to_owned(),
    );
    let has_linter_overrides =
        !options.enable_linters.is_empty() || !options.disable_linters.is_empty();
    let overlays_built_in_selection = operation == Operation::Check
        && resolved.config.megalinter_config.is_none()
        && has_linter_overrides;
    if overlays_built_in_selection {
        let mut selected = built_in_profile_selection(resolved.config.profile)?;
        selected.extend(normalize_linter_values(&options.enable_linters)?);
        for linter in normalize_linter_values(&options.disable_linters)? {
            selected.remove(&linter);
        }
        if selected.is_empty() {
            return Err(EgolintError::Configuration(
                "per-run linter overrides cannot disable every built-in profile tool".to_owned(),
            ));
        }
        environment.insert(
            "ENABLE_LINTERS".to_owned(),
            selected.into_iter().collect::<Vec<_>>().join(","),
        );
    } else if !options.enable_linters.is_empty() {
        environment.insert(
            "ENABLE_LINTERS".to_owned(),
            normalize_linter_list(&options.enable_linters)?,
        );
    }
    if !overlays_built_in_selection && !options.disable_linters.is_empty() {
        environment.insert(
            "DISABLE_LINTERS".to_owned(),
            normalize_linter_list(&options.disable_linters)?,
        );
    }
    Ok(environment)
}

/// Invalidate prior current-run evidence before configuration or policy loading.
///
/// This does not create a report directory or change permissions. Only the fixed
/// core run-owned files are removed; unrelated diagnostics remain untouched.
///
/// # Errors
/// Returns an error for an unsafe report boundary or a file that cannot be removed.
pub fn invalidate_run_artifacts(workspace: &Path) -> Result<()> {
    let workspace = canonical_directory(workspace)?;
    clear_run_artifacts(&workspace, &workspace.join(REPORT_DIRECTORY))
}

fn clear_run_artifacts(workspace: &Path, report_path: &Path) -> Result<()> {
    validate_report_directory(workspace, report_path)?;
    for name in RUN_OWNED_ARTIFACTS {
        let path = report_path.join(name);
        let metadata = match std::fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(source) => return Err(EgolintError::Filesystem { path, source }),
        };
        if metadata.is_dir() && !metadata.file_type().is_symlink() {
            return Err(EgolintError::Configuration(format!(
                "run-owned report artifact may not be a directory: {}",
                path.display()
            )));
        }
        std::fs::remove_file(&path).map_err(|source| EgolintError::Filesystem {
            path: path.clone(),
            source,
        })?;
        validate_report_directory(workspace, report_path)?;
    }
    Ok(())
}

fn build_runtime_argv(
    runtime: &str,
    resolved: &ResolvedConfig,
    workspace_mount: OsString,
    report_mount: OsString,
    environment: &BTreeMap<String, String>,
) -> Vec<OsString> {
    let mut argv = vec![
        OsString::from(runtime),
        OsString::from("run"),
        OsString::from("--rm"),
        OsString::from("--pull"),
        OsString::from(resolved.config.pull_policy.as_str()),
        OsString::from("--network"),
        OsString::from(resolved.config.network.as_str()),
        OsString::from("--cap-drop"),
        OsString::from("ALL"),
        OsString::from("--security-opt"),
        OsString::from("no-new-privileges"),
        OsString::from("--pids-limit"),
        OsString::from("512"),
        OsString::from("--mount"),
        workspace_mount,
        OsString::from("--mount"),
        report_mount,
        OsString::from("--workdir"),
        OsString::from(CONTAINER_WORKSPACE),
    ];
    for (name, value) in environment {
        argv.push(OsString::from("--env"));
        argv.push(OsString::from(format!("{name}={value}")));
    }
    argv.push(OsString::from(&resolved.config.image));
    argv
}

fn canonical_directory(path: &Path) -> Result<PathBuf> {
    if !path.is_dir() {
        return Err(EgolintError::MissingPath(path.to_path_buf()));
    }
    path.canonicalize()
        .map_err(|source| EgolintError::Filesystem {
            path: path.to_path_buf(),
            source,
        })
}

pub(crate) fn validate_report_directory(workspace: &Path, report_path: &Path) -> Result<()> {
    let relative = report_path.strip_prefix(workspace).map_err(|_| {
        EgolintError::Configuration(
            "fixed report directory must remain inside the workspace".to_owned(),
        )
    })?;
    let mut current = workspace.to_path_buf();

    for component in relative.components() {
        let Component::Normal(part) = component else {
            return Err(EgolintError::Configuration(
                "fixed report directory must be a normalized workspace path".to_owned(),
            ));
        };
        current.push(part);

        let metadata = match std::fs::symlink_metadata(&current) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
            Err(source) => {
                return Err(EgolintError::Filesystem {
                    path: current,
                    source,
                });
            }
        };
        if metadata.file_type().is_symlink() {
            return Err(EgolintError::Configuration(format!(
                "fixed report directory may not contain symlinks: {}",
                current.display()
            )));
        }
        if !metadata.is_dir() {
            return Err(EgolintError::Configuration(format!(
                "fixed report path component must be a directory: {}",
                current.display()
            )));
        }

        let canonical = current
            .canonicalize()
            .map_err(|source| EgolintError::Filesystem {
                path: current.clone(),
                source,
            })?;
        if canonical != current {
            return Err(EgolintError::Configuration(format!(
                "fixed report directory may not use a canonical alias: {}",
                current.display()
            )));
        }
    }
    Ok(())
}

#[cfg(unix)]
fn make_report_directory_container_writable(workspace: &Path, report_path: &Path) -> Result<()> {
    use std::fs::{File, Permissions};
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    validate_report_directory(workspace, report_path)?;
    let directory = File::open(report_path).map_err(|source| EgolintError::Filesystem {
        path: report_path.to_path_buf(),
        source,
    })?;
    let opened = directory
        .metadata()
        .map_err(|source| EgolintError::Filesystem {
            path: report_path.to_path_buf(),
            source,
        })?;
    let matches_open_directory = || -> Result<bool> {
        let current =
            std::fs::symlink_metadata(report_path).map_err(|source| EgolintError::Filesystem {
                path: report_path.to_path_buf(),
                source,
            })?;
        Ok(current.is_dir() && current.dev() == opened.dev() && current.ino() == opened.ino())
    };
    if !matches_open_directory()? {
        return Err(EgolintError::Configuration(
            "fixed report directory changed while its permissions were prepared".to_owned(),
        ));
    }
    directory
        .set_permissions(Permissions::from_mode(0o777))
        .map_err(|source| EgolintError::Filesystem {
            path: report_path.to_path_buf(),
            source,
        })?;
    if !matches_open_directory()? {
        return Err(EgolintError::Configuration(
            "fixed report directory changed while its permissions were prepared".to_owned(),
        ));
    }
    validate_report_directory(workspace, report_path)
}

#[cfg(not(unix))]
fn make_report_directory_container_writable(_workspace: &Path, _report_path: &Path) -> Result<()> {
    Ok(())
}

fn resolve_runtime(runtime: Runtime, require_runtime: bool) -> Result<&'static str> {
    if let Some(executable) = runtime.executable() {
        if !require_runtime || crate::capabilities::executable_available(executable) {
            return Ok(executable);
        }
        return Err(EgolintError::RuntimeUnavailable(executable.to_owned()));
    }
    for executable in ["docker", "podman"] {
        if crate::capabilities::executable_available(executable) {
            return Ok(executable);
        }
    }
    if require_runtime {
        Err(EgolintError::RuntimeUnavailable(
            "neither docker nor podman was found".to_owned(),
        ))
    } else {
        Ok("docker")
    }
}

fn resolve_megalinter_config(
    workspace: &Path,
    explicit: Option<&Path>,
    profile: Profile,
) -> Result<String> {
    let Some(explicit) = explicit else {
        return Ok(profile.image_config().to_owned());
    };
    let relative = safe_relative_path(explicit, "megalinter-config")?;
    let candidate = workspace.join(&relative);
    if !candidate.is_file() {
        return Err(EgolintError::MissingPath(candidate));
    }
    let canonical = candidate
        .canonicalize()
        .map_err(|source| EgolintError::Filesystem {
            path: candidate.clone(),
            source,
        })?;
    let relative = canonical.strip_prefix(workspace).map_err(|_| {
        EgolintError::Configuration(
            "MegaLinter configuration must remain inside the workspace".to_owned(),
        )
    })?;
    crate::config::validate_megalinter_config(workspace, &canonical)?;
    Ok(format!(
        "{CONTAINER_WORKSPACE}/{}",
        container_relative_path(relative, "megalinter-config")?
    ))
}

fn safe_relative_path(path: &Path, name: &str) -> Result<PathBuf> {
    if path.as_os_str().is_empty() || path.is_absolute() {
        return Err(EgolintError::Configuration(format!(
            "{name} must be a non-empty path relative to the workspace"
        )));
    }
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => normalized.push(part),
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(EgolintError::Configuration(format!(
                    "{name} must remain inside the workspace"
                )));
            }
        }
    }
    if normalized.as_os_str().is_empty() {
        return Err(EgolintError::Configuration(format!(
            "{name} may not resolve to the workspace root"
        )));
    }
    Ok(normalized)
}

fn container_relative_path(path: &Path, name: &str) -> Result<String> {
    let mut parts = Vec::new();
    for component in path.components() {
        let Component::Normal(part) = component else {
            return Err(EgolintError::Configuration(format!(
                "{name} is not a normalized relative path"
            )));
        };
        let part = part.to_str().ok_or_else(|| {
            EgolintError::Configuration(format!("{name} must contain valid Unicode"))
        })?;
        parts.push(part);
    }
    Ok(parts.join("/"))
}

fn bind_mount(source: &Path, target: &str, read_only: bool) -> Result<OsString> {
    let source = source.to_str().ok_or_else(|| {
        EgolintError::Configuration("container mount paths must contain valid Unicode".to_owned())
    })?;
    if source.contains(',') || target.contains(',') {
        return Err(EgolintError::Configuration(
            "container mount paths may not contain commas".to_owned(),
        ));
    }
    let mut value = format!("type=bind,source={source},target={target}");
    if read_only {
        value.push_str(",readonly");
    }
    Ok(OsString::from(value))
}

fn normalize_linter_list(values: &[String]) -> Result<String> {
    Ok(normalize_linter_values(values)?
        .into_iter()
        .collect::<Vec<_>>()
        .join(","))
}

fn normalize_linter_values(values: &[String]) -> Result<BTreeSet<String>> {
    let mut normalized = BTreeSet::new();
    for value in values {
        let value = value.trim().to_ascii_uppercase();
        if value.is_empty()
            || !value
                .chars()
                .all(|character| character == '_' || character.is_ascii_alphanumeric())
        {
            return Err(EgolintError::Configuration(format!(
                "invalid MegaLinter identifier: {value}"
            )));
        }
        normalized.insert(value);
    }
    Ok(normalized)
}

fn built_in_profile_selection(profile: Profile) -> Result<BTreeSet<String>> {
    let contents = match profile {
        Profile::Fast => include_str!("../.config/megalinter/snapshots/fast.json"),
        Profile::Holistic => include_str!("../.config/megalinter/snapshots/holistic.json"),
        Profile::Security => include_str!("../.config/megalinter/snapshots/security.json"),
        Profile::DependencyDebt => {
            include_str!("../.config/megalinter/snapshots/dependency-debt.json")
        }
    };
    let snapshot: BuiltInProfileSnapshot = serde_json::from_str(contents)?;
    normalize_linter_values(&snapshot.selected)
}

fn redact_argv(argv: &[OsString]) -> Vec<String> {
    let mut redacted = Vec::with_capacity(argv.len());
    let mut redact_next = false;
    for argument in argv {
        let value = argument.to_string_lossy();
        if redact_next {
            let name = value.split_once('=').map_or("<redacted>", |(name, _)| name);
            redacted.push(format!("{name}=<redacted>"));
            redact_next = false;
        } else {
            redact_next = value == "--env";
            redacted.push(value.into_owned());
        }
    }
    redacted
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, ResolvedConfig};

    fn resolved() -> ResolvedConfig {
        ResolvedConfig {
            config: Config {
                runtime: Runtime::Docker,
                ..Config::default()
            },
            sources: vec!["test".to_owned()],
        }
    }

    fn mount_for_target<'a>(plan: &'a ExecutionPlan, target: &str) -> &'a str {
        plan.view
            .argv
            .iter()
            .find(|argument| {
                argument.starts_with("type=bind,") && argument.contains(&format!("target={target}"))
            })
            .map(String::as_str)
            .expect("mount argument")
    }

    fn environment_value<'a>(plan: &'a ExecutionPlan, name: &str) -> &'a str {
        let prefix = format!("{name}=");
        plan.argv
            .iter()
            .filter_map(|argument| argument.to_str())
            .find(|argument| argument.starts_with(&prefix))
            .expect("environment argument")
    }

    #[test]
    fn check_plan_uses_read_only_workspace_and_redacts_environment() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let plan = ExecutionPlan::build(
            directory.path(),
            &resolved(),
            Operation::Check,
            &PlanOptions::default(),
            false,
        )
        .expect("execution plan");
        assert!(mount_for_target(&plan, CONTAINER_WORKSPACE).ends_with(",readonly"));
        assert!(!mount_for_target(&plan, "/tmp/lint/.reports/egolint").ends_with(",readonly"));
        assert_eq!(environment_value(&plan, "APPLY_FIXES"), "APPLY_FIXES=none");
        assert!(
            plan.view
                .argv
                .iter()
                .any(|part| part == "MEGALINTER_CONFIG=<redacted>")
        );
    }

    #[test]
    fn check_overrides_preserve_the_built_in_profile_selection() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let mut resolved = resolved();
        // The explicit legacy switch preserves the pre-adaptive overlay contract.
        resolved.config.capabilities.enabled = false;
        resolved.config.profile = Profile::Holistic;
        let options = PlanOptions {
            enable_linters: vec!["action_zizmor".to_owned()],
            disable_linters: vec!["json_v8r".to_owned()],
            ..PlanOptions::default()
        };

        let plan = ExecutionPlan::build(
            directory.path(),
            &resolved,
            Operation::Check,
            &options,
            false,
        )
        .expect("execution plan");
        let selected = environment_value(&plan, "ENABLE_LINTERS")
            .trim_start_matches("ENABLE_LINTERS=")
            .split(',')
            .collect::<BTreeSet<_>>();

        assert!(selected.contains("ACTION_ZIZMOR"));
        assert!(selected.contains("RUST_CLIPPY"));
        assert!(!selected.contains("JSON_V8R"));
        assert!(!selected.contains("PYTHON_FLAKE8"));
        assert!(!selected.contains("REPOSITORY_SEMGREP"));
        let disabled = environment_value(&plan, "DISABLE_LINTERS");
        assert!(disabled.contains("PYTHON_BLACK"));
        assert!(disabled.contains("JAVASCRIPT_STANDARD"));
    }

    #[test]
    fn adaptive_profile_plans_match_engine_selection_and_keep_applicability_gates() {
        let directory = tempfile::tempdir().expect("temporary directory");
        std::fs::write(directory.path().join("source.py"), "pass\n").unwrap();
        std::fs::write(directory.path().join("README.md"), "# Fixture\n").unwrap();
        for profile in [
            Profile::Fast,
            Profile::Holistic,
            Profile::Security,
            Profile::DependencyDebt,
        ] {
            let mut resolved = resolved();
            resolved.config.profile = profile;
            let options = PlanOptions {
                // Explicit selection cannot make an unrelated workflow tool applicable.
                enable_linters: vec!["action_zizmor".to_owned()],
                disable_linters: vec!["python_ruff".to_owned()],
                ..PlanOptions::default()
            };
            let plan = ExecutionPlan::build(
                directory.path(),
                &resolved,
                Operation::Check,
                &options,
                false,
            )
            .unwrap();
            let engine_selected = environment_value(&plan, "ENABLE_LINTERS")
                .trim_start_matches("ENABLE_LINTERS=")
                .split(',')
                .filter(|id| !id.is_empty())
                .collect::<BTreeSet<_>>();
            let decision_selected = plan
                .view
                .capabilities
                .iter()
                .filter(|d| d.provider == "megalinter" && d.state == CapabilityState::Selected)
                .map(|d| d.id.as_str())
                .collect::<BTreeSet<_>>();
            assert_eq!(engine_selected, decision_selected, "{profile:?}");
            assert!(!engine_selected.contains("ACTION_ZIZMOR"));
            assert!(!engine_selected.contains("PYTHON_RUFF"));
            assert!(!engine_selected.contains("RUST_CLIPPY"));
            assert!(!engine_selected.contains("SPELL_LYCHEE"));
            assert_eq!(
                environment_value(&plan, "VALIDATE_ALL_CODEBASE"),
                if profile == Profile::Fast {
                    "VALIDATE_ALL_CODEBASE=false"
                } else {
                    "VALIDATE_ALL_CODEBASE=true"
                },
            );
            assert!(plan.view.capabilities.iter().any(|d| {
                d.id == "EGOLINT_REPOSITORY_RELEASE" && d.state == CapabilityState::Selected
            }));
        }
    }

    #[cfg(unix)]
    #[test]
    fn disabled_release_declaration_is_neither_read_nor_hashed() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let directory = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::create_dir(directory.path().join(".egohygiene")).unwrap();
        let declaration = directory.path().join(".egohygiene/release.json");
        let external = outside.path().join("release.json");
        std::fs::write(&external, b"synthetic external policy\n").unwrap();
        let mut disabled = resolved();
        disabled
            .config
            .capabilities
            .disable
            .insert("EGOLINT_REPOSITORY_RELEASE".to_owned());
        let build = |resolved: &ResolvedConfig| {
            ExecutionPlan::build(
                directory.path(),
                resolved,
                Operation::Check,
                &PlanOptions::default(),
                false,
            )
        };
        let expected_hash = build(&disabled).unwrap().view.policy_sha256;
        std::fs::write(&declaration, b"invalid disabled policy\n").unwrap();
        assert_eq!(build(&disabled).unwrap().view.policy_sha256, expected_hash);
        std::fs::set_permissions(&declaration, std::fs::Permissions::from_mode(0o000)).unwrap();
        assert_eq!(build(&disabled).unwrap().view.policy_sha256, expected_hash);
        assert!(build(&resolved()).is_err());
        std::fs::remove_file(&declaration).unwrap();
        symlink(&external, &declaration).unwrap();
        assert_eq!(build(&disabled).unwrap().view.policy_sha256, expected_hash);
        assert!(build(&resolved()).is_err());
        let mut legacy = disabled;
        legacy.config.capabilities.enabled = false;
        assert!(build(&legacy).is_err());
    }

    #[test]
    fn fix_plan_grants_explicit_workspace_writes() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let plan = ExecutionPlan::build(
            directory.path(),
            &resolved(),
            Operation::Fix,
            &PlanOptions::default(),
            false,
        )
        .expect("execution plan");
        assert!(!mount_for_target(&plan, CONTAINER_WORKSPACE).ends_with(",readonly"));
        assert_eq!(environment_value(&plan, "APPLY_FIXES"), "APPLY_FIXES=all");
        assert_eq!(
            environment_value(&plan, "VALIDATE_ALL_CODEBASE"),
            "VALIDATE_ALL_CODEBASE=true"
        );
    }

    #[test]
    fn a_new_execution_removes_only_stale_contract_artifacts() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let report = directory.path().join(REPORT_DIRECTORY);
        std::fs::create_dir_all(&report).expect("report directory");
        for name in RUN_OWNED_ARTIFACTS {
            std::fs::write(report.join(name), b"stale").expect("stale artifact");
        }
        std::fs::write(report.join("private-diagnostic.log"), b"retained")
            .expect("private diagnostic");

        clear_run_artifacts(directory.path(), &report).expect("artifact cleanup");

        assert!(
            RUN_OWNED_ARTIFACTS
                .iter()
                .all(|name| !report.join(name).exists())
        );
        assert_eq!(
            std::fs::read(report.join("private-diagnostic.log")).expect("retained diagnostic"),
            b"retained"
        );
    }

    #[test]
    fn adapter_stream_capture_is_bounded_and_marks_truncation() {
        let input = vec![b'x'; MAX_ADAPTER_STREAM_BYTES + 1];
        let captured = capture_stream(input.as_slice()).expect("captured stream");

        assert_eq!(captured.bytes.len(), MAX_ADAPTER_STREAM_BYTES);
        assert!(captured.bytes.iter().all(|byte| *byte == b'x'));
        assert!(captured.truncated);
    }

    #[cfg(unix)]
    #[test]
    fn report_directory_is_writable_across_container_user_ids() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().expect("temporary directory");
        let plan = ExecutionPlan::build(
            directory.path(),
            &resolved(),
            Operation::Check,
            &PlanOptions::default(),
            false,
        )
        .expect("execution plan");

        plan.prepare_report_directory().expect("report boundary");

        let mode = std::fs::metadata(plan.report_path())
            .expect("report metadata")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o777);
    }

    #[test]
    fn untrusted_environment_is_one_argv_value_and_public_plan_is_redacted() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let secret = "$(touch /tmp/egolint-must-not-run); secret value";
        let mut resolved = resolved();
        resolved
            .config
            .environment
            .insert("EXAMPLE_TOKEN".to_owned(), secret.to_owned());

        let plan = ExecutionPlan::build(
            directory.path(),
            &resolved,
            Operation::Check,
            &PlanOptions::default(),
            false,
        )
        .expect("execution plan");

        assert_eq!(
            environment_value(&plan, "EXAMPLE_TOKEN"),
            format!("EXAMPLE_TOKEN={secret}")
        );
        assert!(!plan.argv.iter().any(|argument| argument == "sh"));
        assert!(!plan.argv.iter().any(|argument| argument == "-c"));
        assert!(
            plan.view
                .argv
                .iter()
                .any(|argument| argument == "EXAMPLE_TOKEN=<redacted>")
        );
        assert!(
            !plan
                .view
                .argv
                .iter()
                .any(|argument| argument.contains(secret))
        );
    }

    #[test]
    fn manual_config_cannot_inject_runtime_options_or_control_environment() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let mut option_injection = resolved();
        option_injection.config.image = "--privileged".to_owned();
        assert!(
            ExecutionPlan::build(
                directory.path(),
                &option_injection,
                Operation::Check,
                &PlanOptions::default(),
                false,
            )
            .is_err()
        );

        let mut control_override = resolved();
        control_override
            .config
            .environment
            .insert("APPLY_FIXES".to_owned(), "all".to_owned());
        assert!(
            ExecutionPlan::build(
                directory.path(),
                &control_override,
                Operation::Check,
                &PlanOptions::default(),
                false,
            )
            .is_err()
        );
    }

    #[cfg(unix)]
    #[test]
    fn internal_report_directory_symlink_is_rejected_during_plan_build() {
        use std::os::unix::fs::symlink;

        let directory = tempfile::tempdir().expect("temporary directory");
        std::fs::create_dir(directory.path().join("src")).expect("source directory");
        std::fs::create_dir(directory.path().join(".reports")).expect("report parent");
        symlink("../src", directory.path().join(".reports/egolint")).expect("report link");

        assert!(
            ExecutionPlan::build(
                directory.path(),
                &resolved(),
                Operation::Check,
                &PlanOptions::default(),
                false,
            )
            .is_err()
        );
    }

    #[cfg(unix)]
    #[test]
    fn internal_report_parent_symlink_is_rejected_during_plan_build() {
        use std::os::unix::fs::symlink;

        let directory = tempfile::tempdir().expect("temporary directory");
        std::fs::create_dir_all(directory.path().join("report-root/egolint"))
            .expect("aliased report directory");
        symlink("report-root", directory.path().join(".reports")).expect("report parent link");

        assert!(
            ExecutionPlan::build(
                directory.path(),
                &resolved(),
                Operation::Check,
                &PlanOptions::default(),
                false,
            )
            .is_err()
        );
    }

    #[cfg(unix)]
    #[test]
    fn megalinter_config_symlink_cannot_escape_workspace() {
        use std::os::unix::fs::symlink;

        let directory = tempfile::tempdir().expect("temporary directory");
        let outside = tempfile::NamedTempFile::new().expect("outside configuration");
        symlink(outside.path(), directory.path().join("override.yml")).expect("configuration link");
        let mut resolved = resolved();
        resolved.config.megalinter_config = Some(PathBuf::from("override.yml"));

        assert!(
            ExecutionPlan::build(
                directory.path(),
                &resolved,
                Operation::Check,
                &PlanOptions::default(),
                false,
            )
            .is_err()
        );
    }
}
