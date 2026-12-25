//! Drawing what grows low on the open country: crops in their furrows, the
//! bare earth of an animal path, fern, berries, reeds. What is where is
//! asked of `dungeon_core::flora`; the pictures come from
//! `tools/art/undergrowth.py`.

use dungeon_core::{ground::Crop, Cover, GridPos, Level, Tile, World};
use godot::classes::CanvasItem;
use godot::prelude::*;

use crate::art::Art;
use crate::paint::TILE;

/// A frame of `surface/worn.png` lies over two tiles each way.
const WORN: i32 = 2;

/// The rows of `surface/worn.png`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Worn {
    Rock,
    HighRock,
    Road,
    Turf,
    Litter,
    Peat,
    Mire,
    Plough,
    Water,
}

impl Worn {
    /// Of a hundred squares, how many have one of its pictures.
    fn share(self) -> u32 {
        match self {
            Worn::Rock | Worn::HighRock | Worn::Road => 58,
            Worn::Turf => 13,
            Worn::Litter | Worn::Mire | Worn::Water => 22,
            Worn::Peat => 26,
            Worn::Plough => 11,
        }
    }
}

/// Which of the twelve frames of a row lies on the square of tiles that this
/// one belongs to, if any does.
pub(crate) fn worn_look(row: Worn, x: i32, y: i32) -> Option<i32> {
    let (u, v) = (x.div_euclid(WORN) as u32, y.div_euclid(WORN) as u32);
    let mut n = u.wrapping_mul(0x9E37_79B1) ^ v.wrapping_mul(0x85EB_CA77);
    n = (n ^ (n >> 15)).wrapping_mul(0xC2B2_AE3D);
    n ^= n >> 13;
    (n % 100 < row.share()).then_some((n / 100 % 12) as i32)
}

/// The tiles of the square that this one belongs to.
pub(crate) fn worn_square(x: i32, y: i32) -> [(i32, i32); 4] {
    let (u, v) = (x - x.rem_euclid(WORN), y - y.rem_euclid(WORN));
    [(u, v), (u + 1, v), (u, v + 1), (u + 1, v + 1)]
}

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

    /// A tile's share of what the weather has left on rock or road. The
    /// corner is that of the tile, or of the top of the rock on it.
    pub(crate) fn worn(
        &self,
        c: &mut Gd<CanvasItem>,
        row: Worn,
        (x, y): (i32, i32),
        corner: Vector2,
        within: Rect2,
        tint: Color,
    ) {
        let Some(look) = worn_look(row, x, y) else {
            return;
        };
        let (col, line) = (
            look * WORN + x.rem_euclid(WORN),
            row as i32 * WORN + y.rem_euclid(WORN),
        );
        let source = Rect2::new(
            Vector2::new(col as f32, line as f32) * TILE,
            Vector2::splat(TILE),
        );
        self.part_of(c, "surface/worn", source, corner, within, tint);
    }

    /// Rounds off the corners where one kind of ground gives way to
    /// another. What reaches over from the next chunk is drawn here too.
    pub(crate) fn round_corners(
        &self,
        c: &mut Gd<CanvasItem>,
        level: &Level,
        area: Rect2i,
        within: Rect2,
        road: bool,
    ) {
        /// A tile, and as much all round as the ragged edges take up.
        const FRAME: Vector2 = Vector2::new(48., 48.);
        for y in area.position.y - 1..=area.end().y {
            for x in area.position.x - 1..=area.end().x {
                if !level.in_bounds(x, y) {
                    continue;
                }
                let look = x.rem_euclid(4) + 4 * y.rem_euclid(4);
                for row in crate::art::ground_corners(level, x, y) {
                    if !road && row >= crate::art::ROAD_CORNERS {
                        continue;
                    }
                    let source = Vector2::new(look as f32, row as f32) * FRAME;
                    let at = corner(x, y) - (FRAME - Vector2::splat(TILE)) / 2.;
                    self.part_of(
                        c,
                        "surface/ground_corners",
                        Rect2::new(source, FRAME),
                        at,
                        within,
                        Color::WHITE,
                    );
                }
            }
        }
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
                    // People wear the ground barer than deer do.
                    let coats = 1 + i32::from(world.on_a_lane(GridPos::new(0, x, y)));
                    for _ in 0..coats {
                        self.part_of(c, "surface/trail", source, at, within, Color::WHITE);
                    }
                }
            }
        }
        let level = world.current_level();
        let road = |x, y| level.in_bounds(x, y) && level.tile(x, y) == Tile::Path;
        // Open ground of one kind, with nothing on it.
        let floor = |x, y| {
            let p = GridPos::new(0, x, y);
            let cell = level.cell(x, y).filter(|c| c.structures.is_empty())?;
            let row = match (cell.tile, cell.tile.cover()) {
                (Tile::Grass { .. }, None | Some(Cover::HighTurf)) => Worn::Turf,
                (_, Some(Cover::Bracken)) => Worn::Litter,
                (_, Some(Cover::Peat)) => Worn::Peat,
                // Only among the corn, or it would lie on somebody's greens.
                (_, Some(Cover::Plough)) => match world.crop_on(p)? {
                    Crop::Wheat | Crop::Stubble => Worn::Plough,
                    _ => return None,
                },
                (Tile::Bog { .. }, _) => Worn::Mire,
                (Tile::Water { .. }, _) => Worn::Water,
                _ => return None,
            };
            let wild =
                world.on_open_land(p) && world.village_tile(p).is_none() && !world.on_game_trail(p);
            wild.then_some(row)
        };
        // The corn is drawn first, and these stand in it.
        let mut in_the_corn = Vec::new();
        for y in area.position.y..area.end().y {
            for x in area.position.x..area.end().x {
                let square = worn_square(x, y);
                let row = if square.iter().all(|&(x, y)| road(x, y)) {
                    Some(Worn::Road)
                } else {
                    floor(x, y).filter(|row| {
                        worn_look(*row, x, y).is_some()
                            && square.iter().all(|&(x, y)| floor(x, y) == Some(*row))
                    })
                };
                match row {
                    Some(Worn::Plough) => in_the_corn.push((x, y)),
                    Some(row) => self.worn(c, row, (x, y), corner(x, y), within, Color::WHITE),
                    None => {}
                }
            }
        }
        // The logs over the marsh go on to more of them, and to the path at
        // the end.
        let ways = |x, y| {
            let p = GridPos::new(0, x, y);
            world.on_the_logs(p) || world.on_game_trail(p)
        };
        for y in area.position.y - 1..=area.end().y {
            for x in area.position.x - 1..=area.end().x {
                if !world.on_the_logs(GridPos::new(0, x, y)) {
                    continue;
                }
                let sides = [(0, -1), (1, 0), (0, 1), (-1, 0)];
                let mask = (0..4)
                    .filter(|&i| ways(x + sides[i].0, y + sides[i].1))
                    .fold(0, |m, i| m | 1 << i);
                let look = (x * 5 + y * 11 + x * y).rem_euclid(4);
                let source = Rect2::new(Vector2::new(mask as f32, look as f32) * DAB, DAB);
                let at = corner(x, y) - (DAB - tile) / 2.;
                self.part_of(c, "surface/boards", source, at, within, Color::WHITE);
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
        for (x, y) in in_the_corn {
            let at = corner(x, y);
            self.worn(c, Worn::Plough, (x, y), at, within, Color::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_of_worn_ground_is_one_picture() {
        for row in [
            Worn::Rock,
            Worn::Road,
            Worn::Turf,
            Worn::Litter,
            Worn::Peat,
            Worn::Mire,
            Worn::Plough,
            Worn::Water,
        ] {
            let mut worn = 0;
            for (x, y) in (0..1600).map(|n| (n % 40 - 20, n / 40 - 20)) {
                let square = worn_square(x, y);
                assert!(square.contains(&(x, y)));
                for (u, v) in square {
                    assert_eq!(worn_look(row, u, v), worn_look(row, x, y));
                    assert_eq!(worn_square(u, v), square);
                }
                worn += i32::from(worn_look(row, x, y).is_some());
            }
            let share = row.share() as i32 * 16;
            assert!(
                (share / 2..share * 2).contains(&worn),
                "{row:?}: {worn} of 1600"
            );
        }
    }
}
