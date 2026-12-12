// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT
"use strict";

const assert = require("node:assert/strict");
const test = require("node:test");
const { mkdtempSync, readFileSync, writeFileSync, symlinkSync, rmSync } = require("node:fs");
const { tmpdir } = require("node:os");
const { resolve, join } = require("node:path");
const { spawnSync } = require("node:child_process");
const { createHash } = require("node:crypto");
const core = require("../integrations/change-history/core.cjs");
const { inspectMigration } = require("../integrations/change-history/migration.cjs");
const engine = core.createEngine();
const root = resolve(__dirname, "..");
const script = resolve(root, "scripts/change-history.mjs");
const examples = require("../vendor/hygiene/change-history/examples.json");
const local = (message, context = "commit", parent_count = 1, options = {}) =>
    engine.validateLocal({ message, context, parent_count }, options);
const cli = (args, options = {}) =>
    spawnSync(process.execPath, [script, ...args], {
        encoding: "utf8",
        timeout: 15000,
        ...options,
    });
const temporary = (t) => {
    const path = mkdtempSync(join(tmpdir(), "egolint-change-history-"));
    t.after(() => rmSync(path, { recursive: true, force: true }));
    return path;
};

test("exact reviewed owner bytes and proposed authority are preserved", () => {
    const selected = require("../integrations/change-history/selection.json");
    for (const [file, digest] of Object.entries(selected.files_sha256)) {
        assert.equal(
            createHash("sha256")
                .update(readFileSync(resolve(root, "vendor/hygiene/change-history", file)))
                .digest("hex"),
            digest,
        );
    }
    assert.equal(engine.policy.approval, null);
    assert.equal(engine.policy.enforcement, "observe");
    assert.ok(Object.isFrozen(engine.policy.types[0]));
});

for (const fixture of examples.cases) {
    test(`owner reference fixture: ${fixture.id}`, () => {
        const result = engine.analyzeEnvelope(fixture.input);
        assert.equal(result.syntax, fixture.expected.syntax);
        if (fixture.expected.release_hint)
            assert.equal(result.release_hint, fixture.expected.release_hint);
        if (fixture.expected.diagnostic)
            assert.ok(result.diagnostics.includes(fixture.expected.diagnostic));
        if (fixture.expected.trailers) assert.deepEqual(result.trailers, fixture.expected.trailers);
        assert.equal(result.qualification.identity_signature_dco, "not-verified");
    });
}

test("all twelve core types carry explicit non-breaking release hints", () => {
    const hints = {
        build: "none",
        chore: "none",
        ci: "none",
        docs: "none",
        feat: "minor",
        fix: "patch",
        perf: "patch",
        refactor: "none",
        revert: "review_required",
        security: "patch",
        style: "none",
        test: "none",
    };
    for (const row of engine.policy.types) {
        const message = `${row.type}(api): ${row.emoji} preserve bounded values${
            row.type === "revert" ? `\n\nReverts: ${"a".repeat(40)}` : ""
        }`;
        const report = local(message);
        assert.equal(report.analysis.syntax, "valid", row.type);
        assert.equal(report.analysis.release_hint, hints[row.type]);
        assert.equal(report.enforcement.blocking, false);
    }
});

test("exact emoji spellings reject unrelated emoji shortcodes and missing variation selectors", () => {
    for (const message of [
        "fix(api): ✨ repair the selector",
        "fix(api): :bug: repair the selector",
        "perf(api): ⚡ improve the selector",
        "refactor(api): ♻ simplify the selector",
    ]) {
        assert.ok(local(message).analysis.diagnostics.includes("EMOJI_MISMATCH"));
    }
});

test("all explicit breaking changes give major hints except reverts", () => {
    for (const row of engine.policy.types) {
        const result = local(
            `${row.type}(api)!: ${row.emoji} replace bounded values${
                row.type === "revert" ? `\n\nReverts: ${"a".repeat(40)}` : ""
            }`,
        );
        assert.equal(result.analysis.syntax, "valid");
        assert.equal(
            result.analysis.release_hint,
            row.type === "revert" ? "review_required" : "major",
        );
    }
    assert.equal(
        local("refactor(api): ♻️ replace bounded values\n\nBREAKING-CHANGE: callers must migrate")
            .analysis.release_hint,
        "major",
    );
});

test("scope segments and suffixes follow the pinned grammar", () => {
    for (const scope of ["api/core", "deps", "0-api", "a.b", "a_b"])
        assert.equal(engine.checkScope(scope), true);
    for (const scope of ["", "../api", "api//core", "api/../core", "api/.", "api-", "Api", "api\n"])
        assert.equal(engine.checkScope(scope), false, scope);
});

test("strict text validation never rewrites whitespace NFC or placeholders", () => {
    const cases = [
        ["feat(api):  ✨ add bounded values", "SUBJECT_SHAPE"],
        ["feat(api): ✨ Add bounded values", "DESCRIPTION_INITIAL"],
        ["feat(api): ✨ add  bounded values", "DESCRIPTION_SHAPE"],
        ["feat(api): ✨ add bounded values.", "DESCRIPTION_SHAPE"],
        ["feat(api): ✨ wip", "PLACEHOLDER"],
        ["feat(api): ✨ add cafe\u0301 values", "SUBJECT_UNICODE"],
        ["feat(api): ✨ add\tvalues", "SUBJECT_CONTROL"],
    ];
    for (const [message, code] of cases)
        assert.ok(local(message).analysis.diagnostics.includes(code), code);
    const prefix = "feat(api): ✨ ";
    assert.equal(local(prefix + "a".repeat(100 - [...prefix].length)).analysis.syntax, "valid");
    assert.ok(
        local(prefix + "a".repeat(101 - [...prefix].length)).analysis.diagnostics.includes(
            "SUBJECT_LENGTH",
        ),
    );
});

test("body and final trailer blocks preserve breaking and provenance distinctions", () => {
    assert.equal(
        local(
            "fix(api): 🐛 preserve values\n\nParagraph.\n\nRefs: #49\nSigned-off-by: synthetic claim\n continued claim",
        ).analysis.syntax,
        "valid",
    );
    assert.ok(
        local("fix(api): 🐛 preserve values\nbody").analysis.diagnostics.includes("BODY_SEPARATOR"),
    );
    assert.ok(
        local(
            "fix(api): 🐛 preserve values\n\nUnknown: private trailer",
        ).analysis.diagnostics.includes("TRAILER_UNREGISTERED"),
    );
    assert.ok(
        local(
            "fix(api): 🐛 preserve values\n\nBREAKING CHANGE: migrate\n\nUnrelated prose.",
        ).analysis.diagnostics.includes("BREAKING_MARKER_LOCATION"),
    );
    assert.ok(
        local("revert(api): ⏪ restore prior values").analysis.diagnostics.includes(
            "REVERT_TARGET_REQUIRED",
        ),
    );
    assert.equal(
        local("fix(api): 🐛 preserve values\r\n\r\nRefs: #49\r\n").analysis.syntax,
        "valid",
    );
});

test("context is explicit and automation never supplies an exemption", () => {
    assert.equal(local("Merge pull request #7", "merge", 2).analysis.syntax, "context_only");
    assert.throws(() => local("Merge pull request #7", "merge", 1), core.ContractError);
    assert.ok(
        local("fix(api): 🐛 preserve values", "commit", 2).analysis.diagnostics.includes(
            "MERGE_CONTEXT_REQUIRED",
        ),
    );
    assert.ok(
        local("feat(api): ✨ add values\n", "pr_title").analysis.diagnostics.includes(
            "PR_TITLE_MULTILINE",
        ),
    );
    for (const context of ["bot", "dependency", "generated"])
        assert.equal(local("wip", context).analysis.syntax, "invalid");
    assert.equal(
        local("chore(release): 🔧 prepare v1.2.3", "release").analysis.release_hint,
        "none",
    );
    assert.ok(
        local("chore(release)!: 🔧 prepare v1.2.3", "release").analysis.diagnostics.includes(
            "RELEASE_CONTEXT",
        ),
    );
});

test("protected envelope payloads are not accessed and private local checks remain text-free", () => {
    const protectedInput = { visibility: "private" };
    Object.defineProperty(protectedInput, "message", {
        get() {
            throw Error("protected payload accessed");
        },
    });
    assert.equal(engine.analyzeEnvelope(protectedInput).syntax, "not_admitted");
    const report = local(
        "fix(private-scope): 🐛 preserve private-marker-token\n\nRefs: private-trailer-token",
    );
    const encoded = JSON.stringify(report);
    for (const value of ["private-scope", "private-marker-token", "private-trailer-token"])
        assert.ok(!encoded.includes(value));
    assert.equal(report.publication, "local-review-only");
});

test("malformed public inputs are incompatible rather than fabricated syntax passes", () => {
    for (const input of [
        { context: "commit", message: "ok", parent_count: true },
        { context: "unknown", message: "ok", parent_count: 1 },
        { context: "commit", message: "\ud800", parent_count: 1 },
        { context: "commit", message: "é".repeat(32769), parent_count: 1 },
    ])
        assert.throws(() => engine.validateLocal(input), core.ContractError);
});

test("scope profiles can constrain vocabulary but cannot redefine policy", () => {
    const scopes = engine.readScopes({
        schema_version: "egolint.commit-scopes/v1",
        scopes: ["api", "docs"],
    });
    assert.equal(
        local("fix(api): 🐛 preserve values", "commit", 1, { scopes }).local_scopes.state,
        "allowed",
    );
    const report = local("fix(deps): 🐛 preserve values", "commit", 1, { scopes });
    assert.equal(report.local_scopes.state, "unlisted");
    assert.equal(report.enforcement.would_fail, true);
    for (const value of [
        { schema_version: "egolint.commit-scopes/v1", scopes: ["api"], types: [] },
        { schema_version: "egolint.commit-scopes/v1", scopes: ["api", "api"] },
        { schema_version: "egolint.commit-scopes/v1", scopes: ["api/../core"] },
    ])
        assert.throws(() => engine.readScopes(value), core.ContractError);
});

test("proposed policy cannot be promoted through enforcement options", () => {
    for (const mode of ["ratchet", "enforce", "unknown"])
        assert.throws(
            () => local("feat(api): ✨ add values", "commit", 1, { mode }),
            /POLICY_OBSERVE_ONLY/u,
        );
});

test("authoring shares policy types exact emoji scope and trailer validation", () => {
    for (const row of engine.choices().types) {
        const answers = {
            type: row.type,
            scope: "api",
            description: "preserve bounded values",
            trailers: row.type === "revert" ? [{ token: "Reverts", value: "a".repeat(40) }] : [],
        };
        const composed = engine.compose(answers);
        assert.equal(local(composed).analysis.syntax, "valid");
        assert.ok(composed.startsWith(`${row.type}(api): ${row.emoji} `));
    }
    assert.throws(
        () => engine.compose({ type: "feature", scope: "api", description: "add values" }),
        core.ContractError,
    );
    assert.throws(
        () => engine.compose({ type: "feat", scope: "api", description: " wip " }),
        core.ContractError,
    );
    const breaking = engine.compose({
        type: "feat",
        scope: "api",
        description: "replace values",
        breaking: true,
        trailers: [{ token: "BREAKING CHANGE", value: "first line\nsecond line" }],
    });
    assert.equal(local(breaking).analysis.release_hint, "major");
});

test("Commitizen-compatible host receives contract-derived choices and a validated message", async () => {
    const { prompter } = require("../integrations/change-history/commitizen.cjs");
    let questions;
    let message;
    await prompter(
        {
            prompt: async (value) => {
                questions = value;
                return {
                    type: "feat",
                    scope: "api",
                    breaking: true,
                    description: "replace bounded values",
                    body: "Synthetic body.",
                    breakingRationale: "Callers must migrate.",
                };
            },
        },
        (value) => {
            message = value;
        },
    );
    assert.deepEqual(
        questions[0].choices.map((choice) => choice.value),
        engine.policy.types.map((row) => row.type),
    );
    assert.equal(local(message).analysis.release_hint, "major");
    let committed = false;
    await assert.rejects(
        prompter(
            { prompt: async () => ({ type: "legacy", scope: "api", description: "add values" }) },
            () => {
                committed = true;
            },
        ),
        core.ContractError,
    );
    assert.equal(committed, false);
});

test("strict JSON transport rejects duplicate decoded keys non-finite values depth and malformed UTF8", () => {
    for (const content of [
        '{"a":1,"a":2}',
        '{"a":1,"\\u0061":2}',
        '{"n":1e999}',
        '{"text":"\\ud800"}',
        `${"[".repeat(65)}0${"]".repeat(65)}`,
    ])
        assert.throws(() => core.parseJson(Buffer.from(content)), core.ContractError);
    assert.throws(() => core.parseJson(Buffer.from([0xff])), core.ContractError);
    assert.throws(() => core.parseJson(Buffer.from("\ufeff{}")), core.ContractError);
    assert.deepEqual(core.parseJson(Buffer.from('{"a":{"a":1},"b":["a"]}')), {
        a: { a: 1 },
        b: ["a"],
    });
});

test("CLI checks are advisory JSON and compose emits exact authored bytes", (t) => {
    const directory = temporary(t);
    const input = join(directory, "input.txt");
    writeFileSync(input, "fix(api): ✨ repair private-cli-marker");
    const result = cli(["check", "--message-file", input]);
    assert.equal(result.status, 0, result.stderr);
    const report = JSON.parse(result.stdout);
    assert.equal(report.analysis.syntax, "invalid");
    assert.equal(report.enforcement.would_fail, true);
    assert.ok(!result.stdout.includes("private-cli-marker"));
    const authored = cli([
        "compose",
        "--input",
        resolve(__dirname, "fixtures/change-history/authoring.json"),
    ]);
    assert.equal(authored.status, 0, authored.stderr);
    assert.equal(
        authored.stdout,
        engine.compose(require("./fixtures/change-history/authoring.json")),
    );
    const piped = cli(["check", "--stdin"], { input: authored.stdout });
    assert.equal(JSON.parse(piped.stdout).analysis.syntax, "valid");
});

test("CLI rejects ambiguous arguments unsupported enforcement and incompatible policy", (t) => {
    for (const args of [
        ["check"],
        ["check", "--stdin", "--mode", "enforce"],
        ["check", "--stdin", "--stdin"],
        ["unknown"],
        ["choices", "--extra"],
        ["check", "--stdin", "--input", "unused"],
    ]) {
        const result = cli(args, { input: "private-error-marker" });
        assert.equal(result.status, 2);
        assert.ok(!result.stderr.includes("private-error-marker"));
        assert.equal(result.stdout, "");
    }
    const path = join(temporary(t), "policy.json");
    writeFileSync(path, "{}");
    const result = cli(["choices", "--policy", path]);
    assert.equal(result.status, 2);
    assert.equal(JSON.parse(result.stderr).code, "POLICY_PIN_MISMATCH");
});

test("CLI file transport refuses symlinks oversized inputs and private path diagnostics", (t) => {
    const directory = temporary(t);
    const input = join(directory, "input");
    const link = join(directory, "link");
    writeFileSync(input, "fix(api): 🐛 preserve values");
    symlinkSync(input, link);
    for (const path of [link, directory, join(directory, "private-missing")]) {
        const result = cli(["check", "--message-file", path]);
        assert.equal(result.status, 2);
        assert.ok(!result.stderr.includes(directory));
    }
    writeFileSync(input, "x".repeat(65537));
    assert.equal(cli(["check", "--message-file", input]).status, 2);
});

test("private envelope omits payload and does not inspect selected scope file", (t) => {
    const directory = temporary(t);
    const input = join(directory, "input.json");
    writeFileSync(
        input,
        JSON.stringify({ visibility: "private", message: { private: "payload-marker" } }),
    );
    const result = cli(["check", "--input", input, "--scopes", join(directory, "absent")]);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(JSON.parse(result.stdout).analysis.syntax, "not_admitted");
    assert.ok(!result.stdout.includes("payload-marker"));
});

test("named pipes are refused without waiting for a writer", (t) => {
    const directory = temporary(t);
    const fifo = join(directory, "message.fifo");
    const created = spawnSync("mkfifo", [fifo], { encoding: "utf8", timeout: 5000 });
    assert.equal(created.status, 0, created.stderr);
    const result = cli(["check", "--message-file", fifo]);
    assert.equal(result.status, 2);
    assert.equal(JSON.parse(result.stderr).code, "INPUT_FILE_TYPE");
});

test("the local hook delegates literal file arguments and preserves source bytes", (t) => {
    const directory = temporary(t);
    const message = join(directory, "message with spaces");
    const bytes = Buffer.from("fix(api): ✨ preserve hook-marker values");
    writeFileSync(message, bytes);
    const hook = resolve(root, "integrations/change-history/commit-msg.example.sh");
    const result = spawnSync("/bin/sh", [hook, message], {
        env: { PATH: process.env.PATH, EGOLINT_SOURCE_ROOT: root },
        encoding: "utf8",
        timeout: 15000,
    });
    assert.equal(result.status, 0, result.stderr);
    assert.equal(JSON.parse(result.stdout).enforcement.would_fail, true);
    assert.ok(!result.stdout.includes("hook-marker"));
    assert.deepEqual(readFileSync(message), bytes);
});

test("migration observations flag incompatibilities without copying private labels or changing bytes", () => {
    const paths = ["cz-emoji.json", "commitlint.json"].map((name) =>
        resolve(__dirname, "fixtures/change-history", name),
    );
    for (const [index, path] of paths.entries()) {
        const before = readFileSync(path);
        const report = inspectMigration(
            JSON.parse(before),
            index === 0 ? "cz-emoji" : "commitlint-json",
            engine,
        );
        assert.equal(report.changes_applied, false);
        assert.ok(report.diagnostics.includes("UNREGISTERED_TYPES_REQUIRE_REVIEW"));
        assert.ok(!JSON.stringify(report).includes("sentinel"));
        assert.deepEqual(readFileSync(path), before);
        const result = cli([
            "migration",
            "--format",
            index === 0 ? "cz-emoji" : "commitlint-json",
            "--input",
            path,
        ]);
        assert.equal(result.status, 0, result.stderr);
    }
});

test("executable migration configurations are never loaded or evaluated", (t) => {
    const directory = temporary(t);
    const input = join(directory, "configuration.cjs");
    writeFileSync(input, "throw Error('private-executable-marker');");
    const result = cli(["migration", "--format", "executable-config", "--input", input]);
    assert.equal(result.status, 0);
    assert.deepEqual(JSON.parse(result.stdout).diagnostics, ["EXECUTABLE_CONFIG_NOT_EVALUATED"]);
    assert.ok(!result.stdout.includes("private-executable-marker"));
});

test("actual Commitlint adapter warns with text-free diagnostics using the shared validator", () => {
    const command = resolve(root, "node_modules/.bin/commitlint");
    const configuration = resolve(root, "integrations/change-history/commitlint.config.cjs");
    const valid = spawnSync(command, ["--config", configuration], {
        encoding: "utf8",
        input: "fix(api): 🐛 preserve values\n",
        timeout: 15000,
    });
    assert.equal(valid.status, 0, valid.stderr);
    const invalid = spawnSync(command, ["--config", configuration], {
        encoding: "utf8",
        input: "fix(api): ✨ repair private-hook-marker\n",
        timeout: 15000,
    });
    assert.equal(invalid.status, 0, invalid.stderr);
    assert.ok(
        (invalid.stdout + invalid.stderr).includes("EMOJI_MISMATCH"),
        invalid.stdout + invalid.stderr,
    );
    assert.ok(!(invalid.stdout + invalid.stderr).includes("private-hook-marker"));
});

test("PR environment adapter treats the title as literal data and retains no prose", () => {
    const program = resolve(root, "integrations/change-history/check-pr-title.cjs");
    const result = spawnSync(process.execPath, [program], {
        encoding: "utf8",
        env: {
            PATH: process.env.PATH,
            EGOLINT_PR_TITLE: "fix(api): ✨ repair private-pr-marker $(literal)",
        },
        timeout: 15000,
    });
    assert.equal(result.status, 0, result.stderr);
    assert.equal(JSON.parse(result.stdout).analysis.syntax, "invalid");
    assert.ok(!result.stdout.includes("private-pr-marker"));
});
