//! Plays the sounds in `godot/audio`, by the ids in `sounds.json`.
//!
//! The rules decide what makes a noise and who hears it; this only turns
//! those events into something for the ears. Effects in the world play
//! through a small pool of positional players, so a door to the west is
//! heard from the west.

use std::collections::HashMap;

use dungeon_core::dread::Fear;
use dungeon_core::flora::LandSound;
use dungeon_core::{Distance, Heard, Sound};
use godot::classes::{AudioStream, AudioStreamPlayer, AudioStreamPlayer2D, Json, Node};
use godot::prelude::*;

use crate::midi::{Cue, Music};
use crate::paint::TILE;

const MANIFEST: &str = include_str!("../../../godot/audio/sounds.json");
const SPOTS: usize = 12;
const FLATS: usize = 6;
const CROSSFADE: f32 = 2.0;
const SILENT_DB: f32 = -60.0;

/// The bed under the open sky: by the ground, and by day or night where the
/// ground has a different voice after dark.
fn land_bed(land: Option<LandSound>, night: bool) -> &'static str {
    match (land, night) {
        (Some(LandSound::Water), _) => "amb_water",
        (Some(LandSound::Wood), false) => "amb_wood_day",
        (Some(LandSound::Wood), true) => "amb_wood_night",
        (Some(LandSound::Marsh), false) => "amb_marsh_day",
        (Some(LandSound::Marsh), true) => "amb_marsh_night",
        (Some(LandSound::Heights), _) => "amb_heights",
        (Some(LandSound::Farm), false) => "amb_farm",
        (_, true) => "amb_surface_night",
        (None, false) => "amb_surface_day",
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Prologue,
    Menu,
    Camp,
    Field,
    Crypt,
    Maze,
    Deep,
    Dead,
}

/// Keep the choice stable across turns, UI redraws and the end of a fanfare.
/// This belongs to playback and never touches the world's random stream.
#[derive(Default)]
struct Score {
    place: Option<Place>,
    ashes: bool,
}

impl Score {
    fn enter(&mut self, place: Place) -> bool {
        if self.place == Some(place) {
            return false;
        }
        // Alternate on the way out, so the first entry plays Keep the Door.
        if self.place == Some(Place::Crypt) {
            self.ashes = !self.ashes;
        }
        self.place = Some(place);
        true
    }

    fn theme(&self) -> Option<Cue> {
        match self.place? {
            Place::Menu => Some(Cue::Title),
            Place::Camp => Some(Cue::Riders),
            Place::Field => Some(Cue::Surface),
            Place::Crypt if self.ashes => Some(Cue::Ashes),
            Place::Crypt => Some(Cue::Crypt),
            Place::Prologue | Place::Maze | Place::Deep | Place::Dead => None,
        }
    }
}

/// Only ambient beds crossfade. The Music bus has one MIDI player.
#[derive(Default)]
struct Ambience {
    players: Vec<Gd<AudioStreamPlayer>>,
    levels: [f32; 2],
    volumes: [f32; 2],
    now: usize,
    id: Option<String>,
}

impl Ambience {
    fn new() -> Self {
        Self {
            players: (0..2).map(|_| AudioStreamPlayer::new_alloc()).collect(),
            ..Default::default()
        }
    }

    fn start(&mut self, id: &str, stream: Gd<AudioStream>, bus: &str, volume: f32) {
        let first = self.id.is_none() && self.levels == [0.0; 2];
        self.now = 1 - self.now;
        self.id = Some(id.to_string());
        self.volumes[self.now] = volume;
        // A fast second transition can reuse a player that is still fading out.
        self.levels[self.now] = if first { 1.0 } else { 0.0 };
        let player = &mut self.players[self.now];
        player.set_volume_db(if first { volume } else { SILENT_DB });
        player.set_bus(&StringName::from(bus));
        player.set_stream(&stream);
        player.play();
    }

    fn tick(&mut self, delta: f32) {
        let step = delta / CROSSFADE;
        for (i, player) in self.players.iter_mut().enumerate() {
            let level = &mut self.levels[i];
            if i == self.now && self.id.is_some() {
                *level = (*level + step).min(1.0);
            } else if *level > 0.0 {
                *level = (*level - step).max(0.0);
            }
            if *level == 0.0 {
                if player.is_playing() && (i != self.now || self.id.is_none()) {
                    player.stop();
                }
            } else {
                player.set_volume_db(self.volumes[i] + 20.0 * level.log10().max(-3.0));
            }
        }
    }
}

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
    ambience: Ambience,
    music: Option<Music>,
    score: Score,
    torch: Option<Gd<AudioStreamPlayer2D>>,
    /// The heart heard under great dread.
    pulse: Option<Gd<AudioStreamPlayer>>,
    /// Cultists at their rite, chanting where they stand.
    chant: Option<Gd<AudioStreamPlayer2D>>,
    fear: Fear,
    place: Option<Place>,
    /// The theme of the maze district underfoot, for its bed.
    district: Option<String>,
    /// What the open country round the looter sounds like.
    land: Option<LandSound>,
    night: bool,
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
            // A stale manifest must never send a recorded song to an effects player.
            if text("bus") == "Music" {
                continue;
            }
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
        Self {
            entries,
            spots: (0..SPOTS).map(|_| spot()).collect(),
            flats: (0..FLATS).map(|_| AudioStreamPlayer::new_alloc()).collect(),
            ambience: Ambience::new(),
            music: Some(Music::new()),
            torch: Some(spot()),
            pulse: Some(AudioStreamPlayer::new_alloc()),
            chant: Some(spot()),
            dice: 0x9e37_79b9,
            ..Default::default()
        }
    }

    pub fn nodes(&self) -> Vec<Gd<Node>> {
        let mut out: Vec<Gd<Node>> = Vec::new();
        out.extend(self.spots.iter().map(|p| p.clone().upcast()));
        out.extend(self.flats.iter().map(|p| p.clone().upcast()));
        out.extend(self.ambience.players.iter().map(|p| p.clone().upcast()));
        if let Some(music) = &self.music {
            out.push(music.player.clone().upcast());
        }
        out.extend(self.torch.iter().map(|p| p.clone().upcast()));
        out.extend(self.pulse.iter().map(|p| p.clone().upcast()));
        out.extend(self.chant.iter().map(|p| p.clone().upcast()));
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

    pub fn set_place(&mut self, place: Place, night: bool) {
        if matches!(place, Place::Menu | Place::Prologue) && self.place == Some(place) {
            return;
        }
        self.place = Some(place);
        self.night = night;
        let below = matches!(place, Place::Crypt | Place::Maze | Place::Deep);
        // Each maze district has its own bed; the maze's own is for
        // the stretches between them.
        let district = self
            .district
            .as_ref()
            .map(|theme| format!("amb_maze_{theme}"))
            .filter(|id| self.entries.contains_key(id));
        let bed: Option<String> = match place {
            // Under the earth, dread drowns out the place's own sounds.
            _ if below && self.fear > Fear::Steady => Some("amb_dread".into()),
            Place::Prologue | Place::Menu | Place::Dead => None,
            Place::Camp => Some("amb_camp".into()),
            Place::Field => Some(land_bed(self.land, night).into()),
            Place::Crypt => Some("amb_crypt".into()),
            Place::Maze => Some(district.unwrap_or_else(|| "amb_maze".into())),
            Place::Deep => Some("amb_deep".into()),
        };
        if self.ambience.id != bed {
            if let Some(id) = bed {
                if let Some((stream, bus, volume, _)) = self.take(&id) {
                    self.ambience.start(&id, stream, &bus, volume);
                }
            } else {
                self.ambience.id = None;
            }
        }
        if self.score.enter(place) {
            if let Some(music) = &mut self.music {
                music.select(self.score.theme());
            }
        }
    }

    /// The theme of the maze district the looter stands in, if any.
    /// Called before `set_place`.
    pub fn set_district(&mut self, theme: Option<&str>) {
        self.district = theme.map(str::to_string);
    }

    /// The ambient bed that is playing.
    pub fn bed(&self) -> Option<&str> {
        self.ambience.id.as_deref()
    }

    /// What the open country sounds like where the looter stands. Called
    /// before `set_place`.
    pub fn set_land(&mut self, land: Option<LandSound>) {
        self.land = land;
    }

    /// How afraid the looter is: a sting as dread climbs past a mark,
    /// the dread bed under the earth from half of Nerve, and the heart
    /// from three quarters. Called before `set_place`.
    pub fn set_fear(&mut self, fear: Fear) {
        if fear > self.fear {
            self.play("dread_sting");
        }
        let changed = fear != self.fear;
        self.fear = fear;
        let beating = fear == Fear::Haunted;
        let stream = if beating && self.pulse.as_ref().is_some_and(|p| !p.is_playing()) {
            self.take("loop_heartbeat")
        } else {
            None
        };
        if let Some(pulse) = &mut self.pulse {
            if !beating && pulse.is_playing() {
                pulse.stop();
            } else if let Some((stream, bus, volume, _)) = stream {
                pulse.set_stream(&stream);
                pulse.set_bus(&StringName::from(bus.as_str()));
                pulse.set_volume_db(volume);
                pulse.play();
            }
        }
        if changed {
            if let Some(place) = self.place {
                self.set_place(place, self.night);
            }
        }
    }

    /// Chanting from where cultists stand at their rite, or silence.
    pub fn set_chant(&mut self, at: Option<Vector2>) {
        let stream = if at.is_some() && self.chant.as_ref().is_some_and(|c| !c.is_playing()) {
            self.take("cultist_chant")
        } else {
            None
        };
        let Some(chant) = &mut self.chant else {
            return;
        };
        match at {
            None => {
                if chant.is_playing() {
                    chant.stop();
                }
            }
            Some(at) => {
                chant.set_position(at);
                if let Some((stream, bus, volume, _)) = stream {
                    chant.set_stream(&stream);
                    chant.set_bus(&StringName::from(bus.as_str()));
                    chant.set_volume_db(volume);
                    chant.play();
                }
            }
        }
    }

    pub fn victory(&mut self) {
        self.sting(Cue::Bronze);
    }

    /// A piece that plays once, then the place's own music comes back.
    pub fn sting(&mut self, cue: Cue) {
        if let Some(music) = &mut self.music {
            music.select(Some(cue));
        }
    }

    /// The piece playing now, for the test scripts.
    pub fn playing(&self) -> Option<Cue> {
        self.music.as_ref().and_then(|m| m.current())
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

    pub fn tick(&mut self, delta: f32) {
        if let Some(music) = &mut self.music {
            music.tick(self.score.theme());
        }
        self.ambience.tick(delta);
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
        Sound::CrossbowShot => "crossbow_shot",
        Sound::CrossbowWind => "crossbow_wind",
        Sound::SlingShot => "sling_shot",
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
        Sound::SpiderSkitter => "spider_skitter",
        Sound::BeetleClick => "beetle_click",
        Sound::GhoulSnarl => "ghoul_attack",
        Sound::ShadeMoan => "shade_moan",
        Sound::WraithShriek => "wraith_shriek",
        Sound::WardenStep => "warden_step",
        Sound::WardenWake => "warden_wake",
        Sound::MoldPuff => "mold_puff",
        Sound::RiteCast => "rite_cast",
        Sound::RiteFail => "rite_fail",
        Sound::BloodPrice => "blood_price",
        Sound::BlackFire => "black_fire",
        Sound::Ward => "ward",
        Sound::Unseal => "unseal",
        Sound::Coins => "coins",
        Sound::MetalDrop => "item_drop_metal",
        Sound::NotableFind => "notable_find",
        Sound::SwordShout => "curse_toll",
        Sound::Hooves => "hooves",
        Sound::DeerBark => "deer_bark",
        Sound::RabbitThump => "rabbit_thump",
        Sound::FoxYelp => "fox_yelp",
        Sound::BoarGrunt => "boar_grunt",
        Sound::BoarSqueal => "boar_squeal",
        Sound::Bell => "hand_bell",
        Sound::HoundHowl => "hound_howl",
        Sound::Keening => "keening",
        Sound::EmberHiss => "ember_hiss",
        Sound::WolfHowl => "wolf_howl",
        Sound::WolfSnarl => "wolf_snarl",
        Sound::BearRoar => "bear_roar",
        Sound::WingBeat => "wing_beat",
        Sound::DogGrowl => "dog_growl",
        Sound::DogBark => "dog_bark",
        Sound::DogWhine => "dog_whine",
        Sound::Whinny => "whinny",
        Sound::Bray => "bray",
        Sound::Bleat => "bleat",
    }
}

#[cfg(test)]
mod tests {
    use super::{Cue, Place, Score};

    /// Every sound recorded for the game is played somewhere, and every
    /// sound the game asks for was recorded.
    #[test]
    fn every_sound_is_heard() {
        // Each entry names its id, then its bus.
        let ids: Vec<String> = super::MANIFEST
            .split("\"id\": \"")
            .skip(1)
            .filter_map(|rest| {
                let id = rest.split('"').next()?;
                let bus = rest.split("\"bus\": \"").nth(1)?.split('"').next()?;
                (bus != "Music").then(|| id.to_string())
            })
            .collect();
        assert!(ids.len() > 80, "only {} sounds", ids.len());
        let code = [
            include_str!("audio.rs"),
            include_str!("game.rs"),
            include_str!("camp_ui.rs"),
            include_str!("trade_ui.rs"),
        ]
        .concat();
        for id in &ids {
            // A district's bed is played by the district's theme.
            if let Some(theme) = id.strip_prefix("amb_maze_") {
                let file = format!(
                    "{}/../../data/districts/{theme}.ron",
                    env!("CARGO_MANIFEST_DIR")
                );
                assert!(std::path::Path::new(&file).exists(), "{id} has no district");
                continue;
            }
            assert!(code.contains(&format!("\"{id}\"")), "{id} is never played");
        }
        // And every district theme has a bed.
        let dir = format!("{}/../../data/districts", env!("CARGO_MANIFEST_DIR"));
        for entry in std::fs::read_dir(dir).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().to_string();
            if let Some(theme) = name.strip_suffix(".ron") {
                let bed = format!("amb_maze_{theme}");
                assert!(ids.contains(&bed), "the {theme} district has no bed");
            }
        }
        let asked = code
            .split("play(\"")
            .chain(code.split("play_at(\""))
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .chain({
                let audio = include_str!("audio.rs");
                let mapping = &audio[audio.find("pub fn sound_id").unwrap()..];
                let mapping = &mapping[..mapping.find("#[cfg(test)]").unwrap()];
                mapping
                    .split("=> \"")
                    .skip(1)
                    .filter_map(|r| r.split('"').next())
                    .collect::<Vec<_>>()
            });
        for id in asked {
            if id.chars().all(|c| c.is_ascii_lowercase() || c == '_') && !id.is_empty() {
                assert!(
                    ids.iter().any(|known| known == id),
                    "{id} is played and was never recorded"
                );
            }
        }
    }

    #[test]
    fn music_follows_the_looter() {
        let mut score = Score::default();
        for (place, cue) in [
            (Place::Prologue, None),
            (Place::Menu, Some(Cue::Title)),
            (Place::Prologue, None),
            (Place::Menu, Some(Cue::Title)),
            (Place::Camp, Some(Cue::Riders)),
            (Place::Field, Some(Cue::Surface)),
            (Place::Crypt, Some(Cue::Crypt)),
            (Place::Field, Some(Cue::Surface)),
            (Place::Crypt, Some(Cue::Ashes)),
            (Place::Maze, None),
            (Place::Deep, None),
            (Place::Crypt, Some(Cue::Crypt)),
            (Place::Dead, None),
            (Place::Menu, Some(Cue::Title)),
        ] {
            assert!(score.enter(place));
            assert_eq!(score.theme(), cue);
            assert!(!score.enter(place));
            assert_eq!(score.theme(), cue);
        }
    }
}
