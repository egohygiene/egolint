# Audit custom CSpell dictionaries

`cspell-dicts` finds custom entries recognized by independent CSpell dictionaries. Recognition is
vocabulary evidence: it does not establish that a word belongs in this project's domain language.
Installed and upstream dictionaries can contain names, specialized vocabulary and words
inappropriate for a particular project.

Install the repository's frozen Node toolchain once with Node24 or newer:

```sh
pnpm install --frozen-lockfile --ignore-scripts
pnpm cspell-dicts doctor --config .config/lint/prose/spell/cspell.json
pnpm cspell-dicts audit --config .config/lint/prose/spell/cspell.json
```

The package also exposes the `cspell-dicts` executable when installed/linked as a Node package.
`node /path/to/egolint/scripts/cspell-dicts.mjs --workspace /your/repo` works from the installed
policy checkout. This helper is separate from the Rust `egolint` command and does not change the
full-engine CSpell selection.

## Configuration and scope

Without a command, the CLI runs `audit --scope active`. CSpell10.0.1's own configuration loader
discovers JSON/JSONC/YAML configuration, follows its import graph and resolves package dictionary
definitions. `--config PATH` selects an explicit configuration. Missing imports/packages and
unreadable selected dictionaries fail explicitly. Source and dictionary bytes are checked again
after inspection and before cleanup; a changed input requires a fresh audit.

Consumer JavaScript/TypeScript configs, PnP hooks, plugins, virtual-file declarations and remote
config/dictionary imports are unsupported. They fail before consumer code can execute. User global
CSpell configuration is isolated from project discovery. The pinned library's bundled defaults are
included when `loadDefaultConfiguration` permits them. Audit/list/doctor never fetch or install
anything and never create cache, backup or repository output files.

```sh
cspell-dicts audit --scope active --dictionary project-words
cspell-dicts list --scope installed --format markdown
cspell-dicts audit --scope installed --format json
cspell-dicts audit --scope upstream --format csv
```

`active` uses the effective enabled dictionaries for the selected context. `--language-id` and
`--locale` select CSpell's language context; the defaults are plaintext and the configured locale.
Case sensitivity follows the project configuration. `installed` additionally discovers accessible
installed `@cspell/dict-*` packages in the consumer, EgoLint toolchain and pinned bundled dictionary
set, including inactive definitions. `upstream` uses only the exact previously synchronized
snapshot, never a live registry response or a fallback to installed packages. A missing, changed or
incomplete snapshot fails.

Custom targets are authored dictionary files and `words` arrays in writable configuration files
within the workspace. Package dictionaries remain covering sources. `--dictionary NAME` narrows the
local targets; repeat it for several files, or use `--dictionary words` for config arrays. All
selected targets are excluded from covering evidence together, using filesystem identity, so two
selected dictionaries cannot justify deleting each other's only copy.

Membership comes from CSpell's native `traceWordsAsync`, including text, gzip and compiled trie
readers. Only a trace row for the **whole original word** counts; recognized split components do not
prove that the whole word is recognized. Compound matching is disabled for this conservative
redundancy check. Flagged, compound, commented, nonliteral and multiline entries remain for manual
review. Compiled tries are covering inputs, not editable custom targets; select a text target
explicitly when a project also defines local compiled dictionaries. Compressed and raw Hunspell
custom targets are inspected but retained, preserving word counts and affix syntax.

The pinned engine reads raw Hunspell `.dic` entries as its native word-list format; it does not
expand a neighboring `.aff` file. For example, `craft/S` does not prove either `craft` or `crafts`.
The fixture records that limit rather than inventing an affix parser. Actual installed English
Hunspell-derived compiled tries are checked through CSpell's native trie reader.

## Preview and clean

```sh
cspell-dicts clean --dictionary project-words --dry-run --format json
cspell-dicts clean --dictionary project-words --yes
```

Cleanup is restricted to `active` coverage. Installed/upstream audits remain review evidence. A
noninteractive cleanup requires `--yes`; an interactive one requires typing `yes`. `--dry-run`
performs the same audit and source-span plan without writing source, backups or cache. JSON previews
include removed-entry counts and before/after SHA-256 hashes for each proposed file.

Plain word-list edits remove only exact safe lines. JSON/JSONC and YAML edits use parser-derived
spans and preserve surrounding source; entries attached to comments, flags, aliases, multiline
scalars or uncertain syntax remain intact. The native config parser validates the resulting `words`
values before any write. Cleanup refuses symlink/hardlink targets and paths outside the workspace.
Independent covering sources are checked by physical identity, including directory aliases.

Before replacing any source, cleanup writes timestamped originals and a journal under
`$XDG_STATE_HOME/egolint/cspell-dicts/backups`, defaulting to
`~/.local/state/egolint/cspell-dicts/backups`. Backup files are private. Each source replacement is
atomic and preserves its permission mode. Caught failures or interrupts restore already replaced
files when their bytes still match the transaction. Concurrently changed files are retained for
owner review and the journal says `rollback_required`.

A force-killed process or machine failure can leave a `ready`/`applying` journal; `doctor` lists
unfinished transactions. Inspect `manifest.json`, compare the recorded before/after hashes, and
restore the numbered `.original` backups after review. Atomic replacement is per file; this is not a
filesystem-wide atomic transaction or an OS sandbox.

## Explicit upstream synchronization

```sh
cspell-dicts sync --dry-run
cspell-dicts sync --package @cspell/dict-pokemon@1.0.3 --yes
cspell-dicts audit --scope upstream --dictionary project-words
```

Only `sync` may use the network. Without `--package`, it selects the discovered installed package
names and resolves their current npm versions. An exact `@VERSION` makes selection reproducible.
This is a snapshot of the selected packages, not a claim to include every upstream dictionary.
Include dictionary dependencies in the selected set; missing dependencies fail before publication.

Sync accepts only credential-free HTTPS npm registry downloads, verifies each archive's SHA-512
integrity and package identity/version, and extracts bounded regular files. Traversal, links,
conflicting paths and unsupported archive types fail. It never invokes npm, package lifecycle
scripts or consumer builds. The native CSpell loader validates the staged dictionary configuration
before an atomic pointer switches to the completed generation. Failed sync keeps the previous
generation selected. Cache paths default to `$XDG_CACHE_HOME/egolint/cspell-dicts` or
`~/.cache/egolint/cspell-dicts`; generated state is refused inside the inspected repository.

For an air-gapped seed, prepare a local manifest and exact archives:

```json
{
  "schema_version": 1,
  "packages": [
    {
      "name": "@cspell/dict-example",
      "version": "1.0.0",
      "url": "file:///absolute/path/dict-example-1.0.0.tgz",
      "integrity": "sha512-BASE64_OF_THE_ARCHIVE_SHA512"
    }
  ]
}
```

```sh
cspell-dicts sync --manifest snapshot-input.json --offline --dry-run
cspell-dicts sync --manifest snapshot-input.json --offline --yes
```

Snapshot manifests record exact versions, archive digests and extracted-file digests. Offline
upstream audits verify the complete recorded file set and reject changed, extra, missing or aliased
files. Configuration imports and dictionary references must stay inside that snapshot. The local
cache is reviewable evidence, not a signed upstream attestation.

## Reports, CI and validation

`--format` accepts `table`, `json`, `csv`, `tsv`, `markdown` and `words`. JSON has
`schema_version: 1`, command/scope/engine identity and a `complete` flag. Audit/clean reports
include the config/import paths, context, dictionary list, per-entry source/line/safety and exact
covering-dictionary mappings, summary counts and an input digest. Reports copy no unrelated config
fields or raw provider errors; known credential/URL-shaped word entries are redacted and retained.
Doctor reports the actual XDG locations, installed package versions, snapshot availability and
unfinished backup journals. Machine consumers should use JSON; other formats present the same
relevant mapping rows.

| Exit | Meaning                                                                                 |
| ---- | --------------------------------------------------------------------------------------- |
| 0    | Complete audit/list/preview or successful mutation                                      |
| 1    | `--fail-on-duplicates` found at least one covered custom entry                          |
| 2    | Invalid arguments/configuration, unsupported input or missing confirmation              |
| 3    | Incomplete inspection, missing/changed dictionary/cache, provider or filesystem failure |
| 130  | Cleanup interrupted with successful rollback                                            |

The duplicate CI check is offline and read-only:

```sh
cspell-dicts audit --config cspell.json --fail-on-duplicates --format json
pnpm cspell-dicts:test
```

The Node fixture suite runs the actual pinned CSpell API and dictionary readers, including installed
English/Pokémon data. It covers imports, casing, split and compound syntax, raw Hunspell limits,
text/gzip/trie membership, all output formats, deterministic duplicate exits, confirmation,
source/comment/mode preservation, aliases, drift, rollback and cache/archive corruption. Explicit
offline sync uses synthetic checksum-pinned archives; it does not qualify a live registry service or
hosted CI run.
