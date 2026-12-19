//! The maze under a field: districts on a coarse grid, each laid out by
//! its theme's recipe, filled with rooms from stamps, and linked to its
//! neighbours.
//!
//! The maze is the third level of a maze field and shares the field's
//! grid, so the stair in a mound's crypt comes down on the same tile.
//! Building runs in this order: the district grid, links, tiers and
//! themes are planned before any mound is raised, so that the mounds
//! that lead down can be chosen; then, once the crypts stand, each
//! district gets the landings under its stairs, its corridors, the ways
//! to its neighbours, and its rooms and side crypts.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::actor::ActorKind;
use crate::data::pick;
use crate::entity::StructureKind;
use crate::field::{
    self, free_beside, hang, open_up, populate, stamp_fits, Chamber, Fill, Opening, Site, CARVED,
};
use crate::geom::GridPos;
use crate::loot::{Rank, TombState};
use crate::rng::Rng;
use crate::stamp::{self, content, DistrictTheme, Layout, Maze, Role, Stamp};
use crate::tile::{Tile, WallPiece};
use crate::world::{Event, World};

/// The level the maze is on.
pub const MAZE: usize = 2;

/// Rock left standing at the edge of a district's cell. Only the links
/// between districts cross it.
const EDGE: i32 = 3;

/// Ground no district may cut: the rock between them.
const ROCK: u16 = u16::MAX - 1;

/// One district of a maze, as the game keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct District {
    /// Index into the themes of the content data.
    pub theme: u8,
    pub name: String,
    pub tier: u8,
    /// The cell of the coarse grid: x, y, width, height in tiles.
    pub rect: (i32, i32, i32, i32),
    pub rooms: u16,
    pub side_crypts: u16,
    pub lairs: u8,
    /// How many links lie between it and the district under the trail.
    pub steps: u8,
    /// The districts this one is joined to.
    pub links: Vec<u8>,
    /// Whether the looter has set foot in it.
    pub visited: bool,
}

impl District {
    pub fn theme(&self) -> &'static DistrictTheme {
        &content().themes[self.theme as usize]
    }
}

/// A district before anything is cut.
#[derive(Debug, Clone)]
pub(crate) struct CellPlan {
    pub rect: (i32, i32, i32, i32),
    pub tier: u8,
    pub theme: usize,
    /// Links between it and the first district.
    pub steps: u8,
}

/// The maze before anything is cut.
#[derive(Debug, Clone)]
pub(crate) struct MazePlan {
    pub cells: Vec<CellPlan>,
    pub links: Vec<(usize, usize)>,
    /// The district nearest the trail, where the tiers begin.
    pub start: usize,
}

impl MazePlan {
    /// The district whose cell holds a tile with `inset` tiles to spare.
    pub fn cell_at(&self, x: i32, y: i32, inset: i32) -> Option<usize> {
        self.cells.iter().position(|c| {
            let (cx, cy, cw, ch) = c.rect;
            x >= cx + inset && y >= cy + inset && x < cx + cw - inset && y < cy + ch - inset
        })
    }
}

/// Lays the districts out on the coarse grid, joins them, and deals
/// each a tier by its distance from the trail and a theme for its tier.
pub(crate) fn plan(
    rng: &mut Rng,
    maze: &Maze,
    size: (i32, i32),
    tiers: (u8, u8),
    trail_x: i32,
) -> MazePlan {
    let cell = maze.district_cell as i32;
    let (cols, rows) = ((size.0 / cell).max(1), (size.1 / cell).max(1));
    let (off_x, off_y) = ((size.0 - cols * cell) / 2, (size.1 - rows * cell) / 2);
    let all = (cols * rows) as usize;
    let count = (rng.range(maze.districts.0 as i32, maze.districts.1 as i32) as usize).min(all);
    let at = |i: usize| (i as i32 % cols, i as i32 / cols);
    let beside = |a: usize, b: usize| {
        let ((ax, ay), (bx, by)) = (at(a), at(b));
        (ax - bx).abs() + (ay - by).abs() == 1
    };
    // The trail comes in from the south: the first district is the one
    // under its head.
    let start_col = ((trail_x - off_x) / cell).clamp(0, cols - 1);
    let start_cell = ((rows - 1) * cols + start_col) as usize;

    // Leave cells out, never the first and never so that the rest fall
    // apart.
    let mut kept: Vec<bool> = vec![true; all];
    let joined = |kept: &[bool]| {
        let mut seen = vec![false; all];
        let mut stack = vec![start_cell];
        seen[start_cell] = true;
        while let Some(a) = stack.pop() {
            for b in 0..all {
                if kept[b] && !seen[b] && beside(a, b) {
                    seen[b] = true;
                    stack.push(b);
                }
            }
        }
        (0..all).all(|i| !kept[i] || seen[i])
    };
    let mut left = all;
    let mut tries = 0;
    while left > count && tries < 200 {
        tries += 1;
        let i = rng.below_incl(all as u32 - 1) as usize;
        if !kept[i] || i == start_cell {
            continue;
        }
        kept[i] = false;
        if joined(&kept) {
            left -= 1;
        } else {
            kept[i] = true;
        }
    }
    let ids: Vec<usize> = (0..all).filter(|i| kept[*i]).collect();
    let start = ids.iter().position(|i| *i == start_cell).unwrap_or(0);

    // A spanning tree grown from the first district, then more links.
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for a in 0..ids.len() {
        for b in a + 1..ids.len() {
            if beside(ids[a], ids[b]) {
                pairs.push((a, b));
            }
        }
    }
    let mut links: Vec<(usize, usize)> = Vec::new();
    let mut inside = vec![false; ids.len()];
    inside[start] = true;
    loop {
        let frontier: Vec<(usize, usize)> = pairs
            .iter()
            .copied()
            .filter(|(a, b)| inside[*a] != inside[*b])
            .collect();
        if frontier.is_empty() {
            break;
        }
        let (a, b) = frontier[rng.below_incl(frontier.len() as u32 - 1) as usize];
        inside[a] = true;
        inside[b] = true;
        links.push((a, b));
    }
    let extra =
        links.len() as i32 * rng.range(maze.extra_links.0 as i32, maze.extra_links.1 as i32) / 100;
    let mut spare: Vec<(usize, usize)> = pairs
        .iter()
        .copied()
        .filter(|p| !links.contains(p))
        .collect();
    for _ in 0..extra {
        if spare.is_empty() {
            break;
        }
        let i = rng.below_incl(spare.len() as u32 - 1) as usize;
        links.push(spare.swap_remove(i));
    }

    // No district hangs by a single way in if it has a second neighbour.
    for a in 0..ids.len() {
        let degree = links.iter().filter(|(x, y)| *x == a || *y == a).count();
        if degree >= 2 {
            continue;
        }
        let own: Vec<usize> = (0..spare.len())
            .filter(|i| spare[*i].0 == a || spare[*i].1 == a)
            .collect();
        if !own.is_empty() {
            let i = own[rng.below_incl(own.len() as u32 - 1) as usize];
            links.push(spare.swap_remove(i));
        }
    }

    // Tiers by how many links lie between a district and the first.
    let mut far = vec![u32::MAX; ids.len()];
    far[start] = 0;
    let mut queue = VecDeque::from([start]);
    while let Some(a) = queue.pop_front() {
        for &(x, y) in &links {
            let b = if x == a {
                y
            } else if y == a {
                x
            } else {
                continue;
            };
            if far[b] == u32::MAX {
                far[b] = far[a] + 1;
                queue.push_back(b);
            }
        }
    }
    let farthest = far
        .iter()
        .copied()
        .filter(|d| *d != u32::MAX)
        .max()
        .unwrap_or(0)
        .max(1);
    let span = tiers.1.saturating_sub(tiers.0) as u32;
    let tier_of =
        |d: u32| tiers.0 + ((d.min(farthest) * span * 2 + farthest) / (farthest * 2)) as u8;

    // Themes, the shallowest districts first, no theme more often than
    // it allows.
    let themes = &content().themes;
    let mut used = vec![0u8; themes.len()];
    let mut order: Vec<usize> = (0..ids.len()).collect();
    order.sort_by_key(|i| far[*i]);
    let mut dealt = vec![0usize; ids.len()];
    for i in order {
        let tier = tier_of(far[i]);
        let fits = |t: &DistrictTheme| t.tiers.0 <= tier && tier <= t.tiers.1;
        let mut table: Vec<(usize, u32)> = themes
            .iter()
            .enumerate()
            .filter(|(n, t)| fits(t) && used[*n] < t.max_per_field)
            .map(|(n, t)| (n, t.weight.max(1)))
            .collect();
        if table.is_empty() {
            // Nothing left at this tier: the nearest in depth that is.
            let gap = |t: &DistrictTheme| {
                (t.tiers.0 as i32 - tier as i32)
                    .max(tier as i32 - t.tiers.1 as i32)
                    .max(0)
            };
            let spare: Vec<usize> = (0..themes.len())
                .filter(|n| used[*n] < themes[*n].max_per_field)
                .collect();
            let pool = if spare.is_empty() {
                (0..themes.len()).collect()
            } else {
                spare
            };
            let least = pool.iter().map(|n| gap(&themes[*n])).min().unwrap_or(0);
            table = pool
                .into_iter()
                .filter(|n| gap(&themes[*n]) == least)
                .map(|n| (n, themes[n].weight.max(1)))
                .collect();
        }
        let theme = pick(rng, &table);
        used[theme] += 1;
        dealt[i] = theme;
    }

    let cells = ids
        .iter()
        .enumerate()
        .map(|(n, i)| {
            let (gx, gy) = at(*i);
            CellPlan {
                rect: (off_x + gx * cell, off_y + gy * cell, cell, cell),
                tier: tier_of(far[n]).clamp(1, 5),
                theme: dealt[n],
                steps: far[n].min(250) as u8,
            }
        })
        .collect();
    MazePlan {
        cells,
        links,
        start,
    }
}

/// A straight run of corridor, in tiles of the level.
#[derive(Debug, Clone, Copy)]
struct Run {
    from: (i32, i32),
    to: (i32, i32),
    width: i32,
    /// Standing water: the walk is waded.
    wet: bool,
}

/// The corridors of a district before rooms: its recipe turned into
/// runs inside the cell's inner square of side `s`, with `o` its corner.
fn skeleton(rng: &mut Rng, theme: &DistrictTheme, o: (i32, i32), s: i32) -> Vec<Run> {
    let main = theme.corridors.main_width.max(1) as i32;
    let side = theme.corridors.width.max(1) as i32;
    let turned = rng.percent(50);
    let mut runs: Vec<Run> = Vec::new();
    let mut add = |a: (i32, i32), b: (i32, i32), width: i32, wet: bool| {
        let clamp = |v: i32| v.clamp(1, s - 2 - width);
        let (a, b) = ((clamp(a.0), clamp(a.1)), (clamp(b.0), clamp(b.1)));
        let (a, b) = if turned {
            ((a.1, a.0), (b.1, b.0))
        } else {
            (a, b)
        };
        runs.push(Run {
            from: (o.0 + a.0.min(b.0), o.1 + a.1.min(b.1)),
            to: (o.0 + a.0.max(b.0), o.1 + a.1.max(b.1)),
            width,
            wet,
        });
    };
    let pair = |rng: &mut Rng, p: (u8, u8)| rng.range(p.0 as i32, p.1.max(p.0) as i32);
    let mid = s / 2;
    match &theme.layout {
        Layout::Spine {
            spines,
            cross_every,
            ..
        } => {
            let n = pair(rng, *spines).max(1);
            let every = pair(rng, *cross_every).max(6);
            let ys: Vec<i32> = (0..n).map(|i| s * (i + 1) / (n + 1)).collect();
            for &y in &ys {
                add((2, y), (s - 3, y), main, false);
            }
            for w in ys.windows(2) {
                let mut x = every / 2 + rng.range(0, 4);
                let mut any = false;
                while x < s - 4 {
                    if !any || rng.percent(70) {
                        add((x, w[0]), (x, w[1]), side, false);
                        any = true;
                    }
                    x += every;
                }
            }
        }
        Layout::Galleries {
            galleries,
            length,
            crossings,
        } => {
            let n = pair(rng, *galleries).max(2);
            let len = (pair(rng, *length) + 16).min(s - 6);
            let x0 = (s - len) / 2;
            let ys: Vec<i32> = (0..n).map(|i| s * (i + 1) / (n + 1)).collect();
            for &y in &ys {
                add((x0, y), (x0 + len, y), main, false);
            }
            // Joined at one end like the teeth of a comb.
            add((x0, ys[0]), (x0, ys[n as usize - 1]), main, false);
            let c = pair(rng, *crossings).max(1);
            for i in 0..c {
                let x = x0 + len * (i + 1) / (c + 1) + rng.range(-2, 2);
                add((x, ys[0]), (x, ys[n as usize - 1]), side, false);
            }
        }
        Layout::HallAndRooms { halls, reach } => {
            let n = pair(rng, *halls).max(1);
            let mut hubs = Vec::new();
            for i in 0..n {
                let x = mid + (i * 2 - (n - 1)) * 11 + rng.range(-3, 3);
                hubs.push((x, mid + rng.range(-10, 10)));
            }
            for w in hubs.windows(2) {
                add(w[0], (w[1].0, w[0].1), main, false);
                add((w[1].0, w[0].1), w[1], main, false);
            }
            for &(x, y) in &hubs {
                for (dx, dy) in stamp::DIR4 {
                    let r = pair(rng, *reach) + 14;
                    add((x, y), (x + dx * r, y + dy * r), side, false);
                    // A walk across the arm's end, for rooms to stand on.
                    let t = r / 2;
                    let end = (x + dx * r, y + dy * r);
                    add(
                        (end.0 - dy * t, end.1 - dx * t),
                        (end.0 + dy * t, end.1 + dx * t),
                        side,
                        false,
                    );
                }
            }
        }
        Layout::Ring { rings, radius } => {
            let n = pair(rng, *rings).max(1);
            let step = pair(rng, *radius).min((mid - 4) / n);
            let outer = step * n;
            for i in 1..=n {
                let r = step * i;
                add((mid - r, mid - r), (mid + r, mid - r), main, false);
                add((mid - r, mid + r), (mid + r, mid + r), main, false);
                add((mid - r, mid - r), (mid - r, mid + r), main, false);
                add(
                    (mid + r, mid - r),
                    (mid + r, mid + r + main - 1),
                    main,
                    false,
                );
            }
            for (dx, dy) in stamp::DIR4 {
                add(
                    (mid, mid),
                    (mid + dx * outer, mid + dy * outer),
                    side,
                    false,
                );
            }
        }
        Layout::Axial {
            axis_length,
            side_pairs,
        } => {
            let len = (pair(rng, *axis_length) + 14).min(s - 6);
            let y0 = (s - len) / 2;
            add((mid, y0), (mid, y0 + len), main, false);
            let n = pair(rng, *side_pairs).max(1);
            for i in 0..n {
                let y = y0 + len * (i + 1) / (n + 1);
                let r = rng.range(14, 26);
                add((mid - r, y), (mid + r, y), side, false);
            }
        }
        Layout::Causeways { water, .. } => {
            let lines = [s / 5, mid, s * 4 / 5];
            let wet = pair(rng, *water) as u32;
            // The walks across stay dry, and so does the middle one down:
            // every room keeps a way that needs no wading.
            for y in lines {
                add((2, y), (s - 3, y), main, false);
            }
            for x in lines {
                for w in [
                    (2, lines[0]),
                    (lines[0], lines[1]),
                    (lines[1], lines[2]),
                    (lines[2], s - 3),
                ] {
                    let flooded = x != mid && rng.percent(wet + 25);
                    add((x, w.0), (x, w.1), main, flooded);
                }
            }
        }
        Layout::Courts {
            avenue_width,
            courts,
        } => {
            let width = pair(rng, *avenue_width).max(2);
            add((2, mid), (s - 3, mid), width, false);
            let n = pair(rng, *courts).max(2);
            for i in 0..n {
                let x = s * (i + 1) / (n + 1);
                let r = rng.range(10, 18);
                let up = i % 2 == 0;
                add(
                    (x, mid),
                    (x, if up { mid - r } else { mid + r + width - 1 }),
                    side,
                    false,
                );
                let t = rng.range(6, 12);
                let end = if up { mid - r } else { mid + r + width - 1 };
                add((x - t, end), (x + t, end), side, false);
            }
        }
        Layout::CaveWalk { dug, .. } => {
            // Tunnels that wander: each sets off from somewhere on one
            // already dug.
            let want = (s * s * pair(rng, *dug) / 100 / 3).min(620);
            let mut ends = vec![(mid, mid)];
            let mut length = 0;
            let mut guard = 0;
            while length < want && guard < 2000 {
                guard += 1;
                let from = ends[rng.below_incl(ends.len() as u32 - 1) as usize];
                let (dx, dy) = stamp::DIR4[rng.below_incl(3) as usize];
                let reach = rng.range(4, 11);
                let to = (
                    (from.0 + dx * reach).clamp(3, s - 4),
                    (from.1 + dy * reach).clamp(3, s - 4),
                );
                if to == from {
                    continue;
                }
                add(from, to, 1, false);
                length += (to.0 - from.0).abs() + (to.1 - from.1).abs();
                ends.push(to);
            }
        }
    }
    runs
}

/// What is known of the maze level while it is cut.
struct Cutter {
    /// Who may cut each tile: 0 nobody yet, a zone, `ROCK` or `CARVED`.
    taken: Vec<u16>,
    /// Corridor floor, as against the floor of rooms.
    corridor: Vec<bool>,
    w: i32,
    h: i32,
}

impl Cutter {
    fn i(&self, x: i32, y: i32) -> usize {
        (y * self.w + x) as usize
    }

    fn inside(&self, x: i32, y: i32) -> bool {
        x >= 1 && y >= 1 && x < self.w - 1 && y < self.h - 1
    }

    /// Cuts one tile of corridor if the district may cut there.
    fn floor(&mut self, world: &mut World, zone: u16, x: i32, y: i32, tile: Tile) {
        if !self.inside(x, y) {
            return;
        }
        let i = self.i(x, y);
        if self.taken[i] == zone || self.taken[i] == ROCK {
            self.taken[i] = CARVED;
            self.corridor[i] = true;
            world.levels[MAZE].set_tile(x, y, tile);
            world.levels[MAZE].set_zone(x, y, zone);
        }
    }

    fn cut(&mut self, world: &mut World, zone: u16, run: Run, earth: bool) {
        for y in run.from.1
            ..=run.to.1.max(run.from.1)
                + if run.from.0 == run.to.0 {
                    0
                } else {
                    run.width - 1
                }
        {
            for x in run.from.0
                ..=run.to.0.max(run.from.0)
                    + if run.from.0 == run.to.0 {
                        run.width - 1
                    } else {
                        0
                    }
            {
                let tile = ground(world, earth, run.wet);
                self.floor(world, zone, x, y, tile);
            }
        }
    }

    /// The shortest way through uncut ground of the district from any of
    /// `sources` to a tile `goal` accepts, cut as a corridor one wide.
    /// True when there was one, or when a source was there already.
    fn dig(
        &mut self,
        world: &mut World,
        zone: u16,
        sources: &[(i32, i32)],
        earth: bool,
        goal: impl Fn(&Cutter, i32, i32) -> bool,
    ) -> bool {
        let mut came: Vec<u32> = vec![u32::MAX; self.taken.len()];
        let mut queue = VecDeque::new();
        for &(x, y) in sources {
            if !self.inside(x, y) {
                continue;
            }
            if goal(self, x, y) {
                return true;
            }
            let i = self.i(x, y);
            came[i] = i as u32;
            queue.push_back((x, y));
        }
        let mut found = None;
        'search: while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in stamp::DIR4 {
                let (nx, ny) = (x + dx, y + dy);
                if !self.inside(nx, ny) {
                    continue;
                }
                let n = self.i(nx, ny);
                if came[n] != u32::MAX {
                    continue;
                }
                if goal(self, nx, ny) {
                    found = Some(self.i(x, y));
                    break 'search;
                }
                if self.taken[n] == zone {
                    came[n] = self.i(x, y) as u32;
                    queue.push_back((nx, ny));
                }
            }
        }
        let Some(mut at) = found else {
            return false;
        };
        loop {
            let (x, y) = (at as i32 % self.w, at as i32 / self.w);
            let tile = ground(world, earth, false);
            self.floor(world, zone, x, y, tile);
            if came[at] as usize == at {
                break;
            }
            at = came[at] as usize;
        }
        true
    }

    /// The corridor tiles of a district.
    fn walks(&self, rect: (i32, i32, i32, i32)) -> Vec<(i32, i32)> {
        let mut tiles = Vec::new();
        for y in rect.1..rect.1 + rect.3 {
            for x in rect.0..rect.0 + rect.2 {
                if self.corridor[self.i(x, y)] {
                    tiles.push((x, y));
                }
            }
        }
        tiles
    }
}

fn ground(world: &mut World, earth: bool, wet: bool) -> Tile {
    if wet {
        Tile::Water { deep: false }
    } else if earth {
        Tile::EarthFloor
    } else {
        Tile::StoneFloor {
            variant: world.rng.below_incl(3) as u8,
        }
    }
}

/// The stamps a theme may use for a role at a tier, with their weights:
/// those of its own set count three times.
fn stamps_for(theme: &DistrictTheme, role: Role, tier: u8) -> Vec<(&'static Stamp, u32)> {
    let c = content();
    let mut table = Vec::new();
    for (n, id) in theme.stamp_sets.iter().enumerate() {
        let Some(set) = c.set(id) else {
            continue;
        };
        for stamp in &set.stamps {
            if stamp.role == role
                && stamp.tiers.0 <= tier
                && tier <= stamp.tiers.1
                && !stamp.has_tag("authored")
                && !stamp.has_tag("final")
            {
                table.push((stamp, stamp.weight * if n == 0 { 3 } else { 1 }));
            }
        }
    }
    table
}

/// What a creature of the theme files is, among those the game has so
/// far. The roster of milestone 10 fills in the rest.
fn kind_of(id: &str) -> ActorKind {
    match id {
        "rat_pack" | "grave_beetle" | "crypt_spider" | "niche_lurker" => ActorKind::RatPack,
        "bone_walker" | "ghoul" | "drowned_one" => ActorKind::BoneWalker,
        _ => ActorKind::Shambler,
    }
}

/// A room of a district, and what it was cut for.
struct Room {
    chamber: Chamber,
    landing: bool,
}

/// Cuts the maze. `stairs` are the districts and tiles where the stairs
/// of the mounds' crypts come down.
pub(crate) fn build(
    world: &mut World,
    plan: &MazePlan,
    stairs: &[(usize, GridPos)],
    seed: u64,
    watch: &mut dyn FnMut(&'static str),
) {
    watch("Cutting the maze");
    world.rng = field::stage_rng(seed, "carving");
    let c = content();
    let (w, h) = (world.levels[MAZE].width, world.levels[MAZE].height);
    let mut cutter = Cutter {
        taken: vec![ROCK; (w * h) as usize],
        corridor: vec![false; (w * h) as usize],
        w,
        h,
    };
    for (n, cell) in plan.cells.iter().enumerate() {
        let (x, y, cw, ch) = cell.rect;
        for ty in y + EDGE..y + ch - EDGE {
            for tx in x + EDGE..x + cw - EDGE {
                let i = cutter.i(tx, ty);
                cutter.taken[i] = n as u16 + 1;
            }
        }
    }

    // Landings under the stairs first, then each district's corridors.
    let mut rooms: Vec<Vec<Room>> = plan.cells.iter().map(|_| Vec::new()).collect();
    let mut open: Vec<Vec<Opening>> = plan.cells.iter().map(|_| Vec::new()).collect();
    for &(n, at) in stairs {
        let cell = &plan.cells[n];
        let theme = &c.themes[cell.theme];
        let site = Site {
            level: MAZE,
            zone: n as u16 + 1,
        };
        let mut table: Vec<(&Stamp, u32)> = stamps_for(theme, Role::Entry, cell.tier)
            .into_iter()
            .filter(|(s, _)| s.grid().count('<') == 1)
            .collect();
        let mut placed = false;
        while !table.is_empty() && !placed {
            let pos = pick(
                &mut world.rng,
                &table
                    .iter()
                    .enumerate()
                    .map(|(i, t)| (i, t.1))
                    .collect::<Vec<_>>(),
            );
            let (stamp, _) = table.swap_remove(pos);
            for quarter in 0..4u8 {
                let grid = stamp.grid().transformed(quarter, false);
                let Some(&(fx, fy)) = grid.find('<').first() else {
                    continue;
                };
                let (ox, oy) = (at.x - fx, at.y - fy);
                if stamp_fits(&world.levels[MAZE], &cutter.taken, site.zone, &grid, ox, oy) {
                    let (chamber, openings) =
                        field::carve(world, &mut cutter.taken, site, stamp, &grid, ox, oy, false);
                    rooms[n].push(Room {
                        chamber,
                        landing: true,
                    });
                    open[n].extend(openings);
                    placed = true;
                    break;
                }
            }
        }
        if !placed {
            // A bare landing, so that no stair ends in rock.
            cutter.floor(world, site.zone, at.x, at.y, Tile::StairsUp);
            let i = cutter.i(at.x, at.y);
            if cutter.taken[i] == CARVED {
                world.levels[MAZE].set_tile(at.x, at.y, Tile::StairsUp);
            }
        }
    }
    for (n, cell) in plan.cells.iter().enumerate() {
        let theme = &c.themes[cell.theme];
        let earth = theme.ground == stamp::Ground::Earth;
        let (x, y, cw, _) = cell.rect;
        let runs = skeleton(&mut world.rng, theme, (x + EDGE, y + EDGE), cw - 2 * EDGE);
        for run in runs {
            cutter.cut(world, n as u16 + 1, run, earth);
        }
        join_up(world, &mut cutter, n as u16 + 1, cell.rect, earth);
        // Ways round: cross passages until the district has its loops,
        // with one to spare for what the rooms may close.
        for _ in 0..40 {
            let loops = crate::validate::shape(&world.levels[MAZE], cell.rect).loops;
            if loops > crate::validate::LOOPS_A_DISTRICT {
                break;
            }
            let walks = cutter.walks(cell.rect);
            spurs(world, &mut cutter, n as u16 + 1, &walks, earth, 1, true);
        }
    }

    // The ways between districts: straight through the rock between two
    // cells, then on by the shortest way to each side's corridors.
    for &(a, b) in &plan.links {
        let (ra, rb) = (plan.cells[a].rect, plan.cells[b].rect);
        let across = ra.1 == rb.1;
        let (first, second) = if (across && ra.0 < rb.0) || (!across && ra.1 < rb.1) {
            (a, b)
        } else {
            (b, a)
        };
        let (rf, rs) = (plan.cells[first].rect, plan.cells[second].rect);
        let mut joined = false;
        for _ in 0..24 {
            if joined {
                break;
            }
            let t = world.rng.range(EDGE + 6, rf.2 - EDGE - 7);
            // The two ends of the cut, each the last tile of its own cell.
            let (start, end, step) = if across {
                (
                    (rf.0 + rf.2 - EDGE - 1, rf.1 + t),
                    (rs.0 + EDGE, rs.1 + t),
                    (1, 0),
                )
            } else {
                (
                    (rf.0 + t, rf.1 + rf.3 - EDGE - 1),
                    (rs.0 + t, rs.1 + EDGE),
                    (0, 1),
                )
            };
            let clear = |cutter: &Cutter, at: (i32, i32), zone: u16| {
                let v = cutter.taken[cutter.i(at.0, at.1)];
                v == zone || cutter.corridor[cutter.i(at.0, at.1)]
            };
            if !clear(&cutter, start, first as u16 + 1) || !clear(&cutter, end, second as u16 + 1) {
                continue;
            }
            let (zf, zs) = (first as u16 + 1, second as u16 + 1);
            let earth_f = c.themes[plan.cells[first].theme].ground == stamp::Ground::Earth;
            let earth_s = c.themes[plan.cells[second].theme].ground == stamp::Ground::Earth;
            let reach = |cutter: &Cutter, x: i32, y: i32| cutter.corridor[cutter.i(x, y)];
            // Each side must find its corridors before the rock is cut.
            if !cutter.can_reach(zf, start) || !cutter.can_reach(zs, end) {
                continue;
            }
            cutter.dig(world, zf, &[start], earth_f, reach);
            cutter.dig(world, zs, &[end], earth_s, reach);
            let mut at = (start.0 + step.0, start.1 + step.1);
            let mut n = 0;
            while at != end {
                let zone = if n < EDGE { zf } else { zs };
                let tile = ground(world, false, false);
                cutter.floor(world, zone, at.0, at.1, tile);
                if n == EDGE {
                    // The threshold: a door as often as an open arch.
                    world.levels[MAZE].set_tile(at.0, at.1, Tile::Doorway);
                    if world.rng.percent(50) {
                        world.spawn_structure(StructureKind::Door, GridPos::new(MAZE, at.0, at.1));
                    }
                }
                at = (at.0 + step.0, at.1 + step.1);
                n += 1;
            }
            joined = true;
        }
    }

    // Rooms and side crypts.
    let mut districts = Vec::new();
    for (n, cell) in plan.cells.iter().enumerate() {
        let theme = &c.themes[cell.theme];
        let earth = theme.ground == stamp::Ground::Earth;
        let site = Site {
            level: MAZE,
            zone: n as u16 + 1,
        };
        // The landings' ways out, to the corridors.
        let exits: Vec<Opening> = std::mem::take(&mut open[n]);
        let mut spare = Vec::new();
        for exit in exits {
            let (x, y) = exit.tiles[0];
            let beyond = (x + exit.facing.0, y + exit.facing.1);
            let i = cutter.i(beyond.0, beyond.1);
            let usable = cutter.inside(beyond.0, beyond.1)
                && (cutter.taken[i] == site.zone || cutter.corridor[i]);
            if usable && cutter.can_reach(site.zone, beyond) {
                cutter.dig(world, site.zone, &[beyond], earth, |c, x, y| {
                    c.corridor[c.i(x, y)]
                });
                let door = world.rng.percent(40);
                open_up(world, MAZE, &exit, 1, door);
            } else {
                spare.push(exit);
            }
        }
        open[n] = spare;

        let (mut placed_rooms, mut placed_cells, mut placed_lairs) = (0u16, 0u16, 0u8);
        // The upper half of what the theme allows: the field's count of
        // rooms is reached only with every district well filled.
        let upper = |rng: &mut Rng, (lo, hi): (u16, u16)| {
            rng.range((lo as i32 + hi as i32) / 2, hi as i32) as u16
        };
        let want_rooms = upper(&mut world.rng, theme.rooms);
        let want_cells = upper(&mut world.rng, theme.side_crypts);
        let want_lairs = world.rng.range(theme.lairs.0 as i32, theme.lairs.1 as i32) as u8;
        let mut wanted: Vec<Role> = Vec::new();
        for (role, count) in &theme.required {
            for _ in 0..*count {
                wanted.push(*role);
            }
        }
        for _ in 0..want_lairs {
            wanted.push(Role::Lair);
        }
        while wanted.len() < want_rooms as usize + want_lairs as usize {
            wanted.push(pick(&mut world.rng, &theme.role_shares));
        }
        // Side crypts among the rest, so that neither crowds the other
        // off the corridors; what the theme must have comes first.
        let fixed = theme
            .required
            .iter()
            .map(|(_, n)| *n as usize)
            .sum::<usize>()
            + want_lairs as usize;
        for _ in 0..want_cells {
            wanted.push(Role::Cell);
        }
        for i in (fixed + 1..wanted.len()).rev() {
            let j = fixed + world.rng.below_incl((i - fixed) as u32) as usize;
            wanted.swap(i, j);
        }
        // The large rooms while there is ground for them; the order
        // among the rest stays as dealt.
        let late = |r: &Role| match r {
            Role::Cell => 1,
            Role::Passage | Role::Chamber => 2,
            _ => 0,
        };
        wanted[fixed..].sort_by_key(late);
        let mut walks = cutter.walks(cell.rect);
        let mut missed: Vec<Role> = Vec::new();
        let mut count = |chamber: &Chamber| match chamber.role {
            Role::Cell => placed_cells += 1,
            Role::Lair => {
                placed_lairs += 1;
                placed_rooms += 1;
            }
            _ => placed_rooms += 1,
        };
        for role in wanted {
            match hang_room(
                world,
                &mut cutter,
                site,
                &mut open[n],
                &walks,
                theme,
                cell.tier,
                role,
                false,
            ) {
                Some(chamber) => {
                    count(&chamber);
                    rooms[n].push(Room {
                        chamber,
                        landing: false,
                    });
                }
                None => missed.push(role),
            }
            // Passages hung between rooms are walks of their own.
            if role == Role::Passage && world.rng.percent(20) {
                walks = cutter.walks(cell.rect);
            }
        }
        // What found no room along the first corridors gets side
        // passages cut for it into the ground still standing.
        for _ in 0..SPUR_ROUNDS {
            if missed.is_empty() {
                break;
            }
            let cut = spurs(
                world,
                &mut cutter,
                site.zone,
                &walks,
                earth,
                SPURS_A_ROUND,
                false,
            );
            if cut == 0 {
                break;
            }
            walks = cutter.walks(cell.rect);
            let again = std::mem::take(&mut missed);
            for role in again {
                match hang_room(
                    world,
                    &mut cutter,
                    site,
                    &mut open[n],
                    &walks,
                    theme,
                    cell.tier,
                    role,
                    true,
                ) {
                    Some(chamber) => {
                        count(&chamber);
                        rooms[n].push(Room {
                            chamber,
                            landing: false,
                        });
                    }
                    None => missed.push(role),
                }
            }
        }

        let adjective = &theme.names.adjectives[world
            .rng
            .below_incl(theme.names.adjectives.len() as u32 - 1)
            as usize];
        let noun =
            &theme.names.nouns[world.rng.below_incl(theme.names.nouns.len() as u32 - 1) as usize];
        districts.push(District {
            theme: cell.theme as u8,
            name: format!("the {adjective} {noun}"),
            tier: cell.tier,
            rect: cell.rect,
            rooms: placed_rooms + rooms[n].iter().filter(|r| r.landing).count() as u16,
            side_crypts: placed_cells,
            lairs: placed_lairs,
            steps: cell.steps,
            links: plan
                .links
                .iter()
                .filter_map(|&(a, b)| {
                    if a == n {
                        Some(b as u8)
                    } else if b == n {
                        Some(a as u8)
                    } else {
                        None
                    }
                })
                .collect(),
            visited: false,
        });
    }

    // Passages that ended up leading nowhere are filled in again, but
    // for the old diggings, where blind headings belong.
    for cell in &plan.cells {
        if !matches!(c.themes[cell.theme].layout, Layout::CaveWalk { .. }) {
            fill_blind(world, &mut cutter, cell.rect);
        }
    }

    wall_up(world);
    field::dress_walls(world, MAZE);

    watch("Filling the rooms");
    world.rng = field::stage_rng(seed, "population");
    for (n, cell) in plan.cells.iter().enumerate() {
        let theme = &c.themes[cell.theme];
        for room in &rooms[n] {
            furnish(world, theme, cell.tier, room);
        }
    }
    world.districts = districts;
}

/// How often side passages are cut for rooms that found no place, and
/// how many at a time.
const SPUR_ROUNDS: usize = 14;
const SPURS_A_ROUND: usize = 8;

/// Hangs one room of a role in a district: on the spare way out of a
/// room already there, or on a door cut in the side of a corridor.
#[allow(clippy::too_many_arguments)]
fn hang_room(
    world: &mut World,
    cutter: &mut Cutter,
    site: Site,
    open: &mut Vec<Opening>,
    walks: &[(i32, i32)],
    theme: &DistrictTheme,
    tier: u8,
    role: Role,
    far: bool,
) -> Option<Chamber> {
    let table = stamps_for(theme, role, tier);
    if table.is_empty() || walks.is_empty() {
        return None;
    }
    // On a second try the small shapes are favoured: what ground is
    // left is in pieces.
    let weights: Vec<(usize, u32)> = table
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let grid = t.0.grid();
            let area = (grid.w * grid.h).max(1) as u32;
            (i, if far { (t.1 * 400 / area).max(1) } else { t.1 })
        })
        .collect();
    let lengths: &[i32] = match (role == Role::Cell, far) {
        (true, false) => &[0, 1],
        (true, true) => &[0, 1, 2],
        (false, false) => &[1, 2, 0, 3],
        (false, true) => &[1, 2, 3, 4, 5, 0],
    };
    // The sides of the corridors where rock still stands.
    let mut doors: Vec<((i32, i32), (i32, i32))> = Vec::new();
    for &(x, y) in walks {
        for facing in stamp::DIR4 {
            let door = (x + facing.0, y + facing.1);
            if cutter.inside(door.0, door.1) && cutter.taken[cutter.i(door.0, door.1)] == site.zone
            {
                doors.push((door, facing));
            }
        }
    }
    for _ in 0..140 {
        let stamp = table[pick(&mut world.rng, &weights)].0;
        let on_exit = !open.is_empty() && role != Role::Cell && world.rng.percent(45);
        if on_exit {
            let from = world.rng.below_incl(open.len() as u32 - 1) as usize;
            if let Some(c) = hang(world, &mut cutter.taken, site, open, from, stamp, lengths) {
                return Some(c);
            }
            continue;
        }
        if doors.is_empty() {
            if open.is_empty() || role == Role::Cell {
                return None;
            }
            continue;
        }
        let (door, facing) = doors[world.rng.below_incl(doors.len() as u32 - 1) as usize];
        if cutter.taken[cutter.i(door.0, door.1)] != site.zone {
            continue;
        }
        open.push(Opening {
            tiles: vec![door],
            facing,
            glyph: 'e',
        });
        let from = open.len() - 1;
        match hang(world, &mut cutter.taken, site, open, from, stamp, lengths) {
            Some(c) => {
                let i = cutter.i(door.0, door.1);
                cutter.taken[i] = CARVED;
                world.levels[MAZE].set_zone(door.0, door.1, site.zone);
                return Some(c);
            }
            None => {
                open.pop();
            }
        }
    }
    None
}

/// Cuts up to `count` side passages off a district's corridors into
/// ground nothing has used: straight, one wide, until they meet another
/// corridor or run out of room. Returns how many were cut.
fn spurs(
    world: &mut World,
    cutter: &mut Cutter,
    zone: u16,
    walks: &[(i32, i32)],
    earth: bool,
    count: usize,
    must_join: bool,
) -> usize {
    let mut cut = 0;
    if walks.is_empty() {
        return 0;
    }
    for _ in 0..count * 40 {
        if cut == count {
            break;
        }
        let (x, y) = walks[world.rng.below_incl(walks.len() as u32 - 1) as usize];
        let (dx, dy) = stamp::DIR4[world.rng.below_incl(3) as usize];
        let reach = if must_join {
            world.rng.range(24, 44)
        } else {
            world.rng.range(12, 30)
        };
        let own = |c: &Cutter, x: i32, y: i32| c.inside(x, y) && c.taken[c.i(x, y)] == zone;
        let mut length = 0;
        let mut joins = false;
        for k in 1..=reach {
            let (ax, ay) = (x + dx * k, y + dy * k);
            if !cutter.inside(ax, ay) {
                break;
            }
            if cutter.corridor[cutter.i(ax, ay)] {
                joins = k > 1;
                break;
            }
            // Rock on both sides, so that it is a passage and not a
            // widening of what it runs beside.
            if !own(cutter, ax, ay)
                || !own(cutter, ax + dy, ay + dx)
                || !own(cutter, ax - dy, ay - dx)
            {
                break;
            }
            length = k;
        }
        if length < if joins { 4 } else { 8 } || (must_join && !joins) {
            continue;
        }
        for k in 1..=length {
            let tile = ground(world, earth, false);
            cutter.floor(world, zone, x + dx * k, y + dy * k, tile);
        }
        cut += 1;
    }
    cut
}

impl Cutter {
    /// Whether a corridor can be dug from a tile to the district's own.
    fn can_reach(&self, zone: u16, from: (i32, i32)) -> bool {
        if !self.inside(from.0, from.1) {
            return false;
        }
        if self.corridor[self.i(from.0, from.1)] {
            return true;
        }
        let mut seen = vec![false; self.taken.len()];
        let mut queue = VecDeque::from([from]);
        seen[self.i(from.0, from.1)] = true;
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in stamp::DIR4 {
                let (nx, ny) = (x + dx, y + dy);
                if !self.inside(nx, ny) {
                    continue;
                }
                let n = self.i(nx, ny);
                if seen[n] {
                    continue;
                }
                if self.corridor[n] {
                    return true;
                }
                if self.taken[n] == zone {
                    seen[n] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
        false
    }
}

/// Joins the pieces of a district's corridors where a landing or the
/// cell's edge has cut a run in two.
fn join_up(
    world: &mut World,
    cutter: &mut Cutter,
    zone: u16,
    rect: (i32, i32, i32, i32),
    earth: bool,
) {
    for _ in 0..12 {
        let walks = cutter.walks(rect);
        let Some(&first) = walks.first() else {
            return;
        };
        let level = &world.levels[MAZE];
        let reached = field::flood(level, &[first], |x, y| cutter.corridor[cutter.i(x, y)]);
        let apart: Vec<(i32, i32)> = walks
            .iter()
            .copied()
            .filter(|(x, y)| !reached[cutter.i(*x, *y)])
            .collect();
        let Some(&lost) = apart.first() else {
            return;
        };
        // One stray piece at a time, from all of it at once.
        let piece = field::flood(level, &[lost], |x, y| cutter.corridor[cutter.i(x, y)]);
        let sources: Vec<(i32, i32)> = apart
            .iter()
            .copied()
            .filter(|(x, y)| piece[cutter.i(*x, *y)])
            .collect();
        let joined = cutter.dig(world, zone, &sources, earth, |c, x, y| {
            c.corridor[c.i(x, y)] && reached[c.i(x, y)]
        });
        if !joined {
            // No way to it: fill it in again rather than leave it lost.
            for (x, y) in sources {
                let i = cutter.i(x, y);
                cutter.corridor[i] = false;
                world.levels[MAZE].set_tile(x, y, Tile::Void);
                world.levels[MAZE].set_zone(x, y, 0);
            }
        }
    }
}

/// Fills in corridor that stops at rock, back to the last door or
/// turning it serves.
fn fill_blind(world: &mut World, cutter: &mut Cutter, rect: (i32, i32, i32, i32)) {
    let open = |world: &World, x: i32, y: i32| {
        let t = world.levels[MAZE].tile(x, y);
        t.is_walkable() || matches!(t, Tile::Water { .. })
    };
    let blind = |world: &World, cutter: &Cutter, x: i32, y: i32| {
        cutter.corridor[cutter.i(x, y)]
            && !matches!(
                world.levels[MAZE].tile(x, y),
                Tile::StairsUp | Tile::Doorway
            )
            && stamp::DIR4
                .iter()
                .filter(|(dx, dy)| open(world, x + dx, y + dy))
                .count()
                <= 1
    };
    let mut stack: Vec<(i32, i32)> = cutter
        .walks(rect)
        .into_iter()
        .filter(|(x, y)| blind(world, cutter, *x, *y))
        .collect();
    while let Some((x, y)) = stack.pop() {
        if !blind(world, cutter, x, y) {
            continue;
        }
        let i = cutter.i(x, y);
        cutter.corridor[i] = false;
        world.levels[MAZE].set_tile(x, y, Tile::Void);
        world.levels[MAZE].set_zone(x, y, 0);
        for (dx, dy) in stamp::DIR4 {
            if cutter.inside(x + dx, y + dy) {
                stack.push((x + dx, y + dy));
            }
        }
    }
}

/// Stands wall around everything that was cut and left open to rock.
fn wall_up(world: &mut World) {
    let level = &world.levels[MAZE];
    let (w, h) = (level.width, level.height);
    let open = |x: i32, y: i32| !matches!(level.tile(x, y), Tile::Void | Tile::Wall(_));
    let mut walls = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let tile = level.tile(x, y);
            if tile != Tile::Void && !(matches!(tile, Tile::Wall(_)) && level.zone(x, y) == 0) {
                continue;
            }
            // A wall is of the district whose floor it stands by.
            let zone = (-1..=1)
                .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
                .filter(|(dx, dy)| open(x + dx, y + dy))
                .map(|(dx, dy)| level.zone(x + dx, y + dy))
                .find(|z| *z != 0);
            if let Some(zone) = zone {
                walls.push((x, y, zone));
            }
        }
    }
    for (x, y, zone) in walls {
        world.levels[MAZE].set_tile(x, y, Tile::Wall(WallPiece::Horizontal(0)));
        world.levels[MAZE].set_zone(x, y, zone);
    }
}

/// Fills a room by the theme's table of what rooms hold.
fn furnish(world: &mut World, theme: &DistrictTheme, tier: u8, room: &Room) {
    let t = &theme.contents;
    #[derive(Clone, Copy, PartialEq)]
    enum Holds {
        Nothing,
        Goods,
        Trap,
        TrapGoods,
        Occupant,
        OccupantGoods,
        All,
        Feature,
        Plundered,
    }
    let side_crypt = room.chamber.role == Role::Cell;
    let holds = if room.landing {
        Holds::Nothing
    } else {
        pick(
            &mut world.rng,
            &[
                (Holds::Nothing, t.empty),
                (Holds::Goods, t.goods),
                (Holds::Trap, t.trap),
                (Holds::TrapGoods, t.trap_goods),
                (Holds::Occupant, t.occupant),
                (Holds::OccupantGoods, t.occupant_goods),
                (Holds::All, t.occupant_trap_goods),
                (Holds::Feature, t.feature),
                (Holds::Plundered, t.plundered),
            ],
        )
    };
    let goods = matches!(
        holds,
        Holds::Goods | Holds::TrapGoods | Holds::OccupantGoods | Holds::All
    );
    let trap = matches!(holds, Holds::Trap | Holds::TrapGoods | Holds::All);
    let occupant =
        matches!(holds, Holds::Occupant | Holds::OccupantGoods | Holds::All) && !side_crypt;
    let robbed = holds == Holds::Plundered;

    let mut guards: Vec<(ActorKind, u32)> = Vec::new();
    for entry in &theme.creatures {
        if entry.from_tier <= tier && tier <= entry.to_tier {
            let kind = kind_of(&entry.id);
            match guards.iter_mut().find(|(k, _)| *k == kind) {
                Some(row) => row.1 += entry.weight,
                None => guards.push((kind, entry.weight)),
            }
        }
    }
    if guards.is_empty() {
        guards.push((ActorKind::BoneWalker, 1));
    }
    let deeper = tier.saturating_sub(theme.tiers.0) as u32 * theme.tomb_states.restless_per_tier;
    let restless = theme.tomb_states.restless + deeper;
    let quiet = theme.tomb_states.quiet.saturating_sub(deeper);
    let chief: Rank = pick(&mut world.rng, &theme.ranks);
    let fill = Fill {
        tier,
        chief,
        ranks: &theme.ranks,
        tombs: (quiet, restless),
        tomb_state: if robbed {
            TombState::Plundered
        } else if matches!(theme.layout, Layout::Causeways { .. }) {
            TombState::Damp
        } else {
            TombState::SealedDry
        },
        robbed,
        traps_armed: !robbed,
        goods: if goods {
            70
        } else if robbed {
            10
        } else {
            15
        },
        trap: if trap { 100 } else { 0 },
        guards: &guards,
        boss: ActorKind::Shambler,
    };
    populate(world, std::slice::from_ref(&room.chamber), &fill);

    if occupant {
        let kind = pick(&mut world.rng, &guards);
        let count = if kind == ActorKind::Shambler {
            1
        } else {
            world.rng.range(1, 2)
        };
        let mut posts: Vec<GridPos> = room
            .chamber
            .marks
            .iter()
            .filter(|(g, _)| matches!(g, 'm' | 'g' | 'd'))
            .map(|(_, p)| *p)
            .collect();
        for _ in 0..count {
            let Some(post) = posts.pop() else {
                break;
            };
            let at = if world.is_passable(post) && world.actor_at(post).is_none() {
                Some(post)
            } else {
                free_beside(world, post)
            };
            if let Some(at) = at {
                world.spawn_actor(kind, at);
            }
        }
    }
}

impl World {
    /// The districts of the maze under this field, if it has one.
    pub fn districts(&self) -> &[District] {
        &self.districts
    }

    /// The district a tile of the maze lies in.
    pub fn district_at(&self, pos: GridPos) -> Option<&District> {
        if pos.level != MAZE || self.districts.is_empty() {
            return None;
        }
        let zone = self.zone_at(pos) as usize;
        self.districts.get(zone.checked_sub(1)?)
    }

    /// Says where the looter has come to, the first time they set foot
    /// in a district.
    pub(crate) fn note_district(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        if here.level != MAZE || self.districts.is_empty() {
            return;
        }
        let zone = self.zone_at(here) as usize;
        let Some(n) = zone.checked_sub(1).filter(|n| *n < self.districts.len()) else {
            return;
        };
        if self.districts[n].visited {
            return;
        }
        self.districts[n].visited = true;
        let theme = self.districts[n].theme();
        let line =
            &theme.arrival[self.play_rng.below_incl(theme.arrival.len() as u32 - 1) as usize];
        let name = &self.districts[n].name;
        let mut name = name.clone();
        if let Some(first) = name.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        events.push(Event::Message(format!("{name}. {line}")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::field::{generate, FieldParams};
    use crate::geom::Dir8;

    #[test]
    fn mazes_from_many_seeds_are_whole() {
        for seed in 0..12 {
            let w = generate(seed, &FieldParams::default());
            assert_eq!(
                crate::validate::validate(&w, &FieldParams::default()),
                Vec::<String>::new(),
                "seed {seed}"
            );
            let n = w.districts().len();
            assert!((10..=12).contains(&n), "seed {seed}: {n} districts");
            let (rooms, cells) = w
                .districts()
                .iter()
                .fold((0, 0), |a, d| (a.0 + d.rooms, a.1 + d.side_crypts));
            assert!(
                rooms >= 200 && cells >= 150,
                "seed {seed}: {rooms} rooms, {cells} side crypts"
            );
        }
    }

    #[test]
    fn districts_get_deeper_away_from_the_trail_and_themes_fit_their_tier() {
        let w = generate(3, &FieldParams::default());
        let c = content();
        let ring = c.ring(&FieldParams::default().ring).unwrap().tiers;
        let ds = w.districts();
        // The first district lies under the trailhead, in the south.
        let south = ds.iter().map(|d| d.rect.1).max().unwrap();
        let first = ds
            .iter()
            .filter(|d| d.rect.1 == south)
            .min_by_key(|d| (d.rect.0 + d.rect.2 / 2 - 180).abs())
            .unwrap();
        assert_eq!(first.tier, ring.0);
        for d in ds {
            assert!((ring.0..=ring.1).contains(&d.tier), "{}", d.name);
            assert!(d.name.starts_with("the "));
            // A link never jumps more than one tier.
            for l in &d.links {
                assert!((ds[*l as usize].tier as i32 - d.tier as i32).abs() <= 1);
            }
        }
        for (n, theme) in c.themes.iter().enumerate() {
            let used = ds.iter().filter(|d| d.theme as usize == n).count();
            assert!(used <= theme.max_per_field as usize, "{}", theme.id);
        }
    }

    #[test]
    fn a_stair_in_a_crypt_comes_down_in_a_district_that_names_itself() {
        let thief = Background::Thief;
        let mut w = World::new_game(7, "Ansa", thief.character(), Some(thief));
        let crypts = &w.levels[field::CRYPTS];
        let stair = (0..crypts.height)
            .flat_map(|y| (0..crypts.width).map(move |x| (x, y)))
            .find(|(x, y)| crypts.tile(*x, *y) == Tile::StairsDown)
            .expect("a way down");
        let top = GridPos::new(field::CRYPTS, stair.0, stair.1);
        let beside = free_beside(&w, top).expect("room by the stair");
        w.player_mut().pos = beside;
        w.refresh_sight();
        let dir = Dir8::ALL
            .into_iter()
            .find(|d| d.delta() == (top.x - beside.x, top.y - beside.y))
            .unwrap();
        let events = w.perform(Action::Move(dir));
        let here = w.player().pos;
        assert_eq!((here.level, here.x, here.y), (MAZE, top.x, top.y));
        let district = w.district_at(here).expect("a district").clone();
        assert!(district.visited);
        let said = events.iter().any(|e| {
            matches!(e, Event::Message(m) if m.to_lowercase().starts_with(&district.name.to_lowercase()))
        });
        assert!(said, "{events:?}");
        // Once is enough.
        let again = w.perform(Action::Wait);
        assert!(!again
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(&district.name[4..]))));
    }

    #[test]
    fn a_hundred_turns_with_the_whole_maze_asleep_pass_quickly() {
        let thief = Background::Thief;
        let mut w = World::new_game(5, "Ansa", thief.character(), Some(thief));
        let t = std::time::Instant::now();
        for _ in 0..100 {
            w.perform(Action::Wait);
        }
        let took = t.elapsed();
        eprintln!("100 turns among {} actors in {took:?}", w.actors().count());
        assert!(took.as_millis() < 3000, "{took:?}");
    }

    #[test]
    #[ignore = "writes a picture of the maze to /tmp/maze.txt"]
    fn diag_maze() {
        let t = std::time::Instant::now();
        let seed = std::env::var("SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let w = crate::field::roll_field_for_test(seed);
        eprintln!("made in {:?}", t.elapsed());
        let level = &w.levels[MAZE];
        let stairs: Vec<(i32, i32)> = (0..level.height)
            .flat_map(|y| (0..level.width).map(move |x| (x, y)))
            .filter(|(x, y)| level.tile(*x, *y) == Tile::StairsUp)
            .collect();
        let reached = field::flood(level, &stairs, |x, y| level.tile(x, y).is_walkable());
        let (mut walk, mut lost) = (0, 0);
        let mut out = String::new();
        for y in 0..level.height {
            for x in 0..level.width {
                let t = level.tile(x, y);
                let i = (y * level.width + x) as usize;
                if t.is_walkable() {
                    walk += 1;
                    if !reached[i] {
                        lost += 1;
                    }
                }
                out.push(match t {
                    Tile::Void => ' ',
                    Tile::Wall(_) => '#',
                    Tile::StairsUp => '<',
                    Tile::Doorway => '+',
                    Tile::Water { deep: false } => '~',
                    Tile::Water { deep: true } => '=',
                    Tile::Pillar => 'o',
                    _ if !reached[i] => '!',
                    _ => '.',
                });
            }
            out.push('\n');
        }
        std::fs::write("/tmp/maze.txt", out).unwrap();
        eprintln!(
            "stairs {} walkable {walk} lost {lost} actors {}",
            stairs.len(),
            w.actors().count()
        );
        for d in w.districts() {
            eprintln!(
                "{} tier {} {} rooms {} crypts {} lairs {} links {:?}",
                d.theme().id,
                d.tier,
                d.name,
                d.rooms,
                d.side_crypts,
                d.lairs,
                d.links
            );
        }
        let (r, c): (u16, u16) = w
            .districts()
            .iter()
            .fold((0, 0), |a, d| (a.0 + d.rooms, a.1 + d.side_crypts));
        eprintln!("total rooms {r} crypts {c}");
    }
}
