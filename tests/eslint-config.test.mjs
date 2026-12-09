// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { ESLint } from "eslint";

import eslintConfiguration from "../.config/lint/javascript/eslint.config.mjs";

test("loads every JSON language from the package's default export", () => {
    assert.ok(Array.isArray(eslintConfiguration));

    const configuredLanguages = eslintConfiguration
        .map((configuration) => configuration.language)
        .filter((language) => typeof language === "string");

    assert.deepEqual(
        configuredLanguages.filter((language) => language.startsWith("json/")),
        ["json/json", "json/jsonc", "json/json5"],
    );
});

test("actual ESLint parses ESM tooling imports/exports while CommonJS extensions keep their mode", async (t) => {
    const root = await mkdtemp(join(tmpdir(), "egolint-eslint-module-"));
    t.after(() => rm(root, { recursive: true, force: true }));
    await mkdir(join(root, "scripts"));
    await writeFile(
        join(root, "tsconfig.json"),
        JSON.stringify({
            compilerOptions: {
                allowJs: true,
                module: "NodeNext",
                moduleResolution: "NodeNext",
                target: "ES2022",
            },
            include: ["scripts/**/*"],
        }),
    );
    await writeFile(join(root, "scripts/value.mjs"), "export const value = 1;\n");
    for (const extension of ["mjs", "mts"])
        await writeFile(
            join(root, `scripts/esm-regression.${extension}`),
            'import { value } from "./value.mjs"; export const result = value;\n',
        );
    for (const extension of ["cjs", "cts"])
        await writeFile(
            join(root, `scripts/commonjs-regression.${extension}`),
            "module.exports = 1;\n",
        );
    const eslint = new ESLint({
        cwd: root,
        overrideConfigFile: true,
        overrideConfig: [
            ...eslintConfiguration,
            {
                files: ["**/*.mts", "**/*.cts"],
                languageOptions: { parserOptions: { tsconfigRootDir: root } },
            },
        ],
    });
    for (const extension of ["mjs", "mts"]) {
        const [result] = await eslint.lintText(
            'import { value } from "./value.mjs"; export const result = value;',
            { filePath: `scripts/esm-regression.${extension}` },
        );
        assert.equal(result.fatalErrorCount, 0, JSON.stringify(result.messages));
        assert.equal(result.errorCount, 0, JSON.stringify(result.messages));
    }
    for (const extension of ["cjs", "cts"]) {
        const path = `scripts/commonjs-regression.${extension}`;
        const [result] = await eslint.lintText(
            'module.exports = require("node:path").basename("fixture.txt");',
            { filePath: path },
        );
        assert.equal(result.fatalErrorCount, 0, JSON.stringify(result.messages));
        const config = await eslint.calculateConfigForFile(path);
        assert.equal(config.languageOptions.sourceType, "commonjs");
    }
    const [invalid] = await eslint.lintText("export const value = 1;", {
        filePath: "scripts/commonjs-regression.cjs",
    });
    assert.equal(invalid.fatalErrorCount, 1);
});
