// An index over the live books. A quest never owns a copy of the text,
// branch or rule, so edits made in one view are visible in the others.
"use strict";
const QuestIndex = (() => {
    const T = typeof module === "undefined" ? DialogueTree : require("./tree.js");
    const V = typeof module === "undefined" ? Vocabulary : require("./vocabulary.js");
    const jobs = ["Glove", "Hand", "Water", "Ham", "Corm", "Hallams"];
    const titles = {
        vergevil: "For Vergevil", elven: "The elven cup", blade: "The Dungeon Blade",
        below: "The people below", gate: "Who opened the gate", odrun: "The master of melee",
        Glove: "The other glove", Hand: "The hand in the strip", Water: "The water carrier",
        Ham: "The ham", Corm: "The search for Corm", Hallams: "The Hallams",
        jobs: "Village news and reputation", leads: "Journal and speaker regard",
        story: "Story beats and the buyer", deep_talk: "The Wyrm and Maelis",
        depths: "The deep and the ending", keepers: "The Sealkeepers", voices: "Whisperer requests",
        threads: "Lore threads", field_talk: "Field encounters", compact: "Joint digs",
        territory: "Crew claims", tutorial: "The guided expedition",
    };
    // Journal IDs are stable references in the story rules. Join each one
    // to the corresponding offer and reward by the errand's saved order.
    const journals = ["buyer_summons", "buyer_jars", "buyer_door", "red_princess", "lords_piece", "open_vault"];
    const related = {
        lore: "threads", whispers: "voices", cart: "tutorial", crews: "compact",
        procession: "compact", raids: "compact", wanderers: "field_talk", village: "jobs",
    };
    const effects = {
        vergevil: "Take SetOut HearName HearGrave Salve Thread Lesson Pair",
        elven: "TeachPour GiveElf GiveFalse FalseCaught SellHer Search SearchFails LearnSpells",
        blade: "ReadPiece TakeHild ImbueBlood ImbueElf ListenThrough FreeHim",
        below: "SitDown HearCourt ShowWays OilGift GiveBack KingAgrees KingPleased Duel TheirLamp SellThem TakeShare BuyOil BuyWays",
        gate: "SellPaper Face TakeSilver GiveHer StandWithHer Refuse LetBy BarTheWay",
        deep_talk: "Right Wrong Tell TellNails Stump Begin Steady",
        jobs: "WeightCheap WeightFair CroftBed",
    };
    const effectQuest = new Map(Object.entries(effects).flatMap(([key, list]) => list.split(" ").map(d => [d,key])));
    function questForDeed(d) {
        if (!d) return;
        if (d.startsWith("Odrun")) return "odrun";
        if (d.startsWith("Hallam")) return "Hallams";
        return effectQuest.get(d) ?? jobs.find(key => d.startsWith(key));
    }
    const byCondition = {
        "For Vergevil":"vergevil", "The elven cup":"elven", "The Dungeon Blade":"blade",
        "The people below":"below", "The castle gate":"gate", "The Wyrm and Maelis":"deep_talk",
        "The master of melee":"odrun", "The village":"jobs", "The story":"story",
    };
    function links(tree, key) {
        if (!tree) return [];
        const matches = c => c.is === "Any" ? c.of.some(matches) :
            (jobs.includes(c.is) ? c.is : byCondition[V.conditions[c.is]?.group]) === key;
        return T.nodesOf(tree.items).filter(n => questForDeed(n.does) === key || n.when.some(matches));
    }

    function keyOf(type, group) {
        const name = type.split("/").at(-1);
        const first = group.fields[0].path;
        if (name === "story") {
            if (first[0] === "errands") return "errand" + first[1];
            if (first[0] === "patron" && first[1] === "errands") return "errand" + first[2];
            if (first[0] === "entries") {
                const id = group.id;
                if (journals.includes(id)) return "errand" + journals.indexOf(id);
            }
        }
        if (name === "leads") {
            if (first[0] === "quests") return "vergevil";
            if (type === "rules/leads") return group.key === "buyer" ? "story" : titles[group.key] ? group.key : "leads";
        }
        if (name === "jobs") {
            if (jobs.includes(group.key)) return group.key;
            if (first[0] === "jobs" && jobs.includes(first[1])) return first[1];
        }
        return related[name] ?? name;
    }

    function list(library) {
        const all = new Map(Object.entries(titles).map(([key,title]) => [key, {key,title,sections:[]}]));
        journals.forEach((id, i) => all.set("errand" + i, {key:"errand" + i, title:"Errand " + (i + 1), sections:[]}));
        for (const book of library.values()) {
            for (const group of book.groups) {
                const quest = all.get(keyOf(book.type, group));
                if (!quest) continue;
                quest.sections.push({book, group});
                const title = group.fields.find(f => f.path.at(-1) === "title");
                if (title && quest.key.startsWith("errand")) quest.title += " · " + title.value;
                if (title && (jobs.includes(quest.key) || quest.key === "vergevil" ||
                    ["elven","blade","below","gate","odrun"].includes(quest.key))) quest.title = (quest.key === "odrun" ? "Odrun · " : "") + title.value;
            }
        }
        for (const quest of all.values()) {
            quest.sections.sort((a,b) => {
                const rank = ({book,group}) => book.type.startsWith("rules/") ? 1 :
                    related[book.type] ? 3 : quest.key === "story" ? 2 : group.fields.some(f => f.path.at(-1) === "title") ? 0 : 2;
                return rank(a) - rank(b);
            });
        }
        return [...all.values()].filter(q => q.sections.length);
    }
    return {list, links, questForDeed};
})();
if (typeof module !== "undefined") module.exports = QuestIndex;
