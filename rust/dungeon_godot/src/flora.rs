//! Drawing what grows low on the open country: crops in their furrows, the
//! bare earth of an animal path, fern, berries, reeds. What is where is
//! asked of `dungeon_core::flora`; the pictures come from
//! `tools/art/undergrowth.py`.

use dungeon_core::{ground::Crop, GridPos, World};
use godot::classes::CanvasItem;
use godot::prelude::*;

use crate::art::Art;
use crate::paint::TILE;

/// A dab of trodden earth. Each lies over the next.
const DAB: Vector2 = Vector2::new(48., 48.);

fn corner(x: i32, y: i32) -> Vector2 {
    Vector2::new(x as f32, y as f32) * TILE
}

impl Art {
    /// A part of a sheet with its corner at a place, as much of it as lies
    /// within a part of the canvas.
    pub(crate) fn part_of(
        &self,
        c: &mut Gd<CanvasItem>,
        path: &str,
        source: Rect2,
        corner: Vector2,
        within: Rect2,
        tint: Color,
    ) {
        let Some(sheet) = self.sheet(path) else {
            return;
        };
        let whole = Rect2::new(corner, source.size);
        let Some(part) = whole.intersect(within) else {
            return;
        };
        let from = source.position + part.position - whole.position;
        c.draw_texture_rect_region_ex(&sheet, part, Rect2::new(from, part.size))
            .modulate(tint)
            .done();
    }

    /// The print of an animal on a tile, fainter as it gets old.
    pub(crate) fn print(&self, c: &mut Gd<CanvasItem>, world: &World, pos: GridPos) {
        let Some(print) = world.print_at(pos) else {
            return;
        };
        let Some(col) = print.kind.way().and_then(|w| w.print) else {
            return;
        };
        let old = world.turn().saturating_sub(u64::from(print.turn)) as f32;
        let tile = Vector2::splat(TILE);
        let source = Rect2::new(
            Vector2::new(f32::from(col), f32::from(print.dir)) * TILE,
            tile,
        );
        let at = corner(pos.x, pos.y);
        let tint = Color::from_rgba(1., 1., 1., (1. - old / 11_000.).clamp(0.3, 1.));
        self.part_of(c, "surface/tracks", source, at, Rect2::new(at, tile), tint);
    }

    /// All that lies low within a part of the ground, in tiles.
    pub(crate) fn low_growth(&self, c: &mut Gd<CanvasItem>, world: &World, area: Rect2i) {
        let within = Rect2::new(
            area.position.to_vector2() * TILE,
            area.size.to_vector2() * TILE,
        );
        let tile = Vector2::splat(TILE);
        for y in area.position.y - 2..=area.end().y {
            for x in area.position.x - 2..=area.end().x {
                let trodden = |x, y| world.on_game_trail(GridPos::new(0, x, y));
                if !trodden(x, y) {
                    continue;
                }
                // One dab on the tile and one halfway to each neighbour, so
                // that the path runs on instead of going in stepping stones.
                let (east, south) = (trodden(x + 1, y), trodden(x, y + 1));
                let dabs = [
                    (0, 0, true),
                    (1, 0, east),
                    (0, 1, south),
                    (1, 1, !east && !south && trodden(x + 1, y + 1)),
                    (-1, 1, !south && !trodden(x - 1, y) && trodden(x - 1, y + 1)),
                ];
                for (dx, dy, there) in dabs {
                    if !there {
                        continue;
                    }
                    let look = (x * 7 + y * 13 + dx + dy * 2).rem_euclid(4) as f32;
                    let source = Rect2::new(Vector2::new(look * DAB.x, 0.), DAB);
                    let half = Vector2::new(dx as f32, dy as f32) * tile / 2.;
                    let at = corner(x, y) + half - (DAB - tile) / 2.;
                    self.part_of(c, "surface/trail", source, at, within, Color::WHITE);
                }
            }
        }
        for y in area.position.y..area.end().y {
            for x in area.position.x..area.end().x {
                let pos = GridPos::new(0, x, y);
                // No rhythm to it, or a wide field shows its tiles.
                let mix =
                    (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
                let look = (mix.wrapping_mul(0xC2B2_AE3D) >> 30) as f32;
                let (sheet, col, row) = if let Some(crop) = world.crop_on(pos) {
                    let row = match crop {
                        Crop::Wheat => 0,
                        Crop::Green => 1,
                        Crop::Cabbage => 2,
                        Crop::Onion => 3,
                        Crop::Turnip => 4,
                        Crop::Stubble => 5,
                    };
                    ("village/crops", look, row as f32)
                } else if let Some((what, look)) = world.undergrowth(pos) {
                    ("surface/undergrowth", look as f32, what as i32 as f32)
                } else {
                    continue;
                };
                let source = Rect2::new(Vector2::new(col, row) * TILE, tile);
                self.part_of(c, sheet, source, corner(x, y), within, Color::WHITE);
            }
        }
    }
}
