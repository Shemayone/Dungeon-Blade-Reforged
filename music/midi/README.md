# Dungeon Blade Reforged · Barrow Field Suite

The horns call **G–D–E♭–B♭** at the title screen. An English horn carries the call across the Hollowmoor in a lilting 6/8. Inside the barrow, the bassoon starts the same phrase and the choir answers it a semitone above home.

| In game | Score | Recording | Length | Meter |
| --- | --- | --- | ---: | :---: |
| Title and character creation | [The Crown Beneath the Hill](mus_title.mid) | [mus_crown](../../godot/audio/music/mus_crown.ogg) | 60 bars · 2:10 | 4/4 |
| Camp | [Riders of the Hollowmoor](mus_riders.mid) | [mus_riders](../../godot/audio/music/mus_riders.ogg) | 64 bars · 1:43 | 6/8 |
| Surface, day and night | [Across the Hollowmoor](mus_surface.mid) | [mus_surface](../../godot/audio/music/mus_surface.ogg) | 56 bars · 1:49 | 6/8 |
| Barrow interiors, first visit | [Keep the Door](mus_crypt.mid) | [mus_crypt](../../godot/audio/music/mus_crypt.ogg) | 36 bars · 2:23 | 4/4 |
| Barrow interiors, alternate visits | [Ashes of the First King](mus_ashes.mid) | [mus_ashes](../../godot/audio/music/mus_ashes.ogg) | 44 bars · 1:44 | 3/4 |
| Boss victory | [The Bronze Standard](mus_bronze.mid) | [mus_bronze](../../godot/audio/music/mus_bronze.ogg) | 52 bars · 1:41 | 4/4 |

*The Bronze Standard* plays once when a Barrow Lord, a Hand of the Lich or a Lich Dragon falls on the living player's level. The recording includes five extra seconds for the sound to die away. A change of location takes priority. If the player stays in the room, its usual music returns when the piece finishes. The maze and the deep have ambience alone between victories.

The surface wind changes at night while the music continues. Each new visit to the crypt level switches between the two barrow themes. That choice lasts through inventory actions, turns and the victory cue.

## Credits

The opening low strings and timpani in *The Crown Beneath the Hill* adapt a rhythmic figure from *Anvil Corvus*. *Keep the Door* takes its title from the lintel hymn in the game.

The recordings use [Philharmonia Orchestra Sound Samples](https://philharmonia.co.uk/resources/sound-samples/) and [Sonatina Symphonic Orchestra 4.0](https://github.com/peastman/sso/tree/v4.0) by Mattias Westlund and Peter Eastman ([Sampling Plus 1.0](https://creativecommons.org/licenses/sampling+/1.0/)). The performances layer individual players and ensembles, alternate bow and drum strokes and place the sections in a simulated hall.

## Playback and editing

Open each Standard MIDI File (format 1, 480 ticks per quarter note) with a General MIDI instrument or import it into a sequencer with its tempo map. Each ensemble part has its own track, patch, pan and dynamics. Channel 10 carries percussion. CC11 shapes the sustained phrases.

The conductor track marks sections, `loopStart` and `loopEnd`. If a player ignores markers, repeat the full piece from bar one. For an audio loop, render two passes with the same reverb and trim the second pass at its bar lines.

The game plays the stereo Ogg Vorbis recordings in [godot/audio/music](../../godot/audio/music). The MIDI files contain the editable parts. The exact sound of MIDI playback depends on the instruments in your sequencer.
