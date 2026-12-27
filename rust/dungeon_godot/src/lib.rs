//! Godot 4 front end for Dungeon Blade.
//!
//! All rules live in the `dungeon_core` crate. This crate only shows the
//! world and turns input into calls on it.

use godot::prelude::*;

mod airs;
mod approach;
mod art;
mod audio;
mod beasts;
mod camp_ground;
mod camp_life;
mod camp_ui;
mod cart_ui;
mod chunk;
mod codex_ui;
mod context_ui;
mod craft_ui;
mod creation_ui;
mod crypt;
mod dialogue_ui;
mod dog;
mod engines;
mod feedback;
mod figure;
mod flora;
mod front;
mod game;
mod graves;
mod grimoire;
mod homes;
mod hud_ui;
mod inventory_ui;
mod landmarks;
mod leads_ui;
mod lighting;
mod magic;
mod map_ui;
mod melee_ui;
mod menu_ui;
mod midi;
mod mist;
mod options_ui;
mod pages;
mod paint;
mod qa;
mod region_ui;
mod settings;
mod settlement;
mod shadows;
mod sky;
mod status_ui;
mod stonework;
mod trade_ui;
mod village;

mod wardrobe;
mod zoom;

/// The version shown on the menu: the workspace's, without a patch
/// number of nought ("0.8", "0.8.1").
pub fn version() -> &'static str {
    let full = env!("CARGO_PKG_VERSION");
    full.strip_suffix(".0").unwrap_or(full)
}

fn version_label() -> String {
    let version = version();
    match option_env!("DUNGEON_REVISION") {
        Some(hash) => format!("Version {version}  ·  {hash}"),
        None => format!("Version {version}"),
    }
}

#[cfg(test)]
mod version_tests {
    #[test]
    fn the_menu_shows_the_release() {
        let version = super::version();
        assert_eq!(version, "0.83");
        let label = super::version_label();
        if let Some(hash) = option_env!("DUNGEON_REVISION") {
            assert!(hash.len() >= 8 && hash.bytes().all(|c| c.is_ascii_hexdigit()));
            assert_eq!(label, format!("Version {version}  ·  {hash}"));
        } else {
            assert_eq!(label, format!("Version {version}"));
        }
    }
}

struct DungeonBlade;

#[gdextension]
unsafe impl ExtensionLibrary for DungeonBlade {}
