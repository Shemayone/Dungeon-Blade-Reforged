//! The ground between the mounds: streams and pools, marsh coming in from
//! the edges, the old roads, what grows where, and the groves and stones.
//! It is painted from the lie of the land ([`crate::lie`]) once the mounds
//! are raised, and leaves every mouth as easy to walk to as it was.

use crate::entity::{Scenery, StructureKind};
use crate::field::{flood, stage_rng, SURFACE};
use crate::ground::Land;
use crate::lie::{Around, Course, Lay, Lie, Noise};
use crate::rings::Plan;
use crate::rng::Rng;
use crate::stamp::DIR4;
use crate::tile::{Cover, Tile, MOUND_ENTRANCE};
use crate::{Dir8, GridPos, World};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Tiles kept dry round a mound's foot.
const DRY: i32 = 3;
/// How far from a mound its nearness still counts.
const FAR: i32 = 14;

struct Moor<'a> {
    lay: &'a Lay,
    w: i32,
    h: i32,
    margin: i32,
    /// Tiles from the nearest footprint, up to [`FAR`].
    near: Vec<i32>,
    /// Mire and pools keep off this ground, whose edge wanders.
    dry: Vec<bool>,
    trail: (i32, i32),
    /// The field's own part of the level: left, top, width, height.
    own: (i32, i32, i32, i32),
    /// Which tiles are the field's to paint, where the ground of its
    /// hexagon lies round it. All of them, for a field by itself.
    ours: Option<Vec<bool>>,
}

impl Moor<'_> {
    fn i(&self, x: i32, y: i32) -> usize {
        (y * self.w + x) as usize
    }

    fn inside(&self, x: i32, y: i32, edge: i32) -> bool {
        x >= edge && y >= edge && x < self.w - edge && y < self.h - edge
    }

    /// Tiles from the edge of the field's own part, under nothing off it.
    fn edge(&self, x: i32, y: i32) -> i32 {
        let (x0, y0, w, h) = self.own;
        (x - x0).min(y - y0).min(x0 + w - 1 - x).min(y0 + h - 1 - y)
    }

    fn ours(&self, x: i32, y: i32) -> bool {
        self.ours.as_ref().is_none_or(|o| o[self.i(x, y)])
    }

    /// The way in from the camp stays as it is.
    fn by_trail(&self, x: i32, y: i32) -> bool {
        (x - self.trail.0).abs() <= 7 && y >= self.trail.1 - 9
    }

    /// Ground that may be flooded.
    fn floods(&self, x: i32, y: i32) -> bool {
        self.inside(x, y, 0) && self.near[self.i(x, y)] >= DRY && !self.by_trail(x, y)
    }

    /// Ground that may turn to mire or a pool of its own accord.
    fn soaks(&self, x: i32, y: i32) -> bool {
        self.floods(x, y) && !self.dry[self.i(x, y)]
    }

    /// The cheapest course between two places, by the cost of each step.
    /// Roads are paved edge to edge; water also runs slantwise.
    fn course(
        &self,
        slant: bool,
        from: (i32, i32),
        to: impl Fn(i32, i32) -> bool,
        toward: Option<(i32, i32)>,
        cost: impl Fn(i32, i32) -> Option<u32>,
    ) -> Option<Course> {
        let guess =
            |x: i32, y: i32| toward.map_or(0, |(a, b)| (x - a).abs().max((y - b).abs()) as u32 * 4);
        let mut least = vec![u32::MAX; (self.w * self.h) as usize];
        let mut came = vec![u32::MAX; (self.w * self.h) as usize];
        let mut queue = BinaryHeap::new();
        least[self.i(from.0, from.1)] = 0;
        queue.push(Reverse((guess(from.0, from.1), 0u32, from.0, from.1)));
        while let Some(Reverse((_, so_far, x, y))) = queue.pop() {
            let here = self.i(x, y);
            if so_far > least[here] {
                continue;
            }
            if to(x, y) {
                let mut course = vec![(x, y)];
                let mut at = here;
                while came[at] != u32::MAX {
                    at = came[at] as usize;
                    course.push((at as i32 % self.w, at as i32 / self.w));
                }
                course.reverse();
                return Some(course);
            }
            for d in &Dir8::ALL[..if slant { 8 } else { 4 }] {
                let (dx, dy) = d.delta();
                let (nx, ny) = (x + dx, y + dy);
                if !self.inside(nx, ny, 0) {
                    continue;
                }
                let Some(step) = cost(nx, ny) else { continue };
                let (i, total) = (
                    self.i(nx, ny),
                    so_far
                        + if dx != 0 && dy != 0 {
                            step.max(4) * 7 / 5
                        } else {
                            step.max(4)
                        },
                );
                if total < least[i] {
                    least[i] = total;
                    came[i] = here as u32;
                    queue.push(Reverse((total + guess(nx, ny), total, nx, ny)));
                }
            }
        }
        None
    }

    /// The nearest tile to a place that suits.
    fn nearest(&self, at: (i32, i32), fit: impl Fn(i32, i32) -> bool) -> Option<(i32, i32)> {
        let (x, y) = (at.0.clamp(1, self.w - 2), at.1.clamp(1, self.h - 2));
        (0..40).find_map(|r| {
            (-r..=r)
                .flat_map(|d| [(d, -r), (d, r), (-r, d), (r, d)])
                .map(|(dx, dy)| (x + dx, y + dy))
                .find(|&(a, b)| self.inside(a, b, 1) && fit(a, b))
        })
    }

    /// A course through several places, one leg after another.
    fn through(
        &self,
        slant: bool,
        places: &[(i32, i32)],
        fit: impl Fn(i32, i32) -> bool + Copy,
        cost: impl Fn(i32, i32) -> Option<u32> + Copy,
    ) -> Course {
        let stops: Vec<_> = places
            .iter()
            .filter_map(|&p| self.nearest(p, fit))
            .collect();
        let mut whole = Vec::new();
        for leg in stops.windows(2) {
            let to = leg[1];
            if let Some(course) = self.course(slant, leg[0], |x, y| (x, y) == to, Some(to), cost) {
                whole.extend(course);
            }
        }
        whole.dedup();
        whole
    }
}

fn open_tile(t: Tile) -> bool {
    t.is_walkable() && !matches!(t, Tile::Mound(_))
}

/// Paints the ground of a field. Draws from its own stream, so that what
/// lies under the mounds is as it would have been.
pub(crate) fn paint(
    world: &mut World,
    seed: u64,
    lie: &Lie,
    lay: &Lay,
    plans: &[Plan],
    margin: i32,
    around: Option<&Around>,
) {
    let (w, h) = lay.size;
    let mut rng = stage_rng(seed, "moorland");
    let wet = Noise::new(&mut rng, (w, h), 19);
    let grain = Noise::new(&mut rng, (w, h), 7);
    let mut near = vec![FAR; (w * h) as usize];
    let mut dry = vec![false; (w * h) as usize];
    for p in plans {
        let (x0, y0, mw, mh) = p.rect;
        for y in (y0 - FAR).max(0)..(y0 + mh + FAR).min(h) {
            for x in (x0 - FAR).max(0)..(x0 + mw + FAR).min(w) {
                let gap = crate::rings::gap((x, y, 1, 1), p.rect).max(0);
                let at = &mut near[(y * w + x) as usize];
                *at = (*at).min(gap);
                let dx = (x0 - x).max(x - x0 - mw + 1).max(0) as f32;
                let dy = (y0 - y).max(y - y0 - mh + 1).max(0) as f32;
                if (dx * dx + dy * dy).sqrt() < 2.4 + 5. * grain.get(x, y) {
                    dry[(y * w + x) as usize] = true;
                }
            }
        }
    }
    let (dx, dy) = around.map_or((0, 0), |a| a.shift);
    let mut moor = Moor {
        lay,
        w,
        h,
        margin,
        near,
        dry,
        trail: (w / 2, h - dy - margin - 2),
        own: (dx, dy, w - 2 * dx, h - 2 * dy),
        ours: None,
    };
    if let Some(around) = around {
        moor.ours = Some(lay_the_land(world, &moor, &around.land, &wet, &grain));
    }
    let moor = moor;
    let level = |world: &World, x: i32, y: i32| world.levels[SURFACE].tile(x, y);

    run_water(world, &moor, &grain);
    spread_marsh(world, &moor, lie, &wet, &grain, &mut rng);
    let ways = lay_ways(world, &moor, &grain, &mut rng);
    open_the_mouths(world, &moor, plans);
    // What nobody can reach is mire: nothing is to be set down there.
    let reached = flood(
        &world.levels[SURFACE],
        &[(moor.trail.0, moor.trail.1)],
        |x, y| open_tile(level(world, x, y)),
    );
    for y in 0..h {
        for x in 0..w {
            if !reached[moor.i(x, y)] && open_tile(level(world, x, y)) && moor.ours(x, y) {
                let variant = rng.below_incl(1) as u8;
                world.levels[SURFACE].set_tile(x, y, Tile::Bog { variant });
            }
        }
    }
    grow_cover(world, &moor, lie, &wet, &grain, &mut rng);
    set_stones(world, &moor);
    plant(world, &moor, lie, &ways, &mut rng);
}

/// Lays the ground of the hexagon round the field, and says what is left
/// to it: the mounds and the ground between them, with an edge that wanders
/// into the country's.
fn lay_the_land(
    world: &mut World,
    moor: &Moor,
    land: &Land,
    wet: &Noise,
    grain: &Noise,
) -> Vec<bool> {
    let mut ours = vec![false; (moor.w * moor.h) as usize];
    for y in 0..moor.h {
        for x in 0..moor.w {
            let i = moor.i(x, y);
            // The field has no corners, and no straight side.
            let (x0, y0, w, h) = moor.own;
            let across = (2 * (x - x0) - w) as f32 / w as f32;
            let down = (2 * (y - y0) - h) as f32 / h as f32;
            let out = (across * across * across * across + down * down * down * down)
                .sqrt()
                .sqrt();
            let sway = 0.75 * wet.get(x, y) + 0.25 * grain.get(x, y);
            let inward = (1. - out) * h as f32 / 2. + 14. - 62. * sway;
            ours[i] = inward > 0.
                || moor.near[i] <= DRY + 2
                || moor.lay.water[i] > 0.
                || moor.by_trail(x, y) && y <= moor.trail.1 + 12;
            // Whoever comes to a field has seen what it lies in, but not the
            // mounds.
            if !ours[i] && moor.near[i] as f32 >= 6. + 8. * grain.get(x, y) {
                world.levels[SURFACE].remember_at(x, y);
            }
            if !ours[i] && world.levels[SURFACE].tile(x, y) != Tile::Path {
                world.levels[SURFACE].set_tile(x, y, land.tile(x, y));
            }
        }
    }
    for (x, y, kind) in land.stones() {
        if !ours[moor.i(x, y)] {
            world.spawn_structure(StructureKind::Scenery(kind), GridPos::new(SURFACE, x, y));
        }
    }
    ours
}

/// Meres and the streams that feed and drain them.
fn run_water(world: &mut World, moor: &Moor, grain: &Noise) {
    let surface = &mut world.levels[SURFACE];
    for y in 0..moor.h {
        for x in 0..moor.w {
            let depth = moor.lay.water[moor.i(x, y)];
            if depth > 0. && moor.floods(x, y) {
                surface.set_tile(x, y, Tile::Water { deep: depth > 2.6 });
            }
        }
    }
    for stream in &moor.lay.streams {
        let course = moor.through(
            true,
            stream,
            |x, y| moor.floods(x, y),
            |x, y| {
                moor.floods(x, y).then(|| {
                    let kept = !moor.lay.never[moor.i(x, y)];
                    4 + (grain.get(x, y) * 24.) as u32 + u32::from(kept) * 3
                })
            },
        );
        for (n, &(x, y)) in course.iter().enumerate() {
            let broad = grain.get(x, y) > 0.42;
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1), (-1, 0), (0, -1)] {
                let (a, b) = (x + dx, y + dy);
                let first = (dx, dy) == (0, 0) || (dx, dy) == (1, 0) || (dx, dy) == (0, 1);
                if (first || broad)
                    && moor.floods(a, b)
                    && !matches!(surface.tile(a, b), Tile::Water { .. })
                {
                    surface.set_tile(a, b, Tile::Water { deep: false });
                }
            }
            // A pool in the wider reaches, never so long that there is no
            // wading place beside it.
            let room = moor.near[moor.i(x, y)] >= DRY + 2;
            if broad && room && n % 23 > 9 && moor.edge(x, y) >= moor.margin {
                surface.set_tile(x, y, Tile::Water { deep: true });
            }
        }
    }
}

/// Bog coming in from the edges and lying in the low ground, with a pool
/// in the middle of the wettest of it.
fn spread_marsh(
    world: &mut World,
    moor: &Moor,
    lie: &Lie,
    wet: &Noise,
    grain: &Noise,
    rng: &mut Rng,
) {
    let marsh = lie.marsh as f32 / 100.;
    let pools = lie.pools as f32 / 100.;
    for y in 0..moor.h {
        for x in 0..moor.w {
            let i = moor.i(x, y);
            if !moor.soaks(x, y)
                || !moor.ours(x, y)
                || moor.lay.never[i]
                || !matches!(
                    world.levels[SURFACE].tile(x, y),
                    Tile::Grass { .. } | Tile::Bog { .. }
                )
            {
                continue;
            }
            // A field in its country has no rim of its own.
            let edge = if moor.ours.is_some() {
                99
            } else {
                moor.edge(x, y)
            };
            let from_edge = (1. - (edge - moor.margin) as f32 / 26.).clamp(0., 1.);
            let n = wet.get(x, y) * 0.75 + grain.get(x, y) * 0.25;
            let outer = (1. - edge as f32 / moor.margin as f32).max(0.);
            let damp = n + 0.55 * outer + 0.19 * marsh * from_edge + 0.14 * marsh * moor.lay.low[i]
                - 0.12 * moor.lay.high[i];
            if damp > 0.715 {
                let pool = damp > 0.715 + 0.09 / pools.max(0.1) && moor.near[i] > DRY + 1;
                // The rim of the moor is mire, not one long lake.
                let tile = if pool && edge as f32 > 5. + 14. * grain.get(x, y) {
                    Tile::Water {
                        deep: damp > 0.75 + 0.12 / pools.max(0.1),
                    }
                } else {
                    Tile::Bog {
                        variant: rng.below_incl(1) as u8,
                    }
                };
                world.levels[SURFACE].set_tile(x, y, tile);
            }
        }
    }
}

/// The old roads, worn through in places on dry ground and whole where
/// they carry over water and mire.
fn lay_ways(world: &mut World, moor: &Moor, grain: &Noise, rng: &mut Rng) -> Vec<bool> {
    let mut paved = vec![false; (moor.w * moor.h) as usize];
    let trail = moor.trail;
    for way in &moor.lay.ways {
        let surface = &world.levels[SURFACE];
        let dry = |x: i32, y: i32| {
            moor.edge(x, y) >= moor.margin - 2
                && moor.near[moor.i(x, y)] >= 2
                && !((x - trail.0).abs() <= 3 && y > trail.1 - 6)
        };
        let paved_now = &paved;
        let course = moor.through(false, way, dry, |x, y| {
            if !dry(x, y) {
                return None;
            }
            let i = moor.i(x, y);
            if paved_now[i] {
                return Some(4);
            }
            let beside = 2 * from_ways(way, (x, y));
            let ground = match surface.tile(x, y) {
                Tile::Bog { .. } => 14,
                Tile::Water { deep: true } => 30,
                Tile::Water { deep: false } => 10,
                _ => 5,
            };
            let crowding = if moor.near[i] < 4 { 6 } else { 0 };
            Some(ground + crowding + beside.min(28) as u32 + (grain.get(x, y) * 3.) as u32)
        });
        let mut left = 0;
        let mut laid = true;
        for &(x, y) in &course {
            let i = moor.i(x, y);
            if left == 0 {
                laid = !laid;
                left = if laid {
                    rng.range(6, 15)
                } else {
                    rng.range(1, 4)
                };
            }
            left -= 1;
            let over = !matches!(world.levels[SURFACE].tile(x, y), Tile::Grass { .. });
            if laid || over || paved[i] {
                world.levels[SURFACE].set_tile(x, y, Tile::Path);
            }
            paved[i] = true;
        }
    }
    paved
}

/// Tiles from a point to the straight line of a way.
fn from_ways(way: &[(i32, i32)], (x, y): (i32, i32)) -> i32 {
    way.windows(2)
        .map(|run| {
            let (a, b) = (run[0], run[1]);
            let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
            let (px, py) = ((x - a.0) as f32, (y - a.1) as f32);
            let t = ((px * dx + py * dy) / (dx * dx + dy * dy).max(1.)).clamp(0., 1.);
            ((px - dx * t).powi(2) + (py - dy * t).powi(2)).sqrt() as i32
        })
        .min()
        .unwrap_or(0)
}

/// Lays stepping ground to any mouth that water has cut off.
fn open_the_mouths(world: &mut World, moor: &Moor, plans: &[Plan]) {
    loop {
        let reached = flood(
            &world.levels[SURFACE],
            &[(moor.trail.0, moor.trail.1)],
            |x, y| open_tile(world.levels[SURFACE].tile(x, y)),
        );
        // The tile before each door.
        let cut_off = plans.iter().find_map(|p| {
            let (x, y) = (p.rect.0 + p.rect.2 / 2 - 1, p.rect.1 + p.rect.3 - 1);
            let mound = world.levels[SURFACE].tile(x, y) == Tile::Mound(MOUND_ENTRANCE);
            (mound && !reached[moor.i(x, y + 1)]).then_some((x, y + 1))
        });
        let Some(from) = cut_off else { return };
        let surface = &world.levels[SURFACE];
        let course = moor.course(
            false,
            from,
            |x, y| reached[moor.i(x, y)],
            None,
            |x, y| match surface.tile(x, y) {
                Tile::Mound(_) => None,
                Tile::Bog { .. } => Some(12),
                Tile::Water { deep: true } => Some(24),
                _ => Some(4),
            },
        );
        let Some(course) = course else { return };
        for (x, y) in course {
            if !open_tile(world.levels[SURFACE].tile(x, y)) {
                world.levels[SURFACE].set_tile(x, y, Tile::Path);
            }
        }
    }
}

/// What grows on the dry ground.
fn grow_cover(
    world: &mut World,
    moor: &Moor,
    lie: &Lie,
    wet: &Noise,
    grain: &Noise,
    rng: &mut Rng,
) {
    let heath = Noise::new(rng, (moor.w, moor.h), 22);
    let fern = Noise::new(rng, (moor.w, moor.h), 15);
    let rock = Noise::new(rng, (moor.w, moor.h), 12);
    let more = (lie.heath as f32 / 100. - 1.) * 0.1;
    // Tiles from standing water or bog, up to four.
    let mut shore = vec![9i32; (moor.w * moor.h) as usize];
    for y in 0..moor.h {
        for x in 0..moor.w {
            if matches!(
                world.levels[SURFACE].tile(x, y),
                Tile::Bog { .. } | Tile::Water { .. }
            ) {
                for dy in -4i32..=4 {
                    for dx in -4i32..=4 {
                        if moor.inside(x + dx, y + dy, 0) {
                            let at = &mut shore[moor.i(x + dx, y + dy)];
                            *at = (*at).min(dx.abs().max(dy.abs()));
                        }
                    }
                }
            }
        }
    }
    for y in 0..moor.h {
        for x in 0..moor.w {
            let Tile::Grass { variant } = world.levels[SURFACE].tile(x, y) else {
                continue;
            };
            let i = moor.i(x, y);
            if !moor.ours(x, y) {
                continue;
            }
            let (high, low) = (moor.lay.high[i], moor.lay.low[i]);
            let g = grain.get(x, y);
            let cover = if shore[i] as f32 <= 1.2 + 3.5 * g * wet.get(x, y) + low {
                if rock.get(x, y) > 0.6 {
                    Some(Cover::Peat)
                } else {
                    Some(Cover::Sedge)
                }
            } else if rock.get(x, y) + 0.16 * high > 0.72 {
                Some(Cover::Scree)
            } else if high > 0.42 + 0.35 * g {
                Some(Cover::HighTurf)
            } else if heath.get(x, y) + more - 0.1 * low > 0.6 {
                Some(Cover::Heather)
            } else if fern.get(x, y) + 0.05 * low > 0.62 {
                Some(Cover::Bracken)
            } else {
                None
            };
            if let Some(cover) = cover {
                world.levels[SURFACE].set_tile(x, y, cover.over(variant));
            }
        }
    }
}

/// Whether a thing may stand on a tile without closing a lane: all the
/// ground about it is open, so whoever comes can walk round it.
fn stands(world: &World, moor: &Moor, x: i32, y: i32, apart: i32) -> bool {
    moor.edge(x, y) >= moor.margin
        && moor.near[moor.i(x, y)] >= 2
        && !moor.by_trail(x, y)
        && matches!(world.levels[SURFACE].tile(x, y), Tile::Grass { .. })
        && (1 - apart..apart).all(|dy| {
            (1 - apart..apart).all(|dx| {
                world.levels[SURFACE]
                    .cell(x + dx, y + dy)
                    .is_none_or(|c| c.structures.is_empty() && open_tile(c.tile))
            })
        })
}

/// The stones people set up: circles, and pairs along a walk.
fn set_stones(world: &mut World, moor: &Moor) {
    for group in &moor.lay.stones {
        for (n, &(x, y)) in group.iter().enumerate() {
            if stands(world, moor, x, y, 2) {
                let kind = if n == 0 {
                    Scenery::CarvedStone
                } else {
                    Scenery::StandingStone
                };
                world.spawn_structure(StructureKind::Scenery(kind), GridPos::new(SURFACE, x, y));
            }
        }
    }
}

/// Dead groves, blackthorn brakes, lone stones and reeds.
fn plant(world: &mut World, moor: &Moor, lie: &Lie, ways: &[bool], rng: &mut Rng) {
    let grove = Noise::new(rng, (moor.w, moor.h), 14);
    let brake = Noise::new(rng, (moor.w, moor.h), 11);
    let woods = (lie.woods as f32 / 100. - 1.) * 0.08;
    let (x0, y0, w, h) = moor.own;
    let tries = w * h / 12;
    for _ in 0..tries {
        let (x, y) = (
            x0 + rng.range(moor.margin, w - moor.margin - 1),
            y0 + rng.range(moor.margin, h - moor.margin - 1),
        );
        let i = moor.i(x, y);
        let roll = rng.below_incl(999);
        let cover = world.levels[SURFACE].tile(x, y).cover();
        let wooded = grove.get(x, y) + woods + 0.06 * moor.lay.low[i] > 0.66;
        let thorny = brake.get(x, y) + woods > 0.68;
        // The open courts and lanes stay open.
        if ways[i] || moor.lay.never[i] {
            continue;
        }
        let (kind, chance, apart) = if wooded {
            (Scenery::DeadTree, 620, 2)
        } else if thorny {
            (Scenery::Bush, 560, 2)
        } else {
            match cover {
                Some(Cover::Scree) => (Scenery::StandingStone, 45, 3),
                Some(Cover::HighTurf) => (Scenery::StandingStone, 22, 4),
                Some(Cover::Sedge | Cover::Peat) => (Scenery::DeadTree, 45, 3),
                Some(Cover::Bracken) => (Scenery::Bush, 60, 3),
                Some(Cover::Heather) => (Scenery::Bush, 25, 3),
                None if roll.is_multiple_of(5) => (Scenery::CarvedStone, 40, 4),
                Some(Cover::Plough) | None => (Scenery::Bush, 30, 3),
            }
        };
        if roll < chance && stands(world, moor, x, y, apart) {
            world.spawn_structure(StructureKind::Scenery(kind), GridPos::new(SURFACE, x, y));
        }
    }
    for y in 0..moor.h {
        for x in 0..moor.w {
            let tile = world.levels[SURFACE].tile(x, y);
            let soft = |t: Tile| matches!(t, Tile::Bog { .. } | Tile::Water { deep: false });
            let bank = matches!(tile, Tile::Grass { .. })
                && DIR4
                    .iter()
                    .any(|(dx, dy)| soft(world.levels[SURFACE].tile(x + dx, y + dy)));
            if bank
                && !moor.by_trail(x, y)
                && moor.near[moor.i(x, y)] >= 2
                && !ways[moor.i(x, y)]
                && world.levels[SURFACE]
                    .cell(x, y)
                    .is_some_and(|c| c.structures.is_empty())
                && rng.percent(18)
            {
                world.spawn_structure(
                    StructureKind::Scenery(Scenery::Reeds),
                    GridPos::new(SURFACE, x, y),
                );
            }
        }
    }
}

impl World {
    /// Marks the whole surface as seen, for the scripted runs.
    pub fn qa_know_the_surface(&mut self) {
        let level = &mut self.levels[SURFACE];
        for i in 0..(level.width * level.height) as usize {
            level.remember(i);
        }
    }

    /// Stands the looter beside the ground of a kind nearest to them, and
    /// well inside the field. For the scripted runs.
    pub fn qa_stand_by_ground(&mut self, kind: &str) -> bool {
        let level = &self.levels[SURFACE];
        let suits = |t: Tile| match kind {
            "water" => matches!(t, Tile::Water { .. }),
            "bog" => matches!(t, Tile::Bog { .. }),
            "heather" => t.cover() == Some(Cover::Heather),
            "road" => t == Tile::Path,
            _ => false,
        };
        let here = self.player().pos;
        let at = (24..level.height - 24)
            .flat_map(|y| (24..level.width - 24).map(move |x| GridPos::new(SURFACE, x, y)))
            .filter(|&p| suits(level.tile(p.x, p.y)))
            .min_by_key(|p| (p.distance(here), p.x, p.y))
            .and_then(|p| crate::field::free_beside(self, p));
        if let Some(at) = at {
            self.player_mut().pos = at;
            self.refresh_sight();
        }
        at.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{generate, roll, FieldParams};
    use crate::lie::{dealt, lies, CROWN};
    use crate::validate::validate;

    fn params(profile: &str, lie: &str) -> FieldParams {
        FieldParams {
            profile: profile.into(),
            lie: lie.into(),
            ..FieldParams::default()
        }
    }

    #[test]
    fn every_lie_gives_a_sound_field_of_every_kind_on_the_first_roll() {
        for lie in lies() {
            for (profile, seeds) in [("cairn_scatter", 6), ("barrow_field", 2)] {
                for seed in 0..seeds {
                    let params = params(profile, &lie.id);
                    let w = roll(seed, &params);
                    assert_eq!(
                        validate(&w, &params),
                        Vec::<String>::new(),
                        "{} {profile} {seed}",
                        lie.id
                    );
                    // Whoever stands anywhere dry on the moor can leave it.
                    let level = &w.levels[SURFACE];
                    let trail = w.camp.trailhead.unwrap();
                    let reached = flood(level, &[(trail.x, trail.y)], |x, y| {
                        w.is_passable(GridPos::new(SURFACE, x, y))
                    });
                    for y in 0..level.height {
                        for x in 0..level.width {
                            let p = GridPos::new(SURFACE, x, y);
                            let i = (y * level.width + x) as usize;
                            assert!(
                                reached[i] || !w.is_passable(p),
                                "{} {profile} {seed}: {p:?} is cut off",
                                lie.id
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn mounds_keep_their_distance_in_every_lie_and_leave_its_open_ground() {
        for lie in lies() {
            let w = generate(4, &params("cairn_scatter", &lie.id));
            for (i, a) in w.mound_info.iter().enumerate() {
                for b in &w.mound_info[i + 1..] {
                    assert!(crate::rings::gap(a.rect, b.rect) >= 8, "{}", lie.id);
                }
            }
            let tiles = |f: &dyn Fn(Tile) -> bool| {
                w.levels[SURFACE].cells.iter().filter(|c| f(c.tile)).count()
            };
            // Ground of several kinds, and old roads, in every field.
            let kinds = Cover::ALL
                .iter()
                .filter(|&&c| tiles(&|t| t.cover() == Some(c)) > 100)
                .count();
            assert!(kinds >= 5, "{} has {kinds} kinds of ground", lie.id);
            assert!(tiles(&|t| t == Tile::Path) > 60, "{}", lie.id);
        }
        let deep = |lie| {
            generate(4, &params("cairn_scatter", lie)).levels[SURFACE]
                .cells
                .iter()
                .filter(|c| c.tile == Tile::Water { deep: true })
                .count()
        };
        assert!(deep("mere") > 1000);
    }

    #[test]
    fn the_same_seed_paints_the_same_moor_and_no_two_lies_are_alike() {
        let mouths: Vec<_> = lies()
            .iter()
            .map(|l| {
                let w = roll(9, &params("cairn_scatter", &l.id));
                assert_eq!(w, roll(9, &params("cairn_scatter", &l.id)));
                w.mounds
            })
            .collect();
        for (i, a) in mouths.iter().enumerate() {
            assert!(mouths[i + 1..].iter().all(|b| a != b));
        }
    }

    #[test]
    fn a_region_deals_every_lie_before_any_comes_again() {
        for seed in 0..20 {
            let mut dealt: Vec<_> = (0..lies().len()).map(|n| dealt(seed, n)).collect();
            dealt.sort_unstable();
            dealt.dedup();
            assert_eq!(dealt.len(), lies().len());
        }
        // Not every camp has the same first field.
        assert!((0..20).any(|s| dealt(s, 0) != dealt(0, 0)));
        assert_eq!(FieldParams::default().lie, CROWN);
    }
}
