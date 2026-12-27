"use strict";
const $ = selector => document.querySelector(selector);
const {parse, write, inspect, kind, books, termsOf, changed: dirty} = DialogueBook;
const meetingLabels = {line:"Opening line", reply:"Player’s question", follow:"Speaker’s answer"};
const portraits = ["fence", "smith", "outfitter", "keeper", "diggers", "bonesetter", "witch",
    "hiring", "keepers", "collector", "goldsmith", "varashi", "radnar", "vergevil", "speaking_blade",
    "chamberlain", "maelis", "wyrm", "odrun"];
const art = "../../godot/art/";
const library = new Map();
const disk = new Map(); // Handles of files that Save can write to.
let book, group, activeField, names;
const changed = f => f.value !== f.original;
const unsaved = () => [...library.values()].some(dirty);

function node(tag, text, className = "") {
    const el = document.createElement(tag);
    el.textContent = text;
    el.className = className;
    return el;
}

function status(message, error = false) {
    $("#status").textContent = message;
    $("#status").classList.toggle("error", error);
}

function speaker(g) {
    if (book.type === "cart") {
        if (g.key === "pages/Crossing") return "cairn_wren";
        if (g.key === "pages/Pack" || g.key === "pages/Below") return "cairn_noll";
        return "radnar";
    }
    if (book.type === "tutorial") return "radnar";
    if (book.type === "varashi") return "varashi";
    if (book.type === "story" && g.key.startsWith("patron/")) return "patron";
    return g.label.toLowerCase();
}

function face(g) {
    const key = speaker(g);
    if (key === "cairn_wren") return art + "player/ranger_portrait.png";
    if (key === "cairn_noll") return art + "player/gravedigger_portrait.png";
    if (g.key === "outer_guard" || g.key === "inner_guard") return art + "player/knight_portrait.png";
    if (portraits.includes(key)) return art + "portraits/" + key + ".png";
    if (key === "patron" || key === "ysveth") return art + "portraits/ysveth_veiled.png";
    if (["hesk", "bronze", "lost"].includes(key)) {
        return art + "portraits/whisperer" + (key === "hesk" ? "" : "_" + key) + ".png";
    }
    const job = ["thief","ranger","knight","barbarian","warrior","gravedigger","mage","sorcerer"]
        .includes(key) ? key : "wanderer";
    return art + "player/" + job + "_portrait.png";
}

function resolve(text) {
    return text.replace(/\[(\w+)\]/g, (original, key) => names?.get(key) ?? original);
}

function speakerName(g) {
    const key = speaker(g);
    if (key === "cairn_wren" || key === "cairn_noll") return resolve("[" + key + "]");
    if (g.key === "outer_guard" || g.key === "inner_guard") {
        const guard = library.get("conversations")?.groups.find(row => row.key === g.key);
        const name = guard?.fields.find(f => f.path.at(-1) === "name")?.value;
        if (name) return resolve(name);
    }
    const camp = library.get("camp")?.groups.find(row => row.label.toLowerCase() === key);
    const label = camp?.fields.find(f => f.path.at(-1) === "name")?.value;
    if (label) return resolve(label);
    if (key === "radnar") return names?.get("guide") ?? "Radnar";
    if (key === "varashi") return names?.get("fighter") ?? "Varashi";
    if (key === "speaking_blade") return names?.get("guide") ?? "Radnar";
    if (key === "vergevil") return names?.get("lover") ?? "Vergevil";
    return g.label;
}

function preview() {
    const display = speakerName(group);
    $("#name").textContent = display;
    const box = $("#preview");
    box.replaceChildren();
    const meeting = book.type === "meetings";
    const cart = book.type === "cart" && group.key.startsWith("pages/");
    for (const f of meeting || cart ? group.fields : [activeField]) {
        let value = resolve(f.value);
        if (meeting || cart) value = value.replaceAll("{looter}", () => $("#looter").value);
        if (meeting) value = value.replaceAll("{name}", () => display).replaceAll("{fee}", "10");
        if (cart && f.path[2] === "tip") value = value.replace(/\{(\w+)\}/g, "$1");
        box.append(node("small", meeting ? meetingLabels[f.path[1]] : f.label),
            node("p", value, f.reply ? "reply" : ""));
    }
}

function tokens() {
    const meeting = book.type === "meetings";
    const looter = meeting || book.type === "cart" && group.fields.some(f => f.original.includes("{looter}"));
    $("#looter").hidden = $("label[for=looter]").hidden = !looter;
    const slots = meeting ? ["{name}", "{looter}"] : [...new Set(activeField.original.match(/\{\w+\}/g))];
    if (meeting && group.key === "radnar") slots.push("{fee}");
    $("#slots").replaceChildren();
    for (const slot of slots) {
        const button = node("button", slot);
        button.onclick = () => insert(slot);
        $("#slots").append(button);
    }
    $("#terms").hidden = !names;
    $("#tip").textContent = names ? "Names use names.ron. Values in braces are filled during play."
        : "Open the text folder to preview names and check their spelling.";
}

function insert(value) {
    const input = activeField.input;
    input.setRangeText(value, input.selectionStart, input.selectionEnd, "end");
    input.focus();
    input.dispatchEvent(new Event("input"));
}

function refresh() {
    const meeting = book.type === "meetings";
    for (const f of group.fields) {
        const problem = inspect(book, f, names);
        const length = Array.from(f.value).length;
        const max = meeting ? (f.reply ? 70 : 400) :
            book.type === "cart" ? {speech:250, tip:94, replies:64}[f.path[2]] : 0;
        f.note.textContent = problem || (max && length > max ? "Long for the dialogue window. Try a shorter line." : "");
        f.note.classList.toggle("error", !!problem);
        f.input.setAttribute("aria-invalid", String(!!problem));
        f.count.textContent = length + (max ? " / " + max : " characters");
        f.undo.disabled = !changed(f);
    }
    let errors = 0;
    for (const g of book.groups) {
        const bad = g.fields.some(f => inspect(book, f, names));
        errors += Number(bad);
        g.button.classList.toggle("error", bad);
        g.flag.textContent = bad ? "!" : g.fields.some(changed) ? "◆" : "";
    }
    for (const choice of $("#book").options) {
        const b = library.get(choice.value);
        choice.textContent = b.name + (dirty(b) ? " *" : "");
    }
    const edits = book.fields.filter(changed).length;
    $("#save").disabled = !!errors || !canSave();
    status(errors ? "Check the sections marked ! before saving." :
        edits ? book.name + "  ·  " + edits + " unsaved edit" + (edits === 1 ? "" : "s") :
        book.name + "  ·  No unsaved changes in this file", !!errors);
    preview();
}

function selectGroup(g) {
    group = g;
    activeField = g.fields[0];
    for (const row of book.groups) row.button.setAttribute("aria-current", String(row === g));
    const meeting = book.type === "meetings";
    $("#section").textContent = meeting ? "First meeting" : book.name;
    $("#heading").textContent = meeting ? speakerName(g) : g.label;
    $("#portrait").src = face(g);
    $("#fields").replaceChildren();
    g.fields.forEach((f,i) => {
        const bar = node("div", "", "bar");
        const label = node("label", meeting ? meetingLabels[f.path[1]] : f.label);
        const input = f.input = document.createElement("textarea");
        input.value = f.value;
        input.rows = meeting ? (f.path[1] === "reply" ? 2 : Math.min(8, Math.max(4, Math.ceil(f.value.length / 60) + 1))) : Math.min(7, Math.ceil(f.value.length / 45) + 1);
        label.htmlFor = input.id = "field-" + i;
        f.count = node("span", "", "count");
        f.undo = node("button", "Revert");
        f.note = node("div", "", "note");
        f.note.id = "note-" + i;
        input.setAttribute("aria-describedby", f.note.id);
        bar.append(label);
        if (f.to) {
            const link = node("button", "→ " + f.to);
            link.onclick = () => selectGroup(book.groups.find(row => row.key === "pages/" + f.to));
            bar.append(link);
        }
        bar.append(f.count, f.undo);
        input.onfocus = () => {activeField = f; tokens(); preview();};
        input.oninput = () => {f.value = input.value; refresh();};
        f.undo.onclick = () => {input.value = f.value = f.original; input.focus(); refresh();};
        $("#fields").append(bar, input, f.note);
    });
    tokens();
    refresh();
    window.scrollTo(0, 0);
    $(".reader").scrollTop = 0;
}

function search() {
    const q = $("#search").value.toLowerCase().trim();
    for (const g of book.groups) {
        g.button.hidden = ![g.label, g.key, speakerName(g), ...g.fields.map(f => f.value)]
            .some(s => s.toLowerCase().includes(q));
    }
}

function selectBook() {
    book = library.get($("#book").value);
    $("#search").value = "";
    $("nav").replaceChildren();
    for (const g of book.groups) {
        const button = g.button = node("button", "");
        if (book.type === "meetings") {
            const img = document.createElement("img");
            img.src = face(g);
            img.alt = "";
            button.append(img);
        }
        g.flag = node("span", "");
        button.append(document.createTextNode(g.label), g.flag);
        button.onclick = () => selectGroup(g);
        $("nav").append(button);
    }
    $("aside").scrollTop = 0;
    selectGroup(book.groups[0]);
}

const talk = () => library.get("leads")?.tree;
const targets = () => disk.size ? [...library.values()].filter(dirty) : [view === "branches" ? library.get("leads") : book].filter(Boolean);
const canSave = () => targets().length > 0;
let view = "lines";

function show(next) {
    view = next;
    $("#welcome").hidden = true;
    $("#views").hidden = !talk();
    $("#branches").hidden = view !== "branches";
    $("main").hidden = view !== "lines";
    for (const v of ["branches", "lines"]) $("#view-" + v).setAttribute("aria-selected", String(v === view));
    if (view === "branches") Branches.open(talk(), context(), branchStatus);
    else refresh();
}

// What the branches need from the other files.
function context() {
    const under = (type, first, last) => new Map((library.get(type)?.fields ?? [])
        .filter(f => f.path[0] === first && (!last || f.path.at(-1) === last)).map(f => [f.path[1], f.value]));
    const leads = library.get("leads").fields;
    const beats = under("story", "beats");
    const camp = library.get("camp")?.groups.map(g => [g.label.toLowerCase(), g.fields.find(f => f.path.at(-1) === "name")?.value]) ?? [];
    return {
        terms: names, beats: beats.size ? beats : undefined, people: new Map(camp.filter(([, name]) => name)),
        greetings: new Map(leads.filter(f => f.path[0] === "greetings").map(f => [f.path.slice(1).join("/"), f.value])),
        back: leads.find(f => f.path[0] === "back")?.value, leave: leads.find(f => f.path[0] === "leave")?.value,
    };
}

function branchStatus(message, error) {
    if (view !== "branches") return;
    const stops = Branches.stops(talk());
    $("#save").disabled = !!stops || !canSave();
    if (message) return status(message, error);
    status(stops ? stops + (stops === 1 ? " problem keeps" : " problems keep") + " this from being saved, because the game would refuse the file. Click the problem count to see them." :
        dirty(library.get("leads")) ? "Unsaved changes." : disk.size ? "No unsaved changes. Save writes into the folder you opened." : "No unsaved changes.", !!stops);
}

// `picked`: [{name, file, handle}]. Without a handle Save asks where.
async function openFiles(picked) {
    try {
        const selected = picked.filter(f => /\.ron$/i.test(f.name) &&
            (books.includes(kind(f.name)) || kind(f.name) === "names"));
        if (!selected.length) throw Error("Choose a dialogue file or the game’s data/text folder.");
        const incoming = new Map(), handles = new Map();
        for (const {name, file, handle} of selected) {
            const next = parse(await read(file), name);
            if (incoming.has(next.type)) throw Error("Choose only one copy of " + next.type + ".ron.");
            incoming.set(next.type, next);
            if (handle) handles.set(next.type, handle);
        }
        const replacements = [...incoming.keys()].filter(k => library.has(k) && dirty(library.get(k)));
        if (replacements.length && !confirm("Discard unsaved edits to " + replacements.join(", ") + "?")) return;
        if (incoming.has("names")) {
            names = termsOf(incoming.get("names"));
            incoming.delete("names");
            $("#terms").replaceChildren(new Option("Insert a name…", ""));
            for (const [k,v] of names) $("#terms").append(new Option(v + "  [" + k + "]", "[" + k + "]"));
        }
        // A folder replaces what was open, so that Save has one meaning.
        if (handles.size || disk.size) { library.clear(); disk.clear(); }
        for (const [k,b] of incoming) library.set(k, b);
        for (const [k,h] of handles) disk.set(k, h);
        if (!library.size) return status("Names loaded. Now choose a dialogue file.");
        $("#save").textContent = disk.size ? "Save" : "Save as…";
        const keys = books.filter(k => library.has(k));
        $("#book").replaceChildren(...keys.map(k => new Option(library.get(k).name, k)));
        $("#book").value = keys.find(k => incoming.has(k)) ?? book.type;
        selectBook();
        show(talk() && (incoming.has("leads") || view === "branches") ? "branches" : "lines");
    } catch (e) {
        status(e.message, true);
    }
}

const read = async file => new TextDecoder("utf-8", {fatal:true, ignoreBOM:true}).decode(await file.arrayBuffer());

async function openFolder() {
    if (!window.showDirectoryPicker) return $("#directory").click();
    try {
        let folder = await window.showDirectoryPicker({id:"dungeon-blade-text", mode:"readwrite"});
        // The checkout, its data folder and data/text will all do.
        for (const inner of ["data", "text"]) {
            folder = await folder.getDirectoryHandle(inner).catch(() => folder);
        }
        const picked = [];
        for await (const [name, handle] of folder.entries()) {
            const type = kind(name);
            if (handle.kind === "file" && name === type + ".ron" && (books.includes(type) || type === "names")) {
                picked.push({name, handle, file: await handle.getFile()});
            }
        }
        await openFiles(picked);
    } catch (e) {
        if (e.name !== "AbortError") status("Could not open the folder. " + e.message, true);
    }
}

// Puts what was saved in the place of what was open.
function settle(target, saved) {
    // A writer could have continued editing while a slow disk flushed.
    if (library.get(target.type) !== target || write(target, names) !== saved.source) return false;
    library.set(target.type, saved);
    if (target.type === "leads" && saved.tree) Branches.saved(saved.tree);
    if (book === target) {
        const oldKey = group.key;
        selectBook();
        selectGroup(book.groups.find(g => g.key === oldKey));
    }
    return true;
}

const live = ["meetings", "leads"]; // A debug game reads these when it starts.
const advice = types => types.every(t => live.includes(t)) ? " Start the debug game again to hear it." : " Run build.bat to build the game with the new lines.";

async function saveFolder() {
    const done = [];
    for (const target of targets()) {
        const source = write(target, names), handle = disk.get(target.type);
        const saved = parse(source, target.name);
        if (await read(await handle.getFile()) !== target.source &&
            !confirm(target.name + " was changed by something else since you opened it. Write over that?")) continue;
        const stream = await handle.createWritable();
        await stream.write(source);
        await stream.close();
        settle(target, saved);
        done.push(target.type);
    }
    if (view === "lines") refresh();
    else branchStatus();
    if (done.length) status("Saved " + done.map(t => t + ".ron").join(", ") + "." + advice(done));
}

let saving = false;
async function save() {
    if (saving || !library.size || $("#save").disabled) return;
    saving = true;
    try {
        if (disk.size) return await saveFolder();
        const [target] = targets();
        const source = write(target, names);
        const saved = parse(source, target.name);
        const data = new Blob([source], {type:"text/plain;charset=utf-8"});
        const filename = target.type + ".ron";
        if (!window.showSaveFilePicker) {
            const link = document.createElement("a");
            link.href = URL.createObjectURL(data);
            link.download = filename;
            link.click();
            setTimeout(() => URL.revokeObjectURL(link.href), 60000);
            // The browser may cancel a download without notifying the page.
            return status("Download requested. Copy " + filename + " from Downloads into data/text. Edits stay marked until you reopen the copy.");
        }
        const handle = await window.showSaveFilePicker({suggestedName:filename,
            types:[{description:"Game dialogue", accept:{"text/plain":[".ron"]}}]});
        const stream = await handle.createWritable();
        await stream.write(data);
        await stream.close();
        if (settle(target, saved)) status("Saved " + handle.name + "." + advice([target.type]));
    } catch (e) {
        if (e.name !== "AbortError") status("Could not save. " + e.message, true);
    } finally {
        saving = false;
    }
}

$("#terms").onchange = e => {
    if (e.target.value) insert(e.target.value);
    e.target.value = "";
};
$("#looter").oninput = preview;
$("#search").oninput = search;
$("#book").onchange = selectBook;
$("#save").onclick = save;
$("#view-branches").onclick = () => show("branches");
$("#view-lines").onclick = () => show("lines");
$("#folder").onclick = $("#start").onclick = openFolder;
$("#open").onclick = $("#browse").onclick = () => $("#files").click();
for (const picker of ["#directory", "#files"]) {
    $(picker).onchange = e => {
        openFiles([...e.target.files].map(file => ({name: file.name, file})));
        e.target.value = "";
    };
}
window.ondragover = e => e.preventDefault();
window.ondrop = e => {
    e.preventDefault();
    openFiles([...e.dataTransfer.files].map(file => ({name: file.name, file})));
};
window.onbeforeunload = e => {
    if (unsaved()) {
        e.preventDefault();
        e.returnValue = true;
    }
};
window.onkeydown = e => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        document.activeElement?.blur?.();
        setTimeout(save);
    }
};
