# Explicit candidate branch/ref observations

`branch-ref` checks a literal name in one explicit context using the native validator. It never
discovers a branch, renames one or contacts a provider. The supplied example policy is
**synthetic**, not canonical Hygiene policy. Hygiene #117 has not supplied the required owner
handoff, so every report retains `canonical_hygiene_policy: unavailable` and `rollout: observe`.

```sh
egolint branch-ref --policy integrations/branch-ref/candidate-policy.json \
  --ref refs/heads/codex/example --context local-branch
```

The closed prototype accepts version `1.0.0`, `authority` synthetic/candidate, and `mode` observe.
It requires explicit context selection, exemptions, allowed prefixes and a byte limit. Supported
contexts are `local-branch`, `local-push`, `pr-head`, `pr-base`, `merge-queue`, `tag`, `detached`.
The context list must be nonempty, unique and drawn from those exact values; duplicate selection
members and unknown contexts are unsupported policy rather than a silent opt-out. Exact branch/tag
namespaces are normalized only for matching contexts; unrelated namespaces and invalid Git ref
syntax refuse. Missing/detached branch evidence stays insufficient evidence. Literal names are never
retained in reports.

The optional [pre-push example](../integrations/branch-ref/observe-pre-push.sh) reads Git's explicit
four-field push protocol and checks the **destination** ref. A valid local branch pushed to a
different remote name therefore observes that remote name. Deletions are skipped; tag destinations
use `tag` context. No hook is installed automatically. Set `EGOLINT_BIN` to a reviewed native binary
and `EGOLINT_BRANCH_POLICY` to the explicitly selected policy file; neither adapter installs tools
or requires Node in the consumer.

The [CI adapter](../integrations/branch-ref/observe-ci.sh) consumes event data through quoted
environment variables and calls the same engine. Pull requests use separate `GITHUB_HEAD_REF` /
`GITHUB_BASE_REF` observations. `merge_group` uses the exact `GITHUB_REF` with `merge-queue`, and
pushes distinguish branch and tag contexts. Missing data stays insufficient evidence. Manual
dispatch requires `EGOLINT_REF` and `EGOLINT_REF_CONTEXT`; unsupported events remain unavailable. No
checkout-SHA guess, provider lookup, policy regex or active hosted workflow is added.

```sh
EGOLINT_BIN=/path/to/reviewed/egolint \
EGOLINT_BRANCH_POLICY=/path/to/reviewed/candidate-policy.json \
GITHUB_EVENT_NAME=workflow_dispatch EGOLINT_REF_CONTEXT=local-branch EGOLINT_REF=codex/example \
sh /path/to/producer/integrations/branch-ref/observe-ci.sh
```

In GitHub, keep the producer outside untrusted consumer code and map provider ref strings to the
standard environment names above. PR titles use the separately pinned
[shared change-history adapter](change-history.md); commit types never supply branch grammar. Both
adapters pass values as data, including leading dashes, and omit literal refs from diagnostics. For
migration, review explicit legacy exemptions in the candidate selection and observe each chosen ref
locally before installing an optional hook. No existing branch or ruleset is rewritten.

Non-conformant candidate observations return zero; malformed input, unsupported policy or missing
branch evidence return two. Zero is not enforcement or canonical conformance. Configuration reads
are limited to 64 KiB regular non-symlink files. Native controls cover invalid names/namespaces,
bounded policies, context distinctions and exemptions. Canonical cases, exact owner schema/version
and enforcement promotion remain issue #114 after Hygiene #117.

ADR not required: the prototype is an opt-in pure native observation with no new organization
policy, automatic activation or provider authority.
