"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const T = require("./tree.js");
const V = require("./vocabulary.js");
const {parse, write} = require("./ron.js");

const source = fs.readFileSync(path.resolve(__dirname, "../../data/text/leads.ron"), "utf8");
const book = () => parse(source, "leads.ron");
const {tree} = book(), {items} = tree;
const node = id => T.find(items, id);

test("every shipped answer can be revised while keeping all IDs, links and rules", () => {
    const b = book();
    b.tree.items = items.map(n => T.isNode(n) ? {...n, answer: n.answer + "!"} : n);
    const again = parse(write(b), b.name).tree;
    const content = t => T.nodesOf(t.items).map(({raw, ...n}) => n);
    assert.deepEqual(content(again), content(b.tree));
    assert.deepEqual(T.problems(again).filter(p => p.stops), []);
});

test("saved IDs stay fixed even in an older undo snapshot", () => {
    for (const n of T.nodesOf(items)) assert.equal(T.canRename(n, tree.first), false, n.id);
    const b = book();
    const draft = T.add(b.tree.items, {parent: "fire_ducks"});
    b.tree.items = T.update(draft.items, draft.id, {ask: "And then?", answer: "Nothing."});
    const saved = parse(write(b), b.name).tree;
    const old = T.find(draft.items, draft.id);
    assert.equal(T.canRename(old, tree.first), true);
    assert.equal(T.canRename(old, saved.first), false);
    assert.equal(T.rename(draft.items, draft.id, "new_id", saved.first), draft.items);
    assert.equal(T.rename(items, "wy_owe", "other"), items);
    assert.notEqual(T.freshId([], "wy_owe"), "wy_owe");
    const cut = T.remove(items, "fire_ducks");
    assert.notEqual(T.add(cut, {parent: "fire", named: "fire_ducks", saved: tree.first}).id, "fire_ducks");
});

test("the price list tracks every deed with a cost or payment in the core", () => {
    const priced = new Set();
    for (const file of ["vergevil", "village", "odrun", "below", "elven", "gate"]) {
        const rust = fs.readFileSync(path.resolve(__dirname, "../../rust/dungeon_core/src/" + file + ".rs"), "utf8");
        for (const match of rust.matchAll(/fn \w+_(?:price|pays)\(&self, does: Does\)[\s\S]*?\n    \}/g)) {
            for (const [, deed] of match[0].matchAll(/Does::(\w+)/g)) priced.add(deed);
        }
    }
    assert.deepEqual(new Set(V.priced), priced);
});

test("only fields the game fills may use a runtime slot", () => {
    const stops = patch => T.problems({...tree, items: T.update(items, "fire_ducks", patch)})
        .filter(p => p.stops).map(p => p.text);
    assert.deepEqual(stops({ask: "Pay {price} silver?", does: "BuyOil"}), []);
    assert.deepEqual(stops({ask: "Take the {thing}?", answer: "{hand} under {field}, {left} left."}), []);
    for (const patch of [{ask: "Pay {price}?"}, {does: "BuyOil", answer: "I need {price} silver."},
        {ask: "Which {hand}?"}, {answer: "At {field}."}, {page: {title: "Notes", text: "{thing}"}}]) {
        assert.match(stops(patch).join(" "), /does not fill in/);
    }
});

test("a failed check records both lines and awards only the failure's regard and page", () => {
    const regard = {Guide: 9}, s = T.start(regard);
    assert.equal(s.regard.Lover, V.regard.Lover);
    const line = node("voice_true");
    const outcome = T.reply(items, s, line, true);
    assert.equal(outcome.journal, null);
    assert.deepEqual([...s.said.keys()], [line.id, line.check.fail]);
    assert.equal(T.offers(items, s, line), false);
    const answer = node("false_caught");
    const amended = T.update(items, answer.id, {page: {title: "A false claim", text: "The cost."}});
    const lie = {...node("false_give"), feels: 1};
    assert.equal(T.reply(amended, s, lie, true).journal, "A false claim");
    assert.equal(s.regard.Guide, 9 + answer.feels);
    assert.equal(regard.Guide, 9);
    assert.equal(T.reply(amended, s, T.find(amended, answer.id)).journal, null);
    assert.equal(s.regard.Guide, 9 + answer.feels);
});

test("a Wyrm with no remaining true answers offers no empty topic", () => {
    const s = T.start(), owed = node("wy_owe");
    const available = () => T.offers(items, s, owed);
    for (const n of T.nodesOf(items).filter(n => n.does === "Right")) T.hear(s, n);
    assert.ok(available());
    for (const id of owed.then.filter(id => id !== "wy_t_hands")) T.hear(s, node(id));
    assert.equal(available(), false);
    s.facts.HandsLeft = true;
    assert.ok(available());
    T.hear(s, node("wy_t_hands"));
    assert.equal(available(), false);
});

test("the bound and held Wyrm satisfies neither WyrmLives nor WyrmGone", () => {
    const s = T.start();
    assert.ok(T.questions(items, "Keepers").some(q => q.name === "WyrmEnd" && q.type === "list"));
    for (const end of Object.keys(V.lists.WyrmEnd)) {
        s.facts.WyrmEnd = end;
        const holds = is => T.holds(items, s, "Keepers", {is});
        assert.equal(holds("WyrmLives"), end === "Alive", end);
        assert.equal(holds("WyrmGone"), ["Slain", "Buried", "Unbound"].includes(end), end);
    }
});

test("the chamberlain accepts the three clues only after the unveiling and evidence of the letter", () => {
    const s = T.start(), who = "Chamberlain";
    const proof = () => T.holds(items, s, who, {is: "Proof"});
    const controls = T.questions(items, who).map(q => q.name);
    for (const clue of Object.keys(V.lists.Clue)) {
        assert.ok(controls.includes("Clue:" + clue));
        assert.ok(T.holds(items, s, who, {is: "KnowsNotWho"}));
        s.facts["Clue:" + clue] = true;
    }
    assert.ok(T.holds(items, s, who, {is: "KnowsWho"}));
    assert.equal(proof(), false);
    s.facts["Holds:GateLetter"] = true;
    assert.equal(proof(), false);
    T.arrange(items, s, who, {is: "Unveiled"});
    assert.ok(T.holds(items, s, who, {is: "After", of: "buyer_unveils"}));
    assert.ok(proof());
    s.facts["Holds:GateLetter"] = false;
    assert.equal(proof(), false);
    T.hear(s, node("threlk_letter"));
    assert.ok(proof());
});
