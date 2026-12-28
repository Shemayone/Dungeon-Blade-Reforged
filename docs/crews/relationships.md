# Why this particular digger remembers

## Two histories in one meeting

The existing [mood table](../../rust/dungeon_core/src/faction.rs) gives a newly met gang five possible dispositions. Reputation already carries news of the looter from gang to gang. Before this change, two leaders with different experiences of the same looter would have drawn from the same distribution. A wound dressed at a desperate crew's request was a particularly useful test case. Three people hear the promise, but only one has a scar.

* The [GDC description of Helping Players Hate (or Love) Their Nemesis](https://www.gdcvault.com/play/1025150/Helping-Players-Hate-%28or-Love%29) describes the goal of sustaining a player's feelings towards particular generated opponents over time. Betrayal alone would encourage avoiding everybody here. A saved life and an honest division of spoils need equally clear returns.
* [McCoy and colleagues, Comme il Faut](https://cdn.aaai.org/ojs/12454/12454-52-15982-1-2-20201228.pdf#page=3) describe social facts that become inputs to subsequent decisions. The useful distinction here is between what happened and what consequence it has now. A bounded attitude can change odds, while a remembered incident lets the player understand the greeting.
* [Cogmind's account of procedural encounters](https://www.gridsagegames.com/blog/2016/11/weaving-narratives-into-procedural-worlds-part-2-characteristics/) asks how an encounter changes a later choice. A changed price negotiation gives a reason to remember a digger even if the player skips the journal.

## Rules and evidence

[The crew rules](../../data/crews.ron) keep a personal score from −3 to +3 and the latest reason for each member. Payment, hiring and hauling add one. Saving a life or successful treatment gives the beneficiary two and the other living members one. A threat costs one. Breaking a truce costs the target two. Killing a companion costs surviving members two. A signed agreement earns its adjustment on settlement. A replacement starts neutral. A promoted follower brings their own history to the negotiation.

A leader's score and general reputation add together, capped at ±3. Each point shifts the initial d100 by ten and improves the leader check by one. The separate claim and partnership checks use the personal modifier shown in the offer. This keeps the character's Bargain skill relevant even when the crew likes them. The journal and greeting explain the most recent memory. A long history can therefore leave a grudge despite one kind act.

I enumerated all 100 opening rolls at neutral general reputation. Each cell is a count out of 100. The test in [crews.rs](../../rust/dungeon_core/src/crews.rs) applies real memory changes and evaluates the production table.

| Personal score | Hostile | Greedy | Wary | Desperate | Friendly |
| ---: | ---: | ---: | ---: | ---: | ---: |
| −2 | 35 | 25 | 40 | 0 | 0 |
| 0 | 15 | 25 | 40 | 5 | 15 |
| +2 | 0 | 20 | 40 | 5 | 35 |

A grudge still allows a wary opening in 40 cases. A friend encountered independently can still want money. This small experiment also exposes a cost. A strong grudge can remove the desperate opening that allows treatment. Test whether a player can repair that relationship through rescue, tolls or joint work. The table applies when a party has to decide its mood. An existing fight or truce keeps its standing.

## Leaving by the same gate

The [first campaign run](https://github.com/Shemayone/Dungeon-Blade-Reforged/actions/runs/52313383683) recorded 79 deaths in 300 trips, over the established limit of 75. Twelve deaths named rival looters or their leader. The previous [campaign on main](https://github.com/Shemayone/Dungeon-Blade-Reforged/actions/runs/52298945907) recorded 61 deaths. The counts alone cannot isolate every cause. Tracing the meeting rules showed that even walking into a member while leaving the gate could trigger a hostile roll or a toll.

Camp crews setting out alongside the player now begin at truce. A leader with at least two points of personal trust starts as a friend. A personal grudge or a negative combined reputation keeps the ordinary mood roll. Independent bands and maze expeditions still use their own meeting rules. A truce gives neither side the other's treasure. A witnessed violation or outright attack can still end the peace.

## Verification and player trial

Run `cargo test -p dungeon_core --lib crews::tests`. Compare two crews after a targeted rescue, then a betrayal. Check the cap, the unrelated party and general reputation. In the succession test the treated follower becomes leader after a death, survives a save round trip and remembers the treatment. [Cooperation tests](cooperation.md) exercise the effects of fulfilled and broken agreements.

Ask a player to explain a returning leader's offer before opening the journal. Check whether the player remembers a deed, recognises the successor and can tell the difference between the camp's opinion and a personal grievance. If the last incident conceals too much of that history, test keeping a second, more consequential incident. There is no claim of measured player sentiment yet.
