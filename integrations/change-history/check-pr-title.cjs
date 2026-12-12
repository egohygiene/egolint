// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT
"use strict";

const { createEngine, ContractError } = require("./core.cjs");

try {
    if (!Object.hasOwn(process.env, "EGOLINT_PR_TITLE"))
        throw new ContractError("PR_TITLE_UNAVAILABLE");
    const report = createEngine().validateLocal({
        context: "pr_title",
        message: process.env.EGOLINT_PR_TITLE,
        parent_count: 0,
    });
    process.stdout.write(`${JSON.stringify(report, null, 2)}\n`);
} catch (error) {
    process.stderr.write(
        `${JSON.stringify({
            status: "error",
            code: error instanceof ContractError ? error.code : "INPUT_UNAVAILABLE",
        })}\n`,
    );
    process.exitCode = 2;
}
