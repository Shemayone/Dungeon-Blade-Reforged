// The Branches page: a map of one conversation, the line that is chosen on
// it, and a trial of the talk. What a change means is in tree.js.
"use strict";
const Branches = (() => {
    const T = DialogueTree, V = Vocabulary;
    const $ = selector => document.querySelector(selector);
    const card = {width: 264, height: 124, across: 350, down: 142, edge: 24};

    let tree, words = {}, tell = () => {};
    let who, topic, chosen, scale = 1, hold = "";
    let past = [], future = [];
    const automatic = new Set(); // New lines that are still named after their words.

    function el(tag, props = {}, ...children) {
        const {data, ...rest} = props;
        const e = Object.assign(document.createElement(tag), rest);
        Object.assign(e.dataset, data);
        e.append(...children.filter(c => c !== null && c !== undefined && c !== false));
        return e;
    }
    const button = (text, onclick, props = {}) => el("button", {type: "button", textContent: text, onclick, ...props});

    const items = () => tree.items;
    const node = id => T.find(items(), id);
    const mine = () => T.nodesOf(items()).filter(n => n.who === who);
    const roots = () => mine().filter(n => n.root);
    const addLine = options => T.add(items(), {...options, saved: tree.first});
    const issues = () => T.problems(tree, words);

    function fill(text) {
        return text.replace(/\[(\w+)\]/g, (all, key) => words.terms?.get(key) ?? all)
            .replace(/\{(\w+)\}/g, (all, slot) => Object.hasOwn(V.slots, slot) ? V.slots[slot] : all);
    }
    const heading = n => fill(n.ask) || (T.nodesOf(items()).some(o => o.check?.fail === n.id) ? "(the check fails)" : "(nothing written yet)");
    const short = (text, most) => text.length > most ? text.slice(0, most - 1).trimEnd() + "…" : text;

    function person(k) {
        const p = V.who[k] ?? {name: k};
        const name = p.term && words.terms?.get(p.term) || p.person && words.people?.get(p.person) || p.name;
        return fill(name).replace(/^./, c => c.toUpperCase()) + (p.note && name !== p.name ? ", " + p.note : "");
    }
    const face = k => "../../godot/art/portraits/" + (V.who[k]?.face ?? "diggers") + ".png";

    // ---- changes ---------------------------------------------------------------

    // Typing in one box is one step back, however many letters it was.
    function commit(next, step = "") {
        if (next === items()) return;
        if (!step || step !== hold) past.push({items: items(), who, topic, chosen});
        if (past.length > 300) past.shift();
        hold = step;
        future = [];
        tree.items = next;
    }
    function change(next) { commit(next); draw(); }
    const patch = (id, p) => change(T.update(items(), id, p));

    function back(from, to) {
        const was = from.pop();
        if (!was) return;
        to.push({items: items(), who, topic, chosen});
        hold = "";
        tree.items = was.items;
        ({who, topic, chosen} = was);
        draw();
    }

    function reply(parent) {
        const made = addLine({parent});
        commit(made.items);
        born(made.id);
    }
    function born(id) {
        automatic.add(id);
        chosen = id;
        show("edit");
        draw();
        reveal(id);
        $("#edit textarea")?.focus();
    }

    // A line that no save has heard of yet takes its name from its words.
    function christen(id) {
        const n = node(id);
        if (!T.canRename(n, tree.first) || !automatic.has(id) || !n.ask.trim()) return;
        const parent = T.nodesOf(items()).find(o => T.leads(o).includes(id));
        const start = parent ? T.prefix(parent.id) : who.toLowerCase();
        const wish = start + "_" + n.ask.replace(/[[\]{}'’]/g, "").split(/\s+/).slice(0, 4).join("_");
        const name = T.freshId(items().filter(o => o.id !== id), wish, tree.first);
        if (name === id) return;
        tree.items = T.rename(items(), id, name, tree.first); // Part of the typing, not a step of its own.
        automatic.delete(id);
        automatic.add(name);
        if (chosen === id) chosen = name;
        if (topic === id) topic = name;
        return name;
    }

    // ---- the list of people ----------------------------------------------------

    function drawPeople() {
        const box = $("#people"), q = $("#find").value.trim().toLowerCase();
        box.replaceChildren();
        const bad = issues();
        if (q) {
            const hits = T.nodesOf(items()).filter(n => [n.id, n.ask, n.answer, n.page?.title ?? "", n.page?.text ?? ""]
                .some(s => fill(s).toLowerCase().includes(q)));
            box.append(el("p", {className: "count", textContent: hits.length + (hits.length === 1 ? " line" : " lines")}));
            for (const n of hits.slice(0, 80)) {
                box.append(button("", () => jump(n.id), {className: "hit"}));
                box.lastChild.append(el("small", {textContent: person(n.who)}), short(heading(n), 80));
            }
            return;
        }
        for (const k of Object.keys(V.who)) {
            const lines = T.nodesOf(items()).filter(n => n.who === k);
            const stops = bad.some(p => p.who === k && p.stops);
            const row = button("", () => { who = k; topic = null; chosen = null; restart(); draw(); fit(); }, {className: "person"});
            row.setAttribute("aria-current", String(k === who));
            row.append(el("img", {src: face(k), alt: ""}), el("span", {textContent: person(k)}),
                el("i", {textContent: stops ? "!" : lines.some(T.edited) ? "◆" : lines.length, className: stops ? "error" : ""}));
            box.append(row);
            if (k !== who) continue;
            const list = el("div", {className: "topics"});
            const entry = (id, text) => {
                const b = button(text, () => { topic = id; chosen = id; draw(); fit(); });
                b.setAttribute("aria-current", String(topic === id));
                list.append(b);
            };
            entry(null, "Everything");
            for (const r of roots()) entry(r.id, short(heading(r), 60));
            list.append(button("+ New topic", () => {
                const made = addLine({who});
                commit(made.items);
                topic = made.id;
                born(made.id);
            }, {className: "new"}));
            box.append(list);
        }
    }

    function jump(id) {
        const n = node(id);
        if (!n) return;
        if (n.who !== who) { who = n.who; restart(); topic = null; }
        if (topic && !T.layout(items(), [topic]).cards.some(c => c.id === id)) topic = null;
        chosen = id;
        show("edit");
        draw();
        reveal(id);
    }

    // Called after opening Branches from a quest.
    function focusLine(id) {
        if (!tree || !id || !node(id)) return false;
        $("#find").value = "";
        jump(id);
        $('#people .person[aria-current="true"]')?.scrollIntoView({block: "nearest"});
        return true;
    }

    // ---- the map ---------------------------------------------------------------

    function badges(n) {
        const out = [];
        if (n.when.length || n.needs) out.push(["if", "Offered only when: " + [...n.when.map(phrase), ...(n.needs ? [n.needs.skill + " " + n.needs.least + " or better"] : [])].join("; ")]);
        if (n.check) out.push(["check", n.check.skill + ", " + n.check.difficulty]);
        if (n.does) out.push(["effect", V.deeds[n.does]?.[0] ?? n.does]);
        if (n.page) out.push(["journal", "Leaves a page: " + n.page.title]);
        if (n.feels) out.push([(n.feels > 0 ? "+" : "−") + Math.abs(n.feels), "Changes the speaker’s regard"]);
        return out.map(([text, title]) => el("b", {textContent: text, title, data: {kind: text.replace(/[+−]\d+/, "regard")}}));
    }

    const svg = (tag, attributes) => {
        const e = document.createElementNS("http://www.w3.org/2000/svg", tag);
        for (const [k, v] of Object.entries(attributes)) e.setAttribute(k, v);
        return e;
    };
    const curve = (x1, y1, x2, y2) => {
        const bend = x2 > x1 ? Math.max(40, (x2 - x1) / 2) : 90;
        return `M${x1},${y1} C${x1 + bend},${y1} ${x2 - bend},${y2} ${x2},${y2}`;
    };

    function drawMap() {
        const starts = topic ? [topic] : roots().map(n => n.id);
        const whole = T.layout(items(), starts);
        // Whatever nothing leads to stays in sight, under the rest.
        const seen = T.reached(items());
        const lost = mine().filter(n => !seen.has(n.id));
        const loose = T.layout(items(), lost.filter(n => !lost.some(o => o !== n && T.leads(o).includes(n.id))).concat(lost).map(n => n.id));
        const shown = new Set(whole.cards.map(c => c.id));
        const rows = whole.rows + (whole.rows ? .4 : 0);
        const cards = [...whole.cards, ...loose.cards.filter(c => !shown.has(c.id)).map(c => ({...c, row: c.row + rows, lost: true}))];
        const at = new Map(cards.map(c => [c.id, {x: card.edge + c.col * card.across, y: card.edge + c.row * card.down}]));
        const width = Math.max(...[...at.values()].map(p => p.x), 0) + card.width + 80;
        const height = Math.max(...[...at.values()].map(p => p.y), 0) + card.height + card.edge;

        const lines = svg("svg", {width, height});
        const edges = [...whole.edges, ...loose.edges.filter(e => !shown.has(e.from)).map(e => ({...e, cross: e.cross || shown.has(e.to)}))];
        const order = e => e.from === chosen || e.to === chosen ? 1 : 0;
        for (const e of edges.sort((a, b) => order(a) - order(b))) {
            const a = at.get(e.from), b = at.get(e.to);
            const kind = [e.cross ? "cross" : "", e.fail ? "fail" : "", e.from === chosen ? "out" : e.to === chosen ? "in" : ""];
            lines.append(svg("path", {class: kind.join(" "), d: curve(a.x + card.width, a.y + card.height / 2, b.x, b.y + card.height / 2)}));
        }
        const drag = svg("path", {class: "drag", d: ""});
        lines.append(drag);

        const bad = issues();
        const sheet = $("#sheet");
        sheet.replaceChildren(lines);
        for (const c of cards) {
            const n = node(c.id), p = at.get(c.id);
            const wrong = bad.filter(b => b.id === n.id);
            const box = el("div", {className: "card", tabIndex: 0, data: {id: n.id}});
            box.setAttribute("role", "button");
            box.setAttribute("aria-current", String(n.id === chosen));
            box.classList.toggle("root", n.root);
            box.classList.toggle("error", wrong.some(b => b.stops));
            box.classList.toggle("edited", T.edited(n));
            box.classList.toggle("lost", !!c.lost);
            if (wrong.length) box.title = wrong.map(b => b.text).join("\n");
            box.style.left = p.x + "px";
            box.style.top = p.y + "px";
            box.append(el("strong", {textContent: heading(n)}), el("p", {textContent: fill(n.answer)}), el("div", {className: "badges"}, ...badges(n)));
            const plus = button("+", null, {className: "plus", title: "Drag to another line to link it, or click for a new reply"});
            plus.setAttribute("aria-label", "New reply to this line");
            plus.onpointerdown = e => pull(e, n.id, p, drag);
            plus.onclick = e => { e.stopPropagation(); if (!e.detail) reply(n.id); }; // From the keyboard.
            box.append(plus);
            box.onclick = () => { if (chosen !== n.id) { chosen = n.id; } show("edit"); draw(); };
            box.onkeydown = e => { if (e.target === box && ["Enter", " "].includes(e.key)) { e.preventDefault(); box.click(); } };
            sheet.append(box);
        }
        sheet.dataset.width = width;
        sheet.dataset.height = height;
        zoom(scale);
    }

    function pull(e, from, p, line) {
        e.preventDefault();
        e.stopPropagation();
        const origin = $("#sheet").getBoundingClientRect(), begun = [e.clientX, e.clientY];
        const over = e => document.elementFromPoint(e.clientX, e.clientY)?.closest?.(".card");
        const mark = target => document.querySelectorAll(".card.target").forEach(c => c.classList.toggle("target", c === target));
        const move = e => {
            const box = $("#sheet").getBoundingClientRect();
            line.setAttribute("d", curve(p.x + card.width, p.y + card.height / 2, (e.clientX - box.left) / scale, (e.clientY - box.top) / scale));
            const target = over(e);
            mark(target);
            if (target && target.dataset.id !== from) target.classList.add("target");
        };
        const stop = () => {
            window.removeEventListener("pointermove", move);
            window.removeEventListener("pointerup", drop);
            window.removeEventListener("pointercancel", stop);
            line.setAttribute("d", "");
            mark(null);
        };
        const drop = e => {
            stop();
            const far = Math.hypot(e.clientX - begun[0], e.clientY - begun[1]) > 6;
            const target = over(e)?.dataset.id;
            if (!far) reply(from);
            else if (target && target !== from) { chosen = from; change(T.link(items(), from, target)); }
        };
        window.addEventListener("pointermove", move);
        window.addEventListener("pointerup", drop);
        window.addEventListener("pointercancel", stop);
    }

    function zoom(to) {
        scale = Math.min(1.4, Math.max(.2, to));
        const sheet = $("#sheet");
        sheet.style.transform = "scale(" + scale + ")";
        // Scaling does not change the room it takes, so the margin does.
        sheet.style.width = sheet.dataset.width + "px";
        sheet.style.height = sheet.dataset.height + "px";
        sheet.style.marginRight = sheet.dataset.width * (scale - 1) + "px";
        sheet.style.marginBottom = sheet.dataset.height * (scale - 1) + "px";
        $("#zoom").textContent = Math.round(scale * 100) + "%";
    }
    function fit() {
        const map = $("#map"), {width, height} = $("#sheet").dataset;
        // Small enough to see it all, but never too small to read.
        zoom(Math.min(1, Math.max(.75, Math.min(map.clientWidth / width, map.clientHeight / height))));
        map.scrollTo(0, 0);
        if (topic) reveal(topic, 0);
    }
    // Puts a line in the middle of the map, or at its left edge.
    function reveal(id, across = .5) {
        const box = [...document.querySelectorAll(".card")].find(c => c.dataset.id === id), map = $("#map");
        if (!box) return;
        map.scrollTo((box.offsetLeft + card.width / 2) * scale - map.clientWidth * across,
            (box.offsetTop + card.height / 2) * scale - map.clientHeight / 2);
        if (!across) map.scrollLeft = 0;
    }

    // ---- conditions in words ---------------------------------------------------

    const quoted = id => { const n = node(id); return n ? "“" + short(heading(n), 44) + "”" : id ? "“" + id + "” (missing)" : "…"; };
    function phrase(c) {
        const kind = V.conditions[c.is];
        if (!kind) return c.is;
        if (c.is === "Any") return "one of (" + c.of.map(phrase).join(", or ") + ")";
        if (!kind.takes) return kind.label;
        const names = V.lists[kind.of];
        const of = kind.takes === "many" ? c.of.map(x => names[x] ?? x).join(" or ") :
            kind.takes === "one" ? names[c.of] ?? c.of : ["node", "riddle"].includes(kind.takes) ? quoted(c.of) : c.of;
        return kind.label + ": " + of;
    }

    // ---- the chosen line -------------------------------------------------------

    function choose(title, list) {
        return new Promise(done => {
            const box = $("#picker"), input = box.querySelector("input"), choices = box.querySelector(".choices");
            box.querySelector("h3").textContent = title;
            input.value = "";
            let picked = null;
            const show = () => {
                const q = input.value.trim().toLowerCase();
                choices.replaceChildren(...list.filter(n => [n.id, fill(n.ask), fill(n.answer)].some(s => s.toLowerCase().includes(q)))
                    .map(n => {
                        const b = button("", () => { picked = n.id; box.close(); });
                        b.append(el("strong", {textContent: heading(n)}), el("span", {textContent: short(fill(n.answer), 120)}));
                        return b;
                    }));
                if (!choices.children.length) choices.append(el("p", {textContent: "No line to choose."}));
            };
            input.oninput = show;
            box.querySelector(".cancel").onclick = () => box.close();
            box.onclose = () => done(picked);
            show();
            box.showModal();
        });
    }

    function select(options, value, onchange, label) {
        const s = el("select", {onchange: () => onchange(s.value)});
        s.setAttribute("aria-label", label);
        for (const [v, text] of options) s.append(new Option(text, v));
        if (value !== undefined && ![...s.options].some(o => o.value === String(value))) s.append(new Option(value, value));
        s.value = value ?? "";
        return s;
    }
    const entries = list => Object.entries(V.lists[list]);
    function number(value, min, max, onchange, label) {
        const i = el("input", {type: "number", min, max, value, onchange: () => {
            const n = Math.min(max, Math.max(min, Math.round(Number(i.value)) || 0));
            onchange(n);
        }});
        i.setAttribute("aria-label", label);
        return i;
    }
    function tick(text, checked, onchange, props = {}) {
        const box = el("input", {type: "checkbox", checked, onchange: () => onchange(box.checked), ...props});
        return el("label", {className: "tick"}, box, el("span", {textContent: text}));
    }

    let active; // The text box that a name or a slot goes into.
    function writing(n, label, value, most, write, step, rows = 3) {
        const count = el("span", {className: "count"});
        const input = el("textarea", {value, rows, spellcheck: true});
        input.setAttribute("aria-label", label);
        const tally = () => {
            const length = [...input.value].length;
            count.textContent = most ? length + " / " + most : length;
            count.classList.toggle("over", !!most && length > most);
        };
        input.onfocus = () => { active = input; };
        input.oninput = () => {
            commit(write(input.value), n.id + "/" + step);
            tally();
            drawMap();
            drawState();
        };
        // Clicking a button elsewhere must still find that button in place.
        input.onblur = () => { hold = ""; };
        input.onchange = () => {
            if (step !== "ask") return;
            const name = christen(n.id);
            if (!name) return;
            // Keep the answer field mounted and focused when tabbing into it.
            n.id = name;
            $("#edit .id").value = name;
            $("#edit").dataset.id = name;
            setTimeout(() => { if (input.isConnected) { drawMap(); drawState(); } });
        };
        tally();
        return [el("div", {className: "bar"}, el("label", {textContent: label}), count), input];
    }

    function conditionRow(n, c, put) {
        const kind = V.conditions[c.is];
        const row = el("div", {className: "condition"});
        const head = el("div", {className: "bar"}, el("span", {textContent: kind?.label ?? c.is}), button("×", () => put(null), {title: "Remove this condition"}));
        row.append(head);
        const set = of => put({...c, of});
        if (c.is === "Any") {
            row.classList.add("any");
            c.of.forEach((x, i) => row.append(conditionRow(n, x, next => set(next ? c.of.with(i, next) : c.of.toSpliced(i, 1)))));
            row.append(conditionAdder(x => set([...c.of, x]), true));
        } else if (kind?.takes === "many") {
            row.append(el("div", {className: "ticks"}, ...entries(kind.of).map(([k, text]) =>
                tick(text, c.of.includes(k), on => set(on ? [...c.of, k] : c.of.filter(x => x !== k))))));
        } else if (kind?.takes === "one") {
            row.append(select(entries(kind.of), c.of, set, kind.label));
        } else if (kind?.takes === "number") {
            row.append(number(c.of, 0, kind.max, set, kind.label));
        } else if (kind?.takes === "beat") {
            row.append(select([...(words.beats ?? [])].map(([k, text]) => [k, short(k.replaceAll("_", " ") + " · " + fill(text), 80)]), c.of, set, kind.label));
        } else if (kind) {
            if (kind.takes) row.append(button(quoted(c.of), async () => {
                const riddle = kind.takes === "riddle";
                const id = await choose(kind.label, T.nodesOf(items()).filter(o => riddle ?
                    o.then.length && o.then.every(a => node(a)?.does || node(a)?.marks) : T.acts(o) || o.who === who));
                if (!id) return;
                // Only what is remembered can be waited for.
                const marks = !riddle && !T.acts(node(id));
                if (marks) commit(T.update(items(), id, {marks: true}));
                set(id);
                if (marks) tell("“" + short(heading(node(id)), 50) + "” is now remembered as said, so that this can wait for it.");
            }, {className: "wide"}));
        }
        return row;
    }

    function conditionAdder(add, nested = false) {
        const s = el("select", {onchange: () => {
            const kind = V.conditions[s.value];
            const first = {many: [], conditions: [], number: 1, one: Object.keys(V.lists[kind.of] ?? {})[0],
                node: "", riddle: "", beat: [...(words.beats?.keys() ?? [])][0] ?? ""}[kind.takes];
            add(kind.takes ? {is: s.value, of: first} : {is: s.value});
        }});
        s.setAttribute("aria-label", "Add a condition");
        s.append(new Option("+ Add a condition…", ""));
        const groups = new Map();
        for (const [k, c] of Object.entries(V.conditions)) {
            if (nested && k === "Any") continue;
            if (!groups.has(c.group)) groups.set(c.group, el("optgroup", {label: c.group}));
            groups.get(c.group).append(new Option(c.label, k));
        }
        s.append(...groups.values());
        return s;
    }

    function drawEdit() {
        // This form shares one draft ID. Changing it must never mutate undo history.
        const box = $("#edit"), n = chosen && {...node(chosen)};
        const scroll = box.dataset.id === chosen ? $("#side").scrollTop : 0;
        box.dataset.id = chosen ?? "";
        box.replaceChildren();
        active = null;
        if (!n) {
            box.append(el("h3", {textContent: person(who)}), el("p", {textContent: "Choose a line on the map to read or change it."}),
                el("p", {textContent: roots().length + " topics on the first page, " + mine().length + " lines in all."}));
            const list = el("div", {className: "links"});
            roots().forEach((r, i, all) => list.append(linkRow(r, i, all.length, by => change(T.moveRoot(items(), r.id, by)))));
            box.append(el("h4", {textContent: "The first page, in this order"}), list);
            $("#side").scrollTop = 0;
            return;
        }
        const set = p => patch(n.id, p);
        const edit = p => T.update(items(), n.id, p);
        const parents = T.nodesOf(items()).filter(o => T.leads(o).includes(n.id));
        const fixed = V.fixed.includes(n.id);
        const failure = T.nodesOf(items()).some(o => o.check?.fail === n.id);

        const name = el("input", {value: n.id, readOnly: !T.canRename(n, tree.first), className: "id", onchange: () => {
            const to = name.value.trim();
            if (!/^\w+$/.test(to) || to !== n.id && T.freshId(items(), to, tree.first) !== to) {
                name.value = n.id;
                return tell("That name is taken, or has something in it besides small letters, digits and _.", true);
            }
            automatic.delete(n.id);
            chosen = to;
            if (topic === n.id) topic = to;
            change(T.rename(items(), n.id, to, tree.first));
        }});
        name.setAttribute("aria-label", "Name of the line");
        name.title = name.readOnly ? "Saved games know this line by its name, so it stays." : "The game’s name for this line. It is fixed once saved.";
        box.append(el("div", {className: "bar"}, name,
            button("Duplicate", () => {
                const made = addLine({like: node(n.id)});
                const next = parents.reduce((all, p) => p.then.includes(n.id) ? T.link(all, p.id, made.id) : all, made.items);
                commit(next);
                born(made.id);
            }),
            button("Delete", () => {
                const next = T.remove(items(), n.id);
                chosen = parents[0]?.id ?? null;
                if (topic === n.id) topic = null;
                change(next);
                tell("Deleted “" + short(heading(n), 50) + "”. Undo brings it back.");
            }, {className: "danger", disabled: fixed, title: fixed ? "The game’s rules look for this line by name. Rewrite it instead." : ""})));

        const wrong = el("div", {id: "wrong"});
        box.append(wrong);
        if (parents.length) {
            box.append(el("div", {className: "from"}, el("small", {textContent: "Reached from"}),
                ...parents.map(p => button(short(heading(p), 38), () => jump(p.id), {title: fill(p.ask)}))));
        }

        box.append(...writing(n, failure && !n.ask ? "What the looter says (none, this is a failed check)" : "The looter says or does", n.ask, V.limits.ask, ask => edit({ask}), "ask", 2),
            ...writing(n, person(n.who) + " answers", n.answer, V.limits.answer, answer => edit({answer}), "answer", Math.min(12, Math.ceil(n.answer.length / 46) + 2)));
        const insert = value => {
            const input = active?.isConnected ? active : box.querySelectorAll("textarea")[1];
            input.setRangeText(value, input.selectionStart, input.selectionEnd, "end");
            input.focus();
            input.dispatchEvent(new Event("input"));
        };
        const names = el("select", {onchange: () => { insert(names.value); names.value = ""; }});
        names.setAttribute("aria-label", "Insert a name");
        names.append(new Option("Insert a name…", ""), ...[...(words.terms ?? [])].map(([k, v]) => new Option(v + "  [" + k + "]", "[" + k + "]")));
        if (words.terms) box.append(names);

        // Where it leads.
        const links = el("div", {className: "links"});
        n.then.forEach((id, i) => {
            const to = node(id);
            links.append(linkRow(to ?? {id, ask: id + " (missing)", answer: "", when: []}, i, n.then.length,
                by => change(T.reorder(items(), n.id, id, by)), () => change(T.unlink(items(), n.id, id))));
        });
        if (!n.then.length) links.append(el("p", {textContent: "Nothing. The looter can only go back to the first page or leave."}));
        box.append(el("h4", {textContent: "Replies it leads to"}), links, el("div", {className: "bar"},
            button("+ New reply", () => reply(n.id)),
            button("Link to a line…", async () => {
                const id = await choose("Which line should it lead to?", mine().filter(o => o.id !== n.id && !n.then.includes(o.id)));
                if (id) change(T.link(items(), n.id, id));
            })));

        // When it is offered.
        box.append(el("h4", {textContent: "When it is offered"}),
            tick("On " + person(n.who) + "’s first page", n.root, root => set({root})));
        n.when.forEach((c, i) => box.append(conditionRow(n, c, next => set({when: next ? n.when.with(i, next) : n.when.toSpliced(i, 1)}))));
        if (n.when.length > 1) box.append(el("p", {className: "aside", textContent: "All of these must be true."}));
        box.append(conditionAdder(c => set({when: [...n.when, c]})));
        const needs = el("div", {className: "bar"}, tick("Only for a looter with a skill", !!n.needs, on => set({needs: on ? {skill: "Lore", least: 2} : null})));
        if (n.needs) needs.append(select(entries("Skill"), n.needs.skill, skill => set({needs: {...n.needs, skill}}), "Skill"),
            number(n.needs.least, 1, 10, least => set({needs: {...n.needs, least}}), "At least"));
        box.append(needs);

        // The dice.
        box.append(el("h4", {textContent: "Skill check"}), tick("Saying this rolls the dice, once", !!n.check, on => {
            if (!on) return set({check: null});
            const made = addLine({parent: n.id, named: n.id + "_fails"});
            change(T.update(T.unlink(made.items, n.id, made.id), n.id, {check: {skill: "Empathy", difficulty: "Standard", fail: made.id}}));
            tell("The answer above is for success. The new line on the map is what is said when the check fails.");
        }));
        if (n.check) {
            box.append(el("div", {className: "bar"},
                select(entries("Skill"), n.check.skill, skill => set({check: {...n.check, skill}}), "Skill"),
                select(entries("Difficulty"), n.check.difficulty, difficulty => set({check: {...n.check, difficulty}}), "Difficulty")),
            el("div", {className: "bar"}, el("span", {textContent: "If it fails"}),
                button(node(n.check.fail) ? short(fill(node(n.check.fail).answer) || "(nothing written yet)", 40) : "missing", () => jump(n.check.fail)),
                button("Change…", async () => {
                    const id = await choose("What is said when the check fails?", mine().filter(o => o.id !== n.id));
                    if (id) set({check: {...n.check, fail: id}});
                })));
        }

        // What it changes.
        const implied = !!(n.feels || n.page || n.does || n.check);
        box.append(el("h4", {textContent: "What it changes"}),
            tick("Remember that this was said", n.marks || implied, marks => set({marks}), {disabled: implied}),
            el("div", {className: "bar"}, el("span", {textContent: "Speaker’s regard, −10 to 10"}), number(n.feels, -10, 10, feels => set({feels}), "Change of regard")));
        const deeds = el("select", {onchange: () => set({does: deeds.value || null})});
        deeds.setAttribute("aria-label", "What it does in the rules");
        const own = el("optgroup", {label: person(n.who)}), rest = el("optgroup", {label: "Written for others"});
        for (const [k, [text, of]] of Object.entries(V.deeds)) (of === n.who ? own : rest).append(new Option(text, k));
        deeds.append(new Option("Nothing in the rules", ""), ...[own, rest].filter(g => g.children.length));
        deeds.value = n.does ?? "";
        box.append(deeds, tick("Leaves a page in the journal", !!n.page, on => set({page: on ? {title: "", text: ""} : null})));
        if (n.page) {
            const page = () => node(n.id).page;
            box.append(...writing(n, "Title of the page", n.page.title, 0, title => edit({page: {...page(), title}}), "title", 1),
                ...writing(n, "The page", n.page.text, 0, text => edit({page: {...page(), text}}), "page", 4));
        }
        if (n.raw && T.edited(n)) {
            box.append(button("Put this line back as it was in the file", () => {
                const was = T.find(tree.first, n.id);
                if (was) change(items().map(o => o.id === n.id ? was : o));
            }, {className: "wide"}));
        }
        $("#side").scrollTop = scroll;
    }

    function linkRow(n, i, length, move, cut) {
        return el("div", {className: "link"},
            button(heading(n), () => jump(n.id), {className: "to", title: n.when.map(phrase).join("; ")}),
            button("↑", () => move(-1), {disabled: !i, title: "Earlier"}),
            button("↓", () => move(1), {disabled: i === length - 1, title: "Later"}),
            cut && button("×", cut, {title: "Cut this link. The line itself stays."}));
    }

    // ---- a trial ---------------------------------------------------------------

    let trial, page, hidden = false, note = "";
    function restart() { trial = T.start(words.regard); page = null; note = ""; }

    function greeting() {
        const text = words.greetings?.get(who + "/" + T.fact(trial, "Stage"));
        return text ? fill(text) : "(" + person(who) + " waits for you to begin. The greeting is written elsewhere.)";
    }

    function drawPlay() {
        const box = $("#play");
        const open = box.querySelector("details")?.open ?? false;
        box.replaceChildren();
        const n = page && node(page);
        if (!n) page = null;
        const next = n ? n.then.map(node).filter(o => o && o.who === who) : roots();
        const panel = el("div", {className: "panel"}, el("div", {className: "face"}, el("img", {src: face(who), alt: ""})),
            el("h3", {textContent: person(who)}), el("p", {className: "line", textContent: n ? fill(n.answer) : greeting()}));
        if (note) panel.append(el("p", {className: "aside", textContent: note}));
        const replies = el("ol");
        const go = (o, failed) => {
            const before = trial.regard[who];
            const {to, journal} = T.reply(items(), trial, o, failed);
            page = to?.id ?? null;
            const moved = trial.regard[who] - before;
            note = [to?.does && "In the game: " + V.deeds[to.does][0].toLowerCase().replace(/^radnar|^varashi|^vergevil|^ysveth|^hild|^maelis/, s => s[0].toUpperCase() + s.slice(1)) + ".",
                moved && "Regard " + (moved > 0 ? "+" : "−") + Math.abs(moved) + ".", journal && "A page in the journal: " + fill(journal) + "."].filter(Boolean).join(" ");
            chosen = page;
            drawMap();
            if (page) reveal(page);
            drawPlay();
        };
        for (const o of next) {
            const on = T.offers(items(), trial, o);
            if (!on && !hidden) continue;
            const li = el("li", {}, button((o.needs ? "(" + o.needs.skill + ") " : "") + heading(o) + (o.check ? "  · " + o.check.skill + ", " + o.check.difficulty : ""),
                () => go(o), {disabled: !on}));
            if (o.check && on) li.append(button("and it fails", () => go(o, true), {className: "small"}));
            if (!on) {
                li.append(el("small", {textContent: [...o.when.filter(c => !T.holds(items(), trial, who, c)).map(phrase),
                    ...(o.needs && !trial.skilled ? ["needs " + o.needs.skill + " " + o.needs.least] : [])].join("; ") || "already said"}));
            }
            replies.append(li);
        }
        if (n) replies.append(el("li", {}, button(words.back ?? "Back to the first page", () => { page = null; note = ""; drawPlay(); })));
        replies.append(el("li", {}, button(words.leave ?? "Leave", () => { page = null; note = "A new visit to camp. What was said is remembered."; trial.visit++; drawPlay(); })));
        panel.append(replies);
        box.append(panel, el("div", {className: "bar"}, button("Start over", () => { restart(); drawPlay(); }),
            button("Play from the chosen line", () => {
                const from = node(chosen);
                restart();
                from.when.forEach(c => T.arrange(items(), trial, who, c));
                T.hear(trial, from);
                page = from.id;
                drawPlay();
            }, {disabled: !chosen || node(chosen)?.who !== who})),
        tick("Show replies that are not offered now, and why", hidden, on => { hidden = on; drawPlay(); }));

        const facts = el("details", {open}, el("summary", {textContent: "What is true in this trial"}));
        const again = () => drawPlay();
        facts.append(el("div", {className: "bar"}, el("span", {textContent: "Regard"}), number(trial.regard[who], 0, 10, v => { trial.regard[who] = v; again(); }, "Regard")),
            tick("The looter has the skills that are asked for", trial.skilled, v => { trial.skilled = v; again(); }));
        for (const q of T.questions(items(), who)) {
            const kind = V.conditions[q.is];
            const set = v => { trial.facts[q.name] = v; again(); };
            if (q.type === "list") {
                const label = q.name === "Sister" ? person("Sorceress") : q.name === "WyrmEnd" ? person("Wyrm") : kind.label;
                const choices = q.name === "Sister" ? ["SisterLoose", "SisterDead", "SisterCrowned"].map(k => [k, V.conditions[k].label]) :
                    entries(q.name === "WyrmEnd" ? q.name : kind.of);
                facts.append(el("div", {className: "bar"}, el("span", {textContent: label}), select(choices, T.fact(trial, q.name), set, q.name)));
            } else if (q.type === "number") {
                facts.append(el("div", {className: "bar"}, el("span", {textContent: kind.label.replace(/, (exactly|at least)$| is at least$/, "")}), number(trial.facts[q.name] ?? 0, 0, kind.max, set, q.name)));
            } else {
                facts.append(tick(phrase({is: q.is, of: q.of}), !!trial.facts[q.name], set));
            }
        }
        const said = [...trial.said.keys()].filter(id => node(id));
        if (said.length) facts.append(el("small", {textContent: "Remembered as said"}), ...said.map(id =>
            tick(short(heading(node(id)), 60), true, () => { trial.said.delete(id); again(); })));
        box.append(facts);
    }

    // ---- all of it -------------------------------------------------------------

    function show(tab) {
        for (const t of ["edit", "play"]) {
            $("#" + t).hidden = t !== tab;
            $("#tab-" + t).setAttribute("aria-selected", String(t === tab));
        }
    }

    // What can change with every letter typed: everything but the boxes.
    function drawState() {
        const bad = issues();
        $("#undo").disabled = !past.length;
        $("#redo").disabled = !future.length;
        const stops = bad.filter(p => p.stops).length;
        $("#problems").textContent = bad.length ? bad.length + (bad.length === 1 ? " problem" : " problems") : "No problems";
        $("#problems").classList.toggle("error", !!stops);
        $("#problems").disabled = !bad.length;
        const list = $("#trouble");
        if (!bad.length) list.hidden = true;
        list.replaceChildren(...bad.map(p => {
            const b = button("", () => p.id ? jump(p.id) : null, {className: p.stops ? "error" : ""});
            b.append(el("strong", {textContent: p.id ? person(p.who) + " · " + short(heading(node(p.id)), 50) : person(p.who)}), p.text);
            return b;
        }));
        $("#wrong")?.replaceChildren(...bad.filter(p => p.id === chosen).map(p => el("p", {className: "note" + (p.stops ? " error" : ""), textContent: p.text})));
        drawPeople();
        tell();
    }

    function draw() {
        if (chosen && !node(chosen)) chosen = null;
        if (topic && !node(topic)?.root) topic = null;
        const map = $("#map"), {scrollLeft, scrollTop} = map;
        drawMap();
        map.scrollTo(scrollLeft, scrollTop);
        drawEdit();
        drawPlay();
        drawState();
    }

    function open(next, more, onchange) {
        const same = tree && next === tree;
        const newRegard = Object.keys(V.who).some(k => words.regard?.[k] !== more.regard?.[k]);
        tree = next;
        words = more;
        tell = onchange;
        if (!same) { past = []; future = []; automatic.clear(); }
        if (!who || !mine().length) { who = Object.keys(V.who).find(k => T.nodesOf(items()).some(n => n.who === k)); topic = roots()[0]?.id ?? null; }
        if (!same || newRegard) restart();
        show("edit");
        draw();
        fit();
    }

    // The file was written. Undo still reaches back past it.
    function saved(next) {
        tree = next;
        automatic.clear();
        hold = "";
        draw();
    }

    $("#undo").onclick = () => back(past, future);
    $("#redo").onclick = () => back(future, past);
    $("#smaller").onclick = () => zoom(scale / 1.2);
    $("#larger").onclick = () => zoom(scale * 1.2);
    $("#fit").onclick = fit;
    $("#find").oninput = () => drawPeople();
    $("#problems").onclick = () => { $("#trouble").hidden = !$("#trouble").hidden; };
    $("#tab-edit").onclick = () => { show("edit"); drawEdit(); };
    $("#tab-play").onclick = () => { drawPlay(); show("play"); };
    $("#map").addEventListener("wheel", e => {
        if (!e.ctrlKey && !e.metaKey) return;
        e.preventDefault();
        zoom(scale * (e.deltaY < 0 ? 1.1 : 1 / 1.1));
    }, {passive: false});
    // Drag the ground to move about.
    $("#map").onpointerdown = e => {
        if (e.button || e.target.closest(".card") || e.offsetX > $("#map").clientWidth && e.target === $("#map")) return;
        const map = $("#map"), from = [e.clientX + map.scrollLeft, e.clientY + map.scrollTop];
        const move = e => map.scrollTo(from[0] - e.clientX, from[1] - e.clientY);
        const stop = () => { window.removeEventListener("pointermove", move); window.removeEventListener("pointerup", stop); };
        window.addEventListener("pointermove", move);
        window.addEventListener("pointerup", stop);
    };
    window.addEventListener("keydown", e => {
        if (!tree || $("#branches").hidden || $("#picker").open || !(e.ctrlKey || e.metaKey)) return;
        const k = e.key.toLowerCase();
        if (k !== "z" && k !== "y") return;
        e.preventDefault();
        document.activeElement?.blur?.();
        k === "y" || e.shiftKey ? back(future, past) : back(past, future);
    });

    return {open, saved, focusLine, stops: (t, context = words) => T.problems(t, context).filter(p => p.stops).length};
})();
