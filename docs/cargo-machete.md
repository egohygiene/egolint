# Rust dependency usage review

EgoLint runs the pinned `CARGO_MACHETE` host adapter for applicable Cargo projects in the `holistic`
and `dependency-debt` profiles:

```sh
egolint validate --profile dependency-debt
egolint lint --profile holistic
egolint plan --profile dependency-debt --format json
```

`validate` runs the host adapter without starting the lint container. `lint` also runs the other
selected tools. The adapter is excluded from the default `fast` and `security` profiles;
repositories containing only Rust fixtures or vendored manifests do not become Cargo projects.
Selection covers root packages, virtual-workspace members and their repository-local path
dependencies, including applications and private crates. Workspace membership, exclusions, inherited
metadata and dependency renames are resolved from bounded declarative inputs without running Cargo.

Use `--disable-linter CARGO_MACHETE` or the corresponding `capabilities.disable` configuration entry
to skip it explicitly. Legacy `capabilities.enabled = false` skips the adapter. Manual adoption
skips automatic invocations before provider launch. A selected but unavailable provider is an
execution failure, including under Observe; an empty warning list does not establish successful
execution.

## Explicit host setup

The source-owned [provider pin](../.config/toolchain/cargo-machete.v1.json) selects version
**0.10.1**, upstream commit `431e75731b681a69a4cfdeb1315b505778bb5c70`, under the MIT license. The
initially qualified host is **Linux x86_64**, using the upstream musl archive. No other host
artifact is claimed to work.

| Artifact             |      Exact size | SHA-256                                                            |
| -------------------- | --------------: | ------------------------------------------------------------------ |
| Download archive     | 2,464,918 bytes | `785d381985140ffa172246d82089adeb7f2eb9c774d961c48f77a4494023afb5` |
| Extracted executable | 6,170,424 bytes | `f94495fdff51b1d669c286e60e768ed19df1acb9f6929a6f6b954433e375e9b5` |

Provision the reviewed artifact as a separate, explicit setup step:

```sh
task cargo:machete:install PREFIX=.cache/egolint/tools/bin
export PATH="$PWD/.cache/egolint/tools/bin:$PATH"
```

The installer reads the pin, verifies the archive size and digest, checks its executable inventory,
then verifies the executable size and digest before atomic installation. The setup command downloads
the pinned HTTPS release asset. To use an archive already obtained separately:

```sh
python3 scripts/install_cargo_machete.py \
  --prefix .cache/egolint/tools/bin \
  --archive /path/to/cargo-machete-v0.10.1-x86_64-unknown-linux-musl.tar.gz
```

Checking never invokes this installer, `cargo install`, a registry lookup, or a toolchain upgrade.
EgoLint retains its Rust 1.85.1 build toolchain. The adapter copies verified provider bytes into a
private temporary directory and checks the exact provider version before scanning.

## What a warning means

Cargo Machete estimates dependency usage from manifests and source. Its output is heuristic:
generated code, macros, feature selection and crate renames can require review. A clean result is
not a proof that every dependency is necessary or that all compiled configurations were analyzed.

Completed findings are normalized as advisory warnings with package, manifest, exact dependency key,
provider version, rule, remediation and a stable fingerprint. An unused dependency alone does not
make the quality gate fail. Review the code before removing a dependency; the adapter never edits
manifests, removes dependencies or runs an automatic fix.

Clippy continues to own Rust code analysis. Cargo Deny continues to own dependency licenses, sources
and advisory policy. Machete adds dependency-usage evidence without replacing either owner's checks.

## Reviewing an intentional exception

Native metadata may declare an exact dependency ignore, for example when build-generated code needs
a runtime crate:

```toml
[dependencies]
prost = "0.14"

[package.metadata.cargo-machete]
ignored = ["prost"]
```

Every native ignore must have one matching entry in the root `egolint.cargo-machete.json` review
file:

```json
{
  "schema_version": 1,
  "exceptions": [
    {
      "manifest": "Cargo.toml",
      "dependency": "prost",
      "reason": "Generated message implementations use the prost runtime.",
      "evidence": "README.md#generated-code",
      "reviewed_by": "Repository maintainer",
      "reviewed_at": "2026-12-07"
    }
  ]
}
```

`manifest` is repository-relative and `dependency` names the declared dependency key, including a
renamed key where applicable. Workspace-level `[workspace.metadata.cargo-machete]` ignores are
supported; their review entry names the workspace manifest containing that metadata. Duplicate,
missing, unmatched and unknown entries are rejected. Only the native `ignored` and `renamed`
metadata options are accepted; rename mappings must identify declared dependencies and portable
crate names.

A review needs a bounded reason, reviewer, evidence reference and valid `YYYY-MM-DD` review date.
Evidence may be a local regular file, optionally followed by a fragment, or an HTTPS reference.
Local file bytes are captured and bound into policy identity. The adapter checks file presence and
bytes; it does not authenticate the reviewer, validate a fragment's meaning, or fetch an HTTPS
reference. Review metadata is supplied evidence rather than independent approval. This version has
**no expiry field or automatic exception-expiry enforcement**; remove or revise obsolete exceptions
explicitly.

Review files and local evidence must stay outside the managed report boundary. Their paths are
protected before stale-output cleanup. An ignore without matching review evidence is a configuration
failure, not an accepted clean scan. Retained exceptions remain visible in the focused report.

## Execution boundaries and evidence

The shared Cargo selector captures at most 128 packages, 10,000 selected files, 4 MiB per file and
64 MiB total. It rejects escaping paths and source symlinks, excludes consumer `.cargo`
configuration, and materializes selected regular source in a disposable directory. Source
observation disables Git fsmonitor and refuses consumer clean-filter configurations; optional Git
index writes are disabled.

The pinned provider receives `--json --no-ignore --skip-target-dir`, without `--with-metadata` or
`--fix`. It receives an explicit private home and cleared environment, `CARGO_NET_OFFLINE=true` and
two Rayon workers. No Cargo metadata, build scripts, dependency resolution or builds are requested.
A shared 30-second deadline covers version detection and scanning; each capture has a 2-MiB combined
stdout/stderr limit. Original and staged input inventories and the copied executable are rechecked
before findings are accepted. Unexpected stderr, malformed or contradictory JSON, source drift,
missing providers, timeouts and provider failures keep execution incomplete and blocking.

These are host execution boundaries, not an OS network or descendant-process sandbox. The helper can
terminate the direct child. `CARGO_NET_OFFLINE` is not a general network prohibition. Qualification
traces for the authored fixtures observed only the provider executable, no Cargo invocation and no
network calls; that observation is scoped to those probes.

The focused `.reports/egolint/cargo-machete.json` records status, reason, provider exit code,
measured duration, executable digest, source digest, policy digest, inspected manifest digests,
reviewed exceptions and structured dependency observations. Normalized findings also appear in
`run.json` and `egolint.sarif`; the dependency-debt profile writes the compact `debt.json` and
`debt.md` projections. Use `egolint schema cargo-machete-report` for the version-1 focused contract.

Source bytes and provider/configuration policy have separate identities. Ordinary source or
dependency changes do not automatically invalidate a reviewed Ratchet baseline; provider or
exception-policy changes do. Heuristic warnings remain advisory, while execution failures remain
independently blocking.

## Qualification

The actual-provider controls cover used and unused dependencies, workspace inheritance, build-script
references, feature-gated references, generated-code false positives, reviewed native ignores and
renamed dependencies. They verify source preservation and the absence of generated lockfiles or
executed build-script markers. A real provider partial-error control must remain an execution
failure even when the provider exits zero. Run these controls explicitly after provisioning:

```sh
cargo test --locked --offline --test cargo_machete_pipeline -- --include-ignored
```

The [bounded host qualification receipt](../evidence/cargo-machete/qualification.v1.json) records
all eight cases, producing-executable identity, source preservation, warning/debt counts and exact
artifact sizes. The authored fixture probes measured approximately 14–24 ms for the direct provider.
The frozen native CLI probes measured 42–96 ms inside the adapter and 186–568 ms for the complete
fixture invocation; these are small synthetic measurements, not repository-wide performance
promises. The host executable adds 6,170,424 bytes when provisioned. The CLI image builder copies
the 1,406-byte policy JSON for compilation; it does not bundle this provider. No provider image
build, image-size delta or production repository runtime is established by those host measurements.
