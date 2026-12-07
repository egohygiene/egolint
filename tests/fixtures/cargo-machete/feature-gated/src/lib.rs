// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

#[cfg(feature = "text")]
pub fn matches(value: &str) -> bool {
    regex::Regex::new("^[a-z]+$").unwrap().is_match(value)
}
