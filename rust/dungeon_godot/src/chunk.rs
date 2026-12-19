//! The ground, drawn a square of tiles at a time and kept.
//!
//! A level is cut into chunks of 24 by 24 tiles. Each is a node that
//! draws the remembered ground of its square once; the engine keeps
//! what it drew until the game says a tile in it has changed or been
//! seen for the first time. Everything that moves, and the dark, is
//! drawn over it every frame by the game itself.

use godot::classes::{CanvasItem, INode2D, Node2D};
use godot::prelude::*;

use crate::game::Game;

/// Tiles along the side of a chunk.
pub(crate) const SIDE: i32 = 24;

#[derive(GodotClass)]
#[class(base=Node2D)]
pub struct Chunk {
    base: Base<Node2D>,
    pub(crate) game: Option<Gd<Game>>,
    pub(crate) level: usize,
    /// The chunk's place in the grid of chunks.
    pub(crate) at: (i32, i32),
}

#[godot_api]
impl INode2D for Chunk {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            base,
            game: None,
            level: 0,
            at: (0, 0),
        }
    }

    fn draw(&mut self) {
        let Some(game) = self.game.clone() else {
            return;
        };
        let mut canvas = self.to_gd().upcast::<CanvasItem>();
        game.bind()
            .draw_ground(&mut canvas, self.level, self.at.0, self.at.1);
    }
}
