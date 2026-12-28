# Fields and mounds

`profiles.ron` lists the kinds of field in the region and the rings that set their danger. `mounds.ron` describes the mounds on its surface. Both are [RON](https://github.com/ron-rs/ron).

## Scale

One tile is the space one looter stands in, about five feet. All levels of a field (surface, crypts, maze, deep) share one grid, so a shaft at a tile lands on the same tile below.

A full field is 360 by 240 tiles on every level. That is the extent of the reference maps at this tile size, as recorded under "Scale" in the generator document and "Map scale" in the game design document, and about nine times the area of the 100 by 100 map the first build used.

## Rings

The region around the camp is divided into rings. The ring a field lies in decides how deadly it is, and the field's profile decides its shape.

| Ring | District tiers | Surface crypt tier |
| --- | --- | --- |
| `near` | 1 to 2 | as the mound size gives |
| `middle` | 1 to 4 | as the mound size gives |
| `far` | 2 to 5 | one higher |
| `beyond` | 3 to 5 | one higher |
| `beyond_dark` | 4 to 5 | two higher |

The last two rings hold no field when the region is made. After the ending the old diggers sell the way to one new field at a time beyond the far ring; after the new serpent's ending those fields lie in `beyond_dark`. Both set `themes_repeat`: too few themes reach tiers 3 to 5 to fill twelve districts once each, so a maze there deals a theme again past its `max_per_field`, as the generator does whenever a tier's themes run out, and the checker counts them that way.

## Field kinds

| Profile | Fields in ten | Size | Mounds | Cairn / barrow / great barrow | Maze |
| --- | --- | --- | --- | --- | --- |
| `cairn_scatter` | 4 | 288 by 192 | 40 to 60 | 70 / 30 / 0 | none |
| `barrow_field` | 3 | 360 by 240 | 80 to 100 | 20 / 62 / 18 | none |
| `maze_field` | 2 | 360 by 240 | 90 to 110 | 20 / 60 / 20 | 11 to 12 districts, 350 to 450 rooms, 250 to 400 side crypts |
| `kept_house` | none: a hexagon of the open country with a kept house under it | 508 by 388 | 1 | 0 / 0 / 100 | 2 to 4 districts, drawn in `data/delves.ron` |
| `deep_field` | one in the region | 360 by 240 | 95 to 110 | 20 / 56 / 24 | 12 districts, 380 to 450 rooms, 280 to 400 side crypts, the deep below |

On the upper floor a cairn has one chamber, a barrow two or three, and a great barrow four to eight, most of them laid out to one of the floor plans in `rust/dungeon_core/src/barrows.rs`.

### Lower cairns

Only the first field in a new region uses [lower_cairns.ron](../lower_cairns.ron). The generator takes `share` percent of single-chamber cairns outside the Bronze Age set, rounded and clamped to `count`. It picks safe stair sites with room underneath and keeps a separate complex for each mound. The surface mouth and both floors use one zone.

Each plan has a landing `L`, a hall `H`, side chambers `.` and a vault `V`. Adjacent letters or dots connect north, south, east and west. Rotate or mirror the whole plan and each room independently. The `spacing` range keeps room centres farther apart than the largest stamp. The middle of each outer wall must be clear on the inside for a passage.

The first hall and every `bridge_interval` halls after it use `crossings`. In these stamps alone, the deep channel `=` is an open pit and the shallows `~` become a permanent stone span. The other rooms use ordinary crypt glyphs. Both vaults have a floor trigger `^` rolled against the mound's trap table. The landing has no traps, guards or furniture.

### Why the district cell is 80 tiles

The maze is laid out on a coarse grid of 80 by 80 cells, four across and three down under a full field, and eleven or twelve of the twelve cells become districts. The twelfth, when left out, is solid rock or flooded.

A smaller cell cannot hold the rooms the design asks for. A district of 30 to 40 rooms and 20 to 30 side crypts covers 2,500 to 3,800 tiles with its stamps, walls included. In a 60 by 60 cell that is 70% to 105% of the ground before a single corridor is cut. In an 80 by 80 cell it is 40% to 60%, which leaves the 30% to 45% of open floor the design documents aim for once corridors are in. The checker holds every theme to 60% at its largest counts.

### Mound packing

A field is laid out by one of the ten lies of the land in `lies.ron`. A region deals the whole list out before any lie comes round again (`Region::lie`, from the region's seed, so no save keeps it). A field made alone has the first of them, `crown`, unless `FieldParams::lie` says otherwise. The shapes are drawn in `rust/dungeon_core/src/lie.rs`: each gives every tile a rank (the greatest mounds take the lowest), ground it leaves open, ground no mound may have, and the courses of its streams and roads. `moorland.rs` then paints the ground: water, mire, roads, six kinds of cover, groves and stones. In `lies.ron`, `line` is what the map of the country says of the field, and `marsh`, `pools`, `woods` and `heath` are hundredths of an ordinary moor's. Look a change over with `cargo run --release -p dungeon_core --example field_map -- <folder or -> <profile> <lie or all> <seeds>`.

The `crown` lie has one circular hill at its center. The largest intact graves with the highest burial ranks take the summit. The surrounding mounds follow concentric circles, with smaller graves toward the edge. The outer circles continue as arcs at the long ends of the moor. Small cairns stand by the trail, including a plundered one when the field rolled any.

A mound keeps 12 tiles from the next in every lie, and the last few of a crowded field at least 8.

At 12 tiles between footprints, 110 mounds use about three quarters of the ground inside the margin. The checker allows a profile up to four fifths. The generator derives the hill radius and ring spacing from the footprints and `mound_spacing`. It fills opposite sides of each circle in turn, shifting a footprint a few tiles in or out to leave room for nearby crypts. If a crowded roll leaves a few markers or cairns over, it fits them between bands, reducing their spacing to at least two thirds of the usual distance if needed. The hill stays with its field when the looter travels. Fields generated before save version 59 keep their old terrain.

## Fields of a profile

| Field | Meaning |
| --- | --- |
| `weight` | How many fields in ten are of this kind |
| `one_per_region` | The region holds exactly one. It counts as one share in ten |
| `open_country` | Not a field: it lies on a hexagon of the open moor and is never dealt to a region |
| `rings` | Rings the kind may lie in |
| `size` | Width and height in tiles of the field's own part. A field of a region lies in the middle of a hexagon of 480 by 360 with the open country round it (`FieldParams::land`), so its levels are 508 by 388 |
| `margin` | In a field made alone: tiles of bog and reeds round the edge of the surface, kept clear of mounds |
| `mounds`, `mound_spacing` | How many mounds, and the fewest tiles between two footprints |
| `mound_sizes` | Percent of the mounds that are of each size in `mounds.ron` |
| `authored_sockets` | Sockets reserved for authored tombs: in great barrows, and two in the maze where there is one |
| `maze` | `None` for a field of crypts only, or the block below |

| Field of `maze` | Meaning |
| --- | --- |
| `entrances` | Mounds that lead down into the maze, at most two over any one district |
| `district_cell` | Side of one cell of the coarse district grid |
| `districts` | Cells that become districts |
| `extra_links` | Links added on top of the spanning tree, in percent of its links |
| `secret_links` | Secret doors between neighbouring rooms of different districts |
| `rooms`, `side_crypts` | The whole maze must land inside these counts |
| `min_loops` | Fewest loops in the maze: three for each district |
| `safe_radius` | Walking distance from the first entrance inside which no room of tier 4 or more may lie |
| `deep` | Whether the level under the maze is generated beneath the far districts |

## Mounds

A mound has a size and a state.

Size sets the footprint on the surface and how many chambers the crypt has. The crypt starts from an `Entry` stamp of the `crypts` set, placed so that its `<` lies under the mound's way in, and the other chambers hang on its exits by `chamber_roles`. A cairn is a single `Entry`, chosen from those that hold a burial. `may_lead_down` and `lair_chance` are percent chances that the mound may be picked as a maze entrance, which adds a `Descent` chamber, or holds a `Lair`.

Great barrows with more than one way out of their entry can take a hand-made tomb before the surrounding crypts grow. Large sockets get first choice. The tomb counts toward the minimum chamber count. If the remaining passages are blocked, a small cell can open through a bare outer wall of an ordinary chamber.

Which sizes a field has, and in what shares, is set by `mound_sizes` in its profile.

State sets what it costs to get in (`entry_steps`, in order), what the looter can read from outside (`tell`), and what is left inside: the shares of quiet, restless and plundered burials, a multiplier on goods value, whether traps are still armed, and the condition range of metal goods.

A state with `has_crypt: false` is a mound with nothing under it. Two in a hundred are marker stones, which teach the looter to read the tell before digging.

`other_ways` are ways in besides the one the state gives, for a looter without the usual tool or with a reason to avoid the door. Each lists the sizes and states it applies to.

Turns and noise follow the obstacle table of the generator document. A higher skill lowers the turns and never the noise.

## Checking

```sh
cargo run --manifest-path tools/barrow_data/Cargo.toml -- check
```

The checker proves that the district grid holds the districts, that the surface holds the mounds at their spacing, that enough mounds are of a size that can lead down, that every tool opens some way into a mound, and, for every ring a maze field may lie in, that the themes that ring can be dealt fill the districts, reach the room and side crypt targets, cover every tier, and fit their cells.
