# Following a crew from the trail

## Study before implementation

A player should be able to hear which mound a crew picked, follow its lantern, interrupt the dig, and see the survivors carry what they took back to the trail. The first field is the hardest place to offer that choice.

* In [Cogmind's cargo convoy design](https://www.gridsagegames.com/blog/2021/09/spicing-up-primary-maps-1-cargo-convoys/), Kyzrati describes a single announced convoy, ways to learn its route and the point where it leaves the map. This lets a player choose whether to seek it out, avoid it or ambush it. Here the convoy analogy ends at forewarning. People can stop to talk or work together. Give a bearing and a visible departure, then leave time for negotiation at the entrance.
* [Amit Patel's comparison of shared distance fields with individual searches](https://www.redblobgames.com/pathfinding/tower-defense/) applies to a crowd moving towards one goal. A full distance field pays for itself as the number of walkers grows. Here only one new crew walks, with three to five people. Keep the existing bounded A* and recheck moving blockers, doors and the stair on each approach. A crew must still be able to walk home if a negotiation changes its goal midway.
* [The existing expedition](../../rust/dungeon_core/src/expedition.rs) sets out for a maze room, so a first field with no maze cannot use it. It disbands a successful party through the flight rules. [The existing surface dig](../../rust/dungeon_core/src/restock.rs) can instead settle a mound while the player is away. Neither gives the player a return journey to follow here.

## Measurements

I read the three terrain grids of the [0.85 seed 7 save](../../rust/dungeon_core/tests/saves/v0.85/world.sav). Start at the [recorded trailhead](../expeditions/first-fields.csv) at (254, 275). Flood the surface in eight directions using walkable terrain and excluding all mound tiles. At each mouth with matching steps in the crypt, take the best adjacent distance plus one. Ignoring structures and actors gives a lower bound on the walk. Finding a diggable tomb needs further checks.

| Measurement | Result |
| --- | ---: |
| Mound mouths | 44 |
| With matching up stair | 41 |
| Nearest / median / farthest approach, steps | 13 / 111 / 153 |
| Approaches requiring a detour beyond grid distance | 9 |
| Largest detour | 17 steps |
| Within 60 steps / within 80 steps | 2 / 7 |
| Paired mouths with only one immediately walkable crypt neighbour | 7 |

The [mound weights](../../data/fields/mounds.ron) reserve 45 parts in 100 for capstones, 25 for buried entrances, 18 for earlier plunder, 10 for shafts and 2 for markers. Requiring an open, fresh grave at generation misses the common case. Allow picks to break an ordinary capstone, preserve any earlier work, and refuse buried mouths, shafts, seals and blocked stairs. A narrow stair needs room for people to file through both ways. A group waiting for the leader should leave the landing clear.

## Plan and checks

* Prefer a nearby small mound with a reachable unopened burial. Use the same named people, visit budget, wounds, conversation, noise and loot rules as the rest of the field.
* Check a bent route and actual stair crossings in both directions. Block the foot, interrupt work and pay the party off before entry. Check that nobody teleports or takes a second haul. Reload on the journey and compare the resulting events.
* On a generated first field check the destination against the real crypt and the trail against the real surface. In play, follow a friendly crew, listen for picks, step aside at the mouth, then watch the party go home. On another visit take their prize first and check what the crew reports.

## What plays out

The camp's departing crew gets a second check at the trail. They need enough members, space to muster and a real target. A party promised to a maze keeps that appointment. If there is no suitable burial, no party appears on the trail. While they are out, the same people leave their regular jobs and any replacements use the same ten places on the first field.

| Leg | How to recognise it | What can change it |
| --- | --- | --- |
| Outbound | The leader gives a bearing from the trail. | Follow them, ask for a share, or buy out the claim. |
| At the mouth | They unpack for eight turns. If the entrance is blocked by a capstone, picks begin to ring. | Hands work on the same stone as the player. A party of three takes 40 turns to break an untouched 120-unit stone. If they leave early, that work remains. |
| Going down | The lantern changes levels. Each member needs both ends of the stair clear and a free step beyond it. | Blocking either end can keep enough hands out to stop the dig. The crew waits up to the raid patience limit. |
| At the lid | The leader works for 40 units with enough hands nearby. | An agreed partner at the lid helps. Lifting it first can settle the same agreement. Taking the prize before they arrive ends their attempt. |
| Homeward | Survivors climb the same stair, walk back and leave one by one beside the trail. | A fight can still cost lives and part of the haul. A routed crew uses the normal flight rules. |

[The outing](../../rust/dungeon_core/src/procession.rs) saves the party, rival and mound indices, phase, escaped count and whether a dig was attempted. The gang already stores its target and work. Actor positions supply the route on reload. Returning to camp early settles only the progress made and the loot already taken. A completed dig produces one report and the same rival skips the normal offscreen dig that visit.

## Repeatable checks

The campaign comparison uses the unmodified release test in [campaign.rs](../../rust/dungeon_core/tests/campaign.rs). It sends a Warrior and a Knight on 25 trips apiece across the same six seeds. The death ceiling is 75 in 300. The near-ring haul must have a median of 150–400 silver and the median cost must stay at or below 60.

| Shared departures | Deaths in 300 | Median haul | Median cost |
| --- | ---: | ---: | ---: |
| [Before this change](https://github.com/Shemayone/Dungeon-Blade-Reforged/actions/runs/52298945907) | 61 | 160 | 26 |
| [Every trip with a fresh mood roll](https://github.com/Shemayone/Dungeon-Blade-Reforged/actions/runs/52313383683) | 79 | 164 | 26 |
| Every trip with a camp truce | 73 | 148 | 26 |
| Alternate returns with a camp truce | 71 | 181 | 26 |

These are whole-campaign results. A different early encounter changes later routes and rolls. The truce fixes the risk of a sudden attack on departure. Rotating the crews on alternate returns leaves a trip between shared departures for a solo dig. The first return still introduces a crew. The timing is set by `departure_interval` in [crews.ron](../../data/crews.ron).

Run `cargo test -p dungeon_core --lib procession::tests`. The little fixture puts a wall of pillars across the moor and a shut door before a coffin. It traces **every member** down and up, checks their last position at the trail, compares the events after reloading mid-dig and counts a partial haul once. Separate tests check a locked door, hidden burial, missing stair, occupied landing, an early withdrawal and a rout.

The seed 7 test checks the ten available places and a real generated target on level one. It drives just the crew's peaceful actions to isolate pathfinding from combat and other diggers. The smaller fixture uses the ordinary turn scheduler. Neither check estimates the odds of a crew surviving a contested dig.
