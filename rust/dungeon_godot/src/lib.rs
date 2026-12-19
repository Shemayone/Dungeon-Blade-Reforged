//! Godot 4 front end for Dungeon Blade.
//!
//! All rules live in the `dungeon_core` crate. This crate only shows the
//! world and turns input into calls on it.

use godot::prelude::*;

mod art;
mod audio;
mod camp_ui;
mod creation_ui;
mod game;
mod inventory_ui;
mod menu_ui;
mod paint;

struct DungeonBlade;

#[gdextension]
unsafe impl ExtensionLibrary for DungeonBlade {}
