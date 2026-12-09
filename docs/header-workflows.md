# Governed copyright and SPDX headers

The proposed outcome for [issue #47](https://github.com/egohygiene/egolint/issues/47) is to **reject
an additional Copywrite runtime adapter** and retain the existing REUSE-native workflow. This is a
repository proposal under
[ADR-0006](../DECISIONS.md#adr-0006-retain-reuse-for-governed-file-headers), not organization policy
acceptance, an ownership determination or authorization to rewrite a fleet.

EgoLint already exposes a non-mutating `task lint:license:check`: the configured Addlicense hook
runs with `-check`, and REUSE 6.2.0 checks repository-wide source metadata. The complementary
inventory retains REUSE as the canonical source-file copyright/license compliance tool. This
proposal adds qualification and operating guidance; it adds no native execution capability, autofix,
Copywrite installation, container layer or new JSON/SARIF product contract. Existing check outcomes
remain owned by their existing integrations; the evaluation receipt is not a normalized consumer
lint run.

## Decision and alternatives

| Approach                                    | Evidence and fit                                                                                                                                                                                                                                                                                                                                                           | Proposed disposition                                                                                                                                                       |
| ------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Copywrite 0.25.3                            | Actual `headers --plan` exits 1 without mutation for a missing header. `headers` writes by default; with no configured holder it inserted `IBM Corp.` and years derived from synthetic Git history/current time. Its HCL schema supports an explicit holder/license/start year and ignore globs, but does not consume REUSE sidecar/annotation ownership as its authority. | Reject an additional runtime: duplicative ownership/year logic, default mutation and a second configuration contract have no demonstrated benefit over the existing tools. |
| REUSE 6.2.0 `lint`, `lint-file`, `annotate` | Actual checks, explicit holder/year/license annotation, retained historical/multiple owners, `.license` sidecars, `REUSE.toml` metadata and idempotent annotations are qualified. `lint --json` is read-only; `annotate` writes, and has no built-in diff/preview flag.                                                                                                    | Retain checks; use explicit annotation only in a disposable preview with separately reviewed application.                                                                  |
| Existing Addlicense 1.2.0                   | Already pinned in pre-commit and configured with `-check`, explicit project insertion settings, file syntax selection and exclusions. It checks header presence; passing that check does not establish the correctness of a holder, year or license.                                                                                                                       | Retain the existing narrow check. Do not add a second fleet insertion task or treat its settings as legal evidence.                                                        |
| EgoLint-native validation                   | Existing check/report boundaries could host another policy validator, but that would need a governed rights-input contract and would overlap REUSE's metadata/parser ownership.                                                                                                                                                                                            | No new native validator is justified by this evaluation.                                                                                                                   |
| Purpose-built header writer                 | Could enforce exact allowlists and explicit metadata, but would need maintained parsers for comments, encodings, sidecars, historical notices, patching and rollback.                                                                                                                                                                                                      | Reject a new writer while the supported REUSE workflow suffices.                                                                                                           |
| Manual handling                             | Necessary for imported notices, ambiguous rights, unsupported syntax and exceptional provenance. It is slower and requires a review record.                                                                                                                                                                                                                                | Retain as the deliberate exception path.                                                                                                                                   |

Copywrite is maintained: the pinned April 2026 release fixes unnecessary LICENSE updates and ignored
subtree traversal. It is MPL-2.0; its source requires Go 1.25.0, while the evaluated official Linux
x86_64 executable is standalone and 12,390,584 bytes. Published release assets also exist for macOS
and Windows, but this evaluation executed only Linux x86_64. REUSE is GPL-3.0-or-later tooling
already selected here; its tool license is distinct from licenses declared for repository files.
Exact source/distribution/executable pins and observed dependency versions are in
[providers.v1.json](../evidence/header-workflows/providers.v1.json). No additional image size or
platform qualification is inferred from host binaries.

Copywrite recognizes many source comment syntaxes and generated-file markers, supports explicit
`header_ignore` globs, and provides `--plan`. Its plan prints file names rather than an applicable
patch; Git history and the current year influence updates. The pinned README recommends full Git
history for those operations. A configured start year does not disable every end-year inference.
REUSE has explicit comment styles, `--force-dot-license`, `--fallback-dot-license`, and opt-in
recursive annotation. Its default year can also come from the clock: the supported workflow always
supplies `--year`, and never uses an implicit current-year fallback. Neither tool determines rights.

## Authority and scope

A repository maintainer or designated rights owner must supply the holder, complete year or year
range, SPDX license expression and selected paths from actual rights records. Git authors,
committers, email domains, repository owners, package names and last-modified dates are not that
record. Do not infer a new organization claim on a copied file or extend a year range merely because
a file was renamed, formatted, committed or generated.

The responsibilities remain separate:

- Copyright statements describe supplied holder/year claims; rights review owns their correctness.
- SPDX identifiers and REUSE describe declared licensing and coverage, not legal approval.
- DCO or other contributor attestations do not automatically assign copyright.
- SBOMs, signatures and release provenance describe their own dependency/artifact/source evidence.
- Formatters own layout and must not decide, replace or regenerate legal notices.

No repository class gains a blanket new header requirement here. A repository's selected policy may
require inline headers for eligible authored source such as this repository's current first-party
source check. Data-only, documentation, design, generated or imported repositories may prefer
reviewed `REUSE.toml` annotations or `.license` sidecars. Select the actual policy before applying
that choice; this proposal does not copy EgoLint's holder/license defaults into other repositories.

The existing `REUSE.toml` contains a broad project default and specific third-party annotations.
Preserve known exceptions. A broad default or a clean lint result does not establish that every new
import belongs to the project; new third-party material needs its own rights/source review.

| File class                                         | Supported handling                                                                                                                                                                                |
| -------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Eligible authored text with a known comment style  | Explicit path allowlist; supply holder, historical years and license; preview changes. Preserve shebangs, existing notices and executable bits.                                                   |
| Multiple or historical owners                      | Preserve existing notices. Add only supplied claims; do not merge ranges or replace owners automatically. The fixture proves retaining a 2014–2018 owner while adding a distinct 2020–2022 claim. |
| Vendor/imported/third-party material               | Preserve original bytes and notices. Use explicit source/license metadata or sidecars where appropriate. Do not relabel it under an organization blanket.                                         |
| Generated source                                   | Prefer its generator-owned notice or explicit side metadata from supplied provenance. Exclude generated files from insertion; changing a generated result is not a durable fix.                   |
| Binary, JSON, CRLF-sensitive or ambiguous syntax   | Prefer `.license` or exact `REUSE.toml` metadata. The qualified sidecar path preserves binary, JSON and CRLF bytes. Unsupported inline syntax fails unchanged.                                    |
| Fixtures, lockfiles, build output and dependencies | Exclude from broad insertion. Classify their licensing separately; insertion exclusion is not a licensing exemption. Negative fixtures can remain deliberately malformed data.                    |
| Symlinks, path escapes or uncertain rights         | Stop selection and obtain a repository-specific resolution; do not follow a symlink into another tree.                                                                                            |

## Check, preview, review, apply, recover

Checks are the default and do not add headers:

```sh
task lint:license:check
# With the existing exact provider provisioned separately:
reuse --root . lint --json
```

The existing pre-commit/task wrapper may provision its pinned development dependencies separately;
this evaluation replay never installs a provider. Use a provisioned `reuse` 6.2.0 and explicit
arguments. Missing tools or failed checks are unavailable/failed evidence, never a compliance pass.

For a change, first record its authority and scope: represented commit, exact files, supplied
holder/year/license, existing third-party notices, excluded/generated paths, rationale, reviewer and
evidence reference. This is a review record, not an automatically authenticated approval. Exceptions
need an owner and review trigger; this workflow introduces no automatic expiry mechanism.

Create a disposable preview from that exact clean source. Keep the original checkout unchanged, copy
only the explicitly selected files and required REUSE metadata/license texts, and reject path
escapes and symlinks. Preserve a byte digest and relevant file modes before editing. In that
preview, for one explicitly selected file:

```sh
cd /path/to/preview
reuse --root . annotate \
  --copyright 'Explicit Declared Holder' \
  --year '2020-2022' --license MIT -- 'src/example.py'
# For data or a byte-sensitive file, add --force-dot-license.
reuse --root . lint --json
```

The holder, dates and license above are placeholders, not a recommendation to claim those rights.
Use direct argv or correct shell quoting and `--` for unusual filenames; do not construct a shell
command by interpolating file names. Do not use recursive annotation as a substitute for selection.
Unknown styles should stop or use a separately reviewed sidecar; do not force a guessed comment
style.

Review the resulting full-index/binary Git diff, added sidecars, exact source base, unchanged
exclusions and re-run checks. New sidecars must be included in the diff, not left invisible as
untracked files. Only the explicit selected change is eligible for application after review. A
manual application can use `git apply --check` followed by `git apply` on the matching clean source;
recheck bytes and source identity immediately before applying. This proposal provides no apply
command, bypasses no review, and grants no blanket write authority.

Before recovery, verify that the reviewed change still applies in reverse and that no intervening
work would be overwritten. `git apply --reverse --check` and `git apply --reverse` recover the
reviewed content. Git tracks executable bits, not all POSIX permissions or ACLs: under a restrictive
umask, a reverse patch recreated the executable fixture as 0700 rather than its recorded 0755. The
qualification explicitly restores captured POSIX modes after reversing the patch, then verifies all
original bytes/modes. Retain appropriate backups for other metadata and do not use a destructive
reset against unrelated work. Discarding a disposable preview is always available before
application.

## Migration and operating integration

Repositories already using REUSE keep their selected metadata, license texts and notices; do not
mass-convert them to Copywrite. Inventory current coverage, identify generated/third-party
boundaries, record uncertain rights as unresolved, and review a small selected patch before
extending scope. Copies and renames carry existing notices until a rights owner supplies a different
disposition. Do not rewrite historical-year records to match a new repository creation date.

Local tasks, editor commands and pre-commit use the existing checks. CI may run those read-only
checks after explicit pinned tool setup; it must not invoke `annotate` on the consumer checkout or
silently install Copywrite. Hosted Actions and fleet rollout were not executed by this issue. An
independent future proposal can revisit automation if reviewed fleet evidence shows a concrete gap
that REUSE cannot handle without another ownership/configuration engine.

## Reproduce the evidence

[The receipt](../evidence/header-workflows/qualification.v1.json) captures actual provider outcomes,
fixture digests, the qualifier digest, exclusions and recovery. Fixtures are authored synthetic
data; embedded holder/year examples make no claims about real contributors. The utility writes only
a requested receipt and disposable fixture copies. It does not scan or annotate a consumer checkout.

After explicitly provisioning the two exact providers from the recorded pins:

```sh
python3 scripts/qualify_header_workflows.py \
  --reuse /path/to/reuse-6.2.0 \
  --copywrite /path/to/copywrite-0.25.3 \
  --output /path/to/header-workflow-qualification.json
```

The controls cover read-only failure/success, positive SPDX metadata, shebangs/executable modes,
spaces, leading dashes, Unicode and newline filenames, historical/multiple owners, sidecars,
unsupported syntax, generated/vendor/fixture/lock exclusions, missing declarations, symlink refusal,
copy/rename preservation, idempotence, preview and explicit-mode rollback. CRLF and unusual names
are Linux data controls; actual macOS/Windows filesystem execution remains unqualified. This is a
bounded workflow evaluation, not a general parser, rights audit, OS sandbox or release approval.
