# Optional diagnosis and claim validation

These offline, observe-mode commands validate explicitly declared source. They do not run arbitrary
repository code, infer adoption or certify a claim's truth. Default linting remains independent of
this optional Python worker.

Install the reviewed optional Python dependencies from
[`requirements.txt`](../integrations/governed/requirements.txt) in a separate environment. Select
its interpreter explicitly; EgoLint never installs it.

The requirements include the RFC3339 and URI format validators used by the selected schemas. Missing
required format support returns unavailable input; the worker never silently disables date-time or
URI validation. The strict runtime requirement also applies to private records.

```sh
egolint --workspace /path/to/repo governed diagnosis \
  --declaration diagnosis-capability.json --as-of 2026-12-13T00:00:00Z \
  --source-revision FULL_40_HEX_SHA --python /path/to/venv/bin/python
egolint --workspace /path/to/repo governed claims \
  --declaration claim-selection.json --as-of 2026-12-13T00:00:00Z \
  --source-revision FULL_40_HEX_SHA --python /path/to/venv/bin/python
```

Diagnosis selection uses the exact retained Hygiene capability dialect and applicability/opt-out
semantics. Claim selection is the small EgoLint carrier
`{"schema":"egolint.claim-selection/v1","claims":["claims/one.json"],"projections":[]}`. Each claim
uses Hygiene's retained claim-provenance schema. A projection item has exactly `claim`, `path`,
`state`, `sha256`; hashes bind exact local bytes. The declared UTC clock never refreshes old
observations. An explicit source revision checks the represented record/claim; it does not infer Git
freshness.

The [selection manifest](../.config/rules/governed-contracts.v1.json) binds every retained owner
file by immutable revision and SHA-256. Hygiene owns policy and reference classification; Aether
owns the diagnosis record schema/template. Those upstream inputs retain their proposed/unreleased
status. Vendored files are read-only owner inputs, not permission to revise policy in EgoLint.
Script bytes retain their upstream hash pins; executable modes follow EgoLint's portability rule.
The archive explicitly selects the 19 owner files so local Python bytecode caches cannot become
release inputs.

The adapter admits bounded regular files through directory handles without following symlinks. It
refuses aliases, duplicate members, special files, unsafe traversal, remote schema references and
unsupported contracts. Limits are 1 MiB per file, 8 MiB total, 128 records, 512 directory entries
and 16 path levels. The native wrapper stages embedded trusted worker/owner bytes in a private
temporary directory, captures at most 256 KiB and enforces a 30-second deadline. Python 3.11+ and a
POSIX no-follow filesystem interface are required. These bounds are not an OS-wide sandbox for
arbitrary trusted interpreters.

Diagnosis validation checks registered schema formats, ten section headings, evidence/hypothesis IDs
and references, confirmed-cause evidence, redaction markers, supersession cycles and declared index
digests. `--index RELATIVE` checks exact deterministic index bytes when the declaration selects a
tracked index; it never rewrites it or collects telemetry. Missing records, opted-out, blocked,
unknown and unavailable states remain distinct. Valid structure never becomes a healthy-repository
verdict.

Claim validation delegates state classification to the exact owner reference, then checks source
revision, public local evidence hashes and projection state/ bytes for drift. Private evidence need
not be published to pass structural validation. No claim command, benchmark or provider query
executes.

Reports are local/private and contain bounded rule identifiers. Only the separate `public_summary`,
filtered through Hygiene's retained allowlist, is eligible for later reviewed publication; no upload
is implemented. Raw records, failure values, evidence payloads and interpreter stderr are never
copied into that summary. Observe-mode findings return zero; unavailable configuration returns two.
Review the report status and findings rather than treating exit zero as policy acceptance.

## Run and inspect a private report

Add `--write-report` to either command to write `.reports/egolint/governed-diagnosis.json` or
`.reports/egolint/governed-claims.json` and print only a bounded status summary. The default stdout
JSON interface remains available. Explicit report writing invalidates only that command's previous
observation before starting the worker, rejects symlink destinations and writes mode0600 files on
the supported POSIX host. Existing source files, other command reports and directory permissions are
preserved. Keep these reports local; arbitrary projection filenames are not suitable public
telemetry.

`egolint schema governed-report` prints the carrier schema. New reports include the explicit
evaluation clock and optional represented source revision; older v1 observations may omit that
metadata, which remains unknown. Diagnostic input kinds and zero-based indices identify declared
claims, projections, evidence bindings or sorted diagnosis records without retaining record IDs or
restricted record paths. JSON structure never establishes substantive truth or publication approval.

The optional task invokes the same native command with environment-data arguments:

```sh
task governed:check FAMILY=diagnosis DECLARATION=diagnosis-capability.json \
  AS_OF=2026-11-14T00:00:00Z PYTHON=/path/to/venv/bin/python INDEX=diagnosis-index.json
```

Set `WORKSPACE` and `SOURCE_REVISION` explicitly when needed. No task or Action installs Python
dependencies automatically. The [synthetic examples](../examples/governed/README.md) include a
complete record, exact tracked index, claim selection and projection.

## Local public evidence copies and documentation sections

The pinned owner claim dialect permits public HTTPS references, not `repo:` locators. An optional
selection-level `evidence` array maps `{claim, evidence, path}` to an owner claim ID, its evidence
ID and an explicit bounded local copy. The adapter compares those bytes with the **owner record's**
SHA-256. It never downloads the HTTPS source, authenticates origin or reads a restricted handle.
Restricted/unavailable evidence cannot acquire a public local binding. Without a binding, external
bytes remain unverified by this adapter; owner classification still applies.

Projections still support complete-file hashes. An optional `section` selects one unique pair of
line-delimited `<!-- egolint:claim:NAME:start -->` / `<!-- egolint:claim:NAME:end -->` markers.
`NAME` uses lowercase letters, digits, dots, underscores or hyphens, up to64 bytes. Hash the exact
bytes between marker strings, including adjacent line breaks. Multiple support tables, badges or
benchmark summaries can therefore share a document without unrelated edits invalidating every
projection. Missing, repeated or reversed markers are unavailable input; changed selected bytes or
state mismatches remain findings. The adapter does not infer a claim from authored prose or rewrite
the document.

## Opt-in Action

Select root Action `command: diagnosis` or `command: claims` with `governed-declaration`,
`governed-as-of` and a trusted absolute `governed-python` outside the consumer checkout. Optional
`governed-source-revision` and diagnosis-only `governed-index` forward unchanged to the CLI. The
interpreter invocation preserves virtual-environment selection; the Action checks both its path and
resolved target. Use a separately provisioned, reviewed environment containing the pinned optional
requirements. No consumer code or dependency installer runs during the check.

These commands expose `exit-code` and a `governed-report` path only after a completed observation;
configuration/runtime failures never advertise an existing fallback file. They do not produce a
canonical run/SARIF report or enable retention. The private JSON stays off stdout. Lint
configuration, profiles, ratchet/enforce and image options do not apply to these explicitly scoped
observe commands. Empty record sets remain `no-records`; missing runtime/configuration remains
unavailable or a process failure. Preserve the source pin and actual source revision when assembling
later Intelligence evidence, and review only Hygiene's allowlisted summary for an authorized public
projection.

The [manual workflow example](../integrations/github/governed.example.yml) checks out consumer and
immutable producer separately. Its explicit setup step provisions optional requirements in a
runner-owned virtual environment before invoking the Action. Copying the workflow enables only
manual dispatch; the check itself performs no installation or publication.

The source controls cover owner fixture parity, invalid formats, expiry, supersession, privacy
markers, alias/link/FIFO refusal, digest/index drift and source-revision mismatch. Canonical policy
release/ratification, consumer adoption and substantive evidence review stay with issues #50/#46 and
the [foundation roadmap](https://github.com/egohygiene/.github/issues/96).

ADR not required: these bounded optional adapters reuse the existing native host capture boundary
and canonical owner contracts without changing authority.
