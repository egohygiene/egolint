# Consumer integrations

Every integration is check-only by default. It does not forward GitHub tokens, publish reports,
mount the container-engine socket, or invoke `egolint fix`.

All supported surfaces are bound by [`contract.json`](contract.json). Releases package that
contract, the Action, the MegaLinter adapter description, the pre-commit hook, and the VS Code task
as `egolint-integrations-<version>.tar.gz`. Its generated `MANIFEST.json` records the exact package
version and SHA-256 of every member. The integration version always equals the Cargo package
version; a consumer must still pin the Action by full commit SHA and the full engine image by OCI
manifest digest.

## GitHub Action

Optional `command: diagnosis` and `command: claims` validate declared governance inputs with an
explicit clock and trusted Python runtime. Follow the
[governed guide](../docs/governed-validation.md) and [manual example](github/governed.example.yml).
They retain private JSON locally and print a bounded summary; ordinary native checks remain
independent of these optional dependencies.

For the smallest native trial, copy [native.example.yml](github/native.example.yml). It runs only on
manual dispatch with fast/observe, read-only repository permission and no report upload. The
optional [native configuration](../examples/egolint.native.toml) selects the same defaults without
an engine image. Follow the [quickstart](../docs/quickstart.md) for the matching local CLI.

For a thin caller with explicit adoption modes, use [relay.example.yml](github/relay.example.yml)
and the [shared workflow guide](../docs/shared-workflow.md). It pins Relay's native workflow and
defaults to manual dispatch, fast native checks, observe mode and no report retention.

For an explicit first trial, use [manual.example.yml](github/manual.example.yml) and the
[quickstart](../docs/quickstart.md). It runs only on manual dispatch, starts with native validation,
and offers an explicit source-built engine route before a published image exists. Report retention
is opt-in and limited to the two canonical report files.

Use `command: validate` for native policy checks without Docker or an image. It runs the existing
`egolint validate` CLI and emits canonical JSON/SARIF with its original exit status. Native
validation does not run MegaLinter or replace full-engine linting. Image and MegaLinter
configuration inputs are rejected in this mode; raw engine outputs remain empty.

The default `command: lint` retains the engine behavior below and still requires an image.

Both commands accept an optional workspace-relative `config` and `enforcement` override. An empty
override preserves the configured mode; otherwise EgoLint owns the exact manual, observe, ratchet
and enforce behavior. The isolated CLI receives only the recognized GitHub event name, so a manual
dispatch runs manual-mode checks while automatic or unknown CI events remain automatic. Tokens and
other GitHub environment values are not forwarded. An optional `evaluation-date` also supports
ratchet baseline expiry without requiring a suppression or continuity policy. A ratchet still needs
its separately reviewed baseline and checksum; an observe run retains findings and does not waive
configuration or execution failures. See [progressive enforcement](../docs/enforcement.md).

The [formatter ownership contract](../docs/formatter-ownership.md) also derives the VS Code
recommendations/settings, staged check dispatcher and formatting tasks. Source validation, isolated
preview and explicit local writes remain separate operations. The integration bundle contains the
policy/configuration inputs; native providers and the frozen Node toolchain must be installed
explicitly. Editor generation for another workspace refers to that selected installation and refuses
an unrepresentable nested package-language split.

Pin both trust boundaries: use this action at a reviewed full commit SHA and set `image` to an
immutable `ghcr.io/egohygiene/egolint-full@sha256:...` reference. The action compiles the CLI from
that checkout, runs Docker with network access disabled by default, and exposes only local artifact
paths as outputs. It emits the canonical `run-report` and `sarif-report` paths for every completed
run, plus `debt-json` and `debt-markdown` when the `dependency-debt` profile is selected. The raw
MegaLinter JSON and SARIF paths are separate, explicitly private outputs. The action never uploads
or publishes any of them. One repository contract and one reviewed suppression can be supplied
directly through `repository-contract` and `suppression`; a suppression requires the explicit
`evaluation-date` input so expiry is reproducible in CI. Repository continuity additionally accepts
an explicit base, head, disposition, transition, optional same-base parallel heads, and separately
verified live evidence, and exposes the privacy-safe `repository-continuity-report` path. The same
evaluation date makes exception expiry reproducible. Universal repository-release applicability is
evaluated offline on every run and exposed through `repository-release-report`; an authorized
planner can pass `release-adoption-state` when the inferred rollout must be overridden, including an
explicit `not-applicable`. The composite action currently targets Linux runners with Bash, GNU
`realpath` and Rustup/Cargo; Docker is needed only for `command: lint`, while `command: validate`
uses native checks without an engine. Native CLI rule packs remain the local path for macOS and
Windows workstations. [`github/action.example.yml`](github/action.example.yml) is a least-privilege
consumer workflow with explicit commit- and image-digest sentinels to replace. Changed-only checks
require enough Git history to compute the comparison; the example therefore uses a full checkout
instead of silently trusting a shallow clone.

Raw MegaLinter JSON, raw MegaLinter SARIF, and linter logs can contain repository paths, source
excerpts, package coordinates, and secret material. Keep them private unless an approved sanitizer
has produced a publication-safe derivative. Canonical Egolint SARIF contains normalized findings
rather than raw adapter payloads, while dependency-debt output is a bounded counts-only derivative.
Organization publication policy still applies; a canonical local artifact is not automatically
approved for public upload.

## pre-commit

Copy [`pre-commit.example.yaml`](pre-commit.example.yaml), replace the sentinel revision with a
reviewed full commit SHA, and configure a digest-pinned image in `egolint.toml`. The hook receives
no filenames because Egolint and MegaLinter own changed-file discovery. Run
`pre-commit run egolint --hook-stage manual` for an explicit check.

## MegaLinter adapter

[`megalinter/adapter.json`](megalinter/adapter.json) is the versioned boundary between the native
Egolint CLI and `egolint-full`. The CLI owns safe host orchestration, read-only source mounts,
profile selection, and normalized JSON/SARIF. The full image inherits MegaLinter's entrypoint and
owns raw engine execution. Raw adapter reports remain private and are never treated as canonical
Egolint evidence.

The adapter is not a MegaLinter plugin and must not invoke Egolint recursively from inside the full
image. Local tasks, editors, pre-commit, and GitHub Actions all enter through the native CLI; this
keeps lint semantics and fix authority in one place.

## Editors

Copy [`vscode/tasks.json`](vscode/tasks.json) to `.vscode/tasks.json`. The task uses the image
configured in `egolint.toml`; pin that image by digest before relying on the task as a policy gate.
The task contract recognizes normalized diagnostics in this form:

```text
egolint:path/to/file.rs:12:4: error: explanation [TOOL/RULE]
```

The CLI emits this bounded normalized form for findings with a relative source location. Both the
composite action and the VS Code task register the matching problem matcher, so those findings
become annotations/problems without parsing raw scanner logs. Findings without a safe relative
location remain available in `run.json` and canonical SARIF.

Egolint does not claim an LSP. The task is a deterministic batch check; `egolint: inspect plan` is
the safe way to inspect runtime, mounts, image, and policy before execution. Apply fixes only from
an intentional terminal run after reviewing the plan and worktree.

## Fix authority

No published integration invokes autofix. `egolint fix` creates a patch from an immutable isolated
copy; `egolint apply-fix` requires its exact patch SHA-256, base commit, and expected post-tree.
Reviewers can reverse the staged application with the command recorded in `contract.json`.
