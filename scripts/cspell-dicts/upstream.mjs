// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

import { createHash, randomUUID } from "node:crypto";
import { lstat, mkdir, readdir, readFile, realpath, rename, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { gunzipSync } from "node:zlib";
import { atomicWrite, safeDirectory } from "./cleanup.mjs";
import { boundedFile, fail, inside, policy, sha256 } from "./core.mjs";

const packageName = /^@cspell\/dict-[a-z0-9_-]+$/;
function relativePath(path) {
    return (
        typeof path === "string" &&
        path.length > 0 &&
        !isAbsolute(path) &&
        !path.includes("\\") &&
        !path.split("/").some((part) => !part || part === "." || part === "..") &&
        !/[\p{Cc}]/u.test(path)
    );
}
async function download(url, maximum, { offline = false } = {}) {
    const parsed = new URL(url);
    if (parsed.protocol === "file:") return boundedFile(fileURLToPath(parsed), maximum);
    if (offline)
        fail(
            "offline_sync_resource",
            "Offline sync requires a local manifest and local file archives.",
            2,
        );
    if (parsed.origin !== policy.registry || parsed.username || parsed.password)
        fail(
            "unsupported_upstream_host",
            "Upstream downloads must use the public npm registry without credentials.",
            2,
        );
    const response = await fetch(parsed, {
        redirect: "error",
        signal: AbortSignal.timeout(30000),
        headers: { accept: "application/json" },
    });
    if (!response.ok)
        fail("upstream_unavailable", "A requested upstream dictionary package is unavailable.");
    const chunks = [];
    let bytes = 0;
    for await (const chunk of response.body) {
        bytes += chunk.length;
        if (bytes > maximum) {
            await response.body.cancel().catch(() => {});
            fail("upstream_byte_budget", "An upstream response exceeded its byte budget.");
        }
        chunks.push(chunk);
    }
    return Buffer.concat(chunks);
}
function verifyIntegrity(bytes, integrity) {
    if (
        typeof integrity !== "string" ||
        !/^sha512-[A-Za-z0-9+/]+={0,2}$/.test(integrity) ||
        `sha512-${createHash("sha512").update(bytes).digest("base64")}` !== integrity
    )
        fail(
            "upstream_integrity_mismatch",
            "An upstream archive does not match its declared SHA-512 integrity.",
        );
}

/** npm ustar regular files/directories only. Links, traversal and PAX overrides fail closed. */
export function unpackArchive(bytes) {
    const tar = gunzipSync(bytes, { maxOutputLength: 64 * 1024 * 1024 });
    const files = [];
    const names = new Set();
    let offset = 0;
    const text = (header, start, length) =>
        header
            .subarray(start, start + length)
            .toString("utf8")
            .replace(/\0.*$/s, "");
    while (offset + 512 <= tar.length) {
        const header = tar.subarray(offset, offset + 512);
        if (header.every((byte) => byte === 0)) break;
        const octal = (start, length) => {
            const raw = text(header, start, length).trim();
            if (!/^[0-7]+$/.test(raw))
                fail("unsupported_archive", "An archive header has invalid numeric fields.");
            return Number.parseInt(raw, 8);
        };
        const expected = octal(148, 8);
        const sum = header.reduce(
            (total, byte, index) => total + (index >= 148 && index < 156 ? 32 : byte),
            0,
        );
        if (sum !== expected) fail("unsupported_archive", "An archive header checksum is invalid.");
        const prefix = text(header, 345, 155);
        const name = `${prefix ? `${prefix}/` : ""}${text(header, 0, 100)}`;
        const size = octal(124, 12);
        const kind = String.fromCharCode(header[156] || 48);
        if (kind === "5") {
            offset += 512;
            continue;
        }
        if (
            kind !== "0" ||
            !name.startsWith("package/") ||
            !relativePath(name.slice(8)) ||
            names.has(name) ||
            size > policy.limits.file_bytes ||
            offset + 512 + size > tar.length
        )
            fail(
                "unsafe_archive",
                "A dictionary archive contains links, traversal, duplicate paths or unsupported entries.",
            );
        names.add(name);
        files.push({ path: name.slice(8), bytes: tar.subarray(offset + 512, offset + 512 + size) });
        offset += 512 + Math.ceil(size / 512) * 512;
    }
    if (!files.length) fail("empty_archive", "A dictionary archive contains no supported files.");
    return files;
}

export async function synchronize(cache, workspace, options, installed, validate = async () => {}) {
    if (inside(workspace, cache))
        fail(
            "state_inside_workspace",
            "The upstream cache must remain outside the repository under XDG_CACHE_HOME.",
            2,
        );
    let packages;
    if (options.manifest) {
        const manifest = JSON.parse(
            (await boundedFile(resolve(workspace, options.manifest), 1024 * 1024)).toString("utf8"),
        );
        if (manifest.schema_version !== 1 || !Array.isArray(manifest.packages))
            fail(
                "invalid_sync_manifest",
                "Sync manifest requires schema_version1 and a packages array.",
                2,
            );
        packages = manifest.packages;
    } else {
        if (options.offline)
            fail(
                "offline_sync_manifest_required",
                "Offline sync requires --manifest with checksum-pinned local archives.",
                2,
            );
        const requested = options.package?.length
            ? options.package
            : installed.map((pkg) => pkg.name);
        if (!requested.length)
            fail(
                "no_upstream_packages",
                "No installed dictionary packages were found; pass --package @cspell/dict-NAME[@VERSION].",
                2,
            );
        packages = [];
        for (const spec of requested) {
            const match = /^(@cspell\/dict-[a-z0-9_-]+)(?:@([0-9]+\.[0-9]+\.[0-9]+))?$/.exec(spec);
            if (!match)
                fail(
                    "invalid_package_spec",
                    "Sync package names must be @cspell/dict-NAME, optionally with an exact stable version.",
                    2,
                );
            const metadata = JSON.parse(
                (
                    await download(
                        `${policy.registry}/${encodeURIComponent(match[1])}/${match[2] ?? "latest"}`,
                        1024 * 1024,
                    )
                ).toString("utf8"),
            );
            packages.push({
                name: metadata.name,
                version: metadata.version,
                url: metadata.dist?.tarball,
                integrity: metadata.dist?.integrity,
            });
        }
    }
    if (!packages.length || packages.length > policy.limits.packages)
        fail("package_budget", "Sync requires between1 and128 dictionary packages.", 2);
    const unique = new Set();
    for (const pkg of packages) {
        if (
            !packageName.test(pkg.name) ||
            !/^\d+\.\d+\.\d+(?:-[a-zA-Z0-9.-]+)?$/.test(pkg.version) ||
            typeof pkg.url !== "string" ||
            unique.has(pkg.name)
        )
            fail(
                "invalid_sync_package",
                "Sync requires unique dictionary package names and exact versions.",
                2,
            );
        unique.add(pkg.name);
    }
    await safeDirectory(cache);
    const stage = join(cache, `.staging-${randomUUID()}`);
    await mkdir(stage, { mode: 0o700 });
    const manifest = {
        schema_version: 1,
        cspell_version: policy.version,
        synchronized_at: new Date().toISOString(),
        packages: [],
        files: [],
    };
    let total = 0;
    try {
        for (const pkg of packages) {
            const archive = await download(pkg.url, policy.limits.archive_bytes, options);
            verifyIntegrity(archive, pkg.integrity);
            const files = unpackArchive(archive);
            const root = `node_modules/${pkg.name}`;
            const metadata = files.find((file) => file.path === "package.json");
            const json = metadata && JSON.parse(metadata.bytes.toString("utf8"));
            if (
                json?.name !== pkg.name ||
                json?.version !== pkg.version ||
                !files.some((file) => file.path === "cspell-ext.json")
            )
                fail(
                    "archive_package_mismatch",
                    "A dictionary archive does not contain the selected package/version and JSON CSpell entrypoint.",
                );
            for (const file of files) {
                total += file.bytes.length;
                if (total > policy.limits.snapshot_bytes)
                    fail("snapshot_budget", "The synchronized snapshot exceeded256MiB.");
                const path = `${root}/${file.path}`;
                await mkdir(dirname(join(stage, path)), { recursive: true, mode: 0o700 });
                await writeFile(join(stage, path), file.bytes, { flag: "wx", mode: 0o600 });
                manifest.files.push({ path, sha256: sha256(file.bytes) });
                if (manifest.files.length > 4096)
                    fail(
                        "cache_file_budget",
                        "The synchronized cache exceeds its4096-file budget.",
                    );
            }
            manifest.packages.push({
                name: pkg.name,
                version: pkg.version,
                integrity: pkg.integrity,
                archive_sha256: sha256(archive),
                root,
            });
        }
        // Dependencies are data imports, never installed or executed. Missing
        // packages make the snapshot unusable rather than silently falling back.
        for (const pkg of manifest.packages) {
            const metadata = JSON.parse(
                await readFile(join(stage, pkg.root, "package.json"), "utf8"),
            );
            for (const name of Object.keys(metadata.dependencies ?? {}))
                if (name.startsWith("@cspell/dict-") && !unique.has(name))
                    fail(
                        "snapshot_dependency_missing",
                        "Include every dictionary dependency in the explicit sync package set.",
                        2,
                    );
        }
        await validate(
            manifest.packages.map((pkg) => ({
                name: pkg.name,
                version: pkg.version,
                root: join(stage, pkg.root),
            })),
            stage,
            new Map(manifest.files.map((file) => [join(stage, file.path), file.sha256])),
        );
        manifest.files.sort((a, b) => a.path.localeCompare(b.path));
        manifest.packages.sort((a, b) => a.name.localeCompare(b.name));
        const bytes = Buffer.from(`${JSON.stringify(manifest, null, 2)}\n`);
        await atomicWrite(join(stage, "snapshot.json"), bytes);
        const id = sha256(bytes);
        const generation = join(cache, `snapshot-${id}`);
        await rename(stage, generation);
        await atomicWrite(
            join(cache, "current.json"),
            `${JSON.stringify({ schema_version: 1, snapshot: `snapshot-${id}`, sha256: id })}\n`,
        );
        return {
            snapshot_sha256: id,
            packages: manifest.packages.map(({ name, version, integrity, archive_sha256 }) => ({
                name,
                version,
                integrity,
                archive_sha256,
            })),
        };
    } finally {
        await rm(stage, { recursive: true, force: true });
    }
}

export async function readSnapshot(cache) {
    const pointer = JSON.parse(
        (await boundedFile(join(cache, "current.json"), 4096)).toString("utf8"),
    );
    if (
        pointer.schema_version !== 1 ||
        !/^snapshot-[a-f0-9]{64}$/.test(pointer.snapshot) ||
        pointer.snapshot !== `snapshot-${pointer.sha256}`
    )
        fail("invalid_cache_pointer", "The synchronized cache pointer is invalid.");
    const root = join(cache, pointer.snapshot);
    if ((await realpath(cache)) !== resolve(cache) || (await realpath(root)) !== resolve(root))
        fail("unsafe_cache_path", "The synchronized cache contains a symlink boundary.");
    const bytes = await boundedFile(join(root, "snapshot.json"), 2 * 1024 * 1024);
    if (sha256(bytes) !== pointer.sha256)
        fail("cache_digest_mismatch", "The synchronized snapshot manifest changed; rerun sync.");
    const manifest = JSON.parse(bytes.toString("utf8"));
    if (
        manifest.schema_version !== 1 ||
        manifest.cspell_version !== policy.version ||
        !Array.isArray(manifest.files) ||
        !Array.isArray(manifest.packages) ||
        manifest.files.length > 4096 ||
        manifest.packages.length > policy.limits.packages
    )
        fail("invalid_cache_manifest", "The synchronized cache manifest is incompatible.");
    const listed = new Set();
    let total = 0;
    for (const file of manifest.files) {
        if (
            !relativePath(file.path) ||
            !file.path.startsWith("node_modules/@cspell/dict-") ||
            listed.has(file.path) ||
            !/^[a-f0-9]{64}$/.test(file.sha256) ||
            (await realpath(join(root, file.path))) !== resolve(root, file.path)
        )
            fail(
                "unsafe_cache_path",
                "A synchronized cache path escapes its snapshot or aliases another file.",
            );
        listed.add(file.path);
        if ((await lstat(join(root, file.path))).nlink !== 1)
            fail(
                "unsafe_cache_path",
                "A synchronized cache input is hardlinked outside its recorded file identity.",
            );
        const bytes = await boundedFile(join(root, file.path));
        total += bytes.length;
        if (sha256(bytes) !== file.sha256 || total > policy.limits.snapshot_bytes)
            fail(
                "cache_digest_mismatch",
                "Synchronized dictionary bytes changed or exceeded their budget.",
            );
    }
    const actual = new Set();
    const walk = async (directory, prefix = "") => {
        for (const name of await readdir(directory)) {
            const path = prefix ? `${prefix}/${name}` : name;
            const meta = await lstat(join(directory, name));
            if (meta.isSymbolicLink())
                fail("unsafe_cache_path", "The synchronized cache contains a symlink.");
            if (meta.isDirectory()) await walk(join(directory, name), path);
            else if (meta.isFile()) actual.add(path);
            else fail("unsafe_cache_path", "The synchronized cache contains a non-regular entry.");
            if (actual.size > 4097)
                fail("cache_file_budget", "The synchronized cache exceeds its file budget.");
        }
    };
    await walk(root);
    actual.delete("snapshot.json");
    if (actual.size !== listed.size || [...actual].some((path) => !listed.has(path)))
        fail(
            "cache_unrecorded_input",
            "The synchronized cache contains files outside its recorded snapshot.",
        );
    const packages = manifest.packages.map((pkg) => {
        if (!packageName.test(pkg.name) || pkg.root !== `node_modules/${pkg.name}`)
            fail("unsafe_cache_package", "A synchronized package root is invalid.");
        return { name: pkg.name, version: pkg.version, root: join(root, pkg.root) };
    });
    return {
        packages,
        root,
        snapshot_sha256: pointer.sha256,
        expectedInputs: new Map(manifest.files.map((file) => [join(root, file.path), file.sha256])),
    };
}

export async function incompleteBackups(backups) {
    const pending = [];
    const names = (await readdir(backups).catch(() => [])).sort();
    if (names.length > 128)
        pending.push({ backup: "<older-journals>", state: "inspection_budget" });
    for (const name of names.slice(-128)) {
        const path = join(backups, name, "manifest.json");
        const meta = await lstat(path).catch(() => undefined);
        if (!meta?.isFile() || meta.size > 262144) continue;
        let journal;
        try {
            journal = JSON.parse(await readFile(path, "utf8")).state;
        } catch {
            journal = "invalid_journal";
        }
        if (!["complete", "rolled_back"].includes(journal))
            pending.push({ backup: name, state: journal });
    }
    return pending;
}
