# The Grubstake

From your bedroll, take two steps south to get outside. Follow the road east. The alehouse is up the lane under the red canvas. Garrow’s wagon stands across the road, and the post and trail are to the south. Left-click a roof to walk through the flap. Right-click it to read the name and dimensions.

## Walk-in shelters

The map covers 96 × 60 cells. A first visit has 45 single flies, 36 small tents including your own, 30 shared tents and four pavilions. Two of the pavilions gain permanent roofs. When the Sealkeepers arrive in the second act, their grey pavilion goes up west of the alehouse. The same floor and door remain usable. The private shelters have between one and nine clear cells. Other looters’ gear can be examined. The chest in the blue-striped tent is yours.

A plan overlays plain ground. Its coordinates start at the northwest corner. Count the door column from zero along the south side. A zero span means an outdoor counter or board. A seam separates cells and blocks diagonals. The two cells of the alehouse door line up with the road. The awning lifts as you approach, two steps from the threshold. Arriving at a table leaves the current camp visit and its offers intact.

The plan symbols 1 through 5 mean bedroll, pack, chest, tool rack and table. The bar and dice table use `=` and `!` to reach Bruna. The map table uses `?` for the diggers. The chalked table uses `~` for conversation. At `%` a looter sits and hears where to hire help. A step gets them back up. Three retirees can sit by the map. All the names remain available through the diggers.

## Work and saves

Day one adds boards, and day three adds the frame. At a dawn, check net silver paid out by the fence across all looters. After 2,000 silver, complete the forge on the first dawn and the alehouse roof on the second, allowing at least one dawn after framing. At 10,000, finish the infirmary, shop and bunkhouses on successive dawns. Later refunds leave completed buildings in place. The existing economic stages still control prices and services. The building dates travel with the looter across fields.

The Last of the Line ending completes the town immediately. Only the Quiet Moor ending leaves the Sealkeepers trading in their tent.

Version 44 loads version 43 worlds and shelved fields. Older versions, including the early Grubstake preview, predate the current story and ending data and remain incompatible. Preserve a copy of the old save folder to play it with the older build. Replays recorded on the old map cannot be replayed against the new geometry.

## Checks

The core settlement tests walk every door, try forbidden diagonals, check table range and storage, and exercise dawns and inheritance. Run `cargo test -p dungeon_core`. After building the extension and importing Godot assets, run the existing smoke scene with `--scenario=settlement`, `--scenario=camp` or `--scenario=region`. Use a new throwaway folder for each `--save` argument. The smoke script clears that folder’s game saves.
