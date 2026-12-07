---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-07T10:16:11Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Reconcile the approved sourced-shell research candidate against merged audit main.
  includes:
    - Existing Suppression v1 decision, immutable Mantle role evidence and conditional migration
      guidance.
    - Nine actual native/Git/Bash controls without policy, fingerprint or maintained consumer
      changes.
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
    - docs/shell-entrypoint-roles.md
    - tests/shell_entrypoint_pipeline.rs
    - tests/fixtures/shell-entrypoints/cases.v1.json
    - tests/fixtures/shell-entrypoints/source-only.suppression.v1.json
    - schemas/suppression.schema.json
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/124
work:
  objective: Reconcile the approved sourced-shell research candidate against merged audit main.
  success_conditions:
    - Distinguish sourced, command and unknown roles through explicit evidence without automatic
      exemptions.
    - Keep the default executable rule and independent owner requirements unchanged.
    - Prove exact exception selection, expiry, selector and source-content limitations honestly.
    - Preserve release checks and conditional future Mantle adoption as independent scope.
  active_issue:
    provider: github
    id: egohygiene/egolint#124
    url: https://github.com/egohygiene/egolint/issues/124
  next:
    kind: action
    id: review-issue-124-draft
    description:
      Merge this approved research candidate, then reconcile adapters131/132 and release handoff125;
      prepare five new M4 drafts.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/124
      - https://github.com/egohygiene/egolint/issues/42
    depends_on: []
state:
  base:
    revision: 70da776ba52b62eac6cebc4c69a1a173ec4c6e36
    ref: refs/heads/main
    verified_at: "2026-12-07T10:16:11.321141+00:00"
  candidate:
    branch: codex/124-shell-roles-dec7
    revision: null
    pull_request:
      provider: github
      id: egohygiene/egolint#130
      url: https://github.com/egohygiene/egolint/pull/130
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-07T10:16:11.321141+00:00"
    default_branch_revision: 70da776ba52b62eac6cebc4c69a1a173ec4c6e36
    issue_state: open
    pull_request_state: draft
    notes:
      Verified audit129 merged at70da776. Research130 is open atfbbf625 before this metadata
      reconciliation;131,132 and125 remain open. User authorized all existing PR merges and the next
      five M4 implementations.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#131
      url: https://github.com/egohygiene/egolint/pull/131
    - provider: github
      id: egohygiene/egolint#132
      url: https://github.com/egohygiene/egolint/pull/132
    - provider: github
      id: egohygiene/egolint#125
      url: https://github.com/egohygiene/egolint/pull/125
review:
  status: partial
  reviewed_at: "2026-12-07T10:16:11Z"
  reviewed_by: Codex
  evidence:
    - command: Nine actual native/Git/Bash controls and independent replay
      outcome: passed
      notes:
        "Earlier source-qualified proof atfbbf625: Narrow selected exceptions, unknown/command
        findings, expiry/config errors, legacy fingerprints, unchanged source and seven release
        checks are exercised. Same-path/mode content changes can still match the old fingerprint; no
        automatic source-drift claim."
      observed_at: "2026-12-07T00:54:19Z"
    - command:
        Focused strict Clippy/format, 15 portability plus three suppression unit controls,
        schema/style/link review
      outcome: passed
      notes:
        "Earlier source-qualified proof atfbbf625: Suppression fixture matches the existing schema.
        No runtime/catalog/schema policy behavior changes. Immutable Mantle README and
        shell-entrypoint Git blobs independently match the guide."
      observed_at: "2026-12-07T00:54:19Z"
    - command:
        Pinned handoff schema/formats and source-qualified12a57c6e native exact-main continuity
      outcome: passed
      notes:
        Only continuity is reconciled; no runtime, policy, fixture or package change. Previous
        native/package proof remains attributed to its original source.
      observed_at: "2026-12-07T10:16:11Z"
  environment_limitations:
    - No maintained Mantle file/configuration change, initialization or adoption/requalification
      occurred.
    - Evidence digests are asserted provenance; current suppression fingerprints are not
      source-content hashes.
    - No new role registry, role schema, automatic chmod or generic evidence verifier is introduced.
    - No hosted Actions, full-image, non-Linux, signing, publication or fleet qualification.
    - Continuity owner inputs remain draft/proposed and observe-only; PR125 remains separate.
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

Reconcile the approved sourced-shell research candidate against merged audit main.

## State snapshot

At 2026-12-07T10:16:11.321141+00:00, main was `70da776ba52b62eac6cebc4c69a1a173ec4c6e36` and this
issue was open. The candidate starts from `70da776ba52b62eac6cebc4c69a1a173ec4c6e36`; its containing
revision is intentionally null. Review references are recorded when available.

## Completed and material changes

The source-role guide records the reviewed exception decision in the existing suppression contract.
Synthetic fixtures and native controls retain the unchanged default and independent owner/release
requirements. No consumer policy is silently adopted.

## Validation and review evidence

Nine real native/Git/Bash controls and independent replay pass, alongside focused strict source
checks and 18 existing unit controls. The actual source-content limitation is tested and documented;
rule fingerprints are not described as file hashes.

## Blockers, risks, unknowns, and deferred work

No observed blocker remains for research draft review. A future consumer must select its own
reviewed exact exception and check current evidence; Mantle adoption is not performed here.
Full-image/platform/release scope stays separate.

## Next dependency-ready work

Merge this approved research candidate, then reconcile adapters131/132 and release handoff125;
prepare five new M4 drafts.

## Parallel changes and reconciliation

Audit129 is merged. This approved130 candidate is being retargeted to main;131/132 follow in order
and125 is the separately approved release documentation handoff. Five new M4 implementations remain
isolated.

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
