// Read the subset of RON used by the game. Keep source spans so a save only
// rewrites the values that the author changed.
"use strict";
const DialogueBook = (() => {
    const Tree = typeof module !== "undefined" ? require("./tree.js") : DialogueTree;
    // The folder picker can see a whole checkout. Keep an explicit list of
    // text files and compare it with data/text in books.test.js.
    const books = [
        "meetings", "conversations", "camp", "cart", "tutorial", "varashi", "story",
        "burglars", "hired", "temperaments", "parley", "keepers", "voices", "whispers",
        "raids", "restock", "leads", "elven", "blade", "below", "gate", "deep_talk", "trainers",
        "arcane", "arcane_rites", "artifacts", "bands", "barrow_dead", "beasts", "beer", "blood",
        "burials", "bushcraft", "camp_life", "codex", "compact", "country", "craft", "creatures",
        "crews", "cult", "dead", "delves", "depths", "dig", "disturbance", "dog", "engines",
        "field_talk", "hints", "homes", "items", "jobs", "landmarks", "liquids", "lore", "melee",
        "menu", "mood", "names", "necro", "oddments", "odrun", "pages", "palisade", "perks",
        "places", "potions", "procession", "recovery", "remains", "ritual_kit", "rituals", "road",
        "rumours", "secrets", "shooting", "signs", "spells", "spots", "status", "strife",
        "territory", "threads", "tombs", "unmarked", "village", "wanderers", "wayside",
        "weapon_moves", "wildlife",
    ];
    const maps = ["meetings", "arcane_rites", "blood", "tombs"];
    const meetings = ["line", "reply", "follow"];
    const title = s => s.replaceAll("_", " ").replace(/([a-z])([A-Z])/g, "$1 $2").replace(/^./, c => c.toUpperCase());

    // Accept the browser's numbered download names as well as the originals.
    function kind(name) {
        return name.toLowerCase().replace(/(?: \(\d+\))?\.ron$/, "");
    }

    function readRon(source, name, type) {
        let offset = 0;
        function error(reason, at = offset) {
            const line = source.slice(0, at).split("\n").length;
            throw Error(name + " · line " + line + " · " + reason);
        }

        // Skip whitespace and comments, including quoted examples in comments.
        const token = /\s+|\/\/[^\n]*|"(?:\\.|[^"\\])*"|'[^'\\\r\n]'|-?[a-zA-Z0-9_]+|[(){}[\],:]/y;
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

        const fields = [], scalars = [];
        const speakers = new Map();
        const close = {"(": ")", "[": "]", "{": "}"};
        const talk = {nodes: []};
        // Returns the value as well: strings, numbers and booleans as they
        // are, a bare name as {is}, a name with contents as {is, of}, a
        // record as an object and anything else as an array.
        function read(path, first) {
            let v = first ?? take();
            if (v.original !== undefined) {
                fields.push({...v, path});
                return v.value;
            }
            let is;
            if (!Object.hasOwn(close, v.text)) {
                if (!/^-?\w+$/.test(v.text)) error("Expected a text value or group.");
                if (path.at(-1) === "who") speakers.set(path.slice(0, -1).join("/"), v.text);
                if (current.text !== "(") { // Skill enum, number, etc.
                    scalars.push({path, start: v.start, end: v.start + v.text.length, original: v.text});
                    if (/^-?\d+$/.test(v.text)) return Number(v.text);
                    return ["true", "false"].includes(v.text) ? v.text === "true" : {is: v.text};
                }
                is = v.text;
                v = take(); // An enum with contents: Some(..), Stage([..]).
            }
            const seen = new Set();
            const items = [], record = {};
            let index = 0;
            while (current.text !== close[v.text]) {
                // A quoted map key is data, never an editable field. Tuples
                // inside parentheses can be named records or positional.
                let key = index++;
                let value;
                if (v.text === "{" || (v.text === "(" && /^\w+$/.test(current.text))) {
                    const k = take();
                    if (type === "meetings" && !path.length && !k.value) error("Expected a quoted speaker ID.");
                    key = k.value ?? k.text;
                    if (k.text.startsWith("'")) {
                        key = k.text[1]; // A village map character, e.g. ':'.
                    } else if (k.value === undefined) {
                        if (!/^\w+$/.test(k.text)) error("Expected a key.");
                        if (v.text === "{" && current.text === "(") {
                            // Camp activity keys such as Carry(Sack).
                            take();
                            const variant = take().text;
                            if (!/^\w+$/.test(variant) || take().text !== ")") error("Expected a variant key.");
                            key += "(" + variant + ")";
                        }
                    }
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
                const inner = read([...path, key], value);
                if (seen.has(key)) record[key] = inner;
                else items.push(inner);
                if (current.text === ",") take();
                else if (current.text !== close[v.text]) error("Expected a comma or " + close[v.text]);
            }
            if (type === "meetings" && path.length && meetings.some(f => !seen.has(f))) {
                error("Missing line, reply or follow for " + path[0] + ".");
            }
            const end = take().start + 1;
            const result = seen.size ? record : items;
            if (path[0] === "talk" && path.length === 1) Object.assign(talk, {start: v.start + 1, end: end - 1});
            if (path[0] === "talk" && path.length === 2) talk.nodes.push({value: result, start: v.start, end});
            return is ? {is, of: result} : result;
        }
        if (current.text !== (maps.includes(type) ? "{" : "(")) error("Unexpected document structure.");
        const root = read([]);
        if (current.text) error("Expected one document.");
        return {root, scalars, fields, speakers, talk, error};
    }

    // Some rule files one directory above data/text have the same names
    // and contain quoted map rows, asset names or references to journal IDs.
    // An individually picked file has no directory information in a browser.
    const ruleSections = {
        burials: "bias", camp: "map", camp_life: "lane", country: "rows", depths: "size",
        landmarks: "count_turns", remains: "bronze", secrets: "passages", story: "dialogue_checks",
        threads: "places", village: "map", wayside: "pick_turns", wildlife: "woods",
    };

    // Keep references for previews and for the branch editor, but never offer
    // them as prose or allow a write to change them.
    function protectedField(type, path) {
        if (path.at(-1) === "id") return true;
        if (type === "tutorial" && path.includes("controls")) return path.at(-1) === 0;
        if (type === "hints" && path[0] === "keys" && path.includes("rows")) return path.at(-1) === 0;
        if (type === "codex") {
            // Chapter titles are prose. Group names index both the articles
            // here and the ones assigned a group by the rules.
            if (path[0] === "contents") return path[2] === 1;
            return ["group", "see", "table"].includes(path.at(-1)) || path.includes("see_also");
        }
        return false;
    }

    // Give each topic, person or object its own section. Large collections
    // with an id (articles, items, creatures, etc.) use it as their caption.
    const sections = new Set([
        "visits", "passers", "people", "lessons", "entries", "eras", "patron", "basic", "quests", "greetings",
        "cart/pages", "delves/houses", "homes/homes", "jobs/jobs", "jobs/sought", "melee/moves",
        "potions/potions", "road/trail", "spells/spells", "spots/spots", "status/rows",
        "wanderers/work", "wayside/tombs", "weapon_moves/moves",
    ]);

    function sectionDepth(type, path, ids) {
        if (path.length === 1) return 0;
        if (type === "temperaments" && path[0] === "classes") return 3;
        if (type === "story" && path[0] === "patron" && path[1] === "errands") return 3;
        if (type === "hints" && path[0] === "keys") return 3;
        if (path.length > 2 && (type === "restock" || sections.has(path[0]) ||
            sections.has(type + "/" + path[0]) || ids.has(path.slice(0, 2).join("/")))) return 2;
        return 1;
    }

    function parse(source, name) {
        const type = kind(name);
        if (!/\.ron$/i.test(name) || !books.includes(type)) {
            throw Error("Choose a supported text file from data/text.");
        }
        const {root, fields, speakers, talk, error} = readRon(source, name, type);
        if (ruleSections[type] && Object.hasOwn(root, ruleSections[type])) {
            error("This looks like a rules file. Choose " + type + ".ron in data/text instead.", 0);
        }
        if (!fields.length) error("Expected a nonempty text file.");

        // Talk with branches is edited as a whole (tree.js), not line by line.
        const tree = type === "leads" && talk.nodes.length ? Tree.open(source, talk) : null;
        if (tree) fields.splice(0, fields.length, ...fields.filter(f => f.path[0] !== "talk"));

        const ids = new Map(fields.filter(f => f.path.at(-1) === "id")
            .map(f => [f.path.slice(0, -1).join("/"), f.value]));
        const groups = new Map();
        for (const field of fields) {
            const path = field.path;
            if (protectedField(type, path)) {
                field.readonly = true;
                continue;
            }
            const depth = sectionDepth(type, path, ids);
            const key = path.slice(0, depth).join("/");
            let group = key ? title(ids.get(key) ?? key.split("/").at(-1)) : "General";
            if (type === "story" && path[1] === "errands") group = "Errand " + (path[2] + 1);
            if (type === "codex" && path[0] === "states") group = "State · " + group;
            if (type === "wanderers" && path[0] === "work") group = "At work · " + group;
            if (type === "below" && path[0] === "greetings") group = "Greetings · " + group;
            if (type === "hints" && path[0] === "keys") group = "Keys · " + root.keys[path[1]][path[2]].title;
            if (type === "temperaments" && path[0] === "classes") group = path[1] + " · " + root.classes[path[1]][path[2]].name;
            if (type === "temperaments" && path[0] === "basic") group = root.basic[path[1]].name;
            if (!groups.has(key)) groups.set(key, {key, id: ids.get(key), label: group, who: speakers.get(key), fields: []});
            field.label = path.slice(depth).map(x => typeof x === "number" ? x + 1 : title(x)).join(" / ");
            if (type === "codex" && path[0] === "contents") field.label = "Chapter " + (path[1] + 1);
            if (type === "village" && path[0] === "fittings") field.label = "'" + path[1] + "'";
            if (type === "hints" && path[3] === "rows") field.label = root.keys[path[1]][path[2]].rows[path[4]][0];
            if (type === "tutorial" && path[2] === "controls") field.label = root.lessons[path[1]].controls[path[3]][0];
            // Cart replies are (words, Some(Page)) or (words, None).
            // The destination is for navigation only. Keep the enum off the form.
            if (type === "cart" && path[2] === "replies") {
                const next = root.pages[path[1]].replies[path[3]][1];
                const page = next?.is === "Some" ? next.of?.[0]?.is : null;
                if (path[4] !== 0 || (next?.is !== "None" && typeof root.pages[page]?.speech !== "string")) {
                    error("Unknown reply destination on " + path[1] + ".", field.start);
                }
                field.to = page;
                field.label = "Reply " + (path[3] + 1) + (page ? "" : " · End");
            }
            field.reply = type === "meetings" && path[1] === "reply" || field.to !== undefined;
            groups.get(key).fields.push(field);
        }
        if (type === "meetings") {
            for (const group of groups.values()) {
                group.fields.sort((a,b) => meetings.indexOf(a.path[1]) - meetings.indexOf(b.path[1]));
            }
        }
        if (!groups.size) error("This file has no editable text.");
        return {source, name, type, groups: [...groups.values()], fields, tree};
    }

    function termsOf(names) {
        return new Map(names.fields.filter(f => f.path[0] === "terms")
            .map(f => [f.path[1], f.value]));
    }

    const slot = /\{\w+\}/g;
    const term = /\[(\w+)\]/g;
    const link = /\[\[(\w+)(?:\|([^[\]|{}]+))?\]\]/g;
    const flag = /^\{\?\w+\}/;
    const destinations = text => Array.from(text.matchAll(link), m => m[1]).sort().join(" ");

    function checkName(book, path, value) {
        if (/[[\]]/.test(value)) return "Write the name itself here, without a reference to another name.";
        // leads::read_text inserts terms into raw RON before deserialising it.
        if (path[0] === "terms" && /["\\\r\n]/.test(value)) {
            return "Use a single line without straight double quotes or backslashes. Curly quotes are safe.";
        }
        if (path[0] !== "wyrm_name_parts" && path[1] !== "wyrm_true_name") return "";
        const whole = book.fields.find(f => f.path[1] === "wyrm_true_name")?.value;
        const parts = book.fields.filter(f => f.path[0] === "wyrm_name_parts").map(f => f.value);
        if (whole && parts.length && whole.replace(/[\s-]/g, "") !== parts.join("").replace(/[\s-]/g, "")) {
            return "The Wyrm’s true name and its four pieces must spell the same name.";
        }
        return "";
    }

    function inspect(book, field, terms) {
        const {value, original, path} = field;
        if (field.readonly) return value === original ? "" : "This reference is fixed by the game.";
        if (original.trim() && !value.trim()) return "Write a line before saving.";
        if (/[\x00-\x08\x0b\x0c\x0e-\x1f\uD800-\uDFFF]/u.test(value)) return "Remove the invalid character.";
        if (book.type === "names") {
            const problem = checkName(book, path, value);
            if (problem) return problem;
        }
        let line = value;
        if (book.type === "status") {
            const prefix = original.match(flag)?.[0];
            if (prefix !== value.match(flag)?.[0]) return "Keep the original condition at the start of the line.";
            line = value.replace(flag, "");
            if (prefix && !line.trim()) return "Write a line after the condition.";
        }
        if (book.type === "codex" || book.type === "potions") {
            if (destinations(value) !== destinations(original)) return "Keep the original article links. Only the displayed words can change.";
            if (Array.from(value.matchAll(link)).some(m => m[2]?.trim() === "")) return "Write a label for the article link.";
            line = value.replace(link, "");
        }
        if (/[[\]{}]/.test(line.replace(term, "").replace(slot, ""))) return "Check the brackets on names and slots.";
        if (terms) {
            for (const [,key] of line.matchAll(term)) {
                if (!terms.has(key)) return "Unknown name [" + key + "]. Check names.ron.";
            }
        }
        const tokens = value.match(slot) ?? [];
        const kept = original.match(slot) ?? [];
        if (field.reply && /[\r\n]/.test(value)) return "Keep the reply on one line.";
        if (book.type === "meetings") {
            if (!value.trim()) return "Write a line before saving.";
            const manner = ["walker", "crew"].includes(path[0]) ? ["{greet}", "{named}"] : [];
            if (tokens.some(t => !["{looter}", "{name}", ...manner].includes(t) && !(path[0] === "radnar" && t === "{fee}"))) {
                return "This speaker does not support that slot.";
            }
            if (kept.includes("{fee}") && !tokens.includes("{fee}")) return "Keep {fee} for the quoted price.";
        } else if (kept.sort().join("") !== tokens.sort().join("")) {
            return "Keep the original slots" + (kept.length ? "  " + kept.join(" ") : " unchanged.");
        }
        return "";
    }

    function write(book, terms) {
        const edits = [];
        for (const f of book.fields) {
            const problem = inspect(book, f, terms);
            if (problem) throw Error(f.path.join(" / ") + " · " + problem);
            if (f.value !== f.original) edits.push({start: f.start, end: f.end, text: JSON.stringify(f.value)});
        }
        if (book.tree && Tree.changed(book.tree)) edits.push(Tree.splice(book.tree));
        let out = "", start = 0;
        for (const e of edits.sort((a, b) => a.start - b.start)) {
            out += book.source.slice(start, e.start) + e.text;
            start = e.end;
        }
        return out + book.source.slice(start);
    }

    const changed = book => book.fields.some(f => f.value !== f.original) || !!book.tree && Tree.changed(book.tree);

    return {parse, write, changed, inspect, kind, books, termsOf, readRon};
})();
if (typeof module !== "undefined") module.exports = DialogueBook;
