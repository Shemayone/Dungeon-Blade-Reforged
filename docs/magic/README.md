# Magic probe

These practice encounters replay the original short rites and prices from version 0.8. In a regular game, see [the twelve prepared rites](rites.md).

**Try Black fire twice.** Run `build.bat --magic` on Windows or `godot --path godot res://tests/magic.tscn` after building and importing. Press **Z**, then **Enter** on the first row. Press **F6** and repeat. On both attempts the mage takes a wound and the wight advances. On success a small black disc crosses the gap. On failure it withers at the mage's hand.

| [Black Sun in flight](fire_flight.png) | [Success · 16 against 13](fire_beat.txt) | [Failure · 11 against 13](miss_beat.txt) |
| --- | --- | --- |
| [![Black fire in flight](fire_flight.png)](fire_flight.png) | [![Fire hits the wight before it moves](fire_beat.png)](fire_beat.png) | [![The price and the failure at the mage](miss_beat.png)](miss_beat.png) |

**F4 / F6** step back or forward. **F5** restarts the current case with the same seed. **F7** hides the [practice guide](guide.png) so you can judge the normal screen. **F9** saves a picture and trace under `user://magic-probe`. **Esc** closes the rites menu or quits the probe. The guide reports the roll and target after casting. It disappears while choosing a rite and during comparison captures.

The ten cases use a practice mage with Wisdom 4, Witchcraft 4 and Lore 4. Each starts fresh. The probe teaches the featured rite and prepares the target, injury or lighting. The scroll case starts with the mage's own kit. The game handles the keys, targets, dice, prices, time and enemy turns. The selected seeds illustrate outcomes. They cannot tell you how often each occurs.

## How a rite works

1. **Learn it.** A mage begins with two scrolls. A sorcerer starts with Blood-mend, one mark and a scroll. The normal limit is Wisdom plus Witchcraft. The witch teaches one of the first eight rites per camp visit to someone with Witchcraft. Seven more appear on scrolls in tier 3 and deeper. Three come from the sorceress.
2. **Choose a row with Z.** Study takes 100 turns and uses Wisdom plus Lore. Reading without light costs 3 on the roll. Success consumes the scroll and teaches the rite. An ordinary failure leaves it for a later visit. A fumble destroys it. Casting rows show the time and price or a reason the rite is unavailable. A missing target or unaffordable offering stops a cast before the roll.
3. **Roll two dice.** Casting adds Wisdom, Witchcraft and applicable modifiers. Most targets are 10, 12 or 14. Some use 8 plus twice the creature's tier. Black fire uses the foe's Defence. It automatically favours a hunter in clear view within six tiles, then the nearest eligible foe, then the lower actor ID. The Tab selection does not direct it.
4. **Pay the price.** A failed cast normally spends the same time and price. Blood gives a light body wound. Nerve adds dread. Attention calls to the dead. Offerings consume grave goods. Years permanently reduce a chosen attribute. Marks persist, changing prices, who deals with you and which dead ignore you. Borrowed strength leaves weakness until sleep. Witchcraft 4 spares the price on ordinary failures of fixed Standard rites. At 6, the game can trade blood for dread or dread for blood.
5. **Resolve the result and pass time.** Double sixes succeed and halve divisible prices such as dread, offerings and attention, rounding up where necessary. Double ones fumble even if the total meets the target. A further die chooses a second payment, reversal, whisperer, waking the dead, a mark, or doubled effect with ageing. The world then advances by the casting time. Enemies can act and timed effects count down before the screen returns.

## What appears on screen

The [three sprite families](../../godot/art/ART.md#rite-animations-in-magic) share the actors' pixel scale. They change only how the rites look.

| Family | What to look for | Rites |
| --- | --- | --- |
| [Black Sun](fire_beat.png) | A violet rim on a black disc, then a slit that pinches shut | Black fire, Shroud, Grave-sight, Unseal, Ward the threshold, Name the dead |
| [Gravefire](still_beat.png) | A skull in a wisp of smoke, then rising sage-green cinders | Corpse-light, Speak with the dead, Call the bones, Still the restless, Bind a whisperer, Bind the risen, The long sleep |
| [Bloodthorn](mend_beat.png) | A hooked crimson barb, then two thorns closing together | Blood-mend, Red sight, The blood rite, Sever the thread, Borrowed strength |

The price appears in red beside the caster. The outcome appears at the spell's destination, or at the caster on failure. Double sixes add a gold glint. A miscast draws a red cross at the hand unless the rite took double effect. The log gives the full roll, the exact payment and what went wrong.

| Case | What the game resolved | What to watch |
| --- | --- | --- |
| 1 · Black fire, seed 7 | One turn. Blood and attention 8. Eight damage bypasses armour and costs the wight one of six hits. | The disc reaches the fourth tile. The wight recoils, loses a hit and steps closer. |
| 2 · Black fire, seed 21 | Same price, same move, no harm to the wight. | The spell fades at the hand. Nothing reaches the wight. |
| 3 · Corpse-light, seed 7 | Five turns, two dread. The 900-turn light has 895 left. | Green cinders rise. The mage can now see 101 cells, up from 9. |
| 4 · Corpse-light, seed 92 | Double sixes. One dread buys the same light. | A gold glint, a critical caption and a smaller payment. |
| 5 · Corpse-light, seed 418 | Double ones reverse the rite. Visibility falls from 101 cells to 9. | A red cross and a reversal caption. Darkness has 95 turns left and the lamp still burns. |
| 6 · Blood-mend | One turn and a permanent mark. A serious leg wound becomes a treated light wound. | Two thorns close and the body diagram changes. |
| 7 · Still the restless | Five turns and attention 10. The hunter becomes dormant. | Cinders fade as the walker lies down. It can wake again. |
| 8 · Call the bones | Ten turns, a mark and attention 8. | A walker rises with a green chevron. The strip shows 90 turns left. |
| 9 · Shroud | Five turns, two dread and blood. | Wisps surround the mage. The hunter searches instead of pursuing. The strip shows 55 turns left. |
| 10 · Study | Lore 16 against 12. One scroll goes to ash in 100 turns. | A scroll opens at the hand. Reopen Z to see Black fire learned but unavailable without a foe. |

| Critical light | A miscast suppresses the lamp |
| --- | --- |
| [![Light with 895 turns left](critical_beat.png)](critical_beat.png) | [![Reversal with the lamp still burning](dark_beat.png)](dark_beat.png) |
| **A hunter goes dormant** | **An ally rises** |
| [![Dormant walker](still_beat.png)](still_beat.png) | [![Called walker](bones_beat.png)](bones_beat.png) |

### Timing

The original probe captured the first frame after a [hit](fire_cast.png) and a [miss](miss_cast.png). Both show the wight already three tiles away. Compare the old [hit trace](fire_cast.txt) and [miss trace](miss_cast.txt) with the new ones above. The old [light](light_cast.png), [reversal](dark_cast.png), [sleep](still_cast.png) and [summon](bones_cast.png) frames also show the same outcomes before the effects were added.

The [simulation](../../rust/dungeon_core/src/rite.rs) resolves the action once. The [animation](../../rust/dungeon_godot/src/magic.rs) plays for about a second before any answering [attacks](../../rust/dungeon_godot/src/feedback.rs). Another action interrupts playback immediately. The world clock, lighting, log and status bars already show the resolved state. The animation itself never changes sight or alerts enemies. The practice seeds illustrate particular outcomes.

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

The [driver](../../godot/tests/magic.gd) saves 61 PNGs and matching text files. For each case compare `_before`, `_menu`, `_cast` immediately after Enter, `_flight` at mid-release, `_beat` just after contact and `_after` once the animation ends. Study also records `_learned`. Each trace includes the world clock in ticks, wounds, living actors, marks, dread, active effects, last action and visible log. One turn is 100 ticks. Automated checks verify outcomes on the reference seeds, sample the animation stages in order and ensure time stays still while watching.
