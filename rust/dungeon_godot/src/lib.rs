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
mod front;
mod game;
mod hud_ui;
mod inventory_ui;
mod map_ui;
mod menu_ui;
mod midi;
mod options_ui;
mod paint;
mod qa;
mod region_ui;
mod settings;
mod settlement;
mod trade_ui;

struct DungeonBlade;

#[gdextension]
unsafe impl ExtensionLibrary for DungeonBlade {}
