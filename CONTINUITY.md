---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-09T08:50:29Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Reconcile the user-approved PR133 with current main while preserving its reviewed source.
  includes:
    - Proposed ADR-0006 and supported REUSE-native checks, explicit-rights previews, exclusions and
      recovery.
    - Pinned provider evaluation and authored fixture qualification without a new runtime or live
      header rewrite.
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
    - DECISIONS.md
    - docs/header-workflows.md
    - scripts/qualify_header_workflows.py
    - evidence/header-workflows/providers.v1.json
    - evidence/header-workflows/qualification.v1.json
    - tests/fixtures/header-workflows/cases.json
    - docs/identity/browser-pack.md
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/47
work:
  objective:
    Reconcile the user-approved PR133 with current main while preserving its reviewed source.
  success_conditions:
    - Compare Copywrite against existing REUSE/Addlicense and alternatives before adding another
      writer.
    - Keep holder/year/license declarations explicit; preserve imported notices and sidecar
      ownership.
    - Prove read-only checks, reviewed previews, unusual paths, historical owners and byte/mode
      recovery.
    - Leave the proposed decision for review and preserve platform/rights/publication boundaries.
  active_issue:
    provider: github
    id: egohygiene/egolint#47
    url: https://github.com/egohygiene/egolint/issues/47
  next:
    kind: action
    id: merge-approved-m4-stack-and-audit-adoption
    description:
      Merge approved PR133, then reconcile any remaining133 through137 candidates and record the
      ten-issue cross-repository adoption plan.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/42
      - https://github.com/egohygiene/egolint/issues/126
    depends_on: []
state:
  base:
    revision: aa06a09f2706f03bd3f032301fe498a03702494b
    ref: refs/heads/main
    verified_at: "2026-12-09T08:50:29.576058+00:00"
  candidate:
    branch: codex/m4-47-review-dec7
    revision: null
    pull_request:
      provider: github
      id: egohygiene/egolint#133
      url: https://github.com/egohygiene/egolint/pull/133
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-09T08:50:29.576058+00:00"
    default_branch_revision: aa06a09f2706f03bd3f032301fe498a03702494b
    issue_state: open
    pull_request_state: draft
    notes:
      Verified mainaa06a09f2706f03bd3f032301fe498a03702494b and PR133 open
      atdc71655bc8e1f96cfb32b2f6b340612458c46072 before this reconciliation. User authorized ordered
      merges133 through137. Current main browser-pack138 is retained unchanged.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#134
      url: https://github.com/egohygiene/egolint/pull/134
    - provider: github
      id: egohygiene/egolint#135
      url: https://github.com/egohygiene/egolint/pull/135
    - provider: github
      id: egohygiene/egolint#136
      url: https://github.com/egohygiene/egolint/pull/136
    - provider: github
      id: egohygiene/egolint#137
      url: https://github.com/egohygiene/egolint/pull/137
review:
  status: partial
  reviewed_at: "2026-12-09T08:50:29Z"
  reviewed_by: Codex
  evidence:
    - command:
        Pinned REUSE6.2.0/Copywrite0.25.3 qualifier:22 actual controls and fresh receipt replay
      outcome: passed
      notes:
        Read-only/positive lint, explicit/idempotent annotation, multiowner/history,
        sidecars/exclusions, unusual paths and preview/rollback pass. Fixture modes are regenerated
        after executable-mode correction; no maintained consumer is written.
      observed_at: "2026-12-07T10:49:02Z"
    - command:
        Configured Ruff/Prettier/canonical ownership checks; native fast self inspection; historical
        ADR semantic comparison
      outcome: passed
      notes:
        Native exit0 with seven advisory release checks. Qualifier and shebang fixture use
        tracked755. Two pre-existing historical paragraphs are canonically rewrapped; ADR
        text/IDs/dispositions stay unchanged.
      observed_at: "2026-12-07T10:49:02Z"
    - command:
        Pinned handoff schema/formats and exact-main native continuity using qualified12a57c6e
      outcome: passed
      notes:
        Twelve sections, size/privacy budgets, source links and current proposed-owner advisories
        verified before draft publication.
      observed_at: "2026-12-07T10:49:02Z"
    - command:
        Fresh exact-source tree comparison, formatting/schema and native exact-main continuity
      outcome: passed
      observed_at: "2026-12-09T08:50:29.576058+00:00"
      notes:
        All non-continuity tree entries equal the reviewed candidate plus18 unchanged browser
        identity inputs from mainaa06a09. Prior test clocks/source attribution are retained.
  environment_limitations:
    - Actual provider coverage is Linux x86_64 only; macOS/Windows and image-size impact are
      unqualified.
    - ADR-0006 is proposed; no organization policy, rights determination or fleet write
      authorization is conferred.
    - No new runtime adapter, scanner contract, automatic ownership/year inference or live-source
      header rewrite.
    - Existing REUSE/Addlicense checks retain their owners; current outcomes do not establish legal
      correctness.
    - No hosted Actions, image build, signing, publication or adoption qualification; issue29/5
      retain their gates.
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

Reconcile the user-approved PR133 with current main while preserving its reviewed source.

## State snapshot

At 2026-12-09T08:50:29.576058+00:00, main was `aa06a09f2706f03bd3f032301fe498a03702494b` and this
issue was open. The candidate starts from `aa06a09f2706f03bd3f032301fe498a03702494b`; its containing
revision is intentionally null. Review references are recorded when available.

## Completed and material changes

Preserve the reviewed capability implementation and all existing source evidence. Integrate the18
newer browser identity inputs from main without modifying their bytes or source approval. Reconcile
only ancestry and this current operational handoff.

## Validation and review evidence

Exact Git tree/mode comparison proves all reviewed source inputs and newer browser identity inputs
are unchanged. Original domain/package receipts retain their source and observation. Fresh
schema/formats, size/privacy and native exact-main continuity are required before merge.

## Blockers, risks, unknowns, and deferred work

No observed source-review blocker remains. The decision and explicit rights inputs await their
normal owner review; Linux-only qualification is not a cross-platform or fleet claim.

## Next dependency-ready work

Merge approved PR133, then reconcile any remaining133 through137 candidates and record the ten-issue
cross-repository adoption plan.

## Parallel changes and reconciliation

The user approved the five-draft M4 stack133 through137. Earlier entries are merged only when
verified; later entries remain independent merge candidates. Identity/Mantle/Realm and shared
workflow issues are being inspected read-only for the next ten-issue plan.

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
