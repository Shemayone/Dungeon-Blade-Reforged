# Dungeon Blade Reforged: the handout for agents

This file is for any agent (Claude, Codex or another) picking up work on this repository. It says what the game is, where everything lives, how to build, test and release it, the rules the project keeps, and the mistakes that have cost time before. Read it whole before your first change; after that, use it as a map.

It is kept current by whoever changes the things it describes. If you add a module, a data file, a test, a smoke scenario or a pipeline step, add a line here in the same pull request.

Other documents, and what each is for:

| Document | Read it for |
| --- | --- |
| `README.md` | What a player sees: download, first steps, keys, building from source |
| `AGENTS.md` (this file) | How the project works, for whoever changes it |
| `docs/HANDOUT.md` | The plan that finished milestones 12 to 14: each part's requirements, the decisions on open questions (section 9), the owed backlog (section 8), and the decision log of every part (section 12) |
| `docs/HISTORY.md` | How the game was built, milestone by milestone, as the README told it at the time |
| `data/README.md`, `data/text/README.md`, `data/stamps/README.md`, `data/fields/README.md`, `data/tombs/README.md` | The formats of the data files |
| `godot/art/ART.md` | Every sprite sheet, its frames and where it came from |
| `godot/audio/README.md`, `godot/audio/sounds.json` | Every sound, its bus, loop and what plays it |
| `docs/grubstake.md` | The walkable tent town that is the camp |
| Game design document (Claude Doc) | The rules, numbers, bestiary, items and economy, and the technical specification. Its Design tab ends with the Implementation log: <https://claude.ai/artifact/SqBhxzysRsunSSRD2BVfqc> |
| Generated barrow mazes design document (Claude Doc) | The field and maze generator: districts, burial ranks, testaments: <https://claude.ai/artifact/6mu24UVhvAN71rXx97uSoj> |

If you cannot open the Claude Docs, everything you need to keep building is in this repository: the rules are in the code and its tests, the numbers in `data/`, and the decisions in `docs/HANDOUT.md` sections 9 and 12.

## Contents

1. [What the game is](#1-what-the-game-is)
2. [Where the project stands](#2-where-the-project-stands)
3. [Ground rules](#3-ground-rules)
4. [The repository](#4-the-repository)
5. [How the simulation works](#5-how-the-simulation-works)
6. [The core, module by module](#6-the-core-module-by-module)
7. [The front end, file by file](#7-the-front-end-file-by-file)
8. [The data and the words](#8-the-data-and-the-words)
9. [Setting up and checking a change](#9-setting-up-and-checking-a-change)
10. [Scripted runs: the smoke test and the playtest driver](#10-scripted-runs-the-smoke-test-and-the-playtest-driver)
11. [Art, sound and music](#11-art-sound-and-music)
12. [The path a feature takes](#12-the-path-a-feature-takes)
13. [Saves, migrations and the kept release saves](#13-saves-migrations-and-the-kept-release-saves)
14. [Releasing](#14-releasing)
15. [The tests that keep the game whole](#15-the-tests-that-keep-the-game-whole)
16. [Pitfalls](#16-pitfalls)
17. [What is left to do](#17-what-is-left-to-do)
18. [Words of the game and their names in code](#18-words-of-the-game-and-their-names-in-code)

## 1. What the game is

A top-down, turn-based roguelike about robbing barrows, written in Rust on Godot 4. It remakes a GameMaker prototype (github.com/Shemayone/Dungeon-Blade-old-GML-project) and grows it into a full game on a tabletop-style ruleset.

- **The looter.** One character, built from six attributes and eighteen skills on 40 points (nine ready-made backgrounds or a blank slate). No hit points: a stamina pool soaks grazes, and real harm is wounds by body location and severity. Dread fills toward the character's Nerve; at half and three quarters it bites, and past it the looter panics. Every check is 2d6 plus attribute plus skill plus modifiers against Easy 8, Standard 10, Hard 12, Severe 14 or Heroic 17, printed in full in the log.
- **The camp.** A walkable tent town with eleven people to trade or talk with. It is the middle of its own hexagon, a half circle with the bog at its back. Carts come and go, those who live there keep their day, others fight in the ring, and a palisade goes up a part a day. Other burglars move through the lanes. The Sealkeepers come later.
- **The field.** A generated moor of about a hundred mounds (360 by 240 tiles) on the surface, each mound a barrow with its crypt below, some sealed, some robbed, some fallen in. Under the barrows of the middle and far fields lies the maze: districts of eight themes, each with its own rooms, dead, lords and hand-made tombs. Under the farthest field lies the deep, and the last tomb.
- **The region.** Twelve fields in three rings round the camp, each a file on disk once visited; the old diggers sell the way to each. The world persists: a looter who dies stays where they fell, and the next looter of the same camp can find them, or meet them risen.
- **The story.** Three acts driven by beats: the veiled buyer and her errands, the lore threads and the Wyrm's true name, the Sealkeepers, the spread of the restless dead, a doom clock, the deep and the Wyrm with its captive princess, five ways to be done with it, who comes to the end, four endings and the world after each.
- **Everything else:** light and darkness, noise and hearing, traps and snares, puzzles, sealed testaments, rites (sorcery with prices, no mana), brewing and crafting, hired hands, rival gangs and cults, hunger and thirst, weather and the road, perks, an encyclopedia (F2), first-time hints, options with full key rebinding, a forgiving mode.

## 2. Where the project stands

- **All fourteen milestones of the design plan are merged** (PRs 1 to 109). The last part, 14h, swept the game for placeholders: every kind has a sprite, every recorded sound plays, every maze district has its own ambient bed.
- **Version 0.86** follows 0.8, 0.81, 0.82, 0.83, 0.84 and 0.85. The workspace version is 0.86.0 and the menu shows "Version 0.86" with the short Git hash. Release builds for Windows and Linux come from `.github/workflows/release.yml` on a `v*` tag.
- **Save version 95.** From 48 on, every release's save must load in every later build (section 13).
- **Numbers to expect from a clean checkout:** 1621 passing core library tests (12 ignored), the integration tests in `rust/dungeon_core/tests`, 76 front-end tests, 116 scripted Godot runs, 259 stamps in 10 sets and 8 district themes with 0 problems from the data checker.
- **What is not done** is listed in section 17: the Should rows of the owed backlog, balance from real players, and the few things only Petr can do.

## 3. Ground rules

1. **The project is hands-off.** Petr (the owner, GitHub `Shemayone`) set it up so that agents implement, test, open a pull request and merge it themselves once CI passes. Ask him only for what an agent cannot do: accounts, credentials, purchases, an outside player. After each merged milestone or release, report in a few lines what changed and what comes next.
2. **Rules first, then the front end.** Every rule lives in `rust/dungeon_core` with unit tests, and only then gets a key or a screen in `rust/dungeon_godot`.
3. **One way in, one way out.** The front end only sends `Action`s to `World::perform` and plays back the `Event`s it returns. Nothing in Godot changes the world directly, except the test hooks used by scripted runs (in `game.rs` and `qa.rs`).
4. **Numbers in data, words in text.** Numbers go in `data/*.ron`; player-facing prose goes in `data/text/*.ron`. Prose never spells a proper name: it writes a `[term]` key resolved from `data/text/names.ron`, and `{slot}` for run-time values. Renaming the realm, a person or a place is one edit to `names.ron`.
5. **Determinism.** A recorded list of actions on the same seed replays to the same world. Every random roll comes from the world's own streams (`World.rng` for generation, `World.play_rng` for play). A new generator stage draws from a new named stream so that older stages do not shift; a front-end choice that only affects looks or sound never touches either stream (pick by position or by day instead).
6. **Record decisions.** Every rule the documents did not settle, and every place where you chose to differ, gets an entry: in the design document's Implementation log (end of the Design tab) if you can write to it, and in `docs/HANDOUT.md` section 12 in any case. Give the part, the date, what was built, each decision with its reason, the save version, and what is still owed.
7. **Save versions.** A change to what is saved bumps `save::VERSION` and adds a step to `save::MIGRATIONS`; no step may refuse a save from 48 on (section 13). New enum variants that are saved go at the end of their enum.
8. **Original work only.** New sprites are drawn in code under `tools/art`, new sounds synthesised under `tools/audio`, so that they can be rebuilt. No downloaded art or sound. The design was read against a published dungeon (Barrowmaze) for scale and feel; it is inspiration only. Never copy its names, maps or text, and never commit the book or any part of it.
9. **Branches and pull requests.** Work on a branch, one pull request at a time per branch, squash merge, then restart the branch from `main`. Petr also pushes work of his own (Codex branches) to `main`: fetch `main` before each part. Leave other people's branches alone. Never skip, disable or loosen a test to get CI green.
10. **Licence.** PolyForm Noncommercial 1.0.0 (`LICENSE`). Fonts in `godot/front` carry their OFL texts; keep them with every copy.

## 4. The repository

| Path | What |
| --- | --- |
| `rust/dungeon_core` | Every rule. Plain Rust, no engine dependency, unit tested. |
| `rust/dungeon_core/tests` | Integration tests: `gen_seeds`, `economy`, `budgets`, `balance`, `campaign`, `saves` (and the kept saves under `tests/saves/<release>/`) |
| `rust/dungeon_core/examples` | `field_map` draws the surface of fields by lie (`<folder or -> <profile> <lie or all> <seeds>`). `maze_map` draws a field's crypts and maze as pictures, or checks many first rolls: `cargo run --release -p dungeon_core --example maze_map -- <folder or -> <near, middle or far> <seeds>` |
| `rust/dungeon_godot` | The GDExtension (godot-rust): drawing, sound, input, screens, test hooks |
| `godot/` | The Godot project: `main.tscn` with the `Game` node, `project.godot`, `export_presets.cfg`, `dungeon_blade.gdextension`, art in `godot/art`, sound in `godot/audio`, fonts and opening art in `godot/front`, scripted runs in `godot/tests` |
| `data/` | The numbers, as RON. `data/text` holds the prose. `data/stamps`, `data/districts`, `data/fields` and `data/tombs` feed the generator |
| `music/midi` | The MIDI songs and stings the front end plays |
| `tools/dialogue` | Offline Dialogue desk. Open index.html in a browser. `branches.js` is the page for conversations with branches, `tree.js` what a change to them means and the game's own load checks, `vocabulary.js` the conditions and deeds in plain words, `editor.js` the forms and search. `ron.js` reads all 91 text books. `quests.js` joins journal entries and conditions to the related branches and `rules.js` exposes typed settings from 11 quest data files. `files.js` owns safe folder replacement, validation and writing. Open the checkout for both rules and words. Keep the two paths distinct. `test.js` includes `books.test.js` (coverage and protected fields), `rules.test.js` (bounds and rewards), `trial.test.js` (branch IDs and trials) and `files.test.js` (switching files, saves, quest links and errands). The guide uses `editor.png` and `quests.png`. **After changing `Who`, `If`, `Does` or a list they use, or looking up a node by name in a rule, run `node --test tools/dialogue/test.js` and describe the new name in `vocabulary.js`.** The tests also cover round trips of all books, escaping, placeholders and trial conversations. |
| `tools/art` | Python that draws every generated sprite (`build.py`) |
| `tools/audio` | Python that synthesises every sound (`build_audio.py`) |
| `tools/music` | Python that writes the story's MIDI stings |
| `tools/barrow_data` | A small Rust checker for stamps, district themes and field profiles |
| `tools/release` | `PLAYING.txt` (the player readme in each zip) and `notes/<tag>.md` (release notes) |
| `tools/smoke_all.sh` | Plays every scripted scenario in the real game |
| `build.bat` | Windows: build, import and start the game in one double-click |
| `.github/workflows/test.yml` | CI on every pull request (check name `core`) |
| `.github/workflows/release.yml` | Release builds on a `v*` tag, or by hand |
| `docs/` | The handout, the history, and the pictures the README uses (`docs/play/` for the current ones) |

The Cargo workspace root is the repository root (`Cargo.toml`, `Cargo.lock`, `target/`). Most cargo commands below are run from `rust/` or the root; both work.

## 5. How the simulation works

**The world.** `World` (`world.rs`) is the whole game state: the levels (`Vec<Level>`, each a grid of cells with a tile and what stands or lies there), the actors (the looter is `ActorId::PLAYER`, the creatures and hands follow), structures, items, containers, the clock, and one field of state per system (`story`, `region`, `legacy`, `hints`, `perks`, `larder` and many more). It derives `Serialize` and is saved whole with postcard; fields marked `#[serde(skip)]` are not saved.

**Levels.** 0 is the surface, 1 the crypts under the mounds, 2 the lower cairns of a newly generated first field or the maze on a maze field (`maze::MAZE`), 3 the deep under the farthest field (`depths.rs`). Use `World::is_crypt_level` for both cairn floors. The camp is a level of its own (`World::camp()`), drawn as a tent town by `settlement.rs`. Only the field in hand is in memory. The others wait on a `Shelf` (`save::FieldShelf` on disk, `region::MemoryShelf` in tests).

**One action.** `World::perform(Action) -> Vec<Event>`:

1. Clears per-action state (the current long task, the travel plan, guard, a pending push).
2. Resolves the action (`resolve` in `action.rs`), which returns the time it took in ticks (100 to a turn). A refused action costs nothing.
3. If time was spent: the looter recovers stamina, then `pass_time` lets every other actor act by the scheduler (`schedule.rs`) for that long, and long tasks and travel are interrupted if something happens.
4. Then the settle chain, in this order: `hire_settle`, `finch_settle`, `deep_settle`, `lord_settle`, `hand_settle`, `haunt_settle`, `settle_dread`, `story_settle`, `depths_settle`, `ending_settle`, `hints_settle`. A new system that must react after every action adds its settle step here, in the place its dependencies need.
5. Returns the events: messages for the log, checks and attack rolls in full, sounds with their place, things spotted or lost, a trader opened, a beat of the story, the end.

**Interactions.** Most of what the looter does to a thing goes through `World::interactions_at(pos)`, which lists `(InteractionTarget, Interaction)` pairs: Open, Take, Lift, Break, Unlock, Spike, BurnMold, Parley, CopyName and so on. The Use key (X), clicks and the right-click menu all read this list. The right-click menu puts `World::uses_at(pos)` before it, and over a thing in the pack or at the belt it is `World::item_menu` (`menu.rs`). At a trader, the offers are `Deal`s (`camp.rs`), and a parley's are `Approach`es (`faction.rs`).

**Long work.** Digging, prying, breaking and climbing are `Job`s run as a task (`task.rs`) that continues over many turns until done, interrupted or stopped.

**Senses.** Sight is symmetric shadowcasting (`fov.rs`) lit by `light.rs` (torches, lamps, the sun); what has been seen is remembered. Noise (`noise.rs`) spreads by loudness through open ground; creatures hear it and the looter hears what is out of sight as `Event::Heard`. `noise::cue` is a sound for the player's ears only: nothing in the field hears it.

**Generation.** `gen.rs` lays the surface and mounds; `field.rs` cuts each barrow's crypt from hand-drawn stamps (`stamp.rs`, `data/stamps`) by burial rank and tomb state, and most great barrows to a floor plan of their own (`barrows.rs`); `maze.rs` shares the maze out among districts with uneven borders, each by its theme (`data/districts`), sets down their great works (`works.rs`), cuts the corridors about those (`passages.rs`) and hangs the rooms on them; `tomb.rs` sets the hand-made tombs into kept sockets; `validate.rs` refuses a field that breaks a rule, and the generator rerolls. `loot.rs` buries the goods. Generation draws from named streams of `World.rng`.

**The front end.** `Game` (`dungeon_godot/src/game.rs`) owns the `World`, turns keys and clicks into actions, plays back events (log lines, sounds, animations), and draws: the ground a chunk at a time (`chunk.rs`, redrawn only when stale), then structures, items, actors, light and the HUD. Screens (`camp_ui`, `trade_ui`, `inventory_ui`, `map_ui`, `region_ui`, `codex_ui`, `menu_ui`, `creation_ui`, `options_ui`) are their own nodes and talk back to `Game` through deferred calls.

## 6. The core, module by module

Sizes are lines of Rust including tests, to show where the weight is.

### World, clock and actions

| Module | What it holds |
| --- | --- |
| `world.rs` (2,200) | `World`, `Event`, the state of every system, construction of a new game |
| `action.rs` (2,000) | `Action`, `perform`, `resolve`: the one way into the simulation |
| `schedule.rs` | The clock: who acts next and how long an action keeps an actor busy |
| `actor.rs` | `Actor`, `ActorKind` (the looter, every creature, the hands, the princess, the sorceress, the Sealkeepers) |
| `entity.rs` (1,300) | Structures (`StructureKind`) and items (`ItemKind`, metals, conditions) |
| `container.rs` | Grid inventories: chests, bags, packs |
| `map.rs`, `tile.rs`, `geom.rs` | Levels of cells, ground tiles, grid positions and the eight directions |
| `rng.rs` | The deterministic generator (SplitMix64) |
| `sim.rs` | Who is awake to the clock |
| `lib.rs` | The public exports |

### Character rules

| Module | What it holds |
| --- | --- |
| `rules.rs` | Six attributes, eighteen skills, their costs, carrying base |
| `check.rs` | 2d6 checks, criticals, fumbles, degrees, supporting skills, the push |
| `background.rs` | The nine backgrounds and their kit |
| `perk.rs` (1,100) | What a skill at rating 4 and at rating 6 lets a looter do |
| `wound.rs` | Wounds by location and severity, bleeding, treatment and one-day light wound recovery. Use `record_wound`, `change_wound_severity` and `remove_wound` to keep the player's deadlines aligned. `data/recovery.ron` sets the bandage speed and days to improvement. `data/text/recovery.ron` holds the messages. Tests cover independent deadlines, late dressings, leg penalties, long trips, fumbles, Thick Blood, Blood Pact, both Blood Mend paths and medicine. |
| `dread.rs` | Dread against Nerve, fear bands (`Fear::Steady`, `Shaken`, `Haunted`), panic |
| `status.rs` | Everything that helps, harms or changes the looter, for the icons. `World::statuses(Stride)` reads the live rules and gives each `Status` its words from `data/text/status.ron` with the numbers filled in, worst first. It stores nothing and changes nothing. A new lasting effect needs a line in the `statuses!` list, a row of text, an icon in `tools/art/status.py` in the same place, and a way into `qa_statuses`; the tests fail until all four exist. |
| `carry.rs` (1,350) | Weight, burden bands, what a load does, packing |
| `menu.rs` | The lines of the right-click menu: `item_uses` (eat, drink, light, bandage, read, and every row of the B and Z lists that is about the thing, by `about`), `item_menu` (those, then where it can go) and `uses_at` (a tile: food and drink lying there or on a table already looked over, water for a skin, the looter's own things). A barred line stays with its reason. Words in `data/text/menu.ron`. A new use of a thing needs a row in `use_label` or an arm in `about`, no work in the front end. A test walks every item kind. |
| `provisions.rs` | Food, water and mood. `data/provisions.ron` grades food, drink and rest. `data/text/mood.ron` holds the five labels, meal preview and check modifier. Tests cover daily limits, the well, deprivation, recovery, actual rolls and odds. `check.rs` reads the modifier restored on load, replay, succession and travel. |

### Fighting and danger

| Module | What it holds |
| --- | --- |
| `combat.rs` | Weapon, armour and creature numbers; attack rolls |
| `melee.rs` | What a blow does beside taking Hits, and heavy moves. `lands_on` picks the part of a creature a blow lands on, `wound_part` maims it, `maimed_stats` and `limping` are what that costs. `past_armour`, `hewn` and `Character::weapon_attribute` are the traits of a weapon (`light`, `aim`, `pierce`, `hews`, `gap` in `data/items.ron`). `winds_up` and `readies_leap` show a move, `move_lands` brings it down a turn of the looter's later, and one that does not land leaves the creature open (`is_open`, `defence_of`). `coming()` is what the front end marks on the floor. Nothing here uses the world's dice: `lot` works from the moment itself, so replays keep their rolls. Give a new creature a weak part and a move in `data/melee.ron`. `the_table_of_fights` (ignored) prints how often each background wins by trading blows and by answering moves. |
| `weapon_moves.rs` | The two attacks that belong to each kind of weapon (`Blow::Move`, keys 3 and 4). `weapon_moves` lists those of the weapon in hand, `nth_move` is what a key asks for, `move_barred` says why one cannot be made, `make_move` makes it: the step, then a `strike_out` for each creature it takes. What a hit or a wound does beside harm is in `move_tells`. Costs, reach and effects are data in `data/weapon_moves.ron`; a new weapon needs a row there or it has none. `the_worth_of_the_moves` (ignored) prints wins with and without them. |
| `shooting.rs` | What the looter shoots with: bows, the sling and the crossbows. `shots` finds what the weapon in hand shoots, `could_load` and `load_weapon` make a crossbow ready (its `fuel` is 1 while there is a bolt in it, so nothing new is saved), `can_shoot` and `spend_shot` do the rest. `Blow::Shot` loads a crossbow that is not ready. Range, load and ammunition are fields of the weapon in `data/items.ron`; the words are in `data/text/shooting.ron`. `qa_arm` puts any weapon in the looter's hands for a scripted run. |
| `strife.rs` | The dead and vermin against gangs, expeditions and scavengers. `prey_of` is who a creature would go for, `strife_turn` runs in `creature_turn` once its own special turns are done, `stands_its_ground` runs at the head of `gang_turn`. Blows roll on `lot`, are shown (`record_strike`) and not logged. `hurt_by` takes Hits off without laying it at the looter's door. `came_to_help` makes peace with a gang whose attacker the looter strikes down. The words are in `data/text/strife.ron`. |
| `barrow_dead.rs` | The six dead with ways of their own: barrow hound, barrow bowman, cairn walker, keener, pyre-dead and oathman. `place` goes over a new field and gives them places of the common dead on a random stream of its own, so maps and counts do not move; `another_of_the_dead` does the same for whatever comes in later. `barrow_dead_turn` and `keeps_its_distance` run inside `creature_turn`, `arrow_flies` and `cries_out` land the two moves of `melee.rs` that are readied from afar (`Shape::Shot`, `Shape::Cry`), `shield_takes` stands in front of a blow. What each has left (shield, fire, a full belly) is in the `masked` and `smelled` marks every creature is saved with. Numbers in `data/barrow_dead.ron`, words in `data/text/barrow_dead.ron`. The `new_dead` smoke run shows all six; `qa_combat_start` has a case for each. |
| `fight.rs` | The looter's blows, creatures' turns, wounds and death reports. `record_attack` pairs each roll with an unsaved `Event::Strike`. Tests cover the moving warden, the five-roll riposte, a wound and a killing blow. |
| `trap.rs` (1,800) | The builders' traps: finding, springing, disarming, pits |
| `snare.rs` (1,350) | Traps the looter sets again; flooding rooms |
| `engines.rs` | Traps that go on working (`data/engines.ron`, `data/text/engines.ron`): the swinging blade and grave fire by the clock, the rolling stone and arrow volley by a plate, once, the cracked floor over a chasm. Each is a `Trap` with an `Engine` that says where it strikes and how far it has got (`World::engines`). `engines_turn` works them in `pass_time`; `struck_next` is what the front end hatches in red. `place` sets them in straight passages of a finished field on a stream of their own Flint and oil wets the floor and lights it, and answers to a lever (`snares.levers`). `set_pieces` puts a great trap into most barrows (`pieces` in the data); hook `piece_line`, scripted runs `pieces` and `flint`. |
| `drop.rs` | `Tile::Chasm` and `Tile::Span`: balance on a narrow way, falling to the first floor below that has a floor, what a shove or a blow does out there, floor that goes. A hurt on a span is settled after the turn (`rocked`, `topple`), never in the middle of a blow |
| `wander.rs` | Alarm and the wandering checks; the living abroad; the signs of `data/text/signs.ron`, each where its `places` say (district, field by day or night, the deep) |
| `follow.rs` | The dead who take the stairs after the looter |

### Senses and minds

| Module | What it holds |
| --- | --- |
| `fov.rs` | Shadowcasting |
| `light.rs` | What burns, how far it shines, day and night, what is seen. `World::cast_lights` shares shadowcasting with the renderer. A test covers a dropped torch and magical darkness. |
| `noise.rs` | `Sound`, loudness, how far noise carries, `cue` |
| `path.rs` | A* and lines of sight |
| `ai.rs` (1,650) | What creatures know (`Mind`, `State`) and do; steps and calls by kind |
| `explore.rs` | Detection, listening, searching and taking items. After sight updates, `check_walls` tries each nearby visible secret once. Tests cover directional clues in `data/text/secrets.ron`, manual searches, light, markers and persistence. |
| `disturbance.rs` | `data/disturbance.ron` and `data/text/disturbance.ron` set the cairn rules and messages. A count that fills through noise, plunder and breakage: a murmur at 25, a warning at 50, omens from 75 (`cairn_acts`), and at 100 somebody gets up (`answers`, weighed by tier, by the kind of burial and by who came last). Tests cover noise, plunder, destruction, separate ten-turn clocks, reachable ground, every omen and every answer, the starter shade split, thrown items and fallback missiles. `wander.rs` uses the same ghost roll. |
| `travel.rs` | Walking back the known way; the looter's notes |

### Generation

| Module | What it holds |
| --- | --- |
| `gen.rs` | The surface and its mounds |
| `stamp.rs` | Chamber stamps and the field files |
| `field.rs` (2,000) | Cutting a barrow's crypt from stamps; populating it |
| `lower_cairns.rs` | `data/lower_cairns.ron` defines the first field’s second stairs, lower halls, pits, spans, guards and traps. Tests check plans, access, clear stair feet, hazards, RNG, saving underground and switching fields. `drop.rs` handles missed grips over pits. The `surroundings` smoke run takes a stair both ways, then `stand_by_lower_bridge` shows a lit crossing. |
| `antiquities.rs` | `data/antiquities.ron` places broken stretches of old paving, stone circles, arcs and avenues between mounds. Two tests check gaps, existing scenery, the trail and all mound approaches. The `shovel` run uses `qa_antiquities` to show a road and a stone circle. `tools/art/moor.py` draws `surface/old_road.png`. |
| `lie.rs` | The ten lies of the land (`data/fields/lies.ron`): where the mounds of a field go and what is left open. A region deals them by its seed; `FieldParams::default` is the rings. |
| `moorland.rs` | Paints the surface from the lie on a stream of its own: streams, meres, mire, old roads and causeways, cover, groves, set stones. Cover is kept in the variant of a grass tile (`Tile::cover`), so saves and rules see grass. Whatever stands there leaves open ground all round it, so nothing can close a way. |
| `rings.rs` | The `crown` lie: circular mound placement, ranking and `World::crown`. Profile tests check spacing and the summit. The field, minimap and map share the center and radius. `tools/art/moor.py` draws `surface/crown.png`. |
| `secrets.rs` | Fits four ordinary passages, then rolls for masonry, hidden niches and sealed side chambers from `data/secrets.ron`. Tests check original streams, reachability, both doorways, a guard and a trapped lid. `restock.rs` checks rival digs and the dead in unseen chambers. |
| Wall finds | `data/text/secrets.ron` supplies names and messages. A wall flagstone holds a removable block. `carry.rs` tests both recesses, access, repeat visits, saves and ordinary floor stones. `haunt.rs` tests hints, `rite.rs` magical discovery. |
| `dig.rs` | Shovel targeting and real buried entrances, with `data/dig.ron` and `data/text/dig.ron`. Tests exercise every side, gear, range, soil, interruption, saving and a rare drop. The `shovel` smoke run uses W and the context menu and surveys the ring layout. |
| `barrows.rs` | Eight floor plans for the great barrows, each drawn afresh: passage grave, cross, ring, stalls, court, row, twin halls and coil. The entry holds the stair and the head chamber the lord, where there is one. Tests draw 120 of each, with and without a lord |
| `maze.rs` (2,900) | The maze districts. Tests check that the ground is shared out unevenly, that linked neighbours have border enough for a way through, that every theme gets its great works, and that no two districts are cut alike |
| `works.rs` (1,900) | The thirteen kinds of great work: set pieces of many rooms drawn as one thing (streets, star tombs, pillared halls, catacombs, blocks of rooms, burrows and so on). `data/districts/README.md` says what each is. Tests draw 150 of each |
| `passages.rs` | The corridors: the eight layout recipes with their bends, slants and shifts, ways woven from work to work, and the search that takes a way round what is standing |
| `tomb.rs` (2,900) | Hand-made tombs in kept sockets (`data/tombs`) |
| `picture.rs` | Chambers drawn whole from one picture (`ChamberArt`), floorless ones laid over the ground |
| `validate.rs` | What a field must be before anyone walks it |
| `loot.rs` | Burials, ranks, finds and unsealing. A test checks the metal of storied masks across ranks and tiers and the next random draw. |
| `craft.rs` | How well a ring, cup, jar, figure or mask is made (`Grade`) and what is to be seen on it (`Item::craft_words`), put together from `data/text/craft.ron` by a seed. Grade and seed sit in `Item::fuel`, so no save changed; an amphora keeps its liquid in the lowest two bits, so read and write that with `liquid_tag` and `set_liquid_tag`, never `fuel`. Words are chosen by weighing each line by itself, so a line added to a list leaves nearly every piece as it was. A new kind of jewelry or grave art needs a line in `Shape::of`. Also the budget each tomb was given (`World::fortune_at`) and windfalls, numbers in `data/craft.ron`. |
| `artifacts.rs` | The twelve artifacts of the kept houses and all they do, words in `data/text/artifacts.ron`. Those that are used go through `artifact_label` and `use_artifact` (from `brew.rs`); those that are worn are asked for with `has_on` where their rule lives: `can_swim` and `swum` in the step, `hushed` in `make_noise`, `mourned_by` in `dead_ignore`, `kneels` in `start_hunting`, the hearth ring in `hand_nerve`. `Item::shines` is the test for any light without oil. `hold_tally` and `settle_tally` stand round `resolve` in `perform`, and `Character::recount` rolls the check again. An item's `fuel` is the day it was used and one (`spent_today`), `bright` the helm's shutter or the tally in hand. Price 0 is allowed for these only |
| `oddments.rs` | The smaller grave goods that do something, words in `data/text/oddments.ron`: the hand bell calls the dead, family papers may hold a piece of the story, the ivory box is picked or forced, three handfuls of one game make a set (`scatter_game` lays them, `gather_game` joins them, the mark is their `fuel`), a toy horse laid in a grave eases dread, a small god off its altar wakes the strongest sleeper of the tomb (`god_taken`), dice of one's own win at the alehouse, and water and fire take cloth and papers. `use_label` and `use_in_hand` in `brew.rs` fall through to `oddment_label` and `use_oddment`; `oddment_moved` is called when a thing has changed its place. `read` on such an item means opened, worth half; `bright` means it has done the one thing it can do |
| `burials.rs` | Customs, wealth, trap density and false graves of generated cairns and tombs. `data/burials.ron` holds the weights and `data/text/burials.ron` the signs. Tests check the generated combinations, wall and floor searches, clues and reloads. `loot.rs` checks the haul and `rite.rs` checks voices and wrappings. |
| `furniture.rs` | Heavy furniture: squeezing past, hill heights |

### Creatures, people and factions

| Module | What it holds |
| --- | --- |
| `roster.rs` | Small special rules of the roster (mold, niches, bog-dead and so on) |
| `spirit.rs` | The mourning shade, poltergeist and urn swarm. The poltergeist's turn lives in `disturbance.rs`. Its stats and journal text live in the two `creatures.ron` files. |
| `guardian.rs` | Wights and their grave goods; stone wardens |
| `wight.rs` | Parley with the dead who claim their goods |
| `haunt.rs` | Whisperers at the edge of light, true and false hints, voluntary scouting and camp |
| `voices.rs` | Three origins, fallen looters, questions and promises. `data/voices.ron` holds the rules, `data/text/voices.ron` the lives and replies. Tests cover each personal story, a former looter, refusal, binding, time, free scouting, grudges, return and release. A region test checks a pledged companion and a stolen ring across two fields and back. |
| `deep.rs` | The wraith, the bone heap, the blood-bound |
| `lord.rs` | Barrow lords, their halls and banes |
| `hand.rs` | The three hands of the lich and their jars |
| `faction.rs` (2,150) | Looter gangs: standing, parley, tolls, stepping aside |
| `band.rs` (1,450) | The cult cells and scavengers |
| `hire.rs` (2,700) | Hired hands: the five trades, orders, pay |
| `restock.rs` (1,700) | What the field does while the looter is in camp: gangs dig, the dead return |
| `expedition_route.rs`, `expedition.rs` | Reachable raid destinations and live parties. Both raids files set the pace, patience and departure, stair and outcome messages. Tests cover a generated path, namesakes, recruitment, pursuit, blocking a stair, early arrival, save and return. |
| `bogwalker.rs` | `data/bogwalkers.ron` sets the field budget and roaming limits. Tests cover weather, disturbed mounds, completed raids, wandering, distance, saves and permanent kills. The two `creatures.ron` files carry the stats and bestiary. `roster.rs` tests visibility and movement away from water. `tools/art/creatures_dead.py` draws four poses checked by `tools/art/test_bestiary.py`. |
| `raids.rs` | Per-field rival destinations and reports. `data/raids.ron` controls the odds. `data/text/raids.ron` holds warnings, traces and stories. Tests cover raid outcomes, early visits, dropped goods, saved warnings, live crews, partial crypts, the keeper and burglars. |

### Sorcery, crafting and lore

| Module | What it holds |
| --- | --- |
| `rite.rs` (2,850) | Rites: targets, prices, checks, miscasts, what each does. Unsaved `Event::Cast` records the cast or study for playback. The test covers refusal and critical prices. |
| `ritual.rs` | The twelve prepared rites, their old lesson IDs, checks, prices and effects. `data/rituals.ron` and `data/text/rituals.ron` supply rules and words. Tests cover refusals, cancellation, circles, sacrifices, replay, fumbles, the pact, scrying, blood and travelling. |
| `ritual_kit.rs` | Purchases, salvage, reusable tools and the ingredients consumed on starting a rite. Both `ritual_kit.ron` files set recipes and labels. Tests cover all recipes, purchases, conversion and real amphoras. |
| `arcane_rites.rs` | Eternal light, warded thresholds, severing and unsealing. Both `arcane_rites.ron` files supply numbers and wording. Tests cover vessels, ignition, stair pursuit in `follow.rs`, curses, thralls, waiting circles, locks, traps and protected seals. |
| `spells.rs` | School ratings, starting spells, training, spellbooks, scrolls and targeting. Tests cover the repertoire, book and scroll consumption, camp training, prices, replay and expiry. The teaching stock test in `camp.rs` keeps the witch’s new writing out of the supply bargain draw. The version 61 fixture in `save.rs` covers pre-school saves and replays. |
| `arcane.rs` | Cones and rays, barriers, mist travel, light, distractions, lightning and telekinesis. Tests cover obstruction, collisions, traps, doors, stairs, charge use, elemental interactions and expiry. |
| `blood.rs` | Living targets, bleeding, wounds, mirror links, bloodstain spells, strength debt and sight. Tests cover prices, living and bloodless bodies, expiry, armour, healing and exhaustion of a pool. |
| `necro.rs` | Parts, servants, orders, scouting, corpse spells and cargo. Tests cover raising, separate bodies and loot on one tile, construction, guarding, expiry, recovery, region transfer and the companion. |
| `liquids.rs` | Spills, blood traces, amphoras and small fires. Tests cover filling, throwing, breakage, field state, ageing, mixing, ignition and the practice scroll. The fire count test in `brew.rs` covers flames broken up by obstacles. |
| `potions.rs` | The 24 potions in vials and flasks, and the small helps (salts, splint, whetstone, caltrops, watch candle, clatter pot, grease, chalk dust). What a vessel holds is packed into `Item::fuel` (`Contents`), and `Item::identified` says whether its owner knows it. The looks are dealt by the region's seed (`look_here`) and are the same on every field, so a vessel is relabelled when the region is set. `World::potions` goes with the looter and is empty for the next one. A new potion goes at the end of `Potion`, with a row in `data/potions.ron` and in `data/text/potions.ron`; one that lasts needs a `Status` as well. Where another rule asks about a draught it calls `under(Potion::X)`. `fuel` of an edged weapon is what is left of a whetted edge |
| `later.rs` | The later rites from deep scrolls, and the witch who teaches |
| `brew.rs` (2,800) | Gathering, brewing, distilling, making |
| `puzzle.rs` (3,500) | Puzzle vaults: six kinds of answer behind a door |
| `testament.rs` | Sealed testaments, lore stones, the journal |
| `threads.rs` | The four threads of lore and their payouts |
| `pages.rs` | The creature journal: four pages of knowledge per creature |
| `codex.rs` | The encyclopedia's articles and their tests |

### Camp, region and the long game

| Module | What it holds |
| --- | --- |
| `camp.rs` | Camp services, stock, prices, esteem, revels and idle lines. Specialist tests cover buying, refusals, unseen gem values and reversing a sale. |
| Alehouse | `data/camp.ron` sets the keeper’s fare and drinking time. `data/text/camp.ron` holds the offers. Camp tests cover orders, payment, the clock, light and sleeping separately. `brew.rs` and `data/text/beer.ron` handle drinking. Tests cover multiple mugs, empty skins, saving, the codex prices and the separation of beer from water. |
| `summons.rs` | Shared paths to the looter for the guard and guide. Two tests cover both permanent pavilion posts, yielding the way, visibility and separate saved meetings. The guard offers an ordinary walk to the pavilion and records delivery through `Meet`. `story.rs` checks the route, return from the field, other ways to obtain the mask, the 200 silver fallback and loading before and after the summons. `camp.rs` and `burglars.rs` check a single reserved mask in baskets, shares and old quotes. |
| `meetings.rs` | `opening_dialogue` combines the first meeting in `data/text/meetings.ron` with existing replies. Only `Action::Meet` records it. Coverage includes speaker keys, distance, zero time, replay and reload. |
| `camp_land.rs` | The ground the camp stands on: its map (`data/camp.ron`) laid over the country's own ground, which tiles are the camp's (`inside`), and where one comes out who walks over the edge (`way_out`, `way_in`; the walking itself is `past_the_edge` and `cross` in `wild.rs`). `ragged` lets turf and moor run into each other. |
| `clothes.rs` | What is worn in layers. `Wear` is what a piece does beside stopping blows: noise and what muffles it, stiffness, narrow sight, warmth, dark cloth, grip (`worn:` in `data/items.ron`). A piece may guard more than one place (`armour:`), and what is on one place adds up over its layers. An arm is in the way of one body blow in three (`armour_met`). `Dye` is the color of cloth, kept in `Item::fuel`. `slots` reads and writes the eleven slots of a save |
| `look.rs` | `Look`: one of six bodies, a head, hair, beard, mark and the colors. For the eye only. `Look::of` is the look that comes with a background, `World::look_of(name, background)` that of anybody else, always the same for a name. `Part` lists what can be picked when a looter is made |
| `camp_life.rs` | The carts and the people of the camp who are not traders or burglars (`data/camp_life.ron`, `data/text/camp_life.ron`). They are neither actors nor structures: `camp_souls` and `camp_rigs` work out from the clock where everybody is, nothing is saved and no dice are rolled. A cart stands in the way (`rig_on`), but never rolls over the looter. `camp_caption` is what the pointer or a step nearer shows. To move somebody, change their day; a test checks that everybody can walk it in several countries. |
| `palisade.rs` | The palisade (`data/palisade.ron`, `data/text/palisade.ron`). `World::pales` counts the crew's work in turns of digging; `palisade_turn` adds the daylight since it was last asked, and `raise_palisade` sets the stakes of that much work, in the `order` from the south gate both ways round. `Interaction::Palisade` is a shift of four hours or stakes handed over. |
| `camp_walkers.rs` | `World::camp_walkers` reads the roads in `data/camp_walkers.ron`. Tests walk each circuit and check that passers-by yield to the player and loose items, with no change to the save. Tests cover routes, sight, obstructions, conversation, trading and recruitment. Out on a field `World::walkers` asks `wanderers.rs`. |
| `wanderers.rs` | The burglars out on a burial field by themselves (`data/field_walkers.ron`, `data/text/wanderers.ron`). `trade_of` says who digs pits between the mounds, who is one of a pair at a shut door, who explores an open mound and who only passes, by the day and the state of the mound; `plan` is their day as legs of a walk, kept in a cache because it follows from the ground. Nobody is an actor. Real effects are few and all in `wanderers_turn`: the door they work at (`work_done` of its seal, which the looter's own digging shares) and one burial skimmed (`skim_burial`). `work_answer` is always true. `World::wanderers` holds what the field does not show, for one visit. |
| First cairn field | `wanderers.rs` limits the roster with `first_limit` in `data/field_walkers.ron`. Count the trail walker and both partners even when one goes below. `first_field_member` indexes `STARTER_NAMES` in `burglars.rs` and the terms in `data/text/names.ron`. Three wanderer tests cover the roster, work on assigned doors only and probing before each trial pit. Three burglar tests cover stable names, a recruit's death after a return to camp and goods eligible for a demand. A fallen recruit is identified by the saved full name, so migrate old names if renaming these regulars. |
| `field_talk.rs` | `data/field_talk.ron` and `data/text/field_talk.ron` set the terms and replies. A step or wait can trigger `field_hail`. Both an invitation and a direct conversation lead to `Subject::Proposal`. Only `Action::AnswerWalker` spends time, gives a reward, transfers a piece or tests Guts. Escape stands firm against a demand. Three tests cover the pack threshold and handover, both check outcomes, and the shared door and reward, including stale replies, replay and reload. |
| Camp customers | Each daily route takes a mug, one skin fill and a bed. Tests cover every trip, the cost against trading silver in `burglars.rs`, the greetings in `data/text/conversations.ron`, roof visibility and occupied beds. `World::camp_sleepers` keeps sleepers out of the street crowd. |
| `trade.rs` | The counter: goods laid out, the haggle |
| `settlement.rs` | The tent town's ground and seats |
| `cart.rs` | The free ride in `data/text/cart.ron` uses `Topic::Cart` and ordinary dialogue replies. `first_cart` opens after creation of a new regional looter. `review_lessons` opens the latest paid lesson or the three cart topics. Tests follow the full ride, check every link, verify the untouched world and reopen the lessons after refusal and reload. The Dialogue desk test covers cart links, one-line replies and key tokens. |
| `tutorial.rs` | Radnar’s invitation, approach, free advice and guided trip. The fee lives in `camp.ron`, the three chapters and key tokens in `data/text/tutorial.ron`. `tutorial_settle` runs after voices and on field changes. Opening the country map in camp sends `AnswerGuide(StudyMap)` once for a hired guide before the first field. Tests cover approach, refusal, payment, the map lesson, order, replay, advice by the alehouse and returning after a tour. |
| `leads.rs` | Quests that belong to the camp: the Leads page (`World::leads`), the rings on the map (`lead_pins`), how each speaker feels about the looter, and the saved `Quests` (one part travels with the camp, one stays with the field). Numbers in `data/leads.ron`, words in `data/text/leads.ron`. |
| `talk.rs` | Trees of conversation for the people of the camp, one node to an exchange, read from `talk` in `data/text/leads.ron` (a debug game reads the checkout's copy at the start, and keeps the built-in one if that does not hold together). Conditions are `Stage`, `Knows`, `Lacks`, `Heard`, `Unheard`, `Away`, `AtLeast`, `Below`, `Class`, `Before` and `After` a beat of the story, `Any` of several, and the ones each quest adds; a failed check runs the node that answers it; a node can ask for a skill, roll a check, move the speaker's regard once, write a page of the journal and do one thing in the rules (`does`). `Action::Say` speaks a node that changes something. New quests add nodes and conditions here, never a second tree. `World::warm` is the one place a speaker's regard moves; the veiled buyer's also moves with her errands, her checked replies and her shown letters (`buyer` in `data/leads.ron`), and picks her greeting and the way she talks. A page has room for nine numbered replies, so a node has at most seven in `then`. |
| `vergevil.rs` | For Vergevil: the couple's tomb and the bride's grave (placed when the promise is made, or on arrival in a field that has none), the waiting husband who gets up until her coffin is broken, the curse and its four ways out, the step Varashi teaches, and the pair for hire. Its days are counted at dawn. `qa_vergevil` moves a scripted run along. |
| `elven.rs` | The elven cup: Radnar's quest (`Elven`), cups of fresh blood set down in crypts of tiers 2 to 4 from a hash of the field's seed, and all pouring from one vessel into another (`LiquidAction::Decant`, listed by `pouring_lines` on the right-click menu). Blood in a cup or a skin is in `Item.fuel`, and a skin's fuel also holds the turn it was filled. The two unwritten spells, Leave No Mark and The Way We Came, are cast here. Its words are in `data/text/elven.ron`, its talk in `leads.ron`. `qa_elven` moves a scripted run along. |
| `blade.rs` | The Dungeon Blade: a piece from each hand of the lich, Hild as a hired hand who comes to the Smith-King's forge, the work at the brazier (`Interaction::Reforge`), and the three swords, which are items of their own (`ItemKind::is_dungeon_blade`). `blade_settle` runs after every action: it brings the bound one back to the hand, counts the days it has gone without blood, and lets Radnar speak or shout from the sword. `blade_wounds` is what a wound from it is worth on the Wyrm and its hands. The state is `Steel`, saved in a part that travels with the camp and one that stays with the field. Words in `data/text/blade.ron`, talk in `leads.ron`, numbers under `blade` in `data/leads.ron`. `qa_blade` moves a scripted run along. |
| `below.rs` | The people below, in the maze: Aunt Taper's lit room and the king of the ghouls at his table. `settle_them_in` gives both a room nobody has entered in the first maze a looter walks into (the nearest that fits, so no die moves), and everybody and everything in them is a `StructureKind::Dweller`. The state is `Below`: `BelowCamp` with the stage (`People`) travels with the looter, `BelowField` stays with the maze. `below_settle` runs after every action. `below_barred` keeps the restless dead out of the lamplight, `court_turn` has the ghouls stand aside for a guest, `maze_gloom` shortens every flame once the lamps are sold. The king is a `Dweller` until he gets up as `ActorKind::GhoulKing`. Words in `data/text/below.ron`, talk in `leads.ron`, numbers under `below` in `data/leads.ron`. `qa_below` moves a scripted run along. |
| `gate.rs` | Who opened the castle gate, and the last of the buyer. `Gate` is what the looter did with the answer (`Open`, `Faced`, `Given`, `Silver`), `Clue` the three things that prove it. `GateCamp` travels with the looter, `GateField` stays with the field: the two dead (`StructureKind::Fallen`), when she comes, who fights. `gate_settle` runs after every action and `last_stand_settle` from the end of the hall: `comes` turns after the Wyrm is dealt with she stands by the looter and asks (`Who::Claimant`); `she_took_it` is what `aided()` in `ending.rs` reads, so a blood rite alone no longer decides the ending. `her_turn` and `rider_turn` play the fight, `they_bar_the_way` the two Sealkeepers at the door (`Who::Doorkeeper`). Words in `data/text/gate.ron`, talk in `leads.ron`, numbers under `gate` in `data/leads.ron`. `qa_gate` moves a scripted run along. |
| `deep_talk.rs` | The two who can be spoken with at the end, `Who::Wyrm` and `Who::Maelis`. The Wyrm speaks through the shut slab over the stair (`Interaction::Talk` on `DeepSeal`), and when somebody only walks into its hall it asks for a game before it hunts: `wyrm_invites` from `wyrm_turn`, then `wyrm_sits` keeps it still until its patience (`until`) runs out, it has counted after `Does::Begin`, or anything in the hall is struck. A riddle is a node whose `then` holds one answer with `Right` and the rest with `Wrong`, and it is asked once; a right one is paid with a node that has `Tell`. What it told is read back with `has_heard`: the spikes in `ways.rs`, the Dodge in `wyrm.rs`, the cuff in `task.rs`. The princess talks on her feet and at the king's fire, and what she was told about her hand is a modifier in `audience.rs`. Conditions `At`, `Answered`, `Unanswered`, `Owed`, `HandsLeft`, `TrueName`, `WyrmLives`, `WyrmGone`, `KnowsNotWho`, `SisterLoose`, `SisterDead` and `SisterCrowned` are here. Only a world with a region gets the invitation. Words in `data/text/deep_talk.ron`, talk in `leads.ron`, numbers under `deep_talk` in `data/leads.ron`. `qa_deep_talk` moves a scripted run along. |
| `varashi.rs` | `World::combat_stats` applies `camp.ron`'s `varashi_defence` only to her. A test checks an actual hostile roll and a regular man-at-arms. Tests check the hiring preview and the Orders footer against current hits, morale and contract terms. Varashi’s position, dialogue and contract at the hiring post. Tests cover payment and rehiring. Her lessons are in `trainer.rs`. Replies live in `data/text/varashi.ron`. |
| `trainer.rs` | Ratings raised by people for silver (`data/trainers.ron`, `data/text/trainers.ron`). A `Teacher` is somebody with talk of their own (`Who`) or a trader with the common page (`Stall`); `talk_roots` and `conversations::visit` add the question, `Topic::Lessons` is the page and `Action::Learn` the lesson. A list of lessons can wait for a condition of the talk, for a number of visits or for the maze. `Training` holds what a legend and the maze have opened and travels with the looter. To add a trainer, add a row and its lines under the same id: a test asks for both. |
| `rumour.rs` | What the camp says, true and false, and the old hands |
| `region.rs` | The twelve fields, rings, moving between fields. How far a field is comes from `country.rs`. |
| First field exit | `World::first_field_surface` includes the moor around the first field. Among the mounds `Action::LeaveCairns` in `country.rs` starts the trip on the current hex. Two tests cover keeping the trailhead clear, returning with hired hands, replay, time, arriving home and rejection in combat, while spellbound, below ground, at camp or on another field. The rim still uses `wild::to_map` and charges for the walk to the middle. `clear_first_cairn_signs` in `region.rs` unlinks the surface post and six old boards after generation, loading and field changes. Tests in `region.rs` and `save.rs` cover an old field on the shelf, a saved game, a replay and the unaffected camp and later field. |
| `country.rs` | The country as hexagons, and walking over it. While `World::country.at` is some the looter stands by the camp's gate for the levels' sake, `at_camp()` is false, and only `Cross`, `ComeIn`, `AnswerRoad` and `Bivouac` are taken. What belongs to coming home or reaching a field happens on `ComeIn` (or `move_field`), through `arrive_at_camp` and `arrive_in_field` in `camp.rs`. `World::travel` walks a whole trail at once for the rules' own tests, the campaign and most scripted runs. Tests walk out and home, find a field, answer every trouble every way and count meetings. |
| `flora.rs` | What grows low on the open ground: undergrowth, crops, deer paths and the log ways of the marsh, each a function of the place and the seed. Nothing of it is saved |
| `ground.rs` | What the ground of a hexagon looks like. All hexagons lie on one sheet of tiles: the middle of (q, r) is at (360q, 360r), 180 lower in odd columns, each 480 wide and 360 tall, and `hex_at` gives every tile to exactly one. Everything is a function of the place on that sheet and the seed of the region, never of the hexagon, so rivers, woods and plots run on over every edge. The land comes from `data/country_ground.png` and `country_ways.ron`, which `tools/art/country.py` writes from what it paints. A map is 508 by 388 tiles, with a rim of the neighbours' ground. Tests check the split into hexagons and the agreement along an edge; the example `country_ground <folder> <seed> <hexagon or all>` draws them and lists faults. |
| `wild.rs` | Walking the open country. A field of a region has open country round it too (`World::setting`: its hexagon and the part of the level that is its own); ask `hexagon` and `on_open_land`, and `in_the_wild` only for a hexagon without a field. A hexagon without a field is a `World` of its own beside the field in hand (`World::wild`, shelf slot 1000 + hexagon, `field_1xxx.sav`), so region, story and quests never see it as a field. The front end calls `enter`, `to_map`, `cross` (on `Event::Edge`) and `settle_home`, because they need the shelf. `wild_pace` makes a step cost its share of what the map says. `lone_cairns` deals the cairns of the moor from the seed. Tests go down and back, over an edge and back, measure the pace, compare forty deals and walk every kind of ground to every side. `qa_wild` places a looter for the scripted run `ground`. Standing and fighting what was met on the map: `stand_ground` in `road.rs` sends `Event::Stand`, and the front end calls `take_stand`; scripted run `stand`. |
| `wildlife.rs` | Deer, rabbits, foxes and boar in the wooded hexagons and those beside them, a field's among them. `herds` deals the same herds to a hexagon for a whole game, `wildlife_turn` sets them down once a day and `World::wildlife` keeps the day and what was killed. They roll on random streams of their own, so nothing else in a game changes with them. `ActorKind::way` is `Some` for all four, `is_shy` for the three that never fight; a shy animal stops no walk and no work and gives no dread. `beast_turn` runs in place of the guardian's turn, `take_flight` and `spook` start a run, `beast_falls` leaves a `StructureKind::Carcass` and `butcher` takes it apart. `qa_wildlife` sets some down for the scripted run `wildlife`. |
| `spots.rs` | Small places of the open country (`data/spots.ron`, `data/text/spots.ron`): a `Spot` stands on one tile as `StructureKind::Spot`. `set_spots` sets a hexagon's out once, from the seed and `ground::key_at`, and `Patch::spots` keeps them and which have been told of. `spot_acts` offers `Search` and `Offer`; sleeping, drinking and `sheltered` go through `bushcraft.rs`. To add one: append to `Spot` and `Spot::ALL`, a row in both files and a frame in `tools/art/spots.py`, all in the same order |
| `homes.rs` | The six households of the open country (`data/homes.ron`, `data/text/homes.ron`). `homes(seed)` says who lives on which hexagon and is asked, not saved; `raise` builds the house and its yard from the plan as `StructureKind::Home(HomePart)` and has `ground::lanes` tread its paths; `Patch::home` keeps where its owner stands and `Living::homes` what they think of the looter (`Acquaintance`). Talk is `Topic::Home(HomePage)` and what is agreed `Action::Home(HomeDeal)` |
| `swim.rs` | Swimming deep water with a light pack (`Work::Swim`): `bank_beyond` finds where somebody would come out. Numbers and words are with those of `bushcraft.rs` |
| `treetop.rs` | Climbing an oak or a pine (`Work::Climb`) for a look round: tells which way things lie, marks the small places and, in the afternoon, tells of tomorrow's weather. Numbers and words are with those of `bushcraft.rs` |
| `tracks.rs` | Prints of the animals, kept by tile in `Patch::prints`: laid when one runs or walks and from herd to herd when they are set down, faded by days and rain, told of once a trail by `notice_prints`. What a snare takes by the morning |
| `bushcraft.rs` | Living out in the open country: wood, campfires, lean-tos, berries, mushrooms, fishing, smoking, the cold, and sleeping till dawn. `Work` is what can be done, `outdoor_acts` offers it for a tile and `outdoor_rows` for the B list, `outdoor_turn` is a turn of it. `Bush::patch` (what is picked) stays with the ground, `Bush::living` (cold, food, fish caught) goes with the looter. Numbers in `data/bushcraft.ron` |
| `dog.rs` | The looter's dog (`data/dog.ron`, `data/text/dog.ron`), which Bryde at the goat hut sells (`HomeDeal::Dog`). It is no `Actor`: `World::kennel` holds it, `dog_settle` moves it in the looter's own steps after every action and has it smell, and the rest are hooks (`dog_fetches`, `dog_harries`, `dog_risks`, `dog_wakes`, `dog_warms`, `dog_at_dawn`) called where the thing happens |
| `beasts.rs` | Horses and mules (`data/beasts.ron`, `data/text/beasts.ron`), sold by the village smith (`Deal::Stable`). Like the dog they are no `Actor`: `World::stable` holds up to two, each with a container for its bags and a place, and `riding` says which one the looter sits on. `beasts_before` gets the looter down for work done by hand, `beasts_settle` moves them after every action. `ride_percent` is the one place that says how quick a ride is; a step on the ground (`step_percent`) and a hexagon of the map (`hex_percent`, by `Hexes`' `stretch_at`) both ask it, so the two agree. The rest are hooks called where the thing happens (`saddle_modifier`, `mount_risks`, `mount_for_the_road`, `beasts_arrive`, `beasts_at_dawn`, `food_from_the_bags`, `bagged_in_camp`). In camp all bags count as in reach of the traders |
| `wayside.rs` | What lies by itself in the open country: the four lone tombs and the herbs (`data/wayside.ron`, `data/text/wayside.ron`). `lone_tombs(seed)` says where the tombs are, and is asked rather than saved; `wild::Lone::tomb` hands one to the generator, which raises one great barrow by its row, `set_stones` and `lay_prize` do the rest. `World::wayside` holds what grows on this ground (`Growing`: `sow` plants it on coming down, and again a week after it was picked) and what the looter knows and has done (`Rambles`, which travels with them). `Action::Forage` works only out on the map; `Interaction::Pick` on a plant (`Scenery::Herb`). `World::hear_of_tomb` marks one the looter does not know of and gives the line to say; anybody in the game who tells of places does it by `World::hear_of_place` in `landmarks.rs`. Hooks: `qa_wayside`, `wayside_line`. |
| `landmarks.rs` | The stone circle and the ruined tower (`data/landmarks.ron`, `data/text/landmarks.ron`). `landmarks(seed)` says on which hexagons they stand and is asked, not saved; `raise` builds one on its ground from the ring or the tower's plan, on new ground in `wild::make` and on ground of an older save in `change_ground`. `World::landmarks` holds what stays there (`Raised`) and what the looter knows (`Lore`, which travels with them). Pieces are `StructureKind::Landmark(Fixture)`, what can be done is `Interaction::Landmark(LandmarkAct)`. `landmark_turn` brings the night's guests, an ordinary gang, and `guest_step` walks them to the fire. `World::hear_of_place` marks the nearest unknown tomb, landmark or kept house and gives the line to say: use it, not `hear_of_tomb`. Hooks: `qa_landmark`, `landmark_line`. |
| `jobs.rs` | The six jobs of the village and what the village thinks of the looter (`data/jobs.ron`, `data/text/jobs.ron`). `moves` says which deed of talk takes which `Job` to which `Step`; going to `Marked` lays a `StructureKind::Sought` in a mound of the field in hand. `village_hears(News::..)` is called from the rules that make news (a hand down, a grave good given back, somebody killed who ran), moves `word` and leaves a line for one villager to say first. `village_regard()` gives the four bands that prices, beds and greetings go by. |
| `odrun.rs` | The dead master of melee (`data/odrun.ron`, `data/text/odrun.ron`). `Master` says how far it has come, in `World::odrun`, which goes with the camp. Her mound is chosen and she is set in it when somebody marks the hill (`lay_odrun`), never before. `odrun_falls` leaves named remains and a sword with a `piece` name that nobody buys. Raising her takes both, silver and `Health::breath_given`, which is not saved with the looter: `odrun_breath` sets it again on loading |
| `remains.rs` | Who lies in the ground (`data/remains.ron`, `data/text/remains.ron`). `dead_in(grave)` gives the one person of a burial, a `Dead`: trade, death, who buried them, fear and name packed into one number. It follows from the field's seed and the place until the grave is opened or spoken to (`settle_dead`), and is written into `World::remains` then. The number is the `fuel` of a bundle of bones or a lifted urn, so a person moves between fields. The order of the lists in the data file is saved: add at the end. `Named` are those with a life of their own (`name_remains`, `carries_bones_of`), never sold, raised or cut up. `choose_first_cairns` picks the Bronze Age cairns after everything else in a field is made, from those with no urns, and turns the grave in about a quarter of them into a `PitGrave` (`Job::DigGrave`, shovel only) without changing its goods |
| `delves.rs` | The twelve kept houses: mazes by themselves in the open country with one thing kept at the far end of each (`data/delves.ron`, `data/text/delves.ron`; the player's word is "kept house", the code's is `delve`). `kept_houses(seed)` says on which hexagons they lie and is asked, not saved. `Delve::lay_out` cuts the maze from the row's drawing, mirrored or turned, round the foot of the stair; `Delve::rules` lays the row's `law` over the theme's own rules; `heart` cuts the last chamber, a tomb of `data/tombs` with the socket `Heart`. **`lay_artifact` is the one place that puts the kept thing in its holder**: which of the twelve it is stands in the row's `prize`. `World::delves` holds what this ground has (`House`) and what the looter knows (`Lore`, which travels with them). `delve_settle`, after every action, sees the thing lifted and calls `take_toll`. A house is no field: nobody restocks it, the people below do not move in, and the blood rite does not count it. `house_problems` is its part of the validator; `examples/maze_map.rs - house <seed>` draws and checks all twelve. Hooks: `qa_delve`, `qa_lift`, `delve_line`. |
| `shafts.rs` | The five sunk tombs: `Tomb`s of `wayside.rs` whose row in `data/wayside.ron` has `sunk`. `dig` cuts the floors below the crypt, each a level of its own from level 2 on, so on that ground level 2 is no maze: ask `World::sunk_here` before treating it as one. `wayside::all_tombs` holds all nine, `lone_tombs` the first four, which everything placed before the five still asks |
| `unmarked.rs` | Two or three graves a field with nothing over them (`data/text/unmarked.ron`), zone 0, not in `World::mounds`: noticed in passing, searched for, or dug into by luck |
| `village.rs` | Ashlode, the village on the road. `raise` builds it on its hexagon from the map and plans of `data/village.ron`; `letter` gives what stands on a tile. `scheduled` says where each villager is at a turn (`villagers()` moves whoever would share a tile), and `rounds` does the same for the geese, hens and dog. Traders there are `Trader::Farrier` and `Trader::Alewife` (`of_village()`), at hand only while they are at work; the rest are speakers in `talk` (`Who::of_village()`). `village_deal` does the smith's and the alehouse's own services (`Deal::Village`). `World::village` keeps who was met and the day of the last bargain. The words are in `data/text/village.ron`. |
| `road.rs` | Weather at dawn, trail troubles and the night. `clock`, `time_of_day` and `duration` supply the HUD, menus and travel text. Tests check all twelve period boundaries in `data/road.ron`, dawn rollover and duration rounding. |
| `legacy.rs` | The fallen, the next looter, retirement, the forgiving mode |
| `hints.rs` | First-time hints. The six old advice bits remain reserved. Tests reconstruct legacy boards and check removal without changing hint history. |
| `save.rs` | Saving, loading, the migration chain, field files, bones |
| `data.rs`, `text.rs`, `names.rs` | Reading `data/` and `data/text`; looter names |
| `survey.rs` | Ignored tests that print what cairns and barrows hold and what the road brings, for whoever balances them. |
| `campaign.rs` | Balance campaigns. The trailhead test uses a pursuing Bogwalker to check that the bot handles combat before retrying the road. Tests cover escaping a darkness vault, waiting out a ghost at a gate, looting a wall cache, specialist sales and the reserved mask. The looter follows decoy clues and returns to plundered graves when stuck in a bare field. |
| `tools.rs`, `task.rs` | Climbing and looking gear; long jobs |

### The story

| Module | What it holds |
| --- | --- |
| `story.rs` | Acts, beats, the buyer's errands, strength and trust |
| `dialogue.rs` | The buyer's pages, checked replies and journal entries. Tests cover her reveal, outcomes, odds, reach, replay and saving. Difficulties live in `data/story.ron`, the exchanges in `data/text/story.ron`. |
| `goods.rs` | Unsold finds by stack and partner. At the signpost, `silver.rs` handles payment, false appraisals and refusal. The `camp.rs` tests cover sales, dropped bags, mixed gems, saved claims, stale quotes and payment in kind with two hands. |
| `silver.rs` | Tracks loose coins already counted and each partner's finds. The homecoming dialogue settles the cut, resolves one bluff or records debt. Tests cover partial pours, splitting, dropping, spending, porters, late hires, saved bluffs, payment and refusal. |
| `burglars.rs` | Dealings with passing burglars and peaceful crews. Terms live in `data/camp.ron` and replies in `data/text/burglars.ron`. Tests exercise finite trade, rumour exchange, wages or shares, orders, homecoming, changing sides and rejected offers. The sale test in `camp.rs` covers the overnight trip, saving and reloading, both specialists, the fence and split basket totals. |
| `temperament.rs` | How people without a fixed name talk, from `data/text/temperaments.ron`: three temperaments for each class of burglar, four for everyone else. A hash of the name and the region's seed picks one, so it is never saved, and changing the hash or the order of entries changes who people are. Crew and cult lines are laid over `parley.ron` and `cult.ron`. |
| `conversations.rs` | Other traders, retired looters, occupied benches, passing burglars and looter parley. `data/text/conversations.ron` holds the questions and journal entries. `data/camp.ron` sets the check difficulty and spacing of hails. Tests cover the counters, one-time checks and both ways to meet burglars. The friendly crew test in `faction.rs` checks clicks, hails, news and hostile exclusions. |
| `keepers.rs` | The Sealkeepers, their seals and letters |
| `spread.rs` | The spread of the dead from act two |
| `depths.rs` | The deep level and the last tomb |
| `wyrm.rs` | The Wyrm asleep, heard, woken and awake, and its powers; the princess. `steps_to` counts a walk, `clear_between` looks for walls |
| `ways.rs` | The ways to be done with the Wyrm worked in its hall, and the warning before its roof falls |
| `steal.rs` | Carrying the princess out |
| `gathering.rs` | Who comes to the end; the bargain |
| `ending.rs` | The doom clock, the four endings, the ending sheet |
| `audience.rs` | The king’s reward after a rescue, held as a dialogue before the ending screen. What was said is kept as journal ids. `World::audience_waiting` decides whether he is at the camp. Numbers are `audience` in `data/story.ron`, words `audience` in `data/text/story.ron`, the hall’s creation points `hall_bonus` in `data/legacy.ron`. Tests cover paying once, leaving early, both of her answers, the modifiers, a lost princess and a save half way. |
| `after.rs` | The world after each ending, the lands beyond |

## 7. The front end, file by file

| File | What |
| --- | --- |
| `game.rs` (7,500) | The `Game` node: owns the world, input (`on_key`, `play_key` translates bound keys), event playback, drawing the map, the log (nine rows, four beside a list, three under the pack, on a shade from `log_area`), and every `#[func]` test hook the smoke script calls (`state_line`, `*_line` per system, `stand_in_chamber`, `use_lone_field`, `deal_with` and many more) |
| `art.rs` | Sprites: the original GameMaker strips and the generated sheets; `tile`, `structure`, `dress_wall`, `chamber_cell`, item and creature pictures. Test `every_kind_has_a_picture` |
| `crypt.rs` | Selects matching surface gates and depth-one stonework by mound size, draws octagons, furniture and burial emblems, and masks secret passages for wall shading. Tests hidden recesses and doors on maps and under the pointer. |
| `figure.rs` | Lays a looter together from the sheets in `godot/art/heroic/looter`. A figure goes by a name (`~man_lean.square…+Robe:red`) which every drawing function takes in place of a painted looter's; `Art::sheet` makes the sheet the first time it is asked for, also seated, at a counter, in bed, digging and in the saddle. `cut` says on which layer a piece lies |
| `wardrobe.rs` | The ramps of cloth, skin and hair, and putting one in the place of another. A test holds them to those of `tools/art/sculpt.py` |
| `camp_life.rs` | Draws the people of the camp at what they are doing, the carts with their horses and what they carry, and the painted boards |
| `camp_ground.rs` | Draws the clutter of the camp, the ring, the palisade as it goes up with its timber, and the worn ground between the tents |
| `flora.rs` | Draws undergrowth, crops and deer paths, and what weather and beasts leave on rock, road, turf and litter (`worn`) |
| `paint.rs` | Fallback shapes, for anything without a sprite. Nothing should reach them now |
| `audio.rs` | Effects through a pool of positional players, ambient beds with crossfade, the torch, heartbeat and chant loops, `sound_id` for every `Sound`. Test `every_sound_is_heard` |
| `midi.rs` | The MIDI sequencer; `Cue`s for places, stings and endings |
| `stonework.rs` | Floors, walls, water and ways of the maze and the deep in the new art style, from `heroic/masonry` (`tools/art/stonework.py`). Chooses only by what is remembered. With the old art on, `Art::tile` draws the old strips. |
| `hud_ui.rs` | The status strip including the occupied cairn's disturbance, hand bar, minimap (every kind of outdoor ground needs a colour there, the camp's too), dread edges and work bar. `COUNTRY_BUTTON` sits under the minimap on the first field. The button, the player's context menu and `<` call `back_to_country` in `game.rs`. The label and trailhead directions are in `data/text/country.ron`. `crypt.rs` draws gold corners on noticed walls. |
| `craft_ui.rs` | The card beside a piece of jewelry or grave art under the pointer, in the pack and at a counter. |
| `context_ui.rs` | The right-click window: title, numbered lines, and a note for the chosen one. `game.rs` fills it in `item_menu` and `tile_menu`; `context_pick` carries a line out, and an action that needs a tile goes to aiming by `start_aim`. |
| `status_ui.rs` | The state icons beside the bars, the card under the pointer and the whole list on A. The first row stays over the pack. Tests cover the layout and compare the sheet with `Status::ALL`. |
| `inventory_ui.rs` | Pack selection, item details, storage, belt, paged ground strip and drag previews. `game.rs::pack_key` handles keyboard and button commands. Instructions live in `data/text/hints.ron` under `pack`. |
| `leads_ui.rs` | The Leads page of the journal. U opens it and Tab turns to what has been read. |
| `camp_ui.rs` | Lists of deals, talk, rites, making and orders. The list stands under the bars; its wide pages and the counter hide the bars and the log (`Game::wide_window`). |
| `pages.rs` | The character sheet, the list of keys on F1, and the pages for a looter's end and the story's. Each is laid out once in the largest letters up to the chosen size that fit. Words in `data/text/hints.ron` (`keys`, `sheet`, `death`); a key there is written `{X}` by its default and shown as bound. The `options` run reads `keys_line`. |
| `approach.rs` | Interpolates Radnar and the guard along visible paths to the looter. `guide_pixel` exposes the rendered position to smoke tests. |
| `dialogue_ui.rs` | Portrait and numbered replies at the foot of the screen. The row test checks mouse targets. Controls and journal confirmation live in `data/text/hints.ron`. |
| `cart_ui.rs` | Full-screen ride with the current speaker, the player’s chosen portrait and three reply rows. Tests cover frame order, row targets and the sheet size in `art.rs`. `Game::arrive` saves before opening the ride. Continue and succession bypass it. |
| `trade_ui.rs` | The counter screen. Its buttons press the same keys through `trade_press`. The cells of the pack are as large as its rows allow. |
| `region_ui.rs` | The map of the country: the drawn land in a window of its own (`draw_land`), the net of hexagons, the panel, the walk one stretch at a time (`country_step` in `game.rs` asks the rules), zoom and drag. It stays open while `World::abroad` is some, and the page of an encounter lies over it. Tests check the hexagon under the pointer and the edges of the window. |
| `map_ui.rs` | Level map. Below ground it opens on what is known (`known_view`). The close field map clips `TerrainStrip` rows to remembered cells and shares `art.rs::Barrow` with the field. |
| `codex_ui.rs` | The encyclopedia on F2: the folding index, the search, the article with its picture |
| `zoom.rs` | The steps of the field's zoom. Figures have 64 dots to a tile and the ground 32, so only an even number of screen pixels to a dot of the ground shows them even: the steps are counted in screen pixels, and `set_zoom` in `game.rs` takes the one nearest to what was asked for at the window's size. It also keeps the map on whole pixels at rest. The `display` run checks four window sizes. Draw no figure at a scale of its own. |
| `menu_ui.rs`, `creation_ui.rs`, `options_ui.rs`, `front.rs` | Title and menu, character creation, options, shared drawing for them |
| `settings.rs` | The player's settings in `user://settings.cfg` with 38 bindable actions including digging, guide review and opening the map, text size, contrast, display, volumes, hints and art style. A test restores custom movement on W and M when the shovel and map are added. |
| `settlement.rs` | Drawing the tent town and its passing burglars, and those at work on a burial field with their pits and fires (`at_work`, `trace`). The `market` smoke run uses `market_line` to check movement, both buyers’ refusals, sales and buybacks. |
| `graves.rs` | Which picture an open grave has, with its dead in it or gone (`structures/graves.png`). |
| `landmarks.rs` | Drawing the stone circle and the tower: a picture a tile, up to two tiles taller than it, its floor under it, the part over whoever stands behind, and the same for the map of the ground. |
| `village.rs` | Drawing the village: crops, rails and what stands about go down with the ground (`village_crop`, `village_prop`), houses, people, lamps and smoke are drawn each frame (`village_houses`, `village_folk`, `village_glow`), and `on_the_map` gives the roofs and fields to the map of the ground. |
| `chunk.rs` | The ground drawn a square of tiles at a time |
| `lighting.rs`, `godot/sprite_light.gdshader` | The two strongest lights per visible cell, tested for overlap and duplicate rays. Game and ground chunks share the sprite material. The `chambers` run checks daylight and samples torchlit floor pixels. |
| `shadows.rs`, `godot/cast_shadow.gdshader` | Draws the silhouettes of standing figures and raised furniture between the ground and sprites. A unit test checks which furnishings cast shadows. The `chambers` run checks daylight and moves the apparent torch across the looter to test the shadow direction. |
| `mist.rs`, `godot/mist.gdshader` | The moor's fog covers scenery and figures. The `Foreground` node holds targeting, status marks and combat feedback. The `road` run checks drifting pixels, clicks passing through and rain clearing the mist. The `chambers` run uses `qa_mist_crew` to place two torchlit rivals by the cairn, compares them with and without night mist, and checks that the crypt stays clear. |
| `homes.rs` | The houses of the open country in one piece, with smoke and lit windows, their yards and their people |
| `dog.rs` | The looter's dog, running from the tile it was on to the one the rules have it on, and its shadow |
| `beasts.rs` | The looter's horses and mules, standing, grazing, walking behind and ridden. A gait goes by the ground covered (`BeastView::frame`), so hooves do not slide. `draw_rider` lays the beast, the looter down to the hips (`Art::player_seated`) and the near leg over each other; `BOBS` must match `lift` in `tools/art/horses.py` |
| `engines.rs` | The floors below seen through a chasm, the ways over it, blades, stones, arrows and fire. Sheets from `tools/art/engines.py` |
| `sky.rs`, `godot/sky.gdshader` | One layer over the open country and the burial fields: cloud shadows, the colour of the hour (`HOURS`), gusts, morning haze and rain. Looks only. The `sky` run goes through them on two grounds and reads `sky_line` |
| `airs.rs` | Birds, butterflies, midges, dragonflies, fireflies, bats, an owl, moths round a fire and its smoke, dew, the eyes of animals (`World::eyes_in_the_dark`), falling leaves and the rings of rain on water over the open country, from the clock and the place. Looks only |
| `godot/local_light.gdshaderinc` | Both shaders use the same light map, torch hand, flicker, falloff and frame bounds. The high bit of the source kind marks tiles that block sight and cannot receive floor shadows. |
| `melee_ui.rs` | The marks of a heavy move on the floor, the word or brackets over a creature, and the card of the marked target with its body figure |
| `qa.rs` | Playtest driver queries, combat and magic practice encounters, state and event formatting |
| `feedback.rs` | Interruptible attack playback. The tests cover facing, turn order, interruption, shot and death timing, unseen attackers and visible arcs for `Event::Hurled`. `tools/art/creatures_spirits.py` draws `creatures/poltergeist.png`. Map captions live under `combat` in `data/text/hints.ron`. |
| `grimoire.rs` | Learned rites, preparation details, the supply kit and explicit choices for permanent sacrifices. A layout test covers selection and paging. The HUD shows blood magic effects and the map shows circles. |
| `magic.rs` | Interruptible spell and study playback before combat replies, ally marks, Shroud wisps and HUD timers. `Family::of` chooses a strip for each rite. Six tests cover aim, recoil, self-casts, movement, interruption, hidden targets, study, reversal, criticals, summons and expiry. Captions are in `data/text/hints.ron` under `magic`. |
| `lib.rs`, `../build.rs` | Registration and the menu version. Cargo reads the short Git revision from HEAD and its branch ref, including in worktrees. Without Git the menu shows just the version. |

## 8. The data and the words

Numbers, in `data/`:

| File | What |
| --- | --- |
| `voices.ron` | Whisperer reactions, thresholds, timing and chances |
| `creatures.ron` | Every creature's row: tier, family, stats, steps, the stairs trait |
| `items.ron`, `materials.ron` | Items, sizes, weights, slots, stacks; metals and conditions |
| `backgrounds.ron` | The nine backgrounds |
| `loot.ron` | Burial ranks, coin, tier multipliers, and under `kinds` the rarer things that take the place of common ones in a roll |
| `craft.ron` | What good work does to a price, who was given it, how rich each tomb was made, windfalls |
| `burials.ron` | Kind by rank, wealth, trap counts, decoys and hiding places in the surface mounds |
| `camp.ron` | Stock, prices, rumour tiers, revels |
| `spells.ron`, `arcane.ron`, `blood.ron`, `necro.ron`, `liquids.ron` | School and spill rules. Matching files in `data/text` supply names, menu choices and messages. Spell indices are saved on sheets, so append spells to the enum and ordered table together. |
| `rites.ron`, `recipes.ron`, `snares.ron`, `puzzles.ron`, `testaments.ron` | Sorcery, making, set traps, puzzle templates, testaments |
| `country.ron` | The map of the country: the hexagons, what each ground costs and risks, the road, where the camp and the fields lie, the names along the land. `tools/art/country.py` paints from the same file. |
| `region.ron`, `road.ron`, `provisions.ron`, `legacy.ron`, `rumours.ron` | The country, the road, food and water, the next looter, rumours |
| `leads.ron` | Quests of the camp: how many may be open, first regard of each speaker, and the days, turns and prices of each quest |
| `odrun.ron` | What finding and raising the dead master of melee costs, and her sword |
| `jobs.ron` | The jobs of the village: what each ending is worth, what each piece of news is worth, prices for each band of regard, and how long the boy's candles last |
| `village.ron` | The village: its map, the plans of its houses, prices, everybody's day and the animals about |
| `weapon_moves.ron` | Which weapon has which moves, the ratings that open them, what each costs and does |
| `melee.ron` | Where blows land, what a maimed part costs, what edges, points and blunt weapons do, the heavy moves and the weak parts |
| `story.ron`, `threads.ron`, `keepers.ron`, `depths.ron` | The story's beats and errands, lore threads, the Sealkeepers, the deep |
| `stamps/*.ron` | Hand-drawn chambers by set; the glyph legend is in `stamps/README.md`. A tag `art_*` asks for a whole-chamber picture |
| `districts/*.ron` | The eight maze district themes; each has an ambient bed `amb_maze_<id>` in `godot/audio` |
| `fields/` | Mound kinds and field profiles by ring |
| `tombs/*.ron` | The hand-made tombs |

Words, in `data/text/`: `names.ron` (every proper name, the only place one is spelled), `camp.ron` (the people, their greetings, idle lines and farewells), `creatures.ron` (tell, lore and death lines), `items.ron`, `codex.ron` (the encyclopedia), `village.ron` (the village, its people and its two counters), `odrun.ron` (the dead master of melee), `jobs.ron` (clues of the village's jobs, what is found for them, and what is said to a looter the village likes or does not), `melee.ron` (maimed parts and heavy moves), `weapon_moves.ron` (the moves of each weapon), `shooting.ron` (loading and running out), `strife.ron` (the dead against gangs), `barrow_dead.ron` (the hound, the bowman, the cairn walker, the keener, the pyre-dead and the oathman), `craft.ron` (what is to be seen on jewelry and grave art), `story.ron`, `leads.ron` (the Leads page and its talk), `elven.ron`, `blade.ron`, `below.ron`, `lore.ron`, `threads.ron`, `pages.ron`, `parley.ron`, `cult.ron`, `bands.ron`, `dead.ron`, `whispers.ron`, `voices.ron`, `hired.ron`, `keepers.ron`, `depths.ron`, `tombs.ron`, `signs.ron`, `places.ron`, `road.ron`, `rumours.ron`, `restock.ron`, `perks.ron`, `hints.ron`, `status.ron`. Conventions are in `data/text/README.md`. Every new creature, item, skill, spell or rite needs an article in `codex.ron` (a test checks), and a new state with an icon needs a row in its `states`. Its header comment explains the format, and perks reach the skill articles from `perks.ron`, so both are written without "you".

## 9. Setting up and checking a change

Tools: Rust stable (CI takes the newest, and its clippy has the newest lints), Godot 4.8 stable (standard build), Python 3 with Pillow for art and numpy, scipy and soundfile for sound, ffmpeg, and `xvfb-run` on a machine without a display.

```sh
cargo build                                   # debug library; the Godot editor loads this one
cd godot && godot --headless --import && cd ..   # after any pull that brings new art or sound
godot --path godot                            # play
```

The checks, in the order to run them (from the repository root or `rust/`):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test -p dungeon_core --lib              # about a minute
cargo test -p dungeon_core --tests            # the integration tests in debug (the release ones skip themselves)
cargo test -p dungeon_core --release --test gen_seeds --test economy --test budgets --test balance --test campaign   # about five minutes
cargo test -p dungeon_godot
cargo run --manifest-path tools/barrow_data/Cargo.toml -- check
GODOT=/path/to/godot tools/smoke_all.sh       # every scripted run, about five minutes on a small machine
```

CI (`test.yml`, check `core`) runs fmt, the core tests, the release set (`gen_seeds`, `economy`, `budgets`, `campaign`), a build and clippy, in about eight minutes. It does not run the Godot smoke test: run it yourself before every merge that touches the front end, the generator or anything a scenario walks through.

Pipe long test output through `grep -E "test result|panicked|FAILED"`: a failed equality on a `World` prints megabytes.

## 10. Scripted runs: the smoke test and the playtest driver

**The smoke test** is `godot/tests/smoke.gd` with `smoke.tscn`. Each scenario (`_run_<name>`) plays the real game by keys, clicks and test hooks, takes screenshots, and calls `_fail` (exit 1) when a step does not do what its picture is named for. `shield.gd` keeps the real mouse and keyboard out, so somebody can work at the same desk: send events with `SHIELD.send(event)`, because any other event is dropped. `tools/smoke_all.sh` runs them all in two sets (`a` and `b`, or scenario names), each with its own seed, output folder and save folder:

```sh
GODOT=/path/to/godot OUT=/tmp/smoke tools/smoke_all.sh          # all
GODOT=/path/to/godot OUT=/tmp/smoke tools/smoke_all.sh b        # the second set
GODOT=/path/to/godot OUT=/tmp/smoke tools/smoke_all.sh maze hand  # only these
```

One scenario by hand:

```sh
xvfb-run -a godot --path godot --rendering-driver opengl3 res://tests/smoke.tscn -- \
    /tmp/shots --seed=7 --scenario=maze --save=/tmp/save
```

Screenshots go to `$OUT/<scenario>/`, the log to `$OUT/<scenario>.log`. The runner refuses to run if `smoke.gd` has a scenario that neither list names: a new scenario goes on one list with its seed. `continue` follows `save` and `camp` in the same folder. An exported release build runs any scenario too: `DungeonBlade.x86_64 -- /abs/out --scenario=opening --seed=7 --save=/abs/save` (give whole paths; an exported game reads a bare path from its own folder).

**Practice probes.** `godot/tests/probe.gd` and `probe_guide.tscn` share key controls, fresh games and paired screenshots and text captures. Only these probes enable the last-action trace in `game.rs`, read with `qa_probe_events`.

The `camp` run checks the price and duration of Drink and dice by keyboard. The `night` run uses `alehouse_line` to check customers, poor and fine meals, mood, reusable mugs, beer and water in an empty skin, a tent by the east road and a private bedroll.

The `night` run uses `clock_line` and `qa_camp_strain` to check the HUD and sheet from early morning through evening, a light wound that lasts past the next dawn, and its recovery by midday. `qa_dressed_wounds` checks both estimates on the sheet, improvement and closure.

**Combat probe.** `build.bat --combat` or `godot --path godot res://tests/combat.tscn` opens fourteen interactive fights. `godot/tests/combat.gd` also drives the `combat` smoke scenario on seed 7, checking idle time, opponent counts, attack rolls, restart and the same duel by F and by bump. The script samples `qa_combat_frame` after drawing, checks each contact in order and repeats the duel with rapid input. In `answer` and `sweep` it waits for a heavy move, steps off the marks and checks that the creature is left open; `melee_line()` tells the moves on their way, the openings and the parts maimed. `strife` sets two ghouls on three diggers and watches; `strife_line()` tells who is after whom. `spear`, `axe` and `thrown` make the moves of a weapon with 3 and 4, and `crossbow`, `sling` and `pike` put a weapon in hand that nobody sets out with; `moves_line()` tells which can be made. [Captures and instructions](docs/combat/README.md) cover the PNG and text pairs.

**Prepared rites.** [The twelve rites](docs/magic/rites.md) lists the recipes, costs and effects. The `rituals` scenario in `godot/tests/rituals.gd` checks the list of twelve, the supply kit, cancelling an attribute sacrifice, stopping work and lighting an eternal flame. The old magic probe uses the historical casts for playback checks.

**Magic probe.** `build.bat --magic` or `godot --path godot res://tests/magic.tscn` opens ten practice cases. `godot/tests/magic.gd` also drives the `magic` smoke scenario on base seed 7. It sends Z and Enter and checks natural rolls, action costs, targets and effects using `qa_magic_check` and `qa_magic_state`. [Rites and capture guide](docs/magic/README.md) lists the seed offsets. `qa_magic_frame` reports each stage. The driver checks the three imported strip sizes and the stage order and saves 61 frame and trace pairs.

The `voices` run calls `whisperer_line` with each era, clicks its tile, reopens with D and asks a name, hears a memory and makes a promise. It completes the Bronze request, answers a question and releases the ghost. `tools/art/whisperers.py` draws four spectral poses and three portrait stages per era, plus one spectral silhouette per looter background in `player/whisperer_fallen.png`. Run it from the root with a `build/` directory for a proof sheet. `test_bestiary.py` checks the generated sheets against the files.

The `burglar` run buys and sells, swaps a rumour, negotiates a wage and recruits the ranger. The `gang` run checks trade, wages and shares after a truce. The `shares` run negotiates a percentage, picks up coins with `qa_take_silver`, pays on return and checks the collector's counter against the actual payout. The `silver` run tries a false count and checks the reaction. `shares` and `kept` use `qa_take_treasure` to sell or keep real field finds. `kept` inspects the appraisal, cancels an offer in kind, returns to camp and pays before taking the trail.

The `dialogue` run uses `stand_by_trader` and `dialogue_line` to check the red tent, camera, numbered choices, checks, mouse selection, delivery, trade and farewell. The `story` run checks her conversation again after the reveal.

The `summons` run checks early homecoming, `guard_pixel`, the invitation, reloading and handing over the mask. It also checks both guard posts with `pavilion_pixel`, the closed roof and repeat conversations by mouse. The `story` and `dialogue` runs cover the usual sales threshold. The `night` run checks the free bed by mouse and X, cancellation, dawn, the character sheet, a saved refusal and advice by the alehouse. The bed test in `camp.rs` covers reach, stamina, time and bleeding. The `speakers` run checks the optional first question at each counter. The `tutorial` run checks animated approach and field walkers, accepts the offer, checks the fee, walks to a crypt and back, and reopens the guide after loading. The `trainer` run declines, meets Varashi through X and through the clerk, trains and hires her. `tools/art/camp_guests.py` builds both portraits and figure strips with `ONLY=camp_guests python3 tools/art/build.py --extra`. `test_bestiary.py` compares them to the PNGs. Use `ONLY=grubstake` for the overhead tents, board, wagon and fittings.

The `speakers` run visits the other starting traders and tests both ways a street conversation can start. `story` visits the Sealkeepers, `rumours` speaks to a retired looter and `gang` checks the same window underground. `tools/art/camp_portraits.py` builds the eleven new miniatures with `ONLY=camp_portraits python3 tools/art/build.py --extra`.

The `opening` scenario checks the exported display mode, Godot face, crowned lich, automatic handoff, both Prologue choices, the film paths and aspect ratios, Esc and the title music. It shows the Barbarian and Necromancer before checking the blank slate’s unspent points warning. `music` skips the lich with Space and checks the music through character creation. `continue` clicks past the lich with a living looter.

The `tutorial` scenario takes the cart through all three chapters and checks the guide’s lesson on the country map, including a second departure without interruption and remapped keys for opening the map and reviewing lessons. `hints` skips the cart and uses F4 to revisit a chapter. Both check free choices. `continue` checks that the ride stays closed on reload.

The `leads` scenario plays For Vergevil from Varashi's question to the feast: the promise, the page and its rings, the couple's tomb, the dream, the broken coffin. `leads_line("")` reads the stage and `leads_line("tomb")` and its like move the run along.

The `cup` scenario plays The elven cup from the first cup to the search: the pour that does not work, Radnar's lesson, the skin, the third skin and what it finds. `cup_line("")` reads the stage.

The `blade` scenario has Hild look at a piece of the Dungeon Blade, takes her to the forge, puts it together, and then makes both things of it that it can become. `blade_line("")` reads how the sword stands.

The `country` scenario clicks the return button at a sealed cairn. `surroundings` checks the absence of signs, the keyboard and context menu, re-entry and crossing the edge. `hints_line("sealed")` checks one-time advice at a real entrance in `hints`. `tutorial` follows the guide back from a mound. `sunk` leaves an unmarked grave with `<`. `summons` uses `qa_trail_home` to walk the whole return trail.

The `wanderers` scenario follows a probing rod to a trial pit, hands over a named find, helps a pair for beads, follows them below when the door gives way and checks their fires at night. `wanderers_line` takes `at TURN` of the day, `to probe`, `to dig`, `to open`, `to explore`, `under` and `still`. Use `rich` to add a comb and mirror and `goods` to read back the pack.

The `camp_life` scenario looks at the yard, the ring and the square, speaks to the cook, works four hours on the palisade and brings stakes for it, sees it close, and walks over the edge of the camp onto the moor and back (`camp_life_line` takes `at TURN` of the day and `by X,Y`; `palisade_line` takes `day`, `stakes N` or a number of stakes).

The `below` scenario eats with Aunt Taper, buys a walk at the three skulls, talks the king of the ghouls round and carries his letter, meets Snuff in camp, and then plays the two other roads: the king gets up, and the lamps are sold. `below_line("home")` moves the looter beside her and `below_line("")` reads how things stand down there.

The `gate` scenario finds the dead rider and the sergeant, talks to the chamberlain and to the buyer, gives her name away and looks at the empty tent, meets the two Sealkeepers in the door of the last hall, and then has the fight for the Wyrm's place. `gate_line("threlk")` moves the looter beside him and `gate_line("")` reads how things stand.

The `riddles` scenario hears the knock, plays through the slab and in the hall, tells the Wyrm that it is enough and waits for it to count, stands on the moor with the princess, and then asks the chamberlain and the Sealkeepers about themselves. `deep_talk_line("slab")`, `("sky")`, `("dark")` and `("enough")` move it along. A script that walks into the hall with `wyrm_line("hall N")` gets the Wyrm's page and has to leave it.

The `ground` scenario goes down from the map onto the moor, over its edge and back up, finds a lone cairn, and walks a hexagon of each kind of ground with its map. `remains` digs up a Bronze Age grave, asks the dead one a question, takes the bones away and looks into a grave of every other kind. `surroundings` does the same round a burial field: off it over the edge, back onto it, and up to the map. `wayside` goes to each of the four lone tombs, picks a plant where it stands and looks for herbs from the map. `landmarks` counts the stones and finds the odd one, climbs the tower, sleeps at its hearth and has guests come to the fire; `landmark_line("stones" | "tower")` goes to each on the map and `"king" | "odd" | "stair" | "hearth" | "crew" | "scavenger" | "night" | "count 15"` work on its ground. `delves` goes to all twelve kept houses, down their stairs and into their last chambers, and lifts what is kept there; `delve_line("house 0".."house 11")` goes to one on the map, `"below" | "heart" | "lift" | "out"` work on its ground and `"all"` marks the twelve.

The `jobs` scenario (`godot/tests/jobs.gd`) stands beside each thing that is looked for in the barrows, brings four of the jobs to an end by talk, and shows the village to a looter it shuns and to one it likes. `jobs_line("hill Glove")` lays what a job leads to, `"to Glove"` stands the looter by it, `"Corm Gone"` sets a step, `"word 7"` the village's opinion, and `"news Hand"` brings news; it always tells how everything stands.
The `odrun` scenario (`godot/tests/odrun.gd`) follows the dead master of melee from Varashi's first word of her to the first lesson. `odrun_line("ready")` gives the Melee and the silver it takes, `"hill"`, `"to"`, `"fell"`, `"take"`, `"raise"`, `"morning"`, `"home"` and `"by"` move it on one step each.
The `trainer` scenario meets Varashi at the board, is told by the clerk to come back later, pays Varashi for a lesson in Melee and hires her.

The `village` scenario goes down into the village, stands by five of its people on their strips, looks at the street, the forge and the map of the ground, and goes through dusk, evening and night in the alehouse with a talk and the counter. `village_line("evening bar")` sets the hour (`dawn`, `noon`, `dusk`, `evening`, `night`) and then the place (`green`, `street`, `door`, `bar` or anybody's id), and always tells who is where. `village_talk("tam")` goes up to somebody and speaks to them.

The `wildlife` scenario goes down into an oak wood, sets animals beside the looter and walks at them until they run, cuts up a dead deer, lays one of each kind out dead and has a boar give warning. `wildlife_line("deer 4 6")` sets down four deer six tiles east, `wildlife_line("fell fox")` drops a dead fox in reach, and an empty string counts them.

The `prowlers` scenario stands by elk tracks, sets a snare, meets elk, grouse and a bear, and sits by a fire with wolves about (`wildlife_line("print elk")` finds the nearest prints). The `spots` scenario stands by each small place on its own ground (`spots_line("bothy")`), goes over some and drinks from the spring. The `homes` scenario visits the six households by day and at dusk, and trades, works, helps and sleeps at the farm (`home_line("farm")` stands the looter on its hexagon of the map, and `"door"`, `"goods"`, `"morning"`, `"dusk"` and `"night"` work on its ground).

The `bushcraft` scenario picks berries and wood in the pines, cuts up a trunk, builds a fire and a lean-to, smokes fish, sleeps till dawn and fishes. `bushcraft_line(what)` puts the looter beside the nearest of a thing, or a thing into the pack; `World::qa_bushcraft` lists the words.

The `dog` scenario walks the log way of the marsh, weaves, sets and empties a willow trap, buys the dog from Bryde, lets it point at game, scratches it and sits by a fire with it (`dog_line` takes `"take"`, `"game"`, `"danger"`, `"lame"` and `"hungry"`).

The `horses` scenario buys a horse from the smith, compares the map ridden and on foot, leads a horse and a loaded mule over the moor, looks into the bags, rides at a walk and at a gallop, meets one of the dead in the saddle, sits by a fire and brings both into the camp's lines (`horse_line` takes `horse`, `mule`, `silver`, `ride`, `down`, `load`, `dead`, `lame`, `hungry` and `blown`; `horse_beside` says how far off one is).

The `sunk` scenario notices a grave that nothing marks, then goes to each of the five sunk tombs: every floor from the ledge, a stone let go in the Upside-Down Hill, and the bottom of each. `sunk_line` can put the looter by a stair, a ledge, a plate or at the bottom.

The `context` scenario opens the right-click window by mouse and by Space: a ration and a mug from the pack, a barred line, a mug on the ground, a pool and the belt. `context_line` reads the window and `context_point` says where to click for a line.

The `pack` scenario exercises click and Tab focus, drag and cancel, quick transfer, the action buttons, free tidying and a second page of ground items. `loot` transfers coins both ways through an open urn. `field` also captures mound and travel map zooms.

The `discoveries` scenario uses `stand_by_discovery` and `discovery_line` on seed 7. It checks hidden walls, searches with E, uses keys and clicks to take both wall finds, then enters a secret chamber and opens the sarcophagus. It also walks past a loose stone, samples the gold corners, opens it without E and checks `qa_cairn_disturbance` after opening and looting. `qa_poltergeist` sets up a throw on the next turn to check the animation and Dread.

The `field` run compares `burial_line` at a gate, on its map pin and downstairs, checks the entry signs and uses a generated decoy to uncover a hidden coffin. `qa_march` checks a real departure and leader movement. `qa_bogwalkers` visits a natural spawn and compares clear weather with fog.

Use `await _finish()` to end a successful scenario that exits directly. It lets the audio thread release the game's streams before quitting. Keep `_fail` for failed assertions.

Writing a scenario:

- Start with `game.options_line("reset")` (settings outlive runs) unless the scenario is about options; older scenarios also call `game.use_lone_field()` to play one maze field without a region.
- Use hooks rather than long walks: `stand_in_chamber`, `stand_in_unique`, `walk_to_field`, `deal_with(who, label)`, and the per-system `*_line` hooks, which both act and report. Check state with `state_line`, `body_line`, `screen_line`, `door_line`, `in_view`.
- `_alone()` banishes wanderers before a long action. `_key` returns before the game handles the key: wait two or three frames before reading state.
- A scenario that depends on what a seed generates breaks when the generator reshuffles. Prefer hooks that find the thing wherever it is, and choose a seed that has it (an ignored test that prints what each seed holds is the quick way to choose; `tomb::tests::find_tombs` is one).

**The playtest driver** (`godot/tests/playtest.gd`) takes no shortcuts: it plays a text file of `key`, `keys`, `click`, `drag`, `walk X Y`, `bump`, `pick <label>`, `map N`, `dump N`, `shot`, `save`, `wait`, `go X Y` (a click walk), `work` (lets a long job end), `uses` (what Use offers), `hook NAME [ARG]`, `fuzz N seed` lines and prints the log after each. With `--live` it keeps reading lines that are added to the file until `quit`, so a session can be played a turn at a time. Use it for QA passes and for reproducing a player's report.

## 11. Art, sound and music

**Launch.** `python3 tools/art/startup.py` rebuilds the [desktop icon and opening frames](godot/art/ART.md#launch-art-in-godotfront). `MenuUi` plays the five-second strip only on launch. Export templates start fullscreen and `Settings::load` honours the saved display. The Windows preset embeds the ICO and the Zip step of `release.yml` copies the PNG to the Linux package. Keep the Godot artwork credit in `tools/release/PLAYING.txt`.

**Sprite refreshes.** When Petr asks for a sprite refresh, first show him a preview of the proposed sprites in chat, before replacing the current art or integrating the new sprites into the game.

**Art checks.** Run `python3 -m unittest discover -s tools/art` with Pillow and NumPy. `test_bestiary.py` compares the five frames of each animal and the separately drawn people (including Odrun and the Half Hand) with their generators. `test_held.py` rebuilds both styles in memory and checks transparent margins, fallen poses and lamp brightness. `test_portraits.py` rebuilds the camp faces and player atlas and checks for duplicate layers and missing colour ramps. The Rust picture tests check the saddle crop, lamp selection, compact weapon order and coverage, both sets of camp faces and the timber strip. Two tests in `figure.rs` check every portrait choice and visible garment, layer order and recolouring. The tests in `region_ui.rs` check country sheet bounds and the fenced camp in both views.

**Camp art.** Run `python3 tools/art/heroic_portraits.py --preview faces.png` for the eleven 48-pixel faces, then omit the preview option to write them. Run `python3 tools/art/camp_timber.py` for the palisade and furniture. Both run separately from `build.py`. Old keeps the original faces and 32-pixel props. The `speakers` and `camp_life` scenarios show these at play size.

**Outdoor props.** Run `camp_ground.py` (which uses `camp_props.py`), `camp_life.py`, `homes.py` and `village_art.py` under `tools/art` to redraw the [shared props](docs/play/outdoor-props.png). `test_outdoor_props.py` compares all five strips to their generators and checks the transparent margins of the twenty redrawn frames. The `camp_life`, `homes` and `village` runs visit the three locations.

**Country and story portraits.** Run `python3 tools/art/heroic_speakers.py --preview speakers.png` to see the six households from `heroic_homes.py`, eight villagers from `heroic_village.py` and the three story speakers. Omit the option to write all 17 New portraits. `test_portraits.py` checks the pixels and transparency. The test in `art.rs` checks both styles. See `homes`, `village`, `odrun`, `leads` and `gate` for conversations.

**Looter portraits.** Run `python3 tools/art/player_portraits.py` for `heroic/looter/portraits.png`. The 48-pixel faces share the camp palette and drawing helpers, with skin, hair, eyes and cloth in the inks of `wardrobe.rs`. Add visible clothing and headgear in `portrait_kit.py` and put each new layer in `tools/art/portrait_layers.txt`. The generator and `figure.rs` both read that order. In New the picker, inventory and conversations use the same look and kit as the figure. Old keeps the ten painted portraits. Check the `clothes` and `night` runs for a customised knight and the speaker at the bedroll.

**Sprites.** `python3 tools/art/build.py` redraws every generated sheet deterministically into `godot/art/<items|creatures|structures|obstacles|tiles|surface|camp|ui|player|endings>/`; `ONLY=<module> python3 tools/art/build.py --extra` redraws one set. `godot/art/ART.md` lists each sheet's frames. File names are the slug of the kind's name with spaces and dashes as underscores. Creatures have four frames (idle, idle beat, attack, dead) facing right; clickable structures come in (plain, highlighted) pairs per state; inventory art is 16 pixels a cell. Petr's own art lives in `godot/art/chambers` (whole chambers, wall ends, upright and facing stones, from `tools/art/petr_barrows.py`) and in his redraws of portraits and hirelings; leave it as he made it. After adding a PNG, run `godot --headless --import` in `godot/` and commit the `.import` files it writes.

**Two art styles.** "Art style" in the options (`Settings::old_art`, saved as `show/old_art`) picks between the new figures in `godot/art/heroic/` and the old ones. `Art::sheet` looks in `heroic` first unless the old style is on; a sheet not there falls back to the old. `tools/art/looters_build.py` writes the sheets the looters are laid together from (`bodies.py`, `garments.py`), `tools/art/heroes_build.py` what they hold, the camp people (`folk.py`), the creatures (`beasts.py`) and the hired hands, Maelis and the Whisperers (`company.py`); `tools/art/stonework.py` writes the walls and floors below ground; `tools/art/title_scene.py` writes the new title page. None of them is part of `build.py`. A new held kind needs a sheet in both sets (`everything_that_is_held_is_there_in_the_new_style` in `art.rs`). A new worn kind needs its planes in `garments.py`, a row in `cut` of `figure.rs` and, for its icon, a line in `items_worn.py`; `everything_that_can_be_picked_or_worn_has_its_sheets` says what is missing. The old style keeps one painted figure for each background and shows of the clothes only two coats and five helms. Petr asked for both: "make old art switchable in settings".

Use `ONLY=remains` for the open graves with and without their dead, the pit graves and the bundle of bones (`tools/art/remains.py`). Use `ONLY=moor` for the continuous grass, paired mound paintings, approaches, landmarks and six entrance states drawn by `tools/art/moor.py`. Use `ONLY=pack_gear` for `tools/art/pack_gear.py` and the compact and tall gear pictures in `ui/kit.png`. Both use the `--extra` command above.

**Moor mist.** `ONLY=mist python3 tools/art/build.py --extra` runs `tools/art/mist.py` to rebuild `surface/mist.png`. The front-end sheet test checks the path used by `mist.rs`.

**Alehouse.** `tools/art/items_tools.py` draws the wooden mug, empty mug and beer skin, each with a separate pack picture. The front-end test checks the three states. `ONLY=grubstake python3 tools/art/build.py --extra` generates `camp/customers.png`. The bestiary test compares the six poses per background with the file.

**The Red Princess.** `tools/art/creatures_sorceress.py` draws the two seated buyers and the blood sorceress. Rebuild with `python3 tools/art/build.py --creatures`. The `story` run captures the tent before and after `buyer_unveils`. `python3 tools/art/test_bestiary.py` checks every creature strip and the player sheets tinted for risen looters.

**Maelis.** `tools/art/creatures_living.py` draws her chained, asleep without chains and awake. The front-end test `the_princess_can_lose_her_chains_without_waking` checks the three choices in `art::princess_look`. The `depths` and `steal` runs capture captivity and release.

**The king.** `ONLY=king_portrait python3 tools/art/build.py --extra` draws `portraits/taranor.png` after the prologue film. The `endings` run pays the reward, asks for her hand and leaves with Esc before it checks the ending screen.

**Portraits and market.** `tools/art/ysveth_portrait.py` and `tools/art/maelis_portrait.py` generate the four story faces. Run `build.py --extra` with `ONLY` set to the module stem, then `test_bestiary.py`. The `story`, `depths` and `steal` runs check `portrait_line` against the reveal and rescue. The market rugs come from `grubstake.py` and both buyers from `creatures_folk.py`.

**The three schools.** The Z list in `game.rs` opens `World::magic_rows`. The cursor holds a pending action until a click or Enter. The `schools` run in `godot/tests/schools.gd` uses `qa_magic_start`, `qa_highlight` and `qa_school_state` to check an aimed oil throw, cancellation and Fire Hands from a scroll. `magic.rs` and `hud_ui.rs` draw tile effects, servants and casts. `tools/art/items_tools.py` draws the books and spell scroll. `players.py`, `portraits.py` and `grubstake.py` draw the necromancer, covered by `test_bestiary.py` and the front-end picture test.

**Rite sprites.** `ONLY=magic python3 tools/art/build.py --extra` uses `tools/art/magic.py` to rebuild Gravefire, Black Sun and Bloodthorn under `godot/art/magic/`. The sheet test in `art.rs` checks the paths in `magic.rs`. The [art manifest](godot/art/ART.md#rite-animations-in-magic) lists the frame ranges and pivots.

**State icons.** `ONLY=status python3 tools/art/build.py --extra` runs `tools/art/status.py` to rebuild `ui/status.png`, one 16 pixel frame per `Status`. The `status` scenario in `godot/tests/status.gd` checks the row, the cards, the list, and their place beside the pack, the sheet and work in hand. Its hooks are `status_line` and `status_icon`.

**Entrance tiles.** `ONLY=crypts python3 tools/art/build.py --extra` rebuilds the three `tiles/crypt_*.png` sheets. Run `python3 tools/art/crypts.py` for the comparison and enlarged sheets in `docs/play`. `crypt::tests::each_gate_matches_the_crypt_below_it` checks every gate and the zone below it on seed 2. On seed 19 the `chambers` scenario checks both sheet sizes and surface art, then uses `stand_at_crypt` and `stand_in_crypt_octagon` for three gates, landings and eight-sided graves alongside the five existing chamber pictures. The `deep` run uses seed 8 for a lit encounter with the blood-bound where the looter can cut the thread and ask a question.

**Sound.** `python3 tools/audio/build_audio.py` synthesises every effect, loop and ambient bed into `godot/audio` and writes the manifest `sounds.json` (id, bus, loop, positional, volume, files, use); `--only id,id` rebuilds a few, `--imports` sets loop flags in the `.import` files after Godot has imported new files. Each sound is a decorated function (`@sound("id", kind, bus, use, ...)`). Every id in the manifest must be played somewhere and every maze district must have a bed (test `every_sound_is_heard`).

**What plays when.** Sounds in the world come from `Event::Sound { sound, at }` through `audio::sound_id`; sounds out of sight from `Event::Heard`; interface and cue sounds from `Audio::play`. Beds follow the place (`Audio::set_place`), the maze district underfoot (`set_district`) and dread (`set_fear`: the dread bed underground from half of Nerve, the heartbeat from three quarters). The torch and the cultists' chant are positional loops.

**Music.** MIDI in `music/midi`, played by `midi.rs` through one player: a theme per place (title, camp, surface, crypt), stings for death, home, the story's beats and each ending (`tools/music/stings.py`).

**Cart prologue.** `tools/art/cart.py` draws six 400×120 frames of the dawn ride for both art styles. Rebuild `godot/art/heroic/cart.png` with `ONLY=cart python3 tools/art/build.py --extra`. `tools/art/test_cart.py` checks the strip and animation against the generator.

**Prologue films.** `MenuUi` plays `godot/front/dunmere.ogv` on startup and offers both films under Prologue. The audience is 480×360 at 8 fps for 81 seconds. Its editable score is `music/midi/mus_dunmere.mid`. The animated tale in `godot/front/hollowmoor.ogv` is 1280×720 at 12 fps for 77 seconds. Keep the text at full resolution. The choices use `prologue` in `data/text/hints.ron`. Both films carry Vorbis sound on Voices. Verify a new Theora encode with `ffmpeg -v error -xerror -i <file> -f null -` and check playback in Godot. FFmpeg 7.1 produced clean interframes for the tale. The local 8.1 build needed independent frames (`-g 1`) for the audience.

## 12. The path a feature takes

### Rival crews

The [five studies](docs/crews/README.md) cover membership, expeditions, claims, cooperation and personal history. Each of the following modules has its own file of the same name under both `data/` and `data/text/` with the extension `.ron`.

- `crews.rs` holds the field rolls, party assignments, camp departure and personal memories. `restock.rs`, `expedition.rs`, `wanderers.rs`, `field_talk.rs`, `burglars.rs`, `hire.rs`, `strife.rs` and `faction.rs` record work, injuries, hires and succession. `testament.rs` adds journal pages. Tests cover identity, odds, hired and missing members, succession, replacements, repeat visits and payout.
- `procession.rs` musters one available crew at the trail and walks it to a real cairn, through the stair and back. `crews.rs::share_the_trail` sets their initial truce, subject to personal grudges and reputation. The normal gang scheduler handles fighting and parley. Tests cover rotating departures on the interval in `data/crews.ron`, peaceful passage, betrayal, friendship, obstructions, paired stairs, partial work, return order, flight, generated terrain, reloads and the first field's ten places.
- `territory.rs` checks witnessed interference with intact burials on the same mound. `action.rs`, `arcane.rs` and `arcane_rites.rs` cover hand work and spell damage. Tests cover sight, stairs, peaceful transit, warnings, magic, negotiation, stale replies and payment.
- `compact.rs` records a single agreement to work a particular lid. `loot.rs` settles newly generated goods and `raids.rs` records the report. Tests cover odds, stale targets, traps, splitting actual goods, protected items, both opening orders and save replay.
- `dialogue.rs` and `conversations.rs` add DigTerms. `dialogue_ui.rs` leaves room for the claim and selection note. `game.rs` draws a named party member in their camp kit. The extended `wanderers` run uses `crew_line` and `qa_crew` to meet the camp leader on the trail, check both offers, back out, sign and follow the moving party. The `gang` setup also handles a short sight line inside a small room.

### First expedition studies and tests

The five [expedition studies](docs/expeditions/README.md) include source comparisons, design choices, screenshots and player trials to run. `docs/expeditions/first-fields.csv` records 64 regions from 0.85. The sampler is in `diggers.md`. The changes use save format 94.

- `hints.rs` appends LastBreath and LoadedBridge to the existing hint bits. Tests cover grabs, pits, visibility, load changes, repeated hints and the saved mask. `fight.rs` checks guarded steps with zero and one stamina and Sidestep. Keep `data/text/hints.ron`, `tutorial.ron` and `codex.ron` consistent with actual movement.
- `wanderers.rs` and `conversations.rs` provide a read-only DeeperCairn reply. `data/field_walkers.ron` sets the number of remembered upper mouths and rounding distance. `data/text/wanderers.ron` supplies the directions. Tests cover targeting, distance, stale speakers, old maps and exclusions. The `wanderers` run uses `qa_wanderers("landings")` and selects the real reply.
- `data/lower_cairns.ron` and `lower_cairns.rs` use + for empty bends and w for existing wings on earthen detours. Tests walk both routes, block the hall, check vault access, and compare the old rooms and random streams.
- `carry.rs`, `world.rs`, `drop.rs` and `menu.rs` project pickups onto carried grids. Text in `data/text/menu.ron` feeds the pack and ground menus. Tests cover placement, stacks, burden, gem identification, fragile goods and carried containers. The `pack` run checks `qa_pack_load` against the drawn line in `inventory_ui.rs`.
- `legacy.rs` builds Aftermath from fatal events. `pages.rs` draws it with the death words in `data/text/hints.ron`. `save::Header::can_continue`, `menu_ui.rs` and `game.rs` distinguish a pending rescue. Tests cover report evidence, location, inheritance and reloading. The `death`, `heir` and `options` runs inspect the report and rescue paths.

### Implementation order

1. The rule in a core module, its numbers in a `data/*.ron` row read through `data.rs`, its words in `data/text`.
2. An `Action`, an `Interaction` in `interactions_at`, or a `Deal` at a trader; `perform` returns `Event`s for what happened.
3. Unit tests beside the code, using the helpers there (for example `dice(w, (a, b))` in the puzzle and thread tests forces the next 2d6; `World::from_rows` builds a small level from text).
4. `save::VERSION` and a migration step if the saved world changed.
5. The key in `settings.rs` bindings and the list of keys in `data/text/hints.ron`, the screen or menu row, the sprite (`tools/art` and `art.rs`), the sound (`tools/audio`, `sounds.json`, `audio.rs`).
6. A codex article for anything a player can meet, hold or cast. If the rule itself changed, the page that explains it too (`combat`, `magic`, `cairns` and the others in `data/text/codex.ron`): numbers in tables and boxes follow the data, numbers in sentences do not.
7. A smoke scenario with assertions, and a hook in `game.rs` if it needs one.
8. A paragraph in `README.md` if a player needs to know it.
9. The decision entry (section 3, rule 6), the pull request with screenshots, CI, merge.

## 13. Saves, migrations and the kept release saves

- `save::VERSION` is 95. The field's crew state follows potions at the end of the saved world. Restore it before replay actions. Old fields with rivals keep their existing leaders. The v94 migration tests cover a field and replay with and without a live crew. The old enum indices are unchanged.
- Version 93 appends `World::potions`, what the looter knows of potions and what is at work in them, and a test loads a version 92 world and replay. Version 92 appends `World::looks` (the look of the looter and of those before them), and a looter has eleven slots and not eight: `clothes::slots` writes a leading 2 and reads the old eight as well. Shirts in an old save move to the shirt slot on loading (`sort_layers`), and a looter from before gets the look of their background. A test loads a version 91 world and replay. Version 91 appends `World::wanderers`, what the burglars out on a field have done on this visit. Version 90 appends `World::pales`, how far the palisade has come, and a test loads a version 89 world and replay. A camp of an older size is pitched anew on its hexagon (`rebuild_camp`, `adopt_palisade`), and a replay that walks the old one is refused. Version 89 appends `World::engines` (the traps that go on working, the unmarked graves, the sunk tomb under the ground), and a test loads a version 88 world and replay. Version 88 appends `World::stable`, the looter's horses and mules, and a test loads a version 87 world and replay. Version 87 appends `World::kennel`, the looter's dog, and `World::yard`, what a household has made of its ground, and a test loads a version 86 world and replay. Version 86 appends `World::bush`, what was picked, the cold and the fish caught, and a test loads a version 85 world and replay. Version 85 appends `World::odrun`, how far it has come with the dead master of melee, and a test loads a version 84 world and replay. Version 84 appends `World::delves`, and a test loads a version 83 world and replay; ground with a kept house under it that was walked before there were any is made again when the looter next comes to it. Version 83 appends `World::remains`, whose bones lie where and which cairns are of the Bronze Age, and a test loads a version 82 world and replay; fields made before have no such cairns. Version 82 appends `World::training`, and a test loads a version 81 world and replay; development points left in it come back as silver with the fence. `Deal::Raise`, `Choice::Train` and `Action::TrainSchool` stay in their enums so that older replays can be read, and do nothing. Version 81 appends `World::jobs`, how far the jobs of the village have come and what it thinks of the looter, and a test loads a version 80 world and replay. Version 80 appends `World::landmarks`, and a test loads a version 79 world and replay; ground walked before gets its landmark when the looter next comes to it. Version 79 appends `World::melee`, the parts maimed and the heavy moves of a fight, and which moves the looter has learnt, and a test loads a version 78 world and replay. Version 78 appends `World::village`, who has been met there and what was agreed that day, and a test loads a version 77 world and replay; a world standing on the village's hexagon gets the houses on loading. Version 77 appends `World::wayside`, and a test loads a version 76 world and replay. Version 76 appends `World::wildlife`, the day the herds were last set down and what was killed, and a test loads a version 75 world and replay. Version 75 appends `World::setting`, the hexagon round a field, and a test loads a version 74 world and replay. Version 74 appends `World::wild`, and a test loads a version 73 world and replay. Version 73 appends `World::country`, and a test loads a version 72 world and replay. Version 72 appends `World::deep_talk`, and a test loads a version 71 world and replay. Version 71 appends `World::gate`, and a test loads a version 70 world and replay; a world where she already had the Wyrm's place keeps that ending. Version 70 appends `World::below`, and a test loads a version 69 world and replay. Version 69 appends `World::blade`, and a test loads a version 68 world and replay. Version 68 appends `World::elven`, and a test loads a version 67 world and replay. Version 67 appends `World::quests`; older worlds start with none. A test loads a version 66 world and replay, another saves in the middle of the quest. Version 66: Each field keeps its own expedition paths, crews and extra dig tally. Recovery deadlines travel with the looter. Saves and replay starts through 64 date recovery from the saved clock. The version 65 test checks that a treated light wound’s remaining time is halved just once. Treated serious wounds start their three days at upgrade. Tests cover formats 48 and 64, two deadlines across fields, forgiving rescue and a new looter. Version 64 appended the mug, beer skin and keeper order. A version 63 test checks old waterskins and replay actions.
- Version 63 added rituals after magic. The looter carries the kit, scrying and pact between fields. Waiting circles and wards stay on their own field. The version 62 test checks worlds and replays with the older magic record and no prepared rites. Old lessons and scrolls map to the twelve entries on reading.
- Version 62 added magic. Magic follows the version 61 cairn record. Spellbooks, sheets, blood trails, servant equipment and field liquids survive saving and loading. Each field remembers wall checks and gold markers, disturbance scores and partial intervals. Tests cover migration from version 60, reloading and leaving a field on the shelf. Older fields start quiet with no checks used.
- Version 60 added burial profiles and paired structure IDs for decoys. Earlier worlds and replays get an empty list. Tests check the version 59 tail and a round trip through the field shelf.
- Version 59 appends field-local raid reports and plans, searched ground and the circular hill, plus the Dig action and DigGround job. World and replay tests restore version 58 with its mood and meetings. Previously made fields keep their ground. Version 58 appends `Personal` (meetings, mood and daily comforts) after `Goods`, `Meet` at the end of `Action` and `SleepHome` at the end of `Interaction`. Regional saves without an answer get one invitation, deferred until camp. Tests cover v55 through v57, paid lessons, goods, a matching refusal replay, missing or stale replay data, v58 persistence and walking up in both kept release saves. Field changes carry personal history, successors start fresh. Version 57 appends `goods::Goods` after `CampGuests` and `KeepFinds` after `AskFighter`. The version 56 world and replay test keeps the silver tally and starts with no item claims. Version 56 appends `CampGuests` after the silver ledger and adds `AnswerGuide` and `AskFighter` at the end of `Action`. Version 58 restores pending invitations for older saves. A version 55 world and replay test checks a nonempty ledger, shares and the silver action. Version 55 appended `silver::Ledger` and `DivideSilver` after `AnswerGhost`. The version 54 migration test checks existing shares and replay actions. Version 54 appends negotiated percentages by hand index after `Voices`. Version 53 added `Voices` after `Dealings` and `AnswerGhost` after `BargainWith`. The migration tests cover version 51, 52 and 53 worlds and replays, including a named ghost and a burglar account. The market migration replaces two existing roadside props in place. The kept v0.8 save test checks both new buyers. From 48 (release 0.8) on, a step may not refuse.
- From 0.86 onward, keep the default world in `user://save-v0.86` across releases. Leave `user://save` for earlier builds. Settings stay in `user://settings.cfg`. Smoke runs with `--save=<folder>` override the default. To check the default, use an isolated game data folder and run without that flag.
- The 0.86 fixture uses format 95. The 0.85 and 0.84 fixtures both use format 94, the 0.83 one format 93, the 0.82 one format 89, the 0.81 one format 66. `tests/saves.rs` loads and plays all eight fixtures. Its lower cairn test compares the original 0.84 field with the 0.85 camp and paired stairs on the same seed. Release notes are in `tools/release/notes/v0.86.md`. The menu test expects 0.86 and the Windows export preset uses 0.86.0.0.
- The `v0.8` tag ships save version 57. Its test save uses the full Cargo version, `tests/saves/v0.8.0/`, because `tests/saves/v0.8/` already holds the version 48 candidate. Keep both files unchanged.
- A save is the field in hand (`world.sav`) plus a file per other visited field (`field_NN.sav`), the bones of the fallen, and a replay. `save::forget` clears them for a wholly new game.
- `rust/dungeon_core/tests/saves.rs` loads the save kept for every release (`tests/saves/<release>/world.sav`, listed in `RELEASES`) and plays on from it. For a new release, write its save once on that release's code: `RELEASE=vX cargo test -p dungeon_core --test saves write_the_release_save -- --ignored`, then add `("vX", VERSION)` to `RELEASES`. The test refuses to overwrite a kept save.
- Saved enums: add variants at the end. A `#[serde(skip)]` field costs no version, but is lost on load.

## 14. Releasing

1. Write `tools/release/notes/vX.md` (what is in the release, how to start it, what is known to be missing). The publish step fails without it.
2. Keep the release save (section 13) if this release has a new save version.
3. Bump the workspace version in `Cargo.toml` (and `Cargo.lock`), `config/version` in `godot/project.godot`, both versions in `godot/export_presets.cfg`, the menu test in `rust/dungeon_godot/src/lib.rs`, `tools/release/PLAYING.txt` and the links in `README.md`; the menu shows `dungeon_godot::version()`.
4. Merge all of that to `main`, then push the tag: `git tag vX && git push origin vX`. A Claude cloud session cannot push tags or create them through the API (both are refused), so a person makes the tag: either that command, or on the GitHub site Releases, Draft a new release, a new tag `vX` on `main`, Publish. The workflow attaches the zips and notes to a release that already exists.
5. `release.yml` then builds the Windows library on `windows-latest` and the Linux one on `ubuntu-latest`, downloads Godot 4.8 and its two release templates, exports both builds from Linux, plays the opening scenario on the Linux build under xvfb, zips each with `LICENSE.txt`, `PLAYING.txt` and the font licences as `DungeonBlade-vX-windows.zip` and `DungeonBlade-vX-linux.zip`, starts the Windows build headless on Windows to see that its library loads, and publishes the GitHub release with both zips.

For a trial, dispatch the workflow on a branch and leave `publish_tag` blank. It keeps both zips as artifacts. To recover a failed release after fixing the workflow, dispatch the fixed branch with `publish_tag` set to the existing tag. This **publishes** both builds. Both platforms and the notes use the same tagged commit, checked again before publication.

The Linux opening runs under Xvfb with Openbox. Wait for `wmctrl -m` before starting the game so the fullscreen request has a window manager to handle it. Make the export folders first. The editor loads the debug library, so the release one is copied into `target/debug`. The exported game reads bare paths from its own folder. The Windows runner uses `7z` and the game wants Windows paths (`cygpath -w`).

## 15. The tests that keep the game whole

| Test | What it holds the game to |
| --- | --- |
| `tests/gen_seeds.rs` (release) | 200 generated fields pass validation within a few rerolls. Any generator change can tip it; run it, not only the debug set |
| `tests/economy.rs` (release) | A field's loot is 40,000 to 60,000 silver; each district sits in its tier's band; no camp stock one buyer takes at full value. Read its printed figures after any change to loot, themes, stamps or the generator |
| `tests/balance.rs` (release) | Every creature row against the starting builds, by tier: a new creature must sit in its tier's blows band |
| `tests/budgets.rs` (release) | Time budgets for generation and turns; fails at 1.5 times the budget |
| `tests/campaign.rs` (release) | A greedy looter, six seeds, two backgrounds, 25 expeditions: no stalls, every campaign leaves its first field, the near ring's median haul is 150 to 400 silver, costs at most 60, deaths under a quarter |
| `tests/saves.rs` | Every release's save loads and plays on |
| `codex.rs` tests | Every creature, item, attribute, skill, spell and rite has an article; every article is in the index; no link is dead; the prose is in house style and never says "you" |
| `dungeon_godot` `every_kind_has_a_picture` | Every sheet named in code exists; every item, gem, creature and background has its picture |
| `dungeon_godot` `every_sound_is_heard` | Every recorded sound is played; every sound asked for was recorded; every district has a bed |
| `carry.rs` tests | Tidy preserves rotations and split stacks at zero turns, retains a tighter hand-packed layout on failure, and checks drop previews for full stacks, belt size and nesting |
| The smoke runs | Every scenario does what its pictures are named for |
| `tools/barrow_data` | Stamps, themes and profiles are well formed |

## 16. Pitfalls

- Run `godot --headless --import` after pulling new art or sound; without it sprites fall back to painted shapes and the game can panic on `res://front/retro.tres`.
- Build the debug library before opening the Godot project for the first time, or Godot cannot find the `Game` class.
- Tests that move the looter by hand and then call `interactions_at` need `w.refresh_sight()` first.
- Tests that move the clock must also set the actors' `next_time`, or `perform` underflows in its time accounting.
- Tests that run long in the dark must reset dread or mark creatures as already met, or the looter panics.
- The story only runs in a region game (`world.region.is_some()`); a test makes a practice field storied with `w.region = Some(Region::new(seed))`.
- Near-ring fields stop at tier 2. Tier 4 and 5 creatures only generate on middle and far fields (`World::new_game_in` with `FieldParams`, or `game.use_far_field()` in a script). Near fields (slots 0 to 3) have no maze.
- Adding a stamp, a theme row or anything that draws from a generation stream reshuffles maps: smoke scenarios that rely on what a seed holds can break, and `gen_seeds` can tip. Tags on stamps do not change the streams.
- Messages are tested by exact text in places; a new log line in a common path (sight, a step) can break them. Prefer a silent state change and a hook.
- A `TradeUi` method the game calls must not bind `Game` again (double borrow). Screens talk back through deferred calls.
- `playing` stays true in a smoke run when the looter is dead; check `game.is_alive()`.
- Dropping an item costs no time, so per-turn hooks do not see it.
- A save version bump makes every old checkpoint unusable for QA scripts that load a saved state.
- On the cloud machines: CPU is small, so run the release tests and the smoke runner in the background or with long timeouts, and never in parallel with each other.
- In GitHub Actions bash, `! grep ...` does not fail a step: write `if grep -q ...; then exit 1; fi`. A pipe through `tee` hides the exit code unless `set -o pipefail`.

## 17. What is left to do

- **The Should rows** of the owed backlog in `docs/HANDOUT.md` section 8: buried mounds found by Detection, bone-walkers standing again unless the skull was smashed, the ghoul dragging its prey, spider webs, rats distracted by rations, false shapes for the haunted, gangs that follow or split a tomb, a dead hand raised by the cult, the fourth-tier false clues of three vault kinds, whispers as a source of a lord's name, and others. Each is small; pick one, build it by section 12, record it, and strike it out in the table.
- **Balance from players.** Barrow lords cause about half of the greedy campaign looter's deaths (left as designed, see the 14f entry). The economy holds to the first row of the table for a greedy looter; the deeper rows are held by the district bands. Real players' numbers should drive the next pass.
- **Definition of done** (`docs/HANDOUT.md` section 10): the items that need outside people (a first-time player finishing an expedition unaided, a Windows run by a person).
- **Only Petr can:** find outside players, run the Windows build on his machine, and send a setting file if he wants his own names in place of the working ones (one edit to `names.ron`).

## 18. Words of the game and their names in code

| In the game | In code |
| --- | --- |
| The looter | `ActorId::PLAYER`, `Character`, `Background` |
| Stamina, wounds | `Health`, `wound::Wound`, `Severity`, `Location` |
| Dread, Nerve | `Actor.dread`, `World::nerve()`, `Fear` |
| A check, a push | `check::check`, `CheckResult`, `Action::Push` |
| The camp and its people | `camp.rs`, `Trader`, `Deal`, `World::offers` |
| The veiled buyer | `Trader::Patron`; once unveiled, the sorceress (`ActorKind::BloodSorceress` at the end) |
| A field, the region | `FieldParams`, `Region`, `Slot`, `region::move_field` |
| A mound, a barrow, a crypt | `MoundInfo`, `MoundState`, level 1 |
| The maze, a district | level 2 (`maze::MAZE`), `District`, `data/districts` |
| The deep, the last tomb | level 3, `depths.rs`, `data/tombs/last_tomb.ron` |
| A hand-made tomb | `tomb.rs`, `Socket`, `data/tombs/<id>.ron` |
| A gang, a cult cell | `Gang`, `Band`, `Standing`, `Approach` |
| A hired hand | `Hand`, `Hire`, `Order` |
| A rite | `RiteId`, `Price`, `Action::Rite` |
| A testament, a lore stone | `testament.rs`, `Fragment` |
| A beat, an act, an errand | `story.rs`, `Story`, `When`, `Want` |
| The Wyrm and the princess | `ActorKind::LichDragon`, `WyrmState`, `ActorKind::Princess`, `PrincessFate` |
| An ending, the world after | `ending.rs`, `After` |
| The fallen, the next looter | `legacy.rs`, `World::next_looter`, `ActorKind::RisenLooter` |
| A forgiving world | `World.forgiving`, `World::wake_spared` |
| First-time hints and legacy boards | `hints.rs`, `World.hints`, `StructureKind::DiggersTip` |
