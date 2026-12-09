---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-09T14:30:10Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose:
    Prepare copyable local and manual GitHub consumer trials with actual installed-CLI evidence.
  includes:
    - Manual-only native/default and explicit source-engine workflow using a reviewed producer pin.
    - Local install/run quickstart, canonical-report consent and source-preserving consumer
      qualification.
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
    - docs/quickstart.md
    - docs/work/pilots/LOCAL_TRIAL_2026-12-09.md
    - .github/workflows/try-egolint.yml
    - integrations/github/manual.example.yml
    - integrations/contract.json
    - tests/test_manual_trial.py
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/5
work:
  objective:
    Prepare copyable local and manual GitHub consumer trials with actual installed-CLI evidence.
  success_conditions:
    - Let a consumer run native checks without Docker or an unpublished image.
    - Make source-engine building explicit, pinned and separate from the consumer checkout.
    - Preserve findings/exit status and require explicit limited canonical-report retention.
    - Prove a real release-profile source installation and source/index preservation against real
      consumers.
  active_issue:
    provider: github
    id: egohygiene/egolint#5
    url: https://github.com/egohygiene/egolint/issues/5
  next:
    kind: action
    id: review-three-adoption-pilot-drafts
    description:
      Review drafts139,140 and this final manual-trial draft, then run the native quickstart/manual
      pilot; qualify the opt-in engine before adoption.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/5
      - https://github.com/egohygiene/egolint/issues/126
    depends_on: []
state:
  base:
    revision: 266aac27620fc87f64c10cd83fc1af997e70bdc9
    ref: refs/heads/codex/local-engine-pilot-dec9
    verified_at: "2026-12-09T14:30:10.392825+00:00"
  candidate:
    branch: codex/manual-consumer-pilot-dec9
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-09T14:30:10.392825+00:00"
    default_branch_revision: c80a322608b90916160bca95e36afcfa02d50756
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Verified mainc80a322 and open drafts139/140 at9b1309e/266aac2. Issue5 remains open; no final
      candidate PR exists yet. All earlier five approved PRs are already merged.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#139
      url: https://github.com/egohygiene/egolint/pull/139
    - provider: github
      id: egohygiene/egolint#140
      url: https://github.com/egohygiene/egolint/pull/140
review:
  status: partial
  reviewed_at: "2026-12-09T14:30:10Z"
  reviewed_by: Codex
  evidence:
    - command:
        Rust1.85.1 fmt, all-target Clippy and complete offline tests including provisioned provider
        controls
      outcome: passed
      notes:
        362 Rust tests pass, zero ignored. Runtime source and embedded inputs match the exact
        producer used for real installation.
      observed_at: "2026-12-09T14:30:10Z"
    - command: Full Python and JavaScript suites with required actual providers
      outcome: passed
      notes:
        207 Python and160 JavaScript tests pass, zero skips. Includes retained integration controls
        plus8 build and5 manual workflow controls.
      observed_at: "2026-12-09T14:30:10Z"
    - command: Actual release-profile cargo install and four native consumer journeys
      outcome: passed
      notes:
        Installed exact producer266aac2 in a fresh owned prefix. EgoLint native0/0findings;
        Mantle1/222findings; authored positive/negative0/1. Canonical reports and all tracked
        source/index bytes preserved.
      observed_at: "2026-12-09T14:30:10Z"
    - command:
        actionlint1.7.7, actual Bash preflight, bundle/canonical/policy checks and31 native schema
        identities
      outcome: passed
      notes:
        Two identical manual workflows validate, explicit profiles/modes and opt-in canonical
        artifacts are checked. Source/controller checks are distinct from actual hosted/engine
        execution.
      observed_at: "2026-12-09T14:30:10Z"
    - command: Pinned schema/formats, privacy/size and native exact-parent continuity
      outcome: passed
      notes:
        Native status must be valid before publication; detailed source attribution and remaining
        limits are in the local trial receipt.
      observed_at: "2026-12-09T14:30:10Z"
  environment_limitations:
    - No hosted workflow, act job, full MegaLinter build/runtime or signed publication ran.
    - Native source qualification is Linux x86_64; Mac/Windows and ARM64 full-engine qualification
      are not inferred.
    - Action tests double Cargo provisioning; source-image tests double Docker execution. Real Cargo
      installation/native consumer tests are separate actual observations.
    - Mantle222 findings remain visible and unmodified; this is no fleet-linter-adoption or
      whole-repository cleanliness claim.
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

Prepare copyable local and manual GitHub consumer trials with actual installed-CLI evidence.

## State snapshot

At 2026-12-09T14:30:10.392825+00:00, main was `c80a322608b90916160bca95e36afcfa02d50756` and this
issue was open. The candidate starts from `266aac27620fc87f64c10cd83fc1af997e70bdc9`; its containing
revision is intentionally null. Review references are recorded when available.

## Completed and material changes

Add the same manual-only trial workflow as an owned entrypoint and consumer example. Pin the
complete producer checkout separately from the consumer, default to native fast, offer explicit
source-engine building, and retain only selected canonical reports. Add a revision-specific local
install quickstart and actual installed-consumer proof.

## Validation and review evidence

362 Rust,207 Python and160 JavaScript controls pass with strict Clippy. Actual installed native CLI
verifies expected clean/findings outcomes and source/index preservation on two real consumers plus
authored controls. Workflow/schema/canonical and exact-parent checks pass; final source archive is
checked separately.

## Blockers, risks, unknowns, and deferred work

No observed source-pilot blocker. Actual hosted/act and full-engine execution remain unqualified;
publication and native platform gates remain owned by release/audit issues.

## Next dependency-ready work

Review drafts139,140 and this final manual-trial draft, then run the native quickstart/manual pilot;
qualify the opt-in engine before adoption.

## Parallel changes and reconciliation

Review139→140→this final draft. No old PR needs merging. This task deliberately leaves the three new
drafts for review; issues5/126 and the broader cross-repository roadmap remain open.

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
