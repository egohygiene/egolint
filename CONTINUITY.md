---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-11-30T07:26:39Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose:
    Reject literal-only Markdown anatomy and malformed offline evidence references in native Repository
    Intelligence validation.
  includes:
    - Shared source-range Markdown structure for canonical ADR anatomy/index and roadmap comments/headings/fields/checklists.
    - Offline HTTP authority and canonical GitHub identity/number/commit grammar across native evidence
      and exception rules.
    - Paired actual-CLI real/literal and valid/malformed controls, exact source locations, historical compatibility
      and independent human authority.
  excludes:
    - Human ratification, historical ADR migration, policy pin or authority changes, destination lookup,
      hosted qualification, release and consumer adoption.
  precedence:
    - user-and-runtime-instructions
    - scoped-repository-instructions
    - live-repository-and-work-tracker-state
    - canonical-repository-sources
    - continuity-checkpoint
  canonical_sources:
    - AGENTS.md
    - src/rules/repository_intelligence.rs
    - src/rules/intelligence_markdown.rs
    - src/rules/intelligence_references.rs
    - tests/adr_policy_owner_pipeline.rs
    - docs/repository-intelligence.md
    - .config/rules/repository-intelligence.v1.toml
    - https://github.com/egohygiene/egolint/issues/92
    - https://github.com/egohygiene/egolint/issues/42
work:
  objective:
    Reject literal-only Markdown anatomy and malformed offline evidence references in native
    Repository Intelligence validation.
  success_conditions:
    - Fenced/indented/inline/escaped examples cannot satisfy anatomy or create index/roadmap nodes, duplicates
      or edges.
    - Real headings preserve exact required identity/levels/order; diagnostics retain original source locations.
    - Supported HTTP/GitHub references pass and malformed authority/identity/targets fail without fetching
      or copying URL payloads.
    - Existing owner/historical fixtures and independent lifecycle/approval checks remain valid; consumer
      tracked source remains unchanged.
  active_issue:
    provider: github
    id: egohygiene/egolint#92
    url: https://github.com/egohygiene/egolint/issues/92
  next:
    kind: action
    id: review-adr-markdown-reference-92
    description:
      Review this bounded92 candidate and independent preview PR120 under roadmap42; reconcile
      the shared continuity snapshot before merging the second candidate.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/92
      - https://github.com/egohygiene/egolint/pull/120
      - https://github.com/egohygiene/egolint/issues/42
    depends_on: []
state:
  base:
    revision: dcd4fc2e91c72e7bdafc002f2e5e55ab7e58478e
    ref: refs/heads/main
    verified_at: "2026-11-30T07:26:39Z"
  candidate:
    branch: fix/adr-markdown-references-92-20261130
    revision: null
    pull_request:
      provider: github
      id: egohygiene/egolint#121
      url: https://github.com/egohygiene/egolint/pull/121
    handoff_state: review-reference-recorded
  live:
    status: verified
    observed_at: "2026-11-30T07:26:39Z"
    default_branch_revision: dcd4fc2e91c72e7bdafc002f2e5e55ab7e58478e
    issue_state: open
    pull_request_state: open
    notes:
      Verified maindcd4fc2e, issue92 open, draftPR121 atc6cef814 and parallel draftPR120 atcb9a077c
      before this followup. Candidate and future combined state are unmerged; selected source tests do
      not imply release, approval or adoption.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#120
      url: https://github.com/egohygiene/egolint/pull/120
review:
  status: partial
  reviewed_at: "2026-11-30T07:26:39Z"
  reviewed_by: Codex
  evidence:
    - command:
        cargo fmt --all --check; cargo clippy --locked --all-targets --all-features -- -D warnings;
        cargo test --locked --all-targets --all-features
      outcome: passed
      observed_at: "2026-11-30T07:11:24Z"
      notes:
        "Pinned Rust1.85.1: formatting, warnings-as-errors and292 tests across20 suites pass, zero
        failures/ignored. Includes13 actual-CLI ADR/roadmap/reference groups and existing historical/owner
        fixtures."
    - command:
        Actual native CLI baseline-to-repaired grammar controls with unchanged-main intelligence
        source attribution
      outcome: passed
      observed_at: "2026-11-30T07:11:24Z"
      notes:
        Seven former false passes are valid/exit0 with the byte-identical main intelligence module
        in the independent preview candidate, then invalid/exit1 after grammar repair. The baseline executable
        includes unrelated preview fixes and is not claimed as pure-main or a release. Consumer tracked
        bytes are preserved.
    - command: Review of recorded independent source findings; documentation formatting and whitespace inspection
      outcome: passed
      observed_at: "2026-11-30T07:14:37Z"
      notes:
        Independent source snapshot at 2026-11-30T07:06:09.693411+00:00 found no actionable concern.
        Current guide formatting/whitespace pass. Later bounded URI/location and fixture changes retain
        current native-test attribution; historical audits and pinned owner contracts are unchanged.
    - command: Pinned vendored continuity schema/formats and native exact-main observe comparison
      outcome: limited
      observed_at: "2026-11-30T07:13:26.343071+00:00"
      notes:
        Pinned schema/formats, twelve sections/budgets and native semantic/exact-main comparison pass
        with only the expected proposed/unreleased continuity-input observe warning. Parallel PR120 is recorded;
        the native comparison qualifies this individual candidate, not the future combined state.
    - command:
        Trailing-blank YAML exact-location regression; final Rust checks and known-PR continuity
        refresh
      outcome: limited
      observed_at: "2026-11-30T07:26:39Z"
      notes:
        New source-line edge reproduced60 versus61, then normal/trailing-blank header controls pass.
        Final fmt/strict Clippy and292 tests across20 suites pass. Earlier evidence clocks remain unchanged.
        Native/schema handoff checks retain only the expected unreleased-owner observe limit; future combined
        PR120/121 state is separate.
  environment_limitations:
    - Native local Linux proof only; macOS/Windows and hosted workflows were not qualified.
    - No destination network fetch, human approval, policy activation, historical ADR backfill, release
      or consumer adoption occurred.
    - Pinned continuity owner inputs remain proposed/unreleased and observe-only.
    - Independent source review is bounded to its recorded snapshot; final fixture/source deltas retain
      actual test attribution.
privacy:
  classification: public-repository
  contains_sensitive_data: false
  redactions:
    - Private execution context, credentials, raw logs and private filesystem details omitted.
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

Repair native ADR/roadmap Markdown recognition and reference grammar under issue92. Runtime/user
instructions, scoped guidance, verified live state and canonical owners outrank this checkpoint.

## Resume protocol

Read AGENTS, issue92 including former93, roadmap42, native intelligence sources and guide. Refresh
main and PR state before review. Prior97 source is already merged; its old handoff is superseded.

## Current objective and success conditions

Literal examples cannot satisfy live anatomy or create graph/index records. Real source retains
exact headings, locations and supported references, including trailing-blank YAML headers.

## State snapshot

Base main is dcd4fc2e91c72e7bdafc002f2e5e55ab7e58478e. Issue92 is open; this candidate is unmerged.
Its containing revision stays null; draftPR121 and independent preview PR120 are open.

## Completed and material changes

intelligence_markdown.rs uses pinned parser ranges without rendering, masking literals while
preserving offsets. repository_intelligence.rs consumes that structure and corrects body-line
attribution. intelligence_references.rs owns shared bounded offline HTTP/GitHub grammar. Existing
contract pins, rule IDs, report version and human lifecycle authority remain unchanged.

## Validation and review evidence

All292 Rust tests across20 suites pass with fmt and strict all-target Clippy. Thirteen actual-CLI
groups prove real/literal and valid/malformed pairs, exact locations, source preservation and human
checks. Seven attributed baseline false passes now fail correctly; this is source evidence, not a release.

## Blockers, risks, unknowns, and deferred work

No bounded source blocker observed. Hosted/non-Linux qualification, destination reachability,
human ratification, historical migration, release and consumer adoption remain separate. The
Markdown dependency is pinned with rendering disabled; selected ASCII URI grammar is documented.

## Next dependency-ready work

Review this candidate and preview PR120 under roadmap42. Before the second merge, reconcile
CONTINUITY.md to actual combined source and checks. Existing release/policy gates remain intact.

## Parallel changes and reconciliation

PR120 changes disjoint preview source; both candidates refresh the same root checkpoint.
Product code has no stacking requirement. Reconcile checkpoint facts semantically instead of
concatenating snapshots; never infer merge or approval from candidate wording.

## Privacy and redaction

Public source and synthetic fixtures only. Private context, local paths, credentials and raw logs
are excluded. Malformed-link diagnostics omit URL payloads; structure never authenticates approval.

## Handoff update protocol

After domain checks, verify current target/provider evidence, compare pinned schema/formats and
native exact-base continuity. Preserve proof clocks and limitations before PR presentation.

## Compaction and supersession

Keep twelve sections below240 lines and16,384 bytes. Canonical sources and Git retain history.
