"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const {books, parse, write, termsOf} = require("./ron.js");

function load(type) {
    const name = type + ".ron";
    return parse(fs.readFileSync(path.resolve(__dirname, "../../data/text", name), "utf8"), name);
}
const names = termsOf(load("names"));
const first = source => parse(source, "meetings.ron");

test("all shipped dialogue books survive an unchanged save byte for byte", () => {
    for (const type of books) {
        const book = load(type);
        assert.equal(write(book, names), book.source, type);
        assert.ok(book.groups.every(g => g.fields.length > 0));
        assert.ok(book.groups.every(g => g.fields.every(f => f.path.at(-1) !== "id")));
    }
});

test("rival plans and expedition reports keep their crew and destination slots", () => {
    for (const [type, group, story] of [
        ["raids", "warning", "{gang} leave at dusk. {leader} is taking them to {place}."],
        ["restock", "camp/robbed", "“Too late.” {mound} fell to {gang}."],
    ]) {
        const b = load(type);
        const line = b.groups.find(g => g.key === group).fields[0];
        line.value = story.replace("{gang}", "{leader}");
        assert.throws(() => write(b, names), /slots/);
        line.value = story;
        const copy = parse(write(b, names), b.name);
        assert.equal(copy.groups.find(g => g.key === group).fields[0].value, story);
    }
});

test("one complete three-part exchange per speaker, including the patron", () => {
    const b = load("meetings");
    assert.ok(b.groups.some(g => g.key === "patron"));
    for (const key of ["inner_guard", "outer_guard"]) {
        assert.ok(b.groups.some(g => g.key === key));
        const lines = load("conversations").groups.find(g => g.key === key);
        assert.deepEqual(lines.fields.map(f => f.path.at(-1)), ["name", "greeting", "question", "answer"]);
    }
    for (const g of b.groups) {
        assert.deepEqual(g.fields.map(f => f.path.at(-1)), ["line", "reply", "follow"], g.key);
    }
    const opening = b.groups.find(g => g.key === "radnar").fields[0];
    opening.value = "Pay {fee} silver, {looter}.";
    const saved = write(b, names);
    assert.equal(first(saved).fields.find(f => f.path.join("/") === "radnar/line").value, opening.value);
    opening.value = "A free trip.";
    assert.throws(() => write(b), /fee/);
});

test("edits preserve BOM, CRLF, quoted comments, surrounding whitespace and old escapes", () => {
    const source = '\ufeff// line: "unchanged"\r\n{ "smith": (line:"Hi", follow: "One \\u{1f4a0}", reply:"Well?"), }\r\n';
    const b = first(source);
    const line = b.groups[0].fields[0];
    line.value = 'Sí, "silver" \\ gold\n[region] · {name}';
    const saved = write(b, names);
    assert.equal(saved, source.replace('"Hi"', JSON.stringify(line.value)));
    assert.equal(parse(saved, "meetings (1).ron").groups[0].fields[0].value, line.value);
    line.value = line.original;
    assert.equal(write(b), source);
});

test("broken input and invalid substitutions cannot silently change a meeting", () => {
    const row = '"smith": (line:"Hello", reply:"More?", follow:"Yes")';
    assert.throws(() => first("{" + row + "," + row + "}"), /Duplicate/);
    assert.throws(() => first('{"smith": (line:"Hello")}'), /Missing/);
    assert.throws(() => first("{" + row + " trailing}"));
    assert.throws(() => first("{" + row.replace("More?", "Click\\q") + "}"), /escape/);
    const b = first("{" + row + "}");
    for (const wrong of ["", "  ", "{fee}", "{tomorrow}", "[unknown]", "{looter", "[camp]]"]) {
        b.fields[0].value = wrong;
        assert.throws(() => write(b, names));
    }
});

test("ordinary dialogue keeps map keys, skill names, journal IDs and key bindings", () => {
    const b = load("conversations");
    const talk = b.groups.find(g => g.key === "visits/fence");
    const question = talk.fields.find(f => f.path.at(-1) === "question");
    question.value = 'How do I sell a "treasure"?';
    assert.equal(write(b, names), b.source.slice(0, question.start) +
        JSON.stringify(question.value) + b.source.slice(question.end));
    const guide = load("tutorial");
    const page = guide.groups.find(g => g.key === "lessons/Basics");
    assert.ok(page.fields.some(f => f.path.includes("controls")));
    assert.ok(page.fields.every(f => f.path.at(-1) !== 0));
    const trainer = load("varashi");
    const hire = trainer.fields.find(f => f.path[0] === "hire");
    hire.value = "I'll pay {wage}.";
    assert.throws(() => write(trainer), /slots/);
    hire.value = "A {share}% share and {wage} silver.";
    assert.equal(parse(write(trainer), "varashi.ron").fields.find(f => f.path[0] === "hire").value, hire.value);
});

test("the cart shows each exchange together and keeps reply destinations and bound keys", () => {
    const b = load("cart");
    const page = (book, key) => book.groups.find(g => g.key === "pages/" + key).fields;
    const replies = (book, key) => page(book, key).filter(f => f.path[2] === "replies");
    assert.deepEqual(replies(b, "Ride").map(f => f.to), ["Camp", "Index", null]);
    assert.deepEqual(replies(b, "Index").map(f => f.to), ["Camp", "Country", "Cairns"]);
    const question = replies(b, "Ride")[0];
    question.value = "How does\nthe camp work?";
    assert.throws(() => write(b, names), /one line/);
    question.value = 'What does "the fence" mean, [guide]?';
    const tip = page(b, "Camp").find(f => f.path[2] === "tip");
    tip.value = "Press X near the fence.";
    assert.throws(() => write(b, names), /slots.*\{X\}/);
    tip.value = "Press {X} near the fence.";
    const saved = write(b, names);
    assert.equal(saved, b.source.replace(question.text, JSON.stringify(question.value))
        .replace(tip.text, JSON.stringify(tip.value)));
    assert.equal(replies(parse(saved, b.name), "Ride")[0].to, "Camp");
    assert.throws(() => parse(saved.replace("Some(Camp)", "Some(Nowhere)"), b.name), /destination/);
});

// ---- conversations with branches ---------------------------------------------

const Tree = require("./tree.js");
const Vocabulary = require("./vocabulary.js");
const context = () => ({terms: names, beats: new Map(load("story").fields.filter(f => f.path[0] === "beats").map(f => [f.path[1], f.value]))});
const stops = tree => Tree.problems(tree, context()).filter(p => p.stops).map(p => p.text);
const reopened = b => parse(write(b, names), b.name).tree;
const plain = n => { const {raw, fresh, ...rest} = n; return rest; };

test("the talk of the leads opens as a tree the game would take", () => {
    const b = load("leads");
    const nodes = Tree.nodesOf(b.tree.items);
    assert.ok(nodes.length > 300);
    assert.ok(b.groups.every(g => !g.key.startsWith("talk")), "it is not listed line by line as well");
    assert.deepEqual(Tree.problems(b.tree, context()), []);
    assert.deepEqual(new Set(nodes.map(n => n.who)), new Set(Object.keys(Vocabulary.who)));
});

test("every node means the same after it is written again", () => {
    const b = load("leads");
    b.tree.items = b.tree.items.map(n => Tree.isNode(n) ? {...n, raw: undefined} : n);
    const again = reopened(b);
    assert.deepEqual(Tree.nodesOf(again.items).map(plain), Tree.nodesOf(b.tree.items).map(plain));
});

test("a changed line touches no other line of the file", () => {
    const b = load("leads");
    const answer = "\"Ask [lover].\" She shrugs.\nTwice.";
    b.tree.items = Tree.update(b.tree.items, "fire_ducks", {answer});
    const saved = write(b, names);
    const was = b.source.split("\n"), is = saved.split("\n");
    assert.equal(was.length, is.length);
    assert.equal(was.filter((l, i) => l !== is[i]).length, 1);
    assert.equal(Tree.find(parse(saved, b.name).tree.items, "fire_ducks").answer, answer);
    // And putting it back leaves nothing to save.
    b.tree.items = Tree.update(b.tree.items, "fire_ducks", {answer: Tree.find(b.tree.first, "fire_ducks").answer});
    assert.equal(Tree.changed(b.tree), false);
    assert.equal(write(b, names), b.source);
});

test("a branch can be added, linked, moved and cut", () => {
    const b = load("leads"), tree = b.tree;
    const made = Tree.add(tree.items, {parent: "fire_shaman"});
    tree.items = made.items;
    assert.deepEqual(stops(tree), ["What the looter says is empty.", "The answer is empty."]);
    tree.items = Tree.update(tree.items, made.id, {ask: "Where is the hat?", answer: "On the goat.",
        when: [{is: "Any", of: [{is: "Heard", of: "fire_drum"}, {is: "AtLeast", of: 6}]}, {is: "Stage", of: ["Unasked", "Cured"]}, {is: "Before", of: "act_two"}],
        page: {title: "The hat", text: "It has teeth."}, needs: {skill: "Lore", least: 2}});
    tree.items = Tree.rename(tree.items, made.id, "fire_hat");
    tree.items = Tree.link(tree.items, "fire_hat", "fire_drum");
    tree.items = Tree.reorder(tree.items, "fire_shaman", "fire_hat", -1);
    assert.deepEqual(stops(tree), []);
    const again = reopened(b);
    assert.deepEqual(plain(Tree.find(again.items, "fire_hat")), plain(Tree.find(tree.items, "fire_hat")));
    assert.equal(Tree.find(again.items, "fire_shaman").then.at(-2), "fire_hat");
    assert.equal(Tree.nodesOf(again.items).length, Tree.nodesOf(tree.first).length + 1);

    // Cutting the only way to a line leaves it hanging, which the game refuses.
    tree.items = Tree.unlink(tree.items, "fire_shaman", "fire_hat");
    assert.match(stops(tree).join(), /Nothing leads here/);
    tree.items = Tree.remove(tree.items, "fire_hat");
    assert.equal(write(b, names), b.source.replace(/(id: "fire_shaman")/, "$1"));
});

test("the first page keeps the order it is given, with CRLF and notes kept", () => {
    const source = load("leads").source.replaceAll("\n", "\r\n");
    const b = parse(source, "leads.ron");
    assert.equal(write(b, names), source);
    const first = tree => Tree.nodesOf(tree.items).filter(n => n.root && n.who === "Witch" || n.root && n.who === "Fighter").map(n => n.id);
    const [one, two] = first(b.tree);
    b.tree.items = Tree.moveRoot(b.tree.items, one, 1);
    const extra = Tree.add(b.tree.items, {who: "Witch"});
    b.tree.items = Tree.update(extra.items, extra.id, {ask: "Hello.", answer: "No."});
    const saved = write(b, names);
    assert.deepEqual(first(parse(saved, b.name).tree).slice(0, 2), [two, one]);
    assert.ok(!/[^\r]\n/.test(saved));
    const comments = s => s.match(/^\s*\/\/.*$/gm).map(l => l.trim());
    assert.deepEqual(comments(saved), comments(source));
});

test("what the game would refuse is found before it is saved", () => {
    const attempt = change => { const {tree} = load("leads"); tree.items = change(tree.items); return stops(tree).join(" "); };
    assert.match(attempt(i => Tree.remove(i, "wy_owe")), /by name/);
    assert.match(attempt(i => Tree.update(i, "fire_drum", {marks: false})), /not remembered/);
    assert.match(attempt(i => Tree.update(i, "fire_drum", {then: ["him_name"]})), /another person/);
    assert.match(attempt(i => Tree.update(i, "fire_drum", {then: ["nowhere"]})), /not there/);
    assert.match(attempt(i => Tree.update(i, "fire_drum", {answer: "[nobody_known]"})), /names\.ron/);
    assert.match(attempt(i => Tree.update(i, "fire_drum", {answer: "{gold}"})), /does not fill in/);
    assert.match(attempt(i => Tree.update(i, "fire_drum", {when: [{is: "After", of: "never"}]})), /story beat/);
    const {tree} = load("leads");
    tree.items = Tree.remove(tree.items, "hills_take");
    assert.ok(Tree.problems(tree, context()).some(p => !p.stops && /Accept the search/.test(p.text)));
});

test("every line is on its speaker’s map", () => {
    const {tree} = load("leads");
    for (const who of Object.keys(Vocabulary.who)) {
        const mine = Tree.nodesOf(tree.items).filter(n => n.who === who);
        const map = Tree.layout(tree.items, mine.filter(n => n.root).map(n => n.id));
        assert.deepEqual(new Set(map.cards.map(c => c.id)), new Set(mine.map(n => n.id)));
        const spots = map.cards.map(c => c.col + "/" + c.row);
        assert.equal(new Set(spots).size, spots.length, who + " has two lines in one place");
        assert.ok(map.cards.every(c => Number.isFinite(c.row)));
    }
});

test("a trial offers what the rules would", () => {
    const {items} = load("leads").tree;
    const s = Tree.start(), offered = id => Tree.offers(items, s, Tree.find(items, id));
    assert.ok(offered("fire") && !offered("fire_again") && !offered("fire_name"));
    Tree.hear(s, Tree.find(items, "fire_gristle"));
    assert.equal(s.regard.Fighter, 5);
    assert.ok(!offered("fire") && offered("fire_again"));
    Tree.hear(s, Tree.find(items, "fire_gristle"));
    assert.equal(s.regard.Fighter, 5, "a kindness counts once");
    s.regard.Fighter = 6;
    assert.ok(offered("fire_name"));
    // Any line can be set up to be played from.
    for (const n of Tree.nodesOf(items)) {
        const t = Tree.start();
        n.when.forEach(c => Tree.arrange(items, t, n.who, c));
        assert.ok(n.when.every(c => Tree.holds(items, t, n.who, c)), n.id);
    }
});

// The words for the rules are written by hand, so they are held against the
// rules themselves.
const rust = file => fs.readFileSync(path.resolve(__dirname, "../../rust/dungeon_core/src", file), "utf8");
function variants(file, name) {
    const source = rust(file), start = source.indexOf("pub enum " + name + " {");
    assert.ok(start > 0, name);
    return source.slice(source.indexOf("{", start) + 1, source.indexOf("\n}", start))
        .replace(/\/\/.*|#\[.*\]/g, "").split(",").map(v => /\w+/.exec(v)?.[0]).filter(Boolean);
}

test("the desk knows every speaker, condition and deed of the rules, and no others", () => {
    const same = (known, file, name) => assert.deepEqual(Object.keys(known).sort(), variants(file, name).sort(), name);
    same(Vocabulary.who, "talk.rs", "Who");
    same(Vocabulary.conditions, "talk.rs", "If");
    same(Vocabulary.deeds, "talk.rs", "Does");
    for (const [name, file] of Object.entries({Stage: "leads.rs", Known: "leads.rs", Background: "background.rs", Elven: "elven.rs",
        Blood: "elven.rs", Steel: "blade.rs", People: "below.rs", Gate: "gate.rs", Clue: "gate.rs", Place: "deep_talk.rs",
        Step: "jobs.rs", Regard: "jobs.rs", Master: "odrun.rs", Skill: "rules.rs", Difficulty: "check.rs"})) same(Vocabulary.lists[name], file, name);
    const items = variants("entity.rs", "ItemKind");
    assert.ok(Object.keys(Vocabulary.lists.ItemKind).every(k => items.includes(k)));
    const regard = /regard: \{([^}]*)\}/.exec(fs.readFileSync(path.resolve(__dirname, "../../data/leads.ron"), "utf8"))[1];
    assert.deepEqual(Object.fromEntries([...regard.matchAll(/(\w+): (\d+)/g)].map(m => [m[1], Number(m[2])])), Vocabulary.regard);
});

test("lines that the rules look up by name cannot be deleted", () => {
    const ids = new Set(Tree.nodesOf(load("leads").tree.items).map(n => n.id));
    const named = new Set();
    for (const file of fs.readdirSync(path.resolve(__dirname, "../../rust/dungeon_core/src")).filter(f => f.endsWith(".rs"))) {
        const source = rust(file).split(/#\[cfg\(test\)\]\s*(?:pub\(crate\) )?mod /)[0];
        for (const m of source.matchAll(/(?:Key::of|has_heard|heard_node|riddle_answered)\(\s*"(\w+)"|\bid [!=]= "(\w+)"/g)) {
            if (ids.has(m[1] ?? m[2])) named.add(m[1] ?? m[2]);
        }
    }
    assert.deepEqual([...named].sort(), [...Vocabulary.fixed].sort());
});

// Keep the single CI entry point, including coverage and save regressions.
require("./books.test.js");
require("./rules.test.js");
require("./trial.test.js");
require("./files.test.js");
