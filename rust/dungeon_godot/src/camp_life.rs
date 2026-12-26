//! The people of the camp at what they do, the carts that come and go and
//! the trench of the palisade.
use dungeon_core::camp_life::{Beast, Deed, Load, Rig, Soul, CARTER};
use dungeon_core::{Background, GridPos, World};
use godot::{classes::CanvasItem, prelude::*};

use crate::art::{background_slug, Art, Pose};
use crate::figure::person;
use crate::paint::TILE;

type Bounds = (i32, i32, i32, i32);

/// A cart with the horse in front of it, in tiles' pixels.
const RIG: Vector2 = Vector2::new(120., 48.);
/// How far along it the horse stands.
const HORSE: f32 = 50.;

fn at(p: GridPos) -> Vector2 {
    Vector2::new(p.x as f32, p.y as f32) * TILE
}

/// Whether somebody strikes on this beat, a quarter of the time and each on
/// their own.
fn strikes(s: &Soul, beat: u32) -> bool {
    match s.does {
        // The two in the ring take it by turns.
        Deed::Spar => (beat / 2 + 3 * u32::from(s.facing_right)).is_multiple_of(6),
        Deed::Strike | Deed::Pitch => (beat / 2 + s.n as u32).is_multiple_of(3),
        Deed::Shoot => (beat + s.n as u32) % 12 < 3,
        _ => false,
    }
}

/// Whether the straw man on a tile has just been hit.
pub(crate) fn struck(world: &World, dummy: GridPos, beat: u32) -> bool {
    world
        .camp_souls()
        .iter()
        .any(|s| s.does == Deed::Strike && s.pos.offset(1, 0) == dummy && strikes(s, beat))
}

/// The class a picture is of, if it is one of the looters' own.
fn class(look: &str) -> Option<Background> {
    Background::ALL
        .into_iter()
        .find(|b| background_slug(*b) == look)
}

impl Art {
    pub(crate) fn camp_life(
        &self,
        c: &mut Gd<CanvasItem>,
        world: &World,
        beat: u32,
        (x0, y0, x1, y1): Bounds,
    ) {
        let seen = |p: GridPos| {
            (x0 - 4..x1 + 1).contains(&p.x)
                && (y0..y1 + 1).contains(&p.y)
                && world.is_visible(p)
                && !world.covered(p)
        };
        self.palisade_works(c, world, &seen);
        let souls: Vec<Soul> = world
            .camp_souls()
            .into_iter()
            .filter(|s| seen(s.pos))
            .collect();
        let rigs: Vec<Rig> = world
            .camp_rigs()
            .into_iter()
            .filter(|r| r.cells.iter().any(|p| seen(*p)))
            .collect();
        for y in y0..=y1 {
            for r in rigs.iter().filter(|r| r.cells[1].y == y) {
                self.rig(c, r, beat);
            }
            for s in souls.iter().filter(|s| s.pos.y == y) {
                self.soul(c, s, beat);
            }
        }
    }

    fn soul(&self, c: &mut Gd<CanvasItem>, s: &Soul, beat: u32) {
        let origin = at(s.pos);
        if let Some(mule) = s.mule {
            let right = if mule.x == s.pos.x {
                s.facing_right
            } else {
                mule.x < s.pos.x
            };
            let frame = if s.does == Deed::Walk {
                6 + (s.pos.x + s.pos.y).rem_euclid(6) as u32
            } else {
                (beat / 6) % 4
            };
            self.blit_large(c, "creatures/mule_packed", frame, at(mule), !right);
        }
        let own = beat + 5 * s.n as u32;
        let left = !s.facing_right;
        let sits = matches!(s.does, Deed::Sit | Deed::Eat | Deed::Mend);
        let hits = strikes(s, beat);
        if s.look.starts_with("folk_") {
            let frame = match s.does {
                _ if sits => 4 + (own / 4) % 2,
                Deed::Wash => 3 - u32::from(own.is_multiple_of(9)),
                Deed::Hang => 2,
                Deed::Cook | Deed::Dig => 2 + (own / 3) % 2,
                _ => (own / 4) % 2,
            };
            self.blit_sheet(c, &format!("camp/{}", s.look), frame, origin, left);
        } else if sits {
            let path = format!("camp/seated_{}", person(s.look, s.n as u64));
            self.blit_sheet(c, &path, (own / 3) % 2, origin, left);
        } else if class(s.look).is_some() {
            let pose = if hits { Pose::Strike } else { Pose::Idle };
            let look = person(s.look, s.n as u64);
            self.player(c, origin, s.facing_right, own, Some(&look), pose);
        } else {
            let path = format!("creatures/{}", s.look);
            let frame = if hits { 2 } else { (own / 3) % 2 };
            self.blit_sheet(c, &path, frame, origin, left);
        }
        match s.does {
            Deed::Carry(load) => {
                let frame = match load {
                    Load::Sack => 0,
                    Load::Crate => 1,
                    Load::Cask => 2,
                };
                self.blit_sheet(c, "camp/life", frame, origin, left);
            }
            Deed::Cook => {
                self.blit_sheet(c, "camp/life", 10, at(s.pos.offset(1, 0)), false);
            }
            // An arrow is on its way down the lane.
            Deed::Shoot if (1..4).contains(&((beat + s.n as u32) % 12)) => {
                let n = ((beat + s.n as u32) % 12) as f32;
                let from = origin + Vector2::new(18. + 44. * (n - 1.), 13.);
                let to = from + Vector2::new(14., 0.);
                c.draw_line_ex(from, to, Color::from_rgba8(214, 190, 140, 255))
                    .width(1.5)
                    .done();
                c.draw_line_ex(
                    from,
                    from + Vector2::new(4., 0.),
                    Color::from_rgba8(238, 232, 214, 255),
                )
                .width(3.)
                .done();
            }
            _ => {}
        }
    }

    fn rig(&self, c: &mut Gd<CanvasItem>, r: &Rig, beat: u32) {
        let (first, last) = (r.cells[0], r.cells[r.cells.len() - 1]);
        let ground = (first.y + last.y) as f32 / 2. + 1.;
        let corner = Vector2::new(first.x as f32 * TILE + 4., ground * TILE - RIG.y);
        let (cart, side) = (Vector2::new(96., 48.), !r.facing_right);
        // What faces left is the same picture turned over as a whole.
        let place = |along: f32, wide: f32| {
            let x = if side { RIG.x - along - wide } else { along };
            corner + Vector2::new(x, 0.)
        };
        let mut piece = |path: &str, frame: u32, along: f32, size: Vector2| {
            let Some(sheet) = self.sheet(path) else {
                return;
            };
            let wide = if side { -size.x } else { size.x };
            c.draw_texture_rect_region(
                &sheet,
                Rect2::new(place(along, size.x), Vector2::new(wide, size.y)),
                Rect2::new(Vector2::new(frame as f32 * 2. * size.x, 0.), 2. * size),
            );
        };
        piece("camp/cart", r.load * 4 + r.gone % 4, 0., cart);
        let harness = match r.beast {
            Beast::Horse => "creatures/horse_harness",
            Beast::Mule => "creatures/mule_harness",
        };
        let own = beat / 5 + 7 * r.n as u32;
        let frame = if r.rolling {
            6 + r.gone % 6
        } else if (own / 6) % 3 == 1 {
            4 + own % 2
        } else {
            own % 4
        };
        piece(harness, frame, HORSE, Vector2::splat(48.));
        piece("camp/cart", 16, 0., cart);
        // The carter on the board, down to the hips.
        if let Some(sheet) = self.sheet(&format!("camp/{CARTER}")) {
            let source = Rect2::new(
                Vector2::new((4 + own % 2) as f32 * 64., 0.),
                Vector2::new(64., 47.),
            );
            let size = Vector2::new(32., 23.5);
            let spot = place(33., size.x) + Vector2::new(0., 1.);
            let wide = if side { -size.x } else { size.x };
            c.draw_texture_rect_region(
                &sheet,
                Rect2::new(spot, Vector2::new(wide, size.y)),
                source,
            );
        }
    }

    /// The trench of the part in hand, with the next stake stood in it.
    fn palisade_works(
        &self,
        c: &mut Gd<CanvasItem>,
        world: &World,
        seen: &impl Fn(GridPos) -> bool,
    ) {
        let Some(level) = world.camp().level else {
            return;
        };
        for (n, &(x, y)) in world.palisade_trench().iter().enumerate() {
            let p = GridPos::new(level, x, y);
            if !seen(p) {
                continue;
            }
            let stake = |dx: i32| world.camp_tile(p.offset(dx, 0)) == Some('#');
            let down = u32::from(!stake(-1) && !stake(1));
            let frame = if n == 0 { 5 } else { 3 } + down;
            self.blit_sheet(c, "camp/works", frame, at(p), false);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn everybody_of_the_camp_has_a_picture() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/art/");
        for look in dungeon_core::camp_life::looks() {
            let all = [
                format!("camp/{look}"),
                format!("player/{look}_d"),
                format!("creatures/{look}"),
            ];
            let there = |p: &String| std::path::Path::new(&format!("{root}{p}.png")).exists();
            assert!(all.iter().any(there), "{look}");
        }
    }
}
