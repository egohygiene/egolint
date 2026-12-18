//! Egolint command-line interface.

use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use egolint::error::exit_code;
use egolint::intelligence_coverage::{
    CoverageReport, CoverageStatus, MAX_INPUT_BYTES, validate_coverage,
};
use egolint::issue_titles::{
    IssueTitlePolicy, IssueTitleProposal, IssueTitleReport, IssueTitleSnapshot, IssueTitleStatus,
};
use egolint::plan::{REPORT_DIRECTORY, invalidate_run_artifacts};
use egolint::rules::repository_gitignore::{
    self, RepositoryGitignorePolicy, RepositoryGitignoreReport, evaluate_gitignore,
    write_gitignore_report_atomic,
};
use egolint::rules::{
    ContinuityDisposition, ContinuityInvocation, ContinuityLiveVerification,
    ContinuityRolloutStage, ContinuityTransition, IntelligenceEnforcement, PortabilityRuleSet,
    RepositoryContinuityEvaluator, RepositoryContinuityPolicy, RepositoryContinuityReport,
    RepositoryContract, RepositoryContractEvaluator, RepositoryIntelligenceEvaluator,
    RepositoryIntelligencePolicy, RepositoryIntelligenceReport, RepositoryInventory,
    RepositoryPresentationEvaluator, RepositoryPresentationPolicy, RepositoryPresentationReport,
    RepositoryReleaseEvaluator, RepositoryReleaseReport, RepresentedCommit, collect_commit_history,
    write_continuity_report_atomic, write_intelligence_report_atomic,
    write_presentation_report_atomic, write_release_report_atomic,
};
use egolint::rules::{
    PresentationMode, REPOSITORY_CONTINUITY_REPORT, REPOSITORY_INTELLIGENCE_REPORT,
    REPOSITORY_PRESENTATION_REPORT, REPOSITORY_RELEASE_DECLARATION, REPOSITORY_RELEASE_REPORT,
    ReleaseAdoptionState, ReleaseDeclarationState, apply_suppressions,
};
use egolint::sarif::{EGOLINT_SARIF_REPORT, write_sarif_atomic};
use egolint::{
    CONTRACT_VERSION, Enforcement, EvidenceKind, EvidenceReference, Finding, ReportCompleteness,
    Severity, Suppression, ToolResult, ToolStatus, apply_reviewed_fix, normalize_workspace,
    run_isolated_fix,
};
use egolint::{
    Config, ConfigOverrides, EgolintError, ExecutionPlan, NetworkMode, Operation, PlanOptions,
    Profile, PullPolicy, ResolvedConfig, RunReport, Runtime,
};

const INTERNAL_EXIT_CODE: u8 = 4;

#[derive(Debug, Parser)]
#[command(name = "egolint", version, about)]
#[command(propagate_version = true)]
struct Cli {
    /// Repository workspace to inspect.
    #[arg(long, global = true, default_value = ".")]
    workspace: PathBuf,

    /// Explicit Egolint TOML configuration file.
    #[arg(long, global = true)]
    config: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Args)]
struct GovernedArgs {
    #[arg(value_enum)]
    family: GovernedFamily,
    #[arg(long)]
    declaration: String,
    /// Explicit UTC clock; rebuilding an index never refreshes old evidence.
    #[arg(long)]
    as_of: String,
    #[arg(long)]
    source_revision: Option<String>,
    #[arg(long)]
    index: Option<String>,
    /// Trusted Python with the documented optional validation dependencies.
    #[arg(long, default_value = "python3")]
    python: PathBuf,
    /// Save private canonical JSON and print a bounded summary instead of its contents.
    #[arg(long)]
    write_report: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum GovernedFamily {
    Diagnosis,
    Claims,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Plan or explicitly execute a declared managed-loopback web quality run.
    WebRuntime {
        #[arg(long, default_value = "egolint.web-runtime.json")]
        manifest: String,
        #[arg(long)]
        execute: bool,
        #[arg(long, default_value = "python3")]
        python: PathBuf,
    },
    /// Observe a literal branch/ref against an explicitly supplied candidate policy.
    BranchRef {
        #[arg(long)]
        policy: PathBuf,
        #[arg(long = "ref")]
        name: Option<String>,
        #[arg(long)]
        context: String,
    },
    /// Validate explicitly declared diagnosis records or claim provenance offline.
    Governed(GovernedArgs),
    /// Run linters without granting broad repository write access.
    #[command(alias = "check")]
    Lint(RunArgs),
    /// Generate a bounded fix patch in an isolated repository copy.
    Fix(RunArgs),
    /// Apply a reviewed fix after digest, base, and post-tree verification.
    ApplyFix(ApplyFixArgs),
    /// Validate configuration and native rules without starting a container.
    Validate(RunArgs),
    /// Validate layered ignore content and Git behavior without reading file payloads.
    Gitignore(GitignoreArgs),
    /// Check observed issue titles or format explicitly reviewed subjects offline.
    IssueTitle {
        #[command(subcommand)]
        command: IssueTitleCommand,
    },
    /// Check projection collection claims offline; composes with source/graph validation.
    Intelligence {
        #[command(subcommand)]
        command: IntelligenceCommand,
    },
    /// Print the redacted execution plan without starting a container.
    Plan(RunArgs),
    /// Print the compiled capability registry without executing tools.
    Capabilities,
    /// Create candidate baseline bytes from an exact clean source report.
    Baseline(BaselineArgs),
    /// Validate configuration and container-runtime readiness.
    Doctor(RunArgs),
    /// Inspect effective configuration and provenance.
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },
    /// Show effective configuration and ordered provenance.
    Explain {
        /// Output encoding.
        #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
    },
    /// Emit machine-readable JSON Schemas.
    Schema {
        /// Schema contract to emit.
        #[arg(value_enum, default_value_t = SchemaKind::Config)]
        kind: SchemaKind,
    },
}

#[derive(Debug, Args)]
struct BaselineArgs {
    #[arg(long)]
    report: PathBuf,
    #[arg(long)]
    output: PathBuf,
    #[arg(long)]
    repository: String,
    #[arg(long)]
    evaluation_date: String,
    #[arg(long)]
    expires_on: String,
    #[arg(long)]
    reviewed_by: String,
    #[arg(long)]
    review_reference: String,
}

#[derive(Debug, Subcommand)]
enum ConfigCommand {
    /// Show effective values and every applied source.
    Explain {
        /// Output encoding.
        #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
    },
}

#[derive(Debug, Subcommand)]
enum IssueTitleCommand {
    /// Validate a normalized version-1 title and label snapshot; emits JSON.
    Validate {
        /// JSON snapshot file, relative to --workspace unless absolute.
        #[arg(long)]
        input: PathBuf,
    },
    /// Propose a title from an explicit type and reviewed subject; emits JSON.
    Format {
        /// Canonical lowercase type token from the pinned mapping.
        #[arg(long = "type")]
        kind: String,
        /// Explicitly reviewed subject, preserved without trimming or prefix stripping.
        #[arg(long)]
        reviewed_subject: String,
    },
}

#[derive(Debug, Subcommand)]
enum IntelligenceCommand {
    /// Check alpha.1/alpha.2 coverage claims; emits a scoped JSON report, not whole-graph conformance.
    ValidateCoverage {
        /// Captured projection JSON, relative to --workspace unless absolute.
        #[arg(long)]
        input: PathBuf,
    },
}

#[derive(Debug, Clone, Args, Default)]
struct RunArgs {
    /// Run pinned, check-only advisory structural rules on applicable source.
    #[arg(long)]
    ast_grep: bool,
    /// Compare SHA-bound prebuilt Rust API artifacts during explicit release/manual work.
    #[arg(long)]
    cargo_semver_checks: Option<PathBuf>,
    /// Check one explicitly declared built EPUB (repeatable, at most eight).
    #[arg(long = "epub")]
    epubs: Vec<PathBuf>,
    /// Shared offline EPUB deadline, including setup; may only lower the 120s limit.
    #[arg(long, default_value_t = 120_000, value_parser = clap::value_parser!(u64).range(1..=120_000))]
    epub_timeout_ms: u64,
    /// Adoption mode; configuration and execution failures remain blocking.
    #[arg(long, value_enum)]
    enforcement: Option<egolint::enforcement::EnforcementMode>,
    /// Caller invocation; defaults to observed CI event or local execution.
    #[arg(long, value_enum)]
    invocation: Option<egolint::enforcement::Invocation>,
    /// Named lint profile.
    #[arg(long, value_enum)]
    profile: Option<Profile>,

    /// Container runtime.
    #[arg(long, value_enum)]
    runtime: Option<Runtime>,

    /// Exact image reference, ideally including a digest.
    #[arg(long)]
    image: Option<String>,

    /// Image pull behavior.
    #[arg(long, value_enum)]
    pull_policy: Option<PullPolicy>,

    /// Container network mode.
    #[arg(long, value_enum)]
    network: Option<NetworkMode>,

    /// Repository-local `MegaLinter` configuration file.
    #[arg(long)]
    megalinter_config: Option<PathBuf>,

    /// Validate only changed files.
    #[arg(long)]
    changed_only: bool,

    /// Enable one canonical `MegaLinter` identifier. Repeatable.
    #[arg(long = "enable-linter")]
    enable_linters: Vec<String>,

    /// Select only these `MegaLinter` tools, retaining native policy and applicability checks.
    #[arg(long = "only-linter", conflicts_with = "enable_linters")]
    only_linters: Vec<String>,

    /// Disable one canonical `MegaLinter` identifier. Repeatable.
    #[arg(long = "disable-linter")]
    disable_linters: Vec<String>,

    /// Versioned repository contract to evaluate. Repeatable.
    #[arg(long = "repository-contract")]
    repository_contracts: Vec<PathBuf>,

    /// Versioned repository-continuity validation policy.
    #[arg(
        long,
        requires_all = [
            "continuity_base",
            "continuity_head",
            "continuity_disposition",
            "continuity_evaluation_date"
        ]
    )]
    repository_continuity: Option<PathBuf>,

    /// Full represented base commit or unborn.
    #[arg(long, requires = "repository_continuity")]
    continuity_base: Option<String>,

    /// Full represented head commit or working-tree.
    #[arg(long, requires = "repository_continuity")]
    continuity_head: Option<String>,

    /// Declared update, reviewed-no-change, or exception result.
    #[arg(long, value_enum, requires = "repository_continuity")]
    continuity_disposition: Option<ContinuityDisposition>,

    /// Candidate or post-merge transition being evaluated.
    #[arg(long, value_enum, requires = "repository_continuity")]
    continuity_transition: Option<ContinuityTransition>,

    /// Whether an authorized adapter supplied live-state evidence.
    #[arg(long, value_enum, requires = "repository_continuity")]
    continuity_live_verification: Option<ContinuityLiveVerification>,

    /// Stable live-state evidence URL supplied by an external adapter. Repeatable.
    #[arg(long, requires = "repository_continuity")]
    continuity_live_evidence: Vec<String>,

    /// Additional locally available candidate head from the same baseline. Repeatable.
    #[arg(long, requires = "repository_continuity")]
    continuity_parallel_head: Vec<String>,

    /// Deterministic YYYY-MM-DD date for exception evaluation.
    #[arg(long, requires = "repository_continuity")]
    continuity_evaluation_date: Option<String>,

    /// Versioned Repository Intelligence semantic policy.
    #[arg(long, requires = "represented_commit")]
    repository_intelligence: Option<PathBuf>,

    /// Versioned repository-presentation validation policy.
    #[arg(long, requires = "represented_commit")]
    repository_presentation: Option<PathBuf>,

    /// Full represented Git commit, `unknown`, or `not-applicable`.
    #[arg(long)]
    represented_commit: Option<String>,

    /// One versioned suppression JSON document. Repeatable.
    #[arg(long = "suppression", requires = "evaluation_date")]
    suppressions: Vec<PathBuf>,

    /// Auditable suppression evaluation date in YYYY-MM-DD form.
    #[arg(long)]
    evaluation_date: Option<String>,

    /// Explicit repository-release rollout selected by an authorized planner.
    #[arg(long)]
    release_adoption_state: Option<ReleaseAdoptionState>,

    /// Output encoding for plan and doctor commands.
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    format: OutputFormat,
}

#[derive(Debug, Clone, Args)]
struct GitignoreArgs {
    /// Repository-relative versioned TOML policy with pinned composition inputs.
    #[arg(long)]
    policy: PathBuf,
    /// Deterministic YYYY-MM-DD date for reviewed exception expiry.
    #[arg(long)]
    evaluation_date: String,
}

#[derive(Debug, Clone, Args)]
struct ApplyFixArgs {
    /// SHA-256 printed by the reviewed `egolint fix` preview.
    #[arg(long)]
    patch_sha256: String,

    /// Git commit printed by the reviewed `egolint fix` preview.
    #[arg(long)]
    base_commit: String,

    /// Git tree printed by the reviewed `egolint fix` preview.
    #[arg(long)]
    post_tree: String,
}

#[derive(Debug, Clone, Copy, Default, ValueEnum)]
enum OutputFormat {
    #[default]
    Text,
    Json,
}

#[derive(Debug, Clone, Copy, Default, ValueEnum)]
enum SchemaKind {
    #[default]
    Config,
    Profile,
    Finding,
    Suppression,
    Evidence,
    ToolResult,
    Plan,
    Report,
    Debt,
    RepositoryContract,
    RepositoryIntelligence,
    RepositoryIntelligenceReport,
    IntelligenceCoverageReport,
    RepositoryPresentation,
    RepositoryPresentationReport,
    RepositoryContinuity,
    RepositoryContinuityReport,
    RepositoryGitignore,
    RepositoryGitignoreReport,
    RepositoryReleaseReport,
    RustSemverInput,
    RustSemverReport,
    IssueTitleSnapshot,
    IssueTitleReport,
    IssueTitleProposal,
    CapabilityRegistry,
    CapabilityDecision,
    CargoMacheteReport,
    EpubcheckReport,
    GovernedReport,
    Baseline,
    Enforcement,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => process_exit_code(code),
        Err(error) => {
            eprintln!("egolint: {}", bounded_console_text(&error.to_string()));
            process_exit_code(error.exit_code())
        }
    }
}

fn process_exit_code(code: i32) -> ExitCode {
    debug_assert_eq!(i32::from(INTERNAL_EXIT_CODE), exit_code::INTERNAL);
    ExitCode::from(u8::try_from(code).unwrap_or(INTERNAL_EXIT_CODE))
}

fn run(cli: Cli) -> Result<i32, EgolintError> {
    let workspace = canonical_workspace(&cli.workspace)?;
    match cli.command {
        Command::WebRuntime {
            manifest,
            execute,
            python,
        } => execute_web_runtime(&workspace, &manifest, execute, &python),
        Command::BranchRef {
            policy,
            name,
            context,
        } => execute_branch_ref(&workspace, &policy, name.as_deref(), &context),
        Command::Governed(arguments) => execute_governed(&workspace, &arguments),
        Command::Lint(arguments) => execute_lint(&workspace, cli.config.as_deref(), &arguments),
        Command::Fix(arguments) => {
            execute_fix_preview(&workspace, cli.config.as_deref(), &arguments)
        }
        Command::ApplyFix(arguments) => {
            apply_reviewed_fix(
                &workspace,
                &arguments.patch_sha256,
                &arguments.base_commit,
                &arguments.post_tree,
            )?;
            println!(
                "Applied and staged reviewed patch; reverse with: git apply --reverse --index {}",
                egolint::FIX_PATCH_PATH
            );
            Ok(0)
        }
        Command::Validate(arguments) => {
            execute_validate(&workspace, cli.config.as_deref(), &arguments)
        }
        Command::Gitignore(arguments) => {
            execute_gitignore(&workspace, cli.config.as_deref(), &arguments)
        }
        Command::IssueTitle { command } => execute_issue_title(&workspace, command),
        Command::Intelligence { command } => execute_intelligence(&workspace, command),
        Command::Plan(arguments) => {
            let (_, plan) = build(
                &workspace,
                cli.config.as_deref(),
                Operation::Check,
                &arguments,
                false,
                false,
            )?;
            print_plan(&plan, arguments.format)?;
            Ok(0)
        }
        Command::Capabilities => {
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &egolint::capabilities::CapabilityRegistry::built_in()?
                )?
            );
            Ok(0)
        }
        Command::Baseline(arguments) => execute_baseline(&workspace, arguments),
        Command::Doctor(arguments) => {
            let (_, plan) = build(
                &workspace,
                cli.config.as_deref(),
                Operation::Check,
                &arguments,
                true,
                false,
            )?;
            plan.doctor()?;
            print_plan(&plan, arguments.format)?;
            Ok(0)
        }
        Command::Config {
            command: ConfigCommand::Explain { format },
        }
        | Command::Explain { format } => explain(&workspace, cli.config.as_deref(), format),
        Command::Schema { kind } => {
            print_schema(kind)?;
            Ok(0)
        }
    }
}

fn execute_web_runtime(
    workspace: &Path,
    manifest: &str,
    execute: bool,
    python: &Path,
) -> Result<i32, EgolintError> {
    let report = egolint::governed::web(workspace, manifest, execute, python)?;
    print_governed_report(&report)
}

fn print_governed_report(report: &serde_json::Value) -> Result<i32, EgolintError> {
    println!("{}", serde_json::to_string_pretty(report)?);
    Ok(if report["status"] == "unavailable" {
        exit_code::CONFIGURATION
    } else {
        exit_code::CLEAN
    })
}

fn execute_branch_ref(
    workspace: &Path,
    policy: &Path,
    name: Option<&str>,
    context: &str,
) -> Result<i32, EgolintError> {
    let path = workspace.join(policy);
    if !std::fs::symlink_metadata(&path)
        .map(|m| m.is_file())
        .unwrap_or(false)
    {
        return Err(EgolintError::Configuration(
            "candidate branch policy must be a regular non-symlink file".into(),
        ));
    }
    let file = std::fs::File::open(&path)
        .map_err(|_| EgolintError::Configuration("candidate branch policy unavailable".into()))?;
    if !file.metadata().map(|m| m.is_file()).unwrap_or(false) {
        return Err(EgolintError::Configuration(
            "candidate branch policy must be a regular file".into(),
        ));
    }
    let mut bytes = Vec::new();
    file.take(65_537)
        .read_to_end(&mut bytes)
        .map_err(|_| EgolintError::Configuration("candidate branch policy read failed".into()))?;
    if bytes.len() > 65_536 {
        return Err(EgolintError::Configuration(
            "candidate branch policy exceeds its byte limit".into(),
        ));
    }
    let selected: egolint::branch_refs::CandidatePolicy =
        serde_json::from_slice(&bytes).map_err(|_| {
            EgolintError::Configuration("candidate branch policy is incompatible".into())
        })?;
    let report = egolint::branch_refs::validate(&selected, name, context);
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(
        if matches!(
            report.status,
            "unsupported-policy" | "invalid-input" | "insufficient-evidence"
        ) {
            exit_code::CONFIGURATION
        } else {
            exit_code::CLEAN
        },
    )
}

fn execute_governed(workspace: &Path, arguments: &GovernedArgs) -> Result<i32, EgolintError> {
    let family = match arguments.family {
        GovernedFamily::Diagnosis => "diagnosis",
        GovernedFamily::Claims => "claims",
    };
    let target = arguments
        .write_report
        .then(|| egolint::governed::prepare_report(workspace, family))
        .transpose()?;
    let report = egolint::governed::validate(
        workspace,
        family,
        &arguments.declaration,
        &arguments.as_of,
        arguments.source_revision.as_deref(),
        arguments.index.as_deref(),
        &arguments.python,
    )?;
    if let Some(target) = target {
        egolint::sarif::write_json_atomic(&report, &target)?;
        println!(
            "governed {family}: {}; inspect the private governed report",
            report["status"].as_str().unwrap_or("unavailable")
        );
        Ok(if report["status"] == "unavailable" {
            exit_code::CONFIGURATION
        } else {
            exit_code::CLEAN
        })
    } else {
        print_governed_report(&report)
    }
}

fn evaluate_structural(
    plan: &ExecutionPlan,
    findings: &mut Vec<Finding>,
) -> Result<Option<ToolResult>, EgolintError> {
    let selected = plan.view.capabilities.iter().any(|c| {
        c.id == egolint::structural::TOOL_ID
            && c.applicable
            && matches!(
                c.state,
                egolint::capabilities::CapabilityState::Selected
                    | egolint::capabilities::CapabilityState::Unavailable
            )
    });
    if !selected {
        return Ok(None);
    }
    let result = egolint::structural::run(&plan.view.workspace)?;
    findings.extend(result.findings);
    Ok(Some(result.tool))
}

fn evaluate_epubcheck(
    plan: &ExecutionPlan,
    arguments: &RunArgs,
    findings: &mut Vec<Finding>,
) -> Result<Option<ToolResult>, EgolintError> {
    use sha2::{Digest, Sha256};
    if arguments.epubs.is_empty()
        || !plan.view.capabilities.iter().any(|c| {
            c.id == egolint::epubcheck::TOOL_ID
                && c.applicable
                && matches!(
                    c.state,
                    egolint::capabilities::CapabilityState::Selected
                        | egolint::capabilities::CapabilityState::Unavailable
                )
        })
    {
        return Ok(None);
    }
    plan.validate_report_path()?;
    let mut result = egolint::epubcheck::run(
        &plan.view.workspace,
        &arguments.epubs,
        arguments.epub_timeout_ms,
    );
    let target = plan.report_path().join(egolint::epubcheck::REPORT);
    egolint::sarif::write_json_atomic(&serde_json::to_value(&result.report)?, &target)?;
    let bytes = std::fs::read(&target).map_err(|source| EgolintError::Filesystem {
        path: target,
        source,
    })?;
    result.tool.evidence.push(EvidenceReference {
        schema_version: 1,
        kind: EvidenceKind::AdapterReport,
        path: PathBuf::from(".reports/egolint/epubcheck.json"),
        sha256: Some(format!("{:x}", Sha256::digest(bytes))),
        description: Some(result.report.reason),
    });
    findings.extend(result.findings);
    Ok(Some(result.tool))
}

fn evaluate_semver(
    plan: &ExecutionPlan,
    arguments: &RunArgs,
    findings: &mut Vec<Finding>,
) -> Result<Option<ToolResult>, EgolintError> {
    let Some(path) = &arguments.cargo_semver_checks else {
        return Ok(None);
    };
    let selected = plan.view.capabilities.iter().any(|c| {
        c.id == egolint::cargo_semver::TOOL_ID
            && c.applicable
            && matches!(
                c.state,
                egolint::capabilities::CapabilityState::Selected
                    | egolint::capabilities::CapabilityState::Unavailable
            )
    });
    if !selected {
        return Ok(None);
    }
    plan.validate_report_path()?;
    let result = egolint::cargo_semver::run(plan, path)?;
    findings.extend(result.findings);
    Ok(Some(result.tool))
}

fn execute_baseline(workspace: &Path, arguments: BaselineArgs) -> Result<i32, EgolintError> {
    let path = workspace.join(&arguments.report);
    let metadata = path
        .symlink_metadata()
        .map_err(|source| EgolintError::Filesystem {
            path: path.clone(),
            source,
        })?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > 16 * 1024 * 1024
    {
        return Err(EgolintError::Configuration(
            "baseline report must be a bounded regular file".to_owned(),
        ));
    }
    let report: RunReport = serde_json::from_slice(
        &std::fs::read(&path).map_err(|source| EgolintError::Filesystem { path, source })?,
    )?;
    let baseline = egolint::enforcement::Baseline::from_report(
        workspace,
        &report,
        arguments.repository,
        arguments.evaluation_date,
        arguments.expires_on,
        arguments.reviewed_by,
        arguments.review_reference,
    )?;
    let digest = baseline.write_new(workspace, &arguments.output)?;
    println!(
        "Candidate baseline written; SHA-256: {digest}. Review metadata is caller-supplied, not independently authenticated."
    );
    Ok(0)
}

fn apply_adoption(
    workspace: &Path,
    resolved: &ResolvedConfig,
    plan: &ExecutionPlan,
    report: &mut RunReport,
    evaluation_date: Option<&str>,
) -> Result<(), EgolintError> {
    let decision = egolint::enforcement::evaluate(
        workspace,
        report,
        &resolved.config.enforcement,
        plan.view.invocation,
        evaluation_date,
    )?;
    report.egolint_exit_code = decision.effective_exit_code;
    report.enforcement = Some(decision);
    report.validate()
}

fn skip_automatic_manual(
    workspace: &Path,
    resolved: &ResolvedConfig,
    plan: &ExecutionPlan,
) -> Result<bool, EgolintError> {
    if !resolved
        .config
        .enforcement
        .should_skip(plan.view.invocation)
    {
        return Ok(false);
    }
    plan.prepare_report_directory()?;
    let mut report = RunReport::from_plan(&plan.view, Some(0));
    report.set_normalized(
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        ReportCompleteness::Normalized,
    )?;
    apply_adoption(workspace, resolved, plan, &mut report, None)?;
    write_run_outputs(plan, &report, false, None, None, None, None)?;
    print_findings(&report);
    Ok(true)
}

fn execute_intelligence(
    workspace: &Path,
    command: IntelligenceCommand,
) -> Result<i32, EgolintError> {
    let IntelligenceCommand::ValidateCoverage { input } = command;
    let path = workspace.join(input);
    let input_error = || {
        EgolintError::Configuration(
            "coverage input must be a readable regular JSON file within the 4 MiB limit".into(),
        )
    };
    let metadata = std::fs::symlink_metadata(&path).map_err(|_| input_error())?;
    if !metadata.is_file() || metadata.len() > MAX_INPUT_BYTES as u64 {
        return Err(input_error());
    }
    let mut bytes = Vec::new();
    std::fs::File::open(&path)
        .map_err(|_| input_error())?
        .take(MAX_INPUT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| input_error())?;
    let report = validate_coverage(&bytes)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(match report.status {
        CoverageStatus::Valid => exit_code::CLEAN,
        CoverageStatus::Invalid => exit_code::FINDINGS,
        CoverageStatus::Unavailable => exit_code::CONFIGURATION,
    })
}

fn execute_issue_title(workspace: &Path, command: IssueTitleCommand) -> Result<i32, EgolintError> {
    let policy = IssueTitlePolicy::bundled()?;
    match command {
        IssueTitleCommand::Validate { input } => {
            let path = workspace.join(input);
            let bytes = std::fs::read(&path).map_err(|source| {
                if source.kind() == std::io::ErrorKind::NotFound {
                    EgolintError::MissingPath(path.clone())
                } else {
                    EgolintError::Filesystem {
                        path: path.clone(),
                        source,
                    }
                }
            })?;
            let snapshot: IssueTitleSnapshot = serde_json::from_slice(&bytes).map_err(|_| {
                EgolintError::Configuration(
                    "invalid issue-title snapshot: expected schema_version, complete, title, and labels".into(),
                )
            })?;
            let report = policy.validate(&snapshot)?;
            println!("{}", serde_json::to_string_pretty(&report)?);
            Ok(match report.status {
                IssueTitleStatus::Conformant => exit_code::CLEAN,
                IssueTitleStatus::Unavailable => exit_code::CONFIGURATION,
                _ => exit_code::FINDINGS,
            })
        }
        IssueTitleCommand::Format {
            kind,
            reviewed_subject,
        } => {
            let proposal = policy.format(&kind, &reviewed_subject)?;
            println!("{}", serde_json::to_string_pretty(&proposal)?);
            Ok(exit_code::CLEAN)
        }
    }
}

fn explain(
    workspace: &Path,
    config_path: Option<&Path>,
    format: OutputFormat,
) -> Result<i32, EgolintError> {
    let resolved = Config::resolve(workspace, config_path, &ConfigOverrides::default())?;
    print_config(&resolved, format)?;
    Ok(0)
}

fn canonical_workspace(path: &Path) -> Result<PathBuf, EgolintError> {
    if !path.is_dir() {
        return Err(EgolintError::MissingPath(path.to_path_buf()));
    }
    path.canonicalize()
        .map_err(|source| EgolintError::Filesystem {
            path: path.to_path_buf(),
            source,
        })
}

fn build(
    workspace: &Path,
    config_path: Option<&Path>,
    operation: Operation,
    arguments: &RunArgs,
    require_runtime: bool,
    native_only: bool,
) -> Result<(ResolvedConfig, ExecutionPlan), EgolintError> {
    let overrides = ConfigOverrides {
        enforcement_mode: arguments.enforcement,
        profile: arguments.profile,
        runtime: arguments.runtime,
        image: arguments.image.clone(),
        pull_policy: arguments.pull_policy,
        network: arguments.network,
        megalinter_config: arguments.megalinter_config.clone(),
    };
    let resolved = Config::resolve(workspace, config_path, &overrides)?;
    validate_native_selection(&resolved, arguments)?;
    let mut options = plan_options(workspace, arguments)?;
    options.native_only = native_only;
    let plan = ExecutionPlan::build(workspace, &resolved, operation, &options, require_runtime)?;
    Ok((resolved, plan))
}

fn validate_native_selection(
    resolved: &ResolvedConfig,
    arguments: &RunArgs,
) -> Result<(), EgolintError> {
    if !resolved.config.capabilities.enabled {
        if !arguments.epubs.is_empty() {
            return Err(EgolintError::Configuration(
                "--epub requires capabilities.enabled=true".to_owned(),
            ));
        }
        if arguments.cargo_semver_checks.is_some() {
            return Err(EgolintError::Configuration(
                "--cargo-semver-checks requires capabilities.enabled=true".to_owned(),
            ));
        }
        return Ok(());
    }
    for (id, requested) in [
        (egolint::epubcheck::TOOL_ID, !arguments.epubs.is_empty()),
        (
            egolint::cargo_semver::TOOL_ID,
            arguments.cargo_semver_checks.is_some(),
        ),
        (
            "EGOLINT_REPOSITORY_RELEASE",
            arguments.release_adoption_state.is_some(),
        ),
        (
            "EGOLINT_REPOSITORY_CONTRACT",
            !arguments.repository_contracts.is_empty(),
        ),
        (
            "EGOLINT_REPOSITORY_CONTINUITY",
            arguments.repository_continuity.is_some(),
        ),
        (
            "EGOLINT_REPOSITORY_INTELLIGENCE",
            arguments.repository_intelligence.is_some(),
        ),
        (
            "EGOLINT_REPOSITORY_PRESENTATION",
            arguments.repository_presentation.is_some(),
        ),
    ] {
        if requested
            && (resolved.config.capabilities.disable.contains(id)
                || arguments
                    .disable_linters
                    .iter()
                    .any(|disabled| disabled.trim().eq_ignore_ascii_case(id)))
        {
            return Err(EgolintError::Configuration(format!(
                "explicitly requested native capability {id} is disabled by configuration"
            )));
        }
        if !requested
            && id != "EGOLINT_REPOSITORY_RELEASE"
            && resolved.config.capabilities.declarations.contains(id)
        {
            return Err(EgolintError::Configuration(format!(
                "native capability {id} requires its explicit CLI policy input"
            )));
        }
    }
    Ok(())
}

fn native_capability_selected(plan: &ExecutionPlan, id: &str) -> bool {
    // Empty decisions preserve legacy profile behavior and bounded fix preview.
    plan.view.capabilities.is_empty()
        || plan.view.capabilities.iter().any(|decision| {
            decision.id == id && decision.state == egolint::capabilities::CapabilityState::Selected
        })
}

fn plan_linter_overrides(arguments: &RunArgs) -> Result<(Vec<String>, Vec<String>), EgolintError> {
    let mut enabled = arguments.enable_linters.clone();
    let mut disabled = arguments.disable_linters.clone();
    if !arguments.only_linters.is_empty() {
        let registry = egolint::capabilities::CapabilityRegistry::built_in()?;
        let known: std::collections::BTreeSet<_> = registry
            .capabilities
            .iter()
            .filter(|tool| tool.provider == "megalinter")
            .map(|tool| tool.id.clone())
            .collect();
        let selected: std::collections::BTreeSet<_> = arguments
            .only_linters
            .iter()
            .map(|id| id.trim().to_ascii_uppercase())
            .collect();
        if let Some(unknown) = selected.difference(&known).next() {
            return Err(EgolintError::Configuration(format!(
                "--only-linter requires a known MegaLinter identifier: {unknown}"
            )));
        }
        if disabled
            .iter()
            .any(|id| selected.contains(&id.trim().to_ascii_uppercase()))
        {
            return Err(EgolintError::Configuration(
                "--only-linter and --disable-linter select the same tool".to_owned(),
            ));
        }
        enabled = selected.iter().cloned().collect();
        disabled.extend(known.difference(&selected).cloned());
    }
    Ok((enabled, disabled))
}

fn plan_options(workspace: &Path, arguments: &RunArgs) -> Result<PlanOptions, EgolintError> {
    let (enabled, disabled) = plan_linter_overrides(arguments)?;
    let semver_policy = arguments
        .cargo_semver_checks
        .as_ref()
        .map(|path| {
            egolint::cargo_semver::ComparisonInput::load_bound(workspace, path)
                .map(|(input, digest)| (input.policy_identity(), digest))
        })
        .transpose()?;
    Ok(PlanOptions {
        release_comparison: arguments.cargo_semver_checks.is_some(),
        cargo_semver_policy: semver_policy.as_ref().map(|(policy, _)| policy.clone()),
        cargo_semver_input_sha256: semver_policy.as_ref().map(|(_, digest)| digest.clone()),
        native_only: false,
        policy_inputs: arguments
            .repository_contracts
            .iter()
            .chain(&arguments.suppressions)
            .cloned()
            .chain(
                [
                    arguments.repository_continuity.clone(),
                    arguments.repository_intelligence.clone(),
                    arguments.repository_presentation.clone(),
                ]
                .into_iter()
                .flatten(),
            )
            .collect(),
        policy_overrides: [
            Some(format!(
                "release-adoption:{:?}",
                arguments.release_adoption_state
            )),
            semver_policy.map(|(hash, _)| format!("rust-semver:{hash}")),
            (!arguments.epubs.is_empty()).then(|| format!("epubcheck-paths:{:?}", arguments.epubs)),
        ]
        .into_iter()
        .flatten()
        .collect(),
        invocation: arguments
            .invocation
            .unwrap_or_else(egolint::enforcement::Invocation::from_environment),
        changed_only: arguments.changed_only,
        enable_linters: enabled,
        disable_linters: disabled,
        declared_capabilities: [
            arguments.ast_grep.then_some("AST_GREP"),
            (!arguments.epubs.is_empty()).then_some(egolint::epubcheck::TOOL_ID),
            arguments
                .cargo_semver_checks
                .as_ref()
                .map(|_| egolint::cargo_semver::TOOL_ID),
            (!arguments.repository_contracts.is_empty()).then_some("EGOLINT_REPOSITORY_CONTRACT"),
            arguments
                .repository_continuity
                .as_ref()
                .map(|_| "EGOLINT_REPOSITORY_CONTINUITY"),
            arguments
                .repository_intelligence
                .as_ref()
                .map(|_| "EGOLINT_REPOSITORY_INTELLIGENCE"),
            arguments
                .repository_presentation
                .as_ref()
                .map(|_| "EGOLINT_REPOSITORY_PRESENTATION"),
        ]
        .into_iter()
        .flatten()
        .map(str::to_owned)
        .collect(),
    })
}

// A reserved output must never double as an explicitly selected input. Reject
// lexical paths and existing aliases before invalidation can unlink that input.
fn protect_report_input(workspace: &Path, requested: &Path) -> Result<(), EgolintError> {
    let candidate = workspace.join(requested);
    let mut normalized = PathBuf::new();
    for component in candidate.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    let boundary = workspace.join(REPORT_DIRECTORY);
    if normalized.starts_with(&boundary)
        || candidate
            .canonicalize()
            .is_ok_and(|path| path.starts_with(&boundary))
    {
        return Err(EgolintError::Configuration(format!(
            "input may not use Egolint's writable report boundary: {}",
            requested.display()
        )));
    }
    Ok(())
}

fn begin_report_run(
    workspace: &Path,
    config_path: Option<&Path>,
    inputs: &[&Path],
) -> Result<(), EgolintError> {
    let config_paths = Config::input_paths(workspace, config_path);
    for path in &config_paths {
        protect_report_input(workspace, path)?;
    }
    for path in inputs {
        protect_report_input(workspace, path)?;
    }
    if let Some(path) = std::env::var_os("EGOLINT_MEGALINTER_CONFIG") {
        protect_report_input(workspace, Path::new(&path))?;
    }
    // Preserve declared adapter inputs too. Syntax/type errors remain the
    // normal resolver's responsibility and must still invalidate old reports.
    for path in config_paths {
        if !path.is_file() {
            continue;
        }
        if let Ok(contents) = std::fs::read_to_string(path) {
            if let Ok(table) = toml::from_str::<toml::Table>(&contents) {
                if let Some(path) = table.get("megalinter-config").and_then(toml::Value::as_str) {
                    protect_report_input(workspace, Path::new(path))?;
                }
            }
        }
    }
    invalidate_run_artifacts(workspace)
}

fn begin_native_run(
    workspace: &Path,
    config_path: Option<&Path>,
    arguments: &RunArgs,
) -> Result<(), EgolintError> {
    // A provider review document is an input capability, never a managed output.
    // Protect it and any declared local evidence before stale report cleanup.
    let review = Path::new(egolint::cargo_machete::REVIEW_FILE);
    protect_report_input(workspace, review)?;
    protect_report_input(workspace, Path::new("Cargo.toml"))?;
    let review_path = workspace.join(review);
    if review_path.symlink_metadata().is_ok_and(|metadata| {
        metadata.is_file()
            && !metadata.file_type().is_symlink()
            && metadata.len() <= 4 * 1024 * 1024
    }) {
        if let Ok(bytes) = std::fs::read(&review_path) {
            if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                for record in value["exceptions"].as_array().into_iter().flatten() {
                    if let Some(evidence) = record["evidence"]
                        .as_str()
                        .filter(|s| !s.starts_with("https://"))
                    {
                        protect_report_input(
                            workspace,
                            Path::new(evidence.split('#').next().unwrap_or("")),
                        )?;
                    }
                }
            }
        }
    }
    // Protect declared nested artifacts before run-owned output invalidation.
    // Shape validation remains the resolver's responsibility, after cleanup.
    if let Some(path) = &arguments.cargo_semver_checks {
        protect_report_input(workspace, path)?;
        let candidate = workspace.join(path);
        if std::fs::metadata(&candidate).is_ok_and(|m| m.is_file() && m.len() <= 256 * 1024) {
            if let Ok(file) = std::fs::File::open(candidate) {
                let mut bytes = Vec::new();
                let bounded = file.take(256 * 1024 + 1).read_to_end(&mut bytes).is_ok()
                    && bytes.len() <= 256 * 1024;
                if let Some(value) = bounded
                    .then(|| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
                    .flatten()
                {
                    for comparison in value["comparisons"].as_array().into_iter().flatten() {
                        for side in ["current", "baseline"] {
                            if let Some(artifact) = comparison[side]["rustdoc"].as_str() {
                                protect_report_input(workspace, Path::new(artifact))?;
                            }
                        }
                    }
                }
            }
        }
    }
    for path in &arguments.epubs {
        protect_report_input(workspace, path)?;
    }
    let inputs = arguments
        .repository_contracts
        .iter()
        .chain(&arguments.suppressions)
        .chain(&arguments.epubs)
        .map(PathBuf::as_path)
        .chain(
            [
                arguments.cargo_semver_checks.as_deref(),
                arguments.megalinter_config.as_deref(),
                arguments.repository_continuity.as_deref(),
                arguments.repository_intelligence.as_deref(),
                arguments.repository_presentation.as_deref(),
            ]
            .into_iter()
            .flatten(),
        )
        .collect::<Vec<_>>();
    begin_report_run(workspace, config_path, &inputs)
}

fn execute_selected_engine(plan: &ExecutionPlan) -> Result<(Option<i32>, bool), EgolintError> {
    let selected = plan.view.capabilities.is_empty()
        || plan.view.capabilities.iter().any(|capability| {
            capability.provider == "megalinter"
                && capability.state == egolint::capabilities::CapabilityState::Selected
        });
    if selected {
        Ok((plan.execute()?.code(), true))
    } else {
        plan.prepare_report_directory()?;
        Ok((Some(0), false))
    }
}

fn execute_lint(
    workspace: &Path,
    config_path: Option<&Path>,
    arguments: &RunArgs,
) -> Result<i32, EgolintError> {
    begin_native_run(workspace, config_path, arguments)?;
    let (resolved, plan) = build(
        workspace,
        config_path,
        Operation::Check,
        arguments,
        true,
        false,
    )?;
    if skip_automatic_manual(workspace, &resolved, &plan)? {
        return Ok(0);
    }
    // Load every repository-owned policy input before invoking the untrusted
    // adapter. The check container receives only a read-only repository mount,
    // but this ordering also prevents a compromised runtime or report mount
    // from selecting a different contract for post-processing.
    let native = evaluate_native(workspace, arguments, &plan)?;
    let mut suppressions = load_suppressions(workspace, arguments)?;
    let (status, engine_selected) = execute_selected_engine(&plan)?;
    plan.validate_report_path()?;

    let adapter = normalize_workspace(workspace, plan.view.profile)?;
    let mut tool_results = adapter
        .as_ref()
        .map_or_else(Vec::new, |normalized| normalized.tool_results.clone());
    let mut findings = native.findings;
    let formatting_failed = evaluate_formatting(&plan, &mut tool_results, &mut findings);
    let machete_failed = evaluate_machete(&plan, &mut tool_results, &mut findings)?;
    let structural_tool = evaluate_structural(&plan, &mut findings)?;
    let semver_tool = evaluate_semver(&plan, arguments, &mut findings)?;
    let epub_tool = evaluate_epubcheck(&plan, arguments, &mut findings)?;
    let mut evidence = native.evidence;
    let continuity_report = native.continuity_report;
    let continuity_rollout = native.continuity_rollout;
    let intelligence_report = native.intelligence_report;
    let intelligence_enforcement = native.intelligence_enforcement;
    let presentation_report = native.presentation_report;
    let presentation_mode = native.presentation_mode;
    let release_report = native.release_report;
    let mut completeness = if let Some(normalized) = adapter {
        findings.extend(normalized.findings);
        evidence.extend(normalized.evidence);
        normalized.completeness
    } else if engine_selected {
        ReportCompleteness::Partial
    } else {
        ReportCompleteness::Normalized
    };
    if !matches!(status, Some(exit_code::CLEAN | exit_code::FINDINGS)) {
        completeness = ReportCompleteness::Partial;
    }
    if formatting_failed
        || machete_failed
        || tool_execution_failed(semver_tool.as_ref())
        || tool_execution_failed(epub_tool.as_ref())
    {
        completeness = ReportCompleteness::Partial;
    }
    add_runtime_failure(status, &mut tool_results);
    evaluate_suppressions(
        &mut findings,
        &mut suppressions,
        arguments.evaluation_date.as_deref(),
    )?;
    add_native_tool_results(
        &mut tool_results,
        &findings,
        !arguments.repository_contracts.is_empty(),
        continuity_rollout,
        intelligence_enforcement,
        presentation_mode,
        release_report.as_ref(),
        !suppressions.is_empty(),
        &plan,
    );
    reconcile_suppressed_tool_results(&mut tool_results, &findings);
    tool_results.extend(structural_tool);
    tool_results.extend(semver_tool);
    tool_results.extend(epub_tool);

    let mut report = RunReport::from_plan(&plan.view, status);
    report.set_normalized(tool_results, findings, suppressions, evidence, completeness)?;
    apply_adoption(
        workspace,
        &resolved,
        &plan,
        &mut report,
        arguments.evaluation_date.as_deref(),
    )?;
    write_run_outputs(
        &plan,
        &report,
        plan.view.profile == Profile::DependencyDebt,
        continuity_report.as_ref(),
        intelligence_report.as_ref(),
        presentation_report.as_ref(),
        release_report.as_ref(),
    )?;
    print_findings(&report);
    if let Some(release_report) = &release_report {
        println!("{}", release_report.render_text());
    }
    Ok(report.egolint_exit_code)
}

fn tool_execution_failed(tool: Option<&ToolResult>) -> bool {
    tool.is_some_and(|t| {
        matches!(
            t.status,
            ToolStatus::ExecutionError
                | ToolStatus::TimedOut
                | ToolStatus::ConfigurationError
                | ToolStatus::MissingFromImage
        )
    })
}

fn evaluate_formatting(
    plan: &ExecutionPlan,
    tools: &mut Vec<ToolResult>,
    findings: &mut Vec<Finding>,
) -> bool {
    let Some(formatting) = plan.run_formatter_check() else {
        return false;
    };
    let failed = matches!(
        formatting.tool.status,
        ToolStatus::ExecutionError | ToolStatus::TimedOut
    );
    findings.extend(formatting.findings);
    tools.push(formatting.tool);
    failed
}

fn evaluate_machete(
    plan: &ExecutionPlan,
    tools: &mut Vec<ToolResult>,
    findings: &mut Vec<Finding>,
) -> Result<bool, EgolintError> {
    use sha2::{Digest, Sha256};
    let Some(mut result) = plan.run_cargo_machete() else {
        return Ok(false);
    };
    plan.validate_report_path()?;
    let target = plan.report_path().join(egolint::cargo_machete::REPORT_FILE);
    egolint::sarif::write_json_atomic(&serde_json::to_value(&result.report)?, &target)?;
    let bytes = std::fs::read(&target).map_err(|source| EgolintError::Filesystem {
        path: target,
        source,
    })?;
    result.tool.evidence.push(EvidenceReference {
        schema_version: 1,
        kind: EvidenceKind::AdapterReport,
        path: PathBuf::from(".reports/egolint/cargo-machete.json"),
        sha256: Some(format!("{:x}", Sha256::digest(bytes))),
        description: Some(result.report.reason),
    });
    let failed = !matches!(
        result.tool.status,
        ToolStatus::Passed | ToolStatus::PassedWithWarnings | ToolStatus::NotApplicable
    );
    findings.extend(result.findings);
    tools.push(result.tool);
    Ok(failed)
}

fn native_debt_is_partial(plan: &ExecutionPlan) -> bool {
    plan.view.profile == Profile::DependencyDebt
        && plan
            .view
            .capabilities
            .iter()
            .any(|cap| cap.reason == "not_executed_by_native_validation")
}

fn execute_validate(
    workspace: &Path,
    config_path: Option<&Path>,
    arguments: &RunArgs,
) -> Result<i32, EgolintError> {
    begin_native_run(workspace, config_path, arguments)?;
    let (resolved, mut plan) = build(
        workspace,
        config_path,
        Operation::Check,
        arguments,
        false,
        true,
    )?;
    if skip_automatic_manual(workspace, &resolved, &plan)? {
        return Ok(0);
    }
    for decision in &mut plan.view.capabilities {
        if matches!(
            decision.placement,
            egolint::capabilities::Placement::FullImage
                | egolint::capabilities::Placement::ConfigurationOnly
                | egolint::capabilities::Placement::SpecializedImage
        ) && matches!(
            decision.state,
            egolint::capabilities::CapabilityState::Selected
                | egolint::capabilities::CapabilityState::Unavailable
        ) {
            decision.state = egolint::capabilities::CapabilityState::Skipped;
            "not_executed_by_native_validation".clone_into(&mut decision.reason);
        }
    }
    plan.prepare_report_directory()?;
    let native = evaluate_native(workspace, arguments, &plan)?;
    let mut findings = native.findings;
    let structural_tool = evaluate_structural(&plan, &mut findings)?;
    let mut tool_results = Vec::new();
    let machete_failed = evaluate_machete(&plan, &mut tool_results, &mut findings)?;
    let semver_tool = evaluate_semver(&plan, arguments, &mut findings)?;
    let epub_tool = evaluate_epubcheck(&plan, arguments, &mut findings)?;
    let continuity_report = native.continuity_report;
    let continuity_rollout = native.continuity_rollout;
    let intelligence_report = native.intelligence_report;
    let intelligence_enforcement = native.intelligence_enforcement;
    let presentation_report = native.presentation_report;
    let presentation_mode = native.presentation_mode;
    let release_report = native.release_report;
    let mut suppressions = load_suppressions(workspace, arguments)?;
    evaluate_suppressions(
        &mut findings,
        &mut suppressions,
        arguments.evaluation_date.as_deref(),
    )?;
    add_native_tool_results(
        &mut tool_results,
        &findings,
        !arguments.repository_contracts.is_empty(),
        continuity_rollout,
        intelligence_enforcement,
        presentation_mode,
        release_report.as_ref(),
        !suppressions.is_empty(),
        &plan,
    );
    tool_results.extend(structural_tool);
    let semver_failed = tool_execution_failed(semver_tool.as_ref());
    tool_results.extend(semver_tool);
    let epub_failed = tool_execution_failed(epub_tool.as_ref());
    tool_results.extend(epub_tool);
    let mut report = RunReport::from_plan(&plan.view, Some(exit_code::CLEAN));
    report.set_normalized(
        tool_results,
        findings,
        suppressions,
        native.evidence,
        if machete_failed || semver_failed || epub_failed || native_debt_is_partial(&plan) {
            ReportCompleteness::Partial
        } else {
            ReportCompleteness::Normalized
        },
    )?;
    apply_adoption(
        workspace,
        &resolved,
        &plan,
        &mut report,
        arguments.evaluation_date.as_deref(),
    )?;
    write_run_outputs(
        &plan,
        &report,
        plan.view.profile == Profile::DependencyDebt,
        continuity_report.as_ref(),
        intelligence_report.as_ref(),
        presentation_report.as_ref(),
        release_report.as_ref(),
    )?;
    print_findings(&report);
    if let Some(release_report) = &release_report {
        println!("{}", release_report.render_text());
    }
    Ok(report.egolint_exit_code)
}

fn execute_gitignore(
    workspace: &Path,
    config_path: Option<&Path>,
    arguments: &GitignoreArgs,
) -> Result<i32, EgolintError> {
    begin_report_run(workspace, config_path, &[arguments.policy.as_path()])?;
    let policy = RepositoryGitignorePolicy::load(workspace, &arguments.policy)?;
    let (resolved, plan) = build(
        workspace,
        config_path,
        Operation::Check,
        &RunArgs::default(),
        false,
        true,
    )?;
    if skip_automatic_manual(workspace, &resolved, &plan)? {
        return Ok(0);
    }
    plan.prepare_report_directory()?;
    let evaluation = evaluate_gitignore(
        workspace,
        &policy,
        &arguments.policy,
        &arguments.evaluation_date,
    )?;
    let tool = native_tool_result(
        repository_gitignore::TOOL_ID,
        &evaluation.findings,
        Enforcement::Blocking,
    );
    let mut report = RunReport::from_plan(&plan.view, Some(exit_code::CLEAN));
    report.set_normalized(
        vec![tool],
        evaluation.findings,
        Vec::new(),
        vec![EvidenceReference {
            schema_version: CONTRACT_VERSION,
            kind: EvidenceKind::Other,
            path: PathBuf::from(repository_gitignore::REPORT_PATH),
            sha256: None,
            description: Some("Pinned gitignore composition and isolated Git evidence.".to_owned()),
        }],
        ReportCompleteness::Partial,
    )?;
    apply_adoption(
        workspace,
        &resolved,
        &plan,
        &mut report,
        Some(&arguments.evaluation_date),
    )?;
    write_gitignore_report_atomic(
        &evaluation.report,
        &workspace.join(repository_gitignore::REPORT_PATH),
    )?;
    write_run_outputs(&plan, &report, false, None, None, None, None)?;
    print_findings(&report);
    println!(
        "gitignore: {} (see {})",
        serde_json::to_value(evaluation.report.status)?
            .as_str()
            .unwrap_or("incomplete"),
        repository_gitignore::REPORT_PATH
    );
    Ok(report.egolint_exit_code)
}

fn execute_fix_preview(
    workspace: &Path,
    config_path: Option<&Path>,
    arguments: &RunArgs,
) -> Result<i32, EgolintError> {
    if !arguments.epubs.is_empty() {
        return Err(EgolintError::Configuration(
            "--epub supports read-only lint/validate, not fix preview".to_owned(),
        ));
    }
    if arguments.ast_grep {
        return Err(EgolintError::Configuration(
            "ast-grep is check-only and cannot be selected for fix preview".to_owned(),
        ));
    }
    begin_native_run(workspace, config_path, arguments)?;
    let (resolved, plan) = build(
        workspace,
        config_path,
        Operation::Fix,
        arguments,
        false,
        false,
    )?;
    let outcome = run_isolated_fix(workspace, &resolved, &plan_options(workspace, arguments)?)?;
    let native = evaluate_native(workspace, arguments, &plan)?;
    let mut findings = native.findings;
    let continuity_report = native.continuity_report;
    let continuity_rollout = native.continuity_rollout;
    let intelligence_report = native.intelligence_report;
    let intelligence_enforcement = native.intelligence_enforcement;
    let presentation_report = native.presentation_report;
    let presentation_mode = native.presentation_mode;
    let release_report = native.release_report;
    let mut suppressions = load_suppressions(workspace, arguments)?;
    evaluate_suppressions(
        &mut findings,
        &mut suppressions,
        arguments.evaluation_date.as_deref(),
    )?;
    let mut tool_results = Vec::new();
    add_native_tool_results(
        &mut tool_results,
        &findings,
        !arguments.repository_contracts.is_empty(),
        continuity_rollout,
        intelligence_enforcement,
        presentation_mode,
        release_report.as_ref(),
        !suppressions.is_empty(),
        &plan,
    );
    let mut report = RunReport::from_plan(&plan.view, outcome.adapter_exit_code);
    let mut evidence = native.evidence;
    evidence.push(EvidenceReference {
        schema_version: CONTRACT_VERSION,
        kind: EvidenceKind::Other,
        path: outcome.patch_path.clone(),
        sha256: Some(outcome.patch_sha256.clone()),
        description: Some(
            "Bounded fix preview generated outside the original worktree.".to_owned(),
        ),
    });
    report.set_normalized(
        tool_results,
        findings,
        suppressions,
        evidence,
        ReportCompleteness::Partial,
    )?;
    write_run_outputs(
        &plan,
        &report,
        false,
        continuity_report.as_ref(),
        intelligence_report.as_ref(),
        presentation_report.as_ref(),
        release_report.as_ref(),
    )?;
    print_findings(&report);
    if let Some(release_report) = &release_report {
        println!("{}", release_report.render_text());
    }
    println!("Fix preview: {}", outcome.patch_path.display());
    println!("Patch SHA-256: {}", outcome.patch_sha256);
    println!("Base commit: {}", outcome.base_commit);
    println!("Expected post-tree: {}", outcome.post_tree);
    if outcome.changed {
        println!(
            "After review, apply exactly this preview with: egolint --workspace {} apply-fix --patch-sha256 {} --base-commit {} --post-tree {}",
            workspace.display(),
            outcome.patch_sha256,
            outcome.base_commit,
            outcome.post_tree
        );
    } else {
        println!("No source changes were proposed.");
    }
    Ok(report.status.exit_code())
}

struct NativeEvaluation {
    findings: Vec<Finding>,
    evidence: Vec<EvidenceReference>,
    continuity_report: Option<RepositoryContinuityReport>,
    continuity_rollout: Option<ContinuityRolloutStage>,
    intelligence_report: Option<RepositoryIntelligenceReport>,
    intelligence_enforcement: Option<IntelligenceEnforcement>,
    presentation_report: Option<RepositoryPresentationReport>,
    presentation_mode: Option<PresentationMode>,
    release_report: Option<RepositoryReleaseReport>,
}

#[allow(clippy::too_many_lines)]
fn evaluate_native(
    workspace: &Path,
    arguments: &RunArgs,
    plan: &ExecutionPlan,
) -> Result<NativeEvaluation, EgolintError> {
    let inventory = RepositoryInventory::discover(workspace)?;
    let mut findings = Vec::new();
    let mut evidence = Vec::new();
    if native_capability_selected(plan, "EGOLINT_PORTABILITY") {
        findings.extend(PortabilityRuleSet::bundled()?.evaluate(&inventory)?);
        evidence.push(EvidenceReference {
            schema_version: CONTRACT_VERSION,
            kind: EvidenceKind::Policy,
            path: PathBuf::from(".config/rules/portability.toml"),
            sha256: None,
            description: Some("Egolint's embedded versioned portability rule catalog.".to_owned()),
        });
    }
    let release_report = if native_capability_selected(plan, "EGOLINT_REPOSITORY_RELEASE") {
        let evaluation = RepositoryReleaseEvaluator::bundled()?
            .evaluate(&inventory, arguments.release_adoption_state)?;
        findings.extend(evaluation.findings);
        Some(evaluation.report)
    } else {
        None
    };
    if let Some(release_report) = &release_report {
        evidence.push(EvidenceReference {
            schema_version: CONTRACT_VERSION,
            kind: EvidenceKind::Policy,
            path: PathBuf::from("vendor/hygiene/repository-release-policy.v1.json"),
            sha256: Some(release_report.policy.hygiene_source.sha256.clone()),
            description: Some(
                "Immutable Hygiene repository-release applicability profile.".to_owned(),
            ),
        });
        evidence.push(EvidenceReference {
            schema_version: CONTRACT_VERSION,
            kind: EvidenceKind::Other,
            path: PathBuf::from(REPOSITORY_RELEASE_REPORT),
            sha256: None,
            description: Some(
                "Focused offline repository-release applicability evidence.".to_owned(),
            ),
        });
        if release_report.declaration.state == ReleaseDeclarationState::Present {
            evidence.push(EvidenceReference {
                schema_version: CONTRACT_VERSION,
                kind: EvidenceKind::Configuration,
                path: PathBuf::from(REPOSITORY_RELEASE_DECLARATION),
                sha256: release_report.declaration.sha256.clone(),
                description: Some("Repository-owned Aether release declaration.".to_owned()),
            });
        }
    }
    for contract_path in &arguments.repository_contracts {
        let (relative, contents) = read_workspace_file(workspace, contract_path, 4 * 1024 * 1024)?;
        let contents = std::str::from_utf8(&contents).map_err(|_| {
            EgolintError::Configuration(format!(
                "repository contract must contain UTF-8: {}",
                relative.display()
            ))
        })?;
        let contract = RepositoryContract::from_toml(contents, &relative)?;
        let evaluator = RepositoryContractEvaluator::new(&contract, &relative)?;
        findings.extend(evaluator.evaluate(&inventory)?);
        evidence.push(EvidenceReference {
            schema_version: CONTRACT_VERSION,
            kind: EvidenceKind::Configuration,
            path: relative,
            sha256: None,
            description: Some("Pinned local repository-contract projection.".to_owned()),
        });
    }
    let mut continuity_report = None;
    let mut continuity_rollout = None;
    if let Some(policy_path) = &arguments.repository_continuity {
        let (relative, contents) = read_workspace_file(workspace, policy_path, 4 * 1024 * 1024)?;
        let contents = std::str::from_utf8(&contents).map_err(|_| {
            EgolintError::Configuration(format!(
                "repository-continuity policy must contain UTF-8: {}",
                relative.display()
            ))
        })?;
        let policy = RepositoryContinuityPolicy::from_toml(contents, &relative)?;
        let invocation = ContinuityInvocation {
            base_revision: arguments
                .continuity_base
                .clone()
                .expect("clap requires continuity base with continuity policy"),
            head_revision: arguments
                .continuity_head
                .clone()
                .expect("clap requires continuity head with continuity policy"),
            parallel_heads: arguments.continuity_parallel_head.clone(),
            disposition: arguments
                .continuity_disposition
                .expect("clap requires continuity disposition with continuity policy"),
            transition: arguments
                .continuity_transition
                .unwrap_or(ContinuityTransition::PullRequest),
            live_verification: arguments
                .continuity_live_verification
                .unwrap_or(ContinuityLiveVerification::Unavailable),
            live_evidence: arguments.continuity_live_evidence.clone(),
            evaluation_date: arguments
                .continuity_evaluation_date
                .clone()
                .expect("clap requires continuity evaluation date with continuity policy"),
        };
        let evaluator = RepositoryContinuityEvaluator::new(&policy, &relative, invocation)?;
        let evaluation = evaluator.evaluate(workspace, &inventory)?;
        findings.extend(evaluation.findings);
        continuity_rollout = Some(policy.rollout_stage);
        continuity_report = Some(evaluation.report);
        evidence.push(EvidenceReference {
            schema_version: CONTRACT_VERSION,
            kind: EvidenceKind::Configuration,
            path: relative,
            sha256: None,
            description: Some(
                "Versioned continuity policy with immutable local Hygiene and Aether projections."
                    .to_owned(),
            ),
        });
    }
    let mut intelligence_report = None;
    let mut intelligence_enforcement = None;
    if let Some(policy_path) = &arguments.repository_intelligence {
        let (relative, contents) = read_workspace_file(workspace, policy_path, 4 * 1024 * 1024)?;
        let contents = std::str::from_utf8(&contents).map_err(|_| {
            EgolintError::Configuration(format!(
                "repository-intelligence policy must contain UTF-8: {}",
                relative.display()
            ))
        })?;
        let policy = RepositoryIntelligencePolicy::from_toml(contents, &relative)?;
        let represented = RepresentedCommit::parse(
            arguments
                .represented_commit
                .as_deref()
                .expect("clap requires represented commit with intelligence policy"),
        )?;
        let history = collect_commit_history(
            workspace,
            &represented,
            policy.commit_history.maximum_commits,
        )?;
        let evaluator = RepositoryIntelligenceEvaluator::new(&policy, &relative, represented)?;
        let evaluation = evaluator.evaluate(&inventory, &history)?;
        findings.extend(evaluation.findings);
        intelligence_enforcement = Some(policy.profile.enforcement);
        intelligence_report = Some(evaluation.report);
        evidence.push(EvidenceReference {
            schema_version: CONTRACT_VERSION,
            kind: EvidenceKind::Configuration,
            path: relative,
            sha256: None,
            description: Some(
                "Versioned Repository Intelligence semantic policy and adoption profile."
                    .to_owned(),
            ),
        });
    }
    let mut presentation_report = None;
    let mut presentation_mode = None;
    if let Some(policy_path) = &arguments.repository_presentation {
        let (relative, contents) = read_workspace_file(workspace, policy_path, 4 * 1024 * 1024)?;
        let contents = std::str::from_utf8(&contents).map_err(|_| {
            EgolintError::Configuration(format!(
                "repository-presentation policy must contain UTF-8: {}",
                relative.display()
            ))
        })?;
        let policy = RepositoryPresentationPolicy::from_toml(contents, &relative)?;
        let represented = RepresentedCommit::parse(
            arguments
                .represented_commit
                .as_deref()
                .expect("clap requires represented commit with presentation policy"),
        )?;
        let evaluator = RepositoryPresentationEvaluator::new(&policy, &relative, represented)?;
        let evaluation = evaluator.evaluate(&inventory)?;
        findings.extend(evaluation.findings);
        presentation_mode = Some(policy.mode);
        presentation_report = Some(evaluation.report);
        evidence.push(EvidenceReference {
            schema_version: CONTRACT_VERSION,
            kind: EvidenceKind::Configuration,
            path: relative,
            sha256: None,
            description: Some(
                "Versioned repository-presentation policy with pinned Hygiene and Identity inputs."
                    .to_owned(),
            ),
        });
    }
    if arguments.represented_commit.is_some()
        && arguments.repository_intelligence.is_none()
        && arguments.repository_presentation.is_none()
    {
        return Err(EgolintError::Configuration(
            "represented-commit requires repository-intelligence or repository-presentation"
                .to_owned(),
        ));
    }
    findings.sort_by(finding_order);
    Ok(NativeEvaluation {
        findings,
        evidence,
        continuity_report,
        continuity_rollout,
        intelligence_report,
        intelligence_enforcement,
        presentation_report,
        presentation_mode,
        release_report,
    })
}

fn load_suppressions(
    workspace: &Path,
    arguments: &RunArgs,
) -> Result<Vec<Suppression>, EgolintError> {
    let mut suppressions = Vec::new();
    for suppression_path in &arguments.suppressions {
        let (relative, contents) = read_workspace_file(workspace, suppression_path, 1024 * 1024)?;
        let suppression = serde_json::from_slice::<Suppression>(&contents).map_err(|error| {
            EgolintError::Configuration(format!(
                "invalid suppression JSON at {}: {error}",
                relative.display()
            ))
        })?;
        suppressions.push(suppression);
    }
    Ok(suppressions)
}

fn evaluate_suppressions(
    findings: &mut Vec<Finding>,
    suppressions: &mut [Suppression],
    evaluation_date: Option<&str>,
) -> Result<(), EgolintError> {
    if suppressions.is_empty() {
        return Ok(());
    }
    let evaluation_date = evaluation_date.ok_or_else(|| {
        EgolintError::Configuration(
            "--evaluation-date is required when --suppression is used".to_owned(),
        )
    })?;
    let portability = PortabilityRuleSet::bundled()?;
    apply_suppressions(findings, suppressions, evaluation_date, |rule| {
        if rule.tool_id == "EGOLINT_PORTABILITY" {
            portability.is_suppressible(&rule.rule_id)
        } else {
            !matches!(
                rule.tool_id.as_str(),
                "EGOLINT_SUPPRESSIONS" | "EGOLINT_REPOSITORY_INTELLIGENCE"
            )
        }
    })
}

fn read_workspace_file(
    workspace: &Path,
    requested: &Path,
    maximum_bytes: u64,
) -> Result<(PathBuf, Vec<u8>), EgolintError> {
    let Some(text) = requested.to_str() else {
        return Err(EgolintError::Configuration(
            "repository input paths must contain valid UTF-8".to_owned(),
        ));
    };
    if requested.as_os_str().is_empty()
        || requested.is_absolute()
        || text.contains('\\')
        || requested
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(EgolintError::Configuration(format!(
            "repository input must be a normalized workspace-relative path: {}",
            requested.display()
        )));
    }
    if requested
        .components()
        .next()
        .is_some_and(|component| component.as_os_str() == ".reports")
    {
        return Err(EgolintError::Configuration(format!(
            "repository policy input may not use Egolint's writable report boundary: {}",
            requested.display()
        )));
    }
    let mut current = workspace.to_path_buf();
    for component in requested.components() {
        let Component::Normal(part) = component else {
            unreachable!("components were validated above");
        };
        current.push(part);
        let metadata = std::fs::symlink_metadata(&current)
            .map_err(|source| repository_input_error(requested, source))?;
        if metadata.file_type().is_symlink() {
            return Err(EgolintError::Configuration(format!(
                "repository input path may not contain links: {}",
                requested.display()
            )));
        }
    }
    let metadata = std::fs::symlink_metadata(&current)
        .map_err(|source| repository_input_error(requested, source))?;
    if !metadata.is_file() || metadata.len() > maximum_bytes {
        return Err(EgolintError::Configuration(format!(
            "repository input must be a regular file no larger than {maximum_bytes} bytes: {}",
            requested.display()
        )));
    }
    let contents =
        std::fs::read(&current).map_err(|source| repository_input_error(requested, source))?;
    if contents.len() as u64 > maximum_bytes {
        return Err(EgolintError::Configuration(format!(
            "repository input grew beyond the {maximum_bytes}-byte limit: {}",
            requested.display()
        )));
    }
    Ok((requested.to_path_buf(), contents))
}

fn repository_input_error(requested: &Path, source: std::io::Error) -> EgolintError {
    EgolintError::requested_input(requested, source)
}

fn add_runtime_failure(adapter_exit_code: Option<i32>, tool_results: &mut Vec<ToolResult>) {
    if matches!(
        adapter_exit_code,
        Some(exit_code::CLEAN | exit_code::FINDINGS)
    ) {
        return;
    }
    tool_results.push(ToolResult {
        schema_version: CONTRACT_VERSION,
        tool_id: "MEGALINTER_ADAPTER".to_owned(),
        owner: "egohygiene/egolint".to_owned(),
        policy_source: ".config/megalinter/policy.yml".to_owned(),
        status: ToolStatus::ExecutionError,
        enforcement: Enforcement::Blocking,
        finding_count: 0,
        warning_count: 0,
        duration_ms: None,
        evidence: Vec::new(),
    });
}

#[allow(clippy::too_many_arguments)]
fn add_native_tool_results(
    tool_results: &mut Vec<ToolResult>,
    findings: &[Finding],
    contracts_evaluated: bool,
    continuity_rollout: Option<ContinuityRolloutStage>,
    intelligence_enforcement: Option<IntelligenceEnforcement>,
    presentation_mode: Option<PresentationMode>,
    release_report: Option<&RepositoryReleaseReport>,
    suppressions_evaluated: bool,
    plan: &ExecutionPlan,
) {
    if native_capability_selected(plan, "EGOLINT_PORTABILITY") {
        tool_results.push(native_tool_result(
            "EGOLINT_PORTABILITY",
            findings,
            Enforcement::Blocking,
        ));
    }
    for decision in &plan.view.capabilities {
        if decision.placement == egolint::capabilities::Placement::Native
            && decision.reason == "disabled_by_configuration"
        {
            let mut result = native_tool_result(&decision.id, &[], Enforcement::Disabled);
            result.status = ToolStatus::DisabledByConfiguration;
            tool_results.push(result);
        }
    }
    if contracts_evaluated {
        tool_results.push(native_tool_result(
            "EGOLINT_REPOSITORY_CONTRACT",
            findings,
            Enforcement::Blocking,
        ));
    }
    if let Some(rollout) = continuity_rollout {
        tool_results.push(native_tool_result(
            "EGOLINT_REPOSITORY_CONTINUITY",
            findings,
            match rollout {
                ContinuityRolloutStage::Observe => Enforcement::Advisory,
                ContinuityRolloutStage::Ratchet | ContinuityRolloutStage::Enforce => {
                    Enforcement::Blocking
                }
            },
        ));
    }
    if let Some(enforcement) = intelligence_enforcement {
        tool_results.push(native_tool_result(
            "EGOLINT_REPOSITORY_INTELLIGENCE",
            findings,
            match enforcement {
                IntelligenceEnforcement::Blocking => Enforcement::Blocking,
                IntelligenceEnforcement::Advisory => Enforcement::Advisory,
            },
        ));
    }
    if let Some(mode) = presentation_mode {
        tool_results.push(native_tool_result(
            "EGOLINT_REPOSITORY_PRESENTATION",
            findings,
            match mode {
                PresentationMode::Blocking => Enforcement::Blocking,
                PresentationMode::Advisory => Enforcement::Advisory,
            },
        ));
    }
    if let Some(release_report) = release_report {
        tool_results.push(release_tool_result(release_report, findings));
    }
    if suppressions_evaluated {
        tool_results.push(native_tool_result(
            "EGOLINT_SUPPRESSIONS",
            findings,
            Enforcement::Blocking,
        ));
    }
    tool_results.sort_by(|left, right| left.tool_id.cmp(&right.tool_id));
}

fn release_tool_result(report: &RepositoryReleaseReport, findings: &[Finding]) -> ToolResult {
    let enforcement = match report.applicability.adoption_state {
        Some(ReleaseAdoptionState::Required) => Enforcement::Blocking,
        Some(ReleaseAdoptionState::Advisory | ReleaseAdoptionState::Exempt) | None => {
            Enforcement::Advisory
        }
        Some(ReleaseAdoptionState::NotApplicable) => Enforcement::Disabled,
    };
    let mut result = native_tool_result(
        egolint::rules::REPOSITORY_RELEASE_TOOL_ID,
        findings,
        enforcement,
    );
    if report.applicability.adoption_state == Some(ReleaseAdoptionState::NotApplicable) {
        result.status = ToolStatus::NotApplicable;
    }
    result.evidence.push(EvidenceReference {
        schema_version: CONTRACT_VERSION,
        kind: EvidenceKind::Other,
        path: PathBuf::from(REPOSITORY_RELEASE_REPORT),
        sha256: None,
        description: Some(
            "Focused repository-release applicability and validation state.".to_owned(),
        ),
    });
    result
}

fn native_tool_result(tool_id: &str, findings: &[Finding], enforcement: Enforcement) -> ToolResult {
    let relevant = findings
        .iter()
        .filter(|finding| finding.rule.tool_id == tool_id)
        .collect::<Vec<_>>();
    let finding_count = relevant
        .iter()
        .filter(|finding| matches!(finding.severity, Severity::Error | Severity::Critical))
        .count() as u64;
    let warning_count = relevant.len() as u64 - finding_count;
    let has_blocking = relevant.iter().any(|finding| {
        finding.suppressed_by.is_none()
            && matches!(finding.severity, Severity::Error | Severity::Critical)
    });
    let status = if has_blocking {
        ToolStatus::FailedFindings
    } else if relevant.is_empty() {
        ToolStatus::Passed
    } else {
        ToolStatus::PassedWithWarnings
    };
    ToolResult {
        schema_version: CONTRACT_VERSION,
        tool_id: tool_id.to_owned(),
        owner: "egohygiene/egolint".to_owned(),
        policy_source: match tool_id {
            "EGOLINT_PORTABILITY" => ".config/rules/portability.toml",
            "EGOLINT_REPOSITORY_CONTRACT" => "docs/repository-contracts.md",
            "EGOLINT_REPOSITORY_CONTINUITY" => ".config/rules/repository-continuity.v1.toml",
            "EGOLINT_REPOSITORY_INTELLIGENCE" => ".config/rules/repository-intelligence.v1.toml",
            "EGOLINT_REPOSITORY_PRESENTATION" => ".config/rules/repository-presentation.v1.toml",
            "EGOLINT_REPOSITORY_RELEASE" => "vendor/hygiene/repository-release-policy.v1.json",
            "EGOLINT_REPOSITORY_GITIGNORE" => ".config/rules/repository-gitignore.v1.json",
            "EGOLINT_SUPPRESSIONS" => "docs/suppressions.md",
            _ => "README.md",
        }
        .to_owned(),
        status,
        enforcement,
        finding_count,
        warning_count,
        duration_ms: None,
        evidence: Vec::new(),
    }
}

fn reconcile_suppressed_tool_results(tool_results: &mut [ToolResult], findings: &[Finding]) {
    for result in tool_results {
        if result.status != ToolStatus::FailedFindings {
            continue;
        }
        let remains_blocking = findings.iter().any(|finding| {
            finding.rule.tool_id == result.tool_id
                && finding.suppressed_by.is_none()
                && matches!(finding.severity, Severity::Error | Severity::Critical)
        });
        if !remains_blocking {
            result.status = ToolStatus::PassedWithWarnings;
        }
    }
}

fn write_run_outputs(
    plan: &ExecutionPlan,
    report: &RunReport,
    include_debt: bool,
    continuity_report: Option<&RepositoryContinuityReport>,
    intelligence_report: Option<&RepositoryIntelligenceReport>,
    presentation_report: Option<&RepositoryPresentationReport>,
    release_report: Option<&RepositoryReleaseReport>,
) -> Result<(), EgolintError> {
    plan.validate_report_path()?;
    write_sarif_atomic(report, &plan.view.workspace.join(EGOLINT_SARIF_REPORT))?;
    if let Some(continuity_report) = continuity_report {
        plan.validate_report_path()?;
        write_continuity_report_atomic(
            continuity_report,
            &plan.view.workspace.join(REPOSITORY_CONTINUITY_REPORT),
        )?;
    }
    if let Some(intelligence_report) = intelligence_report {
        plan.validate_report_path()?;
        write_intelligence_report_atomic(
            intelligence_report,
            &plan.view.workspace.join(REPOSITORY_INTELLIGENCE_REPORT),
        )?;
    }
    if let Some(presentation_report) = presentation_report {
        plan.validate_report_path()?;
        write_presentation_report_atomic(
            presentation_report,
            &plan.view.workspace.join(REPOSITORY_PRESENTATION_REPORT),
        )?;
    }
    if let Some(release_report) = release_report {
        plan.validate_report_path()?;
        write_release_report_atomic(
            release_report,
            &plan.view.workspace.join(REPOSITORY_RELEASE_REPORT),
        )?;
    }
    if include_debt {
        plan.validate_report_path()?;
        let debt = egolint::debt::DebtReport::from_run(report)?;
        egolint::debt::write_debt_reports(&debt, plan.report_path())?;
    }
    // Publish the aggregate completion marker only after its focused evidence
    // and derived outputs exist. A failed write must not advertise a full run.
    plan.validate_report_path()?;
    report.write_atomic(&plan.report_path().join("run.json"))?;
    plan.validate_report_path()
}

fn print_findings(report: &RunReport) {
    if let Some(decision) = &report.enforcement {
        println!("{}", decision.render_text());
    }
    for finding in &report.findings {
        let severity = match finding.severity {
            Severity::Info => "info",
            Severity::Warning => "warning",
            Severity::Error | Severity::Critical => "error",
        };
        let message = bounded_console_text(&finding.message);
        if let Some(location) = &finding.location {
            if let Some(path) = matcher_safe_path(&location.path) {
                println!(
                    "egolint:{path}:{}:{}: {severity}: {message} [{}/{}]",
                    location.start_line.unwrap_or(1),
                    location.start_column.unwrap_or(1),
                    finding.rule.tool_id,
                    finding.rule.rule_id
                );
                continue;
            }
        }
        println!(
            "egolint: {severity}: {message} [{}/{}]",
            finding.rule.tool_id, finding.rule.rule_id
        );
    }
}

fn matcher_safe_path(path: &Path) -> Option<&str> {
    let text = path.to_str()?;
    if text.is_empty()
        || text.contains("::")
        || !text.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, '/' | '.' | '_' | '-' | '@' | '+' | ' ')
        })
    {
        None
    } else {
        Some(text)
    }
}

fn bounded_console_text(value: &str) -> String {
    let sanitized = value
        .chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect::<String>();
    sanitized
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(1_024)
        .collect()
}

fn finding_order(left: &Finding, right: &Finding) -> std::cmp::Ordering {
    let left_path = left
        .location
        .as_ref()
        .map_or_else(|| Path::new(""), |location| location.path.as_path());
    let right_path = right
        .location
        .as_ref()
        .map_or_else(|| Path::new(""), |location| location.path.as_path());
    left_path
        .cmp(right_path)
        .then_with(|| left.rule.tool_id.cmp(&right.rule.tool_id))
        .then_with(|| left.rule.rule_id.cmp(&right.rule.rule_id))
        .then_with(|| left.id.cmp(&right.id))
}

fn print_plan(plan: &ExecutionPlan, format: OutputFormat) -> Result<(), EgolintError> {
    match format {
        OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&plan.view)?),
        OutputFormat::Text => {
            println!("Egolint execution plan");
            println!("  operation: {:?}", plan.view.operation);
            println!("  profile: {:?}", plan.view.profile);
            println!("  runtime: {}", plan.view.runtime);
            println!("  image: {}", plan.view.image);
            println!("  workspace: {}", plan.view.workspace.display());
            println!("  reports: {}", plan.view.report_directory.display());
            println!("  sources:");
            for source in &plan.view.config_sources {
                println!("    - {source}");
            }
            println!("  capabilities (selection is not execution evidence):");
            for decision in &plan.view.capabilities {
                println!(
                    "    {}: {:?}; available={}; applicable={}; {}",
                    decision.id,
                    decision.state,
                    decision.available,
                    decision.applicable,
                    decision.reason
                );
            }
            println!("  argv (environment values redacted; not shell syntax):");
            for (index, argument) in plan.view.argv.iter().enumerate() {
                println!("    [{index}] {}", serde_json::to_string(argument)?);
            }
        }
    }
    Ok(())
}

fn print_config(resolved: &ResolvedConfig, format: OutputFormat) -> Result<(), EgolintError> {
    let mut redacted = resolved.config.clone();
    for value in redacted.environment.values_mut() {
        "<redacted>".clone_into(value);
    }
    match format {
        OutputFormat::Json => {
            let value = serde_json::json!({
                "config": redacted,
                "sources": resolved.sources,
            });
            println!("{}", serde_json::to_string_pretty(&value)?);
        }
        OutputFormat::Text => {
            println!(
                "{}",
                toml::to_string_pretty(&redacted).map_err(|error| {
                    EgolintError::Configuration(format!("could not render configuration: {error}"))
                })?
            );
            println!("# sources (lowest to highest precedence)");
            for source in &resolved.sources {
                println!("# - {source}");
            }
        }
    }
    Ok(())
}

fn print_schema(kind: SchemaKind) -> Result<(), EgolintError> {
    let schema = match kind {
        SchemaKind::GovernedReport => {
            println!(
                "{}",
                include_str!("../schemas/governed-report.v1.schema.json")
            );
            return Ok(());
        }
        SchemaKind::Config => schemars::schema_for!(Config),
        SchemaKind::EpubcheckReport => schemars::schema_for!(egolint::epubcheck::EpubReport),
        SchemaKind::RustSemverInput => {
            schemars::schema_for!(egolint::cargo_semver::ComparisonInput)
        }
        SchemaKind::RustSemverReport => schemars::schema_for!(egolint::cargo_semver::SemverReport),
        SchemaKind::CapabilityRegistry => {
            schemars::schema_for!(egolint::capabilities::CapabilityRegistry)
        }
        SchemaKind::CapabilityDecision => {
            schemars::schema_for!(egolint::capabilities::CapabilityDecision)
        }
        SchemaKind::CargoMacheteReport => {
            schemars::schema_for!(egolint::cargo_machete::MacheteReport)
        }
        SchemaKind::Baseline => schemars::schema_for!(egolint::enforcement::Baseline),
        SchemaKind::Enforcement => schemars::schema_for!(egolint::enforcement::EnforcementDecision),
        SchemaKind::Profile => schemars::schema_for!(egolint::ProfileDefinition),
        SchemaKind::Finding => schemars::schema_for!(egolint::Finding),
        SchemaKind::Suppression => schemars::schema_for!(egolint::Suppression),
        SchemaKind::Evidence => schemars::schema_for!(egolint::EvidenceReference),
        SchemaKind::ToolResult => schemars::schema_for!(egolint::ToolResult),
        SchemaKind::Plan => schemars::schema_for!(egolint::plan::PlanView),
        SchemaKind::Report => schemars::schema_for!(RunReport),
        SchemaKind::Debt => schemars::schema_for!(egolint::debt::DebtReport),
        SchemaKind::RepositoryContract => schemars::schema_for!(RepositoryContract),
        SchemaKind::RepositoryIntelligence => {
            schemars::schema_for!(RepositoryIntelligencePolicy)
        }
        SchemaKind::RepositoryIntelligenceReport => {
            schemars::schema_for!(RepositoryIntelligenceReport)
        }
        SchemaKind::RepositoryPresentation => {
            schemars::schema_for!(RepositoryPresentationPolicy)
        }
        SchemaKind::RepositoryPresentationReport => {
            schemars::schema_for!(RepositoryPresentationReport)
        }
        SchemaKind::RepositoryGitignore => schemars::schema_for!(RepositoryGitignorePolicy),
        SchemaKind::RepositoryGitignoreReport => schemars::schema_for!(RepositoryGitignoreReport),
        SchemaKind::RepositoryContinuity => {
            schemars::schema_for!(RepositoryContinuityPolicy)
        }
        SchemaKind::RepositoryContinuityReport => {
            schemars::schema_for!(RepositoryContinuityReport)
        }
        SchemaKind::RepositoryReleaseReport => schemars::schema_for!(RepositoryReleaseReport),
        SchemaKind::IntelligenceCoverageReport => schemars::schema_for!(CoverageReport),
        SchemaKind::IssueTitleSnapshot => schemars::schema_for!(IssueTitleSnapshot),
        SchemaKind::IssueTitleReport => schemars::schema_for!(IssueTitleReport),
        SchemaKind::IssueTitleProposal => schemars::schema_for!(IssueTitleProposal),
    };
    println!("{}", serde_json::to_string_pretty(&schema)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_rejects_report_directory_override() {
        assert!(Cli::try_parse_from(["egolint", "plan", "--report-directory", "src",]).is_err());
    }

    #[test]
    fn required_issue_two_commands_are_first_class() {
        assert!(matches!(
            Cli::try_parse_from(["egolint", "lint"])
                .expect("lint command")
                .command,
            Command::Lint(_)
        ));
        assert!(matches!(
            Cli::try_parse_from(["egolint", "validate"])
                .expect("validate command")
                .command,
            Command::Validate(_)
        ));
        assert!(matches!(
            Cli::try_parse_from(["egolint", "explain"])
                .expect("explain command")
                .command,
            Command::Explain { .. }
        ));
        assert!(matches!(
            Cli::try_parse_from(["egolint", "doctor"])
                .expect("doctor command")
                .command,
            Command::Doctor(_)
        ));
    }

    #[test]
    fn legacy_check_and_nested_explain_remain_compatible() {
        assert!(matches!(
            Cli::try_parse_from(["egolint", "check"])
                .expect("check alias")
                .command,
            Command::Lint(_)
        ));
        assert!(matches!(
            Cli::try_parse_from(["egolint", "config", "explain"])
                .expect("nested explain compatibility")
                .command,
            Command::Config {
                command: ConfigCommand::Explain { .. }
            }
        ));
    }

    #[test]
    fn fix_is_preview_only_and_apply_requires_review_evidence() {
        let patch_sha256 = "a".repeat(64);
        let base_commit = "b".repeat(40);
        let post_tree = "c".repeat(40);
        assert!(Cli::try_parse_from(["egolint", "fix", "--apply"]).is_err());
        assert!(
            Cli::try_parse_from([
                "egolint",
                "apply-fix",
                "--patch-sha256",
                &patch_sha256,
                "--base-commit",
                &base_commit,
                "--post-tree",
                &post_tree,
            ])
            .is_ok()
        );
    }

    #[test]
    fn suppression_requires_an_explicit_evaluation_date() {
        assert!(
            Cli::try_parse_from(["egolint", "validate", "--suppression", "waiver.json"]).is_err()
        );
        assert!(
            Cli::try_parse_from([
                "egolint",
                "validate",
                "--suppression",
                "waiver.json",
                "--evaluation-date",
                "2026-08-19",
            ])
            .is_ok()
        );
    }

    #[test]
    fn repository_contract_schema_is_a_first_class_cli_surface() {
        assert!(matches!(
            Cli::try_parse_from(["egolint", "schema", "repository-contract"])
                .expect("repository-contract schema command")
                .command,
            Command::Schema {
                kind: SchemaKind::RepositoryContract
            }
        ));
    }

    #[test]
    fn repository_intelligence_requires_explicit_represented_commit() {
        assert!(
            Cli::try_parse_from([
                "egolint",
                "validate",
                "--repository-intelligence",
                "intelligence.toml",
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "egolint",
                "validate",
                "--repository-intelligence",
                "intelligence.toml",
                "--represented-commit",
                "unknown",
            ])
            .is_ok()
        );
        assert!(matches!(
            Cli::try_parse_from(["egolint", "schema", "repository-intelligence"])
                .expect("repository-intelligence schema command")
                .command,
            Command::Schema {
                kind: SchemaKind::RepositoryIntelligence
            }
        ));
        assert!(matches!(
            Cli::try_parse_from(["egolint", "schema", "repository-intelligence-report"])
                .expect("repository-intelligence report schema command")
                .command,
            Command::Schema {
                kind: SchemaKind::RepositoryIntelligenceReport
            }
        ));
    }

    #[test]
    fn repository_presentation_requires_commit_and_exposes_schemas() {
        assert!(
            Cli::try_parse_from([
                "egolint",
                "validate",
                "--repository-presentation",
                "presentation.toml",
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "egolint",
                "validate",
                "--repository-presentation",
                "presentation.toml",
                "--represented-commit",
                "unknown",
            ])
            .is_ok()
        );
        assert!(matches!(
            Cli::try_parse_from(["egolint", "schema", "repository-presentation"])
                .expect("repository-presentation schema command")
                .command,
            Command::Schema {
                kind: SchemaKind::RepositoryPresentation
            }
        ));
        assert!(matches!(
            Cli::try_parse_from(["egolint", "schema", "repository-presentation-report"])
                .expect("repository-presentation report schema command")
                .command,
            Command::Schema {
                kind: SchemaKind::RepositoryPresentationReport
            }
        ));
    }

    #[test]
    fn repository_continuity_requires_explicit_comparison_and_exposes_schemas() {
        assert!(
            Cli::try_parse_from([
                "egolint",
                "validate",
                "--repository-continuity",
                "continuity.toml",
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "egolint",
                "validate",
                "--repository-continuity",
                "continuity.toml",
                "--continuity-base",
                "unborn",
                "--continuity-head",
                "working-tree",
                "--continuity-disposition",
                "updated",
                "--continuity-evaluation-date",
                "2026-09-08",
            ])
            .is_ok()
        );
        assert!(matches!(
            Cli::try_parse_from(["egolint", "schema", "repository-continuity"])
                .expect("repository-continuity schema command")
                .command,
            Command::Schema {
                kind: SchemaKind::RepositoryContinuity
            }
        ));
        assert!(matches!(
            Cli::try_parse_from(["egolint", "schema", "repository-continuity-report"])
                .expect("repository-continuity report schema command")
                .command,
            Command::Schema {
                kind: SchemaKind::RepositoryContinuityReport
            }
        ));
    }

    #[test]
    fn repository_release_is_universal_with_an_explicit_rollout_override() {
        assert!(matches!(
            Cli::try_parse_from(["egolint", "schema", "repository-release-report"])
                .expect("repository-release report schema command")
                .command,
            Command::Schema {
                kind: SchemaKind::RepositoryReleaseReport
            }
        ));
        let cli = Cli::try_parse_from([
            "egolint",
            "validate",
            "--release-adoption-state",
            "not-applicable",
        ])
        .expect("explicit release applicability");
        let Command::Validate(arguments) = cli.command else {
            panic!("validate command");
        };
        assert_eq!(
            arguments.release_adoption_state,
            Some(ReleaseAdoptionState::NotApplicable)
        );
        let Command::Validate(defaults) = Cli::try_parse_from(["egolint", "validate"])
            .expect("universal release capability")
            .command
        else {
            panic!("validate command");
        };
        assert_eq!(defaults.release_adoption_state, None);
    }

    #[test]
    fn matcher_paths_reject_log_and_workflow_command_injection() {
        assert_eq!(
            matcher_safe_path(Path::new("src/portable-file.rs")),
            Some("src/portable-file.rs")
        );
        for unsafe_path in ["src/line\nbreak.rs", "src/line\rbreak.rs", "::warning::x"] {
            assert!(matcher_safe_path(Path::new(unsafe_path)).is_none());
        }
    }

    #[test]
    fn writable_report_boundary_cannot_supply_policy_inputs() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let report = directory.path().join(".reports/egolint");
        std::fs::create_dir_all(&report).expect("report directory");
        std::fs::write(report.join("suppression.json"), b"{}").expect("synthetic suppression");

        assert!(
            read_workspace_file(
                directory.path(),
                Path::new(".reports/egolint/suppression.json"),
                1_024,
            )
            .is_err()
        );
    }

    #[test]
    fn requested_input_errors_preserve_distinct_io_categories() {
        use std::io::{Error, ErrorKind};
        let path = Path::new("private-input.toml");
        let missing = repository_input_error(path, Error::from(ErrorKind::NotFound));
        assert!(matches!(missing, EgolintError::MissingPath(_)));
        assert_eq!(missing.exit_code(), exit_code::CONFIGURATION);
        for kind in [
            ErrorKind::PermissionDenied,
            ErrorKind::Other,
            ErrorKind::Interrupted,
        ] {
            let error = repository_input_error(path, Error::from(kind));
            assert!(matches!(error, EgolintError::Filesystem { .. }));
            assert_eq!(error.exit_code(), exit_code::INTERNAL);
        }
    }

    #[test]
    fn requested_input_reader_retains_containment_type_and_budget_checks() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("large.toml"), b"12345").unwrap();
        for path in [
            "../outside.toml",
            "/outside.toml",
            "large.toml",
            ".reports/policy.toml",
        ] {
            assert_eq!(
                read_workspace_file(directory.path(), Path::new(path), 4)
                    .unwrap_err()
                    .exit_code(),
                exit_code::CONFIGURATION
            );
        }
        std::fs::create_dir(directory.path().join("directory")).unwrap();
        assert_eq!(
            read_workspace_file(directory.path(), Path::new("directory"), 4)
                .unwrap_err()
                .exit_code(),
            exit_code::CONFIGURATION
        );
    }

    #[test]
    fn top_level_error_text_collapses_control_lines() {
        assert_eq!(
            bounded_console_text("first\n::stop-commands::token\rsecond\u{1b}[31m"),
            "first ::stop-commands::token second [31m"
        );
    }
}
