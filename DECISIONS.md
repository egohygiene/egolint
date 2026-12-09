---
schema: aether.architecture-document/v1
id: egolint-decisions
title: Egolint Decisions
kind: architecture-document
version: 0.1.0
status: provisional
owners:
  - egohygiene
created: 2026-08-19
updated: 2026-09-19
governed_by:
  - architecture-decisions
depends_on:
  - egolint-principles
  - egolint-epistemology
  - egolint-foundations
  - egolint-system
  - egolint-architecture
related:
  - egolint-purpose
  - egolint-vision
  - egolint-pillars
  - egolint-manifesto
supersedes: []
---

# Egolint Decisions

## Purpose

This document preserves significant accepted architectural choices and their rationale. Issues
coordinate work, proposals explore alternatives, and this file records decisions that constrain
future implementation.

## Governance

Do not rewrite historical context to fit current understanding. Amend a record for corrections that
do not change meaning; supersede it with a new record when the decision changes materially.

## Index

- ADR-0001: Wrap rather than fork specialized linters
- ADR-0002: Keep holistic and universal profiles distinct
- ADR-0003: Aggregate reports under a stable repository-owned location
- ADR-0004: Validate ignore semantics through a focused metadata-only command
- ADR-0005: Package JSONSkooma as an adaptive Ruby schema capability
- ADR-0006: Retain REUSE for governed file headers (proposed)

## ADR-0001: Wrap rather than fork specialized linters

- **Status:** Accepted as the current architectural direction
- **Date:** 2026-08-19
- **Context:** Repository evidence and ecosystem ownership require an explicit durable boundary.
- **Decision:** Wrap rather than fork specialized linters.
- **Consequences:** The choice improves ownership and predictability while requiring maintained
  contracts, validation, and migration discipline.
- **Reconsider when:** New evidence shows that the boundary prevents standalone usefulness, safety,
  portability, or maintainability.

## ADR-0002: Keep holistic and universal profiles distinct

- **Status:** Accepted as the current architectural direction
- **Date:** 2026-08-19
- **Context:** Repository evidence and ecosystem ownership require an explicit durable boundary.
- **Decision:** Keep holistic and universal profiles distinct.
- **Consequences:** The choice improves ownership and predictability while requiring maintained
  contracts, validation, and migration discipline.
- **Reconsider when:** New evidence shows that the boundary prevents standalone usefulness, safety,
  portability, or maintainability.

## ADR-0003: Aggregate reports under a stable repository-owned location

- **Status:** Accepted as the current architectural direction
- **Date:** 2026-08-19
- **Context:** Repository evidence and ecosystem ownership require an explicit durable boundary.
- **Decision:** Aggregate reports under a stable repository-owned location.
- **Consequences:** The choice improves ownership and predictability while requiring maintained
  contracts, validation, and migration discipline.
- **Reconsider when:** New evidence shows that the boundary prevents standalone usefulness, safety,
  portability, or maintainability.

## ADR-0004: Validate ignore semantics through a focused metadata-only command

- **Status:** Accepted through issue #61 and PR #62.
- **Date:** 2026-09-19
- **Context:** Required-file checks cannot prove that nested ignore policies protect local state
  while keeping intended source visible. General native inventory reads ordinary file payloads,
  which is outside this capability's authorized evidence boundary.
- **Decision:** Add `egolint gitignore` with pinned Empathy inputs, exact composition validation,
  bounded policy/path inventory, isolated actual Git matching, and separate tracked-file checks.
  Reuse normalized reports and findings. Keep unavailable evidence and exact reviewed exceptions
  explicit. Do not fetch sources, generate policy, or change the consumer during validation.
- **Consequences:** Callers supply a reviewed source export, composition, selection, and date. Git
  is required; finite probes and supported topology limit coverage. The general `validate` and
  lint-engine paths do not implicitly enable this capability. Future Relay adapters invoke the
  focused command after acceptance; source reconciliation remains Empathy #92.
- **Reconsider when:** The native inventory gains an equivalent metadata-only boundary or a new
  accepted composition version needs a separately reviewed adapter.

## ADR-0005: Package JSONSkooma as an adaptive Ruby schema capability

- **Status:** Proposed in issue #14; accepted only with maintainer review/merge.
- **Date:** 2026-09-19
- **Context:** JSON Schema is widely used across the fleet, but no current repository declares a
  Ruby-local schema-validation contract. Current absence is not an adoption veto: EgoLint is an
  adaptive quality distribution that should make safe capabilities available before a repository
  evolves to need them. JSONSkooma is maintained and extensible but has no first-party CLI, so
  EgoLint must own the bounded adapter and evidence contract.
- **Decision:** Package JSONSkooma as a conditional `egolint-full` capability. Keep canonical
  schemas language-neutral and retain V8R for catalog-oriented validation. Activate JSONSkooma only
  from precise Ruby-plus-mapping evidence or an explicit `enabled` override. Emit a visible skip
  before Ruby starts for non-Ruby, mapping-absent, or disabled repositories. Install the exact gem
  graph from content-addressed archives and forbid network and non-fragment reference resolution.
- **Consequences:** The full image gains a bounded Ruby adapter and six pinned gem archives; the
  lightweight image does not. EgoLint owns selection, configuration, timeout, path, redaction,
  diagnostics, and maintenance. Fixtures prove valid, invalid, non-Ruby, schema-absent, enabled, and
  disabled behavior. Global MegaLinter hooks remain forbidden; issue #35 owns automatic selection
  through the general versioned capability registry and normalized execution plan.
- **Evidence:** See [the JSONSkooma capability evaluation](docs/json-skooma-evaluation.md).
- **Reconsider when:** JSONSkooma drops required drafts, the packaging/runtime budget is exceeded,
  or a language-neutral validator can prove equivalent Ruby application-parity behavior.

## ADR-0006: Retain REUSE for governed file headers

- **Status:** Proposed in issue #47; rejection/adaptation disposition awaits maintainer review.
- **Date:** 2026-12-07
- **Context:** REUSE already owns source-file license/copyright compliance and the existing
  Addlicense hook is check-only. A second header writer would need to reconcile explicit legal
  claims, generated and third-party boundaries, historical owners, sidecars and recoverable writes.
- **Decision:** Propose **rejecting Copywrite as an additional runtime adapter**. Retain REUSE 6.2.0
  checks and explicit-owner/year/license annotation only through a disposable, reviewed preview.
  Preserve the existing Addlicense presence check. Do not infer ownership or year ranges from Git,
  organization identity, contributor attestations or formatting. Add no consumer mutation command,
  install hook, container layer, native validator or new normalized-report contract.
- **Alternatives:** The pinned Copywrite 0.25.3 actual-provider probe supports read-only `--plan`,
  but its default write inserted IBM Corp. and Git/current-year values into synthetic source.
  Configuring explicit values is possible; integrating its separate HCL/year/notice engine has no
  demonstrated advantage over existing REUSE metadata and sidecars. A new native validator or
  purpose-built writer would duplicate parser/policy ownership. Manual handling remains necessary
  for ambiguous rights, imported notices and unsupported syntax.
- **Consequences:** Repositories select their actual rights/header policy; this record does not
  impose a fleet copyright holder or license. Explicit side metadata preserves binary, CRLF and
  imported bytes. Writes need an exact file selection, rights evidence, preview and separate review;
  rollback uses the reviewed reverse patch and captured file modes. A clean header check proves no
  legal conclusion. DCO, SPDX, provenance and formatting retain their separate owners.
- **Evidence:** [Evaluation and operating guide](docs/header-workflows.md),
  [exact provider pins](evidence/header-workflows/providers.v1.json),
  [actual-provider receipt](evidence/header-workflows/qualification.v1.json), and
  [replay utility](scripts/qualify_header_workflows.py). Linux x86_64 actual execution covers
  source, sidecars, multiowner/history, unusual names, hostile selection and explicit recovery;
  macOS/Windows execution, hosted CI and fleet adoption remain unqualified.
- **Reconsider when:** A reviewed repository demonstrates a concrete non-duplicative header gap, and
  a new proposal can preserve canonical rights inputs, source metadata, bounded previews and
  explicit application without Git/clock ownership inference.

## Open decisions

- Release and compatibility policy for the first stable version.
- Exact self-hosted, managed, and organization-integrated deployment boundaries.
- Which target systems must exist before the architecture status may become active.

## Evidence and uncertainty

- **Observed:** The repository README establishes the intended boundary as a universal linting
  platform and extensible MegaLinter wrapper for consistent repository quality; significant
  implementation remains incomplete.
- **Decided for this draft:** The repository owns the bounded concern described here and
  participates through versioned contracts.
- **Proposed:** Target systems and later roadmap phases remain proposals until accepted and
  implemented.
- **Open question:** Which parts of this draft should become active in the first independently
  versioned release?

## Identifier format migration (2026-10-18)

The maintainer selected four-digit numbering in
[Hygiene #73](https://github.com/egohygiene/hygiene/issues/73). This padding-only migration changes
current labels and anchors; logical numbers, decision content, dates and disposition remain
unchanged. Git retains prior versions. New canonical records use `ADR-NNNN` under Hygiene policy
v1.2.0.

| Previous ID | Current ID | Record                                                                                                  |
| ----------- | ---------- | ------------------------------------------------------------------------------------------------------- |
| `ADR-001`   | `ADR-0001` | [DECISIONS.md](DECISIONS.md#adr-0001-wrap-rather-than-fork-specialized-linters)                         |
| `ADR-002`   | `ADR-0002` | [DECISIONS.md](DECISIONS.md#adr-0002-keep-holistic-and-universal-profiles-distinct)                     |
| `ADR-003`   | `ADR-0003` | [DECISIONS.md](DECISIONS.md#adr-0003-aggregate-reports-under-a-stable-repository-owned-location)        |
| `ADR-004`   | `ADR-0004` | [DECISIONS.md](DECISIONS.md#adr-0004-validate-ignore-semantics-through-a-focused-metadata-only-command) |
| `ADR-005`   | `ADR-0005` | [DECISIONS.md](DECISIONS.md#adr-0005-package-jsonskooma-as-an-adaptive-ruby-schema-capability)          |
