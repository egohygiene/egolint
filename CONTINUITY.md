---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-06T22:24:04Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Prepare the reusable policy corpus as the second M3 draft stacked on formatter PR 127.
  includes:
    - Immutable source provenance, current owner inventory and reusable image exception boundary.
    - Exact single-tool selection, isolated fix tasks and a thin polyglot consumer with local proof.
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
    - docs/policy-corpus.md
    - evidence/policy-corpus/proving-ground.v1.json
    - .config/megalinter/policy-corpus.v1.json
    - .config/dogfood/consumer-exceptions.json
    - scripts/render_image_profiles.py
    - scripts/validate_policy_corpus.py
    - tasks/lint.yml
    - tests/policy_corpus_pipeline.rs
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/51
work:
  objective: Prepare the reusable policy corpus as the second M3 draft stacked on formatter PR 127.
  success_conditions:
    - Historical inputs retain exact provenance; reusable policy does not inherit source-consumer
      exceptions.
    - Single-tool and fix task interfaces retain capability, source and write safety boundaries.
    - Local native, formatter, schema, package and mode evidence stays distinct from unrun engine
      evidence.
    - The second draft preserves parent review order and the separate release acceptance draft.
  active_issue:
    provider: github
    id: egohygiene/egolint#51
    url: https://github.com/egohygiene/egolint/issues/51
  next:
    kind: action
    id: review-issue-51-draft
    description:
      Review PR 127 first, then this stacked issue 51 draft. Begin issue 54 only after the baseline
      is accepted.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/51
      - https://github.com/egohygiene/egolint/issues/42
    depends_on: []
state:
  base:
    revision: 97774faf4a37e4767901bb9dfd9a056e197f4143
    ref: refs/heads/codex/53-formatter-ownership-dec6
    verified_at: "2026-12-06T22:17:25Z"
  candidate:
    branch: codex/51-policy-corpus-dec6
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-06T22:17:25Z"
    default_branch_revision: 31aa222490c6849286cd1801c10f6b8b075698d8
    issue_state: open
    pull_request_state: not-applicable
    notes:
      "Verified through authorized GitHub API and Git refs: main 31aa222, parent branch 97774fa and
      issue 51 open. PR 127 and PR 125 were open drafts at observation. This candidate had no PR
      yet; no merge or hosted execution is inferred."
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#127
      url: https://github.com/egohygiene/egolint/pull/127
    - provider: github
      id: egohygiene/egolint#125
      url: https://github.com/egohygiene/egolint/pull/125
review:
  status: partial
  reviewed_at: "2026-12-06T22:24:04Z"
  reviewed_by: Codex
  evidence:
    - command:
        cargo fmt --all --check; cargo clippy --locked --all-targets --all-features -- -D warnings;
        cargo test --locked --all-targets --all-features
      outcome: passed
      notes:
        "Combined stack: 307 Rust tests pass. The one ignored pinned Biome provider test is
        separately invoked and passes."
      observed_at: "2026-12-06T22:24:04Z"
    - command:
        EGOLINT_REQUIRE_FORMATTERS=1 python3 -m unittest discover -s tests -p 'test_*.py'; three
        pinned Node suites
      outcome: passed
      notes:
        135 Python tests including 17 required real-provider controls pass with zero skips; all 140
        Node controls pass. Frozen Node dependencies installed without lifecycle scripts.
      observed_at: "2026-12-06T22:24:04Z"
    - command:
        validate_policy_corpus.py --check --source-repository; policy/editor/bundle checks; task
        schemas:check; configured Ruff
      outcome: passed
      notes:
        All 230 immutable source entries verify; 174 current assets and 170 classified records are
        explicit inventory, not execution claims. All 27 native schemas match; tool/profile, editor
        and integration contracts pass.
      observed_at: "2026-12-06T22:24:04Z"
    - command: Fresh seven-class formatter/native polyglot qualification; seven-mode adoption probe
      outcome: passed
      notes:
        Actual pinned providers and native validate pass on a fresh Git consumer with source/index
        content preserved. All 7 native adoption cases pass with actual Biome and an explicit engine
        command double.
      observed_at: "2026-12-06T22:24:04Z"
    - command: Pinned handoff schema/formats and native exact-parent continuity
      outcome: passed
      notes:
        "Parent 97774fa to working-tree, updated pull-request transition with verified public
        evidence: valid, zero blocking diagnostics; expected provisional owner advisories remain."
      observed_at: "2026-12-06T22:24:04Z"
  environment_limitations:
    - Local Linux evidence only; no hosted Actions, Docker image build, non-Linux or interactive VS
      Code qualification.
    - Full-image polyglot smoke is supplied but unrun; inventory and projection checks are not
      full-engine evidence.
    - Declared package formatting requires exact pinned host Biome; provider installation stays
      explicit.
    - Owner continuity inputs remain draft/proposed, unreleased and observe-only.
    - PR 125 and release/adoption issues 29/5 remain independent; audit 126 and overlap 54 are
      future work.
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

Prepare the reusable policy corpus as the second M3 draft stacked on formatter PR 127.

## State snapshot

At 2026-12-06T22:17:25Z, main was `31aa222490c6849286cd1801c10f6b8b075698d8` and this issue was
open. The candidate starts from `97774faf4a37e4767901bb9dfd9a056e197f4143`; its own containing
revision and pre-PR reference are intentionally null.

## Completed and material changes

The 230-file source ledger owns provenance. The derived inventory names owners and current bytes.
The renderer removes explicit self-consumer exceptions only in copied reusable policy. Exact
--only-linter selection and isolated fix tasks retain existing runtime authority. The polyglot
fixture materializes its Rust manifest template so Cargo archives retain the complete consumer.

## Validation and review evidence

The combined stack passes recorded source suites and actual provider controls. A fresh
seven-language fixture passes formatting and native validation without source changes. Adoption mode
proof uses an explicit engine double. Clean packaging/extracted replay is qualified separately after
the checkpoint commit.

## Blockers, risks, unknowns, and deferred work

No observed source blocker remains for draft review. Full-engine, supported-platform execution,
actual consumer rollout and release authority remain separately evidenced. Issue54 waits for
baseline acceptance.

## Next dependency-ready work

Review PR 127 first, then this stacked issue 51 draft. Begin issue 54 only after the baseline is
accepted.

## Parallel changes and reconciliation

This candidate stacks on open draft PR 127 at 97774fa. Draft PR 125 independently proposes release
acceptance reconciliation. Preserve both reviews and reconcile the checkpoint after retarget or
merge.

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
