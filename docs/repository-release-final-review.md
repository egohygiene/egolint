# Current-v1 release acceptance handoff

Status: **approved for source-documentation merge; issue #29 remains open**. This handoff adds fresh
native source and actual package evidence to the existing
[acceptance ledger](repository-release-acceptance.md). It proposes how to assess the final
cumulative candidate; it does not dispose of the historical acceptance clause, mark an old PR green
or publish a product.

## Approved merge and retained evidence

The owner authorized this documentation merge alongside the tool audit and Rust adapters. The merge
candidate is reconciled against main `dd333e63b4b41aec83226a8233a449645d416838`. The receipt below
remains bound to its original source and observation; it is not retimed to this candidate. The
thirteen successful checks recorded on `48df7ca323d3f9d597164d9ab84c395df2b370ec` likewise qualify
that documentation head. No hosted CI or Dogfood run is performed for this reconciliation. Fresh
local schema, source-planner and native release checks are separate evidence.

Approval to merge this source handoff does not turn unavailable historical runs into greens or
dispose of #29's literal historical wording. That issue and #5's publication/adoption gates remain
open for their stated scope.

## Qualified source and actual artifact

The source is `31aa222490c6849286cd1801c10f6b8b075698d8`, tree
`0cfa31669e2ad6fa242e70845c5697c5a7cf9296`, on Linux x86-64 with Rust/Cargo `1.85.1`. Compared with
the previously qualified implementation `7387cd7a2b034a24373fbf24faa0a177a2f64204`, only the
acceptance ledger and continuity differ. Runtime, schemas, source locks, fixtures, workflow,
version, dependencies and policy bytes are unchanged.

The [machine-readable receipt](evidence/2026-12-06-release-current-v1.json) records newly observed
source, crate, extracted executable and consumer digests. The real 250-file crate contains all 25
release fixtures; 248 payloads match their source bytes. Cargo's transformed manifest and clean
source metadata are checked separately. A separate extraction is compiled and exercised outside the
producer checkout. This is an actual local package, not a signed release or an admitted downstream
distribution pin.

| Qualification                                 | Actual bounded result                                                                                                                                                                                 |
| --------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Exact Aether/Hygiene source lock              | Original immutable bytes and digests validate; no authority or pin changes.                                                                                                                           |
| Source focused tests                          | Three real self-consumer, seven matrix and four Task/workflow pipeline tests pass; zero failed/ignored.                                                                                               |
| Golden coverage                               | Existing nine profiles and six states retain 54 independently authored expected focused projections, cross-language/version drift, no-runtime and hostile entrypoint controls.                        |
| Source planner                                | Five Python CLI tests pass, including exclusive output, metacharacters and no-source-mutation controls.                                                                                               |
| Actual package and extracted replay           | Package builds/verifies; the same 14 Rust and five Python tests pass from the extracted crate.                                                                                                        |
| Extracted executable against real self source | Exact clean detached source at the revision above; seven release checks pass with advisory enforcement, complete validation and zero release findings. Native aggregate exit is 0 with zero findings. |
| Publication boundary                          | Focused report retains `network_access: not_performed` and `external_publication: not_verified`; no release task, engine runtime, workflow dispatch, tag or registry operation is executed.           |

The native self-consumer invocation inspects actual source through the extracted CLI. It does not
run MegaLinter or establish full-engine, installed-distribution, release-signing or fleet
acceptance. Existing source and package results in the ledger retain their original producer,
consumer, executable and observation clocks. In particular, Mantle's earlier seven release passes
remain separate from its aggregate exit 1 and 222 other findings.

## Original acceptance mapped to current proof

| Original criterion                                            | Evidence available                                                                                                          | Disposition at this handoff                                                                                                           |
| ------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Nine repository profiles and complete state matrix            | Source and extracted native tests exercise the existing 54 focused goldens.                                                 | Current-v1 source/package coverage demonstrated; no new matrix or linter engine.                                                      |
| No external registry/deployment claim                         | Actual focused report and positive/hostile native tests retain explicit publication boundaries.                             | Demonstrated; keep the boundary unchanged.                                                                                            |
| Advisory-to-required rollout without false conformance        | Existing expected reports keep semantic/check state, effective enforcement and process exit distinct.                       | Demonstrated; an advisory pass is not a release or fleet decision.                                                                    |
| Real EgoLint self-dogfood                                     | Actual source-backed tests and extracted CLI self invocation pass seven release checks.                                     | Native current-v1 self-consumption demonstrated. Full canonical CI and Dogfood on the final review head remain separately observable. |
| Every checkpoint issue complete and every checkpoint PR green | Historical scope and disposition remain in the ledger; fresh provider observations below still lack old final-head records. | **Literal historical clause is not satisfied by this handoff.** Later greens do not create old runs.                                  |
| Former #69 final PR CI/Dogfood and cumulative review          | This draft is the cumulative review candidate. Normal PR CI and Dogfood should evaluate its actual final head.              | Pending exact-head provider results and owner review; no earlier head's result is substituted.                                        |
| Former #69 package content and publication safety             | Actual clean crate inventory, extracted tests, extracted CLI and unchanged owner inputs.                                    | Local package/source proof demonstrated; release #5 remains separate.                                                                 |

No issue checkbox or disposition is changed by these documents. Consolidating former #68/#69 did not
accept their capability. The historical instruction to move PR #64 out of draft describes an already
merged PR; this handoff neither reopens it nor rewrites its recorded disposition.

## Historical provider evidence remains unavailable

At `2026-12-06T17:16:25Z`, each final head below returned zero check-run, Actions-run and
commit-status records. This is the available provider-record boundary, not a failed-run result or
proof that an old run never existed.

| Historical PR                                          | Exact final head                           |
| ------------------------------------------------------ | ------------------------------------------ |
| [#109](https://github.com/egohygiene/egolint/pull/109) | `8c524bd1e8155e241220ef3ccd6f606975624d3d` |
| [#110](https://github.com/egohygiene/egolint/pull/110) | `98bb81b2eb75a8dd65b1ed1e8ae460bb0f3cb346` |
| [#111](https://github.com/egohygiene/egolint/pull/111) | `c869b58456efd8417f6cc9ef2a4c0ed6e5e5b0cb` |
| [#113](https://github.com/egohygiene/egolint/pull/113) | `9c123f82e8918b5064202d5c42a139e4ab3c1781` |

The twelve successful checks on implementation `7387cd7` remain evidence of that source, including
native rule-pack checks on Linux/macOS/Windows and both image jobs. They do not become
historical-checkpoint greens or prove every installed CLI and consumer on every platform.

## Proposed acceptance reconciliation

The owner can review a concrete cumulative candidate with current native, artifact and exact-head
CI/Dogfood evidence while retaining unavailable old records explicitly. If that is accepted as the
current source-completion boundary, record the deliberate disposition of the historical wording in
#29. This is a proposal for that review, not an automatic waiver or completed issue. If the original
wording is retained, leave #29 open for its remaining evidence.

Neither choice requires another validator, release engine, changed fixture expectations, relaxed
policy or retimed receipt. Signed distribution, protected release configuration, successful
rehearsal of its exact source, registry acceptance and Empathy plus another consumer's digest-pinned
adoption stay under [#5](https://github.com/egohygiene/egolint/issues/5). Successor #76 remains
separate. Empathy #110's direct bootstrap/runtime hold is not lifted by this source handoff; native
self use is not its full consumer adoption.

## Reproduce the bounded proof

Use a clean producer checkout at the full revision above and the pinned Rust toolchain. Keep
build/extraction outputs in caller-selected task directories. These commands inspect source and
local archives; they do not run release tasks:

```sh
source_revision="31aa222490c6849286cd1801c10f6b8b075698d8"
test "$(git rev-parse --verify HEAD)" = "$source_revision"
rustc --version --verbose
python3 scripts/validate_repository_release_sources.py
cargo test --locked --test repository_release_dogfood \
  --test repository_release_matrix --test repository_release_pipeline
python3 -m unittest discover --start-directory tests \
  --pattern test_repository_release_plan.py
cargo package --locked
```

Check the actual crate inventory and source/VCS digests before extracting. In a separate extraction,
run the same native tests with `--manifest-path`, then the five planner tests from its own `tests`
directory. Invoke the newly built extracted CLI directly against the exact detached self-consumer
checkout:

```sh
"${EXTRACTED_EGOLINT:?select the verified extracted executable}" \
  --workspace "${SELF_CONSUMER:?select the exact clean source checkout}" validate
```

Read the focused release report, normalized run JSON and SARIF separately from the process exit.
Preserve executable, artifact, selected input and report digests in the receipt. Do not copy private
paths or raw reports into public source, use a mutable engine image to infer distribution proof, or
label a different final candidate as the tested source.
