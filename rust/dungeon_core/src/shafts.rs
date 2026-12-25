//! The sunk tombs: a hill in the open country whose crypt is only the top
//! of it. Under that lie floors built round one great chasm, and every
//! floor is crossed by a way as wide as a foot, with the floors below in
//! plain sight between the stones.
//!
//! The stair down is always on the far side, so there is no getting to the
//! bottom without going out over the drop once a floor. What guards the
//! crossing differs from floor to floor: blades swing over it, arrows come
//! down it, a stone rolls along it. Beside many there is a second way, of
//! planks that bear nobody with a full pack, or of stone that bears one
//! step. A rope down the middle passes all of them by, for whoever has one
//! and dares. At the bottom lies whoever it was dug for, among what fell.
//!
//! Which tomb has which floors is in `data/wayside.ron`, `sunk`. The first
//! crypt is raised as a lone tomb's is (`field.rs`); [`dig`] cuts the rest
//! below it, each floor a level of its own.

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::actor::ActorKind;
use crate::entity::{Dressing, EquipSlot, ItemKind, ItemLocation, StructureKind};
use crate::field::{
    dress_walls, hang, index, populate, stage_rng, Chamber, Fill, Opening, Site, CARVED, CRYPTS,
};
use crate::geom::GridPos;
use crate::loot::{Rank, TombState};
use crate::map::Level;
use crate::rng::Rng;
use crate::stamp::{content, Role, Stamp};
use crate::tile::{Tile, WallPiece};
use crate::trap::TrapKind;
use crate::wayside::Tomb;
use crate::world::World;

/// How the chasm is cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub(crate) enum Shape {
    Round,
    /// A crack that wanders from north to south.
    Rift,
    /// Square, and narrower with every floor.
    Stepped,
    /// Round, with a pillar standing in the middle of it.
    Post,
}

/// What a way over is guarded by, or made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub(crate) enum Way {
    Plain,
    Blades,
    Arrows,
    Stone,
    Planks,
    Cracked,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Sunk {
    pub shape: Shape,
    /// Half the width and half the height of the chasm, in tiles.
    pub half: (i32, i32),
    /// Water stands at the bottom, deep enough to break a fall.
    pub pool: bool,
    /// The floors over the bottom, from the top: the way over that lasts,
    /// and the other one, if there is one.
    pub floors: Vec<(Way, Option<Way>)>,
}

/// Where a floor's stairs and ways lie, about the middle of the chasm.
struct Frame {
    mid: (i32, i32),
    /// Tiles from the middle to the stair rooms on either side.
    out: i32,
    /// The foot of each stair, from the one that comes down out of the
    /// crypt: west, east, west.
    stairs: Vec<GridPos>,
}

fn stone(rng: &mut Rng) -> Tile {
    Tile::StoneFloor {
        variant: rng.below_incl(3) as u8,
    }
}

impl Sunk {
    /// Whether there is no floor so far from the middle, on a floor of the
    /// tomb counted from the top.
    fn open(&self, floor: usize, dx: i32, dy: i32) -> bool {
        let (a, b) = self.half;
        match self.shape {
            Shape::Round | Shape::Post => {
                dx * dx * b * b + dy * dy * a * a <= a * a * b * b + a * b * 3
            }
            Shape::Rift => dy.abs() <= b && (dx - self.bend(dy)).abs() <= a - (dy.abs() * 3 / b),
            Shape::Stepped => {
                let less = 2 * floor as i32;
                dx.abs() <= a - less && dy.abs() <= b - less
            }
        }
    }

    /// How far the middle of the chasm is off its line at some height.
    fn bend(&self, dy: i32) -> i32 {
        match self.shape {
            Shape::Rift => [0, 1, 2, 2, 1, 0, -1, -2, -2, -1][dy.rem_euclid(10) as usize],
            _ => 0,
        }
    }

    /// The pillar in the middle, if it has one.
    fn post(&self, floor: usize, dx: i32, dy: i32) -> bool {
        let wide = if floor + 1 == self.floors.len() { 3 } else { 1 };
        self.shape == Shape::Post && dx.abs() <= wide && dy.abs() <= wide
    }
}

/// Cuts the floors of a sunk tomb below the crypt that is there. The camp
/// must not have been pitched yet: it is the level after the last.
pub(crate) fn dig(world: &mut World, seed: u64, tomb: Tomb) {
    let def = tomb.def();
    let Some(sunk) = &def.sunk else {
        return;
    };
    let Some(head) = far_corner(world) else {
        return;
    };
    let before = std::mem::replace(&mut world.rng, stage_rng(seed, "sunk tomb"));
    world.levels[CRYPTS].set_tile(head.x, head.y, Tile::StairsDown);
    let zone = world.zone_at(head);
    let floors = sunk.floors.len();
    let out = sunk.half.0 + 9;
    let mut heights = Vec::new();
    for n in 0..=floors {
        let up = if n % 2 == 0 { -1 } else { 1 };
        let most = (sunk.half.1
            - 2 * n.min(floors - 1) as i32 * i32::from(sunk.shape == Shape::Stepped))
        .clamp(3, 7);
        heights.push(up * world.rng.range(3.min(most), most));
    }
    let mid = (head.x + out, head.y - heights[0]);
    let stairs = (0..=floors)
        .map(|n| {
            let side = if n % 2 == 0 { -out } else { out };
            GridPos::new(CRYPTS + 1 + n, mid.0 + side, mid.1 + heights[n])
        })
        .collect();
    let frame = Frame { mid, out, stairs };
    // No wider than they need be: there may be five of them.
    let (w, h) = {
        let l = &world.levels[CRYPTS];
        ((mid.0 + out + 40).min(l.width), (mid.1 + 50).min(l.height))
    };
    let mut chief = None;
    let mut rooms: Vec<(Vec<Chamber>, bool)> = Vec::new();
    for n in 0..=floors {
        world.levels.push(Level::new(w, h));
        world.alarm_x100.push(0);
        rooms.push(cut_floor(world, sunk, &frame, zone, n, def.tier));
    }
    for (n, (chambers, bottom)) in rooms.iter().enumerate() {
        let fill = fill_of(def.tier, def.rank, *bottom);
        let lies = populate(world, chambers, &fill);
        if *bottom {
            chief = lies;
        }
        dress_walls(world, CRYPTS + 1 + n);
    }
    hang_the_rope_way(world, sunk, &frame);
    crate::wayside::lay_prize(world, tomb, chief);
    world.engines.sunk = Some(tomb);
    world.rng = before;
}

/// The place in the crypt that is farthest to walk to from its door, in a
/// room and clear on all sides.
fn far_corner(world: &World) -> Option<GridPos> {
    let mouth = world.mounds.first()?.0;
    let level = &world.levels[CRYPTS];
    let shut = |x: i32, y: i32| {
        level.cell(x, y).is_some_and(|c| {
            c.structures.iter().any(|s| {
                let kind = world.structure(*s).kind;
                matches!(kind, StructureKind::SecretDoor | StructureKind::BrickedWall)
            })
        })
    };
    let walks = |x: i32, y: i32| level.tile(x, y).is_walkable() && !shut(x, y);
    let mut seen = BTreeSet::from([(mouth.x, mouth.y)]);
    let mut ring = vec![(mouth.x, mouth.y)];
    // Best with floor on every side. In a crypt of cells, a corner of one.
    let mut best: Option<(bool, GridPos)> = None;
    while !ring.is_empty() {
        let mut next = Vec::new();
        for (x, y) in ring {
            let bare = level.cell(x, y).is_some_and(|c| {
                !c.has_entities() && matches!(c.tile, Tile::StoneFloor { .. } | Tile::EarthFloor)
            });
            let at = GridPos::new(CRYPTS, x, y);
            let taken = (x, y) == (mouth.x, mouth.y)
                || world.traps.iter().any(|t| t.pos == at)
                || world.actor_at(at).is_some();
            let sides = (-1..=1)
                .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
                .filter(|(dx, dy)| walks(x + dx, y + dy))
                .count();
            if bare && !taken && sides >= 4 && best.is_none_or(|(wide, _)| sides >= 6 || !wide) {
                best = Some((sides >= 6, at));
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let p = (x + dx, y + dy);
                if walks(p.0, p.1) && seen.insert(p) {
                    next.push(p);
                }
            }
        }
        ring = next;
    }
    best.map(|(_, at)| at)
}

fn fill_of(tier: u8, rank: Rank, bottom: bool) -> Fill<'static> {
    Fill {
        tier,
        chief: if bottom {
            rank
        } else {
            rank.min(Rank::Warrior)
        },
        ranks: &[
            (Rank::Commoner, 30),
            (Rank::Freeholder, 40),
            (Rank::Warrior, 25),
            (Rank::Priest, 5),
        ],
        tombs: (45, 40),
        tomb_state: TombState::SealedDry,
        robbed: false,
        traps_armed: true,
        goods: 45,
        trap: 25 + 8 * u32::from(tier),
        guards: &[(ActorKind::BoneWalker, 60), (ActorKind::Shambler, 40)],
        boss: ActorKind::BarrowLord,
    }
}

/// One floor: the ledges round the chasm, the stair rooms, the ways over
/// and the chambers behind. True with the last, which has no chasm.
fn cut_floor(
    world: &mut World,
    sunk: &Sunk,
    frame: &Frame,
    zone: u16,
    n: usize,
    tier: u8,
) -> (Vec<Chamber>, bool) {
    let site = Site {
        level: CRYPTS + 1 + n,
        zone,
    };
    let bottom = n == sunk.floors.len();
    let (mx, my) = frame.mid;
    let mut floor: BTreeSet<(i32, i32)> = BTreeSet::new();
    let mut chasm: BTreeSet<(i32, i32)> = BTreeSet::new();
    let hole = |dx: i32, dy: i32| {
        !bottom && sunk.open(n, dx, dy) && !sunk.post(n, dx, dy)
            || bottom && sunk.open(n - 1, dx, dy)
    };
    let reach = sunk.half.0.max(sunk.half.1) + 6;
    let ledge = if bottom { 3 } else { 2 };
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let at = (mx + dx, my + dy);
            if hole(dx, dy) {
                if bottom {
                    floor.insert(at);
                } else {
                    chasm.insert(at);
                }
                continue;
            }
            if sunk.post(n, dx, dy) && !bottom {
                floor.insert(at);
                continue;
            }
            let near = (-ledge..=ledge)
                .flat_map(|b| (-ledge..=ledge).map(move |a| (a, b)))
                .any(|(a, b)| a * a + b * b <= ledge * ledge + 1 && hole(dx + a, dy + b));
            // The two ledges do not meet at either end.
            let parted = (dx - sunk.bend(dy)).abs() > 1;
            if near && (bottom || parted) {
                floor.insert(at);
            }
        }
    }
    let ledges = floor.clone();
    // The stair rooms, each with a passage to its ledge.
    let mut ends = vec![frame.stairs[n]];
    if !bottom {
        ends.push(GridPos {
            level: site.level,
            ..frame.stairs[n + 1]
        });
    }
    let mut halls = Vec::new();
    for at in &ends {
        let inward = (mx - at.x).signum();
        for y in at.y - 1..=at.y + 1 {
            for x in at.x - 1..=at.x + 1 {
                floor.insert((x, y));
            }
        }
        let mut hall = Vec::new();
        let mut x = at.x + 2 * inward;
        while !ledges.contains(&(x, at.y)) && x != mx {
            floor.insert((x, at.y));
            hall.push(GridPos::new(site.level, x, at.y));
            x += inward;
        }
        halls.push(hall);
    }
    let mut taken = vec![0u16; world.levels[site.level].cells.len()];
    let mut set = |world: &mut World, (x, y): (i32, i32), tile: Tile| {
        let i = index(&world.levels[site.level], x, y);
        taken[i] = CARVED;
        world.levels[site.level].set_zone(x, y, zone);
        world.levels[site.level].set_tile(x, y, tile);
    };
    for &at in &chasm {
        set(world, at, Tile::Chasm);
    }
    for &at in &floor {
        let (dx, dy) = (at.0 - mx, at.1 - my);
        let far = dx * dx + dy * dy;
        let tile = if bottom && ledges.contains(&at) {
            match far {
                0..=9 if sunk.pool => Tile::Water { deep: true },
                10..=20 if sunk.pool => Tile::Water { deep: false },
                _ => Tile::EarthFloor,
            }
        } else {
            stone(&mut world.rng)
        };
        set(world, at, tile);
    }
    let round =
        |(x, y): (i32, i32)| (-1..=1).flat_map(move |b| (-1..=1).map(move |a| (x + a, y + b)));
    let walls: BTreeSet<(i32, i32)> = floor
        .iter()
        .chain(&chasm)
        .flat_map(|p| round(*p))
        .filter(|p| !floor.contains(p) && !chasm.contains(p))
        .collect();
    for &at in &walls {
        set(world, at, Tile::Wall(WallPiece::Horizontal(0)));
    }
    world.levels[site.level].set_tile(ends[0].x, ends[0].y, Tile::StairsUp);
    if let Some(down) = ends.get(1) {
        world.levels[site.level].set_tile(down.x, down.y, Tile::StairsDown);
    }

    let mut rows = Vec::new();
    if !bottom {
        let (way, twin) = sunk.floors[n];
        rows = span_the_chasm(world, sunk, frame, site, n, tier, way, twin);
    }
    // Fire in the passage to a stair, far enough down.
    if tier >= 4 && n > 0 {
        if let Some(hall) = halls.last().filter(|h| h.len() >= 5) {
            let track = hall[1..4].to_vec();
            world.add_engine(TrapKind::GraveFire, hall[2], track, 0, tier);
        }
    }

    // Chambers, hung on the outer walls of both ledges.
    let mut chambers = Vec::new();
    let mut openings: [Vec<Opening>; 2] = [Vec::new(), Vec::new()];
    for &(x, y) in &ledges {
        if rows.contains(&y) || sunk.post(n.min(sunk.floors.len() - 1), x - mx, y - my) {
            continue;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let wall = (x + dx, y + dy);
            let plain = |p: (i32, i32)| walls.contains(&p);
            if plain(wall)
                && plain((wall.0 + dy, wall.1 + dx))
                && plain((wall.0 - dy, wall.1 - dx))
                && !floor.contains(&(wall.0 + dx, wall.1 + dy))
                && !walls.contains(&(wall.0 + dx, wall.1 + dy))
            {
                openings[usize::from(x > mx + sunk.bend(y - my))].push(Opening {
                    tiles: vec![wall],
                    facing: (dx, dy),
                    glyph: 'e',
                });
            }
        }
    }
    let arrives = usize::from(ends[0].x > mx);
    for (side, open) in openings.iter_mut().enumerate() {
        let far = side != arrives;
        if bottom && far {
            // Whoever it was all dug for.
            hang_some(
                world,
                &mut taken,
                site,
                open,
                &[Role::Lair],
                tier,
                1,
                &mut chambers,
            );
        }
        let most = world.rng.range(2, 3) as usize;
        let kinds = [Role::Chamber, Role::Cell, Role::Tomb, Role::Cell];
        hang_some(
            world,
            &mut taken,
            site,
            open,
            &kinds,
            tier,
            most,
            &mut chambers,
        );
    }
    if bottom {
        chambers.push(what_fell(world, site, &ledges, frame.mid));
    } else if n > 0 {
        if let Some(post) = far_ledge(world, site, &ledges, frame, arrives == 0) {
            if tier >= 3 {
                world.spawn_actor(ActorKind::BarrowBowman, post);
            }
        }
    }
    (chambers, bottom)
}

/// A place on the far ledge with nothing on it, in line with the way over.
fn far_ledge(
    world: &mut World,
    site: Site,
    ledges: &BTreeSet<(i32, i32)>,
    frame: &Frame,
    east: bool,
) -> Option<GridPos> {
    let free: Vec<GridPos> = ledges
        .iter()
        .filter(|(x, y)| (*x > frame.mid.0) == east && (y - frame.mid.1).abs() <= 3)
        .map(|(x, y)| GridPos::new(site.level, *x, *y))
        .filter(|p| (p.x - frame.mid.0).abs() < frame.out && world.is_passable(*p))
        .filter(|p| !world.is_span(*p))
        .collect();
    (!free.is_empty()).then(|| world.rng.choose(&free))
}

/// Hangs chambers of some kinds on the openings there are.
#[allow(clippy::too_many_arguments)]
fn hang_some(
    world: &mut World,
    taken: &mut [u16],
    site: Site,
    open: &mut Vec<Opening>,
    kinds: &[Role],
    tier: u8,
    most: usize,
    chambers: &mut Vec<Chamber>,
) {
    let mut hung = 0;
    for turn in 0..60 {
        if hung == most || open.is_empty() {
            return;
        }
        let kind = kinds[turn % kinds.len()];
        let stamps: Vec<&Stamp> = content()
            .crypts
            .stamps
            .iter()
            .filter(|s| {
                s.role == kind
                    && s.tiers.0 <= tier
                    && !s.has_tag("collapsed_mound")
                    && !s.has_tag("authored_tomb")
            })
            .collect();
        if stamps.is_empty() {
            continue;
        }
        let stamp = stamps[world.rng.below_incl(stamps.len() as u32 - 1) as usize];
        let from = world.rng.below_incl(open.len() as u32 - 1) as usize;
        if let Some(chamber) = hang(world, taken, site, open, from, stamp, &[1, 2, 3, 0, 5]) {
            chambers.push(chamber);
            hung += 1;
        }
    }
}

/// Lays the ways over a floor's chasm, with what keeps them. Comes back
/// with the rows they run in.
#[allow(clippy::too_many_arguments)]
fn span_the_chasm(
    world: &mut World,
    sunk: &Sunk,
    frame: &Frame,
    site: Site,
    n: usize,
    tier: u8,
    way: Way,
    twin: Option<Way>,
) -> Vec<i32> {
    let (mx, my) = frame.mid;
    let post = sunk.shape == Shape::Post;
    let row = if post { 0 } else { world.rng.range(-1, 1) };
    let mut rows = vec![my + row];
    lay_way(world, frame, site, my + row, way, n, tier);
    if let Some(twin) = twin {
        let side = if world.rng.percent(50) { 1 } else { -1 };
        // On the row where the chasm is still wide, clear of the first.
        let off = (sunk.half.1 / 2).clamp(3, 5) * side;
        rows.push(my + off);
        lay_way(world, frame, site, my + off, twin, n, tier);
    }
    if post && n + 1 == sunk.floors.len() {
        // Somebody sits on the pillar, and has for a long time.
        let seat = GridPos::new(site.level, mx, my - 2);
        world.spawn_structure(StructureKind::Throne, seat);
        world.spawn_actor(ActorKind::Oathman, seat.offset(0, 1));
        let chest = world.spawn_structure(StructureKind::Chest, seat.offset(2, 0));
        crate::gen::fill_storage(world, chest, tier, 3, 6);
    }
    rows
}

fn lay_way(world: &mut World, frame: &Frame, site: Site, y: i32, way: Way, n: usize, tier: u8) {
    let mx = frame.mid.0;
    let level = site.level;
    let at = |x: i32| GridPos::new(level, x, y);
    // From the side whoever comes down the stairs is on to the other.
    let ahead = if n.is_multiple_of(2) { 1 } else { -1 };
    let start = mx - ahead * (frame.out - 1);
    let line: Vec<GridPos> = (0..2 * frame.out - 1)
        .map(|k| at(start + ahead * k))
        .collect();
    let mut over = Vec::new();
    for p in &line {
        if world.is_chasm(*p) {
            let plank = way == Way::Planks;
            world.levels[level].set_tile(p.x, p.y, Tile::Span { plank });
            over.push(*p);
        }
    }
    // The ledges it joins, with what lies on them in the same line.
    let Some((first, last)) = over.first().copied().zip(over.last().copied()) else {
        return;
    };
    let run = |from: GridPos, dx: i32| {
        (1..=3)
            .map(|k| from.offset(dx * k, 0))
            .take_while(|p| world.levels[level].tile(p.x, p.y).is_walkable())
            .collect::<Vec<_>>()
    };
    let mut whole = run(first, -ahead);
    whole.reverse();
    whole.extend(
        line.iter()
            .filter(|p| (first.x.min(last.x)..=first.x.max(last.x)).contains(&p.x)),
    );
    let beyond = run(last, ahead);
    let wall_at_end = beyond
        .last()
        .map(|p| p.offset(ahead, 0))
        .is_some_and(|p| matches!(world.levels[level].tile(p.x, p.y), Tile::Wall(_)));
    whole.extend(beyond);
    let across = over.len();
    match way {
        Way::Plain | Way::Planks => {}
        Way::Blades => {
            // One every other tile, with somewhere to wait between them.
            let count = (across / 3).clamp(1, 4);
            let first = (across - (2 * count - 1)) / 2;
            for k in 0..count {
                let p = over[first + 2 * k];
                let phase = world.rng.range(0, 2) as u8;
                world.add_engine(TrapKind::Pendulum, p, vec![p], phase, tier);
            }
        }
        Way::Arrows => {
            // The face looks back down the way from its far end.
            if wall_at_end {
                let mut track = whole.clone();
                track.reverse();
                let plate = over[across / 3];
                world.add_engine(TrapKind::Volley, plate, track, 0, tier);
            }
        }
        Way::Stone => {
            // It comes from behind, and runs the whole way over.
            let plate = over[across * 3 / 5];
            world.add_engine(TrapKind::RollingStone, plate, whole.clone(), 0, tier);
        }
        Way::Cracked => {
            for p in over {
                let id = world.add_engine(TrapKind::Cracked, p, vec![p], 0, tier);
                // Every one of them shows it.
                world.traps[id].found = true;
            }
        }
    }
}

/// What has come down to the bottom in all that time.
fn what_fell(
    world: &mut World,
    site: Site,
    ledges: &BTreeSet<(i32, i32)>,
    (mx, my): (i32, i32),
) -> Chamber {
    let mut free: Vec<GridPos> = ledges
        .iter()
        .filter(|(x, y)| (x - mx).abs() > 2 && (y - my).abs() > 1)
        .map(|(x, y)| GridPos::new(site.level, *x, *y))
        .filter(|p| world.levels[p.level].tile(p.x, p.y) == Tile::EarthFloor)
        .collect();
    let mut marks = Vec::new();
    for (glyph, count) in [('g', 6), ('m', 3), ('U', 2)] {
        for _ in 0..count {
            if !free.is_empty() {
                let i = world.rng.below_incl(free.len() as u32 - 1) as usize;
                marks.push((glyph, free.swap_remove(i)));
            }
        }
    }
    for kind in [
        StructureKind::Dressing(Dressing::Bones),
        StructureKind::Dressing(Dressing::Bones),
        StructureKind::Dressing(Dressing::Bones),
        StructureKind::DeadLooter,
    ] {
        if !free.is_empty() {
            let i = world.rng.below_incl(free.len() as u32 - 1) as usize;
            let thing = world.spawn_structure(kind, free.swap_remove(i));
            if kind == StructureKind::DeadLooter {
                let tier = world.engines_tier(site.zone);
                crate::gen::fill_storage(world, thing, tier, 2, 4);
            }
        }
    }
    Chamber {
        role: Role::Cell,
        marks,
    }
}

/// The edge of the first chasm that has nothing under it to the bottom: a
/// rope tied there goes all the way.
fn hang_the_rope_way(world: &mut World, sunk: &Sunk, frame: &Frame) {
    let (mx, my) = frame.mid;
    let top = CRYPTS + 1;
    let reach = sunk.half.0.max(sunk.half.1) + 1;
    let mut best: Option<(usize, i32, GridPos)> = None;
    for dy in -reach..=reach {
        for dx in -reach..=0 {
            let at = GridPos::new(top, mx + dx, my + dy);
            if !world.is_chasm(at) {
                continue;
            }
            let lip = [(-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| {
                let p = at.offset(*a, *b);
                world.is_passable(p) && !world.is_span(p)
            });
            let Some(foot) = world
                .floor_under(at)
                .filter(|f| lip && world.is_passable(*f))
            else {
                continue;
            };
            if world.is_span(foot) || world.actor_at(foot).is_some() {
                continue;
            }
            let score = (foot.level, dy.abs(), at);
            if best.is_none_or(|(l, d, _)| (score.0, score.1) > (l, d)) {
                best = Some(score);
            }
        }
    }
    if let Some((level, _, at)) = best {
        world.spawn_structure(StructureKind::Shaft, at);
        world.spawn_structure(StructureKind::ShaftFoot, GridPos { level, ..at });
    }
}

impl World {
    /// The sunk tomb under the ground in hand.
    pub fn sunk_here(&self) -> Option<Tomb> {
        self.engines.sunk
    }

    fn engines_tier(&self, zone: u16) -> u8 {
        self.mound_info(zone as usize - 1).map_or(2, |m| m.tier)
    }

    // ---- for the test scripts ------------------------------------------

    /// In a sunk tomb: "floor N" puts the looter at the foot of the stair
    /// on a floor (0 the first), "ledge N" where its lasting way begins,
    /// "plate N" beside the plate on it, "bottom" by whoever it was dug
    /// for, with a lamp and nothing that hunts; "fall" sends them over the
    /// side. On a burial field "unmarked" puts them beside the first grave
    /// that nothing marks, and "notice" has them see it.
    pub fn qa_sunk(&mut self, what: &str) {
        let (what, n) = what.split_once(' ').unwrap_or((what, "0"));
        let level = CRYPTS + 1 + n.parse::<usize>().unwrap_or(0);
        let unmarked = self.engines.unmarked.first().map(|u| u.at);
        if !matches!(what, "unmarked" | "notice" | "fall" | "still") {
            if self.sunk_here().is_none() || level >= self.levels.len() {
                return;
            }
            for a in self.actors.iter_mut().skip(1) {
                a.alive &= a.pos.level != level;
            }
            if self.lit_carried().is_empty() {
                let hand = ItemLocation::Equipped(EquipSlot::OffHand);
                let held = self.player().equipment[EquipSlot::OffHand.index()];
                if let Some(lamp) = held.or_else(|| self.spawn_item(ItemKind::OilLamp, hand)) {
                    self.items[lamp.0 as usize].lit = true;
                }
            }
        }
        let stair = |w: &World| {
            let l = &w.levels[level];
            (0..l.width * l.height)
                .map(|i| GridPos::new(level, i % l.width, i / l.width))
                .find(|p| l.tile(p.x, p.y) == Tile::StairsUp)
        };
        let to = match what {
            "floor" => stair(self),
            "ledge" => stair(self).and_then(|from| {
                let l = &self.levels[level];
                (0..l.width * l.height)
                    .map(|i| GridPos::new(level, i % l.width, i / l.width))
                    .filter(|p| l.tile(p.x, p.y) == Tile::Span { plank: false })
                    .filter(|p| {
                        !self.engines.works.iter().any(|e| {
                            let t = &self.traps[e.trap as usize];
                            t.kind == TrapKind::Cracked && t.pos == *p
                        })
                    })
                    .flat_map(|p| [p.offset(-1, 0), p.offset(1, 0)])
                    .filter(|p| self.is_passable(*p) && !self.is_span(*p))
                    .min_by_key(|p| p.distance(from))
            }),
            "plate" => {
                let plate = self
                    .traps
                    .iter()
                    .find(|t| t.pos.level == level && t.kind.has_plate() && self.is_span(t.pos));
                plate.map(|t| t.pos).and_then(|p| {
                    let near = stair(self).map_or(1, |s| (s.x - p.x).signum());
                    Some(p.offset(near, 0)).filter(|p| self.is_passable(*p))
                })
            }
            // Under the ways, at the edge of the light from above.
            "bottom" => {
                let l = &self.levels[level - 1];
                let spans: Vec<GridPos> = (0..l.width * l.height)
                    .map(|i| GridPos::new(level, i % l.width, i / l.width))
                    .filter(|p| matches!(l.tile(p.x, p.y), Tile::Span { .. }))
                    .filter(|p| self.is_passable(*p))
                    .collect();
                spans.get(spans.len() / 4).copied()
            }
            "unmarked" => unmarked.map(|p| p.offset(1, 0)),
            "notice" => {
                if let Some(u) = self.engines.unmarked.first_mut() {
                    u.found = true;
                }
                None
            }
            "still" => {
                for n in 0..self.engines.works.len() {
                    let trap = self.engines.works[n].trap as usize;
                    self.traps[trap].disarmed = true;
                }
                None
            }
            "fall" => {
                self.fall(&mut Vec::new());
                None
            }
            _ => None,
        };
        if let Some(at) = to {
            self.player_mut().pos = at;
        }
        self.refresh_sight();
    }

    /// The sunk tomb and the engines for the test scripts.
    pub fn sunk_line(&self) -> String {
        let p = self.player().pos;
        format!(
            "sunk {:?} level {} at {},{} tile {:?} rolling {} marked {} engines {} unmarked {} found {}",
            self.sunk_here(),
            p.level,
            p.x,
            p.y,
            self.levels[p.level].tile(p.x, p.y),
            self.rolling_stones().len(),
            self.struck_next().len(),
            self.engines.works.len(),
            self.engines.unmarked.len(),
            self.unmarked_found().count(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wayside::all_tombs;

    /// The tiles that can be got to on foot from a place, with no door,
    /// stone or furniture in the way of it.
    fn walked(w: &World, from: GridPos) -> BTreeSet<(i32, i32)> {
        let level = &w.levels[from.level];
        let mut seen = BTreeSet::from([(from.x, from.y)]);
        let mut todo = vec![(from.x, from.y)];
        while let Some((x, y)) = todo.pop() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let p = GridPos::new(from.level, x + dx, y + dy);
                let door = level.cell(p.x, p.y).is_some_and(|c| {
                    c.structures
                        .iter()
                        .any(|s| w.structure(*s).kind == StructureKind::Door)
                });
                if (w.is_passable(p) || door) && seen.insert((p.x, p.y)) {
                    todo.push((p.x, p.y));
                }
            }
        }
        seen
    }

    #[test]
    fn every_sunk_tomb_can_be_walked_to_the_bottom_over_its_ways() {
        for seed in [7, 40] {
            let tombs: Vec<_> = all_tombs(seed)
                .into_iter()
                .filter(|(_, t)| t.is_sunk())
                .collect();
            assert_eq!(tombs.len(), 5);
            for (h, tomb) in tombs {
                let mut w = crate::wild::generate(seed, h);
                assert_eq!(w.sunk_here(), Some(tomb));
                let floors = tomb.def().sunk.as_ref().unwrap().floors.len();
                assert_eq!(w.camp.level, Some(floors + 3), "{tomb:?}");
                let first = &w.levels[CRYPTS];
                let mut foot = (0..first.width * first.height)
                    .map(|i| GridPos::new(CRYPTS, i % first.width, i / first.width))
                    .find(|p| first.tile(p.x, p.y) == Tile::StairsDown)
                    .expect("a stair");
                for n in 0..=floors {
                    foot.level = CRYPTS + 1 + n;
                    assert_eq!(w.levels[foot.level].tile(foot.x, foot.y), Tile::StairsUp);
                    let seen = walked(&w, foot);
                    let l = &w.levels[foot.level];
                    let down = seen
                        .iter()
                        .find(|(x, y)| l.tile(*x, *y) == Tile::StairsDown)
                        .copied();
                    if n == floors {
                        assert_eq!(down, None);
                        continue;
                    }
                    let down = down.unwrap_or_else(|| panic!("{tomb:?} floor {n} of {seed}"));
                    // And not without going out over the drop.
                    let spans: Vec<(i32, i32)> = (0..l.width * l.height)
                        .map(|i| (i % l.width, i / l.width))
                        .filter(|(x, y)| matches!(l.tile(*x, *y), Tile::Span { .. }))
                        .collect();
                    assert!(spans.len() >= 5, "{tomb:?} {n}");
                    let was = w.levels[foot.level].clone();
                    for (x, y) in spans {
                        w.levels[foot.level].set_tile(x, y, Tile::Chasm);
                    }
                    assert!(!walked(&w, foot).contains(&down), "{tomb:?} floor {n}");
                    w.levels[foot.level] = was;
                    (foot.x, foot.y) = down;
                }
                assert!(
                    w.structures().any(|(_, s)| s.kind == StructureKind::Shaft
                        && w.shaft_foot(s.pos).level > CRYPTS + 1),
                    "{tomb:?} has its rope way"
                );
                let prize = tomb.def().prize_kind();
                assert!(
                    w.items.iter().any(|i| i.kind == prize && i.notable),
                    "{tomb:?} holds what it is known for"
                );
            }
        }
    }

    #[test]
    fn what_stood_in_the_country_stands_where_it_did() {
        for seed in 0..12 {
            let all = all_tombs(seed);
            let old = crate::wayside::lone_tombs(seed);
            assert!(old.iter().all(|(h, t)| all.get(h) == Some(t)));
            assert_eq!((old.len(), all.len()), (4, 9), "{seed}");
            for h in all.keys().filter(|h| !old.contains_key(h)) {
                assert!(!crate::landmarks::landmarks(seed).contains_key(h));
                assert!(!crate::delves::kept_houses(seed).contains_key(h));
                assert!(!crate::homes::homes(seed).contains_key(h));
                assert!(!crate::wild::lone_cairns(seed).contains_key(h));
            }
        }
    }

    #[test]
    fn a_rope_from_the_top_reaches_past_the_ways() {
        let (h, _) = all_tombs(7)
            .into_iter()
            .find(|(_, t)| *t == Tomb::Well)
            .unwrap();
        let mut w = crate::wild::generate(7, h);
        let (id, top) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Shaft)
            .map(|(id, s)| (id, s.pos))
            .unwrap();
        let lip = [(-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .map(|(a, b)| top.offset(a, b))
            .find(|p| w.is_passable(*p))
            .unwrap();
        w.no_wandering = true;
        w.player_mut().pos = lip;
        let bag = w.player().pos;
        let rope = w
            .spawn_item(ItemKind::Rope, ItemLocation::Ground(bag))
            .expect("a rope");
        w.items[rope.0 as usize].location = ItemLocation::Equipped(EquipSlot::OffHand);
        w.player_mut().equipment[EquipSlot::OffHand.index()] = Some(rope);
        let mut log = Vec::new();
        w.tie_rope(id, &mut log);
        assert!(w.rope_at(id), "{log:?}");
        w.climb(id, &mut log);
        assert_eq!(w.player().pos.level, w.shaft_foot(top).level, "{log:?}");
        assert_eq!(w.player().pos.level, 4, "past both floors of the Coin Well");
    }
}
