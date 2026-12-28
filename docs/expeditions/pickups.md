# Will I still make it back with this?

A looter carries 23 of 24 stones. A four-stone shovel fits in the bag. Picking it up puts them at 27 stones, costs half as much time again per step, subtracts two from Agility rolls and makes sneaking onto a stone bridge a gamble. Which other find is worth leaving behind?

## What the player could see in 0.85

The [pack gauge](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/rust/dungeon_godot/src/inventory_ui.rs#L295-L324) gave the current load. The [item card](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/rust/dungeon_godot/src/inventory_ui.rs#L120-L145) gave the item’s weight. Adding those numbers by hand misses [the rounding on coins and the fixed weight of a quiver](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/rust/dungeon_core/src/entity.rs#L1728-L1738).

The cost of being wrong is largest near the [burden boundaries](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/rust/dungeon_core/src/carry.rs#L110-L170). A full pack can still be within the weight allowance. A nearly empty one can leave the looter pinned. On stone the [first careful step](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/rust/dungeon_core/src/drop.rs#L113-L138) changes from a free crossing to a balance check as soon as the load exceeds the allowance. A blow can still upset the looter on either crossing. Running and wooden planks have different rules.

## Design evidence

The [Cogmind manual’s parts window](https://www.gridsagegames.com/blogs/files/Cogmind_Manual_%28booklet%29.pdf#page=23) puts mass beside propulsion support and signals overload. It gives the player a way to connect equipment with movement time. Here the useful comparison is between a known load and what another piece will do to the return walk. Cogmind’s thresholds would tell us little about a looter crossing a bridge.

In [Inventory Management, Revisited](https://www.gridsagegames.com/blog/2016/06/inventory-management-revisited/), Kyzrati describes reducing the number of inputs for actions repeated throughout a run. Cogmind can assume one ground item per square. We have piles, several bags and partial stacks. Keep the existing quick keys immediate and show the forecast where the pointer or Tab already selects the goods. The [Game Accessibility Guidelines on colour](https://gameaccessibilityguidelines.com/ensure-no-essential-information-is-conveyed-by-a-fixed-colour-alone/) support spelling out the change, since the gauge colour alone cannot tell a player what happened.

## Decision and limits

- Keep the current load at the top. In the card, show the selected transfer’s resulting stones, allowance, burden, step cost, Agility penalty and whether sneaking onto a stone bridge costs a roll. The burden multiplier describes walking on foot. Terrain, gait and wounds can still change the total time.
- Right-clicking an offered ground item or pile shows its forecast in the menu note. Ground collection tries the bag, carried sacks and belt in order. A whole pile is taken from the top. Its forecast assumes fragile things survive. The pack’s Take all button previews moving the displayed storage or the ground list into the bag alone, in the same order as that command.
- Project into copies of the destination grids. Reuse cell sizes, stacking, weight, current perks and carrying limits. A pile may only partly fit. The preview spends no time, calls no random generator and reveals no unopened container contents or unidentified values. It cannot predict later identification rolls, interruptions, expiring effects or where a displaced item will land in an equipment swap. An occupied equipment slot gets no speculative weight.
- The default panel reserves 540 pixels for the load line, with the icon beside the two rows above it. The line fits to the measured width. Context menus wrap their notes. No prompt, new key or saved field is needed.
- If Lore can identify a stone midway through taking several gems, the line says “est.” Two uncut stones may stack until the looter identifies the first one. They may then need another cell, displacing a later find. The note avoids revealing whether two unknown gems actually match.

## Checks

The carrying tests compare forecasts with actual pickups at load boundaries, a last coin poured into a nearly full stack and a pile that makes new stacks. The menu tests cover inaccessible chests, a carried urn, breakage warnings, pace, Agility and pinned movement. The inventory test compares one item, the pile, a drag and the state after placement. The Godot `pack` run selects the last shovel with reverse Tab and compares its forecast with the load after double-clicking it.

For a player test, put an empty stone crossing between the entrance and a choice of finds. Set the initial load just below the limit. Before pickup, ask which find keeps the crossing free of a roll and how much slower the other return will be. Repeat with a nearly full coin stack and with the mouse put aside. Record correct predictions, unnecessary transfers and whether the player opens a help screen. A player knowingly accepting a risk is a useful outcome even if the die goes against them.
