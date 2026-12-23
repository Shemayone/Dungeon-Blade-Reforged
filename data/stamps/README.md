# Chamber stamps

A stamp is one hand-drawn room. The field generator builds crypts and maze districts by placing stamps, turning and mirroring them, and joining their exits with corridors. This follows the rule in the design documents: stamps, not noise.

Each file here is one stamp set in [RON](https://github.com/ron-rs/ron). `crypts.ron` holds the small tombs under the surface mounds. `common.ron` holds plain pieces and reserved sockets that any district may use. Every other file belongs to the district theme of the same name in `data/districts/`.

All layouts are original to Dungeon Blade.

## Scale

One tile is the space one looter stands in, about five feet. Sizes below are inside the walls.

| Kind | Size in tiles |
| --- | --- |
| Side crypt (`Cell`) | 3 by 3 to 5 by 6 |
| Ordinary room | 5 by 5 to 10 by 10 |
| Large hall | up to 24 by 16 |
| Main corridor | 2 wide, so main exits are drawn 2 wide |
| Side passage | 1 wide |

A stamp may be at most 44 tiles on a side, so that it fits in one 80-tile district cell with corridors around it. The reserved final hall lies at the end of the deep level, in no district, and may be up to 60 on a side.

## A stamp

```ron
Stamp(
    id: "kin_deep_cell",          // unique across every set
    name: "two-room cell",        // what the looter's map and rumours call it
    role: Cell,                   // what a layout recipe uses it for
    tiers: (1, 3),                // district tiers it may appear in; default (1, 5)
    weight: 10,                   // relative chance among stamps of its role; default 10
    ranks: [Freeholder, Warrior], // burial ranks it suits; leave out if nothing is buried
    ground: Paved,                // or Earth: the tile under furniture and sockets
    rotate: true,                 // default true
    mirror: true,                 // default true; false for rooms with a handed design
    tags: [],                     // see below
    rows: [
        "#####",
        "#hSg#",
        "#.m.#",
        "##+##",
        "#U.U#",
        "#.^.#",
        "##E##",
    ],
)
```

Rows are one character per tile. Short rows are padded with blanks on the right, and a blank is not part of the stamp, which is how round and cave-shaped rooms are drawn.

## Legend

| Glyph | Name | Walks as | Meaning |
| --- | --- | --- | --- |
| (blank) | blank | outside | not part of the stamp |
| `#` | wall | solid | solid wall |
| `N` | niche wall | solid | wall cut with burial niches, searched from the floor beside it |
| `F` | fresco | solid | painted or inscribed wall that can carry lore or a puzzle clue |
| `o` | pillar | solid | blocks the way and the view |
| `.` | paved floor | open | dressed stone floor |
| `,` | earth floor | open | bare earth or cave floor |
| `~` | shallow water | open | wading depth: slow, and hard on torches |
| `+` | door | open | a door that is always there |
| `'` | archway | open | an open doorway that is always there |
| `e` | exit | open | may be joined to a corridor or a neighbour; walled up if unused |
| `E` | front exit | open | must be joined; the stamp is turned so that it faces the route |
| `<` | way up | open | foot of the stair or shaft from the level above |
| `>` | way down | open | where a stair, shaft or pit to the level below may be cut |
| `m` | occupant socket | open | where the room's occupant waits, if it has one |
| `^` | trap socket | open | where the room's trap is set, if it has one |
| `g` | goods socket | open | where loose goods or a looter's body lie, if any |
| `h` | cache socket | open | a loose flagstone or false niche that may hide goods |
| `@` | special socket | open | reserved for a boss, a puzzle part or an authored piece |
| `=` | deep water | obstacle | too deep to wade |
| `%` | rubble | obstacle | cleared with shovel and pickaxe |
| `X` | bricked wall | obstacle | broken through with a pickaxe |
| `?` | secret door | obstacle | found with Detection or a hint |
| `G` | portcullis | obstacle | lifted with a crowbar and Might, or by a lever |
| `:` | open pit | obstacle | crossed or climbed with a rope |
| `S` | sarcophagus | furniture | stone coffin with a lid to lift |
| `U` | urn | furniture | burial urn or organ jar |
| `C` | chest | furniture | chest or coffer |
| `A` | altar | furniture | altar or offering slab |
| `T` | statue | furniture | statue; some wear goods, some wake |
| `P` | plinth | furniture | stand that shows off one piece |
| `K` | tablet | furniture | standing tablet or stele |
| `L` | lever | furniture | works a portcullis or a trap reset |
| `H` | throne | furniture | seat of the honoured dead |
| `t` | table | furniture | table, bench or slab that things lie on |
| `*` | brazier | furniture | fire bowl that can be lit |
| `d` | dressing socket | furniture | furnished from the district's dressing list |

"Walks as" is how the checker treats the glyph. Furniture is counted as in the way, so a stamp stays sound whether or not the game lets a looter step past a sarcophagus.

Furniture and sockets stand on the stamp's `ground`. Furniture is always placed. Sockets are used only when the room's content roll calls for them: a room that rolls no trap leaves its `^` as plain floor. A roll with no matching socket falls back to any free floor tile.

## Exits

Any of `e E + ' X ? G %` on the edge of the stamp is a way in or out. Neighbouring exit tiles on the same edge are one opening, up to 3 wide.

- `E` is the front. It must be joined, and the stamp is turned so that it faces the corridor it hangs on. A stamp has at most one.
- `e` may be joined or not. An unused `e` is walled up.
- For `e` and `E` the generator chooses what stands in the opening: an archway, a door, or a gate from the gate table.
- A fixed glyph on the edge is an opening of exactly that kind. `X` on the edge is a bricked-up way in, `?` a secret one, `%` one choked with rubble. Unused, it is walled up like an `e`.
- A stamp with only one opening always has it joined.

An `Entry` may have no exits at all. That is a cairn: one closed chamber reached only from above.

## Roles

| Role | Used for | Must have |
| --- | --- | --- |
| `Entry` | Where a way down from the level above lands | exactly one `<` |
| `Hall` | A large room where corridors meet | three openings or more |
| `Passage` | A room that is itself a route | two openings or more |
| `Chamber` | An ordinary room | |
| `Cell` | A side crypt hung on a corridor | exactly one opening, a burial, `ranks` |
| `Tomb` | A burial chamber | a burial, `ranks` |
| `Vault` | A tomb with a price on it | a sarcophagus that cannot be reached without passing an obstacle, `ranks` |
| `Shrine` | A room built round an altar | `A` |
| `Descent` | Where a way down may be cut | `>` |
| `Lair` | Reserved for a boss, a puzzle, a faction or an authored tomb | `@` |

A burial is a sarcophagus, a niche wall or an urn.

## Tags

Tags are free snake_case words for the generator and for tools. These have a meaning to the checker or the generator:

| Tag | Meaning |
| --- | --- |
| `blocked_route` | The stamp's openings are cut off from each other by an obstacle on purpose. Never use it on a spanning-tree route unless the obstacle needs only basic tools |
| `lever_elsewhere` | The stamp has a portcullis and no lever. The district must place the lever on the near side |
| `lever_for_district` | The stamp's lever works something in another room |
| `authored_socket` | The inside is replaced by a hand-made tomb of the same footprint when one is assigned |
| `set_piece` | A large tomb meant to be met once per district |
| `first_barrow` | The hall and side room that the first build of the game generated |
| `collapsed_mound` | For crypts under a collapsed mound |
| `great_barrow` | For crypts under a great barrow |
| `puzzle` | The `@` is meant for a puzzle rather than a boss |
| `tools`, `arms`, `lore` | The room's goods lean toward that kind |
| `robbed_look` | Dress the room as broken into, whatever its state |
| `final_lair` | The socket for the story's last hall |
| `art_octagon`, `art_octagon_passage`, `art_hall` | The chamber is drawn whole from the picture of that name in `godot/art/chambers`. Its walls and floor must lie as the picture's plan does (`rust/dungeon_core/src/picture.rs`), so set `rotate: false, mirror: false`; furniture and sockets go on the picture's floor cells |

## Rules the checker enforces

- Every glyph is in the legend, and the grid is cropped to its content.
- The stamp is sealed. Nothing walkable touches the outside, even at a corner, except an opening.
- An opening has wall on both sides and open ground straight behind it.
- Every walkable tile can be reached from an opening or from the way up, once every obstacle is dealt with.
- Openings that need no tool can all reach each other with empty hands, unless the stamp is tagged `blocked_route`.
- Furniture and niche walls have floor beside them. A fresco faces into the room.
- A portcullis has a lever that can be reached without passing an obstacle, unless tagged `lever_elsewhere`.
- Each role has what the table above says it must have.
- The stamp stays sound in all four turns and both mirrorings.

Run the checker from the repository root:

```sh
cargo run --manifest-path tools/barrow_data/Cargo.toml -- check
cargo run --manifest-path tools/barrow_data/Cargo.toml -- show kin_deep_cell
cargo test --manifest-path tools/barrow_data/Cargo.toml
```

`check` prints one line per broken rule and fails if there are any. `show` prints a stamp in every turn. `summary` counts stamps by set and role. `legend` prints the table above from the code, and a test keeps this file in step with it.

## Adding a stamp

1. Draw it in the set of the theme it belongs to, with a new `id` that starts with the set's prefix.
2. Give it one `E` if it has a front, and `e` wherever else it could be joined.
3. Put in sockets where an occupant, a trap or loose goods would make sense, so that content does not land in doorways.
4. Run the checker.
