// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

import { createHash } from "node:crypto";
import { lstat, mkdtemp, readdir, readFile, realpath, rm, stat } from "node:fs/promises";
import { createRequire } from "node:module";
import { homedir, tmpdir } from "node:os";
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { gunzipSync } from "node:zlib";

export const policyRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
export const policy = JSON.parse(
    await readFile(join(policyRoot, ".config/toolchain/cspell-dicts.v1.json"), "utf8"),
);
export const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");
export class AuditError extends Error {
    constructor(code, message, exitCode = 3) {
        super(message);
        this.code = code;
        this.exitCode = exitCode;
    }
}
export const fail = (code, message, exitCode = 3) => {
    throw new AuditError(code, message, exitCode);
};
export function inside(root, path) {
    const rel = relative(root, path);
    return rel !== ".." && !rel.startsWith(`..${sep}`) && !isAbsolute(rel);
}
export function label(root, path) {
    if (!path) return "<inline>";
    const normalized = String(path).replaceAll("\\", "/");
    const pkg = normalized.match(/\/@cspell\/(dict-[^/]+)\/(.*)$/);
    if (pkg) return `@cspell/${pkg[1]}/${pkg[2]}`;
    if (!isAbsolute(path)) return "<inline>";
    return inside(root, path)
        ? relative(root, path).split(sep).join("/")
        : `<external>/${basename(path)}`;
}
export function locations(env = process.env) {
    const home = homedir();
    const xdg = (key, fallback) =>
        env[key] && isAbsolute(env[key]) ? env[key] : join(home, fallback);
    return {
        cache: join(xdg("XDG_CACHE_HOME", ".cache"), "egolint", "cspell-dicts"),
        backups: join(xdg("XDG_STATE_HOME", ".local/state"), "egolint", "cspell-dicts", "backups"),
    };
}
export async function boundedFile(path, maximum = policy.limits.file_bytes) {
    const meta = await lstat(path).catch(() =>
        fail("file_unavailable", "A required dictionary/configuration file is unavailable."),
    );
    if (!meta.isFile() || meta.size > maximum)
        fail("file_not_bounded_regular", "A required input is not a bounded regular file.");
    const bytes = await readFile(path);
    if (bytes.length > maximum) fail("file_budget", "An input exceeded its byte budget.");
    return bytes;
}

// The native library eagerly discovers global settings during import. Isolate
// those locations before importing it; project HOME/template resolution is kept.
// No user global imports, PnP hooks or consumer JavaScript configuration execute.
export async function engine() {
    const isolation = await mkdtemp(join(tmpdir(), "egolint-cspell-config-"));
    const keys = ["XDG_CONFIG_HOME", "APPDATA", "LOCALAPPDATA", "HOME", "USERPROFILE"];
    const old = keys.map((key) => process.env[key]);
    for (const key of keys) process.env[key] = isolation;
    let lib;
    let originalLogger;
    try {
        lib = await import("cspell-lib");
        originalLogger = lib.setLogger({ log() {}, warn() {}, error() {} });
        const req = createRequire(import.meta.resolve("cspell"));
        const pkg = JSON.parse(
            await readFile(resolve(dirname(req.resolve("cspell")), "../../package.json"), "utf8"),
        );
        if (pkg.version !== policy.version)
            fail("engine_pin_mismatch", "Install the frozen CSpell10.0.1 toolchain.");
        for (const name of ["cspell-lib", "cspell-config-lib"]) {
            const library = JSON.parse(
                await readFile(
                    resolve(dirname(fileURLToPath(import.meta.resolve(name))), "../package.json"),
                    "utf8",
                ),
            );
            if (library.version !== policy.version)
                fail("engine_pin_mismatch", "Install the frozen CSpell10.0.1 library toolchain.");
        }
        await lib.getDefaultSettings();
    } finally {
        keys.forEach((key, index) => {
            if (old[index] === undefined) delete process.env[key];
            else process.env[key] = old[index];
        });
    }
    const vfs = lib.getVirtualFS();
    const observed = new Map();
    const observedIdentities = new Map();
    const boundary = { root: null };
    const expected = { root: null, hashes: new Map() };
    const registration = vfs.registerFileSystemProvider({
        name: "egolint-offline-dictionaries",
        getFileSystem(url, next) {
            if (url.protocol !== "file:" && url.protocol !== "cspell-vfs:") {
                const denied = () =>
                    fail(
                        "offline_resource",
                        "Remote dictionaries/configurations are unavailable during offline inspection.",
                    );
                return {
                    providerInfo: { name: "egolint-offline" },
                    capabilities: 0,
                    readFile: denied,
                    writeFile: denied,
                    stat: denied,
                    readDirectory: denied,
                    dispose() {},
                };
            }
            const base = next(url);
            if (url.protocol !== "file:" || !base) return base;
            return {
                providerInfo: base.providerInfo,
                capabilities: base.capabilities,
                stat: (...args) => base.stat(...args),
                readDirectory: (...args) => base.readDirectory(...args),
                writeFile: () =>
                    fail("offline_write", "Native dictionary inspection cannot write files."),
                dispose() {},
                async readFile(reference, options) {
                    const source = reference instanceof URL ? reference : reference.url;
                    const path = fileURLToPath(source);
                    if (boundary.root && !inside(boundary.root, path))
                        fail(
                            "snapshot_import_escape",
                            "A synchronized input escapes its recorded snapshot.",
                        );
                    const meta = await lstat(path);
                    if (meta.size > policy.limits.file_bytes)
                        fail("native_input_budget", "A native dictionary input exceeded32MiB.");
                    const resource = await base.readFile(reference, options);
                    const bytes = await resource.getBytes(false);
                    if (/\.gz$/i.test(path))
                        gunzipSync(bytes, { maxOutputLength: policy.limits.file_bytes });
                    const hash = sha256(bytes);
                    if (
                        expected.root &&
                        inside(expected.root, path) &&
                        expected.hashes.get(path) !== hash
                    )
                        fail(
                            "cache_digest_mismatch",
                            "Native dictionary/configuration bytes differ from the selected snapshot.",
                        );
                    const physical = await stat(path);
                    if (observed.has(path) && observed.get(path) !== hash)
                        fail(
                            "audit_input_drift",
                            "A dictionary/configuration changed during inspection.",
                        );
                    observed.set(path, hash);
                    observedIdentities.set(path, `${physical.dev}:${physical.ino}`);
                    return resource;
                },
            };
        },
    });
    const loader = lib.createConfigLoader(vfs.fs);
    loader.setIsTrusted(false);
    await loader.onReady;
    const nativeRead = loader.readConfigFile.bind(loader);
    loader.readConfigFile = async (name, relativeTo) => {
        const url = await loader.resolveConfigFileLocation(
            name,
            relativeTo ?? pathToFileURL(`${process.cwd()}${sep}`),
        );
        if (!url || url.protocol !== "file:" || !/\.(?:jsonc?|ya?ml)$/i.test(url.pathname))
            fail(
                "unsupported_configuration",
                "Configuration imports must resolve to local JSON/JSONC/YAML files.",
                2,
            );
        if (boundary.root && !inside(boundary.root, fileURLToPath(url)))
            fail(
                "snapshot_import_escape",
                "A synchronized configuration import escapes its snapshot.",
            );
        const file = await nativeRead(url);
        if (
            !(file instanceof Error) &&
            (file.settings.usePnP ||
                file.settings.pnpFiles ||
                file.settings.plugins?.length ||
                file.settings.vfs)
        )
            fail(
                "unsupported_configuration_hook",
                "PnP hooks, plugins and virtual-file declarations are unsupported during dictionary inspection.",
                2,
            );
        return file;
    };
    return {
        lib,
        loader,
        observed,
        observedIdentities,
        boundary,
        expected,
        async close() {
            loader.dispose();
            registration.dispose();
            lib.setLogger(originalLogger);
            await rm(isolation, { recursive: true, force: true });
        },
    };
}

export async function loadProject(context, workspace, config) {
    const { loader, lib } = context;
    let url;
    if (config) url = pathToFileURL(resolve(workspace, config));
    else {
        // Location-only native discovery reads directory metadata/package JSON;
        // it never imports a candidate script. Include scripted candidates here
        // so they fail explicitly rather than silently selecting a parent JSON.
        // The readConfigFile guard remains installed throughout this operation.
        loader.setIsTrusted(true);
        try {
            url = await loader.searchForConfigFileLocation(pathToFileURL(`${workspace}${sep}`));
        } finally {
            loader.setIsTrusted(false);
        }
    }
    if (!url)
        fail(
            "config_not_found",
            "No JSON/JSONC/YAML CSpell configuration was found; pass --config.",
            2,
        );
    if (url.protocol !== "file:" || !/\.(?:jsonc?|ya?ml)$/i.test(url.pathname))
        fail(
            "unsupported_configuration",
            "Only local JSON/JSONC/YAML configuration is supported.",
            2,
        );
    let settings;
    try {
        settings = await loader.readSettingsAsync(url, undefined, { usePnP: false });
    } catch {
        fail(
            "config_import_unavailable",
            "A configuration import is missing, scripted, remote or invalid.",
            2,
        );
    }
    if (lib.extractImportErrors(settings).length)
        fail(
            "config_import_unavailable",
            "A configuration import is missing, scripted, remote or invalid.",
            2,
        );
    const defaults = await lib.getDefaultSettings(settings.loadDefaultConfiguration ?? true);
    const merged = lib.mergeSettings(defaults, settings);
    if (lib.extractImportErrors(merged).length)
        fail(
            "default_dictionary_unavailable",
            "A frozen bundled dictionary configuration is unavailable.",
        );
    const sources = lib.getSources(settings).filter((source) => source.source?.filename);
    const configFiles = [...new Set(sources.map((source) => source.source.filename))];
    if (configFiles.length > 128)
        fail("config_graph_budget", "The configuration graph exceeds128 files.", 2);
    // Native untrusted mode denies scripts. Reject other unsupported project
    // formats too, rather than claiming a partial interpretation of them.
    for (const path of configFiles) {
        if (!/\.(?:jsonc?|ya?ml)$/i.test(path))
            fail(
                "unsupported_configuration",
                "An imported configuration is outside the supported JSON/JSONC/YAML contract.",
                2,
            );
    }
    return { settings: merged, sources, configFiles, configPath: fileURLToPath(url) };
}

export async function installedPackages(workspace) {
    const req = createRequire(import.meta.resolve("cspell-lib"));
    const libRoot = dirname(req.resolve("cspell-config-lib"));
    const bundled = req.resolve("@cspell/cspell-bundled-dicts/cspell-default.json");
    const directories = new Set();
    let ancestor = workspace;
    while (true) {
        directories.add(join(ancestor, "node_modules/@cspell"));
        if (ancestor === dirname(ancestor)) break;
        ancestor = dirname(ancestor);
    }
    for (const directory of [
        join(policyRoot, "node_modules/@cspell"),
        dirname(dirname(bundled)),
        resolve(libRoot, "../../@cspell"),
    ])
        directories.add(directory);
    const packages = new Map();
    for (const directory of directories) {
        for (const name of await readdir(directory).catch(() => [])) {
            if (!name.startsWith("dict-")) continue;
            const root = await realpath(join(directory, name)).catch(() => undefined);
            if (!root) continue;
            const pkg = JSON.parse(
                (await boundedFile(join(root, "package.json"), 262144)).toString("utf8"),
            );
            if (pkg.name !== `@cspell/${name}` || typeof pkg.version !== "string")
                fail(
                    "invalid_dictionary_package",
                    "Installed dictionary package metadata is invalid.",
                );
            // Prefer the consumer's package when the same name is installed twice.
            if (!packages.has(pkg.name))
                packages.set(pkg.name, { name: pkg.name, version: pkg.version, root });
            if (packages.size > policy.limits.packages)
                fail(
                    "package_budget",
                    "Installed dictionaries exceed the128-package inspection budget.",
                );
        }
    }
    return [...packages.values()].sort((a, b) => a.name.localeCompare(b.name));
}

export async function packageDefinitions(context, packages, confinedRoot) {
    const definitions = [];
    const previous = context.boundary.root;
    context.boundary.root = confinedRoot ?? null;
    try {
        for (const pkg of packages) {
            const settings = await context.loader.readSettingsAsync(
                join(pkg.root, "cspell-ext.json"),
                undefined,
                { usePnP: false },
            );
            if (context.lib.extractImportErrors(settings).length)
                fail(
                    "dictionary_package_unavailable",
                    "An installed/synchronized dictionary package has missing or unsupported configuration imports.",
                );
            definitions.push(
                ...(settings.dictionaryDefinitions ?? []),
                ...(settings.languageSettings ?? []).flatMap(
                    (language) => language.dictionaryDefinitions ?? [],
                ),
            );
        }
        if (confinedRoot)
            for (const definition of definitions) {
                for (const path of [definition.path, definition.btrie].filter(Boolean)) {
                    if (
                        !isAbsolute(path) ||
                        !inside(confinedRoot, path) ||
                        !inside(confinedRoot, await realpath(path))
                    )
                        fail(
                            "snapshot_dictionary_escape",
                            "A synchronized dictionary path escapes its snapshot.",
                        );
                }
            }
    } finally {
        context.boundary.root = previous;
    }
    return definitions;
}

export function plainWord(word) {
    return (
        typeof word === "string" &&
        /^[\p{L}\p{M}][\p{L}\p{M}\p{N}'’.-]{0,127}$/u.test(word) &&
        !sensitiveWord(word)
    );
}
export function sensitiveWord(word) {
    return /:\/\/|(?:gh[pousr]_|github_pat_|AKIA)[A-Za-z0-9_]+|^[A-Za-z0-9_+/=-]{40,}$|^eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+$/.test(
        word,
    );
}
export async function verifyObserved(context) {
    for (const [path, hash] of context.observed) {
        const physical = await stat(path);
        if (
            sha256(await boundedFile(path)) !== hash ||
            context.observedIdentities.get(path) !== `${physical.dev}:${physical.ino}`
        )
            fail(
                "audit_input_drift",
                "A dictionary/configuration changed after inspection; rerun the audit.",
            );
    }
}
function* sourceLines(text) {
    let start = 0;
    let number = 0;
    for (const line of text.matchAll(/[^\r\n]*(?:\r\n|\n|\r|$)/g)) {
        if (!line[0]) continue;
        yield { text: line[0], start, end: start + line[0].length, line: ++number };
        start += line[0].length;
    }
}
function targetEntry(target, word, line, start, end, safe, reason) {
    return {
        target,
        word,
        line,
        start,
        end,
        safe: safe && plainWord(word),
        reason: safe && plainWord(word) ? null : (reason ?? "flagged_compound_or_ambiguous_syntax"),
    };
}

export async function dictionaryEntries(target) {
    if (/\.b?trie(?:\.gz)?$/i.test(target.path))
        fail(
            "unsupported_custom_dictionary",
            "Compiled dictionaries are supported as covering dictionaries, but are not cleanup targets. Select an authored text dictionary with --dictionary.",
            2,
        );
    const bytes = await boundedFile(target.path);
    let decoded = bytes;
    const compressed = /\.gz$/i.test(target.path);
    const hunspell = /\.(?:dic|aff)(?:\.gz)?$/i.test(target.path);
    if (compressed) decoded = gunzipSync(bytes, { maxOutputLength: policy.limits.file_bytes });
    const text = decoded.toString("utf8");
    if (!Buffer.from(text).equals(decoded) || /\0/.test(text))
        fail(
            "unsupported_custom_dictionary",
            "A selected custom dictionary is not UTF-8 plain text; use it as a covering dictionary, not a cleanup target.",
            2,
        );
    target.bytes = bytes;
    target.text = text;
    target.compressed = compressed;
    const entries = [];
    for (const item of sourceLines(text)) {
        const raw = item.text.trim();
        if (!raw || /^(?:#|\/\/|;)/.test(raw)) continue;
        const word = raw.split(/\s/)[0];
        const safe = !compressed && !hunspell && plainWord(raw);
        entries.push(
            targetEntry(
                target,
                word,
                item.line,
                item.start === 0 && text.startsWith("\ufeff") ? 1 : item.start,
                item.end,
                safe,
                compressed
                    ? "compressed_target_is_read_only"
                    : hunspell
                      ? "hunspell_target_is_read_only"
                      : null,
            ),
        );
        if (entries.length > policy.limits.entries)
            fail("entry_budget", "Custom entries exceed the20000-entry audit budget.", 2);
    }
    return entries;
}

export async function configEntries(context, target) {
    target.bytes = await boundedFile(target.path, 1024 * 1024);
    target.text = target.bytes.toString("utf8");
    const raw = await context.loader.readConfigFile(target.path);
    if (raw instanceof Error)
        fail("config_unavailable", "A custom-word configuration cannot be read.", 2);
    const words = raw.settings.words;
    if (!Array.isArray(words) || !words.length) return [];
    if (words.length > policy.limits.entries)
        fail("entry_budget", "Custom entries exceed the20000-entry audit budget.", 2);
    if (words.some((word) => typeof word !== "string"))
        fail("invalid_custom_words", "Configured words must be strings.", 2);
    const configLibrary = await import("cspell-config-lib");
    target.originalWords = [...words];
    target.validateCandidate = (bytes, expected) => {
        const file = configLibrary
            .createReaderWriter()
            .parse({ url: pathToFileURL(target.path), content: bytes.toString("utf8") });
        if (
            file instanceof configLibrary.CSpellConfigFileWithErrors ||
            JSON.stringify(file.settings.words) !== JSON.stringify(expected)
        )
            fail(
                "unsafe_configuration_edit",
                "The proposed source-span edit does not preserve the intended configuration words.",
            );
    };
    if (/\.ya?ml$/i.test(target.path)) {
        const req = createRequire(import.meta.resolve("cspell-config-lib"));
        const yaml = req("yaml");
        const lineCounter = new yaml.LineCounter();
        const doc = yaml.parseDocument(target.text, {
            keepSourceTokens: true,
            uniqueKeys: true,
            lineCounter,
        });
        if (doc.errors.length) fail("invalid_yaml", "A custom-word YAML source is invalid.", 2);
        const node = doc.get("words", true);
        if (!yaml.isSeq(node))
            return words.map((word) =>
                targetEntry(target, word, 1, 0, 0, false, "nonliteral_words"),
            );
        target.yaml = {
            count: node.items.length,
            emptyInsertion:
                target.text.indexOf(
                    ":",
                    doc.contents.items.find((pair) => pair.key?.value === "words").key.range[1],
                ) + 1,
        };
        return node.items.map((item, index) => {
            const start = item.range?.[0] ?? 0;
            const position = lineCounter.linePos(start);
            const lineStart = lineCounter.lineStarts[position.line - 1];
            const lineEnd = lineCounter.lineStarts[position.line] ?? target.text.length;
            const row = {
                line: position.line,
                start: lineStart,
                end: lineEnd,
                text: target.text.slice(lineStart, lineEnd),
            };
            const safe =
                yaml.isScalar(item) &&
                typeof item.value === "string" &&
                ["PLAIN", "QUOTE_DOUBLE", "QUOTE_SINGLE"].includes(item.type) &&
                !item.comment &&
                !item.commentBefore &&
                !item.anchor &&
                !item.tag &&
                row &&
                item.range[1] <= row.end &&
                /^\s*-\s*(?:"[^"\\]*"|'[^']*'|[^#\r\n]+)\s*(?:\r?\n|\r)?$/.test(row.text);
            return {
                ...targetEntry(
                    target,
                    typeof item.value === "string" ? item.value : "<nonliteral>",
                    row?.line ?? 1,
                    row?.start ?? 0,
                    row?.end ?? 0,
                    safe,
                    "commented_or_nonliteral_yaml_entry",
                ),
                index,
            };
        });
    }
    const ts = await import("typescript");
    const source = ts.parseJsonText(target.path, target.text);
    let object = source.statements[0]?.expression;
    if (basename(target.path) === "package.json")
        object = object?.properties?.find(
            (property) => property.name?.text === "cSpell",
        )?.initializer;
    const array = object?.properties?.find(
        (property) => property.name?.text === "words",
    )?.initializer;
    if (!ts.isArrayLiteralExpression(array))
        return words.map((word) => targetEntry(target, word, 1, 0, 0, false, "nonliteral_words"));
    if (
        JSON.stringify(
            array.elements.map((item) => (ts.isStringLiteral(item) ? item.text : null)),
        ) !== JSON.stringify(words)
    )
        return words.map((word) =>
            targetEntry(target, word, 1, 0, 0, false, "ambiguous_words_source"),
        );
    return array.elements.map((item, index) => {
        const start = item.getStart(source);
        let end = item.end;
        let editStart = start;
        const after = target.text.slice(
            end,
            index + 1 < array.elements.length
                ? array.elements[index + 1].getStart(source)
                : array.end - 1,
        );
        const before = target.text.slice(
            index > 0 ? array.elements[index - 1].end : array.pos + 1,
            start,
        );
        const comment = /\/\*|\/\//.test(before) || /\/\*|\/\//.test(after);
        if (/^\s*,/.test(after)) end += after.indexOf(",") + 1;
        else if (index > 0 && /,\s*$/.test(before))
            editStart = start - before.length + before.lastIndexOf(",");
        const line = source.getLineAndCharacterOfPosition(start).line + 1;
        return {
            ...targetEntry(
                target,
                ts.isStringLiteral(item) ? item.text : "<nonliteral>",
                line,
                editStart,
                end,
                ts.isStringLiteral(item) && !comment,
                "commented_or_nonliteral_json_entry",
            ),
            index,
        };
    });
}

export async function customEntries(context, project, workspace, selected = []) {
    const targets = new Map();
    const eligible = (path) =>
        inside(workspace, path) &&
        !relative(workspace, path)
            .split(sep)
            .some((part) => part === "node_modules" || part === ".git");
    for (const source of project.sources) {
        const configPath = source.source.filename;
        if (!eligible(configPath) || source.readonly) continue;
        if ((!selected.length || selected.includes("words")) && source.words?.length)
            targets.set(`config:${configPath}`, {
                name: "words",
                kind: "config",
                path: configPath,
            });
        for (const definition of source.dictionaryDefinitions ?? []) {
            if (!definition.path || !isAbsolute(definition.path) || !eligible(definition.path))
                continue;
            if (selected.length && !selected.includes(definition.name)) continue;
            targets.set(`dictionary:${definition.path}`, {
                name: definition.name,
                kind: "dictionary",
                path: definition.path,
            });
        }
    }
    for (const name of selected)
        if (![...targets.values()].some((target) => target.name === name))
            fail(
                "custom_dictionary_not_found",
                "A selected local custom dictionary was not found.",
                2,
            );
    const entries = [];
    for (const target of targets.values()) {
        entries.push(
            ...(await (target.kind === "config"
                ? configEntries(context, target)
                : dictionaryEntries(target))),
        );
        if (entries.length > policy.limits.entries)
            fail("entry_budget", "Custom entries exceed the20000-entry audit budget.", 2);
    }
    if (entries.length > policy.limits.entries)
        fail("entry_budget", "Custom entries exceed the20000-entry audit budget.", 2);
    return { entries, targets: [...targets.values()] };
}

export async function audit(context, project, workspace, options, extraDefinitions = []) {
    const { entries, targets } =
        options.command === "list"
            ? { entries: [], targets: [] }
            : await customEntries(context, project, workspace, options.dictionary);
    const identity = async (path) => {
        const meta = await stat(path);
        return `${meta.dev}:${meta.ino}`;
    };
    const targetIdentities = new Set(
        await Promise.all(targets.map((target) => identity(target.path))),
    );
    const traceOptions = {
        languageId: options["language-id"],
        locale: options.locale,
        ignoreCase: !(project.settings.caseSensitive ?? false),
        allowCompoundWords: false,
    };
    const activeSeed = await context.lib.traceWords(
        ["egolintdictionaryprobe"],
        project.settings,
        traceOptions,
    );
    const activeKeys = new Set(
        activeSeed
            .filter((row) => row.dictActive && !row.dictBlocked)
            .map((row) => `${row.dictName}\0${row.dictSource}`),
    );
    const aliases = new Map();
    let settings = project.settings;
    if (options.scope !== "active") {
        const definitions = extraDefinitions.map((definition, index) => {
            const name = `egolint-scope-${index}`;
            aliases.set(name, definition.name);
            return { ...definition, name };
        });
        settings = {
            ...project.settings,
            dictionaryDefinitions: definitions,
            dictionaries: definitions.map((definition) => definition.name),
            languageSettings: [],
            words: [],
            userWords: [],
            ignoreWords: [],
        };
    }
    const seed =
        options.scope === "active"
            ? activeSeed
            : await context.lib.traceWords(["egolintdictionaryprobe"], settings, traceOptions);
    const selected = (row) => options.scope !== "active" || (row.dictActive && !row.dictBlocked);
    const wanted = (row) => row.dictSource && isAbsolute(row.dictSource) && selected(row);
    if (seed.some((row) => selected(row) && row.errors?.length))
        fail(
            "dictionary_load_failed",
            "A selected dictionary failed to load; the audit is incomplete.",
        );
    const sourceIdentities = new Map();
    for (const row of seed.filter(wanted))
        sourceIdentities.set(row.dictSource, await identity(row.dictSource));
    const dictionaries = seed.filter(wanted).map((row) => ({
        name: aliases.get(row.dictName) ?? row.dictName,
        path: label(workspace, row.dictSource),
        active: activeKeys.has(`${aliases.get(row.dictName) ?? row.dictName}\0${row.dictSource}`),
    }));
    const words = [...new Set(entries.map((entry) => entry.word))];
    const mappings = new Map();
    for await (const rows of context.lib.traceWordsAsync(words, settings, traceOptions)) {
        const word = words[mappings.size];
        for (const row of rows.filter((row) => row.word === word && row.found && wanted(row))) {
            if (!sourceIdentities.has(row.dictSource))
                sourceIdentities.set(row.dictSource, await identity(row.dictSource));
        }
        const covering = rows
            .filter(
                (row) =>
                    row.word === word &&
                    wanted(row) &&
                    row.found &&
                    !row.forbidden &&
                    !row.dictBlocked &&
                    !targetIdentities.has(sourceIdentities.get(row.dictSource)) &&
                    !/[+*•]/.test(row.foundWord ?? ""),
            )
            .map((row) => ({
                name: aliases.get(row.dictName) ?? row.dictName,
                path: label(workspace, row.dictSource),
                found_word: row.foundWord,
                active: activeKeys.has(
                    `${aliases.get(row.dictName) ?? row.dictName}\0${row.dictSource}`,
                ),
            }));
        mappings.set(word, covering);
    }
    const publicEntries = entries.map((entry) => ({
        word: sensitiveWord(entry.word) ? "<redacted>" : entry.word,
        source: label(workspace, entry.target.path),
        line: entry.line,
        safe: entry.safe,
        reason: entry.reason,
        covering: mappings.get(entry.word) ?? [],
    }));
    return { entries, targets, dictionaries, publicEntries };
}
