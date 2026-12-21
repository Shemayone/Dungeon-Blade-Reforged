# Combat probe

**Fix the direction and timing of attacks first.** On seed 7 the thief lands a blow on the left while pointing right. The bone-walker beside the thief also swings while the game waits for input. These two cues make it hard to tell who acted, even in a duel.

The five encounters below use the shipping rules, sprites, HUD and log in a controlled patch of daylight. These captures are from the Windows build of Godot 4.8 at 1280 × 720, 3× map zoom, OpenGL, fixed 60 fps. They establish what the game shows. They do not measure how often a player notices it. No combat or playback changes are included.

## 1. Make each swing correspond to a real attack

| Thief presses F | Same start, thief steps left |
| --- | --- |
| [![Dagger points away from the marked walker](duel_01_F_input.png)](duel_01_F_input.png) | [![Dagger points at the marked walker](duel_01_bump_input.png)](duel_01_bump_input.png) |

Both inputs produced the same events. The thief rolled 11 against 9, removed one of the walker's three hits and spent 50 ticks. The walker missed. The step turned the thief toward the foe. F kept the previous facing. The [next F missed](duel_02_F_input.png) with the same strike pose and the same remaining bar.

| Waiting for input, tick 0 | Still waiting, tick 0 |
| --- | --- |
| [![Walker standing beside the thief](duel_00_target.png)](duel_00_target.png) | [![Walker reaching forward with both arms](duel_00_idle_3.png)](duel_00_idle_3.png) |

[Game drawing and event playback](../../rust/dungeon_godot/src/game.rs) gives an adjacent hunter its strike frame for a quarter of every second. The looter gets 0.3 seconds of striking when a roll label starts with `You `. That misses a spear reaction beginning with `Your spear meets`. [Movement](../../rust/dungeon_core/src/action.rs) updates facing, while [direct attacks](../../rust/dungeon_core/src/fight.rs) leave it alone.

**First change to try.** Send the attacker, defender and their tiles at the time of the blow with the attack event. Face the attacker toward that tile during playback. Keep idle motion between attacks. Verify that F and a bump agree, and that waiting without input never shows a strike.

## 2. Show what happened at the point of contact

| A shot that glanced off | A wound with full stamina |
| --- | --- |
| [![Second arrow hits but does no harm](bow_02_F_input.png)](bow_02_F_input.png) | [![The mage's torso turns gold on the HUD](wound_01_Period_input.png)](wound_01_Period_input.png) |

- **Bow.** The first arrow hurt the warden. The second rolled 14 against 10 and played an arrow impact. The log printed −1 damage after armour and stone resistance. The [event trace](bow_02_F_input.txt) shows the arrow hitting at (40, 16) before the warden moved to (39, 16). It still had just one hit taken. The rendered frame already shows the new tile.
- **Wound.** Waiting one turn gave the mage a light body wound for 6. Stamina stayed at 12/12. The small body diagram changed colour and the log explained the penalty. The mage showed no reaction on the map.
- **Heavy blow.** A [17-damage killing blow](heavy_01_H_input.png) replaced the shambler with remains in the first sampled attack frame. The target outline had already disappeared.

**Next change to try.** Use the resolved harm to distinguish a miss, deflection, graze, wound and death. Show the arrow and deflection at the original tile, clamp displayed harm to zero and keep the resistance explanation. For a wound, pair a brief recoil with a body-location cue. Preserve the dice in the log. Let the target react before replacing it with remains.

## 3. Preserve attack order in a crowd

![Three walkers surrounding a warrior after a riposte](flanks_03_F_input.png)

After Tab, G, F, F, the last F produced **five attack rolls in one action**. The warrior hit west, the western walker missed, the eastern one grazed the warrior for three stamina, the northern one fumbled, and the warrior hit north in reply. The [event trace](flanks_03_F_input.txt) records the tiles through sound events. The nine visible log lines call all three foes a bone-walker. The red outline stays west, both injured walkers have bars, and the warrior points east.

**Then try** playing those five contacts in order with a short, interruptible sequence. Keep the red outline for the selected target. Identify the current attacker and recipient separately. A player should be able to pick out the graze and the riposte without reading all nine lines. Fast input must still submit each action exactly once.

## A balance check before tuning

The [balance test](../../rust/dungeon_core/tests/balance.rs) reports **10.8** expected dagger swings for a thief against a bone-walker. Its estimate counts damage up to half the wound threshold as zero hits. [The live rule](../../rust/dungeon_core/src/fight.rs) takes one hit from a creature for a graze. The first dagger strike above did 2 against threshold 5 and removed one hit.

I checked all 36 opening dice pairs through `World::perform` in the duel. Ten missed and 26 took one hit each. Holding those opening conditions constant gives **3 × 36 / 26 ≈ 4.15 swings**, about 2.08 turns at 50 ticks each. A full fight can include wounds, pushes and other changes. Reconcile the estimator with the live rule before using the 10.8 figure to rebalance weapons.

## Replay and compare

From the repository root on Windows, run `build.bat --combat`. With a built, imported project on any platform, use `godot --path godot res://tests/combat.tscn`. The [guide](guide.png) appears only in interactive mode.

| Fight | Input after Tab | What to watch |
| --- | --- | --- |
| Thief | Pause, F, F. Restart, Tab, Left | Idle swing, hit, miss and facing |
| Barbarian | H | First frame of a kill |
| Ranger | F, F | Damage, then deflection and movement |
| Warrior | G, F, F, F | Guard, graze, riposte and target removal |
| Mage | Period | Wound and body diagram |

**F5** restarts the same seed. **F6** cycles fights. **F7** hides or restores the guide. **F9** saves a PNG and a matching text file. **Esc** quits. The probe uses default combat bindings in memory and its own save folder under `user://combat-probe`.

For comparison captures, run this twice with different output directories, once before and once after a change. Use an absolute output path and a display. The default seed is 7.

```sh
godot --path godot --rendering-driver opengl3 --fixed-fps 60 res://tests/combat.tscn -- --capture /absolute/path/to/before --seed=7
```

Seed 7 writes 30 PNGs with matching text files. Each text file includes the tick, stamina, wounds, facing, living foes, last action's events and visible log. Compare the `_input` frame with `_after` about 0.45 seconds later. The idle samples are about a quarter second apart. Match traces before comparing poses. Other seeds can change the number of frames. The automated checks test the encounters and event sequences. Visual comparisons still need a viewer.
