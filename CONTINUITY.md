---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-07T11:05:01Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Prepare the native CSpell dictionary workflow as the second M4 review draft.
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
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/72
work:
  objective: Prepare the native CSpell dictionary workflow as the second M4 review draft.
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
    id: review-five-m4-drafts
    description:
      Review header133 and this CSpell draft, then the diagram, EPUB and secret-scanner drafts in
      the final stack order.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/72
      - https://github.com/egohygiene/egolint/issues/42
    depends_on: []
state:
  base:
    revision: dc71655bc8e1f96cfb32b2f6b340612458c46072
    ref: refs/heads/codex/m4-47-review-dec7
    verified_at: "2026-12-07T11:05:01.336962+00:00"
  candidate:
    branch: codex/m4-72-review-dec7
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-07T11:05:01.336962+00:00"
    default_branch_revision: 89b5e586d02a522289144a3f02fbf0841314541c
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Verified all old PRs merged atmain89b5e58 and header133 open/draft. Issue72 is open; this
      candidate has no PR yet. Scanner hardening is being finished separately, so it will follow the
      other independent M4 drafts.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#133
      url: https://github.com/egohygiene/egolint/pull/133
review:
  status: partial
  reviewed_at: "2026-12-07T11:05:01Z"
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

Prepare the native CSpell dictionary workflow as the second M4 review draft.

## State snapshot

At 2026-12-07T11:05:01.336962+00:00, main was `89b5e586d02a522289144a3f02fbf0841314541c` and this
issue was open. The candidate starts from `dc71655bc8e1f96cfb32b2f6b340612458c46072`; its containing
revision is intentionally null. Review references are recorded when available.

## Completed and material changes

Add the maintained Node dictionary CLI using already locked native CSpell APIs. Introduce XDG
snapshots/backups, conservative source edits and integrity-bound cleanup. Restore explicit ESM
parser mode without changing CommonJS rules, package the source closure and refresh the owned asset
inventory.

## Validation and review evidence

Root21 actual controls pass; source-qualified archive/extracted21, existing139 JS controls and
independent data-safety probes also pass. Canonical formatting and native self inspection pass;
exact-parent handoff is verified before draft publication.

## Blockers, risks, unknowns, and deferred work

No observed CSpell source-review blocker remains. Live sync and broader platforms are not inferred
from controlled fixtures; ambiguous syntax remains explicit/manual.

## Next dependency-ready work

Review header133 and this CSpell draft, then the diagram, EPUB and secret-scanner drafts in the
final stack order.

## Parallel changes and reconciliation

Header133 is the parent draft. Diagram74 and EPUB77 are complete and will stack next; scanner52
follows after its concrete Git history hardening regressions pass. All five new drafts remain for
user review; audit126 is future work.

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
