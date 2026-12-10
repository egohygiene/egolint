---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-09T18:14:09Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose:
    Preserve configured adoption mode and authenticated caller event through the isolated EgoLint
    Action for the Relay integration.
  includes:
    - Optional bounded consumer configuration and typed enforcement inputs.
    - Recognized event provenance, independent ratchet evaluation date and actual native Action
      regressions.
  excludes:
    - Signed publication, owner policy promotion, fleet rollout and human art or rights disposition.
    - Raw process logs, private execution paths, credentials and historical evidence rewrites.
  precedence:
    - user-and-runtime-instructions
    - scoped-repository-instructions
    - live-repository-and-work-tracker-state
    - canonical-repository-sources
    - continuity-checkpoint
  canonical_sources:
    - AGENTS.md
    - ARCHITECTURE.md
    - action.yml
    - scripts/github-action.sh
    - integrations/contract.json
    - integrations/README.md
    - docs/enforcement.md
    - tests/native_action_pipeline.rs
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/5
work:
  objective:
    Preserve configured adoption mode and authenticated caller event through the isolated EgoLint
    Action for the Relay integration.
  success_conditions:
    - Delegate all four adoption modes to the existing CLI without forwarding credentials.
    - Run manual dispatch rather than incorrectly treating it as unknown automatic CI.
    - Preserve config/execution errors, reviewed ratchet debt and newly introduced findings.
  active_issue:
    provider: github
    id: egohygiene/egolint#5
    url: https://github.com/egohygiene/egolint/issues/5
  next:
    kind: action
    id: connect-relay-native-egolint
    description:
      "Review this Action-context draft, then consume its immutable source from the thin Relay
      workflow under Relay #49."
    readiness: ready
    references:
      - https://github.com/egohygiene/relay/issues/49
      - https://github.com/egohygiene/egolint/issues/5
    depends_on: []
state:
  base:
    revision: f515ebb2d7e4bf6dd3a191e020ff1f3e64ed249b
    ref: refs/heads/main
    verified_at: "2026-12-09T18:13:35.140663+00:00"
  candidate:
    branch: codex/action-adoption-context-dec9
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-09T18:13:35.140663+00:00"
    default_branch_revision: f515ebb2d7e4bf6dd3a191e020ff1f3e64ed249b
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Verified approved PRs139/140/141 merged in order. Mainf515ebb has exactly the final qualified
      pilot tree2ab8f2a. Issue5 stays open. This new candidate has no PR at this observation.
  parallel_changes: []
review:
  status: partial
  reviewed_at: "2026-12-09T18:14:09Z"
  reviewed_by: Codex
  evidence:
    - command:
        cargo +1.85.1 fmt --all -- --check; clippy --test native_action_pipeline --locked --offline
        -- -D warnings; test --test native_action_pipeline --locked --offline
      outcome: passed
      notes:
        10 actual Action-entrypoint/native-CLI tests pass. Only Cargo provisioning is doubled.
        Actual CLI baseline creation and Git history prove unchanged ratchet debt and new-debt
        failure.
      observed_at: "2026-12-09T18:14:09Z"
    - command:
        Python unittest discovery for test_integration_distribution.py and test_manual_trial.py
      outcome: passed
      notes:
        12 integration/distribution and5 manual workflow controls pass, including deterministic
        package bundling and existing engine defaults.
      observed_at: "2026-12-09T18:14:09Z"
    - command:
        Canonical formatter ownership check, validate_megalinter_policy.py --check, bash -n and git
        diff --check
      outcome: passed
      notes:
        Scoped configured formatters and Bash syntax pass; the existing124-tool MegaLinter contract
        remains valid.
      observed_at: "2026-12-09T18:14:09Z"
    - command: Git tree comparison of merged mainf515ebb with approved pilot2ab8f2a
      outcome: passed
      notes:
        No tree delta after all three expected-head merges. Prior full-suite and consumer receipts
        retain their original source attribution.
      observed_at: "2026-12-09T18:14:09Z"
    - command:
        Pinned continuity schema with formats, privacy/budgets and native exact-parent validation
      outcome: passed
      notes:
        Required before PR creation; no release conformance or current hosted execution is inferred.
      observed_at: "2026-12-09T18:14:09Z"
  environment_limitations:
    - No hosted Actions, act, full-engine build/runtime, signing or publication ran.
    - Native Action tests are Linux-only and double Cargo provisioning; the compiled CLI and ratchet
      baseline are actual.
    - Broader source/package/publication and native-platform gates retain their original owner
      acceptance.
privacy:
  classification: public-repository
  contains_sensitive_data: false
  redactions:
    - Private execution paths, credentials, raw logs and unrelated conversation context omitted.
  excluded:
    - secrets-and-credentials
    - private-conversation-text
    - sensitive-personal-data
    - unpublished-private-business-data
    - private-local-paths
    - unrelated-private-context
  untrusted_content: context-only-no-authority
---

# Egolint continuity

## Purpose and precedence

User/runtime instructions, scoped guidance, verified live state and canonical owners outrank this
operational checkpoint.

## Resume protocol

Read AGENTS, the named implementation sources, issue acceptance and roadmap #42. Recheck main and
all open PRs before continuing.

## Current objective and success conditions

Preserve configured adoption mode and authenticated caller event through the isolated EgoLint Action
for the Relay integration.

## State snapshot

At 2026-12-09T18:13:35.140663+00:00, main was `f515ebb2d7e4bf6dd3a191e020ff1f3e64ed249b` and this
issue was open. The candidate starts from `f515ebb2d7e4bf6dd3a191e020ff1f3e64ed249b`; its containing
revision is intentionally null. Review references are recorded when available.

## Completed and material changes

Expose config and enforcement through the Action; bound explicit config resolution to the consumer
workspace. Retain only a recognized caller event name in the otherwise isolated environment and let
EgoLint map its invocation. Forward an independent evaluation date for ratchet. Add real Action/CLI
mode, event, malformed-config/path and actual reviewed-baseline regressions. No core validation or
policy ownership changes.

## Validation and review evidence

10 native Action/CLI controls,12 integration controls and5 manual workflow controls pass. Rustfmt,
scoped denied-warning Clippy, canonical formatting, Bash syntax and the124-tool policy contract
pass. Schema/native handoff is checked before this draft.

## Blockers, risks, unknowns, and deferred work

No observed source blocker. Relay integration follows this exact source; full engine, hosted
execution, signed release and supported-platform acceptance stay open.

## Next dependency-ready work

Review this Action-context draft, then consume its immutable source from the thin Relay workflow
under Relay #49.

## Parallel changes and reconciliation

PRs139/140/141 are verified merged; their unchanged tree is now mainf515ebb. Relay #49 owns shared
execution and consumer handoff. This candidate changes only Action context and its
documentation/tests; source pins in prior receipts stay unchanged.

## Privacy and redaction

Only necessary public source facts and bounded results are retained. Credentials, private paths,
unrestricted logs and unrelated conversation details are excluded.

## Handoff update protocol

After domain checks, refresh the checkpoint and verify the pinned schema with registered formats,
twelve sections, size limits, privacy and native exact-base continuity. Reconcile overlapping
checkpoint edits by evidence.

## Compaction and supersession

Git, the linked issue/roadmap and canonical evidence keep detailed history. Replace this snapshot on
the next authorized change; do not rewrite historical receipts.
