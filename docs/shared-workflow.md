# Use the shared native workflow

Copy [relay.example.yml](../integrations/github/relay.example.yml) to
`.github/workflows/egolint.yml` in a consumer and merge it onto the default branch. Select **Actions
→ EgoLint shared native trial → Run workflow**. Start with `fast`, `observe`, an empty config path
and report retention off. This enables no automatic run and changes no lint policy.

The same caller is installed in EgoLint as `try-relay-egolint.yml`. Its immutable Relay producer is
`dd260941181a72a9c16944b9e922067398e81bbd`, which selects EgoLint Action producer
`f26e5a17e0114792d342db2817b004b4d61d15e9`. Both are source-pinned alpha trial inputs; review their
source before adoption. They are not signed published distributions or engine images. The
[Relay guide](https://github.com/egohygiene/relay/blob/dd260941181a72a9c16944b9e922067398e81bbd/docs/egolint-native.md)
owns the reusable execution contract.

Native validation needs no Docker and checks the whole selected workspace. It does not execute
MegaLinter's source linters. The existing [direct trial](quickstart.md) retains local CLI use and
the explicit source-built engine route. Leave existing lint workflows in place during the trial.

The shared caller keeps only six forwarding values. Relay owns checkout/runtime/retention glue;
EgoLint owns applicability, reports, findings and adoption behavior. Changing the caller to use
automatic events is a separate reviewed choice; the current event stays visible in the run report.

## Modes and evidence

- `observe` runs validation and preserves findings while making completed findings nonblocking.
  Configuration and execution errors still fail.
- `manual` runs on this manual dispatch. Automatic invocations have EgoLint's explicit skipped
  execution result.
- `ratchet` needs the consumer's separately reviewed baseline, checksum, repository identity and
  explicit evaluation date. Missing or incompatible evidence fails; the workflow creates no
  baseline.
- `enforce` fails on applicable blocking findings. Advisory findings remain visible.

An optional config path must resolve inside the consumer. Leave it empty to use normal CLI
discovery. See [progressive enforcement](enforcement.md) for local equivalents and baseline review.

Canonical report retention is an explicit choice. It uploads only `run.json` and `egolint.sarif` for
three days, available to repository readers; it excludes raw engine output and configuration failure
fallback. Review diagnostic sensitivity before choosing retention. Workflow execution uses the
caller's applicable runner allowance; no hosted run was dispatched for this source change.

The
[actual local Action receipt](https://github.com/egohygiene/relay/blob/dd260941181a72a9c16944b9e922067398e81bbd/docs/evidence/egolint-native-trial-2026-12-09.json)
binds Linux producer/binary/consumer identities. Real Cargo and CLI execution checked EgoLint and
Mantle without changing tracked bytes, modes or index bytes. EgoLint was clean. Mantle's same 222
reported findings remained visible: observe exited 0 and enforce exited 1. Prepared build caches
were reused. Local execution does not qualify hosted reusable scheduling or artifact delivery.

## Connecting the dashboard next

```mermaid
flowchart LR
  C[Consumer repository at exact commit] --> R[Relay native workflow]
  R --> E[Pinned EgoLint Action and CLI]
  E --> J[Canonical reports with source commit and tree]
  J -. revision-bound adapter: Relay 150 .-> H[Intelligence Health]
  P[Hygiene declared dependency catalog and graph vocabulary] --> D[Existing dependency collector]
  D --> O[Observatory normalized graph]
  O --> V[Relay interactive architecture and dependency views]
```

The dotted Health bridge is the next integration checkpoint, not a completed dashboard update. Older
generic reports without a trustworthy source identity must remain unavailable; a collector cannot
assign today's expected commit to old bytes. Current native reports expose `source.commit`,
`source.tree` and `source.dirty`, so [Relay #150](https://github.com/egohygiene/relay/issues/150)
can review a bounded adapter against that existing producer contract.

The existing typed graph uses Hygiene's relationship vocabulary and Observatory's read models.
[Relay #148](https://github.com/egohygiene/relay/issues/148) owns fresh declared-dependency
collection and architecture-view acceptance. Refresh those source-bound snapshots through the
existing manual build path; no second ontology or architecture registry is needed. A live dashboard
still needs its consumer-owned build/publication path and actual current evidence.
