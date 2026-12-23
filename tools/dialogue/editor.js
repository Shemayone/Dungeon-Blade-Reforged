"use strict";
const $ = selector => document.querySelector(selector);
const {parse, write, inspect, kind, books, termsOf} = DialogueBook;
const meetingLabels = {line:"Opening line", reply:"Player’s question", follow:"Speaker’s answer"};
const portraits = ["fence", "smith", "outfitter", "keeper", "diggers", "bonesetter", "witch",
    "hiring", "keepers", "collector", "goldsmith", "varashi", "radnar", "vergevil", "speaking_blade",
    "chamberlain", "maelis", "wyrm"];
const talkers = {Fighter:"varashi", Lover:"vergevil", Diggers:"diggers", Witch:"witch", Sorceress:"patron",
    Guide:"radnar", Smith:"smith", Blade:"speaking_blade",
    Chamberlain:"chamberlain", Keepers:"keepers", Doorkeeper:"keepers", Wyrm:"wyrm", Maelis:"maelis"};
const art = "../../godot/art/";
const library = new Map();
let book, group, activeField, names;
const changed = f => f.value !== f.original;
const dirty = b => b.fields.some(changed);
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
    if (g.who) return talkers[g.who] ?? g.who.toLowerCase();
    if (book.type === "tutorial") return "radnar";
    if (book.type === "varashi") return "varashi";
    if (book.type === "story" && g.key.startsWith("patron/")) return "patron";
    return g.label.toLowerCase();
}

function face(g) {
    const key = speaker(g);
    if (g.key === "outer_guard" || g.key === "inner_guard") return art + "player/knight_portrait.png";
    if (portraits.includes(key)) return art + "portraits/" + key + ".png";
    if (key === "patron") return art + "portraits/ysveth_veiled.png";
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
    for (const f of meeting || group.who ? group.fields : [activeField]) {
        const reply = meeting ? f.path[1] === "reply" : f.path[2] === "ask" && !!group.who;
        let value = resolve(f.value);
        if (meeting) {
            value = value.replaceAll("{looter}", () => $("#looter").value)
                .replaceAll("{name}", () => display).replaceAll("{fee}", "10");
        }
        box.append(node("small", meeting ? meetingLabels[f.path[1]] : f.label),
            node("p", value, reply ? "reply" : ""));
    }
}

function tokens() {
    const meeting = book.type === "meetings";
    $("#looter").hidden = $("label[for=looter]").hidden = !meeting;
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
        const max = meeting ? (f.path[1] === "reply" ? 70 : 156) : 0;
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
    $("#save").disabled = !!errors;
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
        input.rows = meeting ? (f.path[1] === "reply" ? 2 : 4) : Math.min(7, Math.ceil(f.value.length / 45) + 1);
        label.htmlFor = input.id = "field-" + i;
        f.count = node("span", "", "count");
        f.undo = node("button", "Revert");
        f.note = node("div", "", "note");
        f.note.id = "note-" + i;
        input.setAttribute("aria-describedby", f.note.id);
        bar.append(label, f.count, f.undo);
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
    $("#welcome").hidden = true;
    $("main").hidden = false;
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

async function openFiles(files) {
    try {
        const selected = [...files].filter(f => /\.ron$/i.test(f.name) &&
            (books.includes(kind(f.name)) || kind(f.name) === "names"));
        if (!selected.length) throw Error("Choose a dialogue file or the game’s data/text folder.");
        const incoming = new Map();
        for (const file of selected) {
            const source = new TextDecoder("utf-8", {fatal:true, ignoreBOM:true}).decode(await file.arrayBuffer());
            const next = parse(source, file.name);
            if (incoming.has(next.type)) throw Error("Choose only one copy of " + next.type + ".ron.");
            incoming.set(next.type, next);
        }
        const replacements = [...incoming.keys()].filter(k => library.has(k) && dirty(library.get(k)));
        if (replacements.length && !confirm("Discard unsaved edits to " + replacements.join(", ") + "?")) return;
        if (incoming.has("names")) {
            names = termsOf(incoming.get("names"));
            incoming.delete("names");
            $("#terms").replaceChildren(new Option("Insert a name…", ""));
            for (const [k,v] of names) $("#terms").append(new Option(v + "  [" + k + "]", "[" + k + "]"));
        }
        for (const [k,b] of incoming) library.set(k, b);
        if (!library.size) return status("Names loaded. Now choose a dialogue file.");
        const keys = books.filter(k => library.has(k));
        $("#book").replaceChildren(...keys.map(k => new Option(library.get(k).name, k)));
        $("#book").value = keys.find(k => incoming.has(k)) ?? book.type;
        selectBook();
    } catch (e) {
        status(e.message, true);
    }
}

async function save() {
    if (!book || $("#save").disabled) return;
    const target = book;
    try {
        const source = write(target, names);
        const saved = parse(source, target.name);
        const data = new Blob([source], {type:"text/plain;charset=utf-8"});
        const filename = target.type + ".ron";
        let message;
        if (window.showSaveFilePicker) {
            const handle = await window.showSaveFilePicker({suggestedName:filename,
                types:[{description:"Game dialogue", accept:{"text/plain":[".ron"]}}]});
            const stream = await handle.createWritable();
            await stream.write(data);
            await stream.close();
            message = "Saved " + handle.name + ".";
        } else {
            const link = document.createElement("a");
            link.href = URL.createObjectURL(data);
            link.download = filename;
            link.click();
            setTimeout(() => URL.revokeObjectURL(link.href), 60000);
            // The browser may cancel a download without notifying the page.
            status("Download requested. Copy " + filename + " from Downloads into data/text. Edits stay marked until you reopen the copy.");
            return;
        }
        // A writer could have continued editing while a slow disk flushed.
        if (library.get(target.type) !== target || target.fields.some((f,i) => f.value !== saved.fields[i].value)) return;
        library.set(target.type, saved);
        if (book === target) {
            const oldKey = group.key;
            selectBook();
            selectGroup(book.groups.find(g => g.key === oldKey));
            status(message + (target.type === "meetings" ?
                " Restart the debug game to read data/text/meetings.ron. Rebuild for exports." :
                " Rebuild the game to use the new lines."));
        }
    } catch (e) {
        if (e.name !== "AbortError") status("Could not save. " + e.message, true);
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
for (const [button, picker] of [["#folder","#directory"], ["#open","#files"], ["#start","#directory"], ["#browse","#files"]]) {
    $(button).onclick = () => $(picker).click();
    $(picker).onchange = e => {openFiles(e.target.files); e.target.value = "";};
}
window.ondragover = e => e.preventDefault();
window.ondrop = e => {e.preventDefault(); openFiles(e.dataTransfer.files);};
window.onbeforeunload = e => {
    if (unsaved()) {
        e.preventDefault();
        e.returnValue = true;
    }
};
window.onkeydown = e => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        save();
    }
};
