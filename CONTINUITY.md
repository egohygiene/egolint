---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-09T08:55:05Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Reconcile the user-approved PR136 with current main while preserving its reviewed source.
  includes:
    - Pinned official EPUBCheck with bounded offline artifact-only execution and normalized reports.
    - Registered generated schema, compiled provider inputs, source closure and guides.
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
    - src/epubcheck.rs
    - scripts/epubcheck_adapter.py
    - scripts/install_epubcheck.py
    - .config/toolchain/epubcheck.v1.json
    - docs/epubcheck.md
    - tests/epubcheck_pipeline.rs
    - Dockerfile
    - docs/identity/browser-pack.md
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/77
work:
  objective:
    Reconcile the user-approved PR136 with current main while preserving its reviewed source.
  success_conditions:
    - Validate only explicit built artifacts without building consumer projects or fetching
      resources.
    - Verify the complete official distribution and isolate provider execution with
      resource/output/deadline limits.
    - Normalize privacy-bounded findings into existing JSON/SARIF while preserving artifact bytes.
  active_issue:
    provider: github
    id: egohygiene/egolint#77
    url: https://github.com/egohygiene/egolint/issues/77
  next:
    kind: action
    id: merge-approved-m4-stack-and-audit-adoption
    description:
      Merge approved PR136, then reconcile any remaining133 through137 candidates and record the
      ten-issue cross-repository adoption plan.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/42
      - https://github.com/egohygiene/egolint/issues/126
    depends_on: []
state:
  base:
    revision: 6b4339af8a99edbb664b17d68e6b2693151eab17
    ref: refs/heads/main
    verified_at: "2026-12-09T08:55:05.553158+00:00"
  candidate:
    branch: codex/m4-77-review-dec7
    revision: null
    pull_request:
      provider: github
      id: egohygiene/egolint#136
      url: https://github.com/egohygiene/egolint/pull/136
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-09T08:55:05.553158+00:00"
    default_branch_revision: 6b4339af8a99edbb664b17d68e6b2693151eab17
    issue_state: open
    pull_request_state: draft
    notes:
      Verified main6b4339af8a99edbb664b17d68e6b2693151eab17 and PR136 open
      at512d523985940d98418b6eddae577763650dd4b4 before this reconciliation. User authorized ordered
      merges133 through137. Current main browser-pack138 is retained unchanged.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#137
      url: https://github.com/egohygiene/egolint/pull/137
review:
  status: partial
  reviewed_at: "2026-12-09T08:55:05Z"
  reviewed_by: Codex
  evidence:
    - command: Root fresh Rust1.85.1 build and actual EPUB pipeline integration
      outcome: passed
      notes:
        5 tests passed, zero ignored. Real official EPUBCheck5.4.0 validates the authored fixture
        and proves findings, normalized SARIF, missing-provider failure and deadline handling.
      observed_at: "2026-12-07T11:18:15Z"
    - command: Root actual EPUB provider/supervisor Python controls
      outcome: passed
      notes:
        15 tests passed, zero skips. Installed49-file distribution hashes match the pin; isolated
        filesystem/network controls and source preservation pass.
      observed_at: "2026-12-07T11:18:15Z"
    - command:
        Rustfmt, scoped Ruff, canonical formatting, policy/corpus and native fast self inspection
      outcome: passed
      notes:
        Docker compile-time inputs and standard report schema are registered. Canonical Markdown
        layout is refreshed; immutable provider distribution and runtime bytes are unchanged.
      observed_at: "2026-12-07T11:18:15Z"
    - command:
        Fresh exact-source tree comparison, formatting/schema and native exact-main continuity
      outcome: passed
      observed_at: "2026-12-09T08:55:05.553158+00:00"
      notes:
        All non-continuity tree entries equal the reviewed candidate plus18 unchanged browser
        identity inputs from mainaa06a09. Prior test clocks/source attribution are retained.
  environment_limitations:
    - Actual qualification uses Linux x86_64, Java21 and the installed bwrap/prlimit route only.
    - No consumer project is built; upstream findings do not establish publication readiness.
    - No hosted Actions, Docker image build, release, tag or fleet rollout ran.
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

Reconcile the user-approved PR136 with current main while preserving its reviewed source.

## State snapshot

At 2026-12-09T08:55:05.553158+00:00, main was `6b4339af8a99edbb664b17d68e6b2693151eab17` and this
issue was open. The candidate starts from `6b4339af8a99edbb664b17d68e6b2693151eab17`; its containing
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

No observed blocker on the qualified platform. Broader platforms and full image execution remain
unqualified.

## Next dependency-ready work

Merge approved PR136, then reconcile any remaining133 through137 candidates and record the ten-issue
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
