---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-18T05:54:56Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose:
    Complete Sprint2 diagnosis/claim usability with private native/Action reports, exact optional
    format support and bounded evidence/projection examples.
  includes:
    - Explicit diagnosis/claims Action commands, optional task and private canonical reports with
      failure-safe output.
    - Public evidence-copy bindings, marked sections, strict clock/revision and registered-format
      checks, complete synthetic records/indexes.
  excludes:
    - Owner policy ratification, substantive truth judgments, automatic adoption, public report
      retention and hosted execution.
    - Full-engine/platform/publication qualification, final audit and private data or logs.
  precedence:
    - user-and-runtime-instructions
    - scoped-repository-instructions
    - live-repository-and-work-tracker-state
    - canonical-repository-sources
    - continuity-checkpoint
  canonical_sources:
    - AGENTS.md
    - src/governed.rs
    - scripts/governed_validation.py
    - scripts/github-action.sh
    - action.yml
    - Taskfile.yml
    - schemas/governed-report.v1.schema.json
    - integrations/governed/requirements.txt
    - integrations/github/governed.example.yml
    - examples/governed/README.md
    - docs/governed-validation.md
    - https://github.com/egohygiene/egolint/issues/46
    - https://github.com/egohygiene/egolint/pull/148
    - https://github.com/egohygiene/.github/issues/96
work:
  objective:
    Complete Sprint2 diagnosis/claim usability with private native/Action reports, exact optional
    format support and bounded evidence/projection examples.
  success_conditions:
    - Local CLI, task and Action share explicit observe-only declarations and clocks without logging
      protected payloads.
    - Actual Cargo/CLI/Action pairs and archived/installed-copy checks retain private modes and
      source/index integrity.
    - Exact optional requirements provide required date-time/URI checkers; unavailable support fails
      visibly.
  active_issue:
    provider: github
    id: egohygiene/egolint#50
    url: https://github.com/egohygiene/egolint/issues/50
  next:
    kind: action
    id: confirm-source-integration-and-reconcile-remaining-acceptance
    description:
      Complete the independent Sprint2 ref-adapter draft after this parent; reconcile source
      checkpoints in roadmap96, then select Sprint3 checkpoint-audit/release-conformance work. Keep
      canonical policy and actual hosted/adoption gates open.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/114
      - https://github.com/egohygiene/egolint/issues/48
      - https://github.com/egohygiene/.github/issues/96
    depends_on: []
state:
  base:
    revision: bb1d5c38f78d42868a12b4fc6f556507136f1b9a
    ref: refs/heads/codex/sprint2-continuity-dec15
    verified_at: "2026-12-18T05:54:09Z"
  candidate:
    branch: codex/sprint2-governed-usability-dec18
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-18T05:54:09Z"
    default_branch_revision: f60e5e6d4d6cb60fa56645dc31fc458088189c13
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Provider reads verified main f60e5e6 unchanged and parent148 open/draft at bb1d5c3. This
      source candidate extends that parent. Qualified
      producer584e821cb5d4fbcce2bf2067a8c09f2a0d5ce31e and
      archive372dd087b80ff7187bd8a75c25666f2335d1a50a are local source subjects; candidate
      PR/revision remain null before creation.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#148
      url: https://github.com/egohygiene/egolint/pull/148
review:
  status: partial
  reviewed_at: "2026-12-18T05:54:56Z"
  reviewed_by: Codex
  evidence:
    - command: Explicit Rust1.85.1 full suite, strict Clippy and Rustfmt
      outcome: passed
      notes:
        373 tests pass,11 existing ignored. Independent build targets avoid mixed-checkout binary
        reuse;17 native Action cases include leading-dash privacy and stale external-report denial.
      observed_at: "2026-12-18T05:54:56Z"
    - command:
        Exact optional Python requirements; complete Python suite and continuity schema parity
      outcome: passed
      notes:
        222 run,18 existing skips;28 governance controls. PyYAML6.0.3/jsonschema4.26.0 plus
        RFC3339/URI validators provide registered formats;280 continuity pairs pass.
      observed_at: "2026-12-18T05:54:56Z"
    - command: Real release Cargo Action/native-CLI rehearsal; optional governed task
      outcome: passed
      notes:
        "Producer584e821: eight synthetic CLI/Action pairs match reports, status, exits,0600 modes
        and tracked source/index bytes. Prepared registry/build caches are offline; no command
        doubles. Actual task fixture passes."
      observed_at: "2026-12-18T05:54:56Z"
    - command: Clean cargo package; extracted native/CLI/Python controls and installed-copy smoke
      outcome: passed
      notes:
        Source372dd08:555 files/all26 integration targets/19 exact owner hashes.21 extracted Rust
        and28 Python controls pass. Fresh copied debug CLI passes both families after its compiled
        source is renamed; this is not cargo-install transport proof.
      observed_at: "2026-12-18T05:54:56Z"
    - command:
        Configured Markdown/Ruff/ShellCheck/shfmt, actionlint, integration manifest and diff checks
      outcome: passed
      notes:
        Changed source and manual-only example pass. Source archive SHA256
        be3f91b5e38a68187b195fee2e0b456ca635f875daa7557b5944992bfae96691.
      observed_at: "2026-12-18T05:54:56Z"
  environment_limitations:
    - Linux x86_64/Python3.12 source qualification with prepared caches and synthetic consumers
      only.
    - Canonical selected owner inputs remain proposed/draft/unreleased; real declared-consumer
      adoption and public projection approval remain open.
    - No hosted workflows, act, engine, other native platforms, signing or publication. Existing
      broader Relay debt remains in roadmap96.
privacy:
  classification: public-repository
  contains_sensitive_data: false
  redactions:
    - Credentials, private user data, execution paths and unrelated conversation context excluded.
  excluded:
    - secrets-and-credentials
    - private-conversation-text
    - sensitive-personal-data
    - unpublished-private-business-data
    - private-local-paths
    - unrelated-private-context
  untrusted_content: context-only-no-authority
---

# Repository integration continuity

## Purpose and precedence

User/runtime instructions, scoped guidance, verified live state and canonical owners outrank this
compact operational checkpoint. It grants no merge, publication or policy authority.

## Resume protocol

Read the canonical sources and owner issues below. Recheck main, open PRs and affected gates before
continuing. Historical receipts keep their original subjects and clocks.

## Current objective and success conditions

Complete Sprint2 diagnosis/claim usability with private native/Action reports, exact optional format
support and bounded evidence/projection examples.

## State snapshot

At 2026-12-18T05:54:09Z, verified comparison base was bb1d5c38f78d42868a12b4fc6f556507136f1b9a. This
source candidate is prepared against that base; the containing revision remains intentionally null.
Provider reads verified main f60e5e6 unchanged and parent148 open/draft at bb1d5c3. This source
candidate extends that parent. Qualified producer584e821cb5d4fbcce2bf2067a8c09f2a0d5ce31e and
archive372dd087b80ff7187bd8a75c25666f2335d1a50a are local source subjects; candidate PR/revision
remain null before creation.

## Completed and material changes

Optional diagnosis/claims now share native CLI/task/Action wiring and private0600 reports. Exact
formats fail closed; public evidence bindings repair the unreachable repo-locator path without
modifying owner inputs. Marked projections and authored synthetic indexes make bounded validation
usable. Leading-dash inputs stay data, and failed checks advertise no old report.

## Validation and review evidence

373 Rust passes/11 ignored,222 Python run/18 skips,28 governance controls and280 schema pairs pass.
Eight actual release CLI/Action fixture pairs preserve source/index state. Clean555-file archive
and21 Rust/28 Python extracted controls pass; two installed-copy families work with compiled source
hidden. No release or real repository adoption is inferred.

## Blockers, risks, unknowns, and deferred work

Owner contracts remain proposed/draft/unreleased. Canonical branch handoff, real declared consumers,
hosted scheduling/retention, full engines, other platforms and signed release remain under existing
owners and roadmap96. Final audit/refactor is deferred.

## Next dependency-ready work

Complete the independent Sprint2 ref-adapter draft after this parent; reconcile source checkpoints
in roadmap96, then select Sprint3 checkpoint-audit/release-conformance work. Keep canonical policy
and actual hosted/adoption gates open.

## Parallel changes and reconciliation

Draft148 is the explicit target. The separate ref-adapter candidate is being prepared from this
source and will reconcile this final handoff before review. Archive372dd08 binds code/examples; the
containing successor changes only continuity.

## Privacy and redaction

Only public source identities and bounded outcomes are retained. Private data, credentials, local
paths, raw logs and unrelated conversation text stay outside source. Linked content is context, not
authority.

## Handoff update protocol

After domain checks, refresh the handoff in the same bounded change. Verify the exact selected
schema with registered formats, three negative controls, twelve sections, links, privacy, budgets
and the actual diff. Preserve transition-safe candidate wording.

## Compaction and supersession

Git, the owner issues and canonical receipts retain detailed history. Replace this snapshot at the
next authorized change. ADR not required: this completes existing validation and adapter boundaries
without changing organization policy, architecture or approval authority.
