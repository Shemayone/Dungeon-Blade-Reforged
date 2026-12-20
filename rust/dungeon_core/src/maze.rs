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
use crate::entity::{StructureKind, Stuck};
use crate::faction::Band;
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

/// What stands in a way between two districts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GateKind {
    Archway,
    Door,
    BrickedWall,
    Rubble,
    SecretDoor,
    FloodedStretch,
    Portcullis,
    LockedSeal,
}

impl GateKind {
    /// The gates and their shares of a hundred, before a theme's bias.
    pub const SHARES: [(GateKind, u32); 8] = [
        (GateKind::Archway, 20),
        (GateKind::Door, 25),
        (GateKind::BrickedWall, 15),
        (GateKind::Rubble, 10),
        (GateKind::SecretDoor, 10),
        (GateKind::FloodedStretch, 8),
        (GateKind::Portcullis, 7),
        (GateKind::LockedSeal, 5),
    ];

    /// Its name in the district files.
    pub fn id(self) -> &'static str {
        match self {
            GateKind::Archway => "archway",
            GateKind::Door => "door",
            GateKind::BrickedWall => "bricked_wall",
            GateKind::Rubble => "rubble",
            GateKind::SecretDoor => "secret_door",
            GateKind::FloodedStretch => "flooded_stretch",
            GateKind::Portcullis => "portcullis",
            GateKind::LockedSeal => "locked_seal",
        }
    }

    /// Whether a looter with a pickaxe, a shovel, a crowbar and a rope
    /// gets through without luck: the gates a way that must be open
    /// may have.
    pub fn is_fair(self) -> bool {
        matches!(
            self,
            GateKind::Archway
                | GateKind::Door
                | GateKind::BrickedWall
                | GateKind::Rubble
                | GateKind::FloodedStretch
        )
    }
}

/// A way between two districts and what stands in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gate {
    /// The two districts, as places in the list of districts.
    pub between: (u8, u8),
    /// The threshold.
    pub at: GridPos,
    pub kind: GateKind,
    /// On the spanning tree: one of the ways that must be passable.
    pub tree: bool,
}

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
    /// How many of `links`, from the first, are the spanning tree: the
    /// ways that must be passable with common tools.
    pub tree: usize,
    /// Which links are behind a secret door.
    pub secret: Vec<bool>,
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
    let tree = links.len();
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
            // A theme made for this depth comes round again before one
            // that was never cut for it is stretched to fit: a theme out
            // of its tiers has no stamps there, and the district would
            // stand empty.
            let again: Vec<usize> = (0..themes.len()).filter(|n| fits(&themes[*n])).collect();
            let spare: Vec<usize> = (0..themes.len())
                .filter(|n| used[*n] < themes[*n].max_per_field)
                .collect();
            let pool = if !again.is_empty() {
                again
            } else if spare.is_empty() {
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
    // Which of the other links are hidden: a share of all of them, and
    // one at the least.
    let others = links.len() - tree;
    let hidden = ((links.len() as i32
        * rng.range(maze.secret_links.0 as i32, maze.secret_links.1 as i32)
        + 50)
        / 100)
        .max(1) as usize;
    let mut secret = vec![false; links.len()];
    let mut pool: Vec<usize> = (tree..links.len()).collect();
    for _ in 0..hidden.min(others) {
        let i = rng.below_incl(pool.len() as u32 - 1) as usize;
        secret[pool.swap_remove(i)] = true;
    }
    MazePlan {
        cells,
        links,
        tree,
        secret,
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

/// What stands in a room for a creature the theme files name. Those
/// that lie in wait, and mold, are placed by [`haunt`] and not here.
/// Kinds whose own rules are not written yet are stood in for by the
/// nearest of those that are, so that a district is as full as its
/// theme means it to be.
pub(crate) fn kind_of(id: &str) -> Option<ActorKind> {
    Some(match id {
        "rat_pack" => ActorKind::RatPack,
        "grave_beetle" => ActorKind::GraveBeetle,
        "bone_walker" => ActorKind::BoneWalker,
        "shambler" => ActorKind::Shambler,
        "ghoul" => ActorKind::Ghoul,
        "wight" => ActorKind::Wight,
        "masked_dead" => ActorKind::MaskedDead,
        "stone_warden" => ActorKind::StoneWarden,
        "mourning_shade" => ActorKind::MourningShade,
        // A gang: the first of them set down is made its leader.
        "looter_gang" => ActorKind::RivalLooter,
        // A cell of the cult, and one who lives off what others open.
        "tomb_cultist" => ActorKind::TombCultist,
        "scavenger" => ActorKind::Scavenger,
        // A swarm is in its jar until the jar breaks: jars are goods.
        "bog_dead" | "crypt_spider" | "niche_lurker" | "grave_mold" | "urn_swarm" => return None,
        "wraith" => ActorKind::Wraith,
        "bone_heap" => ActorKind::BoneHeap,
        "blood_bound" => ActorKind::BloodBound,
        // A lord sits in the lair of its district and nowhere else.
        "barrow_lord" => return None,
        // One to a field, set down when the whole maze is made.
        "hand_of_the_lich" => return None,
        _ => ActorKind::Shambler,
    })
}

/// Chance in a hundred for a room to have what a theme entry names,
/// from the entry's weight among all of the theme's.
fn share(theme: &DistrictTheme, tier: u8, id: &str) -> u32 {
    let live = |e: &&stamp::CreatureEntry| e.from_tier <= tier && tier <= e.to_tier;
    let all: u32 = theme.creatures.iter().filter(live).map(|e| e.weight).sum();
    let mine: u32 = theme
        .creatures
        .iter()
        .filter(live)
        .filter(|e| e.id == id)
        .map(|e| e.weight)
        .sum();
    (mine * 100).checked_div(all).unwrap_or(0)
}

/// Puts into a room what lies in wait there and what grows on its
/// goods: bog-dead under its water, a spider over one of its doors, a
/// lurker in one niche wall in six, mold on a chest or a coffin.
fn haunt(world: &mut World, theme: &DistrictTheme, tier: u8, room: &Room) {
    let marks = &room.chamber.marks;
    if marks.is_empty() || room.landing {
        return;
    }
    let (x0, x1) = (
        marks.iter().map(|(_, p)| p.x).min().unwrap_or(0) - 1,
        marks.iter().map(|(_, p)| p.x).max().unwrap_or(0) + 1,
    );
    let (y0, y1) = (
        marks.iter().map(|(_, p)| p.y).min().unwrap_or(0) - 1,
        marks.iter().map(|(_, p)| p.y).max().unwrap_or(0) + 1,
    );
    let mut water = Vec::new();
    let mut doors = Vec::new();
    let mut niches = Vec::new();
    let mut chests = Vec::new();
    for y in y0..=y1 {
        for x in x0..=x1 {
            let pos = GridPos::new(MAZE, x, y);
            let Some(cell) = world.levels[MAZE].cell(x, y) else {
                continue;
            };
            match cell.tile {
                Tile::Water { deep: false } => water.push(pos),
                Tile::Doorway => doors.push(pos),
                _ => {}
            }
            for s in &cell.structures {
                let st = world.structure(*s);
                match st.kind {
                    StructureKind::Niche => niches.push(pos),
                    StructureKind::Chest | StructureKind::Coffin | StructureKind::Sarcophagus
                        if st.container.is_some_and(|c| !world.container(c).is_empty())
                            || st.burial.is_some() =>
                    {
                        chests.push(pos)
                    }
                    _ => {}
                }
            }
        }
    }
    let taken = |world: &World, pos: GridPos| world.lurks().iter().any(|l| l.pos == pos);
    // The bog-dead: one to three where there is water to lie under.
    if !water.is_empty() && world.rng.percent(share(theme, tier, "bog_dead") * 2) {
        for _ in 0..world.rng.range(1, 3) {
            let pos = water[world.rng.below_incl(water.len() as u32 - 1) as usize];
            if !taken(world, pos) {
                world.add_lurk(pos, ActorKind::BogDead, false);
            }
        }
    }
    // A spider flat on the lintel of a door of a dry room.
    if !doors.is_empty()
        && water.is_empty()
        && world.rng.percent(share(theme, tier, "crypt_spider"))
    {
        let pos = doors[world.rng.below_incl(doors.len() as u32 - 1) as usize];
        if !taken(world, pos) {
            world.add_lurk(pos, ActorKind::CryptSpider, false);
        }
    }
    // One niche wall in six, from the second tier down.
    if tier >= 2 && share(theme, tier, "niche_lurker") > 0 {
        for pos in niches {
            if world.rng.range(1, 6) == 1 && !taken(world, pos) {
                world.add_lurk(pos, ActorKind::NicheLurker, true);
            }
        }
    }
    // Mold on the goods of one chest or coffin.
    if !chests.is_empty() && world.rng.percent(share(theme, tier, "grave_mold")) {
        let pos = chests[world.rng.below_incl(chests.len() as u32 - 1) as usize];
        if !world.molds().contains(&pos) {
            world.molds.push(pos);
        }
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
    sockets: &[(usize, crate::tomb::SocketSize, Option<String>)],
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
    // The sockets each district keeps, hung as soon as its corridors are
    // cut, while there is ground for them, and before the ways round, so
    // that those are cut around them: what was hung, and what is still
    // owed.
    type Hung = Vec<(Chamber, bool, u16)>;
    type Owed = Vec<(crate::tomb::SocketSize, Option<String>)>;
    let mut early: Vec<(Hung, Owed)> = plan
        .cells
        .iter()
        .map(|_| (Vec::new(), Vec::new()))
        .collect();
    for (n, cell) in plan.cells.iter().enumerate() {
        let theme = &c.themes[cell.theme];
        let earth = theme.ground == stamp::Ground::Earth;
        let (x, y, cw, _) = cell.rect;
        let runs = skeleton(&mut world.rng, theme, (x + EDGE, y + EDGE), cw - 2 * EDGE);
        for run in runs {
            cutter.cut(world, n as u16 + 1, run, earth);
        }
        join_up(world, &mut cutter, n as u16 + 1, cell.rect, earth);
        let owed: Owed = sockets
            .iter()
            .filter(|(d, _, _)| *d == n)
            .map(|(_, size, id)| (*size, id.clone()))
            .collect();
        if !owed.is_empty() {
            // On a stream of its own, so that the rest rolls as it would
            // have without it.
            let kept = std::mem::replace(
                &mut world.rng,
                field::stage_rng(seed, &format!("socket {n}")),
            );
            let walks = cutter.walks(cell.rect);
            let site = Site {
                level: MAZE,
                zone: n as u16 + 1,
            };
            let mut hung: Hung = Vec::new();
            let left = hang_sockets(
                world,
                &mut cutter,
                site,
                &mut Vec::new(),
                &walks,
                theme,
                cell.tier,
                owed,
                &mut |chamber, plain, ground| hung.push((chamber, plain, ground)),
            );
            early[n] = (hung, left);
            world.rng = kept;
        }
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
    let mut gates: Vec<Gate> = Vec::new();
    for (link, &(a, b)) in plan.links.iter().enumerate() {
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
            // What stands in the way: by the gate table and the bias of
            // the two districts it joins. A way of the spanning tree
            // gets only what common tools open.
            let on_tree = link < plan.tree;
            let kind = if plan.secret[link] {
                GateKind::SecretDoor
            } else {
                let bias = |kind: GateKind| {
                    [first, second]
                        .iter()
                        .map(|d| {
                            c.themes[plan.cells[*d].theme]
                                .gate_bias
                                .iter()
                                .find(|(id, _)| id == kind.id())
                                .map_or(100, |(_, percent)| *percent)
                        })
                        .sum::<u32>()
                        / 2
                };
                let table: Vec<(GateKind, u32)> = GateKind::SHARES
                    .iter()
                    .filter(|(kind, _)| {
                        *kind != GateKind::SecretDoor && (!on_tree || kind.is_fair())
                    })
                    .map(|(kind, share)| (*kind, share * bias(*kind)))
                    .filter(|(_, weight)| *weight > 0)
                    .collect();
                pick(&mut world.rng, &table)
            };
            let wet = kind == GateKind::FloodedStretch;
            let mut at = (start.0 + step.0, start.1 + step.1);
            let mut n = 0;
            let mut threshold = GridPos::new(MAZE, at.0, at.1);
            while at != end {
                let zone = if n < EDGE { zf } else { zs };
                let tile = ground(world, false, wet);
                cutter.floor(world, zone, at.0, at.1, tile);
                if n == EDGE {
                    threshold = GridPos::new(MAZE, at.0, at.1);
                    if !wet {
                        world.levels[MAZE].set_tile(at.0, at.1, Tile::Doorway);
                    }
                }
                at = (at.0 + step.0, at.1 + step.1);
                n += 1;
            }
            match kind {
                GateKind::Archway | GateKind::FloodedStretch => {}
                GateKind::Door => {
                    let door = world.spawn_structure(StructureKind::Door, threshold);
                    if world.rng.percent(35) {
                        world.structures[door.0 as usize].stuck = Stuck::Unknown;
                    }
                }
                GateKind::LockedSeal => {
                    let door = world.spawn_structure(StructureKind::Door, threshold);
                    world.structures[door.0 as usize].locked = true;
                }
                GateKind::BrickedWall => {
                    world.spawn_structure(StructureKind::BrickedWall, threshold);
                }
                GateKind::Rubble => {
                    let rubble = world.spawn_structure(StructureKind::Rubble, threshold);
                    world.structures[rubble.0 as usize].base_turns = 120;
                }
                GateKind::SecretDoor => {
                    let door = world.spawn_structure(StructureKind::SecretDoor, threshold);
                    world.structures[door.0 as usize].hidden = true;
                }
                GateKind::Portcullis => {
                    world.spawn_structure(StructureKind::Portcullis, threshold);
                }
            }
            gates.push(Gate {
                between: (first as u8, second as u8),
                at: threshold,
                kind,
                tree: on_tree,
            });
            joined = true;
        }
    }

    // Rooms and side crypts. Each district rolls on a stream of its own,
    // so that a hall kept in one leaves the next as it would have been.
    let mut districts = Vec::new();
    for (n, cell) in plan.cells.iter().enumerate() {
        world.rng = field::stage_rng(seed, &format!("district {n}"));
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
        // The sockets hung with the corridors are rooms of the district
        // by the ground they take; a plain one is kept as an ordinary
        // room. One that found no ground then waits until the district's
        // rooms are hung, and has side passages cut for it.
        let (hung, mut owed) = std::mem::take(&mut early[n]);
        for (chamber, plain, ground) in hung {
            for _ in 0..ground {
                count(&chamber);
            }
            if plain {
                rooms[n].push(Room {
                    chamber,
                    landing: false,
                });
            }
        }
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
                None,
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
                    None,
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

        for round in 0..=SPUR_ROUNDS {
            if owed.is_empty() {
                break;
            }
            if round > 0 {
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
            }
            walks = cutter.walks(cell.rect);
            owed = hang_sockets(
                world,
                &mut cutter,
                site,
                &mut open[n],
                &walks,
                theme,
                cell.tier,
                owed,
                &mut |chamber, plain, ground| {
                    for _ in 0..ground {
                        count(&chamber);
                    }
                    if plain {
                        rooms[n].push(Room {
                            chamber,
                            landing: false,
                        });
                    }
                },
            );
        }
        // The rooms, and a great hall most of all, can close the ways
        // round: cross passages are cut again until the district has them.
        for _ in 0..20 {
            let loops = crate::validate::shape(&world.levels[MAZE], cell.rect).loops;
            if loops >= crate::validate::LOOPS_A_DISTRICT {
                break;
            }
            let walks = cutter.walks(cell.rect);
            spurs(world, &mut cutter, site.zone, &walks, earth, 1, true);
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

    sink_pit(world, plan);

    watch("Filling the rooms");
    world.rng = field::stage_rng(seed, "population");
    for (n, cell) in plan.cells.iter().enumerate() {
        let theme = &c.themes[cell.theme];
        for room in &rooms[n] {
            furnish(world, theme, cell.tier, room);
        }
    }
    // The braziers somebody still tends, by the share of each district.
    let lit: Vec<usize> = world
        .structures
        .iter()
        .enumerate()
        .filter(|(_, s)| s.kind == StructureKind::Brazier && s.pos.level == MAZE)
        .map(|(i, _)| i)
        .collect();
    for i in lit {
        let pos = world.structures[i].pos;
        let zone = world.levels[MAZE].zone(pos.x, pos.y) as usize;
        let share = zone
            .checked_sub(1)
            .and_then(|z| plan.cells.get(z))
            .map_or(0, |cell| c.themes[cell.theme].rules.lit_braziers);
        if world.rng.percent(share) {
            world.structures[i].state = crate::entity::OpenState::Open;
        }
    }
    world.districts = districts;
    world.gates = gates;
}

/// Hangs the sockets kept in a district, each where there is room for
/// it; returns those that found none. Every socket counts toward the
/// district's rooms by the ground it takes (a large hall stands where
/// three rooms would), and `room` is told whether it is plain: an empty
/// socket is kept as an ordinary room, a tomb is not.
#[allow(clippy::too_many_arguments)]
fn hang_sockets(
    world: &mut World,
    cutter: &mut Cutter,
    site: Site,
    open: &mut Vec<Opening>,
    walks: &[(i32, i32)],
    theme: &DistrictTheme,
    tier: u8,
    owed: Vec<(crate::tomb::SocketSize, Option<String>)>,
    room: &mut dyn FnMut(Chamber, bool, u16),
) -> Vec<(crate::tomb::SocketSize, Option<String>)> {
    let mut left = Vec::new();
    for (size, id) in owed {
        let stamp = crate::tomb::SocketPlan::stamp_for(size, id.as_deref());
        let before = world.tombs.sockets.len();
        let hung = [false, true].into_iter().find_map(|far| {
            hang_room(
                world,
                cutter,
                site,
                open,
                walks,
                theme,
                tier,
                Role::Lair,
                far,
                Some(&stamp),
            )
        });
        let Some(chamber) = hung else {
            left.push((size, id));
            continue;
        };
        if let Some(socket) = world.tombs.sockets.get_mut(before) {
            socket.tier = tier;
        }
        let ground = match size {
            crate::tomb::SocketSize::Small => 1,
            _ => 3,
        };
        room(chamber, id.is_none(), ground);
    }
    left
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
    only: Option<&Stamp>,
) -> Option<Chamber> {
    let table: Vec<(&Stamp, u32)> = match only {
        Some(stamp) => vec![(stamp, 1)],
        None => stamps_for(theme, role, tier),
    };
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

/// Where the roof of the maze has fallen in under open moor: a hole in
/// the grass with a corridor at the bottom of it, for whoever has a
/// rope. Not in the first district, and under no mound or crypt.
fn sink_pit(world: &mut World, plan: &MazePlan) {
    let clear_above = |world: &World, x: i32, y: i32| {
        (-2..=2).all(|dy| {
            (-2..=2).all(|dx| {
                let (ax, ay) = (x + dx, y + dy);
                world.levels[field::SURFACE].in_bounds(ax, ay)
                    && matches!(
                        world.levels[field::SURFACE].tile(ax, ay),
                        Tile::Grass { .. }
                    )
                    && world.levels[field::SURFACE].zone(ax, ay) == 0
                    && world.levels[field::CRYPTS].tile(ax, ay) == Tile::Void
            })
        })
    };
    let bare = |world: &World, pos: GridPos| {
        world.levels[pos.level]
            .cell(pos.x, pos.y)
            .is_some_and(|c| !c.has_entities())
            && world.actor_at(pos).is_none()
    };
    for _ in 0..4000 {
        let n = world.rng.below_incl(plan.cells.len() as u32 - 1) as usize;
        if n == plan.start && plan.cells.len() > 1 {
            continue;
        }
        let (rx, ry, rw, rh) = plan.cells[n].rect;
        let x = world.rng.range(rx + EDGE + 2, rx + rw - EDGE - 3);
        let y = world.rng.range(ry + EDGE + 2, ry + rh - EDGE - 3);
        let below = GridPos::new(MAZE, x, y);
        let floor = matches!(
            world.levels[MAZE].tile(x, y),
            Tile::StoneFloor { .. } | Tile::EarthFloor
        );
        let top = GridPos::new(field::SURFACE, x, y);
        if !floor || !bare(world, below) || !clear_above(world, x, y) || !bare(world, top) {
            continue;
        }
        world.spawn_structure(StructureKind::Shaft, top);
        world.spawn_structure(StructureKind::ShaftFoot, below);
        return;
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
            let Some(kind) = kind_of(&entry.id) else {
                continue;
            };
            match guards.iter_mut().find(|(k, _)| *k == kind) {
                Some(row) => row.1 += entry.weight,
                None => guards.push((kind, entry.weight)),
            }
        }
    }
    if guards.is_empty() {
        guards.push((ActorKind::BoneWalker, 1));
    }
    // What rises from a coffin is of the dead; the living come in gangs.
    let mut risen: Vec<(ActorKind, u32)> = guards
        .iter()
        .copied()
        .filter(|(k, _)| {
            !matches!(
                k,
                ActorKind::RivalLooter | ActorKind::TombCultist | ActorKind::Scavenger
            )
        })
        .collect();
    if risen.is_empty() {
        risen.push((ActorKind::BoneWalker, 1));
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
        guards: &risen,
        boss: if share(theme, tier, "barrow_lord") > 0 {
            ActorKind::BarrowLord
        } else {
            ActorKind::Shambler
        },
    };
    populate(world, std::slice::from_ref(&room.chamber), &fill);

    if occupant {
        let mut kind = pick(&mut world.rng, &guards);
        // One gang to a district: the rest of its rooms are the dead's.
        let zone = room
            .chamber
            .marks
            .first()
            .map_or(0, |(_, p)| world.zone_at(*p));
        // And the cult keeps one cell to a district, three about a shrine.
        let band = match kind {
            ActorKind::RivalLooter => Some(Band::Looters),
            ActorKind::TombCultist => Some(Band::Cult),
            ActorKind::Scavenger => Some(Band::Scavenger),
            _ => None,
        };
        if let Some(band) = band {
            let here = world
                .gangs()
                .iter()
                .filter(|g| g.band == band && world.zone_at(g.home) == zone)
                .count();
            let most = if band == Band::Cult && theme.id == "shrine" {
                3
            } else {
                1
            };
            if here >= most {
                kind = pick(&mut world.rng, &risen);
            }
        }
        // As many as its kind goes about in, and the room has posts for.
        let group = kind.stats().map_or((1, 1), |s| s.group);
        let count = world.rng.range(group.0 as i32, group.1 as i32);
        let mut placed = Vec::new();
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
            // A gang keeps together: none of it takes a post the first
            // of them cannot see, behind a wall or a hidden door.
            let first = placed.first().map(|id| world.actor(*id).pos);
            let apart = band.is_some()
                && first.zip(at).is_some_and(|(first, at)| {
                    !crate::path::line_clear((first.x, first.y), (at.x, at.y), |x, y| {
                        world.blocks_sight(GridPos::new(first.level, x, y))
                    })
                });
            if let Some(at) = at.filter(|_| !apart) {
                placed.extend(world.spawn_actor(kind, at));
            }
        }
        match kind {
            ActorKind::RivalLooter | ActorKind::TombCultist => {
                // A gang is a gang whatever posts the room has.
                if let Some(first) = placed.first().map(|id| world.actor(*id).pos) {
                    world.muster(first, count as usize, kind, &mut placed);
                }
                let band = if kind == ActorKind::TombCultist {
                    Band::Cult
                } else {
                    Band::Looters
                };
                world.form_band(&placed, band);
            }
            ActorKind::Scavenger => {
                world.form_band(&placed, Band::Scavenger);
            }
            ActorKind::BoneHeap => {
                if let Some(first) = placed.first().map(|id| world.actor(*id).pos) {
                    world.set_prop_near(first);
                }
            }
            _ => {}
        }
    }
    haunt(world, theme, tier, room);
}

impl World {
    /// The districts of the maze under this field, if it has one.
    pub fn districts(&self) -> &[District] {
        &self.districts
    }

    /// The ways between the districts of the maze and what stands in
    /// each.
    pub fn gates(&self) -> &[Gate] {
        &self.gates
    }

    /// The rules of the district a tile lies in: how noise carries
    /// there, how flames burn, how dread grows.
    pub fn theme_rules_at(&self, pos: GridPos) -> Option<&'static stamp::ThemeRules> {
        self.district_at(pos).map(|d| &d.theme().rules)
    }

    /// Dread from one cause, as the district the looter is in deals it:
    /// a place that weighs on the nerve gives more, by chance where the
    /// share is not whole.
    pub(crate) fn dread_rise(&mut self, base: i32) -> i32 {
        let gain = self
            .theme_rules_at(self.player().pos)
            .map_or(100, |r| r.dread_gain) as i32;
        let (whole, part) = (base * gain / 100, (base * gain % 100) as u32);
        whole + self.play_rng.percent(part) as i32
    }

    /// A draught tries the open flame the looter carries, where the
    /// district has draughts. Called every ten turns underground.
    pub(crate) fn gutter(&mut self, events: &mut Vec<Event>) {
        let chance = self
            .theme_rules_at(self.player().pos)
            .map_or(0, |r| r.gutter_chance);
        if chance == 0 {
            return;
        }
        let Some(flame) = self
            .carried_light()
            .filter(|i| self.item(*i).kind == crate::entity::ItemKind::Torch)
        else {
            return;
        };
        if !self.play_rng.percent(chance) {
            return;
        }
        self.items[flame.0 as usize].lit = false;
        events.push(Event::Message(
            "A cold draught comes down the passage and takes your torch. It can be lit again."
                .into(),
        ));
        self.refresh_sight();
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
        self.mark_false_tombs(n, events);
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
    fn what_lies_in_wait_is_placed_where_its_kind_lies() {
        let (mut bog, mut spiders, mut niche, mut molds, mut kinds) = (0, 0, 0, 0, Vec::new());
        for seed in 0..6 {
            let w = generate(seed, &FieldParams::default());
            for l in w.lurks() {
                let cell = w.levels[MAZE].cell(l.pos.x, l.pos.y).unwrap();
                match l.kind {
                    ActorKind::BogDead => {
                        bog += 1;
                        assert_eq!(cell.tile, Tile::Water { deep: false });
                    }
                    ActorKind::CryptSpider => {
                        spiders += 1;
                        assert_eq!(cell.tile, Tile::Doorway);
                    }
                    ActorKind::NicheLurker => {
                        niche += 1;
                        assert!(l.in_niche);
                        assert!(cell
                            .structures
                            .iter()
                            .any(|s| w.structure(*s).kind == StructureKind::Niche));
                        let tier = w.district_at(l.pos).map_or(0, |d| d.tier);
                        assert!(tier >= 2, "a niche lurker in tier {tier}");
                    }
                    other => panic!("{other:?} does not lie in wait"),
                }
            }
            for m in w.molds() {
                molds += 1;
                let cell = w.levels[MAZE].cell(m.x, m.y).unwrap();
                assert!(!cell.structures.is_empty());
            }
            for (_, a) in w.actors() {
                if !kinds.contains(&a.kind) {
                    kinds.push(a.kind);
                }
            }
        }
        assert!(
            bog > 0 && spiders > 0 && niche > 0 && molds > 0,
            "{bog} bog-dead, {spiders} spiders, {niche} niche lurkers, {molds} molds"
        );
        for kind in [ActorKind::GraveBeetle, ActorKind::Ghoul] {
            assert!(kinds.contains(&kind), "no {kind:?} in six fields");
        }
    }

    #[test]
    fn the_living_come_in_gangs_with_a_leader_and_a_tomb_in_mind() {
        let (mut gangs, mut bound) = (0, 0);
        for seed in 0..6 {
            let w = generate(seed, &FieldParams::default());
            for (g, gang) in w.gangs().iter().enumerate() {
                if gang.band != Band::Looters {
                    continue;
                }
                gangs += 1;
                let alive = w.gang_alive(g);
                assert!((2..=4).contains(&alive.len()), "{} in a gang", alive.len());
                assert_eq!(w.actor(gang.leader).kind, ActorKind::GangLeader);
                assert!(!gang.name.contains('{') && !gang.leader_name.is_empty());
                let theme = w.district_at(gang.home).map(|d| d.theme().id.clone());
                assert!(
                    theme.is_some_and(|t| t == "keepers_quarters" || t == "old_diggings"),
                    "a gang where no theme sets one"
                );
                bound += gang.goal.is_some() as u32;
            }
            // Nobody living stands about alone.
            for (id, a) in w.actors() {
                // And no wall or hidden door stands between a gang's own.
                if let Some(g) = w.gang_of(id) {
                    let home = w.gangs()[g].home;
                    let seen =
                        crate::path::line_clear((home.x, home.y), (a.pos.x, a.pos.y), |x, y| {
                            w.blocks_sight(GridPos::new(home.level, x, y))
                        });
                    assert!(
                        seen,
                        "seed {seed}: one of {} out of sight of the rest",
                        w.gangs()[g].name
                    );
                }
                if matches!(
                    a.kind,
                    ActorKind::RivalLooter
                        | ActorKind::GangLeader
                        | ActorKind::TombCultist
                        | ActorKind::Scavenger
                ) {
                    assert!(w.gang_of(id).is_some());
                }
            }
        }
        assert!(gangs > 0 && bound > 0, "{gangs} gangs, {bound} with a tomb");
    }

    #[test]
    fn cultists_keep_cells_by_candlelight_and_scavengers_go_alone() {
        let (mut cells, mut alone, mut adepts, mut hooded) = (0, 0, 0, 0);
        for seed in 0..6 {
            let w = generate(seed, &FieldParams::default());
            for (g, gang) in w.gangs().iter().enumerate() {
                let alive = w.gang_alive(g);
                let theme = w
                    .district_at(gang.home)
                    .map(|d| d.theme().id.clone())
                    .unwrap_or_default();
                match gang.band {
                    Band::Looters => {}
                    Band::Cult => {
                        cells += 1;
                        assert!((3..=6).contains(&alive.len()), "{} in a cell", alive.len());
                        assert!(alive
                            .iter()
                            .all(|m| w.actor(*m).kind == ActorKind::TombCultist));
                        assert!(
                            ["shrine", "keepers_quarters", "old_diggings"]
                                .contains(&theme.as_str()),
                            "a cell in {theme}"
                        );
                        assert!(!gang.name.contains('{') && !gang.leader_name.contains('{'));
                        adepts += gang.adepts.len();
                        hooded += alive.len();
                        // Fresh candles burn near where they keep.
                        assert!(w.structures().any(|(_, s)| {
                            s.kind == StructureKind::Dressing(crate::entity::Dressing::Candles)
                                && s.pos.level == gang.home.level
                                && s.pos.distance(gang.home) <= 3
                        }));
                    }
                    Band::Scavenger => {
                        alone += 1;
                        assert_eq!(alive.len(), 1);
                        assert_eq!(w.actor(gang.leader).kind, ActorKind::Scavenger);
                        assert!(gang.pouch.is_some());
                    }
                }
            }
            // One cell to a district, three about a shrine.
            for (n, d) in w.districts().iter().enumerate() {
                let here = w
                    .gangs()
                    .iter()
                    .filter(|g| g.band == Band::Cult && w.zone_at(g.home) as usize == n + 1)
                    .count();
                assert!(here <= if d.theme().id == "shrine" { 3 } else { 1 });
            }
        }
        assert!(cells > 0 && alone > 0, "{cells} cells, {alone} scavengers");
        // About one in three knows a rite.
        assert!(
            adepts * 5 >= hooded && adepts * 2 <= hooded,
            "{adepts} of {hooded}"
        );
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

    /// A game with the looter set down on open floor in a district of
    /// the theme, with nothing wandering in.
    fn standing_in(theme: &str) -> World {
        let thief = Background::Thief;
        for seed in 0..40 {
            let mut w = World::new_game(seed, "Ansa", thief.character(), Some(thief));
            let Some(n) = w.districts().iter().position(|d| d.theme().id == theme) else {
                continue;
            };
            let level = &w.levels[MAZE];
            let spot = (0..level.height)
                .flat_map(|y| (0..level.width).map(move |x| (x, y)))
                .find(|(x, y)| {
                    level.zone(*x, *y) as usize == n + 1
                        && matches!(
                            level.tile(*x, *y),
                            Tile::StoneFloor { .. } | Tile::EarthFloor
                        )
                        && level.cell(*x, *y).is_some_and(|c| !c.has_entities())
                })
                .expect("open floor in the district");
            w.player_mut().pos = GridPos::new(MAZE, spot.0, spot.1);
            w.no_wandering = true;
            w.refresh_sight();
            return w;
        }
        panic!("no field with a district of {theme}");
    }

    #[test]
    fn a_district_sets_its_own_rules() {
        let w = World::new_game(
            3,
            "Ansa",
            Background::Thief.character(),
            Some(Background::Thief),
        );
        assert!(w.theme_rules_at(w.player().pos).is_none());

        // The drowned halls: wandering base 6 against the kin vaults' 5,
        // and dread at six fifths.
        let mut wet = standing_in("drowned_halls");
        let dry = standing_in("kin_vaults");
        assert_eq!(wet.wandering_chance(MAZE), dry.wandering_chance(MAZE) + 1);
        assert_eq!(wet.dread_rise(5), 6);
        // The keepers' quarters weigh less: four fifths, by chance.
        let mut calm = standing_in("keepers_quarters");
        let sum: i32 = (0..1000).map(|_| calm.dread_rise(1)).sum();
        assert!((720..=880).contains(&sum), "{sum}");
    }

    #[test]
    fn flames_burn_faster_in_the_old_diggings_and_draughts_take_them() {
        use crate::entity::{EquipSlot, ItemKind, ItemLocation};
        let lit_torch = |w: &mut World| {
            let bag = w.player_bag().expect("a pack");
            let torch = w
                .spawn_item(ItemKind::Torch, ItemLocation::Container(bag))
                .expect("room in the pack");
            let hand = [EquipSlot::OffHand, EquipSlot::MainHand]
                .into_iter()
                .find(|slot| w.player().equipment[slot.index()].is_none())
                .expect("a free hand");
            assert!(w.equip(torch, hand));
            w.items[torch.0 as usize].lit = true;
            w.items[torch.0 as usize].fuel = 1000;
            torch
        };
        let mut dug = standing_in("old_diggings");
        let torch = lit_torch(&mut dug);
        dug.burn(0, 100 * crate::schedule::TURN);
        assert_eq!(dug.item(torch).fuel, 1000 - 115);
        let mut plain = standing_in("kin_vaults");
        let torch = lit_torch(&mut plain);
        plain.burn(0, 100 * crate::schedule::TURN);
        assert_eq!(plain.item(torch).fuel, 900);

        // No draughts in the kin vaults; in the drowned halls a torch
        // goes out sooner or later, and says so.
        let mut events = Vec::new();
        for _ in 0..500 {
            plain.gutter(&mut events);
        }
        assert!(plain.item(torch).lit && events.is_empty());
        let mut wet = standing_in("drowned_halls");
        let torch = lit_torch(&mut wet);
        let mut tries = 0;
        while wet.item(torch).lit && tries < 500 {
            wet.gutter(&mut events);
            tries += 1;
        }
        assert!(!wet.item(torch).lit, "still burning after {tries} draughts");
        assert!(tries > 1 || !events.is_empty());
        assert!(matches!(&events[0], Event::Message(m) if m.contains("draught")));
    }

    #[test]
    fn every_way_between_districts_has_what_its_gate_says() {
        use crate::entity::StructureKind as K;
        let mut seen = std::collections::HashSet::new();
        for seed in 0..6 {
            let w = generate(seed, &FieldParams::default());
            assert!(!w.gates().is_empty());
            for g in w.gates() {
                seen.insert(g.kind);
                let here: Vec<&crate::entity::Structure> = w.levels[MAZE]
                    .cell(g.at.x, g.at.y)
                    .unwrap()
                    .structures
                    .iter()
                    .map(|s| w.structure(*s))
                    .collect();
                let has = |k: K| here.iter().any(|s| s.kind == k);
                let tile = w.levels[MAZE].tile(g.at.x, g.at.y);
                match g.kind {
                    GateKind::Archway => assert!(here.is_empty() && tile == Tile::Doorway),
                    GateKind::Door => assert!(has(K::Door) && !here[0].locked),
                    GateKind::LockedSeal => assert!(has(K::Door) && here[0].locked),
                    GateKind::BrickedWall => assert!(has(K::BrickedWall)),
                    GateKind::Rubble => assert!(has(K::Rubble)),
                    GateKind::SecretDoor => assert!(has(K::SecretDoor) && here[0].hidden),
                    GateKind::Portcullis => assert!(has(K::Portcullis)),
                    GateKind::FloodedStretch => {
                        assert_eq!(tile, Tile::Water { deep: false })
                    }
                }
                assert!(!g.tree || g.kind.is_fair(), "seed {seed}: {g:?}");
            }
        }
        // Six fields show most of the table.
        assert!(seen.len() >= 6, "{seen:?}");
    }

    #[test]
    fn a_rope_goes_down_the_pit_in_the_moor_and_up_again() {
        use crate::entity::{ItemKind, ItemLocation, StructureKind as K};
        use crate::world::{Interaction, InteractionTarget};
        let thief = Background::Thief;
        let mut w = World::new_game(4, "Ansa", thief.character(), Some(thief));
        w.no_wandering = true;
        let (x, y) = crate::validate::pits(&w)[0];
        let top = GridPos::new(field::SURFACE, x, y);
        let pit = w.levels[field::SURFACE]
            .cell(x, y)
            .unwrap()
            .structures
            .iter()
            .copied()
            .find(|s| w.structure(*s).kind == K::Shaft)
            .expect("the pit's mouth");
        // Nothing of any crypt lies between.
        assert_eq!(w.levels[field::CRYPTS].tile(top.x, top.y), Tile::Void);
        w.player_mut().pos = top.offset(0, 1);
        w.refresh_sight();
        if w.best_tool(ItemKind::Rope).is_none() {
            let bag = w.player_bag().unwrap();
            w.spawn_item(ItemKind::Rope, ItemLocation::Container(bag));
        }
        let target = InteractionTarget::Structure(pit);
        // Whatever of the dead stands under the hole is not this test's.
        let below = GridPos::new(MAZE, top.x, top.y);
        if let Some(a) = w.actor_at(below) {
            w.actors[a.0 as usize].alive = false;
        }
        let tied = w.perform(Action::Interact(target, Interaction::TieRope));
        let climbed = w.perform(Action::Interact(target, Interaction::Climb));
        let here = w.player().pos;
        assert_eq!(
            (here.level, here.x, here.y),
            (MAZE, top.x, top.y),
            "{tied:?} {climbed:?}"
        );
        assert!(w.district_at(here).is_some());
        let foot = w.levels[MAZE].cell(here.x, here.y).unwrap().structures[0];
        w.perform(Action::Interact(
            InteractionTarget::Structure(foot),
            Interaction::Climb,
        ));
        assert_eq!(w.player().pos.level, field::SURFACE);
        assert!(w.player().pos.is_adjacent(top));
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
