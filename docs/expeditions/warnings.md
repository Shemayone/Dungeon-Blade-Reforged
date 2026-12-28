# When a retreat is still possible

The first action a new player learns from a hint should work in the situation that triggered it. I traced two pieces of advice in 0.85 from their text to the movement rules, including the later trip back with a full pack.

## Evidence

- [The 0.85 fight hint](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/data/text/hints.ron#L150) suggests retreating once stamina is gone. [Running on foot](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/rust/dungeon_core/src/action.rs#L594-L607) then becomes walking. [Backing away under threat](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/rust/dungeon_core/src/action.rs#L771-L803) normally spends the last point. Sidestep waives it. An enemy preparing a heavy move or left open cannot take a parting strike, but a second foe could.
- [The span hint](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/data/text/hints.ron#L155) promises safe sneaking. [The actual check](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/rust/dungeon_core/src/drop.rs#L119-L138) depends on load and material. An unburdened sneak avoids the entry roll. A burdened sneak onto stone still checks on entry, and loaded planks give way. A running looter rolls on every step. An injury can put even a careful looter off balance.
- [Cogmind’s contextual tutorials](https://www.gridsagegames.com/blog/2016/07/tutorials-help/) tie a short message to a relevant state and usually show it once. [Game Accessibility Guidelines](https://gameaccessibilityguidelines.com/indicate-allow-reminder-of-controls-during-gameplay/) recommends reminders for learned controls and mechanics. [Andersen and colleagues](https://grail.cs.washington.edu/wp-content/uploads/2015/08/andersen2012tio.pdf) found that the benefit of teaching in context depended on the game. Our control is an existing hint system, so we can test timing without adding a modal tutorial.

## Implementation choice

Fix the permanent references as well as the first messages. A general first-fight explanation can be forgotten by the time the player is nearly spent. A warning at the last point gives them a chance to act. A newly heavy pack can make the return journey different from the first crossing. Give that approach its own reminder, even to someone who has already read the ordinary bridge tip.

Use the existing hint flags, append new bits and respect the player's hint setting. Never pause movement, reveal an unseen hazard or change the turn cost. Use the actual sneak binding. A mandatory confirmation at every retreat would slow experienced players and could reveal hidden threats. Keep this pass to actionable guidance.

## Checks and player study

Exercise the last point with and without Sidestep, outside a fight and after the warning has fired. A pit or a grab changes what a step does. Hauling an overload can spend the last point before the retreat begins. Suppress the reminder in these cases and when down or pinned. Test a lit bridge going out light and returning loaded. Test a loaded first approach, unseen spans, and the same approach after reloading. Existing movement tests remain authoritative for the dice.

For a player test, give two matched fights and two approaches to stone. In the second encounter hide hints and ask which step could invite a strike and which load needs a balance check. Record the prediction before resolving the roll. A correctly predicted risk followed by a fall is a different result from a surprise fall.
