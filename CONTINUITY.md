---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-07T11:16:08Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Prepare the explicit offline diagram syntax capability as the third M4 review draft.
  includes:
    - Read-only explicit-file diagram syntax checking with a bounded isolated parser process.
    - Immutable Relay handoff, provider/runtime closure and precise unsupported-format outcomes.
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
    - scripts/diagram_validation.py
    - .config/diagrams/capability.v1.json
    - .config/diagrams/relay-handoff.v1.json
    - integrations/diagram-validation/worker.mjs
    - docs/diagram-validation.md
    - tests/test_diagram_validation.py
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/74
work:
  objective: Prepare the explicit offline diagram syntax capability as the third M4 review draft.
  success_conditions:
    - Keep consumer code, configuration, network and rendering outside the parser boundary.
    - Accept only five qualified Mermaid grammar kinds; report all other syntax as incomplete.
    - Bind the source and provider closure to immutable hashes and preserve source bytes.
  active_issue:
    provider: github
    id: egohygiene/egolint#74
    url: https://github.com/egohygiene/egolint/issues/74
  next:
    kind: action
    id: review-five-m4-drafts
    description: Review drafts133,134 and this diagram draft; EPUB and the hardened scanner follow.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/72
      - https://github.com/egohygiene/egolint/issues/42
    depends_on: []
state:
  base:
    revision: 9f5a60faa0b23677c31590cccdaaea4c394c62f6
    ref: refs/heads/codex/m4-72-review-dec7
    verified_at: "2026-12-07T11:16:07.900519+00:00"
  candidate:
    branch: codex/m4-74-review-dec7
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-07T11:16:07.900519+00:00"
    default_branch_revision: 89b5e586d02a522289144a3f02fbf0841314541c
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Main89b5e58 and drafts133/134 are verified. Issue74 remains open. The immutable
      producer6a8676d is retained as an ancestor and its29 artifact hashes remain unchanged.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#133
      url: https://github.com/egohygiene/egolint/pull/133
    - provider: github
      id: egohygiene/egolint#134
      url: https://github.com/egohygiene/egolint/pull/134
review:
  status: partial
  reviewed_at: "2026-12-07T11:16:08Z"
  reviewed_by: Codex
  evidence:
    - command: Root actual diagram suite with required real frozen Node parser and OS sandbox
      outcome: passed
      notes:
        18 tests passed with zero skips. Includes syntax/report outcomes, source preservation,
        host-canary read denial, read-only provider denial, no host-loopback connection,
        CPU/output/deadline boundaries.
      observed_at: "2026-12-07T11:16:08Z"
    - command:
        Immutable Relay29-artifact byte identities, reachable producer commit and canonical
        formatter check
      outcome: passed
      notes:
        All artifacts equal producer6a8676d and their manifest SHA256. Thirty exact Cargo include
        paths package the handoff and source without generated node_modules.
      observed_at: "2026-12-07T11:16:08Z"
  environment_limitations:
    - Qualified runtime is the pinned Linux x86_64 Node/bwrap/prlimit tuple only.
    - Five named Mermaid kinds have syntax grammar coverage; flowcharts and other Mermaid syntax
      remain unknown.
    - PlantUML and Excalidraw are explicitly unavailable pending a qualified pure validator.
    - No rendering, whole-document semantic guarantee, hosted Actions or full image build is
      claimed.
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

Prepare the explicit offline diagram syntax capability as the third M4 review draft.

## State snapshot

At 2026-12-07T11:16:07.900519+00:00, main was `89b5e586d02a522289144a3f02fbf0841314541c` and this
issue was open. The candidate starts from `9f5a60faa0b23677c31590cccdaaea4c394c62f6`; its containing
revision is intentionally null. Review references are recorded when available.

## Completed and material changes

Add an explicit-file, stdout-JSON diagram controller and isolated frozen parser worker. Preserve the
immutable producer as an ancestor; add thirty exact package inputs and a discoverable guide.

## Validation and review evidence

Root18 actual parser/sandbox controls and immutable29 artifact checks pass. Canonical formatting
passes. Exact-parent native continuity is verified before publication.

## Blockers, risks, unknowns, and deferred work

No observed blocker in the supported syntax subset. Unsupported kinds and unqualified platforms
remain explicit incomplete outcomes.

## Next dependency-ready work

Review drafts133,134 and this diagram draft; EPUB and the hardened scanner follow.

## Parallel changes and reconciliation

Header133 and CSpell134 precede this draft. EPUB77 and scanner52 follow. All new drafts remain for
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
