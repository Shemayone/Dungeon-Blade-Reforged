# A way round the hall

## What the first expedition asks

Would I cross a narrow span if I heard a guard on the far bank? Would I cross it again with a pack full of silver? The first decision belongs at the foot of the stairs, while the looter can still go back.

### Measuring 0.85

I used the eleven [lower plans](../../data/lower_cairns.ron) at tag `v0.85`. Each occupied square was a room. I joined cardinal neighbours, as the [generator](../../rust/dungeon_core/src/lower_cairns.rs) does. Starting at the landing, I counted the fewest room transitions to the vault by breadth-first search, then repeated the search with the entire hall removed. Numbering follows the order of the plans in the file.

| 0.85 plans | Shortest route | Route avoiding the hall |
| --- | ---: | --- |
| 01, 02, 06, 10, 11 | 2 | None |
| 03, 04, 05, 07, 08 | 3 | None |
| 09 | 4 | None |

Six plans contain a loop. Only 08 has two exits from the landing, and both lead back to the same hall before reaching the vault. In all eleven the hall cuts the only way through. This is a room-level result. Whether a particular walk crosses a span also depends on the orientation of the pit and its banks.

### What a useful loop does

- In [Tommy Thompson’s account of Unexplored](https://www.gamedeveloper.com/design/unexplored-s-secret-cyclic-dungeon-generation-), the routes around a cycle can trade distance for danger. Here both walks should remain useful on the way out, when the pack is heavier.
- [Kyzrati’s account of Cogmind](https://www.gridsagegames.com/blog/2019/03/roguelike-level-design-addendum-procedural-layouts/) compares main routes and isolated rooms across generated maps. A cairn has just one stair. Blocking the hall and testing access to an actual coffin is a better check here than counting loops.
- [Justin Alexander’s dungeon design essay](https://thealexandrian.net/wordpress/13085/roleplaying-games/xandering-the-dungeon) describes retreating and circling around an obstacle. A tabletop referee can describe the alternative when players ask. Here the floor itself needs to show where it starts.

These are design precedents. The checks below can establish access and distance. Whether players notice the fork or prefer either route needs a playtest.

## Plan

Keep all eleven plans and the existing rooms, burials, guards and floor triggers. Give 02, 06, 08 and 11 a narrow earthen passage through their side chambers. The paved way still leads to the hall. Show the start of the dirt track beside the stair, with no search roll, special tool or one-way drop. Use the same fork in a hall with or without a bridge.

| Plan | Direct links | Side links, including bends | Change |
| --- | ---: | ---: | --- |
| 02 | 2 | 4 | Thread an isolated side room between two bends. |
| 06 | 2 | 4 | Join the landing to the existing pair of side rooms. |
| 08 | 3 | 5 | Extend the old loop to the approach beyond the hall. |
| 11 | 2 | 4 | Reach the outer gallery from the stair. |

## Before and after

Start at `L` (landing) and head for `V` (vault). `H` is the hall, `o` a side room and `+` an empty bend. Solid lines (`---` and `|`) show the paved passages. Dots (`...` and `:`) show the earthen track. One line is one link. All four tracks add two links, and a bend carries no extra burial.

```text
    0.85               With the earthen track

02  Two links          Four to avoid the hall
    V              +...V
    |              :   |
o---H---o          o---H---o
    |              :   |
    L              +...L

06  Two links          Four to avoid the hall
    o---V              o...V
    |   |              :   |
o---o---H          o---o---H
        |              :   |
        L              +...L

08  Three links        Five to avoid the hall
    V                  V
    |                  |
    o              +...o
    |              :   |
o---H---o          o---H---o
|   |              :   |
o---L              o...L

11  Two links          Four to avoid the hall
o---V---o          o---V...o
|   |   |          |   |   :
o---H---o          o---H---o
    |                  |   :
    L                  L...+
```

In 08 one extra turn in the masonry links two existing rooms. The side walk joins the main walk one room before the vault.

The extra walking costs light and time. A side room can still have a guard or a trapped floor. Going around the hall avoids the crossing and the risk of taking a blow there. Pursuers can follow. The other seven plans stay intact. A field may have no forks because both the roll and free ground beneath each mound affect which plans appear.

Repeating the hall-removal check on the revised plans gave the side distances above and left all eleven direct distances unchanged. I also checked the thirteen room drawings separately. With every marked socket for goods, traps and guards treated as blocked, each room still joins its four potential openings on foot. The new bend is an empty passage and adds no room to the restock list.

### How much farther?

I sampled 512 tile layouts per fork in a separate Python model of the drawings, using seed 700. For each of the sixteen combinations of horizontal and vertical spacing from 12 to 15, I sampled sixteen crossing halls and sixteen ordinary halls. I varied room selection, rotation and reflection. From the stair I counted cardinal steps to any tile within reach of a coffin, first blocking the side exit, then blocking the hall. I treated every marked socket as occupied.

| Plan | Extra steps observed | Median extra steps |
| --- | ---: | ---: |
| 02 | 12–38 | 26 |
| 06 | 12–37 | 27 |
| 08 | 12–34 | 26 |
| 11 | 12–38 | 26 |

These are estimates for comparing the drawings. They exclude diagonal movement, time to creep over a span and moving enemies. They do not predict the number of turns a player will spend or the frequency of each plan in generated fields.

## Checks

1. Generate every design with a crossing and with an ordinary hall. Check the first steps from the stair. Follow the actual floor to a tile beside a sarcophagus, keeping clear of furniture and armed floor traps. Block the side exit to test the direct walk. Block the whole hall to test the detour. Count the walk lengths and check both routes lead back.
2. Count the designs that offer a detour, including 08. Rotate and mirror the plans, check that passage bends add no rooms, and keep the existing checks for intact stairs, isolated zones, clear landings and undisturbed random streams.
3. Use the seed 7 surroundings run for a real descent, return and lit bridge. The [0.85 save](../../rust/dungeon_core/tests/saves/v0.85/world.sav) has two instances of 02 at (258, 148) and (342, 239). The second has a bridge. Start a fresh game on that seed to compare the new forks. Loading the old field preserves its original masonry.
4. For player testing, show a fresh landing without naming the routes. Ask where each exit might lead. Repeat on the way out with a heavy pack and a pursuer. Record the route, steps and reason for changing course. If players repeatedly mistake the earthen track for a dead end, improve the cue before making more forks.
