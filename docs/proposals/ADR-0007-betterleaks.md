---
schema: egohygiene.architecture-decision/v1
id: ADR-0007
title: Adapt Betterleaks as the canonical offline token detector
status: proposed
date: "2026-12-07"
decision_scope: repository
visibility: public
owners: [egohygiene/egolint]
issue: https://github.com/egohygiene/egolint/issues/52
pull_request: null
related: []
supersedes: []
superseded_by: []
affected_repositories: [egohygiene/egolint]
affected_contracts: []
implementation_status: implemented
evidence:
  - type: issue
    url: https://github.com/egohygiene/egolint/issues/52
    description: Authorized comparison, offline ownership and secret-safe evidence scope.
  - type: implementation
    url: https://github.com/betterleaks/betterleaks/blob/82b306a9d338121a6fd087002a94e5c7ab685355/config/betterleaks.toml
    description: Immutable upstream detector source used by the owned projection.
exceptions: []
approval: null
---

# ADR-0007: Adapt Betterleaks as the canonical offline token detector

## Context

The existing MegaLinter v10.0.0 policy already selected Betterleaks but extended a mutable built-in
rule catalog. Redaction flags did not remove sensitive Git metadata, and other enabled scanners
overlapped token detection. Actual authored comparisons establish those concrete gaps; they do not
rank scanner recall or prove the absence of secrets. The selected Hygiene policy is v1.2.0 at
`a05b14f8b9e2772124f879f818e09a911e996ad8`; Aether's authoring skill remains draft. This prospective
proposal preserves the inline historical ADRs in `DECISIONS.md`. Canonical governance migration
remains separate work under #60.

## Decision

Propose **ADAPT**: retain Betterleaks 1.7.3 as the single default offline token detector, with a
complete pinned rule snapshot, an explicit source-scope projection and a bounded privacy adapter.
Keep Secretlint and TruffleHog optional for distinct file-context or specialized discovery.
Working-tree and explicit available-history observations are detection evidence. Live verification
is forbidden by this integration and requires a separately authorized workflow. No machine result
supplies human acceptance of this ADR.

## Alternatives considered and rejected

- Retain Gitleaks: v10 removed its provider; the comparison default also excluded the authored
  lockfile. It remains a documented migration reference, not the selected replacement.
- Use Betterleaks directly with `--redact`: the removed-history control retained a sensitive commit
  message in raw machine metadata. Whitelist projection is required.
- Run all three modern scanners by default: the authored token cases overlap, while Secretlint JSON
  and TruffleHog JSON retain source/values. No distinct default ownership justifies duplicate gates.
- Enable credential verification by default: it changes network and disclosure authority. The
  authorized offline task does not grant it.
- Defer all Betterleaks use: it is already in the source policy. Fixing the demonstrated boundary is
  preferable to retaining unpinned rules and raw metadata.

## Consequences and tradeoffs

Owned detector bytes stop silent upstream drift. Keeping authored lockfiles and tests in scope can
surface additional review work. Expr/context/rarity filtering still trades noise against missed
findings. The privacy adapter adds a versioned protocol boundary and rejects unsupported output or
invocations instead of inventing clean evidence. Optional providers remain private, and their
licenses/binaries remain part of the inherited image. Source/host qualification does not establish
full-image portability, execution, size delta or publication readiness.

## Implementation and evidence links

See [the scope and migration guide](../secret-scanning.md),
[actual comparison](../../evidence/secret-scanners/comparison.v1.json),
[provider/rule pins](../../.config/security/betterleaks/provider.v1.json),
[privacy adapter](../../.config/security/betterleaks/adapter.py), and the focused Python/native
secret-scanner controls. Exact source commits and artifact sizes/digests are recorded in the pins.
No approval URL or unrun hosted/image evidence is supplied.

The [2026-12-07 Git-boundary follow-up](../../evidence/secret-scanners/git-boundary.v1.json) adds
actual signature-verifier and promisor-fetch regressions. The wrapper disables signature display and
requires demonstrated no-lazy-fetch support before Git scans. Unsupported Git remains an explicit
execution failure; no image upgrade or expanded verification authority is inferred.

The reviewed public-source classification is limited to four exact rule/path/full-byte identities:
the Bedrock rule in `.config/security/betterleaks/.betterleaks.toml` and
`.config/security/betterleaks/upstream.v1.7.3.toml`, plus `generic-api-key` in `.secrets.baseline`
and `integrations/diagram-validation/provider-inventory.json`. The provider manifest pins complete
file digests. Directory identity must agree before and after scanning; Git identity is the matched
commit blob. Mutation, relocation or another rule restores findings. These are explicit public
metadata observations, not broad path/rule exemptions or evidence of secret absence. The
[tracked-source receipt](../../evidence/secret-scanners/tracked-source.v1.json) distinguishes the
original 25-finding probe from the corrected scan without changing the diagram artifacts.

## Replacement or exit strategy

Disable the selected capability and replace it with a reviewed immutable provider/policy tuple.
Replay the positive, placeholder, false-positive, history, redaction, no-network and failure
controls. Preserve existing legacy configuration as explicit migration evidence; do not silently
re-enable mutable built-in rules or import native ignore lists.

## Follow-up work

Maintainer disposition remains pending. #60 owns canonical ADR/governance migration; image/release
qualification and downstream adoption retain their existing roadmap gates. A future authorized
verification workflow must define disclosure, network, freshness and normalized validity evidence
before any provider may contact credential APIs.
