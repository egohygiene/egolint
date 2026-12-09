// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
    cp,
    lstat,
    mkdir,
    mkdtemp,
    readdir,
    readFile,
    rm,
    symlink,
    writeFile,
} from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { gzipSync } from "node:zlib";
import { applyCleanup, cleanupPlan } from "../scripts/cspell-dicts/cleanup.mjs";
import {
    audit,
    engine,
    loadProject,
    packageDefinitions,
    verifyObserved,
} from "../scripts/cspell-dicts/core.mjs";
import { readSnapshot } from "../scripts/cspell-dicts/upstream.mjs";

const repository = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const cli = join(repository, "scripts/cspell-dicts.mjs");

async function fixture(t) {
    const root = await mkdtemp(join(tmpdir(), "egolint-cspell-test-"));
    const workspace = join(root, "workspace");
    await cp(join(repository, "tests/fixtures/cspell-dicts"), workspace, { recursive: true });
    t.after(() => rm(root, { recursive: true, force: true }));
    const env = {
        ...process.env,
        XDG_CACHE_HOME: join(root, "cache"),
        XDG_STATE_HOME: join(root, "state"),
    };
    delete env.CI;
    return { root, workspace, env };
}
function invoke(root, args = [], { json = true, ...extra } = {}) {
    const output = spawnSync(
        process.execPath,
        [cli, ...args, "--workspace", root.workspace, ...(json ? ["--format", "json"] : [])],
        { cwd: root.workspace, env: root.env, encoding: "utf8", timeout: 30000, ...extra },
    );
    assert.ifError(output.error);
    return { ...output, report: json ? JSON.parse(output.stdout) : undefined };
}
function auditCLI(root, args = []) {
    return invoke(root, ["audit", "--config", "cspell.jsonc", "--dictionary", "custom", ...args]);
}

test("actual native trace covers JSONC/JSON/YAML imports, gzip, raw Hunspell and compiled trie", async (t) => {
    const root = await fixture(t);
    const before = await readFile(join(root.workspace, "custom.txt"));
    const output = auditCLI(root);
    assert.equal(output.status, 0, output.stderr);
    const { report } = output;
    assert.equal(report.schema_version, 1);
    assert.equal(report.complete, true);
    assert.equal(report.context.case_sensitive, true);
    assert.equal(report.context.compound_matching, false);
    assert.ok(report.config.imports.includes("imports.json"));
    assert.ok(report.config.imports.includes("more.yaml"));
    const entry = (word) => report.entries.find((entry) => entry.word === word);
    for (const [word, dictionary] of [
        ["coveredword", "plain-cover"],
        ["plain", "hunspell"],
        ["triecovered", "trie-cover"],
        ["gzipcovered", "gzip-cover"],
        ["CamelToken", "plain-cover"],
    ]) {
        assert.ok(
            entry(word).covering.some((item) => item.name === dictionary),
            word,
        );
    }
    for (const word of ["domainonlyword", "cameltoken", "rainbow", "craft", "crafts"])
        assert.deepEqual(entry(word).covering, [], word);
    assert.equal(entry("!flaggedword").safe, false);
    assert.equal(entry("compound+word").safe, false);
    assert.ok(
        report.entries.some(
            (entry) => entry.word === "coveredword" && !entry.safe && entry.covering.length,
        ),
    );
    assert.ok(!output.stdout.includes("DO_NOT_REPORT_THIS_CONFIGURATION_VALUE"));
    assert.deepEqual(await readFile(join(root.workspace, "custom.txt")), before);
    assert.equal(await lstat(join(root.root, "cache")).catch(() => null), null);
    assert.equal(await lstat(join(root.root, "state")).catch(() => null), null);
});

test("case-insensitive context uses native membership and split-word rows never imply full coverage", async (t) => {
    const root = await fixture(t);
    const path = join(root.workspace, "cspell.jsonc");
    await writeFile(
        path,
        (await readFile(path, "utf8")).replace('"caseSensitive": true', '"caseSensitive": false'),
    );
    const output = auditCLI(root);
    assert.equal(output.status, 0);
    assert.ok(output.report.entries.find((entry) => entry.word === "cameltoken").covering.length);
    assert.equal(
        output.report.entries.find((entry) => entry.word === "rainbow").covering.length,
        0,
    );
});

test("word-list cleanup retains BOM/CRLF and never changes raw Hunspell count/affix syntax", async (t) => {
    const root = await fixture(t);
    const path = join(root.workspace, "custom.txt");
    await writeFile(path, "\ufeffcoveredword\r\ndomainonlyword\r\n# keep\r\n");
    assert.equal(invoke(root, ["clean", "--dictionary", "custom", "--yes"]).status, 0);
    assert.equal(await readFile(path, "utf8"), "\ufeffdomainonlyword\r\n# keep\r\n");
    const dictionary = join(root.workspace, "hunspell.dic");
    const before = await readFile(dictionary);
    await writeFile(join(root.workspace, "cover.txt"), "plain\n");
    const output = invoke(root, ["clean", "--dictionary", "hunspell", "--yes"]);
    assert.equal(output.status, 0);
    assert.ok(output.report.entries.find((entry) => entry.word === "plain").covering.length);
    assert.equal(output.report.entries.find((entry) => entry.word === "plain").safe, false);
    assert.equal(output.report.changes.length, 0);
    assert.deepEqual(await readFile(dictionary), before);
});

test("default config discovery, all output formats and deterministic CI duplicate exit", async (t) => {
    const root = await fixture(t);
    const first = invoke(root, ["--dictionary", "custom", "--fail-on-duplicates"]);
    const second = invoke(root, ["--dictionary", "custom", "--fail-on-duplicates"]);
    assert.equal(first.status, 1);
    assert.deepEqual(second.report, first.report);
    for (const format of ["table", "csv", "tsv", "markdown", "words"]) {
        const output = invoke(root, ["audit", "--dictionary", "custom", "--format", format], {
            json: false,
        });
        assert.equal(output.status, 0, format);
        assert.ok(output.stdout.includes("coveredword"));
    }
    await writeFile(join(root.workspace, "custom.txt"), "domainonlyword\n");
    assert.equal(
        invoke(root, ["audit", "--dictionary", "custom", "--fail-on-duplicates"]).status,
        0,
    );
});

test("cleanup requires confirmation, previews without state, backs up and preserves comments/flags/mode", async (t) => {
    const root = await fixture(t);
    const path = join(root.workspace, "custom.txt");
    const before = await readFile(path);
    const mode = (await lstat(path)).mode & 0o777;
    const args = ["clean", "--dictionary", "custom"];
    assert.equal(invoke(root, args).status, 2);
    const preview = invoke(root, [...args, "--dry-run"]);
    assert.equal(preview.status, 0);
    assert.equal(preview.report.cleanup.state, "preview");
    assert.deepEqual(await readFile(path), before);
    assert.equal(await lstat(join(root.root, "state")).catch(() => null), null);
    const applied = invoke(root, [...args, "--yes"]);
    assert.equal(applied.status, 0, applied.stderr);
    assert.equal(applied.report.cleanup.state, "complete");
    const after = await readFile(path, "utf8");
    for (const text of [
        "# Keep this heading exactly.",
        "domainonlyword",
        "!flaggedword",
        "compound+word",
        "coveredword # reviewed explanation stays",
        "cameltoken",
        "rainbow",
        "crafts",
    ])
        assert.ok(after.includes(text), text);
    for (const text of [
        "\ncoveredword\n",
        "\nCamelToken\n",
        "\nplain\n",
        "\ntriecovered\n",
        "\ngzipcovered\n",
    ])
        assert.ok(!after.includes(text), text);
    assert.equal((await lstat(path)).mode & 0o777, mode);
    const backup = applied.report.cleanup.backup;
    assert.ok(backup.startsWith(join(root.root, "state")));
    assert.deepEqual(await readFile(join(backup, "0.original")), before);
    assert.equal((await lstat(join(backup, "0.original"))).mode & 0o777, 0o600);
    assert.equal(
        JSON.parse(await readFile(join(backup, "manifest.json"), "utf8")).state,
        "complete",
    );
    const rerun = invoke(root, [...args, "--dry-run"]);
    assert.equal(rerun.report.changes.length, 0);
});

test("JSON/JSONC inline arrays use source spans and leave commented entries untouched", async (t) => {
    const root = await fixture(t);
    const path = join(root.workspace, "cspell.jsonc");
    const original =
        '{\n  // Heading\n  "version":"0.2", "loadDefaultConfiguration":false,\n  "dictionaryDefinitions":[{"name":"cover","path":"./cover.txt"}],\n  "dictionaries":["cover"],\n  "words": ["coveredword", "domainonlyword", "CamelToken"],\n  "flagWords": [] // Keep unrelated line\n}\n';
    await writeFile(path, original);
    const output = invoke(root, ["clean", "--dictionary", "words", "--yes"]);
    assert.equal(output.status, 0, output.stderr);
    const after = await readFile(path, "utf8");
    assert.ok(after.includes("// Heading"));
    assert.ok(after.includes('"flagWords": [] // Keep unrelated line'));
    const context = await engine();
    try {
        const project = await loadProject(context, root.workspace);
        assert.deepEqual([...project.settings.words], ["domainonlyword"]);
    } finally {
        await context.close();
    }
    await writeFile(
        path,
        original.replace(
            '["coveredword", "domainonlyword", "CamelToken"]',
            '["coveredword" /* approved domain context */, "domainonlyword"]',
        ),
    );
    const commented = invoke(root, ["clean", "--dictionary", "words", "--yes"]);
    assert.equal(commented.status, 0);
    assert.ok(
        (await readFile(path, "utf8")).includes('"coveredword" /* approved domain context */'),
    );
});

test("YAML cleanup preserves comments and leaves a valid empty sequence", async (t) => {
    const root = await fixture(t);
    await rm(join(root.workspace, "cspell.jsonc"));
    const path = join(root.workspace, "cspell.yaml");
    await writeFile(
        path,
        '# Heading\nversion: "0.2"\nloadDefaultConfiguration: false\ndictionaryDefinitions:\n  - name: cover\n    path: ./cover.txt\ndictionaries: [cover]\nwords:\n  - coveredword\n  - CamelToken\n# Footer\n',
    );
    const output = invoke(root, ["clean", "--dictionary", "words", "--yes"]);
    assert.equal(output.status, 0, output.stderr);
    const after = await readFile(path, "utf8");
    assert.ok(after.includes("# Heading"));
    assert.ok(after.includes("# Footer"));
    const context = await engine();
    try {
        const project = await loadProject(context, root.workspace);
        assert.deepEqual(project.settings.words, []);
    } finally {
        await context.close();
    }
});

test("folded and escaped multiline YAML words remain byte-exact manual-review entries", async (t) => {
    const root = await fixture(t);
    const path = join(root.workspace, "cspell.yaml");
    const bytes =
        '# Multiline words are never surgically erased.\nversion: "0.2"\nloadDefaultConfiguration: false\ndictionaryDefinitions:\n  - name: cover\n    path: ./cover.txt\ndictionaries: [cover]\nwords:\n  - >-\n    coveredword\n  - "Camel\\\n    Token"\n';
    await writeFile(path, bytes);
    const output = invoke(root, [
        "clean",
        "--config",
        "cspell.yaml",
        "--dictionary",
        "words",
        "--yes",
    ]);
    assert.equal(output.status, 0, output.stderr);
    assert.equal(output.report.summary.safe_duplicates, 0);
    assert.equal(output.report.changes.length, 0);
    assert.equal(await readFile(path, "utf8"), bytes);
});

test("a directory alias of a cleanup target never counts as independent coverage", async (t) => {
    const root = await fixture(t);
    await symlink(root.workspace, join(root.workspace, "alias"), "dir");
    await writeFile(
        join(root.workspace, "cspell.jsonc"),
        JSON.stringify({
            version: "0.2",
            loadDefaultConfiguration: false,
            dictionaryDefinitions: [
                { name: "custom", path: "./custom.txt" },
                { name: "alias-cover", path: "./alias/custom.txt" },
            ],
            dictionaries: ["custom", "alias-cover"],
        }),
    );
    const before = await readFile(join(root.workspace, "custom.txt"));
    const output = invoke(root, ["clean", "--dictionary", "custom", "--yes"]);
    assert.equal(output.status, 0, output.stderr);
    assert.equal(output.report.summary.duplicates, 0);
    assert.equal(output.report.changes.length, 0);
    assert.deepEqual(await readFile(join(root.workspace, "custom.txt")), before);
});

test("inline custom words never cover themselves through match-dependent native source paths", async (t) => {
    const root = await fixture(t);
    const path = join(root.workspace, "cspell.jsonc");
    const bytes = JSON.stringify({
        version: "0.2",
        loadDefaultConfiguration: false,
        words: ["selfonlyword"],
    });
    await writeFile(path, bytes);
    const output = invoke(root, ["clean", "--dictionary", "words", "--yes"]);
    assert.equal(output.status, 0, output.stderr);
    assert.equal(output.report.summary.duplicates, 0);
    assert.deepEqual(output.report.entries[0].covering, []);
    assert.equal(output.report.changes.length, 0);
    assert.equal(await readFile(path, "utf8"), bytes);
});

test("missing imports/dictionaries and scripted/PnP/global configuration never become clean or execute", async (t) => {
    const root = await fixture(t);
    const marker = join(root.root, "EXECUTED");
    await writeFile(
        join(root.workspace, "evil.mjs"),
        `import fs from 'node:fs';fs.writeFileSync(${JSON.stringify(marker)},'bad');export default {};`,
    );
    await writeFile(
        join(root.workspace, ".pnp.cjs"),
        `require('node:fs').writeFileSync(${JSON.stringify(marker)},'bad')`,
    );
    for (const imported of [
        "./missing.json",
        "@cspell/dict-not-installed/cspell-ext.json",
        "./evil.mjs",
    ]) {
        await writeFile(
            join(root.workspace, "cspell.jsonc"),
            JSON.stringify({ version: "0.2", usePnP: true, import: [imported] }),
        );
        const output = auditCLI(root);
        assert.equal(output.status, 2, imported);
        assert.equal(output.report.complete, false);
        assert.equal(await lstat(marker).catch(() => null), null);
    }
    await writeFile(
        join(root.workspace, "cspell.jsonc"),
        JSON.stringify({
            version: "0.2",
            loadDefaultConfiguration: false,
            dictionaryDefinitions: [{ name: "missing", path: "./missing.txt" }],
            dictionaries: ["missing"],
        }),
    );
    assert.equal(invoke(root, ["audit"]).status, 3);
    await writeFile(
        join(root.workspace, "cspell.jsonc"),
        JSON.stringify({ version: "0.2", loadDefaultConfiguration: false, words: ["domainword"] }),
    );
    const global = join(root.root, "global-config/cspell");
    await mkdir(global, { recursive: true });
    await writeFile(
        join(global, "cspell.json"),
        JSON.stringify({ import: [join(root.workspace, "evil.mjs")] }),
    );
    assert.equal(
        invoke(root, ["audit"], {
            env: { ...root.env, XDG_CONFIG_HOME: join(root.root, "global-config") },
        }).status,
        0,
    );
    assert.equal(await lstat(marker).catch(() => null), null);
});

test("discovery reports a selected scripted config instead of silently auditing a parent JSON", async (t) => {
    const root = await fixture(t);
    const marker = join(root.root, "EXECUTED");
    await rm(join(root.workspace, "cspell.jsonc"));
    await writeFile(
        join(root.root, "cspell.json"),
        JSON.stringify({ version: "0.2", loadDefaultConfiguration: false, words: ["parentword"] }),
    );
    await writeFile(
        join(root.workspace, "cspell.config.mjs"),
        `import fs from 'node:fs';fs.writeFileSync(${JSON.stringify(marker)},'bad');export default {};`,
    );
    const unsupported = invoke(root, ["audit"]);
    assert.equal(unsupported.status, 2);
    assert.equal(unsupported.report.error.code, "unsupported_configuration");
    assert.equal(await lstat(marker).catch(() => null), null);
    await writeFile(
        join(root.workspace, "cspell.jsonc"),
        JSON.stringify({ version: "0.2", loadDefaultConfiguration: false, words: ["localword"] }),
    );
    const supported = invoke(root, ["audit"]);
    assert.equal(supported.status, 0);
    assert.equal(supported.report.config.path, "cspell.jsonc");
    assert.equal(await lstat(marker).catch(() => null), null);
});

test("offline audit rejects HTTP config/dictionary resources without contacting a local server", async (t) => {
    const root = await fixture(t);
    let requests = 0;
    const server = createServer((_request, response) => {
        requests++;
        response.end("coveredword\n");
    });
    await new Promise((done) => {
        server.listen(0, "127.0.0.1", done);
    });
    t.after(
        () =>
            new Promise((done) => {
                server.close(done);
            }),
    );
    const url = `http://127.0.0.1:${server.address().port}/no-network.json?token=SECRET`;
    const offlineCLI = async () => {
        const child = spawn(
            process.execPath,
            [cli, "audit", "--workspace", root.workspace, "--format", "json"],
            { cwd: root.workspace, env: root.env },
        );
        let stdout = "";
        child.stdout.on("data", (data) => {
            stdout += data;
        });
        const status = await new Promise((done, reject) => {
            child.on("error", reject);
            child.on("close", done);
        });
        return { status, stdout, report: JSON.parse(stdout) };
    };
    await writeFile(
        join(root.workspace, "cspell.jsonc"),
        JSON.stringify({ version: "0.2", loadDefaultConfiguration: false, import: [url] }),
    );
    const config = await offlineCLI();
    assert.equal(config.status, 2);
    assert.ok(!config.stdout.includes("SECRET"));
    await writeFile(
        join(root.workspace, "cspell.jsonc"),
        JSON.stringify({
            version: "0.2",
            loadDefaultConfiguration: false,
            dictionaryDefinitions: [{ name: "remote", path: url }],
            dictionaries: ["remote"],
        }),
    );
    const dictionary = await offlineCLI();
    assert.equal(dictionary.status, 3);
    assert.ok(!dictionary.stdout.includes("SECRET"));
    assert.equal(requests, 0);
});

test("installed scope finds frozen packages independently of active language policy; cleanup refuses it", async (t) => {
    const root = await fixture(t);
    await writeFile(join(root.workspace, "custom.txt"), "Aerodactyl\nhello\n");
    const active = auditCLI(root);
    assert.equal(active.report.summary.duplicates, 0);
    const installed = auditCLI(root, ["--scope", "installed"]);
    assert.equal(installed.status, 0, installed.stderr);
    assert.ok(
        installed.report.entries
            .find((entry) => entry.word === "Aerodactyl")
            .covering.some((dict) => dict.name === "pokemon"),
    );
    assert.ok(
        installed.report.entries
            .find((entry) => entry.word === "hello")
            .covering.some((dict) => /en_us/i.test(dict.path)),
    );
    const list = invoke(root, ["list", "--scope", "installed", "--dictionary", "custom"]);
    assert.equal(list.status, 0);
    assert.ok(list.report.dictionaries.some((dict) => dict.name === "pokemon"));
    assert.equal(
        invoke(root, ["clean", "--scope", "installed", "--dictionary", "custom", "--yes"]).status,
        2,
    );
});

test("abort before and after a file replacement leaves source bytes intact and a rollback journal", async (t) => {
    const root = await fixture(t);
    const context = await engine();
    try {
        const project = await loadProject(context, root.workspace);
        const result = await audit(context, project, root.workspace, {
            scope: "active",
            dictionary: ["custom"],
        });
        const plan = cleanupPlan(result, "active");
        assert.equal(plan.length, 1);
        for (const checkpoint of ["backed_up", "file_replaced"]) {
            const controller = new AbortController();
            await assert.rejects(
                applyCleanup(root.workspace, plan, join(root.root, "state/backups"), {
                    signal: controller.signal,
                    onCheckpoint: async (state) => {
                        if (state === checkpoint) controller.abort();
                    },
                }),
                (error) => error.code === "cleanup_interrupted",
            );
            assert.deepEqual(await readFile(plan[0].target.path), plan[0].before);
        }
        const backups = await readdir(join(root.root, "state/backups"));
        for (const backup of backups)
            assert.equal(
                JSON.parse(
                    await readFile(
                        join(root.root, "state/backups", backup, "manifest.json"),
                        "utf8",
                    ),
                ).state,
                "rolled_back",
            );
    } finally {
        await context.close();
    }
});

test("source drift, symlink and hardlink cleanup boundaries fail before changing another file", async (t) => {
    const root = await fixture(t);
    const context = await engine();
    try {
        const project = await loadProject(context, root.workspace);
        const result = await audit(context, project, root.workspace, {
            scope: "active",
            dictionary: ["custom"],
        });
        const plan = cleanupPlan(result, "active");
        await writeFile(plan[0].target.path, "changed after audit\n");
        await assert.rejects(
            verifyObserved(context),
            (error) => error.code === "audit_input_drift",
        );
        await assert.rejects(
            applyCleanup(root.workspace, plan, join(root.root, "state/backups")),
            (error) => error.code === "cleanup_source_drift",
        );
        const victim = join(root.root, "victim.txt");
        await writeFile(victim, plan[0].before);
        await rm(plan[0].target.path);
        await symlink(victim, plan[0].target.path);
        await assert.rejects(
            applyCleanup(root.workspace, plan, join(root.root, "state/backups")),
            (error) => error.code === "unsafe_cleanup_target",
        );
        assert.deepEqual(await readFile(victim), plan[0].before);
    } finally {
        await context.close();
    }
});

test("covering-input drift during backup preparation blocks cleanup and records rollback", async (t) => {
    const root = await fixture(t);
    const context = await engine();
    try {
        const project = await loadProject(context, root.workspace);
        const result = await audit(context, project, root.workspace, {
            scope: "active",
            dictionary: ["custom"],
        });
        const plan = cleanupPlan(result, "active");
        await assert.rejects(
            applyCleanup(root.workspace, plan, join(root.root, "state/backups"), {
                verifyInputs: () => verifyObserved(context),
                onCheckpoint: async (state) => {
                    if (state === "backed_up")
                        await writeFile(
                            join(root.workspace, "cover.txt"),
                            "coverage removed after audit\n",
                        );
                },
            }),
            (error) => error.code === "audit_input_drift",
        );
        assert.deepEqual(await readFile(plan[0].target.path), plan[0].before);
        const [backup] = await readdir(join(root.root, "state/backups"));
        assert.equal(
            JSON.parse(
                await readFile(join(root.root, "state/backups", backup, "manifest.json"), "utf8"),
            ).state,
            "rolled_back",
        );
    } finally {
        await context.close();
    }
});

function archive(files) {
    const chunks = [];
    for (const [path, content] of Object.entries(files)) {
        const bytes = Buffer.from(content);
        const header = Buffer.alloc(512);
        header.write(`package/${path}`);
        header.write("0000644\0", 100);
        header.write("0000000\0", 108);
        header.write("0000000\0", 116);
        header.write(`${bytes.length.toString(8).padStart(11, "0")}\0`, 124);
        header.write("00000000000\0", 136);
        header.fill(32, 148, 156);
        header[156] = 48;
        header.write("ustar\0", 257);
        header.write("00", 263);
        const sum = header.reduce((total, value) => total + value, 0);
        header.write(`${sum.toString(8).padStart(6, "0")}\0 `, 148);
        chunks.push(header, bytes, Buffer.alloc((512 - (bytes.length % 512)) % 512));
    }
    return gzipSync(Buffer.concat([...chunks, Buffer.alloc(1024)]));
}

test("explicit offline sync validates archives, publishes a frozen snapshot and never falls back on changed cache", async (t) => {
    const root = await fixture(t);
    const name = "@cspell/dict-fixture";
    const data = archive({
        "package.json": JSON.stringify({ name, version: "1.0.0" }),
        "cspell-ext.json": JSON.stringify({
            version: "0.2",
            dictionaryDefinitions: [{ name: "upstream-fixture", path: "./dict.txt" }],
            dictionaries: ["upstream-fixture"],
        }),
        "dict.txt": "domainonlyword\n",
    });
    const path = join(root.root, "fixture.tgz");
    await writeFile(path, data);
    const manifest = {
        schema_version: 1,
        packages: [
            {
                name,
                version: "1.0.0",
                url: pathToFileURL(path).href,
                integrity: `sha512-${createHash("sha512").update(data).digest("base64")}`,
            },
        ],
    };
    await writeFile(join(root.workspace, "sync.json"), JSON.stringify(manifest));
    const args = ["sync", "--manifest", "sync.json", "--offline"];
    assert.equal(invoke(root, args).status, 2);
    assert.equal(invoke(root, [...args, "--dry-run"]).status, 0);
    assert.equal(await lstat(join(root.root, "cache")).catch(() => null), null);
    const synchronized = invoke(root, [...args, "--yes"]);
    assert.equal(synchronized.status, 0, synchronized.stderr);
    const upstream = auditCLI(root, ["--scope", "upstream", "--offline"]);
    assert.equal(upstream.status, 0, upstream.stderr);
    assert.equal(upstream.report.snapshot_sha256, synchronized.report.snapshot_sha256);
    assert.ok(
        upstream.report.entries
            .find((entry) => entry.word === "domainonlyword")
            .covering.some((dict) => dict.name === "upstream-fixture"),
    );
    const cache = join(root.root, "cache/egolint/cspell-dicts");
    const pointerBefore = await readFile(join(cache, "current.json"));
    const snapshot = await readSnapshot(cache);
    const dictionaryPath = join(snapshot.root, "node_modules/@cspell/dict-fixture/dict.txt");
    const context = await engine();
    try {
        const project = await loadProject(context, root.workspace);
        context.expected.root = snapshot.root;
        context.expected.hashes = snapshot.expectedInputs;
        await writeFile(dictionaryPath, "changed before first native read\n");
        const definitions = await packageDefinitions(context, snapshot.packages, snapshot.root);
        await assert.rejects(
            audit(
                context,
                project,
                root.workspace,
                { scope: "upstream", dictionary: ["custom"] },
                definitions,
            ),
            (error) => error.code === "dictionary_load_failed",
        );
    } finally {
        await context.close();
    }
    await writeFile(dictionaryPath, "domainonlyword\n");
    const extra = join(snapshot.root, "node_modules/@cspell/dict-fixture/unrecorded.txt");
    await writeFile(extra, "unrecorded\n");
    const unrecorded = auditCLI(root, ["--scope", "upstream"]);
    assert.equal(unrecorded.status, 3);
    assert.equal(unrecorded.report.error.code, "cache_unrecorded_input");
    await rm(extra);
    manifest.packages[0].integrity = "sha512-AA==";
    await writeFile(join(root.workspace, "sync.json"), JSON.stringify(manifest));
    assert.equal(invoke(root, [...args, "--yes"]).status, 3);
    assert.deepEqual(await readFile(join(cache, "current.json")), pointerBefore);
    const pointer = JSON.parse(pointerBefore);
    await writeFile(
        join(cache, pointer.snapshot, "node_modules/@cspell/dict-fixture/dict.txt"),
        "changed\n",
    );
    const changed = auditCLI(root, ["--scope", "upstream"]);
    assert.equal(changed.status, 3);
    assert.equal(changed.report.error.code, "cache_digest_mismatch");
});

test("archive traversal, missing cache and unsafe state roots are explicit failures", async (t) => {
    const root = await fixture(t);
    assert.equal(auditCLI(root, ["--scope", "upstream"]).status, 3);
    const data = archive({ "../escape.txt": "bad" });
    const path = join(root.root, "bad.tgz");
    await writeFile(path, data);
    const manifest = {
        schema_version: 1,
        packages: [
            {
                name: "@cspell/dict-fixture",
                version: "1.0.0",
                url: pathToFileURL(path).href,
                integrity: `sha512-${createHash("sha512").update(data).digest("base64")}`,
            },
        ],
    };
    await writeFile(join(root.workspace, "sync.json"), JSON.stringify(manifest));
    const output = invoke(root, ["sync", "--manifest", "sync.json", "--offline", "--yes"]);
    assert.equal(output.status, 3);
    assert.equal(output.report.error.code, "unsafe_archive");
    assert.equal(await lstat(join(root.root, "escape.txt")).catch(() => null), null);
    const inside = invoke(root, ["clean", "--dictionary", "custom", "--yes"], {
        env: { ...root.env, XDG_STATE_HOME: join(root.workspace, ".state") },
    });
    assert.equal(inside.status, 2);
    assert.equal(await lstat(join(root.workspace, ".state")).catch(() => null), null);
});
