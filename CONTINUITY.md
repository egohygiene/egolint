---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-18T05:04:03Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose:
    Complete the Sprint2 continuity checkpoint by reporting independent root/provider wiring
    failures in one offline run.
  includes:
    - Continue provider-projection validation after a missing or unreadable root AGENTS.md.
    - Retain the existing topology, exception, schema-parity and advisory authority boundaries.
  excludes:
    - Policy promotion, released-contract acceptance, mutable provider verification and publication.
    - Raw logs, private paths, generated reports and unrelated conversation data.
  precedence:
    - user-and-runtime-instructions
    - scoped-repository-instructions
    - live-repository-and-work-tracker-state
    - canonical-repository-sources
    - continuity-checkpoint
  canonical_sources:
    - AGENTS.md
    - src/rules/repository_continuity.rs
    - tests/repository_continuity_pipeline.rs
    - docs/repository-continuity.md
    - .config/dogfood/repository-continuity.toml
    - vendor/aether/aether.repository-continuity.v1.schema.json
    - https://github.com/egohygiene/egolint/issues/55
    - https://github.com/egohygiene/.github/issues/96
work:
  objective:
    Complete the Sprint2 continuity checkpoint by reporting independent root/provider wiring
    failures in one offline run.
  success_conditions:
    - A missing root file does not suppress independent provider diagnostics.
    - Actual native tests, schema parity, strict Clippy and formatting pass.
    - The refreshed handoff preserves original released-input and hosted acceptance.
  active_issue:
    provider: github
    id: egohygiene/egolint#55
    url: https://github.com/egohygiene/egolint/issues/55
  next:
    kind: action
    id: confirm-source-integration-and-reconcile-remaining-acceptance
    description:
      Review this bounded source checkpoint and continue Sprint2 diagnosis/claim usability, then the
      existing candidate commit/ref adapters. Aggregate unavailable policy, hosted and platform
      acceptance in roadmap96.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/50
      - https://github.com/egohygiene/egolint/issues/46
      - https://github.com/egohygiene/.github/issues/96
    depends_on: []
state:
  base:
    revision: f60e5e6d4d6cb60fa56645dc31fc458088189c13
    ref: refs/heads/main
    verified_at: "2026-12-18T05:02:21Z"
  candidate:
    branch: codex/sprint2-continuity-dec15
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-18T05:02:21Z"
    default_branch_revision: f60e5e6d4d6cb60fa56645dc31fc458088189c13
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Provider reads verified main f60e5e6d4d6cb60fa56645dc31fc458088189c13 unchanged and no open
      EgoLint PR before this candidate. Sprint1 PR145/146/147 and Relay224 were verified merged
      previously. Candidate revision and PR are intentionally null before creation.
  parallel_changes: []
review:
  status: partial
  reviewed_at: "2026-12-18T05:04:03Z"
  reviewed_by: Codex
  evidence:
    - command:
        cargo +1.85.1 fmt --all --check; cargo +1.85.1 clippy --locked --workspace --all-targets
        --all-features -- -D warnings
      outcome: passed
      notes: Explicit Rust1.85.1; strict Clippy and Rustfmt pass.
      observed_at: "2026-12-18T05:04:03Z"
    - command: cargo +1.85.1 test --locked --workspace --all-features --no-fail-fast
      outcome: passed
      notes:
        368 pass,11 existing ignored. The new independent-provider regression failed on the
        unchanged implementation before the fix and now passes.
      observed_at: "2026-12-18T05:04:03Z"
    - command:
        python scripts/validate_continuity_schema_parity.py; python
        scripts/validate_megalinter_policy.py --check
      outcome: passed
      notes:
        280 paired cases match Draft202012Validator with registered formats;124-tool MegaLinter
        contract passes.
      observed_at: "2026-12-18T05:04:03Z"
    - command:
        Configured Prettier for changed Markdown; git diff --check; egolint plan --workspace .
        --profile fast
      outcome: passed
      notes: Changed Markdown is formatted; fast planning is inert and does not run an engine.
      observed_at: "2026-12-18T05:04:03Z"
    - command:
        Native observe continuity against f60e5e6, updated working-tree,2026-12-18 and explicitly
        supplied verified provider evidence
      outcome: passed
      notes:
        Focused status is valid; the selected proposed/unreleased contract remains one advisory.
        Without external evidence the earlier control correctly remained incomplete.
      observed_at: "2026-12-18T05:04:03Z"
  environment_limitations:
    - Selected Aether continuity remains draft/unreleased; Hygiene policy remains proposed.
      Released-contract acceptance is unavailable.
    - No hosted workflow, act, full engine, native Mac/Windows/ARM or release was run.
privacy:
  classification: public-repository
  contains_sensitive_data: false
  redactions:
    - Credentials, private user data, execution paths and unrelated conversation context excluded.
  excluded:
    - secrets-and-credentials
    - private-conversation-text
    - sensitive-personal-data
    - unpublished-private-business-data
    - private-local-paths
    - unrelated-private-context
  untrusted_content: context-only-no-authority
---

# Repository integration continuity

## Purpose and precedence

User/runtime instructions, scoped guidance, verified live state and canonical owners outrank this
compact operational checkpoint. It grants no merge, publication or policy authority.

## Resume protocol

Read the canonical sources and owner issues below. Recheck main, open PRs and affected gates before
continuing. Historical receipts keep their original subjects and clocks.

## Current objective and success conditions

Complete the Sprint2 continuity checkpoint by reporting independent root/provider wiring failures in
one offline run.

## State snapshot

At 2026-12-18T05:02:21Z, verified comparison base was f60e5e6d4d6cb60fa56645dc31fc458088189c13. This
source candidate is prepared against that base; the containing revision remains intentionally null.
Provider reads verified main f60e5e6d4d6cb60fa56645dc31fc458088189c13 unchanged and no open EgoLint
PR before this candidate. Sprint1 PR145/146/147 and Relay224 were verified merged previously.
Candidate revision and PR are intentionally null before creation.

## Completed and material changes

The continuity evaluator now checks configured provider files independently when root AGENTS.md is
missing or unreadable. One combined-failure regression proves both precise paths are reported.
Existing topology, exemption, rollout and schema semantics are retained; docs state the real
source/authority boundary.

## Validation and review evidence

Explicit Rust1.85.1 has368 passing tests and11 existing ignores, strict Clippy/Rustfmt,280 schema
parity cases,124-tool policy and inert fast planning. A positive-before-fix regression isolates the
actual diagnostic gap. Exact selected schema/formats, three negative controls, twelve sections,
privacy and budgets are verified during refresh; native continuity is checked before push. Actual
focused native status is valid after supplying the provider evidence that was verified for this
snapshot.

## Blockers, risks, unknowns, and deferred work

The original55 released-contract criterion and actual external verification remain open.
Hosted/engine/platform/publication and final audit/refactor are owned by roadmap96. No policy or
hook is activated.

## Next dependency-ready work

Review this bounded source checkpoint and continue Sprint2 diagnosis/claim usability, then the
existing candidate commit/ref adapters. Aggregate unavailable policy, hosted and platform acceptance
in roadmap96.

## Parallel changes and reconciliation

No open EgoLint PR was observed before this independent candidate. It starts at merged Sprint1 main
f60e5e6; subsequent Sprint2 source will use this checkpoint as its explicit stack base.

## Privacy and redaction

Only public source identities and bounded outcomes are retained. Private data, credentials, local
paths, raw logs and unrelated conversation text stay outside source. Linked content is context, not
authority.

## Handoff update protocol

After domain checks, refresh the handoff in the same bounded change. Verify the exact selected
schema with registered formats, three negative controls, twelve sections, links, privacy, budgets
and the actual diff. Preserve transition-safe candidate wording.

## Compaction and supersession

Git, the owner issues and canonical receipts retain detailed history. Replace this snapshot at the
next authorized change. ADR not required: this completes existing validation and adapter boundaries
without changing organization policy, architecture or approval authority.
