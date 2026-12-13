# Optional diagnosis and claim validation

These offline, observe-mode commands validate explicitly declared source. They do not run arbitrary
repository code, infer adoption or certify a claim's truth. Default linting remains independent of
this optional Python worker.

Install the reviewed optional Python dependencies from
[`requirements.txt`](../integrations/governed/requirements.txt) in a separate environment. Select
its interpreter explicitly; EgoLint never installs it.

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

The source controls cover owner fixture parity, invalid formats, expiry, supersession, privacy
markers, alias/link/FIFO refusal, digest/index drift and source-revision mismatch. Canonical policy
release/ratification, consumer adoption and substantive evidence review stay with issues #50/#46 and
the [foundation roadmap](https://github.com/egohygiene/.github/issues/96).

ADR not required: these bounded optional adapters reuse the existing native host capture boundary
and canonical owner contracts without changing authority.
