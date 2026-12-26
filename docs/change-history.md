# Proposed commit and PR-title tooling

The source addon provides one Node24 validator/composer shared by its direct CLI, Commitlint and
Commitizen adapters. It consumes the exact Hygiene `1.0.0-alpha.1` source proposal, **approval null,
observe only**, pinned at `ff4abbb19da40e73aeb0a83a9b0b904ef6faabed`. The
[source projection](../vendor/hygiene/change-history/README.md) records all unchanged inputs and
original MIT attribution.

Use an immutable trusted producer checkout for CI. Ordinary source invocation needs Node24; it does
not require a Node application in the consuming repository. The input-file reader requires POSIX
no-follow/nonblocking flags and rejects symlink path components, special files, malformed UTF-8,
duplicate JSON keys, non-finite numbers and excessive nesting. Native Windows/file transport remains
unqualified. The library processes only explicitly provided local data.

## Check a message or title

```sh
node scripts/change-history.mjs check --message-file /absolute/COMMIT_EDITMSG
node scripts/change-history.mjs check --message-file /absolute/title.txt --context pr_title
printf 'fix(api): 🐛 preserve bounded values' | node scripts/change-history.mjs check --stdin
node scripts/change-history.mjs check --input /absolute/public-envelope.json
node scripts/change-history.mjs choices
```

Raw-message checking is explicit local inspection and works for private local repositories without
making a public-visibility claim. Public envelopes follow the pinned owner input schema;
private/internal/unknown envelopes are omitted before message semantics are inspected. An envelope's
public flag is not an authenticated provider-visibility check. Output is local review data.

Checks emit `egolint.change-history-result/v1` JSON with the owner analysis, immutable source
selection, local scope state and effective observe behavior. They never echo message prose, scope
names, actor/trailer values or input digests. The
[result schema](../schemas/change-history-result.v1.schema.json) references the pinned owner's
analysis schema; offline consumers register that schema from the source projection rather than
fetching it during validation.

`0` means an observation was produced, including observations of invalid syntax. Read
`analysis.syntax`, diagnostics and `enforcement.would_fail`; process success alone is not
conformance. `2` means configuration/input/source was incompatible or unavailable. Ratchet/enforce
requests are rejected while the selection is proposed/observe. No required-check adoption is
activated.

## Exact semantics

```text
feat(api): ✨ add bounded selectors
fix(parser): 🐛 preserve empty values
feat(api)!: ✨ replace the selector format
```

Types, exact Unicode emoji, scope grammar, subject ceiling, placeholders, trailers and release hints
all come from the selected contract. Validation does not rewrite spacing or NFC. `perf` and
`refactor` include the contract's exact variation-selector spelling. Breaking declarations give
major hints; reverts require a full `Reverts` SHA trailer and net-effect review.
Identity/DCO/trailer claims never establish approval, signature verification or actual release
effect.

Contexts are explicit: `commit`, `pr_title`, `bot`, `dependency`, `generated`, `release`, `merge`.
PR titles reject every newline. Merge context requires an explicit parent count of at least two and
returns context-only review evidence. Bots/generated changes have the same grammar. Release metadata
uses `chore(release)` without a breaking declaration. Hints do not choose versions, tags, changelog
publication or deployment.

## Repository scope vocabulary

An optional JSON selection uses [the local scope schema](../schemas/commit-scopes.v1.schema.json):

```json
{ "schema_version": "egolint.commit-scopes/v1", "scopes": ["api", "docs", "deps", "release"] }
```

Pass `--scopes /absolute/scopes.json` to checking, choices or composition. Scopes still satisfy the
shared grammar; this file cannot add or override core types, emoji, breaking behavior or release
hints. Unknown fields and duplicate scopes are refused. Checks report an unlisted scope without
exposing its value.

## Author a message

`compose --input ANSWERS.json` accepts `type`, `scope`, `description`, optional `breaking`, `body`,
`trailers` (`token`/`value` pairs), and `context`. Unknown fields are refused. It returns a fully
validated authored message with no added newline and never writes a commit or file:

```sh
node scripts/change-history.mjs compose --input tests/fixtures/change-history/authoring.json
```

For an independently installed Commitizen host, select the absolute producer adapter path in your
explicitly reviewed Commitizen configuration:

```json
{ "path": "/absolute/producer/integrations/change-history/commitizen.cjs" }
```

The adapter implements `prompter(cz, commit)`, takes types/emoji/hints from the same parsed
contract, asks for a component, breaking declaration and optional body/rationale, then validates
before calling the host callback. Reverts ask for the full target SHA. Set `EGOLINT_COMMIT_SCOPES`
to an explicit scope JSON file for list-based selection. Commitizen and its prompt UI remain host
dependencies; the standalone CLI/library use only Node builtins.

## Opt-in local and CI adapters

An existing Commitlint installation can select the candidate adapter:

```sh
printf 'fix(api): 🐛 preserve bounded values\n' | pnpm exec commitlint --config integrations/change-history/commitlint.config.cjs
```

The candidate rule is a warning and the custom formatter returns static diagnostic guidance without
the original message. Keep it advisory while the policy is proposed; do not promote it with
Commitlint `--strict` or a required provider check. EgoLint's existing hook configuration retains
its existing policy. Its historical messages and local configuration are not rewritten.

The [commit-msg example](../integrations/change-history/commit-msg.example.sh) delegates an explicit
file to the same CLI. Copy/install it only as a reviewed opt-in and select `EGOLINT_SOURCE_ROOT`;
local hooks do not protect remote branches by themselves.

For PR-title checking, the CI owner puts the title into `EGOLINT_PR_TITLE` as environment data and
invokes the fixed adapter from the trusted producer:

```yaml
- name: Observe the selected title contract
  env:
    EGOLINT_PR_TITLE: ${{ github.event.pull_request.title }}
  run: node "$EGOLINT_PRODUCER/integrations/change-history/check-pr-title.cjs"
```

`EGOLINT_PRODUCER` is the separately checked-out immutable producer, outside the consumer. Never
interpolate title text into shell source. This snippet installs no workflow or check. The full-image
definition carries the addon; an explicit container invocation can use `--entrypoint node` with
`/opt/egolint/scripts/change-history.mjs`. Actual image/released delivery has its own qualification
gate; the default MegaLinter entrypoint remains selected.

## Inspect migration inputs

```sh
node scripts/change-history.mjs migration --format cz-emoji --input /absolute/.czrc
node scripts/change-history.mjs migration --format commitlint-json --input /absolute/.commitlintrc.json
node scripts/change-history.mjs migration --format executable-config --input /absolute/commitlint.config.cjs
```

JSON observations identify core emoji conflicts, unknown type counts, scope grammar and
subject-ceiling compatibility. Extra legacy names require review; they are never silently mapped to
a core type. Executable configurations are not loaded or evaluated; their rules remain unverified.
Output excludes private labels and configuration prose and applies no edits. Hygiene's pinned
migration map retains dated observations of public sources and the restricted product's unverified
disposition, rather than claiming current runtime qualification.

Rollback is an explicit re-selection of prior reviewed producer/configuration inputs, preserving
commits, tags, signatures and authored content. Required adoption waits for Hygiene #37's
disposition and compatible consumers. Branch names use their separate pending Hygiene #117 contract
and EgoLint #114 owner; commit type choices are not a branch policy.

## Qualification

The versioned integration bundle includes this addon, its two result/scope schemas, all seven
checksum-selected owner inputs and original MIT license. Extracted standalone checking/choices need
Node24 and builtins; Commitlint and Commitizen remain explicitly installed host SDKs. The candidate
ref adapters and their separate synthetic selection are included alongside it. Archive presence does
not promote either owner proposal or establish a published release.

```sh
pnpm install --frozen-lockfile --ignore-scripts
pnpm run change-history:test
pnpm run commitlint:test
```

The suite covers every core type, exact emoji, Unicode/code-point limits, breaking/revert/release
and merge contexts, strict transports, protected input, scope extension refusal, authoring,
non-mutating migration, the direct CLI and an actual Commitlint invocation. Live human adoption,
hosted checks, required ratchet/enforcement, actual release effects and full-image publication
remain separate acceptance. Generated runtime reports stay outside source control.

Local host qualification also checks the selected semantics against Hygiene's pinned reference and
exercises the actual Commitizen4.3.1 loader with Inquirer8.2.5 through a private terminal. Those
host observations establish the tested source/SDK combination; they do not ratify the policy or
qualify an unrun platform/image. The repository's broader Rust suite additionally needs its declared
Cargo Machete provider on PATH; the pinned installer supplies it.

To provision the declared provider explicitly before the full native suite:

```sh
python3 scripts/install_cargo_machete.py --prefix .cache/egolint-tools
PATH="$PWD/.cache/egolint-tools:$PATH" cargo test --locked --workspace --all-features
```
