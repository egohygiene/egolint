# Secret detection and private evidence

EgoLint **adapts Betterleaks 1.7.3** as the single default offline token detector in the fast,
holistic and security profiles. This is the exact provider in the pinned MegaLinter v10.0.0 catalog;
it is not an implicit upgrade to the latest release. [ADR-0007](proposals/ADR-0007-betterleaks.md)
records the proposed decision. Source implementation and qualification do not supply human ADR
acceptance, image qualification or publication approval.

## Ownership and comparison

| Provider                    | Selected responsibility                                       | Default behavior and tradeoff                                                                                                                                                                                                                      |
| --------------------------- | ------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Betterleaks 1.7.3, MIT      | Offline token detection; explicit local Git-history detection | Default owner, with a pinned 412-rule policy and private-output adapter. Contextual Expr filters and embedded token-rarity support can reduce noise; these heuristics can also miss findings.                                                      |
| Gitleaks 8.30.1, MIT        | Comparison and migration reference                            | MegaLinter v10 removed this provider. Its 222-rule default found the authored ordinary/history controls but excluded the authored lockfile. Rule counts are not a precision ranking.                                                               |
| Secretlint 13.0.4, MIT      | Explicit optional file-context inspection                     | Recommended preset overlaps token detection. Default message masking did not remove the original source from JSON. It has no Git-history backend.                                                                                                  |
| TruffleHog 3.96.0, AGPL-3.0 | Explicit optional specialized/historical discovery            | Default verification and update behavior need controls. Checked-in arguments disable both. Raw JSON includes values; a historical probe still attempted network syscalls under denial. Verified discovery is not part of the default offline gate. |

Secretlint and TruffleHog remain configured but disabled by default. Enable a supplementary provider
only for a specific scope; its overlapping findings do not become a second canonical owner. Their
raw reports and logs remain private and may contain values or source. Do not upload them. EgoLint's
existing normalizer emits whitelisted findings instead of provider messages, snippets, attributes or
commit metadata. That does not retroactively sanitize an optional provider's raw files.

The inspected latest Betterleaks release was 1.10.1; this change retains the qualified 1.7.3 engine
tuple. Each provider carries its own dependency and supply-chain surface. Existing full-image
contents and licenses remain present even when a scanner is disabled. No new scanner executable is
installed by this change.

## Pinned policy and output boundary

The [provider manifest](../.config/security/betterleaks/provider.v1.json) records the immutable
source, license, official host-qualification archive/executable sizes and digests, rule snapshot
digest and owned-policy digest. The MIT license accompanies the retained upstream snapshot.
`scripts/update_betterleaks_policy.py` projects the checked-in `.betterleaks.toml`; `--check`
detects drift. It retains the exact 412 detector definitions and their contextual filters, replaces
the upstream global prefilter, and never uses `extend.useDefault`. Authored lockfiles, tests,
examples and documentation remain in scope. Only Git metadata and generated runtime/cache reports
are globally excluded. Individual pinned detector heuristics remain visible in the rules snapshot.

The full-image profile selects `.config/security/betterleaks/adapter.py` through MegaLinter's
supported executable-list override. The adapter checks version and policy identity, forces
`--validation=false` and `--redact=100`, captures bounded raw JSON privately, and publishes only
bounded rule/location observations as JSON or SARIF. Secret, Match, Fragment, Attributes, author,
commit message and raw diagnostics never pass through that projection. Logs contain fixed status and
finding counts. Missing/wrong providers, malformed/partial output, contradictory exits, timeouts and
unsafe destinations remain errors, not clean reports.

MegaLinter flattens a project subprocess's error exit into its ordinary finding exit. The adapter
therefore emits an explicit SARIF invocation success/failure record, which MegaLinter's pinned
reporter preserves. EgoLint requires that execution record for Betterleaks. A failed or missing
record remains an execution error and partial evidence, including under Observe; it cannot be waived
as ordinary detection debt.

The adapter allows 30 seconds for version detection and scanning together, at most 2 MiB of combined
provider stdout/stderr and 16 MiB of private raw JSON, and at most 20,000 observations. It kills its
process group on deadline/output failure. These process controls are distinct from the container's
filesystem/network isolation.

Automatic native ignore files, baseline files and inline `gitleaks:allow` comments are not accepted
by this owned scan. Use EgoLint's existing reviewed, expiring [suppressions](suppressions.md) when a
specific normalized finding warrants an exception; the finding and its disposition remain visible.
Consumers needing a different detector policy must explicitly opt out of this owner and review a
separate integration. A mutable consumer default catalog cannot silently change the owned rules.

## Working tree, history and verification

Four exact known-public source pins recognize detector literals and recorded digests. Their complete
expected SHA-256 values are owned by the provider manifest:

| Exact source path                                         | Only recognized rule                     | Manifest digest field              |
| --------------------------------------------------------- | ---------------------------------------- | ---------------------------------- |
| `.config/security/betterleaks/.betterleaks.toml`          | `aws-amazon-bedrock-api-key-short-lived` | `canonical_rules_sha256`           |
| `.config/security/betterleaks/upstream.v1.7.3.toml`       | `aws-amazon-bedrock-api-key-short-lived` | `upstream_rules_sha256`            |
| `.secrets.baseline`                                       | `generic-api-key`                        | `baseline_content_sha256`          |
| `integrations/diagram-validation/provider-inventory.json` | `generic-api-key`                        | `diagram_inventory_content_sha256` |

Directory scans require the same complete bytes and source identity before and after execution. Git
scans hash the blob at the finding's actual commit; restoring the current worktree cannot hide a
historical finding. Changed bytes, other paths and other rules remain reportable. The baseline's
stored SHA-1 fingerprints and the provider inventory's package-file SHA-256 digest are public
metadata, not validated credentials. This classification does not modify the diagram provider
artifacts or waive other content. Safe reports retain `known_public_source_matches` explicitly.
Provenance digests use neutral typed records rather than credential-like map assignments. These
controls add no blanket fixture, vendor or rule exclusions and prove no general secret absence.

MegaLinter's pinned default invokes Betterleaks in `dir` mode. It inspects available working-tree
files, including untracked files; a successful directory scan is not Git-history coverage. The fast
profile still uses this project scanner, alongside other changed-file tools. MegaLinter's explicit
PR-commit scan switches to `git` mode. The adapter also supports a deliberate local history scan
from the repository root:

```sh
python3 .config/security/betterleaks/adapter.py git . \
  --report-format sarif --report-path .reports/egolint/betterleaks-history.sarif
```

The fixed `/usr/bin/betterleaks` executable must be the reviewed 1.7.3 engine installation. A source
checkout does not install it automatically. Git mode disables external diffs, text conversion and
signature display, plus hooks, fsmonitor, global/system configuration and replacement objects. It
fixes `GIT_NO_LAZY_FETCH=1` and first requires a successful `/usr/bin/git --no-lazy-fetch --version`
feature probe. Unsupported Git fails with explicit execution evidence before scanning; it cannot
fall back to fetching missing promisor objects or invoking a consumer SSH command. Git 2.52.0 is the
qualified host implementation; the unbuilt image's Git feature remains unqualified. Only supported
local revision ranges are accepted. Available refs and the bounded scan determine history coverage;
shallow clones and timeouts never establish complete history. No remote source backend is exposed by
this adapter. Upstream supports additional remote adapters, including GitHub, GitLab, S3 and Hugging
Face; those are outside this local contract.

Betterleaks live validation is opt-in upstream and is explicitly forbidden here, even if a caller
passes a validation flag. Retained rule validation expressions are inert in this mode. TruffleHog
verification is also explicitly disabled in checked-in arguments. No result is labeled verified,
valid or revoked. Live validation needs separately authorized network access and a reviewed
workflow; enabling a tool or `network=bridge` does not implement or authorize that workflow.

The container invocation retains the configured default `network=none`. The Python adapter itself
does not install an OS network sandbox. Its cleared environment and disabled validation are useful
controls, not a general network prohibition.

## Qualification and cost

The [Git-boundary follow-up receipt](../evidence/secret-scanners/git-boundary.v1.json) records the
fresh wrapper identity and actual signature-verifier/promisor-fetch regressions, entrypoint modes
and owned-source scan. Earlier comparison and qualification receipts retain their original source
attribution; they do not establish this later wrapper identity.

The [comparison receipt](../evidence/secret-scanners/comparison.v1.json) contains 24 bounded
observations: invented positive, placeholder, documented-regex false-positive, lockfile, nested-test
and removed-history cases across four providers. Secretlint history is explicitly not applicable.
Source and Git bytes remain unchanged. Betterleaks found every authored positive and rejected both
authored negatives. This small corpus is not a detection recall/precision claim.

The comparison harness applies an inherited Linux x86_64 seccomp network-syscall denial and traces
the result. The Betterleaks probes attempted zero network syscalls. The TruffleHog history probe
attempted seven, all denied. No real credential or live API verification was used. This harness is
distinct from the product runtime's container boundary.

With tracing and denial enabled, Betterleaks took 299–492 ms, Gitleaks 410–534 ms, Secretlint
378–533 ms and TruffleHog 2,924–4,001 ms on the small authored cases. These are measured fixture
observations, not production-repository benchmarks. Betterleaks' official Linux x86_64 archive is
9,859,140 bytes and its host executable is 23,978,168 bytes. That executable was already present in
the selected MegaLinter catalog; this policy change adds owned rule/configuration/adapter source.
Full-image builds, image-size delta, non-Linux hosts and hosted Actions were not qualified.

Repeat the bounded comparison after separately provisioning the manifest-pinned binaries and the
lockfile-pinned Node packages:

```sh
python3 scripts/update_betterleaks_policy.py --check
python3 scripts/qualify_secret_scanners.py \
  --tools /path/to/reviewed-tools \
  --secretlint /path/to/node_modules/.bin/secretlint \
  --secretlint-config /path/to/.secretlintrc.json \
  --output /path/to/private-review/comparison.json
```

`tests/fixtures/secret-scanners` documents the temporary-data generator. The adapter tests
separately exercise actual provider redaction/history and hostile output/error boundaries. The
native `secret_scanner_pipeline` test proves that provider values and metadata are absent from
normalized Run JSON and SARIF. A command-level adapter proof does not establish full
MegaLinter-image execution.

## Migration and rollback

Replace `REPOSITORY_GITLEAKS` with `REPOSITORY_BETTERLEAKS` in v10 integrations, select the owned
policy/adapter, and regenerate the image policy. The old `.config/security/gitleaks/.gitleaks.toml`
is retained as an unused compatibility artifact; its mutable `useDefault` inheritance is not the
default Betterleaks policy. Native `.gitleaksignore`, baseline and inline allow rules need explicit
reviewed EgoLint suppressions, not silent import. Betterleaks-only Expr filters are not a promise
that the projected policy can be handed back to Gitleaks unchanged.

To reverse this choice, disable `REPOSITORY_BETTERLEAKS`, restore a reviewed immutable prior engine
and policy tuple, and qualify that replacement against the same controls. Do not turn provider
failures into a successful empty report. No scanner alone proves that a repository has no secrets.
