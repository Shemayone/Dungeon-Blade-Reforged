//! Map levels made of cells. Each cell has a ground tile plus the
//! structures and items lying on it (bottom to top).

use crate::entity::{ItemId, StructureId};
use crate::tile::Tile;

pub const MAP_WIDTH: i32 = 100;
pub const MAP_HEIGHT: i32 = 100;

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Cell {
    pub tile: Tile,
    pub structures: Vec<StructureId>,
    pub items: Vec<ItemId>,
}

impl Cell {
    pub fn has_entities(&self) -> bool {
        !self.structures.is_empty() || !self.items.is_empty()
    }
}

#[derive(PartialEq, Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Level {
    pub width: i32,
    pub height: i32,
    pub(crate) cells: Vec<Cell>,
    /// Cells the looter has seen at some time, drawn from memory when out
    /// of sight.
    seen: Vec<bool>,
    /// Which mound or district each cell belongs to; 0 for none. Alarm,
    /// rumours and the map address a place by this number.
    zone: Vec<u16>,
}

impl Level {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            cells: vec![Cell::default(); (width * height) as usize],
            seen: vec![false; (width * height) as usize],
            zone: vec![0; (width * height) as usize],
        }
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }

    pub(crate) fn index(&self, x: i32, y: i32) -> Option<usize> {
        self.in_bounds(x, y).then(|| (y * self.width + x) as usize)
    }

    pub fn cell(&self, x: i32, y: i32) -> Option<&Cell> {
        self.index(x, y).map(|i| &self.cells[i])
    }

    pub fn cell_mut(&mut self, x: i32, y: i32) -> Option<&mut Cell> {
        self.index(x, y).map(|i| &mut self.cells[i])
    }

    /// Marks a cell, by its index in row order, as seen.
    pub(crate) fn remember(&mut self, index: usize) {
        self.seen[index] = true;
    }

    /// Marks a cell as known without its having been seen.
    pub(crate) fn remember_at(&mut self, x: i32, y: i32) {
        if let Some(i) = self.index(x, y) {
            self.seen[i] = true;
        }
    }

    pub fn is_remembered(&self, x: i32, y: i32) -> bool {
        self.index(x, y).is_some_and(|i| self.seen[i])
    }

    pub fn zone(&self, x: i32, y: i32) -> u16 {
        self.index(x, y).map_or(0, |i| self.zone[i])
    }

    pub fn set_zone(&mut self, x: i32, y: i32, zone: u16) {
        if let Some(i) = self.index(x, y) {
            self.zone[i] = zone;
        }
    }

    pub fn tile(&self, x: i32, y: i32) -> Tile {
        self.cell(x, y).map(|c| c.tile).unwrap_or_default()
    }

    /// Sets a tile; writes outside the map are ignored, like the generator
    /// in the original relied on.
    pub fn set_tile(&mut self, x: i32, y: i32, tile: Tile) {
        if let Some(c) = self.cell_mut(x, y) {
            c.tile = tile;
        }
    }
}
