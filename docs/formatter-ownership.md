# Canonical formatter ownership

EgoLint resolves one layout owner for an applicable source file. The versioned
[ownership matrix](../.config/formatters/ownership.v1.json) is the authority for
file classes, compatibility tools, lint-only analyzers, editor language IDs,
safe local transformations and MegaLinter descriptor selection. Its
[schema](../schemas/formatter-ownership.schema.json) describes the public shape.

Resolution is ordered:

1. Universal dependency/build/generated directories and explicit consumer
   preservation exceptions are excluded.
2. A validated `egolint.javascript-package-quality.json` selects Biome for its
   package's JS/TS, JSON/JSONC, CSS and GraphQL. Its ignore globs affect only
   those classes inside that package. JSON5 remains Prettier-owned.
3. The file class chooses its default: Ruff Format for Python, Prettier for
   data/prose and fallback web files, shfmt for shell, rustfmt for Rust,
   clang-format for C/C++, or the recorded language-specific engine formatter.
4. Classes with no supported layout implementation remain explicitly lint-only.
   Unknown extensions make no formatting claim.

The matrix covers every extension in the pinned MegaLinter v10 catalog. That
does not mean every formatter is available locally. The local dispatcher
currently executes Ruff, Biome, Prettier, shfmt, rustfmt and clang-format.
Engine-only classes report an execution error from that dispatcher with an
instruction to use the explicitly selected engine preview; they never become
a false clean result.

Black/isort, JavaScript/TypeScript Standard, Markdown Table Formatter and .NET
Format for C# remain compatibility-only. They are excluded from defaults;
explicit single-tool invocation remains available. CSharpier owns C# layout.
C owns ambiguous `.h` headers; C++ formatting covers its explicit header/source
extensions. Rust has a native rustfmt task rather than an invented MegaLinter
rustfmt descriptor. Sass indented syntax has no advertised Prettier adapter.

## Check, preview and explicit local write

Run from the source checkout or installed integration/policy directory:

```sh
python3 scripts/formatter_ownership.py plan --workspace /path/to/consumer
python3 scripts/formatter_ownership.py check --workspace /path/to/consumer
python3 scripts/formatter_ownership.py check --workspace /path/to/consumer src/example.py
python3 scripts/formatter_ownership.py preview --workspace /path/to/consumer
```

The corresponding source developer tasks are `formatters:check`,
`formatters:preview` and `formatters:write`. `formatters:ownership:validate`
checks the matrix, generated editor projections and default integration
decisions. Commands never download tools or install dependencies. Install the
locked Node development toolchain explicitly, and provide native formatters
before running their selected classes.

From that selected policy installation, materialize the bundled Node lockfile:

```sh
pnpm install --frozen-lockfile --ignore-scripts
```

The dispatcher verifies the recorded provider versions before formatting.
Ruff is pinned to 0.16.2, Biome to 2.5.9, Prettier to 3.9.6 and shfmt to
3.13.1. Rust formatting explicitly selects Rust's 1.85.1 toolchain, whose
rustfmt reports `1.8.0-stable`.

Check mode supplies bounded source bytes through stdin to each actual
formatter and compares its output. It never gives a formatter a source-write
flag. Formatting differences exit 1; invalid inputs, unavailable adapters,
missing tools and execution failures exit 3. JSON output preserves the
selection, actual result and policy/configuration digest separately.

Preview requires a clean Git root and an immutable commit. It materializes
regular tracked files with their Git executable identities in an isolated
candidate. A separate trusted Git comparison, never exposed to formatter
execution, constructs the binary patch. Traversal, symlinks, submodules,
sparse/index aliases, oversized inputs and report aliases are refused.
Publication replaces artifact files atomically; it cannot overwrite a
hardlinked source file. Starting another preview invalidates the prior fixed
patch/receipt before validating new inputs.

The receipt under `.reports/egolint/formatter-preview.json` supplies the exact
values for EgoLint's existing reviewed apply boundary:

```sh
egolint apply-fix --patch-sha256 <receipt-digest> \
  --base-commit <receipt-base> --post-tree <receipt-tree>
git apply --reverse --index .reports/egolint/fixes.patch
```

The native apply command checks the digest, clean base and expected Git tree.
Git executable identity is preserved; platform permission masks may narrow
group/other bits. Review the patch before applying it. Explicit local `write`
formats the selected working files, refuses truthy `CI`, prepares all
transformations before writing, and rolls back completed writes on filesystem
failure. Use preview for the durable reviewed patch and rollback path.

Formatting does not organize imports or apply semantic lint fixes. Biome's
package-quality adapter still checks import organization separately; the
format dispatcher invokes only `biome format`. Ruff lint/import fixes remain
an explicit separately selected operation. Oxlint/ESLint/Stylelint are
lint-only in default formatting flows.

## Hooks, engine checks and Relay

The staged dispatcher is check-only. `lint-staged` runs one constant command;
the dispatcher obtains staged paths as NUL-delimited Git data. Spaces,
apostrophes and leading dashes never become shell command text. The local
pre-commit hook also checks explicitly supplied paths. Manual compatibility
hooks are separately invoked operations, not a second default formatter.

Default MegaLinter profiles retain `APPLY_FIXES: none`, and fast now checks
Ruff formatting as well as Ruff lint. Native check plans exclude package-owned
Prettier inputs and execute the exact pinned host Biome formatting check.
Missing or mismatched Biome produces blocking incomplete execution evidence;
declared ownership alone is never a passing result. Native-only validation and
security/dependency selections remain independently usable. Plans describe
selection; only actual execution establishes the observed tool result.

The GitHub Action's host must expose the pinned Biome executable on `PATH` when
the consumer declares that package profile. The Action does not implicitly
install Node providers; provision the frozen toolchain before invoking it.

Relay can invoke the same check task or pinned native Action boundary. No new
hosted job, workflow dispatch, image publication or paid CI run is required by
this change. The existing `egolint fix` still uses its isolated engine preview;
competing explicitly selected formatters are rejected while explicit semantic
Ruff fixes retain their separate capability.

## Consumer exceptions

Universal defaults do not exempt authored schemas, tests, vendor directories,
audits or identity sources. A consumer can declare reviewed preservation
exceptions in `egolint.formatters.json`:

```json
{
  "schema_version": 1,
  "exclusions": [
    {
      "patterns": ["tests/fixtures/intentional-invalid/**"],
      "reason": "Negative parser fixtures preserve their exact input bytes."
    }
  ]
}
```

EgoLint's own overlay preserves its generated contracts, hostile fixtures,
reviewed upstream projections, historical audits and generated Identity assets.
It is an explicit self-consumer choice rather than reusable default policy.
Globs are slash-aware: `*` stays in one path component, `**` crosses
directories, and nonnested brace alternatives such as `*.{js,ts}` expand to at
most 128 patterns. Portable bounded `?` patterns are also supported. Blank,
escaping, negated, character-class and extended-glob patterns fail explicitly
rather than silently changing preservation scope.

## VS Code projections

```sh
python3 scripts/formatter_ownership.py vscode
python3 scripts/formatter_ownership.py vscode --generate
```

Validation never writes. Explicit local generation derives default formatter
mappings, recommendations, known language contributions, check/preview tasks,
and effective Ruff/Biome/Prettier exclusions. It preserves unrelated workspace
preferences. Format-on-save enables only providers with enforceable exclusion
projections; Rust/C/C++ stay manual. Code actions and import organization stay
off until explicitly requested.

The source checkout uses repository-relative policy paths. A different
workspace uses the selected installed policy directory's actual absolute
configuration/runner paths; the generated projections are local installation
artifacts and must be regenerated when that installation moves. The generator
does not pretend that the consumer contains EgoLint's configuration tree.
Its source/integration bundle includes the referenced first-party configs;
the locked Node toolchain and native providers remain explicit prerequisites.
Generated consumer artifacts with local installation paths should not be
published as portable release assets.

A nested `package_path` can legitimately need Biome and Prettier for the same
VS Code language ID in different directories. Static root settings cannot
express that split, so generation refuses it with an actionable package-folder
workspace message. Open/generate a separately declared package workspace or
use the path-aware check/preview tasks. Known MDX, JSON5, YAML and framework
language contributions are recorded and recommended. Installed extension
contributions and interactive VS Code UI behavior are not asserted by local
CLI/configuration validation.
