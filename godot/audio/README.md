# Sound

The [orchestral score](../../music/midi/README.md) includes six recorded performances. `tools/audio/build_audio.py` indexes them in the manifest and leaves their Ogg files intact. It synthesizes the other sounds from noise, oscillators, plucked strings and struck objects.

```sh
pip install numpy scipy soundfile        # ffmpeg is also needed, for Ogg Vorbis
python3 tools/audio/build_audio.py       # rebuild synthesized sounds and refresh the manifest
python3 tools/audio/build_audio.py --only whisper,door_open
godot --headless --path godot --import   # after adding new files
python3 tools/audio/build_audio.py --imports   # then turn looping on in the new .import files
godot --headless --path godot --import
godot --headless --path godot res://tests/audio_check.tscn   # checks every file; exit code 0 when all pass
```

Each synthesized sound draws from its own random stream, seeded from its name, so a rebuild writes identical files and adding a sound never changes another.

## Layout

| Folder | Format | What |
| --- | --- | --- |
| `sfx/` | Mono 16-bit WAV | Positional effects: steps, doors, tools, combat, creatures, sorcery, traps |
| `loop/` | Mono Ogg, looping | Positional loops: a held torch, cultists chanting, the dread heartbeat |
| `ui/` | Mono 16-bit WAV | Interface: clicks, windows, dice and check results, trade |
| `ambient/` | Stereo Ogg, looping, 64 s | One bed per place, plus a dread layer to fade in over it |
| `music/` | Stereo Ogg | Five orchestral loops, one victory cue, two legacy tunes and two stings |

`sounds.json` lists every sound with its bus, loop flag, whether it is positional, a starting volume in dB, its files, and the game event it is for. When a sound has several files, pick one at random each time it plays, and vary pitch by a few percent for steps and hits.

## Buses

`godot/default_bus_layout.tres` adds six buses under Master: Music, Ambience, SFX, UI, and Voices and Magic, which both send to SFX. The options screen in milestone 14 sets their volumes.

The game crossfades music and ambient beds independently. The menu and creation screens use `mus_crown`. Camp uses `mus_riders` and the field uses `mus_surface`. Crypt visits alternate `mus_crypt` and `mus_ashes`. A boss defeat briefly takes over the Music bus with `mus_bronze`, which plays once.

## How the game should use them

These follow the design document: "distant doors, dragging steps and whispers are positional, and the log names every sound with a direction".

- Play positional sounds through an `AudioStreamPlayer2D` at the cell that made the noise. The noise system from milestone 5 already decides who hears a sound and how loud. The same loudness can set the player's volume, and a closed door between the source and the looter can lower the cutoff of a low-pass effect on the bus.
- Pick the ambient bed by place: `amb_surface_day` or `amb_surface_night` by the day clock, `amb_crypt` at level -1, `amb_maze` at -2, `amb_deep` at -3, `amb_camp` in camp. Crossfade over about two seconds when the place changes.
- Fade `amb_dread` and `loop_heartbeat` in as dread rises against Nerve: silent below a third, full at panic.
- Play `dice_roll` with every check in the log, then `check_success`, `check_fail`, `check_critical` or `check_fumble` for the outcome.
- A whisperer plays `whisper_*` at its own position, which is usually at the edge of the light, so the player hears it before reading the log line.

## Sound list

| Group | Sounds |
| --- | --- |
| Movement | `step_stone`, `step_earth`, `step_water`, `mail_jingle` (layered on steps in chainmail), `stairs` |
| Doors and containers | `door_open`, `door_close`, `door_stuck`, `door_burst`, `chest_open`, `chest_close`, `stone_lid`, `urn_break`, `coins` |
| Items | `item_take`, `item_drop`, `item_drop_metal`, `item_equip` |
| Tools and obstacles | `pick_strike`, `capstone_crack`, `wall_break`, `rubble_fall`, `shovel_dig`, `rope_drop`, `rope_climb`, `crowbar_pry`, `chalk_mark` |
| Light | `torch_light`, `torch_out`, `lamp_fill`, `loop_torch` |
| Combat | `swing`, `swing_heavy`, `miss`, `hit_flesh`, `hit_bone`, `hit_metal`, `block_shield`, `bow_shot`, `arrow_hit`, `hurt`, `fall_body`, `death` |
| Creatures | `rat_squeak`, `rat_scurry`, `bone_rattle`, `bone_collapse`, `ghoul_growl`, `ghoul_attack`, `shambler_drag`, `beetle_click`, `spider_skitter`, `warden_step`, `warden_wake`, `mold_puff`, `cultist_chant` |
| Spirits | `whisper` (6 takes), `shade_moan`, `wraith_shriek` |
| Sorcery and dread | `rite_cast`, `rite_fail`, `blood_price`, `black_fire`, `ward`, `corpse_light`, `unseal`, `dread_sting`, `loop_heartbeat` |
| Traps | `trap_click`, `pit_open`, `blade_trap`, `dart_trap`, `gas_hiss`, `curse_toll` |
| Interface | `ui_click`, `ui_open`, `ui_close`, `page_turn`, `dice_roll`, `check_success`, `check_fail`, `check_critical`, `check_fumble`, `trade_coins`, `notable_find` |
| Ambience | `amb_surface_day`, `amb_surface_night`, `amb_crypt`, `amb_maze`, `amb_deep`, `amb_camp`, `amb_dread` |
| Score | `mus_crown`, `mus_riders`, `mus_surface`, `mus_crypt`, `mus_ashes`, `mus_bronze` |
| Legacy music and stings | `mus_title`, `mus_camp`, `sting_death`, `sting_home` |

## Adding a sound

Write a function in `build_audio.py` with the `@sound(...)` decorator (id, kind, bus, what it is for, variants, loop, positional, volume), rebuild with `--only <id>`, import, and run the audio check.
