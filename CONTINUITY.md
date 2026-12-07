---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-07T00:54:19Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose:
    Prepare sourced-shell applicability research and regression controls as the second review draft.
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
  objective:
    Prepare sourced-shell applicability research and regression controls as the second review draft.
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
      Review the audit parent, then this research draft, followed by the new Rust adapter drafts
      when ready.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/124
      - https://github.com/egohygiene/egolint/issues/42
    depends_on: []
state:
  base:
    revision: efdb2192423c646e818913c6abdad070bdf81e3c
    ref: refs/heads/codex/54-tool-gap-audit-dec7
    verified_at: "2026-12-07T00:50:12Z"
  candidate:
    branch: codex/124-shell-roles-dec7
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-07T00:50:12Z"
    default_branch_revision: cf63700f9e56a014237d1fc5c5bb8688633fbac4
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Verified main cf63700 after the prior merges. Draft PR129 contains the audit parent; this
      research candidate has no PR yet. Issue124 is open and PR125 remains the separate release
      review.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#129
      url: https://github.com/egohygiene/egolint/pull/129
    - provider: github
      id: egohygiene/egolint#125
      url: https://github.com/egohygiene/egolint/pull/125
review:
  status: partial
  reviewed_at: "2026-12-07T00:54:19Z"
  reviewed_by: Codex
  evidence:
    - command: Nine actual native/Git/Bash controls and independent replay
      outcome: passed
      notes:
        Narrow selected exceptions, unknown/command findings, expiry/config errors, legacy
        fingerprints, unchanged source and seven release checks are exercised. Same-path/mode
        content changes can still match the old fingerprint; no automatic source-drift claim.
      observed_at: "2026-12-07T00:54:19Z"
    - command:
        Focused strict Clippy/format, 15 portability plus three suppression unit controls,
        schema/style/link review
      outcome: passed
      notes:
        Suppression fixture matches the existing schema. No runtime/catalog/schema policy behavior
        changes. Immutable Mantle README and shell-entrypoint Git blobs independently match the
        guide.
      observed_at: "2026-12-07T00:54:19Z"
    - command: Pinned handoff schema/formats and baseline native exact-base continuity
      outcome: passed
      notes:
        Pinned schema/formats and baseline native exact-base continuity pass with expected
        provisional owner advisories. Cargo changes are test-package inclusion only; runtime, rules
        and schemas are unchanged.
      observed_at: "2026-12-07T00:54:19Z"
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

Prepare sourced-shell applicability research and regression controls as the second review draft.

## State snapshot

At 2026-12-07T00:50:12Z, main was `cf63700f9e56a014237d1fc5c5bb8688633fbac4` and this issue was
open. The candidate starts from `efdb2192423c646e818913c6abdad070bdf81e3c`; its own containing
revision and pre-PR reference are intentionally null.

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

Review the audit parent, then this research draft, followed by the new Rust adapter drafts when
ready.

## Parallel changes and reconciliation

This draft stacks on audit PR129. The issue38/39 Rust adapter branches are being prepared
independently and consume its scoped host decisions. PR125 remains a separate release-acceptance
review.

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
