// Read the subset of RON used by the dialogue books. Only quoted *values* can
// change. Each retains its original source span, so no RON formatter is needed.
"use strict";
const DialogueBook = (() => {
    const books = ["meetings", "conversations", "camp", "tutorial", "varashi", "story",
        "burglars", "hired", "temperaments", "parley", "keepers", "voices", "whispers", "raids", "restock", "leads",
        "elven", "blade", "below", "gate", "deep_talk"];
    const meetings = ["line", "reply", "follow"];
    const title = s => s.replaceAll("_", " ").replace(/^./, c => c.toUpperCase());

    // Accept the browser's numbered download names as well as the originals.
    function kind(name) {
        return name.toLowerCase().replace(/(?: \(\d+\))?\.ron$/, "");
    }

    function parse(source, name) {
        const type = kind(name);
        if (!/\.ron$/i.test(name) || ![...books, "names"].includes(type)) {
            throw Error("Choose a supported dialogue file from data/text.");
        }
        let offset = 0;
        function error(reason) {
            const line = source.slice(0, offset).split("\n").length;
            throw Error(name + " · line " + line + " · " + reason);
        }

        // Skip whitespace and comments, including quoted examples in comments.
        const token = /\s+|\/\/[^\n]*|"(?:\\.|[^"\\])*"|-?[a-zA-Z0-9_]+|[(){}[\],:]/y;
        function next() {
            while (offset < source.length) {
                token.lastIndex = offset;
                const text = token.exec(source)?.[0];
                if (!text) error("Unknown syntax or unclosed string.");
                const start = offset;
                offset += text.length;
                if (/^\s|^\/\//.test(text)) continue;
                if (!text.startsWith('"')) return {text, start};
                const value = text.slice(1, -1).replace(/\\(u\{[\da-fA-F]{1,6}\}|x[\da-fA-F]{2}|.)/g,
                    (_, code) => {
                        const escapes = {t: "\t", n: "\n", r: "\r", "\\": "\\", '"': '"', "'": "'"};
                        if (code in escapes) return escapes[code];
                        if (code.length > 1) {
                            const n = parseInt(code.startsWith("x") ? code.slice(1) : code.slice(2, -1), 16);
                            if (n <= (code.startsWith("x") ? 127 : 0x10ffff) &&
                                !(n >= 0xd800 && n <= 0xdfff)) return String.fromCodePoint(n);
                        }
                        error("Unsupported string escape.");
                    });
                return {text, start, end: offset, value, original: value};
            }
            return {text: ""};
        }
        let current = next();
        function take() {
            const old = current;
            current = next();
            return old;
        }

        const fields = [];
        const speakers = new Map();
        const close = {"(": ")", "[": "]", "{": "}"};
        function read(path, first) {
            let v = first ?? take();
            if (v.original !== undefined) {
                fields.push({...v, path});
                return;
            }
            if (!Object.hasOwn(close, v.text)) {
                if (!/^-?\w+$/.test(v.text)) error("Expected a text value or group.");
                if (path.at(-1) === "who") speakers.set(path.slice(0, -1).join("/"), v.text);
                if (current.text !== "(") return; // Skill enum, number, etc.
                v = take(); // An enum with contents: Some(..), Stage([..]).
            }
            const seen = new Set();
            let index = 0;
            while (current.text !== close[v.text]) {
                // A quoted map key is data, never an editable field. Tuples
                // inside parentheses can be named records or positional.
                let key = index++;
                let value;
                if (v.text === "{" || (v.text === "(" && /^\w+$/.test(current.text))) {
                    const k = take();
                    if (k.value === undefined && !/^\w+$/.test(k.text)) error("Expected a key.");
                    if (type === "meetings" && !path.length && !k.value) error("Expected a quoted speaker ID.");
                    key = k.value ?? k.text;
                    if (v.text === "(" && [",", ")", "("].includes(current.text)) {
                        value = k; // A bare word in a tuple: Some(Take).
                        key = index - 1;
                    } else {
                        if (seen.has(key)) error("Duplicate key " + key + ".");
                        seen.add(key);
                        if (take().text !== ":") error("Expected a colon after " + key + ".");
                    }
                }
                if (type === "meetings") {
                    if (!path.length && current.text !== "(") error("Expected a speaker record.");
                    if (path.length && (!meetings.includes(key) || current.value === undefined)) {
                        error("A meeting needs line, reply and follow as quoted strings.");
                    }
                }
                read([...path, key], value);
                if (current.text === ",") take();
                else if (current.text !== close[v.text]) error("Expected a comma or " + close[v.text]);
            }
            if (type === "meetings" && path.length && meetings.some(f => !seen.has(f))) {
                error("Missing line, reply or follow for " + path[0] + ".");
            }
            take();
        }
        if (current.text !== (type === "meetings" ? "{" : "(")) error("Unexpected document structure.");
        read([]);
        if (current.text || !fields.length) error("Expected one nonempty dialogue book.");

        const ids = new Map(fields.filter(f => f.path.at(-1) === "id")
            .map(f => [f.path.slice(0, -1).join("/"), f.value]));
        const groups = new Map();
        for (const field of fields) {
            const path = field.path;
            if (path.at(-1) === "id") continue;
            // The links between nodes of talk are IDs too.
            if (path[0] === "talk" && ["when", "check", "then"].includes(path[2])) continue;
            if (type === "tutorial" && path.includes("controls") && path.at(-1) === 0) continue;
            let depth = path.length === 1 ? 0 : 1;
            if (path.length > 2 && ["visits", "passers", "people", "lessons", "entries", "eras", "patron", "basic", "quests", "talk"].includes(path[0])) {
                depth = 2;
            }
            if (type === "restock" && path.length > 2) depth = 2;
            if (type === "temperaments" && path[0] === "classes") depth = 3;
            const key = path.slice(0, depth).join("/");
            const label = ids.get(key) ?? key.split("/").at(-1);
            const group = key ? title(label) : "General";
            if (!groups.has(key)) groups.set(key, {key, label: group, who: speakers.get(key), fields: []});
            field.label = path.slice(depth).map(x => typeof x === "number" ? x + 1 : title(x)).join(" / ");
            groups.get(key).fields.push(field);
        }
        if (type === "meetings") {
            for (const group of groups.values()) {
                group.fields.sort((a,b) => meetings.indexOf(a.path[1]) - meetings.indexOf(b.path[1]));
            }
        }
        if (!groups.size) error("This file has no editable text.");
        return {source, name, type, groups: [...groups.values()], fields};
    }

    function termsOf(names) {
        return new Map(names.fields.filter(f => f.path[0] === "terms")
            .map(f => [f.path[1], f.value]));
    }

    const slot = /\{\w+\}/g;
    const term = /\[(\w+)\]/g;
    function inspect(book, field, terms) {
        const {value, original, path} = field;
        if (original.trim() && !value.trim()) return "Write a line before saving.";
        if (/[\x00-\x08\x0b\x0c\x0e-\x1f\uD800-\uDFFF]/u.test(value)) return "Remove the invalid character.";
        if (/[[\]{}]/.test(value.replace(term, "").replace(slot, ""))) return "Check the brackets on names and slots.";
        if (terms) {
            for (const [,key] of value.matchAll(term)) {
                if (!terms.has(key)) return "Unknown name [" + key + "]. Check names.ron.";
            }
        }
        const tokens = value.match(slot) ?? [];
        const kept = original.match(slot) ?? [];
        if (book.type === "meetings") {
            if (!value.trim()) return "Write a line before saving.";
            const manner = ["walker", "crew"].includes(path[0]) ? ["{greet}", "{named}"] : [];
            if (tokens.some(t => !["{looter}", "{name}", ...manner].includes(t) && !(path[0] === "radnar" && t === "{fee}"))) {
                return "This speaker does not support that slot.";
            }
            if (kept.includes("{fee}") && !tokens.includes("{fee}")) return "Keep {fee} for the quoted price.";
            if (path[1] === "reply" && /[\r\n]/.test(value)) return "Keep the reply on one line.";
        } else if (kept.sort().join("") !== tokens.sort().join("")) {
            return "Keep the original slots" + (kept.length ? "  " + kept.join(" ") : " unchanged.");
        }
        return "";
    }

    function write(book, terms) {
        let out = "", start = 0;
        for (const f of book.fields) {
            const problem = inspect(book, f, terms);
            if (problem) throw Error(f.path.join(" / ") + " · " + problem);
            if (f.value !== f.original) {
                out += book.source.slice(start, f.start) + JSON.stringify(f.value);
                start = f.end;
            }
        }
        return out + book.source.slice(start);
    }

    return {parse, write, inspect, kind, books, termsOf};
})();
if (typeof module !== "undefined") module.exports = DialogueBook;
