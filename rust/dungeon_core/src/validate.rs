//! What a generated field must be before anyone is let onto it.
//!
//! Each check is a function from a field to a list of what is wrong with
//! it, one line a failure, so each can be tested by breaking one thing.
//! [`validate`] runs them all; the generator rolls a field again when
//! any of them complains.

use crate::entity::StructureKind;
use crate::field::{flood, FieldParams, CRYPTS, SURFACE};
use crate::geom::GridPos;
use crate::map::Level;
use crate::maze::MAZE;
use crate::stamp::{content, FieldProfile, Layout, Maze};
use crate::tile::Tile;
use crate::world::World;

/// One thing a field is held to.
pub struct Check {
    pub name: &'static str,
    pub run: fn(&World, &FieldProfile) -> Vec<String>,
}

/// Every check, in the order they are run.
pub const CHECKS: &[Check] = &[
    Check {
        name: "mounds are in range",
        run: mounds_in_range,
    },
    Check {
        name: "mounds can be walked to",
        run: mounds_can_be_walked_to,
    },
    Check {
        name: "crypts are whole",
        run: crypts_are_whole,
    },
    Check {
        name: "ways down are in range",
        run: ways_down_in_range,
    },
    Check {
        name: "the maze can be reached",
        run: maze_can_be_reached,
    },
    Check {
        name: "districts are in range",
        run: districts_in_range,
    },
    Check {
        name: "rooms are in range",
        run: rooms_in_range,
    },
    Check {
        name: "the layout is healthy",
        run: layout_is_healthy,
    },
    Check {
        name: "districts are joined",
        run: districts_are_joined,
    },
    Check {
        name: "danger rises",
        run: danger_rises,
    },
    Check {
        name: "gates are fair",
        run: gates_are_fair,
    },
    Check {
        name: "puzzles can be answered",
        run: puzzles_can_be_answered,
    },
    Check {
        name: "traps that shut the looter in can be left",
        run: snares_can_be_left,
    },
    Check {
        name: "hand-made tombs fit and can be answered",
        run: tombs_can_be_answered,
    },
];

/// The checks that hold a maze dealt by the generator to its profile. A
/// kept house is drawn by hand and has numbers of its own
/// ([`World::house_problems`]).
const DEALT_ONLY: &[&str] = &[
    "ways down are in range",
    "districts are in range",
    "rooms are in range",
    "the layout is healthy",
    "districts are joined",
    "danger rises",
    "gates are fair",
];

/// Every hand-made tomb sits in a socket of its size, can be walked
/// into from the rest of its level with tools, and has what answers it
/// lying inside it.
pub fn tombs_can_be_answered(world: &World, _: &FieldProfile) -> Vec<String> {
    world.tomb_problems()
}

/// A room that floods has doors to force and no slab to seal them, and
/// every lever stands by the slab it lifts.
pub fn snares_can_be_left(world: &World, _: &FieldProfile) -> Vec<String> {
    world.snare_problems()
}

/// Every puzzle vault is shut, and every part of its answer can be
/// walked to without opening it or any other: the painting, the altar
/// and each gift, both levers at a runner's distance.
pub fn puzzles_can_be_answered(world: &World, _: &FieldProfile) -> Vec<String> {
    world.puzzle_problems()
}

/// The fewest rooms a maze may have, as a share of what its profile
/// asks: the packer fills a district to about nine tenths of its count.
pub const ROOMS_LEAST_PERCENT: u32 = 85;

/// Open floor as a share of the districts' ground, in percent.
pub const OPEN_FLOOR: (u32, u32) = (28, 45);

/// Loops every district must have.
pub const LOOPS_A_DISTRICT: usize = 3;

/// The most corridor ends that lead nowhere, for every hundred rooms.
pub const DEAD_ENDS_PERCENT: usize = 15;

/// What is wrong with a field, if anything. Each line is one failure.
pub fn validate(world: &World, params: &FieldParams) -> Vec<String> {
    let c = content();
    let Some(profile) = c.profile(&params.profile) else {
        return vec![format!("no field profile \"{}\"", params.profile)];
    };
    let house = world.delve_here().is_some();
    CHECKS
        .iter()
        .filter(|check| !house || !DEALT_ONLY.contains(&check.name))
        .flat_map(|check| (check.run)(world, profile))
        .chain(world.house_problems())
        .chain(
            world
                .hexagon()
                .into_iter()
                .flat_map(|_| crate::wild::faults(world)),
        )
        .collect()
}

/// The maze part of a profile, when the field has its level.
fn maze_of<'a>(world: &World, profile: &'a FieldProfile) -> Option<&'a Maze> {
    profile.maze.as_ref().filter(|_| world.levels.len() > MAZE)
}

/// The count of mounds, marker stones among them.
pub fn mounds_in_range(world: &World, profile: &FieldProfile) -> Vec<String> {
    let markers = world
        .structures()
        .filter(|(_, s)| s.kind == StructureKind::MarkerStones)
        .count();
    let count = world.mounds().len() + markers;
    if count < profile.mounds.0 as usize || count > profile.mounds.1 as usize {
        return vec![format!(
            "{count} mounds, wanted {} to {}",
            profile.mounds.0, profile.mounds.1
        )];
    }
    Vec::new()
}

/// Every mound's mouth can be walked to from the head of the trail.
pub fn mounds_can_be_walked_to(world: &World, _: &FieldProfile) -> Vec<String> {
    let Some(trailhead) = world.camp().trailhead else {
        return vec!["no trail".to_string()];
    };
    let surface = &world.levels[SURFACE];
    let reached = flood(surface, &[(trailhead.x, trailhead.y)], |x, y| {
        world.is_passable(GridPos::new(SURFACE, x, y))
    });
    let mut wrong = Vec::new();
    for (n, (mouth, _)) in world.mounds().iter().enumerate() {
        let before = (mouth.y + 1) * surface.width + mouth.x;
        if !reached.get(before as usize).copied().unwrap_or(false) {
            wrong.push(format!("mound {n} cannot be walked to"));
        }
    }
    wrong
}

/// Every floor of a crypt can be reached from the foot of its way in,
/// once what is in the way is dealt with, and no crypt is smaller than
/// its mound promises.
pub fn crypts_are_whole(world: &World, _: &FieldProfile) -> Vec<String> {
    let c = content();
    let mut wrong = Vec::new();
    let crypts = &world.levels[CRYPTS];
    let mut mouths: Vec<(i32, i32)> = world.mounds().iter().map(|(m, _)| (m.x, m.y)).collect();
    // The graves nothing marks have a way in of their own.
    mouths.extend(world.engines.unmarked.iter().map(|u| (u.at.x, u.at.y)));
    let under = flood(crypts, &mouths, |x, y| crypts.tile(x, y).is_walkable());
    for y in 0..crypts.height {
        for x in 0..crypts.width {
            if crypts.tile(x, y).is_walkable() && !under[(y * crypts.width + x) as usize] {
                wrong.push(format!(
                    "floor at {x},{y} under mound {} is cut off",
                    crypts.zone(x, y)
                ));
            }
        }
    }
    for n in 0..world.mounds().len() {
        let Some(info) = world.mound_info(n) else {
            continue;
        };
        let size = &c.mounds.sizes[info.size as usize];
        if info.chambers < size.chambers.0 {
            wrong.push(format!(
                "mound {n}, a {}, has {} chambers",
                size.name, info.chambers
            ));
        }
    }
    wrong
}

/// The stairs from the crypts to lower chambers or a maze.
pub fn ways_down(world: &World) -> Vec<(i32, i32)> {
    let crypts = &world.levels[CRYPTS];
    let mut stairs = Vec::new();
    for y in 0..crypts.height {
        for x in 0..crypts.width {
            if crypts.tile(x, y) == Tile::StairsDown {
                stairs.push((x, y));
            }
        }
    }
    stairs
}

/// The holes in the moor that come out in the maze: where each lies.
pub fn pits(world: &World) -> Vec<(i32, i32)> {
    let Some(maze) = world.levels.get(MAZE) else {
        return Vec::new();
    };
    let foot_at = |x: i32, y: i32| {
        maze.cell(x, y).is_some_and(|c| {
            c.structures
                .iter()
                .any(|s| world.structure(*s).kind == StructureKind::ShaftFoot)
        })
    };
    world
        .structures()
        .filter(|(_, s)| {
            s.kind == StructureKind::Shaft && s.pos.level == SURFACE && foot_at(s.pos.x, s.pos.y)
        })
        .map(|(_, s)| (s.pos.x, s.pos.y))
        .collect()
}

/// As many ways down as the profile asks, each stair coming out on a
/// stair, three of them in the shallowest districts, and one of them a
/// pit open to the sky.
pub fn ways_down_in_range(world: &World, profile: &FieldProfile) -> Vec<String> {
    if world.is_lower_cairn_level(MAZE) {
        return crate::lower_cairns::validate(world);
    }
    let Some(maze) = maze_of(world, profile) else {
        return Vec::new();
    };
    let mut wrong = Vec::new();
    let level = &world.levels[MAZE];
    let stairs = ways_down(world);
    for &(x, y) in &stairs {
        if level.tile(x, y) != Tile::StairsUp {
            wrong.push(format!("the stair at {x},{y} comes down on nothing"));
        }
    }
    let pits = pits(world);
    if pits.is_empty() {
        wrong.push("no pit open to the sky".to_string());
    }
    for &(x, y) in &pits {
        if !level.tile(x, y).is_walkable() {
            wrong.push(format!("the pit at {x},{y} comes down on nothing"));
        }
    }
    let ways = stairs.len() + pits.len();
    let (least, most) = (maze.entrances.0 as usize, maze.entrances.1 as usize);
    if ways < least || ways > most {
        wrong.push(format!(
            "{ways} ways down to the maze, wanted {least} to {most}"
        ));
    }
    let shallowest = world.districts().iter().map(|d| d.tier).min().unwrap_or(1);
    let easy = stairs
        .iter()
        .filter(|(x, y)| {
            world
                .district_at(GridPos::new(MAZE, *x, *y))
                .is_some_and(|d| d.tier <= shallowest + 1)
        })
        .count();
    if easy < 3.min(least) {
        wrong.push(format!(
            "{easy} ways down into the shallow districts, wanted 3"
        ));
    }
    wrong
}

/// Every floor of the maze can be reached from a stair. Deep water is
/// in the way, not a wall: what lies beyond it counts as reached.
pub fn maze_can_be_reached(world: &World, profile: &FieldProfile) -> Vec<String> {
    if maze_of(world, profile).is_none() {
        return Vec::new();
    }
    let level = &world.levels[MAZE];
    let stairs = ways_down(world);
    let reached = flood(level, &stairs, |x, y| {
        level.tile(x, y).is_walkable() || level.tile(x, y) == Tile::Water { deep: true }
    });
    let mut lost = 0;
    for y in 0..level.height {
        for x in 0..level.width {
            if level.tile(x, y).is_walkable() && !reached[(y * level.width + x) as usize] {
                lost += 1;
            }
        }
    }
    if lost > 0 {
        return vec![format!("{lost} tiles of the maze cannot be reached")];
    }
    Vec::new()
}

/// As many districts as the profile asks, none of a theme more often
/// than the theme allows, none nearly empty.
pub fn districts_in_range(world: &World, profile: &FieldProfile) -> Vec<String> {
    let Some(maze) = maze_of(world, profile) else {
        return Vec::new();
    };
    let c = content();
    let mut wrong = Vec::new();
    let n = world.districts().len();
    if n < maze.districts.0 as usize || n > maze.districts.1 as usize {
        wrong.push(format!(
            "{n} districts, wanted {} to {}",
            maze.districts.0, maze.districts.1
        ));
    }
    for (i, theme) in c.themes.iter().enumerate() {
        let used = world
            .districts()
            .iter()
            .filter(|d| d.theme as usize == i)
            .count();
        if used > theme.max_per_field as usize {
            // The deep rings have fewer themes than districts. A theme
            // comes round again where every theme cut for a district's
            // tier is already at its limit, and that is no fault.
            let count = |n: usize| {
                world
                    .districts()
                    .iter()
                    .filter(|d| d.theme as usize == n)
                    .count()
            };
            let forced = world
                .districts()
                .iter()
                .filter(|d| d.theme as usize == i)
                .any(|d| {
                    c.themes.iter().enumerate().all(|(n, t)| {
                        t.tiers.0 > d.tier
                            || d.tier > t.tiers.1
                            || count(n) >= t.max_per_field as usize
                    })
                });
            if !forced {
                wrong.push(format!("{used} districts of {}", theme.id));
            }
        }
    }
    for (i, d) in world.districts().iter().enumerate() {
        let theme = d.theme();
        if d.rooms < theme.rooms.0 * 3 / 5 {
            wrong.push(format!(
                "district {i}, {}, has {} rooms of {} to {}",
                theme.id, d.rooms, theme.rooms.0, theme.rooms.1
            ));
        }
    }
    wrong
}

/// Rooms and side crypts of the whole maze.
pub fn rooms_in_range(world: &World, profile: &FieldProfile) -> Vec<String> {
    let Some(maze) = maze_of(world, profile) else {
        return Vec::new();
    };
    let mut wrong = Vec::new();
    let (rooms, cells) = world.districts().iter().fold((0u32, 0u32), |a, d| {
        (a.0 + d.rooms as u32, a.1 + d.side_crypts as u32)
    });
    let least = maze.rooms.0 as u32 * ROOMS_LEAST_PERCENT / 100;
    if rooms < least || rooms > maze.rooms.1 as u32 {
        wrong.push(format!("{rooms} rooms, wanted {least} to {}", maze.rooms.1));
    }
    let least = maze.side_crypts.0 as u32 * ROOMS_LEAST_PERCENT / 100;
    if cells < least || cells > maze.side_crypts.1 as u32 {
        wrong.push(format!(
            "{cells} side crypts, wanted {least} to {}",
            maze.side_crypts.1
        ));
    }
    wrong
}

/// What the floor of one district looks like, measured on its tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shape {
    /// Tiles a looter can stand on.
    pub open: u32,
    /// Blocks of rock the floor runs all the way round.
    pub loops: usize,
    /// Passages that stop at rock, with nothing laid at the end.
    pub dead_ends: usize,
}

/// A block of rock smaller than this is a pillar, not a loop.
const LOOP_LEAST: usize = 9;

/// Measures one district. `rect` is its cell: x, y, width, height.
pub fn shape(level: &Level, rect: (i32, i32, i32, i32)) -> Shape {
    let (x0, y0, w, h) = rect;
    let open_at = |x: i32, y: i32| {
        level.in_bounds(x, y)
            && (level.tile(x, y).is_walkable() || matches!(level.tile(x, y), Tile::Water { .. }))
    };
    // A finger of a burial hall stops at its grave, and leads there.
    let grave_at = |x: i32, y: i32| {
        [(0, 0), (0, -1), (1, 0), (0, 1), (-1, 0)]
            .iter()
            .any(|(dx, dy)| {
                level
                    .cell(x + dx, y + dy)
                    .is_some_and(|c| !c.structures.is_empty())
            })
    };
    let mut open = 0;
    let mut dead_ends = 0;
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            if !open_at(x, y) {
                continue;
            }
            open += 1;
            let around = (-1..=1)
                .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
                .filter(|d| *d != (0, 0) && open_at(x + d.0, y + d.1))
                .count();
            if around == 1
                && !matches!(level.tile(x, y), Tile::StairsUp | Tile::StairsDown)
                && !grave_at(x, y)
            {
                dead_ends += 1;
            }
        }
    }
    // Rock the floor goes round: pieces of what is not floor that do
    // not touch the edge of the cell.
    let idx = |x: i32, y: i32| ((y - y0) * w + (x - x0)) as usize;
    let mut seen = vec![false; (w * h) as usize];
    let mut loops = 0;
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            if open_at(x, y) || seen[idx(x, y)] {
                continue;
            }
            let mut stack = vec![(x, y)];
            seen[idx(x, y)] = true;
            let (mut size, mut edge) = (0, false);
            while let Some((cx, cy)) = stack.pop() {
                size += 1;
                if cx == x0 || cy == y0 || cx == x0 + w - 1 || cy == y0 + h - 1 {
                    edge = true;
                }
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (nx, ny) = (cx + dx, cy + dy);
                        if nx < x0 || ny < y0 || nx >= x0 + w || ny >= y0 + h {
                            continue;
                        }
                        if !open_at(nx, ny) && !seen[idx(nx, ny)] {
                            seen[idx(nx, ny)] = true;
                            stack.push((nx, ny));
                        }
                    }
                }
            }
            if !edge && size >= LOOP_LEAST {
                loops += 1;
            }
        }
    }
    Shape {
        open,
        loops,
        dead_ends,
    }
}

/// Loops in every district, few passages that stop at rock outside the
/// old diggings, and floor neither sparse nor crowded.
pub fn layout_is_healthy(world: &World, profile: &FieldProfile) -> Vec<String> {
    let Some(maze) = maze_of(world, profile) else {
        return Vec::new();
    };
    let mut wrong = Vec::new();
    let level = &world.levels[MAZE];
    let (mut open, mut ground, mut loops, mut ends, mut rooms) = (0u32, 0u32, 0, 0, 0usize);
    for (i, d) in world.districts().iter().enumerate() {
        let s = shape(level, d.rect);
        if s.loops < LOOPS_A_DISTRICT {
            wrong.push(format!("district {i} has {} loops", s.loops));
        }
        open += s.open;
        ground += (d.rect.2 * d.rect.3) as u32;
        loops += s.loops;
        // Blind headings are what old diggings are made of.
        if !matches!(d.theme().layout, Layout::CaveWalk { .. }) {
            ends += s.dead_ends;
        }
        rooms += d.rooms as usize;
    }
    if loops < maze.min_loops as usize {
        wrong.push(format!(
            "{loops} loops in the maze, wanted {}",
            maze.min_loops
        ));
    }
    if ends * 100 > rooms * DEAD_ENDS_PERCENT {
        wrong.push(format!("{ends} dead ends among {rooms} rooms"));
    }
    let share = open * 100 / ground.max(1);
    if share < OPEN_FLOOR.0 || share > OPEN_FLOOR.1 {
        wrong.push(format!(
            "{share} percent of the maze is open floor, wanted {} to {}",
            OPEN_FLOOR.0, OPEN_FLOOR.1
        ));
    }
    wrong
}

/// Tiles two districts lie side by side for that make them neighbours
/// whatever way the border between them strays.
const SURE_BORDER: i32 = 40;

/// Two to four ways out of every district that has two neighbours, and
/// every link runs both ways.
pub fn districts_are_joined(world: &World, profile: &FieldProfile) -> Vec<String> {
    if maze_of(world, profile).is_none() {
        return Vec::new();
    }
    let ds = world.districts();
    let mut wrong = Vec::new();
    // Borders are uneven, and only the rectangles about each district
    // are kept: two are neighbours for certain when they meet along a
    // good length of a side.
    let beside = |a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)| {
        let over_x = (a.0 + a.2).min(b.0 + b.2) - a.0.max(b.0);
        let over_y = (a.1 + a.3).min(b.1 + b.3) - a.1.max(b.1);
        over_x.min(over_y) >= -8 && over_x.max(over_y) >= SURE_BORDER
    };
    for (i, d) in ds.iter().enumerate() {
        let neighbours = ds
            .iter()
            .enumerate()
            .filter(|(j, o)| *j != i && beside(d.rect, o.rect))
            .count();
        let least = neighbours.min(2);
        if d.links.len() < least || d.links.len() > 4 {
            wrong.push(format!(
                "district {i} has {} ways out, wanted {least} to 4",
                d.links.len()
            ));
        }
        for l in &d.links {
            let back = ds
                .get(*l as usize)
                .is_some_and(|o| o.links.contains(&(i as u8)));
            if !back {
                wrong.push(format!("the way from district {i} to {l} has no way back"));
            }
        }
    }
    wrong
}

/// The district under the trail is the shallowest, the farthest is the
/// deepest, and no link crosses more than one tier.
pub fn danger_rises(world: &World, profile: &FieldProfile) -> Vec<String> {
    if maze_of(world, profile).is_none() {
        return Vec::new();
    }
    let ds = world.districts();
    let mut wrong = Vec::new();
    let Some(first) = ds.iter().position(|d| d.steps == 0) else {
        return vec!["no first district".to_string()];
    };
    let (low, high) = ds
        .iter()
        .fold((u8::MAX, 0), |a, d| (a.0.min(d.tier), a.1.max(d.tier)));
    if ds[first].tier != low {
        wrong.push(format!(
            "the first district is tier {}, the shallowest is {low}",
            ds[first].tier
        ));
    }
    if let Some(far) = ds.iter().max_by_key(|d| d.steps) {
        if far.tier != high {
            wrong.push(format!(
                "the farthest district is tier {}, the deepest is {high}",
                far.tier
            ));
        }
    }
    for (i, d) in ds.iter().enumerate() {
        for l in &d.links {
            let Some(o) = ds.get(*l as usize) else {
                continue;
            };
            if (o.tier as i32 - d.tier as i32).abs() > 1 {
                wrong.push(format!(
                    "districts {i} and {l} are joined across tiers {} and {}",
                    d.tier, o.tier
                ));
            }
            // Going on from the trail never gets easier.
            if o.steps > d.steps && o.tier < d.tier {
                wrong.push(format!(
                    "district {l} lies beyond district {i} and is shallower"
                ));
            }
        }
    }
    wrong
}

/// Every way between two districts has its gate, the ways that must be
/// open take no more than common tools, they reach every district, and
/// a few of the others are hidden.
pub fn gates_are_fair(world: &World, profile: &FieldProfile) -> Vec<String> {
    let Some(maze) = maze_of(world, profile) else {
        return Vec::new();
    };
    let ds = world.districts();
    let gates = world.gates();
    let mut wrong = Vec::new();
    let links: usize = ds.iter().map(|d| d.links.len()).sum::<usize>() / 2;
    if gates.len() != links {
        wrong.push(format!("{} gates on {links} ways", gates.len()));
    }
    // The districts the fair gates of the tree join, from the first.
    let mut reached = vec![false; ds.len()];
    if let Some(first) = ds.iter().position(|d| d.steps == 0) {
        reached[first] = true;
    }
    loop {
        let mut grew = false;
        for g in gates.iter().filter(|g| g.tree && g.kind.is_fair()) {
            let (a, b) = (g.between.0 as usize, g.between.1 as usize);
            if a < ds.len() && b < ds.len() && reached[a] != reached[b] {
                reached[a] = true;
                reached[b] = true;
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    for (i, r) in reached.iter().enumerate() {
        if !r {
            wrong.push(format!(
                "district {i} cannot be reached with a pickaxe, a shovel, a crowbar and a rope"
            ));
        }
    }
    for g in gates.iter().filter(|g| g.tree && !g.kind.is_fair()) {
        wrong.push(format!(
            "a way that must be open, between districts {} and {}, has a {}",
            g.between.0,
            g.between.1,
            g.kind.id()
        ));
    }
    let hidden = gates
        .iter()
        .filter(|g| g.kind == crate::maze::GateKind::SecretDoor)
        .count();
    let most = (links * maze.secret_links.1 as usize).div_ceil(100).max(1);
    if hidden == 0 || hidden > most {
        wrong.push(format!(
            "{hidden} hidden ways among {links}, wanted 1 to {most}"
        ));
    }
    wrong
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::generate;
    use crate::tile::WallPiece;
    use std::sync::OnceLock;

    /// One sound field for every test to break in its own way.
    fn field() -> World {
        static FIELD: OnceLock<World> = OnceLock::new();
        FIELD
            .get_or_init(|| generate(11, &FieldParams::default()))
            .clone()
    }

    fn profile() -> &'static FieldProfile {
        content().profile(&FieldParams::default().profile).unwrap()
    }

    fn wall() -> Tile {
        Tile::Wall(WallPiece::Horizontal(0))
    }

    #[test]
    fn a_sound_field_passes_every_check() {
        let w = field();
        for check in CHECKS {
            assert_eq!(
                (check.run)(&w, profile()),
                Vec::<String>::new(),
                "{}",
                check.name
            );
        }
        assert!(validate(&w, &FieldParams::default()).is_empty());
        let other = FieldParams {
            profile: "no such field".to_string(),
            ..FieldParams::default()
        };
        assert_eq!(validate(&w, &other).len(), 1);
    }

    #[test]
    fn too_few_mounds_are_counted() {
        let mut w = field();
        w.mounds.truncate(20);
        let wrong = mounds_in_range(&w, profile());
        assert_eq!(wrong.len(), 1, "{wrong:?}");
        assert!(wrong[0].contains("mounds"));
    }

    #[test]
    fn a_mound_ringed_by_bog_cannot_be_walked_to() {
        let mut w = field();
        let (mouth, _) = w.mounds()[5];
        for dx in -1..=1 {
            w.levels[SURFACE].set_tile(mouth.x + dx, mouth.y + 1, Tile::Bog { variant: 0 });
        }
        w.levels[SURFACE].set_tile(mouth.x, mouth.y + 1, Tile::Bog { variant: 0 });
        let wrong = mounds_can_be_walked_to(&w, profile());
        assert_eq!(wrong, vec!["mound 5 cannot be walked to".to_string()]);
    }

    #[test]
    fn a_walled_off_chamber_breaks_its_crypt() {
        let mut w = field();
        // Wall up everything around the foot of the first mound's way in
        // but the foot itself: the rest of the crypt is cut off.
        let (mouth, _) = w.mounds()[0];
        for (dx, dy) in [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ] {
            w.levels[CRYPTS].set_tile(mouth.x + dx, mouth.y + dy, wall());
        }
        let wrong = crypts_are_whole(&w, profile());
        assert!(wrong.iter().any(|l| l.contains("is cut off")), "{wrong:?}");
        // A mound that promises more chambers than it has is told too.
        let mut w = field();
        w.mound_info[0].chambers = 0;
        let wrong = crypts_are_whole(&w, profile());
        assert!(wrong.iter().any(|l| l.starts_with("mound 0")), "{wrong:?}");
    }

    #[test]
    fn missing_and_broken_stairs_are_counted() {
        let mut w = field();
        let stairs = ways_down(&w);
        // One stair that comes down on rock.
        let (x, y) = stairs[0];
        w.levels[MAZE].set_tile(x, y, wall());
        let wrong = ways_down_in_range(&w, profile());
        assert!(
            wrong.iter().any(|l| l.contains("comes down on nothing")),
            "{wrong:?}"
        );
        // Too few of them.
        let mut w = field();
        for &(x, y) in &stairs[2..] {
            w.levels[CRYPTS].set_tile(x, y, Tile::StoneFloor { variant: 0 });
        }
        let wrong = ways_down_in_range(&w, profile());
        assert!(
            wrong.iter().any(|l| l.starts_with("3 ways down")),
            "{wrong:?}"
        );
        // No hole in the moor.
        let mut w = field();
        let (x, y) = pits(&w)[0];
        let foot = w.levels[MAZE].cell(x, y).unwrap().structures[0];
        w.structures[foot.0 as usize].kind = StructureKind::Statue;
        let wrong = ways_down_in_range(&w, profile());
        assert!(
            wrong.contains(&"no pit open to the sky".to_string()),
            "{wrong:?}"
        );
    }

    #[test]
    fn an_unfair_gate_on_a_way_that_must_be_open_is_told() {
        use crate::maze::GateKind;
        let mut w = field();
        let n = w.gates.iter().position(|g| g.tree).unwrap();
        w.gates[n].kind = GateKind::Portcullis;
        let wrong = gates_are_fair(&w, profile());
        assert!(
            wrong.iter().any(|l| l.ends_with("has a portcullis")),
            "{wrong:?}"
        );
        assert!(
            wrong.iter().any(|l| l.contains("cannot be reached with")),
            "{wrong:?}"
        );

        let mut w = field();
        w.gates.pop();
        let wrong = gates_are_fair(&w, profile());
        assert!(wrong.iter().any(|l| l.contains(" gates on ")), "{wrong:?}");

        let mut w = field();
        for g in w.gates.iter_mut() {
            if g.kind == GateKind::SecretDoor {
                g.kind = GateKind::Archway;
            }
        }
        let wrong = gates_are_fair(&w, profile());
        assert!(
            wrong.iter().any(|l| l.starts_with("0 hidden ways")),
            "{wrong:?}"
        );
    }

    #[test]
    fn floor_behind_a_wall_cannot_be_reached() {
        let mut w = field();
        // A room of floor in the rock at the corner of the level, where
        // no district is.
        w.levels[MAZE].set_tile(1, 1, Tile::StoneFloor { variant: 0 });
        w.levels[MAZE].set_tile(2, 1, Tile::StoneFloor { variant: 0 });
        let wrong = maze_can_be_reached(&w, profile());
        assert_eq!(
            wrong,
            vec!["2 tiles of the maze cannot be reached".to_string()]
        );
    }

    #[test]
    fn a_missing_or_empty_district_is_told() {
        let mut w = field();
        w.districts.truncate(4);
        let wrong = districts_in_range(&w, profile());
        assert!(
            wrong.iter().any(|l| l.starts_with("4 districts")),
            "{wrong:?}"
        );

        let mut w = field();
        w.districts[2].rooms = 3;
        let wrong = districts_in_range(&w, profile());
        assert!(
            wrong.iter().any(|l| l.starts_with("district 2")),
            "{wrong:?}"
        );

        // A theme used more often than it allows.
        let mut w = field();
        let rare = content()
            .themes
            .iter()
            .position(|t| t.max_per_field == 1)
            .expect("a theme allowed once") as u8;
        for d in w.districts.iter_mut().take(3) {
            d.theme = rare;
            d.rooms = 60;
        }
        let wrong = districts_in_range(&w, profile());
        assert!(
            wrong.iter().any(|l| l.contains(" districts of ")),
            "{wrong:?}"
        );
    }

    #[test]
    fn too_few_rooms_and_side_crypts_are_counted() {
        let mut w = field();
        for d in w.districts.iter_mut() {
            d.rooms /= 2;
            d.side_crypts /= 3;
        }
        let wrong = rooms_in_range(&w, profile());
        assert_eq!(wrong.len(), 2, "{wrong:?}");
        assert!(wrong[0].contains("rooms") && wrong[1].contains("side crypts"));
    }

    #[test]
    fn a_shape_is_measured_on_its_tiles() {
        // A ring of floor round a block of nine, with a stub off it.
        let mut level = Level::new(12, 12);
        for i in 2..=6 {
            for (x, y) in [(i, 2), (i, 6), (2, i), (6, i)] {
                level.set_tile(x, y, Tile::StoneFloor { variant: 0 });
            }
        }
        for x in 7..=9 {
            level.set_tile(x, 4, Tile::StoneFloor { variant: 0 });
        }
        let s = shape(&level, (0, 0, 12, 12));
        assert_eq!(
            s,
            Shape {
                open: 19,
                loops: 1,
                dead_ends: 1
            }
        );
        // A pillar in a room is not a loop.
        let mut level = Level::new(12, 12);
        for y in 2..=6 {
            for x in 2..=6 {
                level.set_tile(x, y, Tile::StoneFloor { variant: 0 });
            }
        }
        level.set_tile(4, 4, Tile::Pillar);
        assert_eq!(shape(&level, (0, 0, 12, 12)).loops, 0);
    }

    #[test]
    fn a_district_of_nothing_but_dead_ends_is_unhealthy() {
        let mut w = field();
        // Fill one district with rock but for a comb of blind passages.
        let rect = w.districts()[0].rect;
        for y in rect.1..rect.1 + rect.3 {
            for x in rect.0..rect.0 + rect.2 {
                let comb = (x - rect.0) % 2 == 0 && (y - rect.1) % 8 != 0;
                let tile = if comb {
                    Tile::StoneFloor { variant: 0 }
                } else {
                    wall()
                };
                w.levels[MAZE].set_tile(x, y, tile);
            }
        }
        let wrong = layout_is_healthy(&w, profile());
        assert!(
            wrong.iter().any(|l| l == "district 0 has 0 loops"),
            "{wrong:?}"
        );
        assert!(wrong.iter().any(|l| l.contains("dead ends")), "{wrong:?}");

        // A maze of solid floor is too open.
        let mut w = field();
        let (lw, lh) = (w.levels[MAZE].width, w.levels[MAZE].height);
        for y in 0..lh {
            for x in 0..lw {
                w.levels[MAZE].set_tile(x, y, Tile::StoneFloor { variant: 0 });
            }
        }
        let wrong = layout_is_healthy(&w, profile());
        assert!(
            wrong
                .iter()
                .any(|l| l.contains("percent of the maze is open floor")),
            "{wrong:?}"
        );
    }

    #[test]
    fn a_district_hanging_by_one_link_or_a_one_way_link_is_told() {
        let mut w = field();
        // One with a way out to spare.
        let n = w
            .districts()
            .iter()
            .position(|d| d.links.len() >= 2)
            .expect("a district with two ways out");
        let other = w.districts[n].links[0];
        w.districts[n].links.truncate(1);
        let wrong = districts_are_joined(&w, profile());
        assert!(
            wrong
                .iter()
                .any(|l| l.starts_with(&format!("district {n} has 1 ways out"))),
            "{wrong:?}"
        );
        let mut w = field();
        w.districts[other as usize]
            .links
            .retain(|l| *l as usize != n);
        let wrong = districts_are_joined(&w, profile());
        assert!(
            wrong.iter().any(|l| l.contains("has no way back")),
            "{wrong:?}"
        );
    }

    #[test]
    fn danger_that_falls_or_jumps_is_told() {
        let mut w = field();
        let first = w.districts().iter().position(|d| d.steps == 0).unwrap();
        w.districts[first].tier = 4;
        let wrong = danger_rises(&w, profile());
        assert!(
            wrong
                .iter()
                .any(|l| l.starts_with("the first district is tier 4")),
            "{wrong:?}"
        );
        assert!(
            wrong.iter().any(|l| l.contains("joined across tiers")),
            "{wrong:?}"
        );
        assert!(
            wrong.iter().any(|l| l.contains("is shallower")),
            "{wrong:?}"
        );

        let mut w = field();
        let far = (0..w.districts.len())
            .max_by_key(|i| w.districts[*i].steps)
            .unwrap();
        w.districts[far].tier = 0;
        let wrong = danger_rises(&w, profile());
        assert!(
            wrong
                .iter()
                .any(|l| l.starts_with("the farthest district is tier 0")),
            "{wrong:?}"
        );
    }
}
