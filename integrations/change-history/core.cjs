// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT
"use strict";

const { createHash } = require("node:crypto");
const { constants, openSync, closeSync, readSync, fstatSync, lstatSync } = require("node:fs");
const { resolve, dirname } = require("node:path");
const selection = require("./selection.json");

const INPUT_SCHEMA = "egohygiene.change-history-input/v1";
const ANALYSIS_SCHEMA = "egohygiene.change-history-analysis/v1";
const MAX_ENVELOPE = 262144;
const MAX_MESSAGE = 65536;
// eslint-disable-next-line no-control-regex -- Match the selected policy's Python-compatible whitespace.
const trimWhitespace = /^[\p{White_Space}\u001c-\u001f]+|[\p{White_Space}\u001c-\u001f]+$/gu;
const trailerPattern = /^(BREAKING CHANGE|[A-Za-z][A-Za-z0-9.-]*): ([\s\S]+)$/u;
const diagnosticGuidance = Object.freeze({
    SOURCE_NOT_ADMITTED:
        "The envelope does not declare public source; its payload was not inspected.",
    SUBJECT_SHAPE: "Use type(scope)[!]: followed by the exact mapped emoji and description.",
    EMOJI_MISMATCH: "Select the exact Unicode emoji associated with the canonical type.",
    SUBJECT_LENGTH: "Keep the complete subject within the selected code-point ceiling.",
    SUBJECT_UNICODE: "Author NFC text; existing messages are never normalized automatically.",
    SUBJECT_CONTROL: "Remove control characters from the subject.",
    SCOPE_SHAPE: "Use the contract's component grammar and valid slash segments.",
    TYPE_UNREGISTERED: "Select a core type; legacy names need an explicitly reviewed extension.",
    DESCRIPTION_INITIAL: "Begin the description with a lowercase ASCII letter.",
    DESCRIPTION_SHAPE: "Avoid surrounding or doubled spaces and terminal periods.",
    PLACEHOLDER: "Describe the actual change rather than a placeholder.",
    BODY_SEPARATOR: "Separate the body from the subject with a blank line.",
    TRAILER_CONTINUATION: "Indent continuation lines in the final trailer block.",
    TRAILER_UNREGISTERED: "Select a registered trailer token.",
    BREAKING_MARKER_LOCATION: "Place breaking trailers in the bounded final trailer block.",
    REVERT_TARGET_REQUIRED: "Provide exactly one Reverts trailer with a full lowercase Git SHA.",
    RELEASE_CONTEXT: "Release metadata uses chore(release) without a breaking declaration.",
    MERGE_CONTEXT_REQUIRED: "Declare merge context for messages with multiple parents.",
    MERGE_CONTEXT_ONLY: "Review constituent changes; merge prose supplies no release decision.",
    PR_TITLE_MULTILINE: "Provide one PR-title line without a terminal newline.",
    LOCAL_SCOPE_UNLISTED: "Select a scope from the explicitly supplied repository vocabulary.",
});

class ContractError extends Error {
    constructor(code) {
        super(code);
        this.name = "ContractError";
        this.code = code;
    }
}

function requireCondition(condition, code = "INPUT_INCOMPATIBLE") {
    if (!condition) throw new ContractError(code);
}

function plainRecord(value) {
    return (
        value !== null &&
        typeof value === "object" &&
        !Array.isArray(value) &&
        [Object.prototype, null].includes(Object.getPrototypeOf(value))
    );
}

function closedRecord(value, fields) {
    requireCondition(
        plainRecord(value) && Object.keys(value).every((key) => fields.includes(key)),
        "INPUT_FIELDS",
    );
}

function scalarString(value) {
    return typeof value === "string" && !/\p{Surrogate}/u.test(value);
}

function freeze(value) {
    if (value && typeof value === "object") {
        for (const item of Object.values(value)) freeze(item);
        Object.freeze(value);
    }
    return value;
}

function readDescriptor(descriptor, maximum) {
    requireCondition(
        Number.isSafeInteger(maximum) && maximum > 0 && maximum <= MAX_ENVELOPE,
        "INPUT_LIMIT",
    );
    const buffer = Buffer.alloc(maximum + 1);
    let offset = 0;
    while (offset < buffer.length) {
        const count = readSync(descriptor, buffer, offset, buffer.length - offset, null);
        if (count === 0) break;
        offset += count;
    }
    requireCondition(offset > 0 && offset <= maximum, "INPUT_SIZE");
    return buffer.subarray(0, offset);
}

function readBoundedFile(path, maximum = MAX_ENVELOPE) {
    let descriptor;
    try {
        requireCondition(
            Number.isInteger(constants.O_NOFOLLOW) && Number.isInteger(constants.O_NONBLOCK),
            "UNSUPPORTED_FILE_RUNTIME",
        );
        const absolute = resolve(path);
        for (let component = absolute; ; component = dirname(component)) {
            requireCondition(!lstatSync(component).isSymbolicLink(), "INPUT_FILE_TYPE");
            if (dirname(component) === component) break;
        }
        descriptor = openSync(
            absolute,
            constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK,
        );
        const before = fstatSync(descriptor);
        requireCondition(
            before.isFile() && before.size > 0 && before.size <= maximum,
            "INPUT_FILE_TYPE",
        );
        const bytes = readDescriptor(descriptor, maximum);
        const after = fstatSync(descriptor);
        requireCondition(
            before.size === bytes.length &&
                after.size === before.size &&
                after.mtimeMs === before.mtimeMs,
            "INPUT_CHANGED",
        );
        return bytes;
    } catch (error) {
        if (error instanceof ContractError) throw error;
        throw new ContractError("INPUT_UNAVAILABLE");
    } finally {
        if (descriptor !== undefined) closeSync(descriptor);
    }
}

function decode(bytes) {
    try {
        return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
    } catch {
        throw new ContractError("INPUT_UTF8");
    }
}

function parseJson(bytes) {
    requireCondition(
        Buffer.isBuffer(bytes) && bytes.length > 0 && bytes.length <= MAX_ENVELOPE,
        "INPUT_SIZE",
    );
    const text = decode(bytes);
    // JSON.parse alone discards duplicate keys. Track decoded object keys and
    // nesting first; JSON.parse still owns the full JSON grammar.
    const stack = [];
    try {
        for (let index = 0; index < text.length; index += 1) {
            const character = text[index];
            if (character === '"') {
                const start = index;
                index += 1;
                while (index < text.length && text[index] !== '"') {
                    if (text[index] === "\\") index += 1;
                    index += 1;
                }
                const value = JSON.parse(text.slice(start, index + 1));
                const frame = stack.at(-1);
                if (frame?.keys && frame.expectKey) {
                    requireCondition(!frame.keys.has(value), "INPUT_DUPLICATE_KEY");
                    frame.keys.add(value);
                    frame.expectKey = false;
                }
            } else if (character === "{" || character === "[") {
                stack.push(character === "{" ? { keys: new Set(), expectKey: true } : {});
                requireCondition(stack.length <= 64, "INPUT_DEPTH");
            } else if (character === "}" || character === "]") {
                stack.pop();
            } else if (character === "," && stack.at(-1)?.keys) {
                stack.at(-1).expectKey = true;
            }
        }
        return JSON.parse(text, (key, value) => {
            requireCondition(
                scalarString(key) && (typeof value !== "string" || scalarString(value)),
                "INPUT_UNICODE",
            );
            requireCondition(typeof value !== "number" || Number.isFinite(value), "INPUT_NUMBER");
            return value;
        });
    } catch (error) {
        if (error instanceof ContractError) throw error;
        throw new ContractError("INPUT_JSON");
    }
}

function footerBlock(lines) {
    const selected = [...lines];
    while (selected.at(-1) === "") selected.pop();
    const start = selected.lastIndexOf("") + 1;
    const block = selected.slice(start);
    if (!block.length || !trailerPattern.test(block[0])) return { trailers: [], errors: [] };
    const trailers = [];
    const errors = [];
    for (const line of block) {
        const match = trailerPattern.exec(line);
        if (match) trailers.push([match[1], match[2]]);
        else if (/^[ \t]/u.test(line) && trailers.length) {
            // eslint-disable-next-line no-control-regex -- Preserve the reference's continuation trimming.
            trailers.at(-1)[1] += `\n${line.replace(/^[\p{White_Space}\u001c-\u001f]+/u, "")}`;
        } else errors.push("TRAILER_CONTINUATION");
    }
    return { trailers, errors };
}

function createEngine(options = {}) {
    const policyPath =
        options.policyPath ?? resolve(__dirname, "../../vendor/hygiene/change-history/policy.json");
    const raw = readBoundedFile(policyPath);
    const policyHash = createHash("sha256").update(raw).digest("hex");
    requireCondition(policyHash === selection.files_sha256["policy.json"], "POLICY_PIN_MISMATCH");
    const policy = freeze(parseJson(raw));
    requireCondition(
        policy.schema === "egohygiene.change-history-policy/v1" &&
            policy.version === selection.policy_version &&
            policy.status === "proposed" &&
            policy.approval === null &&
            policy.enforcement === "observe",
        "POLICY_UNSUPPORTED",
    );
    const types = new Map(policy.types.map((row) => [row.type, row]));
    const contexts = Object.keys(policy.contexts);
    const scopePattern = new RegExp(policy.subject.scope_pattern, "u");
    const header = new RegExp(
        `^([a-z][a-z0-9-]*)\\((${policy.subject.scope_pattern.slice(
            1,
            -1,
        )})\\)(!)?: ([^\\p{White_Space}\\u001c-\\u001f]+) ([\\s\\S]+)$`,
        "u",
    );

    function checkScope(scope) {
        if (!scalarString(scope)) return false;
        const match = scopePattern.exec(scope);
        return (
            match?.[0] === scope &&
            !scope
                .split("/")
                .some((part) => policy.subject.scope_forbidden_segments.includes(part)) &&
            !policy.subject.scope_forbidden_suffixes.some((suffix) => scope.endsWith(suffix))
        );
    }

    function readScopes(value) {
        closedRecord(value, ["schema_version", "scopes"]);
        requireCondition(
            value.schema_version === "egolint.commit-scopes/v1" &&
                Array.isArray(value.scopes) &&
                value.scopes.length > 0 &&
                value.scopes.length <= 256,
            "SCOPE_PROFILE",
        );
        requireCondition(
            value.scopes.every(checkScope) && new Set(value.scopes).size === value.scopes.length,
            "SCOPE_PROFILE",
        );
        return Object.freeze([...value.scopes]);
    }

    function emptyAnalysis() {
        return {
            schema: ANALYSIS_SCHEMA,
            contract_version: policy.version,
            policy: {
                schema: policy.schema,
                version: policy.version,
                status: policy.status,
                sha256: policyHash,
            },
            publication: "local-review-only",
            syntax: "not_admitted",
            type: null,
            scope_state: "not_inspected",
            breaking: null,
            release_hint: "none",
            trailers: [],
            diagnostics: [],
            qualification: {
                enforcement: "not-activated",
                human_approval: "not-inferred",
                identity_signature_dco: "not-verified",
                release_version: "repository-aether-authority",
            },
        };
    }

    function analyzeMessage(input) {
        closedRecord(input, ["context", "message", "parent_count"]);
        requireCondition(
            contexts.includes(input.context) &&
                scalarString(input.message) &&
                Buffer.byteLength(input.message, "utf8") <= MAX_MESSAGE &&
                Number.isInteger(input.parent_count) &&
                input.parent_count >= 0 &&
                input.parent_count <= 32,
        );
        const message = input.message.replace(/\r\n/gu, "\n");
        requireCondition(message.length > 0 && !/[\r\0]/u.test(message));
        const result = emptyAnalysis();
        if (input.context === "merge") {
            requireCondition(input.parent_count >= 2);
            return {
                ...result,
                syntax: "context_only",
                release_hint: "review_required",
                diagnostics: ["MERGE_CONTEXT_ONLY"],
            };
        }
        const errors = [];
        if (input.context === "pr_title" && message.includes("\n"))
            errors.push("PR_TITLE_MULTILINE");
        if (input.parent_count > 1) errors.push("MERGE_CONTEXT_REQUIRED");
        const [subject, ...body] = message.replace(/\n+$/u, "").split("\n");
        if (input.context === "pr_title" && body.length) errors.push("PR_TITLE_MULTILINE");
        if (body.length && body[0] !== "") errors.push("BODY_SEPARATOR");
        if ([...subject].length > policy.subject.maximum_code_points) errors.push("SUBJECT_LENGTH");
        if (subject.normalize("NFC") !== subject) errors.push("SUBJECT_UNICODE");
        // eslint-disable-next-line no-control-regex -- These subject controls are intentionally rejected.
        if (/[\u0000-\u001f\u007f]/u.test(subject)) errors.push("SUBJECT_CONTROL");
        const match = header.exec(subject);
        const { trailers, errors: footerErrors } = footerBlock(body);
        errors.push(...footerErrors);
        const names = trailers.map(([name]) => name);
        if (names.some((name) => !policy.trailers.allowed_tokens.includes(name)))
            errors.push("TRAILER_UNREGISTERED");
        const breakingLines = body.filter(
            (line) => line.startsWith("BREAKING CHANGE:") || line.startsWith("BREAKING-CHANGE:"),
        );
        const breakingValues = trailers.filter(([name]) =>
            policy.breaking.footer_tokens.includes(name),
        );
        if (breakingLines.length !== breakingValues.length) errors.push("BREAKING_MARKER_LOCATION");
        result.trailers = [
            ...new Set(names.filter((name) => policy.trailers.allowed_tokens.includes(name))),
        ].sort();
        let hint = "review_required";
        let breaking = breakingValues.length > 0;
        if (!match || match[0] !== subject) {
            errors.push("SUBJECT_SHAPE");
            result.scope_state = "invalid";
        } else {
            const [, type, scope, marker, emoji, description] = match;
            result.scope_state = "present";
            if (!checkScope(scope)) errors.push("SCOPE_SHAPE");
            const row = types.get(type);
            if (!row) errors.push("TYPE_UNREGISTERED");
            else {
                result.type = type;
                hint = row.release_hint;
                if (emoji !== row.emoji) errors.push("EMOJI_MISMATCH");
            }
            if (!/^[a-z]/u.test(description)) errors.push("DESCRIPTION_INITIAL");
            if (
                description !== description.replace(trimWhitespace, "") ||
                description.endsWith(".") ||
                description.includes("  ")
            )
                errors.push("DESCRIPTION_SHAPE");
            if (policy.subject.placeholder_descriptions.includes(description.toLowerCase()))
                errors.push("PLACEHOLDER");
            breaking ||= marker !== undefined;
            if (type === "revert") {
                const targets = trailers.filter(([name]) => name === policy.revert.target_footer);
                const target = targets[0]?.[1];
                const targetMatch =
                    target && new RegExp(policy.revert.target_pattern, "u").exec(target);
                if (targets.length !== 1 || targetMatch?.[0] !== target)
                    errors.push("REVERT_TARGET_REQUIRED");
                hint = policy.revert.effect;
            }
            if (
                input.context === "release" &&
                (type !== "chore" || scope !== "release" || breaking)
            )
                errors.push("RELEASE_CONTEXT");
        }
        if (breaking && result.type !== "revert") hint = policy.breaking.release_hint;
        if (input.context === "release") hint = "none";
        result.breaking = breaking;
        result.diagnostics = [...new Set(errors)].sort();
        result.syntax = errors.length ? "invalid" : "valid";
        result.release_hint = errors.length ? "review_required" : hint;
        return result;
    }

    function analyzeEnvelope(value) {
        if (!plainRecord(value) || value.visibility !== "public") {
            return { ...emptyAnalysis(), diagnostics: ["SOURCE_NOT_ADMITTED"] };
        }
        closedRecord(value, ["schema", "visibility", "context", "message", "parent_count"]);
        requireCondition(Object.keys(value).length === 5 && value.schema === INPUT_SCHEMA);
        return analyzeMessage({
            context: value.context,
            message: value.message,
            parent_count: value.parent_count,
        });
    }

    function wrap(analysis, input, scopes = null, mode = "observe") {
        requireCondition(mode === "observe", "POLICY_OBSERVE_ONLY");
        let state = "not-selected";
        const diagnostics = [];
        if (analysis.syntax === "not_admitted" || analysis.scope_state !== "present")
            state = "not-inspected";
        else if (scopes) {
            requireCondition(
                Array.isArray(scopes) &&
                    scopes.length > 0 &&
                    scopes.length <= 256 &&
                    scopes.every(checkScope) &&
                    new Set(scopes).size === scopes.length,
                "SCOPE_PROFILE",
            );
            const scope = header.exec(input.message.replace(/\r\n/gu, "\n").split("\n")[0])?.[2];
            state = scopes.includes(scope) ? "allowed" : "unlisted";
            if (state === "unlisted") diagnostics.push("LOCAL_SCOPE_UNLISTED");
        }
        return {
            schema_version: "egolint.change-history-result/v1",
            selection: {
                repository: selection.repository,
                revision: selection.revision,
                status: policy.status,
                approval: null,
            },
            publication: "local-review-only",
            analysis,
            local_scopes: { state, diagnostics },
            enforcement: {
                requested: mode,
                effective: "observe",
                blocking: false,
                would_fail: analysis.syntax === "invalid" || diagnostics.length > 0,
            },
        };
    }

    function validateLocal(input, { scopes = null, mode = "observe" } = {}) {
        return wrap(analyzeMessage(input), input, scopes, mode);
    }

    function validateEnvelope(input, { scopes = null, mode = "observe" } = {}) {
        return wrap(analyzeEnvelope(input), input, scopes, mode);
    }

    function compose(answers, { scopes = null } = {}) {
        closedRecord(answers, [
            "type",
            "scope",
            "description",
            "breaking",
            "body",
            "trailers",
            "context",
        ]);
        requireCondition(
            types.has(answers.type) &&
                checkScope(answers.scope) &&
                scalarString(answers.description),
            "AUTHORING_FIELDS",
        );
        const breaking = answers.breaking ?? false;
        const body = answers.body ?? "";
        const trailers = answers.trailers ?? [];
        const context = answers.context ?? "commit";
        requireCondition(
            typeof breaking === "boolean" &&
                scalarString(body) &&
                Array.isArray(trailers) &&
                trailers.length <= 64 &&
                context !== "merge",
            "AUTHORING_FIELDS",
        );
        let message = `${answers.type}(${answers.scope})${breaking ? "!" : ""}: ${
            types.get(answers.type).emoji
        } ${answers.description}`;
        if (body) message += `\n\n${body}`;
        if (trailers.length) {
            const lines = trailers.map((trailer) => {
                closedRecord(trailer, ["token", "value"]);
                requireCondition(
                    policy.trailers.allowed_tokens.includes(trailer.token) &&
                        scalarString(trailer.value) &&
                        trailer.value.length > 0,
                    "AUTHORING_TRAILER",
                );
                return `${trailer.token}: ${trailer.value.replace(/\n/gu, "\n ")}`;
            });
            message += `\n\n${lines.join("\n")}`;
        }
        const result = validateLocal({ context, message, parent_count: 1 }, { scopes });
        requireCondition(
            result.analysis.syntax === "valid" && result.local_scopes.state !== "unlisted",
            "AUTHORING_REJECTED",
        );
        return message;
    }

    function choices(scopes = null) {
        return {
            publication: "local-authoring-only",
            policy_status: policy.status,
            enforcement: "observe",
            types: policy.types.map((row) => ({ ...row })),
            scopes: scopes ? [...scopes] : null,
        };
    }

    return Object.freeze({
        policy,
        choices,
        checkScope,
        readScopes,
        analyzeEnvelope,
        validateLocal,
        validateEnvelope,
        compose,
    });
}

module.exports = {
    createEngine,
    ContractError,
    diagnosticGuidance,
    readBoundedFile,
    readDescriptor,
    decode,
    parseJson,
    MAX_ENVELOPE,
    MAX_MESSAGE,
};
