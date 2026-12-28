# Rival crews

Start in a region, take the trail and come home once. Open **U** to check the field's crews. Look for a party heading for the gate and follow the same leader on the next visit. The field needs a reachable burial and enough room for the party. Crews rotate on alternate returns to the field's camp, starting with the first. A crew committed to a maze keeps that destination.

| Study | Question | What to try |
| --- | --- | --- |
| [Membership](membership.md) | How can a player recognise the same digger twice? | Help a regular, check the roll, then hire a leader and look for the successor. |
| [Expeditions](expeditions.md) | Can a crew walk the entire route on the generated map? | Follow the lantern, watch the picks break a capstone and leave room at the stair. |
| [Claims](territory.md) | When is a rival entitled to intervene? | Cross their mound, try an intact lid in view, then pay, bargain or risk a fight. |
| [Joint digs](cooperation.md) | What does the player gain by arriving in time? | Choose a share, stand beside the same lid and find the actual goods afterwards. |
| [Relationships](relationships.md) | What should a returning leader remember? | Compare two leaders with different histories at the same general reputation. |

Each study connects outside references to a decision in this game, gives repeatable checks and separates them from proposed player trials. Prices, timing and relationship changes are initial tuning choices.

## A trip in the game

[On the camp road](../play/crew-camp.png) · [Meeting the same leader](../play/crew-leader.png) · [The terms](../play/crew-terms.png)

These captures come from the Godot `wanderers` scenario. The script advances the clock, positions the player and hails the departing party with its actual standing. It takes the trail, uses the numbered conversation and checks that the signed party moves. The Rust simulations cover the rest of the route, interruptions, the lift, dividing the goods, a later encounter and save recovery.

Run the five studies' core tests with `cargo test -p dungeon_core --lib -- crews::tests procession::tests territory::tests compact::tests`. For compatibility run `cargo test -p dungeon_core --test saves` and `cargo test -p dungeon_core --lib version_94`.
