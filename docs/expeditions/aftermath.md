# What the next looter knows

After a loss the player has two decisions to make. Is the gear worth another trip into danger? What should they do differently on that trip?

## Evidence

The [0.85 death page](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/rust/dungeon_godot/src/pages.rs#L352-L382) showed the cause, time, belongings and the key to continue. The [succession rules](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/rust/dungeon_core/src/legacy.rs#L271-L316) already preserved the field, camp chest and bank and placed a mark on the local map. That information came after choosing a replacement. A [forgiving world](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/rust/dungeon_core/src/legacy.rs#L361-L426) sent the same looter home with one serious wound dressed. Both paths left equipment behind.

- [Carter and Allison’s DayZ study](https://intellectdiscover.com/content/journals/10.1386/jgvw.9.2.143_1) analysed accounts of death from a community survey with 1,704 completions. Players could value a painful loss when they understood how it followed from play. This was a multiplayer survival game with a self-selected sample. It gives a reason to show evidence, without establishing how much detail a turn-based player needs.
- [Cogmind’s developer surveyed traditional roguelike end records](https://www.gridsagegames.com/blog/2015/10/morgue-files/). Recent messages, location and selected events can help players reconstruct a run. A [Dungeon Crawl Stone Soup player asking to study other players’ records](https://www.reddit.com/r/dcss/comments/u78igd/trying_to_get_better_at_the_game_would_like_to/) illustrates the appetite for a deeper review. A full record makes a useful reference but competes for space on a page every player sees.
- [Hefkaluk, Linehan and Trace](https://www.sciencedirect.com/science/article/pii/S1071581923002082) interviewed ten challenge-seeking players after a week of Celeste. Learning and progress gave retries a purpose. A long expedition has a much higher cost than a platforming retry. Here the next goal can be recovering the pack or taking another route.

## Decision

[The core](../../rust/dungeon_core/src/legacy.rs) reads the events preceding death in the fatal action, starting with the most recent. It reports one blow against the looter or a failed check. A finishing blow uses its recorded attack and Defence totals when available. Where there is no such event the page describes the condition recorded at the end. A failed check is evidence from the turn. It cannot tell us whether another move would have saved the character.

The page names the recovery site, any banked silver and either the successor’s creation budget or the rescuer’s treatment. Field deaths point to the map on the same level. Camp and road deaths need directions in camp. Empty packs need no recovery trip. A gang can strip a pack and the dead below may rise, so the page makes no promise of recovery. The player chooses what to do after waking. Enter still advances once and creates no compulsory errand.

The [UI](../../rust/dungeon_godot/src/pages.rs) abbreviates very long lists at whole item names and counts the remaining names. The report consumes no turns, rolls or saved fields. It uses the current map binding. The last action is available while playing, so reopening a saved game does not attempt to reconstruct that action.

**Rescue after closing the game.** The death save is written before the player presses Enter. In 0.85 a [dead header hid Continue](https://github.com/Shemayone/Dungeon-Blade-Reforged/blob/v0.85/rust/dungeon_godot/src/menu_ui.rs#L344-L350), even when the looter was awaiting rescue. [The menu](../../rust/dungeon_godot/src/game.rs) now offers Continue for a pending rescue. Loading it finishes the same dawn rescue and writes the living save. Starting over instead requires the usual replacement warning. A normal death still leads to succession. Save format 94 is unchanged.

## Checks and player study

The core tests cover event ordering, the finishing blow, the unchanged world while reading, the real recovery mark, the empty pack and both kinds of saved death. The page test checks the item list limit. The `heir` and `options` smoke runs inspect the words actually laid out. The latter also opens the title before rescue and uses Continue to reload the pending fall from disk. The `death` run shows the report after a real fight.

For a player test, compare the old and new reports after matched losses. Before pressing Enter, ask what happened, what carries over and where the gear can be found. Then let the player choose their next destination. Record whether they can locate the mark unaided, whether they expected to keep their looter and the time until their first deliberate decision. A player who understands the risk and leaves the pack behind has made a valid choice.
