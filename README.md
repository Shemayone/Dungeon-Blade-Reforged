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

Build before opening the project for the first time, otherwise Godot cannot find the `Game` class.

## Controls

| Input | Action |
| --- | --- |
| Numpad 1-9, arrow keys, Home/End/PgUp/PgDn | Move |
| Left click | Open/close or examine what is under the cursor |
| Right click | Menu of everything you can do there |
| C | Character sheet |
| I | Inventory (drag items between slots, bag, chest; drop outside the window to put on the ground) |
| + / - | Zoom |

## Roadmap

From the original design notes, roughly in the order they build on each other:

1. Turns and actors: a turn scheduler, enemies (skeletons, ghosts) with simple AI, field of view and light (torches)
2. Character creation screen on top of the attribute and skill rules, and skills that affect play
3. Turn-based combat
4. Tools and obstacles: pickaxe, shovel, rope; sealed tombs, rubble, pits
5. More containers and item placement: urns, items lying on structures
6. Larger procedural barrow field with unique hand-made tombs mixed in, deeper levels with rising danger
7. Looters' camp: trade, rumours, rest
8. Sorcery with a price
9. Puzzles, whispering ghosts, the main story
10. Saving and a persistent world

## License

MIT, see [LICENSE](LICENSE).
