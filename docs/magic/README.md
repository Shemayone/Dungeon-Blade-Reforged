# Magic probe

**Try Black fire twice.** Run `build.bat --magic` on Windows or `godot --path godot res://tests/magic.tscn` after building and importing. Press **Z**, then **Enter** on the first row. Press **F6** and repeat. On both attempts the mage takes a wound and the wight advances. Look just above its head for the difference.

| [Success · 16 against 13](fire_cast.txt) | [Failure · 11 against 13](miss_cast.txt) |
| --- | --- |
| [![Wight with a red bar](fire_cast.png)](fire_cast.png) | [![Same position without the hit bar](miss_cast.png)](miss_cast.png) |

**F4 / F6** step back or forward. **F5** restarts the current case with the same seed. **F7** hides the [practice guide](guide.png) so you can judge the normal screen. **F9** saves a picture and trace under `user://magic-probe`. **Esc** closes the rites menu or quits the probe. The guide reports the roll and target after casting. It disappears while choosing a rite and during comparison captures.

The ten cases use a practice mage with Wisdom 4, Witchcraft 4 and Lore 4. Each starts fresh. The probe teaches the featured rite and prepares the target, injury or lighting. The scroll case starts with the mage's own kit. The game handles the keys, targets, dice, prices, time and enemy turns. The selected seeds illustrate outcomes. They cannot tell you how often each occurs.

## How a rite works

1. **Learn it.** A mage begins with two scrolls. A sorcerer starts with Blood-mend, one mark and a scroll. The normal limit is Wisdom plus Witchcraft. The witch teaches one of the first eight rites per camp visit to someone with Witchcraft. Seven more appear on scrolls in tier 3 and deeper. Three come from the sorceress.
2. **Choose a row with Z.** Study takes 100 turns and uses Wisdom plus Lore. Reading without light costs 3 on the roll. Success consumes the scroll and teaches the rite. An ordinary failure leaves it for a later visit. A fumble destroys it. Casting rows show the time and price or a reason the rite is unavailable. A missing target or unaffordable offering stops a cast before the roll.
3. **Roll two dice.** Casting adds Wisdom, Witchcraft and applicable modifiers. Most targets are 10, 12 or 14. Some use 8 plus twice the creature's tier. Black fire uses the foe's Defence. It automatically favours a hunter in clear view within six tiles, then the nearest eligible foe, then the lower actor ID. The Tab selection does not direct it.
4. **Pay the price.** A failed cast normally spends the same time and price. Blood gives a light body wound. Nerve adds dread. Attention calls to the dead. Offerings consume grave goods. Years permanently reduce a chosen attribute. Marks persist, changing prices, who deals with you and which dead ignore you. Borrowed strength leaves weakness until sleep. Witchcraft 4 spares the price on ordinary failures of fixed Standard rites. At 6, the game can trade blood for dread or dread for blood.
5. **Resolve the result and pass time.** Double sixes succeed and halve divisible prices such as dread, offerings and attention, rounding up where necessary. Double ones fumble even if the total meets the target. A further die chooses a second payment, reversal, whisperer, waking the dead, a mark, or doubled effect with ageing. The world then advances by the casting time. Enemies can act and timed effects count down before the screen returns.

## What appears on screen

| Case | What the game resolved | What to watch |
| --- | --- | --- |
| 1 · Black fire, seed 7 | One turn. Blood and attention 8. Eight damage bypasses armour and costs the wight one of six hits. | The wight moves from four tiles east to three. The first sampled frame already shows its new position. No projectile or impact appears. |
| 2 · Black fire, seed 21 | Same price, same move, no harm to the wight. | The hit bar, log and sound distinguish the results. The mage's body indicator changes both times. |
| 3 · Corpse-light, seed 7 | Five turns, two dread. The 900-turn light has 895 left. | Visible cells rise from 9 to 101. The HUD shows the duration. |
| 4 · Corpse-light, seed 92 | Double sixes. One dread buys the same light. | The difference is in the dread bar and log. |
| 5 · Corpse-light, seed 418 | The lamp is already lit. Double ones reverse the rite. | Visibility drops from 101 cells to 9. The lamp still burns, and remembered stone is dim. |
| 6 · Blood-mend | One turn and a permanent mark. A serious leg wound becomes a treated light wound. | The body diagram and mark count change. There is no healing motion. |
| 7 · Still the restless | Five turns and attention 10. The hunter becomes dormant. | The walker lies down. It can wake again. |
| 8 · Call the bones | Ten turns, a mark and attention 8. An allied walker has 90 turns left. | The walker appears beside you. Its allegiance and remaining duration are hard to read on the map. |
| 9 · Shroud | Five turns, two dread and blood. The effect has 55 turns left. | The hunter changes from pursuing to investigating. The mage's sprite looks the same. |
| 10 · Study | Lore 16 against 12. One scroll is consumed in 100 turns. | Reopen Z. Black fire is learned but unavailable without a foe. |

| The crypt lights up | A miscast suppresses the lamp |
| --- | --- |
| [![Light with 895 turns left](light_cast.png)](light_cast.png) | [![Reversal with the lamp still burning](dark_cast.png)](dark_cast.png) |
| **A hunter goes dormant** | **An ally rises** |
| [![Dormant walker](still_cast.png)](still_cast.png) | [![Called walker](bones_cast.png)](bones_cast.png) |

### Where animation would help

1. **Show the price separately from the result.** A gesture at the caster and a local cue for blood, dread or marks would show why a failed cast can still hurt. Give a miscast a distinct reaction.
2. **Show the path to the original target.** Black fire needs its own cast and impact before the target steps. A dark trail should leave the lighting rules alone. A failed cast should dissipate at the hand.
3. **Show changes that last.** Differentiate sleep from death, mark summoned allies and show when Shroud ends. Preserve the existing changes in light and visibility.

These are proposals. The current [rite resolution](../../rust/dungeon_core/src/rite.rs) emits checks, sounds and messages. The [combat animation code](../../rust/dungeon_godot/src/feedback.rs) consumes strike events. A spell can change the world without a strike. A future animation pass will need the rite, participants, original tiles, price and resolved outcome, including reversals. The current probe leaves both paths unchanged.

## All 18 rites

The [rite definitions](../../data/rites.ron) set times, prices and ranges. The [later rites](../../rust/dungeon_core/src/later.rs) share the same casting check. Offering amounts below are multiplied by the local tier.

| Rite | Turns | Target | Price | Usual effect |
| --- | ---: | --- | --- | --- |
| Corpse-light | 5 | 10 | 2 dread | A light that follows you |
| Speak with the dead | 20 | 12 | Blood | Ask a nearby body one question |
| Ward the threshold | 10 | 12 | Offering 50 | Bar lesser dead from a doorway |
| Still the restless | 5 | By tier | Attention 10 | Put one nearby dead creature to sleep |
| Unseal | 10 | 14 | Years | Open a nearby seal |
| Blood-mend | 1 | 10 | 1 mark | Treat serious harm or arrest dying |
| Bind a whisperer | 30 | 14 | 3 dread, 1 mark | Turn a haunting into a scout |
| Black fire | 1 | Defence | Blood, attention 8 | Deal 8 damage through armour |
| Bind the risen | 10 | By tier | 1 mark | Bind one risen ally for a day |
| Red sight | 5 | 12 | Blood, 1 mark | Sense life and risen dead through stone |
| The blood rite | 30 | 14 | Blood, 2 marks | Open the story's way down |
| Grave-sight | 5 | 10 | 2 dread | See through a single course of stone |
| Borrowed strength | 5 | 12 | Weakness | Gain 2 Strength for 200 turns, then owe 2 |
| Name the dead | 10 | 10 | Offering 30 | Read a shut burial |
| Call the bones | 10 | 12 | 1 mark, attention 8 | Raise a walker for 100 turns |
| Shroud | 5 | 12 | 2 dread, blood | Hide from unhurt dead for 60 turns |
| Sever the thread | 5 | By tier | Blood | Free one of the blood-bound |
| The long sleep | 20 | 14 | Years, 1 mark | Put susceptible dead in the room to sleep |

## Repeat the comparison

Use an absolute output folder and a rendering display. The default base seed is 7. The failure, critical and reversal cases add 14, 85 and 411 respectively so the dice fall naturally. The guide and each trace show the actual seed.

```sh
godot --path godot --rendering-driver opengl3 --fixed-fps 60 res://tests/magic.tscn -- --capture /absolute/path/to/shots --seed=7
```

The [driver](../../godot/tests/magic.gd) saves 51 PNGs and matching text files. For each case compare `_before`, `_menu`, `_cast` immediately after Enter, `_beat` about 0.20 seconds later and `_after` about 0.65 seconds after the cast. Study also records `_learned`. Each trace includes the world clock in ticks, wounds, living actors, marks, dread, active effects, last action and visible log. One turn is 100 ticks. Automated checks verify outcomes on the reference seeds and ensure time stays still while watching. The pictures are for visual review.
