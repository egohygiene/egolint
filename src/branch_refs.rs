//! Explicit, offline branch/ref candidate validation with no implicit owner policy.
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const CONTEXTS: &[&str] = &[
    "local-branch",
    "local-push",
    "pr-head",
    "pr-base",
    "merge-queue",
    "tag",
    "detached",
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CandidatePolicy {
    pub schema: String,
    pub version: String,
    pub authority: String,
    pub mode: String,
    pub contexts: Vec<String>,
    pub exempt_names: Vec<String>,
    pub exempt_prefixes: Vec<String>,
    pub allowed_prefixes: Vec<String>,
    pub maximum_bytes: usize,
}

#[derive(Debug, Serialize)]
pub struct RefReport {
    pub schema: &'static str,
    pub status: &'static str,
    pub diagnostics: Vec<&'static str>,
    pub context: String,
    pub policy_version: String,
    pub authority: String,
    pub rollout: &'static str,
    pub canonical_hygiene_policy: &'static str,
    pub ref_contents_retained: bool,
}

/// Evaluate a literal name against an explicitly selected prototype contract.
/// Candidate conformance cannot promote the absent Hygiene117 owner handoff.
#[must_use]
pub fn validate(policy: &CandidatePolicy, name: Option<&str>, context: &str) -> RefReport {
    let mut report = empty_report(policy, context);
    if !supported_policy(policy) {
        report.diagnostics.push("POLICY_INPUT_UNSUPPORTED");
        return report;
    }
    if !CONTEXTS.contains(&context) {
        report.status = "invalid-input";
        report.diagnostics.push("REF_CONTEXT_UNSUPPORTED");
        return report;
    }
    if context == "detached" || name.is_none() {
        report.status = "insufficient-evidence";
        report.diagnostics.push("EXPLICIT_BRANCH_UNAVAILABLE");
        return report;
    }
    if !policy.contexts.iter().any(|selected| selected == context) {
        report.status = "skipped";
        report.diagnostics.push("CONTEXT_NOT_SELECTED");
        return report;
    }
    let original = name.unwrap_or_default();
    let branch = if let Some(value) = original.strip_prefix("refs/heads/") {
        if context == "tag" {
            report.status = "invalid-input";
            report.diagnostics.push("REF_CONTEXT_NAMESPACE_MISMATCH");
            return report;
        }
        value
    } else if let Some(value) = original.strip_prefix("refs/tags/") {
        if context != "tag" {
            report.status = "invalid-input";
            report.diagnostics.push("REF_CONTEXT_NAMESPACE_MISMATCH");
            return report;
        }
        value
    } else if original.starts_with("refs/") {
        report.status = "invalid-input";
        report.diagnostics.push("REF_NAMESPACE_UNSUPPORTED");
        return report;
    } else {
        original
    };
    if !git_name(branch) {
        report.status = "invalid-input";
        report.diagnostics.push("GIT_REF_SYNTAX_INVALID");
        return report;
    }
    if policy.exempt_names.iter().any(|value| value == branch)
        || policy
            .exempt_prefixes
            .iter()
            .any(|prefix| branch.starts_with(prefix))
    {
        report.status = "exempt";
        return report;
    }
    report.status = "valid";
    if branch.len() > policy.maximum_bytes {
        report.status = "non-conformant";
        report.diagnostics.push("CANDIDATE_LENGTH_LIMIT");
    }
    if !policy.allowed_prefixes.is_empty()
        && !policy
            .allowed_prefixes
            .iter()
            .any(|prefix| branch.starts_with(prefix))
    {
        report.status = "non-conformant";
        report.diagnostics.push("CANDIDATE_PREFIX_MISMATCH");
    }
    report
}

fn empty_report(policy: &CandidatePolicy, context: &str) -> RefReport {
    RefReport {
        schema: "egolint.ref-validation/v1",
        status: "unsupported-policy",
        diagnostics: vec![],
        context: if CONTEXTS.contains(&context) {
            context.to_owned()
        } else {
            "unsupported".into()
        },
        policy_version: if policy.version == "1.0.0" {
            policy.version.clone()
        } else {
            "unsupported".into()
        },
        authority: if matches!(policy.authority.as_str(), "synthetic" | "candidate") {
            policy.authority.clone()
        } else {
            "unsupported".into()
        },
        rollout: "observe",
        canonical_hygiene_policy: "unavailable",
        ref_contents_retained: false,
    }
}

fn supported_policy(policy: &CandidatePolicy) -> bool {
    let lists = [
        &policy.contexts,
        &policy.exempt_names,
        &policy.exempt_prefixes,
        &policy.allowed_prefixes,
    ];
    let unsupported = policy.schema != "egolint.branch-policy-prototype/v1"
        || policy.version != "1.0.0"
        || !matches!(policy.authority.as_str(), "synthetic" | "candidate")
        || policy.mode != "observe"
        || policy.contexts.is_empty()
        || policy
            .contexts
            .iter()
            .any(|context| !CONTEXTS.contains(&context.as_str()))
        || !(1..=4096).contains(&policy.maximum_bytes)
        || lists.iter().any(|items| {
            items.len() > 64
                || items.iter().collect::<BTreeSet<_>>().len() != items.len()
                || items
                    .iter()
                    .any(|v| v.is_empty() || v.len() > 256 || v.chars().any(char::is_control))
        });
    !unsupported
}

// Git forbids the exact lowercase .lock suffix; changing its case semantics is incorrect.
#[allow(clippy::case_sensitive_file_extension_comparisons)]
fn git_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 4096
        && !value.starts_with('-')
        && value != "HEAD"
        && value != "@"
        && !value.contains("..")
        && !value.contains("@{")
        && !value.ends_with('.')
        && !value
            .bytes()
            .any(|c| c < 32 || c == 127 || b" ~^:?*[\\".contains(&c))
        && value
            .split('/')
            .all(|part| !part.is_empty() && !part.starts_with('.') && !part.ends_with(".lock"))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn policy() -> CandidatePolicy {
        CandidatePolicy {
            schema: "egolint.branch-policy-prototype/v1".into(),
            version: "1.0.0".into(),
            authority: "synthetic".into(),
            mode: "observe".into(),
            contexts: vec!["local-push".into(), "pr-head".into()],
            exempt_names: vec!["main".into()],
            exempt_prefixes: vec!["bot/".into()],
            allowed_prefixes: vec!["topic/".into()],
            maximum_bytes: 80,
        }
    }
    #[test]
    fn explicit_name_and_full_head_ref_are_equivalent_without_rewriting() {
        let p = policy();
        for value in ["topic/123-fix", "refs/heads/topic/123-fix"] {
            let report = validate(&p, Some(value), "pr-head");
            assert_eq!(report.status, "valid");
            assert!(!report.ref_contents_retained);
        }
    }
    #[test]
    fn malformed_git_refs_are_distinct_from_candidate_policy_findings() {
        let p = policy();
        for value in [
            "a..b",
            "a//b",
            "a.lock",
            "a/.hidden",
            "a b",
            "a\nb",
            "a@{b",
            "HEAD",
            "refs/tags/v1.0.0",
        ] {
            assert_eq!(
                validate(&p, Some(value), "pr-head").status,
                "invalid-input",
                "{value:?}"
            );
        }
        assert_eq!(
            validate(&p, Some("repair/123-fix"), "pr-head").status,
            "non-conformant"
        );
    }
    #[test]
    fn default_bot_detached_and_context_states_remain_independent() {
        let p = policy();
        assert_eq!(validate(&p, Some("main"), "pr-head").status, "exempt");
        assert_eq!(validate(&p, Some("bot/update"), "pr-head").status, "exempt");
        assert_eq!(validate(&p, Some("topic/fix"), "pr-base").status, "skipped");
        assert_eq!(
            validate(&p, None, "detached").status,
            "insufficient-evidence"
        );
    }
    #[test]
    fn synthetic_and_candidate_policies_cannot_select_required_enforcement() {
        let mut p = policy();
        p.mode = "enforce".into();
        assert_eq!(
            validate(&p, Some("topic/fix"), "pr-head").status,
            "unsupported-policy"
        );
        p.mode = "observe".into();
        p.authority = "accepted".into();
        assert_eq!(
            validate(&p, Some("topic/fix"), "pr-head").status,
            "unsupported-policy"
        );
    }
    #[test]
    fn malformed_context_selections_are_unsupported_policy_not_silent_skips() {
        for contexts in [
            vec!["pr-head", "private-marker"],
            vec!["pr-head", "pr-head"],
            vec![],
        ] {
            let mut p = policy();
            p.contexts = contexts.into_iter().map(str::to_owned).collect();
            let report = validate(&p, Some("topic/example"), "pr-head");
            assert_eq!(report.status, "unsupported-policy");
            assert!(
                !serde_json::to_string(&report)
                    .unwrap()
                    .contains("private-marker")
            );
        }
    }
    #[test]
    fn literal_shell_fragments_are_data_and_never_echoed() {
        let report = validate(&policy(), Some("topic/$(literal)"), "pr-head");
        assert_eq!(report.status, "valid");
        assert!(!serde_json::to_string(&report).unwrap().contains("literal"));
    }
}
