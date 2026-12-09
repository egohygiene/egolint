// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

import { randomUUID } from "node:crypto";
import { chmod, lstat, mkdir, open, readFile, realpath, rename, rm } from "node:fs/promises";
import { dirname, join, resolve, sep } from "node:path";
import { fail, inside, sha256 } from "./core.mjs";

export async function safeDirectory(path) {
    const absolute = resolve(path);
    let current = absolute.startsWith(sep) ? sep : "";
    for (const part of absolute.split(sep).filter(Boolean)) {
        current = join(current, part);
        const meta = await lstat(current).catch(() => undefined);
        if (meta && (!meta.isDirectory() || meta.isSymbolicLink()))
            fail(
                "unsafe_state_directory",
                "A state/cache directory contains a symlink or non-directory component.",
            );
    }
    await mkdir(absolute, { recursive: true, mode: 0o700 });
    if ((await realpath(absolute)) !== absolute)
        fail("unsafe_state_directory", "The state/cache directory changed during preparation.");
    return absolute;
}

export async function atomicWrite(path, bytes, mode = 0o600) {
    const parent = await safeDirectory(dirname(path));
    const temporary = join(parent, `.egolint-${randomUUID()}.tmp`);
    const file = await open(temporary, "wx", 0o600);
    try {
        await file.writeFile(bytes);
        await file.sync();
        await file.close();
        await chmod(temporary, mode);
        if ((await realpath(parent)) !== parent)
            fail(
                "publication_boundary_changed",
                "The output directory changed before atomic publication.",
            );
        const target = await lstat(path).catch(() => undefined);
        if (target?.isSymbolicLink() || (target && !target.isFile()))
            fail("unsafe_output", "An output destination is not a regular file.");
        await rename(temporary, path);
        // Durability is best effort on platforms without directory fsync.
        const directory = await open(parent, "r").catch(() => undefined);
        if (directory) {
            await directory.sync().catch(() => {});
            await directory.close();
        }
    } finally {
        await file.close().catch(() => {});
        await rm(temporary, { force: true });
    }
}

function applyEdits(text, edits) {
    const merged = [];
    for (const edit of edits.sort((a, b) => a.start - b.start)) {
        const previous = merged.at(-1);
        if (previous && edit.start <= previous.end && !previous.insert && !edit.insert)
            previous.end = Math.max(previous.end, edit.end);
        else merged.push({ ...edit });
    }
    let output = text;
    for (const edit of merged.reverse())
        output = output.slice(0, edit.start) + (edit.insert ?? "") + output.slice(edit.end);
    return output;
}

export function cleanupPlan(result, scope) {
    if (scope !== "active")
        fail(
            "cleanup_requires_active_scope",
            "Cleanup is limited to active dictionary coverage. Installed/upstream audits are review evidence.",
            2,
        );
    const changes = [];
    for (const target of result.targets) {
        const entries = result.entries.filter((entry) => entry.target === target);
        const selected = entries.filter(
            (entry) =>
                entry.safe && result.publicEntries[result.entries.indexOf(entry)].covering.length,
        );
        if (!selected.length) continue;
        const edits = selected.map((entry) => ({ start: entry.start, end: entry.end }));
        if (target.yaml && selected.length === target.yaml.count)
            edits.push({
                start: target.yaml.emptyInsertion,
                end: target.yaml.emptyInsertion,
                insert: " []",
            });
        const after = Buffer.from(applyEdits(target.text, edits));
        if (target.validateCandidate) {
            const indexes = new Set(selected.map((entry) => entry.index));
            target.validateCandidate(
                after,
                target.originalWords.filter((_word, index) => !indexes.has(index)),
            );
        }
        if (!after.equals(target.bytes))
            changes.push({ target, before: target.bytes, after, removed: selected.length });
    }
    return changes;
}

async function verifySource(workspace, change) {
    if (
        !inside(workspace, change.target.path) ||
        (await realpath(change.target.path)) !== change.target.path
    )
        fail(
            "unsafe_cleanup_target",
            "Cleanup targets must be regular files inside the workspace, without symlink components.",
            2,
        );
    const meta = await lstat(change.target.path);
    if (!meta.isFile() || meta.isSymbolicLink() || meta.nlink !== 1)
        fail(
            "unsafe_cleanup_target",
            "Cleanup refuses symlink, hardlink and non-regular targets.",
            2,
        );
    if (!(await readFile(change.target.path)).equals(change.before))
        fail(
            "cleanup_source_drift",
            "A cleanup source changed after its audit; rerun the preview.",
        );
    return meta.mode & 0o777;
}

/** Backups precede writes. Abort/caught failures restore already replaced files. */
export async function applyCleanup(
    workspace,
    changes,
    backupRoot,
    { signal, onCheckpoint = async () => {}, verifyInputs = async () => {} } = {},
) {
    if (!changes.length) return { state: "unchanged", backup: null };
    if (inside(workspace, backupRoot))
        fail(
            "state_inside_workspace",
            "Backups must live outside the repository under XDG_STATE_HOME.",
            2,
        );
    signal?.throwIfAborted();
    for (const change of changes) change.mode = await verifySource(workspace, change);
    const id = `${new Date().toISOString().replaceAll(":", "-")}-${randomUUID()}`;
    const directory = await safeDirectory(join(backupRoot, id));
    const journal = {
        schema_version: 1,
        state: "preparing",
        created_at: new Date().toISOString(),
        files: changes.map((change, index) => ({
            backup: `${index}.original`,
            source: change.target.path
                .slice(workspace.length + 1)
                .split(sep)
                .join("/"),
            before_sha256: sha256(change.before),
            after_sha256: sha256(change.after),
            mode: change.mode,
        })),
    };
    const save = () =>
        atomicWrite(join(directory, "manifest.json"), `${JSON.stringify(journal, null, 2)}\n`);
    await save();
    for (let index = 0; index < changes.length; index++)
        await atomicWrite(join(directory, `${index}.original`), changes[index].before);
    journal.state = "ready";
    await save();
    const replaced = [];
    try {
        await onCheckpoint("backed_up", directory);
        signal?.throwIfAborted();
        // Revalidate all inputs before the first write, not only each pending file.
        for (const change of changes) await verifySource(workspace, change);
        await verifyInputs();
        journal.state = "applying";
        await save();
        for (const change of changes) {
            signal?.throwIfAborted();
            await verifySource(workspace, change);
            await atomicWrite(change.target.path, change.after, change.mode);
            replaced.push(change);
            await onCheckpoint("file_replaced", directory);
        }
        signal?.throwIfAborted();
        journal.state = "complete";
        await save();
        return { state: "complete", backup: directory };
    } catch (error) {
        let restored = true;
        for (const change of replaced.reverse()) {
            try {
                if (!(await readFile(change.target.path)).equals(change.after)) {
                    restored = false;
                    continue;
                }
                await atomicWrite(change.target.path, change.before, change.mode);
            } catch {
                restored = false;
            }
        }
        journal.state = restored ? "rolled_back" : "rollback_required";
        await save();
        if (!restored)
            fail(
                "cleanup_rollback_required",
                "Cleanup stopped and a source changed concurrently. Restore reviewed originals from the backup journal.",
            );
        if (signal?.aborted)
            fail(
                "cleanup_interrupted",
                "Cleanup was interrupted; replaced files were restored from their pre-write bytes.",
                130,
            );
        throw error;
    }
}
