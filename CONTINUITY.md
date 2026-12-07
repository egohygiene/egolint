---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-07T10:49:02Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Prepare the governed file-header evaluation as the first new M4 review draft.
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
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/47
work:
  objective: Prepare the governed file-header evaluation as the first new M4 review draft.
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
    id: review-five-m4-drafts
    description:
      Review this header proposal, then the secret-scanner, CSpell, diagram and EPUB drafts as the
      five-issue batch.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/47
      - https://github.com/egohygiene/egolint/issues/42
    depends_on: []
state:
  base:
    revision: 89b5e586d02a522289144a3f02fbf0841314541c
    ref: refs/heads/main
    verified_at: "2026-12-07T10:45:55Z"
  candidate:
    branch: codex/m4-47-review-dec7
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-07T10:45:55Z"
    default_branch_revision: 89b5e586d02a522289144a3f02fbf0841314541c
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Verified all five prior PRs125/129/130/131/132 merged; main is89b5e58. Issue47 is open and
      this candidate has no PR yet. Four other M4 implementations remain isolated for draft review.
  parallel_changes: []
review:
  status: partial
  reviewed_at: "2026-12-07T10:49:02Z"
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

Prepare the governed file-header evaluation as the first new M4 review draft.

## State snapshot

At 2026-12-07T10:45:55Z, main was `89b5e586d02a522289144a3f02fbf0841314541c` and this issue was
open. The candidate starts from `89b5e586d02a522289144a3f02fbf0841314541c`; its containing revision
is intentionally null. Review references are recorded when available.

## Completed and material changes

Propose rejecting an additional Copywrite runtime in favor of existing REUSE-native checks and
explicit-rights previews. Add pinned evidence, recovery guidance and authored controls; preserve
historical ADR meaning. Correct executable input modes and expose the guide in README.

## Validation and review evidence

Fresh22 actual-provider controls, canonical Python/Markdown/JSON formatting, native fast self
inspection and historical semantic preservation pass. The regenerated receipt records current
fixture modes. Exact-main continuity is verified before publication.

## Blockers, risks, unknowns, and deferred work

No observed source-review blocker remains. The decision and explicit rights inputs await their
normal owner review; Linux-only qualification is not a cross-platform or fleet claim.

## Next dependency-ready work

Review this header proposal, then the secret-scanner, CSpell, diagram and EPUB drafts as the
five-issue batch.

## Parallel changes and reconciliation

All old open PRs are merged. This is the first of five new M4 review drafts;52/72/74/77 are
implemented or in final validation on separate branches. The comprehensive audit126 remains future
work;29 and38 keep their explicit qualification gaps.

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
