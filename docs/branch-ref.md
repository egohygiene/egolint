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
Exact branch/tag namespaces are normalized only for matching contexts; unrelated namespaces and
invalid Git ref syntax refuse. Missing/detached branch evidence stays insufficient evidence. Literal
names are never retained in reports.

The optional [pre-push example](../integrations/branch-ref/observe-pre-push.sh) reads Git's explicit
local-ref protocol and calls this same engine. No hook is installed automatically. In a reviewed CI
adapter, pass the event's explicit head and base strings as **quoted environment variables** to
separate calls using `pr-head` and `pr-base`. For merge queues pass the exact observed queue ref
with `merge-queue`; do not substitute the detached checkout SHA. Tags need their explicit `tag`
context. No active hosted workflow is added.

Non-conformant candidate observations return zero; malformed input, unsupported policy or missing
branch evidence return two. Zero is not enforcement or canonical conformance. Configuration reads
are limited to 64 KiB regular non-symlink files. Native controls cover invalid names/namespaces,
bounded policies, context distinctions and exemptions. Canonical cases, exact owner schema/version
and enforcement promotion remain issue #114 after Hygiene #117.

ADR not required: the prototype is an opt-in pure native observation with no new organization
policy, automatic activation or provider authority.
