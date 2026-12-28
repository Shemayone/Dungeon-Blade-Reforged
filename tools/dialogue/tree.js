// Conversations with branches: the `talk` of leads.ron. No page and no
// buttons here, so that test.js can run all of it.
//
// A tree is a list of items in the order of the file. An item is a node, or
// the comments and blank lines between two nodes. Every change makes a new
// list and leaves the old one alone, which is all that undo needs. A node
// that was not touched is written back byte for byte.
"use strict";
const DialogueTree = (() => {
    const V = typeof module !== "undefined" ? require("./vocabulary.js") : Vocabulary;
    const isNode = item => "id" in item;
    const nodesOf = items => items.filter(isNode);
    const find = (items, id) => items.find(n => n.id === id);

    // ---- the file ----------------------------------------------------------

    function condition(v) {
        if (!v?.is) throw Error("a condition could not be read");
        if (!v.of) return {is: v.is};
        const of = v.of[0];
        if (v.is === "Any") return {is: v.is, of: of.map(condition)};
        if (Array.isArray(of)) return {is: v.is, of: of.map(x => x.is)};
        return {is: v.is, of: of?.is ?? of};
    }
    const some = v => v?.is === "Some" ? v.of : null;

    function node(v) {
        const [needs] = some(v.needs) ?? [], [check] = some(v.check) ?? [];
        const [page] = some(v.page) ?? [], [does] = some(v.does) ?? [];
        return {
            id: v.id, who: v.who.is, root: v.root ?? false, when: (v.when ?? []).map(condition),
            needs: needs ? {skill: needs[0].is, least: needs[1]} : null,
            check: check ? {skill: check.skill.is, difficulty: check.difficulty.is, fail: check.fail} : null,
            marks: v.marks ?? false, feels: v.feels ?? 0, page: page ?? null, does: does?.is ?? null,
            ask: v.ask, answer: v.answer, then: v.then ?? [],
        };
    }

    function open(source, talk) {
        const eol = source.includes("\r\n") ? "\r\n" : "\n";
        const items = [];
        let at = talk.start;
        for (const {value, start, end} of talk.nodes) {
            const gap = source.slice(at, start);
            // The line break and the indent before a node are its own.
            const lead = /\r?\n[ \t]*$/.exec(gap)?.[0] ?? "";
            const between = gap.slice(0, gap.length - lead.length);
            if (between) items.push({between});
            const comma = source[end] === "," ? "," : "";
            const raw = source.slice(start, end);
            const made = node(value);
            items.push({...made, raw: {text: raw, lead, comma, as: JSON.stringify(made)}});
            at = end + comma.length;
        }
        const rest = source.slice(at, talk.end);
        return {items, first: items, source: source.slice(talk.start, talk.end), start: talk.start, end: talk.end, rest, eol};
    }

    const string = JSON.stringify;
    function writeCondition(c) {
        if (c.of === undefined) return c.is;
        if (c.is === "Any") return "Any([" + c.of.map(writeCondition).join(", ") + "])";
        const {takes} = V.conditions[c.is] ?? {};
        if (Array.isArray(c.of)) return c.is + "([" + c.of.join(", ") + "])";
        return c.is + "(" + (["node", "riddle", "beat"].includes(takes) ? string(c.of) : c.of) + ")";
    }

    function writeNode(n, eol = "\n") {
        const next = "," + eol + " ".repeat(12);
        let out = "(id: " + string(n.id) + ", who: " + n.who;
        if (n.root) out += ", root: true";
        if (n.when.length) out += ", when: [" + n.when.map(writeCondition).join(", ") + "]";
        if (n.needs) out += ", needs: Some((" + n.needs.skill + ", " + n.needs.least + "))";
        if (n.does) out += ", does: Some(" + n.does + ")";
        if (n.marks) out += ", marks: true";
        if (n.feels) out += ", feels: " + n.feels;
        if (n.check) out += next + "check: Some((skill: " + n.check.skill + ", difficulty: " + n.check.difficulty +
            ", fail: " + string(n.check.fail) + "))";
        if (n.page) out += next + "page: Some((title: " + string(n.page.title) + ", text: " + string(n.page.text) + "))";
        out += next + "ask: " + string(n.ask) + next + "answer: " + string(n.answer);
        if (n.then.length) out += next + "then: [" + n.then.map(string).join(", ") + "]";
        return out + ")";
    }

    const plain = ({raw, fresh, ...n}) => n;
    const edited = n => !n.raw || JSON.stringify(plain(n)) !== n.raw.as;
    // Notes somebody left inside a node are kept above it once it changes.
    const notes = raw => raw.replace(/"(?:\\.|[^"\\])*"/g, "").match(/\/\/[^\r\n]*/g) ?? [];

    // Compared as text, so that undoing past a save counts as a change.
    const changed = tree => tree.items !== tree.first && splice(tree).text !== tree.source;

    function splice(tree) {
        const last = tree.items.findLast(isNode);
        const indent = tree.eol + " ".repeat(8);
        const text = tree.items.map(n => {
            if (!isNode(n)) return n.between;
            const comma = n === last ? n.raw?.comma ?? "," : ",";
            if (!edited(n)) return n.raw.lead + n.raw.text + comma;
            const kept = n.raw ? notes(n.raw.text).map(c => indent + c).join("") : "";
            return kept + (n.raw?.lead || indent) + writeNode(n, tree.eol) + comma;
        }).join("") + tree.rest;
        return {start: tree.start, end: tree.end, text};
    }

    // ---- changes -----------------------------------------------------------

    const replace = (items, id, change) => items.map(n => n.id === id ? {...n, ...change(n)} : n);
    const update = (items, id, patch) => replace(items, id, () => patch);
    const link = (items, from, to) => replace(items, from, n => ({then: n.then.includes(to) ? n.then : [...n.then, to]}));
    const unlink = (items, from, to) => replace(items, from, n => ({then: n.then.filter(id => id !== to)}));
    function reorder(items, from, to, by) {
        return replace(items, from, n => {
            const then = [...n.then], i = then.indexOf(to), j = i + by;
            if (i < 0 || j < 0 || j >= then.length) return {};
            [then[i], then[j]] = [then[j], then[i]];
            return {then};
        });
    }

    // The first page lists its replies in the order of the file.
    function moveRoot(items, id, by) {
        const n = find(items, id);
        const roots = items.filter(r => r.root && r.who === n.who);
        const other = roots[roots.indexOf(n) + by];
        if (!other) return items;
        return items.map(r => r === n ? other : r === other ? n : r);
    }

    function freshId(items, wish, saved = []) {
        const base = wish.toLowerCase().normalize("NFD").replace(/[^a-z0-9]+/g, "_").replace(/^_+|_+$/g, "").slice(0, 28).replace(/_+$/, "") || "talk";
        // A deleted line may still be known to a save. Do not silently give
        // its key to a new line in the same editing session.
        const keys = new Set(nodesOf([...items, ...saved]).map(n => key(n.id)));
        for (let i = 1; ; i++) {
            const id = i === 1 ? base : base + "_" + i;
            if (!keys.has(key(id)) && !V.fixed.includes(id)) return id;
        }
    }
    const prefix = id => id.includes("_") ? id.slice(0, id.indexOf("_")) : id;

    // A new reply, after `parent` in the file, or on the first page of `who`.
    function add(items, {who, parent, like, named, saved}) {
        const from = parent && find(items, parent);
        const speaker = from?.who ?? who;
        const id = freshId(items, named ?? (from ? prefix(from.id) : speaker) + "_new", saved);
        const n = like ? {...structuredClone(plain(like)), id, fresh: true} : {
            id, who: speaker, root: !from, when: [], needs: null, check: null, marks: false, feels: 0,
            page: null, does: null, ask: "", answer: "", then: [], fresh: true,
        };
        const after = from ?? like ?? items.findLast(o => o.who === speaker);
        const next = [...items];
        next.splice(after ? items.findIndex(o => o.id === after.id) + 1 : items.length, 0, n);
        return {items: from ? link(next, from.id, id) : next, id};
    }

    const mapIds = (c, f) => c.is === "Any" ? {...c, of: c.of.map(x => mapIds(x, f))} :
        ["node", "riddle"].includes(V.conditions[c.is]?.takes) ? {...c, of: f(c.of)} : c;

    // Undo can return a fresh draft of a line that has since been saved.
    const canRename = (n, saved = []) => !!n?.fresh && !V.fixed.includes(n.id) && !find(saved, n.id);
    function rename(items, id, to, saved = []) {
        if (!canRename(find(items, id), saved) || V.fixed.includes(to) || find(saved, to) || find(items, to)) return items;
        const f = x => x === id ? to : x;
        return items.map(n => {
            if (!isNode(n)) return n;
            const next = {...n, id: f(n.id), then: n.then.map(f), when: n.when.map(c => mapIds(c, f)),
                check: n.check && {...n.check, fail: f(n.check.fail)}};
            return JSON.stringify(plain(next)) === JSON.stringify(plain(n)) ? n : next;
        });
    }

    // Takes a node out, and the links to it. What waited for it or failed
    // into it is left, and shows up as a problem to settle.
    function remove(items, id) {
        return items.filter(n => n.id !== id)
            .map(n => isNode(n) && n.then.includes(id) ? {...n, then: n.then.filter(t => t !== id)} : n);
    }

    // ---- what the game checks ----------------------------------------------

    function key(id) {
        let h = 0x811c9dc5;
        for (const b of new TextEncoder().encode(id)) h = Math.imul(h ^ b, 0x01000193) >>> 0;
        return h;
    }
    const acts = n => n.marks || n.feels !== 0 || !!n.page || !!n.does || !!n.check;
    const parts = c => c.is === "Any" ? (c.of ?? []).flatMap(parts) : [c];
    const leads = n => [...n.then, ...(n.check ? [n.check.fail] : [])];
    const opposite = (a, b) => {
        const no = V.conditions[a.is]?.not;
        return no === b.is && JSON.stringify(a.of) === JSON.stringify(b.of);
    };

    function reached(items) {
        const byId = new Map(nodesOf(items).map(n => [n.id, n]));
        const seen = new Set(nodesOf(items).filter(n => n.root).map(n => n.id));
        for (const id of seen) for (const to of leads(byId.get(id))) if (byId.has(to)) seen.add(to);
        return seen;
    }

    // talk_reply and talk_page fill different slots. Neither is used for
    // journal entries. deep_words only looks up the field with a hand.
    function fills(n, text, slot, field) {
        if (field === "ask" && slot === "price") return V.priced.includes(n.does);
        if (field === "answer" && (slot === "hand" || slot === "field" && text.includes("{hand}"))) return true;
        return (field === "ask" || field === "answer") && (slot === "thing" || slot === "left");
    }

    // Blocking issues include invalid references and unfilled text slots.
    function problems(tree, {terms, beats} = {}) {
        const {items} = tree, nodes = nodesOf(items), out = [];
        const say = (n, stops, text) => out.push({id: n?.id, who: n?.who, stops, text});
        const byId = new Map(), keys = new Map();
        for (const n of nodes) {
            if (keys.has(key(n.id))) say(n, true, "Its name “" + n.id + "” is taken. Choose another.");
            keys.set(key(n.id), n);
            byId.set(n.id, n);
        }
        const seen = reached(items);
        const failures = new Set(nodes.filter(n => n.check).map(n => n.check.fail));
        const offered = new Set(nodes.flatMap(n => n.then));
        for (const n of nodes) {
            if (!/^\w+$/.test(n.id)) say(n, true, "Use only letters, digits and _ in its name.");
            for (const id of leads(n)) {
                const to = byId.get(id);
                if (!to) say(n, true, id ? "It leads to “" + id + "”, which is not there." : "Choose what is said when the check fails.");
                else if (to.who !== n.who) say(n, true, "It leads to “" + id + "”, which another person says.");
            }
            if (!seen.has(n.id)) say(n, true, "Nothing leads here. Link it from a reply, put it on the first page, or delete it.");
            for (const c of n.when.flatMap(parts)) {
                const kind = V.conditions[c.is];
                if (!kind) { say(n, true, "Unknown condition " + c.is + "."); continue; }
                const to = byId.get(c.of);
                if (kind.takes === "node") {
                    if (!to) say(n, true, "It waits for " + (c.of ? "“" + c.of + "”, which is not there." : "a line that was not chosen."));
                    else if (!acts(to)) say(n, true, "It waits for “" + to.id + "”, which is not remembered. Turn on “Remember that this was said” there.");
                } else if (kind.takes === "riddle") {
                    if (!to?.then.length || !to.then.every(id => byId.get(id)?.does || byId.get(id)?.marks)) {
                        say(n, true, "It waits for a riddle, and “" + c.of + "” has an answer that is not remembered.");
                    }
                } else if (kind.takes === "beat") {
                    if (!c.of || beats && !beats.has(c.of)) say(n, true, "It waits for a story beat that does not exist: “" + (c.of ?? "") + "”.");
                } else if (kind.takes === "many" && !c.of.length) {
                    say(n, false, "“" + kind.label + "” has nothing ticked, so this is never offered.");
                }
            }
            if (n.when.some(c => c.is === "Any" && !c.of.length)) say(n, false, "“One of these” is empty, so this is never offered.");
            if (n.when.some(a => n.when.some(b => opposite(a, b)))) say(n, false, "Two of its conditions rule each other out, so this is never offered.");

            const spoken = [["What the looter says", "ask", n.ask, !n.root && !offered.has(n.id)], ["The answer", "answer", n.answer]];
            if (n.page) spoken.push(["The journal title", "title", n.page.title], ["The journal page", "text", n.page.text]);
            for (const [what, field, text, mayBeEmpty] of spoken) {
                if (!text.trim()) { if (!mayBeEmpty) say(n, true, what + " is empty."); continue; }
                if (/[\x00-\x09\x0b-\x1f\uD800-\uDFFF]/u.test(text)) say(n, true, what + " has a character the game cannot show.");
                const rest = text.replace(/\[(\w+)\]/g, (all, name) => {
                    if (terms && !terms.has(name)) say(n, true, what + " uses [" + name + "], which is not in names.ron.");
                    return "";
                }).replace(/\{(\w+)\}/g, (all, slot) => {
                    if (!fills(n, text, slot, field)) {
                        const help = slot === "price" ? " Use it in a question with a cost or payment." :
                            slot === "field" ? " Use it alongside {hand} in an answer." : "";
                        say(n, true, what + " uses {" + slot + "}, which the game does not fill in here." + help);
                    }
                    return "";
                });
                if (/[[\]{}]/.test(rest)) say(n, true, what + " has a bracket that is not closed.");
                if (text.includes("\u2014")) say(n, false, what + " has a long dash. The game’s text does without.");
            }
            const long = (text, most) => [...text].length > most;
            if (long(n.ask, V.limits.ask)) say(n, false, "What the looter says is longer than " + V.limits.ask + " characters and may not fit its row.");
            if (long(n.answer, V.limits.answer)) say(n, false, "The answer is longer than " + V.limits.answer + " characters and may not fit the page.");
            if (n.then.length > V.limits.then) say(n, false, "More than " + V.limits.then + " replies. The keys run out at 9, and two are taken.");
            if (failures.has(n.id) && offered.has(n.id)) say(n, false, "This is both a reply and what a failed check leads to.");
        }
        const was = nodesOf(tree.first);
        for (const n of was) {
            if (!byId.has(n.id) && V.fixed.includes(n.id)) {
                say({who: n.who}, true, "The game looks for “" + n.id + "” by name, so it cannot be deleted. Undo that, and rewrite it instead.");
            }
        }
        const done = new Set(nodes.map(n => n.does));
        for (const deed of new Set(was.map(n => n.does))) {
            if (deed && !done.has(deed)) {
                say({who: was.find(n => n.does === deed).who}, false, "Nothing does “" + V.deeds[deed][0] + "” any more. The quest it belongs to may stop there.");
            }
        }
        return out;
    }

    // ---- the map -----------------------------------------------------------

    // Columns by how many replies it takes to get there. Each node hangs
    // from the first one that leads to it, and the other links are `cross`.
    function layout(items, starts) {
        const byId = new Map(nodesOf(items).map(n => [n.id, n]));
        const placed = new Map(), children = new Map(), edges = [];
        const queue = [];
        for (const id of starts) {
            if (byId.has(id) && !placed.has(id)) { placed.set(id, {id, col: 0}); queue.push(id); }
        }
        for (const id of queue) {
            const n = byId.get(id);
            children.set(id, []);
            for (const to of new Set(leads(n))) {
                if (!byId.has(to)) continue;
                const fail = n.check?.fail === to && !n.then.includes(to);
                const cross = placed.has(to);
                if (!cross) {
                    placed.set(to, {id: to, col: placed.get(id).col + 1});
                    children.get(id).push(to);
                    queue.push(to);
                }
                edges.push({from: id, to, cross, fail});
            }
        }
        let row = 0;
        const settle = id => {
            const below = children.get(id);
            below.forEach(settle);
            const at = placed.get(id);
            at.row = below.length ? (placed.get(below[0]).row + placed.get(below.at(-1)).row) / 2 : row++;
        };
        for (const id of starts) if (placed.get(id)?.col === 0 && placed.get(id).row === undefined) settle(id);
        return {cards: [...placed.values()], edges, rows: row, cols: Math.max(0, ...[...placed.values()].map(c => c.col + 1))};
    }

    // ---- playing it --------------------------------------------------------

    // What a trial conversation takes for granted. `said` holds the visit on
    // which a node was heard.
    const start = (regard = V.regard) => ({said: new Map(), visit: 1, regard: {...V.regard, ...regard}, facts: {}, skilled: true});
    const listed = {Stage: "Unasked", Elven: "Unseen", Blade: "Unfound", People: "Unmet", Gate: "Open", At: "Hall", Class: "Warrior", Sister: "SisterLoose", WyrmEnd: "Alive",
        Glove: "Unasked", Hand: "Unasked", Water: "Unasked", Ham: "Unasked", Corm: "Unasked", Hallams: "Unasked", Regarded: "Stranger",
        Master: "Unasked"};
    const fact = (s, name) => s.facts[name] ?? listed[name];
    const beatKey = c => "After:" + c.of;

    // gate_condition derives these from the clues, the story and the letter.
    // Use the same controls for the same facts, even across different topics.
    const clues = Object.keys(V.lists.Clue).map(of => ({is: "Clue", of}));
    function requires(c) {
        switch (c.is) {
            case "KnowsWho": return clues;
            case "Unveiled": return [{is: "After", of: "buyer_unveils"}];
            case "Proof": return [...clues, {is: "After", of: "buyer_unveils"},
                {is: "Any", of: [{is: "Holds", of: "GateLetter"}, {is: "Heard", of: "threlk_letter"}]}];
        }
    }

    function holds(items, s, who, c) {
        const kind = V.conditions[c.is];
        if (kind?.not) return !holds(items, s, who, {is: kind.not, of: c.of});
        const all = requires(c);
        if (all) return all.every(x => holds(items, s, who, x));
        const answered = id => find(items, id)?.then.some(a => s.said.has(a)) ?? false;
        switch (c.is) {
            case "Heard": return s.said.has(c.of);
            case "Away": return s.said.has(c.of) && s.said.get(c.of) < s.visit;
            case "Answered": return answered(c.of);
            case "Any": return c.of.some(x => holds(items, s, who, x));
            case "AtLeast": return s.regard[who] >= c.of;
            case "Skins": return (s.facts.Skins ?? 0) === c.of;
            case "Pieces": case "Trusted": return (s.facts[c.is] ?? 0) >= c.of;
            case "SisterLoose": case "SisterDead": case "SisterCrowned": return fact(s, "Sister") === c.is;
            // Bound and Held count as neither living nor ended (ways.rs).
            case "WyrmLives": return fact(s, "WyrmEnd") === "Alive";
            case "WyrmGone": return ["Slain", "Buried", "Unbound"].includes(fact(s, "WyrmEnd"));
            case "Honest": return !s.facts.Cheated;
            case "Owed": {
                const count = deeds => nodesOf(items).filter(n => s.said.has(n.id) && deeds.includes(n.does)).length;
                return count(["Right"]) > count(["Tell", "TellNails"]) &&
                    !!find(items, "wy_owe")?.then.some(id => !s.said.has(id) && (id !== "wy_t_hands" || s.facts.HandsLeft));
            }
            case "After": return !!s.facts[beatKey(c)];
        }
        if (kind?.takes === "many") return c.of.includes(fact(s, c.is));
        return !!s.facts[c.is + (kind?.takes === "one" ? ":" + c.of : "")];
    }

    // As `open_node` in talk.rs, with the looter's skills taken as good or bad.
    function offers(items, s, n) {
        if (n.needs && !s.skilled || n.check && s.said.has(n.id)) return false;
        if (["Right", "Wrong"].includes(n.does) && nodesOf(items).some(r => r.then.includes(n.id) &&
            r.then.some(a => a !== n.id && s.said.has(a)))) return false;
        return n.when.every(c => holds(items, s, n.who, c));
    }

    // Changes the trial so that a condition holds, or does not.
    function arrange(items, s, who, c, wanted = true) {
        if (holds(items, s, who, c) === wanted) return;
        const kind = V.conditions[c.is];
        if (kind.not) return arrange(items, s, who, {is: kind.not, of: c.of}, !wanted);
        const all = requires(c);
        if (all) {
            for (const x of wanted ? all : all.slice(0, 1)) arrange(items, s, who, x, wanted);
            return;
        }
        const set = (name, yes, no) => { s.facts[name] = wanted ? yes : no; };
        switch (c.is) {
            case "Heard": wanted ? s.said.set(c.of, s.visit) : s.said.delete(c.of); return;
            case "Away": wanted ? s.said.set(c.of, s.visit++) : s.said.delete(c.of); return;
            case "Answered": {
                const then = find(items, c.of)?.then ?? [];
                if (wanted && then.length) s.said.set(then[0], s.visit);
                if (!wanted) then.forEach(a => s.said.delete(a));
                return;
            }
            case "Any": if (c.of.length) (wanted ? c.of.slice(0, 1) : c.of).forEach(x => arrange(items, s, who, x, wanted)); return;
            case "AtLeast": s.regard[who] = wanted ? c.of : Math.max(0, c.of - 1); return;
            case "Skins": return set("Skins", c.of, c.of ? 0 : 1);
            case "Pieces": case "Trusted": return set(c.is, c.of, Math.max(0, c.of - 1));
            case "SisterLoose": case "SisterDead": case "SisterCrowned":
                return set("Sister", c.is, c.is === "SisterLoose" ? "SisterDead" : "SisterLoose");
            case "WyrmLives": return set("WyrmEnd", "Alive", "Slain");
            case "WyrmGone": return set("WyrmEnd", "Slain", "Alive");
            case "Honest": return set("Cheated", false, true);
            case "Owed": {
                const right = nodesOf(items).find(n => n.does === "Right" && !s.said.has(n.id));
                if (wanted && right) s.said.set(right.id, s.visit);
                return;
            }
            case "After": return set(beatKey(c), true, false);
        }
        if (kind.takes === "many") {
            return set(c.is, c.of[0], Object.keys(V.lists[kind.of]).find(k => !c.of.includes(k)));
        }
        set(c.is + (kind.takes === "one" ? ":" + c.of : ""), true, false);
    }

    // Says a node: remembers it and moves the regard, once.
    function hear(s, n, failure = false) {
        const first = !s.said.has(n.id);
        if (acts(n) || failure) s.said.set(n.id, s.visit);
        if (first) s.regard[n.who] = Math.min(10, Math.max(0, s.regard[n.who] + n.feels));
    }

    // A failed check spends the attempt, but only its failure line grants
    // a journal page or changes regard. Even a plain failure is recorded.
    function reply(items, s, n, failed = false) {
        if (failed) s.said.set(n.id, s.visit);
        const to = failed ? find(items, n.check.fail) : n;
        const journal = to?.page && !s.said.has(to.id) ? to.page.title : null;
        if (to) hear(s, to, failed);
        return {to, journal};
    }

    // Quiet conditions to choose from: everything a speaker's talk asks about.
    function questions(items, who) {
        const out = new Map();
        function inputs(c) {
            const base = V.conditions[c.is]?.not ? {is: V.conditions[c.is].not, of: c.of} : c;
            return requires(base)?.flatMap(parts) ?? [base];
        }
        for (const base of nodesOf(items).filter(n => n.who === who).flatMap(n => n.when.flatMap(parts).flatMap(inputs))) {
            if (["Heard", "Away", "Answered", "AtLeast", "Owed"].includes(base.is)) continue;
            const kind = V.conditions[base.is];
            if (!kind) continue;
            const name = /^Sister/.test(base.is) ? "Sister" : ["WyrmLives", "WyrmGone"].includes(base.is) ? "WyrmEnd" :
                base.is === "Honest" ? "Cheated" : base.is === "After" ? beatKey(base) :
                base.is + (kind?.takes === "one" ? ":" + base.of : "");
            out.set(name, {name, is: name.split(":")[0], of: base.of,
                type: name === "Sister" || name === "WyrmEnd" || kind.takes === "many" ? "list" : kind.takes === "number" ? "number" : "flag"});
        }
        return [...out.values()];
    }

    return {open, changed, splice, writeNode, nodesOf, isNode, find, edited, update, link, unlink, reorder, moveRoot,
        add, canRename, rename, remove, freshId, prefix, key, acts, leads, reached, problems, layout, start, fact, holds, offers, arrange, hear, reply, questions};
})();
if (typeof module !== "undefined") module.exports = DialogueTree;
