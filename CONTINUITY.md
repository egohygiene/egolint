---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-07T11:18:15Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Prepare explicit built-EPUB validation as the fourth M4 review draft.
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
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/77
work:
  objective: Prepare explicit built-EPUB validation as the fourth M4 review draft.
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
    id: review-five-m4-drafts
    description:
      Review drafts133 through this EPUB draft; the hardened secret-scanner default is the final
      draft.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/72
      - https://github.com/egohygiene/egolint/issues/42
    depends_on: []
state:
  base:
    revision: 9fd702d675e61a1326686ea173f4f5670a6fcbe9
    ref: refs/heads/codex/m4-74-review-dec7
    verified_at: "2026-12-07T11:18:14.885751+00:00"
  candidate:
    branch: codex/m4-77-review-dec7
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-07T11:18:14.885751+00:00"
    default_branch_revision: 89b5e586d02a522289144a3f02fbf0841314541c
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Main89b5e58 and drafts133/134/135 are verified. Issue77 remains open. This candidate is
      stacked on diagram135.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#133
      url: https://github.com/egohygiene/egolint/pull/133
    - provider: github
      id: egohygiene/egolint#134
      url: https://github.com/egohygiene/egolint/pull/134
    - provider: github
      id: egohygiene/egolint#135
      url: https://github.com/egohygiene/egolint/pull/135
review:
  status: partial
  reviewed_at: "2026-12-07T11:18:15Z"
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

Prepare explicit built-EPUB validation as the fourth M4 review draft.

## State snapshot

At 2026-12-07T11:18:14.885751+00:00, main was `89b5e586d02a522289144a3f02fbf0841314541c` and this
issue was open. The candidate starts from `9fd702d675e61a1326686ea173f4f5670a6fcbe9`; its containing
revision is intentionally null. Review references are recorded when available.

## Completed and material changes

Add the explicit EPUB adapter, verified installer and normalized artifact report. Register the
generated schema and all compiled/package inputs. Refresh discoverable documentation and the owned
asset inventory.

## Validation and review evidence

Root5 actual Rust integrations plus15 Python controls pass with zero skips. Formatting, policy and
native self inspection pass; pinned exact-parent continuity is checked before publication.

## Blockers, risks, unknowns, and deferred work

No observed blocker on the qualified platform. Broader platforms and full image execution remain
unqualified.

## Next dependency-ready work

Review drafts133 through this EPUB draft; the hardened secret-scanner default is the final draft.

## Parallel changes and reconciliation

Header133, CSpell134 and diagrams135 precede this candidate. Scanner52 follows with its actual
Git/public-source regression fixes. All five drafts remain for user review; audit126 remains future
work.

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
