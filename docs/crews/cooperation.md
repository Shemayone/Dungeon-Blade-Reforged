# Sharing a burial with a rival crew

## What makes a joint dig worth taking?

The crew knows a destination and brings labour. The looter can work the lid faster, face the trap and give up some of the goods, or race them for the whole burial. A promise has to survive the walk there, a bad negotiation and an empty tomb.

* John Harper's [Payoff](https://bladesinthedark.com/index.php/payoff) gives a successful crew reputation and coin separately. It also cautions against taking away an agreed payment with a surprise encounter. Here the goods are uncertain, but the percentage is binding at the moment of agreement. A crew remembers its partner even after an empty lift.
* Harper's [The Crew](https://bladesinthedark.com/crew) makes the claimant of a hunting ground part of the price of getting started. Paying more can improve relations. Here a truce makes an offer possible even with someone who dislikes the looter. Trust changes the odds of getting better terms. Signing alone earns no goodwill.
* Bay 12 Games describes companions who can [travel with an adventurer and help build a cabin](https://bay12games.com/dwarves/features.html). A companion has a tangible use outside combat. Our rivals keep their own destination and movement. When both sides actually reach the lid, each turn of crew work counts twice. These references suggest incentives, leaving the percentages and valuation to this game's economy.

## Why one marked lid?

In 0.85 [field gangs](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/rust/dungeon_core/src/faction.rs#L1015-L1092) worked for forty turns and settled their own raid with an outcome roll. [Room expeditions](../../rust/dungeon_core/src/expedition.rs) can target a room without picking a particular burial. A share of an estimated haul would let the player be paid from a distance and still loot what remained. Instead, only a peaceful crew with an actual unopened burial can offer terms. The two offers carry the crew and structure IDs. If the crew changes target while a menu is open, the old reply costs no time or roll.

The [agreement](../../rust/dungeon_core/src/compact.rs) saves one crew, lid and percentage on the field. Its map note gives a destination without revealing the contents. Both partners must reach the lid. The player can either open it or wait for the crew. Missing the lift lets the crew make its ordinary attempt. Opening it alone breaks trust. Retreat, death or losing the target ends the agreement. Another tomb needs another conversation.

## Price and risk

[Current terms](../../data/compact.ron) give the player 40% for certain, or 60% on a successful Standard Bargain check and 25% on failure. Both rolls bind. For 100 silver of ordinary finds the expected return is 25 plus 35 times the success probability. The break-even chance is 3/7, just under 43%. Against 10 on two dice, a total bonus of +2 gives 15 successes in 36 and an expected 39.58 silver. At +3 that becomes 21 in 36 and 45.42 silver. The offer shows the character's actual odds.

Both opening paths use [unseal](../../rust/dungeon_core/src/loot.rs), including restless burials. The crew can trigger an attached trap against the looter. Only fresh, ordinary valuables in or beside that burial count. Coins count at face value and goods at the [fence's base rate](../../rust/dungeon_core/src/camp.rs). Old drops, unknown gems, masks, artifacts, hidden compartments and special finds remain available. The crew takes coins first and then cheaper goods, leaving change for an indivisible piece. The crew carries whole silver, so 43 silver at the safe cut leaves 18 for the looter and 25 for the crew. The looter still has to collect and carry the share. A full pack loses nothing.

## Checks and playtest

Run `cargo test -p dungeon_core --lib compact::tests`. Cases cover stale offers, existing replies, both bargaining outcomes, a cold crew, an armed lid, save and replay during a dig, a full pack, both opening orders, protected items, change and broken terms. In play, compare signed deals with lifts reached in time. Record where companions lose each other and whether players can find their share after fighting the dead. If absences dominate, check travel and crowding before raising the payout.
