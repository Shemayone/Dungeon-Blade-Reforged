# Dungeon Blade Reforged

A remake of [Dungeon Blade](https://github.com/Shemayone/Dungeon-Blade-old-GML-project), a top-down barrow-looting roguelike first prototyped in GameMaker Studio 2, now written in Rust on Godot 4.

![Barrow on the surface](docs/barrow.png)
![Underground tomb](docs/underground.png)

## State

This first version ports everything the GameMaker prototype could do:

- 100x100 grid map with a surface level and an underground level
- Barrow generation: mound on the surface, entrance hall with a sarcophagus, side room behind a door with random chests and swords
- 8-direction movement, stairs between levels, doors that block until opened
- Structures (statue, chest, sarcophagus, door) and items (sword, torch, chainmail, bag) on tiles
- Left click for the default action, right click for a menu (Examine, Open, Close, Take, Take all)
- Inventory with 8 equipment slots, a grid bag and grid chests, with drag and drop between them and onto the ground

It also has the first parts of the tabletop ruleset from the design sheet:

- Six attributes with three skills each and their cumulative point costs (`dungeon_core::rules`), shown with C
- The full item list with inventory sizes, plus metal (copper to magical alloy) and condition (rusted to pristine) for metal gear
- Tombs hold random finds, and sarcophagi open and hold loot

Milestone 1 of the [implementation plan](https://claude.ai/artifact/SqBhxzysRsunSSRD2BVfqc), clock and actors, is in:

- The player and creatures are one `Actor` type in an arena, with a scheduler that decides who acts next by speed and action cost (100 ticks to a turn)
- Everything the player does goes through `World::perform(Action)`, which charges the action's time, lets everything else act, and returns `Event`s for the front end to play back
- Walking, waiting, opening, taking and moving items each cost a turn. Looking, dropping and rearranging one container are free, and a failed action costs nothing
- Rats wander the surface and the first barrow, and only move when the player does
- A recorded list of actions on the same seed replays to the same world state

Milestone 2, sight and light:

- Field of view by symmetric shadowcasting (`fov.rs`): walls, mounds and shut doors block sight
- Torches (360 turns, 5 cells bright and 2 dim) and oil lamps (1,440 turns a flask, 4 cells bright and 2 dim) burn down turn by turn, in the hand or lying on the ground. A burnt-out torch is gone, and a flame put in the pack goes out
- Underground is black without a light, apart from the cells next to the looter. What has been seen is remembered and drawn dimmed
- A day is 3,600 turns of light, with dusk over the last 120, then 5,040 turns of night on the surface

Milestone 3, checks and character creation:

- Checks (`check.rs`): 2d6 plus attribute plus skill plus modifiers against Easy 8, Standard 10, Hard 12, Severe 14 or Heroic 17, with criticals on double sixes, fumbles on double ones, degrees of success and supporting skills. The log prints every roll in full
- Derived values: stamina pool, carry limit, wound threshold, initiative and Nerve
- Eight backgrounds (`background.rs`), each a spend of the 40 creation points and a starting kit: thief, ranger, warrior, knight, barbarian, mage, sorcerer, gravedigger. Or spend every point by hand
- A character creation screen with the cost of each step, derived values that follow, and a generated name
- Stamina that is spent and comes back with rest
- The first real check: a stuck door is forced with Might against Standard, five turns and a point of stamina a try, with a crowbar or at -4 bare-handed. Walking into a door tries it

Graphics are the original sprites, exported from the GameMaker project as frame strips into `godot/art` and drawn by `rust/dungeon_godot/src/art.rs`. Things that have no sprite yet (most of the new items) fall back to simple shapes from `paint.rs`.

## Layout

| Path | What |
| --- | --- |
| `rust/dungeon_core` | All game rules. Plain Rust, no engine dependency, unit tested. |
| `rust/dungeon_godot` | GDExtension (godot-rust) that draws the world and handles input. |
| `godot/` | The Godot project: one scene with a `Game` node. |

Rules go in `dungeon_core` and get a test; the Godot crate only shows state and forwards input.

## Running

Needs [Rust](https://rustup.rs) and [Godot 4.6 or newer](https://godotengine.org/download) (standard build, not .NET).

```sh
cargo build                    # builds the extension into target/debug
godot --path godot --import    # first time only: lets Godot import the art
godot --path godot             # or open godot/project.godot in the editor and press F5
cargo test -p dungeon_core
```

A scripted smoke test plays a short session and saves screenshots:

```sh
godot --path godot --rendering-driver opengl3 res://tests/smoke.tscn -- /tmp/shots --seed=7
```

On a machine without a display, put `xvfb-run -a` in front.

Build before opening the project for the first time, otherwise Godot cannot find the `Game` class.

## Controls

| Input | Action |
| --- | --- |
| Numpad 1-9, arrow keys, Home/End/PgUp/PgDn | Move |
| Numpad 5, period | Wait one turn |
| L | Light a torch or lamp, or put it out |
| Left click | Open/close or examine what is under the cursor |
| Right click | Menu of everything you can do there |
| C | Character sheet |
| I | Inventory (drag items between slots, bag, chest; drop outside the window to put on the ground) |
| + / - | Zoom |

## Roadmap

The [game design document](https://claude.ai/artifact/SqBhxzysRsunSSRD2BVfqc) holds the full plan in fourteen milestones. Done: 1, clock and actors; 2, sight and light; 3, checks and character creation. Next: 4, combat and first enemies.

## License

MIT, see [LICENSE](LICENSE).
