// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT
"use strict";

const { resolve } = require("node:path");
const { createEngine, readBoundedFile, parseJson } = require("./core.cjs");
const engine = createEngine();
const scopes = process.env.EGOLINT_COMMIT_SCOPES
    ? engine.readScopes(parseJson(readBoundedFile(process.env.EGOLINT_COMMIT_SCOPES)))
    : null;

module.exports = {
    defaultIgnores: false,
    formatter: resolve(__dirname, "formatter.cjs"),
    plugins: [
        {
            rules: {
                "candidate-change-history": ({ raw }) => {
                    try {
                        const result = engine.validateLocal(
                            { context: "commit", message: raw, parent_count: 0 },
                            { scopes },
                        );
                        const diagnostics = [
                            ...result.analysis.diagnostics,
                            ...result.local_scopes.diagnostics,
                        ];
                        return [diagnostics.length === 0, diagnostics.join(",")];
                    } catch {
                        return [false, "INPUT_INCOMPATIBLE"];
                    }
                },
            },
        },
    ],
    // The selected policy is proposed/observe. Consumers must not register this
    // as a required check or pass --strict to promote warnings into enforcement.
    rules: { "candidate-change-history": [1, "always"] },
};
