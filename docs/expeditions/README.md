# The next cairn

A looter can find a short way to a tomb, fill the pack and discover that the longer way out now looks better. These five studies follow that trip from the first warning to the decision after a loss. They compare [0.85](https://github.com/Shemayone/Dungeon-Blade-Reforged/tree/v0.85) with the changed rules. Each includes design sources, the reasons for the change, automated checks and a trial to run with players.

| Question | What changed | What to check with a player |
| --- | --- | --- |
| [Can I still get away?](warnings.md) | One-time advice at the last usable point of stamina and at a visible bridge with a heavy load | Ask what happens on the next step before rolling the dice. |
| [Who knows a deeper cairn?](diggers.md) | After three distinct upper landings, a named regular can point towards an undiscovered second stair | Count noticing the question, finding a stair and choosing to descend separately. |
| [Is there another way back?](routes.md) | An earthen passage goes round the hall in four of eleven lower plans | Ask for a route on arrival and again with a full pack. |
| [What will the next find cost?](pickups.md) | The pack and context menus preview weight, pace, Agility and balance | Ask which item changes the cost of the return trip. |
| [What should the next looter do?](aftermath.md) | The death page reports evidence, inheritance and recovery options. Continue honours a pending rescue. | Ask where the gear is and whether it is worth going back for. |

## Baseline and limits

[The 64 first fields](first-fields.csv) contain 3,145 mounds and 206 lower stairs. In only 20 fields did one of the five nearest mouths lead deeper. The [sampling method](diggers.md#reproducing-the-sample) uses distance on an empty map. It cannot say which mounds a player will choose or how many they will visit. The [route estimates](routes.md#how-much-farther) measure extra walking in a model of the plans. The core tests separately walk the actual generated floor.

The changes keep stair density, worker numbers, light costs and the penalties for dying. Save version 94 still loads existing fields with their original routes. Use a fresh region to see the new masonry. Existing saves can use the hints, forecasts and death page. A field without lower cairns will never produce a lead.

## A round with players

Recruit six newcomers and six people who already play turn-based roguelikes. Give each two short trips, one in each build on different matched fields. Vary order within each group. Include both near and distant stairs. Let players decide what to explore without telling them there is another floor. Record the first choice they make for themselves, the mounds visited and whether talking to a worker feels compulsory.

For a separate trial, start each player beside a crossing on the same plan with comparable enemies, light and loot. Show both versions in alternating order. Ask them to predict the return route and crossing risk before taking anything, then record what they actually do. After a loss, let them explain what happened and choose the next trip unaided. Ask which moment they would tell another player about.

These trials are proposed. No human playtest results are included. Keep individual explanations alongside counts. A player knowingly turning back or leaving a pack behind can be a good result. If one route always wins, test a single change to its cost. If the second exit goes unnoticed, check its visibility first.

## In the game

These captures come from the scripted Godot runs on seed 7. The runs set up particular situations, so they show how the game presents a choice and say nothing about how often it occurs.

| [Asking Roan for a lead](../play/expedition-lead.png) | [Two ways out of the landing](../play/expedition-fork.png) |
| --- | --- |
| ![A digger gives a direction and approximate distance](../play/expedition-lead.png) | ![Earthen passage west and a paved way south](../play/expedition-fork.png) |
| [Checking the shovel before taking it](../play/expedition-pickup.png) | [Planning the next expedition](../play/expedition-death.png) |
| ![The forecast below the shovel adds four stones to the load](../play/expedition-pickup.png) | ![Fatal blow, gear, inheritance and directions to the mark](../play/expedition-death.png) |
