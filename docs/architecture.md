# Architecture

Egolint is an adapter around a versioned lint-engine image, not a reimplementation of every linter.

```mermaid
flowchart LR
  U[Developer or CI] --> C[Native egolint CLI]
  C --> R[Configuration resolver]
  R --> N[Native portability, contract, continuity, and semantic rules]
  R --> P[Redacted execution plan]
  P --> D[Docker or Podman]
  D --> F[egolint-full]
  F --> M[MegaLinter entrypoint]
  M --> L[Bundled linters]
  M --> A[Private adapter reports]
  A --> Z[Defensive normalizer]
  N --> O[Versioned run JSON and canonical SARIF]
  Z --> O
  O --> B[Compact dependency-debt projection]
```

## Product boundaries

### Native binary and lightweight image

The Rust binary owns command parsing, deterministic config layering, validation, runtime selection,
native portability, repository-contract, continuity, and semantic evaluation, safe argv
construction, defensive adapter normalization, suppression evaluation, plan/schema/report contracts,
and report bookkeeping. Continuity validation separates document structure, declared freshness,
locally available Git evidence, and externally supplied live-state evidence; it neither authors the
checkpoint nor fetches missing refs. The lightweight `egolint` image contains only this binary and
its runtime libraries.

The alpha `lint` command delegates engine execution to Docker or Podman. The lightweight image
therefore supports introspection commands but is not a self-contained lint engine. It deliberately
has no Docker CLI and should not be given a host container socket.

### Full image

`egolint-full` extends the pinned MegaLinter release, copies policy to `/opt/egolint`, and inherits
MegaLinter's entrypoint. The native CLI selects an embedded profile through `MEGALINTER_CONFIG` and
mounts the target repository at `/tmp/lint`.

This design keeps the CLI independent from MegaLinter implementation details. A future local adapter
may allow the CLI binary inside the full image to invoke the engine directly, but that capability
does not exist in this alpha.

## Extension seams

- Repository TOML chooses runtime behavior, may add non-secret environment, and may persist a
  validated `megalinter-config` path.
- `--megalinter-config` overrides that path for one invocation.
- `--enable-linter` and `--disable-linter` alter canonical MegaLinter IDs for a single run.
- New engines should implement a typed adapter behind the execution-plan boundary instead of adding
  shell fragments or engine-specific flags to every command.

Host external programs are invoked as an executable plus argv. User data is never interpolated into
a host shell command. The full image deliberately inherits MegaLinter's internal Bash entrypoint for
its trusted engine policy.

## Adaptive Ruby schema capability

The full image contains a content-addressed JSONSkooma adapter for Ruby-local application parity.
Its Python selector inspects only bounded project markers and `.egolint/json-skooma.json`; when
invoked, it emits an explicit `not_applicable` report without starting Ruby unless the capability
applies. An applicable run then uses the pinned Ruby adapter with no shell interpolation, network
access, or runtime installation.

The adapter is exposed through the complementary-tool contract and as an executable in
`egolint-full`. It is not attached to MegaLinter's global command hooks: repository policy forbids
those hooks because they can obscure engine results.
[PR #112](https://github.com/egohygiene/egolint/pull/112) contains the general capability registry,
plan explanation and progressive enforcement candidate, qualified in M1 under
[roadmap #42](https://github.com/egohygiene/egolint/issues/42). That source change inventories
complementary integrations as configuration-only; it does not turn their command arrays into
arbitrary native executors. JSONSkooma retains its explicit full-image selector boundary.

## Contract and evidence boundary

The Rust domain owns versioned profile, finding, suppression, evidence, per-tool result, plan, and
run-report contracts. Adapter output is untrusted input: normalizers whitelist supported fields into
those contracts and never copy cached process environments or arbitrary raw logs into publishable
JSON.

Reports distinguish adapter-exit-only, partial, and fully normalized coverage. This allows
additional adapters to arrive incrementally without treating an empty normalized array as proof that
a tool or repository had no findings. See [machine-readable contracts](contracts.md) for the exact
semantics.

Fixes use a separate capability path. `fix` materializes two trees from the immutable base commit,
runs explicitly selected formatters against only one, destroys its mutable Git metadata and all
reports, and creates a bounded patch in the untouched comparison repository. `apply-fix` accepts
only that reviewed patch plus its SHA-256, base commit, and expected post-tree; it never starts the
lint engine.

Custom MegaLinter configuration stays workspace-relative through isolated planning. Both the
configuration and repository-root-relative `EXTENDS` inputs are revalidated in the committed
candidate; ignored or unavailable live policy cannot become a fix input. Trusted comparison
repositories populate their index before restoring Git executable modes, with paths separated from
Git options. Their exact base tree must still match before any runtime starts.

Fix-preview regression controls exercise ordinary, nested and leading-dash executable paths on a
Linux Unix filesystem, using native Git and a bounded Bash runtime simulator. These controls prove
snapshot and preview orchestration; actual MegaLinter/container integration and macOS/Windows
execution retain separate qualification.

## Focused Git ignore semantics

`egolint gitignore` is a native metadata-only evaluation path. It validates the reviewed Empathy
source and composition as data, inventories all bounded ignore policies, compares actual Git
behavior in disposable reference/consumer repositories, and checks protected tracked paths. It
bypasses the general `RepositoryInventory`, which reads file payloads for other rule families. It
reuses the existing normalized findings, tool results, run JSON, SARIF, and safe report writers.
Empathy retains policy authority and Holon retains materialization/recovery ownership.

This path requires a host Git executable. The lightweight CLI image does not currently promise Git
availability; missing Git produces incomplete evidence, never a semantic pass. See
[the validation contract](repository-gitignore.md) and ADR-0004 for boundaries and downstream work.
