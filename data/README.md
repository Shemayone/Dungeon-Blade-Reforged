# Game data

Every number the rules use lives here, in [RON](https://github.com/ron-rs/ron) files that `rust/dungeon_core/src/data.rs` loads once and checks as it loads. A file that is wrong stops the game with its name, line and what is wrong with it.

| File | What |
| --- | --- |
| `craft.ron` | How well grave goods are made, what that does to the price, and the budget each tomb was given |
| `items.ron` | Every kind of item: size, weight, price, and what it does as a weapon (reach, range, what it shoots and how long it takes to load), armour or container |
| `materials.ron` | Metals, conditions, gems and coins, with what each does to a check and to a price |
| `creatures.ron` | Stat blocks |
| `barrow_dead.ron` | The barrow hound, the barrow bowman, the cairn walker, the keener, the pyre-dead and the oathman: whose places they take, at which tiers, how often and how many to a mound or district, and the numbers of what each one does |
| `wildlife.ron` | The animals of the woods: herds to a hexagon by its ground and by the woods beside it, how near a looter may come, how far each kind runs, days until a killed one is replaced, meat and hide, a boar's patience and charge, a fox's hunting, and how long raw meat keeps. How many go together is `group` in `creatures.ron`. |
| `spots.ron` | The small places of the open country: which kind of ground has which, how common they are, what going over one turns up, and whether it has a roof, water or a use for a coin |
| `bushcraft.ron` | Living out in the open country: turns and wood for a fire and a lean-to, how berries, mushrooms, fish and smoked meat feed and keep, and how fast the cold comes on by night, in rain, wind and water |
| `bogwalkers.ron` | Outer radius, terrain search, spacing, trail clearance and wake distance. Starting and maximum totals count the dead. Disturbance, completed digs and wet weather raise the field’s total. |
| `recovery.ron` | `bandage_speed` divides the time left on a light wound, rounded up to a whole tick. `serious_days` measures full days after treatment. |
| `voices.ron` | Whisperer dispositions, question and scouting intervals in turns, distances in tiles and chances in percent. Each reply changes trust, attachment and resentment in that order. |
| `backgrounds.ron` | Starting ratings, kits and silver |
| `camp.ron` | Camp map, services, prices, specialist bids and the item kinds each buyer accepts or fears. Under `burglars`, prices, difficulties and `share` are paired in neutral, friendly order. The purse cap is in silver, the wage discount in percent and `share_reduction` in percentage points. The `silver` row sets the difficulty of a false count, the percentage of the debt offered and the reputation lost when caught. |
| Alehouse in `camp.ron` | Each `fare` row has an ID in enum order, a price in tenths of silver and optional Dread relief. The time at the dice table is `drinking_turns`. |
| `road.ron` | Weather and travel rules. The twelve `period_starts` are turns from dawn, paired with `periods` in `text/road.ron`. The first starts at zero and the dusk and evening entries align with the lighting rules. |
| Map in `camp.ron` | The middle of the camp's own hexagon. A blank is whatever the country has there, and every other letter is in the legend at its head. `signs` says what each trade sign shows. |
| `camp_life.ron` | What goes on in the camp by itself: when each cart comes and how long it stays, and the day of everybody who has one, as (turn since dawn, place, what they do). Nobody may have further to go than the time to the next line allows. A test walks every day of it. Words in `text/camp_life.ron`. |
| `palisade.ron` | The day the digging begins, the crew's turns for a stake, the stakes of a part, what four hours of work and a stake brought are paid. The line itself is the `#` in the map of `camp.ron`. Words in `text/palisade.ron`. |
| `camp_walkers.ron` | One background, a route of (x, y, extra turns at this stop) and a list of (leave, back, activity, destination) per burglar. Consecutive stops share one axis, including the last and first. Each day includes one mug, one skin fill and one bed. Times are turns since dawn, rounded up to a completed lap. |
| `field_walkers.ron` | `trail` and `barrow` give offsets from the signpost and mound mouths. `every` sets the spacing between candidate mounds. On the first field `first_limit` includes the signpost and both workers at each of the `openers` doors. `probe` is the number of turns spent testing the turf before digging. |
| `field_talk.ron` | `rich` is the pack threshold in whole silver. `stand` and `dread` set the check and risk of refusal. `turns` is the cost of helping, `work` the extra work credited to the door, and `reward` the item handed over once per seal. |
| `stamps/*.ron`, `districts/*.ron`, `fields/*.ron` | Read by the game since milestone 9: the chambers crypts and maze districts are built from, the eight district themes, mound sizes and states, and the field's size, mound counts and maze |
| `loot.ron` | Burial ranks, tier scaling, the grave goods table, what lies under a lid and wear by tomb state. `bronze_masks` lists the (tier, rank) pairs that use bronze for storied masks. Other storied masks are silver. `kinds` are the rarer things: `share` in a thousand rolls of a good, for the ranks or districts named. |
| `burials.ron` | Weights by rank for the customs of each mound, multipliers for grave goods, chances of keeping and adding rolls, trap counts and types, and the chances of a decoy and a floor hiding place. Multipliers and chances are percentages. |
| `rites.ron` | The rites: what each is rolled against, how long it takes and its prices; the numbers of each effect; the ladder of marks |
| `puzzles.ron` | Puzzle vaults: how often a district or a crypt gets one, how far its parts lie, and the numbers of each kind (offering order, light and dark, paired levers, statue gaze, weight plinth, name of the dead with its list of name-signs); what running costs |
| `testaments.ron` | Sealed testaments and writing in stone: turns and checks, how far a good reading shifts the roll, the bands of the table, how long afflictions last, the price of lifting a curse, how many stones carry lore |
| `snares.ron` | Rising water, slab levers, and the looter's own traps: how long a room takes to fill and what it costs, how big a room may be, how near a lever stands, turns to set a trap again, salvage a crossbow and rig a deadfall |
| `legacy.ron` | What a death leaves: how long a body lies before it may rise or be stripped and the odds of each, the marks at which the dead always rise, the creation points later looters gain, and what laying a body out takes and gives |
| `rumours.ron` | What the camp tells and how it takes to a looter: rumours held a visit by the camp's stage, what each kind of teller talks about and how often, how often a teller believes what they say, what a true tell or warning is worth, how soon a sold secret reaches a gang, standing with each trader, buying a stall out, and how dear and cheap the two goods of a visit are |
| `region.ron` | The region: which kinds of field lie in each ring, what the old diggers ask for the way to one, and how fast a field left alone is restocked |
| `country.ron` | The map of the country, one letter a hexagon: turns to cross each ground, chance of a meeting by day and by night, how far one sees, the road, the places of the camp and the fields, what going astray and following a light cost, the names set along the land, and on how many hexagons lone cairns lie. Run `ONLY=country python3 tools/art/build.py --extra` after a change to the rows, the road or the places. |
| `remains.ron` | The dead in the ground: the share of Bronze Age cairns and pit graves, the work of digging one up, and which trades, deaths, burials and fears there are and how often each comes up. The order of those lists is saved |
| `landmarks.ron` | The stone circle and the ruined tower of the open country: on what ground and how far out each may stand, what a count of the stones comes to, the silver and the grave, the tower's plan, and who has its fire at night |
| `jobs.ron` | The jobs of the village: what each ending and each piece of news is worth to its opinion, the prices for each band of it, and how long the boy's candles last |
| `odrun.ron` | The dead master of melee: what the diggers and the witch ask, the breath it costs, how deep a mound she lies in, and her sword |
| `trainers.ron` | Who teaches which skills and schools of magic, how far, what has to happen before a master will, and what each step costs in silver |
| `delves.ron` | The twelve kept houses, a row each: its ground, how far out, its hill, the maze as a drawing with a theme and tier for every letter, its last chamber, what sets it apart, what is kept there and what comes of lifting it |
| `wayside.ron` | The lone tombs of the open country, a row each: its ground, how far out, its size, door, tier, floor plan, stones and storied piece; and the herbs: what grows on each ground, how long picking takes and how soon it grows again |
| `country_ground.png`, `country_ways.ron` | What the painter of the map knows of the land, for the ground of its hexagons (`ground.rs`): the kind of ground, copses and pools a pixel, and the rivers and the road as lines. Written by the same command, never by hand. |
| `tombs/*.ron` | The hand-made tombs: socket, where each may lie, its map, what stands in it, its named pieces and its puzzle (legend in `tombs/README.md`) |
| `provisions.ron` | Rations, water, time costs and deprivation. The mood table sets losses and thresholds and assigns Poor, Plain, Good or Fine to food, drink and rest. Each category tracks its best nonzero score until dawn. The sign of mood determines whether `check_step` is added to or subtracted from skill checks. |
| `dig.ron` | Shovel search time, Toil difficulty, stamina cost, percent chance and weighted finds for fresh soil. Buried entrances keep their own depth. |
| `antiquities.ron` | Distance between mounds, clearance at the signpost, spacing of road fragments and groups of monoliths. The circle, arc and avenue lists give offsets in tiles, with the carved stone first. |
| `secrets.ron` | Ordinary passages roll first. A separate roll per eligible room tries one of a loose stone, plastered niche or sealed chamber. A failed fit leaves the room alone. The chamber stamp uses `?` for its door, `S` for the coffin and `G` for the possible guard. The guard and lid trap chances share one roll. Wall finds and coffin ranks use relative weights. |
| `disturbance.ron` | Disturbance per cairn, interval in turns, gains, warning and relief. Each tier gives the percent chance at 100 and ghost share of awakenings. `starter_shade` is the percent of ghosts that are mourning shades below their normal tier. Poltergeist range is in tiles, weight in tenths, interval and lifetime in turns. |
| `raids.ron` | Rival mound and maze chances, minimum party size, turns per marching step, patience at obstructions, loss below, failure and partial haul chances, the share kept, silver range and number of stories. All chances are percentages. |
| `potions.ron` | The potions in vials and flasks: price, how often each is found and from which tier, how long and how much, and the numbers of tasting, throwing and the small helps |
| `recipes.ron` | Brewing, poisons and crafting: what each recipe takes and makes, its check, its time and its fumble; gathering times |
| `districts/`, `fields/`, `stamps/` | The generator's content: read from milestone 9 on |
| `text/` | Names and prose, joined to the rows above by id |

The kinds themselves (`Sword`, `BoneWalker`, `Thief`) are Rust enums, because the rules name them. A new kind is a new enum variant and a new row; the loader refuses a kind without a row, and a row without a kind.

Release builds carry these files inside the program. Debug builds read them from this folder each time the game starts, so a number can be tuned without a rebuild.

A save remembers a fingerprint of these files. A save made with other numbers still loads, and the new numbers apply from then on.
