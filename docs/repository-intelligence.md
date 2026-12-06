# Repository Intelligence semantic validation

Egolint validates the repository-owned records that feed roadmap, decision, and delivery-history
projections. The validator is offline and deterministic: Hygiene owns the source contracts, Egolint
owns semantic rules and normalized diagnostics, and Relay may later orchestrate the released CLI
without reimplementing those rules.

Catalog `0.1.0-alpha.5` consumes the ratified Hygiene ADR policy. Its two ADR contract pins have
`accepted` authority; the roadmap and projection contracts retain their separate `proposed` pins.
Policy acceptance never supplies a consumer decision's human approval or changes its lifecycle.

## Ratified ADR compatibility

The ADR source revision is `a05b14f8b9e2772124f879f818e09a911e996ad8` in `egohygiene/hygiene`. Its
[ratification record](https://github.com/egohygiene/hygiene/blob/a05b14f8b9e2772124f879f818e09a911e996ad8/docs/decisions/RATIFICATION.md)
preserves the original 1.1.0 activation through Hygiene PR #48 and the later human-approved 1.2.0
naming amendment through PR #72. Both current ADR contract entries are active; their accepted
authority comes from those recorded decisions, rather than merged implementation alone.

| Contract                                               | Version         | Authority  | Source revision                            |
| ------------------------------------------------------ | --------------- | ---------- | ------------------------------------------ |
| `egohygiene.architecture-decision/v1`                  | `1.2.0`         | `accepted` | `a05b14f8b9e2772124f879f818e09a911e996ad8` |
| `egohygiene.architecture-decision-policy-reference/v1` | `1.0.0`         | `accepted` | `a05b14f8b9e2772124f879f818e09a911e996ad8` |
| `hygiene.roadmap/v1alpha1`                             | `0.1.0`         | `proposed` | `f598ed659a43dd759d4ede41c27f9e5daf991aa7` |
| `egohygiene.repository-intelligence/v1`                | `1.0.0-alpha.1` | `proposed` | `f598ed659a43dd759d4ede41c27f9e5daf991aa7` |

The current accepted policy is **1.2.0**. Its four-digit naming amendment is recorded in
[Hygiene PR #72](https://github.com/egohygiene/hygiene/pull/72). The original v1.1.0 ratification
remains historical evidence for its exact source revision; it does not make the later schema bytes
identical.

| Source path                                                     | Current 1.2.0 SHA-256                                              | Exact historical 1.1.0 SHA-256                                     |
| --------------------------------------------------------------- | ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| `schemas/architecture-decision.v1.schema.json`                  | `725a7cf58cd0b0454d4d481e8ef72815f29ecca80a5b44da5ce48f7ec6e6b8c4` | `491eae26e498ee311bb37d5eff23a51d682eb687196c80a3df10ac1ce98e04d4` |
| `schemas/architecture-decision-policy-reference.v1.schema.json` | `fdf451cfa38ba666ec579aa75d2acbd52a56b95e73c7437565b79dfcfb689216` | `fdf451cfa38ba666ec579aa75d2acbd52a56b95e73c7437565b79dfcfb689216` |

The current schema files and authority hashes are locked in
[the native catalog](../.config/rules/repository-intelligence.v1.toml) and
[vendored authority](../vendor/hygiene/adr-policy-owner/README.md). The historical ordinary-consumer
tuple is ADR policy `1.1.0` plus reference contract `1.0.0`, both accepted at
`c589587395750cd1c79c6fa0bef010189c547249`. That exact pair remains a supported compatibility
alternative with its historical three-digit records; it must not be mixed with the current owner
authority.

Migration to 1.2.0 updates both ADR entries to the current accepted source and
`policy.source.revision` in the consumer policy-reference JSON, then reconciles canonical IDs,
filenames, headings and links to four digits. Contract IDs, canonical schema paths, diagnostic IDs
and report schema version 1 remain stable; the ADR policy version and schema bytes change. The
validator does not fetch, rewrite or silently upgrade a consumer policy. Existing fixtures exercise
both exact selections and reject mixed or unsupported pins.

Older proposed pins, arbitrary revisions, moving refs and mismatched versions, authority,
repositories or paths produce `EGO-INTEL-CONTRACT-001`. Advisory execution preserves
invalid/incomplete semantics even when findings are nonblocking. Historical replay should retain its
original source and binary rather than re-label that evidence as current conformance.

Relay adoption has its own evidence. [Relay #144](https://github.com/egohygiene/relay/issues/144) is
closed; merged [PR #154](https://github.com/egohygiene/relay/pull/154) adopted exact EgoLint
`72267fd0a371da6d94922cbc6bd3dedddb68df30` in both validation runtimes, and merged
[PR #155](https://github.com/egohygiene/relay/pull/155) forwards declared external ADR references.
That source-pinned adoption does not qualify a later EgoLint candidate. Any repin still refreshes
runtime/source digests and replays owner and ordinary-consumer fixtures separately. Legacy and
unknown ADR coverage remain incomplete; publication, diagram semantics and fleet rollout retain
their own gates.

## Canonical policy-owner selection

Hygiene owns the ADR policy. Policy section 6 forbids Hygiene from declaring inheritance from
itself. Catalog `0.1.0-alpha.5` adds an explicit owner selection for this case; ordinary
repositories keep their existing `policy-reference`.

```toml
[adrs]
state = "present"
decision-directory = "docs/decisions"
index = "docs/decisions/README.md"
known-external-decisions = []

[adrs.policy-owner]
source-revision = "a05b14f8b9e2772124f879f818e09a911e996ad8"
```

The top-level `repository` must be `egohygiene/hygiene`. Retain all supported contract pins; omit
`adrs.policy-reference`. Selecting both modes, using owner mode in another repository, changing
canonical ADR paths, or choosing a moving, abbreviated or unsupported ratification revision is a
contract finding. Hygiene without explicit owner selection also fails, including a self-inheritance
file that otherwise matches the consumer schema. Missing or malformed inheritance declarations in
ordinary consumers still fail.

Owner validation requires regular files at these exact repository paths:

| Authority input                                                 | Validation                                                                                                                        |
| --------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| `docs/decisions/POLICY.md`                                      | Exact accepted-source SHA-256                                                                                                     |
| `docs/decisions/RATIFICATION.md`                                | Exact accepted-source SHA-256                                                                                                     |
| `schemas/architecture-decision.v1.schema.json`                  | Exact accepted-source SHA-256                                                                                                     |
| `schemas/architecture-decision-policy-reference.v1.schema.json` | Exact accepted-source SHA-256                                                                                                     |
| `catalog/contracts.yaml`                                        | Version-1 index identifying Hygiene, with exactly one active public entry per supported ADR contract at its canonical schema path |

The digests and immutable authority revision live in the
[bundled catalog](../.config/rules/repository-intelligence.v1.toml). Missing, modified, relocated or
symlinked authority files produce `EGO-INTEL-CONTRACT-001`. The wider contract index can add
unrelated contracts; its umbrella status does not override the two ADR entries. Later represented
Hygiene commits are supported while these pinned authority bytes and ADR entries remain unchanged.
Changed authority requires a separately reviewed catalog update.

Owner selection uses the global policy without locally registered extensions. Unregistered ADR
extensions still fail. The same metadata, anatomy, lifecycle, human disposition, index, lineage,
evidence and exception checks run in both modes. The owner check cannot approve a decision, waive
legacy source defects, or turn an incomplete corpus into valid evidence.

The validator checks supplied identity and captured bytes offline. It cannot authenticate GitHub
ownership: a trusted caller must bind the declared repository and represented revision to the source
checkout. Reports keep the existing version-1 shape and rule IDs and expose catalog `0.1.0-alpha.5`.
The policy schema adds the optional owner selection; old consumer policies remain compatible. Older
binaries reject the new owner configuration, so rollback must restore the previous policy together
with its pinned binary.

Relay [#144](https://github.com/egohygiene/relay/issues/144) delivered that owner-support handoff
through PRs #154/#155 at the exact source pin above. Future adoption must still choose owner mode
only for Hygiene and replay pinned Hygiene and ordinary-consumer sources through both runtimes. The
synthetic native tests are in
[`adr_policy_owner_pipeline.rs`](../tests/adr_policy_owner_pipeline.rs); public authority fixture
provenance is in the [vendor README](../vendor/hygiene/adr-policy-owner/README.md). The
[immutable Hygiene replay](adr-policy-owner-replay.md) records the isolated owner fix and remaining
migration findings without modifying source records.

## Inputs and outputs

A repository supplies one TOML policy and one represented source revision:

```sh
egolint validate \
  --repository-intelligence ".config/egolint/repository-intelligence.toml" \
  --represented-commit "$(git rev-parse --verify HEAD)"
```

`--represented-commit` accepts only a full lowercase commit SHA, `unknown`, or `not-applicable`. An
exact SHA is resolved from the local checkout; validation never fetches a branch, schema, issue,
pull request, or commit from the network. Shallow or explicitly bounded commit history remains
`incomplete` rather than being reported as complete evidence.

The command continues to write the canonical run report and SARIF. When this policy is selected it
also writes:

```text
.reports/egolint/repository-intelligence.json
```

That version-1 artifact contains the selected profile and contract pins, represented commit, source
coverage, semantic validity, stable rule IDs, effective severities, source locations, remediation,
and exact record counts. Relay and Observatory can decode these fields directly; they do not need to
parse console text. Git diagnostics use the synthetic source path `@git/<full-sha>` plus the
one-based commit-message line.

The composite action exposes matching `repository-intelligence` and `represented-commit` inputs plus
a `repository-intelligence-report` output. If the policy is selected and the input is empty, the
action uses `GITHUB_SHA`.

## Versioned policy

The complete positive policy fixture is
[`tests/fixtures/repository-intelligence/valid/policy.toml`](../tests/fixtures/repository-intelligence/valid/policy.toml).
Its top-level surfaces are:

- `profile`: a stable local name, `blocking` or `advisory` enforcement, and the exact enabled
  Egolint rule IDs;
- `contracts`: immutable versions, authority states, source repositories, 40-character revisions,
  and paths matching the bundled catalog;
- `adrs`: `present`, `unknown`, or `not-applicable`, canonical local paths, and explicitly pinned
  external decision identities;
- `roadmap`: the same adoption state, canonical `ROADMAP.md`, and declared external dependency
  identities; and
- `commit-history`: the same adoption state plus a deterministic maximum commit count.

Only rules named by `profile.enabled-rules` execute. `blocking` preserves each catalog severity and
fails on error/critical findings. `advisory` converts enabled policy failures to warnings while the
dedicated artifact still records semantic status as `invalid` or `incomplete`. Disabled rules
produce no hidden pass claim.

`unknown` is a visible incomplete migration state. `not-applicable` is an explicit repository
assertion. `present` requires the source to exist and validate. This distinction lets a repository
adopt one surface at a time without treating missing ADR history as successful ADR conformance.

A present surface combined with a `not-applicable` represented commit is contradictory evidence: the
focused report is `incomplete`, as it is for unknown evidence or truncated history. The adoption
rule emits its warning only when selected; disabling that diagnostic does not make the source
snapshot complete. All surfaces explicitly `not-applicable` retain `not_applicable` status. An
enabled source-rule failure still takes precedence as `invalid`. These semantic states do not depend
on advisory/blocking enforcement or process exit, and they do not authenticate the supplied
repository identity or revision.

## Rule catalog

The embedded [`repository-intelligence.v1.toml`](../.config/rules/repository-intelligence.v1.toml)
maps every rule to its Egolint owner, Hygiene contract IDs, default severity, and structured
remediation.

| Rule                              | Meaning                                                                                              |
| --------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `EGO-INTEL-CONTRACT-001`          | Exact supported Hygiene versions, authority states, paths, and immutable revisions.                  |
| `EGO-INTEL-ADOPTION-001`          | Explicit source availability, represented commit, and bounded/shallow history.                       |
| `EGO-INTEL-ADR-METADATA-001`      | Safe first front matter, required v1 fields, filename/ID agreement, extensions, and section anatomy. |
| `EGO-INTEL-ADR-LIFECYCLE-001`     | Decision/implementation states, human disposition evidence, verified evidence, and exceptions.       |
| `EGO-INTEL-ADR-INDEX-001`         | Exactly one canonical relative index link per ADR, including terminal history.                       |
| `EGO-INTEL-ADR-LINEAGE-001`       | Resolvable relations and bidirectional accepted supersession.                                        |
| `EGO-INTEL-ROADMAP-STRUCTURE-001` | One v1alpha1 manifest plus unique stable steps, outcomes, and checklist criteria.                    |
| `EGO-INTEL-ROADMAP-STATE-001`     | Metadata/body state agreement, completion claims, and dependency readiness.                          |
| `EGO-INTEL-LINK-001`              | Structural issue, pull request, commit, dependency, and decision references.                         |
| `EGO-INTEL-TRAILER-001`           | Optional `Roadmap-Step:` and `ADR-Ref:` trailers when present.                                       |
| `EGO-INTEL-CYCLE-001`             | Acyclic roadmap dependency and ADR supersession graphs.                                              |

GitHub URLs are validated structurally only. Reachability, visibility, and live state belong to a
separate read-only evidence collector so an offline semantic run cannot leak protected content or
vary with network state.

## Markdown and reference boundaries

ADR anatomy, index links and roadmap records use one bounded Markdown representation. The pinned
`pulldown-cmark` parser supplies source ranges; HTML rendering and its optional dependencies are
disabled. Fenced and indented code, inline code and escaped examples cannot supply required
anatomy, index entries, roadmap metadata or checklist/state records. Examples beside real records
cannot add duplicate graph nodes or edges. Indentation follows Markdown context: an indented list
continuation is not automatically a code block.

Required ADR sections match complete level-two ATX headings in their canonical order; matching
words inside prose, code or another heading level do not count. Duplicate live required sections
fail. Source ranges preserve byte offsets and line breaks, including Unicode prose, and diagnostics
refer to the original source. Roadmap metadata must be a real named HTML comment. Real field
markers may retain code-formatted values such as `` **State:** `Complete` ``.

HTTP evidence uses bounded ASCII URI grammar: HTTP(S), a nonempty DNS/IPv4 or bracketed IPv6 host,
an optional numeric port, and valid percent escapes. Encoded path spaces are supported. Userinfo,
raw whitespace/control characters, encoded controls, backslashes, invalid hosts/ports and malformed
escapes fail. Canonical GitHub issue/PR URLs additionally require HTTPS on literal `github.com`, a
valid nonempty owner/repository and a positive decimal number. Commit evidence requires the full
40-character lowercase hexadecimal revision. Issue/PR/commit targets retain the existing exact-path
boundary: query strings, fragments, extra segments and encoded identity separators are not canonical
references. Roadmap shorthand uses the same owner/repository and positive-number rules.

These checks are offline and do not normalize identity, fetch destinations, establish reachability,
or authenticate a human approval. Malformed-link diagnostics name the field/kind without copying
its URL payload. Human disposition, exceptions and policy-owner authority retain their independent
checks. The accepted ADR pins, proposed roadmap authority, rule IDs and version-1 reports are
unchanged. The native CLI controls in `tests/adr_policy_owner_pipeline.rs` cover paired real/literal
records, valid/malformed references, deterministic locations and preservation of consumer files.

## Fixtures and trust boundary

Positive fixtures include a proposed ADR, a valid accepted/superseded pair, a two-step roadmap,
local and declared external references, and valid commit trailers. Hostile fixtures cover invalid
lifecycle authority, duplicate and dangling ADR identities, index drift, malformed URLs,
inconsistent roadmap states, missing dependencies, malformed trailers, and both graph cycle types.

Ratification regressions additionally cover every contract-pin field, old and moving policy
references, independent draft-contract authority, deterministic mismatch reports, and an implemented
accepted decision without explicit approval. An implemented proposal may remain proposed. The native
checks can be repeated with `cargo test --locked --lib repository_intelligence`.

Repository-owned Markdown remains canonical. The JSON report is generated evidence and must not be
edited into a competing decision or roadmap source.

## Collection coverage compatibility (alpha.2)

Hygiene's
[coverage contract](https://github.com/egohygiene/hygiene/blob/639a003d5ddc4d242c2cf190eeb59a9fc522d199/docs/ecosystem/REPOSITORY_INTELLIGENCE_COVERAGE.md)
and Observatory #25 distinguish uncollected, denied, partial, observed-empty, observed, failed and
explicitly not-applicable domains, separately from freshness. EgoLint now accepts the following
**additional exact pin** for source validation:

```toml
[[contracts]]
id = "egohygiene.repository-intelligence/v1"
version = "1.0.0-alpha.2"
authority = "proposed"
source-repository = "egohygiene/hygiene"
source-revision = "639a003d5ddc4d242c2cf190eeb59a9fc522d199"
source-path = "schemas/repository-intelligence.alpha2.schema.json"
```

Replace the existing Intelligence entry when selecting this version; do not add a duplicate contract
ID. Every coordinate must match. The supported alpha.1 pin above remains valid; ADR and roadmap
pins, authority and validation stay unchanged. Catalog `0.1.0-alpha.3` introduced this
compatibility; `0.1.0-alpha.5` retains it. Source-policy/report envelopes remain version 1. Merge
status does not ratify the proposed Intelligence contract.

After collecting a projection, run the native, read-only coverage check:

```sh
egolint intelligence validate-coverage --input collected-projection.json
egolint schema intelligence-coverage-report
```

The library equivalent is `egolint::intelligence_coverage::validate_coverage`. It consumes at most 4
MiB of captured JSON, performs no network or provider access, and emits JSON on stdout without
writing files or executing repository code. The CLI accepts regular files only and rejects symlinks.
Relative paths resolve against `--workspace`; errors never echo the supplied path or JSON payload.
Duplicate JSON keys fail closed. Output is deterministic across capture paths and record order; no
wall-clock timestamp is introduced.

This command's explicit report `scope` is **`collection-coverage`**. It checks exact input version,
root-domain context, all nine coverage domains, required fields, fixed reason/freshness
combinations, UTC observation times and their upper bound, and contradictions between claims and
represented root entities or events. It reads allowed combinations from the checksum-verified owner
schema. Inventory and lifecycle history remain separate. External records do not count as
observations of the root repository. It does not certify the complete Hygiene projection schema,
graph relationship semantics, source truth, authorization, provider pagination, freshness policy, or
policy conformance.

The owning Hygiene schema/graph check and EgoLint's existing source lint are therefore still
required. A valid coverage report means the supplied claims are consistent; it cannot prove that a
provider was actually queried. In particular, `partial`, `unavailable`, `uncollected`, `failed`, and
stale empty observations never establish a current zero. Only a collector with a complete authorized
inventory may assert `observed` or `observed_empty`.

| Input/result                                             | Report                                                                   | Exit |
| -------------------------------------------------------- | ------------------------------------------------------------------------ | ---- |
| Supported alpha.2 claims, including partial/uncollected  | `status: valid`, `coverage: explicit`, all claims preserved in `domains` | 0    |
| Alpha.1 without coverage                                 | `status: valid`, `coverage: legacy_unknown`, `domains: null`             | 0    |
| Malformed, unsupported, missing or contradictory claims  | `status: invalid`, fixed diagnostic, no claims                           | 1    |
| Private/internal/unknown visibility or protected records | `status: unavailable`, fixed diagnostic, no identities/counts/claims     | 2    |
| Unreadable, non-regular or oversized file                | Fixed bounded input error                                                | 2    |

Exit 0 is not a publication or completeness grant. An alpha.1 graph may contain many records but
cannot acquire inferred collection completeness. Attaching alpha.2 coverage under alpha.1 is
rejected. Failed reports preserve no partial claims; diagnostics contain fixed codes only, without
attacker-controlled keys, provider messages, URLs, repository names or counts. Even denied inputs
return only the public owner-contract identity and pin, never their repository identity.

The [source lock](../.config/rules/repository-intelligence-coverage-sources.v1.json) records the
exact revision and hashes for the two unchanged owner schemas, graph vocabulary, coverage
specification, legacy fixture and eight alpha.2 fixtures. Only contracts and public synthetic
fixtures are bundled; no sibling implementation is copied. The runtime verifies its embedded
contract bytes before evaluation. The report schema is generated in CI and the Cargo package
includes every input.

### Relay adoption checkpoint

For Relay #115, and the subsequent #112/#113 collection/build integration:

1. Pin the reviewed EgoLint revision and packaged source digests. Select the exact alpha.2
   alternative above in the source policy, retaining the accepted ADR pins.
2. Validate the immutable ADR/roadmap corpus using the existing
   `validate --repository-intelligence ... --represented-commit ...` command.
3. Assemble captured projection input, run Hygiene's full schema/reference graph checks, and invoke
   `intelligence validate-coverage`. Consume its JSON report and exit code directly, without parsing
   console descriptions.
4. Feed that same validated input to the pinned Observatory alpha.2 normalizer. Repin Relay's
   existing renderer to display domain uncertainty before enabling publication. Replay both legacy
   and alpha.2 cases; never relabel payloads or treat `legacy_unknown` as complete coverage.

This checkpoint supplies validator compatibility. Collector integration, renderer repinning,
consumer adoption and deployment remain Relay-owned follow-up work.

## Four-digit naming adoption — policy v1.2.0

The default catalog `0.1.0-alpha.5` selects immutable Hygiene
`a05b14f8b9e2772124f879f818e09a911e996ad8`, with four-digit canonical IDs and matching
filenames/headings. A three-digit canonical record fails the metadata rule under this selection. The
earlier exact v1.1.0 ordinary-consumer pins remain explicit compatibility alternatives; selecting an
unsupported or mixed source still fails closed.

Historical commit trailers retain their original spelling. Under v1.2.0 only, a three-digit trailer
may resolve to its number-preserving four-digit target when that target actually exists locally or
is explicitly declared externally. This does not invent a record, acquire another repository or
grant authority. Current records and authoring examples use four digits.

Owner authority fixtures bind the new policy, ratification and schema bytes. Rollback uses the prior
complete policy/EgoLint/Relay selection together. Naming migration does not supply a decision's
missing approval or publication evidence.
