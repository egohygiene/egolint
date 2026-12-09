// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

// Executed only inside the qualified OS boundary, with source supplied on stdin.
import { createHash } from "node:crypto";
import {
    parse,
    MermaidParseError,
} from "/provider/node_modules/@mermaid-js/parser/dist/mermaid-parser.core.mjs";
import MarkdownIt from "/provider/node_modules/markdown-it/dist/markdown-it.mjs";

const LIMIT = 32;
const TYPES = new Map([
    ["info", "info"],
    ["pie", "pie"],
    ["packet", "packet"],
    ["packet-beta", "packet"],
    ["architecture-beta", "architecture"],
    ["gitGraph", "gitGraph"],
]);
const sha = (value) => createHash("sha256").update(value).digest("hex");
const point = (line, column = 1) => ({ line, column });
const diagnostic = (state, reason, start, end) => ({
    state,
    reason,
    region: { start: point(start), end: point(end) },
});

async function validate(format, source, start, end, truncated = false, offsets = []) {
    const base = { format, source_sha256: sha(source), scope: "upstream-syntax-only" };
    if (truncated) return { ...base, ...diagnostic("truncated", "diagram.truncated", start, end) };
    if (source.trim() === "")
        return { ...base, ...diagnostic("empty", "diagram.empty", start, end) };
    if (format !== "mermaid")
        return { ...base, ...diagnostic("unavailable", "diagram.format-unavailable", start, end) };
    // These are trust-boundary exclusions, not substitute language semantics.
    // Do not interpret consumer initialization, callbacks, includes or scripts.
    if (/%%\{|^\s*---\s*$|^\s*(?:click\s|!include|!import|<script)/m.test(source)) {
        return {
            ...base,
            ...diagnostic("unavailable", "diagram.active-content-unavailable", start, end),
        };
    }
    const meaningful = source
        .split(/\r?\n/)
        .find((line) => line.trim() && !line.trim().startsWith("%%"));
    const token = meaningful?.trim().split(/\s/, 1)[0];
    const kind = TYPES.get(token);
    if (!kind)
        return { ...base, ...diagnostic("unknown", "diagram.syntax-unqualified", start, end) };
    try {
        await parse(kind, source);
        return { ...base, ...diagnostic("valid", "diagram.syntax-accepted", start, end) };
    } catch (error) {
        if (!(error instanceof MermaidParseError)) throw error;
        const issue = error.result.lexerErrors[0] ?? error.result.parserErrors[0]?.token;
        const relativeLine = issue?.line ?? issue?.startLine;
        const relativeColumn = issue?.column ?? issue?.startColumn;
        const line =
            Number.isInteger(relativeLine) && relativeLine > 0
                ? Math.min(end, start + relativeLine - 1)
                : end;
        const column =
            Number.isInteger(relativeColumn) && relativeColumn > 0
                ? Math.min(65536, relativeColumn + (offsets[relativeLine - 1] ?? 0))
                : 1;
        return {
            ...base,
            ...diagnostic("invalid", "diagram.syntax-rejected", line, line),
            region: { start: point(line, column), end: point(line, column) },
        };
    }
}

try {
    let input = "";
    for await (const chunk of process.stdin) input += chunk;
    const request = JSON.parse(input);
    const lines = request.source.split("\n");
    let results;
    if (request.format === "markdown") {
        const parser = new MarkdownIt("commonmark", { html: false });
        const tokens = parser.parse(request.source, {});
        const fences = tokens.filter(
            (token) =>
                token.type === "fence" &&
                ["mermaid", "plantuml", "puml", "excalidraw"].includes(
                    token.info.trim().split(/\s/, 1)[0],
                ),
        );
        if (fences.length > LIMIT) {
            results = [diagnostic("truncated", "diagram.source-count-limit", 1, lines.length)];
        } else {
            results = [];
            for (const token of fences) {
                const label = token.info.trim().split(/\s/, 1)[0];
                if (token.level !== 0) {
                    results.push(
                        diagnostic(
                            "unavailable",
                            "diagram.embedding-unqualified",
                            token.map[0] + 1,
                            token.map[1],
                        ),
                    );
                    continue;
                }
                const closing = lines[token.map[1] - 1] ?? "";
                const marker = token.markup[0] === "`" ? "`" : "~";
                const closed = new RegExp(`^ {0,3}${marker}{${token.markup.length},}\\s*$`).test(
                    closing,
                );
                const offsets = token.content.split("\n").map((line, index) => {
                    const raw = lines[token.map[0] + 1 + index] ?? "";
                    return raw.endsWith(line) ? raw.length - line.length : 0;
                });
                results.push(
                    await validate(
                        label === "puml" ? "plantuml" : label,
                        token.content,
                        token.map[0] + 2,
                        Math.max(token.map[0] + 2, token.map[1] - (closed ? 1 : 0)),
                        !closed,
                        offsets,
                    ),
                );
            }
            if (results.length === 0)
                results.push(
                    diagnostic(
                        request.source.trim() ? "unknown" : "empty",
                        "diagram.no-sources",
                        1,
                        lines.length,
                    ),
                );
        }
    } else {
        results = [await validate(request.format, request.source, 1, lines.length)];
    }
    process.stdout.write(JSON.stringify({ schema_version: 1, results }));
} catch {
    // Never forward parser prose, source fragments, URLs, labels or stack traces.
    process.stdout.write(JSON.stringify({ schema_version: 1, execution_error: true }));
    process.exitCode = 3;
}
