// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT
"use strict";

const { createEngine, readBoundedFile, parseJson, diagnosticGuidance } = require("./core.cjs");

function prompter(cz, commit) {
    const engine = createEngine();
    const scopes = process.env.EGOLINT_COMMIT_SCOPES
        ? engine.readScopes(parseJson(readBoundedFile(process.env.EGOLINT_COMMIT_SCOPES)))
        : null;
    const trailers = (answers) =>
        answers.type === "revert"
            ? [{ token: engine.policy.revert.target_footer, value: answers.revertTarget }]
            : [];
    const questions = [
        {
            type: "list",
            name: "type",
            message: "Change type (proposed contract; observe only)",
            choices: engine.choices().types.map((row) => ({
                name: `${row.emoji} ${row.type} (${row.release_hint} hint)`,
                value: row.type,
            })),
        },
        {
            type: scopes ? "list" : "input",
            name: "scope",
            message: "Component scope",
            ...(scopes ? { choices: scopes } : {}),
            validate: (value) => engine.checkScope(value) || diagnosticGuidance.SCOPE_SHAPE,
        },
        {
            type: "confirm",
            name: "breaking",
            message: "Does this explicitly declare a breaking change?",
            default: false,
        },
        {
            type: "input",
            name: "revertTarget",
            message: "Full lowercase SHA being reverted (claim only)",
            when: (answers) => answers.type === "revert",
            validate: (value) =>
                (/^[a-f0-9]{40}$/u.test(value) && value.length === 40) ||
                diagnosticGuidance.REVERT_TARGET_REQUIRED,
        },
        {
            type: "input",
            name: "description",
            message: "Describe the change (lowercase initial; no terminal period)",
            validate: (value, answers) => {
                try {
                    engine.compose(
                        {
                            type: answers.type,
                            scope: answers.scope,
                            description: value,
                            breaking: answers.breaking,
                            trailers: trailers(answers),
                        },
                        { scopes },
                    );
                    return true;
                } catch {
                    return "Use a meaningful NFC description within the complete subject's 100-code-point ceiling.";
                }
            },
        },
        {
            type: "input",
            name: "body",
            message: "Body (optional; preserved as authored)",
            default: "",
        },
        {
            type: "input",
            name: "breakingRationale",
            message: "Breaking rationale and migration (recommended)",
            default: "",
            when: (answers) => answers.breaking,
        },
    ];
    return cz.prompt(questions).then((answers) => {
        const selected = trailers(answers);
        if (answers.breakingRationale)
            selected.push({
                token: engine.policy.breaking.footer_tokens[0],
                value: answers.breakingRationale,
            });
        return commit(
            engine.compose(
                {
                    type: answers.type,
                    scope: answers.scope,
                    description: answers.description,
                    breaking: answers.breaking,
                    body: answers.body,
                    trailers: selected,
                },
                { scopes },
            ),
        );
    });
}

module.exports = { prompter };
