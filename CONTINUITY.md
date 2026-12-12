---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-12T22:23:38Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose:
    "Prepare the opt-in proposed commit/PR-title validator and shared authoring adapters for #49."
  includes:
    - One checksum-bound policy engine, local CLI, Commitlint/Commitizen adapters and bounded
      scopes.
    - Text-free local diagnostics, read-only migration inspection and source/package delivery.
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
    - integrations/change-history/core.cjs
    - integrations/change-history/selection.json
    - scripts/change-history.mjs
    - docs/change-history.md
    - https://github.com/egohygiene/hygiene/issues/37
    - https://github.com/egohygiene/egolint/issues/114
    - https://github.com/egohygiene/.github/issues/96
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/49
work:
  objective:
    "Prepare the opt-in proposed commit/PR-title validator and shared authoring adapters for #49."
  success_conditions:
    - Share pinned exact type/emoji, footer and release-hint semantics across checking and
      authoring.
    - Keep proposed policy observe-only and preserve the active legacy configuration and authored
      history.
    - Prove semantic, privacy, SDK and extracted-package behavior with explicit platform limits.
  active_issue:
    provider: github
    id: egohygiene/egolint#49
    url: https://github.com/egohygiene/egolint/issues/49
  next:
    kind: action
    id: review-commit-adapters-and-inventory-next-source-batch
    description:
      "Review this bounded #49 candidate and inventory roadmap #42 for the next independent source
      batch; retain #114 until an explicit compatible branch-contract input is identified."
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/49
      - https://github.com/egohygiene/egolint/issues/42
      - https://github.com/egohygiene/.github/issues/96
    depends_on: []
state:
  base:
    revision: c1c77ad6090bae2e1a74baeebddeb1fce008daf6
    ref: refs/heads/main
    verified_at: "2026-12-12T22:22:55Z"
  candidate:
    branch: codex/49-commit-contract-dec12
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-12T22:22:55Z"
    default_branch_revision: c1c77ad6090bae2e1a74baeebddeb1fce008daf6
    issue_state: open
    pull_request_state: not-applicable
    notes:
      "Main remains c1c77ad; #49/#114 and Hygiene #37/#117 are open. No open EgoLint PR was observed
      before this candidate. Own PR/revision fields are intentionally null before creation."
  parallel_changes: []
review:
  status: partial
  reviewed_at: "2026-12-12T22:23:38Z"
  reviewed_by: Codex
  evidence:
    - command:
        cargo fmt --all --check; cargo clippy --locked --workspace --all-targets --all-features --
        -D warnings; cargo test --locked --workspace --all-features --no-fail-fast
      outcome: passed
      notes:
        356 Rust tests pass, 11 ignored. Pinned Cargo Machete0.10.1 was provisioned on PATH; initial
        missing-provider failures were reproduced on main and resolved.
      observed_at: "2026-12-12T22:23:38Z"
    - command:
        "Node24 changed and existing suites; extracted Cargo package: node --test
        tests/change-history.test.cjs"
      outcome: passed
      notes:
        65 source Node tests pass, including40 new cases; all40 new cases also pass from the archive
        with the same frozen host dependencies.
      observed_at: "2026-12-12T22:23:38Z"
    - command:
        Compare complete analysis with Hygiene reference; Draft2020-12 schema/FormatChecker
        validation
      outcome: passed
      notes:
        562 exact reference comparisons, 15 owner/wrapper schema cases and three invalid wrapper
        controls pass.
      observed_at: "2026-12-12T22:23:38Z"
    - command: Actual Commitizen4.3.1 adapter loader and Inquirer8.2.5 prompts through a private PTY
      outcome: passed
      notes:
        Five actual prompt steps produce the expected validated message. Actual Commitlint21.2.1
        invocation is covered in the40-case suite.
      observed_at: "2026-12-12T22:23:38Z"
    - command:
        Configured ESLint/formatter ownership; ShellCheck0.8.0; MegaLinter policy/corpus checks;
        fast plan; git diff --check
      outcome: passed
      notes:
        Changed source passes. Policy check retains124 supported tools; corpus retains230 source
        files and186 assets; native fast planning passes.
      observed_at: "2026-12-12T22:23:38Z"
    - command:
        cargo package --locked; inspect clean VCS provenance, changed-input bytes and seven
        owner-file checksums
      outcome: passed
      notes:
        Default package verification builds functional9d0dba6256495c0588bcd0b9d94c8712a9ea5d4a.
        All27 selected changed package inputs match Git; archive SHA256 starts995389c0651f.
      observed_at: "2026-12-12T22:23:38Z"
  environment_limitations:
    - Node24/POSIX source qualification only; native Windows file transport and full MegaLinter
      image execution remain unrun.
    - Hygiene ff4abbb19da40e73aeb0a83a9b0b904ef6faabed remains proposed, approval null, observe
      only; ratchet/enforce requests are refused.
    - No hosted Actions, act, release effects, publication, ruleset/hook activation or history
      rewriting was performed.
    - "Cargo warns about unchanged yanked serde-family1.0.229 locks and two pre-existing excluded
      integration-test targets; final queue #96 retains cleanup."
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

Prepare the opt-in proposed commit/PR-title validator and shared authoring adapters for #49.

## State snapshot

At 2026-12-12T22:22:55Z, main was `c1c77ad6090bae2e1a74baeebddeb1fce008daf6` and this issue was
open. The candidate starts from `c1c77ad6090bae2e1a74baeebddeb1fce008daf6`; its containing revision
is intentionally null. Review references are recorded when available.

## Completed and material changes

Functional commit9d0dba6 adds the checksum-bound Node addon, direct CLI, real SDK adapters, scope
selections, private-safe observations and non-mutating migration inspection. Cargo and full-image
source definitions carry the addon; the existing active commit policy remains selected.

## Validation and review evidence

The six evidence entries cover356 Rust passes/11 ignored,65 source Node passes,40 extracted-package
passes,562 exact owner comparisons, real SDK prompts, schemas, static policy checks and clean
package compilation. Operational reports remain outside source control.

## Blockers, risks, unknowns, and deferred work

Hygiene #37 remains a proposal. No compatible machine-readable branch input was identified in
observed owner ff4abbb/#117; #114 remains independent. Image/platform, required adoption and release
gates plus existing Cargo warnings are retained in final queue #96.

## Next dependency-ready work

Review this bounded #49 candidate and inventory roadmap #42 for the next independent source batch;
retain #114 until an explicit compatible branch-contract input is identified.

## Parallel changes and reconciliation

Main c1c77ad already contains prior EgoLint142/143. No open EgoLint PR or competing continuity edit
was observed at the recorded time. This branch starts directly from that main and does not depend on
another draft.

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
