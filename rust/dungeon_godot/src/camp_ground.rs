//! The ground of the camp: the moor it was pitched on, the earth its people
//! have walked bare, and all that lies about on both.
use dungeon_core::{camp_land, GridPos, Prop, Tile, World};
use godot::{classes::CanvasItem, prelude::*};

use crate::art::{ground_source, Art};
use crate::paint::TILE;

/// Frames of `camp/clutter.png` and of `camp/life.png`, in their order.
const CLUTTER: [Prop; 14] = [
    Prop::Stump,
    Prop::Logs,
    Prop::Wheel,
    Prop::Bucket,
    Prop::Planks,
    Prop::Boulder,
    Prop::Barrow,
    Prop::Spades,
    Prop::Heap,
    Prop::Ashes,
    Prop::Thorn,
    Prop::Bundle,
    Prop::Poles,
    Prop::Grindstone,
];

/// What lies underfoot: a frame of `camp/ground.png`.
#[derive(Clone, Copy)]
enum Litter {
    Puddle,
    Pool,
    Prints = 4,
    Tuft,
    Stones,
    Chips,
    Straw,
    Mud,
    Grass,
    Sticks,
}

const BANK: Vector2 = Vector2::new(256., 128.);

fn corner(x: i32, y: i32) -> Vector2 {
    Vector2::new(x as f32, y as f32) * TILE
}

/// A roll for a tile that is always the same.
fn lot(x: i32, y: i32, salt: u32) -> u32 {
    let n = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    let n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n ^ (n >> 13)
}

/// Whether a tile of the camp is trodden earth.
fn bare(world: &World, x: i32, y: i32) -> bool {
    let Some(level) = world.camp().level else {
        return false;
    };
    let letter = world.camp_tile(GridPos::new(level, x, y));
    letter == Some(',')
        || letter.is_some_and(|ch| "*!%~u:X".contains(ch))
            && world.levels[level].tile(x, y) != Tile::Path
}

/// What lies on a tile, if anything.
fn litter(world: &World, x: i32, y: i32) -> Option<Litter> {
    let level = world.camp().level?;
    let letter = |x: i32, y: i32| world.camp_tile(GridPos::new(level, x, y)).unwrap_or(' ');
    let ch = letter(x, y);
    let near = |of: &str| (-1..=1).any(|dy| (-1..=1).any(|dx| of.contains(letter(x + dx, y + dy))));
    let n = lot(x, y, 1) % 1000;
    match ch {
        '.' | ',' if near("YiQ") && n < 520 => Some(Litter::Straw),
        ',' => Some(match n {
            0..=8 => Litter::Puddle,
            9..=13 => Litter::Pool,
            14..=80 => Litter::Prints,
            81..=100 => Litter::Mud,
            101..=112 => Litter::Stones,
            _ => return None,
        }),
        '.' if near("tzEC") && n < 420 => Some(Litter::Chips),
        '.' if near("*") && n < 260 => Some(Litter::Sticks),
        '.' => Some(match n {
            0..=70 => Litter::Tuft,
            71..=190 => Litter::Grass,
            191..=225 => Litter::Stones,
            226..=245 => Litter::Sticks,
            246..=258 => Litter::Mud,
            259..=262 => Litter::Puddle,
            _ => return None,
        }),
        _ => None,
    }
}

impl Art {
    pub(crate) fn camp_ground(
        &self,
        c: &mut Gd<CanvasItem>,
        world: &World,
        p: GridPos,
        origin: Vector2,
    ) -> bool {
        let tile = world.levels[p.level].tile(p.x, p.y);
        let spot = Vector2i::new(p.x, p.y);
        let earth = bare(world, p.x, p.y);
        let ground = if earth {
            Tile::Grass { variant: 0 }
        } else {
            tile
        };
        if !self.field_tile(c, &[], world, spot, ground, None, p.level) {
            return false;
        }
        if let Some(sheet) = self.sheet("camp/trodden").filter(|_| earth) {
            let level = &world.levels[p.level];
            let mask = [(0, -1), (1, 0), (0, 1), (-1, 0)]
                .iter()
                .enumerate()
                .filter(|(_, (dx, dy))| {
                    let (x, y) = (p.x + dx, p.y + dy);
                    bare(world, x, y) || level.in_bounds(x, y) && level.tile(x, y) == Tile::Path
                })
                .fold(0, |m, (i, _)| m | 1 << i);
            let (u, v) = ground_source((0, mask), p.x, p.y);
            c.draw_texture_rect_region(
                &sheet,
                Rect2::new(origin, Vector2::splat(TILE)),
                Rect2::new(corner(u, v), Vector2::splat(TILE)),
            );
        }
        if world.camp_tile(p) == Some(':') {
            self.blit_sheet(c, "camp/ring", 16 + lot(p.x, p.y, 5) % 4, origin, false);
        }
        self.sand_to_the_rope(c, world, p, origin);
        true
    }

    /// The sand of the ring runs up to its rope, which goes through the
    /// middle of its tiles.
    fn sand_to_the_rope(&self, c: &mut Gd<CanvasItem>, world: &World, p: GridPos, origin: Vector2) {
        /// A quarter of a frame of the sheet.
        const QUARTER: f32 = 32.;
        if world.camp_tile(p) != Some('X') {
            return;
        }
        let Some(sheet) = self.sheet("camp/ring") else {
            return;
        };
        let look = (16 + lot(p.x, p.y, 5) % 4) as f32;
        for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            let sandy = [(dx, 0), (0, dy), (dx, dy)]
                .iter()
                .any(|(x, y)| world.camp_tile(p.offset(*x, *y)) == Some(':'));
            if !sandy {
                continue;
            }
            let part = Vector2::new((dx + 1) as f32 / 2., (dy + 1) as f32 / 2.);
            let source = Vector2::new(look * 2., 0.) + part;
            c.draw_texture_rect_region(
                &sheet,
                Rect2::new(origin + part * TILE / 2., Vector2::splat(TILE / 2.)),
                Rect2::new(source * QUARTER, Vector2::splat(QUARTER)),
            );
        }
    }

    /// All that lies on the ground of the camp and grows round it, as much
    /// of it as falls within a part of its map, in tiles.
    pub(crate) fn camp_growth(&self, c: &mut Gd<CanvasItem>, world: &World, area: Rect2i) {
        let Some(on) = world.camp().level else {
            return;
        };
        let level = &world.levels[on];
        let within = Rect2::new(
            area.position.to_vector2() * TILE,
            area.size.to_vector2() * TILE,
        );
        let (x0, y0) = (area.position.x, area.position.y);
        let (x1, y1) = (area.end().x, area.end().y);
        // The old road is paved. What a camp has walked bare is not.
        self.round_corners(c, level, area, within, false);
        self.earth_corners(c, world, area, within);
        self.banks(c, world, area, within);
        for y in y0..y1 {
            for x in x0..x1 {
                let at = corner(x, y);
                if let Some(what) = litter(world, x, y) {
                    self.blit_sheet(
                        c,
                        "camp/ground",
                        what as u32,
                        at,
                        lot(x, y, 2).is_multiple_of(2),
                    );
                }
                if let Some((what, look)) = world.camp_undergrowth(GridPos::new(on, x, y)) {
                    let source = Rect2::new(corner(look as i32, what as i32), Vector2::splat(TILE));
                    self.part_of(c, "surface/undergrowth", source, at, within, Color::WHITE);
                }
            }
        }
        self.logs_over_the_mire(c, world, on, area, within);
        for y in y0..y1 + 2 {
            for x in x0 - 2..=x1 {
                self.growth(c, level, Vector2i::new(x, y), within, Color::WHITE);
            }
        }
        for y in y0..y1 {
            for x in x0..x1 {
                if !camp_land::inside(x, y) {
                    c.draw_rect(
                        Rect2::new(corner(x, y), Vector2::splat(TILE)),
                        Color::from_rgba(0.03, 0.04, 0.05, 0.4),
                    );
                }
            }
        }
    }

    /// Where bare earth lies on two sides of a tile it spills over into the
    /// corner between them.
    fn earth_corners(&self, c: &mut Gd<CanvasItem>, world: &World, area: Rect2i, within: Rect2) {
        const FRAME: Vector2 = Vector2::new(48., 48.);
        const SIDES: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
        for y in area.position.y - 1..=area.end().y {
            for x in area.position.x - 1..=area.end().x {
                if bare(world, x, y) {
                    continue;
                }
                let look = x.rem_euclid(4) + 4 * y.rem_euclid(4);
                for corner_of in 0..4usize {
                    let (a, b) = (SIDES[corner_of], SIDES[(corner_of + 1) % 4]);
                    let all = [a, b, (a.0 + b.0, a.1 + b.1)]
                        .iter()
                        .all(|(dx, dy)| bare(world, x + dx, y + dy));
                    if !all {
                        continue;
                    }
                    let source = Vector2::new(look as f32, corner_of as f32) * FRAME;
                    self.part_of(
                        c,
                        "camp/trodden_corners",
                        Rect2::new(source, FRAME),
                        corner(x, y) - (FRAME - Vector2::splat(TILE)) / 2.,
                        within,
                        Color::WHITE,
                    );
                }
            }
        }
    }

    /// The ground was never level: swells of it, where nothing stands.
    fn banks(&self, c: &mut Gd<CanvasItem>, world: &World, area: Rect2i, within: Rect2) {
        const LOT: (i32, i32) = (9, 7);
        let Some(on) = world.camp().level else {
            return;
        };
        let free = |x: i32, y: i32| world.camp_tile(GridPos::new(on, x, y)) == Some('.');
        let (x0, y0) = (area.position.x - 4, area.position.y - 2);
        for v in y0.div_euclid(LOT.1)..=area.end().y.div_euclid(LOT.1) {
            for u in x0.div_euclid(LOT.0)..=area.end().x.div_euclid(LOT.0) {
                let n = lot(u, v, 3);
                let (x, y) = (u * LOT.0 + (n % 6) as i32, v * LOT.1 + (n / 7 % 6) as i32);
                let spots = (0..2).flat_map(|b| (0..4).map(move |a| (x + a, y + b)));
                if spots.filter(|(a, b)| free(*a, *b)).count() < 7 {
                    continue;
                }
                self.shrunk(
                    c,
                    "camp/banks",
                    Rect2::new(Vector2::new((n / 50 % 4) as f32 * BANK.x, 0.), BANK),
                    corner(x, y),
                    within,
                );
            }
        }
    }

    /// Part of a sheet drawn at two pixels to one of a tile, as much of it
    /// as falls within an area.
    fn shrunk(
        &self,
        c: &mut Gd<CanvasItem>,
        path: &str,
        source: Rect2,
        at: Vector2,
        within: Rect2,
    ) {
        let (Some(sheet), Some(seen)) = (
            self.sheet(path),
            Rect2::new(at, source.size / 2.).intersect(within),
        ) else {
            return;
        };
        let from = source.position + (seen.position - at) * 2.;
        c.draw_texture_rect_region(&sheet, seen, Rect2::new(from, seen.size * 2.));
    }

    fn logs_over_the_mire(
        &self,
        c: &mut Gd<CanvasItem>,
        world: &World,
        on: usize,
        area: Rect2i,
        within: Rect2,
    ) {
        const DAB: Vector2 = Vector2::new(48., 48.);
        let level = &world.levels[on];
        let logs = |x: i32, y: i32| {
            level.in_bounds(x, y) && matches!(level.tile(x, y), Tile::Boards { .. })
        };
        for y in area.position.y - 1..=area.end().y {
            for x in area.position.x - 1..=area.end().x {
                if !logs(x, y) {
                    continue;
                }
                let mask = [(0, -1), (1, 0), (0, 1), (-1, 0)]
                    .iter()
                    .enumerate()
                    .filter(|(_, (dx, dy))| logs(x + dx, y + dy))
                    .fold(0, |m, (i, _)| m | 1 << i);
                let look = (x * 5 + y * 11 + x * y).rem_euclid(4);
                let source = Rect2::new(Vector2::new(mask as f32, look as f32) * DAB, DAB);
                let at = corner(x, y) - (DAB - Vector2::splat(TILE)) / 2.;
                self.part_of(c, "surface/boards", source, at, within, Color::WHITE);
            }
        }
    }

    /// One of the things that stand about the camp.
    pub(crate) fn camp_clutter(
        &self,
        c: &mut Gd<CanvasItem>,
        prop: Prop,
        frame: u32,
        at: Vector2,
        world: &World,
    ) -> bool {
        let (x, y) = ((at.x / TILE).round() as i32, (at.y / TILE).round() as i32);
        let here = GridPos::new(world.camp().level.unwrap_or(0), x, y);
        if let Some(n) = CLUTTER.iter().position(|p| *p == prop) {
            return self.blit_sheet(
                c,
                "camp/clutter",
                n as u32,
                at,
                lot(x, y, 4).is_multiple_of(2),
            );
        }
        let life = match prop {
            Prop::Dummy => 3 + u32::from(crate::camp_life::struck(world, here, frame)),
            Prop::Butt => 5,
            Prop::Rack => 6,
            Prop::Hay => 7,
            Prop::Trough => 8,
            // It stirs in the wind.
            Prop::Washing => {
                let sway = ((frame / 3) % 2) as f32;
                return self.blit_sheet(c, "camp/life", 9, at + Vector2::new(sway, 0.), false);
            }
            Prop::Rope => {
                let next = |dx, dy| world.camp_tile(here.offset(dx, dy)) == Some('X');
                let mask = [(0, -1), (1, 0), (0, 1), (-1, 0)]
                    .iter()
                    .enumerate()
                    .filter(|(_, (dx, dy))| next(*dx, *dy))
                    .fold(0, |m, (i, _)| m | 1 << i);
                return self.blit_sheet(c, "camp/ring", mask, at, false);
            }
            Prop::Sign => {
                let (Some(sheet), Some(face)) = (self.sheet("camp/signs"), world.sign_at(here))
                else {
                    return false;
                };
                const FRAME: Vector2 = Vector2::new(64., 96.);
                c.draw_texture_rect_region(
                    &sheet,
                    Rect2::new(at - Vector2::new(0., 16.), FRAME / 2.),
                    Rect2::new(Vector2::new(face as u32 as f32 * 64., 0.), FRAME),
                );
                return true;
            }
            Prop::Timber => return self.blit_sheet(c, "camp/works", 0, at, false),
            Prop::Trestle => return self.blit_sheet(c, "camp/works", 2, at, false),
            _ => return false,
        };
        self.blit_sheet(c, "camp/life", life, at, false)
    }
}
