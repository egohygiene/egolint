# Proposed change-history adapters

These opt-in Node24 adapters share one checksum-bound Hygiene proposal reader and validator. See
[the guide](../../docs/change-history.md) for the source CLI, Commitlint, Commitizen, local scope
vocabulary, migration and CI invocation.

The selected policy is proposed `1.0.0-alpha.1`, approval null, observe only. It provides release
**hints** and local review data. Required enforcement, history changes, provider settings, version
decisions and publication have their own owner gates. Existing EgoLint hooks keep their selected
policy.

`core.cjs` owns parsing, analysis, composition and scope semantics. Commitlint and Commitizen
delegate to it. `formatter.cjs` emits allowlisted diagnostic codes/guidance; `check-pr-title.cjs`
reads a fixed environment input as data. `migration.cjs` inspects explicit JSON shapes and never
evaluates consumer JavaScript. The shell example is a thin, explicit local invocation adapter.

`selection.json` pins unmodified inputs under
[`vendor/hygiene/change-history`](../../vendor/hygiene/change-history/README.md). The Rust source
package and full-engine Docker definition carry the adapters and selected inputs. Native Node and
unpacked-package qualification remain distinct from an actual full-image build or released-artifact
acceptance.
