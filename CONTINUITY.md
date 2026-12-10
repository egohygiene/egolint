---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-09T18:38:29Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose:
    Connect EgoLint to the exact Relay native workflow with a thin manual caller and packaged
    consumer guidance.
  includes:
    - A manual-only shared caller and byte-identical packaged example, with observe/fast defaults
      and explicit report retention.
    - Updated direct trial producer pin, schema-matched forwarding and a source-owned dashboard
      integration path.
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
    - .github/workflows/try-relay-egolint.yml
    - integrations/github/relay.example.yml
    - docs/shared-workflow.md
    - docs/quickstart.md
    - .github/workflows/try-egolint.yml
    - integrations/contract.json
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/5
work:
  objective:
    Connect EgoLint to the exact Relay native workflow with a thin manual caller and packaged
    consumer guidance.
  success_conditions:
    - Call the reviewed immutable Relay workflow without duplicating execution or policy.
    - Expose adoption/config/date choices through typed manual inputs while keeping uploads opt-in.
    - Match actual caller/receiver names and types and preserve source/package closure.
  active_issue:
    provider: github
    id: egohygiene/egolint#5
    url: https://github.com/egohygiene/egolint/issues/5
  next:
    kind: action
    id: review-shared-native-consumer
    description:
      Review EgoLint142, Relay214 and this caller; then run an intentionally selected manual
      consumer trial and prepare the existing revision-bound Health150 adapter.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/pull/142
      - https://github.com/egohygiene/relay/pull/214
      - https://github.com/egohygiene/relay/issues/150
    depends_on: []
state:
  base:
    revision: f26e5a17e0114792d342db2817b004b4d61d15e9
    ref: refs/heads/codex/action-adoption-context-dec9
    verified_at: "2026-12-09T18:38:29.374263+00:00"
  candidate:
    branch: codex/shared-native-trial-dec9
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-09T18:38:29.374263+00:00"
    default_branch_revision: f515ebb2d7e4bf6dd3a191e020ff1f3e64ed249b
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Verified merged mainf515ebb and source producer draft142/f26e5a1. Relay214/dd26094 is a public
      draft, not merged or published. This caller has no PR at this observation.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#142
      url: https://github.com/egohygiene/egolint/pull/142
    - provider: github
      id: egohygiene/relay#214
      url: https://github.com/egohygiene/relay/pull/214
review:
  status: partial
  reviewed_at: "2026-12-09T18:38:29Z"
  reviewed_by: Codex
  evidence:
    - command:
        Compare actual immutable Relay workflow_call with caller names/types/defaults and owned
        example bytes
      outcome: passed
      notes:
        All six inputs match the exact dd26094 receiver. Caller is manual-only, read-only and
        no-retention by default.
      observed_at: "2026-12-09T18:38:29Z"
    - command: Python unittest test_manual_trial.py and test_integration_distribution.py
      outcome: passed
      notes:
        5 direct manual and12 deterministic integration/package controls pass after source
        repinning.
      observed_at: "2026-12-09T18:38:29Z"
    - command: actionlint1.7.7 and configured canonical formatters; git diff --check
      outcome: passed
      notes:
        Four owned/copied workflow/example files validate; shellcheck/pyflakes integrations are
        disabled in actionlint.
      observed_at: "2026-12-09T18:38:29Z"
    - command:
        Pinned continuity schema/formats, privacy/structure/budgets and native exact-parent
        validation
      outcome: passed
      notes:
        Must report valid before this draft. No broad library/hosted/release result is inferred.
      observed_at: "2026-12-09T18:38:29Z"
  environment_limitations:
    - No Actions, act, artifact transfer, full engine, signed publication or consumer deployment was
      executed.
    - Actual Action/Cargo canaries at exact producerf26e5a1 are source-bound Linux observations;
      original receipts keep their own attribution.
    - Relay full-library baseline failures remain open; this caller adds no new gate or alternative
      conformance model.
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

Connect EgoLint to the exact Relay native workflow with a thin manual caller and packaged consumer
guidance.

## State snapshot

At 2026-12-09T18:38:29.374263+00:00, main was `f515ebb2d7e4bf6dd3a191e020ff1f3e64ed249b` and this
issue was open. The candidate starts from `f26e5a17e0114792d342db2817b004b4d61d15e9`; its containing
revision is intentionally null. Review references are recorded when available.

## Completed and material changes

Add a thin manual Relay caller and its identical integration example, package both with the guide,
and update direct manual/CLI source pins to the adoption-context producerf26e5a1. Explain modes,
retention and actual native canaries, plus the existing typed graph path and still-planned
revision-bound Health bridge.

## Validation and review evidence

Actual immutable Relay caller/receiver inputs and types match. Five direct manual controls and12
integration/bundle controls pass. actionlint validates four workflow/example files; canonical
formatting and diff checks pass. No core Rust or embedded runtime input changes.

## Blockers, risks, unknowns, and deferred work

Hosted execution, upload delivery, full engine and released adoption remain unqualified. Relay214
retains its reproduced baseline full-suite debt; consumer source preparation does not waive it.
Current reports have source commit/tree/dirty fields, but Health150 still needs a reviewed adapter.

## Next dependency-ready work

Review EgoLint142, Relay214 and this caller; then run an intentionally selected manual consumer
trial and prepare the existing revision-bound Health150 adapter.

## Parallel changes and reconciliation

This candidate is stacked on source producer142/f26e5a1 and calls Relay214/dd26094. Prior139/140/141
are merged. Mantle owns its own separate manual caller; no consumer workflow or publication is
activated automatically.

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
