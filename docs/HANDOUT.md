# Dungeon Blade: implementation handout to finish the game

> **The game is finished to the plan (milestone 14 done, release 0.8).** For a map of the whole project as it stands, how to build, test and release it, and what is left, start with [`AGENTS.md`](../AGENTS.md) at the repository root. This file remains the record of how milestones 12 to 14 were planned and the decisions taken (sections 9 and 12), and holds the owed backlog (section 8).

This handout is everything an implementer needs to take Dungeon Blade Reforged from where it stands to a finished game with no placeholders. It is written for whoever picks the work up next, whether a Claude thread, another coding agent or a person, and it does not assume access to anything outside this repository except where it says so.

Work through section 7 in order. Each part there is one pull request (or a small run of them) with its goal, what to build, where the code goes, the tests and the line that says it is done. Section 8 is the backlog of smaller rules still owed from earlier milestones, and section 9 settles the design questions that were still open, so nobody has to stop and ask.

As of 21 December 2026: `main` is at PR 109, save version 48, 729 core tests pass (3 ignored), 55 scripted Godot runs, CI green. Milestone 14 is done: 14a housekeeping, 14b the owed rules, 14c the playing and trade screens, 14d options and the forgiving mode, 14e the diggers' boards and first-time hints, 14f the campaign test and saves that last, 14g release builds for Windows and Linux with version 0.8 on the menu, and 14h the last sweep for placeholders (every kind drawn from a sprite, every recorded sound played, a bed for every maze district, the README for players).

## Contents

1. [Where the game stands](#1-where-the-game-stands)
2. [Sources of truth](#2-sources-of-truth)
3. [Standing rules for the work](#3-standing-rules-for-the-work)
4. [Setting up a machine](#4-setting-up-a-machine)
5. [How the code is laid out, and how a feature goes in](#5-how-the-code-is-laid-out-and-how-a-feature-goes-in)
6. [Pitfalls that have cost time before](#6-pitfalls-that-have-cost-time-before)
7. [The remaining work, part by part](#7-the-remaining-work-part-by-part)
8. [The owed backlog](#8-the-owed-backlog)
9. [Decisions on the open questions](#9-decisions-on-the-open-questions)
10. [Definition of done for the whole game](#10-definition-of-done-for-the-whole-game)
11. [What only Petr can do](#11-what-only-petr-can-do)
12. [Decisions made while finishing](#12-decisions-made-while-finishing)

---

## 1. Where the game stands

The design plan has 14 milestones in three phases. Milestones 1 to 12 are merged and complete. Milestone 13 is merged and complete (13a to 13f). Milestone 14 is merged and complete (14a to 14h).

| Milestone | State | Pull requests |
| --- | --- | --- |
| 1 Clock and actors | Done | 1 |
| 2 Sight and light | Done | 2 |
| 3 Checks and character creation | Done | 4 |
| 4 Combat and first enemies | Done | 6 |
| 5 Noise and behaviour | Done | 9 |
| 6 Tools and obstacles | Done | 10 |
| 7 Items, containers, traps, locks | Done | 12, 13 |
| 8 Save, data files, the camp | Done | 14, 15 |
| 9 Field and maze generator (9a to 9d) | Done | 16 to 20 |
| 10 Roster, rivals and haunting (10a to 10e) | Done | 21 to 27, 30, 36, 50 |
| 11 Sorcery, brewing, puzzles, testaments, snares | Done | 56, 58, 66, 68 to 71 |
| 12 Persistent world | Region (12a), death and the next looter (12b), retirement, rumours and camp reactions (12c) merged. Sockets and the five hand-made tombs (12d) merged. Done | 72, 73, 75, 77, 79, 80 |
| 13 Story | Story spine and the act 1 errands (13a) merged; her act 2 errands, rites, strength and the Sealkeepers (13b) merged; lore threads, the true name and the creature journal (13c) merged; the spread and the hands in the story (13d) merged; the deep, the Wyrm, the five ways past it, who comes to the end, the doom clock and the four endings (13e) merged; the world after each ending, the lands beyond, the ending pictures and music (13f) merged | 81 to 95 |
| 14 Finish | Sound set (PR 5), art set (PR 7 and later), balance passes (41, 47, 52) and QA passes (32 to 67) done early. Housekeeping (14a), the owed rules (14b), the screens (14c), options with the forgiving mode (14d), the first expedition (14e), the campaign test and lasting saves (14f), release builds (14g) and the last sweep (14h) merged. Done | 96 to 109 |

What a player can do today: build a looter from eight backgrounds or a blank slate, buy kit at a camp of nine traders, walk the trail to a generated field of about 100 mounds (360 by 240 tiles), break in with pickaxe, shovel, crowbar or rope, loot burials by rank, meet 24 kinds of creature including rival gangs, cultists, barrow lords and the three hands of the lich, use eight rites and fourteen recipes, solve six kinds of puzzle vault, read sealed testaments, walk a region of twelve fields, die, and carry on as the next looter in the same world.

What is missing, in short:

- **Milestone 12:** done.
- **Milestone 13:** done.
- **Milestone 14:** done. What is left is the owed backlog of section 8 (Should and Could rows) and balance from players' numbers.

Open pull requests that are not ours: Petr's own art redraws, PR 59 (ranger and mage portraits) and PR 64 (hirelings and Princess Maelis at 64 by 64). Leave his branches alone and expect `godot/art` to change under you when he merges them.

## 2. Sources of truth

| Source | What it settles | Where |
| --- | --- | --- |
| Game design document (five tabs: Design, Rules reference, Bestiary, Items and economy, Technical specification) | Every rule, number, stat block, price, and the milestone plan. Its Design tab ends with the Implementation log, where every decision taken while building is recorded | https://claude.ai/artifact/SqBhxzysRsunSSRD2BVfqc (a Claude Doc) |
| Generated barrow mazes design document | The field and maze generator, district themes, burial ranks, sealed testaments | https://claude.ai/artifact/6mu24UVhvAN71rXx97uSoj (a Claude Doc) |
| `data/` and its READMEs | The numbers the game actually uses. Tests read them | this repository |
| This handout | The order of the remaining work, what each part must do, and the decisions in section 9 | `docs/HANDOUT.md` |

When they disagree: a number in the Rules reference beats an older choice in code, unless the Implementation log records a decision to differ; this handout's section 9 settles questions the documents left open; and the code and data, once a test asserts them, are what the game is. Record every new decision (see 3.6).

If you cannot open the Claude Docs, this handout restates what each remaining part needs. Append your decisions to section 12 of this file instead, and a Claude thread will copy them into the design document's log.

**Barrowmaze is inspiration only.** The design was read against a published dungeon (Barrowmaze) for scale and feel. Never copy its names, maps or text, never commit the book or any part of it, and keep every name, tomb and line of prose original.

## 3. Standing rules for the work

1. **Hands-off.** Petr made this project hands-off. Implement, test, open a pull request, and merge it yourself once CI passes. No approval is needed. After each merged milestone part, report in a few lines what changed and what comes next.
2. **Rules first, then the front end.** Every rule lives in `rust/dungeon_core` with unit tests, and only then gets a screen or a key in `rust/dungeon_godot`.
3. **Numbers in data, words in text.** Numbers go in `data/*.ron`; player-facing prose goes in `data/text/*.ron`. Prose never spells a proper name: it writes a `[term]` key resolved from `data/text/names.ron`, and `{slot}` for run-time values (see `data/text/README.md`).
4. **One way in, one way out.** The front end only sends `Action`s to `World::perform` and plays back the `Event`s it returns. Nothing in Godot changes the world directly. Test hooks for scripted runs live in `rust/dungeon_godot/src/game.rs` and `qa.rs`.
5. **Determinism.** A recorded list of actions on the same seed must replay to the same world. Every random roll comes from the world's streams in `rng.rs`; a new generator stage gets its own named stream so that it does not shift older stages.
6. **Record decisions.** Every rule the documents did not settle, and every place where you chose to differ, goes into the design document's Implementation log as an entry for the part (Claude threads: append at the end of the Design tab), or into section 12 here.
7. **Save versions.** Any change to what is saved bumps `save::VERSION` (now 48) and adds a step to `save::MIGRATIONS`. From 48 (release 0.8) on no step may refuse a save: `tests/saves.rs` loads the save kept for each release in `rust/dungeon_core/tests/saves/<release>/` (see 7.3, part 14f).
8. **Original assets only.** New sprites are drawn in code under `tools/art` and new sounds synthesised under `tools/audio`, so that they can be rebuilt. No downloaded or generated-by-service art or sound.
9. **One pull request at a time per branch.** Restart the branch from `main` after each squash merge.
10. **Licence.** PolyForm Noncommercial 1.0.0 (`LICENSE`). Fonts in `godot/front` carry their OFL texts.

## 4. Setting up a machine

### Build and test the rules

```sh
rustup update stable                      # CI uses the newest stable; its clippy has newer lints
cargo build                               # debug: the Godot editor loads the debug library
cargo test -p dungeon_core                # about 1 minute; 518 tests pass, 1 ignored
cargo test -p dungeon_core --release --test gen_seeds --test economy --test budgets   # 200 fields, the loot bands, the time budgets (CI runs this)
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

CI (`.github/workflows/test.yml`, check name `core`) runs all of the above on every pull request and takes about eight minutes. Wait for it before merging.

The barrow content (stamps, district themes, field profiles) has its own checker:

```sh
cargo run --manifest-path tools/barrow_data/Cargo.toml -- check
```

### Run the game

Godot 4.8 stable is needed. On Linux, download `Godot_v4.8-stable_linux.x86_64.zip` from github.com/godotengine/godot/releases. On Windows, `build.bat` at the repository root builds and starts the game.

```sh
cargo build
cd godot && godot --headless --import && cd ..      # after every pull that brings new art or sound
godot --path godot                                  # play
```

### Scripted runs with screenshots (the smoke test)

```sh
xvfb-run -a godot --path godot --rendering-driver opengl3 res://tests/smoke.tscn -- \
    /tmp/shots/<scenario> --seed=7 --scenario=<scenario> --save=/tmp/save/<scenario>
```

`tools/smoke_all.sh` runs every scenario in the right order and stops at the first that fails, printing the end of its log:

```sh
GODOT=/path/to/godot tools/smoke_all.sh        # all 48, in about fifteen minutes on a small cloud machine
GODOT=/path/to/godot tools/smoke_all.sh a      # the first half (19), or b for the second (29)
GODOT=/path/to/godot tools/smoke_all.sh maze   # only the scenarios named
```

Screenshots go to `$OUT/<scenario>/` (default `/tmp/smoke`) and logs to `$OUT/<scenario>.log`. The script refuses to run if `smoke.gd` has a scenario it does not list, so a new scenario goes on one of its two lists. Every scenario checks what it shows with the game's test hooks (`state_line`, `body_line`, `screen_line`, `door_line`, `in_view` and the per-system lines) and exits with code 1 when a step does not do what its picture is named for. `continue` follows `save` and `camp` and is run after each in the same folder.

### Playing by script (the QA driver)

`godot/tests/playtest.tscn` plays a text script of key presses, clicks and walks and prints the log after each line:

```sh
xvfb-run -a godot --path godot --rendering-driver opengl3 res://tests/playtest.tscn -- \
    /abs/path/script.txt /tmp/out --seed=11 --save=/tmp/pt
```

Script lines: `key ENTER`, `keys DOWN 3`, `click X Y`, `drag X1 Y1 X2 Y2`, `shot name`, `walk X Y`, `bump X Y`, `tomound sealed|collapsed|buried`, `map 14`, `dump 14`, `stairs`, `rows`, `pick <label>`, `save`, `wait N` (frames), `fuzz N seed`. Zoom is 2, a tile is 64 pixels on screen and the looter stands at (640, 360). Wait a turn with `key KP_5`. Pass the script as an absolute path. The hooks are in `rust/dungeon_godot/src/qa.rs`.

### Art and sound

- Sprites: `python3 tools/art/build.py` redraws everything deterministically into `godot/art/<items|creatures|structures|obstacles|tiles|surface|camp|ui|player>/`. `ONLY=<slugs> python3 tools/art/build.py` (add `--extra` for the extra sets) redraws a few. The manifest with every sheet's frame order is `godot/art/ART.md`. A sprite's file name is the slug of `ItemKind::name()` or `ActorKind::name()` with spaces and dashes as underscores. Creatures have four frames (idle, idle beat, attack, dead) facing right; clickables come in (plain, highlighted) pairs; inventory art is 16 pixels a cell. Before adding item icons, check new ones against `items/*_inv.png` for near-duplicates.
- Sound: `tools/audio/build_audio.py` (numpy, scipy, soundfile, ffmpeg) writes `godot/audio`; the manifest `godot/audio/sounds.json` gives each sound's bus, loop, positional flag, volume and the event it plays on. Usage notes are in `godot/audio/README.md`. Music is MIDI in `music/`, played by `rust/dungeon_godot/src/midi.rs`.

## 5. How the code is laid out, and how a feature goes in

`rust/dungeon_core` (about 60 modules) holds every rule and has no Godot dependency. `rust/dungeon_godot` is the GDExtension that draws, plays sound and takes input. `godot/` is the Godot project. `data/` holds the numbers and `data/text` the prose.

Core modules by area:

| Area | Modules |
| --- | --- |
| World, clock, actions | `world.rs` (`World`, `Event`), `action.rs` (`Action`, `perform`), `schedule.rs`, `actor.rs`, `entity.rs` (items, structures), `map.rs`, `tile.rs` |
| Rules | `rules.rs`, `check.rs`, `background.rs`, `combat.rs`, `fight.rs`, `wound.rs`, `dread.rs`, `carry.rs`, `task.rs` (long jobs), `trap.rs`, `snare.rs` |
| Senses and minds | `fov.rs`, `light.rs`, `noise.rs`, `path.rs`, `ai.rs`, `explore.rs`, `wander.rs`, `sim.rs` |
| Generation | `gen.rs`, `stamp.rs`, `field.rs`, `maze.rs`, `validate.rs`, `picture.rs`, `loot.rs` |
| Creatures and people | `roster.rs`, `spirit.rs`, `guardian.rs`, `haunt.rs`, `deep.rs`, `lord.rs`, `hand.rs`, `faction.rs`, `band.rs`, `hire.rs`, `restock.rs` |
| Sorcery and lore | `rite.rs`, `brew.rs`, `puzzle.rs`, `testament.rs` |
| Camp, world and saving | `camp.rs`, `travel.rs`, `region.rs`, `legacy.rs`, `save.rs`, `data.rs`, `text.rs`, `names.rs` |

Front-end files: `game.rs` (the game node: input, drawing, the HUD, test hooks; 5,400 lines), `art.rs` and `paint.rs` (sprites and the painted fallbacks), `inventory_ui.rs`, `camp_ui.rs` (also used for parley, rites, making and orders lists), `creation_ui.rs`, `menu_ui.rs`, `map_ui.rs`, `region_ui.rs`, `audio.rs`, `midi.rs`, `chunk.rs`, `qa.rs`.

**The path a feature takes**, which every part in section 7 follows:

1. Add the rule to a core module, with its numbers in a `data/*.ron` row read through `data.rs` and its words in `data/text`.
2. Expose it as an `Action` (or an `Interaction` offered by the Use key, or a `Deal` at a trader) and make `perform` return `Event`s for what happened.
3. Unit-test it next to the code. Use the test helpers already there (for example `dice(w, (a, b))` in the rites tests forces the next 2d6).
4. Bump `save::VERSION` if the saved world changed.
5. Wire the key, menu row or screen in `dungeon_godot`, the sprite in `art.rs`, the sound in `godot/audio/sounds.json`.
6. Add a scripted scenario to `godot/tests/smoke.gd` (with assertions that call `_fail`) and a hook in `game.rs` if the scenario needs one.
7. Add the keys to `keys` in `data/text/hints.ron`, and a player-facing paragraph to `README.md`.
8. Record decisions, open the pull request with screenshots, wait for CI, merge, report.

## 6. Pitfalls that have cost time before

- Run `godot --headless --import` after pulling new art or sound; without it sprites fall back to painted shapes and the game can panic on `res://front/retro.tres`.
- Never print unfiltered `cargo test` output: a failed world-equality assertion dumps megabytes. Pipe through `grep -E "^test result|FAILED|panicked"`.
- Tests that move the looter by hand and then call `interactions_at` need `w.refresh_sight()` first.
- Tests that run long in the dark must reset dread or mark creatures as already met, or the looter panics.
- Smoke scripts with long actions should banish wanderers first (`_alone()` in `smoke.gd`). Older scenarios call `game.use_lone_field()` so that they play one maze field without a region.
- `playing` stays true in a smoke run when the looter is dead; check `game.is_alive()`.
- Dropping an item costs no time, so per-turn hooks do not see it.
- Near-ring fields stop at tier 2. Tier 4 and 5 creatures only generate on middle and far fields (`World::new_game_in` with `FieldParams`, or `game.use_far_field()` in a script).
- The economy test (`tests/economy.rs`) holds a field's loot to 40,000 to 60,000 silver and each district to its tier's band, and forbids camp stock that one buyer takes at full value. Anything that adds goods (a vault, an authored tomb, an errand reward) must stay inside it. Read its printed figures after every change to loot, themes, stamps or the generator.
- `tests/balance.rs` measures every creature row by tier against the starting builds, so a new creature must sit inside its tier's blows band.
- A save version bump makes every old checkpoint unusable. Keep that in mind when a QA script depends on a saved state.

## 7. The remaining work, part by part

Each part lists: **Goal**, **Build**, **Tests**, and **Done when**. Parts are sized for one pull request each unless they say otherwise. Keep the order: the story needs the sockets, and the finish needs the story.

Where the design document gives no rule or number, this handout sets one and marks it **(handout)**. Treat those as decided but tunable, and record any change.

### 7.1 Milestone 12: the persistent world (finish)

**Done line of the milestone:** a second character can walk to where the first died and take back their sword, or meet them wearing it. This is already a unit test (`legacy.rs`, `a_second_looter_takes_back_the_sword_of_the_first`). Keep it passing.

#### Part 12c: retirement, rumours and camp reactions (done, PR 75)

Merged on 20 December. Two gaps against the list below, both decided rather than owed: a trader's standing does not move with theft (there is no theft in camp) or with marks (the mark ladder already sets surcharges and refusals); and a fence glut recovers by the next visit, as the Items tab has it, not over days.

- `rumour.rs`: rumours are true or false statements generated from the facts of the actual fields (`data/text/rumours.ron` has the fact kinds and the false-value rules). A rumour once bought is kept in the journal. The place where a looter died is told as a rumour.
- Retirement: a living looter can retire at the keeper. They stay in camp as a resident who sells rumours, and the next looter starts with the same world, camp chest and bank, as after a death.
- Camp reactions: prices drift when the fence is flooded with one kind of good and recover over days; reputation per trader moves with deals, theft and marks; marked looters see surcharges and refusals (including the hiring post refusing at high marks, owed from 10d).

#### Part 12d: sockets and the first five hand-made tombs

**Part one done (PR 77):** sockets in great barrows and the richest maze districts, the tomb library with its checks, the region's record of laid tombs, validator check 13, tombs 1 and 2, smoke `unique` (seed 4, hooks `game.stand_in_unique(id | "id part")` and `game.unique_line()`). **Part two done (PRs 79 and 80):** tombs 3 to 5 (the Drowned Choir, the Smith-King's Forge, the Tithe Gate), lighting and putting out any brazier, sprites for the bronze ear, reliquary and scales; smoke `unique` (seed 6: ear, hall, choir) and `unique_deep` (seed 4, a far field: forge, tithe gate). Milestone 12 is done.

**Goal.** Hand-made tombs are mixed into the generated ones at about one unique tomb for every ten generated tombs, in reserved sockets.

**Build.**

- `tomb.rs` and `data/tombs/<id>.ron`, one file per authored tomb. A tomb file holds: its socket size (`small`, `large` or `final`, matching the three reserved stamps `common_socket_small`, `common_socket_large` and `common_socket_final` in `data/stamps/common.ron`); a glyph map using the stamp glyph set of `data/stamps/README.md`; where it may appear (field kinds, rings, tiers, and an optional story flag that must be set); the things placed (structures, creatures with fixed stats or a roster id, items with fixed kinds, metals, conditions and notable names); an optional puzzle using a `puzzle.rs` template with fixed parameters; and keys into a new `data/text/tombs.ron` for every line of its text.
- The field generator reserves `authored_sockets` per profile (`data/fields/profiles.ron`: cairn scatter 0, barrow field 1 to 3, maze field 4 to 6, deep field 6 to 8) in great barrows and in the richest district of each maze, as `data/fields/README.md` describes, and fills each socket from the library by fit. Use a generation stream of its own. An empty socket (no tomb fits) is carved as an ordinary generated room.
- Each authored tomb appears at most once in a region. The region records which tomb sits in which field (`World.region`), so that a field generated later never repeats one.
- Validator check 13 (`validate.rs`): every placed authored tomb fits its socket, is reachable from the field's entrances with basic tools, and any puzzle in it can be answered from inside its own district.
- Its loot counts toward the economy bands. Notable pieces in authored tombs are fixed, named, and get their own history text.
- **The five tombs (handout).** Design and build these five. Refine them freely, but keep them original and record what you built.
    1. **The Mother's Ear** (small socket, near ring, tier 1 to 2). A shrine of the Low Mother with a whisperer bound to a bronze ear in the wall. It asks a riddle (the "whisperer's riddle as a puzzle" owed since 10c). The answer is an object in the room. A right answer opens the reliquary; a wrong one sets the whisperer on the looter. This is the first unique tomb a new looter can meet.
    2. **The Weighing Hall** (large socket, barrow or maze field, tier 2 to 3). A long hall of scale-pans: every pan must be balanced with grave goods of the right weight before the inner door lifts. Builds on the weight plinth of `puzzle.rs`.
    3. **The Drowned Choir** (small socket, maze field, a drowned halls district, tier 3). A flooded chapel where masked dead stand in the water. The rising-water snare guards the choir loft; draining it by the slab levers of `snare.rs` lets the choir's offerings be reached.
    4. **The Smith-King's Forge** (large socket, maze field, kings' row, tier 3 to 4). Six cold braziers that must be lit in the order the carvings give, guarded by two stone wardens. Lighting a brazier is owed from 9d and is built here as a general interaction.
    5. **The Tithe Gate** (large socket, middle or far maze field, tier 4). The vault of one hand of the lich's phylactery jar, a set piece in place of the generated hidden room for that one hand.
- Smoke scenario `unique`, with a hook `game.stand_in_unique(id)` that places the looter at a tomb's door on a fixed seed.

**Tests.** Socket counts per profile over many seeds; every tomb file loads and passes validation on every socket size it claims; no tomb repeats within a region; the unique-to-generated ratio is between 1 in 8 and 1 in 12 over a region; the economy bands still hold; each tomb's puzzle can be solved by a scripted sequence of actions.

**Done when** all five tombs appear in play at the target rate and the `unique` scenario stands in each.

### 7.2 Milestone 13: the story

**Done line of the milestone:** all four endings are reachable from one save file by different choices.

**What the story is.** A dragon that made itself a lich (the Pale Wyrm, working name) holds the realm's princess (Maelis) in the deepest tomb. A blood sorceress of royal blood (Ysveth, the princess's elder sister) is digging through the same barrows for the lore of everlasting life. The player can stop her or help her. The story never takes control away and is never told in cutscenes: it arrives through lore fragments, sealed testaments, whisperers, rumours at camp, inscriptions and conversations. A player who ignores it still has a complete game. Names come from `data/text/names.ron` (see decision 9.1).

**The three acts.**

1. **A looter among looters.** Tier 1 and 2 fields. The story is only fragments, rumours of a missing princess and a reward, and a well-paying veiled buyer who wants odd things.
2. **The dead are organised.** Tier 3 and 4. A hand of the lich commands each maze field and restless tombs spread. The buyer is revealed as the sorceress. The Sealkeepers arrive at camp with a counter-offer.
3. **The deep.** Tier 5. The way down opens by the true name of the Wyrm or by the sorceress's blood rite. The last tomb is hand-made.

#### Part 13a: the story spine (`story.rs`)

**Done in PR 81** (see section 12 for what was decided). The first three errands of 13b were built with it.

**Build.**

- `World.story`: the act (1 to 3), the set of beats fired, the sorceress's strength (0 to 6), the keepers' trust (0 to 6), the errands state, the doom clock (part 13e), and the ending once reached. It goes along with the looter between fields like the bank and the lore.
- `data/story.ron`: one row per beat, each a condition and an effect. Beats are checked in the turn hooks after `perform` and on arrival in camp, and each fires once. A fired beat writes a journal entry and a log line and may change the camp.
- The beats (from the design document):

| Act | Beat | Fires when | What changes |
| --- | --- | --- | --- |
| 1 | The proclamation | A new world starts | Journal entry: the crown's reward for the princess (the `proclamation` fragment in `lore.ron`) |
| 1 | The veiled buyer | 200 silver has been fenced | The buyer at camp offers the first errand: double pay for one burial mask |
| 1 | Second errand | The first is done | Three organ jars, paid in silver and a scroll |
| 1 | Third errand | The second is done | Copy the name over a marked tomb's door. Gives the first part of the true name |
| 1 | The first whisperer | Dread first reaches half of Nerve underground | A whisperer follows the looter from then on |
| 2 | Act 2 begins | The first maze district of tier 3 is entered, or the camp gains its palisade | Restless tombs start to spread. The Sealkeepers arrive at camp |
| 2 | The buyer unveils | Three errands done and a hand of the lich seen | She is the sorceress. She offers rites no scroll teaches, for marks and errands |
| 2 | The keepers' counter-offer | The buyer has unveiled | The keepers ask for three breached tombs sealed again and for her letters |
| 2 | The three hands | One per maze field | Each holds a district. Its fall stops the spread in that field and gives a part of the name |
| 2 | The spread | Every five days in act 2 | One quiet district in each maze field turns restless, unless that field's hand is dead |
| 3 | The way down | The true name is whole, or the sorceress has had four errands and is asked for her blood rite | The stair to the deep opens in the deep field |
| 3 | The last tomb | The deep is entered | The hand-made last tomb (part 13e) |

- Act progression drives: the story rumours by act in `rumours.ron`; the act a testament fragment is drawn from (already by tier); and the next looter's starting bonus (decision 9.6).
- The veiled buyer (`Trader::Patron` in `camp.rs`) stops being a stub from this part on: she greets by act and has something to say or offer every visit.

**Tests.** Each beat fires on its condition and only once; a save and load between a condition and its beat fires it exactly once; the acts advance on their triggers; a replay of a scripted run reaches the same story state.

**Done when** a scripted run on a fixed seed fires every act 1 beat.

#### Part 13b: the patron, her errands and the keepers

**Build.**

- **Six errands for the sorceress** (strength is the number done; errands 4 to 6, her rites, the strength and trust effects and sealing are **(handout)**). Act 1, as the veiled buyer: (1) one burial mask, (2) three organ jars, (3) copy the name over a marked tomb's door (an interaction on a tomb door the generator marks in a near field). Act 2, unveiled: (4) bring a hand of the lich's phylactery jar unbroken instead of smashing it, (5) bring a barrow lord's notable piece, (6) open a sealed puzzle vault in a shrine district and leave its treasure for her blood-bound to carry off. Each pays silver; 3 and 4 also teach one of her rites. Errand items are fixed, flagged and cannot be sold to anyone else while the errand is open.
- **Her rites**, taught only by her, as new rows in `data/rites.ron` with prices from the Rules reference's six prices: Bind the Risen (a risen creature of tier up to Witchcraft follows the looter for a day; this is the owed "blood-bound as allies of one who serves her"), Red Sight (see the living and the risen through walls within 10 tiles for 50 turns), and the Blood Rite (asked for after four errands; opens the way down and binds the caster to her: aided ending path). Each costs marks.
- **Strength effects:** at 2 and above her blood-bound walk the fields (wandering table); at 4 cult cells treat the looter as kin; at 5 and above she comes to the last tomb herself (part 13e).
- **The Sealkeepers** arrive with act 2: a new camp person with a tent, a sprite, greetings and lines in `data/text/keepers.ron`. Trust is the number of breached tombs sealed (up to three) plus her letters handed over (up to three).
- **Sealing a tomb:** a new long task at the mouth of a breached mound or an unsealed vault door, using a keepers' seal-stone they hand out (three per visit), 60 turns, Crafting at Standard. A sealed tomb never restocks, cannot be robbed by gangs and stops spreading. Breaking a sealed tomb again costs 3 trust.
- **Her letters** are the four `sorceress_letter` fragments and the letters of her thread (part 13c). Handing one to the keepers costs 1 strength if her errands are open.
- **Trust effects:** at 2 the keepers mark false tombs on the map; at 4 they name the three anchors of the Wyrm's rite (part 13e); at 6 two keepers come to the deep and hold the doorway.
- **Text** for all of it is new and original: greetings, offers, refusals, the unveiling, and each errand's handing-over, in `data/text/patron.ron` and `data/text/keepers.ron`.

**Done in PR 82** (errands 4 to 6, her three rites, promised goods, the strength effects) **and PR 83** (the Sealkeepers, trust, sealing, letters). See section 12 for what was decided.

**Tests.** The errand chain in order; unveiling needs both conditions; strength and trust move only by their actions and stay in 0 to 6; errand items cannot be fenced while open; a sealed tomb is skipped by restocking and gangs.

**Done when** a scripted run can raise either counter to 6.

#### Part 13c: lore threads, the true name and the creature journal

**Build.**

- Add a `thread` field to each fragment in `data/text/lore.ron`: builders, goddess, wyrm, letters. Tag the 28 there and write new, original fragments until each thread has six.
- Each thread pays out twice:

| Thread | Found in | At three fragments | At six |
| --- | --- | --- | --- |
| The barrow builders | Inscriptions in tier 1 and 2 tombs | +1 to Lore for reading the old tongue | False tombs are marked on the map on entering their district |
| The death goddess and her rites | Shrines and priests' tombs | Cleansing at the witch costs half | One rite is learned without a teacher or a mark |
| The Wyrm and its true name | Kings' tombs and the three hands | The Wyrm's first weakness is written in the journal | The whole true name, even if parts are missing |
| The sorceress's letters | Her errands, rival gangs, the keepers | New things to say to her and about her | The choice to break her rite or bind it to the looter (in the last tomb) |

- **The true name** has four parts (`wyrm_name_parts` in `names.ron`; decision 9.3). Each part comes from one of the four fragments marked `name_part`. Guaranteed sources: the third errand leads to part 0, and each hand of the lich, when destroyed, leaves the fragment of one unread part. The journal on U shows what is known.
- **Speaking the name** in the last tomb: Lore at Severe (14), one action. Success takes 5 off the Wyrm's Defence and stops its breath for 20 turns. A failure costs 3 dread and can be tried again **(handout)**.
- **The creature journal** (knowledge as progression): a page per creature kind, starting with its name and what was seen. Each tell noticed, counter used, Lore check passed or rumour bought fills in a line. A complete page shows the stat block. Pages belong to the world and survive the looter's death.
- The unused `name_clues` in `lore.ron` and a fragment naming a statue puzzle's target (both owed from 11) are wired here.

**Done in PR 84** (the four threads, their payouts, the letters' sources, the name pieces from hands, speaking the name) **and PR 85** (the creature journal, the name clues, the statue verse). See section 12.

**Tests.** Each payout applies exactly at three and at six; name parts are kept across death; the guaranteed sources each give an unread part; a creature page fills by each of its four routes and survives a death.

#### Part 13d: the hands in the story and the spread

**Build.**

- The spread: every five days in act 2, one quiet district in each maze field turns restless, unless that field's hand is destroyed. The coarse advance for fields that are not loaded (`region::move_field`) applies it deterministically.
- A hand's fall stops the spread in its field and leaves a name fragment (13c).
- Owed from 10e: the marshal's flanking order beyond shared sight, cultists paid by the seneschal as well as gangs, and the hands that still stand at the end joining the last fight (13e).

**Tests.** The spread advances the same way loaded and unloaded; a destroyed hand stops it; the hands still standing are listed for the last fight.

**Done in PR 86.** See section 12.

#### Part 13e: the deep and the last tomb

**Build.**

- **The deep level** under the deep field (slot 11 of the region): a fourth level below the maze, about 120 by 80 tiles **(handout)**, with three tier 5 districts and the final hall in the reserved 41 by 38 socket `common_socket_final`. Its stair stays sealed until "The way down" fires.
- **The last tomb** is hand-made in `data/tombs/last_tomb.ron`: a winding passage round the Wyrm's chamber (the Coil, see section 12) with four marked pillars, three rite anchors, the princess chained beside the Wyrm, and an old shaft choked with earth.
- **The lich-dragon** already has an `ActorKind::LichDragon`, a row in `data/creatures.ron` with the Bestiary's numbers (Attack +14, Defence 18, Damage 14, Armour 6, Threshold 18, Hits 30, dread 6) and a 64-pixel sprite. Build its powers. Grave breath: a cone 6 tiles long every 5 turns, Dodge at Severe or a serious wound and 4 dread. Wingbeat: puts out every flame in the hall. Renewal: while the princess is bound it regains 1 Hit every 10 turns.
- **The princess** needs an `ActorKind` (the sprite `creatures/princess.png` exists): 4 Hits, no attack **(handout)**. Freed, she follows like a hired hand at half pace and can be carried as 12 stones **(handout)**.
- **Five ways to win**, each its own path through the fight:

| Way | Leans on | What it takes |
| --- | --- | --- |
| Slay it | Melee, Guts, the name | The name spoken, magical alloy or rites, the hands already destroyed |
| Bring the roof down | Toil | Four marked pillars broken with a pickaxe, 60 turns each, while it hunts (reuse `CeilingProp` and `Job::BreakProp` from `deep.rs`) |
| Steal the princess | Stealth, Might, Stamina | Free her chains in 20 turns and carry her out. The Wyrm lives and follows to the surface until the next dawn, when it must go back down |
| Unbind it | Lore, Witchcraft | Break the rite at its three anchors around the hall (Lore at Hard to find each, Witchcraft at Severe to break, 10 turns: handout). It ages a thousand years in a moment and falls to dust |
| The sorceress's bargain | Marks | She binds it with blood and takes its place. This is the aided path |

- **Allies and enemies at the end (handout):** every hand of the lich still standing comes to the hall with half its retinue; at strength 5 or more the sorceress comes herself with blood-bound and tries the bargain unless the looter stops her (an Empathy parley at Severe, or a fight); at trust 6 two keepers hold the doorway.
- **The doom clock (handout):** from the day act 3 begins, the Wyrm's rite completes after ten days. After that the princess does not wake (she is lost) though she can still be carried out.
- **The ending is chosen** by two questions **(handout)**, as the design document's "strength, trust and whether the princess leaves alive" made concrete. Aided: was the deep opened by her blood rite, or was the bargain taken, or did she take it herself at the end? Otherwise opposed. Rescued: did the princess leave the deep alive before the doom clock ran out? Otherwise lost. The four endings are the four rows of `endings` in `lore.ron`. Add a closing paragraph for each way the Wyrm was dealt with (slain, buried, unbound, alive, bound by her) so the text fits the path taken.
- **The ending screen:** the ending's picture and text, then the campaign's numbers (days, looters lost, silver brought home, tombs opened, the names of the fallen). Then the game continues (13f).

**Tests.** Each way to win as a scripted fight on a fixed seed; the doom clock; the ending selection table; the done line as a test that copies one save at the door of the deep and plays four branches to the four endings.

**Done when** the done line passes as a test and as a smoke scenario `endings`.

#### Part 13f: after the end, and the names

**Build.**

- The world after each ending changes the camp, the prices and what walks at night **(handout)**:

| Ending | Camp and world afterwards |
| --- | --- |
| Rescued, opposed ("The quiet moor") | The night table is halved and prices fall 10%. The keepers stay as traders |
| Lost, opposed ("The last of the line") | The camp becomes the town stage with its traders. Rival gangs double |
| Rescued, aided ("Two queens") | Marks bring no surcharge. Blood-bound patrol the near fields and leave the looter alone |
| Lost, aided ("The new serpent") | The spread continues every five days in every field. New fields are one tier higher |

- The region keeps opening: after an ending the old diggers sell the way to new fields beyond the far ring (slots 12 and up, tier 3 to 5), generated as before.
- Ending pictures (four), the region map's after-ending look, and music cues for the unveiling, act 3 and each ending.
- Names: see decision 9.1.

**Done when** each ending's after-state is visible in a smoke run and a new field can be bought after the end.

### 7.3 Milestone 14: finish

**Done line of the milestone:** someone who has never seen the game can finish a first expedition without help. This needs an outside player (section 11). Everything else here can be built and checked by script.

#### Part 14a: housekeeping

Done in PR 96.

- Commit `tools/smoke_all.sh` (see section 4) and give every smoke scenario assertions: most still only take pictures. Frames of the default scenario whose names no longer match what they show are fixed or dropped.
- A performance budget test (`tests/budgets.rs`, release only, run in CI) that measures each budget and fails if one is over by more than half:

| Operation | Budget |
| --- | --- |
| One `perform` with 150 awake actors | 2 ms |
| Field of view, radius 24 | 0.2 ms |
| Light map around the player | 0.5 ms |
| One noise flood at loudness 12 | 0.1 ms |
| One A* search at its node limit | 0.3 ms |
| Shared distance map, radius 40 (dropped, see section 12) | 0.5 ms |
| A rest or travel order of 500 turns | 300 ms |
| Generate a standard field | 5 s |
| Save a field | 200 ms |
| Load a field | 500 ms |
| Memory with one field loaded | 300 MB |
| Frame time at 1080p (measured by hand in a release build) | 16 ms |

#### Part 14b: the owed rules

Work through section 8. The "must" rows are systems a player can see are missing; the "should" rows deepen something that already works. Split into several pull requests by area (perks; the road and the weather; the dead; the living; tools).

#### Part 14c: the interface the design asks for

- **Minimap** in a corner: the explored part of the current level with chalk marks and known traps.
- **Hand bar:** what is in each hand and on the belt, with keys that use the belt items. The design asks for 1 to 4; those keys also pick from the Use list, so give the belt its own keys or only take 1 to 4 for the belt when no list is open.
- **Status strip** with stamina, wounds by location, Nerve and dread, light remaining, carried weight and time of day, laid out as one strip rather than lines of text.
- **Trade screen** with the trader's goods and the player's pack as two grids side by side, the same drag and drop as containers, and a running total that a Bargain check adjusts. Today trading is a list.
- **Long task progress:** a bar showing turns left, stamina cost and noise, with the log running beside it, and a stop when something stirs or the light goes out (finding 30: a job went on in the dark).
- **Dread at the edges:** dread distorts the edges of the screen and the reliability of the log, never the controls.
- **The looter shows what they wear and hold** (finding 21): armour class (none, leather, mail, plate) and the held weapon, torch or shield drawn over the background's sprite.
- Small items still open from the playtest report: sarcophagi and other furniture are walked onto (finding 12); the camp map shows buildings as blank squares (20); mounds read as walled yards rather than hills (23); "Mend" should read "Hone" or "Work over" for new goods (25); the shaft of a collapsed mound looks like an open mound's door (42); coin stacks of one kind lie separately in a sarcophagus (43); "1 bog herbs" (64); the menu notice sits tight under Quit.

#### Part 14d: options, rebinding and the forgiving mode

- An options screen from the main menu and the in-game menu, saved to `user://settings.cfg`: key rebinding for every action in `KEY_HELP` (through Godot's `InputMap`), text size of the log and panels (three sizes), a high-contrast colour set (the whisper colour must stay distinct), volume per bus (master, music, effects, ambience), window or full screen, UI scale, and hints on or off.
- The forgiving mode, chosen when a new world starts and shown on the menu: see decision 9.5.

#### Part 14e: a first expedition that teaches by doing

- No separate tutorial. The nearest field is always a cairn scatter. Place a short trail of the old diggers' chalk marks there, each a sign with one tip (light, sneaking, a sealed cairn and the pickaxe, a trap's tell, the load, getting home before dark). Each tip shows once per world.
- Contextual hints in the log the first time something happens (first dark, first sealed mound, first fight, first heavy load, first trap found, first wound, first night falling while out). Off in options.
- A quick start on the creation screen: one of the eight backgrounds picked at random with a generated name, for players who do not want to build.

#### Part 14f: balance with a whole campaign, and saves that last

- (Since save version 82 there are no development points: silver goes to trainers, see section 12. The first four columns still hold.) A scripted greedy looter in the core (no Godot) plays a whole campaign on a fixed seed: picks the nearest unopened mound by rumour, breaks in, loots until the pack is full or the light is low, goes home, sells, buys points and kit, and moves to the next ring when the haul flattens. Run it over many seeds in release and compare with the targets:

| Tier | Haul per expedition (silver) | Running costs | Left over | Development points if half goes on entertainment | Expeditions spent in the tier |
| --- | --- | --- | --- | --- | --- |
| 1 | 150 to 400 | 60 | 90 to 340 | 0.5 to 2 | 7 to 9 |
| 2 | 400 to 1,000 | 120 | 280 to 880 | 1.5 to 4.5 | 9 to 11 |
| 3 | 1,000 to 2,500 | 250 | 750 to 2,250 | 4 to 11 | 9 to 11 |
| 4 | 2,500 to 6,000 | 500 | 2,000 to 5,500 | 10 to 27 | 6 to 8 |
| 5 | 6,000 and up | 1,000 | 5,000 and up | 25 and up | 4 to 6 |

A full campaign is 35 to 45 expeditions for a looter who survives. Tune with the levers in order of reach: `data/loot.ron` (`ranks`, `coin`, the tier multipliers), the `ranks` and `tomb_states` of `data/districts/*.ron`, prices in `data/camp.ron`, `restock::DIGS` (how often gangs dig) and `rules::CARRY_BASE`. Record each change.

- Open balance findings from the playtests: clearing rubble takes a full stamina pool for a pile and a half (finding 39); a thief's 12 stamina is spent by the first mound before any fight (45); restocking keeps about 45 rooms in 100 and changes 20 when a whole field is walked (a note from 10d).
- **Saves that last.** From the first release on, saves must load in later builds. Replace "too old" with a chain of migrations, one function per version step from the release version on, each with a test that loads a stored save of the older version.

#### Part 14g: release builds

- `godot/export_presets.cfg` with Windows Desktop and Linux presets, and the GDExtension's release library paths (already in `godot/dungeon_blade.gdextension`).
- A release workflow (`.github/workflows/release.yml`) on a version tag: build the Rust library in release on `windows-latest` and `ubuntu-latest`, download Godot 4.8 and its export templates, run `godot --headless --export-release`, zip each build with the licence and a short player README, run the smoke test on the Linux build under xvfb, and attach both zips to a GitHub release.
- Version 1.0.0 shown on the menu. (Petr, 20 December: the first release is called 0.8.)

#### Part 14h: the last sweep for placeholders

Before calling the game finished, check each of these and fix what fails:

- Every `ItemKind`, `ActorKind`, `StructureKind`, tile and trap draws from a sprite, not a `paint.rs` fallback shape. Write a test or a smoke scenario that lists every kind whose sprite is missing and fails if the list is not empty. Petr's wall ends, upright stones and facing stones (PR 40) are placed; the floorless octagon and hall are used in the maze districts or removed.
- Every event that should be heard has a sound in `godot/audio/sounds.json`, and each area has its ambient bed (field by day, field by night, crypt, each maze district theme, the deep, camp).
- Every trader, person and creature has text for every situation it can be in. No "nothing to offer" for anyone who stands in camp.
- No working name that is a placeholder in tone (decision 9.1). No debug line in the log.
- The README describes the finished game for a player, with current screenshots.

## 8. The owed backlog

Smaller rules that earlier milestones left for later. "Must" means a player can see the gap. Build them in part 14b unless a part in section 7 already takes them.

| Area | Item | Owed from | Priority |
| --- | --- | --- | --- |
| Character | ~~Perks at ratings 4 and 6 for every skill (the Rules reference lists 36; only Trap-smith exists, as a bare rating check)~~ Done in PR 97 | 3 | Must |
| Character | Healer's wariness of the marked; tier 3 parley with the dead and rising as a wight at six marks | 11 | Should |
| Sorcery | ~~The Steady rite perk~~ (PR 97), ~~the later rites, a teacher at camp~~ (PR 102) | 11 | Must |
| Sorcery | Ghost salt against the wraith; ~~Sever the thread at range~~ (the later rite, PR 102); salt and daylight as banes of a barrow lord; parley with a lord by rite | 10e | Should |
| Road and day | ~~Trail encounters (one roll each way), the harder surface night table, weather at dawn (clear 3 in 6; rain, fog, wind 1 in 6 each, with the effects in the design's road-and-day table)~~ Done in PR 98 | 9, 10 | Must |
| Field | ~~Hidden buried mounds found by Detection~~ (`unmarked.rs`); daylight down entrances and the collapse pit | 9 | Should |
| Field | ~~Lighting an unlit brazier~~ Done in PR 79 with the Smith-King's Forge | 9 | Must |
| Field | ~~Deep water as a crossing~~ (swimming, PR 195); a ragged pit sprite | 9 | Should |
| The dead | ~~Creatures using stairs; a wight following to another level and to the surface at night; parley with a wight~~ Done in PR 99 | 9, 10b | Must |
| The dead | Bone-walkers standing again at a restock unless the skull was smashed | 10d | Should |
| The dead | Ghoul dragging; the niche lurker holding the searching arm; spider webs that hold; distracting rats with rations; beetles going to a light left on the ground | 10a | Should |
| The dead | False shapes at the edge of sight for the haunted; the local names district themes give creatures | 10b, 10c | Should |
| The dead | ~~The out-of-tier bonus: +1 Attack, Defence and Hit per tier above the creature's own, at most 2~~ Done in PR 99 | 10e | Must |
| The dead | Jars breaking in a fall; burning oil underfoot | 10b | Should |
| The living | ~~Looters, whisperers, cultists and scavengers on the wandering table; ambush by creatures~~ Done in PR 100 | 10 | Must |
| The living | A gang that follows the player; trading or splitting a tomb with a friendly gang; surrender; ~~gangs and the dead fighting each other~~ (done, 24 December, `strife.rs`); tracking a gang by its marks | 10d | Should |
| The living | A gang waiting outside a fresh dig; gangs selling rumours; a dead hired hand raised by the cult; cult cells raising what they kill; the bone heap striking gangs | 10d, 10e | Should |
| Hired help | ~~Hands harmed by gas and traps~~ Done in PR 100 | 10d | Must |
| Tools | ~~Rope splice; spikes from broken iron at the smithy; block and tackle, grapnel and plank; free climbing outside pits~~ Done in PR 101 (the plank as a bridge is not built; the sunk tombs of `shafts.rs` have gaps now, all too wide for one plank) | 6, 11 | Should |
| Puzzles | The fourth-tier false clue for the offering, light and lever vaults (built for the name vault only); a test for breaking a name seal by pickaxe and for a warden waking among statues | 11 | Should |
| Lore | Whispers as a third source of a lord's name | 10e | Should |
| Body | ~~Hunger and thirst: rations and the waterskin have no effect in play (found by the encyclopedia work, PR 76)~~ Done in PR 78 | 7, 8 | Must |
| Art | ~~Sprites for the bronze ear, reliquary and scales of the hand-made tombs (painted shapes until then)~~ Done in PR 79 | 12d | Must |

### Planned work from the magic design, 22 December 2026

**Liquids and spillage.** Implemented with the three schools. See the 22 December entry in section 12 for ground rules, spell interactions and amphoras.

## 9. Decisions on the open questions

The design document's "Open questions" section listed defaults to follow until Petr said otherwise. He made the project hands-off and asked for open questions to be decided and recorded. These are decided:

1. **Names.** Petr's setting file never arrived. The working names in `data/text/names.ron` (the realm Corvanne, House Daran, the Grubstake camp, the Hollowmoor, the Hesk builders, the Low Mother, the silver stag, the Pale Wyrm, Maelis, Ysveth the Red Princess, the Wyrm's Tithe, the Red Thread, the Sealkeepers, the hollow folk, the Carrion Court) are the release names. If the setting file arrives later, renaming is one edit to `names.ron`, because no prose spells a name.
2. **The sisters and the villain.** The sorceress is the captive princess's elder sister, and the villain is a dragon that made itself a lich. Both as the design proposed.
3. **The true name has four parts**, as `names.ron` and the four `name_part` fragments already have it. The Bestiary's "seven lore fragments" is replaced by this. The Wyrm thread's sixth fragment gives the whole name as a fallback.
4. **Dice, points, attributes:** 2d6 plus attribute plus skill, 40 creation points with no rating above 5, Willpower as the attribute and Empathy as its skill, support pairs Packing to Bargain and Poisons to Healing and Witchcraft. All as built.
5. **Death and the forgiving mode.** Death is permanent and the world persists, as built. The forgiving mode is an option chosen when a world starts and kept for that world: at death the looter wakes in camp at the next dawn with one serious wound and none of what they carried, which lies where they fell as a body that never rises. Ratings, rites and marks are kept. The menu and the list of the fallen mark a forgiving world.
6. **The next looter's bonus** is 3 creation points per act reached beyond the first, or the current 3 per ring walked beyond the near ring, whichever is larger, at most 6.
7. **One looter**, with hired hands (five trades) as built. No party.
8. **The region** is twelve fields on a regional map, as built, not one continuous map. After an ending, fields beyond the far ring open (13f).
9. **Item sizes:** each size of spear, bow, shield and two-handed weapon is its own item, as built.
10. **Trail length:** 300 turns each way to the near ring, 1,200 to the middle and 3,000 to the far, as built in 12a (the design's table said 300, 700 and 1,200; the longer trail was chosen so that far fields mean camping out).

## 10. Definition of done for the whole game

- [x] Milestones 12, 13 and 14 merged, each part with its Implementation log entry (PR 109 the last).
- [x] All four endings reachable from one save (test and smoke scenario, PR 92).
- [x] A greedy scripted campaign lands inside the economy targets over many seeds (PR 107, first row of the table).
- [x] Every performance budget holds in CI (PR 96).
- [x] No fallback shapes: the missing-sprite check passes. Every event has its sound and every area its ambience (PR 109).
- [x] No stub systems: every trader, every person in camp and every key in the help does what it says (PR 109).
- [x] Options with rebinding, text size, colour, volume and the forgiving mode (PR 105).
- [x] Saves from the first release (0.8) load in later builds (PR 107, `tests/saves.rs`).
- [x] Windows and Linux release builds made by CI from a tag, with the smoke test run on the Linux build (PR 108, trial runs green; v0.8 is the first tag).
- [ ] Someone who has never seen the game finishes a first expedition without help. (14e: the diggers' boards, first-time hints and a quick start are in, PR 106.)

## 11. What only Petr can do

- **An outside player** for the done line of milestone 14, and ideally a few for balance. The build can be handed over as the release zip from part 14g.
- **A Windows check** of the release build. CI builds it, but nobody on the build side has run the game on Windows yet.
- **The setting file**, if he still wants his own names in place of the working ones (optional, see 9.1).

## 12. Decisions made while finishing

Append an entry here for each part if you cannot write to the design document's Implementation log. Give the part, the date, what was built, each decision with its reason, the save version, and what is still owed.

### The Dialogue desk covers the game, 28 December 2026 (save version 95)

Petr asked for every conversation, text and quest to be editable, and for switching files to keep unsaved changes safe.

- **Files.** Read and parse everything before asking to discard any draft. Check all drafts that would be replaced, since opening one file after a writable folder closes the whole folder. Validate the entire batch before the first write. Check for external edits file by file and settle each draft only after the write closes. The browser has no transaction covering multiple files.
- **Words.** The text tab searches all 91 books and the conversations. Keep the RON source and change only edited values so comments and engine references survive. Compare the supported list with the directory in the tests.
- **Quests.** Use the same drafts for the journal, branch map and quest forms. Group the six errands by the existing journal IDs. Keep the eleven rules files separate from their namesakes under text so that one can never overwrite the other on a folder save. Provide bounds, enum lists and checks on related values. The trial uses the edited starting regard and checks unanswered riddles and prices against the rules.
- **Scope.** No save or game rule changes. New objective kinds, scripted outcomes and speakers still require engine support. The editor cannot determine whether a new combination of prices and conditions makes a quest worth taking or possible to finish. Playtest those changes.

### Preparing 0.83, 26 December 2026 (save version 93)

Petr asked for the 0.83 release. It holds everything merged after 0.82, pull requests 205 to 212. The crates are 0.83.0, Godot shows 0.83 and the Windows file and product versions are 0.83.0.0. The save format stays at 93, and one save is kept under the tag name v0.83 beside the four older ones, which are unchanged. No rule changed.

- **The notes lead with bodies, potions and the camp,** which is what a player meets first, and name the changed answers of the cairns after them.
- **The readme** was still describing the camp before PR 208. Its directions and its picture of the camp were brought up to date.
- **A trial build on both platforms comes before the tag.** The tag publishes, so Petr makes it.

### Potions nobody has named, and more to carry, 26 December 2026 (save version 93)

Petr: "Can we add more consumables and potion system. With unknown potions findable in vials or potion flasks".

- **Twenty-four potions,** fifteen that help and nine that nobody would drink on purpose. Most of the foul ones are worth having all the same, because they can be thrown or put to use: venom goes on a blade, vitriol through a lock, bottled fire at a crowd.
- **A look stands for a potion for the whole of a game.** Thirty looks are dealt over twenty-four potions by the seed of the country, the same on all its fields. The next looter in the same country keeps the looks and knows none of them. To carry the knowledge over would have made dying a way of learning; to deal them anew would have made vessels already in the chest change color.
- **Four ways to find out:** drink it, taste it (one try a day for each kind, by Witchcraft or Poisons), pay the witch 6 silver, or throw it and watch. A near miss at tasting says only wholesome or foul, so that the choice stays with the player.
- **An unknown draught has one price,** whatever is in it, at the witch and under the pointer, or the price would have named it.
- **Glass is kept.** A drunk vial is an empty vial, flasks and vials pour into each other, and seventeen of the potions can be brewed into an empty vial by whoever has learned them. The seven others are only found.
- **What a vessel holds is rolled beside the stream of the world,** so no field changed for it.
- **They lie in place of other things** in graves, not on top of them, so that the worth of a field did not move.
- **Eight small helps,** each for something that had no answer or only one: smelling salts (panic), a splint (a broken leg), a whetstone, caltrops, a watch candle (dread underground), a clatter pot (a noise somewhere else), grease (stuck doors, loud mail) and chalk dust (traps). All can be bought in camp, and most can be made.
- **Lasting draughts have an icon each.** Bat ears show what they hear as rings on the ground.
- **Owed:** nothing. All numbers were chosen without Petr, who has not said how it plays.

### Cairns and the road, tested and mended, 26 December 2026 (no save change)

Petr: "I would like to make general testing with cairns loot and random encounters." And while it was under way: "unique traps like pits filled with spears under some cover or rolling balls or flammable oil with spark lever should be in most medium or larger cairns." It was played by hand and counted (`survey.rs`: 1,048 mounds, 480 walks), and what was wrong or dull was changed.

- **A cairn has more than one answer.** The count of disturbance used to stand near the top in every mound, and twelve of fourteen awakenings were the poltergeist. It fills more slowly now, murmurs at 25 and warns at 50. From 75 on the mound acts: something hidden shows itself, a stone falls, the light goes out, a voice speaks. At 100 somebody gets up, one of ten kinds, by the tier and by who is buried there, seldom the same twice running, and the dead get up beside the grave that was opened.
- **The marks on the stone tell the truth.** Meagre, modest and rich cairns paid 32, 35 and 45 silver at the middle, so reading the marks was for nothing. They pay about 25, 40 and 70 now, and the middle of all cairns is 37 (the limit is 40). A rich tomb takes the better of two draws of its fortune and a meagre one the worse.
- **Small cairns have eight new shapes** beside the six they had, and five kinds of trap where it was nearly always darts.
- **Three in four barrows and great barrows hold a great trap:** a covered pit of spears, a rolling stone, or flint and oil. Before, four in ten mounds of every size had no trap at all, and a stone wanted a passage of eleven tiles, which hardly any barrow has. A stone may now cross a room (seven tiles are enough), and only one barrow in eight is built without traps. Small cairns get none of these, and the marks outside still tell the truth: a mound that shows no traps has none. `set_pieces` in `engines.rs`, numbers in `data/engines.ron`.
- **Flint and oil is new.** A plate lets oil out over the floor for two tiles round. Three turns later the flint comes down. The iron lever on the wall is in plain sight and is the way to notice it: it holds the flint back while the oil runs, lights what was held back, and lets the whole of it go under somebody else. In tier 1 a plate does six tenths of its harm, because a first expedition goes there.
- **The crested helm weighs 1 stone and not 1.5.** With the new kit a warrior carried home 147 of the 200 silver of a first haul, and three quarters is the rule.
- **Thirty-four signs were written and never shown,** for the maze, the open moor and the night. Each place gives its own now.
- **Nobody was ever fought on the road and nobody ever died there.** Footpads, a pack and the walking dead can be stood up to, on the ground of that hexagon. Six meetings are new: the king's men who want a share of grave goods, bearers with a coffin, a hurt digger, a peddler, a procession of the dead, a stranger's fire. A long way there and back has 2.2 meetings where it had 1.8.
- **Owed:** nothing. Petr has not said how it plays.

### Bodies of one's own, and armor in layers, 26 December 2026 (save version 92)

Petr asked: "We need more armor types and I would like to make layered clothing and armor visible on characters. Also we should go with general body type arpoaches and not sprites for every classs - male and female with three body types each, selecting hair and head type, selecting colour of hair and etc." They saw the figures first and chose to use them in place of the class sprites.

- **A looter is a body and what is on it.** Six bodies (a man or a woman, lean, strong or heavy), five heads for each, twelve heads of hair in seven colors, beards, marks, five skins and four colors of eyes. A background brings a trade, a kit and a look to begin with; nobody has to keep the look. It changes no roll.
- **The figure is laid together in the game** and not stored: there are more combinations than could ever be drawn. Every piece of clothing has its own sheets, cut to the six bodies.
- **Everybody else has a body too:** the burglars about the camp and out on the fields, those at the tables and in the beds, retired looters, and the dead looter who walks again. A name always has the same look. People with a picture of their own keep it.
- **Eleven slots.** A shirt goes under what is on the body and a cloak or a surcoat over it, and the arms have a slot. Before, a coat of mail took the place of the shirt.
- **Thirty-one pieces:** wool tunic, padded jack, hide vest, robe, studded coat, scale coat, mail hauberk, cuirass, breastplate, wool, dark and fur cloaks, surcoat, bracers, armguards, mail mittens, gauntlets, wool trousers, hide kilt, greaves, leg plates, fur and nailed boots, felt hat, wool hood, wolf hood, skullcap, nasal, horned, crested and great helms.
- **What a piece costs is not only silver.** Mail and plates are heard; a surcoat muffles one loud piece. Plates are stiff and take from Dodge. A great helm narrows the sight. Fur and wool are warm, a dark cloak helps to hide, nailed soles hold on a slope and are heard. Layers on one place add up, so a padded jack under mail is worth its weight.
- **An arm is in the way of one blow to the body in three,** and what is on the arms counts then. Wounds have no arms of their own: a seventh place to be hurt would have changed every wound rule for little.
- **Cloth has eight colors.** The color is kept in the piece. Plates of bronze look like bronze.
- **In graves,** new armor lies in place of an old piece of the same size and about the same price, by dice of its own, so that the worth of a field did not move. The smith and the outfitter sell most of it. Hides and furs are made into a vest, a kilt, a hood, cloaks and boots.
- **Starting kits changed** so that each background is dressed for its trade. The warrior was to have greaves and bracers as well, and could then no longer carry three quarters of a first haul home; the arms and shins are left for them to buy.
- **The painted portraits stay** where a background is chosen. A looter's own face is a cut of their figure, drawn finer by rule where it is large.
- **The old art style** keeps its ten painted figures. It shows no layers and no picked look.
- **Owed:** nothing. All numbers were chosen without Petr, who has not said how it plays.

### The burglars out on the moor, 26 December 2026 (save version 91)

Petr: "Wandering npcs at cairns need some more depth, some will be digging between cairns. Some will explore cairns or dig their entrance." Until now one passer walked up and down before every fourth mound and that was all they did.

- **Every second mound has somebody,** and what they are there for follows from the day and from how the mound stands. Three shut mounds of a field have a pair at the door. Of ten who stand by an open one seven explore it. Most of the others dig. A few still only pass.
- **Diggers open five trial pits a day in the ground between the mounds,** on the lines from their own mound to its neighbours, because that is where a grave would lie that somebody wanted near the others and not seen. A pit deepens while the looter watches, stays when they go on to the next, and is slumped and wet the day after. The looter cannot dig there again.
- **A pair at a shut door really opens it.** One digs or breaks stone and one carries the spoil to a heap. Their work goes into the same count as the looter's, so who lends a hand gets in sooner and who waits gets in for nothing. Earth takes them up to seven hours, stone under two, and part of it was done before the looter came. They work only while the looter is on that field: what happens to mounds between visits is the rival gangs' business (`restock.rs`) and stays in its balance.
- **Those who explore go in with a torch and come out with a sack,** and can be followed down and met there. Where anything is alive below they are out again at once and watch the door from a way off.
- **What they say is true.** Somebody who has been in names what is up and about down there and how many chambers there are. A pair says how long the door will hold. A digger may have felt the soft ground of a grave with no mound (`unmarked.rs`): a friend gives the paces and the direction, a stranger only the direction.
- **They take little.** In one visit at most two of them come out of an unguarded, untouched mound with half the silver of its first burial. The rest stays in the box.
- **A cairn can be had from a pair** for three to seven silver, or by staring them down (Willpower, one try). They go and dig somewhere else. Whoever signs on with the looter leaves the work to the other.
- **After dark they sit by small fires** that can be seen across the moor and light the ground about them. They cannot be fought, as before: whoever is to be fought on the moor is a gang.
- **Nearly all of it is read off the ground and the clock.** Saved for one visit only: who gave way, who would not, which doors they opened, and what was taken.
- **Owed:** nothing. Petr has not said how it plays.

### A camp that is lived in, 25 December 2026 (save version 90)

Petr asked "how can we refine the tent camp so it is more readable for new player and looks lived in (horses with carts arriving, loading and unloading goods, new arrivals, people hanging near ther tents or training combat in small arena)", and after that for clutter and unevenness, no palisade at first and a part of it built every day, with work on it for one silver per four hours or for wood brought, an alehouse half the size with tables in the open before it, and a rougher layout on a hexagon with the camp in the middle, a half circle with bog to the north and some tents sprawling further. Built: `camp_land.rs`, `camp_life.rs`, `palisade.rs`, their files under `data`, two files in the front end, three art scripts, two articles, the smoke scenario `camp_life`.

- **The camp is the middle of its own hexagon.** Its map is 196 by 154 tiles. What the camp has not walked on is the country's own ground, so its woods, water and bog differ from game to game. Past the last tents one walks on over the moor into the next hexagon, and comes in again by the same side. The rest of the way is counted in turns and not walked: a second map for the ring between would have been empty ground.
- **The map of the country keeps its hexagons.** The bog lies on the camp's own ground. Making the ones north of it marsh would have changed every walk to the fields there.
- **Every trade has a sign on a post,** with a picture that can be read from across the square. A step nearer, or the pointer, says in words whose it is. That, the open square before the alehouse and the straight road to the south gate are what a new player has to go by.
- **People keep a day and are worked out from the clock,** as in the village. Twenty-one of them and three carts, nothing saved. Each has a few lines and none has a quest: whoever has business with the looter is a trader.
- **A cart blocks its tiles** and goes round whoever stands in its way. Nobody is run over in camp.
- **The palisade is a matter of the clock and of hands.** It begins on the third day, so that a new player sees the camp open first. The crew sets about a stake in 50 minutes, 12 a day; twice as fast once the camp has grown. A shift of four hours pays one silver and sets six more. A stake brought pays two tenths and saves half an hour. 170 stakes take the crew alone two weeks.
- **It keeps nothing out,** since nothing attacks the camp. It is what the looters' silver and work have made, and it is there to be seen.
- **The great camp** is what the second stage of the camp is called now: it comes with silver, as before, and the palisade no longer comes with it.
- **The two bunks in the alehouse are gone** with half its floor. Every burglar sleeps in a tent. A bed for the night is still sold at the bar.
- **Owed:** nothing. Petr has not said how it plays.

### How the game plays, 25 December 2026 (save version 89, no change)

Petr asked for overall polish in the interface and in how the game plays. This is the second half: 0.82 was played from a new looter to the sunk tombs, with the driver taking one turn at a time, and what was rough was put right. Nothing new was added, no number in the balance changed, and the save is the same.

- **Use (X) does what a person would reach for.** Outdoors it takes firewood, water, fish and what grows. With nothing else in reach it picks up what lies a step away, takes a lone stair a step off, or opens the saddlebags. It passes over what the looter has already emptied. Lifting the dead out of a grave, climbing and swimming are always listed and never done by one press.
- **One step is near enough.** `,` takes what lies a step away, and `<` and `>` walk onto a stair a step off, unless it goes the other way. With two stairs in reach nobody guesses.
- **A click walks anywhere that is remembered,** below ground too, and goes round known traps where there is a way round.
- **The making list puts first what can be made now.**
- **A torch is put out for long work in daylight.** A looter lost most of a torch to every capstone. Twenty turns of work or more under a bright sky puts it out, and the log says so. It stays lit below ground and at dusk. The simulated campaign had to be taught to light the torch it still holds and to pack two spare ones instead of four: torches that no longer burnt away filled its pack, and loot stayed in the graves. The median haul near camp is about 156 silver over 600 trips, against 173 before; the test asks for 150 to 400. Deaths went from 112 to 89.
- **Whoever sleeps by a fire banks it.** A night wants up to six pieces of wood, laid on one at a time, and a sleeper with nine in the pack woke cold beside the ashes. The wood the night wants is laid on before lying down, the choice says beforehand whether the fire will last, and the night by the fire and under the roof next to it is offered once.
- **A beast that follows is at hand.** Horses walk two steps behind and mounting asked for the next tile, so every ride began with a whistle. One that follows within five tiles comes up at a word (`AT_A_WORD`). A whistle calls all of them.
- **Bridges and blades explain themselves.** Two more first times in `hints.ron`: one before the first step onto a bridge, one when something moving is about to strike. The log says what the Dodge check on a bridge is for. The word about traps waits until one is near and in sight.
- **Measured and left alone.** The 17 weapons and the six new undead were set against the old ones (`the_worth_of_the_moves`, `the_table_of_the_barrow_dead`). None is out of line. Prices of lessons were held against five campaigns of thirty trips: about two lessons in three trips.

### Polish of the screens, 25 December 2026 (save version 89)

Petr asked for overall polish of the interface and the play. This part is the interface: every screen of 0.82 was looked at through the scripted runs, and what was cut off, covered, cramped or out of date was redrawn. No rule and no save format changed.

- **A window either leaves the bars alone or hides them.** The lists of the traders stand under the bars, with fourteen rows instead of eleven. The counter, the journal, the rites and the list of keys have everything on them, so the bars and the log go away and the ground behind darkens. Before, the ends of bars and log lines stuck out round the frames.
- **The log lies on a shade** as wide as its longest line, and shows only the rows that no window covers. A line begins with a capital also when a name such as "the old diggers" opens it.
- **The counter has buttons** for what only keys did: strike the deal, clear, other dealings, walk away. The pack is drawn as large as its rows allow.
- **The sheet and the list of keys are laid out pages** (`pages.rs`), not text in a box. The sheet has a card for each attribute with its skills as pips. The list of keys names the keys as the player bound them, which it did not before, and shrinks its letters to fit when the text size is large.
- **The end of a looter and of the story** have a heading, what happened and what to do next, each apart from the others.
- **The map of a tomb opens on what is known,** larger, not on the whole black square of the level.
- **The options** list all 37 keys inside the page.
- **The headings are set in New Rocker,** which Petr chose from samples on the same day. The letters before it, Jacquard 24, had capitals that misread, O as V and A as X. The new ones are wider, so headings are set about three points smaller.
- **A second round** followed: conversations open on the first reply that can be given, saddlebags are headed by the beast that carries them, and food that gives nothing back does not say so in numbers.

### Preparing 0.82, 25 December 2026 (save version 89)

Petr asked for the 0.82 release. It holds everything merged after 0.81, pull requests 150 to 203. The crates are 0.82.0, Godot shows 0.82 and the Windows file and product versions are 0.82.0.0. The save format stays at 89, and one save is kept under the tag name v0.82 beside the three older ones, which are unchanged. No rule changed.

- **The notes lead with the country,** since that is the largest change for whoever comes from 0.81, and say what happens to an older save: silver for development points, new ground for fields not yet visited, no way back to an older version.
- **The readme** no longer speaks of points spent under Z or of one shape for every field.
- **A trial build on both platforms comes before the tag.** The tag publishes, so Petr makes it.

### Engines, chasms, sunk tombs and unmarked graves, 25 December 2026 (save 89)

Petr asked for larger tombs "with some unique feeling traps or z level crossings", such as "narrow bridges crossing 4 z level pit, secret burial mounds, large stone ball rock that gets triggered by pressure plate once, arrows or darts trap, blades that visibly cuts on one tile per 3 turns for example". Built: `engines.rs`, `drop.rs`, `shafts.rs`, `unmarked.rs`, their files under `data`, `engines.rs` in the front end, two sheets by `tools/art/engines.py`, four articles, the smoke scenario `sunk`.

- **The new traps are about where one stands, not about a roll.** The old ones ask for Detection and then for Dodge. These show what they will strike on the next move, hatched in red as a heavy blow is, so that whoever watches gets through unhurt. The roll is only for whoever is still there.
- **A stone gives three or four turns.** It starts far behind whoever trod on the plate and does three tiles a turn, and the plate lies near enough to the end of the passage to get out by walking on at once.
- **The dead walk into them.** They do not look, so a blade or a stone is a weapon for a looter who leads them there. Hired hands and the dog are left out of it: nobody should lose a companion to a trap they were only following past.
- **Sneaking makes a crossing safe.** The price of a bridge is time, and being caught out there by an archer. Running, a load, wounds, darkness and blows are what make people fall. A fall hurts more by the storey, but one storey seldom kills.
- **The way that lasts is always of stone.** Planks and cracked slabs are a second way beside it, so nobody is ever shut in at the bottom. A rope from the first edge passes everything by; it was left in on purpose, because carrying a rope that far is a choice too.
- **Five tombs, each with its own chasm.** A round well, a crack, an upturned step pyramid, a pit with a pillar, and a shaft of four floors. A chasm that was put under any great barrow would have become furniture. They are placed after everything else that stands in the country, so nothing moved in games already begun.
- **Unmarked graves are not counted.** Not on the map, not in the count of mounds, no rumours. The grass is greener, and a low sun helps.
- **Blades, stones, arrows and fire are set in ordinary barrows and mazes too,** few to a mound or district, only in straight passages one tile wide.
- **Owed:** nothing. Petr has not said how it plays.

### More weapons, 25 December 2026 (save 88)

Petr: "add more of them, like bows, crossbows, swords and pikes". Horses and mules, the other half of that message, are a part of their own.

- **Built:** seventeen weapons, bolts and sling stones; `shooting.rs`, `data/text/shooting.ron`; twelve moves; pictures in `tools/art/items_arms.py` and held in both styles; three sounds; an article for each; three more cases in the scripted run `combat`. The numbers are in `data/items.ron`.
- **Every new weapon does something no other does,** or it would be a sword with another name. Horn bow: quick. Long bow: far, and asks for Strength 3. Sling: blunt, one hand, free stones outdoors. Crossbows: hard in any hands, and loaded first. Short sword: quick and still parries. Long sword: 2 more with the other hand empty. Falchion: hews with one hand. Estoc: past armour. Great sword: Strength 4. Pike: three tiles, bad up close. Halberd: an axe with reach. Javelin: thrown, and the next comes to hand. War hammer: past armour, blunt. Flail: round shields. Quarterstaff: the best parry for the least silver.
- **A crossbow takes no Strength.** It is what a scholar or a thief can stand behind. What pays for it is the loading: one to three turns, in the open, a stamina each time. A loaded one stays loaded, so the first shot is a thing to plan for.
- **The shoot key loads.** There is no key of its own to learn, and the line above the hands says "not loaded".
- **The pike is the design document's long spear,** 4 cells and not 5, because no pack is 5 cells tall.
- **A looter's own hands do not stand in the way of a long weapon.** Anybody else does, as before.
- **No bows in graves.** Wood and sinew do not last there. The new swords, hammers, flails and javelins lie where an old weapon of about the same worth would have (`cousin` in `loot.rs`). It rolls beside the tomb's own dice, takes the same cells, and comes after the coin is counted, so every other find of a seed is what it was. What a roll leaves over is spent on more goods, so a cheaper weapon any earlier changes the whole field, and the economy test with it.
- **Repaired on the way:** the six dead of `barrow_dead.rs` could take the places of the dead a hand of the lich keeps round it, so a seneschal could stand with one shambler. Those within 6 tiles of a hand are now left alone.
- **No save change.** New kinds are at the end of `ItemKind`, and a bolt in a crossbow is its `fuel`.

### The horses drawn again, 25 December 2026 (save 88)

Petr, on the first version: "needs to be refined more".

- **They were ponies.** A horse was as large as the looter and filled one tile. It has the size of a horse beside a man now, on frames of 96 pixels, and reaches over the edges of its tile as the Wyrm does. It still takes up one tile in the rules.
- **Two frames did for every gait.** There is a walk of six frames for both and a gallop of six for the horse, with the hooves worked out on their paths over the ground, and an ear and a tail that move at rest.
- **The rider stood behind the horse.** The looter is drawn to the hips and sits in the saddle, with a leg over the near side dressed as theirs is, and goes up and down with its back.
- **Hooves have a sound of their own,** one at a walk and one at a gallop.

### Horses and mules, 25 December 2026 (save 88)

Petr asked for "horses and mules as both pack animals and to be ridden". Built: `beasts.rs`, `data/beasts.ron`, `data/text/beasts.ron`, `beasts.rs` in the front end, five sheets by `tools/art/horses.py`, two sounds, the article "Horses and mules", the smoke scenario `horses`. The key N mounts, gets down and whistles.

- **One kind of beast does both.** Every horse and mule has saddlebags and can be ridden, but the rider counts as 20 stones and what they carry, against what the beast can bear (45 stones a horse, 60 a mule). So a full load means walking beside it, and the choice comes up on every trip home.
- **The horse is quick and the mule carries.** A ride takes 50 parts in 100 of the walk on open ground by horse, 75 by mule. In the hills the two are nearly even, on the mountains and in the marsh the mule is the better mount. The horse gallops, shies at the dead and wants oats where there is no grass; the mule does none of the three.
- **They are sold in the village and not in camp,** at 200 and 120 silver. That is more than a first trip brings and about what a good barrow does, and it gives a reason to walk there. The smith gives 60 in 100 back, so that a beast is not a mistake for good.
- **Two at the most.** With more, the bags would empty a mound in one trip, and a mound that takes two trips is where the rivals come in.
- **Nothing rides into a mound or a maze.** The beasts wait outside, and each hour alone may bring a thief or wolves (1 in 100 by day, 4 by night, half with the dog there). They are not `Actor`s, so nothing else in the game targets them: only a missed blow at a rider does, one time in four, and it lames for four days. A beast dies only if teeth find it lame and alone.
- **In camp the bags are part of the camp.** The traders buy out of them, so a trip home is not an hour of carrying. The scales, the partners' shares and the count of what was brought home read them as well.
- **Whoever dies out there loses the beasts they had with them.** What stood in the camp's lines goes to the next looter, like the chest.
- **Hired hands walk.** With any of them on foot the party goes at a walk, and the horse only carries.
- **The dog was left behind when a looter walked over the edge of a hexagon** onto a burial field and back. It travels with them now, as the beasts do.
- **Owed:** nothing. Petr has not said how it plays.

### The sky tells of tomorrow, 25 December 2026 (save 87)

- **The weather of a day matters** (rain drowns sound and fills low places, fog shuts in sight, wind eats torches), and nobody could plan for it. Whoever climbs a tree in the afternoon or at dusk now reads the next day's weather off the sky (`signs_of_tomorrow` in `treetop.rs`, `tomorrow` in `data/text/bushcraft.ron`).
- **It is always right.** The weather of a day is settled by the seed, and a sign that lies would only send people back up the tree. The price is the climb: 60 turns, 4 stamina and the odd fall.

### Smoke and dew, 25 December 2026 (save 87)

- **A fire of the looter's own burned without a sign of it above.** It now smokes as the hearths of the village do, and throws sparks. The smoke leans further on a windy day (`Life::Smoke` in the front end's `airs.rs`).
- **The first hours of a dry day have dew on the grass** (`Life::Dew`), none in fog or rain. Both are looks only: nobody comes to look for the smoke, and nobody gets wet.

### Peat, mire, plough and water, 25 December 2026 (save 87)

- **The river, the bog and the long strips were one surface from edge to edge.** They take from the same sheet as rock and turf now (`Worn` in the front end's `flora.rs`, rows six to nine of `worn.png`): peat cuttings with their turves drying, dead roots and old bones; water lilies, duckweed, drowned trunks and tussocks; flattened corn, field stones, poppies, a wet furrow, a dropped sheaf and thistles; stones that break the water and weed under it.
- **Looks only.** Nothing here can be picked up, stops anyone or is saved. About a quarter of the squares of peat have something, one in five of mire and water, and one in nine among the corn. Greens and roots are left alone, since they are there to be pulled.

### Eyes in the dark, 25 December 2026 (save 87)

- **Built:** `World::eyes_in_the_dark` in `wildlife.rs`, `shine` in `data/wildlife.ron`, `eyes`, `Life::Bat`, `Life::Moths` and the owl in the front end's `airs.rs`, a line in the article "Living off the land".
- **A night by the fire was black all round.** Animals up to 18 tiles off now give back the light of a torch or a fire, if nothing stands between: amber for wolf, fox and bear, pale green for all others.
- **It tells a hunter's eyes from a deer's and nothing more.** There are never eyes where there is no animal, so a pair of amber ones is worth getting up for. Whoever sits in the dark sees none.
- **Looks only:** bats over water and among trees, moths round a fire of the looter's, and an owl that has the sky to itself.

### Bare rock, the old road and what is trodden past, 25 December 2026 (save 87)

- **The tops of the rock and the road were the emptiest ground there was.** Rock now has lichen, cracks, pools of rain and moss in its hollows, the highest storey old snow; the road has grass between its flags, puddles in the ruts and places where the flags have been carried off (`worn` in the front end's `flora.rs`, `tools/art/worn.py`).
- **Looks only.** Each picture lies over two tiles each way and comes from the place alone, so nothing is saved and two chunks agree along their edge. It is left out where the square is not level or not all of one kind.
- **Turf and the floor of the woods have a few things as well:** molehills, a warren, a wet hollow with rushes, sunken stones, a ring of mushrooms and a bare scrape on the one; an anthill, roots, moss, a drift of leaves and a sett on the other. One square in eight of turf has one and one in five under trees, so the open moor stays open.

### Three more meetings on the way, and a stew, 25 December 2026 (save 87)

- **The hills, the woods and the meadows had one or two people each.** A shepherd who is a ewe short, two stags that have the path between them and an old gatherer of plants join them, each on their own ground (`meets` in `data/country.ron`) and each with a picture. Like the others they take the place of the common meetings, so a walk is as safe as it was.
- **None of the three pays silver.** The ewe gives a fleece and a point of the village's opinion, the stags lift the mood of whoever watches them unseen, the gatherer gives a bandage and bog herbs. The two that can go wrong cost time or a light wound.
- **The stags can be waited out** for 20 minutes, so that nobody who creeps badly has to try.
- **Greens and a piece of meat or fish over a fire are a stew:** a day's food that lifts the mood as well. The pot is taken for granted, as it is for tea and roast meat.

### A share of the catch, 25 December 2026 (save 87)

- **Built:** `SpotAct::Share` in `spots.rs`, `share` in `data/spots.ron`, a line in the article "Small places". The day is kept where the day of a coin is kept, so nothing new is saved.
- **The places where people leave a silver take a share of the catch as well:** raw meat, raw fish or a honeycomb. It takes the same 2 off dread, and for three days the hexagon is kinder to a hunter: 15 more in a hundred for every snare and +1 to going unnoticed by the animals.
- **It gives hunting a beginning and an end.** Somebody who lives off the land for a week has a reason to go back to the stone, and what it costs is food.

### Over the river, 25 December 2026 (save 87)

- **Built:** `swim.rs`, `Work::Swim`, `swimming` in `data/bushcraft.ron` and `data/text/bushcraft.ron`, a section in the article "Living off the land".
- **Deep water was a wall.** A looter had to walk along it to a ford or a bridge, however near the other side was. With a light pack they can now swim straight over, up to 14 tiles, from the bank or from the shallows.
- **It costs what a river costs:** 12 turns, 3 stamina and one more for each 4 tiles, every light goes out, and they come out most of the way to cold, so a swim at dusk wants a fire after it. Stamina at Easy, at Standard from 7 tiles on. A failure puts them back on the bank they came from, and a fumble adds a light wound.
- **Never past the edge of freezing.** Going in is a choice with a price and does not kill by itself.
- **The otter clasp is still worth finding:** it swims without a check, without the cold and in the drowned halls.

### Strips in the fields, and what grows on them, 25 December 2026 (save 87)

- **Built:** `Plot::strip` in `ground.rs`, `Work::Pull` in `bushcraft.rs`, `ItemKind::FieldGreens` with its article and picture, `field` in `data/bushcraft.ron`.
- **A field was one sheet of one crop,** 40 tiles by 26. It is now three strips, each under a crop of its own, with a tile of grass and flowers between them and room at the ends to turn an ox. Ground walked in an older save keeps its fields.
- **Cabbages, onions and turnips can be pulled up,** in 6 turns, for food: two armfuls are a day's. They belong to somebody. By day it is seen and takes 1 off the village's opinion, once a day; after dark nobody sees it. So hunger near the village is a question of when, and the fields are worth crossing at night.
- **With a piece of meat or fish over a fire they are a stew,** a day's food that lifts the mood as honey does.

### Six more small places, 25 December 2026 (save 87)

- **Built:** `Scarecrow`, `Plough`, `Pitfall`, `Windfall`, `Landing` and `Eyrie` in `spots.rs`, their rows in `data/spots.ron`, words, pictures from `tools/art/spots.py`, lines in the article "Small places".
- **Farmland, rock and rivers had the fewest.** The fields get a scarecrow and a plough, the hills and the mountains an eyrie, the rivers a landing stage, and the woods a windfall with a dry hollow to sleep in and somebody's pitfall for elk, which may have something in it every twelve days.
- **They come after the older ones in every list,** so a place that stood somewhere stands there still, and squares that were empty may now hold one.

### Somebody's sheep, 25 December 2026 (save 87)

- **Built:** `ActorKind::Sheep` and `Carcass::Sheep` in `wildlife.rs`, `ItemKind::Fleece`, the recipe `FleeceBlanket`, a bleat, the pictures from `wildlife_more.py` and `items_wilds.py`, the articles "Sheep" and "Fleece".
- **The words on the meadow spoke of sheep and there were none.** Flocks of four to seven now graze on meadows, three to a hexagon, and one on the hills and on farmland. They let a looter come within 3 tiles and run 12.
- **They are the easiest meat in the country, and the dearest.** Every one has a notch in its ear. Killing one takes 2 off the village's opinion, on a scale from -10 to 10, whether anybody saw it or not. The same opinion sets prices and beds, so a looter who eats mutton for a week is turned away at the alehouse.
- **Three cuts of meat and a fleece,** which the outfitter buys for 4 silver without asking. Three fleeces make a blanket.
- **Wolves hunt.** A pack with no looter on its mind goes for a sheep or a deer within 16 tiles, and one kill feeds it for a day. What it leaves can be butchered and costs no opinion.
- **The first wolf a looter kills in a day adds 1 to the village's opinion,** so there is a way back for whoever has eaten mutton, and a reason to go after a pack.
- **The looter's dog lets them be.** He neither points at them nor hunts them.

### Farmland and water, 25 December 2026

- **Built:** the furrows in `tools/art/moor.py`, `Life::Glint`, `Life::Rise` and `Life::Crow` in the front end's `airs.rs`. Looks only.
- **Bare ploughland was a sheet of stripes.** The furrows are softer and bend a little, clods and stones lie on them, and crows walk there until somebody comes within six tiles.
- **Water moves.** Light runs along it by day, and now and then a fish rises in the deep.

### Pools instead of boxes, 25 December 2026

- **Built:** `stain` in the front end's `magic.rs`. Looks only.
- **Blood, oil and water lay on the ground as overlapping boxes.** Now two pools run into one another with a ragged rim, drawn in the art's own pixels. What is spilt behind a tree no longer lies on its crown.

### The rock has height, 25 December 2026

- **Built:** three sets in `surface/crag.png` from `tools/art/growth.py`, `art::storeys`, plants on the ledges. Looks only: rock is rock, and nobody walks on it.
- **A mountain was one flat slab,** however wide. Rock now goes up in storeys toward its middle, three at the most, each with a face to the south, and along an edge that wanders so that they do not lie like steps of a stair. Snow lies on the third, as it does on the map of the country.
- **Its corners are taken off.** A crag two tiles wide was a box.
- **Here and there something grows on a ledge** or a boulder lies there, out of anybody's reach.

### Up a tree, 25 December 2026 (save 87)

- **Built:** `treetop.rs`, `Work::Climb`, `climbing` in `data/bushcraft.ron`, `treetop` in `data/text/bushcraft.ron`, a section in the article "Small places". Nothing new is saved.
- **In a wood nobody sees past the next trunk,** and the small places of a hexagon were found by walking up and down it. A looter can now climb an oak or a pine: 60 turns, 4 stamina, Dodge at Easy, by day, without fog and without a heavy pack.
- **From the top one line tells which way things lie** within 48 tiles: the small places, a roof, the nearest water and the larger animals. The places are marked on the map of the ground. It gives directions and no distances, so there is still a way to be found.
- **It does not show other hexagons.** That stays with the Toll Tower and the high ground.

### Osk's hut of hot stones, 25 December 2026 (save 87)

- **Built:** `HomeDeal::Steam` in `homes.rs`, `steam` in `data/homes.ron`, the hut in the trapper's yard from `tools/art/homes.py`.
- **An hour over the stones for three pieces of firewood,** once a day, friend or not. The cold goes, the stamina is full again, 3 comes off dread and the mood goes up by one. The alehouse does as much for silver; out here it costs an armful of wood somebody has to pick up.
- **Only by daylight.** After dark Osk is behind his door and the bed is what he offers.

### Rounded edges of the ground, 25 December 2026 (save 87)

- **Built:** `surface/ground_corners.png` from `tools/art/moor.py`, `art::ground_corners`, drawn by `Art::round_corners`. The old road has rows of its own there, so that a broad stretch is paved right through and does not run in steps.
- **Bracken, heather, mire and water went up and down in steps.** Each kind of ground had its corners cut off on the outside and none filled on the inside, so a slanting shore was a staircase. Where the same ground lies on two sides of a tile that meet, it now spills into the corner between them. Only looks change: what can be walked on is the tile, as before.
- **Of two kinds that meet one gives way,** always the same one, or each would bite into the other all along the edge. Water lies over mire, mire over what grows, and ploughland gives way to everything.
- **The rubble of the mountains lies in tongues** with turf, ling, flowers and tussocks between, where it was one even sheet. Bare ploughland has a stone, a thistle or a tussock here and there.

### Trodden lanes and a blanket of fur, 25 December 2026 (save 87)

- **Built:** `ground::lanes`, called by `homes::raise` and kept in `World::yard`; `ItemKind::FurBlanket` with two recipes, its article and its picture.
- **Every household has worn the ground round it.** A path goes from the door down to the nearest water, if that is within 60 steps, and another toward the road. After 50 steps the second begins to break up, and after 130 it is lost in the grass. It shows a looter that somebody lives here before the roof does, and it needs no marker on the map.
- **Lanes are laid when the ground is made,** so ground walked in an older save keeps the turf it has.
- **Skins were good for one thing, silver.** Three rabbit skins and a deer hide or a fox pelt now make a blanket that takes 8 off the 10 of a dry night. That is a night slept through without a fire and without harm, though rain or wind still wants a roof. It costs a hunter about what the skins would have fetched.

### A dog, 25 December 2026 (save 87)

- **Built:** `dog.rs`, `data/dog.ron`, `data/text/dog.ron`, the picture from `tools/art/dog.py`, a bark, a growl and a whine, the article "The dog", the scripted run `dog`.
- **Bryde at the goat hut has a dog that is no use with goats.** He costs 8 silver, or nothing for a friend. There was no company to be had in the open country, and a hunter without a dog walks past most of what lives there.
- **He tells what the looter cannot see.** He points at game and growls at danger, up to 20 tiles off, each herd once. The log gives the direction and no more, so the looter still has to go and look.
- **He is not a creature of the field.** He takes up no tile, nothing hunts him and he cannot be killed, only lamed for three days. A dog that dies would be the one thing people remember of the game, and one that blocks a doorway would be sold back.
- **He waits outside.** Nothing about the barrows, the maze or their balance changes with him.
- **He eats every dawn,** what will not keep before what will. After three days with nothing he goes home, and can be fetched again for nothing but what Bryde says about it.

### Log ways over the marsh and traps of willow, 25 December 2026 (save 87)

- **Built:** `Tile::Boards`, `ground::log_way`, `surface/boards.png` from `tools/art/boards.py`; `Raised::Withy`, `ItemKind::WithyTrap`, `surface/withy.png`, the article "Withy trap", the scripted run `dog`.
- **The marsh was mire to walk round and nothing else.** Split logs lie over it now, one tile wide, winding as the edge of a swell does, so they agree over the edge of a hexagon like everything else on the ground. Where it is dry they go on as a beaten path. On them the marsh is as quick as the open moor.
- **A trap is woven at a willow with bare hands,** which gives the willows a use, and set in water that can be waded. It takes a fish 35 times in 100 a night, more by deep water and reeds. What is in it is worked out from the day it was set and nothing about it is saved but that day.

### The sky over the country, 25 December 2026 (no save change)

- **Built:** `sky.rs` and `sky.gdshader` in the front end, `surface/clouds.png` from `tools/art/clouds.py`, the scripted run `sky`.
- **The land shows what hour and what weather it is.** Shadows of clouds go over it on a clear day and hurry on a windy one, gusts turn the grass, the light is gold early and late and blue at night, and wet ground has haze on it until the sun is up. Rain falls all the time and not by the turn, and makes rings on water.
- **It is a layer of colour and nothing else.** The rules for weather are the old ones, and how far a looter sees has not changed. The fog keeps its own layer.

### The hexagon map has more on it, 25 December 2026 (no save change)

- **The kinds of ground on the map were a colour with tufts on it.** The moor has heather, bracken, tarns, peat cuttings, wind-bent thorns and single stones now, the hills gorse and scree, the marsh reed beds and bog cotton, the meadows hedges, birches, haycocks, orchards and sheep, and the woods have light and dark stands. All of it is in `grown_over` in `tools/art/country.py`.
- **Nothing drawn there is a place.** It says what kind of ground it is, no more. What can be walked to has its mark as before.
- **The ground that is walked did not move:** `country_ground.png` and `country_ways.ron` come out the same to the byte, because the new things have dice of their own.

### Six households out in the country, 25 December 2026 (save 86)

- **Built:** `homes.rs`, `data/homes.ron`, `data/text/homes.ron`, houses, yards, goats and people from `tools/art/homes.py` and `homes_people.py`, the article "People out in the country", the scripted run `homes`.
- **A farm, a trapper, a fisher, a summer hut with goats, a bee yard and a peat cutter.** Each lives alone on a hexagon of the right ground, one to three hours from the camp. The country had passers-by and ruins but nobody at home in it.
- **They are found by their smoke** from the next hexagon, or by asking one of the others. Once seen they are on the map for good.
- **They make a long walk possible, and no richer.** A bed, a meal for a day's work, a few plain things for sale at no less than the camp pays, and 70 in 100 for skins, under the outfitter's price.
- **Each needs one thing, once.** Bringing it makes a friend: the bed is free, the greeting changes, and there is a small gift. It is not marked anywhere as a job, because it is a favour.
- **What they asked for is not sold to them by mistake.** Selling all the skins keeps back the ones they want brought.
- **They cannot be robbed or fought.** A house is a safe place to walk to, and there is enough to be afraid of.
- **The dark out of sight is never lighter than the dark in view.** At dusk the known ground round a lamp stood out in bright squares; `veil_over` now goes by the sky.

### The country is heard, and things move in it, 25 December 2026 (no save change)

- **Every kind of ground has sounds of its own:** woods, marsh, water, heights and farmland, with another voice for the woods and the marsh after dark. The brook is heard over everything else. `World::land_sound` listens five tiles round the looter; plain moor and the burial fields keep the old wind and crows.
- **Birds cross the view now and then, a kind for each ground,** with their shadows on the grass. Butterflies sit on flowers, midges stand over the bog, dragonflies hold the bank, fireflies light the woods at night and leaves come down from oaks and birches. In rain and fog only the leaves are left.
- **None of it is in the rules.** It is drawn in `airs.rs` from the clock and the place, wakes nobody and is saved nowhere.

### Cairns and first barrows hold a little more, 25 December 2026

- **Measured on 430 trips instead of the 150 the test looks at, a trip to the near fields brought home 146 silver,** under the 150 the table asks for. The test had passed by luck, and any change that shifts the seeds could fail it.
- **Most of what a looter opens on the first days is cairns,** so they have rows of their own: `cairn_gifts` in `data/burials.ron` (no bare meagre grave, more often a second gift) and `cairn` in the `fortunes` of `data/craft.ron`.
- **A poor barrow of the first tier is less poor and a rich one less rich,** by the `shallow` column of the same table. Raising all of them lifted the best over their limit long before it lifted an ordinary trip. The deeper tiers, the maze and the price of every single thing stay as they were.
- **The measuring looter had two habits no player has.** It gave up a mound for good if anything was coming for it when it lifted the pickaxe; now it turns round and fights. And it sold arms to the fence; now it takes the best bid in camp.

### The country map knows what you found, 25 December 2026 (save 86)

- **Under each hexagon the map says what a looter could live on there,** and lists the small places they found and the wolves and bears they saw or tracked. So a night can be planned: walk to the bothy, keep out of the wolves' wood.
- **Four meetings keep to their own ground:** charcoal burners in the woods, a drover on hills and pasture, a fisher in the marsh, wolves by night. `meets` in `data/country.ron` gives them a share of the meetings there. They take the place of the common ones and do not make the way more dangerous.
- **Three of the four are people at work who mean no harm.** The country had nobody in it but thieves.
- **A torch or a piece of meat settles wolves,** so both are worth carrying.

### Small places of the open country, 25 December 2026 (save 86)

- **Built:** `spots.rs`, `data/spots.ron`, `data/text/spots.ron`, eighteen pictures from `tools/art/spots.py`, honeycomb, the article "Small places", the scripted run `spots`.
- **Every kind of ground has its own:** bee tree, hollow oak, charcoal clamp, hunter's hide, den, old camp, boundary stone, peat cutting, bothy, sheepfold, spring, rock shelter, sunken cart, fish trap, stranded boat, haystack, wayside shrine, bog posts. A few to a hexagon, in the same places for the whole game, set out when the hexagon is first walked.
- **Each is worth the detour and none is worth a trip.** Going over one gives wood, food or a tool to anybody, and a few silver to a good eye. A barrow stays the better day's work.
- **Six have a roof,** and there a looter can sleep as under a lean-to. None is warm by itself.
- **The bees can be smoked out.** A light in the hand does it, so nobody is stung who thinks of it.
- **A bear is at home in a den** on the hexagons where a bear lives. Elsewhere it is empty.
- **A coin at a stone, a shrine, a spring or the bog posts** takes 2 off dread, once a day at each. It is the only thing out there that silver buys.

### Wolves, bears and tracks, 25 December 2026 (save 86)

- **Built:** wolf, bear, elk, grouse and duck in `wildlife.rs`, `tracks.rs`, snares in `bushcraft.rs`, pictures from `tools/art/wildlife_more.py`, `items_wilds.py` and `tracks.py`, five items, two recipes, an article for each, the scripted run `prowlers`.
- **A few hexagons have a pack, a few a bear,** the same ones for the whole game. The others have none, so there is quiet country to be found.
- **Wolves are afraid by day and not by night,** and not of anybody who is bleeding. They follow first, and come in only after they have looked for a while. They do not come to a fire, and a light in the hand makes them think twice. So a fire is the answer to the night, as it is to the cold.
- **A bear stands up before it charges.** Whoever backs off is let go.
- **Everything that walks leaves prints,** which point the way it went, fade in days and are washed out by rain. They lead to the herds, so hunting is something a looter can set out to do.
- **A snare works while nobody is there.** The path of the animals is the best place. Snares close together share what comes.
- **Hides are the hunter's silver;** feathers make arrows.

### Living out in the open country, 25 December 2026 (save 86)

Petr's wish is the one below this entry. This is the part of it that is rules and not pictures: what a looter can do out there.

- **Built:** dead wood and felled trees, campfires, lean-tos, berries, mushrooms, fishing, smoking, the cold, and sleeping till dawn on the ground of a hexagon. `bushcraft.rs`, `data/bushcraft.ron`, `data/text/bushcraft.ron`, seven items, two status icons, `tools/art/items_outdoors.py`, `tools/art/raised.py`, the article "Living off the land".
- **Only in the open country.** Not in camp, not in the village, not among the mounds, not below. The heath round a burial field counts.
- **What is picked stays picked** for eight days, and a tree that is cut leaves its stump for good. Both are saved with the ground.
- **The cold is slow.** A dry night takes four hours to tell (1 off every check) and most of the night to wound. Rain, wind and wading are quicker. A fire ends it in minutes. A looter who only crosses a hexagon after dusk will not notice it, and one who waits for morning without a fire will.
- **Nothing of this is tracked on the map of the country,** where bivouacs keep their own rules, or in camp, which warms.
- **Sleeping out rolls for company once,** on the table of the country's nights.
- **It is worth food and no silver.** Nobody buys wood, berries or mushrooms, and the keeper gives a silver for a fish, so hunting keeps its place and looting keeps its own.
- **Roast meat now keeps four days.** Before this it kept for good, which left nothing for smoking to do. Meat roasted in an older save has no day on it and still keeps.
- **A doubtful mushroom says so** when it is looked at. Nobody is poisoned by a roll they were not told of.
- **Water can be drunk where it runs,** and the skins filled, on any hexagon with a brook or a pool.
- **A lean-to is one tile and stops nobody.** A burning fire stops everybody, ash does not.

### The open country looks like country, 25 December 2026 (no save change)

Petr: "Wilderness and other than cairn hexagon tiles needs more polish, draw inspiration from unreal world, Finnish game (game from Finland)."

- **Built:** mixed woods, brooks and pools, rock with faces, undergrowth, crops and deer paths; `flora.rs` (core and front end), `tools/art/undergrowth.py`, more rows in `growth.py`. From UnReal World comes only the idea that a wood should be worth looking at tile by tile; every picture and rule is our own.
- **The moor is as Petr left it.** The green ground under everything is the old one. All that is new stands on top.
- **A wood has a make-up.** Each kind of ground has its own mixture of trees, and they grow in stands: spruce with birch at the wet edge, oak with rowan and young trees, willow along water. Fallen trunks, stumps and boulders lie between. Birch, willow, oak, spruce and hedge hide what is behind them; the bare-stemmed fir, saplings, logs, stumps and boulders do not.
- **Eighteen kinds of undergrowth,** from ferns to a shed antler. They are a function of the place and the seed and nothing about them is saved. They stop nobody.
- **Brooks are waded, not bridged.** They are always shallow, so no part of a hexagon is cut off.
- **Paths of the deer** wind through woods, marsh and hills, and a step on one costs what a step on the open moor does. In bad ground it pays to look for one.
- **Fields are sown:** wheat, green corn, cabbage, onions, turnips and stubble, a strip each.
- **What is out of sight ends softly** in the open country, not in squares.
- **The map of the ground shows crops, paths and the new trees.**

### Six more of the dead, 24 December 2026 (no save change)

Petr: "I would like too ad more cairn and undead themed enemies."

- **Built:** `barrow_dead.rs`, `data/barrow_dead.ron`, `data/text/barrow_dead.ron`, two sheets and an article for each, three sounds (`hound_howl`, `keening`, `ember_hiss`), seven practice cases and the scripted run `new_dead`.
- **Each asks for something the others do not.** The barrow hound (tier 1) howls and wakes what lies near, and can be bought off with raw or roast meat. The barrow bowman (2) shoots down a line that is shown a turn ahead. The cairn walker (2) is the slowest and best armoured of its tier and loses a point of armour with every Hit. The keener (2) keeps away and cries, which costs dread and wakes the dead. The pyre-dead (3) carries its own fire and water puts it out. The oathman (3) takes every blow on a shield until something heavy splits it, or until he is struck at the legs, unawares or left open.
- **They take the place of common dead, they do not come on top.** `places` in the data gives each a share of the bone-walkers and shamblers of its tiers, on a random stream of its own. No field has one enemy more than before, and every map and burial is where it was.
- **The cairn walker stays under the mounds,** never in the maze. A robbed mound of the second tier or deeper may send one up with its stones on.
- **An arrow is a heavy move,** not a roll out of the dark. The looter sees the line and has a turn to leave it, armour counts and a shield can be raised. It strikes the first body on the line, so other dead are cover, and what misses lies on the floor to be picked up.
- **The hound eats meat and leaves bones alone,** because bones of the named dead are wanted by quests.
- **Marks every creature is saved with carry their state,** and the kinds stand at the end of the list, so no save had to change.

### The twelve artifacts, 24 December 2026 (no save change)

Petr: "artifacts will be special object, that can be used for example, to remove serious injury once per day, or a +2 spear or a helmet that shines light, direct effects."

- **Built:** `artifacts.rs` with `data/text/artifacts.ron`, pictures in `tools/art/items_artifacts.py`, helm, hood and crown as worn on each looter, twelve articles, the scripted run `artifacts`. Each lies in the kept house whose name fits it, and nowhere else.
- **One outright effect each, and no chance in it.** A thing that has to be fetched from the end of a maze does what it says. Four work once a day (thimble, whistle, tally, and the hood until somebody dead is struck), the other eight always.
- **The day is kept on the thing itself,** in `fuel`, so that dropping it or handing it on changes nothing and no save had to change.
- **Nobody buys one, nobody steals one, and a robber of the looter's body leaves it.** They have no price. That keeps them out of the economy, and out of every rule that looks for the dearest thing.
- **The nail lies in the doorway it holds,** as an item, so it can be seen and taken from either side. A nailed door cannot be forced at all, a spiked one can.
- **The tally rolls again before the looter knows the check has failed,** because a question after every failed check would be asked fifty times a day. It is taken in hand first, and walking about uses nothing up.
- **The hood and the crown work on tiers 1 and 2 only.** In the deep they are a cap and a hat.

### Thirty-one more things in the graves and three stones, 24 December 2026 (no save change)

Petr: "We need to add more / Lootable jewelry and objects and 12 artifacts." The list was shown first and approved as a whole.

- **Built:** 14 kinds of jewelry, 17 objects (the full set of gaming pieces counts for itself), moonstone, opal and emerald, `oddments.rs`, pictures in `tools/art/items_grave.py`, a bell in `tools/audio/build_audio.py`, an article for each, the scripted run `oddments`.
- **They take the place of common things, they do not come on top.** `kinds` in `data/loot.ron` gives each its share of the rolls it belongs to, by the rank of the dead and by maze district: seal rings with nobles, bells and burners in the shrine, buckles with warriors, dice with the keepers.
- **Nine of them do something.** The proposal promised effects and not flavour, so each has one plain rule and no new system. Two marks an item has already (`read`, `bright`) carry them all.
- **Never far above or below the roll.** A thing with one price is not laid where the roll was worth five times as much; combs, bells and mirrors may use a third of a roll and the rest 85%, because one dear thing leaves less over than several common ones. A field is worth 58,531 silver at the median (58,147 before), a barrow 122, a first expedition of two small mounds 185, in 40 fields in release.
- **The measure of a first-day barrow is taken on more ground.** Nine in ten of the first tier have to hold less than the dearest thing in camp costs. In forty fields the line is at 378 silver of 400, but in the eight fields of a debug run it swung between 390 and 430 with nothing but the seeds, so the debug run now makes twenty. Other budgets were tried in the simulated campaign, the best three on 600 expeditions each; the ones of the first part paid best and stay.
- **A room with a slab in it is not made to flood** (`snare.rs`, `holds_water`). The checker had always called that a fault, and one of its seeds now showed it.
- **Family papers lie with nobles** and not with priests, who are always buried with a testament.

### The dead master of melee, 24 December 2026 (save version 85)

Petr: "Best trainer for meele will have to be ressurected." This is the second half of the trainers plan, approved with "Build it as listed".

- **Built:** `odrun.rs` with `data/odrun.ron` and `data/text/odrun.ron`, 38 pieces of talk in `leads.ron`, a creature with its article, two figures and a portrait (`tools/art/odrun.py`), a state icon, scripted run `odrun`.
- **Odrun Half-Hand** (working name) taught Vergevil's spear company, and Vergevil taught Varashi. She went into a barrow alone to see how one of the dead held his sword. A looter with Melee 3 can ask Varashi about her.
- **Vergevil marks the hill for nothing, the old diggers for 40 silver.** He is not always in camp, so the way to her never depends on him. With Varashi dead or gone the diggers name her too.
- **She is set in her mound when the hill is marked.** The mound is in the field in hand, of the second tier if there is one, and holds nothing else that the looter was told of.
- **She fights as she did.** Defence 14 is the best of any dead of her size, so plain blows seldom land. Her sweep is seen a turn ahead like every heavy move, and a looter who steps out of it finds her open. She cannot be bound by a rite.
- **Raising her takes all of her bones, her sword, 250 silver and one point of the stamina pool for good.** The point is the looter's own: the next looter has all of theirs, and she stays in camp for them.
- **Measured with 60 fights each at Melee 3:** a Warrior who answers her moves wins 55 and leaves with two wound points, one who only trades blows wins 8. A Barbarian without armour hardly ever wins alone and needs a hired hand or a better plan.
- **She can be buried instead,** in any empty grave. That gives a little good spirits, and nobody teaches Melee past 3. Taking the bones up again undoes it, because a looter who did it by mistake should not lose the best trainer for good.
- **It does not count among the three open promises,** since nobody waits for it.

### What is to be seen on a ring, and what each tomb was given, 24 December 2026 (no save change)

Petr: "I would like for jewelry and artistic object to have same system of generated detail as item in dwarf fortress. Material, what is it encrusted with how shaped are gems on it and if there are any depictions of art, what it is. Be extensive", with "some jewelry of course will be quite simple", "commoner copper rings can be no word at all", "we will allow for rare chance of finding loot way above budget" and "make random roll on how budget for each tomb look like".

- **Built:** `craft.rs`, `data/craft.ron`, `data/text/craft.ron`, `craft_ui.rs`, the scripted run `craft`. Rings, necklaces, torcs, brooches, arm rings, cups, horns, plates, bowls, amphoras, urns, organ jars, figurines and masks each get a shape, stones and how they are cut and set, inlay, a pattern, pictures, letters and wear. The card stands beside the piece in the pack and at a counter, and a close look puts it in the log.
- **Five grades.** Bare has no words (four copper rings in five), simple a line or two, then fine, masterly and peerless. The last three multiply the price of the metal by 1.5, 3 and 8. A set stone keeps its own price.
- **Good work is paid for.** A roll wishes for a grade by the rank of the dead and makes it plainer until its budget reaches. So the middle of the loot tables stays where it was, and only a rich roll holds a peerless thing.
- **The pictures are the builders' own.** Ten kings and queens in `names.ron`, 44 scenes from what was told of them, and chance scenes of two figures, several million of them. Scenes near the secrets of the story show and do not explain.
- **Each tomb rolls its budget** from where the tombs of the field lie: 20% poor (45% of the usual), 60% ordinary (95%), 15% rich (150%), 4.2% hoard (300%), 0.8% ransom (1,000%). A tomb is a mound with all under it, or a room of the maze. Nothing is saved for it, and gangs do not know.
- **Windfalls:** one roll in 250, in any grave, is worth 20 times as much and is always a treasure.
- **Coin does not grow with the budget** beyond 115% of the usual. A rich tomb shows it in its goods.
- **Measured** in `tests/economy.rs`, which now holds the spread as well as the middle: a field is worth 58,147 at the median (59,400 before), one barrow in a hundred over 946 against a median of 118, the richest of 1,908 was 6,946, and the dearest single thing in forty fields fetched 1,800. The most one piece can fetch at the fence, a peerless gold mask, is 4,800. The near haul of the simulated campaigns is 160 (155 before), and the scripted looter gets 196 lessons in 300 expeditions (198 before).
- **The second tier pays 1.3 times the first** instead of 1.4, to keep a field under 60,000.
- **The simulated looter dodges.** One saved from dying cannot strike, and stood still for ever before a barrow lord in the only doorway. It now draws the foe off (`campaign.rs`, `dodge`).
- **Older saves:** what was already found has no description. Graves not yet opened follow the new rules.

### The twelve kept houses, 24 December 2026 (save version 84)

Petr, on the twelve artifacts: "they will be in special locations, new dungeon mazes across the map".

- **Built:** `delves.rs` with `data/delves.ron` and `data/text/delves.ron`, twelve last chambers `data/tombs/house_*.ron`, marks on the map from `tools/art/country.py`, an encyclopedia page `kept_houses`, scripted run `delves`.
- **Twelve mazes, one artifact each.** One maze with several would be a shop, and twelve places give the map a reason to be walked to its corners. The easy ones lie nearer to the camp, and the order of difficulty is the order of the artifacts.
- **The same twelve in every game, on other hexagons every time,** each on ground that suits it, as with the lone tombs. The draw comes after the cairns', the tombs' and the landmarks', from a stream of its own, so those stay where they were in games begun before.
- **Drawn by hand, dug by the generator.** The outline of each is a drawing, so that a looter can tell from their own map which one they are in; the rooms inside are cut anew every game, and the drawing is mirrored or turned. They are small, two to four districts, so that one can be done in a trip or two.
- **Each has a law of its own.** Water that eats flames, halls that carry sound, a mine with no light, a house where dread comes quickly. It is always one or two of the rules a district has already, set further than anywhere else, so that nothing new has to be learnt at the door.
- **One stair and no second way out.** Getting in is half of it.
- **The room is quiet until the thing is lifted.** The looter sees the statues, the grate that hangs in the doorway and the dry channels first, and can spike, scout and lay a way out before they take it. Six answers: the statues rise, the grate falls, the flames go out, the floor floods, a note calls the house, dread.
- **Nobody else is told off to it.** No crews, no restocking, no hand of the lich, and the people below do not settle there. What is robbed stays robbed.
- **What lies there** was a storied piece of jewelry until the artifacts came, in the entry above. A house entered before that keeps the jewelry it was given.

### The dead in their graves, 24 December 2026 (save version 83)

Petr: "Tombs and cairns will hold skeletons in sarcophagus or in other burial vessels or pits (some bronze age cainrs will need shovel to excavate them from the ground and pc can use speak with the dead for example on them.", "or take their remains", "some tombs will have urns (not the bronze age) wih ash".

- **Built:** `remains.rs` with `data/remains.ron` and `data/text/remains.ron`, `graves.rs` in the front end, `structures/graves.png` and the bundle of bones from `tools/art/remains.py`, the encyclopedia page `bones` and additions to six others, scripted run `remains`.
- **Every grave has one person in it,** with a trade, a death, somebody who buried them, a fear and a name. The bones show the trade and the death to whoever looks, so the two can be read before anybody speaks. The dead answer four of the twelve questions with this. The other eight answer as before.
- **Nobody is rolled when a field is made.** Who lies where follows from the seed and the place, so older saves have their dead too and no field changed. It is written down when a grave is opened or spoken to.
- **The Bronze Age cairns are picked from the cairns that have no urns.** That keeps Petr's rule without taking a burial out of any field, and the loot stays what it was. Nothing found in them is of iron.
- **About a quarter of them have a pit grave,** dug out in 30 turns with a shovel and with nothing else. The rest have a stone cist as before. The number was measured with 600 scripted expeditions of looters without a shovel for each setting: with the pits twice as common the median haul fell from 167 to 160 and more of them died, at this number it is 166.
- **One answer each still holds,** and goes with the bones: a skeleton that has answered in its grave does not answer again anywhere else.
- **Taking bones costs a point of dread and disturbs the mound.** Laying them in an empty grave gives the point back. Laid on the ground they can be raised or cut up like any remains. The witch pays two silver, which is less than nearly anything else of that weight.
- **Ash speaks and does not get up.** It leaves its grave in its urn, with the lifting that was there already.
- **Those with a name** cannot be sold, raised, cut up or burst, so that nobody loses bones that something else needs. The four lone tombs have one each.

### Trainers, and no more development points, 24 December 2026 (save version 82)

Petr: "silver only, but through trainers some trainers will teach only up to certain degree. For example Varashi will teach up to three meele. Best trainer for meele will have to be ressurected." Then "Build it as listed" to the list of trainers and prices.

- **Built:** `trainer.rs` with `data/trainers.ron` and `data/text/trainers.ron`: 22 people who teach, a page of lessons in the talk with each, the encyclopedia page `lessons` with its two tables made from the data, scripted run `trainer`.
- **Development points are gone.** Silver goes to whoever teaches. A skill or a school of magic costs 100, 250, 600, 1,500 and 3,000 silver for the steps to 2, 3, 4, 5 and 6, an attribute 100, 200, 500, 1,200 and 2,500. The figures are to be measured again once tombs roll their own riches.
- **Ordinary trainers go to 3, masters to 6.** Whoever teaches a skill teaches the attribute under it too, to 4 and to 6. Somebody above an ordinary trainer's limit has to go to the master.
- **One skill and one attribute a visit to camp.** The village and the people below count toward the same visit, and a school of magic is the skill. Schools had no limit before.
- **Masters want something first:** the smith the Smith-King's hammer or the sword it made, the clerk eight visits, the old diggers a look at the maze, Radnar his regard at 7 or his search told, the Sealkeepers trust 2, the buyer her veil off or her regard at 6, the king of the ghouls a settled quarrel. Until then most of them say what they are waiting for.
- **Nobody living teaches Melee or Dodge past 3.** The dead master does (the entry above).
- **A critical success in the field takes a quarter off** the next step in that skill, and a night that becomes a legend halves the next lesson of any kind. The rest of what a night at the alehouse does is as it was; a sorcerer's third mark no longer makes it cost double, as that only ever counted toward points.
- **A village job that does not end badly** gave a development point. It teaches something of a skill instead, a different one for each job, exactly as a critical success in the field does.
- **Below ground only the purse pays.** The fence's book is good at camp alone, as in the village.
- **Radnar in the sword teaches nothing.** Whoever puts him there gives up the best teacher of the bow.
- **Points in older saves become 100 silver each,** and silver on the way to a point comes back as it is, both held by the fence.
- **Measured:** the scripted looter, six seeds as warrior and as knight, 25 expeditions each and only the trainers in camp: 198 lessons in 300 expeditions, 134 of them without one. Before, it had 0.9 points an expedition, half of all expeditions gave none, and the best tenth of them gave 46 points in 100.
- **Still owed:** the master of melee.

### Jobs from the villagers, 24 December 2026 (save version 81)

Petr was offered "Village jobs: the villagers have no quests yet, and nothing you do in the barrows changes how they treat you", with four other things, and answered "All five."

- **Built:** six jobs, each grown out of something the villagers already said, and a village that hears what is done in the barrows. `jobs.rs`, scripted run `jobs`.
- **The jobs:** the other glove (Nan), the hand they plough round (Hob), whoever carries the water (Edric), a ham for a husband (Ibb), twelve candles (Sele and Corm) and a lot of Hallams (Hob, the clerk and Sele).
- **Nobody hands out quests.** A job is taken on by going on with a conversation. There are no marks over heads and no reward is named beforehand.
- **Every job has two or three endings, and the kind one is not always the true one.** The village's opinion follows, and so do lasting things: mending at half price, pottage that is not chalked up, a house to sleep in, a boy who is home or is not.
- **A village job leads through the camp.** The mound is chosen when the diggers or the clerk are asked, in the field in hand. So it is always in reach, whichever field that is, and nothing is laid in fields nobody asked about.
- **They do not count among the three promises.** Those are large, and these are not.
- **A lie has a price.** Corm goes up to dig three days after a looter tells him that it is as he thinks, or tells it badly. From his mother's asking there are twelve days. It is the only job with a clock, and the Leads page shows it.
- **The village's opinion** runs from -10 to 10 in four bands: shunned, a stranger, known, one of theirs. It moves for each ending and for news: a hand of the lich down, twenty of the walking dead put down (three times at most), a grave good given back, the Wyrm's end; and against the looter for killing people who ran or had seen nothing, waking a cairn, or walking in with a raised servant. Killing a gang that attacks costs nothing.
- **It is shown before it is counted.** One villager brings each piece of news up in their own words, the greeting on the road changes, prices change, and Nan is kept indoors from a looter they shun.
- **Goods are never cheaper for a friend,** only food, beds and mending, so that nothing can be carried up to camp at a profit.
- **The next looter** inherits half of the opinion and all of the errands.

### Moves of a weapon, 24 December 2026 (no save change)

Petr took "Moves for each weapon: a spear, an axe and a mace would each get attacks of their own", direction C of the melee probe.

- **Built:** eighteen moves, two for every kind of weapon and one for each digging tool. `weapon_moves.rs`, `data/weapon_moves.ron`, `data/text/weapon_moves.ron`. A page in the encyclopedia and three more cases in the scripted run `combat`.
- **On keys 3 and 4, always in that order.** The list over the hands shows their price and lights up when one can be made. They are in the right-click menu as well, with the chance and what they do.
- **Opened by rating, not bought.** The first at 1, the second at 3, in Melee. Daggers also answer to Stealth, two-handed weapons to Might, tools to Toil, and bows to Marksmanship alone. So every background has moves from its first day with its own weapon, and no perk had to be taken away or added.
- **A move does something a strike cannot,** and costs breath for it. Stamina hardly comes back in a fight, so it is what limits them. None is simply a harder blow, except where it needs an opening.
- **They answer heavy moves.** Parting cut and Slip past leave the marked tile and strike on the way. Drive back, Hook, Ringing blow, Ground-shaker and Send flying break the move off, each on its own terms.
- **Big things hold their ground.** A Might of 10 or more, a swarm or a spirit cannot be pushed, pulled round or staggered.
- **Wide moves pass by friends.** Hired hands, and anybody not fighting the looter, are never struck by one.
- **Fists, torches and the probing pole have none.**
- **What they are worth,** in 40 fights each by a looter who reads heavy moves and answers them, without and with the moves: axe against a wight 27% and 80%, two-handed axe 17% and 50%, dagger 80% and 95%, sword against two ghouls 47% and 97%. They are no cure for bad timing: a spear that pushes a wight off every time, where a step aside would do, falls from 92% to 75%. `the_worth_of_the_moves` prints the whole table.

### The stone circle and the ruin, 24 December 2026 (save version 80)

Petr's "All five." to a list of what was left, of which the fifth: "the stone circle and the ruin from the map mockup aren't built."

- **Built:** `landmarks.rs` with `data/landmarks.ron` and `data/text/landmarks.ron`, sprites for both from `tools/art/landmarks.py`, marks on the map, encyclopedia pages `counting_stones` and `toll_tower`, scripted run `landmarks`.
- **One of each in a game, on another hexagon every time,** as with the lone tombs. The draw is made after the cairns' and the tombs' and from a stream of its own, so those stay where they were in games begun before.
- **They are places to visit and not places to dig.** The circle gives a small effect a day, good or bad by the day and never by a roll, and has one secret. The tower gives a view, a one-time find and a night's shelter at a risk.
- **The circle's secret ends it.** Whoever opens the grave under the odd stone has the gold and has to fight for it, and loses the daily count for good. That is the choice.
- **The count is the day's.** Going back to an earlier save or trying again changes nothing.
- **The tower's guests are ordinary gangs,** with the talk, trade, truce and fight those already have. The ash tells beforehand whether they come, so the night is a choice too.
- **No meeting is rolled for a night at the hearth.** The guests are its risk, on half of all nights, where camp on the map has the risk of its ground.
- **Whoever tells of lone tombs tells of these,** the nearest first.
- **Nothing owed.** All of the second mockup is built.

### The hired hands, Maelis and the Whisperers in the new style, 24 December 2026 (no save change)

Petr saw them beside the figures of the time and chose "Use all ten".

- **Built:** the man at the hiring post, the man-at-arms, torchbearer and porter, Maelis chained, asleep and awake, and the three Whisperers, in `tools/art/company.py` and `godot/art/heroic/creatures`.
- **Petr's own drawings** of the hired hands and Maelis stay under "Art style: Old", with the first Whisperers.
- **Left as it is:** the Wyrm. Portraits are not redrawn.

### The dead against the living, 24 December 2026 (no save change)

Petr: "Also hostile monsters should attack npc adventurers too."

- **Built:** `strife.rs`, `data/text/strife.ron`. What is awake in the barrows goes for the nearest of the living it can see: the looter, one of a rival gang, one of an expedition or a scavenger. They fight back. An eighth case, `strife`, in the scripted run `combat`.
- **The nearest has it on them, and the looter comes first when it is even.** So one can be led into the other, and nobody can stand safely behind a gang by a tile's breadth.
- **A creature busy with a gang has not noticed the looter.** It can be passed, or struck from behind.
- **Who does it:** rats, beetles, bone-walkers, shamblers, ghouls, bog-dead, spiders, niche lurkers, wights, bone heaps and risen looters. Not spirits, lords, the hands, wardens or anything set to guard a door, which have their own rules about the looter. The dead at rest stay at rest until a noise wakes them, and gangs are noisy. The cult's people are let alone, as they always were.
- **What a gang does:** members strike at what is beside them and go to what comes within five tiles. A crew on the march mostly halts and lets it come. A lone scavenger only strikes back. A gang in talk with the looter fights only what is beside it.
- **It is not the looter's doing.** A gang broken by the dead does not think worse of the looter, and has lines of its own for it.
- **Help is remembered.** Striking down what is beside a gang not yet dealt with makes a truce and adds 1 to the looter's name among gangs.
- **The log is the looter's.** Blows between others are shown on the map and heard, but their dice are not written down. Bad wounds, falls and a broken gang are, where they are seen.
- **No dice moved** except for morale and what a fallen digger carried.
- **Three diggers against three of the dead,** in 12 test fights, bone-walkers and ghouls by turns: 26 of 36 dead and 18 of 36 diggers fell.

### Hand to hand, 24 December 2026 (save version 79)

Petr: "Maybe we can do something about melee combat to make it more satisfying, besides improved animations and feedback", then, on the probe, "agreed with probe I would add some more detail into how weapons do damage and into how we track wounds with enemies. Also hostile monsters should attack npc adventurers too", and "also serious wound should only take one bandage."

The probe (100 fights a cell on main 04dc190) found one good button. A plain strike was as good as or better than Guard, an aimed blow or a shove against everything, because nothing a creature did called for any other answer.

- **Built:** heavy moves shown a turn ahead, wounds on the parts of a creature, a damage rule for each kind of weapon. `melee.rs`, `data/melee.ron`, `data/text/melee.ron`. Two more cases in the scripted run `combat`.
- **Heavy moves are the question, and what the looter already had is the answer.** Stepping off, Guard, Shove and a hard enough blow each stop some of them. No new key. One move at a time, however many creatures there are, and never without a turn of the looter's between the sign and the blow.
- **A move that does not land leaves the creature open:** Defence 6 at most for one turn of the looter's. That is the reward, so a fight is won faster by watching than by swinging.
- **Anyone can answer, not everyone can read.** Wits and Detection tell which move it is and mark its tiles. Without them the log says only that something is coming, and after two of a kind the looter knows it.
- **A part is maimed by one serious wound, one aimed wound or two of any kind.** Aimed blows had no effect on creatures before this. A weak part, known by Wisdom and Lore, is aimed at without the penalty.
- **Edges bleed, points find gaps, blunt weapons stagger.** A light weapon goes by Agility where that is the better, because Strength fed attack, parry and damage all at once. Damage stays with Strength. Willpower and Guts take some of the wound penalty off in a fight.
- **The log adds up each blow** in brackets, so that the kinds of weapon can be learnt from play.
- **A serious wound takes one bandage,** as a light one does. A failed dressing uses its bandage up.
- **Faults of the probe put right:** Initiative does something (how soon a creature moves once it has seen the looter), a kill on a pushed roll cleaves, and `tests/balance.rs` counts a graze as the Hit it is. Its thief and warrior are compared by the wounds a win costs them, since by the live rule a thief does kill a bone-walker about as fast.
- **What it comes to,** win rate and wounds taken, trading blows against answering (100 fights): warrior against a wight 38% and 96%, knight against two ghouls 79% and 97%, gravedigger against two bone-walkers 29% and 86%. The thief still loses to two ghouls either way (0% and 11%), and should not be fighting them.
- **No dice moved.** Where a blow lands and when a move comes are worked out from the moment, not rolled, so replays and other tests keep theirs.
- ~~Still owed: moves that belong to a weapon (direction C of the probe).~~ Done, see above.

### The village on the moor, 23 December 2026 (save version 78)

Petr: "make village, where there is another smith, small alehouse, farmers who go tend to fields."

- **Built:** Ashlode, on the hexagon of farmland the Spade Road runs through: nine buildings, six households, seven fields, a pond and a well. A smith, an alehouse and ten people, eight of whom can be talked with. Scripted run `village`.
- **On the map from the start.** The camp's bread and eggs come from there, so everybody in camp knows the way.
- **Its people are a timetable.** Where somebody is follows from the turn alone (`data/village.ron`): bed, milking, the strip, dinner, the strip again, the alehouse, home by the lanes. They are neither actors nor structures, so nothing about them is saved, no die is rolled for them and no fight can begin with them.
- **Its houses use the plans of the tent town.** A roof comes off when the looter walks in. A house with its roof on hides what is behind it.
- **The second smith is not a cheaper first one.** Edric Pask sells plain iron at 85 in 100, buys iron of any kind by the metal, mends wear up to sound and cuts scrap into spikes. Rare metals, silvering and grave goods stay with Hild and the buyers in camp. A test goes through every thing sold to see that none can be carried to camp at a profit.
- **The Full Bucket is cheap and tells of what lies on the moor.** A jug for the tables, once an evening, gives away one lone cairn or one of the four lone tombs while there are any left unknown.
- **Prices talked down last a day,** as nobody in the village keeps the camp's ledger.
- **It is safe ground.** No meetings, no digging, no wild animals inside the hedges. The hexagon round it is farmland like any other.
- **Old games get it too:** the houses are raised when the hexagon is next loaded, with whatever lay there moved to the green.
- **Weather and seasons do not change the village yet.** What the looter does in the barrows does, since save version 81 (above).

### Lone tombs and herbs, 23 December 2026 (save version 77)

Petr's first ask for the hexagon map had "some standalone tombs" and an adjacent forest "to gather some herbs" in it, and the go-ahead for all of it came on 23 December. The village and the wild animals are built beside this, each by itself.

- **Built:** `wayside.rs` with `data/wayside.ron` and `data/text/wayside.ron`; marks for the tombs, sprites for the plants, six items, four recipes, two encyclopedia pages. Scripted run `wayside`.
- **Four tombs with names, not a scatter of them.** The lone cairns already are the scatter. Each tomb has its own ground, stones, door, floor plan and tier, and one storied piece that belongs to it. They lie on other hexagons every game, so that finding one is always walking.
- **Found by looking or by asking.** A tomb is marked from the next hexagon, or from a height within three. The digger met on the way tells of one two times in five; `World::hear_of_tomb` is there for whoever else should.
- **Nobody else digs there.** No gangs, no restock and no walkers, as with the lone cairns: what is left half done is found as it was. The fourth is tier 4 with a barrow lord, so that the hills near camp are not a safe purse.
- **Herbs two ways.** On the ground a plant is seen and takes ten turns, on the map a hexagon takes two hours and one more chance of a meeting. Both strip the hexagon for the map for a week, so going down is for whoever wants all of it. The map of the hexagon draws its plants larger than life, or nobody would find one in a wood 480 paces wide.
- **What they make fills gaps:** a salve that closes a light wound in the field, a draught against dread that does not dull the wits, venom without a spider, torches without oil or cloth. Selling herbs pays for bread and no more.
- **An old save** has the tombs too. A hexagon that was walked before there were any, and has one, is made again.

### Wild animals in the woods, 23 December 2026 (save version 76)

Petr: "Add wild animals like deer, rabbits, fox, boar to the forest and adjacent tiles."

- **Built:** herds in every wooded hexagon and in every hexagon that borders on one, burial fields included. Deer, rabbits and foxes run, boar warn and then charge. Dead ones are cut up for meat and hides. Scripted run `wildlife`.
- **Tiles are read as the hexagons of the map.** A copse on the moor has no herds of its own unless a wooded hexagon lies beside it.
- **An animal is not a monster.** The three shy kinds stop no walk, no rest and no work, give no dread and carry no mark over their heads. They roll on random streams of their own, so a recorded game plays out as it did.
- **Coming close is the skill.** Each kind has a distance at which it takes notice. Moving slowly, cover and Stealth shorten it, a fight or a shout empties the wood. The herd runs together.
- **A boar gives a choice.** It stops and grunts first, and lets go of anyone who backs off. Come near or stand there too long and it charges, with its weight behind the first blow, and it gives up a long chase.
- **Foxes take rabbits,** so there is something to come upon that has nothing to do with the looter.
- **Hunting feeds, looting pays.** Two cuts of meat over a fire make two days' food. Raw meat keeps two days and may sicken. The whole of a stag brings less than one good ring, and the keeper and the outfitter are the only ones who buy it.
- **The woods fill again** in two days for a rabbit, six for a deer or fox and eight for a boar. What ran over the edge is back the next morning, and what was left lying is gone.

### New walls and floors below ground, 23 December 2026 (no save change)

Petr on the preview: "walls and floors are good, keep the outdoor tiles as they are".

- **Built:** the eight districts, the deep, the Wyrm's hall and the water in `godot/art/heroic/masonry`, drawn by `stonework.rs`. A wall has a coping, a face and a shadow at its foot, and its top is near black, so rooms read as cut into the rock. War gear, skulls, tablets and idols hang on some of the faces.
- **Doors, statues, stone coffins and chests** were still the first sprites and have been drawn new. Niches, frescos, pillars and the like keep their drawing in the colours of the stone.
- **Left as it is:** the moor, woods, camp and mounds (a dusk version was shown and turned down), and the crypts right under the mounds, which were drawn later than the maze.
- The old look stays behind "Art style".

### The camp and the creatures in the new style, 23 December 2026 (no save change)

Petr saw ten of them, asked "Refine these first", and chose "Yes, draw them all" for the second drawing.

- **Built:** 25 people of the camp and the world below and 24 creatures, each with two idle beats, a blow and a fall, in `godot/art/heroic/creatures`. The old sheets stay behind "Art style".
- **Left as they are:** the hired hands and Maelis, which are Petr's own redraws, the Wyrm, redrawn two days ago at its own size, and the Whisperers.
- **Still owed:** portraits that match.

### A map for every hexagon, part two: the burial fields, 23 December 2026 (save version 75)

- **Built:** a field of a region is laid in the middle of its hexagon, with the ground of the country map round it, in the outline of part one. Scripted run `surroundings`; `country_ground -- <folder> <seed> fields` draws the first twelve.
- **What is under the mounds is as it was.** Mounds, maze and lie are planned at the size they always had and then set into the larger level. A field made alone (`FieldParams::land` none), as in most tests, is unchanged to the tile.
- **The river of the map runs through a field** where it is drawn. The mounds keep four tiles off it, and a field with a river is never dealt the rings round one hill, which leave it no way through.
- **No rim of bog.** The field's own ground wanders into the country's: pines round a far field, crags round one in the mountains. Its trail south is trodden less and less.
- **In and out on foot:** over the edge from any hexagon beside it. Walking off is leaving, so the next field waits until the looter has been home, and `<` works on the open land round the mounds but not among them.
- **The surroundings are known on arrival, the mounds are not.** On the open land the pace and the meetings are the country's; the night checks of the barrows stay among the mounds.
- **A field dug before this keeps its old rectangle,** and the last half of the way to it is walked on the map. Unvisited fields of an old game get the new ground.
- **The camp has no hexagon of its own ground.** The way to it goes by the map from the edge.

### New figures and a new title page, 23 December 2026 (no save change)

Petr: "the inspiration is 1980s sword and sorcery movies and art of conan the barbarian illustrations, so I would like to tone it in sprite art to that direction". The figures went through three previews before "okay this is fine - make old art switchable in settings", the title page through two before "main title is good".

- **Built:** the ten looters with strikes, falls, gear, seats and camp beds, Radnar and the barrow lord, under `godot/art/heroic`; the title page with the witch king; "Art style" in the options.
- **New is the default, old stays whole.** The choice changes the picture at once and is a setting, not part of a save.
- **Figures are mirrored in the game** instead of drawn twice, which halves the sheets. The light then comes from the other side when a looter turns, as if they turned towards it.
- **Armour is cut to each looter.** One coat for ten bodies of different width would have hidden what tells them apart.
- **The torch plays on the title.** Petr picked the letters lit by fire and asked to "keep animated torch, lose the coins falling and add effect of reflecting the flame in titles text". The coins were drifting sparks and are gone.

### A map for every hexagon, part one: the open country, 23 December 2026 (save version 74)

Petr: "I would like to make for every hex a map, that, if not unique like barrows, will be generated through what it represents with rivers going through the map as shown on the map, same with forests and other small landmarks. occasional generated cairn of one or more will be present on some tiles inside location of hollowmoor, every new game different spots." Then: "to simulate properly we would have to make travel from center of one grid to another center of the grid take about 1 hour", and "we only are trying to 1 to 1 travel time on the country map and when focused". Two outlines were shown, and Petr chose the hexagon.

- **Built:** `ground.rs` and `wild.rs`, the painter's export in `data/country_ground.png` and `country_ways.ron`, sprites for trees, thorn, hedge, rock and ploughland, marks for lone cairns, encyclopedia text, scripted run `ground`.
- **Square tiles in the outline of a hexagon, 480 by 360.** A slanted step costs what a straight one does, so this shape, and not a regular hexagon, is 360 steps from the middle of every neighbour. That is an hour on open ground.
- **1 to 1.** The turns of `country.ron` went up to match (moor 25 minutes to an hour, the others with it), and a step on the ground costs its share of them. The fields stay where they are. The nearest is now two hours from camp, the near ring two to four hours, the middle seven to eight, the far 15 to 19.
- **One sheet of tiles for the whole country.** What grows where follows from the place and the seed, so a river leaves one map where it enters the next. Edges are crossed by a step. Loading between two hexagons is the only seam.
- **A hexagon is not a field.** It is kept in a file of its own beside the fields, and the field in hand stays in hand, so no quest, restock or rumour lands in a wood.
- **All of its ground is known from the start,** as from the map. Only creatures are hidden.
- **Lone cairns:** 14 to 18 hexagons of the moor hold one to three, never beside each other or on the road, never told of. Whoever has gone down a lone cairn goes home by the camp before the next field, as from a field.
- **Meetings** come once for each hexagon's worth of walking, at the odds of the map.
- **What the longer walk asks for:** a middle field is a trip with a night out. The simulated looter who went in on arrival met dusk and came home with next to nothing. With a camp made on the way it brings home 182 silver from 5.2 mounds a trip, against 193 from 5.2 before, and it dies less often over all trips (53 of 300, before 69). It carries no far field yet, as before.

### The country in hexagons, 23 December 2026 (save version 73)

Petr: the map round the camp "needs refreshment", then "what about making hexagon map of the surrounding area, with barrows map being each one hexagon. Player will travel on the hexagon map where random encounter can happen or can zoom in and look around?" Two mockups were made. The first was turned down for its look, the second approved, with "Build only the map and travel first".

- **Built:** `country.rs` with `data/country.ron` and `data/text/country.ron`, 26 by 12 hexagons with the camp and every field in one each; the screen (`region_ui.rs`, rewritten); the painters `tools/art/country.py` and `road_portraits.py`; encyclopedia page `the_country`; scripted run `country`.
- **A signpost opens the map** in camp and in a field. The looter walks one hexagon after another by the quickest way, and any key stops them.
- **How far a field is follows from the ground on the way,** not from its ring alone. The first field is 50 minutes from camp as before, the near ones 50 minutes to an hour and a half, the middle about three hours, the far seven to eight.
- **Encounters are rolled for each hexagon by its ground,** doubled after dark, from the same table as before. Each now waits for an answer. The first answer is the old roll with the old outcome, the others are new: pay, run, go back, throw a ration, go round, follow the light.
- **A field that is walked into is found for nothing.** The old diggers still sell the ways, which saves the search and says what lies there.
- **One field at a time.** Hands are hired for a trip, partners settle at the camp's post and the field left behind restocks from the looter's coming home, so the way from one field to the next leads by the camp.
- **Nothing in the pack works out there.** The looter has no place on a level, so eating, dressing wounds and light wait until they go in somewhere. A night in the open costs what a night's sleep does.
- **What was still owed is built:** the village, the lone tombs, gathering herbs, the stone circle and the ruin have entries of their own above.

### An editor for branches, 23 December 2026 (no save change)

Petr: "I need dialogue editor so I can review or edit dialogues or even modify branches." The Dialogue desk of 0.81 changed words and hid the links.

- **Built:** a Branches page in `tools/dialogue`: every conversation of `talk` in `leads.ron` as a map, with new, linked, moved and cut branches, conditions, checks, regard, journal pages and deeds in plain words, undo, and a trial that plays the talk by the same conditions. Save writes into the opened folder.
- **It stays outside the game.** It is a page opened from the checkout, with no server and no install, because it edits source files that a player does not have.
- **It refuses what `talk::validate` refuses.** Saving is shut until the file would load. Limits that only the tests hold are warnings.
- **A line keeps its id once saved,** since saves know it by a hash of it. The ids the rules look up cannot be deleted. `test.js` compares both lists with the Rust source.
- **A debug game reads `leads.ron` from the checkout** at the start, as it does `meetings.ron`, so a change needs no build.
- **Owed:** the other files (first meetings, camp lines, errands) have a fixed course in Rust, so there only the words can be changed.

### Fields that lie differently, 23 December 2026 (no save change)

Petr: "Layout of cairns map should look more diverse and detailed." Every field was the same rings round one hill on plain grass.

- **Built:** ten lies of the land (`lie.rs`, `data/fields/lies.ron`): rings, ridge, plots of the kins, a walk of the dead, mere, stream, horseshoe, winding way, two hills, ranks. `moorland.rs` paints streams, meres, mire, roads with causeways, six kinds of cover, groves and stones. New sheet `surface/ground.png`; the travel map and minimap show it all.
- **A region deals every lie before one comes again,** from its seed. Fields already walked keep their ground. Fields of an old save that nobody has been to are made the new way.
- **A field made alone keeps the rings,** so that tests and scripted runs bound to a seed kept their crypts. `gen_seeds` and `economy` go through all ten lies.
- **The cairn scatter grew from 240 by 160 to 288 by 192** with the same count of mounds. At the old size the mounds filled the moor and every shape looked the same.
- **Shallow water is waded, deep water and mire are not.** Every mouth can be walked to: a cut-off one gets stepping ground, and ground nobody can reach becomes mire.
- **Cover is for the eye only.** It changes no sight, noise or pace.
- **The map of the country tells the lie** of a field nobody has walked.
- **Still owed:** nothing asked for. Cover that muffles or hides would be a natural next step.

### The Wyrm's hall is the Coil, 23 December 2026 (no save change)

Petr was shown today's hall and three others and picked the Coil. The hall is one passage five wide that winds one and a half times round to the Wyrm in the middle.

- **Built:** the map in `data/tombs/last_tomb.ron` (45 by 53) and its empty twin `common_socket_final`. Only that stamp may be over 44 on a side (up to 60). The deep is 137 wide so that it fits.
- **The marked pillars stop gaps between the turns.** Each one broken opens a short way through, for the looter and for what is after them. The other pillars of the chamber are plain rock.
- **The Wyrm sleeps** (`State::Dormant`) until the looter is within `wakes_within` tiles with nothing in between, a loud noise reaches it, or harm is done to it or in its hall (`rouse_the_wyrm`). It used to wake the moment the looter came through the door, which in the Coil would be 130 steps away. Only a looter who walks up to it unprovoked is asked to play at riddles.
- **It is heard first:** four lines at 110, 75, 40 and 18 steps, each once and never a farther one after a nearer. What was told is kept in `Depths.visited` above any zone number (`HEARD_TOLD`, `ROOF_TOLD`), so no save changed.
- **Hunters in the hall do not give up on the way.** Thirty turns out of sight ends a hunt everywhere else. In the Coil a hunter first goes to where it last knew the looter to be (`still_coming`).
- **Walls count now** for her binding, for speaking to her, and for a search for the anchors. All three went by distance alone, which did not matter in an open cavern.
- **Its wings** put out flames within `wing_reach` (16) of it, not in the whole hall.
- **The roof takes 40 turns, not 25.** From the two far pillars of the old hall a walk to the door was death, and nothing said so. A test walks out from each pillar broken last. Before the last one is struck the looter is told the turns, the steps to the door and whether they would make it. The first time nothing is struck yet, because walking into a pillar with a pickaxe is enough to start on it. The top line counts the turns down.
- **The old shaft is choked with earth** (`Dressing::OldShaft`). It took a rope and then refused every climb. A shaft at the bottom of a deep that was cut before this takes no rope and says why.
- **The hoard:** `Dressing::Hoard` round the Wyrm, fused into one crust, and three chests of royal goods.
- **The Wyrm is drawn three tiles large** on the one tile it stands on, and has a sheet of its own for sleep. Both were redrawn at 96 pixels after Petr saw a preview (`tools/art/wyrm_sheet.py`): pale hide shrunk on bone, with the crown and the horns of its portrait. `Art::wyrm` draws it a tile at a time, so what stands over a tile out of sight is a dark shape.
- **A region whose deep is already dug keeps its cavern,** with its own words (`"open"` under `last_tomb` in `tombs.ron`, chosen by `hall_winds`). The new rules hold there too.

### Dialogue by personality: longer conversations, 22 December 2026 (no save change)

- **Built:** Varashi, Vergevil and the old diggers rewritten in `data/text/leads.ron` as branching talk, and a new block for the woman in the red tent that is not about work. The two sample conversations Petr approved, the gristle for the fire and the king with a cold, are both in the game.
- **People remember.** An insult at the brazier closes that subject for good, a kindness keeps a seat there. What Vergevil says about the ring can be passed on to Varashi, and both of them have something to say about it later. Varashi tells what her name means only from a regard of 6.
- **Ysveth's tone follows her regard,** which Petr asked for: cold below 3, civil, playful from 6, and from 8 she flirts. Errands done and checked replies that come off raise it by 1, a fumbled reply lowers it by 1, and a letter shown to the Sealkeepers while an errand is open lowers it by 2. It was only moved by talk before. The numbers are in `data/leads.ron` under `buyer`.
- **Her tell is strict:** "my sister" when she is lying, "Maelis" when she is not. One conversation lets the looter catch it.
- **The veil and Maelis are nodes now.** `Topic::Identity` is gone. Pressing her about what else she made up shuts the subject of Maelis until the looter has been away.
- **A check in this talk shows its dice on the page,** as it does in the red tent, and the page says whether it went into the journal. A change of regard is said in the log.
- **Vergevil's curse** speaks as a courteous wife in the middle of his own sentences. An Empathy check notices that she never disagrees, which points at who is doing the remembering.

### Dialogue by personality: people without a fixed name, 22 December 2026 (no save change)

- **Built:** `temperament.rs` and `data/text/temperaments.ron`. Burglars in camp and on the moor have one of three temperaments for their class. Hired hands, crew leaders, cultists, scavengers and the hand on the bench have one of four.
- **Nothing is stored.** The temperament is a hash of the name and the region's seed, so a person never changes and no save changes. The order of the entries in the file is therefore part of the rules, and so is the hash.
- **A burglar who signs on keeps their manner underground.** Their class is found again from the route they were hired on. `company_voices` takes everyone's words before the street is cleared on the way home.
- **Crew leaders:** the mood still decides what they want, the temperament how they say it. The lines are laid over `parley.ron` and `cult.ron`, which keep everything a leader does not say. A list left out of a temperament keeps the shared one.
- **First meetings** of passers-by and crews use `{greet}` and `{named}` in `meetings.ron`.
- **Varashi has her own words as a hired hand,** under `fighter`.
- **Not built:** temperament has no effect on the rules (a gloomy hand running sooner, a proud knight refusing to haggle). It is a suggestion in the doc.

### Dialogue by personality: everyone in camp, 22 December 2026 (no save change)

Petr asked for all dialogue to be reviewed and based on personalities, at the level of Planescape: Torment and Baldur's Gate, and without clichés. The cast, their voices and two sample conversations are in a Claude Doc: <https://claude.ai/artifact/UeGfPGQ4QgsMjwU9THZFxN>. Read it before writing or changing any spoken line.

- **Built:** about 200 new lines for the named people of the camp, in `varashi.ron`, `tutorial.ron`, `story.ron`, `threads.ron`, `keepers.ron`, `meetings.ron`, `conversations.ron` and `camp.ron`. No rule, id or slot changed. Lines that already fitted were kept.
- **The hiring post has a clerk now, Tobin Crake.** The bench of people looking for work no longer shares his portrait: it shows the plain wanderer.
- **The old diggers are three voices in every line:** Three-Finger, who keeps the money, Long Wat, who never reaches the goat, and the Mole, who speaks last in four words or fewer.
- **The first idle line** of each trader is also what they say when the looter asks something else, so it has to work as an answer.
- **The test for a cliché:** a line or gesture that could stand in another game goes. Each line needs a detail only that person would have.
- **Ysveth's tell:** she says "my sister" when she is lying and "[princess_short]" when she means it. Keep to it in new lines.
- **Radnar reasons aloud** from what he sees to what it means, and asks one more question so that you stay. He never says he is lonely, and he hides what he is.
- **One guard is dead, one is alive.** Only the bodyguard inside the pavilion has no pulse. The sentry outside is a living lad.
- **"Dear" belongs to the figurine collector.** Nobody else says it.
- **Her letters and the last hall** (`lore.ron`, `depths.ron`) follow the same tell. The letters may hint that she knew more than she says, but nothing states what she did until the gate plotline, and speaking against her in the hall sends her away without ending her bid.
- **Still owed:** branching conversations with conditions and memory, and Vergevil's lines in `leads.ron`.

### Right-click menus for usable things, 22 December 2026 (no save change)

Petr asked that things such as beer mugs and rations answer a right click with a context window. Rations, water and beer already had their effects, but only the B list and the belt keys reached them.

- **Built:** `menu.rs` puts together the lines for a thing (`item_menu`) and for a tile (`uses_at`). `context_ui.rs` is the window, in place of Godot's popup: numbered lines, mouse or keys, and a note on what the chosen line does. It opens over anything in the pack, on the belt and hands in the corner, on things lying about, on pools and the well, and on the looter's own tile.
- **A barred use stays on the menu with its reason**, so a looter who has eaten today reads why the ration waits, instead of wondering whether it can be eaten at all.
- **Food and drink are taken where they lie.** `UseItem` accepts a ration, skin, mug, draught, antidote or flask within reach on the ground or in an open container. Everything else must still be carried. Taking a drink off a tomb's own table disturbs its owner as picking it up does. The map's menu offers what is on a table only once the looter has looked it over, so it gives nothing away and skips no trap.
- **The skin under the pointer is the one used**, then the fullest of the others.
- **Double-click moves things now.** Right-click used to transfer between the pack and open storage. That gesture went to the menu, so double-click has it, beside Enter. Space opens the menu from the keyboard, because X already lists what is in reach.
- **Work and walking wait while the window is open**, so its lines cannot go out of date.
- **Looking closely** at a thing now prints its description, which only the encyclopedia showed before.
- **Owed:** pouring from one vessel into another, which waits on the design of the elven blood errand. `about` in `menu.rs` says where it goes.

### The crowned lich at launch, 21 December 2026 (save version 56)

Petr chose the crowned skull from six desktop icons. Its crown and bright eyes follow the dead king on the title screen. The native boot card and the first frame of the animation share one drawing so the game can take over without a jump. The blue face becomes the [lich](play/lich.png) and goes dark from the hem upwards, leaving the eyes last. The five-second animation runs once at launch. A key or click skips it to the king's audience. The movie waits for the animation to end so the horn and picture start together. Replaying a film from the menu goes straight to the film.

The Windows executable embeds the icon and the Linux zip includes a PNG for desktop launchers. Exported games start fullscreen unless the player saved a display preference. The editor keeps its window. Resize callbacks run after settings are applied so they can safely refit the menu. The version under the title includes the short Git revision to identify bug reports, with the version alone for builds without Git metadata. No rules or saves changed. No follow-up is owed for this part.

### Keeping the treasure, 21 December 2026 (save version 57)

The signpost is the decision to keep the unsold haul. A partner can ask for payment here without interrupting sales at the stalls. Returning to market costs nothing. Changing fields or retiring cannot bypass settlement. The percentage applies to each partner's share of the finds they helped bring back. Use the fence's base percentage on visible item values, with one rounding down to tenths on the total. This avoids revealing unidentified stones and lets the looter see a stable price without haggling first.

Grave goods, gems, jewellery and notable finds count. Coins have their own reckoning. Letters, testaments, errand items, promised objects and everyday kit are exempt. Follow units of mixed stacks through splits and transfers. Count the party's load before porters unload, so a bag left in the field is exempt and a chest in camp cannot conceal a find. Sales clear the item. Settling at the signpost exempts the covered units from that partner's cut of a later sale on the same visit.

A carried piece or stack worth enough can cover a share after confirmation, without change. A piece handed over still counts in the other partners' appraisal. A short purse can take a debt and the existing rules for bluffing and refusal apply. Version 57 adds the claims after the camp guests. Older saves start empty because previous item ownership cannot be reconstructed. The appeal of payment in kind still needs player feedback.

### Radnar and Varashi, 21 December 2026 (save version 56)

[Radnar the Redhair](play/radnar.png) meets the first looter in camp. Accepting costs 10 silver once. Declining, including with Esc, costs nothing. He stays near the looter through the first trip and yields to actors, objects and narrow passages so a new player can always walk or fight. He takes no share or company slot. He speaks about the moor and the trade. A separate panel shows the controls with the player’s bindings. Movement, interaction and the purpose of the trip come first. Later pages open once, when the looter reaches the place or meets the danger. Click him or use F4 to review them in the order they came. After returning to camp the lessons remain on F4.

[Varashi](play/varashi.png) can teach Melee at the post or join the party. She lives here, so she is available before the post recruits other men-at-arms. The ordinary wage, shares, company limits, orders and risks apply. Remembering her place on the roll keeps a returning fighter’s experience and prevents a second hire. Training shares the alehouse’s point cost, field discount and limit of one skill per visit so the two teachers cannot double an increase.

The camp roofs use a straight overhead view. Ridges, sewn cloth, pegs and rolled hems follow the existing footprints so the movement rules and doors stay put. The shading uses the same noise as the moor. The board, wagon and tent furnishings also have new art.

Save 56 carries the guide’s progress and the fighter’s roll index after the silver ledger. Older saves and replays begin without an invitation or a hired trainer, preserving ongoing expeditions. First-time players still need to judge the pace of the lessons and whether to spend a third of their starting silver.

### Dividing the silver, 21 December 2026 (save version 55)

Each burglar on shares keeps a separate count of the coin the party picked up while that burglar was out. All denominations count at their silver value. Moving a stack between bags, dropping it or splitting it cannot earn a second share. Spending it cannot cancel an existing claim. A tally follows a partner between fields while the marks on individual stacks stay with the field. The percentage rounds down once on the partner's total, so small handfuls still add up. Sale percentages are unchanged.

Returning partners speak in hiring order. Pay the promised amount from the purse and bank, or put it on the hiring post's books if short. A false count offers half rounded up, with one Hard Bargain roll. A caught lie costs one point of reputation with looters and leaves the full amount due. Refusal costs the same reputation once per dispute, records the debt and applies the post's existing three-expedition hiring ban. The post takes payment as usual. Saving after the reply preserves the outcome. Old worlds and replays start with an empty ledger because earlier pickups cannot be reconstructed. Playtesting is still needed on the cost of a failed bluff.

### A share of the loot, 21 December 2026 (save version 54)

Passing burglars and peaceful crews accept either a wage or a share for one expedition. Neutral burglars ask for 20%, friends for 15%. One Bargain roll covers both quotes so changing payment methods cannot buy a reroll. Winning reduces the percentage by five points or the wage by a quarter. A failed roll leaves both original offers open. A share requires no money and incurs no overnight charge.

The existing rule for a man-at-arms determines when to split the loot. Partners who make it home earn a cut of each sale to the fence, collector or goldsmith during that visit. The next departure ends the claim. This lets a looter keep a find without having to buy out a partner. Each cut uses the gross price and rounds down to tenths of silver per item. The counter shows total shares and what the looter keeps, including lower bids on repeated goods. Buyers divide the proceeds before handing over coins so a full pack cannot short a partner.

Version 54 appends a table of agreed percentages after the Whisperer record introduced in version 53. It travels with the hands and starts empty for older saves and replays. The new dialogue offers follow the existing replay variants. Player feedback is still needed on the relative appeal of shares and wages.

### Trading and hiring on the road, 21 December 2026 (save version 52)

Neutral and friendly passers and looter crews at truce or better offer the same three choices. Each has one torch, bandage and ration to spare and will buy one packed lot up to 15 silver. Limited stock, lower bids than asking prices and payment out of the purse keep the outfitter and fence useful. Each walker has a name and account for the visit. The account follows the camp between fields. Each crew keeps its own account in its field. Reading prices is free. Completing a deal underground takes two turns and makes the usual noise of talk.

In a rumour swap the looter shares their latest local word or the outfitter's price for a torch. That gives a new looter something useful to offer. The return goes through the field's rumour and map rules, once per partner. Friends pass on a digger's word and give better prices. Asking about a crew's destination is still separate.

An expedition costs a day's wage up front with normal overnight charges and the usual party limit. Bargain once at Hard, or Standard for a friend, for a quarter off. Losing the roll leaves the asking price available. A passer joins in a job suited to their background. A crew leader joins as a digger and another member leads any remaining crew. The same actor follows orders and leaves on the return to camp. These hires have no claim on the hiring post or permanent place on its roll.

Version 52 appends the accounts to each world and a new action to replays. Older worlds start with empty accounts. The effect of roadside prices and wages on the early game still needs player feedback.

### Conversations across camp and in the barrows, 21 December 2026 (save version 51)

All twelve trader roles use the bottom window. Outside the red tent the first reply opens the customary counter or service list, so regular business takes a single key. The greeting still sets the price once per visit. Each trader has a personal question and one checked reply. A successful or failed answer goes into the journal without changing prices. The red tent keeps its own question order and rewards. Retired looters, hired hands on the bench and seated visitors also speak.

Passing burglars still yield the road. Talk to one in reach or wait for one to call out. The seed, visit and clock choose at most one opportunity per 24 turns, with a quiet half interval to separate meetings. A call requires a visible neighbour and stops automatic travel. This keeps the combat dice independent of how often the player opens a conversation. Friendly passers share advice.

Living looter crews can start the same dialogue or answer a hail. Their existing parley decides the offers, timing, tolls, news, hostility and passage. The cult, scavengers and the dead keep their own menus. The new action and target append to the replay enums. No world fields change. Further encounters will need their own words.

### Conversations in the red tent, 21 December 2026 (save version 50)

The [bottom window](play/dialogue.png) leaves both speakers on the map above the replies. Its width leaves room for longer questions. Conversation pages carry the speaker, portrait, words and numbered choices. Ysveth is the first speaker. Her name, portrait and personal question change when she unveils. Errands still use the same deals and the business reply leads to her full list, including testaments, letters and the blood rite.

The looter can stand firm with Willpower, read or flatter her with Empathy, or negotiate with Bargain. Guts supplies the skill for standing firm. All four replies use the usual Willpower checks with wounds and other modifiers. Success opens another question. Bargaining earns a single torch on success to keep the prices of her errands fixed. Either answer becomes a journal entry, so the same question cannot be rolled again. Conversation costs no turns. Handovers keep their usual cost.

Version 50 appends a reply action to replays. Older saves have no entries for these exchanges and need no byte changes. Further camp speakers and any conversations under the barrows still need their own pages.

### The alehouse market and the sisters’ portraits, 21 December 2026 (save version 49)

- Oda Venn collects grave figures, masks and vessels. Silas Marr buys ornaments and stones. Each takes what the other fears. Their warnings express personal beliefs and never disclose an actual curse. Green edges mark bids and red edges mark the superstitious refusals. The fence remains available.
- Both start at 75 percent, adjusted by the visit's Bargain roll to 70–90 percent. A bid uses the visible value, rounded up to whole silver so the cheapest finds still have a market. The normal hired share applies. Buying back one's own goods reverses the specialist's standing and town credit. Neither stall adds to the fence's supply.
- Ten other burglars walk and pause on authored circuits. The turn clock keeps them in place after loading and they make way for the player. They do not consume combat turns, roll dice or change a gang's standing. Right-clicking identifies a passer-by.
- The new traders are appended to the saved enum. The migration replaces crates and a barrel opposite the alehouse, so the two new pitches leave structure IDs and walkable squares alone. The released save test checks both buyers.
- Maelis's portrait follows the state of her chains and eyes. Ysveth's veil stays up through the early errands. A portrait appears when standing beside a visible sister or pointing at her, and during the buyer's conversation. The faces use their own 96-pixel drawings. The visual pass awaits review.

### The sisters in the last tomb, 21 December 2026 (save version 48)

- Standing Ysveth lifts the veil away from her waist. Her bent elbow and the space between her casting arm and hip keep the outline clear when the figure is one tile tall.
- At 64 pixels, grouping the fingers and leaving a gap by the thumb makes each gesture easier to read. In the tent Ysveth holds one finger to her lips and rests the other hand on her knee. In the tomb she cups a floating drop of blood. Maelis lets her hand hang while she sleeps and turns it palm up when she wakes.
- Maelis wears the same pointed gold setting in a smaller crown, with a turquoise stone and ivory silk to distinguish the sisters. The irons disappear when the chains come off. Her eyes open only if she wakes. The two events can differ when the doom clock runs out, so the renderer reads both saved flags. The game and its shadows share the choice. The rescued ending uses the free figure if there is no ending picture.
- The sprite test covers all three states. No rules or save fields changed. The art awaits player review.

### The Red Princess, 21 December 2026 (save version 48)

- The seated buyer and the sorceress in the last tomb share a sidelong glance, red silk and wrist threads. Only the candle flames move in camp, as the buyer's description says. Her face and sunburst diadem appear when the existing `buyer_unveils` beat changes her name and description. The story run takes a picture on each side of the reveal.
- The last tomb keeps the four standard poses. The floating drop and two spectral arms make her casting gesture visible at tile size. The arms appear only during the strike so that her idle silhouette stays clear. The changes are visual and use no rolls or new save fields.
- The bestiary check had stopped at the risen looter before comparing the artwork. It now verifies the player sheets the renderer tints for that creature, as well as both buyers and the other creature strips. Nothing further is owed for this pass.

### Gates and first-level crypts, 21 December 2026 (save version 48)

- A mound's recorded size selects the hill, gate and first-level tiles. Its zone ties the stair to the same building on both levels. The gate hints at the usual chamber count without giving away extra passages. The six threshold frames still show whether the entrance is clear, blocked or disturbed.
- The Root Cairn uses dry stone, roots, packed clay, a slab grave and fired pots. The Shield Hall uses slate, red standards and iron. The Sun Vault uses green stone and bronze. These are art directions for the existing three sizes. The status line names the size in the field data. Rank changes the floor design independently, and condition adds sherds, roots or rubble.
- The octagon follows the original nine-cell plan. Other rooms use loose tiles. Only remembered cells are painted and neighbouring tiles see an undiscovered door as solid wall. The original long hall pictures and deeper district sets remain in use. All new art is reproducible with fixed local seeds.
- The chambers script visits both sides of each size of entrance and finds all three eight-sided rooms in a generated field. The first landing may be a passage, so the script checks the room independently. The renderer test checks the match at every entrance in that field. No changes to generation, movement, loot or saves. Still owed is player feedback on how reliably the three approaches communicate scale at a distance.

### Pack and barrow field, 21 December 2026 (save version 48)

- The pack now shows worn gear, free cells, weight and item details. Tab works in both directions and follows the selected item across ground pages. Clicks pin an item for the buttons. Right-click or Enter transfers it between the bag and open storage, and readies or stows gear when travelling. This keeps quick transfer separate from dropping. A right-click during a drag still rotates the item.
- F3 sends `Action::TidyBag`. It costs the same as rearranging the bag by hand. A stable ordering puts large items first, preserves orientation and split stacks, and commits only a complete layout. The original grid stays intact if first fit loses to hand packing. Drop previews use the core's storage and stack rules.
- Original pixel paintings give the three sizes of mound two silhouettes each. Turf, stone rings, landmarks and the approach are drawn across cells, with the six entrance states anchored to the playable square. Position selects art and tint to keep generation and play streams unchanged. The travel map uses the same paintings on explored ground at close zoom and entrance symbols that differ in shape. The overview and minimap use height shading.
- The pack scenario and the loot and field checks exercise the new controls and views. Successful scenarios now free the game and allow the mixer to release short sounds and music before exit, following the music check. The tomb test normalises Windows line endings and checks that its malformed fixture actually differs from the original.
- No world fields, collision, economy or save format changed. Still owed are player feedback on keyboard and mouse handling and the existing balance work.

### 14h the last sweep for placeholders, 21 December (PR 109, no save change)

- **Built:**
  - *Every kind drawn from a sprite.* New sprites for the ceiling prop (standing and leaning), the stone slab (down and lifted) and the phylactery (whole and broken), from `tools/art/structures_extra.py`; the carving, the turned statue and the mosaic use their own sheets; `Art::structure` names every `StructureKind`, with no catch-all. Test `art::every_kind_has_a_picture` (dungeon_godot): every sheet named in `art.rs`, `game.rs` and `puzzle.rs` exists, every `ItemKind` and gem has an item picture, every creature row (and the hirelings, the princess, the sorceress and the Sealkeepers) has a sheet, and every background has its four player sheets.
  - *Petr's chamber pieces (PR 40) placed.* The floorless octagon and hall are `ChamberArt::OctagonOpen` and `HallOpen` (appended; `floorless()`): their stone is drawn on black and their floor cells are laid over the field's own ground. Half the eight-sided tombs with a passage are drawn from the floorless octagon (`ChamberArt::as_cut`, by where the tomb lies), and three 9 by 5 maze stamps carry `art_hall_open` (`king_masons_mark_room`, `king_deep_stair`, `war_sally_stair`). In the barrows (never the maze districts, which have their own sets), a pillar is one of the nine upright stones, a wall that ends in the open is capped with one of the twelve wall ends, and a straight wall with open ground below shows its run of facing stones (`Art::dress_wall`, `Game::walls_around`). The chambers smoke now stands in all five pictures, on seed 2.
  - *Every recorded sound plays.* 27 of the 92 sounds in `sounds.json` were never played. New `Sound` variants (appended): spider skitter, beetle click, ghoul snarl, shade moan, wraith shriek, warden step and wake, mold puff (creatures' steps and calls, and burning mold), and cues nothing in the field hears (`noise::cue`): rite cast and failed, blood price, black fire, ward, unseal (the rite, and a keepers' seal broken), coins (coins and small metal goods taken), metal dropped, a notable find (gems, gem jewellery, masks, figurines). The front end plays a splash for steps in water, a shield block or a ring on mail when a blow aimed at the looter misses or lands, chalk on a mark, a page for the journal, the encyclopedia, a testament or a carving read, a click for the menu and Options, a sting as dread passes half and three quarters of Nerve, the dread bed under the earth from half, the heartbeat from three quarters (`Audio::set_fear`), and the cultists' chant from the nearest one in sight (`Audio::set_chant`). Test `audio::every_sound_is_heard`.
  - *A bed for every maze district.* Eight new 64-second loops from `tools/audio/build_audio.py` (`amb_maze_<theme>`, one per file of `data/districts`): bones shifting in the ossuary, running water in the drowned halls, a far bronze note on the kings' row, a pick far off in the old diggings, iron and a drum in the warriors' rest, draughts and keys in the keepers' quarters, a hum in the kin vaults, a chant at the edge of hearing in the shrine. `Audio::set_district`; the maze's own bed stays for the stretches between districts. The test above fails if a district has no bed.
  - *Text.* A trader with nothing on the list says one of their idle lines (`World::idle_line`, now `&self` and the same all day) instead of "Nothing to be done here today". No placeholder or debug line was found in the log or the data.
  - *README for players:* what the game is, where to download it, the first steps, a trip to the barrows with six current screenshots (`docs/play/*.webp`), the default keys, building from source. The milestone-by-milestone account moved to `docs/HISTORY.md`.
  - *Release workflow fixes* from its first trial runs: the export folders are made first, the release library stands in for the debug one the editor loads, and the exported build is given whole paths (an exported game reads a bare path from its own folder).
- **Decisions:**
  - *Which octagons lose their floor* goes by the corner the tomb was cut at, so no roll is spent and every map is as before.
  - *The ossuary's warden's tomb keeps its drawn tiles:* its niche walls stand inside the hall's floor, so it does not fit the hall picture.
  - *Cues are not noise.* A rite's drone or a coin's chink is for the player's ears; nothing in the field hears more than it did.
- **Still owed:** nothing in 14h. Milestone 14 is done; next is the v0.8 release.

### 14g release builds, 21 December (PR 108, no save change)

- **Built:** `godot/export_presets.cfg` (Windows Desktop and Linux, x86_64, the pack beside the program, no resource editing of the .exe; the chamber sketches and font licence texts are left out of the pack). `.github/workflows/release.yml`: on a `v*` tag, or by hand, it builds `dungeon_godot.dll` on `windows-latest` and the Linux library on `ubuntu-latest`, downloads Godot 4.8 and only the two release templates, exports both builds from Linux, plays the opening scenario on the Linux build under xvfb, zips each build with `LICENSE.txt`, `tools/release/PLAYING.txt` and the fonts' OFL texts, starts the Windows build headless on `windows-latest` to see that its library loads, and only then (on a tag) publishes the release with `tools/release/notes/<tag>.md` as its notes. By hand it keeps the zips as the run's artifacts and publishes nothing. The workspace version is 0.8.0 and the menu shows "Version 0.8" under the title (`dungeon_godot::version()`); `config/version` in `project.godot` is 0.8. An exported build cannot be told which scene to start, so `Game::hands_over_to_the_runner` sends a main-scene game started with `-- --scenario=NAME` to `res://tests/smoke.tscn`: every smoke scenario can be played on a shipped build.
- **Decisions:**
  - *Export from Linux only.* Godot exports Windows builds from Linux; only the Rust library needs a Windows machine. One Godot download, one export step.
  - *Release templates only:* the 1.3 GB template archive is opened for two files.
  - *To release:* write `tools/release/notes/vX.md`, keep the save (`RELEASE=vX cargo test -p dungeon_core --test saves write_the_release_save -- --ignored`, then add it to `RELEASES`), push the tag `vX`.
- **Still owed:** nothing in 14g.

### 14f a whole campaign, and saves that last, 21 December (PR 107, no save change)

- **Built:** `rust/dungeon_core/src/campaign.rs`, a greedy looter in the core (`campaign::play(seed, background, trips) -> Campaign`, a `Trip` per expedition with field, ring, tier, haul, costs, points, mounds, burials, whether it came home and why it ended). It outfits at camp (heals, rearms, a mace once it has 100 silver, a pickaxe, four torches, rations, bandages, water), walks out by the signpost, opens the nearest mound it can by crow's flight, goes through the burials in reach of the way in, fights what stands beside it, and turns back when hurt, wounded three times, overloaded, unarmed, out of light, in the evening or in sight of a barrow lord it has no bane for. At camp it sells what it found, keeps 100 silver back, drinks half the rest and spends the points. It moves to a new field when its field is bare or the last three hauls are under half the best three (or after 12 expeditions), buying the way from the old diggers. `tests/campaign.rs`: `a_greedy_looter_goes_out_and_comes_back` (debug), `campaigns_hold_to_the_first_row_of_the_table` (release only, in CI: six seeds, a warrior and a knight each, 25 expeditions; about a minute), and the ignored `many_campaigns_told` / `one_campaign_told` for tuning (`SEEDS`, `SEED`, `TRIPS`, `BACKGROUND`, `CAMPAIGN_TRACE=1|2`). `tests/saves.rs` with the kept save `tests/saves/v0.8/world.sav` (version 48): `every_released_save_loads_and_plays_on`, and the ignored `write_the_release_save` that writes a new release's save once and refuses to overwrite.
- **Rules the campaign showed were missing (fixed):**
  - *Fighting from a pit.* Walking toward something that stands at the edge of a pit strikes at it from below (`-2 striking up from a pit`), and the looter in a pit defends at `-2 down a pit`. Before, a looter in a pit could neither climb past it nor strike it, and a shambler at the edge held and crushed them for ever.
  - *A gang at peace stands aside.* Walking into one of a gang at truce or friendly opens the words as before; "Go your way" now has the one walked into change places with the looter ("They stand aside to let you by"). Before, a friendly gang in a one-wide passage shut the looter in for good. Lines `stand_aside` in `data/text/parley.ron` and `cult.ron`; `World.hailed` (not saved).
  - *No more than the tier of guards in one chamber* (`field::populate`): the near-ring cairns held whole nests of restless dead. The random stream is drawn as before, so maps are unchanged.
  - *Causes of death read right:* every `last_harm` is a small-lettered noun phrase that follows "struck down by" ("the strain of heavy work", not "Wrenched something...").
- **Measured** (release, 8 seeds, warrior and knight, 40 expeditions each, 640 expeditions): no looter stranded; near ring median haul 153 silver (the table's first row: 150 to 400) at a median 52 silver of running costs (table: 60), 4.5 mounds and 42 silver a mound; middle ring median haul 132; 120 deaths (19%), 59 of them to barrow lords. The greedy looter never enters the maze, so the rows past the first are held by the district bands of `tests/economy.rs` (a tier 2 district is worth 1,500 to 3,000), not by this test.
- **Decisions:**
  - *The campaign test holds the first row only*, with deaths under a quarter of expeditions and every campaign leaving its first field. It is a greedy looter that never runs: what it measures is the floor of the economy, not a careful player's.
  - *Barrow lords are left as they are.* A lord is a fourth-tier creature seated in great barrows from the second tier, with a bane written somewhere in its field. Half the greedy looter's deaths are lords, but a looter who reads the field, or leaves the lord be, lives; making them weaker would take away the reason to look for the bane. Recorded here so a later balance pass can revisit it with players' numbers.
  - *Saves that last:* the migration chain in `save.rs` already brought every version forward; from version 48 on, a step may not refuse. A save of each release is kept in the repository and loaded by a test; it is written once, on that release's code.
- **Still owed:** nothing in 14f.

### 14e a first expedition that teaches by doing, 21 December (PR 106, save 48)

- **Built:** `rust/dungeon_core/src/hints.rs` and `data/text/hints.ron`. A new region lays six of the old diggers' chalked boards (`StructureKind::DiggersTip(n)`, appended after `Chains`; sprite `godot/art/structures/diggers_tip.png` from `tools/art/structures_extra.py`) beside the walk from the trailhead to a mound mouth in the first field (`World::lay_tips`, called from `new_region_game`). Standing beside a board puts its tip in the log once; examining it reads it again. Seven first times (`hints::First`: dark, sealed mound, fight, heavy load, trap found, wound, night out) each say one line the first time they happen (`World::hints_settle`, last of the settle chain in `perform`, only in a region game). What has been said is `World.hints` (`Hints { shown: u32 }`, bits 0-5 the boards, 6 on the first times; last World field, save 48, older worlds load with nothing said; the region `Traveller` carries it). `Event::Hint(text)`; the front end logs it in chalk yellow (`e8d48a`) only when the Hints option is on, and `{X}`-style key names in any log line become the keys the player bound. A Quick start button on the creation screen picks one of the eight backgrounds and a name and begins. Hook `game.hints_line(""|out|board N|read N)`; smoke `hints` (set b, 55 runs; shots h1-h4).
- **Decisions:**
  - *Where the boards stand:* along the shortest walk to the nearest mound at least 24 steps from the trailhead (the farthest one if none is that far), so that they stand at least three cells apart and one is read at a time. They are not in the way.
  - *Hints are kept in the world, not in the settings:* a tip once shown stays shown for every looter of that world, so an heir is not told again; a new world tells again.
  - *Hints off* silences both the boards' and the first-time lines but they are still marked shown, so turning hints back on later does not bring a burst of old advice.
  - *Quick start* never picks the blank slate, and a forgiving world stays as the button was set.
- **Still owed:** nothing in 14e.

### 14d options and the forgiving mode, 21 December (PR 105, save 47)

- **Built:** `rust/dungeon_godot/src/settings.rs` (`Settings` in `user://settings.cfg`: 32 bound actions in `BINDINGS`, text size, high contrast, display, four volumes, hints; `translate`, `bind` (swaps), `unbind`, `apply`) and `options_ui.rs` (`OptionsUi`, from a new Options entry on the main menu, which Escape or F10 also opens in play): general settings on the left with ← →, the keys in two columns on the right (Enter, then the key; Backspace puts one back; "Put every key back"). Changes take effect at once and are saved when the screen is left. The project now stretches its 1280 by 720 layout to the window (`canvas_items`, aspect kept). Forgiving mode: `World.forgiving` (last field; save 47, older worlds load unforgiving; the save `Header` gains `forgiving`, read from older files through `HeaderBefore47`; the region `Traveller` carries it), `World::wake_spared`, `legacy::Rest::Spared`, `save::SPARED` ends the cause of a forgiving fall on the list of the fallen (and keeps it out of the dead the whisperers remember); a "Forgiving world" button on the creation screen of a new world; the death panel says GOES DOWN and Enter wakes the looter. Codex page `going_down`. Hooks `game.options_line(""|open|close|select N|key NAME|play NAME|reset)`, `game.forgiving_line(""|on|wake)`; smoke `options` (set b, 54 runs; shots o1-o7); every scenario now begins with `options_line("reset")`.
- **Decisions:**
  - *Rebinding by translation:* the game keeps reading its default keys; a key the player chose is turned into its action's default before play sees it, and a default given away does nothing. Giving an action a key another action holds swaps them, so every action always has a key. Escape, F1, F2, F10, Enter, Backspace, Delete, the number row and the numpad cannot be bound (menus, the belt, the Use list and the numpad walk keep them). The pack and the Use list read their own keys untranslated, except the key that shuts the pack.
  - *Text size* sets the theme's size (16, 18 or 22) for the log, the status lines, the sheet and the key list; the drawn screens keep their sizes.
  - *High contrast* makes the log white with a heavier outline, outlines the status lines, and turns the whisper colour a brighter cyan, still unlike the rest.
  - *UI scale* is the display choice: a window at 100%, 125% or 150% of 1280 by 720, or the whole screen, always scaled whole.
  - *Hints off* drops the camp's first directions now; 14e's hints will read the same switch.
  - *The forgiving fall* writes no new kind of record: the body is a `Fallen` with `Rest::Spared` (it never rises, a gang may still strip it); a looter who wakes keeps ratings, perks, rites and marks, loses the hired hands along, and wakes at the next dawn with one dressed serious wound.
- **Still owed:** nothing in 14d. Next is 14e (a first expedition that teaches by doing).

### 14c part two, the trade screen, the looter in gear and the small items, 21 December (PR 104, no save change)

- **Built:** `trade.rs` (`Ware`, `Reckoning`, `World::trades_goods/wares/bargain_struck/reckon/strike_basket`) and `rust/dungeon_godot/src/trade_ui.rs` (`TradeUi`): a goods trader's counter opens as the trader's goods (6 by 5, priced, red when the purse is short) and the looter's pack, bag, belt and worn gear side by side, with the counter between them listing what is bought and sold and what the looter pays or gets; drag or click to put a piece on the counter, right-click takes it back, Enter strikes the deal (sold first, then bought with what that fetched, stopping at the first that cannot be paid), Backspace clears, Tab switches to the old list (and back), Esc leaves. The looter is drawn as the background's bare figure with sheets over it for armour (`armour_leather`, `armour_mail`), head (`helm_cap`, `helm_coif`), main hand (`held_<sword|greatsword|dagger|spear|pole|axe|greataxe|mace|maul|pick|shovel|crowbar|bow|torch|lamp>`) and off hand (`off_<shield|torch|lamp>`), from `tools/art/gear.py` and the `bare` frames in `players.py`; `Art::player_dressed`, `game.dress_line()`. Small items: furniture (sarcophagus, chest, altar, statue, throne) blocks the way and is stood beside (`furniture.rs`; walking into it says it is in the way) except where it is the only way through, which is squeezed past (finding 12); the camp map names its trades (20, `World::camp_labels`); mound turf is lit as a round hill by the morning sun (23, `World::hill_height`, shading in `Game::shade_hill`); the smith says Mend, Hone or Work over (25); the collapsed mound is redrawn as a slide of earth with a hole in the crown (42); coin of one make lies in full stacks (43, `loot::gather_coin`); "some bog herbs", "2 planks" (64, `ItemKind::counted`); the menu rows sit closer so the saved-game line has room under Quit. Hooks `game.trade_line(""|open WHO|buy LABEL|sell NAME|strike|list)`, `dress_line()`; camp smoke buys the pickaxe and sells the sword over the counter and opens the camp map (shots 80a, 82-84a, 89-90); tools smoke shot 39 (the mound as a hill); haunt smoke shot 141a (dread in the log); hud smoke checks the dress line.
- **Decisions:**
  - *Counter or list:* the goods traders (fence, smith, outfitter, witch, anyone with wares) open at the counter; everyone else, and every service (mending, lessons, errands, rumours), stays on the list, one Tab away.
  - *No plate:* the game has leather and mail only, so the looter is drawn in none, leather or mail; the design's "plate" class is dropped.
  - *Furniture:* it blocks walking and never sight. Generated rooms put a sarcophagus in a one-cell gap now and then; rather than move them, a piece that is the only way between two parts of a room is squeezed past (computed once per level, not saved).
  - *Dread in the log:* from half of nerve the log's older lines tremble; from three quarters they also grey. The newest line always stands still, and the keys never change. The core already mixes false sounds into the log at three quarters (`dread::false_sound`).
  - *Coin:* plain coin of one make in one find is gathered into full stacks before it is laid; a notable hoard keeps its own stack.
- **Still owed:** nothing in 14c. Next is 14d (options, rebinding, the forgiving mode).

### 14c part one, the playing screen, 21 December (PR 103, no save change)

- **Built:** `rust/dungeon_godot/src/hud_ui.rs` (`HudUi`, a full-screen Control first in the HUD layer, redrawn every frame): the status strip of bars (stamina, dread of nerve, light left with corpse-light and "put out", load with the burdened colour), a figure with head, body and legs coloured by the worst wound there, and the sun or moon on a day arc; the hand bar (main hand, off hand, belt 1, belt 2, drawn from the item sprites); the minimap in the top right (the remembered part of the level, stairs, chalk marks, found traps, the looter), hidden under the sheet and every panel; dread closing in at the screen edges from a quarter of nerve, breathing; and the work bar under the strip (what is being done, turns done of turns it takes, the stamina the job costs, its noise, "any key stops"; resting counts stamina back). Status lines lost the light text and the long WORKING text (both now drawn). Core: `World::belt_items/belt_slot(n)/belt_action(n)`, `World::task_progress()` (`TaskProgress`), `brew::can_use`, `World.light_failed` (serde skip) set when a carried light burns out and read by `interrupt_task`. Hooks `game.hud_line(""|fill|work)`; smoke `hud` (set b, 53 runs; shots 473-475).
- **Decisions:**
  - *Belt keys:* 1 and 2 use the belt's two cells (by where they hang, left first) when no list is open; inside a list the number keys still pick from it. A usable thing (draught, bandage, food) is used; anything else is drawn into an empty hand it fits, else the main hand. The belt has two cells, so two keys, not four.
  - *Work in the dark (finding 30):* when a carried light burns out during work and nothing else lights the cell (no other light in hand, no corpse-light, no daylight), the work stops with "Your light is out." Resting goes on in the dark.
  - *Dread at the edges* is a dark red vignette that grows from 25% of nerve and breathes; it never touches the controls. The log's reliability under dread is left to part two.
- **Still owed in 14c:** the trade screen as two grids with a Bargain total, the looter drawn in their armour and held gear, the playtest small items, and dread blurring the log.

### 14b the later rites and a teacher at camp, 21 December (PR 102, save 46)

- **Built:** `later.rs` (`Later` record appended as the last field of `World`, carried by the region `Traveller`; `later_target`, `later_works`, `later_reversed`, `later_turn` from `sorcery_turn`, `later_slept` from camp `sleep`, `called_turn` from `bound_turn`, `shrouded_from` from `dead_ignore`, the witch's lessons). Seven `RiteId`s appended (`GraveSight`, `BorrowedStrength`, `NameTheDead`, `CallTheBones`, `Shroud`, `SeverTheThread`, `TheLongSleep`; `RiteId::LATER`, `every()` chains them), rows in `data/rites.ron` with their numbers, `Price::Weakness`, `Target::Grave/Bones`, `RiteId::of_scroll_in(item, tier)` used by `spawn_item` (the tier of the ground or the storage a scroll lies in, `World::tier_at`), `Deal::Lesson(RiteId)` at the witch, grave-sight in `light.rs` (`Sight::seen`). Any rite priced in years now lists one row per attribute (was Unseal only). Save 46: version 45 worlds get an empty record on load; their replays are refused. Codex: Witchcraft gains "Learning rites" and "The later rites"; the scroll article says where they lie. Hooks `game.later_line(""|witchcraft|camp|crypt|learn|grave|strength|shroud|bones|raise|sleep)`, `screen_line` reports "rites"; smoke `later` (set b, 52 runs; shots 469-472).
- **Decisions:**
  - *Where the later rites lie:* only on scrolls in tier 3 and deeper, about 2 in 5 of them (`later_share` 40); the witch's own scrolls stay with the book's eight. The witch never teaches them.
  - *The teacher:* the hedge witch teaches the book's eight, one a camp visit, to a looter with Witchcraft 1 or more and room for a rite: 60 silver a step of how hard it is to learn (Standard 60, Hard 120, Severe 180), plus the mark surcharge. No check and no mark: paying is the price. Refused like her other deals at six marks.
  - *Grave-sight* (Standard, 2 dread, 5 turns): 20 turns; every cell within 6 whose straight line from the looter crosses at most one opaque cell is seen, lit or not.
  - *Borrowed strength* (Hard, Weakness, 5 turns): +2 Strength for 200 turns, then -2 until the next night's sleep at camp. A failed working takes the loan back at once. It cannot be worked again while anything is owed. Strength is changed on the sheet and the change is recorded, so carrying and blows feel it; it is undone on sleep and dropped for the next looter.
  - *Name the dead* (Standard, offering 30 a tier, 10 turns): a shut burial beside the looter gives a name (from the dead names, fixed by the burial), its rank, how the tomb has kept, and how its dead lie; a trapped lid's bow is marked found.
  - *Call the bones* (Hard, a mark and attention 8, 10 turns): remains beside the looter become a bone-walker on the same leash as bound risen (it strikes what hunts beside it, keeps near), for 100 turns, then falls apart. One at a time; it falls if the looter leaves the field. Reversed, it rises hunting the looter.
  - *Shroud* (Hard, 2 dread and blood, 5 turns): 60 turns; the dead do not see the looter, and those hunting lose them where they stood, until a given one is struck (hearing still works). Reversed, every awake dead within 10 hunts the looter.
  - *Sever the thread* (by tier, blood, 5 turns): one blood-bound within 3 tiles, seen, is freed as a blade frees one.
  - *The long sleep* (Severe, years and a mark, 20 turns): every awake risen dead in the room (or within 6 outside one) goes dormant at once; not the lich's hands, the lords of the dead, the looter's own bound or called dead, nor tier 5. Not under the open sky.
- **Still owed in this area:** the Should rows of Sorcery (ghost salt against the wraith, salt and daylight as banes of a lord, parley with a lord by rite).

### 14b tools, 21 December (PR 101, no save change)

- **Built:** `tools.rs` (grapnel, climbing bare-handed, the hand mirror, the caged finch, splicing), the block and tackle in `task.rs` (`Job::tackled`, `din::TACKLE`, a hauled climb), `Deal::Spikes` and `camp::SPIKE_FEE` at the smith. New item kinds appended after `Urn`: `Grapnel`, `BlockAndTackle`, `HandMirror`, `CagedFinch`, `PartedRope` (rows in `data/items.ron`; the outfitter's rows appended at the end of the stock list so older rows keep their numbers). `Interaction::ThrowGrapnel` and `FreeClimb` appended. Sprite `parted_rope` (the other four were already drawn). Codex articles for all five; rope and spikes articles updated. Hooks `game.gear_line(""|kit|gas|splice)`, smoke `gear` (set b, 51 runs; shots 467-468).
- **Decisions:**
  - *Grapnel:* thrown from the foot of a shaft with no rope down it, with a rope: Marksmanship at Standard, 2 turns. A bite leaves the rope hanging from the lip as if tied; the grapnel is kept (shaken loose once up). A miss is loud (4). "Across a gap" is not built: no generated map has a gap one could throw across.
  - *Climbing bare-handed* (the "free climbing outside pits" row): any shaft with no rope, up or down. Unburdened only, 2 stamina, 20 turns, Dodge at Hard. A failure going up is a fall back to the foot (3 damage to the legs, no armour); going down, a fall the rest of the way (5).
  - *Block and tackle:* lifting a lid or prying a capstone takes twice the base time at loudness 1 and counts +2 (a crowbar's quality adds to it); no crowbar needed. On a tied rope it hauls the pack: a burdened or overloaded looter climbs at 1 stamina in twice the time. Sold at the palisade stage.
  - *Hand mirror:* used beside a shut door (not on a slant), 2 turns: names what stands within 4 steps beyond it, by the looter's own light; dark without one. Nothing beyond notices. Mirror puzzles are not built (no puzzle template uses a beam).
  - *Caged finch:* falls quiet once per cause when an unfound armed gas trap or a mold patch is within 2 tiles; says that, not where. Dies in a gas cloud. Its food is too little to count (no ration cost).
  - *Rope splice:* a gnawed rope now falls to the shaft's foot as a parted rope; Use splices it (Crafting at Standard, 10 turns; a failure wastes the time). Ropes have no length, so the design's "two ropes knot together" has nothing to do.
  - *Spikes from broken iron:* the smith beats any rusted iron weapon, tool or armour into a bundle of six spikes for 1 silver.
  - *Flint and steel* stays abstract: every looter has one (lighting already takes 3 turns for it), so it is not an item.
- **Still owed in this area:** nothing in the Tools row.

### 14b the living and hired hands, 21 December (PR 100, no save change)

- **Built:** in `wander.rs`, `Living` (gang, cult, scavenger from a d10 by tier), `wanders(kind)`, `World::wanderers(up)` and the fallback `wanderers_of_tier`, `living_band`. In `fight.rs`, `ambushed` and `AMBUSH_DEFENCE`. In `hire.rs`, `hand_takes`, `hands_in_the_trap` (called from `trap.rs` spring for blade, spears, darts and crossbow) and `hand_in_gas` (start of a hand's turn), with new lines `trapped`, `ducks`, `chokes`, `sleeps` in `data/text/hired.ron`. Codex: two bestiary Behaviour lines, Detection uses and sixth sense, an Empathy line on hands.
- **Decisions:**
  - *What wanders:* the creature result is drawn by weight from the district theme's own creatures of the tier there that walk about (rat packs, beetles, bone-walkers, shamblers, ghouls, mourning shades, wraiths); lurkers, guardians, lords, hands and the living never wander singly. Outside a district (crypts, the surface) a fixed table per tier is used. The stronger result is one creature from a tier deeper, not three of the same. Her blood-bound still come on a 6 once her thralls walk.
  - *The living:* the looters result rolls a d10: 1-5 a gang of rival looters, 6-8 a cell of the tomb cult from tier 3 down (a gang above it), 9-10 a lone scavenger. One band of the living per level; a second result is a sign. Whisperers keep their own row.
  - *Ambush:* the first strike of a fight by a creature on which no light falls (brightness 0, which in the crypts means outside the looter's light) rolls Detection at Standard, wounds counting against it. A failure sets the looter's Defence to 6 for that blow. Sixth sense is never caught. Adjacent cells always count as seen (they are felt), so "seen" could not be the test; light is. This changed one old test's dice: a shambler following a stamping looter in the dark now may take hold before the end of the passage.
  - *Hands and traps:* a hand on or beside a blade, spear, dart or crossbow trap the looter sets off gets clear on 4+ on a d6 (`TRAP_DODGE`), else takes the trap's damage less armour, classed as for a looter (graze or light 1 hit, serious 2, mortal all). Pits and blocks only take the looter's own cell, where a hand cannot stand.
  - *Hands and gas:* a hand within a tile of a live cloud has a 1 in 3 chance each of its turns: choking costs a hit and the turn, sleeping gas puts it down for 30 turns, panic gas tries its nerve.
- **Still owed in this area:** the "Should" rows of the living (a following gang, surrender, gangs fighting the dead, marks).

### 14b the dead, 21 December (PR 99, no save change)

- **Built:** `follow.rs` (`may_climb_to`, `follow_by_stair`, `way_back`, `daylight`), `wight.rs` (parley with claimants, `data/text/dead.ron`), `World::out_of_tier` in `fight.rs`, creature trait `stairs` in `data/creatures.ron` (codex shows "takes stairs"), `Interaction::Parley` ("Speak with"), `Approach::GiveBack/KeepOne/WordsOfRest` (appended). Hooks `game.dead_line(""|wight|talk|give|keep|rest)`, smoke `dead` (set b, 50 runs; shots 464-466).
- **Decisions:**
  - *Who takes stairs:* the ghoul, the wight, the masked dead, the blood-bound and the risen looter (the `stairs` trait). Tier 1 dead, vermin, spirits (which have their own rules), constructs, the bog-dead, lords and hands keep to their level. The first rule of the bestiary stands: a wight is the first of the dead that leaves its room for a looter.
  - *How:* a hunter on another level walks to the cell the looter left from (the way the hired hands already follow, `Hire::came_by`, so nothing is saved) and comes out beside where the looter arrived, two steps' time. Never into the camp or below the maze. Walking to the stair counts as the hunt, so it does not give up on the way.
  - *Daylight:* the dead (all but the Living family) come up under the sky only at night. Caught above at dawn, one goes back below; a creature that stops hunting away from its home level goes back the way it came, or, the way forgotten, is home once nobody sees it.
  - *Out-of-tier bonus:* home district tier minus the creature's tier, 0 to 2, added to Attack (as a "deeper than its kind" part), Defence and Hits. Maze districts only, so crypts and the surface give nothing.
  - *Parley with the dead:* a wight, or a masked dead without its mask, hunting goods the looter carries, in view within 6 tiles, can be spoken with. Give back (always works; it takes them and goes home past the looter), keep one piece (Empathy at Hard; the most valuable piece is released from the claim), words of rest (Lore at Hard; every claim released and it goes home to lie dormant). A failure makes it deaf to the looter, and failed words cost 1 dread. Three sorcerer's marks are +2 ("one of its own"): this is the tier 3 parley owed in section 8's Character row, for the claimants only. Who is talking and who will not hear are not saved.
- **Still owed in this area:** the "Should" rows (bone-walkers standing again, ghoul dragging, webs, false shapes, jars breaking), parley with a lord by rite.

### 14b road and weather, 20 December (PR 98, no save change)

- **Built:** `road.rs` with `data/road.ron` (numbers) and `data/text/road.ron` (dawn lines, trail meetings, night signs). `World::weather_on(day)` draws a day's weather from the region seed and the day alone, so nothing is saved and every field of the region shares it; day 0 is always clear. `weather()`, `weather_here()` (None under the earth), `sight_reach(level)`, `weather_noise(at)`, `rain_in_the_shallows(at)`, `arrive_band()`. Codex article `the_road`.
- **Hooks:** `provisions_turn` tells the dawn's weather once when a day turns; `travel()` (so also `move_field`) calls `trail_trouble` before the skip, and a lost walk lengthens it; `raise_alarm` runs `night_check` every 50 turns on a field's surface at night (not at camp); `make_noise` adds rain -1 / wind +1 on the open sky (at least 1); `refresh_sight` uses `sight_reach` and skips the whole-mound reveal in fog; `creature_sees_player` caps its range at `sight_reach`; `burn` doubles a lit torch's burn in wind (lamps exempt); `task_base_turns` is x1.5 for DigOut and ClearRubble in rain on the open sky; a step into crypt shallows costs x2 in rain; `arrive` takes spots 3 to 8 steps off in fog.
- **Front end:** the status line names a weather that is not clear; fog draws a pale veil thickening to the edge of sight and a white wall beyond, rain draws slanting streaks over the cells in view. Hook `game.road_line(""|clear|rain|fog|wind|night|"trail N"|out)`, smoke `road` (set b, 49 runs; shots 460-463).
- **Decisions:**
  - *Flooded crypts rise a step* is read as wading: on a day of rain a step into the shallows costs twice. Tiles do not change, so a field left and found again is the same.
  - *Trail tables:* by day footpads (2 in 6, Guts or a tenth of the coin, or a light wound with no coin), going astray (Lore or a quarter of the walk again), a fellow traveller (Empathy for a ration), dogs (Dodge or a light leg wound), a dropped purse (d6 silver). By night the walking dead (2 in 6, Guts or 2 dread, then Dodge or a light wound), footpads, astray (half the walk again), dogs, all at Hard, and a corpse-light (Guts or 1 dread). Day or night is the middle of the walk. Fog is -2 to every trail check; wounds count.
  - *Surface night table:* 8% a check plus alarm/200, capped at the wandering ceiling (25), halved after the quiet moor; 1-30 one or two bone-walkers or shamblers, 31-45 two ghouls, 46-60 a gang if none is about, 61-75 a whisperer, else a sign. A check halves the field's alarm like the wandering check does.
  - The camp has no weather drawn and no night table.

### 14b perks, 20 December (PR 97, save version 45)

- **All 36 perks.** `perk.rs` names them in skill order (`Perk::of(skill)`), `Character::has(perk)` and `World::perk(perk)` ask for them, and `data/text/perks.ron` holds their names, texts and log lines. The perks that already existed as bare rating checks (brute entry, soft step, sidestep, eye for stone, tireless, trap-smith, the healing and guts perks, read the room) go through `has()`. The character sheet lists the perks had; the creation screen names both perks of a hovered skill; every skill article in the encyclopedia lists both (a test holds it to `perks.ron`).
- **Save 45** adds `World.perks` (`PerkState`: second wind spent, things mended, a nocked arrow, turns bled, kerbs read). It is appended to a version 44 world as it loads, as the settlement was for 43. What it counts lasts an expedition and is forgotten in camp. Replays from 44 are refused.
- **Decisions where the Rules reference was thin or already met:**
  - *Catlike*: a successful Dodge already takes no harm from any trap, so Catlike halves the harm of a trap the looter fails to dodge.
  - *Lasting coat*: venom already lasts three wounding blows, so the perk doubles it to six.
  - *Pin*: there is no aimed shot, so an arrow that hits by a degree or more takes the leg and the target loses a turn.
  - *Mule*: the burdened band runs to 7/4 of the carry limit, not 6/4, before the looter is overloaded.
  - *Quick nock*: a step taken straight after a shot costs no time.
  - *Iron gut*: weak venom and rat-bite sickness (the hazards of tiers 1 and 2). Strong venom and spore lung still take.
  - *Second wind*: it comes by itself the first time stamina hits 0 in an expedition, to half the pool.
  - *Sapper*: walking into earth or wall on the crypt level with a pickaxe or shovel in the main hand makes a tunnel face, cleared as rubble with a 40-turn base. Not within 2 tiles of a puzzle vault or a hand-made tomb, nor at the map's edge, nor with a hunter in view. Only in hand, so a stray step into a wall does not start digging.
  - *Ghost*: footsteps (walking and sneaking) do not reach dormant listeners. Any other sound does.
  - *Riposte* and *Cleave* strike a new free blow, `Blow::Opening`: no stamina, no time, not pushed. A cleave comes only from a blow struck by choice, so a riposte or a cleave does not chain.
  - *Heave* sends the target two tiles when the ground is clear (one when only one is) and costs it a turn.
  - *Thick blood*: after 10 turns of bleeding the serious body wound counts as dressed.
  - *Read the kerb* and *Know the name* speak when the looter first stands at a mound's mouth each expedition. Restless means risen dead or a spirit in the crypt, or a coffin whose occupant lies restless.
  - *Field repair* is a row on the making screen (`Action::Mend`): 20 turns, one step up, at best to good, once for each thing an expedition, not in camp.
  - *Steady rite*: a Standard rite whose roll fails without a fumble takes no price. A fumble still pays.
  - *Second price*: blood is paid as 2 dread while the nerve will hold it; nerve is paid as blood when it would break and the looter is two wound points or more from going down.
  - *Sixth sense*: the warning names the side, and what comes is a turn later.
  - *Nose for it*: a step onto an unfound gas trap stops short and the trap is found.
  - *Fence's friend* adds 10 to every rate the fence pays (60 to start, the haggled bounds move with it). *Name your price*: a notable piece is valued half as much again at the fence.
  - *Voice for the dead* marks a whisper true or false with no roll. Parley with wights and lords stays with the "dead" part of 14b.

### 14a, 20 December (PR 96, no save change)

- **Budgets.** `rust/dungeon_core/tests/budgets.rs` measures the budgets of part 14a on the standard field of seed 7 in a release build and fails when one is over by more than half; CI runs it beside `gen_seeds` and `economy` and prints the table. Measured on the cloud machine: perform with 150 awake 0.8 ms, field of view 0.001 ms, light map 0.03 ms, noise flood 0.05 ms, A* at its limit 0.23 ms, 500 turns of rest 55 ms, generation 0.29 s, save 53 ms, load 15 ms, memory 26 MB.
- **Two speed-ups the budgets asked for.** A creature's A* search asked `actor_at` (a walk over every actor in the field) for each cell it tried, which put a crowded turn at 3.2 ms; `step_toward` now gathers the occupied cells of the level once per search. The search itself keeps one map of cells with a quick hash in place of two maps with the standard one (0.54 ms to 0.23 ms at its 2,000-cell limit). Behaviour is unchanged.
- **The shared distance map is dropped.** The technical specification budgets one at radius 40, but the game never needed it: each creature finds its own way with the A* search held to `ai::PATH_LIMIT`, and that is what is measured. The 1080p frame time stays a hand measure in a release build (part 14g).
- **Smoke assertions.** Every scenario now fails with exit code 1 when a step does not do what its frame is named for. New hooks: `body_line()` (stamina, long task, pit, traps found, nearest trap), `screen_line()` (which panel is open), `door_line()` (the nearest door and how it stands), `in_view(kind)`. The default scenario now walks to the stuck door by `door_line()` and forces it instead of counting steps; its frames 07 and 08 showed the looter standing still, because the barrow had shifted since the script was written, and 08 is now the dead at the door with 08b the fight. The trap scenario's frames 70 and 71 claimed a pit found and a choice offered when the search was out of reach; the thief now steps to the pit's edge, finds it, wedges its lid and crosses (71 `pit_wedged`, 72 `on_the_wedged_pit`). The quiet scenario's last frame showed the thief's death under the name `seen`; it is now taken a turn after the light shows the walkers.


### 12d part one, 20 December (PR 77, save version 29)

Built: `tomb.rs`, `data/tombs/` (the Mother's Ear, the Weighing Hall), `data/text/tombs.ron`, sockets cut by `field.rs` (crypts, after the crypts grow) and `maze.rs` (`hang_sockets`, before and after a district's rooms), `Region.tombs`, validator check 13, the smoke scenario `unique`.

- The ratio of one unique tomb to ten generated is not reachable with five tombs that may each be laid once in a region of twelve fields; the tests hold the socket counts per profile and the once-per-region rule instead. The ratio test comes back when the library is big enough to fill sockets in every field.
- An empty crypt socket is cut as the plain small socket stamp and joins the crypt's chambers as an ordinary room. An empty maze socket keeps the reserved hall as drawn. Socket stamps drawn by chance as ordinary lairs are not sockets.
- Tomb rooms are not recorded as restock rooms and take no vault, lord or hand.
- Maze sockets are hung as soon as a district's corridors are cut, before its ways round, on doors in the corridors' sides, on a stream of their own; a socket counts toward the district's rooms by the ground it takes (small 1, large 3). After its rooms, a district has cross passages cut again until it has its loops. Each district now rolls its rooms on its own stream (`district N`), so that a socket in one leaves the next as it was. Crypt sockets are cut on the sockets' stream too; a great barrow that fell short of its chambers takes one first, and a tomb counts as one of its chambers. With this, the quick 20-seed generator test rerolls 2 fields (main had 1) and the 200-seed run 14.
- The riddle tomb asks one of six riddles, drawn when the tomb is laid; its five answer spots hold the answer and four others. The weighing tomb shuffles its eight goods, pairs them to the three scales and shows each scale's weight in strokes (a stone) and notches (a tenth). Three wrong loosings wake its statues as dead (bone-walkers, shamblers from tier 3).
- To keep the field's loot inside its band with the new tombs: tier 2 and 3 loot is valued at 14 and 24 tenths (was 15 and 25). The deep field's side crypts were eased to 260 to 400 (280 failed one roll in eight).
- The smoke scenario `unique` plays seed 4, whose lone maze field holds both tombs (seed 6 since PR 79).

### 12d part two, first half, 20 December (PR 79, save version 30)

Built: `data/tombs/drowned_choir.ron`, `data/tombs/smith_kings_forge.ron`, their words and `signs` in `data/text/tombs.ron`, the things `Lever`, `Verse`, `Brazier`, `Offering(Rank)` and the puzzles `Drain` and `Kindle` in `tomb.rs`, `World::flood_room`/`drain_flood` in `snare.rs` (the rising water a lever can let in), lighting and putting out braziers in `action.rs`, sprites `structures/bronze_ear.png`, `reliquary.png`, `scales.png`, the smoke scenario `unique_deep`.

- The Drowned Choir lies in drowned-halls districts at tiers 2 and 3, in maze and deep fields. The handout said tier 3; drowned halls run from tier 2, and its masked dead are tier 3 whatever the district. Its two levers take two of six signs by chance and the hymn names one of them in a riddle line, so the answer is read, not remembered. The wrong lever is the rising-water snare: door shut and stuck, the room fills in 60 turns; forcing the door or pulling the right lever drains it.
- The Smith-King's Forge lies in kings' row districts (tiers 4 and 5 in the theme file; the tomb allows 3 to 5). Its six braziers are laid in an order of chance with its six signs; the wall gives the verses in that order. A brazier out of turn puts them all out and wakes one stone warden, then the other; putting out a lit one in the order puts them all out with no other harm.
- Any brazier is lit with the Use key (a turn from a flame in reach, three striking sparks) and put out (a turn). The maze's own lit braziers can be put out to make a dark door dark.
- A maze district takes a tomb of either size, by chance among all that fit it; before, a large tomb that fitted always won. The drowned halls are common in near maze fields, so the choir is often the first tomb of the maze a looter meets; it is still laid once a region.
- No save version change: the new puzzle parts are new variants at the end of `Laid`, and nothing else was added to the saved world.
- The release generator run (200 fields) rerolls 8; the quick 20-seed run 1; the field median is 56,194 silver.
- Smoke scripts the reshuffled maze broke: `deep` now accepts a looter who goes down before the thread is cut (new hook `game.is_standing()`), `hand` banishes the deep dead and keeps a light while searching for the jar, `unique` plays seed 6.

### 13f second half, 20 December (PR 95, no save change)

Built: the four ending pictures (`tools/art/endings.py`, `godot/art/endings/<key>.png`, `Art::ending_picture`) shown on the ending screen in place of the creature stills; the region map's after-ending look (`RegionData.after` and `after_title`, `ring_colour`, `town_walls` in `region_ui.rs`); `Event::Beat(id)` from every story beat; six MIDI stings (`tools/music/stings.py`, `music/midi/mus_unveiled.mid`, `mus_act_three.mid`, `mus_end_<key>.mid`) as `Cue` variants that play once (`Cue::once`), started by `Audio::sting` on the beats `buyer_unveils` and `way_down` and on `Event::Ending`.

- The stings are written note by note in Python on the suite's horn call (G-D-Eb-Bb) and check every note against the ranges the instrument bank subset already plays on each program, so no sample region is missing.
- Names (decision 9.1): the working names stand as the release names; nothing to do.
- Milestone 13 is done: each ending's after-state shows in the `after` smoke run, a field past the far ring is bought and walked to, and `endings` checks that the ending's music plays.

### 13f first half, 20 December (PR 93, save version 43)

Built: `after.rs` (`After` by ending id, `AfterRules` in `data/story.ron` `after`, `AfterText` in `data/text/story.ron` `after`, `after_begins` from `ending_settle`, `after_arrives` from region `set_down`), the lands beyond: ring `beyond` in `data/region.ron` with no fields, rings `beyond` (tiers 3 to 5, crypts one higher) and `beyond_dark` (4 to 5, two higher) in `data/fields/profiles.ron`, `Region::add_beyond`, `Slot.dark`, `beyond_names` in `names.ron`. The ending screen gains a paragraph on the world after. Hooks `game.after_line(""|ending key|"learn"|"keepers"|"rich"|"meet")`; smoke `after` (set b, 45 runs).

- "Night table halved" is the wandering chance underground, halved (at least 1 in 100). Prices fall 10% on everything the camp sells.
- The keepers stay only for the quiet moor; in the other three endings their tent is struck when the ending comes and whenever the looter comes into a field afterwards. Staying, they sell seal-stones and ghost salt at list price (they do not haggle).
- The town is `camp_stage` reporting Town whatever silver was fenced; the palisade goes up with it. Gangs double: the camp's range of gangs, 2 to 4, becomes 4 to 8.
- Her patrol is three blood-bound on the surface of a near field (ring 0), coming in at least 16 tiles from the looter, topped up on each arrival; they leave the looter be until struck or hunting, as kin to her do.
- The new serpent: a spread round whose day falls on or after the ending day wakes even with the hand down; in a field with no maze it wakes the crypt of one mound (its shut burials restless, two dead up). Rounds before the ending still need a standing hand, so the same days give the same field loaded or not.
- The lands beyond: once an ending is reached and all twelve fields are known, the old diggers sell the next field past the far ring for 400 silver. Its kind is drawn from the profiles' weights on the region's seed and its number; no deep field and no hand of the lich there. After the new serpent each new one lies in `beyond_dark`. Ten seeds of each kind in each ring pass the validator (`gen_seeds`).
- Left for the second half: four ending pictures, the region map's look after the ending, music cues for the unveiling, act 3 and each ending.

### 13e last piece, 20 December (PR 92, save version 42)

Built: `ending.rs` (`EndingText`, `EndingSheet`, `doom_starts` on the third act, `ending_settle` after `depths_settle`, `ending_sheet` for the screen), `Story.doom` (now the day the rite closes, 0 before the third act), `doom_told`, `ended_day`, `lost_looters` (filled by `next_looter`), `opened` (every lid prised), `Event::Ending`, `doom_days` in `data/story.ron`, `ending` in `data/text/story.ron`, the four ending texts in `lore.ron` rewritten to leave the Wyrm's fate to the closing. Front end: the ending panel (pictures from `Art::creature_still`), the rite's days on the status line. Hooks `game.ending_line(""|"act3"|"doom"|"lost"|"home"|"blood")`; smoke `endings` (set b, 44 runs); the done-line test `ending::tests::one_save_at_the_door_of_the_deep_ends_four_ways`.

- The clock starts when a beat opens act 3 (`way_down`). `princess_past_waking` is the clock run out: chains struck after it leave her asleep.
- Rescued needs `out_day` before the doom day, a home day, and not lost. Settled is: home, lost, or the clock run out before she left the deep. The ending comes once, in camp, only in a region game.
- Aided is `Story.blood_rite` or the Wyrm `Bound` or `Held`. The closing is by the Wyrm's end key, and "alive" when nothing was done to it.
- The campaign's numbers are the story's (it travels with the looter): the day of the ending counted from 1, the looters lost by name, the fence's whole payout (`CampState.fenced`), lids prised.
- 13f picks up from here: what the world is after the ending.

### 13e third piece, last part, 20 December (PR 91, save version 41)

Built: `gathering.rs` (`EndRules`, `EndText`, `Gathering` kept in `Depths.end`, `gathering_settle` from `depths_settle`, `gathering_turn` in `creature_turn` after the Wyrm's, `BargainAct` behind `Interaction::Bargain`), `ActorKind::BloodSorceress` and `ActorKind::Sealkeeper` (appended; no creature rows, their stat blocks are in `data/depths.ron` under `end` and `ActorKind::stats` falls back to them), `WyrmEnd::Held`, `HandKind::retinue`. Hooks `game.gathering_line(""|"strength N"|"trust N"|"letters"|"region"|"gather"|"keepers"|"mouth"|"come"|"her"|"begin"|"bargain")`; smoke `end` (set b, 43 runs).

- The others come `gather_after` (10) turns after the Wyrm wakes, once, and only while the Wyrm has no end yet. They wait beyond the hall's mouth: the hall tiles that open onto the deep outside it.
- Half a retinue is every other one of its dead (marshal 3 of 6 mailed bone-walkers, hierophant 2 of 3, seneschal a shambler and a mailed bone-walker). A hand from another field is a new actor of this world with no `Hand` record: no vessel, no command, no restock; its fall here does not count toward `hands_down`. This field's own hand, if it stands, is moved to the mouth itself.
- She comes at strength 5 or more (`her_strength`), or when the looter says the blood rite in the hall (the rite now has that second place it can be said; it also sets `Story.blood_rite`). She walks to within 2 tiles of the Wyrm and begins; 12 turns later the Wyrm is `Bound`. Struck, she strikes back at a looter beside her until she begins. Killed, her blood-bound fall with her.
- Stopping her: "Speak against her bargain" within 3 tiles, Empathy at Severe, once. With the letters thread whole: "Break her rite" (sure) and, once she has begun, "Take the binding for yourself" (`Held`, the looter's own blood). Turned back, she and her blood-bound leave the deep.
- A Wyrm bound by blood (`Bound` or `Held`) lies still and takes no more turns.
- The keepers come at trust 6 the first time the looter is in the hall, stand in the mouth and strike anything hunting that comes beside them; what hunts the looter strikes a keeper in its way half the time it could strike the looter. They have no hired-hand record and are paid nothing.
- Aided, for piece 4's ending table: the deep opened or the hall entered by her blood rite, or the Wyrm `Bound` or `Held`.

### 13e third piece, second half, 20 December (PR 90, save version 40)

Built: `steal.rs` (`StealRules`, `StealText`, `PrincessFate` {out_day, home_day, lost} kept in `Story.princess`; `chains_struck`, `carry_princess`, `set_princess_down`, `princess_turn`, `breath_on_princess`, `steal_settle` and `wyrm_abroad` run from `depths_settle`), `StructureKind::Chains` (laid on her tile by `chain_the_princess`; sprite `structures/chains.png`), `Job::StrikeChains` (desperate), `Interaction::Carry` and `Interaction::SetDown`, `ActorKind::Princess` moves at speed 50. Hooks `game.steal_line(""|"chains"|"carry"|"down"|"out"|"away")`; smoke `steal` (set b, 42 runs).

- Rescued means brought alive to the camp (carried, or walking on the field when the looter reaches camp). She leaves with the king's riders and is gone from the world.
- She wakes when the chains are off unless `princess_past_waking()` (the doom clock of piece 4; false until then); asleep she must be carried.
- She follows as hired hands do: on the level by steps, across stairs by `came_by`.
- The Wyrm that lives, once she is out of the deep, sets `wyrm_end` to Alive and is abroad: `rises_after` (6) turns after each level change of the looter it stands beside where the looter came up, hunting. At the next dawn it goes back to its hall asleep and does not come up again.
- Its breath does her half its hits (2 of `breath_hits` 4); she dies at 4 hits taken (lost). A breath that catches the looter while carrying her catches her too.
- The smoke script sends the Wyrm away before the chains (`"away"`): struck while it sleeps in the hall, every blow wakes it and its breath stops the work by bleeding. That is the rule: steal her while it is drawn off, after its name holds its breath, or with a hand to dress the wounds.
- Level messages: "back under the sky" only when the stair comes out on an open-sky level.

### 13e third piece, first half, 20 December (PR 89, save version 39)

Built: `ways.rs` (`WyrmEnd` {Slain, Buried, Unbound, Alive, Bound} kept in `Story.wyrm_end`; `pillar_broken`, `roof_settle`, `anchor_search`, `anchors_marked`, `anchor_broken`, `slain_settle`, all run from `depths_settle`), `StructureKind::MarkedPillar` and `RiteAnchor` (glyphs `4` and `5` in `last_tomb.ron`; sprites `structures/marked_pillar.png` and `rite_anchor.png`), `Job::BreakPillar` and `Job::BreakAnchor`, `Job::desperate()` for work that goes on with something hunting the looter. Hooks `game.ways_line(""|"pillars N"|"anchors N"|"roof"|"pillar"|"anchor")`; smoke `ways` (set b, 41 runs).

- Slain is noticed after the action in which the Wyrm fell, whatever killed it.
- The roof: the four marked pillars stand among the hall's eight; the other four are plain rock. A broken pillar is a stump that no longer blocks. The roof falls `roof_turns` (40 since the Coil, section 12) after the last one, with a warning at the half. Everything alive in the hall dies (the princess too, if she is still there), every floor tile of the hall becomes rock, and a looter still in it is killed ("Crushed under the roof of the Wyrm's hall"). The Wyrm is buried only if it was in the hall when the roof fell; a Wyrm that followed the looter out lives on (piece 3b decides what it does then).
- The anchors: hidden by the tomb map, skipped by the ordinary search's reveal, found by `anchor_search` within 4 tiles (Lore at Hard with the old tongue's bonus). The keepers' `keepers_anchors` beat shows all three the first time the looter is in the hall. Breaking: a long task with Witchcraft at Severe; as with every long task, the check sets its length (failure: half again as long), not whether it can be done.
- Any end but the stolen princess and the bargain also ends the rite on her (`bound` false): no more renewal.
- Work is broken off by a bleeding wound even when it is desperate; that is the existing rule for long tasks and it stands.

### 13e second piece, 20 December (PR 88, save version 38)

Built: `wyrm.rs` (`WyrmRules`, `WyrmText`, `PrincessText`, `WyrmState` kept in `Depths.wyrm`, `wyrm_turn` in `creature_turn` after the deep's turns, `chain_the_princess` after the tombs stage), `ActorKind::Princess` (appended last; no creature row, name and description from `data/text/depths.ron`), glyph `3` in `last_tomb.ron`, codex sections on the lich-dragon and the deep. Hooks `game.wyrm_line(""|"hall N"|"her"|"breathe"|"hurt N")`; the `depths` smoke wakes it and takes a breath.

- It wakes when the looter is in the hall zone, or when it is hunting or hurt already, and never sleeps again. Waking is a turn, costs the looter 4 dread (the breath's figure) and comes with a wingbeat. It does not breathe in the 2 turns after waking.
- Grave breath: when ready, the looter within 6 tiles and in its sight but not beside it (beside, it bites as any creature). The cone is a quarter turn wide (45 degrees each side of the aim) and stops at what blocks sight. The looter: Dodge at Severe with wounds and burden counted but no darkness penalty (its breath is aimed at the sound and smell of them, and the dark is its own doing); failure is a serious wound in a d6 place and 4 dread, armour does not help. Other living in the cone take 4 Hits. With its true name spoken the breath is held and its time starts again.
- Wingbeat: every flame in the hall (carried or set down), on waking and every 30 turns while a flame is lit there. Relighting a torch is allowed; it buys time until the next beat.
- Renewal runs while `bound` is true, awake or asleep: 1 Hit every 10 turns. Piece 3 clears `bound` when her chains are freed or the rite is broken.
- The princess has no Hits row yet; `princess_hits` (4) is in `data/depths.ron` for piece 3, when she can be carried and hurt.

### 13e first piece, 20 December (PR 87, save version 37)

Built: `depths.rs` (`Depths`, `World.depths`, `found_depths` on the stage stream "depths" after the snares, `depths_settle` after the story each action, `deep_place` for the top line), `data/depths.ron`, `data/text/depths.ron`, `data/tombs/last_tomb.ron` with `Under::Deep`, `StructureKind::DeepSeal` (sprite `structures/deep_seal.png` from `tools/art/structures_extra.py`), codex page `the_deep`. Hooks `game.use_deep_field()`, `game.depths_line(""|"open"|"stair"|"down"|"hall")`; smoke `depths` (set b, 40 scenarios).

- 13e is built in four pieces: (1) the deep level and the hall, (2) the Wyrm's powers and the princess, (3) the five ways to win and who comes to the end, (4) the doom clock, the ending table and the ending screen with the done-line test.
- The deep is level 3 of the deep field and the camp moves to level 4 there (the camp keeps its level number in the world). It is the same size as the maze above (the handout's 120 by 80 was smaller than every maze level; a level is one size per field). Its stair is on the same tile as the maze's stair down, in the room of the maze's farthest district at the greatest tier.
- Layout: a cave at the stair's foot, three district bands one after another away from the stair, each its own district with rooms joined by two-wide passages, then the hall. The hall is the `common_socket_final` map turned so its door faces the stair. Its map in `last_tomb.ron` marks the Wyrm's place (`1`) and the old shaft (`2`). Pillars, anchors and the princess are piece 2 and 3.
- The seal cannot be broken, picked or dug round: it opens only when `way_down` has fired, from whichever level the looter is on (decision: the story owns the way down, as the design's "sealed until").
- All of it is tier 5: coffin ranks noble and royal, rosters per district in `depths.ron`, bone-walkers come in mail. The deep never restocks or spreads for now; 13e piece 3 decides what the end does with it.
- Validation of deep fields reports the same room and side-crypt counts with and without the deep (pre-existing on far fields); the deep adds no problem.

### 13d, 20 December (PR 86, save version 36)

Built: `spread.rs` (`Spread`, `World.spread`, which stays with its field), `Story.act_two_day`, `spread_days` and `spread_risen` in `data/story.ron`, the `spread` words in `data/text/story.ron`, `FieldParams.hand`, `Region::maze_slots`/`hand_kind`, `Slot.made_hand`, `World::hands_for_the_end` for 13e. Hook `game.spread_line(""|"days N")`; the smoke scenario `story` checks the spread in the middle ring's maze field.

- The spread counts rounds from the day the second act opened: round n is due on day `act_two_day + 5n`. A loaded field takes its rounds after every action; a field on the shelf takes the rounds it missed when the looter comes back, before its restocks. Which district wakes and where its dead get up are drawn from the field's seed and the round number alone, never the play stream, so both ways give the same field (tested).
- A district wakes by turning every shut burial in it restless (one not yet settled, or settled quiet; robbed, trapped and false-bottomed coffins stay as they are) and raising `spread_risen` (2) of its dead beside its tombs, none within 8 tiles of the looter. The first to wake is one joined to the hand's own district or to one already awake; only when none is left is any quiet district taken.
- A field with no hand (a middle-ring maze that does not reach tier 4) does not spread: the hand is what spreads it (decision). While the hand is down its rounds pass and nothing wakes; it says so when it falls in the second act.
- The three hands: each maze field of the region (slots 8, 10, 11) gets a different kind, in an order of the region's seed, passed to the generator in `FieldParams.hand`. The generator still makes its own roll and throws it away, so lone and practice fields are made exactly as before.
- `hands_for_the_end` lists, by field, each hand not destroyed for good, counting fields not yet made as holding theirs (a made field records whether it had one). The 13e fight brings those.
- Owed from 10e, done: the marshal's order reaches every one of its dead in its districts whatever the distance, and those with odd actor numbers go to the way into the looter's room furthest from the marshal (when the room has two). The seneschal's pay now runs for as long as it sees the looter, so gangs that come down later are bought too; cult cells take it unless the looter is the sorceress's kin, and the cult's standing falls by one when they do.

### 13c second half, 20 December (PR 85, save version 35)

Built: `pages.rs` (`Page`, `World.pages`, carried by the region's traveller), `data/text/pages.ron`; `data/text/creatures.ron` is now read by the core for each creature's `tell`, `lore` and `death`. Hooks: `page_sights` (each turn, with `first_sights`), `page_heard` (where the looter hears an unseen actor in `make_noise`), `page_examined` (Examine on an actor), `page_told` (a Danger rumour that names its creature), `page_fallen` (`hurt_creature` ends one in the looter's sight). Smoke `threads` fills a page by all four routes (hook `game.pages_line(id, route)`).

- The four routes, as decided: tell noticed = the creature heard out of sight (its signs and sounds); counter used = one put down in front of the looter, by any hand (every creature's counter is how it is put down, and the line counts them); Lore check passed = Examine, Standard to tier 2, Hard to tier 4, Severe at 5, with the old tongue's +1, one try per kind a visit to camp; rumour bought = a named Danger rumour, which fills the signs if missing, else what is known. Seen is the page's first line. Whole = signs, known and how it falls; a whole page leads with the stat block.
- Rival looters and gang leaders share the "looter_gang" words.
- Pages are not reset by a death (`next_looter`) or by a retirement.
- `name_clues` now phrase a carving read well in a name puzzle (`study_carving`).
- The statue fragment: `gaze_told_by_stone` makes a stone that carries no piece of the story, in a zone with an unanswered gaze puzzle, a mourning verse naming the wall the statues look to (sets the puzzle `known`, as the mosaic does).

### 13c first half, 20 December (PR 84, save version 34)

Built: `threads.rs`, `data/threads.ron`, `data/text/threads.ron`, `Fragment.thread`, `Lore.paid`, `Story.wyrm_named`/`breath_stilled_until`/`her_spoken`, `Keepers.handed`/`letter_visit`/`spoken`, `ItemKind::Letter` (folded letter), `Deal::Speak(0|1)`, journal entry `wyrm_weakness`, smoke scenario `threads` (hook `game.threads_line(""|thread|"letter"|"wyrm"|"name")`).

- Tagging: builders = builders_count, grave_goods_custom, warden_ledger, hollow_folk, sealkeeper_creed, keepers_last; goddess = low_mother_hymn, priest_kings_blood and four new pieces (goddess_scales, goddess_lamps, goddess_cleansing, goddess_rites); Wyrm = hungry_one, wyrm_learns, hand_phylactery, wyrm_hunger, renewal, true_name_power (all four name parts); letters = sorceress_letter_1 to 4, red_thread, sorceress_choice. Ten pieces belong to no thread (the proclamation, the diggers' notebook and the like). Exactly six a thread, so every payout can be reached.
- Where a piece is found: `find_fragment` keeps its act order but gives the place's thread first: a theme listed in `places` (shrine, keepers' quarters, kings' row), else a priest's burial within 6 tiles (goddess), else tier 1-2 (builders) or tier 5 (Wyrm).
- The keepers' letters are now the Letters thread, not an id prefix (`letter_prefix` is gone from `data/keepers.ron`). A letter the keepers handed the looter cannot be shown back to them for trust.
- Builders at six marks "robbers' tombs": maze rooms of the district whose every burial is Plundered, on the first entry to the district (as the keepers mark plundered mounds on the surface).
- The goddess's free rite is the first of the eight scroll rites not yet known.
- Speaking the name reuses `Interaction::SpeakName` on the Wyrm's actor; within 8 tiles, Lore at Severe with the old tongue's +1. Success: +5 to hit it for the rest of the fight (as the lords' bane, but 5) and `breath_stilled_until` 20 turns on, which 13e's grave breath must read (`World::wyrm_breath_stilled`).
- Letters thread at six only sets `letters_whole()`; the choice it opens is 13e's.

### 13b second half, 20 December (PR 83, save version 33)

Built: `keepers.rs`, `data/keepers.ron`, `data/text/keepers.ron`, `Story.keepers` (sealed mounds by field slot and mound, seals broken, letters shown, stones given this visit, fields marked), `When::Trust(n)` and the beats `keepers_mark`, `keepers_anchors`, `keepers_hold`, `Trader::Keepers` with `Building::GreyTent` (map letters `G`/`g` in `data/camp.ron`, pitched only once `counter_offer` has fired), `Deal::SealStones`/`Deal::Letter`, `ItemKind::SealStone`, `StructureKind::KeepersSeal`, `Job::SetSeal`, smoke hooks `game.keepers_line(""|"mouth"|"seal"|"letter")`.

- Sealing is done at a mound's mouth only. A vault door is not sealed: a vault is already shut until answered or forced, and nothing restocks or spreads from it. The stone is set with Use and seated by the long task; until seated it is a half-set stone that does nothing and can be finished later.
- A sealed mound: its mouth is blocked by the stone; restocking skips its rooms and burials; the rival gangs never pick it; its dead do not spread. Breaking the seal (Break or Pry, as a capstone) removes it from the sealed list and costs `broken_cost` 3 trust.
- Trust is reckoned, not counted up: min(sealed, 3) + min(letters, 3) - 3 x broken, held to 0 to 6.
- Letters are the journal's lore fragments whose id begins `sorceress_letter`. Two were written for this (`sorceress_letter_3`, `_4`); part 13c adds the rest of the letters thread.
- "False tombs" at trust 2: the keepers write a map note on every plundered mound of the field the looter is in, once per field. At 4 and 6 the beats write the anchors and the promise to hold the doorway to the journal; the anchors themselves and the keepers in the deep are 13e.
- The keepers are the tenth camp person; their tent and figure are new art (see `godot/art/ART.md`).

### 13b first half, 20 December (PR 82, save version 32)

Built: `Want` in `story.rs` (Kind, Copy, Jar, LordsPiece, Vault), `ErrandRow.teaches`, `Item.errand` (the errand a thing was flagged for), `ItemKind::BlackJar`, `Interaction::Lift` on a hand's jar while errand 4 is open (`World::lift_vessel`), `Deal::BloodRite`, rites `BindTheRisen`, `RedSight`, `BloodRite` (`RiteId::HERS`, never on scrolls; `RiteId::every()`), `Sorcery.bound_dead`/`red_until`, `World::her_thralls_walk()`/`kin_to_her()`, `patron_name()`, smoke hooks `story_line("hand"|"jar"|"piece"|"vault"|"walk N")`.

- Errand 4 wants the black jar of a hand lifted whole: the hand is left `broken` with no vessel, exactly as if the jar were smashed, so the hand beats still count it. A jar is lifted only while the errand is open; otherwise the jar can only be broken. A black jar is fenced like an urn when no errand wants it.
- Errand 5 takes the notable piece a barrow lord drops when destroyed (flagged on the drop). Errand 6 (handout, changed): a sealed vault with a room (not a plinth) in a field of the middle or far ring, opened by answer or force and left full. The handout said a shrine district, but shrine districts are tier 3 to 5, only maze fields have them, and about a third of maze fields hold no vault in one; any vault past the near ring makes the errand always possible. She pays her `pays` in the hundred of the vault's true worth: things lying in it at their true value, and burials still shut at their reckoned fence worth doubled. Her thralls empty it.
- Rites: Red sight is taught by errand 3, Bind the risen by errand 4, the blood rite asked for after four errands (`blood_rite_after`). Prices: Bind the risen by tier, a mark; Red sight Hard, blood and a mark; the blood rite Severe, blood and two marks, said only in the maze of the `deep_field`, and sets `Story.blood_rite`. A bound risen follows within two tiles and strikes adjacent hunters; it is let go on travel or when its day (8640 turns per degree of success) is out.
- Promised goods: what an open errand asks for has no bid from any trader and the sale is refused with her words.
- Strength effects: `walk_after` 2 puts a blood-bound in place of a shambler among single wandering arrivals; `kin_after` 4 makes `cult_mood` Friendly whatever the cult standing and makes blood-bound ignore the looter until struck (5 for the deep is 13e).
- Between errands she is `Waiting` (was: only after all of them).

### 13a, 20 December (PR 81, save version 31)

Built: `story.rs`, `data/story.ron`, `data/text/story.ron`, `World.story` (carried by the region's traveller), `Deal::Errand(n)` on the buyer's list, `Interaction::CopyName`, `legacy.ron` `act_bonus`/`most_bonus`, the smoke scenario `story` (hook `game.story_line(""|"fence"|"palisade"|"door"|"down"|"camp")`, `game.deal_with("patron", ...)`).

- The story is told only where the world has a region. The practice and lone fields (every older test and smoke script) tell none, so no older log or assertion changed. A story test makes a practice field part of a region with `w.region = Some(Region::new(seed))`.
- Beats are checked after every `perform`, which covers arriving in camp. A beat's `act` is the least act it can fire in; `opens` moves the act on. Beats that wait on 13b to 13e already have their rows and words and fire when their condition can hold: `counter_offer` (the keepers come to camp in 13b; for now the beat is a journal entry), the three `*_hand` beats (counted per field and hand in `Story.hands_down`, a hand counts once its jar is broken and it lies), `way_down` (the name whole, or `Story.blood_rite` from 13b), `last_tomb` (any level below the maze that is not the camp, which 13e adds).
- The first three errands were built here, not in 13b, because the act 1 beats wait on them. Pay: the mask at 100 in the hundred of its true worth (twice the fence's 50), at least 40 silver; the jars the same, at least 30, with a scroll of Speak with the Dead; the copied name 60 silver. Each errand done is a point of the sorceress's strength. Errands 1 to 3 do not yet teach her rites, and errand goods can still be sold to the fence while open: both are 13b.
- The marked door is a `Tablet` set diagonally beside the mouth of a mound of a near field (never in front of it, so it never blocks the way in), placed when the third errand opens in a near field or on coming into one. Copying takes 20 turns and needs light; it gives part 0 of the name, the guaranteed source of 13c.
- The dead that follows (`first_whisperer`) is an ordinary whisperer with no district, so it never stops at a district's door. Sent away at camp or by the witch, it comes back under its own name the next time the looter goes under the ground.
- Journal entries that are not fragments of `lore.ron` are entries of `data/text/story.ron`, by id; `World::journal()` reads both.
- Act progression: tavern talk draws the story rumours of `rumours.ron` up to the act reached; the testament fragments stay by tier; the next looter's bonus is decision 9.6.

### 12d part two, second half, 20 December (PR 80, save version 30)

Built: `data/tombs/tithe_gate.ron`, the things `Bowl` and `Vessel` and the puzzle `Tithe` in `tomb.rs`, `World::borne_worth`, the test-script hook `game.lay_tithe()`, `[terms]` filled in every tomb's words (the Mother's Ear spelled a setting name).

- The Tithe Gate is a large socket in maze and deep fields of the middle and far rings at tiers 4 and 5. The tithe is a tenth of the true worth (stones named) of the gift plus everything the looter carries, worn and packed. What is laid in the bowl is destroyed whether it is enough or not; the third short tithe wakes the two stone clerks (shamblers). Coming in with little and paying little is a fair answer, and the words over the gate say "no less".
- Where the field has a hand of the lich, its jar is moved into the vault, unhidden, and the hand's `vessel_district` follows it. Where it has none, the spot stays bare floor. The hand's tests now tell the field the gate lies elsewhere so they keep the hidden jar.
- The vault's coffin is a priest's (the reckoner), not a king's: with a royal coffin, tier 5 districts went over their band (median 27,544 against 12,000 to 24,000); with a priest's the median is 20,370.
- The snare test that looks for flooding rooms in far fields reads four seeds (3, 7, 11, 15) instead of two: the far fields of seeds 3 and 7 lost their flooding rooms when the gate changed which sockets they cut.
- The smoke scenario `hand` (seed 7, far) now finds its jar in the Tithe Gate's vault: it pays the tithe with `game.lay_tithe()` and breaks the jar there; a field with no gate keeps the old search for the hidden jar.
- Milestone 12's done line (a second looter takes back the first one's sword) has stood since PR 73. Milestone 12 is done.

### Hunger and thirst, 20 December (PR 78, save version 30)

Built: `provisions.rs`, `data/provisions.ron`, `World.larder`, `Health.hungry`, thirst on the character (a check modifier), the smoke scenario `provisions`.

- From the Rules reference: a ration eaten once a day gives 4 stamina at once; a day without one halves the pool the next morning. The halving lasts until the looter eats (the reference does not say how long).
- Thirst is new: a point off every check for each dry dawn, to 3. Hunger wounds after the third hungry dawn, thirst after the second dry one, a light wound a dawn.
- At a dawn away from camp what was not eaten or drunk by choice is taken from the pack, so carrying supplies is what matters and no one starves for want of pressing a key. In camp the looter eats and drinks with the camp and every skin is filled at the well; trail days are days away.
- A waterskin holds four days' water (`Item.fuel`) and is filled at any standing water or bog. Every looter sets out with a ration and a full skin.
- Hired hands look after their own food.

### Combat probe, 21 December 2026 (save version 48)

Added [five repeatable practice fights](combat/README.md) for interactive comparison and the `combat` smoke run. Open grass and a fixed seed isolate the attack poses from darkness and generation. The game receives ordinary keys after setup. A separate save folder and in-memory default bindings protect the player's campaign and key file. The probe alone keeps the last action's events, so the record survives the nine-line log limit. The world, rolls, sprites and save format are unchanged.

Still owed are event-driven facing and timing, distinct impact cues, ordered replies and a review of the balance estimator's treatment of grazes. The report records the baseline before any of those changes.

### Combat feedback, 21 December 2026 (save version 48)

The [five fights](combat/README.md) now show each strike, its result and the reply in order. The core records the participants, visible tiles, pre-blow hits and outcome alongside the roll. A blow keeps its place even when a shot provokes another attack. The resolved outcome distinguishes a miss from a blow that armour or stone stopped. Damage below zero displays as zero. The same rolls, damage calculation, clock and stamina rules still apply.

Godot animates the last action on its own clock. Each new action replaces any unfinished pictures so fast input remains immediate. The red square keeps its targeting meaning. A gold chevron identifies the attacker, and the defender reacts at the original tile before stepping away or leaving remains. The horizontal sprite strips use movement and a directed trail for blows due north or south. Unseen attackers give away no direction. The log and HUD update immediately so players can make the next decision without waiting.

The snapshots belong to the event stream and never enter a save. The estimator's treatment of creature grazes remains a separate balance task. The speed and legibility of long exchanges still need player feedback.

### Magic probe, 21 December 2026 (save version 48)

The [magic probe](magic/README.md) compares ten cases, from studying a scroll to a rite that reverses in a lit crypt. A mage uses the actual rites screen in each prepared scene. Fixed seed offsets produce failures, a critical and a reversal without forcing rolls. Shared controls and capture code let both probes record the same stages again after a rendering change. Magic gets its own save folder and a readout of the check in the guide. Comparison captures hide the guide to show exactly what the player sees.

The core, prices, timing and animation code are unchanged. The main gaps for a future pass are showing the price apart from the effect, the path to the original target and the duration or allegiance of lasting effects.

### Light on sprites, 21 December 2026 (save version 48)

The renderer and sight now share the same shadowcasting for flames, lamps and corpse-light. The renderer keeps the two strongest distinct sources at each visible cell to limit the cost of overlapping lights. It computes the falloff at each sprite pixel so the pool of light crosses the floor smoothly while closed doors still cut it off. Camp keeps its painted glow. Daylight, remembered ground and magical darkness retain their previous appearance.

The shader reads edges and highlights from the existing painted sprites. Bright trim catches sharp reflections and stone takes a softer light. This estimate preserves the original sheets, though a bright painted surface can sometimes shine like metal. [Torchlight in a great barrow](play/torchlight.png) and [corpse-light in the magic probe](play/corpse_light.png) show the two palettes. Flame movement uses the shader clock so it spends no turns and draws no random numbers. Sight, fuel and saved data are unchanged. The strength of the flicker still needs player feedback.

### Cast shadows, 21 December 2026 (save version 48)

The [oil lamp](play/lamp_shadows.png) casts the looter's shadow away from the hand that carries it. [Corpse-light](play/corpse_shadows.png) floats above the centre of the tile. The same light must reach a figure and the floor beneath its shadow. A second light softens the shadow, and walls, closed doors and unseen ground cannot receive it. Daylight and the painted camp keep their old appearance.

The new layer projects each sprite's silhouette from its feet onto the floor. The shadow widens and softens with distance. Figures share their pose and facing with combat playback. The looter casts one body outline to avoid counting the overlapping layers of armour several times. Only raised furniture casts a shadow. Flat details, fallen bodies, wraiths and mourning shades are left out. Both shaders now read the sprite frame bounds in normalized coordinates so their samples stay inside the current frame on OpenGL and Vulkan.

These are short two-dimensional projections. They do not model the height of walls or the shape of individual pieces of equipment. The simulation, sight, saves and random streams are unchanged. The shadow strength in crowded rooms still needs player feedback.

### Magic feedback, 21 December 2026 (save version 48)

The [magic probe](magic/README.md) now records the flight and impact of a rite. One unsaved cast event captures the actual payment after perks and criticals, the target tile, the immediate result and the miscast when one occurred. The renderer can show a hit before a wight steps forward without interpreting log text or rolling again. Refused actions produce no cast. The map uses the existing empty-hand pose.

An action interrupts the animation immediately. Otherwise the rite plays before any answering strikes. The clock, status bars, sound and lighting still update when the action resolves. Shroud wisps, allied chevrons and duration labels read the world each frame so no timer is saved twice. No rules or save migration changed.

### The Oath at Dunmere, 21 December 2026 (save version 52)

The king's private audience replaces the three opening text cards. It plays once on launch, even with a save. Returning from play goes straight to the menu. Esc skips the film, and the menu's Prologue entry replays it. The player releases the film on skip or completion so the title theme has the room to itself.

The original 4:3 film uses Godot's Theora player and a single speech and music mix on Voices to keep the performance in sync. The horn call opens the audience and returns with brass and timpani for the title. Independent frames prevent the blocks of false colour seen in the first encode. The film is a finished media asset. Its [MIDI score](../music/midi/mus_dunmere.mid) is included for editing. No rules or saves changed. Separate speech and score controls would need separate tracks.

### Two prologues, 21 December 2026 (save version 54)

The Prologue menu offers the scored, illustrated story of the old pact alongside the king's audience. The illustrated tale comes first in the list and keeps its original account of Maelis. The audience still plays on launch. A single player fits each picture to its own aspect ratio so the tale's lettering fills the widescreen page and the audience keeps its 4:3 framing. The title theme continues while choosing and stops when a film begins. Esc returns directly to the title. No rules or saves changed.

### Three families of rite sprites, 21 December 2026 (save version 48)

The [18 rites](magic/README.md#what-appears-on-screen) share three small animations. Black fire and rites of concealment, sight and seals use Black Sun. Work with the dead uses Gravefire. Rites of blood, bodily strength and severing use Bloodthorn. These are visual groupings only. Prices, targets, timing, rolls and saves are unchanged.

The [strips](../godot/art/ART.md#rite-animations-in-magic) use six inks each on the actors' pixel grid. Keeping the silhouettes small leaves faces and neighbouring tiles visible. A trail grows from the hand only for a successful outward effect. The impact follows the target's recoil, then stays on the original tile as the actor moves. The remaining question is how well players can distinguish the three families at their usual zoom.

### Mist on the moor, 21 December 2026 (save version 57)

Two banks of [morning mist](play/mist.png) drift across the turf at different speeds. Both use one ten-colour painting on the ground's pixel grid. The lighter strands catch the wind and the [night mist](play/mist-night.png) takes its colour from the sky so a torch still stands out.

The renderer samples between the centres of cells in the looter's sight map. That lets the fog close behind a mound and soften the boundary without losing the last visible square of ground. The wind advances on the display clock. Sight, actions, random streams and saves are unchanged.

The first pass left figures above the banks. At Petr's request, the mist now covers everyone on the moor. Distant clothes and weapons lose colour along with the ground underfoot. Targets, health bars, warnings and combat text stay clear so the player can read a fight. The cairn test compares the gold on the same distant figures with and without the mist. No rules work remains.

### A voice at the edge of the light, 21 December 2026 (save version 53)

A Whisperer can be a servant of the Hesk wizard-kings, one of the Bronze Age dead who lived before the Wyrm, or a recently slain adventurer. Each has three possible lives. The last can also be a previous looter whose death the field still remembers. Their name, background, cause of death, last weapon and resting place come from the fallen record. Spared and buried looters are excluded. [The portraits and poses](play/whisperer-faces.png) show the three eras in that order. The revised sprites share the proportions and outlines used for the living. The feet dissolve into wisps and the little light in the eyes survives. The courtier is pale blue, the river ghost green and the adventurer violet. The same treatment applies to the eight former looter silhouettes. A still figure at the edge of the light turns to speak. We use 20 to 28 percent opacity at rest and 46 percent during speech, with a higher contrast option. The face emerges as the looter comes to know the dead. A friend whose request has been fulfilled shows the clearest portrait and still looks spectral.

Press D or click the apparition to [talk](play/whisperer.png). The key can be rebound for play in the dark. Reading a page is free. Committed answers go through the action log, take no time and preserve outstanding work. Questions wait in the conversation so that a wound, a meal or the sight of a body never opens a window during a fight. A separate deterministic draw for the ghost’s biography keeps later rolls for fights and loot stable. Questions share the ordinary whisper schedule so an unsolicited question never replaces a warning. The ghost remembers the journey. Trust changes the reliability of advice and can earn an occasional scouting report. Attachment can bring the dead home. Resentment from cruelty, salt, a broken promise or binding makes them less reliable. The player learns how the ghost feels through the words it chooses.

One companion at a time can ask for a promise. Each story needs two acts in the world. The courtier wants a name restored at a grave and spoken in daylight. The first dead seek the old riverbank and a cold hearth in darkness. The adventurer wants a witness at the place of death and a remembrance at the alehouse. The living can keep the company of the dead or release them for good once any binding is undone. Parting eases dread and softens one later fright.

Save 53 carries the relationship with the traveller. An object claimed by the dead gets a new item number when changing fields and keeps its original grave. Older saves and replay starts retain the existing follower’s name and binding. We assign those ghosts a court life because older saves recorded no era. The decision still needing play feedback is how often a question should come and how far a player should have to look to see the figure against different floors.

### First public build, 21 December 2026 (save version 57)

The tag is `v0.8` and the Windows and Linux downloads use that name. The version 48 candidate already occupied the `v0.8` test folder, so the release save uses the full workspace version, `v0.8.0`. The test loads both and takes a turn in each. The release notes link directly to the two builds and the quick start explains Radnar’s offer. We still need feedback from first-time players.

### Fullscreen on the release runner, 21 December 2026 (save version 57)

The first Linux opening check reported windowed mode under bare Xvfb. The runner now starts Openbox and checks that the window manager is ready before the same fullscreen assertion runs. A maintainer can ask a fixed workflow to publish an existing tag without moving it. Windows, Linux and the notes all use the commit resolved by the first checkout. Ordinary trial runs on branches still keep their builds as artifacts. No game code or save data changed.

### Returning looters and camp life, 21 December 2026 (save version 58)

Radnar walks up on a clear route to the looter, including through the tent flap. He waits for menus and long actions and can change course when the looter moves. The walk and the conversation spend no game time. Lessons still cost 10 silver. Directions depend on where the looter stands. After a refusal or a finished trip he waits east of the alehouse door. Questions about rites and people are free. The trip and the advice have separate dialogue so a returning visitor never has to buy the guide twice.

Regional saves from before version 56 get a pending invitation. Versions 56 and 57 used the same state for an old save without an invitation and a refusal. Keep a refusal found in a matching replay and preserve paid lessons. In the absence of an answer the owner chose one new invitation, even though a few looters may have heard it already. An invitation waits for camp. From version 58 a refusal in the save is sufficient.

The first conversation with each speaker offers a personal question. Keep trade, story, parley and service choices available on that page. Record the meeting through an action only when the page is shown. This keeps menu queries harmless and replays faithful. Each crew, passing traveller and ghost has an identity, with common text for each kind. An older save starts with a blank meeting history because it had none. The offline Dialogue desk edits the text in place in the RON structure, preserving identifiers, checks and comments. The debug game can read an edited introduction on restart. Other changes need a rebuild.

Visible burglars walk by the trail and every fourth mound, on clear stretches only. Their positions depend on the turn and their accounts on the visit, field and route. This lets older fields gain travellers without rerolling anything. The map shows only those in sight. The same bargains, employment and stock limits apply on both sides of the trail. Varashi shows her terms and combat values at the post and her remaining hits on the Orders screen. Existing companion damage and mortality rules still apply.

The home bed confirms a free night through to dawn and restores stamina. Bleeding prevents sleep. Paid lodgings retain their other benefits. Hunger and thirst already apply out in the field. They now lower mood by one and two points per dawn respectively. Food, drink and rest have separate grades. Only improvements on a day's previous comfort earn more, so repeated meals cannot buy unlimited mood. Mood runs from minus five to five and is displayed on the character sheet. It has no effect on rolls. Version 58 appends the looter's meetings, mood and daily comforts after the goods ledger. They travel with the looter and reset for a successor. Still to assess in play are the frequency of encounters around mounds and whether mood should later affect other rules.

### The first mask and the buyer’s guard, 21 December 2026 (save version 58)

The owner chose to open the first errand on a successful return with a burial mask, even before 200 silver in sales. Keep that threshold as a second way to receive the summons. The first matching mask is reserved for the buyer across sales, bartering and payments in kind. Other masks can still be sold. A porter counts on arrival, but the buyer takes the item from the looter’s own pack. The guard approaches after other conversations and offers the way to the pavilion. A journal entry records the meeting so saving during the walk preserves the invitation and hearing it once settles it for the camp. Existing worlds with the first errand open also qualify.

The owner set Varashi’s Defence to 15. Use her contract identity for combat rolls and the same value in the hiring preview and orders. Ordinary men-at-arms keep Defence 12. Neither change needs a further save field.

### A hill, the shovel and rival expeditions, 22 December 2026 (save version 59)

New fields place their most valuable intact barrows together on a round hill. Smaller graves follow concentric rings, with arcs at the long ends of the rectangular moor and a robbed cairn near the trail. Keep the existing profiles, count ranges and mixture of ranks. Reserve space for authored tombs before the other crypts spread. The map and the ground share the same turf, lit bank and outer course of stones. There is no movement penalty on the slope. Existing fields keep their original ground and a field generated for the first time uses the new layout.

The shovel works from any edge of a mound with a buried door. Progress belongs to the real door, which is remembered on the map when it opens. W and right-click are explicit choices so walking and ordinary use remain quick. Away from camp, each fresh square of grass, path or bare earth allows one completed search for a small find. Start with 12 base turns, two stamina and a three percent chance. Put the item on the ground so the ordinary pickup and share rules apply. Search the stone with E for hidden doors. The extra layouts use a separate random stream. Try them in 45 percent of cairns, 25 percent of other crypt chambers and 12 percent of maze rooms, subject to the room fitting.

Keep the 40 turns at a lid and the 35 percent chance of a mound attempt per established crew. Set the first tuning pass at 15 percent turned back, 25 percent partial and 60 percent full. Leave real tools or goods for those who come after. A partially looted crypt stays in play. Crews respect a dig in progress and can tell the next crew about it. A sold secret is still an immediate lead. The independent roll for cleared rooms keeps its original table.

A crew of at least three has a 12 percent chance to announce a descent into a maze district with a suitable room. Store the room before the trip so saving cannot change the destination. Visiting it first foils the attempt. Otherwise the existing 50 percent risk of losing the crew applies before rolling the surviving crew’s haul. Keep six recent stories for the field, available in the journal and from the keeper, burglars and friendly crews. The simulation also carries live gangs’ reports back to camp. Keep raid history, dug ground and the hill in each field’s save. Revisit the rates after playtesting competition for early finds.

The new arrangements exposed halls without usable guard posts and a simulated looter unable to leave a darkness vault. Select a hall with room for its guards and let the campaign looter put the torch out to open the exit.

If a crypt falls short of its size after the ordinary sockets run out, try a side chamber against a bare wall. Preserve the walls of pictures and authored tombs. A separate stream places ancient roads and monoliths on clear ground between mounds, favouring nearby cairns. Start with one broken stretch per six mounds and one stone circle, arc or avenue per fourteen. Keep the trail and entrances clear. Leave gaps of one to three tiles in the paving so a player can distinguish it from the camp path.

Ysveth keeps two sentries at the pavilion. One stands beside the flap and the other stays with her under the roof. They step aside to keep the entrance open. The messenger travels separately so that both posts stay occupied during a summons. Each has an introduction and a repeat greeting, recorded through the existing meeting system.

Restore saved bindings with the same swaps used by the options screen. If a returning player already walks north on W, digging takes the vacated arrow key. This keeps the rest of the player's controls intact.

The new field layout changes what the scripted looter finds. The chambers run uses seed 10 (19 since the bigger tombs got their new shapes) for all five chamber pictures and octagons in all three sizes. The deep run uses seed 8 so the looter has light to see, free and question the blood-bound. The map walk follows a quiet passage on seed 7 so approaching dead do not interrupt the return trip. All three keep the original checks.

The night mist check needs distant figures in sight. The cairn in the new layout can be empty, so the chambers script places a torchlit pair at the edge of sight after the usual night checks. Keep the same brightness comparison and threshold. This affects the scripted test only and keeps save version 59.

### Burial customs and false graves, 22 December 2026 (save version 60)

The owner asked for warrior, priest and gemstone cairns and tombs with separate rolls for wealth, traps and a hidden true coffin. Keep the builder's rank and the size of the mound. Warrior and priest burials favour their usual offerings. Gemstone graves draw from freeholders and nobles who can afford the stones. Family, merchant and royal customs cover the other burials. Give the whole crypt one custom so its smaller graves tell the same story. Keep authored tombs and the districts below on their own tables.

Roll wealth independently of the defences. Meagre burials keep six rolls in ten, modest burials use the old count and rich ones have a six in ten chance of one extra roll. The owner asked to leave balance alone. Keep each rank's existing chance of a notable find in every burial. The field valuation uses the same rules as opening a grave. Crews estimate an unopened burial from its expected offerings. A true rumour of riches excludes meagre graves, and a false one excludes rich graves.

Read the burial type at the entrance and on the map. Carvings on entry and examination tell how much was offered and how many defences the builders set. Robbers may already have taken the goods. Rummaging through a false grave still gives the clue if the robbers got there first.

Keep spent traps and the guards on puzzle vaults. Give ordinary intact crypts a chance of no live traps, at least one, or at least one per chamber plus one where the floor permits. Count again after puzzles so a ward earns a warning. Use fresh streams for customs, traps and false graves so a roll for treasure cannot move the hill.

Try a decoy in 24 percent of eligible principal burials. Leave special prizes and trapped lids alone. Give the false grave a single silver coin as bait so even a hurried robber can take something. Put the original burial in a coffin beneath the floor or behind a wall in the same room, with a square beside it to search. Nothing blocks the passage. Opening the false grave gives a bearing that Examine can repeat. The looter may find the real one first. The false grave yields neither burial cloth nor a spirit to question. Keep both identities with the field so a save during the search changes nothing. Earlier fields retain their original contents. Revisit the rates after players report how often they follow the signs.

### Wall caches and sealed side chambers, 22 December 2026 (save version 60)

The owner asked for loose masonry, plastered niches and rare sealed side chambers. Give them a separate roll after ordinary passages and false graves so existing doors, decoys and loose finds keep their places. Use one attempt per eligible room, with smaller chances per room in multi-room crypts and maze districts. Keep whole-room paintings, puzzles, flooded rooms, occupied wall tiles and shafts clear. A failed fit leaves the room as it was.

Search reveals the hiding place. Sliding the block out costs a turn and makes noise. The plaster comes off during the search and going through the bones takes the usual two turns. A small possession or purse fits the stone hollow. A niche has an offering with a chance of silver. Neither gives a mouse or map cue until found. Existing containers, wall tiles and opening states record what remains, so the save format stays the same. Previously generated fields keep their layout.

Give the sealed chamber a freeholder, warrior or priest with the local burial customs, even if the outer grave has been plundered. Put a bone-walker on guard in a quarter of these chambers. A separate fifth of the roll can put a bow under the lid where the local trap rules permit. Count these traps in the signs at the entrance. Leave side chambers outside the rooms simulated crews strip. Camp restocking leaves an unseen side burial quiet so it cannot draw extra guards through the wall. Check the rates again after players have searched the outer cairns.

The campaign looter used to pass over every cache and ignore the clue at a false grave. Let it check lids where the entrance warns of traps, try to disarm what it spots, search beside an open stone coffin and follow the same bearing as a player. It pays the turns and makes ordinary Detection and Crafting rolls. If a trip found the field bare and the looter could not afford a new trail, try the plundered mounds for overlooked finds. Keep the existing haul, time, mortality and campaign checks.

### Storied masks in small burials, 22 December 2026 (save version 60)

The four-field economy check after the side chambers put the 90th percentile for tier-one barrows at 444 silver, above the 400 limit. Both a freeholder's urn and a freeholder's sealed side burial held a storied silver mask. Give commoners and freeholders bronze storied masks at tier one. Leave richer burials and deeper tiers in silver. Keep the chances of a storied find and of a mask, the buyer's errand, the placement of rooms and the order of rolls. Already rolled masks keep their metal. No save change.

### A passing glance and the unquiet dead, 22 December 2026 (save version 61)

Use the same Standard Detection roll as a glance at a creature, with the usual light and injury penalties and −2 in passing unless the looter has Eye for Stone. On entering sight within two tiles, a loose stone, plastered niche or secret door gets one roll. A success interrupts travel, names the direction and marks the tile in gold while visible until opened. A miss is silent and leaves the usual Search available. Keep both checks and marks with the field so pacing and reloading cannot buy more rolls.

Each occupied mound keeps a disturbance score from 0 to 100 and its own ten-turn clock. Use the actual noise carried from the looter and hands, one point per started three above quiet. A sound cue or a defender's cry cannot start a chain of awakenings. Add four for plunder and eight for damage, on top of the noise. Warn at 50. Roll every ten turns spent inside, even during long work. The chance rises linearly to the tier's ceiling in `data/disturbance.ron`. Spend 25 on a successful rising. Pick reachable floor all through the crypt so a sealed room stays sealed. Give the looter a turn to react.

Mourning shades take the light and resist ordinary steel. In early trials they killed too many starting looters. In tiers one and two, make three quarters of awakenings ghosts and give every ghost appearance, including a wandering shade, the owner's 2 in 100 chance of a mourning shade. The other 98 are poltergeists. Leave deeper ghost tables alone. A poltergeist lasts nine turns and throws once every three. Give it a clear line of sight and a light loose object within eight tiles. Move the actual item to the looter's feet so it keeps its value and can be retrieved. Leave keys, quest goods, masks, containers and burning lights alone. A bare floor supplies stones or bones. Each throw adds one Dread. Cover, salt and magic give the looter ways to respond.

The campaign looter now compares specialist and fence bids. It breaks off the walk to a grave on seeing a lord it cannot counter or suffering a serious wound. If a hunter prevents lifting a gate, let time pass or fight instead of repeating a free refusal. Keep the existing campaign limits. Check disturbance and the time to escape a haunting with players after release. Earlier saves and replays get quiet cairns with unused glances.

### The three schools and spilled liquids, 22 December 2026 (save version 62)

Added thirty spells and a ninth background. Z lists the old rites, the spells a looter knows, servants and their kit, amphoras and the writing carried. Aimed actions are free until confirmed. The same action runs from a click, a key or a replay. The rules, names, prices and timings are in the five new pairs of RON files for spells, arcane magic, blood magic, necromancy and liquids.

| School | Basic spells | Advanced spells |
| --- | --- | --- |
| Arcane magic | Wind Blow, Fire Hands, Spell Shield, Mistform, Wizard's Light Orb, Phantom Footsteps | Black Fire, Chain Lightning, Wall of Force, Telekinesis |
| Blood magic | Blood Lance, Siphon Life, Ironblood, Blood-mend, Borrowed Strength, Blood Memory | Boiling Blood, Crimson Eruption, Blood Mirror, Red Sight |
| Necromancy | Grasp of the Grave, Shroud of the Dead, Raise Dead, Assemble Undead, Speak with the Dead, Borrowed Eyes | Death Knell, Corpse Explosion, Last Service, Pallbearers |

- Kept the eighteen existing rites and their Witchcraft checks so old characters, lessons and story choices still work. Each rite now names its school. A known equivalent grants the corresponding spell where the two share a name. The three school ratings live alongside the original character sheet so existing builds keep their eighteen skills and budgets. Mages, sorcerers and necromancers begin at 4 in their own school with three spells. Other ratings begin at 1. Camp training follows normal skill costs. Advanced spells require 3. Blood uses Willpower and the others Wisdom. The protections at 4 and 6 use the casting school.
- The witch sells reusable books and single-spell sheets. Exclude these four rows from the gate’s cheap and dear draw so adding lessons leaves the existing supply market unchanged on the same seeds. Haggling and scarcity still apply. A share of the existing writing budget produces sheets without changing the generation stream. Advanced sheets occur from tier 3. Red Sight stays with the sorceress. Reading takes 100 turns and uses Lore. A failed page can be retried after another expedition. Learning or fumbling consumes a sheet. Casting from one spends it even on a failed roll. A refused target spends nothing.
- Wind can slam bodies into stone or smash pottery. Mist crosses occupied tiles in one move and reforms on legal ground. The shield checks a landed blow before a grab or wound. Chain Lightning uses armour as a proxy for metal where a creature has no equipment slots. Telekinesis fetches loose goods, works a mechanism or takes a second tile for a throw. Critical walls shorten to three tiles if five will not fit.
- Blood magic uses actual wounds, stamina and creature hits. The mirror shares damage after armour. Bloodless bodies give no blood. Crushing wounds leave a pool that can fill an amphora. Eruption consumes its source on the attempt and exhausts the area for ten turns to prevent chains.
- The necromancer keeps cut parts in a separate kit. Harvest takes five turns with a blade and preparing a body takes fifty. Ranks 1, 3, 5 and 6 allow one, two, three and four temporary servants. One assembled companion can travel with the looter. Its recovered heart permits rebuilding without another mark. Borrowed Eyes can steer a servant or use a placed skull. A hit ends the watch. The bier carries loose goods and one corpse and unloads on breakup, expiry or return to camp.
- An amphora pours or breaks over a three by three area clipped by obstructions. Water washes away other spills, puts out flames and conducts lightning. Oil takes precedence over blood and burns across connected tiles. Blood records a witness and a short trail. It ages through fresh, wet, drying and dry stages. Only a natural pool can be collected, so a thrown vessel cannot multiply its contents. Intact vessels keep their trade and puzzle uses.
- Additional bodies left for necromancy carry no empty inventory. Each can be raised or harvested without diverting looters or suppressing later loot on the same tile. A scattered rat pack leaves no body.
- The version 62 tail follows the version 61 cairn record and adds school progress, effects, parts, allies and field liquids before the action list in replays. Old saves get empty state. A spell sheet and a filled amphora use the existing item contents field. The new actions, item kinds and background follow the existing saved variants. Balancing the new prices, durations and companion load limits still needs play over full expeditions.

### Twelve prepared rites, 22 December 2026 (save version 63)

The three schools each have a minor rite, two greater rites and a grand rite. The thirty spells keep their own casting and study rules. The player guide in [docs/magic/rites.md](magic/rites.md) gives the recipes, tools, times, prices and effects. The pairs of RON files for rituals, the ritual kit and arcane rites hold the new rules and words.

- Z shows the cost before spending anything. Tab shows the kit. The witch supplies tools, dry ingredients and empty vessels. The well offers a dearer way to buy them when marks close the counter. This keeps the final descent possible. Dust, thread and candles can also come from silver, gold, cloth and wax. Blood comes from actual pools in the field. Preservation leaves an empty amphora.
- Preparation is a job so enemies keep moving while the looter works. Spend materials on starting and check the site again on completion. Interruption costs the materials. Roll Witchcraft with the school attribute and a point for each two ranks. Keeping separate payments for the roll preserves the existing perks, critical discounts and miscasts. The two rites that cost an attribute need a specific choice and confirmation. A ritual cannot take a score below one.
- Eternal Flame attaches to a real vessel or brazier. Ward the Threshold tests both doors and stair pursuit. Sever the Thread uses the curses, haunted possessions and bindings the game can record. A waiting circle can free a thrall. Unseal leaves traps armed and respects the story gates. Those limits keep clues, traps and the final quest useful.
- Scrying reports bodies even behind walls. Blood Pact stabilises the dying once and ends on returning to camp, including a forgiving recovery. The Blood Rite works both at the descent and in the last hall. Keeping the two uses on the same lesson avoids making the ending depend on a second manuscript.
- Name the Dead reads a burial and its lid. A bound whisperer scouts. Bind the Risen waits for a suitable creature, so the looter can prepare the trap before a fight. Water spoils a circle. The Long Sleep checks for eligible dead before starting and before payment so an empty chamber cannot cost an attribute.
- Old IDs still identify scrolls, lessons and recorded actions. Corpse Light becomes Eternal Flame. Black Fire joins Sever the Thread. Blood Mend, Red Sight and Borrowed Strength become Preservation, Scrying and Pact. Grave Sight and Speak with the Dead join Name the Dead. Shroud joins Bind a Whisperer. Still the Restless and Call the Bones join The Long Sleep. The remaining lessons keep their names. Duplicate pages give one entry. Pre-existing spell grants remain, and new lessons give only the rite. Completed errand teachings stay available to successors because the same errands cannot be repeated. The historical action and practice cases remain for replay and animation coverage.
- Save 63 appends the rituals record after magic in worlds and before the action list in replay starts. The kit, lessons, pact and scrying travel. Wards, waiting circles and bound actors belong to the field that owns their coordinates and IDs. Tests cover version 62 worlds and replays, prices and sacrifices, travel, the three schools, the supply kit and menu selection. The rituals run checks all twelve names, supplies, declining a sacrifice, stopping work and lighting an eternal flame.

Still owed is balance from full expeditions, especially ingredient supply near the end, how often a circle survives preparation and how often players choose to sacrifice an attribute.

### A busier alehouse, 22 December 2026 (save version 64)

The keeper serves thin broth for half a silver, a hot meal for one and roast mutton for four. Poor food costs one mood, good food adds one and fine food adds two. Keep the existing daily best in each category so a better plate upgrades a meal and repeated orders cannot buy unlimited mood. A positive mood adds one to skill checks and a negative one takes one off. Keeping the modifier at one point lets the player see it on a roll without overwhelming training. The menu shows the result before purchase. The camp table still feeds everyone and the road still takes a toll at an unfed dawn.

Two silver buys a wooden mug with beer, one refills it and four fills an empty waterskin. The last serving returns a normal empty skin. Beer gives comfort. Water remains necessary for thirst, spells and rituals. Camp no longer secretly fills skins each turn. The keeper offers free water and a wash tub for spare water, so someone starting with a full skin can choose beer. An empty skin can also be filled at the well without a trader.

Drink and dice takes one hour, 360 turns, whatever the stakes. The ordinary clock runs first so a brawl on the last throw cannot bleed the looter through the preceding hour. Development points, bets, debts and sore heads still apply. A late round may cross dawn but only deliberately sleeping grants overnight recovery.

Ten passing burglars take turns at the taps, draw water and retire after dark. Two use the inn bunks and eight use individual bedrolls. Keep service counters open for late arrivals. Each visitor starts with an empty skin and fills it once per day. Purchases come out of that visitor’s daily trading budget on arrival. The clock and fixed paths determine their movements, spending and greetings so a reload cannot duplicate a charge or move a sleeper. Hired walkers leave the circuit.

Save 64 appends two item kinds and one keeper deal. Old meals keep their ID. Derive the check modifier from saved mood and preserve old water levels. The original 0.8 saves still have their own fixtures. Balance of the meal prices and check bonus over long expeditions remains for playtesting.

### The clock and natural wound recovery, 22 December 2026 (save version 65)

A day begins at dawn. The status line, Continue, the death report and the fallen list show the day and one of twelve named periods. The road uses the same names at the actual time of arrival. Hours and minutes describe travel, delays and rounds of dice. Combat, light sources, spell durations and diagnostics keep exact turns because a single action can matter. The existing five light phases still govern the sun, the inhabitants of the camp and pursuit. Dusk and evening line up with fading light and darkness.

Each light wound closes after a full day of game time, measured separately from the tick it was inflicted. This prevents a last-minute injury from disappearing at dawn. A bandage still removes the check penalty straight away. It leaves the original healing time in place. A wound made serious loses its deadline. A serious wound reduced to light gets a fresh day. A draught or the bonesetter can clear a wound sooner. The character sheet shows the next expected recovery, and a message names the healed location.

Save 65 adds the looter’s deadlines at the end of each world and replay start. Existing light wounds in older saves start a full day from the saved time as no earlier injury date is known. The deadlines travel with the looter to other fields. An heir and a looter rescued in a forgiving world leave the previous list behind. No change to release numbering. Playtesting can determine whether a full day offers enough reason to pay for immediate treatment.

### Wound care, rival journeys and Bogwalkers, 22 December 2026 (save version 66)

A bandage halves the remaining recovery time, rounded up to a tick. This preserves time spent healing before treatment. Three full days from treatment turn a serious wound into a dressed light wound. Keep the dressing so the penalty and limp lift then and the last twelve hours take no further supplies. A long journey can cross both dates. An untreated serious wound keeps its consequences. The sheet shows the next change of each kind.

A crew announcing a maze room needs an open route from the field’s signpost. Search the moor, crypts and maze together, allowing ordinary doors and paired stairs. The crew leaves on the advertised outing, one step every two turns, so an unburdened looter can follow or pass. Reuse normal parley, combat and death drops. The looter can beat them to the room or stop the dig. Resolve the work once, leaving partial hauls where the dig took place. If the looter leaves early, the surviving, uninterrupted party can finish offscreen under the existing raid rules. Reserve travelling crews during restocking so nobody earns a second haul. A new leader takes over if the player recruits the first one. Match both leader and crew names, as two parties can have the same name. The leader waits for enough diggers to get past the stairs before starting work. Plans still follow field outings, so a change of date during a long descent cannot put a second copy of the crew at the trail.

Use each field’s outer mounds for the slow, low-level Bogwalker, including in the first field. Three start on the surface. Every 80 points of disturbance or two successful digs add one, and rain or fog can raise the total by two. Cap each field at twelve and count dead walkers against that cap to reward clearing a path. Keep spawns outside sight and away from the signpost. Roaming uses its own deterministic choices so idle movement does not spend combat rolls. A pursuing Bogwalker exposed a loop in the campaign driver. The looter now waits or fights when a pursuer prevents travel so time can advance.

Save 66 appends the field’s expedition state and adds Bogwalker at the end of the actor kinds. Existing worlds and replay starts keep their plans. Earlier treated serious wounds lack a known treatment time, so use the saved clock. Version 65 keeps elapsed light wound recovery and shortens the remaining time on treated wounds once. Older fields can gain walkers on the next surface action. Release numbering is unchanged. Playtesting should check how often crews get blocked and how dangerous the wet moor feels to a starting looter.

### Preparing 0.81, 22 December 2026 (save version 66)

Petr chose 0.81 for the update after 0.8. Use 0.81.0 in both Rust crates so the existing menu formatter gives 0.81. Godot uses 0.81 and the Windows file and product versions use 0.81.0.0. Keep save format 66 and record one fixture under the tag name v0.81. Both original fixtures stay in the compatibility test. The release notes and packaged instructions explain the changes to water, wound care and existing fields. Use an unpublished workflow trial to check both platforms before a separate tag push.

### States as icons, 22 December 2026 (save version 66)

Petr asked for buffs and debuffs as icons with a description of what they mean. Every state that helps, harms or changes the looter now has one, 79 in all: wounds, venoms, hunger and thirst, four moods, dread, light and darkness, load, pace, weather, the marks of sorcery, and every spell and rite that lasts. `World::statuses` in `status.rs` reads them from the live world each time it is asked, so nothing is saved and the save format stays at 66.

The rules supply every number in the text. A state that has no effect at the moment, such as a steady mood or full daylight, has no icon. Blindness hides the two darkness icons, because the one penalty covers both. No rule changed.

The icons are sorted worst first. They start beside the bars and go on in rows below. A green frame and an upward mark mean good, a red frame and a downward mark mean bad, and gold is neither, so the meaning does not rest on colour alone. The number in the corner is the turns left, in hours (h) or days (d) when that is long, or how many there are. Pointing at an icon shows its card. A, or a click on an icon, opens the whole list, which takes no game time.

The status line no longer repeats what the icons say. It keeps the two that need an answer at once, dying and being held. The text list of running rites under the bars is gone.

### The encyclopedia explains the rules, 22 December 2026 (save version 66, unchanged)

Petr asked for a better F2 index with magic, combat and cairns explained, and a review of the monster entries.

- **Index.** Nine chapters in place of one long list: start here, combat and survival, magic, cairns and the maze, bestiary, attributes and skills, items, the camp and the road, and the story. A chapter holds groups, and an article belongs to the chapter that names its group (`contents` in `data/text/codex.ron`). Chapters fold, and opening an article unfolds the index down to it. The two longest chapters, items and the bestiary, fold by group as well. The story chapter comes last and says that it has spoilers.
- **Pages.** New ones on combat, shooting, wounds, dread, noise and light, ailments, magic, the three schools, rites, servants, marks, cairns, their ways in, reading a cairn, burials, traps, disturbance, puzzle vaults, the maze and restocking. Each spell and rite has its own article with a stat box built from the rules.
- **Built from data.** Weaknesses and resistances in the creature boxes, perks in the skill articles (from `perks.ron`), and tables of spells, rites, materials, marks, traps, mounds, burials, districts, noises and lights.
- **Corrections to the bestiary.** The ghoul's numbness allows no check. Grave beetles follow the looter's own light, so putting it out loses them, and a lamp left in a side room does not draw them. The bog-dead are slow on land and in water alike. A buried mound takes 300 to 600 turns to dig out, not 900. Morale, instant kills and what spirits can be hurt by are now stated as the code has them.
- **States.** A page lists every state that has an icon with what it does and the article that explains it. The rows are in `states` in `codex.ron`, and a test asks for one for each `Status`.
- **Search.** The article called what was typed comes first, then titles, headings and the text.
- **House style.** The encyclopedia and the perk texts write about the looter and never to the reader. A test holds them to it.

### The king and his reward, 22 December 2026 (save version 66)

Petr approved a plan of three plotlines, built in six parts. This is the first. The prologue films are canon, so the game text now agrees with them: King Taranor is alive, there is no regent, and both daughters vanished from the castle of Dunmere on one night when a gate stood open. The proclamation, the soldier's letter, four rumours, the red tent's journal entry, the homecoming line and two endings were rewritten.

The proclamation always promised ten thousand stags, and nothing paid them. Now the king rides to the camp when his daughter is brought home and pays before the ending screen comes up. The silver and the hall in Dunmere are paid even if the looter leaves at once, so a stray key costs nothing. The hall gives later looters of the camp three more creation points, on top of the usual cap, because by then coin has little left to buy. The hand in marriage belongs to Maelis. She answers for herself on one Empathy roll at Hard, helped by a dead Wyrm and hurt by the blood rite.

What was said is stored as journal ids, so the save version stays at 66. A rescue that ended in an older save has the king come late, once. Still owed: whether the king learns which daughter opened the gate belongs to the last part of the plan.

### Leads and For Vergevil, 22 December 2026 (save version 67)

The second part of the plan, and the first quest anybody in camp gives. Petr set the outline: Varashi's lover Vergevil has to be rescued from a tomb, and then a remedy has to be found for what he was cursed with there.

- **Leads.** U opens the promises first and the old journal second, because an open promise is what a player looks up most. At most three may be open. A lead is written in the looter's own words, gives the days left where time runs, and rings its places on the map in red. The quests belong to the camp, so the next looter goes on with them; what a looter was told or felt for goes with that looter.
- **Talk as a tree.** `talk.rs` reads nodes from `data/text/leads.ron`. A node can wait for a stage, a fact, an earlier node, a visit, a class or the speaker's regard. A new quest adds nodes, never a second system. Node ids are hashed into saves, so renaming one forgets that it was heard.
- **Two halves.** Vergevil hid in the coffin of a dead man's wife, and the husband now takes him for her. Bringing him home starts ten days before he walks back. The clean cure is to bring the right wife, whose name he says in his sleep and whose grave the old diggers know. Breaking her coffin also ends it, lying down in it moves the place to the looter, and the red tent offers a thread that works at once and costs Varashi's trust. The witch's salve and Sever the Thread buy three days each.
- **The husband cannot be killed.** He goes down and puts himself together after fourteen turns, until there is nothing left to get up for. He never strikes at Vergevil, whom he takes for his wife.
- **No dead ends.** If the days run out there are six more to fetch him, with her on guard. If he or she dies the quest closes with its own words.
- **Rewards.** The step that got past Varashi's guard adds 1 to Defence with a weapon in hand, and the pair can be hired together for one and a half times her wage.

Save 67 appends `World::quests`, two states and one actor kind. Older worlds start with no promises, and Varashi asks once she has trained or gone out with the looter in this version. Playtesting should check whether ten days is felt as pressure, and how often a field has no grave to offer.

### The elven cup, 22 December 2026 (save version 68)

The third part of the plan. Petr set the outline: Radnar is half elf and lonely, he collects elven blood from cups found fresh in middling crypts, the looter learns to pour liquids from one vessel into another, and the ritual that should lead him to his mother's people shows that he is the last of them.

- **The cups.** Two in five crypts of tiers 2 to 4 have one, set down the first time a looter walks in, in a chamber nobody has entered. The choice is a hash of the field's seed and the mound's number, so no die of the simulation moves and old saves gain cups in the crypts they have not visited. 40 in 100 hold human blood, 25 animal, 35 elven.
- **Pouring is a rule, not a quest item.** Water, beer, oil and blood go from any vessel into any that is empty or has the same in it, one line for each on the right-click menu. Only blood from a cup has to be taught, because it does not behave like a liquid until it is spoken to. Blood keeps for a day in leather, spoils the skin until it is washed at the well, and in clay it is just blood.
- **He does not say what he is.** Before the third skin he says "my mother's people" and changes the subject. He is told by the smell that a cup was seen, so the quest starts with the looter coming home and not with a marker.
- **Lying to him.** Any other blood can be passed off as elven, once, with Bargain at Hard. If he believes it, the search leads to a carter and he stops talking about anything but oil and rope. If he does not, he pays nothing and thinks less of the looter.
- **Ysveth pays more.** 140 silver for any skin of it, at any time. The number she has bought is kept for the last part of the plan.
- **The search ends one way.** It points to eleven graves he has already visited, and then at him. His reward is what his mother taught him: Leave No Mark (silent steps, +2 Stealth) and The Way We Came (to the nearest stair up). They are in no book, so the spell scrolls found in the field are the same as before.
- **It belongs to the camp.** The next looter finds him as the last one left him, and can still be taught the spells.

Save 68 appends `World::elven`, three items, two spells and two liquid actions. Playtesting should check how many trips three skins take, and whether anybody finds the mug of water.

### The Dungeon Blade, 22 December 2026 (save version 69)

The fourth part of the plan. Petr set the outline: one sword in three pieces, three ways to have it, and a choice that cannot be taken back. Hild makes it whole. Ysveth ties it to the looter with the looter's own blood. Radnar tries to put the last of the elves into it and goes in himself.

- **The pieces** come from the three hands of the lich, one each. A hand that fell in an older save gives its piece up the next time the looter is in its field, and a country without all three hands lets the others give two. Nobody buys a piece or either of the two changed swords, though the plain one sells like any good sword, and crews that strip the dead leave it as scrap, so the quest cannot be sold or lost.
- **Hild below ground.** She was written as somebody who has never been down there, and she talks because she is afraid. It is loud enough to be heard next door. She is an ordinary hired hand in the rules, free of charge, and she can die. Then the smithy stays shut for good. Without her the forge asks for a severe Crafting check, so losing her makes the sword harder and not impossible.
- **The Smith-King's hammer** cuts the work from nine heats to four. Every heat is as loud as a spike being driven.
- **What the sword is for.** A wound from it does not close, so a hand killed with it never stands again, vessel or not, and the Wyrm does not knit while the princess is bound. On those four a wound counts for at least 4 Hits (7 for the bound one, 5 for the speaking one), which brings the Wyrm down in a third of the blows an ordinary sword needs. It still has to be hit.
- **The bound one** (10 damage) comes back to the hand from anywhere. Each day without blood costs more: spirits, then 1 off every check, then a wound a night. Only the living feed it, so it is easy to keep among looters and hard to keep among the dead. A skin of blood or the looter's own arm will do.
- **The speaking one** (7 damage, parry 2) names what is behind a shut door and hears hidden rooms. Radnar keeps his opinions in there. Raising the dead and breaking a truce cost his good will, and when it runs out he shouts. Letting him go means breaking the sword.
- **Three items, not one with a flag,** so each has its own line in `items.ron`, its own picture and its own page.
- **When a looter dies** the bond ends. A crew takes the sword, and the last of them to fall drops it.

Save 69 appends `World::blade`, four items, a state, two speakers and one action. Playtesting should check whether anybody keeps the plain sword, and how often Hild comes home.

### The people below, 22 December 2026 (save version 70)

The fifth part of the plan, and the first household in the maze. Petr agreed the outline: the last of a household of servants keeps the lamps and the table for thirty masters who went up and never came back, and the ghouls next door have started to eat them.

- **Two rooms in the first maze a looter walks into.** The nearest two rooms that nobody has entered are furnished then, so old saves gain them and no die of the simulation moves. How things stand between them travels with the camp, and the rooms and the truce stay with the field.
- **The dead stop at the lamplight.** The lit room is the only place in the maze where a looter can sleep in peace. It is free, because a price would turn hosts into an inn. Oil and the ways of the maze are for sale from Snuff, who comes up to camp by daylight to see the sky.
- **The skulls are a rule the looter can use before knowing anybody.** A body left there buys 600 turns. It can be anybody's body. One of our own costs spirits and does not count for the king.
- **Three ends.** The king can be talked into eating the walking dead, and after three servings he writes it down. He can be fought. Or the hiring clerk pays 600 silver for the place, a crew goes down, and the maze is dark from then on: every flame reaches a cell less far, and the one safe bed is gone.
- **What peace pays.** A lamp that never burns out from her, and from him one visit: when one of the hands of the lich comes near, the court carves half of it away.
- **The king of the ghouls is furniture until he gets up.** He and the others are `Dweller` structures, so nothing in the fighting rules can hit them by accident. A blow at any ghoul loses the walk for 900 turns.
- **What they are told.** Whether the thirty are coming back is left to the looter, and she has done the sums already.

Save 70 appends `World::below`, one structure kind, one item, one actor and one action. Playtesting should check whether anybody sells the lamps, and whether three servings are too many to carry.

### Who opened the gate, 22 December 2026 (save version 71)

The last part of the plan, and the last fight of the game. Petr decided the answer: the buyer in the red tent opened the castle gate, she sold her sister willingly and out of envy, and whatever she regrets she will choose the power in the end.

- **Three proofs, two of them needed to be sure.** A dead rider on the moor carries the sergeant's letter once an errand has been run for her. The sergeant sits in a chamber of the crypts that nobody has entered. A key with her name on it falls from the next hand of the lich to be destroyed after the letter has been read, and from any of the stronger risen when no hand is left, so that no save is shut out of it. What was read stays in the journal, so selling the letter costs only the chance to show it to the chamberlain first.
- **He needs to have read the letter.** Without the king's own paper he will not take a name from a grave robber. He is the king's loyal man, and the traitor he hunts taught herself to be charming to his face.
- **Four ways to leave it.** Told to her face, given to the king's man, paid to forget it, or not mentioned. Given away, her tent stands empty from then on, with no more errands and no more cup of tea. The choice cannot be undone and the reply says so.
- **She always comes.** Four turns after the Wyrm is dealt with in any way she is beside the looter and asks. Standing with her is an ending without a fight. Anything else is the fight, in any field, until it is settled. The words that used to turn her back in the hall still do, for that hour. They do not change what she does.
- **What was done before is in the fight.** One Hit for each point of strength from her errands. Riders at the looter's side, or one moment when she cannot go on, or neither and a third blood-bound. Her wounds go down the thread to her blood-bound first, the thread drags a looter in, and the sword she tied feeds her.
- **The ending asks who has the Wyrm's place, not which rite was said.** A binding with the looter's own blood is no longer counted as helping her. Saves that had already ended that way keep their ending.
- **The Sealkeepers at the door.** At full trust the eldest will say that they would let the princess die to keep the Wyrm asleep. Two of them stop anybody who carries her out while it is alive, and can be talked round, bargained with or fought. Dead or bound, they stand aside.
- **The king can be told.** He may hear which daughter it was, or ride home without it. It pays nothing either way.

Save 71 appends `World::gate`, one structure kind, two items, one actor, one interaction and a portrait. Playtesting should check whether the last fight is too hard for a looter who has just spent everything on the Wyrm.

### Talking with the people of the last act, 23 December 2026 (save version 72)

Petr asked for dialogue that comes from who somebody is, at the level of Planescape: Torment and Baldur's Gate and without clichés, and said that the Wyrm is clever and witty and wants to play in riddles. This gives long conversations to the ones who had none: the Wyrm, the princess, Hamon Threlk, the Sealkeepers, and Radnar when it is not about digging.

- **The Wyrm has been alone for a thousand years and is glad of the company.** It knocks on its own slab. It is polite, never threatens, never lies in a game, and changes the subject when names come up. That is also how a looter can find out what it is afraid of.
- **The riddles are rules.** Three through the slab and four in the hall, each asked once, with one right answer among several that fit. A wrong one costs dread. A right one buys one true thing: where the spikes are, that it breathes in before the breath, which of her cuffs is the weak one, where one of its hands stands, what it knows of the castle, what it is afraid of. One riddle of the looter's own, for those who know its name, leaves it without breath for a while.
- **It waits before it fights.** A looter who only walks in is asked to play. The fight comes when they say that it is enough, go quiet or strike something, and it counts first, longer for every right answer given in the hall. Someone who wants no game loses two turns at most. It never asks a looter who has hurt it, broken a pillar or a spike, or has something else after them.
- **It knows about the gate and will not say who.** What it says is a riddle with a chair for an answer, so it cannot give the buyer away before the looter has the proofs.
- **The princess is not a prize.** She is asked for a yes every night down there and says no, thank you. What a looter says to her about the promised hand is counted when it is asked for at the fire.
- **She walks past people now.** Walking into her on her own feet changes places. Before this she was reported as asleep.

Save 72 appends `World::deep_talk`, two speakers and two portraits. Playtesting should check whether the riddles are too easy, whether a guest who plays all seven finds the fight after it too short, and whether anybody misses that the slab can be spoken to.

### Bigger tombs, more shapes, 23 December 2026 (save version 72, unchanged)

Petr asked for more variety in the maps of the bigger tombs. Drawn as pictures, the old maze was a grid of eight or so equal boxes, each filled the same way: straight corridors at even distances with small rooms on both sides. A large published tomb was read for how it gets its variety, not for its map: places of one kind stand beside places of another, some parts are clearly one builder's work, borders are ragged, and ways bend. Nothing of it is copied.

- **Great works (`works.rs`).** Thirteen kinds of set piece, each many rooms drawn as one thing: a street of crypts with doors facing, a star tomb, a pillared hall, a comb of burial fingers, a catacomb of piers, a block of rooms, an enfilade, a tomb inside a walk, a cloister, a procession, a warren, a cruciform tomb and a rotunda. A district gets two to four of the kinds its theme names (`works` in `data/districts`), never the same twice while others are left, on at most 42% of its ground. They are drawn, not stamps, so no two come out the same.
- **Corridors (`passages.rs`).** The eight recipes now bend, slant, shift and leave their middle. In a quarter to two fifths of districts there is no recipe and the ways are woven from one great work to the next. The old field `diagonal` of the themes, read but never used, now counts.
- **Uneven ground.** The maze is no longer cut on an even grid. Columns differ in width, each is cut across at its own heights, and borders step in and out by up to five tiles. A district's counts of rooms, side crypts and lairs grow and shrink with its ground.
- **Great barrows have floor plans (`barrows.rs`).** Eight of them: passage grave, cross, ring, stalls, court, row, twin halls and coil. A crypt of this size used to be an entry with rooms hung on it by chance. 85% of those that have not fallen in now have a plan and grow no further by chance, with the lord at its head where there is one. A great barrow has four to eight chambers (it had four to six), counting its stair down and a hand-made tomb. Smaller mounds are as they were.
- **Old faults found on the way.** A vault of one puzzle could be shut round a part of another, so that neither could be answered; `vault_door` now passes such rooms over. The claimant's guards, coming up a narrow way to the last hall, could stand all round her and shut her in; they stand at her back now (`at_her_back`). The foot of the rope under the pit could be in a room beside sleepers; it is always in a corridor now, as its comment had said. The check on blind ends counted burial fingers with a grave at the end of them, and no longer does. Half of the first rolls beyond the far ring had too few side crypts, since the deep themes bury few that way: `maze::build` now asks each district for more until the field's own least is reached. The marshal of the dead found only one doorway to guard in one far field of 24; where no hall has two, `found_hands` breaks a second through to the corridor.
- **Lords.** The lord of a planned barrow sits as far from the ways in as the hall allows, and its own doorway is always bare, because the slab does not fall where a door stands.
- **Loot.** More rooms and better filled districts pushed a whole field over its 60,000. More tombs in the kin vaults, the ossuary galleries and the keepers' quarters are plundered, kin vaults have 36 to 50 side crypts, planned barrows hold fewer graves, and the value of tier 5 goes from 12.5 to 10.5 times and of tier 3 from 2.4 to 2.3. Tier 1 goes from 1.0 to 1.1, because the median trip of the simulated campaigns had come out at 141 silver where 150 is the least. All bands of `tests/economy.rs` hold as they were. The drawn chambers of the crypts weigh more, so that a field has about as many as before.
- **Three tests hung on one seed.** How many mounds the gangs rob in twenty trips was asserted on a single run, which comes to anything from 2 to 14 by its dice, before this change as after it (means 8.5 and 9.7 over 16 runs). It is asserted on the sum of eight runs now. The drawn chambers are looked for over four fields, not one. The Wyrm's climb after the princess is tried without the dead who may lie at the head of the stair. The debug run of `tests/economy.rs` measures eight fields, not four, against the same marks.
- **Noise.** The larger halls pushed one noise flood over its budget. `noise::flood` keeps what it knows of a tile in a plain list now, not a hash map, and takes 0.04 ms instead of 0.16.
- **Finding a way.** In a larger hall more of a crowd has a way to walk and a longer one, and a turn with 150 creatures awake went from 0.7 ms to more than 2, which is its budget. `path::first_step` finds the same ways as before (a test holds it to the plain search), but asks of each cell once whether it is open, keeps its table from one search to the next, and sorts only the cells it looks at next. A search at its limit takes 0.13 ms instead of 0.22, and the crowded turn 1.5.
- **The looter of the campaigns** walks round people who stand about, waits for those in its way, and answers a gang that holds a passage. It used to back away from one for ever, and stalled behind it.
- **Smoke scripts** that leaned on one map: `map` finds a passage by itself, `chambers` uses seed 19 (the octagon with a passage is rarer), and `puzzles`, `discoveries` and `bands` send the neighbours away first. `magic` writes the rite on the scroll it studies (`qa_write_scroll`): what a found scroll holds follows from its number, and so from everything made before it.
- **`maze_map`, an example of the core,** draws a field's crypts and maze as pictures and checks first rolls by the hundred. Use it after any change to the generator.

Saves are not changed: a field already visited stays as it was, and the new shapes are met in fields not yet made. A seed now gives another field than before.

### Even figures and the camp's small map, 24 December 2026 (save version 79, unchanged)

Two faults from the art direction review. At 1920 by 1080 every dot of a figure fell on one and a half screen pixels, so some came out twice as wide as others, and the camp's small map was a grey box.

- **The zoom goes in even steps (`zoom.rs`).** A step is a whole number of screen pixels to a dot of the ground: 1, 2, 4, 6 and so on, between half and four times. The old quarter steps were uneven at nearly every size of window. At 1, the farthest, every second dot of a figure is left out, which is even too.
- **The usual view at 1920 by 1080 shows more of the field.** Twice was even at 1280 by 720, 2560 by 1440 and 3840 by 2160 and is unchanged there. At 1920 by 1080 it lay between two steps. The farther was taken: 30 tiles by 17, where the closer has 15 by 8 with the log over the lowest three, too few to see an attack coming from the south. + goes to the closer one.
- **The map rests on whole pixels**, also when the view slides aside for the pack or a talk.
- **The camp's small map** has green ground, earth lanes, brown tents, the red alehouse, and the signpost in the blue of the ways out.

The zoom is not kept from one game to the next.

### Camp, gear and country sprites, 27 December 2026 (save version 93, unchanged)

- Eleven traders and the looter share a 48-pixel drawing grid in New. The first 96-pixel pass on the traders lost the clear edges Petr wanted. Drawing the eyes, cloth and hair a pixel at a time keeps the faces legible in the pack and at four times the size in conversation. Six wooden and stone fittings use the camp cart's palette and 64-pixel grid. Separate Heroic files keep the original faces and fittings in Old.
- The looter's portrait uses 68 layers in a single atlas. The same choice of body, face, colours, hair, marks and gear drives the standing figure and the portrait, so changing a hood or a coat changes both. Each background starts with its own kit and the chosen tile follows edits. A 48-pixel square leaves room for the shoulders and beard above the label. The art tests rebuild the atlas and check the inks, and the front-end tests check the layers against the available choices.
- A long weapon gets a compact picture in the hand bar and retains its upright drawing in a tall pack space. The knife, dagger and sword differ at the guard and blade so each can be recognised by shape.
- The attack strips leave room for the point, chain or bow. On horseback the crop at the saddle applies only to the rider and clothes, so a shield or lantern can hang below the belt. Oil and grave lamps follow the existing lit flag in either hand in both styles, on the ground and in the pack and hand bar.
- The country sheet now has one picture for each of the nine lone tombs. Their shapes follow the descriptions in the wayside book. The map and its detail view agree when the camp is fenced. Looking down a chasm in Old uses the floor strip for the level below.
- The picture tests cover the separate animal and story generators, all held strips, compact icons, camp sheets and map bounds. No change to rules, saves or world generation. No migration is owed.

### Country and story portraits, 28 December 2026 (save version 94, unchanged)

The six households, eight villagers, Odrun, Vergevil and Hamon Threlk
now share the looter and camp traders' 48-pixel grid in New. Each has
hand-placed features, clothes and props so the same face reads clearly
at dialogue size. The Old setting keeps its existing 96-pixel portraits.
Radnar and Varashi retain their detailed portraits in both styles.
The [sheet](play/country-portraits-heroic.png) shows all 17. No follow-up is owed.

### Ten regulars on the first cairn field, 27 December 2026 (save version 93, unchanged)

- Petr wanted at most ten independent adventurers on the first field and wanted to know them by name. One walks the trail, three pairs work doors and three have their own rounds. The first pair works near the trail so the player can find them. The other parties spread across the field. The count includes anyone below and both halves of a pair. It leaves separate gang encounters and subsequent fields alone.
- Each place on that roster has a full name in `names.ron`. The name and background survive a change of day or visit, and follow a recruit into the party. A dead recruit's saved full name keeps their place empty. Renaming a regular later will need to account for those old names. Trading purses still refresh on a new visit.
- A digger spends up to 60 turns feeling the turf with a rod at each prospective pit. The spade follows on the same patch. Only digging leaves a pit. This gives a passer-by time to notice the work and ask about it.
- A pair with a shut door may offer a string of blue glass beads for ten turns of hauling spoil. The looter contributes up to 20 extra units of real work, leaving the last stroke to the usual opening routine. A single reward per door per looter prevents collecting twice from the partners. A declined invitation can be taken up by talking to them while they are still working.
- A full pack means at least 50 silver worth of eligible grave goods. A demand picks a single piece with the lowest unit value, sparing equipment, coins, promised goods, masks, notable finds and artifacts. Standing firm keeps the piece and risks two dread on a failed Standard Guts check. Escape stands firm to avoid both an accidental handover and a free way past the check. Limit automatic demands to one per outing to keep the walk home playable.
- Offers use the existing dialogue and action replay paths. The looter's meeting records hold the one-time calls and outcomes. No save layout or generation stream changed. The threshold and the reward still need player feedback. See [the probing rod](play/cairn-probe.png), [a demand](play/cairn-demand.png) and [the pair's offer](play/cairn-help.png).

### Leaving the first cairn field, 27 December 2026 (save version 93, unchanged)

- Petr asked for the first cairn map without signs and a button back to the overall map. The first field loses its travel post and six advice boards. The trailhead stays as the point of arrival and reference for bearings. The camp gate and later fields keep their posts.
- The [Country map button](play/cairn-country-button.png) below the minimap, the looter's context menu and `<` lead to the [current hex with camp selected](play/cairn-country-map.png). `M` still opens the local map. The action starts a journey without advancing a hex, so camp visits, payment and field restocking still wait for an actual homecoming. The normal restrictions on setting out apply. The moor around the field keeps the cost of walking back to the centre.
- Removing old signs in place preserves every other structure ID. Generation still reserves the trailhead until scenery has been placed. The same cleanup runs on saved worlds, replays and fields brought back from the shelf. Existing first-time hint flags keep their positions. The guide and hints now give directions from the field itself.
- Creatures keep the trailhead clear and hired hands regroup on re-entry, since the party can now leave from a distant mound. Borrowed Eyes and a reversed Grasp of the Grave prevent departure. The map button hides during aiming and shovel targeting so the next click has only one meaning.
- The road encounters and adventurer bargains were reviewed separately. No encounter balance changes or save migrations are owed here.

### Radnar’s cart ride, 27 December 2026 (save version 93, unchanged)

- Petr wanted the new looter to travel with other adventurers and hear about camp, the surrounding country and the cairns. [The cart](play/cart-ride.png) runs after character creation, including Quick start. Radnar leads the conversation. Wren Softstep and Noll Pick disagree with him and add their own experience. They belong to the existing ten adventurers on the first field, so the ride adds no actors.
- The ride and all three tutorials are free. The first reply leads through camp and equipment, the country and travel, then cairns and how to get home. A traveller can jump to a topic or skip the ride. The sprite strip shows a hooded rider facing away so it works for every background. The conversation shows the looter’s chosen portrait.
- Keep the 10 silver fee for a separate, optional guided expedition. On that trip [the second chapter](play/cart-country.png) opens over the real country map with the first field and the estimated journey time. Reading it leaves the destination and clock alone. The country map accepts the review key when stopped. Opening the map has a binding of its own to keep the lessons accurate for players who use M for another action.
- F4 recalls the free topics for a solo looter and the latest field lesson for a guided one. The cart is also in Radnar’s free advice about people. Continue, succession and single-field practice skip the ride. Saving on arrival before showing it keeps the player’s new character safe.
- The ride is a dialogue with no simulation action. The guided map lesson uses the existing lesson list and a recorded action. New enum values follow the old ones, so existing saves and replays keep their meaning. A guide who has already reached the field stays on that trip’s old lesson order. The menu films are unchanged. The pace of the three lessons still needs feedback from first-time players.

### Lower cairns, 28 December 2026 (save version 94, unchanged)

The first region field rolls for a second stair in 14% of eligible cairns, aiming for three to five. Most remain quick visits. The generator skips shafts, Bronze Age graves, occupied tiles and any stair that would cut off the upper chamber. A separate random stream draws eleven original plans of four to seven rooms, with branches and loops, on the second floor. Each complex has one way up and keeps its mound’s burial signs, danger and disturbance. See [three examples from world seed 7](play/first-field-lower-cairns.png).

Vaults have floor traps. Alternating halls have one or two narrow stone bridges. Sneaking gives a safe crossing. Stone keeps the way back intact even for a loaded looter. The generator checks both ends of each stair, separation between mounds and reachability. Existing saves keep their maps and camp indices. No new fields or variants are saved. The remaining balance question is how often a first expedition can afford the extra torch time.

### Preparing 0.84, 28 December 2026 (save version 94)

- Bring together the sprite portraits, ten first-field adventurers, direct return to the country map and Radnar’s cart ride. The workspace is 0.84.0, the game shows 0.84 and the Windows export uses 0.84.0.0. The release includes updated first steps and [upgrade notes](../tools/release/notes/v0.84.md).
- Release review corrected the cart decision above. The new country lesson can enter a paid guide’s saved list and its action can enter a replay. A 0.83 reader has no value for either. Give these files a new header so an older reader can identify them before decoding. A 93 file needs no changes to its body because all previous lesson and action numbers are intact.
- Restore Odrun’s stamina cost when reading older replays as well as current ones. The old path returned before the cost could be put back. A migration test covers a paid guide and the cost together, then records and reads the new lesson.
- Keep a new 0.84 world alongside the five existing fixtures. No old fixture is rewritten. Balance feedback from new players on the opening trip is still welcome.

### Tools and yard props, 28 December 2026 (save version 94)

- Redrew [twenty shared props](play/outdoor-props.png) in the Grubstake, homesteads and Ashlode. Angled tools, broken earth, split timber, cloth folds and highlights on iron help distinguish the materials at playing size.
- Reduced the axes, handsaw, shovel and pick after comparing them [beside the looter](play/outdoor-props-camp.png). Yard props draw at twice the scale of camp clutter, so the farm hatchet needs a smaller head and a shorter handle on its sheet.
- Kept the shared strips, frame order and anchor points so both styles pick up the drawings without changing the map, collision, saves or replay. The pot still sits over the separate fire and the village stacks still fit next to one another. Generator tests cover the five strips and the edges of the redrawn frames. No rule changes or migrations are due.

### Preparing 0.85, 28 December 2026 (save version 94, unchanged)

- Bring together the first field’s lower cairns, seventeen portraits and twenty outdoor props. The workspace version is 0.85.0, the game shows 0.85 and the Windows export uses 0.85.0.0. The [release notes](../tools/release/notes/v0.85.md) and packaged guide explain how to try a fresh world and keep an existing one.
- Keep format 94 because the save already holds the full set of levels, stairs and camp location. Keep a second format 94 fixture so the save tests can compare two generations of seed 7. The 0.84 world keeps its original camp and crypts. The 0.85 world has another floor and a return stair under each new way down. No old fixture changes.
- We still need feedback on how much light a first expedition has left after exploring the lower halls.

### Decisions on a first expedition, 28 December 2026 (save version 94, unchanged)

- [Retreat and bridge warnings](expeditions/warnings.md) use the existing hint mask. Remind the looter while the last point can still buy a guarded step and again if a load changes bridge risk. Older bits stay put.
- [Directions from a digger](expeditions/diggers.md) count three distinct remembered upper landings. Let the player ask a named regular for an approximate direction to a real, unknown stair. The dialogue checks the same worker is still there. It makes no map marks and spends no turns or random draws.
- [A way round the hall](expeditions/routes.md) adds a longer earthen route to plans 02, 06, 08 and 11. Keep seven single approaches and the original stair, rooms and furnishing rolls. Existing fields keep their ground.
- [Pickup previews](expeditions/pickups.md) project storage and stack transfers before giving a load estimate. Reuse the burden rules for time, Agility and a creeping crossing. Taking a pile and packing everything have different destinations and order.
- [The next trip](expeditions/aftermath.md) uses evidence from the fatal action, location and actual legacy rules. Closing before a forgiving rescue used to lead to heir creation. Continue can now finish the rescue. The header already records the fall and the mode. No new fields, migration or permanent bonuses are needed.
- Still owed are player trials on when people ask for a lead, which route they choose with loot and whether they can explain the risk of a step and their plan after a loss.

### Decisions on rival crews, 28 December 2026 (save version 95)

- [Membership](crews/membership.md) keeps the roll on each field because the camp rivals, rooms, claims and actor indices already live there. The first two crews can include the ten regulars. Suppress their usual routes while assigned and count other marchers against the same limit. A new recruit gets a new identity. A surviving follower carries their own name and appearance into leadership.
- [Expeditions](crews/expeditions.md) send one available camp crew to a reachable burial after the first return. Show the walk to the gate and muster at the trail on departure. Keep existing maze commitments. Let ordinary turns, terrain, noise, stairs, combat and obstruction decide how far they get. A returning party settles only its progress so far and cannot work a second mound offscreen.
- [Territory](crews/territory.md) uses the numbered cairn as a boundary, so an upper and lower chamber can belong to the same dig. A living witness on the same floor must see a violation. Passage and loose items stay free. A crew warns before fighting. A successful destructive spell has already done damage. It counts once per crew per cast. A buyout uses the purse and a bounded estimate of the burial. One Hard Bargain attempt is available.
- [Joint digs](crews/cooperation.md) bind a crew and an actual lid to a fixed 40% cut or one Standard Bargain for 60% or 25%. Helping requires both sides at the grave. Split fresh saleable finds, preserve earlier drops and special loot and leave the player's share to carry. Both partners still face the danger of opening a burial.
- [Personal history](crews/relationships.md) keeps each member's last reason and a score capped at three either way. The leader's memory combines with general reputation for the opening roll. A witnessed loss, a paid toll and a rescue can change later terms. The journal distinguishes dead, missing, hired and replacement members.
- A campaign run lost 79 of 300 expeditions. A crew leaving through the same gate could demand money or attack when bumped on the trail. Start these departures at truce, or as friends for a trusted leader. Keep the usual opening if the leader holds a grudge or the combined reaction is negative. Test both outcomes and keep the original campaign limits.
- With a truce but shared departures on every trip, the near-ring median fell to 148 silver. Let a crew leave on the first return and rotate through the available crews on alternate returns. This gives solo diggers some time between parties. Keep the original campaign bot, loot rolls, prices and test thresholds.
- Older saves and replays gain a crew record at the end of the world. Match old camp leaders to live parties without spending play rolls. Independent outsiders can still appear. The five studies include trial plans. Player recognition, travel pacing, the buyout bounds and the split still need human playtesting.

### Preparing 0.86, 28 December 2026 (save version 95)

- Release the expedition changes from #223 and the rival crews from #224 together. Keep the 0.86 camp save with the release fixtures to check that play can resume in a format 95 world.
- Start everyone in a fresh world at the owner's request. Keep `user://save-v0.86` as the default from here on so later releases can continue that world. Leave the old `user://save` folder for the previous game and share `user://settings.cfg` so players keep their preferences. This changes where the game looks for a world, leaving the save format and existing readers alone.
- Ship Windows and Linux builds. The crew balance questions above remain open for players.
