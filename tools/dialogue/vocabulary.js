// What the rules let a branch ask for and do, in plain words. The names on
// the left are the game's own (`Who`, `If` and `Does` in talk.rs and the
// lists they use). test.js compares them with the Rust source, so a name
// added there has to be described here.
"use strict";
const Vocabulary = (() => {
    // Names come from names.ron where `term` is given.
    const who = {
        Fighter: {name: "Varashi", term: "fighter", face: "varashi"},
        Lover: {name: "Vergevil", term: "lover", face: "vergevil"},
        Diggers: {name: "The old diggers", person: "diggers", face: "diggers"},
        Witch: {name: "The witch", person: "witch", face: "witch"},
        Sorceress: {name: "Ysveth, the veiled buyer", term: "sorceress", face: "ysveth_veiled"},
        Guide: {name: "Radnar", term: "guide", face: "radnar"},
        Smith: {name: "The smith", person: "smith", face: "smith"},
        Blade: {name: "Radnar, in the sword", term: "guide", note: "in the sword", face: "speaking_blade"},
        Elder: {name: "The elder below", term: "hollow_elder", face: "hollow_elder"},
        King: {name: "The ghoul king", term: "court_king", face: "ghoul_king"},
        Lighter: {name: "The lamplighter", term: "hollow_boy", face: "hollow_boy"},
        Clerk: {name: "The hiring clerk", person: "hiring", face: "hiring"},
        Keepers: {name: "The Sealkeepers", person: "keepers", face: "keepers"},
        Chamberlain: {name: "The chamberlain", term: "chamberlain", face: "chamberlain"},
        Claimant: {name: "Ysveth, at the end", term: "sorceress", note: "at the end", face: "ysveth"},
        Doorkeeper: {name: "The two at the last door", face: "keepers"},
        Wyrm: {name: "The Wyrm", term: "wyrm", face: "wyrm"},
        Maelis: {name: "Maelis", term: "princess_short", face: "maelis"},
    };

    const lists = {
        Stage: {
            Unasked: "nobody has asked yet", Search: "he is in the tomb", Found: "found, on the way home",
            Home: "home, first day", Cursed: "cursed, walks at night", Gone: "walked back to the tomb",
            Yours: "the looter took his place", Cured: "cured", Cold: "the bride’s coffin broken",
            Thread: "bound with the red thread", Parted: "Varashi saw the thread", Lost: "both lost in the tomb",
            Died: "he died before home", Fell: "he died after the cure", Widowed: "Varashi died first",
            Taken: "the looter died in his place",
        },
        Known: {
            Name: "the bride’s name", Grave: "where the bride lies", Bones: "the bride’s bones were taken up",
            Salve: "the witch’s salve was used", Severed: "the rite was used", Step: "Varashi’s step was learned",
        },
        Background: Object.fromEntries(["Thief", "Ranger", "Warrior", "Knight", "Barbarian", "Mage",
            "Sorcerer", "Gravedigger", "Necromancer"].map(k => [k, k.toLowerCase()])),
        Elven: {
            Unseen: "no elven cup seen", Seen: "a cup seen, he has not heard", Wanted: "he wants blood for it",
            Told: "he has said what for", Last: "he searched, he is the last", Failed: "the search failed",
        },
        Blood: {Human: "human blood", Animal: "animal blood", Elf: "elven blood"},
        Steel: {
            Unfound: "no piece seen", Pieces: "a piece was seen", Read: "Hild has read a piece",
            Nordic: "forged, unawakened", Blood: "awakened with blood", Elven: "awakened by Radnar", Broken: "broken",
        },
        People: {
            Unmet: "not met", Met: "sat down with them", Hunted: "told who goes missing",
            Bargain: "the king will try the walking dead", Peace: "peace", Slain: "the king is dead",
            Sold: "sold to a crew",
        },
        Gate: {
            Open: "not settled", Faced: "she was told to her face", Given: "she was named", Silver: "she paid for silence",
        },
        Clue: {Letter: "the letter", Key: "the key", Body: "the body"},
        Place: {
            Slab: "through the slab", Hall: "in the last hall", Dark: "elsewhere underground",
            Sky: "under the open sky", Fire: "at the king’s fire",
        },
        Skill: Object.fromEntries(["Might", "Melee", "Toil", "Stealth", "Marksmanship", "Dodge", "Packing",
            "Brawn", "Stamina", "Lore", "Crafting", "Witchcraft", "Detection", "Healing", "Poisons", "Bargain",
            "Guts", "Empathy"].map(k => [k, k])),
        Difficulty: {Easy: "Easy", Standard: "Standard", Hard: "Hard", Severe: "Severe", Heroic: "Heroic"},
        // Only these are ever asked for.
        ItemKind: {HungryBlade: "the hungry sword", SpeakingBlade: "the speaking sword", DungeonBlade: "the Dungeon Blade", GateLetter: "the letter from the castle"},
    };

    // `takes`: what goes in the brackets. many = some names of a list,
    // one = one name, number, node, riddle, beat, conditions. `not` is the
    // condition that is true exactly when this one is false.
    const conditions = {
        Heard: {label: "This was said before", takes: "node", group: "Talk"},
        Unheard: {label: "This was not said yet", takes: "node", group: "Talk", not: "Heard"},
        Away: {label: "Said on an earlier visit to camp", takes: "node", group: "Talk"},
        Answered: {label: "This riddle was answered", takes: "riddle", group: "Talk"},
        Unanswered: {label: "This riddle was not answered", takes: "riddle", group: "Talk", not: "Answered"},
        Any: {label: "One of these is enough", takes: "conditions", group: "Talk"},
        AtLeast: {label: "The speaker’s regard is at least", takes: "number", max: 10, group: "The looter"},
        Below: {label: "The speaker’s regard is below", takes: "number", max: 10, group: "The looter", not: "AtLeast"},
        Class: {label: "The looter is a", takes: "many", of: "Background", group: "The looter"},
        Before: {label: "This story beat has not happened", takes: "beat", group: "The story", not: "After"},
        After: {label: "This story beat has happened", takes: "beat", group: "The story"},
        Unveiled: {label: "Ysveth has shown her face", group: "The story"},
        Trusted: {label: "The Sealkeepers’ trust is at least", takes: "number", max: 20, group: "The story"},
        PrincessLives: {label: "Maelis can still be brought home", group: "The story", not: "PrincessGone"},
        PrincessGone: {label: "Maelis can no longer be brought home", group: "The story"},
        WyrmLives: {label: "The Wyrm lives", group: "The story"},
        WyrmGone: {label: "The Wyrm is ended", group: "The story"},
        SisterLoose: {label: "Ysveth is still at large", group: "The story"},
        SisterDead: {label: "Ysveth was beaten", group: "The story"},
        SisterCrowned: {label: "Ysveth took the Wyrm’s place", group: "The story"},
        At: {label: "The talk is held", takes: "many", of: "Place", group: "The Wyrm and Maelis"},
        Owed: {label: "The Wyrm owes a true answer", group: "The Wyrm and Maelis"},
        HandsLeft: {label: "One of the Wyrm’s hands still stands", group: "The Wyrm and Maelis"},
        TrueName: {label: "The Wyrm’s whole name is known", group: "The Wyrm and Maelis"},
        Stage: {label: "The quest for Vergevil is at", takes: "many", of: "Stage", group: "For Vergevil"},
        Knows: {label: "The looter has", takes: "one", of: "Known", group: "For Vergevil"},
        Lacks: {label: "The looter does not have", takes: "one", of: "Known", group: "For Vergevil", not: "Knows"},
        Elven: {label: "Radnar’s quest is at", takes: "many", of: "Elven", group: "The elven cup"},
        Skins: {label: "Skins of blood Radnar has had, exactly", takes: "number", max: 3, group: "The elven cup"},
        Carries: {label: "The pack holds a skin of", takes: "one", of: "Blood", group: "The elven cup"},
        Without: {label: "The pack holds no skin of", takes: "one", of: "Blood", group: "The elven cup", not: "Carries"},
        CarriesOther: {label: "The pack holds blood that is not elven", group: "The elven cup"},
        Honest: {label: "Every skin was what it was said to be", group: "The elven cup", not: "Cheated"},
        Cheated: {label: "Radnar was given false blood", group: "The elven cup"},
        Untaught: {label: "Radnar’s two spells are not learned yet", group: "The elven cup"},
        Blade: {label: "The Dungeon Blade is", takes: "many", of: "Steel", group: "The Dungeon Blade"},
        Pieces: {label: "Pieces of the blade in the pack, at least", takes: "number", max: 9, group: "The Dungeon Blade"},
        PiecesUnder: {label: "Pieces of the blade in the pack, fewer than", takes: "number", max: 9, group: "The Dungeon Blade", not: "Pieces"},
        Hammer: {label: "The king’s hammer is carried", group: "The Dungeon Blade"},
        Holds: {label: "The looter carries", takes: "one", of: "ItemKind", group: "The Dungeon Blade"},
        People: {label: "With the people below, it stands at", takes: "many", of: "People", group: "The people below"},
        OilDue: {label: "The elder has not filled a flask today", group: "The people below"},
        WaysUnknown: {label: "The elder has not drawn the passages", group: "The people below"},
        WaysUnsold: {label: "The lamplighter has not drawn the passages", group: "The people below"},
        GraveGood: {label: "The pack holds something buried with somebody", group: "The people below"},
        TableFull: {label: "The king has had what he asked for", group: "The people below"},
        TableHungry: {label: "The king is still waiting to be served", group: "The people below", not: "TableFull"},
        ShareDue: {label: "The share for the lit room is ready", group: "The people below"},
        Gate: {label: "The matter of the castle gate is", takes: "many", of: "Gate", group: "The castle gate"},
        Clue: {label: "The looter knows of", takes: "one", of: "Clue", group: "The castle gate"},
        KnowsWho: {label: "The looter knows who opened the gate", group: "The castle gate"},
        KnowsNotWho: {label: "The looter does not know who opened the gate", group: "The castle gate", not: "KnowsWho"},
        Proof: {label: "There is proof enough for the chamberlain", group: "The castle gate"},
    };

    const deeds = {
        Take: ["Accept the search for Vergevil", "Fighter"],
        SetOut: ["Varashi comes along for nothing", "Fighter"],
        HearName: ["Learn the bride’s name", "Lover"],
        HearGrave: ["Learn where the bride lies", "Diggers"],
        Salve: ["Buy the witch’s salve", "Witch"],
        Thread: ["Bind Vergevil with the red thread", "Sorceress"],
        Lesson: ["Learn Varashi’s step", "Fighter"],
        Pair: ["Hire Varashi and Vergevil together", "Fighter"],
        TeachPour: ["Radnar asks for blood and teaches pouring", "Guide"],
        GiveElf: ["Give Radnar elven blood", "Guide"],
        GiveFalse: ["Give Radnar false blood", "Guide"],
        FalseCaught: ["Radnar catches the false blood", "Guide"],
        SellHer: ["Sell the elven blood to Ysveth", "Sorceress"],
        Search: ["Radnar’s search finds him alone", "Guide"],
        SearchFails: ["Radnar’s search fails", "Guide"],
        LearnSpells: ["Learn Radnar’s two spells", "Guide"],
        ReadPiece: ["Hild reads a piece of the blade", "Smith"],
        TakeHild: ["Hild comes along to the forge", "Smith"],
        ImbueBlood: ["Ysveth awakens the blade with blood", "Sorceress"],
        ImbueElf: ["Radnar goes into the blade", "Guide"],
        ListenThrough: ["Radnar listens through a wall", "Blade"],
        FreeHim: ["Break the Dungeon Blade and free Radnar", "Blade"],
        SitDown: ["Sit down with the people below", "Elder"],
        HearCourt: ["Hear who is going missing", "Elder"],
        ShowWays: ["The elder draws the passages", "Elder"],
        OilGift: ["The elder fills a flask", "Elder"],
        GiveBack: ["Give a grave good back", "Elder"],
        KingAgrees: ["The king agrees to try the walking dead", "King"],
        KingPleased: ["The king is satisfied, and there is peace", "King"],
        Duel: ["The king fights", "King"],
        TheirLamp: ["Be given their lamp", "Elder"],
        SellThem: ["Sell the lit room to a crew", "Clerk"],
        TakeShare: ["Take the share for the lit room", "Clerk"],
        BuyOil: ["Buy oil from the lamplighter", "Lighter"],
        BuyWays: ["Buy the passages from the lamplighter", "Lighter"],
        SellPaper: ["Sell the castle’s letter to Ysveth", "Sorceress"],
        Face: ["Tell Ysveth to her face", "Sorceress"],
        TakeSilver: ["Take Ysveth’s silver", "Sorceress"],
        GiveHer: ["Name Ysveth to the chamberlain", "Chamberlain"],
        StandWithHer: ["Stand by Ysveth", "Claimant"],
        Refuse: ["Refuse Ysveth", "Claimant"],
        LetBy: ["The two at the door let the looter by", "Doorkeeper"],
        BarTheWay: ["The two at the door bar the way", "Doorkeeper"],
        Right: ["The right answer to a riddle", "Wyrm"],
        Wrong: ["A wrong answer to a riddle", "Wyrm"],
        Tell: ["The Wyrm tells one true thing", "Wyrm"],
        TellNails: ["The Wyrm tells of the spikes", "Wyrm"],
        Stump: ["A riddle the Wyrm cannot answer", "Wyrm"],
        Begin: ["The Wyrm begins its count", "Wyrm"],
        Steady: ["Maelis steadies the looter", "Maelis"],
    };

    // The rules look these up by name, so they can be rewritten and moved
    // but not removed.
    const fixed = ["gate_you", "mae_never", "mae_slept", "mae_what", "mae_written", "rad_ask", "snuff_peg",
        "threlk_letter", "threlk_night", "wy_h2", "wy_open", "wy_owe", "wy_s1", "wy_s3", "wy_t_breath",
        "wy_t_hands", "wy_t_her", "wy_t_holds"];

    // What the game puts in, and what the preview shows for it.
    const slots = {price: "40", thing: "bronze cup", left: "two", hand: "one of my own", field: "the near field"};
    const regard = {Fighter: 4, Lover: 6, Diggers: 5, Witch: 4, Sorceress: 3, Guide: 5, Smith: 5, Blade: 5,
        Elder: 4, King: 4, Lighter: 6, Clerk: 5, Keepers: 5, Chamberlain: 4, Claimant: 3, Doorkeeper: 5, Wyrm: 5, Maelis: 5};
    const limits = {ask: 84, answer: 760, then: 7};
    return {who, lists, conditions, deeds, fixed, slots, regard, limits};
})();
if (typeof module !== "undefined") module.exports = Vocabulary;
