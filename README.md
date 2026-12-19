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
godot --path godot --rendering-driver opengl3 res://tests/smoke.tscn -- /tmp/shots
```

On a machine without a display, put `xvfb-run -a` in front.

Build before opening the project for the first time, otherwise Godot cannot find the `Game` class.

## Controls

| Input | Action |
| --- | --- |
| Numpad 1-9, arrow keys, Home/End/PgUp/PgDn | Move |
| Numpad 5, period | Wait one turn |
| Left click | Open/close or examine what is under the cursor |
| Right click | Menu of everything you can do there |
| C | Character sheet |
| I | Inventory (drag items between slots, bag, chest; drop outside the window to put on the ground) |
| + / - | Zoom |

## Roadmap

The [game design document](https://claude.ai/artifact/SqBhxzysRsunSSRD2BVfqc) holds the full plan in fourteen milestones. Done: 1, clock and actors. Next: 2, sight and light.

## License

MIT, see [LICENSE](LICENSE).
