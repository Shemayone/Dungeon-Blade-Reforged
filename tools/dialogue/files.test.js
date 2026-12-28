"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const D = require("./files.js");
const Q = require("./quests.js");
const B = require("./ron.js");
const R = require("./rules.js");
const T = require("./tree.js");
const V = require("./vocabulary.js");

const source = type => fs.readFileSync(path.resolve(__dirname, "../..", D.path(type)), "utf8");
const loose = type => ({name:D.filename(type), file:new Blob([source(type)])});
const yes = () => true;
function handle(type) {
    return {
        kind:"file", name:D.filename(type), source:source(type), writes:0,
        async getFile() { return new Blob([this.source]); },
        async createWritable() {
            let buffer = "";
            return {
                write: async text => { buffer = text; },
                close: async () => { this.source = buffer; this.writes++; }
            };
        },
    };
}
async function folder(...types) {
    const library = new Map(), disk = new Map();
    const picked = types.map(type => ({name:D.filename(type), handle:handle(type), area:D.rules(type) ? "rules" : "text"}));
    await D.open(library, disk, picked, true, yes);
    const save = (ask = yes) => D.saveFolder([...library.values()].filter(D.dirty), {}, disk, ask,
        (target, saved) => library.set(target.type, saved));
    return {library, disk, save};
}

test("a folder to single-file switch protects dirty books outside the incoming selection", async () => {
    const {library,disk} = await folder("meetings", "cart", "leads", "rules/leads");
    const line = library.get("meetings").groups[0].fields[0];
    line.value += " Extra words.";
    const tree = library.get("leads").tree;
    tree.items = T.update(tree.items, "fire_ducks", {answer:"I won't."});
    library.get("rules/leads").fields[0].value = "2";
    const snapshot = [...disk];
    let question;
    assert.equal(await D.open(library, disk, [loose("cart")], false, q => { question = q; return false; }), null);
    for (const k of ["meetings", "leads", "rules/leads"]) {
        assert.ok(question.includes(D.path(k)));
        assert.ok(D.dirty(library.get(k)));
    }
    assert.ok(!question.includes("cart"));
    assert.deepEqual([...disk], snapshot);
    await D.open(library,disk,[loose("cart")],false,yes);
    assert.deepEqual([...library.keys()], ["cart"]);
    assert.equal(disk.size, 0);
});

test("folder replacement, failed loads and loose-file merges preserve the right drafts", async () => {
    const lib = new Map(), disk = new Map();
    await D.open(lib,disk,[loose("jobs")],false,yes);
    const jobs = lib.get("jobs");
    jobs.fields[0].value += "!";
    const no = () => false;
    await D.open(lib,disk,[loose("rules/jobs")],false,no);
    assert.equal(lib.size,2);
    assert.equal(lib.get("jobs"),jobs);
    assert.equal(await D.open(lib,disk,[loose("cart")],true,no),null);
    assert.equal(await D.open(lib,disk,[loose("jobs")],false,no),null);
    await assert.rejects(D.open(lib,disk,[loose("cart"),loose("cart")],true,yes), /one copy/);
    await assert.rejects(D.open(lib,disk,[{name:"jobs.ron",file:new Blob(["("])}],true,yes));
    assert.deepEqual([...lib.keys()],["jobs","rules/jobs"]);
    assert.equal(lib.get("jobs"),jobs);
});

test("the directory picker distinguishes data and text with the same basename", async () => {
    const paths = ["checkout/data/leads.ron", "checkout/data/text/leads.ron",
        "checkout/build/data/text/leads.ron", "checkout/other/leads.ron"];
    const rows = D.directory(paths.map(webkitRelativePath => ({name:"leads.ron", webkitRelativePath})));
    assert.deepEqual(rows.map(r => r.area), ["rules","text"]);
    for (const [prefix,area] of [["data/text","text"],["data","rules"],["text","text"]]) {
        assert.equal(D.directory([{name:"story.ron", webkitRelativePath:prefix+"/story.ron"}])[0].area,area);
    }
    const dir = (entries, sub = {}) => ({
        entries: async function* () { for (const h of entries) yield [h.name,h]; },
        async getDirectoryHandle(name) {
            if (sub[name]) return sub[name];
            throw Object.assign(Error(), {name:"NotFoundError"});
        },
    });
    const text = dir([handle("leads")]);
    const data = dir([handle("rules/leads")],{text});
    for (const root of [dir([],{data}),data,text]) {
        const picked = await D.folder(root);
        assert.deepEqual(picked.map(r => r.area),root === text ? ["text"] : ["text","rules"]);
    }
});

test("all files are validated before the first write, including a branch on a hidden tab", async () => {
    const {library, disk, save} = await folder("meetings", "leads", "rules/odrun");
    library.get("meetings").fields[0].value += " Changed.";
    const tree = library.get("leads").tree;
    tree.items = T.update(tree.items, "fire_ducks", {answer:""});
    await assert.rejects(save(), /fire_ducks/);
    tree.items = tree.first;
    library.get("rules/odrun").fields[0].value = "-123";
    await assert.rejects(save(), /data\/odrun\.ron/);
    assert.ok([...disk.values()].every(h => h.writes === 0));
    assert.ok(D.dirty(library.get("meetings")));
});

test("a conflict skips only that handle, and saving paired text and rules never swaps them", async () => {
    const {library,disk,save} = await folder("jobs","rules/jobs");
    library.get("jobs").groups[0].fields[0].value = "Title changed";
    library.get("rules/jobs").fields[0].value = "-5";
    const other = disk.get("jobs");
    other.source += " // Someone else's change";
    assert.deepEqual(await save(() => false),["rules/jobs"]);
    assert.equal(other.writes,0);
    assert.ok(D.dirty(library.get("jobs")));
    assert.match(disk.get("rules/jobs").source,/bands: \(-5,/);
    assert.ok(!D.dirty(library.get("rules/jobs")));
    assert.deepEqual(await save(),["jobs"]);
    assert.match(other.source,/title: "Title changed"/);
    assert.equal(disk.get("rules/jobs").writes,1);
});

test("the active file is settled only after a successful close", async () => {
    const {library,disk,save} = await folder("cart","jobs");
    for (const b of library.values()) b.groups[0].fields[0].value += "!";
    disk.get("jobs").createWritable = async () => ({write:async () => {},close:async () => {throw Error("Disk full");}});
    await assert.rejects(save(), /Saved data\/text\/cart\.ron.*jobs\.ron.*Disk full/);
    assert.equal(D.dirty(library.get("cart")),false);
    assert.equal(D.dirty(library.get("jobs")),true);
});

test("every quest setting has a section and each quest deed has a route to its branch", async () => {
    const lib = new Map();
    await D.open(lib, new Map(), [...B.books, ...R.books.map(k => "rules/"+k)].map(loose), false, yes);
    const quests = Q.list(lib), tree = lib.get("leads").tree;
    const sections = quests.flatMap(q => q.sections);
    for (const k of R.books) {
        const b = lib.get("rules/"+k);
        assert.deepEqual(new Set(sections.filter(s => s.book === b).map(s => s.group)), new Set(b.groups));
    }
    for (const d of Object.keys(V.deeds)) assert.ok(quests.some(q => q.key === Q.questForDeed(d)), d);
    const linked = quests.flatMap(q => Q.links(tree, q.key));
    for (const n of T.nodesOf(tree.items).filter(n => n.does)) assert.ok(linked.includes(n), n.id);
    for (const key of ["vergevil","elven","blade","below","gate","odrun","Glove","Hand","Water","Ham","Corm","Hallams"]) {
        const quest = quests.find(q => q.key === key);
        assert.ok(quest.sections.some(s => D.rules(s.book.type)), key);
        assert.ok(quest.sections.some(s => !D.rules(s.book.type)), key);
        assert.ok(Q.links(tree,key).length, key);
    }
});

test("each of the six buyer errands groups its journal, handover and rules", async () => {
    const lib = new Map();
    await D.open(lib, new Map(), [loose("story"), loose("rules/story")], false, yes);
    const quests = Q.list(lib);
    const {root} = B.readRon(source("rules/story"), "story.ron", "rules/story");
    for (const beat of root.beats.filter(b => b.errand)) {
        const index = beat.errand.of[0] - 1;
        const q = quests.find(q => q.key === "errand" + index);
        assert.ok(q.sections.some(s => s.group.id === beat.journal.of[0]));
        assert.ok(q.sections.some(s => s.group.key === "patron/errands/" + index));
        assert.ok(q.sections.some(s => s.group.key === "errands/" + index));
    }
    assert.equal(quests.filter(q => q.key.startsWith("errand")).length, root.errands.length);
});
