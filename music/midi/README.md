# Dungeon Blade Reforged · Barrow Field Suite

The horns call **G–D–E♭–B♭** at the title screen. An English horn carries the call across the Hollowmoor in a lilting 6/8. Inside the barrow, the bassoon starts the same phrase and the choir answers it a semitone above home.

| Cue | Scene | Time | Meter | Loop in bars |
| --- | --- | ---: | :---: | ---: |
| [The Crown Beneath the Hill](mus_title.mid) | Main menu and character creation | 2:10 | 4/4 | 1–60 |
| [Across the Hollowmoor](mus_surface.mid) | Walking among the barrows on the surface | 1:49 | 6/8 | 1–56 |
| [Keep the Door](mus_crypt.mid) | Entering a mound and exploring its crypt | 2:23 | 4/4 | 1–36 |

The opening low strings and timpani in *The Crown Beneath the Hill* adapt a four-bar rhythmic figure from *Anvil Corvus*. *Keep the Door* takes its title from the lintel hymn in the game.

## Alternate main menus

| Cue | Opening | Time | Meter | Loop in bars |
| --- | --- | ---: | :---: | ---: |
| [The Bronze Standard](mus_bronze.mid) | A march for low strings, war drums and brass. A lone English horn takes over at bar 21. | 1:41 | 4/4 | 1–52 |
| [Ashes of the First King](mus_ashes.mid) | Low and high choirs trade phrases over a procession in E minor. The final fanfare turns to E major. | 1:44 | 3/4 | 1–44 |
| [Riders of the Hollowmoor](mus_riders.mid) | A horn call above the harp, then a riding rhythm and a full string melody. | 1:43 | 6/8 | 1–64 |

The menu alternatives are independent pieces. To compare them, start each one at bar 1 with its own tempo map. For the strongest downbeat try *The Bronze Standard*. For a slower reveal try *Ashes of the First King*, where the brass enters after the voices.

## Playback and editing

Open each Standard MIDI File (format 1, 480 ticks per quarter note) with a General MIDI instrument or import it into a sequencer with its tempo map. Each ensemble part has its own track, patch, pan and dynamics. Channel 10 carries percussion. CC11 shapes the sustained phrases.

The conductor track marks sections, `loopStart` and `loopEnd`. If a player ignores markers, repeat the full bar range above. For an audio loop, render two passes with the same reverb and trim the second pass at its bar lines.

These files are editable scores. The game still plays its existing Ogg music and ambience. The two exploration cues leave space for surface wind and crypt sounds.
