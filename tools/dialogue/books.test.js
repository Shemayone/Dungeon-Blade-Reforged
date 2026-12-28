"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const {books, parse, write, termsOf, inspect} = require("./ron.js");

const data = path.resolve(__dirname, "../../data");
const texts = path.join(data, "text");
const load = type => parse(fs.readFileSync(path.join(texts, type + ".ron"), "utf8"), type + ".ron");
const terms = termsOf(load("names"));
const editable = book => book.groups.flatMap(g => g.fields);
const at = (book, key) => {
    const field = editable(book).find(f => f.path.join("/") === key);
    assert.ok(field, book.name + " should offer " + key);
    return field;
};

test("the desk covers the whole text directory, with a precise edit in every file", () => {
    const files = fs.readdirSync(texts).filter(name => name.endsWith(".ron"));
    assert.deepEqual(books.map(type => type + ".ron").sort(), files.sort());
    for (const type of books) {
        const b = load(type);
        const shown = editable(b);
        assert.equal(shown.length, b.fields.filter(f => !f.readonly).length, b.name);
        assert.ok(shown.every(f => !f.readonly && f.label), b.name);
        assert.equal(new Set(shown).size, shown.length, b.name);
        const field = shown[0];
        if (type === "names") field.value += " Town";
        else field.value += ' "Edited" \\ Æ';
        const saved = write(b, terms);
        assert.equal(saved, b.source.slice(0, field.start) + JSON.stringify(field.value) +
            b.source.slice(field.end), b.name);
        assert.equal(at(parse(saved, b.name), field.path.join("/")).value, field.value);
    }
});

test("choosing a same-named rules file never exposes its strings as prose", () => {
    for (const type of books) {
        const file = type + ".ron";
        const source = path.join(data, file);
        if (fs.existsSync(source)) assert.throws(() => parse(fs.readFileSync(source, "utf8"), file), file);
    }
});

test("village map characters, camp activities and tomb answers stay intact", () => {
    const village = load("village");
    const lower = at(village, "fittings/s"), upper = at(village, "fittings/S");
    assert.notEqual(lower.label, upper.label);
    lower.value = "A field of stubble.";
    assert.equal(write(village, terms), village.source.replace(lower.text, JSON.stringify(lower.value)));
    const camp = load("camp_life");
    at(camp, "doing/Carry(Sack)").value = "carrying a sack";
    assert.match(write(camp, terms), /Carry\(Sack\): "carrying a sack"/);
    const tomb = load("tombs");
    at(tomb, "mothers_ear/riddles/0/says").value = "Which thing has teeth?";
    assert.match(write(tomb, terms), /"Which thing has teeth\?", answer: Key/);
    assert.throws(() => parse("(doing:{Carry(Sack):\"one\", Carry(Sack):\"two\"})", "camp_life.ron"), /Duplicate/);
});

test("technical references and controls are absent from forms and protected on write", () => {
    for (const [type, keys] of [
        ["items", ["items/0/id"]],
        ["story", ["entries/0/id", "patron/dialogue/exchanges/StandFirm/success/id"]],
        ["hints", ["keys/0/0/rows/0/0"]],
        ["tutorial", ["lessons/Basics/controls/0/0"]],
        ["codex", ["contents/0/1/0", "states/0/see", "articles/0/id", "articles/0/group"]],
    ]) {
        const b = load(type);
        if (type === "codex") {
            for (const key of ["table", "see_also"]) {
                keys.push(b.fields.find(f => f.path.includes(key)).path.join("/"));
            }
        }
        for (const key of keys) {
            const field = b.fields.find(f => f.path.join("/") === key);
            assert.ok(field && !editable(b).includes(field), key);
            field.value = "different";
            assert.throws(() => write(b, terms), /fixed/, key);
            field.value = field.original;
        }
    }
});

test("article labels can change while their destinations and number stay fixed", () => {
    for (const type of ["codex", "potions"]) {
        const b = load(type);
        const f = editable(b).find(f => f.value.includes("[[") && f.value.includes("|"));
        const id = /\[\[(\w+)\|/.exec(f.value)[1];
        f.value = f.original.replace(/\|[^|\]]+\]\]/, "|other words]]");
        assert.ok(write(b, terms).includes("|other words]]"));
        for (const bad of [f.original.replace(id, "missing_page"), f.original + " [[" + id + "]]",
            f.original.replace(/\|[^|\]]+\]\]/, "|  ]]"), f.original + " [unknown_name]"]) {
            f.value = bad;
            assert.ok(inspect(b, f, terms), bad);
        }
    }
});

test("a conditional status keeps its opening test, slots and words", () => {
    const b = load("status");
    const f = at(b, "rows/light_wound/effects/0");
    f.value = "{?penalty}Attacks take {penalty}.";
    assert.ok(write(b, terms).includes(f.value));
    for (const bad of ["{penalty}", "Attacks {?penalty}{penalty}", "{?other}{penalty}", "{?penalty}A loss."]) {
        f.value = bad;
        assert.ok(inspect(b, f, terms), bad);
    }
});

test("names can be revised without changing keys or separating the Wyrm's name from its pieces", () => {
    const b = load("names");
    const guide = at(b, "terms/guide");
    guide.value = "[guide]";
    assert.throws(() => write(b), /reference/);
    for (const bad of ['"a"', "name\\", "a\nb"]) {
        guide.value = bad;
        assert.throws(() => write(b), /single line/);
    }
    guide.value = "Edgith";
    assert.equal(termsOf(b).get("guide"), "Edgith");
    const first = at(b, "wyrm_name_parts/0");
    first.value = "Far";
    assert.throws(() => write(b), /four pieces/);
    const full = at(b, "terms/wyrm_true_name");
    full.value = full.original.replace(first.original, first.value);
    assert.equal(termsOf(parse(write(b), b.name)).get("guide"), guide.value);
});

test("village leads, Odrun and field deals expose their actual text with the original slots", () => {
    const jobs = load("jobs");
    for (const job of ["Glove", "Hand", "Water", "Ham", "Corm", "Hallams"]) {
        const group = jobs.groups.find(g => g.key === "jobs/" + job);
        assert.ok(group.fields.includes(at(jobs, group.key + "/steps/Asked")));
    }
    at(load("odrun"), "steps/Home");
    for (const [type, key] of [["field_talk", "work"], ["territory", "warning"], ["compact", "deal"],
        ["crews", "depart"], ["procession", "depart"], ["wanderers", "deeper/probe"]]) {
        const b = load(type);
        const f = at(b, key);
        f.value = f.original.replace(/\{\w+\}/, "");
        assert.throws(() => write(b, terms), /slots/, type);
    }
});
