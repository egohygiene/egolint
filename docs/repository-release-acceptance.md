# Current-v1 release capability acceptance

This ledger reconciles [issue #29](https://github.com/egohygiene/egolint/issues/29) against
source-qualified main `7387cd7a2b034a24373fbf24faa0a177a2f64204`, observed on 2026-12-06.
The dated sections retain their original implementation pins, failures and qualification boundaries.
Former checkpoint tickets [#68/#69](https://github.com/egohygiene/egolint/issues/29) were consolidated
into #29 on 2026-11-10 with their complete scope preserved there; tracker consolidation did not
complete acceptance. The current source and package evidence is below. The literal historical
checkpoint-PR-green criterion remains unmet. No signed release, registry publication or fleet
adoption is established.

The [capability guide](repository-release-validation.md) owns supported checks and report semantics;
the [release operator guide](releasing.md) owns the existing repository adapter. This ledger
connects their evidence to the original work without replacing either guide or the upstream
contracts.

The [current-v1 final review handoff](repository-release-final-review.md) adds a
fresh clean-source crate, independently extracted replay and real native
self-consumer receipt at `31aa222490c6849286cd1801c10f6b8b075698d8`. It maps the
original acceptance to available proof and proposes an explicit owner review
of the missing historical-record clause. Issue #29 stays open; this candidate
does not change that criterion or claim an old PR was green.

## Current source and acceptance reconciliation — 2026-12-06

The merged manual publisher [PR #113](https://github.com/egohygiene/egolint/pull/113) now makes
EgoLint's real incubating/advisory declaration pass all seven source checks. Three self-consumer
tests assert that result, stable focused/run/SARIF evidence, no publication claim, and a visible
failure when a hostile control restores tag automation. The six-pass/manual-workflow-failure
receipt below remains the actual result of the original #69 source.

Current main `7387cd7a2b034a24373fbf24faa0a177a2f64204` has twelve successful exact-head checks:
[CI 47635494429](https://github.com/egohygiene/egolint/actions/runs/47635494429) and
[Dogfood 47635494428](https://github.com/egohygiene/egolint/actions/runs/47635494428), plus the
JavaScript and Identity workflows. Canonical CI covers 297 Rust tests, 97 Python tests, 27 generated
schemas, package verification, native Linux/macOS/Windows, and both images. The merged
[PR #122](https://github.com/egohygiene/egolint/pull/122) final head
`4f9f416c125b1fd7320e3cff3c14ae3597f77caf` had thirteen successful checks after correcting
four existing Mypy errors without changing linter policy. These later runs qualify their exact
sources; they do not create historical runs on older checkpoint heads.

| Original scope                                                                                   | Current source disposition                                                                                                                                                                              | Acceptance boundary                                                                                                                                        |
| ------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Nine profiles and six states, cross-language versions/drift, entrypoints and no-runtime controls | Seven matrix tests cover 54 profile/state projections. All 25 authored release fixture files match the qualified #110 source. Four pipeline tests retain the exact Task/workflow binding cases.         | Source and current unpacked-crate replay passed; historical failed inventory remains recorded.                                                             |
| No external publication claim and truthful rollout                                               | Native reports retain `network_access: not_performed` and `external_publication: not_verified`; fixtures distinguish state, severity, enforcement and exit.                                             | A passing source check is not registry, signing, deployment or release evidence.                                                                           |
| Real self-dogfood and package compatibility                                                      | Three self-consumer tests, five planner CLI tests, current package inventory and actual unpacked replay passed.                                                                                         | Current EgoLint declaration is incubating/advisory; upstream authority and actual publication are unchanged.                                               |
| Every checkpoint issue complete and every checkpoint PR green                                    | #65–#67 are completed; #68/#69 trackers were consolidated with acceptance preserved in #29. The current final heads of historical PRs #109/#110/#111/#113 return zero hosted check and Actions records. | The literal criterion remains **not satisfied**. Current-main and #122 greens cannot retroactively satisfy it; maintainer reconciliation remains explicit. |
| Cumulative maintainer-ready handoff                                                              | This ledger records source, package, consumer and external boundaries; #90 and #101 are now closed.                                                                                                     | Issue #29 stays open pending owner acceptance of its remaining criteria. This documentation does not edit its checklist or waive a clause.                 |

At 2026-12-06 10:49:07 UTC, the following final PR heads each returned zero current check-run
and Actions-run records. This is an observed provider-record gap, not a failed run or proof that a
historical run never existed.

| Historical PR | Observed final head                        |
| ------------- | ------------------------------------------ |
| #109          | `8c524bd1e8155e241220ef3ccd6f606975624d3d` |
| #110          | `98bb81b2eb75a8dd65b1ed1e8ae460bb0f3cb346` |
| #111          | `c869b58456efd8417f6cc9ef2a4c0ed6e5e5b0cb` |
| #113          | `9c123f82e8918b5064202d5c42a139e4ab3c1781` |

### Current package inventory and unpacked replay

The bounded [qualification run 47639176281](https://github.com/egohygiene/egolint/actions/runs/47639176281)
checked producer commit `7387cd7a2b034a24373fbf24faa0a177a2f64204`, tree
`4e887d364424a9919ee42e6baf7400a1240b8672`. Rust was `1.85.1`
(`4eb161250e340c8f48f66e2b929ef4a5bed7c181`, LLVM 19.1.7), Cargo was
`1.85.1 (d73d2caf9 2024-12-31)`, Python was 3.12.3, and the native host was
`x86_64-unknown-linux-gnu`. No complete 297-test rerun was needed for this focused probe.

The actual current crate contained 250 files, including all 25 release fixtures and 85 required
native source/contract files. All 248 payload files matched their source bytes; Cargo's transformed
manifest and VCS metadata were checked separately. The package file list matched the inspected
archive, and clean VCS metadata named the exact producer revision.

| Current receipt               | SHA-256                                                            |
| ----------------------------- | ------------------------------------------------------------------ |
| Crate archive                 | `b2d1f7e91784dc05eda30941c407b9c0d664cf8d299c4daa697dd3239213ba07` |
| Canonical JSON file inventory | `ee17ea19648164bb9375b2f80a5bfa03952fac45fb8b1db6d6c22efe9e90a37f` |

Both source execution and actual unpacked execution passed three self-consumer, seven matrix, four
handoff-pipeline and five Python planner tests. Package verification and unpacked replay succeeded
before the same probe's broader Mantle validation returned exit 1, as described below. The workflow
therefore correctly reports an aggregate failure; its successful package stages are bounded
evidence, not a green whole-run claim. It uploaded no artifacts or caches.

### Current Mantle source-consumer receipt

A fresh [native inspection 47639703374](https://github.com/egohygiene/egolint/actions/runs/47639703374)
used the same exact producer and a copied, unchanged debug executable:

- SHA-256: `e021a38b094de66c5aabaa0e3a3cd27b6160d0cd516a99145f683ce373fe15a6`.
- Build: `cargo build --locked --bin egolint`, with the Rust/Cargo toolchain above.
- Mantle commit: `dc6a6985e0da23cd026fb0b651372fe0e5116dd5`.
- Mantle tree: `92cd368ceaead66b57e3c33d184a394a2af37366`.
- Mantle release declaration SHA-256:
  `63efe7b37a6f9c4e2570d53fbca5d8b25c2ea650af8dce86c3f82fd260fa643f`.

Provider metadata bound the public `egohygiene/mantle` checkout to repository ID `1320127077`
and the exact commit/tree. No maintained EgoLint configuration was found, no operator context was
supplied, and no maintained repository adoption was asserted. The canonical invocation was the
qualified native executable with `--workspace <pinned-mantle> validate`. Source inputs remained
unchanged. The release resolver read Mantle's own declaration without borrowing EgoLint's identity.

| Required release check   | Actual result |
| ------------------------ | ------------- |
| `agents_profile_pointer` | passed        |
| `aether_declaration`     | passed        |
| `changelog`              | passed        |
| `manual_workflow`        | passed        |
| `release_rollback_docs`  | passed        |
| `task_handoffs`          | passed        |
| `version_authority`      | passed        |

The focused state was `compliant` for active `cli-library`, with seven completed required slots,
zero failed slots, zero unavailable/external evidence items, zero release findings and zero release
SARIF results. The release tool passed with blocking enforcement and zero warnings. The boundary
remained `network_access: not_performed`, `external_publication: not_verified`.

The **overall native process exited 1** with 222 findings from other rule families. Its bounded
sample includes `EGO-PORT-EXEC-001` on `.shellrc` (a shebang file tracked as `100644` where
the generic rule expects `100755`), multi-OS workflow-shell warnings and GNU/BSD command warnings.
The executable-role finding remains untriaged applicability: Mantle deliberately sources that
entrypoint and has not selected EgoLint adoption or explicit consumer-role policy. This receipt
does not change the file mode, weaken a rule or infer repository-wide conformance. The inspection
correctly failed overall, used no release Task, signing or publication, and uploaded no artifacts
or caches.

The earlier combined probe also passed all seven focused release checks but invoked the
package-verification build with executable SHA-256
`df6fa40ffa6fd7cbbf94e8a16b8d29a500d587ff691fd4bff60580e30e22da34`.
The separate copied-executable run above removes any ambiguity about which build executed;
neither digest denotes a published artifact.

Mantle's own [manual-main Test Suite 47634644654](https://github.com/egohygiene/mantle/actions/runs/47634644654)
passed Linux, macOS and static validation on the exact consumer commit and uploaded no artifacts.
That run and the native source check establish different evidence. They do not establish a Mantle
release, signature, installation acceptance or approved publication handoff.

## Historical execution tracking — 2026-11-10

[Roadmap #42](https://github.com/egohygiene/egolint/issues/42) owns milestone execution. M1
qualifies the existing adaptive/release source candidates and current documentation. M5 owns #29's
consolidated current-v1 fixture/self-dogfood acceptance; M7 owns final release readiness and #5's
actual publication and pinned adoption. Source-ready portions can proceed without waiting for
publication. Checkpoints continue within a milestone, followed by a milestone sync before merge;
local and supported `act` checks retain hosted/provider-only gaps explicitly. Historical green runs
below qualify only their recorded sources and do not become evidence for a later candidate.

## Historical manual publisher source candidate — 2026-11-09

At that observation, the #5/#101 dependency candidate removes tag-push publication and binds manual publication
to an exact current-main revision, Cargo version, matching version tag and successful prior
rehearsal of that same workflow/source. Native self-dogfood now passes all seven source checks with
advisory rollout and no release finding. A hostile control restores tag automation and retains the
original visible failure. No release workflow or publication has been executed to establish this
candidate.

At that observation the publisher migration remained under review and #90 remained open after
PR #103. PR #113 has since merged, and #90/#101 are closed. The historical source evidence does
not establish signing, registry acceptance or consumer adoption; those external gates remain with #5.

## Historical original-checkpoint source evidence — 2026-10-30

The source results in this table describe the original integrated v1 checkpoint. Later merged publisher and qualification evidence changes the current verdict; it does not rewrite
those receipts.
References to then-open #68/#69 describe that historical observation, not current tracker state.

| Original #29 criterion                                                                                          | Source evidence available for review                                                                                                                                                                                  | Acceptance still required                                                                                                       |
| --------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| Fixtures cover Rust, Python, npm, container, site, publication, workspace, contract-only and archived profiles. | Checkpoint #68 has nine authored profiles and 54 compact focused projections covering six states, plus version drift, entrypoint and no-runtime controls. The repaired #69 archive replays this matrix.               | Final-head hosted qualification remains deferred; PR #109 source is merged.                                                     |
| The validator never claims that an external registry or deployment occurred.                                    | The focused report retains `network_access: not_performed` and `external_publication: not_verified`; native fixtures also check finding, tool and SARIF agreement. This criterion was already checked in #29.         | Retain this boundary in every consumer and any later report change.                                                             |
| The rule supports advisory-to-required rollout without false conformance.                                       | The existing resolver and matrix preserve separate semantic/check state, effective severity, enforcement and exit. Self-adoption is advisory with a failed workflow check. This criterion was already checked in #29. | Retain the actual failure; process exit 0 must not become a conformance claim.                                                  |
| EgoLint dogfoods the profile.                                                                                   | Checkpoint #69 activates the real incubating declaration and exercises actual source bytes through the public native CLI. Six release checks pass; `manual_workflow` remains failed/advisory.                         | The separately owned publisher migration, deferred hosted/platform qualification and full checkpoint acceptance.                |
| Every checkpoint issue is complete and every checkpoint PR has green validation.                                | Checkpoints #65–#67 are closed and merged, with exact-head historical green runs below. #68/#69 source PRs are merged with local validation; their issues remain open.                                                | This criterion is **not satisfied**. The new source heads have no claimed hosted green result; full acceptance remains pending. |

## Historical checkpoint and correction evidence — 2026-10-30

| Work                                                                                    | Observed disposition                                                                                                   | Exact evaluated source                     | Evidence boundary                                                                                                                                                                                  |
| --------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- | ------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [#65](https://github.com/egohygiene/egolint/issues/65): immutable inputs                | Closed; [PR #64](https://github.com/egohygiene/egolint/pull/64) merged                                                 | `b8de3ed2636e1cb7b8e81e9c8737f555ddb31a0a` | Historical [CI](https://github.com/egohygiene/egolint/actions/runs/35465366245) and [Dogfood](https://github.com/egohygiene/egolint/actions/runs/35465366258) completed successfully on this head. |
| [#66](https://github.com/egohygiene/egolint/issues/66): applicability/reports           | Closed; [PR #70](https://github.com/egohygiene/egolint/pull/70) merged                                                 | `e00a6b87d15b244418ed8ced200c613994d3d3dc` | Historical [CI](https://github.com/egohygiene/egolint/actions/runs/35469058347) and [Dogfood](https://github.com/egohygiene/egolint/actions/runs/35469058350) completed successfully on this head. |
| [#67](https://github.com/egohygiene/egolint/issues/67): mechanical checks               | Closed; [PR #71](https://github.com/egohygiene/egolint/pull/71) merged                                                 | `9f2073f39df3851584be8956a2b27f7d506739b5` | Historical [CI](https://github.com/egohygiene/egolint/actions/runs/35473934916) and [Dogfood](https://github.com/egohygiene/egolint/actions/runs/35473934967) completed successfully on this head. |
| [#91](https://github.com/egohygiene/egolint/issues/91): exact static handoff correction | Closed; [PR #108](https://github.com/egohygiene/egolint/pull/108) merged as `1da179bf9b30a4e8c5ab1f1dcdf39e03d09010df` | `36a3163b4017fc2d9b7ece873e896e6dca8fd96b` | Direct/quoted controls and 32 Task-source cases exercise actual CLI/focused/run/SARIF behavior. Commands are inspected, never dispatched.                                                          |
| [#68](https://github.com/egohygiene/egolint/issues/68): fixture matrix                  | Open; [PR #109](https://github.com/egohygiene/egolint/pull/109) merged as `7a28bc8410f6c5a8c9fbf570ce591f13eaa739a9`   | `4e21013c0f1f0e9998cb54775b80da21d890f339` | Nine-profile/six-state source matrix; the first crate archive omitted the nested Rust fixture despite its include glob.                                                                            |
| [#69](https://github.com/egohygiene/egolint/issues/69): self-dogfood                    | Open; [PR #110](https://github.com/egohygiene/egolint/pull/110) merged as `817652a9574700ec18465928ca3bcdc1a074cc25`   | `4e7cc53491a27da5b361ca7ff56568d05fc07701` | Merged source includes the archive repair and unpacked replay below. Hosted and full acceptance remain pending.                                                                                    |

Historical green runs qualify their recorded heads only. This source stack used `[skip ci]`;
at that observation hosted Actions, full-image and native non-Linux qualification were deferred. A merged historical PR,
a local passing suite and a completed external release are different evidence. PR #64 is historical;
the old instruction to move it out of draft does not apply to these new focused candidates.

## Packaging qualification receipt

The initial #68 include glob and a successful crate build did not establish fixture completeness.
Actual unpacked execution in #69 exposed Cargo excluding the Rust fixture directory because it
contained a nested package manifest. That initial result remains a failed qualification attempt.

Checkpoint #69 stores the same authored manifest bytes as
[`rust/Cargo.toml.fixture`](../tests/fixtures/repository-release/rust/Cargo.toml.fixture). Native
and Python materializers restore `Cargo.toml` only inside disposable consumers; declarations and
expected reports retain the real consumer authority path. The predecessor manifest and inert fixture
have identical Git blob identity `841ddb907b6637e791a23737db4f82d59543f8a4`.

At the exact #69 head above, a 215-file crate built and verified with locked cached inputs. Archive
inspection found every tracked release fixture, and actual unpacked execution passed two self tests,
seven matrix tests and five planner CLI tests. The final archive also contained the exact final
handoff and fixture README bytes. This is stronger than inventory inspection, while remaining local
package qualification without publication.

The same original #69 source passed formatting, strict Clippy, 219 Rust tests with zero ignored, 80
Python tests and 23 schema comparisons. Its PR retains the precise commands and review repairs. The
subsequent main integration adds the independent audit repairs: 232 Rust tests, 88 Python tests, 94
JavaScript tests, strict linting and all 23 schemas passed. Its actual 219-file crate built, all 25
tracked release fixtures matched, and the unpacked two self, seven matrix and five planner tests
passed. All 661 non-Markdown files matched the previously qualified composite, with equivalent Cargo
include semantics and no dependency drift. This records local evidence; hosted qualification was then
deferred and the final handoff-only refresh has separate continuity evidence in PR #110.

## Original #69 self-consumer verdicts

| Surface                     | Actual #69 source result                                    | Meaning                                                                                                                  |
| --------------------------- | ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| Process                     | Exit 0                                                      | Effective advisory enforcement is nonblocking.                                                                           |
| Release report              | `advisory`; six passed, `manual_workflow` failed            | The tag-push publisher remains unmigrated. Manual dispatch is an existing non-publishing rehearsal.                      |
| Continuity report           | Valid with the expected unreleased-contract observe warning | Local structure/freshness/Git evidence passed for the declared comparison; released upstream conformance is not claimed. |
| Broader Intelligence report | `invalid`, nonblocking; seven diagnostics                   | Unknown ADR evidence and six pre-existing roadmap state-format warnings remain under #101.                               |

Source release-profile exercise does not establish repository-wide conformance. At that historical observation the current-v1
manual-only publisher migration remained separately reviewed work under
[issue #5](https://github.com/egohygiene/egolint/issues/5). The then-open broader documentation findings
were tracked under [issue #101](https://github.com/egohygiene/egolint/issues/101). Neither is hidden by
the local process result or folded into a false completed parent state.

## Operator and consumer handoff

For bounded preparation, the current qualified implementation pin is
`7387cd7a2b034a24373fbf24faa0a177a2f64204`. The original PR #110 pin
`4e7cc53491a27da5b361ca7ff56568d05fc07701` remains historical evidence for the #91 correction,
#68 matrix and #69 archive repair. Use a clean disposable producer checkout and verify that exact commit before building or
replaying controls. The pinned Rust toolchain and lockfiles remain part of the source contract:

```sh
producer_revision="7387cd7a2b034a24373fbf24faa0a177a2f64204"
test "$(git rev-parse --verify HEAD)" = "$producer_revision"
python3 scripts/validate_repository_release_sources.py
cargo test --locked --test "repository_release_matrix" --test "repository_release_dogfood" \
  --test "repository_release_pipeline"
python3 -m unittest discover --start-directory "tests" --pattern "test_repository_release_plan.py"
cargo build --locked --bin "egolint"
```

The selected Aether schema and Hygiene applicability profile remain the exact inputs in the
[source lock](../.config/rules/repository-release-sources.v1.json). Their reviewed bytes do not
acquire new authority from a local check. Current self-adoption and package qualification are
described above; [the capability guide](repository-release-validation.md) owns the detailed commands
and supported grammar.

A final #29 documentation candidate may instead be pinned by the full commit recorded in its PR
handoff. Verify its runtime-source difference against the implementation pin and qualify that exact
checkout. Record the actual producer commit and executable SHA-256 in the consumer's evidence; the
containing ledger does not need to embed its own future commit identifier. A source pin is not a
published binary, container digest or accepted release.

[Mantle #26](https://github.com/egohygiene/mantle/issues/26) can consume the native producer for
bounded current-v1 source preparation while its full-outcome gates remain open. Select the reviewed
Mantle checkout as `MANTLE_WORKSPACE` and the qualified native executable as
`EGOLINT_RELEASE_PRODUCER`. Invoke that executable directly; keep its actual path and any custom
Cargo target directory in a local receipt, and retain the executable digest in shareable evidence:

```sh
"${EGOLINT_RELEASE_PRODUCER:?select the qualified native executable}" \
  --workspace "${MANTLE_WORKSPACE:?select the reviewed Mantle checkout}" validate
```

This native source inspection does not execute a release Task or dispatch a workflow. Preserve any
existing consumer configuration; supply an explicit repository-context input only when it is owned
and adopted by that consumer. EgoLint's `.config/dogfood/repository-context.toml` identifies EgoLint
and must not be copied into Mantle as an authority or identity assertion. The caller remains
responsible for binding supplied repository identity and captured source to the authenticated
checkout; offline conformance does not establish GitHub ownership or live publication state.

Keep a finite consumer receipt. Actual machine paths, private argv details and private configuration
belong in the local receipt. Public PR or continuity evidence uses repository-relative/generalized
paths and only the public-safe selected configuration, while retaining exact source commits,
executable digests and bounded results. Do not copy private filesystem topology or environment
values into that public evidence.

| Receipt field | Evidence to retain                                                                                            |
| ------------- | ------------------------------------------------------------------------------------------------------------- |
| Producer      | Full source commit, executable SHA-256, build command and pinned toolchain.                                   |
| Consumer      | Exact reviewed commit/tree, any intentional working-tree difference and consumer-owned declaration/context.   |
| Inputs        | Selected source-lock identities and the bytes/digests actually inspected.                                     |
| Invocation    | Normalized native argv and public-safe selected consumer configuration.                                       |
| Results       | Process exit, focused release/check state, enforcement, tool counts and normalized findings/SARIF.            |
| Limits        | Unavailable/external evidence, platform and hosted omissions, pending review, publication and adoption gates. |

Read `.reports/egolint/repository-release.json`, `run.json` and `egolint.sarif` in the consumer's
report boundary separately from process exit. Retain every failed, advisory, unavailable or
externally owned check. Mantle's installation identity, semver compatibility, non-overwriting
publication path and supported-platform evidence remain its own acceptance responsibilities. The
remaining producer acceptance and external gates stay visible; current source self-dogfood does
not transfer a completed product-release or fleet-conformance claim to the consumer.

## Remaining acceptance gates

The current source, actual archive/unpacked replay, native self-consumer and current Mantle release
checks have the bounded evidence recorded above. The current source now has canonical hosted,
native-rule-pack and image-job evidence at the pins above. The non-Linux jobs run native rule-pack
unit tests; they do not establish complete CLI, container, installation or consumer qualification
on every platform. The historical failed attempt and exact old source verdicts remain failures for their original observations.

Issue #29's literal requirement that every checkpoint pull request has green validation remains
unmet in the observed historical check record. The inherited #69 requirement that CI and Dogfood
pass on its final PR head likewise has no hosted record on that historical head. Closing
consolidated #68/#69 trackers or passing later sources does not satisfy that wording. The owner must reconcile that criterion and review the
cumulative current source/package/privacy/compatibility handoff before accepting #29. This ledger
does not close the parent, modify a checklist, claim a historical PR was green or waive the final
maintainer review. This documentation candidate uses bounded document/continuity validation rather
than repeating the already-qualified 297-test source suite.

Actual signed immutable EgoLint product release, protected-environment configuration, successful
rehearsal of the exact approved source, registry acceptance, and Empathy plus another pinned consumer
adoption remain separately owned by [#5](https://github.com/egohygiene/egolint/issues/5). On the
2026-12-06 provider observation, EgoLint had no Release or `workflow_dispatch` run. No release
workflow was executed by these probes. Mantle's own release approval and publication prerequisites
also remain its responsibility. Source-qualified native use is allowed for bounded Mantle #26
preparation; wholesale linter migration and global adoption are not established by these checks.
Successor release-model issue #76 does not replace the current-v1 scope or promote the selected
Aether/Hygiene authority.
