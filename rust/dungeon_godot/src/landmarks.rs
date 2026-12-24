//! Draws the stone circle and the ruined tower of the open country (core
//! `landmarks.rs`), from the sheets of `tools/art/landmarks.py`.
//!
//! Every piece stands on one tile and up to two tiles over it. The pieces
//! of the tower are cut to join, each made for its place in the plan.

use dungeon_core::landmarks::{tower_plan, Fixture, Landmark};
use dungeon_core::{GridPos, StructureKind, World};
use godot::classes::{CanvasItem, Texture2D};
use godot::prelude::*;

use crate::art::Art;
use crate::game::Game;
use crate::paint::TILE;

const FRAME: Vector2 = Vector2::new(64., 96.);
/// The soft earth, on the sheet of the stones.
const EARTH: i32 = 13;

/// A picture: its sheet, and the frame across and down.
type Look = (&'static str, (i32, i32));

/// What stands on a tile.
fn piece(world: &World, pos: GridPos) -> Option<Look> {
    let (place, x, y) = world.landmark_here().filter(|_| pos.level == 0)?;
    let cell = world.levels[0].cell(pos.x, pos.y)?;
    let kind = cell.structures.iter().find_map(|s| {
        let st = world.structure(*s);
        match st.kind {
            StructureKind::Landmark(piece) if !st.gone => Some(piece),
            _ => None,
        }
    })?;
    Some(match (place, kind) {
        (Landmark::Stones, Fixture::Stone(n) | Fixture::Odd(n)) => {
            ("surface/circle", (n as i32, 0))
        }
        (Landmark::Stones, _) => ("surface/circle", (12, 0)),
        (Landmark::Tower, _) => ("surface/tower", (pos.x - x, pos.y - y)),
    })
}

/// What lies on a tile under everything else there.
fn floor(world: &World, pos: GridPos) -> Option<Look> {
    let (place, x, y) = world.landmark_here().filter(|_| pos.level == 0)?;
    match place {
        Landmark::Stones => {
            (world.marked_foot() == Some(pos)).then_some(("surface/circle", (EARTH, 0)))
        }
        Landmark::Tower => {
            let rows = tower_plan();
            let (dx, dy) = (pos.x - x, pos.y - y);
            let (wide, high) = (rows[0].len() as i32, rows.len() as i32);
            let within = (0..wide).contains(&dx) && (0..high).contains(&dy);
            within.then_some(("surface/tower", (dx, dy + high)))
        }
    }
}

/// Whether a stone or a wall stands on a tile, or only the floor lies there.
pub(crate) fn on_the_minimap(world: &World, pos: GridPos) -> Option<bool> {
    let stands = piece(world, pos).map(|_| true);
    stands.or_else(|| floor(world, pos).map(|_| false))
}

fn corner(pos: GridPos) -> Vector2 {
    Vector2::new(pos.x as f32, pos.y as f32) * TILE
        + Vector2::new((TILE - FRAME.x) / 2., TILE - FRAME.y)
}

fn source((across, down): (i32, i32)) -> Rect2 {
    Rect2::new(Vector2::new(across as f32, down as f32) * FRAME, FRAME)
}

/// Every tile of the place in hand, the ones at the back first.
fn tiles(world: &World) -> impl Iterator<Item = GridPos> {
    let size = 24;
    let here = world.landmark_here().map(|(_, x, y)| (x, y));
    here.into_iter().flat_map(move |(x, y)| {
        (0..size * size).map(move |n| GridPos::new(0, x + n % size, y + n / size))
    })
}

/// The whole of it for the map: a texture, the tiles it covers and the
/// part of the texture.
pub(crate) fn on_the_map(
    world: &World,
    art: &Art,
) -> impl Iterator<Item = (Gd<Texture2D>, Rect2, Rect2)> {
    let mut all = Vec::new();
    for layer in [floor, piece] {
        for pos in tiles(world) {
            let Some((path, frame)) = layer(world, pos) else {
                continue;
            };
            if let Some(sheet) = art.sheet(path) {
                let on = Rect2::new(corner(pos) / TILE, FRAME / TILE);
                all.push((sheet, on, source(frame)));
            }
        }
    }
    all.into_iter()
}

impl Art {
    /// As much of a picture on a tile as falls within an area, in pixels.
    fn landmark(
        &self,
        c: &mut Gd<CanvasItem>,
        (path, frame): Look,
        pos: GridPos,
        within: Option<Rect2>,
        tint: Color,
    ) -> bool {
        let Some(sheet) = self.sheet(path) else {
            return false;
        };
        let whole = Rect2::new(corner(pos), FRAME);
        let part = within.map_or(Some(whole), |w| whole.intersect(w));
        if let Some(part) = part {
            let from = source(frame).position + part.position - whole.position;
            c.draw_texture_rect_region_ex(&sheet, part, Rect2::new(from, part.size))
                .modulate(tint)
                .done();
        }
        true
    }
}

impl Game {
    /// The flags of the tower, and the soft earth by one of the stones.
    pub(crate) fn landmark_ground(&self, c: &mut Gd<CanvasItem>, pos: GridPos) {
        if let Some(look) = floor(&self.world, pos) {
            self.art.landmark(c, look, pos, None, Color::WHITE);
        }
    }

    /// A stone, a piece of wall or the hearth, with its fire. False if
    /// there is no picture of it.
    pub(crate) fn landmark_piece(
        &self,
        c: &mut Gd<CanvasItem>,
        pos: GridPos,
        hovered: bool,
        beat: u32,
    ) -> bool {
        let Some(look) = piece(&self.world, pos) else {
            return false;
        };
        let tint = if hovered {
            Color::from_rgb(1.25, 1.2, 1.1)
        } else {
            Color::WHITE
        };
        let drawn = self.art.landmark(c, look, pos, None, tint);
        if self.world.guest_fire() == Some(pos) {
            let flame = (beat as i32 % 4, tower_plan().len() as i32 * 2);
            self.art
                .landmark(c, ("surface/tower", flame), pos, None, Color::WHITE);
        }
        drawn
    }

    /// The top of a wall in view hides the ground behind it, which the
    /// dark of the unseen would otherwise cut it off with.
    pub(crate) fn landmark_crowns(&self, c: &mut Gd<CanvasItem>) {
        for pos in tiles(&self.world) {
            let Some(look) = piece(&self.world, pos).filter(|_| self.world.is_visible(pos)) else {
                continue;
            };
            let light = self.world.sight().brightness(pos);
            let tone = 1. - (6 - light.min(6)) as f32 * 0.09;
            for (dx, dy) in [(-1, -2), (0, -2), (1, -2), (-1, -1), (0, -1), (1, -1)] {
                let over = pos.offset(dx, dy);
                if self.world.is_visible(over) {
                    continue;
                }
                let at = Vector2::new(over.x as f32, over.y as f32) * TILE;
                let cell = Rect2::new(at, Vector2::splat(TILE));
                let tint = Color::from_rgb(tone, tone, tone);
                self.art.landmark(c, look, pos, Some(cell), tint);
            }
        }
    }

    /// Whoever stands behind a stone or a wall is seen through it.
    pub(crate) fn landmark_over(&self, c: &mut Gd<CanvasItem>, tile: GridPos, over: Rect2) {
        for y in tile.y + 1..=tile.y + 2 {
            for x in tile.x - 1..=tile.x + 1 {
                let pos = GridPos::new(tile.level, x, y);
                if let Some(look) = piece(&self.world, pos) {
                    let tint = Color::from_rgba(1., 1., 1., 0.6);
                    self.art.landmark(c, look, pos, Some(over), tint);
                }
            }
        }
    }
}
