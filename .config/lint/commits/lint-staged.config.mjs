// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

// The function suppresses lint-staged's filename interpolation. The dispatcher
// reads staged names as NUL-delimited Git data, including quotes and leading '-'.
// Import organization and semantic lint fixes remain separate explicit tasks.
export default {
    "*": () => "python3 scripts/formatter_ownership.py check --workspace . --staged",
};
