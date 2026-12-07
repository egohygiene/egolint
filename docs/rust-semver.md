# Rust API release comparisons

`egolint validate --profile holistic --cargo-semver-checks evidence/comparison.json` opts into the
pinned `CARGO_SEMVER_CHECKS` host adapter. `lint` and `plan` accept the same input. This complements
the repository-release declaration checks: those check release-source consistency; this adapter
compares a public Rust API against an explicitly selected previous release. Neither authorizes
publication.

Holistic Cargo runs also select [Cargo Machete](cargo-machete.md), which has its own explicit setup
step. Add `--disable-linter CARGO_MACHETE` when explicitly omitting dependency-usage analysis; the
other selected checks retain their normal behavior.

The adapter is excluded from the default fast profile. It selects only for local,
`workflow_dispatch`, or release invocation, with a selected Cargo project and an explicit comparison
input. Scheduled, push, and pull-request invocations skip it. `plan --format json` exposes the
skip/selection reason; selection does not mean a comparison passed. Manual adoption skips automatic
invocations before provider launch. Capabilities must be enabled. No workflow is added or remotely
executed.

## Provider and artifact contract

The initial provider is `cargo-semver-checks 0.52.0`, source commit
`7b38a16f0c5d5b51d2bf1f8b0e84d57359bd78f5`, Apache-2.0 OR MIT. Provision it separately; linting
never downloads, installs, fetches a baseline, or builds a consumer crate. The supported host is
Linux x86_64, using the upstream musl binary:

- Archive SHA-256: `4fc67b86b97db25d0bb8b0b0b90210cdf59289c19af5b2ab75e1f6b6c2afc771`.
- Extracted executable SHA-256: `6509a03f829c824bf45d7528944159c95585aed2fa6c5f484c7509c1ab429a66`.
- [Official release](https://github.com/obi1kenobi/cargo-semver-checks/releases/tag/v0.52.0).

The executable must already be a regular, nonsymlink `cargo-semver-checks` in PATH. Its bytes and
exact version are checked, then a private copy is executed with `--baseline-rustdoc`,
`--current-rustdoc`, `--color never`, and `-vv`. This version has no JSON-output flag. The
version-specific adapter checks its verbose framing, rule results and embedded diagnostic JSON,
mapping upstream exits 0 and 100 to completed comparisons; 101 and unknown/malformed/incomplete
output are failures. Raw provider output is not included in public reports.

EgoLint still builds on Rust 1.85.1. The upstream provider source requires Rust 1.93, independently
of EgoLint. The initially qualified artifact tuple is **Rust 1.97.1 commit
8bab26f4f68e0e26f0bb7960be334d5b520ea452, rustdoc JSON format 57, x86_64-unknown-linux-gnu target**.
Different or mismatched toolchains/formats/targets are unavailable; a matching SHA alone does not
make arbitrary rustdoc formats compatible. Both artifacts must declare the same sorted, unique
feature set. Rustdoc JSON identifies package version, library name and target; it does not attest
which source/compiler/features produced it.

Prepare artifacts in a separate, explicitly authorized build step. General Cargo rustdoc generation
may run build scripts and proc-macros; `--offline` only limits Cargo resolution and is not an OS
network sandbox. This adapter consumes prebuilt JSON and supplies no project roots to the provider.
It copies verified artifacts to a private temporary directory and clears the child environment. The
shared process helper enforces a 120-second total deadline and 2-MiB combined output budget, and
kills the direct child on failure; it is not a descendant or OS sandbox. Fixture qualification
traced only the provider executable and no network calls; that observation is scoped to those
qualified comparisons.

## Selecting the exact comparison

Generate the descriptor and artifacts under an ignored `evidence/` directory **after selecting a
clean committed current source**. Committing a descriptor that contains its own current commit would
create a self-reference. The descriptor and artifacts must remain regular, bounded files within the
repository, outside Git and report boundaries. Symlinks, mutable branch/tag names, registry defaults
and automatic baseline selection are rejected.

```json
{
  "schema_version": 1,
  "comparisons": [
    {
      "package": "example-library",
      "manifest": "Cargo.toml",
      "first_release": false,
      "current": {
        "package": "example-library",
        "version": "1.0.1",
        "source_commit": "FULL_CURRENT_COMMIT",
        "rustdoc": "evidence/current.json",
        "sha256": "SHA256_OF_CURRENT_JSON",
        "rustc": "1.97.1",
        "rustc_commit": "8bab26f4f68e0e26f0bb7960be334d5b520ea452",
        "target": "x86_64-unknown-linux-gnu",
        "features": [],
        "format_version": 57
      },
      "baseline": {
        "package": "example-library",
        "version": "1.0.0",
        "source_commit": "FULL_PREVIOUS_RELEASE_COMMIT",
        "rustdoc": "evidence/baseline.json",
        "sha256": "SHA256_OF_BASELINE_JSON",
        "rustc": "1.97.1",
        "rustc_commit": "8bab26f4f68e0e26f0bb7960be334d5b520ea452",
        "target": "x86_64-unknown-linux-gnu",
        "features": [],
        "format_version": 57
      }
    }
  ]
}
```

Replace placeholders with full lowercase hexadecimal commits (40 or 64 digits) and SHA-256 hashes
(64 digits). The adapter verifies current commit/clean source against the plan, current manifest
version, artifact hashes and JSON metadata, then rechecks consumed source/input bytes and Git
identity before publication. It supports explicit `[lib].name`, virtual workspaces and inherited
package metadata through the shared Cargo selector. All selected publishable Rust libraries need a
comparison or an explicit first-release declaration. `publish = false`, inherited false, empty
publish registries, binary-only crates and libraries without a Rust library API are not applicable.
A registry allowlist is publishable.

A first release uses `"first_release": true, "current": null, "baseline": null`; it is an explicit
not-applicable result, never inferred from absent evidence. Missing baseline/current artifacts,
renamed package identity, prereleases, nonincreasing versions, unsupported provider/toolchain,
metadata/hash mismatches and provider failures are explicit unavailable states. They keep execution
partial and blocking, including under Observe. Stable version increases are derived from artifact
versions; the adapter does not expose an override that could waive a required bump. Private/binary
packages do not require provider installation.

`rust-semver-input` and `rust-semver-report` schema commands describe the closed version-1 input and
focused evidence report. Inputs are bounded to 32 comparisons, 256 KiB for the descriptor, 16 MiB
per rustdoc artifact and 64 MiB of consumed artifact bytes per run, with at most 10,000 normalized
diagnostics per comparison.

## Evidence and adoption

`.reports/egolint/rust-semver.json` records exact provider/source pins, artifact hashes, declared
source/compiler/features, package/API/lint identities, required bumps and safe source spans. The
bump names preserve the provider’s SemVer change levels, including its documented Cargo conventions
for 0.x releases. `producer_attestation` explicitly remains unverified; matching a declared source
commit is not proof that the producer built that JSON from the source. Removed-function spans refer
to the baseline. Other rule spans retain an explicit unspecified-side marker until their
provider-side semantics are qualified. Normalized findings have no invented current-source location;
JSON/SARIF link to the hash-bound typed report.

Ratchet policy binds the provider, selected baseline, package scope and comparison
compiler/target/features. Candidate source, artifact bytes and candidate version are comparison
evidence, so ordinary API changes do not invalidate the policy identity. Fingerprints bind manifest,
package, exact rule and API; existing debt stays comparable and new API violations remain new debt.
Changing the selected baseline invalidates an old debt baseline. Execution failures cannot be waived
by adoption.

Run ordinary controls with `cargo test --locked --offline --lib cargo_semver` and
`cargo test --locked --offline --test rust_semver_pipeline`. After separately provisioning the exact
provider, run the ignored real-provider controls with
`cargo test --locked --offline --test rust_semver_pipeline -- --ignored`.
[Fixture reproduction](../tests/fixtures/rust-semver/README.md) documents the explicit Rust1.97.1
generator and the distinction between bootstrap generation and artifact-only runtime checks.
