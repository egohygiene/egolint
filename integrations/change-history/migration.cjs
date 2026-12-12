// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT
"use strict";

const { ContractError } = require("./core.cjs");

function inspectMigration(value, format, engine) {
    const types = new Map(engine.policy.types.map((row) => [row.type, row]));
    const diagnostics = new Set();
    const observed = new Set();
    const mismatches = new Set();
    let unknown = 0;
    let ceiling = null;
    let scopeState = "not-inspected";
    if (format === "executable-config") {
        diagnostics.add("EXECUTABLE_CONFIG_NOT_EVALUATED");
    } else if (format === "cz-emoji") {
        const config = value?.config?.["cz-emoji"];
        if (!config || !Array.isArray(config.types) || config.types.length > 256)
            throw new ContractError("MIGRATION_INPUT");
        for (const row of config.types) {
            if (!row || typeof row.name !== "string" || typeof row.emoji !== "string")
                throw new ContractError("MIGRATION_INPUT");
            if (!types.has(row.name)) unknown += 1;
            else {
                observed.add(row.name);
                if (row.emoji !== types.get(row.name).emoji) mismatches.add(row.name);
            }
        }
        if (config.symbol !== true) diagnostics.add("UNICODE_EMOJI_SELECTION_UNVERIFIED");
        if (config.conventional !== true) diagnostics.add("CONVENTIONAL_SHAPE_UNVERIFIED");
        if (config.skipQuestions?.includes("breaking"))
            diagnostics.add("BREAKING_AUTHORING_DISABLED");
        ceiling = config.subjectMaxLength ?? null;
        if (config.scopes !== undefined) {
            scopeState =
                Array.isArray(config.scopes) &&
                config.scopes.length <= 256 &&
                config.scopes.every(engine.checkScope)
                    ? "compatible-grammar"
                    : "review-required";
        }
    } else if (format === "commitlint-json") {
        const rule = value?.rules?.["type-enum"];
        if (!Array.isArray(rule) || !Array.isArray(rule[2]) || rule[2].length > 256)
            throw new ContractError("MIGRATION_INPUT");
        for (const type of rule[2]) {
            if (typeof type !== "string") throw new ContractError("MIGRATION_INPUT");
            if (types.has(type)) observed.add(type);
            else unknown += 1;
        }
        ceiling = value.rules["header-max-length"]?.[2] ?? null;
        diagnostics.add("EMOJI_MAPPING_UNVERIFIED");
        diagnostics.add("OTHER_EXECUTABLE_RULES_UNVERIFIED");
    } else throw new ContractError("MIGRATION_FORMAT");
    if (unknown) diagnostics.add("UNREGISTERED_TYPES_REQUIRE_REVIEW");
    if (mismatches.size) diagnostics.add("CORE_EMOJI_CONFLICT");
    let lengthState = "unknown";
    if (Number.isInteger(ceiling) && ceiling > 0) {
        lengthState =
            ceiling <= engine.policy.subject.maximum_code_points
                ? "compatible-ceiling"
                : "too-permissive";
        if (lengthState === "too-permissive") diagnostics.add("SUBJECT_CEILING_CONFLICT");
    }
    if (scopeState === "review-required") diagnostics.add("SCOPE_GRAMMAR_CONFLICT");
    return {
        schema_version: "egolint.change-history-migration/v1",
        publication: "local-review-only",
        policy_status: engine.policy.status,
        policy_version: engine.policy.version,
        state: "review-required",
        format,
        observed_core_types: [...observed].sort(),
        unregistered_type_count: unknown,
        core_emoji_conflicts: [...mismatches].sort(),
        scope_state: scopeState,
        subject_ceiling_state: lengthState,
        diagnostics: [...diagnostics].sort(),
        changes_applied: false,
    };
}

module.exports = { inspectMigration };
