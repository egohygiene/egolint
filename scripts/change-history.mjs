#!/usr/bin/env node
// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

import { createRequire } from "node:module";
const require = createRequire(import.meta.url);

function help() {
    process.stdout.write(`Usage:
  egolint-change-history check --message-file FILE [--context commit|pr_title|bot|dependency|generated|release|merge] [--parent-count N]
  egolint-change-history check --stdin [--context CONTEXT] [--parent-count N]
  egolint-change-history check --input ENVELOPE.json
  egolint-change-history choices [--scopes SCOPES.json]
  egolint-change-history compose --input ANSWERS.json [--scopes SCOPES.json]
  egolint-change-history migration --input CONFIG --format cz-emoji|commitlint-json|executable-config

check also accepts --scopes FILE, --policy FILE and --mode observe.
The pinned policy is proposed/observe. Ratchet/enforce requests are configuration errors.
Checks and migration emit text-free local-review JSON. Compose emits the authored message
without an added newline. No command changes Git, hooks, configuration, versions or provider settings.
File inputs require regular bounded UTF-8 files with no symlink path components on POSIX.
`);
}

try {
    const args = process.argv.slice(2);
    if (args.length === 0 || (args.length === 1 && ["--help", "-h", "help"].includes(args[0]))) {
        help();
    } else {
        const core = require("../integrations/change-history/core.cjs");
        const { inspectMigration } = require("../integrations/change-history/migration.cjs");
        const command = args.shift();
        const allowed = {
            check: [
                "--input",
                "--message-file",
                "--stdin",
                "--context",
                "--parent-count",
                "--scopes",
                "--policy",
                "--mode",
            ],
            choices: ["--scopes", "--policy"],
            compose: ["--input", "--scopes", "--policy"],
            migration: ["--input", "--format", "--policy"],
        };
        if (!Object.hasOwn(allowed, command)) throw new core.ContractError("CLI_COMMAND");
        const options = new Map();
        while (args.length) {
            const flag = args.shift();
            if (!allowed[command].includes(flag) || options.has(flag))
                throw new core.ContractError("CLI_OPTIONS");
            if (flag === "--stdin") options.set(flag, true);
            else {
                if (!args.length || args[0].startsWith("--"))
                    throw new core.ContractError("CLI_OPTION_VALUE");
                options.set(flag, args.shift());
            }
        }
        const mode = options.get("--mode") ?? "observe";
        if (mode !== "observe") throw new core.ContractError("POLICY_OBSERVE_ONLY");
        const engine = core.createEngine({ policyPath: options.get("--policy") });
        const scopes = () =>
            options.has("--scopes")
                ? engine.readScopes(core.parseJson(core.readBoundedFile(options.get("--scopes"))))
                : null;
        let output;
        if (command === "check") {
            if (
                ["--input", "--message-file", "--stdin"].filter((flag) => options.has(flag))
                    .length !== 1
            )
                throw new core.ContractError("CLI_INPUT_SELECTION");
            if (options.has("--input")) {
                if (options.has("--context") || options.has("--parent-count"))
                    throw new core.ContractError("CLI_ENVELOPE_CONTEXT");
                const value = core.parseJson(core.readBoundedFile(options.get("--input")));
                output = engine.validateEnvelope(value, {
                    scopes: value?.visibility === "public" ? scopes() : null,
                    mode,
                });
            } else {
                const count = options.get("--parent-count") ?? "0";
                if (!/^(0|[1-9][0-9]?)$/u.test(count))
                    throw new core.ContractError("CLI_PARENT_COUNT");
                const message = core.decode(
                    options.has("--stdin")
                        ? core.readDescriptor(0, core.MAX_MESSAGE)
                        : core.readBoundedFile(options.get("--message-file"), core.MAX_MESSAGE),
                );
                output = engine.validateLocal(
                    {
                        context: options.get("--context") ?? "commit",
                        parent_count: Number(count),
                        message,
                    },
                    { scopes: scopes(), mode },
                );
            }
        } else if (command === "choices") output = engine.choices(scopes());
        else if (command === "compose") {
            if (!options.has("--input")) throw new core.ContractError("CLI_INPUT_SELECTION");
            output = engine.compose(core.parseJson(core.readBoundedFile(options.get("--input"))), {
                scopes: scopes(),
            });
        } else {
            if (!options.has("--input") || !options.has("--format"))
                throw new core.ContractError("CLI_INPUT_SELECTION");
            const bytes = core.readBoundedFile(options.get("--input"));
            output = inspectMigration(
                options.get("--format") === "executable-config" ? null : core.parseJson(bytes),
                options.get("--format"),
                engine,
            );
        }
        process.stdout.write(
            typeof output === "string" ? output : `${JSON.stringify(output, null, 2)}\n`,
        );
    }
} catch (error) {
    const known = error?.name === "ContractError" && /^[A-Z][A-Z0-9_]+$/u.test(error.code);
    process.stderr.write(
        `${JSON.stringify({
            schema_version: "egolint.change-history-error/v1",
            status: "error",
            code: known ? error.code : "INPUT_UNAVAILABLE",
        })}\n`,
    );
    process.exitCode = 2;
}
