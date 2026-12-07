<!-- Copyright 2026 Ego Hygiene -->
<!-- SPDX-License-Identifier: MIT -->

# Generated

Synthetic generated-code runtime: the generated `OUT_DIR/model.rs` would use
`prost` at compile time. Static source analysis cannot observe that generated
module. This exact dependency exclusion is recorded in the adjacent review file.
No Cargo build or dependency fetch belongs to this fixture probe.
