# Hand-made tombs

One file per tomb, read by `rust/dungeon_core/src/tomb.rs`. The field generator keeps a few rooms of every barrow field, maze field and deep field as sockets (`authored_sockets` in `data/fields/profiles.ron`) and fills each with a tomb from here that fits it. A tomb is laid at most once in a region. A socket no tomb fits is cut as a plain room.

## The file

```ron
#![enable(implicit_some)]
Tomb(
    id: "mothers_ear",          // the file name without .ron
    socket: Small,              // Small, Large or Final: the footprint, see below
    profiles: ["barrow_field"], // field kinds it may lie in (empty: any)
    rings: ["near"],            // rings of the region (empty: any)
    tiers: (1, 2),              // tiers of the room it is cut in
    themes: [],                 // maze district themes (empty: any)
    under: Crypt,               // Any, Crypt (a great barrow's crypt) or Maze
    rows: [ ... ],              // the map, exactly the socket's size
    places: [ ('1', Ear), ... ],// what stands on each digit
    pieces: [ (id: "listeners_torc", kind: Torc, make: Silver) ],
    puzzle: Riddle,             // optional: Riddle or Scales(goods: [...])
)
```

## The map

The map is drawn on the socket's own footprint, `common_socket_small` (13 by 9) or `common_socket_large` (25 by 15) in `data/stamps/common.ron`. Every tile the socket leaves blank (`#` outside its edge) must stay `#`, and its exits (`X`) must stay where they are, or the file is refused. Inside, use the stamp glyphs of `data/stamps/README.md` (`#` wall, `.` floor, `,` rubble, `~` water, `=` deep water, `o` pillar, `X` exit) and digits for the things in `places`. A digit on a wall tile (the ear) is cut as wall with the thing in it; a gate is cut as a doorway; anything else stands on floor. Every floor tile must be reachable from an exit.

## The things

| Thing | What it is |
| --- | --- |
| `Ear` | The bronze ear of a riddle tomb, set in a wall. "Listen at the ear" asks its riddle; "Ask the ear" judges what lies in its bowl |
| `Reliquary("piece")` | A locked casket holding the named piece; opened by a right answer |
| `Answer` | A spot where one of the riddle's things lies: the answer and four others |
| `Scale` | One scale of a weighing tomb. Each wants a weight that two of the hall's goods make together |
| `Goods` | A spot where one of the weighing goods lies |
| `Gate` | The iron grate the puzzle lifts |
| `Coffin(Rank, "piece")` | A coffin of that burial rank holding the named piece among its goods |
| `Waker` | A statue that stands up as a dead guardian after the third wrong loosing |
| `Structure(kind)` | Any structure of the game, as dressing |
| `Creature(kind)` | A creature that stands there from the start |

## Text

Every line of a tomb is in `data/text/tombs.ron` under its id: its name, the line on entering, the puzzle's lines and the riddles, and each piece's name and history. The loader says which line is missing. A riddle tomb needs at least as many riddles as answer spots, with no two riddles sharing an answer.

## Checks

`cargo test -p dungeon_core tomb` loads every file and refuses a map that leaves its footprint, moves an exit or uses a stray glyph. The validator's check 13 holds every laid tomb to its socket, its puzzle and its reach from the field's entrances.
