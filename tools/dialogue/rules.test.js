"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Rules = require("./rules.js");
const file = name => fs.readFileSync(path.resolve(__dirname, "../..", name), "utf8");
const load = key => Rules.parse(file("data/" + key + ".ron"), key + ".ron");
const at = (book, key) => book.fields.find(f => f.path.join("/") === key);

test("quest settings and the words in namesake files stay separate", () => {
    for (const key of Rules.books) {
        const name = key + " (1).ron";
        const source = file("data/" + key + ".ron");
        const text = "// " + source.slice(0, 20).replace(/\r?\n/g, " ") + "\n" + file("data/text/" + key + ".ron");
        assert.ok(Rules.isRules(source, name), key);
        assert.equal(Rules.isRules(text, name), false, key);
        assert.throws(() => Rules.parse(text, name), /rules file/);
        const book = Rules.parse(source, name);
        assert.equal(book.type, "rules/" + key);
        assert.equal(Rules.write(book), source);
        assert.equal(Rules.changed(book), false);
        assert.deepEqual(new Set(book.groups.flatMap(g => g.fields)), new Set(book.fields));
        assert.ok(book.groups.every(g => g.label && g.fields.every(f => f.label)));
    }
});

test("changing quest rules writes only the selected tokens, including in tuples and nested conditions", () => {
    for (const [key, edits] of Object.entries({
        leads: {"regard/Fighter":"8", "vergevil/salve":"21", "elven/pays/2":"75", "blade/alone":"Hard",
            "below/wants":"4", "gate/cast":"Severe", "deep_talk/pressed":"-3"},
        jobs: {"ends/Corm/ill":"-4", "teaches/Ham":"Lore", "news/Hand/most":"2"},
        story: {"beats/1/when/0/0/0":"140", "errands/1/count":"2", "errands/1/scroll/0":"BloodMend",
            "errands/3/teaches/0":"BloodRite", "audience/silver":"12500", doom_days:"13"},
        odrun: {raise:"102", "sword/material":"Iron"},
        voices: {"reactions/Kind/2":"-2"}, threads: {first:"4"}, depths: {"ways/roof_turns":"80"},
        keepers: {most_sealed:"4", most_letters:"2"}, field_talk: {reward:"BoneComb"},
        compact: {share:"45"}, territory: {bargain:"Easy"},
    })) {
        const original = "\uFEFF// A test\r\n" + load(key).source.replace(/\r?\n/g, "\r\n");
        const book = Rules.parse(original, key + ".ron");
        for (const [path, value] of Object.entries(edits)) at(book, path).value = value;
        assert.ok(Rules.changed(book));
        const saved = Rules.write(book);
        const reopened = Rules.parse(saved, book.name);
        for (const [path, value] of Object.entries(edits)) assert.equal(at(reopened, path).value, value);
        let expected = original;
        for (const f of book.fields.slice().reverse()) {
            assert.equal(original.slice(f.start, f.end), f.original);
            expected = expected.slice(0, f.start) + f.value + expected.slice(f.end);
        }
        assert.equal(saved, expected);
    }
});

test("the quest form protects references and rejects invalid quantities and enum values", () => {
    const story = load("story");
    for (const path of ["beats/0/id", "beats/1/errand/0", "beats/1/journal/0", "errands/0/wants/0"]) {
        assert.equal(at(story, path), undefined);
    }
    assert.equal(at(load("depths"), "districts/0/roster/0/0"), undefined);
    for (const bad of ["", "0", "1.5", "1e2", " 30", "2, spread_days:1", "1\n", "-0", "4294967296"]) {
        at(story, "copy_turns").value = bad;
        assert.throws(() => Rules.write(story), /whole number/);
    }
    for (const [path, value] of [["dialogue_checks/StandFirm","Impossible"],
        ["errands/1/scroll/0","RedSight"], ["errands/2/teaches/0","CorpseLight"]]) {
        const book = load("story");
        at(book, path).value = value;
        assert.throws(() => Rules.write(book), /listed values/);
    }
});

test("each numeric setting has enforced limits and the village jobs carry their own deadlines and rewards", () => {
    for (const key of Rules.books) {
        const book = load(key);
        for (const f of book.fields.filter(f => !f.options)) {
            assert.ok(Number.isInteger(f.min) && Number.isInteger(f.max), f.label);
            for (const n of [f.min - 1, f.max + 1, 4294967296]) {
                f.value = String(n);
                assert.match(Rules.inspect(book, f), /whole number/, f.label);
            }
            f.value = f.original;
        }
    }
    const jobs = load("jobs");
    for (const [field, job] of Object.entries({candles:"Corm", leaves:"Corm", grateful:"Water", barley:"Hand"})) {
        assert.ok(jobs.groups.find(g => g.key === job).fields.includes(at(jobs, field)));
    }
});

test("the quest form checks related values before saving a book", () => {
    for (const [key, path, bad] of [
        ["leads", "buyer/tones/1", "10"], ["leads", "elven/tiers/1", "1"],
        ["leads", "most_open", "0"], ["leads", "below/wants", "255"], ["leads", "blade/heats/0", "256"],
        ["leads", "blade/chatter_noise", "65535"], ["leads", "gate/rider/1", "65535"],
        ["jobs", "bands/2", "2"], ["jobs", "quiet", "0"], ["leads", "regard/Lover", "11"],
        ["threads", "first", "6"], ["keepers", "most_letters", "4"],
        ["compact", "won", "30"], ["compact", "extra_work", "40"],
        ["territory", "most_silver", "4"], ["depths", "wyrm/heard_at/2", "79"],
        ["field_talk", "reward", "Sword"], ["story", "errands/1/count", "0"],
    ]) {
        const book = load(key), field = at(book, path);
        field.value = bad;
        assert.ok(Rules.inspect(book, field), path);
        assert.throws(() => Rules.write(book));
    }
    const book = load("leads");
    for (const f of book.fields.filter(f => f.path[1] === "kinds")) f.value = "0";
    assert.throws(() => Rules.write(book), /blood type/);
});

test("quest reward lists match the game's rite, material and loot definitions", () => {
    const story = load("story"), master = load("odrun");
    const source = name => file("rust/dungeon_core/src/" + name + ".rs");
    const rites = source("rite");
    const list = name => [...rites.split("pub const " + name + ":")[1].split("];")[0].matchAll(/Self::(\w+)/g)].map(m => m[1]);
    assert.deepEqual(at(story, "errands/1/scroll/0").options, [...list("ALL"), ...list("LATER")]);
    assert.deepEqual(at(story, "errands/2/teaches/0").options, list("HERS"));
    for (const name of ["Material","Condition"]) {
        const body = source("entity").split("pub enum " + name + " {")[1].split("}")[0];
        const values = [...body.matchAll(/^\s*(\w+),/gm)].map(m => m[1]);
        assert.deepEqual(at(master, "sword/" + name.toLowerCase()).options, values);
    }
    const items = file("data/items.ron");
    for (const item of at(load("field_talk"), "reward").options) {
        assert.match(items, new RegExp("id: " + item + ", .*category: Loot,"));
    }
});
