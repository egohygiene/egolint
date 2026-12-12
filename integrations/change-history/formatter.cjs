// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT
"use strict";

const { diagnosticGuidance } = require("./core.cjs");

module.exports = (report) => {
    const codes = new Set();
    let observations = 0;
    for (const result of report.results ?? []) {
        for (const problem of [...(result.errors ?? []), ...(result.warnings ?? [])]) {
            observations += 1;
            if (problem.name === "candidate-change-history") {
                for (const code of String(problem.message).split(",")) {
                    if (Object.hasOwn(diagnosticGuidance, code)) codes.add(code);
                }
            }
        }
    }
    if (!observations) return "";
    return [
        "Proposed change-history contract: advisory observations; local review only.",
        ...[...codes].sort().map((code) => `${code}: ${diagnosticGuidance[code]}`),
        ...(codes.size
            ? []
            : ["INPUT_INCOMPATIBLE: inspect the selected input and contract locally."]),
    ].join("\n");
};
