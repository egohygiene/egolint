---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-09T14:10:01Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Prepare an explicit local full-engine source build for consumer trials.
  includes:
    - Reviewed digest-qualified full-engine bases and a plan-first build interface.
    - Clean committed-source snapshot, bounded archive admission and source-preserving local build
      execution.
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
    - scripts/build_trial_image.py
    - tests/test_trial_image.py
    - docs/local-engine.md
    - .config/release/base-images.v1.json
    - Dockerfile.full
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/5
work:
  objective: Prepare an explicit local full-engine source build for consumer trials.
  success_conditions:
    - Keep Docker invocation behind explicit --build and never publish an image.
    - Build the selected committed producer using reviewed AMD64 base pins without untracked
      consumer/cache state.
    - Refuse dirty/mismatched/nested/traversing/link or invalid pin inputs and preserve command
      failure status.
  active_issue:
    provider: github
    id: egohygiene/egolint#5
    url: https://github.com/egohygiene/egolint/issues/5
  next:
    kind: action
    id: complete-local-and-manual-action-pilots
    description:
      Prepare the manual consumer workflows and copyable local quickstart; review the three pilot
      drafts in order.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/5
      - https://github.com/egohygiene/egolint/issues/126
    depends_on: []
state:
  base:
    revision: 9b1309e546919be051ffe00bdf1fc7432341e99a
    ref: refs/heads/codex/native-action-pilot-dec9
    verified_at: "2026-12-09T14:10:01.141847+00:00"
  candidate:
    branch: codex/local-engine-pilot-dec9
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-09T14:10:01.141847+00:00"
    default_branch_revision: c80a322608b90916160bca95e36afcfa02d50756
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Verified mainc80a322 and native Action draft139 at9b1309e. Issue5 remains open. This candidate
      follows139 and has no PR yet.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#139
      url: https://github.com/egohygiene/egolint/pull/139
review:
  status: partial
  reviewed_at: "2026-12-09T14:10:01Z"
  reviewed_by: Codex
  evidence:
    - command: Eight source-build planner/controller/archive controls
      outcome: passed
      notes:
        Actual Git commits/archive and source snapshots are exercised; Docker alone is doubled.
        Default plan does not build; unsafe pins/tags, dirty source, nested bundle, export omission
        and hostile archive members refuse. Docker17 status and temporary cleanup pass.
      observed_at: "2026-12-09T14:10:01Z"
    - command: Actual producer plan; strict configured Ruff and canonical formatting
      outcome: passed
      notes:
        The real source plan resolves both reviewed digests and linux/amd64 without a Docker call.
        Source metadata identifies modifications honestly.
      observed_at: "2026-12-09T14:10:01Z"
    - command: Policy/integration contracts and pinned exact-parent continuity
      outcome: passed
      notes:
        Policy inventory remains186assets/173tools; deterministic integration contract unchanged.
        Schema/formats and native valid status are checked before publication.
      observed_at: "2026-12-09T14:10:01Z"
  environment_limitations:
    - No actual full-image build, Docker runtime qualification, hosted workflow or publication ran.
    - Full engine remains Linux AMD64; ARM emulation/native support is not inferred.
    - Git export attributes apply; omitted required build inputs fail rather than being sourced from
      an unrelated checkout.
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

Prepare an explicit local full-engine source build for consumer trials.

## State snapshot

At 2026-12-09T14:10:01.141847+00:00, main was `c80a322608b90916160bca95e36afcfa02d50756` and this
issue was open. The candidate starts from `9b1309e546919be051ffe00bdf1fc7432341e99a`; its containing
revision is intentionally null. Review references are recorded when available.

## Completed and material changes

Add a plan-first explicit local-image build helper using the existing Dockerfile.full and reviewed
base-image manifest. Use a disposable bounded Git archive and an immutable producer revision; reject
consumer-parent inference and keep untracked files out. Add local invocation guidance and package
the replay inputs.

## Validation and review evidence

Eight actual Git/archive/controller controls pass, with Docker execution explicitly doubled. Strict
Ruff/canonical checks and a real source plan pass; exact-parent continuity is checked before draft
publication.

## Blockers, risks, unknowns, and deferred work

No observed controller-source blocker. Actual MegaLinter image build/execution and host-platform
acceptance remain unqualified; the manual workflow follows.

## Next dependency-ready work

Prepare the manual consumer workflows and copyable local quickstart; review the three pilot drafts
in order.

## Parallel changes and reconciliation

Draft139 provides the native Action command. This is the second draft; manual workflow/examples
follow. The full release and comprehensive audit issues remain open.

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
