# Who carries the lantern?

A looter helps a digger shift spoil on the first day. Later a gang offers terms for a burial. How could a player recognise that digger, and what should happen when someone takes over the gang?

## What was already in the game

I traced three identities in the [starting build](https://github.com/Shemayone/Dungeon-Blade-Reforged/tree/5d728e7dba490537edd58e098f6da4d1fbfe9432). The ten regulars have routes, names and backgrounds. [Camp rivals](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/5d728e7dba490537edd58e098f6da4d1fbfe9432/rust/dungeon_core/src/restock.rs#L712-L748) have a leader, head count, territory and earnings. A [live party](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/5d728e7dba490537edd58e098f6da4d1fbfe9432/rust/dungeon_core/src/faction.rs#L342-L407) has actor IDs, a leader and a name for whoever needs treatment. Those IDs expire when the trip ends. The old succession rule could give the medical patient's name to whoever happened to take the lantern.

## Design evidence

* In a [Wildermyth developer interview](https://turnbasedlovers.com/10-turns-interview/with-wildermyth-developer/), Nate Austin connects the prospect of seeing a hero again to the player's willingness to care about them. In this game the camp survives a death. A death can stay permanent while its consequences remain visible in town.
* [Austin's GDC talk description](https://www.gdcvault.com/play/1027924/Independent-Games-Summit-Session-Getting) flags out-of-character behaviour and loss of trust. If the person just hired can also demand a toll, the player has good reason to stop trusting the names. This became a test for exclusive membership.
* [Cogmind's procedural narrative study](https://www.gridsagegames.com/blog/2016/11/weaving-narratives-into-procedural-worlds-part-2-characteristics/) discusses earlier meetings changing later encounters. The cheapest meaningful first encounter here is already available. Clearing spoil before the first camp return can affect the returning digger.

## Which identity survives?

| Candidate | What happens after a leader dies or is hired |
| --- | --- |
| Actor ID | A later party has new actors. The dead person's history is hard to find. |
| Crew name and rank | The next leader inherits personal favours. Some crew names can recur. |
| Field, crew index and permanent place on its roll | The next leader keeps their name, portrait and experiences. A recruit gets a new place. |

The third choice fits the existing field shelf and append-only gang indices. [The roll](../../rust/dungeon_core/src/crews.rs) holds a name, background, status and personal history. Its leader can be promoted from any place. The first two rolls draw from disjoint lists of regulars on field zero. Unassigned regulars keep their own work. The route budget still has ten places, including crew members. The name generator for other members uses a separate seed and checks previous names, including the dead. A background selects an existing portrait, so people can share an illustration.

The journal distinguishes confirmed deaths, missing people, hires and replacements. A person lost in simulated work can be missing without a witnessed death. A returning hire rejoins the same roll. A scattered crew keeps its history. A field's camp rivals are the persistent unit. Independent bands from outside camp can still appear.

## How to check it

Run `cargo test -p dungeon_core --lib crews::tests` and the `wanderers` Godot scenario. The seed 7 test follows a regular from hauling to leadership, verifies the portrait, counts their field appearance and compares serialized bytes before and after the journal query. A second fixture treats a follower, kills the leader, settles the party, adds a replacement, reloads and deploys again. The promoted character must still remember treatment. The test for a roaming party distinguishes an unseen departure from a death and checks the haul is credited once.

For a player trial, ask someone to describe who left camp without opening the journal. Then let them check **U**, hire the leader and follow the successor. Record which cue they relied on and whether the replacement is mistaken for the original. The automated checks establish continuity. Recognition still needs players.
