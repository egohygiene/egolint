# Machine-readable contracts

These JSON Schemas are generated from the same Rust types used by the Egolint
CLI. They are checked in so repository templates, Relay workflows, editors, and
Observatory consumers can validate contract structure and exact versions
without compiling Egolint. Schema validation alone is not the CLI trust
boundary: path normalization, real calendar dates, text budgets, digests, and
cross-field consistency are semantic checks performed by the Rust validators.
Consumers requiring those guarantees must invoke Egolint or implement
equivalent semantic validation.

- `config.schema.json` describes `config-version = 1` TOML after TOML-to-data
  decoding.
- `profile.schema.json` describes a selected profile and its policy provenance.
- `finding.schema.json` describes a normalized tool-owned diagnostic.
- `suppression.schema.json` describes a reviewable exception with owner and
  expiry.
- `evidence.schema.json` describes a sanitized workspace-relative evidence
  reference.
- `tool-result.schema.json` describes one precise tool selection or execution
  result.
- `plan.schema.json` describes the redacted execution plan.
- `report.schema.json` describes the normalized run result.
- `debt.schema.json` describes the compact, privacy-bounded dependency-debt
  projection.
- `repository-contract.schema.json` describes the offline, immutable envelope
  used by Empathy profiles, Hygiene ecosystem context, and other source-owned
  repository requirements after TOML-to-data decoding.
- `repository-intelligence.schema.json` describes the offline semantic policy,
  exact Hygiene pins, enabled-rule profile, and incremental source coverage.
- `repository-intelligence-report.schema.json` describes normalized semantic
  validity, represented commit, coverage, diagnostics, and remediation.
- `repository-presentation.schema.json` and `repository-presentation-report.schema.json` describe
  repository-owned presentation selection and privacy-safe conformance evidence.
- `repository-continuity.schema.json` describes immutable upstream locks, applicability inputs,
  rollout, local projection paths, and reviewed exceptions.
- `repository-continuity-report.schema.json` describes explicit base/head topology, separately
  bounded evidence layers, semantic status, stable diagnostics, and remediation.

- `rust-semver-input.schema.json` describes explicit immutable release comparisons using hash-bound
  prebuilt Rust API artifacts, separate from artifact production.
- `rust-semver-report.schema.json` records provider-qualified API diagnostics, declared producer
  provenance, exact artifact hashes and unavailable/not-applicable states.

- `epubcheck-report.schema.json` records optional, explicitly selected built EPUBs,
  provider and artifact hashes, safe upstream diagnostic codes/member locations,
  execution state, and enforced offline route evidence. Export it with
  `egolint schema epubcheck-report`; see [offline EPUB validation](../docs/epubcheck.md).

Every contract version is constrained to exactly `1` in its generated schema.
The report declares whether it contains adapter-exit-only, partial, or complete
normalized detail; empty finding arrays are never presented as complete adapter
coverage unless `completeness` says `normalized`.

Regenerate and verify them with:

```sh
task schemas:write
task schemas:check
```

Schema changes are API changes. Update fixtures, documentation, and the
changelog in the same pull request.
