# Hygiene change-history source projection

Owner: `egohygiene/hygiene`, immutable source
`ff4abbb19da40e73aeb0a83a9b0b904ef6faabed`.

This is the proposed `1.0.0-alpha.1` contract, **approval null, observe only**.
Hygiene #37 and ADR-0018 retain their acceptance and human disposition. These
bytes are source inputs rather than a published owner release or a policy
ratification. EgoLint owns its production adapter and diagnostics.

| Local file | Original source path |
| --- | --- |
| `policy.json` | `catalog/change-history-policy.json` |
| `policy.schema.json` | `schemas/change-history-policy.v1.schema.json` |
| `input.schema.json` | `schemas/change-history-input.v1.schema.json` |
| `analysis.schema.json` | `schemas/change-history-analysis.v1.schema.json` |
| `examples.json` | `fixtures/change-history/examples.json` |
| `migration-map.json` | `fixtures/change-history/migration-map.json` |
| `LICENSE` | `LICENSE` |

All seven files are copied without content changes. Their SHA-256 values are
in [`selection.json`](../../../integrations/change-history/selection.json).
Policy SHA-256 is
`0a0076e9f80787fc4660cf522ea9f3068ace4525eaca0e175bd8cc21a755a014`.
Original MIT attribution and permission text remain in `LICENSE`.

The native Node parser follows the versioned subject/trailer/context semantics
and is checked against the pinned Hygiene reference
[`tools/change_history.py`](https://github.com/egohygiene/hygiene/blob/ff4abbb19da40e73aeb0a83a9b0b904ef6faabed/tools/change_history.py).
The reference helper is a qualification oracle rather than a runtime import.
Original rule semantics and their first-party MIT lineage are retained; no
private product configuration or historical commit corpus is copied.
