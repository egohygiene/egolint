---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-06T22:09:04Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Prepare the formatter ownership implementation as the first M3 draft for review.
  includes:
    - Versioned ownership, scoped exceptions, generated editor and staged-check projections.
    - Actual native Biome execution, bounded previews and local qualification.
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
    - .config/formatters/ownership.v1.json
    - schemas/formatter-ownership.schema.json
    - docs/formatter-ownership.md
    - integrations/contract.json
    - docs/repository-release-acceptance.md
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/53
work:
  objective: Prepare the formatter ownership implementation as the first M3 draft for review.
  success_conditions:
    - Each applicable file resolves one formatter; explicit compatibility and semantic fixes stay
      distinct.
    - Read-only checks and isolated previews preserve source, index and executable identity.
    - Applicable native package formatting executes pinned Biome or reports incomplete evidence.
    - The draft records actual local validation and remaining installation/platform boundaries.
  active_issue:
    provider: github
    id: egohygiene/egolint#53
    url: https://github.com/egohygiene/egolint/issues/53
  next:
    kind: action
    id: review-issue-53-draft
    description:
      Review this first draft before the stacked issue 51 policy extraction; issue 54 follows
      baseline acceptance.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/53
      - https://github.com/egohygiene/egolint/issues/42
    depends_on: []
state:
  base:
    revision: 31aa222490c6849286cd1801c10f6b8b075698d8
    ref: refs/heads/main
    verified_at: "2026-12-06T22:05:48Z"
  candidate:
    branch: codex/53-formatter-ownership-dec6
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-06T22:05:48Z"
    default_branch_revision: 31aa222490c6849286cd1801c10f6b8b075698d8
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Main was rechecked at the recorded revision. Issue 53 was open and only draft PR 125 was open;
      the new candidate had no PR yet. Issue 51 is a separate local branch. No merge, hosted run or
      publication is inferred.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#125
      url: https://github.com/egohygiene/egolint/pull/125
review:
  status: partial
  reviewed_at: "2026-12-06T22:09:04Z"
  reviewed_by: Codex
  evidence:
    - command:
        cargo test --locked --all-targets --all-features; strict Clippy; cargo fmt --all --check
      outcome: passed
      notes:
        302 Rust tests pass; the one ignored real-provider test was separately invoked and passed.
      observed_at: "2026-12-06T22:09:04Z"
    - command:
        EGOLINT_REQUIRE_FORMATTERS=1 python3 -m unittest discover -s tests -p 'test_*.py'; pinned
        Node suites
      outcome: passed
      notes:
        129 Python tests pass with real providers and native apply binary required, zero skips; 140
        Node controls pass.
      observed_at: "2026-12-06T22:09:04Z"
    - command: Pinned real formatter qualification and seven-mode native adoption probe
      outcome: passed
      notes:
        17 real controls cover five providers, generated consumer configs, staged filenames,
        hardlinks, stale proof and reviewed apply/rollback. Seven adoption cases use actual Biome
        and an explicit engine command double.
      observed_at: "2026-12-06T22:09:04Z"
    - command:
        Formatter policy/editor/schema checks; integration bundle; cargo package --locked
        --allow-dirty preflight
      outcome: passed
      notes:
        Owner/schema/profile/editor and deterministic bundle checks pass. Preflight crate extraction
        compiled; a later clean archive must bind its own exact head.
      observed_at: "2026-12-06T22:09:04Z"
    - command: Native exact-base continuity and pinned schema with registered formats
      outcome: passed
      notes:
        "Base31aa222 to working-tree, updated pull-request transition with actual public issue/PR
        live-evidence links: valid, zero blocking diagnostics. Expected unreleased/provisional owner
        advisories remain."
      observed_at: "2026-12-06T22:09:04Z"
  environment_limitations:
    - Local Linux evidence; no hosted Actions, Docker image build or non-Linux qualification.
    - Node/native providers are explicit prerequisites. Declared package native checks require exact
      pinned host Biome.
    - Interactive VS Code is unverified; nested mixed package editor mapping is rejected with
      workspace guidance.
    - Continuity owner inputs remain draft/proposed and unreleased, observe-only.
    - Release acceptance PR 125, issues 29/5 and future audit 126 remain independent.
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

Prepare the formatter ownership implementation as the first M3 draft for review.

## State snapshot

At 2026-12-06T22:05:48Z, main was `31aa222490c6849286cd1801c10f6b8b075698d8` and this issue was
open. The candidate starts from `31aa222490c6849286cd1801c10f6b8b075698d8`; its own containing
revision and pre-PR reference are intentionally null.

## Completed and material changes

The ownership matrix and schema own selection. The dispatcher and native formatter module enforce
actual execution and safe preview boundaries. Editor/hook projections derive from the matrix;
consumer exceptions remain explicit.

## Validation and review evidence

The recorded source suites pass. Real controls cover check/write/check parity, generated consumer
configs, unusual staged filenames, immutable preview, native digest/base/tree application and
rollback. Command-double adoption checks qualify mode plumbing, not a full engine. Native exact-base
continuity is valid with zero blocking diagnostics; expected provisional owner advisories remain.

## Blockers, risks, unknowns, and deferred work

No observed source blocker remains for draft review. Host provider installation, unsupported editor
splits, full-image/platform execution and release/adoption remain explicit boundaries.

## Next dependency-ready work

Review this first draft before the stacked issue 51 policy extraction; issue 54 follows baseline
acceptance.

## Parallel changes and reconciliation

Issue 51 is prepared on a separate branch and will stack on this candidate. Draft PR 125
independently proposes release acceptance reconciliation; preserve its evidence and resolve
overlapping continuity by current facts.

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
