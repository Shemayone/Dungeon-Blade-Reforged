# Who gets to dig?

A crew has its eye on a coffin. A looter passing through its cairn might be looking for the next stair, coming to help, or getting ready to break open the next urn. The useful decision comes as the looter reaches for a grave. Can they tell what the crew will defend and how to settle it before losing a turn or a life?

## Design evidence

- Brian Reynolds compares a two-square perimeter around a city with explicit borders in [AI in Design, GDC 2004](https://media.gdcvault.com/gdc04/slides/ai_and_design.pdf#page=6). The perimeter makes the AI complain about movement close to a city. Giving both sides a shared definition of territory makes it possible to reason about entry and negotiate. Here two mounds can be close, and a single mound can have two floors. The existing mound number gives both sides an unambiguous boundary. The crew names it using the same bearing as a report on the trail.
- The [NetHack 3.6.7 Guidebook, §§5.4 and 6.1](https://nethack.org/v367/Guidebook.html) describes asking a price before lifting a good, the keeper's response to unpaid debt and the confirmation before attacking a peaceful creature. Moving an item and settling its ownership are distinct decisions. A crew can quote its price while still on the road. An accidental first attempt to open a grave gets an explicit warning. Loose items remain outside the claim, so retrieving a dropped lamp or a predecessor's gear cannot by itself start a fight.
- The [HITMAN manual, Alert Notifications](https://www.feralinteractive.com/en/manuals/hitman/latest/linux/) describes a witnessed trespass followed by a chance to comply. Visibility gives the player a way to reason about who can respond. The witness here needs a living body, the right floor, hailing distance and the game's own sight test. No report travels through the stair. A player can back away, settle terms or wait for the lanterns to move out of sight.

These are a developer's case history and two published rule sets. They support the choices of boundary, warning and witness. None establishes a fair price or the best difficulty for this game's first field.

## What already works in this game

| Evidence in the project | Consequence for the design |
| --- | --- |
| [`faction.rs`](../../rust/dungeon_core/src/faction.rs) selects a reachable unplundered burial in `tomb_for`. `gang_work` can abandon a blocked route and `plunder` clears the goal. | Ask the live gang for its current goal. The claim ends when it gives up the dig, flees, loses its last member, or finds the burial opened. No new spawn or treasure roll. |
| [`field.rs`](../../rust/dungeon_core/src/field.rs) assigns zones at the mouth. [`lower_cairns.rs`](../../rust/dungeon_core/src/lower_cairns.rs) keeps the number below. [`disturbance.rs`](../../rust/dungeon_core/src/disturbance.rs) already scopes noise and plunder to these zones. | A claim covers intact graves throughout a numbered cairn. `is_crypt_level` excludes a maze district with the same number. Zone zero has no mound to claim. |
| [`fight.rs`](../../rust/dungeon_core/src/fight.rs) checks lighting, range, fog and walls in `creature_sees_player`. [`action.rs`](../../rust/dungeon_core/src/action.rs) starts a job or opens the lid on interaction. | Check for a witness before the first turn of work, trap activation or loot generation. A different crew behind a wall cannot act as the witness. |
| [`loot.rs`](../../rust/dungeon_core/src/loot.rs) estimates a burial's return in `reckoned_at`. [`camp.rs`](../../rust/dungeon_core/src/camp.rs) counts coins in `purse`, while `funds` adds money left with the fence. | Base a buyout on the expected sale and use only coins in hand. A purchased grave can still be empty or trapped. |
| [`procession.rs`](../../rust/dungeon_core/src/procession.rs) sends an actual party to a particular lid. [`compact.rs`](../../rust/dungeon_core/src/compact.rs) records an agreement to work it together. | A successful buyout or argument turns the marching party around. Agreement to cooperate suspends this crew's separate demand. Either way the player can still walk the stairs. |

## Choices and consequences

A gang may already demand a toll. Paying that toll settles its attitude toward the looter. Its claim on the dig is a separate choice once there is a truce or friendship. News, trading, recruitment and leaving retain their usual purposes.

| Choice | Effect |
| --- | --- |
| Walk, examine a grave, use the stairs, or collect loose goods | The crew continues its work. A passage through the cairn costs no extra toll. |
| Buy out this crew | The price is 30% of its estimate for the target burial, rounded up to whole silver and limited to 5–50. The player pays the quoted amount once. It goes into the crew's haul. Personal regard rises by one and the crew abandons its dig. |
| Talk them out of the claim | One Hard Bargain check with the same crew regard modifier shown in the odds. Success sends them back without a payment. Failure leaves them working. The player can pay, cooperate or leave. Either negotiation takes two turns. |
| Agree to work together | The compact governs the work while active. A different crew has its own interests. |
| Work on an intact burial in their sight | The first attempt stops before the action and costs no time. A crew already willing to talk opens parley. A repeat in sight costs two points of regard and brings the crew into combat. The ordinary rules decide whether work can proceed in danger. |
| Cast a spell that opens a grave in their sight | A spell has already cost time and a lid has come off. The first witnessed cast costs one point of regard and draws a warning. A second intrusion by hand or spell brings a fight. |

The free warning applies to direct attempts to open, break, unlock, lift, smash, rummage or dig a burial, including the direct stone lid job. It applies at the start of the interaction. A crew arriving during a long job does not retroactively punish the player. A ranged attack shattering an urn and taking goods already exposed are outside this rule. This keeps accidental damage, the crew's own work and the dead's actions out of the player's record.

The crew reacts once per cast, even when Unseal raises several lids or Fire Hands burns through several coffins. The witness checks the claim just before the lid opens, while the crew still has a goal to defend. The spell keeps its usual effect on traps. A ward, a failed cast, a door opening, or a fire spreading on its own earns no warning. Partners still share the promised burial under the compact. Esc on the dig terms returns to the crew so that the usual farewell can end the parley.

The floor on the buyout keeps a poor grave from offering a nearly free increase in regard. The ceiling keeps a rich claim within reach of a successful trip. For estimated returns of 10, 64 and 200 silver, the quotes are 5, 20 and 50. A bargain failure costs no silver, but while the looter argues the crew gets two turns closer to the lid. The check is useful when short of money and a risk when short of time. Only members on a camp crew's roll retain personal regard.

[`territory.ron`](../../data/territory.ron) sets prices, time, difficulty and regard. The [dialogue text](../../data/text/territory.ron) holds the wording. The only history in [`territory.rs`](../../rust/dungeon_core/src/territory.rs) is a field-local record for a live gang and zone. It remembers the visit of the warning and whether the argument has been tried. Saving and reopening the dialogue cannot restore the roll. When a crew changes lids within the same mound, the original argument stays spent. Each offer carries both the gang and the current lid so an old reply cannot buy out another dig.

## Checks and playtest

The core tests in `territory::tests` use a hall with two intact burials. The crew heads for one while the looter touches the other. The tests exercise a free warning, a saved repeat and combat, sight blocked by stone, a neighbouring zone, a real payment and replay, banked money, both check outcomes, and stale replies. Two more cases cover a compact accepted after a warning and a second floor where witnesses cannot see through the stair. The cases check events alongside the coin, clock, burial and gang states.

Three magic cases check two lids opening in one ritual, an armed trap that stays live after Unseal, Fire Hands after a warning, ordinary fire that draws no response and a successful lift under a compact. In the front end, open the dig terms and press Esc once to return to the crew. A second Esc should take the ordinary farewell.

For a player trial, meet the party on the trail and ask which mound it is headed to. Try one trip through the cairn without touching a grave. On the next run stop at the warning and ask the player to predict the cost of each reply and the consequences of trying again. Record how often players confuse the toll with the price of the dig, how often a successful buyout costs more than the eventual sale and whether one route dominates among looters who can afford all the choices. Watch separately for a crew that finishes work during negotiations. Those observations should inform a price or timing change. No player trial is implied by the automated checks.
