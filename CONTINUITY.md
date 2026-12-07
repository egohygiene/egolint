---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-07T01:31:28Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Prepare pinned advisory Rust dependency-usage coverage as the third review draft.
  includes:
    - Bounded Cargo selection and host capture, exact reviewed exceptions, normalized native/debt
      evidence.
    - Explicit pin-driven setup, future Dogfood prerequisites and generated-inventory formatter
      ownership.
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
    - src/cargo_machete.rs
    - src/cargo_projects.rs
    - src/host_tools.rs
    - .config/toolchain/cargo-machete.v1.json
    - docs/cargo-machete.md
    - tests/cargo_machete_pipeline.rs
    - tests/cargo_source_pipeline.rs
    - evidence/cargo-machete/qualification.v1.json
    - https://github.com/egohygiene/egolint/issues/42
    - https://github.com/egohygiene/egolint/issues/38
work:
  objective: Prepare pinned advisory Rust dependency-usage coverage as the third review draft.
  success_conditions:
    - Select Cargo projects only in holistic/dependency-debt; keep heuristic findings advisory.
    - Require exact reviewed ignores and preserve sources, lockfiles and process boundaries.
    - Keep incomplete providers/output blocking and preserve separate Clippy/cargo-deny ownership.
    - Provide reproducible source assets, fixture replay and explicit host/image limits.
  active_issue:
    provider: github
    id: egohygiene/egolint#38
    url: https://github.com/egohygiene/egolint/issues/38
  next:
    kind: action
    id: review-issue-38-draft
    description:
      Review drafts129 and130, then this adapter draft and the pending SemVer adapter draft; merge
      only after maintainer review.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/issues/38
      - https://github.com/egohygiene/egolint/issues/42
    depends_on: []
state:
  base:
    revision: fbbf62513070396e07c625104cd8f8d2f653c50e
    ref: refs/heads/codex/124-shell-roles-dec7
    verified_at: "2026-12-07T01:29:00Z"
  candidate:
    branch: codex/38-cargo-machete-review-dec7
    revision: null
    pull_request:
      provider: github
      id: egohygiene/egolint#131
      url: https://github.com/egohygiene/egolint/pull/131
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-07T01:29:00Z"
    default_branch_revision: cf63700f9e56a014237d1fc5c5bb8688633fbac4
    issue_state: open
    pull_request_state: draft
    notes:
      Verified main cf63700, open issue38 and drafts129/130/131. PR131 was observed at3460284 before
      this lifecycle correction; no merge occurred. PR125 remains separate.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#129
      url: https://github.com/egohygiene/egolint/pull/129
    - provider: github
      id: egohygiene/egolint#130
      url: https://github.com/egohygiene/egolint/pull/130
    - provider: github
      id: egohygiene/egolint#125
      url: https://github.com/egohygiene/egolint/pull/125
review:
  status: partial
  reviewed_at: "2026-12-07T01:31:28Z"
  reviewed_by: Codex
  evidence:
    - command:
        Rust1.85.1 formatting/strict all-target Clippy; 18 source/provider/Git/Bash controls with
        ignored provider tests included
      outcome: passed
      notes:
        Fresh18 pass, including actual Machete plus an explicit engine command double preserving
        JSON/SARIF/log/hash references, host-only lint initialization and hook/filter/index
        preservation. Earlier24 existing integrations and10 focused/common units also passed.
      observed_at: "2026-12-07T01:31:28Z"
    - command:
        Clean317-file crate compile/extracted18 controls; earlier eight Python setup/corpus
        controls, real setup, formatting, corpus and28 native schemas
      outcome: passed
      notes:
        Crate source81d39cd66778f487c0e44567d1623c01d640000f is clean and retains fixture assets.
        Earlier byte-layout checks preserve JSON values and historical f6 receipt attribution; no
        image execution is inferred.
      observed_at: "2026-12-07T01:31:28Z"
    - command: Pinned handoff schema/formats and fresh exact-parent native continuity
      outcome: passed
      notes:
        Twelve sections and size limits verified; provisional owner-policy advisories remain
        visible.
      observed_at: "2026-12-07T01:31:28Z"
  environment_limitations:
    - The engine evidence-preservation control uses an explicit command double; it is not a
      MegaLinter engine qualification.
    - Only Linux x86_64 host0.10.1 is qualified; no OS network/descendant sandbox is claimed.
    - Native-only debt evidence remains partial when engine scanners have not executed.
    - Host byte costs and fixture timings are measured; image-size delta/full-image execution remain
      unmeasured under issue5.
    - No hosted Actions, non-Linux, signing, publication or fleet adoption qualification.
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

Prepare pinned advisory Rust dependency-usage coverage as the third review draft.

## State snapshot

At 2026-12-07T01:29:00Z, main was `cf63700f9e56a014237d1fc5c5bb8688633fbac4` and this issue was
open. The candidate starts from `fbbf62513070396e07c625104cd8f8d2f653c50e`; its containing revision
is intentionally null. Review references are recorded when available.

## Completed and material changes

Add advisory Machete host coverage with bounded declarative Cargo selection, copied verified
provider/source inputs, exact reviewed exceptions, truthful failure normalization and explicit
setup. Reuse hardened Git inspection and avoid clean filters or optional index writes. Keep existing
formatter/corpus owners consistent. Initialize the report boundary before engine/host execution;
provider publication validates without clearing fresh engine reports or logs.

## Validation and review evidence

Fresh18 source/provider controls and strict Rust checks pass; the clean317-file crate compiles and
replays18 controls from extraction. Earlier Python/schema/formatting checks remain attributed. Fresh
exact-parent continuity is verified before updating the draft.

## Blockers, risks, unknowns, and deferred work

No observed source blocker remains for draft review. Execution checkpoint3 retains an unmeasured
image-cost portion; actual full-engine/platform/release qualification stays under issue5.

## Next dependency-ready work

Review drafts129 and130, then this adapter draft and the pending SemVer adapter draft; merge only
after maintainer review.

## Parallel changes and reconciliation

This draft stacks on research130 and audit129. The SemVer adapter consumes the same frozen
source/process ports and will stack next. Release-acceptance125 remains separate.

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
