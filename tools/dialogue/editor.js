"use strict";
const $ = selector => document.querySelector(selector);
const {books, termsOf} = DialogueBook;
const {dirty, rules, codec, path: filePath} = DeskFiles;
const meetingLabels = {line:"Opening line", reply:"Player’s question", follow:"Speaker’s answer"};
const portraits = ["fence", "smith", "outfitter", "keeper", "diggers", "bonesetter", "witch",
    "hiring", "keepers", "collector", "goldsmith", "varashi", "radnar", "vergevil", "speaking_blade",
    "chamberlain", "maelis", "wyrm", "odrun"];
const art = "../../godot/art/";
const library = new Map();
const disk = new Map(); // Handles of files that Save can write to.
let book, group, activeField, names;
let view, opening = false, saving = false;
let sections = [], lastText, lastQuest;
const talk = () => library.get("leads")?.tree;
const edits = () => [...library.values()].filter(dirty);
const current = () => view === "branches" ? library.get("leads") : book;
const targets = () => disk.size ? edits() : [current()];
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
    const rule = rules(book.type);
    const display = rule ? activeField.label : view === "quests" ? $("#quest").selectedOptions[0].text : speakerName(group);
    $("#preview-title").textContent = rule ? "Quest setting" : "Preview";
    $(".reader .face").hidden = !["meetings","cart","varashi","tutorial","camp","conversations","temperaments"].includes(book.type);
    $("#tokens").hidden = rule || book.type === "names";
    $("#name").textContent = display;
    const box = $("#preview");
    box.replaceChildren();
    if (rule) {
        box.append(node("small", "Saved value"), node("p", activeField.original),
            node("small", "Current value"), node("p", activeField.value));
        return;
    }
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
    const slots = [...new Set(activeField.original.match(/\{[^{}]+\}/g))];
    if (meeting) for (const token of ["{name}", "{looter}"]) if (!slots.includes(token)) slots.push(token);
    if (meeting && group.key === "radnar" && !slots.includes("{fee}")) slots.push("{fee}");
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

function updateNames() {
    names = library.has("names") ? termsOf(library.get("names")) : undefined;
    $("#terms").replaceChildren(new Option("Insert a name…", ""));
    if (names) {
        for (const [k,v] of names) $("#terms").append(new Option(v + "  [" + k + "]", "[" + k + "]"));
    }
}

function updateStatus(problem, message) {
    const changedFiles = edits();
    $("#save").disabled = !!problem || (disk.size > 0 && !changedFiles.length);
    const count = changedFiles.length;
    const label = count ? count + " unsaved file" + (count === 1 ? "" : "s") : "No unsaved changes";
    $("#save").title = changedFiles.map(b => filePath(b.type)).join("\n");
    status(problem || message || (filePath(current().type) + "  ·  " + label +
        (disk.size || !count ? "" : "  ·  Save as exports the active file only.")), !!problem);
}

function refresh() {
    const meeting = book.type === "meetings";
    const rule = rules(book.type);
    const format = codec(book.type);
    for (const f of group.fields) {
        const problem = format.inspect(book, f, names);
        const length = Array.from(f.value).length;
        const max = meeting ? (f.reply ? 70 : 400) :
            book.type === "cart" ? {speech:250, tip:94, replies:64}[f.path[2]] : 0;
        f.note.textContent = problem || (rule ? f.hint ?? "" :
            max && length > max ? "Long for the dialogue window. Try a shorter line." : "");
        f.note.classList.toggle("error", !!problem);
        f.input.setAttribute("aria-invalid", String(!!problem));
        f.count.textContent = rule ? (f.options ? "" : f.min + " to " + f.max) :
            length + (max ? " / " + max : " characters");
        f.undo.disabled = !changed(f);
    }
    let errors = 0;
    for (const {book:b,group:g,button,flag} of sections) {
        const bad = g.fields.some(f => codec(b.type).inspect(b, f, names));
        errors += Number(bad);
        button.classList.toggle("error", bad);
        flag.textContent = bad ? "!" : g.fields.some(changed) ? "◆" : "";
    }
    for (const choice of $("#book").options) {
        const b = library.get(choice.value);
        choice.textContent = b.name + (dirty(b) ? " *" : "");
    }
    updateStatus(errors && "Check the sections marked ! before saving.");
    preview();
}

function selectGroup(g, focus) {
    const row = sections.find(s => s.group === g);
    book = row.book;
    group = g;
    activeField = focus ?? g.fields[0];
    if (view === "lines") lastText = {type:book.type, key:g.key};
    else lastQuest = {key:$("#quest").value, type:book.type, section:g.key};
    for (const s of sections) s.button.setAttribute("aria-current", String(s === row));
    const meeting = book.type === "meetings", rule = rules(book.type);
    const title = g.fields.find(f => f.path.at(-1) === "title");
    $("#section").textContent = filePath(book.type);
    $("#heading").textContent = meeting ? speakerName(g) : view === "quests" && title ? resolve(title.value) : g.label;
    $("#portrait").src = face(g);
    $("#fields").replaceChildren();
    g.fields.forEach((f,i) => {
        const bar = node("div", "", "bar");
        const label = node("label", meeting ? meetingLabels[f.path[1]] : f.label);
        const input = f.input = document.createElement(!rule ? "textarea" : f.options ? "select" : "input");
        if (!rule) input.rows = Math.min(8, Math.max(meeting && !f.reply ? 4 : 2, Math.ceil(f.value.length / 50) + 1));
        else if (f.options) for (const option of f.options) input.append(new Option(option, option));
        else Object.assign(input, {type:"number", min:f.min, max:f.max, step:1});
        input.value = f.value;
        label.htmlFor = input.id = "field-" + i;
        f.count = node("span", "", "count");
        f.undo = node("button", "Revert");
        f.note = node("div", "", "note");
        f.note.id = "note-" + i;
        input.setAttribute("aria-describedby", f.note.id);
        bar.append(label);
        if (f.to) {
            const link = node("button", "→ " + f.to);
            link.onclick = () => selectGroup(book.groups.find(next => next.key === "pages/" + f.to));
            bar.append(link);
        }
        bar.append(f.count, f.undo);
        input.onfocus = () => {activeField = f; tokens(); preview();};
        input.oninput = () => {
            f.value = input.value;
            if (book.type === "names") updateNames();
            refresh();
        };
        f.undo.onclick = () => {input.value = f.original; input.focus(); input.oninput();};
        $("#fields").append(bar, input, f.note);
    });
    tokens();
    refresh();
    $(".reader").scrollTop = 0;
    window.scrollTo(0, 0);
    if (focus) {
        focus.input.focus({preventScroll:true});
        focus.input.scrollIntoView({block:"center"});
    }
}

function navigation(rows, selected, focus) {
    sections = rows;
    const nav = $("nav");
    nav.replaceChildren();
    let previous;
    for (const s of rows) {
        const {book:b,group:g} = s;
        if (view === "quests" && previous !== b) {
            nav.append(node("small", filePath(b.type)));
            previous = b;
        }
        const button = s.button = node("button", "");
        if (b.type === "meetings") {
            const img = document.createElement("img");
            img.src = face(g);
            img.alt = "";
            button.append(img);
        }
        s.flag = node("span", "");
        let label = g.label;
        if (view === "quests") {
            if (g.fields.some(f => ["steps", "stages"].includes(f.path.at(-2)))) label = "Journal stages";
            if (b.type === "story" && g.key.startsWith("patron/errands/")) label = "Offer and handover";
            if (b.type === "story" && g.id) label = g.fields.find(f => f.path.at(-1) === "title")?.value ?? label;
            if (b.type === "rules/jobs" && g.key !== "news" && g.key !== "general") label = "Outcomes and rewards";
        }
        button.append(document.createTextNode(label), s.flag);
        button.onclick = () => selectGroup(g);
        nav.append(button);
    }
    $("main aside").scrollTop = 0;
    selectGroup(selected ?? rows[0].group, focus);
}

// Search the actual editable values, including expanded names. The map has
// its own search, but this one also leads to individual branching lines.
function search() {
    const q = $("#search").value.toLowerCase().trim();
    const results = $("#results");
    results.replaceChildren();
    results.hidden = !q;
    $("nav").hidden = !!q;
    if (!q) return;
    let hits = 0;
    const match = s => s.toLowerCase().includes(q);
    function hit(location, text, click) {
        if (++hits > 80) return;
        const b = node("button", "");
        const start = Math.max(0, text.toLowerCase().indexOf(q) - 25);
        b.append(node("small", location), (start ? "…" : "") + text.slice(start, start + 92));
        b.onclick = click;
        results.append(b);
    }
    for (const b of library.values()) {
        if (rules(b.type)) continue;
        for (const g of b.groups) {
            const section = b.name + " · " + g.label;
            for (const f of g.fields) {
                if (match(section) || match(f.path.join("/")) || match(f.value) || match(resolve(f.value))) {
                    hit(section, resolve(f.value), () => selectBook(b.type, g.key, f));
                }
            }
        }
        if (b.tree) for (const n of DialogueTree.nodesOf(b.tree.items)) {
            const words = [n.id, n.ask, n.answer, n.page?.title, n.page?.text].join(" ");
            if (match(words) || match(resolve(words))) hit("Branches · " + n.who, resolve(words), () => jump(n.id));
        }
    }
    results.prepend(node("p", hits > 80 ? "First 80 of " + hits + " results" : hits + (hits === 1 ? " result" : " results")));
}

function selectBook(type, key, focus) {
    book = library.get(type);
    $("#book").value = type;
    $("#search").value = "";
    search();
    navigation(book.groups.map(group => ({book,group})), book.groups.find(g => g.key === key), focus);
}

function jump(id) {
    show("branches");
    Branches.focusLine(id);
}

function selectQuest(key, previous) {
    const quests = QuestIndex.list(library);
    const quest = quests.find(q => q.key === key) ?? quests[0];
    $("#quest").replaceChildren(...quests.map(q => new Option(resolve(q.title), q.key)));
    $("#quest").value = quest.key;
    const linked = QuestIndex.links(talk(), quest.key);
    $("#connections").hidden = !linked.length;
    $("#links").replaceChildren(...linked.map(n => {
        const b = node("button", "");
        const speaker = Vocabulary.who[n.who];
        b.append(node("small", names?.get(speaker?.term) ?? speaker?.name ?? n.who),
            resolve(n.ask || n.answer).slice(0, 90));
        b.onclick = () => jump(n.id);
        return b;
    }));
    const rows = quest.sections;
    const selected = rows.find(s => s.book.type === previous?.type && s.group.key === previous.section);
    navigation(rows, selected?.group);
}

function show(next) {
    view = next;
    $("#welcome").hidden = true;
    $("#views").hidden = false;
    $("#view-branches").hidden = !talk();
    $("#view-lines").hidden = !$("#book").options.length;
    $("#view-quests").hidden = !QuestIndex.list(library).length;
    $("#branches").hidden = view !== "branches";
    $("main").hidden = view === "branches";
    $("#text-menu").hidden = view !== "lines";
    $("#quest-menu").hidden = view !== "quests";
    $("#connections").hidden = true;
    $("#rules-help").hidden = view !== "quests" || [...library.keys()].some(rules);
    for (const v of ["branches", "lines", "quests"]) $("#view-" + v).setAttribute("aria-selected", String(v === view));
    if (view === "branches") Branches.open(talk(), context(), branchStatus);
    else if (view === "quests") selectQuest(lastQuest?.key, lastQuest);
    else selectBook(lastText?.type ?? $("#book").value, lastText?.key);
}

// What the branches need from the other files.
function context() {
    const under = (type, first, last) => new Map((library.get(type)?.fields ?? [])
        .filter(f => f.path[0] === first && (!last || f.path.at(-1) === last)).map(f => [f.path[1], f.value]));
    const leads = library.get("leads")?.fields ?? [];
    const beats = under("story", "beats");
    const camp = library.get("camp")?.groups.map(g => [g.label.toLowerCase(), g.fields.find(f => f.path.at(-1) === "name")?.value]) ?? [];
    const regard = under("rules/leads", "regard");
    return {
        regard: regard.size ? Object.fromEntries([...regard].map(([key,v]) => [key, Number(v)])) : undefined,
        terms: names, beats: beats.size ? beats : undefined, people: new Map(camp.filter(([, name]) => name)),
        greetings: new Map(leads.filter(f => f.path[0] === "greetings").map(f => [f.path.slice(1).join("/"), f.value])),
        back: leads.find(f => f.path[0] === "back")?.value, leave: leads.find(f => f.path[0] === "leave")?.value,
    };
}

function branchStatus(message, error) {
    if (view !== "branches") return;
    const stops = Branches.stops(talk());
    updateStatus(error ? message : stops && "Resolve the marked branch problems before saving.", message);
}

async function openFiles(picked, replace = false) {
    if (saving || opening) return;
    opening = true;
    const previous = $("#status").textContent;
    status("Opening files…");
    try {
        const incoming = await DeskFiles.open(library, disk, picked, replace, message => confirm(message));
        if (!incoming) return status(previous);
        updateNames();
        $("#save").textContent = disk.size ? "Save" : "Save as…";
        const keys = books.filter(k => library.has(k)).sort();
        $("#book").replaceChildren(...keys.map(k => new Option(library.get(k).name, k)));
        const first = books.find(k => incoming.has(k));
        lastText = {type:first ?? keys[0]};
        lastQuest = null;
        if (!first) {
            const quest = QuestIndex.list(library).find(q => q.sections.some(s => incoming.has(s.book.type)));
            const rule = quest.sections.find(s => incoming.has(s.book.type));
            lastQuest = {key:quest.key, type:rule.book.type, section:rule.group.key};
        }
        show(talk() && incoming.has("leads") ? "branches" : first ? "lines" : "quests");
    } catch (e) {
        status(e.message, true);
    } finally { opening = false; }
}

async function openFolder() {
    if (!window.showDirectoryPicker) return $("#directory").click();
    try {
        const root = await window.showDirectoryPicker({id:"dungeon-blade-text", mode:"readwrite"});
        await openFiles(await DeskFiles.folder(root), true);
    } catch (e) {
        if (e.name !== "AbortError") status("Could not open the folder. " + e.message, true);
    }
}

// Save takes a snapshot first. Never replace a newer draft if the author
// kept typing while the file picker or disk was busy.
function settle(target, saved) {
    if (library.get(target.type) !== target) return;
    try {
        if (codec(target.type).write(target, names) !== saved.source) return;
    } catch { return; } // A newer edit is incomplete.
    library.set(target.type, saved);
    if (target.tree) Branches.saved(saved.tree);
}

const live = ["meetings", "leads", "story", "rules/story"];
const advice = types => types.every(t => live.includes(t)) ? " Restart the debug game to try it." : " Run build.bat to try it in the game.";

async function save() {
    if (saving || opening || !view || $("#save").disabled) return;
    saving = true;
    const saved = [];
    let message, error;
    const commit = (target, copy) => { settle(target, copy); saved.push(target.type); };
    try {
        if (disk.size) {
            await DeskFiles.saveFolder(targets(), context(), disk, m => confirm(m), commit);
            if (!saved.length) message = "No files written. Your changes are still open.";
        } else {
            const target = current();
            const copy = DeskFiles.prepare(target, context());
            const filename = DeskFiles.filename(target.type);
            if (!window.showSaveFilePicker) {
                const link = document.createElement("a");
                link.href = URL.createObjectURL(new Blob([copy.source], {type:"text/plain;charset=utf-8"}));
                link.download = filename;
                link.click();
                setTimeout(() => URL.revokeObjectURL(link.href), 60000);
                return status("Download requested. Put the file in " + filePath(target.type) + ". Edits stay marked until you reopen the copy.");
            }
            const handle = await window.showSaveFilePicker({suggestedName:filename,
                types:[{description:"Game data", accept:{"text/plain":[".ron"]}}]});
            await DeskFiles.writeFile(handle, copy.source);
            commit(target, copy);
            message = "Saved " + handle.name + " for " + filePath(target.type) + "." + advice(saved);
        }
    } catch (e) {
        if (e.name !== "AbortError") error = e.message;
    } finally {
        saving = false;
        if (saved.length) {
            const y = window.scrollY, nav = $("main aside").scrollTop;
            if (view !== "branches") show(view);
            else branchStatus();
            window.scrollTo(0, y);
            $("main aside").scrollTop = nav;
            message ??= "Saved " + saved.map(filePath).join(", ") + "." + advice(saved);
            if (unsaved()) message += " Some edits remain unsaved.";
        }
        if (error || message) status(error ?? message, !!error);
    }
}

$("#terms").onchange = e => {
    if (e.target.value) insert(e.target.value);
    e.target.value = "";
};
$("#looter").oninput = preview;
$("#search").oninput = search;
$("#book").onchange = e => selectBook(e.target.value);
$("#quest").onchange = e => selectQuest(e.target.value);
$("#view-quests").onclick = () => show("quests");
$("#save").onclick = save;
$("#view-branches").onclick = () => show("branches");
$("#view-lines").onclick = () => show("lines");
$("#folder").onclick = $("#start").onclick = openFolder;
$("#open").onclick = $("#browse").onclick = () => $("#files").click();
for (const picker of ["#directory", "#files"]) {
    $(picker).onchange = e => {
        const files = [...e.target.files];
        if (picker === "#directory") openFiles(DeskFiles.directory(files), true);
        else openFiles(files.map(file => ({name:file.name, file})));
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
