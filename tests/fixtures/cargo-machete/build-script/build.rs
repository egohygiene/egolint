// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

fn main() {
    let _builder = cc::Build::new();
    std::fs::write("BUILD_SCRIPT_EXECUTED", "must never execute during dependency analysis").unwrap();
}
