//! Core configuration, planning, and execution primitives for Egolint.

pub mod branch_refs;
pub mod capabilities;
pub mod cargo_machete;
pub mod cargo_projects;
pub mod cargo_semver;
pub mod config;
pub mod contracts;
pub mod debt;
pub mod enforcement;
pub mod epubcheck;
pub mod error;
pub mod fix;
pub mod formatters;
pub mod governed;
pub mod host_tools;
pub mod intelligence_coverage;
pub mod issue_titles;
pub mod javascript_architecture;
pub mod megalinter;
pub mod plan;
pub mod report;
pub mod rules;
pub mod sarif;
pub mod structural;

pub use config::{
    Config, ConfigOverrides, NetworkMode, Profile, PullPolicy, ResolvedConfig, Runtime,
};
pub use contracts::{
    CONTRACT_VERSION, Enforcement, EvidenceKind, EvidenceReference, Finding, ProfileDefinition,
    ProfileScope, RuleIdentity, RuleOwnership, Severity, SourceLocation, Suppression,
    SuppressionState, ToolResult, ToolStatus, validate_contract_date,
};
pub use error::{EgolintError, Result};
pub use fix::{FIX_PATCH_PATH, FixOutcome, apply_reviewed_fix, run_isolated_fix};
pub use javascript_architecture::{
    ArchitectureRunOptions, JavascriptArchitectureOverlay, JavascriptArchitectureProfile,
    JavascriptArchitectureReport, run_javascript_architecture,
};
pub use megalinter::{NormalizedMegaLinter, normalize_workspace};
pub use plan::{ExecutionPlan, Operation, PlanOptions};
pub use report::{ReportCompleteness, ReportSummary, RunReport, RunStatus};
