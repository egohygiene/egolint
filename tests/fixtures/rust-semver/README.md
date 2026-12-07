<!-- Copyright 2026 Ego Hygiene -->
<!-- SPDX-License-Identifier: MIT -->

# Authored Rust SemVer fixtures

These dependency-free synthetic crates exercise the pinned provider using
prebuilt rustdoc JSON. The adapter never invokes this generator, rustdoc, Cargo,
build scripts, dependency installation, or a registry. A caller's JSON receipt
binds supplied evidence; it does not prove that a third party generated honest
JSON from its claimed source.

Each `Cargo.toml.fixture` and `lib.rs.fixture` becomes `Cargo.toml` and
`src/lib.rs` in an isolated generation directory. Committed `rustdoc.json` files
are the exact compiler output, without JSON rewriting. `qualification.json`
records their source, manifest, and JSON hashes. Source spans are `src/lib.rs`.
The stable generic sysroot also avoids embedding the author's checkout path in
`external_crates.path`; `--remap-path-prefix` alone does not remap that field.

| Current case against baseline 1.0.0 | Version | Provider exit | Meaning |
| --- | --- | --- | --- |
| nonbreaking | 1.0.1 | 0 | Both existing functions remain; one function is added. |
| breaking | 1.0.1 | 100 | `removed` is missing. |
| worsened | 1.0.1 | 100 | Both `removed` and `retained` are missing. |
| major | 2.0.0 | 0 | Removal is permitted by the declared major release. |
| prerelease | 1.1.0-beta.1 | 100 | Prerelease naming does not excuse the removal. |

`breaking` and `worsened` distinguish an existing API finding from additional
debt for ratchet tests. Exit 0 means the declared release passes the provider;
it does not mean the API is unchanged. The receipt's trace summaries describe
observed scratch probes; raw host traces are not distributed with these files.

Verify all recorded fixture hashes without a compiler or any writes:

```sh
python3 scripts/qualify_rust_semver_fixtures.py
```

To reproduce, provision Rust **1.97.1** separately on Linux x86_64. Both `rustc`
and `rustdoc` must report commit
`8bab26f4f68e0e26f0bb7960be334d5b520ea452`, host
`x86_64-unknown-linux-gnu`. This produces rustdoc format **57**. The script
validates the tuple before generation and never downloads or installs tools.

```sh
python3 scripts/qualify_rust_semver_fixtures.py \
  --generate --allow-bootstrap \
  --toolchain-root /path/to/rust-1.97.1-x86_64-unknown-linux-gnu \
  --output-directory /tmp/egolint-semver-regenerated
```

The explicit opt-in enables `RUSTC_BOOTSTRAP=1` only for these trusted fixture
generation processes. It permits rustdoc's unstable JSON output flag on the
pinned stable compiler. The script validates or creates the generic symlink
`/tmp/egolint-qualified-rust-1.97.1`, refusing a different existing target. It
requires a new output directory outside the fixture tree, compares every
generated JSON hash before publishing outputs, and preserves committed files.
No existing output directory is overwritten. Other hosts and compiler commits
require separate qualification; they are not silently accepted.

The provider is
[`cargo-semver-checks` 0.52.0](https://github.com/obi1kenobi/cargo-semver-checks/commit/7b38a16f0c5d5b51d2bf1f8b0e84d57359bd78f5),
licensed `Apache-2.0 OR MIT`. Its official Linux x86_64 musl archive and extracted
executable have distinct identities:

- Archive SHA-256: `4fc67b86b97db25d0bb8b0b0b90210cdf59289c19af5b2ab75e1f6b6c2afc771`.
- Executable SHA-256: `6509a03f829c824bf45d7528944159c95585aed2fa6c5f484c7509c1ab429a66`.

The provider has no `--output-format json` flag. The pinned adapter consumes
the diagnostic values embedded in `--color never -vv` output; retained stdout
samples show the actual protocol. Exit statuses are 0 for a completed passing
check, 100 for deny-level SemVer findings, and 101 when checking cannot
complete. CLI argument errors can use another status. A malformed JSON input
can trigger the upstream local crash-report hook; it does not upload a report.
Provider source compilation requires Rust 1.93, while prebuilt JSON checking
does not invoke a compiler. This development fixture toolchain does not change
EgoLint's own Rust 1.85.1 baseline.
