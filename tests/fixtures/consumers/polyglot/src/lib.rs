// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

//! A small Rust consumer with no external dependencies.

/// Return the supplied greeting recipient.
#[must_use]
pub fn recipient() -> &'static str {
    "reader"
}
