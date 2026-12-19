//! Plays the sounds in `godot/audio`, by the ids in `sounds.json`.
//!
//! The rules decide what makes a noise and who hears it; this only turns
//! those events into something for the ears. Effects in the world play
//! through a small pool of positional players, so a door to the west is
//! heard from the west.

use std::collections::HashMap;

use dungeon_core::{Distance, Heard, Sound};
use godot::classes::{AudioStream, AudioStreamPlayer, AudioStreamPlayer2D, Json, Node};
use godot::prelude::*;

use crate::paint::TILE;

const MANIFEST: &str = include_str!("../../../godot/audio/sounds.json");
const SPOTS: usize = 12;
const FLATS: usize = 6;
/// Seconds for one ambient bed to give way to the next.
const CROSSFADE: f32 = 2.0;
const SILENT_DB: f32 = -60.0;

struct Entry {
    files: Vec<String>,
    streams: Vec<Option<Gd<AudioStream>>>,
    bus: String,
    volume_db: f32,
    positional: bool,
}

#[derive(Default)]
pub struct Audio {
    entries: HashMap<String, Entry>,
    spots: Vec<Gd<AudioStreamPlayer2D>>,
    flats: Vec<Gd<AudioStreamPlayer>>,
    /// Two beds, so one can fade out under the other.
    beds: Vec<Gd<AudioStreamPlayer>>,
    bed_levels: [f32; 2],
    bed_volumes: [f32; 2],
    bed_now: usize,
    bed_id: String,
    torch: Option<Gd<AudioStreamPlayer2D>>,
    next_spot: usize,
    next_flat: usize,
    dice: u32,
}

impl Audio {
    /// Reads the manifest and makes the players. The caller adds
    /// `nodes()` to the scene.
    pub fn new() -> Self {
        let mut entries = HashMap::new();
        let parsed = Json::parse_string(MANIFEST);
        let list = parsed
            .try_to::<VarDictionary>()
            .ok()
            .and_then(|d| d.get("sounds"))
            .and_then(|s| s.try_to::<VarArray>().ok())
            .unwrap_or_default();
        for entry in list.iter_shared() {
            let Ok(entry) = entry.try_to::<VarDictionary>() else {
                continue;
            };
            let text = |key: &str| {
                entry
                    .get(key)
                    .and_then(|v| v.try_to::<GString>().ok())
                    .map(|s| s.to_string())
                    .unwrap_or_default()
            };
            let files: Vec<String> = entry
                .get("files")
                .and_then(|f| f.try_to::<VarArray>().ok())
                .unwrap_or_default()
                .iter_shared()
                .filter_map(|f| f.try_to::<GString>().ok())
                .map(|f| f.to_string())
                .collect();
            entries.insert(
                text("id"),
                Entry {
                    streams: vec![None; files.len()],
                    files,
                    bus: text("bus"),
                    volume_db: entry
                        .get("volume_db")
                        .and_then(|v| v.try_to::<f64>().ok())
                        .unwrap_or(0.0) as f32,
                    positional: entry
                        .get("positional")
                        .and_then(|v| v.try_to::<bool>().ok())
                        .unwrap_or(false),
                },
            );
        }
        let spot = || {
            let mut player = AudioStreamPlayer2D::new_alloc();
            player.set_max_distance(26.0 * TILE);
            player.set_attenuation(1.4);
            player
        };
        let beds: Vec<Gd<AudioStreamPlayer>> = (0..2)
            .map(|_| {
                let mut bed = AudioStreamPlayer::new_alloc();
                bed.set_bus("Ambience");
                bed.set_volume_db(SILENT_DB);
                bed
            })
            .collect();
        Self {
            entries,
            spots: (0..SPOTS).map(|_| spot()).collect(),
            flats: (0..FLATS).map(|_| AudioStreamPlayer::new_alloc()).collect(),
            beds,
            torch: Some(spot()),
            dice: 0x9e37_79b9,
            ..Default::default()
        }
    }

    pub fn nodes(&self) -> Vec<Gd<Node>> {
        let mut out: Vec<Gd<Node>> = Vec::new();
        out.extend(self.spots.iter().map(|p| p.clone().upcast()));
        out.extend(self.flats.iter().map(|p| p.clone().upcast()));
        out.extend(self.beds.iter().map(|p| p.clone().upcast()));
        out.extend(self.torch.iter().map(|p| p.clone().upcast()));
        out
    }

    fn roll(&mut self, sides: u32) -> u32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        self.dice % sides.max(1)
    }

    /// One take of a sound, with its bus, volume and whether it has a
    /// place in the world. Streams load the first time they are wanted.
    fn take(&mut self, id: &str) -> Option<(Gd<AudioStream>, String, f32, bool)> {
        let count = self.entries.get(id)?.files.len();
        if count == 0 {
            return None;
        }
        let pick = self.roll(count as u32) as usize;
        let entry = self.entries.get_mut(id)?;
        if entry.streams[pick].is_none() {
            entry.streams[pick] = try_load::<AudioStream>(&entry.files[pick]).ok();
        }
        let stream = entry.streams[pick].clone()?;
        Some((stream, entry.bus.clone(), entry.volume_db, entry.positional))
    }

    /// Plays a sound at a place in the world, in pixels. Sounds the
    /// manifest marks as placeless play flat.
    pub fn play_at(&mut self, id: &str, at: Vector2, gain_db: f32) {
        let Some((stream, bus, volume, positional)) = self.take(id) else {
            return;
        };
        // Steps and blows never sound quite the same twice.
        let pitch = 0.94 + self.roll(13) as f32 * 0.01;
        if positional {
            let n = self.next_spot;
            self.next_spot = (n + 1) % self.spots.len().max(1);
            let Some(player) = self.spots.get_mut(n) else {
                return;
            };
            player.set_stream(&stream);
            player.set_bus(&StringName::from(bus.as_str()));
            player.set_volume_db(volume + gain_db);
            player.set_pitch_scale(pitch);
            player.set_position(at);
            player.play();
        } else {
            self.play_flat(stream, &bus, volume + gain_db, 1.0);
        }
    }

    /// Plays a sound with no place: the interface, the dice.
    pub fn play(&mut self, id: &str) {
        if let Some((stream, bus, volume, _)) = self.take(id) {
            self.play_flat(stream, &bus, volume, 1.0);
        }
    }

    fn play_flat(&mut self, stream: Gd<AudioStream>, bus: &str, volume: f32, pitch: f32) {
        let n = self.next_flat;
        self.next_flat = (n + 1) % self.flats.len().max(1);
        let Some(player) = self.flats.get_mut(n) else {
            return;
        };
        player.set_stream(&stream);
        player.set_bus(&StringName::from(bus));
        player.set_volume_db(volume);
        player.set_pitch_scale(pitch);
        player.play();
    }

    /// A sound whose maker is out of sight: it comes from its direction,
    /// quieter the further it is, or from nowhere through a floor.
    pub fn play_heard(&mut self, heard: &Heard, listener: Vector2) {
        let id = sound_id(heard.sound, true);
        let (tiles, gain) = match heard.distance {
            Distance::Near => (3.0, -2.0),
            Distance::Far => (7.0, -7.0),
            Distance::Faint => (11.0, -12.0),
        };
        match heard.dir {
            Some(dir) => {
                let (dx, dy) = dir.delta();
                let away = Vector2::new(dx as f32, dy as f32).normalized() * tiles * TILE;
                self.play_at(id, listener + away, gain);
            }
            None => {
                if let Some((stream, bus, volume, _)) = self.take(id) {
                    self.play_flat(stream, &bus, volume + gain - 6.0, 0.9);
                }
            }
        }
    }

    /// The bed for the place the looter is in.
    pub fn set_bed(&mut self, id: &str) {
        if self.bed_id == id {
            return;
        }
        self.bed_id = id.to_string();
        let Some((stream, _, volume, _)) = self.take(id) else {
            return;
        };
        self.bed_now = 1 - self.bed_now;
        let now = self.bed_now;
        self.bed_volumes[now] = volume;
        if let Some(bed) = self.beds.get_mut(now) {
            bed.set_stream(&stream);
            bed.play();
        }
    }

    /// The hiss of a held flame, at the looter's feet.
    pub fn set_torch(&mut self, burning: bool, at: Vector2) {
        let stream = if burning && self.torch.as_ref().is_some_and(|t| !t.is_playing()) {
            self.take("loop_torch")
        } else {
            None
        };
        let Some(torch) = &mut self.torch else {
            return;
        };
        torch.set_position(at);
        if !burning {
            if torch.is_playing() {
                torch.stop();
            }
        } else if let Some((stream, bus, volume, _)) = stream {
            torch.set_stream(&stream);
            torch.set_bus(&StringName::from(bus.as_str()));
            torch.set_volume_db(volume);
            torch.play();
        }
    }

    /// Moves the crossfade along.
    pub fn tick(&mut self, delta: f32) {
        for n in 0..self.beds.len().min(2) {
            let goal = if n == self.bed_now && !self.bed_id.is_empty() {
                1.0
            } else {
                0.0
            };
            let level = &mut self.bed_levels[n];
            let step = delta / CROSSFADE;
            *level = if *level < goal {
                (*level + step).min(goal)
            } else {
                (*level - step).max(goal)
            };
            let level = *level;
            let bed = &mut self.beds[n];
            if level <= 0.0 {
                if bed.is_playing() && n != self.bed_now {
                    bed.stop();
                }
                bed.set_volume_db(SILENT_DB);
            } else {
                // Equal steps of loudness, not of power.
                bed.set_volume_db(self.bed_volumes[n] + 20.0 * level.log10().max(-3.0));
            }
        }
    }
}

/// The file for a noise of the rules. `soft` is for the looter's own
/// careful steps.
pub fn sound_id(sound: Sound, underground: bool) -> &'static str {
    match sound {
        Sound::Step | Sound::SneakStep => {
            if underground {
                "step_stone"
            } else {
                "step_earth"
            }
        }
        Sound::Stairs => "stairs",
        Sound::DoorOpen => "door_open",
        Sound::DoorClose => "door_close",
        Sound::DoorStuck => "door_stuck",
        Sound::DoorBurst | Sound::WoodBreak => "door_burst",
        Sound::LidOpen => "chest_open",
        Sound::LidClose => "chest_close",
        Sound::StoneLid => "stone_lid",
        Sound::ItemTake => "item_take",
        Sound::ItemDrop => "item_drop",
        Sound::FlameLit => "torch_light",
        Sound::FlameOut => "torch_out",
        Sound::LampFill => "lamp_fill",
        Sound::Swing => "swing",
        Sound::SwingHeavy => "swing_heavy",
        Sound::Miss => "miss",
        Sound::HitFlesh => "hit_flesh",
        Sound::HitBone => "hit_bone",
        Sound::BowShot => "bow_shot",
        Sound::ArrowHit => "arrow_hit",
        Sound::Hurt => "hurt",
        Sound::BodyFall => "fall_body",
        Sound::Death => "death",
        Sound::RatScurry => "rat_scurry",
        Sound::RatSqueak => "rat_squeak",
        Sound::BoneRattle => "bone_rattle",
        Sound::BoneCollapse => "bone_collapse",
        Sound::ShamblerDrag => "shambler_drag",
        Sound::ShamblerGroan => "ghoul_growl",
        Sound::Bandage => "item_equip",
        Sound::PickStrike => "pick_strike",
        Sound::ShovelDig => "shovel_dig",
        Sound::CrowbarPry | Sound::GateLift => "crowbar_pry",
        Sound::CapstoneCrack => "capstone_crack",
        Sound::WallBreak => "wall_break",
        Sound::RubbleFall => "rubble_fall",
        Sound::RopeDrop => "rope_drop",
        Sound::RopeClimb => "rope_climb",
        Sound::PotBreak => "urn_break",
        Sound::TrapSpring | Sound::LockTurn => "trap_click",
        Sound::PitOpen => "pit_open",
        Sound::BladeTrap => "blade_trap",
        Sound::DartTrap => "dart_trap",
        Sound::GasHiss => "gas_hiss",
        Sound::CurseToll => "curse_toll",
        Sound::SpikeDriven => "pick_strike",
    }
}
