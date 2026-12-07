// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

pub fn accepts_serializable<T: serde::Serialize>(_value: T) {}
