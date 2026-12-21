//! Godot 4 front end for Dungeon Blade.
//!
//! All rules live in the `dungeon_core` crate. This crate only shows the
//! world and turns input into calls on it.

use godot::prelude::*;

mod art;
mod audio;
mod camp_ui;
mod chunk;
mod codex_ui;
mod creation_ui;
mod crypt;
mod dialogue_ui;
mod feedback;
mod front;
mod game;
mod hud_ui;
mod inventory_ui;
mod lighting;
mod magic;
mod map_ui;
mod menu_ui;
mod midi;
mod options_ui;
mod paint;
mod qa;
mod region_ui;
mod settings;
mod settlement;
mod shadows;
mod trade_ui;

/// The version shown on the menu: the workspace's, without a patch
/// number of nought ("0.8", "0.8.1").
pub fn version() -> &'static str {
    let full = env!("CARGO_PKG_VERSION");
    full.strip_suffix(".0").unwrap_or(full)
}

#[cfg(test)]
mod version_tests {
    #[test]
    fn the_menu_shows_the_release() {
        assert_eq!(super::version(), "0.8");
    }
}

struct DungeonBlade;

#[gdextension]
unsafe impl ExtensionLibrary for DungeonBlade {}
