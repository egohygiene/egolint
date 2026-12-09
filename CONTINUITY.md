---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-09T08:52:15Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Reconcile the user-approved PR134 with current main while preserving its reviewed source.
  includes:
    - Pinned CSpell audit/list/sync/clean/doctor with native exact-word evidence and explicit cache
      scopes.
    - Conservative preview/confirmed cleanup, XDG backup transactions and configuration/input
      integrity guards.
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
    - scripts/cspell-dicts.mjs
    - scripts/cspell-dicts/core.mjs
    - scripts/cspell-dicts/cleanup.mjs
    - scripts/cspell-dicts/upstream.mjs
    - docs/cspell-dicts.md
    - .config/toolchain/cspell-dicts.v1.json
    - tests/cspell-dicts.test.mjs
    - package.json
    - docs/identity/browser-pack.md
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/72
work:
  objective:
    Reconcile the user-approved PR134 with current main while preserving its reviewed source.
  success_conditions:
    - Use native CSpell semantics while refusing remote/scripted/PnP/virtual configuration
      execution.
    - Keep active/installed/cached-upstream scopes distinct and audit offline.
    - Require preview and explicit consent for atomic cleanup with verified backups and stale-input
      refusal.
    - Preserve ambiguous syntax/comments and prove actual module/archive behavior.
  active_issue:
    provider: github
    id: egohygiene/egolint#72
    url: https://github.com/egohygiene/egolint/issues/72
  next:
    kind: action
    id: merge-approved-m4-stack-and-audit-adoption
    description:
      Merge approved PR134, then reconcile any remaining133 through137 candidates and record the
      ten-issue cross-repository adoption plan.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/42
      - https://github.com/egohygiene/egolint/issues/126
    depends_on: []
state:
  base:
    revision: 27c5a5d9b3e15ae5e32d05617f08317261c8e103
    ref: refs/heads/main
    verified_at: "2026-12-09T08:52:15.770702+00:00"
  candidate:
    branch: codex/m4-72-review-dec7
    revision: null
    pull_request:
      provider: github
      id: egohygiene/egolint#134
      url: https://github.com/egohygiene/egolint/pull/134
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-09T08:52:15.770702+00:00"
    default_branch_revision: 27c5a5d9b3e15ae5e32d05617f08317261c8e103
    issue_state: open
    pull_request_state: draft
    notes:
      Verified main27c5a5d9b3e15ae5e32d05617f08317261c8e103 and PR134 open
      at9f5a60faa0b23677c31590cccdaaea4c394c62f6 before this reconciliation. User authorized ordered
      merges133 through137. Current main browser-pack138 is retained unchanged.
  parallel_changes:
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
  reviewed_at: "2026-12-09T08:52:15Z"
  reviewed_by: Codex
  evidence:
    - command:
        Root actual CSpell/ESLint suite21 controls; original135 JS adapter/package and4
        commit-policy controls
      outcome: passed
      notes:
        Native data/import/format/CI controls and ESM/CommonJS parsing pass. Independent
        alias/mutual-coverage, folded-YAML, stale-input/cache and no-execution probes found fixes
        and now pass.
      observed_at: "2026-12-07T11:05:01Z"
    - command:
        Owner clean371-file source archive,19 owned asset identities, frozen offline Node install
        and21 extracted controls
      outcome: passed
      notes:
        Qualified source183fbbf plus9998261 remains unchanged in the integration. Entry mode755 and
        source closure verified. Source archive
        SHA340c04594947c54ca76868f288d4cce43e70c9cc4ffda10f67951d1516cdcba8.
      observed_at: "2026-12-07T11:05:01Z"
    - command:
        Canonical formatting, native fast self inspection, regenerated corpus and pinned
        exact-parent continuity
      outcome: passed
      notes:
        Native exit0 and seven advisory release checks; corpus178 assets/172 classifications. Twelve
        handoff sections and size/privacy/schema budgets verified before publication.
      observed_at: "2026-12-07T11:05:01Z"
    - command:
        Fresh exact-source tree comparison, formatting/schema and native exact-main continuity
      outcome: passed
      observed_at: "2026-12-09T08:52:15.770702+00:00"
      notes:
        All non-continuity tree entries equal the reviewed candidate plus18 unchanged browser
        identity inputs from mainaa06a09. Prior test clocks/source attribution are retained.
  environment_limitations:
    - No live upstream registry sync or hosted Actions/image qualification was performed; sync
      networking is explicit and separately tested.
    - Recognition by a dictionary is not domain-language correctness; raw Hunspell affix expansion
      follows the pinned native limitation.
    - Flagged/ambiguous/multiline and compressed custom dictionary targets remain read-only for
      cleanup.
    - Only authored disposable sources are mutated by qualification; no maintained repository
      dictionary was cleaned.
    - Continuity owner inputs remain draft/proposed and observe-only; release/qualification gates
      remain separate.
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

Reconcile the user-approved PR134 with current main while preserving its reviewed source.

## State snapshot

At 2026-12-09T08:52:15.770702+00:00, main was `27c5a5d9b3e15ae5e32d05617f08317261c8e103` and this
issue was open. The candidate starts from `27c5a5d9b3e15ae5e32d05617f08317261c8e103`; its containing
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

No observed CSpell source-review blocker remains. Live sync and broader platforms are not inferred
from controlled fixtures; ambiguous syntax remains explicit/manual.

## Next dependency-ready work

Merge approved PR134, then reconcile any remaining133 through137 candidates and record the ten-issue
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
