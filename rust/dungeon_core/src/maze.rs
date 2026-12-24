//! The maze under a field: districts side by side, each with a few great
//! works set into it, corridors laid about them by its theme's recipe or
//! from one to the next, rooms from stamps along those, and ways to its
//! neighbours.
//!
//! The maze is the third level of a maze field and shares the field's
//! grid, so the stair in a mound's crypt comes down on the same tile.
//! Building runs in this order: the ground of each district, links, tiers
//! and themes are planned before any mound is raised, so that the mounds
//! that lead down can be chosen; then, once the crypts stand, each
//! district gets the landings under its stairs, the sockets kept in it,
//! its great works, its corridors, the ways to its neighbours, and its
//! rooms and side crypts.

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
use crate::passages;
use crate::rng::Rng;
use crate::stamp::{self, content, DistrictTheme, Layout, Maze, Role, Stamp};
use crate::tile::{Tile, WallPiece};
use crate::works::{self, Style};
use crate::world::{Event, World};

/// The level the maze is on.
pub const MAZE: usize = 2;

/// Rock left standing along the border of a district, on either side.
/// Only the links between districts cross it.
const EDGE: i32 = 2;

/// The outermost tiles of the level, which no district has.
const RIM: i32 = 3;

/// How far a border may stray from the straight, to either side.
const STRAY: i32 = 5;

/// Tiles of common border that make two districts neighbours.
const BORDER: u32 = 24;

/// The ground of a district the themes' counts of rooms are meant for.
const USUAL_GROUND: i32 = 6400;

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
    /// The smallest rectangle its ground lies in: x, y, width, height in
    /// tiles. Borders are uneven, so that neighbours' may overlap a little.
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
    /// The smallest rectangle its ground lies in.
    pub rect: (i32, i32, i32, i32),
    /// Tiles of ground it has.
    pub ground: i32,
    pub tier: u8,
    pub theme: usize,
    /// Links between it and the first district.
    pub steps: u8,
}

/// The maze before anything is cut.
#[derive(Debug, Clone)]
pub(crate) struct MazePlan {
    pub cells: Vec<CellPlan>,
    /// Whose ground each tile of the level is: a district's place in
    /// `cells` and one, or `ROCK`.
    pub ground: Vec<u16>,
    /// The width of the level.
    pub width: i32,
    /// The fewest side crypts a maze of its kind is meant to have.
    pub side_crypts: i32,
    pub links: Vec<(usize, usize)>,
    /// How many of `links`, from the first, are the spanning tree: the
    /// ways that must be passable with common tools.
    pub tree: usize,
    /// Which links are behind a secret door.
    pub secret: Vec<bool>,
    /// The district nearest the trail, where the tiers begin.
    pub start: usize,
    /// Drawn by hand for a kept house (`delves.rs`).
    pub drawn: bool,
}

/// A maze as somebody drew it: letters for districts.
pub(crate) struct Drawing<'a> {
    pub shape: &'a [String],
    /// Tiles to a side of a letter.
    pub cell: i32,
    /// Each letter with its theme and tier, the first district first.
    pub districts: Vec<(char, usize, u8)>,
}

/// The letter the hill stands over, which is of the first district.
pub(crate) const UNDER_THE_HILL: char = '@';

impl Drawing<'_> {
    pub fn size(&self) -> (i32, i32) {
        let w = self.shape.iter().map(|r| r.len()).max().unwrap_or(0);
        (w as i32 * self.cell, self.shape.len() as i32 * self.cell)
    }

    /// The letter of a tile, as drawn or turned over.
    fn letter(&self, (x, y): (i32, i32), (over_x, over_y): (bool, bool)) -> Option<char> {
        let (w, h) = self.size();
        if x < 0 || y < 0 || x >= w || y >= h {
            return None;
        }
        let x = if over_x { w - 1 - x } else { x };
        let y = if over_y { h - 1 - y } else { y };
        let row = self.shape[(y / self.cell) as usize].as_bytes();
        let c = *row.get((x / self.cell) as usize)? as char;
        (c != '.').then_some(c)
    }

    /// The middle of the letter under the hill.
    pub fn under_hill(&self, over: (bool, bool)) -> (i32, i32) {
        let (w, h) = self.size();
        let found = self.shape.iter().enumerate().find_map(|(y, row)| {
            let x = row.find(UNDER_THE_HILL)?;
            Some((x as i32, y as i32))
        });
        let (x, y) = found.unwrap_or((0, 0));
        let (x, y) = (x * self.cell + self.cell / 2, y * self.cell + self.cell / 2);
        (
            if over.0 { w - 1 - x } else { x },
            if over.1 { h - 1 - y } else { y },
        )
    }
}

/// Lays a drawing out with its corner at `at` in a level of a size, with
/// borders that stray a little from the drawn ones.
pub(crate) fn drawn(
    rng: &mut Rng,
    drawing: &Drawing,
    over: (bool, bool),
    at: (i32, i32),
    (w, h): (i32, i32),
) -> MazePlan {
    let n = drawing.districts.len();
    let (dw, dh) = drawing.size();
    let by_row = strays(rng, dh + 1, -STRAY / 2, STRAY / 2);
    let by_col = strays(rng, dw + 1, -STRAY / 2, STRAY / 2);
    let owner = |x: i32, y: i32| -> u16 {
        let (x, y) = (x - at.0, y - at.1);
        if x < 0 || y < 0 || x >= dw || y >= dh {
            return u16::MAX;
        }
        let strayed = (x + by_row[y as usize], y + by_col[x as usize]);
        let letter = drawing.letter(strayed, over).map(|c| {
            if c == UNDER_THE_HILL {
                drawing.districts[0].0
            } else {
                c
            }
        });
        let place = |c: char| drawing.districts.iter().position(|d| d.0 == c);
        letter.and_then(place).map_or(u16::MAX, |i| i as u16)
    };
    let mut ground = vec![ROCK; (w * h) as usize];
    let mut border = vec![0u32; n * n];
    for y in at.1.max(EDGE)..(at.1 + dh).min(h - EDGE) {
        for x in at.0.max(EDGE)..(at.0 + dw).min(w - EDGE) {
            let own = owner(x, y);
            if own == u16::MAX {
                continue;
            }
            for b in [owner(x + 1, y), owner(x, y + 1)] {
                if b != own && b != u16::MAX {
                    border[own as usize * n + b as usize] += 1;
                    border[b as usize * n + own as usize] += 1;
                }
            }
            let deep =
                (-EDGE..=EDGE).all(|dy| (-EDGE..=EDGE).all(|dx| owner(x + dx, y + dy) == own));
            if deep {
                ground[(y * w + x) as usize] = own + 1;
            }
        }
    }
    drop_scraps(&mut ground, w);

    // The first way into each district is one of the tree; any two others
    // that meet are joined as well, one of those ways behind a hidden door.
    let mut steps = vec![u8::MAX; n];
    steps[0] = 0;
    let mut links = Vec::new();
    let mut queue = VecDeque::from([0]);
    while let Some(a) = queue.pop_front() {
        for b in 0..n {
            if steps[b] == u8::MAX && border[a * n + b] >= BORDER / 2 {
                steps[b] = steps[a] + 1;
                links.push((a, b));
                queue.push_back(b);
            }
        }
    }
    let tree = links.len();
    for a in 0..n {
        for b in a + 1..n {
            if border[a * n + b] >= BORDER / 2
                && !links.contains(&(a, b))
                && !links.contains(&(b, a))
            {
                links.push((a, b));
            }
        }
    }
    let mut secret = vec![false; links.len()];
    if links.len() > tree {
        secret[rng.range(tree as i32, links.len() as i32 - 1) as usize] = true;
    }
    let mut bounds = vec![(i32::MAX, i32::MAX, i32::MIN, i32::MIN, 0); n];
    for (i, own) in ground.iter().enumerate().filter(|(_, own)| **own != ROCK) {
        let (x, y) = (i as i32 % w, i as i32 / w);
        let b = &mut bounds[*own as usize - 1];
        *b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y), b.4 + 1);
    }
    let cells = bounds
        .into_iter()
        .zip(&drawing.districts)
        .zip(&steps)
        .map(
            |(((x0, y0, x1, y1, ground), (_, theme, tier)), steps)| CellPlan {
                rect: (x0, y0, x1 - x0 + 1, y1 - y0 + 1),
                ground,
                tier: *tier,
                theme: *theme,
                steps: *steps,
            },
        )
        .collect();
    MazePlan {
        cells,
        ground,
        width: w,
        side_crypts: 0,
        links,
        tree,
        secret,
        start: 0,
        drawn: true,
    }
}

impl MazePlan {
    /// The same maze under a part of a larger level.
    pub fn embed(&mut self, (dx, dy): (i32, i32), (w, h): (i32, i32)) {
        let mut ground = vec![ROCK; (w * h) as usize];
        for (i, own) in self.ground.iter().enumerate() {
            let (x, y) = (i as i32 % self.width, i as i32 / self.width);
            ground[((y + dy) * w + x + dx) as usize] = *own;
        }
        self.ground = ground;
        self.width = w;
        for cell in &mut self.cells {
            cell.rect.0 += dx;
            cell.rect.1 += dy;
        }
    }

    /// Whose ground a tile is, if anyone's.
    fn owner(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.width {
            return None;
        }
        match self.ground.get((y * self.width + x) as usize) {
            Some(&ROCK) | None => None,
            Some(&zone) => Some(zone as usize - 1),
        }
    }

    /// The district a tile lies in with `inset` tiles to spare.
    pub fn cell_at(&self, x: i32, y: i32, inset: i32) -> Option<usize> {
        let own = self.owner(x, y)?;
        let all = [-inset, 0, inset].into_iter().all(|dy| {
            [-inset, 0, inset]
                .into_iter()
                .all(|dx| self.owner(x + dx, y + dy) == Some(own))
        });
        all.then_some(own)
    }

    /// Where a way may be cut straight from one of two districts to the
    /// other: which is which, the last tile of the first, the step, and
    /// how many tiles of rock lie between. Clear of the corners, so that
    /// the way comes out between walls.
    fn crossings(&self, a: usize, b: usize) -> Vec<Crossing> {
        let (ra, rb) = (self.cells[a].rect, self.cells[b].rect);
        let mut out = Vec::new();
        for y in ra.1.min(rb.1)..(ra.1 + ra.3).max(rb.1 + rb.3) {
            for x in ra.0.min(rb.0)..(ra.0 + ra.2).max(rb.0 + rb.2) {
                let Some(first) = self.owner(x, y).filter(|o| *o == a || *o == b) else {
                    continue;
                };
                let second = if first == a { b } else { a };
                for step in [(1, 0), (0, 1)] {
                    let at = |k: i32, j: i32| {
                        self.owner(x + step.0 * k + step.1 * j, y + step.1 * k + step.0 * j)
                    };
                    let rock = (1..=2 * EDGE + 2)
                        .take_while(|k| at(*k, 0).is_none())
                        .count() as i32;
                    let straight = rock >= 2 * EDGE
                        && (-1..=1).all(|j| {
                            at(0, j) == Some(first)
                                && at(rock + 1, j) == Some(second)
                                && (1..=rock).all(|k| at(k, j).is_none())
                        });
                    if straight {
                        out.push((first, second, (x, y), step, rock));
                    }
                }
            }
        }
        out
    }
}

/// A place for a way between two districts: see [`MazePlan::crossings`].
type Crossing = (usize, usize, (i32, i32), (i32, i32), i32);

/// Where a length of ground is cut in `n` parts: the ends and the cuts
/// between them, each strayed from the even by up to `stray`.
fn parts(rng: &mut Rng, length: i32, n: i32, stray: i32) -> Vec<i32> {
    (0..=n)
        .map(|i| {
            let even = length * i / n;
            if i == 0 || i == n {
                even
            } else {
                even + rng.range(-stray, stray)
            }
        })
        .collect()
}

/// How far a border lies to one side at every tile along it: a stretch
/// this way, a stretch that.
fn strays(rng: &mut Rng, length: i32, lo: i32, hi: i32) -> Vec<i32> {
    let mut out = Vec::new();
    while (out.len() as i32) < length {
        let by = rng.range(lo, hi);
        for _ in 0..rng.range(9, 26) {
            out.push(by);
        }
    }
    out
}

/// Shares the level out among `cols` by `rows` districts: columns of
/// uneven width, each cut across at heights of its own, with borders
/// that step in and out. `u16::MAX` is nobody's.
fn share_out(rng: &mut Rng, (w, h): (i32, i32), cols: i32, rows: i32) -> Vec<u16> {
    let (iw, ih) = (w - 2 * RIM, h - 2 * RIM);
    let xs = parts(rng, iw, cols, iw / cols / 7);
    let sides: Vec<Vec<i32>> = (0..=cols)
        .map(|i| {
            // The outer border only ever steps inward.
            let lo = if i == 0 { 0 } else { -STRAY };
            let hi = if i == cols { 0 } else { STRAY };
            strays(rng, ih, lo, hi)
        })
        .collect();
    let across: Vec<Vec<(i32, Vec<i32>)>> = (0..cols)
        .map(|_| {
            let ys = parts(rng, ih, rows, ih / rows / 9);
            ys.into_iter()
                .enumerate()
                .map(|(i, y)| {
                    let lo = if i == 0 { 0 } else { -STRAY };
                    let hi = if i as i32 == rows { 0 } else { STRAY };
                    (y, strays(rng, iw, lo, hi))
                })
                .collect()
        })
        .collect();
    let mut owner = vec![u16::MAX; (w * h) as usize];
    for y in 0..ih {
        for x in 0..iw {
            let over = |i: usize| x >= xs[i] + sides[i][y as usize];
            let col = (0..cols as usize).find(|&i| over(i) && !over(i + 1));
            let Some(col) = col else {
                continue;
            };
            let cuts = &across[col];
            let under = |j: usize| y >= cuts[j].0 + cuts[j].1[x as usize];
            let row = (0..rows as usize).find(|&j| under(j) && !under(j + 1));
            let Some(row) = row else {
                continue;
            };
            owner[((y + RIM) * w + x + RIM) as usize] = (row as i32 * cols) as u16 + col as u16;
        }
    }
    owner
}

/// Where two borders cross, a few tiles may be cut off from the rest of
/// their district. Those stay rock.
fn drop_scraps(ground: &mut [u16], w: i32) {
    let mut piece = vec![0usize; ground.len()];
    // Whose each piece is, and how large.
    let mut pieces: Vec<(u16, u32)> = Vec::new();
    for from in 0..ground.len() {
        let who = ground[from];
        if who == ROCK || piece[from] != 0 {
            continue;
        }
        let name = pieces.len() + 1;
        let mut size = 0;
        let mut stack = vec![from];
        piece[from] = name;
        while let Some(i) = stack.pop() {
            size += 1;
            // The rim about the level is nobody's, so no step from ground
            // that is somebody's leaves the level.
            for next in [i - 1, i + 1, i - w as usize, i + w as usize] {
                if ground[next] == who && piece[next] == 0 {
                    piece[next] = name;
                    stack.push(next);
                }
            }
        }
        pieces.push((who, size));
    }
    for (tile, piece) in ground.iter_mut().zip(piece) {
        if *tile == ROCK {
            continue;
        }
        let size = pieces[piece - 1].1;
        if pieces
            .iter()
            .any(|(who, other)| who == tile && *other > size)
        {
            *tile = ROCK;
        }
    }
}

/// Shares the ground out among the districts, joins them, and deals each
/// a tier by its distance from the trail and a theme for its tier.
pub(crate) fn plan(
    rng: &mut Rng,
    maze: &Maze,
    size: (i32, i32),
    tiers: (u8, u8),
    trail_x: i32,
) -> MazePlan {
    let cell = maze.district_cell as i32;
    let (cols, rows) = ((size.0 / cell).max(1), (size.1 / cell).max(1));
    let all = (cols * rows) as usize;
    let count = (rng.range(maze.districts.0 as i32, maze.districts.1 as i32) as usize).min(all);
    let shares = share_out(rng, size, cols, rows);
    let share_at = |x: i32, y: i32| {
        if x < 0 || y < 0 || x >= size.0 || y >= size.1 {
            u16::MAX
        } else {
            shares[(y * size.0 + x) as usize]
        }
    };
    // How much border each two have in common.
    let mut border = vec![0u32; all * all];
    for y in 0..size.1 {
        for x in 0..size.0 {
            let a = share_at(x, y);
            for b in [share_at(x + 1, y), share_at(x, y + 1)] {
                if a != b && a != u16::MAX && b != u16::MAX {
                    border[a as usize * all + b as usize] += 1;
                    border[b as usize * all + a as usize] += 1;
                }
            }
        }
    }
    let beside = |a: usize, b: usize| border[a * all + b] >= BORDER;
    // The trail comes in from the south: the first district is the one
    // under its head.
    let start_cell = (0..size.1)
        .rev()
        .map(|y| share_at(trail_x, y))
        .find(|s| *s != u16::MAX)
        .unwrap_or(0) as usize;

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

    // A spanning tree grown from the first district, then more links. No
    // district has more than four.
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for a in 0..ids.len() {
        for b in a + 1..ids.len() {
            if beside(ids[a], ids[b]) {
                pairs.push((a, b));
            }
        }
    }
    let ways_of = |links: &[(usize, usize)], a: usize| {
        links.iter().filter(|(x, y)| *x == a || *y == a).count()
    };
    let mut links: Vec<(usize, usize)> = Vec::new();
    let mut inside = vec![false; ids.len()];
    inside[start] = true;
    loop {
        let mut frontier: Vec<(usize, usize)> = pairs
            .iter()
            .copied()
            .filter(|(a, b)| inside[*a] != inside[*b])
            .collect();
        if frontier.is_empty() {
            break;
        }
        // Not all from one, while another will do.
        let thin: Vec<(usize, usize)> = frontier
            .iter()
            .copied()
            .filter(|(a, b)| ways_of(&links, if inside[*a] { *a } else { *b }) < 3)
            .collect();
        if !thin.is_empty() {
            frontier = thin;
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
    // A district that hangs by a single way in and has a second
    // neighbour gets another first, from the neighbour with the fewest.
    let mut added = 0;
    for a in 0..ids.len() {
        if ways_of(&links, a) >= 2 {
            continue;
        }
        let other = (0..spare.len())
            .filter(|i| spare[*i].0 == a || spare[*i].1 == a)
            .min_by_key(|i| {
                let (p, q) = spare[*i];
                ways_of(&links, if p == a { q } else { p })
            });
        if let Some(i) = other {
            links.push(spare.swap_remove(i));
            added += 1;
        }
    }
    while added < extra {
        spare.retain(|(a, b)| ways_of(&links, *a) < 4 && ways_of(&links, *b) < 4);
        if spare.is_empty() {
            break;
        }
        let i = rng.below_incl(spare.len() as u32 - 1) as usize;
        links.push(spare.swap_remove(i));
        added += 1;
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

    // Everyone's ground, less the rock along every border.
    let mut ground = vec![ROCK; (size.0 * size.1) as usize];
    for y in 0..size.1 {
        for x in 0..size.0 {
            let own = share_at(x, y);
            let Some(n) = ids.iter().position(|i| *i as u16 == own) else {
                continue;
            };
            let deep =
                (-EDGE..=EDGE).all(|dy| (-EDGE..=EDGE).all(|dx| share_at(x + dx, y + dy) == own));
            if deep {
                ground[(y * size.0 + x) as usize] = n as u16 + 1;
            }
        }
    }
    drop_scraps(&mut ground, size.0);
    let mut bounds = vec![(i32::MAX, i32::MAX, i32::MIN, i32::MIN, 0); ids.len()];
    for y in 0..size.1 {
        for x in 0..size.0 {
            let own = ground[(y * size.0 + x) as usize];
            if own != ROCK {
                let b = &mut bounds[own as usize - 1];
                *b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y), b.4 + 1);
            }
        }
    }
    let cells = bounds
        .into_iter()
        .enumerate()
        .map(|(n, (x0, y0, x1, y1, ground))| CellPlan {
            rect: (x0, y0, x1 - x0 + 1, y1 - y0 + 1),
            ground,
            tier: tier_of(far[n]).clamp(1, 5),
            theme: dealt[n],
            steps: far[n].min(250) as u8,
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
        ground,
        width: size.0,
        side_crypts: maze.side_crypts.0 as i32,
        links,
        tree,
        secret,
        start,
        drawn: false,
    }
}

/// What is known of the maze level while it is cut.
pub(crate) struct Cutter {
    /// Who may cut each tile: a district, `ROCK` or `CARVED`.
    pub taken: Vec<u16>,
    /// Corridor floor, as against the floor of rooms: the district it is
    /// of, or 0.
    corridor: Vec<u16>,
    w: i32,
    h: i32,
}

impl Cutter {
    pub fn i(&self, x: i32, y: i32) -> usize {
        (y * self.w + x) as usize
    }

    fn inside(&self, x: i32, y: i32) -> bool {
        x >= 1 && y >= 1 && x < self.w - 1 && y < self.h - 1
    }

    /// Whether a tile is floor of a corridor, whosever it is.
    pub fn is_walk(&self, x: i32, y: i32) -> bool {
        self.inside(x, y) && self.corridor[self.i(x, y)] != 0
    }

    /// Whether a district's way may go over a tile: ground of its own
    /// not cut yet, or a corridor it has.
    pub fn passes(&self, zone: u16, x: i32, y: i32) -> bool {
        self.inside(x, y)
            && (self.taken[self.i(x, y)] == zone || self.corridor[self.i(x, y)] == zone)
    }

    /// Whether a tile is a district's own and not cut yet.
    fn uncut(&self, zone: u16, x: i32, y: i32) -> bool {
        self.inside(x, y) && self.taken[self.i(x, y)] == zone
    }

    /// Cuts one tile of corridor if the district may cut there.
    fn floor(&mut self, world: &mut World, zone: u16, x: i32, y: i32, tile: Tile) {
        if !self.inside(x, y) {
            return;
        }
        let i = self.i(x, y);
        if self.taken[i] == zone || self.taken[i] == ROCK {
            self.taken[i] = CARVED;
            self.corridor[i] = zone;
            world.levels[MAZE].set_tile(x, y, tile);
            world.levels[MAZE].set_zone(x, y, zone);
        }
    }

    /// Cuts a corridor along tiles each beside the last, on the
    /// district's own ground only.
    fn lay(
        &mut self,
        world: &mut World,
        zone: u16,
        tiles: &[(i32, i32)],
        width: i32,
        earth: bool,
        wet: bool,
    ) {
        for (n, &(x, y)) in tiles.iter().enumerate() {
            let beside = [
                n.checked_sub(1).map(|i| tiles[i]),
                tiles.get(n + 1).copied(),
            ];
            let along = beside.iter().flatten().any(|o| o.0 != x);
            let down = beside.iter().flatten().any(|o| o.1 != y);
            for k in 0..width {
                for j in 0..width {
                    if (j > 0 && !down) || (k > 0 && !along) {
                        continue;
                    }
                    if self.uncut(zone, x + j, y + k) {
                        let tile = ground(world, earth, wet);
                        self.floor(world, zone, x + j, y + k, tile);
                    }
                }
            }
        }
    }

    /// Cuts a corridor from a tile to the nearest the district has, if
    /// there is a way. True as well where the tile is one already.
    fn join(&mut self, world: &mut World, zone: u16, from: (i32, i32), earth: bool) -> bool {
        let way = passages::route(self, zone, &[from], None, |x, y| {
            self.corridor[self.i(x, y)] == zone
        });
        let Some(way) = way else {
            return false;
        };
        self.lay(world, zone, &way, 1, earth, false);
        true
    }

    /// The corridor tiles of a district.
    fn walks(&self, zone: u16, rect: (i32, i32, i32, i32)) -> Vec<(i32, i32)> {
        let mut tiles = Vec::new();
        for y in rect.1 - 2 * EDGE..rect.1 + rect.3 + 2 * EDGE {
            for x in rect.0 - 2 * EDGE..rect.0 + rect.2 + 2 * EDGE {
                if self.inside(x, y) && self.corridor[self.i(x, y)] == zone {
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
        taken: plan.ground.clone(),
        corridor: vec![0; (w * h) as usize],
        w,
        h,
    };

    // Landings under the stairs first, then what each district was laid
    // out for, and its corridors about that.
    let mut rooms: Vec<Vec<Room>> = plan.cells.iter().map(|_| Vec::new()).collect();
    let mut open: Vec<Vec<Opening>> = plan.cells.iter().map(|_| Vec::new()).collect();
    let mut landings: Vec<Vec<Vec<Opening>>> = plan.cells.iter().map(|_| Vec::new()).collect();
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
                    landings[n].push(openings);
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
    // The sockets each district keeps are set down first, while there is
    // ground for them, then its great works, and the corridors go round
    // them. What was set down, and what sockets are still owed.
    type Set = Vec<(Chamber, bool, u16)>;
    type Owed = Vec<(crate::tomb::SocketSize, Option<String>)>;
    let mut early: Vec<(Set, Owed)> = Vec::new();
    for (n, cell) in plan.cells.iter().enumerate() {
        let theme = &c.themes[cell.theme];
        let earth = theme.ground == stamp::Ground::Earth;
        let site = Site {
            level: MAZE,
            zone: n as u16 + 1,
        };
        world.rng = field::stage_rng(seed, &format!("socket {n}"));
        let (mut set, mut owed): (Set, Owed) = (Vec::new(), Vec::new());
        // The ways in of each thing set down, and how many must open:
        // every one of a landing's.
        let mut mouths: Vec<(Vec<Opening>, usize)> = std::mem::take(&mut landings[n])
            .into_iter()
            .map(|openings| (openings, usize::MAX))
            .collect();
        for (_, size, id) in sockets.iter().filter(|(d, _, _)| *d == n) {
            let stamp = crate::tomb::SocketPlan::stamp_for(*size, id.as_deref());
            let before = world.tombs.sockets.len();
            let Some((chamber, openings)) = set_down(world, &mut cutter, site, cell, &stamp) else {
                owed.push((*size, id.clone()));
                continue;
            };
            if let Some(socket) = world.tombs.sockets.get_mut(before) {
                socket.tier = cell.tier;
            }
            set.push((chamber, id.is_none(), ground_of(*size)));
            mouths.push((openings, 1));
        }
        early.push((set, owed));

        world.rng = field::stage_rng(seed, &format!("works {n}"));
        for (chambers, openings) in lay_works(world, &mut cutter, site, cell, theme) {
            rooms[n].extend(chambers.into_iter().map(|chamber| Room {
                chamber,
                landing: false,
            }));
            mouths.push((openings, 2));
        }

        world.rng = field::stage_rng(seed, &format!("ways {n}"));
        let runs = if world.rng.percent(theme.works.woven) {
            // From a way in or two of each to those of the others.
            let mut ports = Vec::new();
            for (openings, _) in &mouths {
                let mut own: Vec<(i32, i32)> = openings
                    .iter()
                    .map(|o| o.beyond())
                    .filter(|(x, y)| cutter.passes(site.zone, *x, *y))
                    .collect();
                while own.len() > 2 {
                    let i = world.rng.below_incl(own.len() as u32 - 1) as usize;
                    own.swap_remove(i);
                }
                ports.extend(own);
            }
            passages::woven(&mut world.rng, theme, cell.rect, &ports)
        } else {
            passages::recipe(&mut world.rng, theme, cell.rect)
        };
        for run in runs {
            let tiles = passages::trace(&mut world.rng, &cutter, site.zone, &run);
            cutter.lay(world, site.zone, &tiles, run.width, earth, run.wet);
        }
        join_up(world, &mut cutter, site.zone, cell.rect, earth);

        // The ways in to what was set down: enough that it is not a blind
        // alley, and most of the rest.
        for (mut openings, least) in mouths {
            for i in (1..openings.len()).rev() {
                let j = world.rng.below_incl(i as u32) as usize;
                openings.swap(i, j);
            }
            // The front, where it has one, before any other.
            openings.sort_by_key(|o| o.glyph != 'E');
            let mut opened = 0;
            for opening in openings {
                let (x, y) = opening.beyond();
                let wanted = opened < least || (least > 1 && world.rng.percent(60));
                if wanted && cutter.join(world, site.zone, (x, y), earth) {
                    let width = opening.tiles.len().min(3);
                    let door = width == 1 && world.rng.percent(45);
                    open_up(world, MAZE, &opening, width, door);
                    opened += 1;
                } else {
                    open[n].push(opening);
                }
            }
        }
        // Ways round: cross passages until the district has its loops,
        // with one to spare for what the rooms may close.
        for tries in 0..48 {
            let loops = crate::validate::shape(&world.levels[MAZE], cell.rect).loops;
            if loops > crate::validate::LOOPS_A_DISTRICT {
                break;
            }
            let walks = cutter.walks(site.zone, cell.rect);
            let clear = 3 - tries / 16;
            spurs(world, &mut cutter, site.zone, &walks, earth, clear, true);
        }
    }

    // The ways between districts: straight through the rock between two,
    // then on by the shortest way to each side's corridors.
    world.rng = field::stage_rng(seed, "carving");
    let mut gates: Vec<Gate> = Vec::new();
    for (link, &(a, b)) in plan.links.iter().enumerate() {
        let mut places = plan.crossings(a, b);
        let mut joined = false;
        while !joined && !places.is_empty() {
            let i = world.rng.below_incl(places.len() as u32 - 1) as usize;
            let (first, second, start, step, rock) = places.swap_remove(i);
            // The two ends of the cut, each a tile of its own district.
            let end = (start.0 + step.0 * (rock + 1), start.1 + step.1 * (rock + 1));
            let (zf, zs) = (first as u16 + 1, second as u16 + 1);
            let earth_f = c.themes[plan.cells[first].theme].ground == stamp::Ground::Earth;
            let earth_s = c.themes[plan.cells[second].theme].ground == stamp::Ground::Earth;
            // Each side must find its corridors before the rock is cut.
            if !cutter.can_reach(zf, start) || !cutter.can_reach(zs, end) {
                continue;
            }
            // Nor may the cut open into another beside it.
            let beside = (1..=rock).any(|k| {
                let (x, y) = (start.0 + step.0 * k, start.1 + step.1 * k);
                [-1, 0, 1]
                    .iter()
                    .any(|j| cutter.is_walk(x + step.1 * j, y + step.0 * j))
            });
            if beside {
                continue;
            }
            cutter.join(world, zf, start, earth_f);
            cutter.join(world, zs, end, earth_s);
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
                let zone = if n < rock / 2 { zf } else { zs };
                let tile = ground(world, false, wet);
                cutter.floor(world, zone, at.0, at.1, tile);
                if n == rock / 2 {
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
    let least = if plan.drawn { 2400 } else { 4600 };
    let share = |cell: &CellPlan, n: i32| n * cell.ground.clamp(least, 8400) / USUAL_GROUND;
    // The deep themes bury few in side crypts. Where the field is made of
    // those alone, each is asked for more, until the whole maze has what
    // its kind of field is meant to have.
    let asked: i32 = plan
        .cells
        .iter()
        .map(|cell| {
            let (least, most) = c.themes[cell.theme].side_crypts;
            share(cell, (least as i32 + 3 * most as i32) / 4)
        })
        .sum();
    let asked = asked.max(1);
    let meant = plan.side_crypts.max(asked);
    let mut districts = Vec::new();
    for (n, cell) in plan.cells.iter().enumerate() {
        world.rng = field::stage_rng(seed, &format!("district {n}"));
        let theme = &c.themes[cell.theme];
        let earth = theme.ground == stamp::Ground::Earth;
        let site = Site {
            level: MAZE,
            zone: n as u16 + 1,
        };
        let (mut placed_rooms, mut placed_cells, mut placed_lairs) = (0u16, 0u16, 0u8);
        // More in a large district and fewer in a small one, less what
        // the great works brought with them.
        let mut worked: Vec<Role> = rooms[n]
            .iter()
            .filter(|r| !r.landing)
            .map(|r| r.chamber.role)
            .collect();
        let cells_of = worked.iter().filter(|r| **r == Role::Cell).count() as i32;
        let (least, most) = theme.rooms;
        let want_rooms = share(cell, world.rng.range(least as i32, most as i32));
        let want_rooms = (want_rooms - (worked.len() as i32 - cells_of)).max(0);
        // The upper half of what the theme allows: the field's count of
        // side crypts is reached only with every district well filled.
        let (least, most) = (theme.side_crypts.0 as i32, theme.side_crypts.1 as i32);
        let want_cells = share(cell, world.rng.range((least + most) / 2, most)) * meant / asked;
        let want_cells = (want_cells - cells_of).max(0);
        let want_lairs = world.rng.range(theme.lairs.0 as i32, theme.lairs.1 as i32) as u8;
        let mut wanted: Vec<Role> = Vec::new();
        for (role, count) in &theme.required {
            for _ in 0..*count {
                match worked.iter().position(|r| r == role) {
                    Some(i) => {
                        worked.swap_remove(i);
                    }
                    None => wanted.push(*role),
                }
            }
        }
        for _ in 0..want_lairs {
            wanted.push(Role::Lair);
        }
        let fixed = wanted.len();
        while wanted.len() < want_rooms as usize + want_lairs as usize {
            wanted.push(pick(&mut world.rng, &theme.role_shares));
        }
        // Side crypts among the rest, so that neither crowds the other
        // off the corridors; what the theme must have comes first.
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
        let mut walks = cutter.walks(site.zone, cell.rect);
        let mut missed: Vec<Role> = Vec::new();
        let mut count = |chamber: &Chamber| match chamber.role {
            Role::Cell => placed_cells += 1,
            Role::Lair => {
                placed_lairs += 1;
                placed_rooms += 1;
            }
            _ => placed_rooms += 1,
        };
        for room in rooms[n].iter().filter(|r| !r.landing) {
            count(&room.chamber);
        }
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
                walks = cutter.walks(site.zone, cell.rect);
            }
        }
        // What found no room along the first corridors gets side
        // passages cut for it into the ground still standing.
        for round in 0..SPUR_ROUNDS {
            if missed.is_empty() {
                break;
            }
            let cut = spurs(
                world,
                &mut cutter,
                site.zone,
                &walks,
                earth,
                spur_room(round),
                false,
            );
            if cut == 0 && spur_room(round) == 1 {
                break;
            }
            walks = cutter.walks(site.zone, cell.rect);
            let again = std::mem::take(&mut missed);
            for role in again {
                // What is left has no ground for a hall.
                let role = match role {
                    Role::Hall | Role::Vault if round >= SPUR_ROUNDS / 2 => Role::Chamber,
                    role => role,
                };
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
                    spur_room(round - 1),
                    false,
                );
                if cut == 0 && spur_room(round - 1) == 1 {
                    break;
                }
            }
            walks = cutter.walks(site.zone, cell.rect);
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
        for tries in 0..30 {
            let loops = crate::validate::shape(&world.levels[MAZE], cell.rect).loops;
            if loops >= crate::validate::LOOPS_A_DISTRICT {
                break;
            }
            let walks = cutter.walks(site.zone, cell.rect);
            let clear = 3 - tries / 10;
            spurs(world, &mut cutter, site.zone, &walks, earth, clear, true);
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
    for (n, cell) in plan.cells.iter().enumerate() {
        if !matches!(c.themes[cell.theme].layout, Layout::CaveWalk { .. }) {
            fill_blind(world, &mut cutter, n as u16 + 1, cell.rect);
        }
    }

    wall_up(world);
    field::dress_walls(world, MAZE);

    // A kept house has its one door.
    if !plan.drawn {
        sink_pit(world, plan, &cutter);
    }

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
            .map_or(0, |cell| world.rules_of(cell.theme).lit_braziers);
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
        room(chamber, id.is_none(), ground_of(size));
    }
    left
}

/// How many rooms a socket stands for, by the ground it takes.
fn ground_of(size: crate::tomb::SocketSize) -> u16 {
    match size {
        crate::tomb::SocketSize::Small => 1,
        _ => 3,
    }
}

/// Whether a drawing can be set down with its corner at `at` and leave
/// ground to walk all the way round it, two tiles wide.
fn stands_clear(cutter: &Cutter, zone: u16, halo: &[(i32, i32)], at: (i32, i32)) -> bool {
    halo.iter()
        .all(|(x, y)| cutter.uncut(zone, at.0 + x, at.1 + y))
}

/// Every tile of a drawing, and every one within two tiles of it.
fn halo(grid: &stamp::Grid) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    for y in -2..grid.h + 2 {
        for x in -2..grid.w + 2 {
            let near = (-2..=2).any(|dy| (-2..=2).any(|dx| grid.at(x + dx, y + dy) != ' '));
            if near {
                out.push((x, y));
            }
        }
    }
    out
}

/// Somewhere in a district a drawing stands clear, by chance.
fn clear_place(
    rng: &mut Rng,
    cutter: &Cutter,
    zone: u16,
    rect: (i32, i32, i32, i32),
    grid: &stamp::Grid,
    tries: u32,
) -> Option<(i32, i32)> {
    let (free_x, free_y) = (rect.2 - grid.w, rect.3 - grid.h);
    if free_x < 0 || free_y < 0 {
        return None;
    }
    let halo = halo(grid);
    (0..tries).find_map(|_| {
        let at = (rect.0 + rng.range(0, free_x), rect.1 + rng.range(0, free_y));
        stands_clear(cutter, zone, &halo, at).then_some(at)
    })
}

/// Sets a stamp down by itself on a district's open ground, turned any
/// way it may be, for its corridors to be led to.
fn set_down(
    world: &mut World,
    cutter: &mut Cutter,
    site: Site,
    cell: &CellPlan,
    stamp: &Stamp,
) -> Option<(Chamber, Vec<Opening>)> {
    for _ in 0..8 {
        let turns = if stamp.rotate {
            world.rng.below_incl(3) as u8
        } else {
            0
        };
        let mirror = stamp.mirror && world.rng.percent(50);
        let grid = stamp.grid().transformed(turns, mirror);
        let at = clear_place(&mut world.rng, cutter, site.zone, cell.rect, &grid, 40);
        if let Some((x, y)) = at {
            let taken = &mut cutter.taken;
            return Some(field::carve(world, taken, site, stamp, &grid, x, y, false));
        }
    }
    None
}

/// The most of a district's ground its great works may stand on.
const WORKED_PERCENT: i32 = 42;

/// Sets a district's great works down on its open ground: as many as its
/// theme asks, no kind twice before every kind has had its turn. Each
/// comes back as the rooms in it and the ways into it.
fn lay_works(
    world: &mut World,
    cutter: &mut Cutter,
    site: Site,
    cell: &CellPlan,
    theme: &DistrictTheme,
) -> Vec<(Vec<Chamber>, Vec<Opening>)> {
    let shares = &theme.works;
    let mut count = world
        .rng
        .range(shares.count.0 as i32, shares.count.1 as i32);
    if cell.ground > USUAL_GROUND * 6 / 5 {
        count += 1;
    }
    let style = Style {
        cells: stamps_for(theme, Role::Cell, cell.tier),
        wet: matches!(theme.layout, Layout::Causeways { .. }),
        living: shares.living,
        house: false,
    };
    let mut kinds = shares.kinds.clone();
    let mut out = Vec::new();
    // Ground is left for the corridors and for rooms along them.
    let mut left = cell.ground * WORKED_PERCENT / 100;
    for _ in 0..count {
        if kinds.is_empty() {
            kinds = shares.kinds.clone();
        }
        // One that finds no ground gives way to another kind.
        while !kinds.is_empty() {
            let table: Vec<(usize, u32)> =
                kinds.iter().enumerate().map(|(i, k)| (i, k.1)).collect();
            let (kind, _) = kinds.swap_remove(pick(&mut world.rng, &table));
            let placed = (0..3).find_map(|_| {
                let work = works::draw(&mut world.rng, kind, &style);
                let turns = world.rng.below_incl(3) as u8;
                let work = work.transformed(turns, world.rng.percent(50));
                let grid = &work.grid;
                if (grid.w + 4) * (grid.h + 4) > left {
                    return None;
                }
                clear_place(&mut world.rng, cutter, site.zone, cell.rect, grid, 60)
                    .map(|at| (work, at))
            });
            if let Some((work, at)) = placed {
                left -= (work.grid.w + 4) * (work.grid.h + 4);
                let taken = &mut cutter.taken;
                out.push(field::carve_work(
                    world,
                    taken,
                    site,
                    theme.ground,
                    &work,
                    at,
                ));
                break;
            }
        }
    }
    out
}

/// How often side passages are cut for rooms that found no place, and
/// how many at a time.
const SPUR_ROUNDS: usize = 16;
const SPURS_A_ROUND: usize = 8;

/// The rock a side passage keeps on either side: enough for a small room
/// at first, less as the ground runs out.
fn spur_room(round: usize) -> i32 {
    match round {
        0..=3 => 4,
        4..=7 => 3,
        8..=10 => 2,
        _ => 1,
    }
}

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

/// Cuts side passages off a district's corridors into ground nothing has
/// used: straight, one wide, with `clear` tiles of rock on either side,
/// until they meet another corridor or run out of room. One that must
/// join two corridors, or else a round of them. Returns how many were cut.
fn spurs(
    world: &mut World,
    cutter: &mut Cutter,
    zone: u16,
    walks: &[(i32, i32)],
    earth: bool,
    clear: i32,
    must_join: bool,
) -> usize {
    let count = if must_join { 1 } else { SPURS_A_ROUND };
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
        let mut length = 0;
        let mut joins = false;
        for k in 1..=reach {
            let (ax, ay) = (x + dx * k, y + dy * k);
            if !cutter.inside(ax, ay) {
                break;
            }
            if cutter.is_walk(ax, ay) {
                joins = k > 1;
                break;
            }
            // Rock on both sides, so that it is a passage and not a
            // widening of what it runs beside.
            if (-clear..=clear).any(|j| !cutter.uncut(zone, ax + dy * j, ay + dx * j)) {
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
        passages::route(self, zone, &[from], None, |x, y| {
            self.corridor[self.i(x, y)] == zone
        })
        .is_some()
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
    for _ in 0..40 {
        let walks = cutter.walks(zone, rect);
        let Some(&first) = walks.first() else {
            return;
        };
        let level = &world.levels[MAZE];
        let own = |x: i32, y: i32| cutter.corridor[cutter.i(x, y)] == zone;
        let reached = field::flood(level, &[first], own);
        let apart: Vec<(i32, i32)> = walks
            .iter()
            .copied()
            .filter(|(x, y)| !reached[cutter.i(*x, *y)])
            .collect();
        let Some(&lost) = apart.first() else {
            return;
        };
        // One stray piece at a time, from all of it at once.
        let piece = field::flood(level, &[lost], own);
        let sources: Vec<(i32, i32)> = apart
            .iter()
            .copied()
            .filter(|(x, y)| piece[cutter.i(*x, *y)])
            .collect();
        let way = passages::route(cutter, zone, &sources, None, |x, y| {
            own(x, y) && reached[cutter.i(x, y)]
        });
        if let Some(way) = way {
            cutter.lay(world, zone, &way, 1, earth, false);
        } else {
            // No way to it: fill it in again rather than leave it lost.
            for (x, y) in sources {
                let i = cutter.i(x, y);
                cutter.corridor[i] = 0;
                world.levels[MAZE].set_tile(x, y, Tile::Void);
                world.levels[MAZE].set_zone(x, y, 0);
            }
        }
    }
}

/// Where the roof of the maze has fallen in under open moor: a hole in
/// the grass with a corridor at the bottom of it, for whoever has a
/// rope. Not in the first district, and under no mound or crypt.
fn sink_pit(world: &mut World, plan: &MazePlan, cutter: &Cutter) {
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
        let x = world.rng.range(rx + 1, rx + rw - 2);
        let y = world.rng.range(ry + 1, ry + rh - 2);
        let below = GridPos::new(MAZE, x, y);
        let own = world.levels[MAZE].zone(x, y) as usize == n + 1;
        // Never in among whoever lies in a room.
        let floor = own
            && cutter.is_walk(x, y)
            && matches!(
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
fn fill_blind(world: &mut World, cutter: &mut Cutter, zone: u16, rect: (i32, i32, i32, i32)) {
    let open = |world: &World, x: i32, y: i32| {
        let t = world.levels[MAZE].tile(x, y);
        t.is_walkable() || matches!(t, Tile::Water { .. })
    };
    let blind = |world: &World, cutter: &Cutter, x: i32, y: i32| {
        cutter.is_walk(x, y)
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
        .walks(zone, rect)
        .into_iter()
        .filter(|(x, y)| blind(world, cutter, *x, *y))
        .collect();
    while let Some((x, y)) = stack.pop() {
        if !blind(world, cutter, x, y) {
            continue;
        }
        let i = cutter.i(x, y);
        cutter.corridor[i] = 0;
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
        self.district_at(pos)
            .map(|d| self.rules_of(d.theme as usize))
    }

    /// The rules of a theme under this ground: a kept house has a law of
    /// its own on top of them.
    fn rules_of(&self, theme: usize) -> &'static stamp::ThemeRules {
        match self.delve_here() {
            Some(delve) => delve.rules(theme),
            None => &content().themes[theme].rules,
        }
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

    /// The plan of an ordinary field's maze, and the size of its level.
    fn planned(seed: u64) -> (MazePlan, (i32, i32)) {
        let profile = content().profile(&FieldParams::default().profile).unwrap();
        let size = (profile.size.0 as i32, profile.size.1 as i32);
        let mut rng = field::stage_rng(seed, "districts");
        let maze = profile.maze.as_ref().unwrap();
        (plan(&mut rng, maze, size, (1, 3), size.0 / 2), size)
    }

    #[test]
    fn the_ground_is_shared_out_unevenly_and_neighbours_meet() {
        for seed in 0..60 {
            let (p, (w, h)) = planned(seed);
            let at = |x: i32, y: i32| p.ground[(y * w + x) as usize];
            let sizes: Vec<i32> = p.cells.iter().map(|c| c.ground).collect();
            let (least, most) = (sizes.iter().min().unwrap(), sizes.iter().max().unwrap());
            assert!(*least >= USUAL_GROUND / 2, "seed {seed}: {sizes:?}");
            assert!(most - least >= USUAL_GROUND / 8, "seed {seed}: {sizes:?}");
            for (n, cell) in p.cells.iter().enumerate() {
                // Its ground is where it is said to be, and all in one.
                let (rx, ry, rw, rh) = cell.rect;
                let own: Vec<(i32, i32)> = (0..h)
                    .flat_map(|y| (0..w).map(move |x| (x, y)))
                    .filter(|(x, y)| at(*x, *y) == n as u16 + 1)
                    .collect();
                assert_eq!(own.len() as i32, cell.ground);
                assert!(own
                    .iter()
                    .all(|(x, y)| (rx..rx + rw).contains(x) && (ry..ry + rh).contains(y)));
                let mut seen = vec![false; (w * h) as usize];
                let mut stack = vec![own[0]];
                seen[(own[0].1 * w + own[0].0) as usize] = true;
                let mut together = 0;
                while let Some((x, y)) = stack.pop() {
                    together += 1;
                    for (dx, dy) in stamp::DIR4 {
                        let (nx, ny) = (x + dx, y + dy);
                        if at(nx, ny) == n as u16 + 1 && !seen[(ny * w + nx) as usize] {
                            seen[(ny * w + nx) as usize] = true;
                            stack.push((nx, ny));
                        }
                    }
                }
                assert_eq!(
                    together,
                    own.len(),
                    "seed {seed}: district {n} is in pieces"
                );
                // Its borders step in and out.
                let left: std::collections::BTreeSet<i32> = (ry + rh / 4..ry + rh * 3 / 4)
                    .filter_map(|y| (rx..rx + rw).find(|x| at(*x, y) == n as u16 + 1))
                    .collect();
                let right: std::collections::BTreeSet<i32> = (ry + rh / 4..ry + rh * 3 / 4)
                    .filter_map(|y| (rx..rx + rw).rev().find(|x| at(*x, y) == n as u16 + 1))
                    .collect();
                assert!(left.len() + right.len() > 2, "seed {seed}: {n} is a box");
            }
            // Those that are linked face each other along enough of their
            // border for a way through: past the rock left between them,
            // and a step or two of it.
            const APART: i32 = 2 * EDGE + 2;
            for &(a, b) in &p.links {
                let (a, b) = (a as u16 + 1, b as u16 + 1);
                let mut border = 0;
                for y in 0..h - APART {
                    for x in 0..w - APART {
                        let from = at(x, y);
                        if from != a && from != b {
                            continue;
                        }
                        let to = a + b - from;
                        border += u32::from(at(x + 1, y) != from)
                            * u32::from((2..=APART).any(|k| at(x + k, y) == to));
                        border += u32::from(at(x, y + 1) != from)
                            * u32::from((2..=APART).any(|k| at(x, y + k) == to));
                    }
                }
                assert!(border >= 5, "seed {seed}: {a} and {b} share {border}");
            }
        }
    }

    #[test]
    fn every_theme_is_given_its_great_works_and_ground_is_left() {
        let mut world = generate(3, &FieldParams::default());
        let mut plan = planned(3).0;
        let (w, h) = (world.levels[MAZE].width, world.levels[MAZE].height);
        for (t, theme) in content().themes.iter().enumerate() {
            let mut halls = 0;
            for (n, cell) in plan.cells.iter_mut().enumerate() {
                cell.theme = t;
                cell.tier = theme.tiers.0;
                world.levels[MAZE] = crate::map::Level::new(w, h);
                world.rng = field::stage_rng(n as u64, "works");
                let mut cutter = Cutter {
                    taken: plan.ground.clone(),
                    corridor: vec![0; (w * h) as usize],
                    w,
                    h,
                };
                let site = Site {
                    level: MAZE,
                    zone: n as u16 + 1,
                };
                let works = lay_works(&mut world, &mut cutter, site, cell, theme);
                assert!(
                    works.len() >= theme.works.count.0 as usize,
                    "{}: {} works in district {n}",
                    theme.id,
                    works.len()
                );
                let cut = cutter.taken.iter().filter(|t| **t == CARVED).count() as i32;
                assert!(
                    cut * 100 <= cell.ground * WORKED_PERCENT,
                    "{}: {cut} of {}",
                    theme.id,
                    cell.ground
                );
                for (chambers, openings) in &works {
                    assert!(
                        !openings.is_empty(),
                        "{}: a work nobody can enter",
                        theme.id
                    );
                    halls += chambers.iter().filter(|c| c.role != Role::Passage).count();
                }
            }
            assert!(halls >= plan.cells.len() * 4, "{}: {halls} rooms", theme.id);
        }
    }

    #[test]
    fn no_two_districts_are_cut_alike() {
        // The floor of each, as seen from its own corner.
        let mut seen = std::collections::HashSet::new();
        for seed in 0..4 {
            let w = generate(seed, &FieldParams::default());
            let level = &w.levels[MAZE];
            for (n, d) in w.districts().iter().enumerate() {
                let (rx, ry, rw, rh) = d.rect;
                let floor: Vec<bool> = (ry..ry + rh)
                    .flat_map(|y| (rx..rx + rw).map(move |x| (x, y)))
                    .map(|(x, y)| level.tile(x, y).is_walkable())
                    .collect();
                assert!(seen.insert(floor), "seed {seed}: district {n}");
            }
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
        let maze = &w.levels[MAZE];
        let (x, y) = (maze.width / 2, maze.height);
        let first = ds.iter().find(|d| d.steps == 0).unwrap();
        assert!(first.rect.0 <= x && x < first.rect.0 + first.rect.2);
        assert!(first.rect.1 + first.rect.3 >= y - RIM - STRAY);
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
        let climbed = w.perform(Action::Interact(
            InteractionTarget::Structure(foot),
            Interaction::Climb,
        ));
        assert_eq!(w.player().pos.level, field::SURFACE, "{climbed:?}");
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
