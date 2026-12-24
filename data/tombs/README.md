# Hand-made tombs

One file per tomb, read by `rust/dungeon_core/src/tomb.rs`. The field generator keeps a few rooms of every barrow field, maze field and deep field as sockets (`authored_sockets` in `data/fields/profiles.ron`) and fills each with a tomb from here that fits it. A tomb is laid at most once in a region. A socket no tomb fits is cut as a plain room.

## The file

```ron
#![enable(implicit_some)]
Tomb(
    id: "mothers_ear",          // the file name without .ron
    socket: Small,              // Small, Large, Final or Heart: the footprint, see below
    profiles: ["barrow_field"], // field kinds it may lie in (empty: any)
    rings: ["near"],            // rings of the region (empty: any)
    tiers: (1, 2),              // tiers of the room it is cut in
    themes: [],                 // maze district themes (empty: any)
    under: Crypt,               // Any, Crypt (a great barrow's crypt), Maze or House (a kept house)
    rows: [ ... ],              // the map, exactly the socket's size
    places: [ ('1', Ear), ... ],// what stands on each digit
    pieces: [ (id: "listeners_torc", kind: Torc, make: Silver) ],
    puzzle: Riddle,             // optional: Riddle, Scales(goods: [...]), Drain, Kindle or Tithe
)
```

## The map

The map is drawn on the socket's own footprint, `common_socket_small` (13 by 9) or `common_socket_large` (25 by 15) in `data/stamps/common.ron`. Every tile the socket leaves blank (`#` outside its edge) must stay `#`, and its exits (`X`) must stay where they are, or the file is refused. Inside, use the stamp glyphs of `data/stamps/README.md` (`#` wall, `.` floor, `,` rubble, `~` water, `=` deep water, `o` pillar, `X` exit) and digits for the things in `places`. A digit on a wall tile (the ear, a verse) is cut as wall with the thing in it; a gate is cut as a doorway; anything else stands on floor. Every floor tile must be reachable from an exit; in a `Drain` tomb deep water counts as floor, since its answer drains it.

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
| `Waker` | A statue that stands up as a dead guardian: in a weighing hall after the third wrong loosing, in a forge one for each brazier lit out of turn (as a stone warden) |
| `Lever` | A lever with a sign on it, in a `Drain` tomb. The one the verse names drains the tomb: deep water falls to shallows, shallows to stone. Any other shuts the tomb's door and floods it, as the rising-water snare does |
| `Verse` | Words cut in a wall: in a `Drain` tomb the line of the hymn that names the right lever's sign, in a `Kindle` tomb the order of the braziers |
| `Brazier` | A cold brazier with a sign on its bowl, in a `Kindle` tomb. Lit in the order of the verse they lift the gate; one out of turn, or a lit one put out, puts them all out |
| `Offering(Rank)` | A chest of grave goods of that rank, with no named piece |
| `Bowl` | The bowl of a `Tithe` tomb. "Ask the gate" weighs what lies in it against everything the looter carries: a tenth or more lifts the gate. What is laid in it is kept either way |
| `Vessel` | Where the jar of the field's hand of the lich stands, moved here from the hidden room it was given. Bare floor where the field has no hand |
| `Structure(kind)` | Any structure of the game, as dressing. A `Door` stands open until something shuts it |
| `Creature(kind)` | A creature that stands there from the start |
| `Prize(kind)` | What holds the one thing kept in a kept house. `data/delves.ron` says what the thing is |
| `Sleeper(kind)` | A statue that gets up as that creature when the kept thing is lifted |
| `Fall` | A grate that hangs open in a doorway and comes down when the kept thing is lifted |

The files `house_*.ron` are the last chambers of the twelve kept houses (`data/delves.ron`), one each. Their socket is `Heart`: the outline is their own, whatever its size, with a way in at the edge, and none is ever dealt to a field.

## Text

Every line of a tomb is in `data/text/tombs.ron` under its id: its name, the line on entering, the puzzle's lines and the riddles, and each piece's name and history. The loader says which line is missing. A riddle tomb needs at least as many riddles as answer spots, with no two riddles sharing an answer. A `Drain` or `Kindle` tomb needs a `signs` list with at least as many signs as it has levers (two or more) or braziers (three or more), no two alike, and exactly one `Verse`; each is laid with signs dealt by chance, so the answer changes from game to game. A `Kindle` tomb needs one `Gate`. A `Tithe` tomb needs one `Bowl`, one `Gate` and one `Verse`. Words may name the setting with `[terms]` from `data/text/names.ron`.

The lines each kind of puzzle needs, besides `name` and `enter`:

- `Riddle`: `ear`, `listen`, `listen_again`, `listen_done`, `empty`, `handful`, `deaf`, `right`, `wrong`, `done`, `reliquary`, `reliquary_open`, `shut`.
- `Scales`: `scale` (with `{weight}`), `level`, `loose_right`, `loose_wrong` (with `{report}`), `sinks`, `rises`, `holds` (with `{nth}`), `wake`, `done`, `waker`.
- `Drain`: `lever` (with `{sign}`), `hymn` (with `{verse}`), `pull_right`, `pull_wrong`, `pull_held` (the door could not shut), `pull_flooding`, `pull_done`.
- `Tithe`: `bowl`, `verse`, `empty`, `paid`, `short`, `wake`, `done`, `waker`.
- `Kindle`: `brazier` (with `{sign}`), `order` (with `{verses}`), `order_first`, `order_then`, `order_last` (each with `{verse}`), `kindle_right`, `kindle_wrong`, `kindle_done`, `snuffed`, `wake`, `done`, `waker`.

## Checks

`cargo test -p dungeon_core tomb` loads every file and refuses a map that leaves its footprint, moves an exit or uses a stray glyph. The validator's check 13 holds every laid tomb to its socket, its puzzle and its reach from the field's entrances.
