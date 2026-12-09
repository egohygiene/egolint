---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-09T13:59:39Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose:
    Prepare a Docker-free native Action pilot while preserving the existing full-engine Action path.
  includes:
    - Existing public validate command through the check-only composite Action.
    - Strict native/engine input boundaries, report outputs and actual CLI consumer controls.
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
    - tests/native_action_pipeline.rs
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/5
work:
  objective:
    Prepare a Docker-free native Action pilot while preserving the existing full-engine Action path.
  success_conditions:
    - Permit native validation without Docker or a published image.
    - Keep lint as the unchanged default with an explicitly pinned or controlled local engine.
    - Preserve findings/exit status, canonical reports, source/index bytes and child credential
      isolation.
  active_issue:
    provider: github
    id: egohygiene/egolint#5
    url: https://github.com/egohygiene/egolint/issues/5
  next:
    kind: action
    id: complete-local-and-manual-action-pilots
    description:
      Prepare the explicit local engine build helper and manual consumer workflows, then review the
      three adoption-pilot drafts.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/5
      - https://github.com/egohygiene/egolint/issues/126
    depends_on: []
state:
  base:
    revision: c80a322608b90916160bca95e36afcfa02d50756
    ref: refs/heads/main
    verified_at: "2026-12-09T13:59:38.932887+00:00"
  candidate:
    branch: codex/native-action-pilot-dec9
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-09T13:59:38.932887+00:00"
    default_branch_revision: c80a322608b90916160bca95e36afcfa02d50756
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Verified mainc80a322, no open EgoLint PRs and the earlier five approved merges complete.
      Issue5 remains open; no candidate PR exists yet.
  parallel_changes: []
review:
  status: partial
  reviewed_at: "2026-12-09T13:59:39Z"
  reviewed_by: Codex
  evidence:
    - command:
        cargo test --locked --offline --test native_action_pipeline; scoped Clippy with denied
        warnings
      outcome: passed
      notes:
        Five real Action-entrypoint/native-CLI tests pass. Cargo provisioning alone is doubled.
        Clean/advisory, findings, source/index, credential, engine-input and path boundaries are
        exercised.
      observed_at: "2026-12-09T13:59:39Z"
    - command: Python integration-distribution controls and deterministic bundle validation
      outcome: passed
      notes:
        All12 existing integration controls pass. Default engine contract, guarded Cargo
        environment, literal arguments and deterministic SHA-bound packaging remain compatible.
      observed_at: "2026-12-09T13:59:39Z"
    - command: Canonical formatting, policy corpus and exact-parent pinned continuity
      outcome: passed
      notes:
        Source policy inventory remains186assets/173tools. Pinned schema/formats and native valid
        status are checked before publication.
      observed_at: "2026-12-09T13:59:39Z"
  environment_limitations:
    - Composite Action remains Linux-only. Native validation does not run MegaLinter or qualify the
      full engine.
    - No hosted workflow, source-image build, signed publication or fleet adoption ran.
    - Action tests use the actual compiled CLI with a Cargo provisioning command double; hosted
      download/bootstrap remains unqualified.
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

Prepare a Docker-free native Action pilot while preserving the existing full-engine Action path.

## State snapshot

At 2026-12-09T13:59:38.932887+00:00, main was `c80a322608b90916160bca95e36afcfa02d50756` and this
issue was open. The candidate starts from `c80a322608b90916160bca95e36afcfa02d50756`; its containing
revision is intentionally null. Review references are recorded when available.

## Completed and material changes

Add optional command selection using existing lint and validate interfaces. Require images only for
lint, refuse engine-only inputs in native mode, keep Docker context out of native children and leave
raw engine outputs empty. Package the Action replay closure.

## Validation and review evidence

Five actual native Action controls and12 retained integration controls pass with strict targeted
Rust checks and canonical formatting. Exact-parent continuity is validated before publication.

## Blockers, risks, unknowns, and deferred work

No observed native-pilot source blocker. Full-engine and hosted execution remain separate
qualifications; local engine build and manual examples follow.

## Next dependency-ready work

Prepare the explicit local engine build helper and manual consumer workflows, then review the three
adoption-pilot drafts.

## Parallel changes and reconciliation

No other open EgoLint PR was observed at task start. This is the first of three bounded
source/adoption drafts; issues5 and126 remain open.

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
