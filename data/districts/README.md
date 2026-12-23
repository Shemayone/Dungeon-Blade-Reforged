# District themes

A maze district is one cell of the field's coarse grid, about 80 tiles on a side: the columns are of uneven width, each is cut across at its own heights, and the borders between districts step in and out. A district's counts are scaled by the ground it got. Its theme decides how it is laid out, what it is built from, who lives in it and what it pays. Each file here is one theme in [RON](https://github.com/ron-rs/ron), and its chamber stamps are in `data/stamps/` under the same name.

The eight themes are the ones named in the generator document. All text is original to Dungeon Blade, and the names are working titles until the setting file arrives.

| Theme | Tiers | Layout | Rooms | Side crypts | Most per field |
| --- | --- | --- | --- | --- | --- |
| Ossuary galleries | 1 to 2 | `Galleries` | 30 to 42 | 20 to 36 | 3 |
| Kin vaults | 1 to 2 | `Spine` | 22 to 30 | 36 to 50 | 3 |
| Keepers' quarters | 1 to 3 | `HallAndRooms` | 34 to 46 | 6 to 14 | 2 |
| Drowned halls | 2 to 3 | `Causeways` | 24 to 32 | 18 to 28 | 2 |
| Warriors' rest | 2 to 4 | `Ring` | 26 to 32 | 22 to 30 | 2 |
| Old diggings | 2 to 5 | `CaveWalk` | 30 to 44 | 10 to 22 | 1 |
| Shrine | 3 to 5 | `Axial` | 30 to 38 | 10 to 20 | 2 |
| Kings' row | 4 to 5 | `Courts` | 18 to 22 | 12 to 18 | 1 |

The counts are sized to the cell. At its largest counts the stamps of a district may cover no more than 60% of an 80 by 80 cell, which leaves the rest for corridors and solid rock, and the checker holds every theme to that. A district of richer, larger rooms therefore has fewer of them. Old diggings is the cave district, and a maze has at most one.

## How a district is built

1. The field deals the district a theme allowed at its tier, by `weight`, using no theme more than `max_per_field` times.
2. The carver draws a room count from `rooms`, a side crypt count from `side_crypts` and a lair count from `lairs`.
3. It places the `required` rooms first, then deals the rest by `role_shares`. Within a role it picks stamps by their `weight`, from the sets in `stamp_sets`, skipping stamps whose `tiers` exclude the district's tier. Sets are listed most specific first, and a stamp from the first set counts three times as likely as one from a later set.
4. The great works in `works` are set down, each drawn afresh, on at most 42% of the ground. The rooms they bring are taken off the counts of step 2.
5. The corridors are cut, either by the `layout` recipe or, in `woven` percent of districts, from one work to the next. Each recipe bends, slants and shifts its lines by chance, so that no two districts of a theme are cut alike. The rest of the rooms are hung on the corridors. `Cell` stamps are hung with their front exit facing in.
6. `Entry` and `Descent` stamps are placed where the field has decided a way up or down goes. `Lair` stamps go furthest from the district's own entrances.
7. Tombs get a burial rank from `ranks` and a state from `tomb_states`. Rooms roll contents from `contents`.

## Great works

A great work is a set piece of many rooms, laid out as one thing by those who dug it. `rust/dungeon_core/src/works.rs` draws them, and no two of a kind come out the same.

| Kind | What it is |
| --- | --- |
| `Street` | A corridor with side crypts of one pattern, door facing door |
| `Star` | An eight-sided hub with a tomb on each slanting side |
| `GreatHall` | A long hall of pillars with recesses down its walls |
| `Comb` | A narrow hall with burial fingers cut into both sides |
| `Catacomb` | Lanes crossing between square piers, the dead in the piers |
| `Block` | Rooms wall to wall inside one outline |
| `Enfilade` | Rooms one behind the other on a single axis |
| `Nested` | A tomb inside a walk that goes all the way round it |
| `Cloister` | An open court with small rooms on every side |
| `Procession` | A broad avenue between recesses, to a shrine at its head |
| `Warren` | Burrows and dens in bare earth |
| `Cruciform` | Four arms about a crossing, a grave at the end of each |
| `Rotunda` | A round chamber with a ring of pillars |

## Layout recipes

Lengths are in tiles and every pair is a lowest and highest value.

| Recipe | How it arranges the district |
| --- | --- |
| `Spine(spines, cell_gap, cross_every)` | Lays `spines` parallel main corridors across the cell. Hangs `Cell` stamps on both sides of each, `cell_gap` wall tiles apart, where zero means neighbours share a wall. Joins the spines with a cross corridor every `cross_every` tiles and puts a `Hall` where the widest crossings fall. Other rooms go at spine ends and between spines |
| `Galleries(galleries, length, crossings)` | Lays `galleries` long `Passage` stamps end to end in parallel lines of about `length` tiles, joined at their ends like the teeth of a comb and by `crossings` cross corridors with a `Hall` at each. Cells and rooms open off the galleries |
| `HallAndRooms(halls, reach)` | Places `halls` halls near the middle and rings each with rooms on corridors `reach` tiles long. Rooms may open into each other. Corridors between halls are the main way |
| `Ring(rings, radius)` | Cuts `rings` square ring corridors of about `radius` tiles from a core `Hall`. Rooms and cells line both sides of each ring, and four spokes join the rings to the core |
| `Axial(axis_length, side_pairs)` | Cuts one main axis of `axis_length` tiles from a `Hall` at one end to the largest `Shrine` at the other, with processional `Passage` stamps along it. Places `side_pairs` pairs of rooms mirrored across the axis. Stamps with `mirror: false` keep their handedness |
| `Causeways(water, deep)` | Floods `water` percent of the district's open ground, `deep` percent of that too deep to wade. Rooms stand as dry islands. Causeway `Passage` stamps and 1-wide dry walks join them, and every room keeps one route that needs no wading |
| `Courts(avenue_width, courts)` | Cuts one avenue `avenue_width` tiles wide across the cell. Places `courts` forecourt `Hall` stamps along it, each with a `Vault` behind it and solid rock between. Lesser rooms and cells line the avenue |
| `CaveWalk(dug, dead_ends)` | Digs `dug` percent of the cell as wandering 1-wide tunnels, `dead_ends` percent of which end blind. Sets stamps into the tunnels where they fit. Walls are left rough: the carver may shave or pad a stamp's outer wall by one tile |

## Fields of a theme

| Field | Meaning |
| --- | --- |
| `id`, `name`, `summary` | File name, display name, and one line for the map legend and rumours |
| `tiers` | Lowest and highest district tier the theme may be dealt at |
| `weight`, `max_per_field` | Relative chance of being dealt, and the most districts of this theme in one field |
| `stamp_sets` | Stamp sets to draw from, most specific first |
| `layout` | One of the recipes above |
| `rooms`, `side_crypts`, `lairs` | How many of each to carve. Side crypts are `Cell` stamps and are not counted as rooms |
| `required`, `role_shares` | Rooms that must exist, and the relative chance of each role for the rest |
| `works` | `count`, the fewest and most great works (a large district gets one more), the relative chance of each of its `kinds`, the percent of districts whose corridors are `woven` from work to work, and `living: true` where people lived in them and few are buried |
| `corridors` | `width` of side passages, `main_width` of the main way, and the percent of `dead_ends` and `diagonal` cuts. A diagonal way goes a tile over for a tile on |
| `ground`, `wall_style`, `floor_style` | `Paved` or `Earth`, and art keys for the front end |
| `rules` | See below |
| `ranks` | Relative chance of each burial rank for the district's tombs. A stamp is only used for a rank it lists |
| `tomb_states` | Percent of quiet, restless and plundered tombs at the theme's lowest tier. For each tier above it, `restless_per_tier` points move from quiet to restless |
| `contents` | The room content table for this theme, in percent |
| `wandering` | The wandering result table for this theme, in percent |
| `creatures` | Who answers a `creature` result or sits in a room that rolled an occupant |
| `loot_bias` | Percent multipliers on the grave good type table. 100 is no change |
| `traps` | Relative chance of each trap family |
| `gate_bias` | Percent multipliers on the gate table, for links that leave this district |
| `dressing` | What `d` sockets and empty rooms are furnished with |
| `signs` | Wandering results that are no fight |
| `arrival` | Log lines for the first time the looter enters the district; one is drawn |
| `names` | The district's own name is drawn as "the {adjective} {noun}" |
| `rumours` | What the camp may sell about a district of this theme |

### Rules

| Field | Meaning | No change |
| --- | --- | --- |
| `noise_carry` | How far noise carries, in percent | 100 |
| `light_burn` | How fast torches and lamps burn, in percent | 100 |
| `dread_gain` | Dread gained from each source, in percent | 100 |
| `wander_base` | Percent chance of the wandering check made every 50 turns, before alarm is added | 5 |
| `gutter_chance` | Percent chance, per ten turns, that an open flame goes out | 0 |
| `collapse_chance` | Percent chance that digging or breaking brings down more roof. Replaces the 1 in 6 for rubble when higher | 0 |
| `lit_braziers` | Percent of the district's braziers found burning | 0 |

### Creatures

```ron
(id: "wight", weight: 6, from_tier: 2, to_tier: 5, local_name: Some("head of the house"))
```

`id` is a creature of the roster. `from_tier` and `to_tier` default to 1 and 5. A `creature` result draws, by weight, from entries active at the district's tier whose roster tier is no higher than the district's. A `creature_tier_up` result draws from entries whose roster tier is one above it. Creatures of a lower tier come in larger groups; the bestiary sets group sizes. An entry may not appear more than one tier below its roster tier.

`local_name` is what the log calls the creature in this district. It changes the name only.

### Dressing

`place` is `Floor` (stands on a `d` socket or free floor and blocks the tile), `Litter` (lies on the floor and can be walked over) or `Wall` (on a wall beside a floor tile). `holds_goods` marks dressing that loose goods may be found on or in, which is where a room's goods go when it has no container.

### Rumours

`text` may use `{district}` for the district's drawn name, `{way}` for the compass direction from the first entrance and `{mound}` for the nearest mound that leads down. `truth` is `True` (sold only where the field makes it so), `False` (never true of this theme) or `Either` (the field decides, and the camp sells it both ways).

## Ids used across files

Until creature and item files exist, the checker keeps the lists these files may name, in `tools/barrow_data/src/check.rs`. They are the snake_case forms of the names in the design documents.

- Creatures: the 23 generated creatures of the roster, `rat_pack` to `hand_of_the_lich`.
- Grave goods: `coins`, `pottery`, `drinking_vessels`, `jewellery`, `gems`, `weapons`, `armour`, `tools`, `figurines`, `burial_mask`, `organ_jars`, `scrolls`, `sorcerous_item`.
- Trap families: `pit`, `blade`, `missile`, `gas`, `isolation`, `curse`.
- Gates: `archway`, `door`, `bricked_wall`, `rubble`, `secret_door`, `flooded_stretch`, `portcullis`, `locked_seal`.

## Checking

```sh
cargo run --manifest-path tools/barrow_data/Cargo.toml -- check
```

Among other things the checker proves that every role a theme asks for has a stamp at every tier the theme can be dealt at, that every burial rank has somewhere to be buried, that the tables add up to 100, and that there is something to meet at every tier and something stronger to come looking.

## Text elsewhere

`data/text/places.ron` holds the line shown on entering a district and its Examine text, keyed by theme id. It calls the ossuary galleries `ossuary`; every other id matches. It also has Examine text for mound sizes and states under the same ids as `data/fields/mounds.ron`, apart from `marker_stones`, which carries its own `tell` here.

The text in these files follows the same rules as `data/text/`: no proper names of the setting are spelled out, and `{district}`, `{way}` and `{mound}` are filled by the game.
