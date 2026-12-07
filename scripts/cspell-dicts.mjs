#!/usr/bin/env node

// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

import { readFile, realpath } from "node:fs/promises";
import { resolve } from "node:path";
import { createInterface } from "node:readline/promises";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";
import { applyCleanup, cleanupPlan } from "./cspell-dicts/cleanup.mjs";
import {
    AuditError,
    audit,
    engine,
    fail,
    installedPackages,
    label,
    loadProject,
    locations,
    packageDefinitions,
    policy,
    sha256,
    verifyObserved,
} from "./cspell-dicts/core.mjs";
import { incompleteBackups, readSnapshot, synchronize } from "./cspell-dicts/upstream.mjs";

const HELP = `cspell-dicts [audit|list|sync|clean|doctor] [options]

Offline inspection, using pinned CSpell10.0.1 native configuration and trace APIs.
  --workspace PATH          Repository to inspect (default current directory)
  --config PATH             JSON/JSONC/YAML config; otherwise native discovery
  --scope active|installed|upstream   Coverage set (default active)
  --dictionary NAME         Select a local custom dictionary; repeatable; words selects config arrays
  --language-id ID --locale LOCALE   Native trace context (default plaintext/config locale)
  --format table|json|csv|tsv|markdown|words
  --fail-on-duplicates       Exit1 if any custom entry has independent coverage
  --dry-run                 Preview clean/sync without changing source or state
  --yes                     Confirm a mutation without an interactive prompt
  --package @cspell/dict-NAME[@VERSION]   Sync package set; repeatable
  --manifest PATH           Sync checksum-pinned archive manifest (schema_version1)
  --offline                 Sync only local manifest/file archives; audits are always offline

clean only removes safe entries covered by active independent dictionaries.
sync is the only command allowed to use the network. It never runs npm scripts.
Exit0 complete,1 duplicate CI findings,2 usage/configuration,3 incomplete/error,130 interrupted.
`;

function argumentsFor(args) {
    let parsed;
    try {
        parsed = parseArgs({
            args,
            allowPositionals: true,
            options: {
                workspace: { type: "string" },
                config: { type: "string" },
                scope: { type: "string", default: "active" },
                format: { type: "string", default: "table" },
                dictionary: { type: "string", multiple: true, default: [] },
                package: { type: "string", multiple: true, default: [] },
                "language-id": { type: "string" },
                locale: { type: "string" },
                manifest: { type: "string" },
                offline: { type: "boolean" },
                "dry-run": { type: "boolean" },
                yes: { type: "boolean" },
                "fail-on-duplicates": { type: "boolean" },
                help: { type: "boolean", short: "h" },
            },
        });
    } catch {
        fail("invalid_arguments", "Invalid command arguments; use --help.", 2);
    }
    const command = parsed.positionals[0] ?? "audit";
    if (
        parsed.positionals.length > 1 ||
        !["audit", "list", "sync", "clean", "doctor"].includes(command)
    )
        fail("invalid_command", "Choose audit, list, sync, clean or doctor.", 2);
    if (
        !policy.scopes.includes(parsed.values.scope) ||
        !policy.formats.includes(parsed.values.format)
    )
        fail("invalid_output_or_scope", "Unsupported --scope or --format; use --help.", 2);
    if (command !== "sync" && (parsed.values.package.length || parsed.values.manifest))
        fail("sync_options_required", "--package and --manifest are sync-only options.", 2);
    if (command === "clean" && parsed.values.scope !== "active")
        fail(
            "cleanup_requires_active_scope",
            "Cleanup is limited to active dictionary coverage. Installed/upstream audits are review evidence.",
            2,
        );
    return { command, ...parsed.values };
}

async function confirmed(options, message) {
    if (options.yes) return;
    if (!process.stdin.isTTY || !process.stdout.isTTY)
        fail(
            "confirmation_required",
            "Mutation requires --yes or an interactive confirmation. Preview with --dry-run.",
            2,
        );
    const prompt = createInterface({ input: process.stdin, output: process.stderr });
    try {
        if ((await prompt.question(`${message} Type yes to continue: `)).trim() !== "yes")
            fail("confirmation_declined", "No mutation was performed.", 2);
    } finally {
        prompt.close();
    }
}

function rows(report) {
    if (report.command === "list")
        return report.dictionaries.map((dictionary) => ({
            word: "",
            source: dictionary.path,
            line: "",
            dictionary: dictionary.name,
            covering: dictionary.active ? "active" : "available",
            safe: "",
        }));
    return (report.entries ?? [])
        .filter((entry) => entry.covering.length || !entry.safe)
        .map((entry) => ({
            word: entry.word,
            source: entry.source,
            line: entry.line,
            dictionary: entry.covering.map((dict) => dict.name).join("; "),
            covering: entry.covering.map((dict) => dict.path).join("; "),
            safe: entry.safe ? "yes" : entry.reason,
        }));
}

export function formatReport(report, format) {
    if (format === "json") return `${JSON.stringify(report, null, 2)}\n`;
    if (format === "words") {
        const words =
            report.command === "list"
                ? report.dictionaries.map((dictionary) => dictionary.name)
                : (report.entries ?? [])
                      .filter((entry) => entry.covering.length)
                      .map((entry) => entry.word);
        return [...new Set(words)].sort().join("\n") + (words.length ? "\n" : "");
    }
    const items = rows(report);
    if (!["audit", "clean", "list"].includes(report.command))
        return `${JSON.stringify(report, null, 2)}\n`;
    const headings = ["word", "source", "line", "dictionary", "covering", "safe"];
    if (format === "csv" || format === "tsv") {
        const separator = format === "csv" ? "," : "\t";
        const quote = (value) => `"${String(value).replaceAll('"', '""')}"`;
        return `${[headings, ...items.map((item) => headings.map((key) => item[key]))]
            .map((row) => row.map(quote).join(separator))
            .join("\n")}\n`;
    }
    const escape = (value) =>
        String(value)
            .replaceAll("|", "\\|")
            .replace(/[\r\n\t]/g, " ");
    if (format === "markdown")
        return `${[
            headings,
            headings.map(() => "---"),
            ...items.map((item) => headings.map((key) => item[key])),
        ]
            .map((row) => `| ${row.map(escape).join(" | ")} |`)
            .join("\n")}\n`;
    return `${items.map((item) => `${item.source}:${item.line}  ${item.word || item.dictionary}  ${item.covering || "manual review"}  ${item.safe}`).join("\n")}${items.length ? "\n" : ""}${report.summary ? `${report.summary.duplicates} duplicate entries; ${report.summary.safe_duplicates} safe removals; ${report.summary.manual_review} manual-review entries.\n` : ""}`;
}

export async function run(args = process.argv.slice(2)) {
    const options = argumentsFor(args);
    if (options.help) {
        process.stdout.write(HELP);
        return 0;
    }
    const workspace = await realpath(resolve(options.workspace ?? process.cwd())).catch(() =>
        fail("workspace_unavailable", "The workspace directory is unavailable.", 2),
    );
    const paths = locations();
    const report = {
        schema_version: 1,
        command: options.command,
        scope: options.scope,
        engine: { name: "cspell", version: policy.version },
        complete: true,
    };
    const context = await engine();
    try {
        const packages = await installedPackages(workspace);
        if (options.command === "sync") {
            report.scope = "upstream";
            if (options["dry-run"]) {
                report.dry_run = true;
                report.requested_packages = options.package.length
                    ? options.package
                    : packages.map((pkg) => pkg.name);
                report.manifest = options.manifest
                    ? label(workspace, resolve(workspace, options.manifest))
                    : null;
                report.cache = paths.cache;
            } else {
                await confirmed(options, "Synchronize the explicit upstream dictionary cache?");
                Object.assign(
                    report,
                    await synchronize(
                        paths.cache,
                        workspace,
                        options,
                        packages,
                        async (selected, stage, expectedInputs) => {
                            context.expected.root = stage;
                            context.expected.hashes = expectedInputs;
                            const definitions = await packageDefinitions(context, selected, stage);
                            const settings = {
                                dictionaryDefinitions: definitions,
                                dictionaries: definitions.map((definition) => definition.name),
                                loadDefaultConfiguration: false,
                            };
                            const rows = await context.lib.traceWords(
                                ["egolintdictionaryprobe"],
                                settings,
                                { allowCompoundWords: false },
                            );
                            if (rows.some((row) => row.errors?.length))
                                fail(
                                    "snapshot_dictionary_unavailable",
                                    "A synchronized dictionary cannot be read by pinned CSpell.",
                                );
                        },
                    ),
                );
                report.cache = paths.cache;
            }
            process.stdout.write(formatReport(report, options.format));
            return 0;
        }
        if (options.command === "doctor") {
            report.locations = paths;
            report.installed_packages = packages.map(({ name, version }) => ({ name, version }));
            report.offline = true;
            report.pending_backups = await incompleteBackups(paths.backups);
            try {
                const snapshot = await readSnapshot(paths.cache);
                report.upstream = {
                    available: true,
                    sha256: snapshot.snapshot_sha256,
                    packages: snapshot.packages.length,
                };
            } catch (error) {
                report.upstream = { available: false, reason: error.code ?? "cache_unavailable" };
            }
            try {
                const project = await loadProject(context, workspace, options.config);
                report.configuration = {
                    available: true,
                    path: label(workspace, project.configPath),
                    imports: project.configFiles.map((path) => label(workspace, path)),
                };
            } catch (error) {
                report.configuration = {
                    available: false,
                    reason: error.code ?? "config_unavailable",
                };
            }
            report.complete = report.pending_backups.length === 0 && report.configuration.available;
            process.stdout.write(formatReport(report, options.format));
            return report.complete ? 0 : 3;
        }
        const project = await loadProject(context, workspace, options.config);
        report.config = {
            path: label(workspace, project.configPath),
            imports: project.configFiles.map((path) => label(workspace, path)),
            sha256: sha256(await readFile(project.configPath)),
        };
        report.context = {
            language_id: options["language-id"] ?? "plaintext",
            locale: options.locale ?? project.settings.language ?? "en",
            case_sensitive: project.settings.caseSensitive ?? false,
            compound_matching: false,
            global_configuration: "excluded",
        };
        let extraDefinitions = [];
        if (options.scope === "installed")
            extraDefinitions = await packageDefinitions(context, packages);
        if (options.scope === "upstream") {
            const snapshot = await readSnapshot(paths.cache);
            context.expected.root = snapshot.root;
            context.expected.hashes = snapshot.expectedInputs;
            extraDefinitions = await packageDefinitions(context, snapshot.packages, snapshot.root);
            report.snapshot_sha256 = snapshot.snapshot_sha256;
        }
        const result = await audit(context, project, workspace, options, extraDefinitions);
        await verifyObserved(context);
        if (options.scope === "upstream") {
            const rechecked = await readSnapshot(paths.cache);
            if (rechecked.snapshot_sha256 !== report.snapshot_sha256)
                fail(
                    "cache_selection_drift",
                    "The selected upstream snapshot changed during inspection.",
                );
        }
        report.dictionaries = result.dictionaries;
        report.entries = result.publicEntries;
        report.summary = {
            entries: report.entries.length,
            duplicates: report.entries.filter((entry) => entry.covering.length).length,
            safe_duplicates: report.entries.filter((entry) => entry.safe && entry.covering.length)
                .length,
            manual_review: report.entries.filter((entry) => !entry.safe).length,
        };
        report.input_sha256 = sha256(
            JSON.stringify(
                [...context.observed]
                    .map(([path, digest]) => [label(workspace, path), digest])
                    .sort(),
            ),
        );
        if (options.command === "clean") {
            const changes = cleanupPlan(result, options.scope);
            report.dry_run = options["dry-run"] ?? false;
            report.changes = changes.map((change) => ({
                source: label(workspace, change.target.path),
                removed: change.removed,
                before_sha256: sha256(change.before),
                after_sha256: sha256(change.after),
            }));
            if (options["dry-run"]) report.cleanup = { state: "preview", backup: null };
            else {
                if (changes.length)
                    await confirmed(
                        options,
                        `Remove ${report.summary.safe_duplicates} safe duplicate entries?`,
                    );
                await verifyObserved(context);
                const controller = new AbortController();
                const interrupt = () => controller.abort();
                process.once("SIGINT", interrupt);
                process.once("SIGTERM", interrupt);
                try {
                    report.cleanup = await applyCleanup(workspace, changes, paths.backups, {
                        signal: controller.signal,
                        verifyInputs: () => verifyObserved(context),
                    });
                } finally {
                    process.removeListener("SIGINT", interrupt);
                    process.removeListener("SIGTERM", interrupt);
                }
            }
        }
        process.stdout.write(formatReport(report, options.format));
        return options["fail-on-duplicates"] && report.summary.duplicates ? 1 : 0;
    } finally {
        await context.close();
    }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
    try {
        process.exitCode = await run();
    } catch (error) {
        const known = error instanceof AuditError;
        const report = {
            schema_version: 1,
            complete: false,
            error: {
                code: known ? error.code : "inspection_failed",
                message: known
                    ? error.message
                    : "Dictionary inspection failed. No unrelated configuration contents or raw provider errors are emitted.",
            },
        };
        if (
            process.argv.some(
                (arg, index) =>
                    arg === "--format=json" ||
                    (arg === "--format" && process.argv[index + 1] === "json"),
            )
        )
            process.stdout.write(`${JSON.stringify(report, null, 2)}\n`);
        else process.stderr.write(`${report.error.code}: ${report.error.message}\n`);
        process.exitCode = known ? error.exitCode : 3;
    }
}
