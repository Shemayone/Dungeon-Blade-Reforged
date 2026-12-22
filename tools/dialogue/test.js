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

test("the talk of the leads shows its words and speakers and hides its links", () => {
    const b = load("leads");
    const talk = b.groups.filter(g => g.key.startsWith("talk/"));
    assert.ok(talk.length > 20);
    assert.ok(talk.every(g => g.who));
    const parts = new Set(talk.flatMap(g => g.fields.map(f => f.path[2])));
    assert.deepEqual([...parts].sort(), ["answer", "ask", "page"]);
    const node = talk[0].fields.find(f => f.path[2] === "answer");
    node.value = "Ask [lover].";
    const saved = write(b, names);
    assert.equal(saved, b.source.slice(0, node.start) + '"Ask [lover]."' + b.source.slice(node.end));
});
