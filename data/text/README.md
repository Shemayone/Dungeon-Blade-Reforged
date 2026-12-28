# Game text

The [Dialogue desk](../../tools/dialogue/README.md) opens every text file here. Choose the checkout or its `data` folder for the **Quests** tab to include the rules as well. Text files and rule files often have the same name. The path above each form shows where changes go.

All player-facing prose for Dungeon Blade: lore, rumours, whispers, signs, and the descriptions of items, creatures, structures, places and camp folk. The files are RON, as the design document's technical section asks for content under `data/`, so the content loader from milestone 8 can read them with serde and `include_str!`.

| File | What it holds |
| --- | --- |
| `dig.ron` | Shovel commands, refusal lines and results. `{x}` and `{y}` locate the entrance. |
| `secrets.ron` | Wall cache discoveries, descriptions, passing clues with `{dir}` and Use commands before and after the stone is removed. |
| `disturbance.ron` | Cairn meter, warning, defender arrivals, poltergeist throws with `{item}`, stones, bones and fading. |
| `burials.ron` | Names and signs in burial kind, wealth and trap order. `{kind}` names the burial and `{way}` gives the bearing from the open decoy to the true coffin. |
| `raids.ron` | The journal heading, warnings, raid accounts, trail marks and messages when a crew departs, descends or finishes its work. Use `{gang}`, `{leader}` and `{place}` for the crew, speaker and destination. |
| `names.ron` | The setting's proper names (`terms`) and the tables generated names come from: the dead, the living, gangs, fields, notable pieces, and the four pieces of the Wyrm's true name |
| `meetings.ron` | Each speaker has an opening `line`, optional player `reply` and spoken `follow`. Use `{looter}`, `{name}` for the speaker and `{fee}` for the guide. The [offline editor](../../tools/dialogue/README.md) previews these and other dialogue files. Restart the debug game to try revised introductions. |
| `cart.ron` | The ride into camp. Each page has a speech, a tip and up to three replies. A reply is a pair of words and `Some(Page)` or `None` to leave. The first reply leads through the three lessons. `Index` opens any of them. Use `{looter}` and `{field}` in speech and replies, and default key names such as `{X}` in tips. The arrival log takes `{looter}`, `{background}` and `{silver}`. |
| `tutorial.ron` | The invitation uses `{fee}` in whole silver. The first lesson uses `{way}` for local directions. The country map lesson uses `{field}` and `{duration}` for the first field and the walk from camp. Each lesson needs a title, speech and four pairs of controls and explanations. Write a rebindable key by its default name in braces, such as `{X}`. Review links use `{topic}`. The `advice` record supplies the free questions, answers and the invitation to find the guide by the alehouse. Its `ride` reply opens the cart index. |
| `mood.ron` | Five mood labels, the check modifier and the meal preview with `{before}`, `{after}`, `{modifier}`, `{old}` and `{new}`. In `camp.ron`, the character sheet takes `{feeling}`, `{score}` and `{modifier}`. The five bedroll lines cover sleep, confirmation, bleeding, cancellation and waking. |
| `menu.ron` | The right-click menu: where a thing can go, fire and oil, bandages, testaments and scrolls, and the titles over bare ground. Keep a label under about fifty letters; what it costs or why it is barred goes in the note. |
| `beer.ron` | Vessel names and drink actions. In `camp.ron`, `fare` holds the matching menu labels, notes and serving lines. Use `{meal}` for the preview and `{drinks}` for skin capacity. |
| `road.ron` | Twelve periods from early morning to before dawn. The clock uses `{day}` and `{period}`, the recovery estimate uses `{time}`. `camp.ron` uses `{duration}` for journeys and drinking, plus `{period}` and `{scene}` on arrival. |
| `country.ron` | The map of the country: each ground and what is said of it, the names along the land (proper names are `[terms]` from `names.ron`), who is met and where, the answers (`asks`), how they end (`ends`), and every label of the screen. `road.ron` holds the opening line of each meeting and the endings the first answers share. `pay` uses `{silver}`, `found` `{name}` and `{kind}`, `home_again` `{clock}` and `{duration}`. |
| `remains.ron` | What the dead of a grave answer about themselves and what their bones show, by trade, death, burial and fear, for the later graves and the Bronze Age ones, and the lines of those with a name |
| `landmarks.ron` | The stone circle and the ruined tower: their names, what the map says of each, their pieces, and what is said on counting, digging, climbing and sleeping there |
| `odrun.ron` | The dead master of melee: the Leads page, what the log says of her, her sword and her greetings. What is said about her and by her is in `leads.ron`, her lines as a trainer in `trainers.ron` |
| `jobs.ron` | The jobs of the village: their clues on the Leads page, what lies in the barrows for them, and what the villagers say first about news, to a looter they shun and to one they like. The conversations are in `leads.ron` |
| `wanderers.ron` | Field workers' captions, greetings and answers, including the probing rod. The named company on the first field uses terms from `names.ron`. |
| `field_talk.ron` | First-field offers and demands. Keep `{name}`, `{item}`, `{turns}`, `{reward}` and `{dread}` for the speaker, the demanded item, the length of the shift, the payment and the risk of refusal. |
| `trainers.ron` | What every trainer says when asked for a lesson, after one, when there is no more to teach and while they will not teach yet |
| `delves.ron` | The twelve kept houses: their names, what the map says of each, the lines on seeing, hearing of, reaching and entering one and on lifting what is kept there |
| `wayside.ron` | The lone tombs (their names, what the map says of each, and the lines on seeing, hearing of and entering one) and the herbs, with what is said on picking and using them |
| `status.ron` | One row per state of the looter, keyed by `Status::id`: name, what it is, what it does, how it ends. The rules fill the slots, so write no number here. A line that begins `{?flag}` shows only when that flag is set, and an empty `name` takes the name of the spell or rite. |
| `recovery.ron` | Natural healing, serious wound improvement and healing draught messages use `{place}` for the wound location. |
| `varashi.ron` | The hiring board introduction, contract, combat and skill summaries and training. The orders screen reuses these stats. Keep all the placeholders for the numbers. Keep `{wage}`, `{share}`, `{now}`, `{next}`, `{cost}` and `{points}`. |
| `leads.ron` | The Leads page and the talk behind it. The [offline editor](../../tools/dialogue/README.md) shows the talk as a map and changes its branches. `quests` has a clue for each stage. `talk` is a tree: each node is one exchange with an `ask` and an `answer`, and `then` names what can be said next. The header of the file explains every field. `{field}`, `{what}`, `{giver}`, `{n}` and `{skill}` are filled in. The dialogue desk opens this file. |
| `elven.ron` | The elven cup: Radnar's clues on the Leads page and what he says first at each stage, the names of vessels of blood, and every line about pouring. `{vessel}` is the vessel poured into, `{n}` a number. |
| `blade.ron` | The Dungeon Blade: clues on the Leads page, the names and letters of the three pieces, what Hild says below ground, what Radnar says and shouts from inside the sword, and every line about the forge and about the sword's hunger. `{way}` is a compass direction, `{left}` the heats still to come. |
| `below.ron` | The people below: the entry on the Leads page at each stage, how Aunt Taper, the king of the ghouls and Snuff greet the looter, what is said and seen in the two rooms, and every line about the skulls, the lamps and the court. `{field}` is the field with their maze, `{left}` the servings still to come. |
| `gate.ron` | Who opened the gate: the entry on the Leads page at each stage, how the chamberlain, the two Sealkeepers in the door and the buyer at the end greet the looter, the pages written when something is found, how she ends, and every line of the last fight. |
| `deep_talk.ron` | The Wyrm and the princess, who can both be spoken with at the end: who is speaking and where, how each greets the looter there, the way to her and back at the king's fire, and the lines when the Wyrm knocks, waits, counts and gets up. The riddles and everything else they say are `Wyrm` and `Maelis` in `leads.ron`. |
| `story.ron` | Story beats, journal and errands. The `guard` record supplies the red pavilion summons with or without a mask. Preserve `{looter}` and the `guard_message` journal ID. Under `patron.dialogue`, each checked exchange has a reply, success and failure entries, a follow-up question and a further answer. Keep entry IDs stable across saves. The handover uses `{offer}` and `{price}`. |
| `conversations.ron` | Key each visit by the person's ID in `camp.ron`. Give the speaker a service reply, a free question and a checked reply with two permanent journal IDs. The answers of passers-by, old hands, visiting crews and the bench are in `temperaments.ron`. |
| `temperaments.ron` | How people without a fixed name talk: three temperaments for each class (burglars in camp and on the moor) and four for everyone else (hired hands, crew leaders, cultists, scavengers, the bench). The file's own notes explain each entry and its slots. The order of the entries decides who has which, so add nothing in between. |
| `burglars.ron` | Passing burglars and peaceful crews share these numbered trade, rumour and recruitment replies. Keep the slots `{name}`, `{price}`, `{item}`, `{trade}`, `{extra}`, `{percent}` and `{news}`. The share notices cover homecoming, each payout and the deduction at the counter. The `silver` responses use `{total}`, `{due}`, `{offer}`, `{funds}` and `{visits}` to settle the coin found together. The `goods` replies use `{kept}`, `{more}`, `{item}` and `{price}` to list unsold finds and confirm a payment in kind. |
| `hints.ron` | `prologue` names the two films and their controls. `tips` keeps the six legacy advice slots. `firsts` holds one-time messages. The `pack` section holds persistent controls, drop guidance and feedback for an already tightly packed bag. |
| `lore.ron` | 28 lore fragments across the three acts, tomb inscriptions, clues for the "name of the dead" puzzle, sealed testament results by band, and the four endings |
| `rumours.ron` | Fact rumours by fact kind (filled with true or false values from the field), idle talk, and story rumours by act |
| `voices.ron` | Shared questions, replies and each era’s overrides, lives and murmurs. Keep the order of lives stable for saved games. The Bronze names use matching `name_0`, `name_1` and `name_2` keys. Each question needs kind, frank and cruel replies and warm, plain and cold responses. |
| `whispers.ron` | What whisperers say: attaching, hints by fact kind, their own name, the player's past deaths, stolen goods, murmurs, high-dread lines, leaving, and false sounds |
| `parley.ron` | What looter gangs say: the leader's opening by mood, and the answers to talk, payment, haggling, refusal, threats, help and questions. Slots `{gang}`, `{leader}`, `{hurt}`, `{demand}`, `{dir}`, `{what}` |
| `restock.ron` | What a room that changed behind the looter says when they come back to it, what gangs chalk on a wall, and what the camp says of the days away. Slots `{gang}`, `{leader}`, `{n}`, `{mound}` |
| `cult.ron` | What tomb cultists say when met: the same lists as `parley.ron` in the cult's voice |
| `bands.ron` | Cult cell names and titles, rites, trade and standing; the whole of the scavenger. Slots `{leader}`, `{name}`, `{item}`, `{price}`, `{mound}`, `{state}`, `{n}` |
| `signs.ron` | Wandering results that are not creatures, by place, with a flag for signs that raise dread |
| `creatures.ron` | The 41 bestiary entries including the barrow rat, the Bogwalker, the four animals of the woods and the six dead of `barrow_dead.ron`, with examine text, tell, lore and counter, heard sounds, death line, and barks for the living |
| `wildlife.ron` | What is seen and said of the animals of the woods: a herd breaking, a boar's warning and charge, a fox with a rabbit, butchering, and meat raw, roast and turned |
| `spots.ron` | The small places of the open country: the name and look of each, the line when it first comes into view, and what is said when it is gone over |
| `bushcraft.ron` | What is seen and said of living out in the open country: wood, fires, lean-tos, food from the undergrowth and the water, the cold, and a night out |
| `craft.ron` | What is to be seen on jewelry, vessels, jars, figures and masks: shapes, stones and their cuts, patterns, pictures and what they recall, letters and wear. Its header explains the slots and which shapes a line fits |
| `artifacts.ron` | What is said about the twelve artifacts of the kept houses: when one is used, and when one that is worn does its work |
| `barrow_dead.ron` | What is said when the six dead of `data/barrow_dead.ron` stir, find somebody and fall, and what a howl, a cry, water, meat and a split shield do |
| `oddments.ron` | What is said about the smaller grave goods that do something: the bell, the papers, the locked box, the game, the toy horse, the small god, the dice |
| `items.ron` | Every item kind in `entity.rs` today plus the items the design adds (rope, crowbar, chalk, alarm line, spikes, packs, brews, grave goods), with unidentified names and notable-piece histories |
| `places.ron` | Structures and obstacles with their before and after text, mound sizes and states, district themes, and terrain |
| `camp.ron` | The nine camp folk with greetings, lines for marked customers, idle talk and farewells; carousing nights; epitaphs |

## Two kinds of placeholder

`[term]` is a proper name from `terms` in `names.ron`. Text never spells out the realm, the villain, the sisters, the factions or the gods, so that when Petr's setting file arrives a rename is one line in `names.ron`. Every term has a lower-case form that starts with "the" where English needs it, and a `_cap` form for the start of a sentence where one is used.

`{slot}` is filled by the game at run time. The slots in use:

| Slot | Value | Used in |
| --- | --- | --- |
| `{dir}`, `{direction}` | A direction phrase: "to the east", "behind you", "somewhere below", or for the surface "east of the split stone" | signs, whispers, creatures, rumours |
| `{mound}` | A mound named by a landmark: "the cairn by the split stone" | rumours |
| `{state}` | A mound state phrase: "still sealed", "dug out already", "fallen in" | rumours |
| `{district}` | A district name from `places.ron` | rumours |
| `{place}` | A room or district a fact is about: "the long hall under the twin barrows" | rumours, whispers, camp |
| `{creature}`, `{tell}`, `{counter}` | A creature's name, its tell, and the counter from its lore | rumours |
| `{boss}`, `{weakness}` | A barrow lord's name and weakness | rumours, lore |
| `{gang}` | A gang name from `names.ron` | rumours |
| `{dead}` | A dead name: a tomb's owner, a whisperer, or a dead looter in rumours | lore, rumours, whispers |
| `{epithet}`, `{lineage}`, `{rank}`, `{goods}` | Parts of a dead person's name, their burial rank, a grave good noun | lore inscriptions, whispers |
| `{part}`, `{ordinal}` | One of the three parts of a sealed tomb owner's name, and first, second or third | lore name clues |
| `{trap}` | A trap described in a few words: "a pit with a closing lid" | rumours, whispers |
| `{occupant}`, `{tomb}` | A room's occupant with its article, and a tomb named by its owner | whispers |
| `{item}` | An item the player carries | whispers, camp |
| `{dead_pc}`, `{killer}` | An earlier player character and what killed them | whispers, camp |
| `{name}`, `{carried}`, `{earned}` | The looter, the value carried at death, the silver brought home in life | camp epitaphs |
| `{owner}`, `{noun}`, `{adjective}`, `{leader}` | Notable piece and gang name parts | names, items |

A sentence-initial slot, such as `{occupant} {dir}.`, is capitalised by the game.

## How the systems use the text

Rumours and whispers state facts about the real generated field, as the design document requires. The game picks a fact kind, decides whether this telling is true, fills the slots with true or false values, and picks any text for that kind. The wording is the same either way. Lines in `high_dread` and `false_sounds` are never true and are only used at high dread.

Lore fragments with `name_part` each carry one piece of `[wyrm_true_name]`. The four pieces are placed in act 2 and act 3 fragments, so assembling the name with Lore is the non-sorcerous key to the deep.

Sealed testaments follow the d20 bands of the barrow design document. With a successful Lore check before breaking the seal, the game shows an `omen_good` or `omen_bad` line.

## Schema

The files parse with `ron` 0.8 and serde into these types. The milestone 8 loader can take them as they are. Fields with `#[serde(default)]` may be left out; an `Option` is written `Some(..)`.

```rust
struct Names {
    terms: BTreeMap<String, String>,
    wyrm_name_parts: Vec<String>,
    field_names: Vec<String>,
    dead_given: Vec<String>, dead_epithets: Vec<String>, dead_lineages: Vec<String>,
    living_given: Vec<String>, living_bynames: Vec<String>, gang_names: Vec<String>,
    notable_patterns: Vec<String>, notable_adjectives: Vec<String>, notable_places: Vec<String>,
}

enum Medium { Inscription, Tablet, Letter, Scroll, Graffito, Fresco, Journal }
struct Fragment { id: String, act: u8, medium: Medium, title: String, text: String,
                  #[serde(default)] name_part: Option<u8> }
struct Testaments { omen_good: Vec<String>, omen_bad: Vec<String>, curse: Vec<String>,
                    affliction: Vec<String>, stir: Vec<String>, dust: Vec<String>,
                    fragment: Vec<String>, map: Vec<String>, boss_secret: Vec<String>,
                    blessing: Vec<String>, skill_point: Vec<String> }
struct Ending { id: String, title: String, text: String }
struct Lore { fragments: Vec<Fragment>, inscriptions: Vec<String>, name_clues: Vec<String>,
              testaments: Testaments, endings: Vec<Ending> }

enum FactKind { MoundState, MoundEntrance, MoundRich, Restless, DistrictTheme, CreatureTell,
                BossName, BossWeakness, GangWhereabouts, LooterBody, Cache, Trap, SecretDoor,
                NextRoom, WayOut }
struct FactRumour { fact: FactKind, text: String }
struct StoryRumour { act: u8, text: String }
struct Rumours { facts: Vec<FactRumour>, idle: Vec<String>, story: Vec<StoryRumour> }

struct Hint { fact: FactKind, text: String }
struct Whispers { attach: Vec<String>, hints: Vec<Hint>, owner: Vec<String>,
                  past_death: Vec<String>, stolen: Vec<String>, murmur: Vec<String>,
                  high_dread: Vec<String>, leave: Vec<String>, follows_to_camp: Vec<String>,
                  false_sounds: Vec<String> }

enum Where { Surface, Night, Ossuary, KinVaults, KeepersQuarters, DrownedHalls, Shrine,
             WarriorsRest, KingsRow, OldDiggings, Deep }
struct Sign { text: String, places: Vec<Where>, dread: bool }   // empty places: anywhere below
struct Signs { signs: Vec<Sign> }

enum Family { Vermin, RisenDead, Spirit, Construct, Hazard, Living, Villain }
struct Creature { id: String, name: String, plural: String, family: Family, tier: u8,
                  examine: String, tell: String, lore: String, heard: Vec<String>,
                  death: String, #[serde(default)] barks: Vec<String> }
struct Creatures { creatures: Vec<Creature> }

struct Item { id: String, name: String, plural: String, noun: String, examine: String,
              #[serde(default)] unidentified: Option<String> }
struct Items { items: Vec<Item>, notable_histories: Vec<String>, wanted_back: Vec<String> }

struct Structure { id: String, name: String, examine: String, changed: String }
struct Mound { id: String, name: String, examine: String }
struct MoundState { id: String, examine: String }
struct District { id: String, name: String, enter: String, examine: String }
struct Terrain { id: String, examine: String }
struct Places { structures: Vec<Structure>, mound_sizes: Vec<Mound>,
                mound_states: Vec<MoundState>, districts: Vec<District>, terrain: Vec<Terrain> }

struct Person { id: String, place: String, name: String, examine: String,
                greetings: Vec<String>, marked: Vec<String>, idle: Vec<String>,
                farewells: Vec<String> }
struct Hireling { hired: Vec<String>, afraid: Vec<String>, hurt: Vec<String>,
                  flees: Vec<String>, content: Vec<String> }
struct Carousing { modest: Vec<String>, generous: Vec<String>, ruinous: Vec<String> }
struct Camp { arrival: Vec<String>, people: Vec<Person>, hireling: Hireling,
              carousing: Carousing, epitaphs: Vec<String> }
```

The loader should also check that every `[term]` exists in `names.ron`, that no term's value appears spelled out in other files, that every `name_part` index from 0 to 3 is present, and that the pieces join to `[wyrm_true_name]`. All of these hold today.

## Ids that match the code

Item ids are the `ItemKind` variants of `entity.rs` in snake case (`two_handed_sword`, `oil_lamp`, `gem_ring`). Structure ids `statue`, `chest`, `sarcophagus` and `door` match `StructureKind`, and creature id `rat` matches `ActorKind::Rat`; their texts here are new versions of the one-line descriptions in the code. Everything else is ahead of the code and uses the names of the design documents.

## Tone

Gritty sword and sorcery. Short, concrete sentences; dry humour from the living; dread from the dead. The text never uses names, maps or text from the Barrowmaze module, which was a tone reference only.
