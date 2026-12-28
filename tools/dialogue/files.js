// File identity is relative to data/, not the basename. A quest's text and
// its rules often have the same filename. Never infer a write handle.
"use strict";
const DeskFiles = (() => {
    const B = typeof module === "undefined" ? DialogueBook : require("./ron.js");
    const R = typeof module === "undefined" ? QuestRules : require("./rules.js");
    const T = typeof module === "undefined" ? DialogueTree : require("./tree.js");
    const rules = type => type.startsWith("rules/");
    const codec = type => rules(type) ? R : B;
    const filename = type => type.split("/").at(-1) + ".ron";
    const path = type => (rules(type) ? "data/" : "data/text/") + filename(type);
    const dirty = book => codec(book.type).changed(book);
    const read = async file => new TextDecoder("utf-8", {fatal:true, ignoreBOM:true}).decode(await file.arrayBuffer());

    // The browser may return a checkout, data or just text. Limit the fallback
    // directory picker to those exact paths, even among thousands of files.
    function directory(files) {
        const rows = [];
        for (const file of files) {
            const parts = file.webkitRelativePath.split("/");
            const parent = parts.slice(0, -1);
            if (parent.length > 1) parent.shift();
            const location = parent.join("/");
            if (location === "data") rows.push({file, name:file.name, area:"rules"});
            if (location === "text" || location === "data/text") rows.push({file, name:file.name, area:"text"});
        }
        return rows;
    }

    async function folder(root) {
        const child = async (dir, name) => {
            try { return await dir.getDirectoryHandle(name); }
            catch (e) { if (e.name !== "NotFoundError") throw e; }
        };
        const data = await child(root, "data") ?? root;
        const text = await child(data, "text");
        const rows = [];
        async function collect(dir, area, books) {
            for await (const [name, handle] of dir.entries()) {
                const key = B.kind(name);
                if (handle.kind === "file" && name === filename(key) && books.includes(key)) {
                    rows.push({name, handle, area});
                }
            }
        }
        await collect(text ?? data, "text", B.books);
        if (text) await collect(data, "rules", R.books);
        return rows;
    }

    // Stage all reads first. A failed parse or cancelled prompt leaves both
    // the old workspace and its save destinations completely untouched.
    async function open(library, disk, picked, replace, ask) {
        const incoming = new Map(), handles = new Map();
        for (const {file, handle, name, area} of picked) {
            const key = B.kind(name);
            if (!/\.ron$/i.test(name)) continue;
            const canText = area !== "rules" && B.books.includes(key);
            const canRules = area !== "text" && R.books.includes(key);
            if (!canText && !canRules) continue;
            const source = await read(file ?? await handle.getFile());
            const useRules = canRules && (area === "rules" || R.isRules(source, name));
            const book = (useRules ? R : B).parse(source, name);
            if (incoming.has(book.type)) throw Error("Choose only one copy of " + path(book.type) + ".");
            incoming.set(book.type, book);
            if (handle) handles.set(book.type, handle);
        }
        if (!incoming.size) throw Error("Choose the game folder, data, data/text or a supported .ron file.");
        const reset = replace || disk.size > 0 || handles.size > 0;
        const lost = [...library.keys()].filter(k => (reset || incoming.has(k)) && dirty(library.get(k)));
        if (lost.length && !ask("Discard unsaved edits to " + lost.map(path).join(", ") + "?")) return null;
        if (reset) { library.clear(); disk.clear(); }
        for (const [k,v] of incoming) library.set(k,v);
        for (const [k,h] of handles) disk.set(k,h);
        return incoming;
    }

    // Check *all* edited files before writing the first one, including a tree
    // changed on another tab. Re-read the exact output the game will see.
    function prepare(target, context) {
        try {
            if (target.tree) {
                const stop = T.problems(target.tree, context).find(p => p.stops);
                if (stop) throw Error((stop.id ? stop.id + " · " : "") + stop.text);
            }
            const format = codec(target.type);
            const source = format.write(target, context.terms);
            return format.parse(source, target.name);
        } catch (e) {
            throw Error(path(target.type) + " · " + e.message);
        }
    }

    async function writeFile(handle, source) {
        const stream = await handle.createWritable();
        try { await stream.write(source); }
        catch (e) { await stream.abort().catch(() => {}); throw e; }
        await stream.close();
    }

    async function saveFolder(targets, context, disk, ask, settle) {
        const batch = targets.map(target => [target, prepare(target, context)]);
        const done = [];
        for (const [target, saved] of batch) {
            const handle = disk.get(target.type);
            const label = path(target.type);
            try {
                if (await read(await handle.getFile()) !== target.source &&
                    !ask(label + " changed on disk since you opened it. Overwrite those changes?")) continue;
                await writeFile(handle, saved.source);
                settle(target, saved);
                done.push(target.type);
            } catch (e) {
                throw Error((done.length ? "Saved " + done.map(path).join(", ") + ". " : "") +
                    "Could not save " + label + ". " + e.message);
            }
        }
        return done;
    }
    return {rules, codec, path, filename, dirty, folder, directory, open, prepare, writeFile, saveFolder};
})();
if (typeof module !== "undefined") module.exports = DeskFiles;
