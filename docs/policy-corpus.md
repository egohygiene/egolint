# Canonical policy corpus and thin consumers

EgoLint owns the reusable policy in `.config/lint/`, `.config/security/`, the versioned MegaLinter
profiles, and their existing tool matrices. Consumers select the embedded policy by profile; they do
not copy this tree or import a mutable sibling checkout. Formatter authority is
`.config/formatters/ownership.v1.json`; scanner authority is
`.config/security/scanner-ownership.json`.

## Extraction evidence

The [proving-ground ledger](../evidence/policy-corpus/proving-ground.v1.json) inventories one
coherent, immutable `egohygiene/egohygiene` source revision:
`4318f4097f1f216ad625fd8573028babc0ded8d1`. It contains 131 lint configuration files, 13 security
files, 83 fixture files, and the root profile, Taskfile and wrapper: 230 files in total. Every entry
has its original Git blob, raw SHA-256, size, mode, canonical counterpart and disposition. Against
the recorded EgoLint comparison revision, 145 files are byte-identical, 81 have maintained
adaptations, and four generated Raku cache files are deliberately excluded. Existing canonical files
remain the only working copies; extraction does not restore an older toolchain over them.

The final fixture tree at the later pre-deletion revision is identical. At the observed December 6
main revision `4cc49b0547e36c76fb75264d0ec52d5037549e98`, the proving ground retains its root YAML
and wrapper but lacks the requested config, fixture and lint-task trees. That surviving YAML
references absent files. Its presence does not prove a working current policy. The historical source
uses MegaLinter v9.6.0 and a product report directory; EgoLint's current catalog owns the v10
migration and fixed `.reports/egolint` boundary.

Verify from an available source repository, without checking out its files, fetching, running source
commands or changing its working tree:

```sh
python3 scripts/validate_policy_corpus.py --check \
  --source-repository "path/to/egohygiene"
```

The optional source check compares the complete selected tree and all blobs, digests and sizes. It
also verifies historical canonical counterparts at the ledger's recorded comparison revision. An
unavailable Git object fails this optional check; it does not cause a fallback to current main.
Ordinary `--check` validates the retained ledger and regenerates the current inventory offline. Run
`--write` after an intentional policy change.

## Owners and applicability

The generated [corpus inventory](../.config/megalinter/policy-corpus.v1.json) binds current source
assets by digest and classifies every current engine tool, complementary native catalog entry and
removed upstream tool. It derives owners, profiles, applicability and versions from the existing
catalogs; it does not create a second tool configuration or executable command catalog. Image
projection deliberately changes self-consumer config bytes; the source inventory is not the image's
file manifest or an OCI digest.

| Classification              | Meaning                                                                                       |
| --------------------------- | --------------------------------------------------------------------------------------------- |
| `universal-default`         | Declared repository-wide engine capability, subject to profile and safety gates.              |
| `adaptive-profile-specific` | Apply only when the selected profile and actual consumer predicates permit it.                |
| `compatibility-only`        | Retained alternate tool; do not enable conflicting formatters in the default profile.         |
| `disabled-deferred`         | No current profile selects the tool; retain its explicit reason and review gate.              |
| `native-adapter-only`       | Separate native catalog/configuration; not evidence that the CLI executes the tool.           |
| `deprecated`                | Removed from the pinned upstream engine; historical inventory, never an executable selection. |

Ruff owns Python formatting, linting and import sorting. Bandit, Mypy, Pylint and Pyright have
complementary roles; Black/isort/Flake8 remain compatibility choices. JavaScript package ownership
stays with [the existing #13 profile](javascript-package-quality.md), including bounded Biome scope
and Oxlint/publint responsibilities. Spell checking, editorial advice, links, schema validation,
security and repository policy retain distinct existing owners. A declaration or successful
selection is not installed-tool evidence.

REUSE source compliance, SBOM generation, dependency-license adjudication and release provenance are
separate results. The existing scanner ownership and
[#5 release acceptance](https://github.com/egohygiene/egolint/issues/5) retain their evidence gates.
This extraction does not claim complete dependency legal review, fresh vulnerability databases,
signed artifacts or publication. After this baseline,
[#54](https://github.com/egohygiene/egolint/issues/54) owns the overlap/gap audit before additional
tool adoption.

The dated [post-baseline tool-gap audit](tool-gap-audit.md) and its versioned decision matrix
consume this inventory before further provider work. Audit recommendations do not replace these
source catalogs or claim execution of every configured tool.

## Source consumer versus reusable image

The source profiles also lint EgoLint itself. Its exact owner snapshots, generated schemas, negative
fixtures, language-specific test suppressions and fixture-only CSpell selection are self-consumer
exceptions. The explicit [boundary](../.config/dogfood/consumer-exceptions.json) removes those
exceptions from the disposable image copy during `render_image_profiles.py`. The source working tree
is preserved. Native Ruff, Mypy, Knip, Regal, Rumdl, Markdown and secret-scanner exceptions are
handled alongside the top-level profile filters. Consumer-authored `schemas/`, `tests/fixtures/` and
`assets/identity/` files stay in scope. Dependency, generated-output and report exclusions remain.

The same build step resolves `.config/lint/` and `.config/security/` to `/opt/egolint/` and flattens
each profile. Runtime local `EXTENDS` resolves from the consumer workspace root; it cannot inherit
`/opt` profiles. Do not copy the trusted source YAML into a custom consumer config: source-owned
setup hooks are deliberately rejected by the untrusted custom-config boundary.

Native complementary configs are not universal project discovery. For example, the retained Knip
config assumes `src/` and `tests/`; its adapter must select the actual package entry/project
inventory for other layouts. Repository exceptions and layout decisions belong in the consumer, with
rationale.

## Stable consumer commands

Start with a small `egolint.toml`, and select a locally qualified or released engine by immutable
OCI digest when available:

```toml
config-version = 1
profile = "fast"
network = "none"
# image = "ghcr.io/egohygiene/egolint-full@sha256:<verified-digest>"
```

No published image is inferred from this example. For local source development, build
`Dockerfile.full` as `egolint-full:local`, then supply
`--image "egolint-full:local" --pull-policy "never"` to the commands below.

| Purpose                     | Command                                         |
| --------------------------- | ----------------------------------------------- |
| Inspect without an engine   | `egolint plan --profile holistic --format json` |
| Check runtime prerequisites | `egolint doctor --profile fast`                 |
| Full selected inspection    | `egolint lint --profile holistic`               |
| Changed-file engine scope   | `egolint lint --profile fast --changed-only`    |
| One engine tool             | `egolint lint --only-linter PYTHON_RUFF`        |
| Native source policy        | `egolint validate`                              |
| Reviewed fix preview        | `egolint fix --only-linter PYTHON_RUFF_FORMAT`  |

`--only-linter` is repeatable and accepts known MegaLinter IDs. It restricts engine selection while
retaining native policy, applicability, availability and formatter ownership gates. Unknown,
conflicting or unsafe selections fail. It does not run an unavailable complementary native tool.
Existing `--enable-linter` still adds to profile selection. Changed engine scope does not reduce
repository-wide native validation. Fix previews always use an immutable full snapshot; changed-only
fix is rejected.

`task lint:fix LINTER=PYTHON_RUFF_FORMAT` and focused `:fix` aliases now call the native isolated
preview. They never apply changes directly. Review the patch, then pass its exact reported
identities to `egolint apply-fix`:

```sh
egolint apply-fix --patch-sha256 "<reviewed-sha256>" \
  --base-commit "<reviewed-commit>" --post-tree "<reviewed-tree>"
```

Normal lint mounts source read-only and writes only `.reports/egolint`. Normalized `run.json` and
`egolint.sarif` remain stable machine contracts; console output supplies immediate diagnostics.
Engine Markdown summaries and per-linter logs remain private raw evidence. No local result grants
report publication authority.

## Polyglot proof and migration

[The thin polyglot fixture](../tests/fixtures/consumers/polyglot/) contains Rust, Python,
JavaScript, shell, JSON, YAML and Markdown, with no copied native policy or MegaLinter YAML. The
actual CLI integration test exercises native validation/reports, full versus fast planning, ignored
generated/vendor/report inputs, exact single-tool selection, invalid IDs and missing-runtime
behavior. Existing isolated-fix tests exercise patch and apply boundaries. Renderer tests check all
four image profiles and their native configs in a disposable tree.

Local qualification also checks a fresh Git copy with the actual pinned Ruff, Prettier, shfmt and
rustfmt providers across all seven represented source classes. Those checks and native validation
pass with tracked source and index content unchanged. This is distinct from the unrun full-engine
smoke below.

```sh
cargo test --locked --test policy_corpus_pipeline --test fix_pipeline
python3 -m unittest tests.test_policy_corpus tests.test_image_profile_renderer
python3 scripts/validate_policy_corpus.py --check
```

When a full engine is available, run the actual clean-checkout smoke suite:

```sh
scripts/smoke_consumer.sh "egolint-full:local"
```

That command builds the CLI, initializes disposable clean consumers, runs the actual engine's fast
selection, checks normalized JSON/SARIF, and verifies tracked source remains unchanged. It includes
positive, findings and polyglot consumers. It does not qualify every tool in the holistic profile.

The current bounded work has actual native and projection checks, with full engine execution still
unrun: this environment has no EgoLint full image and cannot accommodate the large engine alongside
the selected work. Cross-platform engine behavior, hosted GitHub integrations and signed release
qualification remain explicit later evidence. No simulated runtime is called a full-engine pass.

For the proving ground, first commit the thin consumer configuration and reviewed image/binary pins,
then compare selected scope, results and exceptions against the historical ledger. Migrate genuine
product vocabulary, source layouts and accepted exceptions into consumer-owned overrides. Remove or
replace the surviving dangling YAML/wrapper and task references only in that consumer change after
validation. The already-absent config trees do not need to be deleted again. Keep rollout reversible
by retaining the prior immutable pin and its consumer configuration.
