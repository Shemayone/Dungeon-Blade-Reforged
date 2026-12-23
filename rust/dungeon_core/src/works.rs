//! The great works of a tomb: whole pieces of a plan that somebody once
//! laid out as one thing. A street of side crypts all alike, a pillared
//! hall, a block of rooms wall to wall, a star of tombs about one hub, a
//! catacomb cut like a chessboard, burrows that follow no plan at all.
//!
//! A stamp is one room; a work is many, drawn to its own measure each
//! time. The maze sets a few into every district before its corridors
//! are cut, and a great barrow may be raised over one. What comes out is
//! a grid in the glyphs of `data/stamps/README.md`, so the generator cuts
//! it as it cuts a stamp, with a list of the rooms in it.
//!
//! How the drawing goes: floor first, then [`Draft::wall`] stands wall
//! round it, then niches and furniture, each put down only where the
//! floor stays whole.

use serde::Deserialize;

use crate::data::pick;
use crate::rng::Rng;
use crate::stamp::{Class, Grid, Role, Stamp, DIR4};

/// What a work is, by the shape of its plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
pub enum WorkKind {
    /// A corridor with side crypts of one pattern, door facing door.
    Street,
    /// An eight-sided hub with a tomb on each slanting side.
    Star,
    /// A long hall of pillars with recesses down its walls.
    GreatHall,
    /// A narrow hall with burial fingers cut into both sides.
    Comb,
    /// Lanes crossing between square piers, the dead in the piers.
    Catacomb,
    /// Rooms wall to wall inside one outline.
    Block,
    /// Rooms one behind the other on a single axis.
    Enfilade,
    /// A tomb inside a walk that goes all the way round it.
    Nested,
    /// An open court with small rooms on every side.
    Cloister,
    /// A broad avenue between recesses, to a shrine at its head.
    Procession,
    /// Burrows and dens in bare earth.
    Warren,
    /// Four arms about a crossing, a grave at the end of each.
    Cruciform,
    /// A round chamber with a ring of pillars.
    Rotunda,
}

impl WorkKind {
    pub const ALL: [WorkKind; 13] = [
        WorkKind::Street,
        WorkKind::Star,
        WorkKind::GreatHall,
        WorkKind::Comb,
        WorkKind::Catacomb,
        WorkKind::Block,
        WorkKind::Enfilade,
        WorkKind::Nested,
        WorkKind::Cloister,
        WorkKind::Procession,
        WorkKind::Warren,
        WorkKind::Cruciform,
        WorkKind::Rotunda,
    ];
}

/// What the place a work stands in asks of it.
pub(crate) struct Style {
    /// The side crypts a street may be lined with, and their weights.
    pub cells: Vec<(&'static Stamp, u32)>,
    /// Standing water lies in it.
    pub wet: bool,
    /// People lived here, and few are buried.
    pub living: bool,
    /// A hill raised for one house: most tombs in it hold one grave.
    pub house: bool,
}

/// Left, top, width and height.
pub(crate) type Rect = (i32, i32, i32, i32);

/// A work as drawn: its grid, and the rooms in it with their walls.
#[derive(Debug, Clone)]
pub(crate) struct Work {
    pub grid: Grid,
    pub rooms: Vec<(Role, Rect)>,
}

impl Work {
    /// The work turned a quarter turn clockwise `turns` times, mirrored
    /// left to right first if asked, as [`Grid::transformed`] turns it.
    pub fn transformed(&self, turns: u8, mirror: bool) -> Work {
        let mut rooms = self.rooms.clone();
        let (mut w, mut h) = (self.grid.w, self.grid.h);
        if mirror {
            for (_, r) in &mut rooms {
                r.0 = w - r.0 - r.2;
            }
        }
        for _ in 0..turns % 4 {
            for (_, r) in &mut rooms {
                *r = (h - r.1 - r.3, r.0, r.3, r.2);
            }
            (w, h) = (h, w);
        }
        Work {
            grid: self.grid.transformed(turns, mirror),
            rooms,
        }
    }

    /// The room a tile belongs to: the smallest that holds it, so that a
    /// tomb within a hall keeps its own.
    pub fn room_at(&self, x: i32, y: i32) -> Option<usize> {
        (0..self.rooms.len())
            .filter(|&n| {
                let (rx, ry, rw, rh) = self.rooms[n].1;
                x >= rx && y >= ry && x < rx + rw && y < ry + rh
            })
            .min_by_key(|&n| self.rooms[n].1 .2 * self.rooms[n].1 .3)
    }
}

/// How the corners of a room are finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    Square,
    /// Corners cut back by so many tiles.
    Cut(i32),
    Round,
}

/// A work while it is drawn.
pub(crate) struct Draft {
    w: i32,
    h: i32,
    cells: Vec<char>,
    pub rooms: Vec<(Role, Rect)>,
}

impl Draft {
    pub fn new(w: i32, h: i32) -> Draft {
        Draft {
            w,
            h,
            cells: vec![' '; (w * h) as usize],
            rooms: Vec::new(),
        }
    }

    pub fn at(&self, x: i32, y: i32) -> char {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            ' '
        } else {
            self.cells[(y * self.w + x) as usize]
        }
    }

    pub fn put(&mut self, x: i32, y: i32, ch: char) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.cells[(y * self.w + x) as usize] = ch;
        }
    }

    pub fn fill(&mut self, (x, y, w, h): Rect, ch: char) {
        for cy in y..y + h {
            for cx in x..x + w {
                self.put(cx, cy, ch);
            }
        }
    }

    /// Lays the floor of a room and notes it, walls and all. The rect is
    /// of the floor.
    pub fn room(&mut self, role: Role, (x, y, w, h): Rect, shape: Shape) {
        for cy in 0..h {
            for cx in 0..w {
                let inside = match shape {
                    Shape::Square => true,
                    Shape::Cut(c) => {
                        let (dx, dy) = (cx.min(w - 1 - cx), cy.min(h - 1 - cy));
                        dx + dy >= c
                    }
                    Shape::Round => {
                        let (dx, dy) = (2 * cx - (w - 1), 2 * cy - (h - 1));
                        dx * dx * h * h + dy * dy * w * w <= w * w * h * h
                    }
                };
                if inside {
                    self.put(x + cx, y + cy, '.');
                }
            }
        }
        self.rooms.push((role, (x - 1, y - 1, w + 2, h + 2)));
    }

    /// Copies a grid in. Where two walls fall on one another the one
    /// with more in it stays.
    fn blit(&mut self, grid: &Grid, x: i32, y: i32) {
        for (gx, gy) in grid.positions() {
            let ch = grid.at(gx, gy);
            if ch == ' ' || (ch == '#' && self.at(x + gx, y + gy) != ' ') {
                continue;
            }
            self.put(x + gx, y + gy, ch);
        }
    }

    /// Stands wall round everything that is walked on. A way in or out
    /// is part of the wall it is cut in, and gets none beyond it.
    pub fn wall(&mut self) {
        let mut walls = Vec::new();
        for y in 0..self.h {
            for x in 0..self.w {
                if self.at(x, y) != ' ' {
                    continue;
                }
                let beside = (-1..=1).any(|dy| {
                    (-1..=1).any(|dx| {
                        !matches!(
                            self.at(x + dx, y + dy),
                            ' ' | '#' | 'N' | 'F' | 'e' | 'E' | '+' | '\'' | 'X' | '?' | 'G'
                        )
                    })
                });
                if beside {
                    walls.push((x, y));
                }
            }
        }
        for (x, y) in walls {
            self.put(x, y, '#');
        }
    }

    fn open(&self, x: i32, y: i32) -> bool {
        matches!(
            crate::stamp::class_of(self.at(x, y)),
            Class::Open | Class::Obstacle
        )
    }

    /// Whether all that is walked on hangs together, with the furniture
    /// taken to be in the way.
    fn whole(&self) -> bool {
        let start = (0..self.h)
            .flat_map(|y| (0..self.w).map(move |x| (x, y)))
            .find(|&(x, y)| self.open(x, y));
        let Some(start) = start else {
            return true;
        };
        let mut seen = vec![false; self.cells.len()];
        let mut stack = vec![start];
        seen[(start.1 * self.w + start.0) as usize] = true;
        let mut reached = 1;
        while let Some((x, y)) = stack.pop() {
            for (dx, dy) in DIR4 {
                let (nx, ny) = (x + dx, y + dy);
                if self.open(nx, ny) && !seen[(ny * self.w + nx) as usize] {
                    seen[(ny * self.w + nx) as usize] = true;
                    reached += 1;
                    stack.push((nx, ny));
                }
            }
        }
        let all = (0..self.h)
            .flat_map(|y| (0..self.w).map(move |x| (x, y)))
            .filter(|&(x, y)| self.open(x, y))
            .count();
        reached == all
    }

    /// Whether a tile is right before a way through a wall.
    fn by_a_way(&self, x: i32, y: i32) -> bool {
        DIR4.iter().any(|(dx, dy)| {
            matches!(
                self.at(x + dx, y + dy),
                'e' | 'E' | '+' | '\'' | 'X' | '?' | 'G' | '%'
            )
        })
    }

    /// Stands a thing on bare floor, unless it would stop a way or cut
    /// the floor in two.
    pub fn stand(&mut self, x: i32, y: i32, ch: char) -> bool {
        if !matches!(self.at(x, y), '.' | ',') || self.by_a_way(x, y) {
            return false;
        }
        let was = self.at(x, y);
        self.put(x, y, ch);
        let solid = !matches!(crate::stamp::class_of(ch), Class::Open | Class::Obstacle);
        if solid && !self.whole() {
            self.put(x, y, was);
            return false;
        }
        true
    }

    /// The bare floor of a room by its place in the list.
    pub fn floor(&self, room: usize) -> Vec<(i32, i32)> {
        let (x, y, w, h) = self.rooms[room].1;
        let mut tiles = Vec::new();
        for cy in y + 1..y + h - 1 {
            for cx in x + 1..x + w - 1 {
                let inner = self.rooms.iter().enumerate().any(|(n, (_, r))| {
                    n != room
                        && r.2 * r.3 < w * h
                        && cx >= r.0
                        && cy >= r.1
                        && cx < r.0 + r.2
                        && cy < r.1 + r.3
                });
                if matches!(self.at(cx, cy), '.' | ',') && !inner {
                    tiles.push((cx, cy));
                }
            }
        }
        tiles
    }

    /// Cuts up to `count` niches into bare wall that faces a room, away
    /// from its corners and its ways.
    fn niches(&mut self, rng: &mut Rng, room: usize, count: i32) {
        let mut walls: Vec<(i32, i32)> = Vec::new();
        for (x, y) in self.floor(room) {
            for (dx, dy) in DIR4 {
                let (wx, wy) = (x + dx, y + dy);
                if self.at(wx, wy) == '#' && !walls.contains(&(wx, wy)) {
                    walls.push((wx, wy));
                }
            }
        }
        for _ in 0..count {
            if walls.is_empty() {
                return;
            }
            let n = rng.below_incl(walls.len() as u32 - 1) as usize;
            let (x, y) = walls.swap_remove(n);
            self.put(x, y, 'N');
        }
    }

    /// Puts one of a glyph on a floor tile `fit` likes best, by chance
    /// among equals. False when there was nowhere for it.
    pub fn lay(
        &mut self,
        rng: &mut Rng,
        room: usize,
        ch: char,
        fit: impl Fn(&Draft, i32, i32) -> i32,
    ) -> bool {
        let mut spots: Vec<(i32, (i32, i32))> = self
            .floor(room)
            .into_iter()
            .filter(|&(x, y)| !self.by_a_way(x, y))
            .map(|(x, y)| (fit(self, x, y) * 8 + rng.range(0, 7), (x, y)))
            .collect();
        spots.sort_by_key(|s| std::cmp::Reverse(s.0));
        spots
            .into_iter()
            .take(12)
            .any(|(_, (x, y))| self.stand(x, y, ch))
    }

    /// How many sides of a floor tile are wall.
    pub fn walled(&self, x: i32, y: i32) -> i32 {
        DIR4.iter()
            .filter(|(dx, dy)| matches!(self.at(x + dx, y + dy), '#' | 'N' | 'F'))
            .count() as i32
    }

    /// Furnishes a plain room for what it is: the graves and goods of a
    /// tomb, the benches of a chamber, and the sockets the district fills
    /// by its own table.
    pub fn furnish(&mut self, rng: &mut Rng, room: usize, style: &Style) {
        let role = self.rooms[room].0;
        let area = self.floor(room).len() as i32;
        if area < 4 {
            return;
        }
        let wall = |d: &Draft, x: i32, y: i32| d.walled(x, y);
        let middle = |d: &Draft, x: i32, y: i32| -d.walled(x, y);
        let mut things: Vec<char> = Vec::new();
        match role {
            Role::Cell => {
                if rng.percent(if style.house { 45 } else { 60 }) {
                    things.push('S');
                } else {
                    things.extend(['U', 'U']);
                }
                if rng.percent(35) {
                    things.push('U');
                }
                self.niches(rng, room, rng_count(area, 14).min(2));
            }
            Role::Tomb => {
                let graves = if style.house {
                    1 + i32::from(rng.percent(20))
                } else {
                    pick(rng, &[(1, 45), (2, 40), (3, 15)]).min(area / 9 + 1)
                };
                things.extend(std::iter::repeat_n('S', graves as usize));
                if rng.percent(60) {
                    things.push('U');
                }
                self.niches(rng, room, rng_count(area, 16).min(2));
            }
            Role::Vault => things.extend(['S', 'P', 'U']),
            Role::Shrine => things.extend(['A', '*', '*']),
            Role::Chamber if style.living => {
                things.extend(['t', 'd', 'd']);
                if rng.percent(25) {
                    things.push('C');
                }
                if rng.percent(50) {
                    things.push('t');
                }
            }
            Role::Chamber => {
                things.extend(['d', 'd']);
                if rng.percent(45) {
                    things.push('U');
                }
                if rng.percent(12) {
                    things.push('C');
                }
            }
            Role::Hall => things.extend(['d', 'd']),
            _ => {
                if rng.percent(50) {
                    things.push('d');
                }
            }
        }
        for ch in things {
            self.lay(rng, room, ch, wall);
        }
        // What the district's table fills or leaves bare.
        for _ in 0..(1 + area / 40).min(4) {
            self.lay(rng, room, 'm', middle);
        }
        if rng.percent(80) {
            self.lay(rng, room, 'g', wall);
        }
        if rng.percent(match role {
            Role::Vault => 100,
            Role::Tomb | Role::Hall => 50,
            _ => 30,
        }) {
            self.lay(rng, room, '^', middle);
        }
        if rng.percent(if role == Role::Vault { 80 } else { 30 }) {
            self.lay(rng, room, 'h', wall);
        }
    }

    fn furnish_all(&mut self, rng: &mut Rng, style: &Style) {
        for room in 0..self.rooms.len() {
            self.furnish(rng, room, style);
        }
    }

    /// Lets standing water into the lower part of a room.
    fn flood(&mut self, room: usize, keep: i32) {
        for (x, y) in self.floor(room) {
            let dry = (-keep..=keep).any(|dy| {
                (-keep..=keep).any(|dx| {
                    matches!(
                        self.at(x + dx, y + dy),
                        '#' | 'N' | 'e' | 'E' | '+' | '\'' | 'X' | '?' | '%'
                    )
                })
            });
            if !dry {
                self.put(x, y, '~');
            }
        }
    }

    /// Crops the drawing to what is drawn.
    pub fn finish(self) -> Work {
        let drawn = |x: i32, y: i32| self.at(x, y) != ' ';
        let xs: Vec<i32> = (0..self.w)
            .filter(|&x| (0..self.h).any(|y| drawn(x, y)))
            .collect();
        let ys: Vec<i32> = (0..self.h)
            .filter(|&y| (0..self.w).any(|x| drawn(x, y)))
            .collect();
        let (Some(&x0), Some(&x1), Some(&y0), Some(&y1)) =
            (xs.first(), xs.last(), ys.first(), ys.last())
        else {
            return Work {
                grid: Grid::from_rows(&[]),
                rooms: Vec::new(),
            };
        };
        let rows: Vec<String> = (y0..=y1)
            .map(|y| (x0..=x1).map(|x| self.at(x, y)).collect())
            .collect();
        Work {
            grid: Grid::from_rows(&rows),
            rooms: self
                .rooms
                .into_iter()
                .map(|(role, (x, y, w, h))| (role, (x - x0, y - y0, w, h)))
                .collect(),
        }
    }
}

/// One for every `per` tiles of floor, and one at the least.
fn rng_count(area: i32, per: i32) -> i32 {
    (area / per).max(1)
}

/// What shuts a tomb of a row: a door, an open arch, brick, or nothing
/// that shows.
fn tomb_door(rng: &mut Rng) -> char {
    pick(rng, &[('+', 58), ('\'', 14), ('X', 18), ('?', 10)])
}

/// What stands between two rooms of a house.
fn room_door(rng: &mut Rng) -> char {
    pick(rng, &[('+', 66), ('\'', 34)])
}

fn odd(rng: &mut Rng, lo: i32, hi: i32) -> i32 {
    rng.range(lo / 2, (hi - 1) / 2) * 2 + 1
}

/// Draws one work of a kind to a measure of its own.
pub(crate) fn draw(rng: &mut Rng, kind: WorkKind, style: &Style) -> Work {
    let mut draft = match kind {
        WorkKind::Street => street(rng, style),
        WorkKind::Star => star(rng, style),
        WorkKind::GreatHall => great_hall(rng, style),
        WorkKind::Comb => comb(rng, style),
        WorkKind::Catacomb => catacomb(rng, style),
        WorkKind::Block => block(rng, style),
        WorkKind::Enfilade => enfilade(rng, style),
        WorkKind::Nested => nested(rng, style),
        WorkKind::Cloister => cloister(rng, style),
        WorkKind::Procession => procession(rng, style),
        WorkKind::Warren => warren(rng, style),
        WorkKind::Cruciform => cruciform(rng, style),
        WorkKind::Rotunda => rotunda(rng, style),
    };
    if style.wet {
        for room in 0..draft.rooms.len() {
            if draft.rooms[room].0 != Role::Cell && rng.percent(45) {
                draft.flood(room, 1);
            }
        }
    }
    draft.finish()
}

/// A side crypt turned so that its door is in its bottom row, or its top
/// row when `up`, with the place of the door along it.
fn turned_cell(stamp: &Stamp, up: bool) -> Option<(Grid, i32)> {
    let want = if up { (0, -1) } else { (0, 1) };
    (0..4u8).find_map(|quarter| {
        let grid = stamp.grid().transformed(quarter, false);
        let exits = grid.exits();
        let [exit] = exits.as_slice() else {
            return None;
        };
        let row = if up { 0 } else { grid.h - 1 };
        (exit.facing == want && exit.tiles[0].1 == row).then(|| {
            let at = exit.tiles[0].0;
            (grid, at)
        })
    })
}

fn street(rng: &mut Rng, style: &Style) -> Draft {
    let table: Vec<(usize, u32)> = style
        .cells
        .iter()
        .enumerate()
        .filter(|(_, (s, _))| {
            let g = s.grid();
            g.w.max(g.h) <= 9 && turned_cell(s, false).is_some() && turned_cell(s, true).is_some()
        })
        .map(|(n, (_, w))| (n, *w))
        .collect();
    if table.is_empty() {
        return comb(rng, style);
    }
    let upper = style.cells[pick(rng, &table)].0;
    let lower = if rng.percent(70) {
        upper
    } else {
        style.cells[pick(rng, &table)].0
    };
    let (Some((above, door_a)), Some((below, door_b))) =
        (turned_cell(upper, false), turned_cell(lower, true))
    else {
        return comb(rng, style);
    };
    // Neighbours share a wall where both sides are nothing but wall.
    let plain = |g: &Grid| (0..g.h).all(|y| g.at(0, y) == '#' && g.at(g.w - 1, y) == '#');
    let own = |g: &Grid| if plain(g) { g.w - 1 } else { g.w };
    let gap = if rng.percent(75) { 0 } else { 2 };
    let pitch = own(&above).max(own(&below)) + gap;
    let most = (34 / pitch).clamp(2, 6);
    let count = rng.range((most - 2).max(2), most);
    let wide = if rng.percent(35) { 2 } else { 1 };
    let length = pitch * count + 1;
    let head = rng.percent(45);
    let (hw, hh) = (rng.range(5, 7), odd(rng, 5, 9));
    let half = above.h.max(below.h).max(hh / 2 + 2);
    let mut d = Draft::new(length + hw + 6, half * 2 + wide + 2);
    let (x0, y0) = (1, half + 1);
    d.fill((x0, y0, length, wide), '.');
    // A pair in the middle of a long street may give way to a passage.
    let cross = (count >= 4 && rng.percent(45)).then(|| rng.range(1, count - 2));
    for k in 0..count {
        let x = x0 + k * pitch;
        if cross == Some(k) {
            let at = x + pitch / 2;
            let (top, foot) = (y0 - above.h, y0 + wide + below.h - 1);
            d.fill((at, top + 1, 1, foot - top - 1), '.');
            d.put(at, top, 'e');
            d.put(at, foot, 'e');
            continue;
        }
        for (grid, door, y, row) in [
            (&above, door_a, y0 - above.h, y0 - 1),
            (&below, door_b, y0 + wide, y0 + wide),
        ] {
            d.blit(grid, x, y);
            if matches!(grid.at(door, row - y), 'e' | 'E' | '+') {
                let ch = tomb_door(rng);
                d.put(x + door, row, ch);
            }
            d.rooms.push((Role::Cell, (x, y, grid.w, grid.h)));
        }
    }
    let mut ends = vec![x0 - 1];
    if head {
        let y = y0 + wide / 2 - hh / 2;
        d.room(Role::Tomb, (x0 + length + 1, y, hw, hh), Shape::Square);
        let ch = if rng.percent(40) { 'X' } else { '+' };
        d.put(x0 + length, y0 + wide / 2, ch);
        let out = if rng.percent(60) { 'e' } else { '?' };
        d.put(x0 + length + 1 + hw, y0 + wide / 2, out);
    } else {
        ends.push(x0 + length);
    }
    for x in ends {
        for k in 0..wide {
            d.put(x, y0 + k, 'e');
        }
    }
    d.wall();
    if head {
        let room = d.rooms.len() - 1;
        d.furnish(rng, room, style);
    }
    d
}

fn star(rng: &mut Rng, style: &Style) -> Draft {
    let r = rng.range(4, 6);
    let c = if rng.percent(60) { 5 } else { 3 };
    let half = r + c + 2;
    let mut d = Draft::new(half * 2 + 1, half * 2 + 1);
    let mid = half;
    d.room(
        Role::Hall,
        (mid - r, mid - r, 2 * r + 1, 2 * r + 1),
        Shape::Cut(3),
    );
    let missing = if rng.percent(30) { rng.range(0, 3) } else { -1 };
    let shape = if c == 5 && rng.percent(60) {
        Shape::Cut(1)
    } else {
        Shape::Square
    };
    for (n, (sx, sy)) in [(1, -1), (1, 1), (-1, 1), (-1, -1)].into_iter().enumerate() {
        if n as i32 == missing {
            continue;
        }
        // From the slanting side of the hub, up one tile and through a
        // door into the tomb beyond.
        let x = mid + sx * (r - 1);
        d.put(x, mid + sy * (r - 1), '.');
        d.put(x, mid + sy * (r - 2), '.');
        let (left, top) = (
            if sx > 0 { x } else { x - c + 1 },
            if sy > 0 { mid + r + 1 } else { mid - r - c },
        );
        let role = if c == 5 { Role::Tomb } else { Role::Cell };
        d.room(role, (left, top, c, c), shape);
        // A cut corner would stop the door.
        d.put(x, if sy > 0 { top } else { top + c - 1 }, '.');
        let ch = tomb_door(rng);
        d.put(x, mid + sy * r, ch);
    }
    for (dx, dy) in DIR4 {
        d.put(mid + dx * (r + 1), mid + dy * (r + 1), 'e');
    }
    d.wall();
    match rng.range(0, 2) {
        0 => {
            for (sx, sy) in [(1, -1), (1, 1), (-1, 1), (-1, -1)] {
                d.stand(mid + sx * 2, mid + sy * 2, 'o');
            }
            d.stand(mid, mid, 'T');
        }
        1 => {
            d.stand(mid, mid, 'A');
            d.stand(mid - 2, mid, '*');
            d.stand(mid + 2, mid, '*');
        }
        _ => {
            for (dx, dy) in [(1, -1), (1, 1), (-1, 1), (-1, -1)] {
                d.stand(mid + dx * (r - 2), mid + dy * (r - 2), 'T');
            }
        }
    }
    d.furnish_all(rng, style);
    d
}

fn great_hall(rng: &mut Rng, style: &Style) -> Draft {
    let bays = rng.range(4, 6);
    let (w, h) = (bays * 4 + 3, odd(rng, 9, 15));
    let mut d = Draft::new(w + 8, h + 8);
    let (x0, y0) = (4, 4);
    let shape = match rng.range(0, 3) {
        0 => Shape::Cut(3),
        1 => Shape::Cut(2),
        _ => Shape::Square,
    };
    d.room(Role::Hall, (x0, y0, w, h), shape);
    let mid = y0 + h / 2;
    // Recesses down both long walls, between the pillars.
    let deep = rng.range(1, 2);
    let what = pick(rng, &[('T', 40), ('S', 25), ('*', 15), ('d', 20)]);
    let mut recesses = Vec::new();
    for bay in 0..bays {
        let x = x0 + 3 + bay * 4;
        for (top, dy) in [(y0, -1), (y0 + h - 1, 1)] {
            if x < x0 + 3 || x + 1 > x0 + w - 3 {
                continue;
            }
            for k in 1..=deep {
                d.put(x, top + dy * k, '.');
                d.put(x + 1, top + dy * k, '.');
            }
            recesses.push((x, top + dy * deep));
        }
    }
    // The recesses are part of the hall.
    d.rooms[0].1 = (x0 - 1, y0 - deep - 1, w + 2, h + 2 * deep + 2);
    d.put(x0 - 1, mid, 'e');
    d.put(x0 - 1, mid - 1, 'e');
    let far = x0 + w;
    let back = if rng.percent(50) { '?' } else { 'e' };
    d.put(far, mid, back);
    // Side ways stand where no recess is.
    for (y, chance) in [(y0 - 1, 80), (y0 + h, 80)] {
        if rng.percent(chance) {
            let x = x0 + 5 + 4 * rng.range(0, bays - 2);
            d.put(x, y, 'e');
        }
    }
    d.wall();
    for bay in 0..=bays {
        let x = x0 + 1 + bay * 4;
        d.stand(x, y0 + 2, 'o');
        d.stand(x, y0 + h - 3, 'o');
        if h >= 15 {
            d.stand(x, mid - 2, 'o');
            d.stand(x, mid + 2, 'o');
        }
    }
    for (x, y) in recesses {
        if rng.percent(60) {
            d.stand(x, y, what);
        }
    }
    let chief = pick(rng, &[('A', 45), ('S', 35), ('H', 20)]);
    d.stand(far - 3, mid, chief);
    d.stand(far - 3, mid - 2, '*');
    d.stand(far - 3, mid + 2, '*');
    d.furnish_all(rng, style);
    d
}

fn comb(rng: &mut Rng, style: &Style) -> Draft {
    let teeth = rng.range(5, 8);
    let step = rng.range(2, 3);
    let (len, wide) = (teeth * step + 1, rng.range(2, 3));
    let deep = rng.range(3, 6);
    let one_side = rng.percent(25);
    let mut d = Draft::new(len + 6, wide + deep * 2 + 6);
    let (x0, y0) = (2, deep + 3);
    d.room(Role::Passage, (x0, y0, len, wide), Shape::Square);
    // The hall and its fingers are one room.
    d.rooms[0].1 = if one_side {
        (x0 - 1, y0 - deep - 1, len + 2, deep + wide + 2)
    } else {
        (x0 - 1, y0 - deep - 1, len + 2, deep * 2 + wide + 2)
    };
    let mut ends = Vec::new();
    for k in 0..teeth {
        let x = x0 + 1 + k * step;
        // One finger here and there was never cut to its length.
        let cut = |rng: &mut Rng| {
            if rng.percent(15) {
                rng.range(1, deep - 1)
            } else {
                deep
            }
        };
        let up = cut(rng);
        d.fill((x, y0 - up, 1, up), '.');
        ends.push((x, y0 - up, -1));
        if !one_side {
            let down = cut(rng);
            d.fill((x, y0 + wide, 1, down), '.');
            ends.push((x, y0 + wide + down - 1, 1));
        }
    }
    let mid = y0 + wide / 2;
    d.put(x0 - 1, mid, 'e');
    d.put(x0 + len, mid, 'e');
    if one_side {
        let x = x0 + rng.range(2, len - 3);
        d.put(x, y0 + wide, 'e');
    }
    d.wall();
    // The dead lie at the ends of the fingers.
    for (x, y, dy) in ends {
        let ch = pick(rng, &[('N', 55), ('U', 25), ('.', 20)]);
        match ch {
            'N' => d.put(x, y + dy, 'N'),
            'U' => {
                d.stand(x, y, 'U');
            }
            _ => {}
        }
    }
    let room = 0;
    for _ in 0..2 {
        d.lay(rng, room, 'm', |_, _, y| {
            i32::from((y0..y0 + wide).contains(&y))
        });
    }
    d.lay(rng, room, '^', |_, _, y| {
        i32::from((y0..y0 + wide).contains(&y))
    });
    d.lay(rng, room, 'g', |d, x, y| d.walled(x, y));
    let _ = style;
    d
}

fn catacomb(rng: &mut Rng, style: &Style) -> Draft {
    let (cols, rows) = (rng.range(4, 6), rng.range(3, 4));
    let (bw, bh) = (rng.range(3, 4), 3);
    let (w, h) = (cols * (bw + 1) + 1, rows * (bh + 1) + 1);
    let mut d = Draft::new(w + 4, h + 4);
    let (x0, y0) = (2, 2);
    d.fill((x0, y0, w, h), '.');
    let pier = |c: i32, r: i32| (x0 + 1 + c * (bw + 1), y0 + 1 + r * (bh + 1), bw, bh);
    for r in 0..rows {
        for c in 0..cols {
            d.fill(pier(c, r), '#');
        }
    }
    // Corners never dug, so that the outline is not a plain square.
    for (c, r) in [(0, 0), (cols - 1, 0), (0, rows - 1), (cols - 1, rows - 1)] {
        if rng.percent(45) {
            let (px, py, _, _) = pier(c, r);
            let x = if c == 0 { x0 } else { px };
            let y = if r == 0 { y0 } else { py };
            d.fill((x, y, bw + 1, bh + 1), ' ');
        }
    }
    // A pier or two taken down to make a small court, and lanes that
    // were stopped up.
    let mut courts = Vec::new();
    for _ in 0..rng.range(1, 2) {
        let (c, r) = (rng.range(1, cols - 2), rng.range(0, rows - 1));
        let (px, py, pw, ph) = pier(c, r);
        if d.at(px, py) == '#' {
            d.fill((px, py, pw, ph), '.');
            courts.push((px + pw / 2, py + ph / 2));
        }
    }
    for _ in 0..rng.range(1, 3) {
        let (c, r) = (rng.range(1, cols - 1), rng.range(0, rows - 1));
        let (px, py, _, ph) = pier(c, r);
        let lane: Vec<(i32, i32)> = (0..ph).map(|k| (px - 1, py + k)).collect();
        if lane.iter().all(|&(x, y)| d.at(x, y) == '.')
            && d.at(px, py) == '#'
            && d.at(px - 2, py) == '#'
        {
            for &(x, y) in &lane {
                d.put(x, y, '#');
            }
            if !d.whole() {
                for (x, y) in lane {
                    d.put(x, y, '.');
                }
            }
        }
    }
    // Its ways out, at the ends of lanes.
    let mut ways: Vec<(i32, i32)> = Vec::new();
    for r in 0..=rows {
        let y = y0 + r * (bh + 1);
        ways.extend([(x0 - 1, y), (x0 + w, y)]);
    }
    for c in 0..=cols {
        let x = x0 + c * (bw + 1);
        ways.extend([(x, y0 - 1), (x, y0 + h)]);
    }
    ways.retain(|&(x, y)| {
        let (ix, iy) = (x.clamp(x0, x0 + w - 1), y.clamp(y0, y0 + h - 1));
        let corner = (ix == x0 || ix == x0 + w - 1) && (iy == y0 || iy == y0 + h - 1);
        d.at(ix, iy) == '.' && !corner
    });
    let mut sides = [0; 4];
    for _ in 0..rng.range(3, 5) {
        if ways.is_empty() {
            break;
        }
        let (x, y) = ways.swap_remove(rng.below_incl(ways.len() as u32 - 1) as usize);
        let side = if x < x0 {
            0
        } else if x == x0 + w {
            1
        } else if y < y0 {
            2
        } else {
            3
        };
        if sides[side] < 2 {
            sides[side] += 1;
            d.put(x, y, 'e');
        }
    }
    // Four quarters of it, so that what is met there is spread about.
    let (cw, ch) = (w / 2, h / 2);
    for (x, y, rw, rh) in [
        (x0 - 1, y0 - 1, cw + 1, ch + 1),
        (x0 + cw, y0 - 1, w - cw + 1, ch + 1),
        (x0 - 1, y0 + ch, cw + 1, h - ch + 1),
        (x0 + cw, y0 + ch, w - cw + 1, h - ch + 1),
    ] {
        d.rooms.push((Role::Passage, (x, y, rw, rh)));
    }
    d.wall();
    for (n, &(x, y)) in courts.iter().enumerate() {
        d.stand(x, y, if n == 0 { 'S' } else { 'T' });
    }
    for room in 0..4 {
        d.niches(rng, room, rng_count(w * h, 90));
        d.furnish(rng, room, style);
    }
    d
}

/// Cuts a rectangle of floor into rooms with one wall between them.
fn split(rng: &mut Rng, rect: Rect, least: i32, most: i32, out: &mut Vec<Rect>) {
    let (x, y, w, h) = rect;
    let (can_w, can_h) = (w > least * 2, h > least * 2);
    let small = w <= most && h <= most;
    if (!can_w && !can_h) || (small && rng.percent(70)) {
        out.push(rect);
        return;
    }
    let along = if can_w && can_h {
        w > h || (w == h && rng.percent(50))
    } else {
        can_w
    };
    if along {
        let at = rng.range(least, w - least - 1);
        split(rng, (x, y, at, h), least, most, out);
        split(rng, (x + at + 1, y, w - at - 1, h), least, most, out);
    } else {
        let at = rng.range(least, h - least - 1);
        split(rng, (x, y, w, at), least, most, out);
        split(rng, (x, y + at + 1, w, h - at - 1), least, most, out);
    }
}

/// Two rooms by their places, and the wall they share.
type Shared = (usize, usize, Vec<(i32, i32)>);

fn block(rng: &mut Rng, style: &Style) -> Draft {
    let (w, h) = (rng.range(20, 31), rng.range(15, 23));
    let mut d = Draft::new(w + 4, h + 4);
    let (x0, y0) = (2, 2);
    let mut parts = Vec::new();
    split(rng, (x0, y0, w, h), 4, 8, &mut parts);
    // One corner left standing in the rock, for an outline with a bend.
    if parts.len() > 6 && rng.percent(65) {
        let corners: Vec<usize> = (0..parts.len())
            .filter(|&n| {
                let p = parts[n];
                (p.0 == x0 || p.0 + p.2 == x0 + w) && (p.1 == y0 || p.1 + p.3 == y0 + h)
            })
            .collect();
        if !corners.is_empty() {
            let n = corners[rng.below_incl(corners.len() as u32 - 1) as usize];
            parts.remove(n);
        }
    }
    let largest = parts.iter().map(|p| p.2 * p.3).max().unwrap_or(0);
    let mut hall = false;
    for &(x, y, pw, ph) in &parts {
        let area = pw * ph;
        let role = if area == largest && !hall {
            hall = true;
            if style.living || rng.percent(60) {
                Role::Hall
            } else {
                Role::Shrine
            }
        } else if style.living {
            pick(
                rng,
                &[(Role::Chamber, 80), (Role::Tomb, 10), (Role::Cell, 10)],
            )
        } else if area <= 24 {
            pick(rng, &[(Role::Cell, 60), (Role::Chamber, 40)])
        } else {
            pick(rng, &[(Role::Tomb, 45), (Role::Chamber, 55)])
        };
        d.room(role, (x, y, pw, ph), Shape::Square);
    }
    // Where two rooms have a stretch of wall between them.
    let mut walls: Vec<Shared> = Vec::new();
    for a in 0..parts.len() {
        for b in 0..parts.len() {
            let (p, q) = (parts[a], parts[b]);
            if p.0 + p.2 + 1 == q.0 {
                let (lo, hi) = (p.1.max(q.1), (p.1 + p.3).min(q.1 + q.3));
                if lo < hi {
                    walls.push((a, b, (lo..hi).map(|y| (q.0 - 1, y)).collect()));
                }
            }
            if p.1 + p.3 + 1 == q.1 {
                let (lo, hi) = (p.0.max(q.0), (p.0 + p.2).min(q.0 + q.2));
                if lo < hi {
                    walls.push((a, b, (lo..hi).map(|x| (x, q.1 - 1)).collect()));
                }
            }
        }
    }
    for i in (1..walls.len()).rev() {
        let j = rng.below_incl(i as u32) as usize;
        walls.swap(i, j);
    }
    let mut group: Vec<usize> = (0..parts.len()).collect();
    let mut hidden = 0;
    for (a, b, stretch) in walls {
        let (ga, gb) = (group[a], group[b]);
        let joins = ga != gb;
        if !joins && !rng.percent(22) {
            continue;
        }
        let &(x, y) = &stretch[rng.below_incl(stretch.len() as u32 - 1) as usize];
        let ch = if hidden < 2 && rng.percent(22) {
            hidden += 1;
            if rng.percent(50) {
                '?'
            } else {
                'X'
            }
        } else {
            room_door(rng)
        };
        d.put(x, y, ch);
        for g in &mut group {
            if *g == gb {
                *g = ga;
            }
        }
    }
    // Two rooms the cut left apart are not both kept.
    let main = group[0];
    for n in (0..parts.len()).rev() {
        if group[n] != main {
            d.fill(parts[n], ' ');
            d.rooms.remove(n);
        }
    }
    let mut ways = Vec::new();
    for (n, &(x, y, pw, ph)) in parts.iter().enumerate() {
        if group[n] != main {
            continue;
        }
        if x == x0 {
            ways.push((x - 1, y + rng.range(0, ph - 1), 0));
        }
        if x + pw == x0 + w {
            ways.push((x + pw, y + rng.range(0, ph - 1), 1));
        }
        if y == y0 {
            ways.push((x + rng.range(0, pw - 1), y - 1, 2));
        }
        if y + ph == y0 + h {
            ways.push((x + rng.range(0, pw - 1), y + ph, 3));
        }
    }
    let mut used = [0; 4];
    for _ in 0..rng.range(3, 6) {
        if ways.is_empty() {
            break;
        }
        let (x, y, side) = ways.swap_remove(rng.below_incl(ways.len() as u32 - 1) as usize);
        if used[side as usize] < 2 {
            used[side as usize] += 1;
            d.put(x, y, 'e');
        }
    }
    d.wall();
    d.furnish_all(rng, style);
    d
}

fn enfilade(rng: &mut Rng, style: &Style) -> Draft {
    let count = rng.range(3, 5);
    let mut d = Draft::new(64, 17);
    let mid = 8;
    let mut x = 2;
    let mut last = 0;
    let twin = rng.percent(40).then(|| (odd(rng, 5, 7), odd(rng, 5, 9)));
    d.put(1, mid, 'e');
    for n in 0..count {
        let (w, h) = twin.unwrap_or_else(|| (rng.range(5, 8), odd(rng, 5, 11)));
        let shape = match rng.range(0, 3) {
            0 => Shape::Square,
            1 => Shape::Cut(2),
            2 => Shape::Round,
            _ => Shape::Cut(1),
        };
        let role = if n == count - 1 {
            Role::Vault
        } else if n == 0 {
            Role::Chamber
        } else {
            pick(rng, &[(Role::Tomb, 60), (Role::Chamber, 40)])
        };
        d.room(role, (x, mid - h / 2, w, h), shape);
        // Rounded ends still meet the doors on the axis.
        d.put(x, mid, '.');
        d.put(x + w - 1, mid, '.');
        last = x + w;
        if n + 1 < count {
            let long = if rng.percent(60) { 0 } else { 2 };
            let ch = if n + 2 == count {
                pick(rng, &[('X', 50), ('+', 50)])
            } else {
                room_door(rng)
            };
            d.put(last, mid, ch);
            for k in 1..=long {
                d.put(last + k, mid, '.');
            }
            x = last + 1 + long;
        }
        if n > 0 && n + 1 < count && rng.percent(55) {
            let side = if rng.percent(50) { -1 } else { 1 };
            let edge = mid + side * (h / 2 + 1);
            let at = d.rooms[n as usize].1 .0 + 1 + w / 2;
            if d.at(at, edge - side) == '.' {
                d.put(at, edge, 'e');
            }
        }
    }
    if rng.percent(60) {
        d.put(last, mid, '?');
    }
    d.wall();
    d.furnish_all(rng, style);
    d
}

fn nested(rng: &mut Rng, style: &Style) -> Draft {
    let walk = rng.range(2, 3);
    let inner = (odd(rng, 5, 7), odd(rng, 5, 7));
    let (w, h) = (inner.0 + 2 + walk * 2, inner.1 + 2 + walk * 2);
    let mut d = Draft::new(w + 4, h + 4);
    let (x0, y0) = (2, 2);
    let shape = if rng.percent(50) {
        Shape::Cut(walk)
    } else {
        Shape::Square
    };
    d.room(Role::Hall, (x0, y0, w, h), shape);
    let (ix, iy) = (x0 + walk, y0 + walk);
    d.fill((ix, iy, inner.0 + 2, inner.1 + 2), '#');
    d.room(
        Role::Vault,
        (ix + 1, iy + 1, inner.0, inner.1),
        Shape::Square,
    );
    let (mx, my) = (x0 + w / 2, y0 + h / 2);
    let ch = pick(rng, &[('+', 35), ('X', 40), ('?', 25)]);
    d.put(mx, iy + inner.1 + 1, ch);
    // Away from the inner door first, so that one walks round to it.
    d.put(mx, y0 - 1, 'e');
    for (x, y, chance) in [(x0 - 1, my, 70), (x0 + w, my, 70), (mx, y0 + h, 25)] {
        if rng.percent(chance) {
            d.put(x, y, 'e');
        }
    }
    d.wall();
    // The founder in the middle of it all.
    d.stand(ix + 1 + inner.0 / 2, iy + 1 + inner.1 / 2 - 1, 'S');
    if walk == 3 {
        let (l, t, r, b) = (x0 + 1, y0 + 1, x0 + w - 2, y0 + h - 2);
        for x in (l..=r).step_by(3) {
            d.stand(x, t, 'o');
            d.stand(x, b, 'o');
        }
        for y in (t + 3..b).step_by(3) {
            d.stand(l, y, 'o');
            d.stand(r, y, 'o');
        }
    } else if style.wet {
        d.flood(0, 0);
    }
    d.niches(rng, 0, 3);
    for (dx, dy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
        let at = (
            mx + dx * (inner.0 / 2),
            iy + 1 + inner.1 / 2 + dy * (inner.1 / 2),
        );
        d.stand(at.0, at.1, if dy > 0 { 'U' } else { 'P' });
    }
    d.lay(rng, 1, '^', |d, x, y| -d.walled(x, y));
    d.lay(rng, 1, 'm', |d, x, y| -d.walled(x, y));
    d.lay(rng, 1, 'h', |d, x, y| d.walled(x, y));
    d.furnish(rng, 0, style);
    d
}

fn cloister(rng: &mut Rng, style: &Style) -> Draft {
    // A court with a walk round it, and rooms off the walk.
    let (cw, ch) = (odd(rng, 9, 13), odd(rng, 7, 11));
    let deep = rng.range(3, 4);
    let (w, h) = (cw + 2 * (deep + 1), ch + 2 * (deep + 1));
    let mut d = Draft::new(w + 4, h + 4);
    let (x0, y0) = (2 + deep + 1, 2 + deep + 1);
    d.room(Role::Hall, (x0, y0, cw, ch), Shape::Square);
    let role = |rng: &mut Rng| {
        if style.living {
            Role::Chamber
        } else {
            pick(rng, &[(Role::Cell, 65), (Role::Tomb, 35)])
        }
    };
    // Along the top and the foot, then down the two sides. A slot of a
    // row may be a way out in place of a room.
    let row = |rng: &mut Rng, length: i32| -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        let mut at = 0;
        while at + 3 <= length {
            let mut wide = rng.range(3, 5).min(length - at);
            if length - at - wide < 4 && length - at <= 6 {
                wide = length - at;
            }
            out.push((at, wide));
            at += wide + 1;
        }
        out
    };
    let mut ways = Vec::new();
    // Two of the four sides always have one.
    let first = rng.range(0, 3);
    let second = (first + rng.range(1, 3)) % 4;
    for side in 0..4 {
        let long = if side < 2 { cw } else { ch };
        let rooms = row(rng, long);
        let out = if side == first || side == second || rng.percent(60) {
            rng.range(0, rooms.len() as i32 - 1)
        } else {
            -1
        };
        for (n, (at, wide)) in rooms.into_iter().enumerate() {
            let put = |k: i32, depth: i32| match side {
                0 => (x0 + at + k, y0 - 1 - depth),
                1 => (x0 + at + k, y0 + ch + depth),
                2 => (x0 - 1 - depth, y0 + at + k),
                _ => (x0 + cw + depth, y0 + at + k),
            };
            let door = put(wide / 2, 0);
            if n as i32 == out {
                for depth in 0..=deep {
                    let (x, y) = put(wide / 2, depth);
                    d.put(x, y, '.');
                }
                ways.push(put(wide / 2, deep + 1));
                continue;
            }
            let (a, b) = (put(0, 1), put(wide - 1, deep));
            let rect = (
                a.0.min(b.0),
                a.1.min(b.1),
                (a.0 - b.0).abs() + 1,
                (a.1 - b.1).abs() + 1,
            );
            let what = role(rng);
            d.room(what, rect, Shape::Square);
            let shut = if style.living {
                room_door(rng)
            } else {
                tomb_door(rng)
            };
            d.put(door.0, door.1, shut);
        }
    }
    for (x, y) in ways {
        d.put(x, y, 'e');
    }
    d.wall();
    // The middle of the court: a basin, a statue or a garden of graves.
    let (mx, my) = (x0 + cw / 2, y0 + ch / 2);
    for y in (y0 + 2..y0 + ch - 2).step_by(2) {
        for x in (x0 + 2..x0 + cw - 2).step_by(2) {
            let edge = x == x0 + 2 || y == y0 + 2 || x >= x0 + cw - 4 || y >= y0 + ch - 4;
            if edge && (x + y) % 4 == (x0 + y0) % 4 {
                d.stand(x, y, 'o');
            }
        }
    }
    match rng.range(0, 2) {
        0 => {
            for y in my - 1..=my + 1 {
                for x in mx - 2..=mx + 2 {
                    if d.at(x, y) == '.' {
                        d.put(x, y, '~');
                    }
                }
            }
        }
        1 => {
            d.stand(mx, my, 'T');
        }
        _ => {
            d.stand(mx, my, 'A');
        }
    }
    d.furnish_all(rng, style);
    d
}

fn procession(rng: &mut Rng, style: &Style) -> Draft {
    let bays = rng.range(4, 6);
    let step = 4;
    let len = bays * step + 1;
    let (hw, hh) = (odd(rng, 7, 9), odd(rng, 9, 13));
    let mut d = Draft::new(len + hw + 8, hh.max(11) + 4);
    let mid = d.h / 2;
    let x0 = 2;
    d.room(Role::Passage, (x0, mid - 1, len, 3), Shape::Square);
    // The recesses are part of the avenue.
    d.rooms[0].1 = (x0 - 1, mid - 4, len + 2, 9);
    let pointed = rng.percent(50);
    let mut recesses = Vec::new();
    for bay in 0..bays {
        let x = x0 + 2 + bay * step;
        for side in [-1, 1] {
            let y = mid + side * 2;
            if pointed {
                d.fill((x - 1, y, 3, 1), '.');
                d.put(x, y + side, '.');
                recesses.push((x, y + side));
            } else {
                d.put(x, y, '.');
                recesses.push((x, y));
            }
        }
    }
    let shape = match rng.range(0, 2) {
        0 => Shape::Cut(3),
        1 => Shape::Round,
        _ => Shape::Square,
    };
    let hx = x0 + len + 1;
    d.room(Role::Shrine, (hx, mid - hh / 2, hw, hh), shape);
    d.put(hx, mid, '.');
    let door = pick(rng, &[('\'', 60), ('+', 40)]);
    d.put(hx - 1, mid, door);
    for y in mid - 1..=mid + 1 {
        d.put(x0 - 1, y, 'e');
    }
    // Ways off the avenue between the recesses, and behind the altar.
    if !pointed {
        for side in [-2, 2] {
            if rng.percent(70) {
                let x = x0 + 4 + step * rng.range(0, bays - 2);
                d.put(x, mid + side, 'e');
            }
        }
    }
    let (sx, sy) = (hx + hw / 2, mid - hh / 2 - 1);
    if d.at(sx, sy + 1) == '.' {
        d.put(sx, sy, 'e');
    }
    if rng.percent(60) && d.at(sx, mid + hh / 2) == '.' {
        d.put(sx, mid + hh / 2 + 1, 'e');
    }
    d.wall();
    let what = pick(rng, &[('T', 60), ('*', 25), ('U', 15)]);
    for (x, y) in recesses {
        if rng.percent(75) {
            d.stand(x, y, what);
        }
    }
    d.stand(hx + hw - 3, mid, 'A');
    d.stand(hx + hw - 3, mid - 2, '*');
    d.stand(hx + hw - 3, mid + 2, '*');
    for _ in 0..2 {
        d.lay(rng, 0, 'm', |_, _, y| i32::from((y - mid).abs() <= 1));
    }
    d.lay(rng, 0, '^', |_, _, y| i32::from(y == mid));
    d.lay(rng, 1, 'm', |d, x, y| -d.walled(x, y));
    d.lay(rng, 1, 'g', |d, x, y| d.walled(x, y));
    d.lay(rng, 1, 'U', |d, x, y| d.walled(x, y));
    let _ = style;
    d
}

/// Headings of a burrow, in sixteenths of a turn, as steps of 256ths.
const HEADINGS: [(i32, i32); 16] = [
    (256, 0),
    (237, 98),
    (181, 181),
    (98, 237),
    (0, 256),
    (-98, 237),
    (-181, 181),
    (-237, 98),
    (-256, 0),
    (-237, -98),
    (-181, -181),
    (-98, -237),
    (0, -256),
    (98, -237),
    (181, -181),
    (237, -98),
];

/// The tiles of a burrow that sets out from one place and winds its way
/// to another, each beside the last.
pub(crate) fn burrow(rng: &mut Rng, from: (i32, i32), to: (i32, i32)) -> Vec<(i32, i32)> {
    let (mut fx, mut fy) = (from.0 * 256 + 128, from.1 * 256 + 128);
    let mut tiles = vec![from];
    let mut heading: i32 = rng.range(0, 15);
    let far = (to.0 - from.0).abs() + (to.1 - from.1).abs();
    for _ in 0..far * 4 + 8 {
        let &(x, y) = tiles.last().expect("it sets out from somewhere");
        if (x, y) == to {
            break;
        }
        let (dx, dy) = (to.0 * 256 + 128 - fx, to.1 * 256 + 128 - fy);
        // The heading that leads straight there.
        let straight = (0..16)
            .max_by_key(|&n| {
                let (hx, hy) = HEADINGS[n as usize];
                hx as i64 * dx as i64 + hy as i64 * dy as i64
            })
            .unwrap_or(0);
        let turn = (straight - heading + 24) % 16 - 8;
        let near = dx.abs().max(dy.abs()) < 256 * 4;
        heading += if near {
            turn
        } else {
            turn.signum() * i32::from(rng.percent(45)) + rng.range(-2, 2)
        };
        heading = heading.rem_euclid(16);
        let (hx, hy) = HEADINGS[heading as usize];
        fx += hx;
        fy += hy;
        let next = (fx.div_euclid(256), fy.div_euclid(256));
        // Never corner to corner: a tile between keeps it walkable.
        if next.0 != x && next.1 != y {
            tiles.push(if rng.percent(50) {
                (next.0, y)
            } else {
                (x, next.1)
            });
        }
        if tiles.last() != Some(&next) {
            tiles.push(next);
        }
    }
    // Whatever is left of the way, straight.
    let (mut x, mut y) = *tiles.last().expect("it has at least its start");
    while (x, y) != to {
        if x != to.0 {
            x += (to.0 - x).signum();
        } else {
            y += (to.1 - y).signum();
        }
        tiles.push((x, y));
    }
    tiles
}

fn warren(rng: &mut Rng, style: &Style) -> Draft {
    let (w, h) = (rng.range(24, 33), rng.range(19, 25));
    let mut d = Draft::new(w, h);
    // The dens, none too near another.
    let mut dens: Vec<(i32, i32)> = Vec::new();
    let want = rng.range(4, 6) as usize;
    for _ in 0..200 {
        if dens.len() == want {
            break;
        }
        let at = (rng.range(5, w - 6), rng.range(5, h - 6));
        if dens
            .iter()
            .all(|p| (p.0 - at.0).pow(2) + (p.1 - at.1).pow(2) >= 64)
        {
            dens.push(at);
        }
    }
    let dig = |d: &mut Draft, tiles: Vec<(i32, i32)>| {
        for (x, y) in tiles {
            d.put(x.clamp(2, w - 3), y.clamp(2, h - 3), ',');
        }
    };
    // Each den to the nearest one joined already, then a way round.
    for n in 1..dens.len() {
        let to = (0..n)
            .min_by_key(|&m| (dens[m].0 - dens[n].0).pow(2) + (dens[m].1 - dens[n].1).pow(2))
            .unwrap_or(0);
        let tiles = burrow(rng, dens[n], dens[to]);
        dig(&mut d, tiles);
    }
    for _ in 0..rng.range(2, 3) {
        let a = rng.below_incl(dens.len() as u32 - 1) as usize;
        let b = rng.below_incl(dens.len() as u32 - 1) as usize;
        if a != b {
            let tiles = burrow(rng, dens[a], dens[b]);
            dig(&mut d, tiles);
        }
    }
    for &(x, y) in &dens {
        let (rw, rh) = (rng.range(3, 5), rng.range(3, 5));
        let (l, t) = (x - rw / 2, y - rh / 2);
        for cy in 0..rh {
            for cx in 0..rw {
                let corner = (cx == 0 || cx == rw - 1) && (cy == 0 || cy == rh - 1);
                if !corner || rng.percent(35) {
                    d.put(l + cx, t + cy, ',');
                }
            }
        }
        let role = pick(
            rng,
            &[(Role::Chamber, 60), (Role::Cell, 25), (Role::Tomb, 15)],
        );
        d.rooms.push((role, (l - 1, t - 1, rw + 2, rh + 2)));
    }
    // Ways out on three or four sides, straight through the last tiles.
    let mut sides = [0, 1, 2, 3];
    for i in (1..4).rev() {
        let j = rng.below_incl(i as u32) as usize;
        sides.swap(i, j);
    }
    for &side in sides.iter().take(rng.range(3, 4) as usize) {
        let (mouth, inner) = match side {
            0 => {
                let y = rng.range(4, h - 5);
                ((1, y), (2, y))
            }
            1 => {
                let y = rng.range(4, h - 5);
                ((w - 2, y), (w - 3, y))
            }
            2 => {
                let x = rng.range(4, w - 5);
                ((x, 1), (x, 2))
            }
            _ => {
                let x = rng.range(4, w - 5);
                ((x, h - 2), (x, h - 3))
            }
        };
        let den = dens
            .iter()
            .copied()
            .min_by_key(|p| (p.0 - inner.0).pow(2) + (p.1 - inner.1).pow(2))
            .unwrap_or((w / 2, h / 2));
        let tiles = burrow(rng, den, inner);
        dig(&mut d, tiles);
        d.put(mouth.0, mouth.1, 'e');
    }
    d.wall();
    d.furnish_all(rng, style);
    d
}

fn cruciform(rng: &mut Rng, style: &Style) -> Draft {
    let arm = rng.range(4, 6);
    let wide = if rng.percent(60) { 3 } else { 5 };
    let half = wide / 2;
    let reach = arm + half + 1;
    let mut d = Draft::new(reach * 2 + 5, reach * 2 + 5);
    let mid = reach + 2;
    let size = reach * 2 + 1;
    d.rooms.push((
        Role::Tomb,
        (mid - reach - 1, mid - reach - 1, size + 2, size + 2),
    ));
    d.fill((mid - reach, mid - half, size, wide), '.');
    d.fill((mid - half, mid - reach, wide, size), '.');
    // The crossing is wider than the arms.
    d.fill((mid - half - 1, mid - half - 1, wide + 2, wide + 2), '.');
    let ends = if rng.percent(50) { 2 } else { 3 };
    let first = rng.range(0, 3) as usize;
    let mut graves = Vec::new();
    for (n, (dx, dy)) in DIR4.into_iter().enumerate() {
        let k = (n + 4 - first) % 4;
        if k == 0 || (k == 2 && ends == 2) {
            d.put(mid + dx * (reach + 1), mid + dy * (reach + 1), 'e');
        } else {
            graves.push((mid + dx * (reach - 1), mid + dy * (reach - 1), dx, dy));
            // Side graves hidden behind the head of an arm.
            if rng.percent(25) {
                d.put(mid + dx * (reach + 1), mid + dy * (reach + 1), '?');
            }
        }
    }
    d.wall();
    for (x, y, dx, dy) in graves {
        d.stand(x, y, 'S');
        d.stand(x + dy, y + dx, 'U');
    }
    if half == 2 {
        for (dx, dy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
            d.stand(mid + dx * 2, mid + dy * 2, 'o');
        }
    }
    let centre = pick(rng, &[('A', 40), ('T', 40), ('*', 20)]);
    d.stand(mid, mid, centre);
    d.niches(rng, 0, 4);
    d.lay(rng, 0, 'm', |d, x, y| -d.walled(x, y));
    d.lay(rng, 0, 'm', |d, x, y| -d.walled(x, y));
    d.lay(rng, 0, '^', |d, x, y| -d.walled(x, y));
    d.lay(rng, 0, 'g', |d, x, y| d.walled(x, y));
    let _ = style;
    d
}

fn rotunda(rng: &mut Rng, style: &Style) -> Draft {
    let r = rng.range(5, 8);
    let size = 2 * r + 1;
    let mut d = Draft::new(size + 12, size + 12);
    let mid = d.w / 2;
    d.room(Role::Hall, (mid - r, mid - r, size, size), Shape::Round);
    // Chapels off it on two or more of its sides, ways out on the rest.
    let chapels = rng.range(1, 2);
    let first = rng.range(0, 3);
    for (n, (dx, dy)) in DIR4.into_iter().enumerate() {
        let k = (n as i32 + 4 - first) % 4;
        let at = (mid + dx * (r + 1), mid + dy * (r + 1));
        if k == 1 || (k == 3 && chapels == 2) {
            let ch = tomb_door(rng);
            d.put(at.0, at.1, ch);
            let c = (mid + dx * (r + 3), mid + dy * (r + 3));
            d.room(Role::Cell, (c.0 - 1, c.1 - 1, 3, 3), Shape::Square);
        } else {
            d.put(at.0, at.1, 'e');
        }
    }
    d.wall();
    let ring = r - 2;
    for (dx, dy) in [
        (ring, 1),
        (1, ring),
        (-ring, 1),
        (1, -ring),
        (ring, -1),
        (-1, ring),
        (-ring, -1),
        (-1, -ring),
    ] {
        let k = if dx.abs() == ring { (0, dy) } else { (dx, 0) };
        d.stand(mid + dx + k.0, mid + dy + k.1, 'o');
    }
    match rng.range(0, 2) {
        0 => {
            for y in -2..=2i32 {
                for x in -2..=2i32 {
                    if x.abs() + y.abs() <= 3 && d.at(mid + x, mid + y) == '.' {
                        let deep = x.abs() + y.abs() <= 1;
                        d.put(mid + x, mid + y, if deep { '=' } else { '~' });
                    }
                }
            }
        }
        1 => {
            d.stand(mid, mid, 'S');
            d.stand(mid - 2, mid, '*');
            d.stand(mid + 2, mid, '*');
        }
        _ => {
            d.stand(mid, mid, 'T');
        }
    }
    d.furnish_all(rng, style);
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stamp::content;

    fn style(living: bool, wet: bool) -> Style {
        let cells = content()
            .set("kin_vaults")
            .expect("the kin vaults have stamps")
            .stamps
            .iter()
            .filter(|s| s.role == Role::Cell)
            .map(|s| (s, s.weight))
            .collect();
        Style {
            cells,
            wet,
            living,
            house: false,
        }
    }

    /// What is wrong with a work, by the rules a stamp is held to.
    fn faults(work: &Work) -> Vec<String> {
        let g = &work.grid;
        let mut wrong = Vec::new();
        let ways: Vec<(i32, i32)> = g.exits().iter().flat_map(|e| e.tiles.clone()).collect();
        if ways.is_empty() {
            wrong.push("no way in".to_string());
            return wrong;
        }
        for (x, y) in g.positions() {
            if matches!(g.class(x, y), Class::Outside | Class::Solid) || ways.contains(&(x, y)) {
                continue;
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if g.class(x + dx, y + dy) == Class::Outside {
                        wrong.push(format!("open to the rock at {x},{y}"));
                    }
                }
            }
            if work.room_at(x, y).is_none()
                && !matches!(g.at(x, y), '.' | ',' | '+' | '\'' | 'X' | '?' | '~')
            {
                wrong.push(format!("{} at {x},{y} is in no room", g.at(x, y)));
            }
        }
        let seen = g.flood(&ways[..1], |_, class| {
            matches!(class, Class::Open | Class::Obstacle)
        });
        for (x, y) in g.positions() {
            if matches!(g.class(x, y), Class::Open | Class::Obstacle) && !g.reached(&seen, x, y) {
                wrong.push(format!("{x},{y} is cut off"));
            }
        }
        for (role, (x, y, w, h)) in &work.rooms {
            if *x < 0 || *y < 0 || x + w > g.w || y + h > g.h {
                wrong.push(format!("a {role:?} runs out of the drawing"));
            }
        }
        wrong
    }

    #[test]
    fn every_kind_of_work_is_sealed_and_hangs_together() {
        for kind in WorkKind::ALL {
            let mut shapes = std::collections::HashSet::new();
            for seed in 0..150 {
                for (living, wet) in [(false, false), (true, false), (false, true)] {
                    let mut rng = Rng::new(seed * 31 + 7);
                    let work = draw(&mut rng, kind, &style(living, wet));
                    let wrong = faults(&work);
                    assert!(
                        wrong.is_empty(),
                        "{kind:?} seed {seed}: {}\n{}",
                        wrong.join("; "),
                        work.grid.rows().join("\n")
                    );
                    assert!(!work.rooms.is_empty());
                    let (w, h) = (work.grid.w, work.grid.h);
                    assert!(w.max(h) <= 52 && w.min(h) <= 32, "{kind:?} is {w} by {h}");
                    shapes.insert(work.grid.rows());
                }
            }
            assert!(shapes.len() > 100, "{kind:?} has {} looks", shapes.len());
        }
    }

    #[test]
    fn a_turned_work_keeps_each_thing_in_its_room() {
        for kind in WorkKind::ALL {
            for seed in 0..20 {
                let mut rng = Rng::new(seed);
                let work = draw(&mut rng, kind, &style(false, false));
                let graves = |w: &Work| {
                    let mut n = vec![0; w.rooms.len()];
                    for (x, y) in w.grid.positions() {
                        if matches!(w.grid.at(x, y), 'S' | 'm' | 'A') {
                            if let Some(room) = w.room_at(x, y) {
                                n[room] += 1;
                            }
                        }
                    }
                    n
                };
                for turns in 0..4 {
                    for mirror in [false, true] {
                        let turned = work.transformed(turns, mirror);
                        assert!(faults(&turned).is_empty(), "{kind:?} {turns} {mirror}");
                        assert_eq!(graves(&turned), graves(&work), "{kind:?} {turns} {mirror}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_burrow_gets_there_a_step_at_a_time() {
        for seed in 0..200 {
            let mut rng = Rng::new(seed);
            let (a, b) = (
                (rng.range(0, 30), rng.range(0, 30)),
                (rng.range(0, 30), rng.range(0, 30)),
            );
            let tiles = burrow(&mut rng, a, b);
            assert_eq!((tiles[0], *tiles.last().unwrap()), (a, b));
            for step in tiles.windows(2) {
                let apart = (step[0].0 - step[1].0).abs() + (step[0].1 - step[1].1).abs();
                assert_eq!(apart, 1, "seed {seed}: {step:?}");
            }
        }
    }

    #[test]
    #[ignore = "prints the works"]
    fn diag_works() {
        for kind in WorkKind::ALL {
            for seed in 0..3 {
                let mut rng = Rng::new(seed);
                let work = draw(&mut rng, kind, &style(false, false));
                println!("{kind:?} {seed}\n{}\n", work.grid.rows().join("\n"));
            }
        }
    }
}
