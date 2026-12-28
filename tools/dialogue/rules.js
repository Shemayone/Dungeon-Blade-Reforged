// Quest settings live beside data/text, often with the same filenames.
// Only offer fields with a known meaning. Keep IDs, references, enum tags,
// the order of the errands and the layout of the deep out of the editor.
"use strict";
const QuestRules = (() => {
    const B = typeof module === "undefined" ? DialogueBook : require("./ron.js");
    const V = typeof module === "undefined" ? Vocabulary : require("./vocabulary.js");
    const signatures = {
        leads:"most_open", jobs:"quiet", odrun:"hill", story:"doom_days", threads:"whole",
        keepers:"stones_per_visit", depths:"princess_hits", voices:"question_interval",
        field_talk:"rich", compact:"share", territory:"buyout_percent",
    };
    const books = Object.keys(signatures);
    const matches = (root, key) => Number.isInteger(root[signatures[key]]);
    function isRules(source, name) {
        const key = B.kind(name);
        return books.includes(key) && matches(B.readRon(source, name, "rules/" + key).root, key);
    }

    const groups = {
        general:"General", regard:"Starting regard", buyer:"The veiled buyer", vergevil:"For Vergevil",
        elven:"The elven cup", blade:"The Dungeon Blade", below:"The people below",
        gate:"Who opened the gate", deep_talk:"The Wyrm and the princess",
        Glove:"The other glove", Hand:"The hand in the long strip", Water:"Whoever carries the water",
        Ham:"Ham for a husband", Corm:"Twelve candles", Hallams:"A lot of Hallams", news:"Village news",
        beats:"Story beats", dialogue_checks:"The buyer’s checks", audience:"The king’s audience",
        after:"After the ending", wyrm:"The Wyrm", ways:"Breaking the rite", steal:"Rescuing the princess",
        end:"The last stand", reactions:"Replies to whisperers",
    };
    const goals = ["Burial mask", "Organ jars", "Copied name", "Black jar", "Lord’s piece", "Open vault"];
    const common = ["CorpseLight", "SpeakWithTheDead", "WardTheThreshold", "StillTheRestless",
        "Unseal", "BloodMend", "BindAWhisperer", "BlackFire", "GraveSight", "BorrowedStrength",
        "NameTheDead", "CallTheBones", "Shroud", "SeverTheThread", "TheLongSleep"];
    const hers = ["BindTheRisen", "RedSight", "BloodRite"];
    const difficulty = Object.keys(V.lists.Difficulty);
    const title = s => s.replaceAll("_", " ").replace(/([a-z])([A-Z])/g, "$1 $2").replace(/^./, c => c.toUpperCase());

    // The Rust structs in each module and the checks in their loaders set
    // the types. Leave headroom for sums, price multipliers and turn costs.
    function schema(key, root) {
        const specs = new Map();
        function add(path, label, min = 0, max = 65535) {
            const kind = Array.isArray(min) ? {options:min} : {min, max};
            specs.set(path, {label, ...kind});
        }
        function tuple(path, labels, min, max) {
            labels.forEach((label, i) => add(path + "/" + i, label, min, max));
        }
        function turns(path, label) { add(path, label + " (turns)", 1); }
        function silver(path, label) { add(path, label + " (silver)", 0, 1000000); }
        function percent(path, label) { add(path, label + " (%)", 0, 100); }
        function effect(path, label) { add(path, label, -10, 10); }
        if (key === "leads") {
            // leads_full() excludes the village jobs, the gate and the master.
            add("most_open", "Maximum open camp quests", 1, 4);
            for (const [who, person] of Object.entries(V.who)) add("regard/" + who, person.name, 0, 10);
            effect("buyer/errand", "Regard per errand");
            effect("buyer/answered", "Regard for a successful answer");
            effect("buyer/fumbled", "Regard for a fumble");
            effect("buyer/letter", "Regard per revealed letter");
            tuple("buyer/tones", ["Cold below", "Playful from", "Flirting from"], 1, 10);
            add("vergevil/walks", "Days before walking back", 1);
            add("vergevil/quiet", "Days added by a remedy");
            silver("vergevil/salve", "Salve");
            add("vergevil/last_chance", "Days to find the pair", 1);
            turns("vergevil/down", "Groom stays down");
            turns("vergevil/break_turns", "Break the coffin");
            turns("vergevil/lay_turns", "Lay down the bones");
            add("vergevil/wakes_within", "Hearing distance");
            add("vergevil/thread_seen", "Days until the thread is seen");
            add("vergevil/thread_strength", "Strength from the thread", 0, 6);
            add("vergevil/awaited_dread", "Dread at dawn");
            effect("vergevil/awaited_mood", "Mood penalty at dawn");
            add("vergevil/step", "Defence bonus");
            add("vergevil/pair", "Pair wage (% of her wage)", 0, 1000);
            tuple("elven/tiers", ["Lowest crypt tier", "Highest crypt tier"], 1, 5);
            percent("elven/chance", "Chance of a cup");
            tuple("elven/kinds", ["Human blood weight", "Animal blood weight", "Elven blood weight"]);
            tuple("elven/pays", ["First skin (silver)", "Second skin (silver)", "Third skin (silver)"]);
            silver("elven/her_price", "Buyer’s price");
            add("elven/pool_bonus", "Spell bonus on a pool");
            tuple("elven/no_mark", ["Leave No Mark (turns)", "Critical success (turns)"], 1);
            add("elven/no_mark_stealth", "Stealth bonus");
            add("elven/no_mark_backlash", "Backlash");
            tuple("blade/heats", ["Heats with the king’s hammer", "Heats with another hammer"], 1, 255);
            turns("blade/heat_turns", "One heat");
            // noise::flood allocates a square of side 2 * loudness + 1.
            add("blade/heat_noise", "Hammer noise", 0, 100);
            add("blade/alone", "Crafting without the smith", difficulty);
            tuple("blade/least_hits", ["Minimum hits · Nordic", "Minimum hits · blood", "Minimum hits · elven"]);
            tuple("blade/hunger", ["Low spirits (days)", "Check penalty (days)", "Light wound (days)", "Serious wound (days)"], 1);
            add("blade/hears", "Listening distance while moving");
            add("blade/hears_doors", "Listening distance behind doors");
            turns("blade/listen_turns", "Listen");
            add("blade/sulks_below", "Sulks below this regard", 0, 10);
            turns("blade/shouts_every", "Shout interval");
            add("blade/shout_noise", "Shout noise", 0, 100);
            turns("blade/chatter_every", "Smith’s chatter interval");
            add("blade/chatter_noise", "Chatter noise", 0, 100);
            add("blade/freed_relief", "Dread relieved on release");
            // The counter is raised by one before being clamped to wants.
            add("below/wants", "Walking dead for the letter", 1, 254);
            turns("below/pass", "Passage for one body");
            turns("below/offended", "Memory of a blow");
            silver("below/oil", "Oil flask");
            silver("below/ways", "Maze directions");
            silver("below/share", "Crew share");
            effect("below/given", "Regard per returned grave good");
            add("below/lamp", "Lamp radius", 0, 100);
            add("below/candles", "Candle radius", 0, 100);
            add("below/gloom", "Lost flame radius", 0, 100);
            effect("below/shame", "Mood penalty");
            add("below/carve", "Carving distance");
            // Placement tests every cell of a square around the looter.
            tuple("gate/rider", ["Nearest rider distance", "Farthest rider distance"], 1, 480);
            silver("gate/paper", "Castle paper");
            silver("gate/hush", "Keeping quiet");
            turns("gate/comes", "Arrival delay");
            turns("gate/waits", "Time for an answer");
            add("gate/errand_hits", "Hits per errand");
            add("gate/alone_hits", "Extra hits when alone");
            add("gate/alone_escort", "Extra escort when alone", 0, 100);
            add("gate/cast_reach", "Thread reach");
            turns("gate/cast_every", "Thread interval");
            add("gate/cast", "Dodge difficulty", difficulty);
            turns("gate/falters", "Falter duration");
            add("gate/open_guard", "Defence penalty");
            add("gate/shaken", "Attack penalty");
            turns("gate/hunger_every", "Bound sword interval");
            add("gate/hunger", "Stamina taken");
            add("gate/hunger_heals", "Hits restored");
            add("gate/riders", "Chamberlain’s riders", 0, 100);
            turns("deep_talk/waits", "Patience");
            tuple("deep_talk/count", ["Base count", "Per right answer", "Maximum count"]);
            tuple("deep_talk/wrong", ["Wrong answer dread · slab", "Wrong answer dread · hall"]);
            turns("deep_talk/stumped", "Breath stopped");
            add("deep_talk/breath_in", "Breath dodge bonus");
            add("deep_talk/cuff", "Bonus against chains");
            add("deep_talk/steadies", "Bandage relief");
            effect("deep_talk/waited", "Audience modifier for waiting");
            effect("deep_talk/pressed", "Audience modifier for pressing");
        }
        if (key === "jobs") {
            add("bands/0", "Shunned at or below", -10, -1);
            add("bands/1", "Known from", 1, 10);
            add("bands/2", "One of their own from", 1, 10);
            for (const tone of Object.keys(V.lists.Regard)) add("prices/" + tone, tone + " price (%)", 0, 1000);
            for (const job of Object.keys(root.ends)) {
                effect("ends/" + job + "/well", "Regard for completing as asked");
                effect("ends/" + job + "/other", "Regard for an alternative ending");
                effect("ends/" + job + "/ill", "Regard for a bad ending");
                add("teaches/" + job, "Skill taught", Object.keys(V.lists.Skill));
            }
            for (const event of Object.keys(root.news)) {
                effect("news/" + event + "/word", event + " · regard");
                add("news/" + event + "/most", event + " · maximum reports", 0, 255);
            }
            add("quiet", "Dead for one report", 1);
            add("leaves", "Days until Corm leaves", 1);
            add("candles", "Days before the candles go out", 1);
            percent("grateful", "Reduced mending price");
            add("barley", "Days of food from barley", 0, 100);
        }
        if (key === "odrun") {
            silver("hill", "Old diggers’ fee");
            silver("raise", "Witch’s fee");
            add("breath", "Stamina sacrificed", 0, 30);
            add("tier", "Preferred mound tier", 1, 5);
            effect("buried", "Mood from burial");
            add("sword/material", "Sword material", ["Copper", "Bronze", "Iron", "Steel", "NordicSteel", "MagicalAlloy"]);
            add("sword/condition", "Sword condition", ["Rusted", "Damaged", "Average", "Good", "Pristine"]);
        }
        if (key === "story") {
            // Errand numbers and the sequence of acts are links. Allowing
            // Errands(n) to skip a link can overwrite an unfinished offer.
            function condition(path, when, label) {
                if (when.is === "Any" || when.is === "All") {
                    when.of[0].forEach((w, j) => condition(path + "/0/" + j, w, label));
                }
                if (when.is === "Fenced") silver(path + "/0", label + " · sold to fence");
                if (when.is === "Trust") add(path + "/0", label + " · trust", 0, 6);
                if (when.is === "DistrictTier") add(path + "/0", label + " · district tier", 1, 5);
                if (when.is === "HandsDestroyed") add(path + "/0", label + " · hands destroyed", 1, 3);
            }
            root.beats.forEach((beat, i) => condition("beats/" + i + "/when", beat.when, title(beat.id)));
            for (const check of Object.keys(root.dialogue_checks)) add("dialogue_checks/" + check, title(check), difficulty);
            root.errands.forEach((_, i) => {
                const prefix = "errands/" + i + "/";
                add(prefix + "count", "Items required", 1, 100);
                add(prefix + "pays", "Share of value (%)", 0, 1000);
                silver(prefix + "least", "Minimum payment");
                add(prefix + "scroll/0", "Scroll reward", common);
                add(prefix + "teaches/0", "Rite taught", hers);
            });
            add("blood_rite_after", "Errands before the blood rite", 0, root.errands.length);
            add("walk_after", "Strength before blood-bound wander", 0, 6);
            add("kin_after", "Strength before acceptance", 0, 6);
            add("vault_ring", "First qualifying vault ring (0 near, 1 middle, 2 far)", 0, 2);
            turns("copy_turns", "Copy the name");
            add("spread_days", "Days between awakenings", 1);
            add("spread_risen", "Risen per awakening");
            silver("audience/silver", "King’s reward");
            add("audience/hand", "Asking for her hand", difficulty);
            effect("audience/wyrm_ended", "Wyrm defeated");
            effect("audience/blood", "Sister’s blood");
            add("doom_days", "Days before the rite closes", 1);
            add("after/quiet_wander", "Wandering chance multiplier (%)", 0, 1000);
            add("after/quiet_prices", "Camp price multiplier (%)", 0, 1000);
            add("after/gangs", "Rival gang multiplier", 1, 100);
            add("after/patrol", "Blood-bound patrol size", 0, 100);
            add("after/patrol_away", "Minimum patrol distance");
        }
        if (key === "threads") {
            add("first", "Fragments for first reward", 1, 6);
            add("whole", "Fragments for final reward", 1, 6);
            effect("old_tongue", "Old tongue bonus");
            percent("cleansing_share", "Cleansing price");
            root.places.forEach((p, i) => add("places/" + i + "/thread", title(p.theme) + " thread", ["Builders", "Goddess", "Wyrm", "Letters"]));
            add("builders_tier", "Builders up to tier", 1, 5);
            add("wyrm_tier", "Wyrm from tier", 1, 5);
            add("priest_reach", "Priest’s tomb reach");
            add("letter_errand", "Letters from errand", 1, 6);
            add("letter_gang_act", "Gang letters from act", 1, 3);
            add("letter_keepers_trust", "Trust for letters", 0, 6);
            add("name_difficulty", "Speaking the name", difficulty);
            add("name_defence", "Defence penalty");
            turns("name_breath_turns", "Breath stopped");
            add("name_fail_dread", "Dread on failure");
            add("name_reach", "Speaking distance");
        }
        if (key === "keepers") {
            add("stones_per_visit", "Seal-stones per visit", 1, 255);
            add("most_sealed", "Maximum trust from sealing", 0, 6);
            add("most_letters", "Maximum trust from letters", 0, 6);
            add("broken_cost", "Trust lost per broken seal", 0, 6);
            add("letter_strength", "Strength lost per letter", 0, 6);
            turns("seal_turns", "Set a seal-stone");
            add("seal_stamina", "Total stamina cost", 0, 255);
            add("mark_trust", "Trust for map marks", 0, 6);
        }
        if (key === "depths") {
            add("wyrm/wakes_within", "Waking distance");
            root.wyrm.heard_at.forEach((_, i) => add("wyrm/heard_at/" + i, "Warning " + (i + 1) + " distance"));
            turns("wyrm/breath_every", "Breath interval");
            add("wyrm/breath_reach", "Breath reach", 1, 100);
            add("wyrm/breath_dread", "Breath dread");
            add("wyrm/breath_hits", "Breath hits");
            add("wyrm/wing_reach", "Wing reach", 1, 100);
            turns("wyrm/wing_every", "Wing interval");
            turns("wyrm/renew_every", "Healing interval");
            add("princess_hits", "Princess’s hits", 1);
            turns("ways/pillar_turns", "Break one pillar");
            add("ways/pillar_stamina", "Stamina per pillar", 0, 255);
            turns("ways/roof_turns", "Escape the collapse");
            add("ways/anchor_reach", "Anchor search reach");
            turns("ways/anchor_turns", "Break one anchor");
            turns("steal/chain_turns", "Strike off the chains");
            add("steal/chain_stamina", "Stamina for the chains", 0, 255);
            add("steal/weight", "Carried weight (tenths of a stone)");
            turns("steal/rises_after", "Pursuit delay");
            turns("end/gather_after", "Arrival delay");
            add("end/her_strength", "Required strength", 0, 6);
            add("end/keepers_trust", "Required trust", 0, 6);
            add("end/keepers", "Sealkeepers", 0, 100);
            add("end/escort", "Blood-bound escort", 0, 100);
            add("end/bargain_reach", "Binding reach");
            turns("end/bargain_turns", "Binding duration");
            add("end/speak_reach", "Speaking distance");
        }
        if (key === "voices") {
            percent("past_looter_percent", "Past looter");
            turns("question_interval", "Question interval");
            turns("scout_interval", "Scouting interval");
            for (const k of ["familiar","trusted","devoted","bitter","salt_anger","binding_anger","return_trust"]) add(k, title(k), 0, 255);
            percent("grudge_lie_percent", "Chance a resentful ghost lies");
            percent("friend_lie_percent", "Chance a friend lies");
            add("release_relief", "Dread relieved on release");
            add("memory_range", "Memory range");
            add("watch_radius", "Watch radius");
            for (const path of [...Object.keys(root.reactions).map(k => "reactions/" + k), "bronze_kind", "bronze_frank"]) {
                tuple(path, ["trust", "attachment", "resentment"].map(s => title(path.split("/").at(-1)) + " · " + s), -255, 255);
            }
            turns("startled_turns", "Startled duration");
            add("gift_relief", "Dread relieved by a gift");
        }
        if (key === "field_talk") {
            add("rich", "Pack value to attract a threat (silver)", 1);
            add("stand", "Stand firm", difficulty);
            add("dread", "Dread on failure", 1);
            turns("turns", "Work shift");
            add("work", "Progress on the door", 1);
            add("reward", "Work reward", ["GlassBeads","AmberBeads","BonePendant","BoneComb","IvoryComb","BronzeMirror","Gem","Chalice","Ring","Brooch"]);
        }
        if (key === "compact") {
            add("share", "Usual share (%)", 1, 99);
            add("bargain", "Bargain", difficulty);
            add("won", "Share on success (%)", 1, 99);
            add("lost", "Share on failure (%)", 1, 99);
            add("extra_work", "Extra work", 1, 39);
            add("kept", "Reputation for keeping the deal", 1, 3);
            add("broken", "Reputation for breaking the deal", -3, -1);
        }
        if (key === "territory") {
            add("buyout_percent", "Buyout (%)", 1, 100);
            add("least_silver", "Minimum buyout (silver)", 1);
            add("most_silver", "Maximum buyout (silver)", 1);
            add("bargain", "Bargain", difficulty);
            turns("talk_turns", "Negotiate");
            add("kept_word", "Reputation for keeping your word", 1, 3);
            add("spell_damage", "Reputation for spell damage", -3, -1);
            add("trespass", "Reputation for trespass", -3, -1);
        }
        return specs;
    }

    function section(key, [first, second]) {
        if (key === "jobs") {
            if (first === "ends" || first === "teaches") return second;
            if (first === "candles" || first === "leaves") return "Corm";
            if (first === "grateful") return "Water";
            if (first === "barley") return "Hand";
        }
        if (key === "story" && first === "errands") return first + "/" + second;
        return Object.hasOwn(groups, first) ? first : "general";
    }

    const ascending = (...values) => values.every((n, i) => !i || n > values[i - 1]);
    const ordered = (a, b) => a <= b;
    const relations = {
        leads: [
            ["buyer/tones/0 buyer/tones/1 buyer/tones/2", ascending, "Each change in tone needs higher regard."],
            ["elven/tiers/0 elven/tiers/1", ordered, "The lowest tier exceeds the highest."],
            ["elven/kinds/0 elven/kinds/1 elven/kinds/2", (a,b,c) => a+b+c > 0, "Give at least one blood type a positive weight."],
            ["blade/hunger/0 blade/hunger/1 blade/hunger/2 blade/hunger/3", ascending, "The four days of hunger must increase."],
            ["gate/rider/0 gate/rider/1", ordered, "The nearest distance exceeds the farthest."],
            ["deep_talk/count/0 deep_talk/count/2", ordered, "The base count exceeds its maximum."],
        ],
        jobs: [["bands/1 bands/2", ascending, "One of their own requires more regard than known."]],
        keepers: [["most_sealed most_letters", (a,b) => a+b === 6, "Trust from sealing and letters must add up to six."]],
        threads: [["first whole", ascending, "The final reward must need more fragments than the first."]],
        compact: [["lost share won", ascending, "The usual share must be between the failed and successful shares."]],
        territory: [["least_silver most_silver", ordered, "The minimum buyout exceeds the maximum."]],
        depths: [["wyrm/heard_at/0 wyrm/heard_at/1 wyrm/heard_at/2 wyrm/heard_at/3",
            (...distances) => ascending(...distances.reverse()), "Put the farthest warning first and the nearest last."]],
    };

    function parse(source, name) {
        const key = B.kind(name), type = "rules/" + key;
        if (!books.includes(key)) throw Error("Choose a quest rules file from data.");
        const {scalars,root,error} = B.readRon(source, name, type);
        if (!matches(root, key)) error("Expected the rules file from data.", 0);
        const specs = schema(key, root);
        const sections = new Map(), index = new Map(), fields = [];
        for (const token of scalars) {
            const path = token.path.join("/");
            if (!specs.has(path)) continue;
            const field = {...token, ...specs.get(path), value:token.original};
            const id = section(key, token.path);
            if (!sections.has(id)) {
                const label = groups[id] ?? "Errand " + (token.path[1] + 1) + " · " + goals[token.path[1]];
                sections.set(id, {key:id, label, fields:[]});
            }
            sections.get(id).fields.push(field);
            fields.push(field);
            index.set(path, field);
        }
        if (!fields.length) error("No editable quest settings.", 0);
        const checks = (relations[key] ?? []).map(([paths, valid, message]) => {
            const rows = paths.split(" ").map(p => index.get(p));
            if (rows.includes(undefined)) error("Missing a required setting in " + paths, 0);
            return {rows, valid, message};
        });
        return {source, name, type, fields, groups:[...sections.values()], checks};
    }

    function inspect(book, field) {
        const {value, min, max, options} = field;
        if (options) return options.includes(value) ? "" : "Choose one of the listed values.";
        if (!/^(0|-?[1-9]\d*)$/.test(value) || Number(value) < min || Number(value) > max) {
            return "Enter a whole number from " + min + " to " + max + ".";
        }
        for (const {rows, valid, message} of book.checks) {
            if (rows.includes(field) && !valid(...rows.map(f => Number(f.value)))) return message;
        }
        return "";
    }

    function write(book) {
        let out = "", start = 0;
        for (const field of book.fields) {
            const problem = inspect(book, field);
            if (problem) throw Error(field.label + " · " + problem);
            if (field.value === field.original) continue;
            out += book.source.slice(start, field.start) + field.value;
            start = field.end;
        }
        return out + book.source.slice(start);
    }
    const changed = book => book.fields.some(f => f.value !== f.original);
    return {books, isRules, parse, write, changed, inspect};
})();
if (typeof module !== "undefined") module.exports = QuestRules;
