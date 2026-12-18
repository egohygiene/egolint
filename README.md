<p>
  <img
    src="assets/identity/repository-presentation/assets/banner-dark-1600.svg"
    alt="EgoLint repository banner with source lines passing through an inspection lens and check"
    width="100%"
  />
</p>

# EgoLint

Portable, policy-driven lint orchestration for repositories and CI.

<p>
  <a href="evidence/repository-presentation.json">
    <img
      src="assets/identity/repository-presentation/assets/hygienic-partial.svg"
      alt="Hygienic repository presentation profile: partial; open the linked evidence"
    />
  </a>
</p>

> [!IMPORTANT] Egolint is an early alpha. The CLI is source-buildable, but no Cargo package, GitHub
> release, or GHCR image is claimed to be published yet. Interfaces and policy defaults may change
> before the first stable release.

Egolint separates orchestration from the lint engine:

- The Rust CLI resolves layered configuration, produces inspectable execution plans, and launches a
  hardened Docker or Podman host process as direct argv without host-shell interpolation.
- `ghcr.io/egohygiene/egolint` is the planned lightweight CLI image. It is useful for `plan`,
  `schema`, and configuration inspection; it does not contain a container runtime or require access
  to a Docker socket.
- `ghcr.io/egohygiene/egolint-full` is the planned lint-engine image. It extends MegaLinter and
  embeds the fast, holistic, security, and dependency-debt Ego Hygiene policies plus conditional
  capabilities such as JSONSkooma. The native CLI launches this image and intentionally preserves
  MegaLinter's entrypoint.

## Current alpha surface

| Command                | Purpose                                                                                                  |
| ---------------------- | -------------------------------------------------------------------------------------------------------- |
| `egolint lint`         | Run linters with the repository mounted read-only.                                                       |
| `egolint fix`          | Generate a bounded patch in an isolated copy; never edit the source worktree.                            |
| `egolint apply-fix`    | Apply and stage one reviewed patch only when its SHA-256, base commit, and expected post-tree all match. |
| `egolint gitignore`    | Validate pinned layered ignore content and isolated Git behavior; report unknown evidence explicitly.    |
| `egolint validate`     | Run native portability, repository-contract, continuity, and semantic checks without a container.        |
| `egolint plan`         | Print the redacted container invocation without running it.                                              |
| `egolint capabilities` | Inspect the compiled versioned capability registry without running tools.                                |
| `egolint baseline`     | Create a new reviewed debt baseline from a completed, clean-source run.                                  |
| `egolint doctor`       | Validate configuration and runtime readiness.                                                            |
| `egolint explain`      | Show effective configuration and ordered sources.                                                        |
| `egolint schema`       | Emit a checked-in machine contract as JSON Schema.                                                       |

Adaptive plans explain availability, applicability and selection for the pinned tool catalog.
[Progressive enforcement](docs/enforcement.md) supports manual, observe, reviewed-baseline ratchet
and enforce modes without hiding execution errors. The optional
[ast-grep adapter](docs/ast-grep-evaluation.md) adds advisory structural checks through
`egolint validate --ast-grep`. See [capability selection](docs/adaptive-capabilities.md) for
migration and the explicit legacy selection switch.

Applicable Cargo projects also receive pinned, advisory
[dependency-usage review](docs/cargo-machete.md) in `holistic` and `dependency-debt`, with
normalized findings and reviewed dependency exceptions.

`check` remains an alias for `lint`, and `config explain` remains available for compatibility with
the first alpha surface.

The `fast` profile gives short changed-file MegaLinter feedback while native portability and
repository-policy checks still inspect the complete repository. `holistic` performs the broader
scheduled, manual, and trusted-branch inspection. `security` focuses secret, static-analysis, and
infrastructure checks. `dependency-debt` focuses vulnerability and inventory evidence. All four
selections are versioned in the policy catalog.

Successful lint runs write normalized `.reports/egolint/run.json` and
`.reports/egolint/egolint.sarif`. Repository continuity, Repository Intelligence, and
repository-presentation validation also write focused privacy-safe JSON reports under
`.reports/egolint/`. They include represented source or comparison evidence, rule IDs, locations,
and remediation without copying continuity prose. Dependency-debt runs write compact JSON and
Markdown debt summaries; raw MegaLinter reports remain private adapter artifacts.

## Try it in your repository

Follow the [local and manually triggered Action quickstart](docs/quickstart.md). The first native
check uses fast/observe and needs no Docker, published image or repository configuration. The
[minimal manual workflow](integrations/github/native.example.yml) uses the same native command; the
optional [native starter](examples/egolint.native.toml) records repository defaults. A separate
explicit source-engine trial runs MegaLinter.

For a thin reusable caller with explicit adoption modes, use the
[shared Relay workflow guide](docs/shared-workflow.md). Its manual default observes native findings
without changing source or retaining reports unless selected. Both produce canonical reports without
changing consumer source.

For explicitly declared diagnosis records and evidence-backed documentation, use the optional
[governed validation guide](docs/governed-validation.md). Local CLI and Action commands share the
same observe-only checks, explicit evaluation clock and private reports. The
[synthetic examples](examples/governed/README.md) show a complete declaration and tracked index.

## Try it from source

Rust 1.85 or newer is required.

```sh
cargo build --locked
cargo run --locked -- plan --workspace "." --profile "fast"
cargo run --locked -- schema config
cargo run --locked -- schema repository-contract
cargo run --locked -- schema repository-intelligence
cargo run --locked -- schema repository-intelligence-report
cargo run --locked -- schema repository-presentation
cargo run --locked -- schema repository-presentation-report
cargo run --locked -- schema repository-continuity
cargo run --locked -- schema repository-continuity-report
cargo run --locked -- explain --format "json"
cargo run --locked -- validate --repository-contract \
  "tests/fixtures/contracts/empathy-universal-v1.toml"
```

The focused [repository continuity validator](docs/repository-continuity.md) accepts explicit local
base/head evidence, emits a dedicated report, and never writes checkpoint prose or fetches mutable
provider state.

Build the two images locally:

```sh
docker build --file "Dockerfile" --tag "egolint:local" "."
docker build --file "Dockerfile.full" --tag "egolint-full:local" "."

docker run --rm "egolint:local" schema config
cargo run --locked -- lint \
  --workspace "." \
  --image "egolint-full:local" \
  --profile "fast" \
  --pull-policy "never"
```

The second command runs the native CLI, which launches the local full image. Do not mount a host
Docker socket into the lightweight CLI image. An in-container local MegaLinter adapter is a future
capability, not part of this alpha.

The focused [gitignore validator](docs/repository-gitignore.md) consumes an explicit pinned Empathy
composition and uses Git without reading ordinary file payloads or starting a container. It reports
content, nested-policy, tracked-file, and effective-behavior evidence separately.

## Dogfood the complete architecture

Egolint is also its own reference consumer. With Docker, Node.js, pnpm, Rust, and Task available,
provision the pinned host adapter, then run:

```sh
task cargo:machete:install PREFIX=.cache/egolint/tools/bin
export PATH="$PWD/.cache/egolint/tools/bin:$PATH"
task dogfood
```

That single developer entrypoint exercises the public `egolint validate` CLI, Egolint's JavaScript
dependency-architecture and package-quality adapters, then the public `egolint lint` CLI using a
full policy image built from the current checkout. The lint image uses `pull-policy = "never"` and
`network = "none"`, so the proof cannot silently fall back to a previously published image or
networked lint execution.

The same task runs in the read-only `Dogfood` GitHub Actions workflow and emits normalized evidence
under `.reports/egolint`. See [dogfooding](docs/dogfooding.md) for the exact proof boundary and
exception policy.

## Configuration

Copy [`examples/egolint.toml`](examples/egolint.toml) into a repository and run:

```sh
egolint explain
egolint plan --format "json"
```

Configuration is deterministic and explainable. Later sources override earlier ones: compiled
defaults, user config, repository config, local config, explicit config, `EGOLINT_*` environment
variables, and CLI options. User and local files are skipped when `CI` is truthy. See
[configuration](docs/configuration.md) for the exact rules.

## Documentation

- [Architecture](docs/architecture.md)
- [Canonical policy corpus and thin consumer migration](docs/policy-corpus.md)
- [Proposed commit/PR-title CLI, Commitlint and Commitizen adapters](docs/change-history.md)
- [Identity Brand Kit](docs/identity.md)
- [Configuration](docs/configuration.md)
- [Canonical formatter ownership and editor parity](docs/formatter-ownership.md)
- [Sourced shell entrypoints and executable-mode review](docs/shell-entrypoint-roles.md)
- [Dogfooding and self-consumer proof](docs/dogfooding.md)
- [Adaptive JSONSkooma capability](docs/json-skooma-evaluation.md)
- [Pinned Rust dependency-usage review](docs/cargo-machete.md)
- [Governed copyright and SPDX header workflow](docs/header-workflows.md)
- [Explicit offline diagram syntax validation](docs/diagram-validation.md)
- [Secret detection, private evidence and Gitleaks migration](docs/secret-scanning.md)
- [Versioned consumer integrations](integrations/README.md)
- [Machine-readable contracts](docs/contracts.md)
- [Canonical issue-title validation and formatting](docs/issue-titles.md)
- [Repository Intelligence validation](docs/repository-intelligence.md)
- [Repository presentation validation](docs/repository-presentation.md)
- [Containers and image boundaries](docs/containers.md)
- [Security model](docs/security.md)
- [Release design](docs/releasing.md)
- [Current-v1 release acceptance and consumer handoff](docs/repository-release-acceptance.md)
- [Explicit Rust API SemVer comparisons](docs/rust-semver.md)
- [Audit and safely clean custom CSpell dictionaries](docs/cspell-dicts.md)
- [Offline built EPUB validation with pinned EPUBCheck](docs/epubcheck.md)
- [Migration from Empathy](docs/migration-from-empathy.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)
- [Changelog](CHANGELOG.md)

## License boundary

Egolint's Rust code and first-party policy are licensed under the [MIT License](LICENSE). The full
image extends and contains MegaLinter, which is licensed under AGPL-3.0-only, and also contains
third-party linters under their own licenses. Building or distributing the full image does not
relicense those components as MIT. See [NOTICE](NOTICE) and [containers](docs/containers.md).

Optional local source adapters cover [diagnosis/claim drift](docs/governed-validation.md),
[candidate branch/ref observations](docs/branch-ref.md) and
[declared managed web quality runs](docs/web-runtime.md). Each guide states its explicit activation
and remaining owner/runtime qualification.
