---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/egolint
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: "2026-12-15T05:27:07Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose:
    Hand off Sprint1 native CLI, direct Action and shared workflow alignment with minimal adoption
    examples and actual source installation.
  includes:
    - Closed early profile selection and privacy-safe preflight errors; common explicit adoption
      controls.
    - Minimal image-free native caller/config, matching final source pins, packaged examples and
      actual local CLI/Action/Git-install proof.
  excludes:
    - No new governance policy or default activation, platform promotion, full-engine/browser
      execution or fleet rollout.
    - No hosted/manual workflow dispatch, signed release, publication or private-machine migration.
  precedence:
    - user-and-runtime-instructions
    - scoped-repository-instructions
    - live-repository-and-work-tracker-state
    - canonical-repository-sources
    - continuity-checkpoint
  canonical_sources:
    - AGENTS.md
    - CONTRIBUTING.md
    - action.yml
    - scripts/github-action.sh
    - docs/quickstart.md
    - docs/shared-workflow.md
    - integrations/contract.json
    - integrations/github/native.example.yml
    - examples/egolint.native.toml
    - https://github.com/egohygiene/relay/pull/224
    - https://github.com/egohygiene/.github/issues/96
work:
  objective:
    Hand off Sprint1 native CLI, direct Action and shared workflow alignment with minimal adoption
    examples and actual source installation.
  success_conditions:
    - CLI/direct/shared controls preserve findings and failure categories while enabling a minimal
      native first run.
    - Actual Git installation and eight no-double CLI/Action pairs preserve source/index bytes.
    - Clean package/bundle include the starter and controller inputs; extracted controls and current
      local checks pass.
  active_issue:
    provider: github
    id: egohygiene/egolint#126
    url: https://github.com/egohygiene/egolint/issues/126
  next:
    kind: action
    id: confirm-source-integration-and-reconcile-remaining-acceptance
    description:
      Review145 then146 then this Sprint1 source and Relay224; select the existing
      governed-validator Sprint2 next. Reconcile hosted/controller and other platform acceptance in
      roadmap96.
    readiness: ready
    references:
      - https://github.com/egohygiene/egolint/pull/146
      - https://github.com/egohygiene/relay/pull/224
      - https://github.com/egohygiene/egolint/issues/126
      - https://github.com/egohygiene/.github/issues/96
    depends_on: []
state:
  base:
    revision: c97c5a49b2b0ec9f782df90eff85e3e77e6c0b2a
    ref: refs/heads/codex/sprint10-egolint-dec13
    verified_at: "2026-12-15T05:27:07Z"
  candidate:
    branch: codex/sprint1-egolint-entrypoints-dec15
    revision: null
    pull_request: null
    handoff_state: ready-for-review
  live:
    status: verified
    observed_at: "2026-12-15T05:27:07Z"
    default_branch_revision: 7b4bb57f42c27eefcb9842f46bcba025ecd38a49
    issue_state: open
    pull_request_state: not-applicable
    notes:
      Provider reads verified main7b4bb57f and parent146 headc97c5a4 unchanged;145/146 and Relay224
      are open drafts. This local source candidate extends146. Its final
      producer5c0f8e8914c8ce1ee0cf37e66fdf9d2f85ee4d77 is pushed; no new EgoLint PR exists at this
      preparation point.
  parallel_changes:
    - provider: github
      id: egohygiene/egolint#145
      url: https://github.com/egohygiene/egolint/pull/145
    - provider: github
      id: egohygiene/egolint#146
      url: https://github.com/egohygiene/egolint/pull/146
    - provider: github
      id: egohygiene/relay#224
      url: https://github.com/egohygiene/relay/pull/224
review:
  status: partial
  reviewed_at: "2026-12-15T05:27:07Z"
  reviewed_by: Codex
  evidence:
    - command: Explicit Rust1.85.1 strict Clippy, formatting and full suite
      outcome: passed
      notes:
        367 pass;11 existing ignored. Twelve real native Action/CLI controls include
        malformed-choice redaction and mode/source/report parity.
      observed_at: "2026-12-15T05:27:07Z"
    - command: Complete Python suite, manual workflow preflight and affected static checks
      outcome: passed
      notes:
        212 run;18 existing skips. Eight manual controls; actionlint, Ruff,
        ShellCheck/shfmt,124-tool policy and inert fast plan pass.
      observed_at: "2026-12-15T05:27:07Z"
    - command: Actual final-source release Action rehearsal and documented cargo install --git/--rev
      outcome: passed
      notes:
        "Final5c0f8e8: eight CLI/Action pairs preserve tracked bytes/modes/index. Actual
        fresh-prefix Git install passes observe/enforce; trusted registry caches reused. Linux
        x86_64 only."
      observed_at: "2026-12-15T05:27:07Z"
    - command: Clean crate and deterministic integration bundle; extracted native/manual controllers
      outcome: passed
      notes:
        Source5f05382781a938f5538542d0d32f5fd5f17b4bdd;546files/all26targets,36-member
        repeat-identical bundle;20 extracted controls pass. Crate SHA256
        5c5de8cde5044f02ff301a7bc9e9d58bfda2588e876eef65629baba61bcae5c3.
      observed_at: "2026-12-15T05:27:07Z"
  environment_limitations:
    - Shared required hosted scheduling/controller fixture and artifact upload are unrun; no manual
      dispatch.
    - Relay224 retains baseline41 failure/error cases and seven metadata diagnostics; full Relay
      suite is not green.
    - Cold registry acquisition, full engines/act, browser, Mac/Windows/ARM and signed/released
      adoption remain separate.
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

Hand off Sprint1 native CLI, direct Action and shared workflow alignment with minimal adoption
examples and actual source installation.

## State snapshot

At 2026-12-15T05:27:07Z, verified comparison base was c97c5a49b2b0ec9f782df90eff85e3e77e6c0b2a. This
source candidate is prepared against that base; the containing revision remains intentionally null.
Provider reads verified main7b4bb57f and parent146 headc97c5a4 unchanged;145/146 and Relay224 are
open drafts. This local source candidate extends146. Its final
producer5c0f8e8914c8ce1ee0cf37e66fdf9d2f85ee4d77 is pushed; no new EgoLint PR exists at this
preparation point.

## Completed and material changes

Added native starter/caller, aligned observe/config/date controls and local/direct/shared pins.
Rejected unsupported profiles before build and omitted raw choice values from preflight logs.
Relay224 preserves stable internal4 and excludes its fallback from retention. Original145/146 and
initial source receipts remain distinct.

## Validation and review evidence

Rust1.85.1:367 passes/11 ignored; Python212 run/18 skips. Actual final-source eight no-double pairs
and Git installation pass. Crate546files/all26targets, deterministic36-member bundle and20 extracted
controls pass. Selected schema/formats, three negative controls, privacy and budgets pass; native
continuity checked separately before push.

## Blockers, risks, unknowns, and deferred work

Hosted native/controller/retention fixtures remain unrun; Relay baseline failures are preserved.
Full engine/act, other platforms, policy-owner/release and actual published-consumer acceptance stay
with126/5 and roadmap96. Final comprehensive audit/refactor is deferred.

## Next dependency-ready work

Review145 then146 then this Sprint1 source and Relay224; select the existing governed-validator
Sprint2 next. Reconcile hosted/controller and other platform acceptance in roadmap96.

## Parallel changes and reconciliation

Known prerequisite drafts145/146 remain open. Relay224 selects final producer5c0f8e8 through
source6edbf36215d57e6da9399b3dda42d6479831f258. This candidate changes no existing historical
evidence or approval. Archive5f05382 binds the runtime/example inputs; the containing successor
changes only this handoff.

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
next authorized change. ADR not required: this aligns existing native entrypoints, immutable
producer selection and documented exit categories without changing policy or write authority.
