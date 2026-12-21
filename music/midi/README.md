# Dungeon Blade Reforged · Barrow Field Suite

The horns call **G–D–E♭–B♭** at the title screen. An English horn carries the call across the Hollowmoor in a lilting 6/8. Inside the barrow, the bassoon starts the same phrase and the choir answers it a semitone above home.

[The Oath at Dunmere](mus_dunmere.mid) is the score for the 81-second opening film. The horns introduce the call over the castle caption. Timpani bring it back in full brass for the title. The film carries the recording with the king's speech, so the live MIDI player stays silent until the menu appears.

| In game | Score | Archived Ogg | Length | Meter |
| --- | --- | --- | ---: | :---: |
| Title and character creation | [The Crown Beneath the Hill](mus_title.mid) | [mus_crown](../../godot/audio/music/mus_crown.ogg) | 60 bars · 2:10 | 4/4 |
| Camp | [Riders of the Hollowmoor](mus_riders.mid) | [mus_riders](../../godot/audio/music/mus_riders.ogg) | 64 bars · 1:43 | 6/8 |
| Surface, day and night | [Across the Hollowmoor](mus_surface.mid) | [mus_surface](../../godot/audio/music/mus_surface.ogg) | 56 bars · 1:49 | 6/8 |
| Barrow interiors, first visit | [Keep the Door](mus_crypt.mid) | [mus_crypt](../../godot/audio/music/mus_crypt.ogg) | 36 bars · 2:23 | 4/4 |
| Barrow interiors, alternate visits | [Ashes of the First King](mus_ashes.mid) | [mus_ashes](../../godot/audio/music/mus_ashes.ogg) | 44 bars · 1:44 | 3/4 |
| Boss victory | [The Bronze Standard](mus_bronze.mid) | [mus_bronze](../../godot/audio/music/mus_bronze.ogg) | 52 bars · 1:41 | 4/4 |

The story has six short stings of its own, written by `tools/music/stings.py` on the same horn call and with only the programs and note ranges the bank subset holds:

| In game | Score | Length | Meter |
| --- | --- | ---: | :---: |
| The veiled buyer unveils herself | [The Red Princess](mus_unveiled.mid) | 0:33 | 4/4 |
| The way down opens, the rite's clock starts | [The Way Down](mus_act_three.mid) | 0:27 | 4/4 |
| Ending: rescued, opposed | [The Quiet Moor](mus_end_quiet_moor.mid) | 0:28 | 6/8 |
| Ending: lost, opposed | [The Last of the Line](mus_end_last_of_the_line.mid) | 0:44 | 4/4 |
| Ending: rescued, aided | [Two Queens](mus_end_two_queens.mid) | 0:24 | 4/4 |
| Ending: lost, aided | [The New Serpent](mus_end_new_serpent.mid) | 0:37 | 4/4 |

Each plays once, as *The Bronze Standard* does, and the place's music returns after it.

*The Bronze Standard* plays once when a Barrow Lord, a Hand of the Lich or a Lich Dragon falls on the living player's level. The MIDI player allows a second for the final chord to decay. A change of location takes priority. If the player stays in the room, its usual music returns when the piece finishes. The maze and the deep have ambience alone between victories.

The surface wind changes at night while the music continues. Each new visit to the crypt level switches between the two barrow themes. That choice lasts through inventory actions, turns and the victory cue.

## Credits

The opening low strings and timpani in *The Crown Beneath the Hill* adapt a rhythmic figure from *Anvil Corvus*. *Keep the Door* takes its title from the lintel hymn in the game.

The archived recordings use [Philharmonia Orchestra Sound Samples](https://philharmonia.co.uk/resources/sound-samples/) and [Sonatina Symphonic Orchestra 4.0](https://github.com/peastman/sso/tree/v4.0) by Mattias Westlund and Peter Eastman ([Sampling Plus 1.0](https://creativecommons.org/licenses/sampling+/1.0/)). The performances layer individual players and ensembles, alternate bow and drum strokes and place the sections in a simulated hall.

## Playback and editing

Open each Standard MIDI File (format 1, 480 ticks per quarter note) with a General MIDI instrument or import it into a sequencer with its tempo map. Each ensemble part has its own track, patch, pan and dynamics. Channel 10 carries percussion. CC11 shapes the sustained phrases.

The conductor track marks sections, `loopStart` and `loopEnd`. If a player ignores markers, repeat the full piece from bar one. For an audio loop, render two passes with the same reverb and trim the second pass at its bar lines.

The game reads the six original Standard MIDI files with [RustySynth](https://github.com/sinshu/rustysynth) ([license](RustySynth-LICENSE.txt)). A single sequencer feeds one Godot player on the Music bus. The opening, menu and character creation share the same playback. A new theme stops the previous stream and clears held notes. Only the ambience crossfades.

The game embeds the MIDI files and [instrument bank](GeneralUser-subset.sf2) at build time. Run `cargo build` after changing either. The bank contains the 18 melodic programs and standard percussion kit used by this suite, reduced to the sample regions needed for its notes. It comes from S. Christian Collins' [GeneralUser GS](https://github.com/mrbumpy409/GeneralUser-GS/tree/684543d5e5efaef08d02be50dcda8d552478fa60) ([license and sample notes](GeneralUser-LICENSE.txt)). If a new arrangement needs other instruments or note ranges, replace the subset with the full bank or expand it. No external MIDI device is required.

The Ogg recordings in [godot/audio/music](../../godot/audio/music) are archived for listening. The game never starts them.
