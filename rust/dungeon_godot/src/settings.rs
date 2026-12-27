//! What the player sets for themselves, kept in `user://settings.cfg`:
//! the keys, the size of the text, the colours, the window, the volume
//! of each kind of sound, whether hints are shown and the art style.
//!
//! Keys are rebound by translation. The game reads its default keys, and
//! a key the player chose for an action is turned into that action's
//! default before the game sees it. A default key given to another
//! action swaps with it, so that every action always has a key.

use godot::classes::{display_server::WindowMode, AudioServer, ConfigFile, DisplayServer};
use godot::global::Key;
use godot::obj::EngineEnum;
use godot::prelude::*;

/// Every action that can be bound: its name as the options screen shows
/// it, and the key the game reads for it.
pub(crate) const BINDINGS: [(&str, Key); 38] = [
    ("Step north", Key::UP),
    ("Step south", Key::DOWN),
    ("Step west", Key::LEFT),
    ("Step east", Key::RIGHT),
    ("Step north-west", Key::HOME),
    ("Step north-east", Key::PAGEUP),
    ("Step south-west", Key::END),
    ("Step south-east", Key::PAGEDOWN),
    ("Wait a turn", Key::PERIOD),
    ("Sneak", Key::S),
    ("Run", Key::J),
    ("Pace", Key::V),
    ("Choose a target", Key::TAB),
    ("Strike or shoot", Key::F),
    ("Heavy blow", Key::H),
    ("Guard", Key::G),
    ("Yield", Key::Y),
    ("Push a roll", Key::P),
    ("Treat a wound", Key::T),
    ("Use what is in reach", Key::X),
    ("Pick up", Key::COMMA),
    ("Light or put out", Key::L),
    ("Chalk a mark", Key::K),
    ("Search", Key::E),
    ("Listen", Key::Q),
    ("Rest", Key::R),
    ("Orders", Key::O),
    ("Rites and scrolls", Key::Z),
    ("Gather, brew and make", Key::B),
    ("Journal", Key::U),
    ("Character sheet", Key::C),
    ("Your condition", Key::A),
    ("Pack", Key::I),
    ("Speak to the Whisperer", Key::D),
    ("Review guide lessons", Key::F4),
    ("Dig with a shovel", Key::W),
    ("Mount, get down or whistle", Key::N),
    ("Open the map", Key::M),
];

/// Keys that cannot be given to an action: they leave screens, open the
/// menu and the encyclopedia, and answer questions.
pub(crate) fn reserved(key: Key) -> bool {
    matches!(
        key,
        Key::ESCAPE
            | Key::F10
            | Key::F1
            | Key::F2
            | Key::ENTER
            | Key::KP_ENTER
            | Key::BACKSPACE
            | Key::DELETE
            | Key::KEY_1
            | Key::KEY_2
            | Key::SHIFT
            | Key::CTRL
            | Key::ALT
            | Key::META
    ) || (Key::KEY_3.ord()..=Key::KEY_9.ord()).contains(&key.ord())
        || (Key::KP_0.ord()..=Key::KP_9.ord()).contains(&key.ord())
}

/// The three sizes of the log's and the labels' text.
pub(crate) const TEXT_SIZES: [(&str, i32); 3] = [("Small", 16), ("Usual", 18), ("Large", 22)];

/// How the game is shown: a window at one of three sizes, or the whole
/// screen. The game is laid out at 1280 by 720 and scaled to fit.
pub(crate) const DISPLAYS: [(&str, f32); 4] = [
    ("Window 100%", 1.0),
    ("Window 125%", 1.25),
    ("Window 150%", 1.5),
    ("Full screen", 0.0),
];

/// The kinds of sound with a volume each, and the buses each one sets.
pub(crate) const VOLUMES: [(&str, &[&str]); 4] = [
    ("Master volume", &["Master"]),
    ("Music", &["Music"]),
    ("Effects", &["SFX", "Voices", "Magic", "UI"]),
    ("Ambience", &["Ambience"]),
];

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Settings {
    /// The key for each of `BINDINGS`, in order.
    pub keys: Vec<Key>,
    /// Index into `TEXT_SIZES`.
    pub text: usize,
    pub contrast: bool,
    /// Index into `DISPLAYS`.
    pub display: usize,
    /// 0 to 10 for each of `VOLUMES`.
    pub volume: [u8; 4],
    pub hints: bool,
    /// The figures and the title as they were before the new ones.
    pub old_art: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            keys: BINDINGS.iter().map(|(_, k)| *k).collect(),
            text: 1,
            contrast: false,
            display: 0,
            volume: [10; 4],
            hints: true,
            old_art: false,
        }
    }
}

const FILE: &str = "user://settings.cfg";

impl Settings {
    /// What was saved, or the defaults where nothing was.
    pub(crate) fn load() -> Self {
        let mut s = Self::default();
        // Keep Godot's launch mode (fullscreen in exports) until a player
        // has saved a choice, including an explicit Window 100%.
        if DisplayServer::singleton().window_get_mode() == WindowMode::FULLSCREEN {
            s.display = DISPLAYS.len() - 1;
        }
        let mut cfg = ConfigFile::new_gd();
        if cfg.load(FILE) != godot::global::Error::OK {
            return s;
        }
        let int = |cfg: &Gd<ConfigFile>, section: &str, key: &str, or: i64| -> i64 {
            cfg.get_value_ex(section, key)
                .default(&or.to_variant())
                .done()
                .try_to::<i64>()
                .unwrap_or(or)
        };
        s.restore_keys(|name| {
            let code = int(&cfg, "keys", name, -1);
            Key::try_from_ord(i32::try_from(code).ok()?).filter(|k| k.ord() > 0)
        });
        s.text = (int(&cfg, "show", "text", 1) as usize).min(TEXT_SIZES.len() - 1);
        s.contrast = int(&cfg, "show", "contrast", 0) != 0;
        s.display =
            (int(&cfg, "show", "display", s.display as i64) as usize).min(DISPLAYS.len() - 1);
        s.hints = int(&cfg, "show", "hints", 1) != 0;
        s.old_art = int(&cfg, "show", "old_art", 0) != 0;
        for (i, (name, _)) in VOLUMES.iter().enumerate() {
            s.volume[i] = int(&cfg, "sound", name, 10).clamp(0, 10) as u8;
        }
        s
    }

    // Applying saved keys as swaps gives a new command the displaced
    // key when a player already uses its default (e.g. W for north).
    fn restore_keys(&mut self, saved: impl Fn(&str) -> Option<Key>) {
        let mut seen = Vec::new();
        for (i, (name, _)) in BINDINGS.iter().enumerate() {
            if let Some(key) = saved(name).filter(|k| !reserved(*k)) {
                if seen.contains(&key) {
                    self.keys = Self::default().keys;
                    return;
                }
                seen.push(key);
                self.bind(i, key);
            }
        }
    }

    pub(crate) fn save(&self) {
        let mut cfg = ConfigFile::new_gd();
        for (i, (name, _)) in BINDINGS.iter().enumerate() {
            cfg.set_value("keys", *name, &(self.keys[i].ord() as i64).to_variant());
        }
        cfg.set_value("show", "text", &(self.text as i64).to_variant());
        cfg.set_value("show", "contrast", &(self.contrast as i64).to_variant());
        cfg.set_value("show", "display", &(self.display as i64).to_variant());
        cfg.set_value("show", "hints", &(self.hints as i64).to_variant());
        cfg.set_value("show", "old_art", &(self.old_art as i64).to_variant());
        for (i, (name, _)) in VOLUMES.iter().enumerate() {
            cfg.set_value("sound", *name, &(self.volume[i] as i64).to_variant());
        }
        if cfg.save(FILE) != godot::global::Error::OK {
            godot_warn!("the settings could not be saved to {FILE}");
        }
    }

    /// Gives action `n` the key; an action that had it takes the old one.
    /// False for a key that cannot be bound.
    pub(crate) fn bind(&mut self, n: usize, key: Key) -> bool {
        if reserved(key) || n >= self.keys.len() {
            return false;
        }
        let old = self.keys[n];
        if let Some(other) = self.keys.iter().position(|k| *k == key) {
            self.keys[other] = old;
        }
        self.keys[n] = key;
        true
    }

    /// Puts action `n` back on its own key, swapping as `bind` does.
    pub(crate) fn unbind(&mut self, n: usize) {
        if let Some((_, default)) = BINDINGS.get(n) {
            self.bind(n, *default);
        }
    }

    /// The key the game reads for the key pressed: the default of the
    /// action it is bound to; itself if no action is bound to it and it
    /// is no action's default; `None` if it is an action's default that
    /// was moved away (that key now does nothing in play).
    pub(crate) fn translate(&self, key: Key) -> Option<Key> {
        if let Some(n) = self.keys.iter().position(|k| *k == key) {
            return Some(BINDINGS[n].1);
        }
        if BINDINGS.iter().any(|(_, d)| *d == key) {
            return None;
        }
        Some(key)
    }

    /// The size of the log's and the labels' text.
    pub(crate) fn font_size(&self) -> i32 {
        TEXT_SIZES[self.text].1
    }

    /// Sets the window and the volumes as they are chosen.
    pub(crate) fn apply(&self, base_db: &[(String, f32)]) {
        let mut display = DisplayServer::singleton();
        let (_, scale) = DISPLAYS[self.display];
        if scale == 0.0 {
            display.window_set_mode(WindowMode::FULLSCREEN);
        } else if display.get_name() != "headless" {
            display.window_set_mode(WindowMode::WINDOWED);
            let size = Vector2i::new((1280.0 * scale) as i32, (720.0 * scale) as i32);
            display.window_set_size(size);
            let screen = display.screen_get_size();
            display.window_set_position((screen - size) / 2);
        }
        let mut audio = AudioServer::singleton();
        for (i, (_, buses)) in VOLUMES.iter().enumerate() {
            for bus in *buses {
                let index = audio.get_bus_index(*bus);
                if index < 0 {
                    continue;
                }
                let base = base_db
                    .iter()
                    .find(|(b, _)| b == bus)
                    .map_or(0.0, |(_, db)| *db);
                let v = self.volume[i];
                audio.set_bus_mute(index, v == 0);
                if v > 0 {
                    let db = 20.0 * (v as f32 / 10.0).log10();
                    audio.set_bus_volume_db(index, base + db);
                }
            }
        }
    }

    /// Each bus's volume as the layout sets it, for `apply` to add to.
    pub(crate) fn base_volumes() -> Vec<(String, f32)> {
        let audio = AudioServer::singleton();
        (0..audio.get_bus_count())
            .map(|i| {
                (
                    audio.get_bus_name(i).to_string(),
                    audio.get_bus_volume_db(i),
                )
            })
            .collect()
    }
}

/// A key's name as the options screen shows it.
pub(crate) fn key_name(key: Key) -> String {
    godot::classes::Os::singleton()
        .get_keycode_string(key)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bound_key_swaps_with_the_action_that_had_it() {
        let mut s = Settings::default();
        let sneak = BINDINGS.iter().position(|(n, _)| *n == "Sneak").unwrap();
        let south = BINDINGS
            .iter()
            .position(|(n, _)| *n == "Step south")
            .unwrap();
        assert!(s.bind(south, Key::S));
        assert_eq!(s.keys[south], Key::S);
        assert_eq!(s.keys[sneak], Key::DOWN, "sneak takes the old key");
        // S now steps south; Down sneaks.
        assert_eq!(s.translate(Key::S), Some(Key::DOWN));
        assert_eq!(s.translate(Key::DOWN), Some(Key::S));
        assert_eq!(s.translate(Key::F6), Some(Key::F6), "unbound keys pass");
        s.unbind(south);
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn a_moved_default_does_nothing_and_reserved_keys_stay_put() {
        let mut s = Settings::default();
        let north = BINDINGS
            .iter()
            .position(|(n, _)| *n == "Step north")
            .unwrap();
        assert!(s.bind(north, Key::F6));
        assert_eq!(s.translate(Key::F6), Some(Key::UP));
        assert_eq!(s.translate(Key::UP), None);
        assert!(!s.bind(north, Key::ESCAPE));
        assert!(!s.bind(north, Key::KEY_1));
        assert!(!s.bind(north, Key::KP_8));
        assert_eq!(s.keys[north], Key::F6);
    }

    #[test]
    fn new_shovel_and_map_bindings_preserve_saved_movement_keys() {
        let mut s = Settings::default();
        s.restore_keys(|name| match name {
            "Step north" => Some(Key::W),
            "Step east" => Some(Key::M),
            "Step south" => Some(Key::S),
            "Sneak" => Some(Key::DOWN),
            _ => None,
        });
        assert_eq!(s.translate(Key::W), Some(Key::UP));
        assert_eq!(s.translate(Key::UP), Some(Key::W));
        assert_eq!(s.translate(Key::M), Some(Key::RIGHT));
        assert_eq!(s.translate(Key::RIGHT), Some(Key::M));
        assert_eq!(s.translate(Key::S), Some(Key::DOWN));
        assert_eq!(s.translate(Key::DOWN), Some(Key::S));
    }

    #[test]
    fn every_action_starts_on_a_key_of_its_own() {
        let s = Settings::default();
        let mut keys: Vec<i32> = s.keys.iter().map(|k| k.ord()).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), BINDINGS.len());
        assert!(s.keys.iter().all(|k| !reserved(*k)));
    }
}
