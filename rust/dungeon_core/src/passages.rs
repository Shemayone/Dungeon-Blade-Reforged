//! The ways of a district: where its corridors run, and how each gets
//! round what stands there already.
//!
//! A district's recipe lays down [`Run`]s, each from somewhere to
//! somewhere; [`route`] finds the ground for one, as straight as it can,
//! joining a corridor already cut rather than running beside it. Some
//! districts follow no recipe: their ways go from one great work to the
//! next ([`woven`]).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::maze::Cutter;
use crate::rng::Rng;
use crate::stamp::{DistrictTheme, Layout, DIR4};
use crate::works::Rect;

type At = (i32, i32);

/// How a corridor gets from one end to the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Line {
    /// Along the walls of the world, with as few corners as it can.
    Square,
    /// On the slant, a tile over for a tile on.
    Slant,
    /// Dug by hand, after whatever the digger followed.
    Burrow,
}

/// One corridor as it is laid down, end to end.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Run {
    pub from: At,
    pub to: At,
    pub width: i32,
    /// Standing water: the walk is waded.
    pub wet: bool,
    pub line: Line,
}

/// How near the end of a run a corridor counts as the end of it.
const NEAR: i32 = 4;

/// The runs of a recipe while it is laid: in a square turned either way,
/// on the ground of `rect`.
struct Plot {
    rect: Rect,
    turned: bool,
    runs: Vec<Run>,
}

impl Plot {
    /// Width and height as the recipe sees them.
    fn size(&self) -> At {
        if self.turned {
            (self.rect.3, self.rect.2)
        } else {
            (self.rect.2, self.rect.3)
        }
    }

    fn at(&self, (x, y): At, width: i32) -> At {
        let (w, h) = self.size();
        let x = x.clamp(1, (w - 1 - width).max(1));
        let y = y.clamp(1, (h - 1 - width).max(1));
        if self.turned {
            (self.rect.0 + y, self.rect.1 + x)
        } else {
            (self.rect.0 + x, self.rect.1 + y)
        }
    }

    fn lay(&mut self, from: At, to: At, width: i32, line: Line) {
        self.lay_wet(from, to, width, line, false);
    }

    fn lay_wet(&mut self, from: At, to: At, width: i32, line: Line, wet: bool) {
        let (from, to) = (self.at(from, width), self.at(to, width));
        if from != to {
            self.runs.push(Run {
                from,
                to,
                width,
                wet,
                line,
            });
        }
    }

    /// A long corridor, which as often as not steps aside on its way:
    /// whoever dug it met something, or missed his line.
    fn stride(&mut self, rng: &mut Rng, from: At, to: At, width: i32) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let long = dx.abs().max(dy.abs());
        if long < 26 || !rng.percent(50) {
            self.lay(from, to, width, Line::Square);
            return;
        }
        let part = rng.range(long * 3 / 10, long * 7 / 10);
        let aside = rng.range(4, 9) * if rng.percent(50) { 1 } else { -1 };
        let (a, b) = if dx.abs() >= dy.abs() {
            let x = from.0 + part * dx.signum();
            ((x, from.1), (x, to.1 + aside))
        } else {
            let y = from.1 + part * dy.signum();
            ((from.0, y), (to.0 + aside, y))
        };
        self.lay(from, a, width, Line::Square);
        self.lay(a, b, width, Line::Square);
        let end = if dx.abs() >= dy.abs() {
            (to.0, to.1 + aside)
        } else {
            (to.0 + aside, to.1)
        };
        self.lay(b, end, width, Line::Square);
    }
}

/// The corridors of a district before its rooms: its recipe turned into
/// runs on the ground of `rect`, never twice to the same measure.
pub(crate) fn recipe(rng: &mut Rng, theme: &DistrictTheme, rect: Rect) -> Vec<Run> {
    let main = theme.corridors.main_width.max(1) as i32;
    let side = theme.corridors.width.max(1) as i32;
    let slants = theme.corridors.diagonal as u32;
    let mut p = Plot {
        rect,
        turned: rng.percent(50),
        runs: Vec::new(),
    };
    let (w, h) = p.size();
    let pair = |rng: &mut Rng, p: (u8, u8)| rng.range(p.0 as i32, p.1.max(p.0) as i32);
    let mid = (w / 2 + rng.range(-7, 7), h / 2 + rng.range(-7, 7));
    // Lines across the ground, evenly spaced but for a hand's error.
    let lines = |rng: &mut Rng, n: i32, length: i32| -> Vec<i32> {
        let gap = length / (n + 1);
        (1..=n)
            .map(|i| gap * i + rng.range(-gap / 6, gap / 6))
            .collect()
    };
    match &theme.layout {
        Layout::Spine {
            spines,
            cross_every,
            ..
        } => {
            let n = pair(rng, *spines).max(1);
            let every = pair(rng, *cross_every).max(6);
            let ys = lines(rng, n, h);
            for &y in &ys {
                let (a, b) = (rng.range(1, 9), w - 2 - rng.range(1, 9));
                p.stride(rng, (a, y), (b, y), main);
            }
            for pair in ys.windows(2) {
                let mut x = every / 2 + rng.range(0, 6);
                let mut any = false;
                while x < w - 6 {
                    if !any || rng.percent(70) {
                        let down = pair[1] - pair[0];
                        if rng.percent(slants) {
                            let over = if x + down < w - 4 { down } else { -down };
                            p.lay((x, pair[0]), (x + over, pair[1]), side, Line::Slant);
                        } else {
                            p.lay((x, pair[0]), (x, pair[1]), side, Line::Square);
                        }
                        any = true;
                    }
                    x += every + rng.range(-2, 5);
                }
            }
        }
        Layout::Galleries {
            galleries,
            length,
            crossings,
        } => {
            let n = pair(rng, *galleries).max(2);
            let len = (pair(rng, *length) + 16).min(w - 6);
            let x0 = rng.range(2, (w - len - 3).max(2));
            let ys = lines(rng, n, h);
            for &y in &ys {
                let short = rng.range(0, len / 5);
                p.stride(rng, (x0, y), (x0 + len - short, y), main);
            }
            // Joined at one end like the teeth of a comb, or at one end
            // and the other by turns, so that it folds back on itself.
            let folded = rng.percent(40);
            for (i, pair) in ys.windows(2).enumerate() {
                let x = if folded && i % 2 == 1 { x0 + len } else { x0 };
                p.lay((x, pair[0]), (x, pair[1]), main, Line::Square);
            }
            let c = pair(rng, *crossings).max(1);
            for i in 0..c {
                let x = x0 + len * (i + 1) / (c + 1) + rng.range(-5, 5);
                let (a, b) = (ys[0], ys[n as usize - 1]);
                if rng.percent(slants) {
                    let k = rng.range(0, n - 2) as usize;
                    let down = ys[k + 1] - ys[k];
                    p.lay((x, ys[k]), (x + down, ys[k + 1]), side, Line::Slant);
                } else {
                    p.lay((x, a), (x, b), side, Line::Square);
                }
            }
        }
        Layout::HallAndRooms { halls, reach } => {
            let n = pair(rng, *halls).max(1);
            let hubs = spread(rng, n, (14, 14, w - 28, h - 28), &[]);
            for pair in hubs.windows(2) {
                p.stride(rng, pair[0], pair[1], main);
            }
            for &(x, y) in &hubs {
                let left_out = if rng.percent(35) { rng.range(0, 3) } else { -1 };
                for (k, (dx, dy)) in DIR4.into_iter().enumerate() {
                    if k as i32 == left_out {
                        continue;
                    }
                    let r = pair(rng, *reach) + rng.range(9, 18);
                    let end = (x + dx * r, y + dy * r);
                    p.lay((x, y), end, side, Line::Square);
                    // A walk across the arm's end, for rooms to stand on.
                    let (a, b) = (rng.range(3, 12), rng.range(3, 12));
                    p.lay(
                        (end.0 - dy * a, end.1 - dx * a),
                        (end.0 + dy * b, end.1 + dx * b),
                        side,
                        Line::Square,
                    );
                }
            }
        }
        Layout::Ring { rings, radius } => {
            let n = pair(rng, *rings).max(1);
            let most = (mid.0.min(w - mid.0), mid.1.min(h - mid.1));
            let step = pair(rng, *radius);
            let (sx, sy) = (
                (step + rng.range(-2, 4)).min((most.0 - 3) / n).max(4),
                (step + rng.range(-2, 4)).min((most.1 - 3) / n).max(4),
            );
            let corner = if rng.percent(60) {
                rng.range(25, 45)
            } else {
                0
            };
            for i in 1..=n {
                let (rx, ry) = (sx * i, sy * i);
                let c = rx.min(ry) * corner / 100;
                let (l, r, t, b) = (mid.0 - rx, mid.0 + rx, mid.1 - ry, mid.1 + ry);
                p.lay((l + c, t), (r - c, t), main, Line::Square);
                p.lay((l + c, b), (r - c, b), main, Line::Square);
                p.lay((l, t + c), (l, b - c), main, Line::Square);
                p.lay((r, t + c), (r, b - c), main, Line::Square);
                if c > 0 {
                    p.lay((l + c, t), (l, t + c), main, Line::Slant);
                    p.lay((r - c, t), (r, t + c), main, Line::Slant);
                    p.lay((l + c, b), (l, b - c), main, Line::Slant);
                    p.lay((r - c, b), (r, b - c), main, Line::Slant);
                }
            }
            let (rx, ry) = (sx * n, sy * n);
            let leaning = rng.percent(slants * 2);
            for (dx, dy) in DIR4 {
                if leaning {
                    let r = rx.min(ry) * 4 / 5;
                    let (ex, ey) = (dx * r - dy * r, dy * r + dx * r);
                    p.lay(mid, (mid.0 + ex, mid.1 + ey), side, Line::Slant);
                } else {
                    p.lay(mid, (mid.0 + dx * rx, mid.1 + dy * ry), side, Line::Square);
                }
            }
        }
        Layout::Axial {
            axis_length,
            side_pairs,
        } => {
            let len = (pair(rng, *axis_length) + 14).min(h - 6);
            let y0 = rng.range(2, (h - len - 3).max(2));
            p.lay((mid.0, y0), (mid.0, y0 + len), main, Line::Square);
            let n = pair(rng, *side_pairs).max(1);
            for i in 0..n {
                let y = y0 + len * (i + 1) / (n + 1);
                let r = rng.range(14, 26);
                let other = if rng.percent(60) { r } else { rng.range(9, 28) };
                p.lay((mid.0 - r, y), (mid.0, y), side, Line::Square);
                p.lay((mid.0, y), (mid.0 + other, y), side, Line::Square);
                // The side ways joined behind, so that the axis is not
                // the only way through.
                if i > 0 && rng.percent(45) {
                    let above = y0 + len * i / (n + 1);
                    let x = if rng.percent(50) {
                        mid.0 - r
                    } else {
                        mid.0 + other
                    };
                    p.lay((x, above), (x, y), side, Line::Square);
                }
            }
        }
        Layout::Causeways { water, .. } => {
            let (ys, xs) = (lines(rng, 3, h), lines(rng, 3, w));
            let wet = pair(rng, *water) as u32;
            // The walks across stay dry, and so does the middle one down:
            // every room keeps a way that needs no wading.
            for &y in &ys {
                p.stride(rng, (2, y), (w - 3, y), main);
            }
            for (i, &x) in xs.iter().enumerate() {
                for (a, b) in [(2, ys[0]), (ys[0], ys[1]), (ys[1], ys[2]), (ys[2], h - 3)] {
                    let flooded = i != 1 && rng.percent(wet + 25);
                    let slant = i != 1 && rng.percent(slants);
                    if slant {
                        let over = if x > w / 2 { a - b } else { b - a };
                        p.lay_wet((x, a), (x + over, b), main, Line::Slant, flooded);
                    } else {
                        p.lay_wet((x, a), (x, b), main, Line::Square, flooded);
                    }
                }
            }
        }
        Layout::Courts {
            avenue_width,
            courts,
        } => {
            let width = pair(rng, *avenue_width).max(2);
            p.lay((2, mid.1), (w - 3, mid.1), width, Line::Square);
            let n = pair(rng, *courts).max(2);
            for i in 0..n {
                let x = w * (i + 1) / (n + 1) + rng.range(-3, 3);
                let r = rng.range(10, 20);
                let up = i % 2 == 0;
                let end = if up { mid.1 - r } else { mid.1 + r + width - 1 };
                p.lay((x, mid.1), (x, end), side, Line::Square);
                let (a, b) = (rng.range(6, 14), rng.range(6, 14));
                p.lay((x - a, end), (x + b, end), side, Line::Square);
            }
        }
        Layout::CaveWalk { dug, .. } => {
            // Tunnels that wander, each from the end or the middle of one
            // already dug to ground that none has been near.
            let want = w * h * pair(rng, *dug) / 100 / 4;
            let mut ends = vec![mid];
            let mut length = 0;
            for _ in 0..80 {
                if length >= want {
                    break;
                }
                let to = spread(rng, 1, (3, 3, w - 6, h - 6), &ends)[0];
                let near = ends.iter().copied().min_by_key(|e| away(*e, to));
                let Some(from) = near else {
                    break;
                };
                p.lay(from, to, 1, Line::Burrow);
                length += away(from, to);
                ends.push(((from.0 + to.0) / 2, (from.1 + to.1) / 2));
                ends.push(to);
                // Now and then two ends are dug together.
                if rng.percent(35) {
                    let other = ends[rng.below_incl(ends.len() as u32 - 1) as usize];
                    if (8..=34).contains(&away(other, to)) {
                        p.lay(to, other, 1, Line::Burrow);
                        length += away(other, to);
                    }
                }
            }
        }
    }
    p.runs
}

/// Up to `n` places on some ground, each as far from the others and from
/// `held` as the best of a few throws.
fn spread(rng: &mut Rng, n: i32, (x, y, w, h): Rect, held: &[At]) -> Vec<At> {
    let mut out: Vec<At> = Vec::new();
    for _ in 0..n {
        let best = (0..10)
            .map(|_| {
                (
                    x + rng.range(0, (w - 1).max(0)),
                    y + rng.range(0, (h - 1).max(0)),
                )
            })
            .max_by_key(|a| {
                held.iter()
                    .chain(&out)
                    .map(|b| away(*a, *b))
                    .min()
                    .unwrap_or(0)
            });
        out.extend(best);
    }
    out
}

fn away(a: At, b: At) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

/// The ways of a district that grew without a plan: from one place that
/// matters to the next, and a few short cuts between. `ports` are the
/// ways in to what stands there already.
pub(crate) fn woven(rng: &mut Rng, theme: &DistrictTheme, rect: Rect, ports: &[At]) -> Vec<Run> {
    let main = theme.corridors.main_width.max(1) as i32;
    let side = theme.corridors.width.max(1) as i32;
    let slants = 20 + theme.corridors.diagonal as u32;
    let (x, y, w, h) = rect;
    let mut nodes = ports.to_vec();
    let bare = rng.range(4, 6) + (w * h / 2200).max(1);
    let posts = spread(rng, bare, (x + 5, y + 5, w - 10, h - 10), ports);
    nodes.extend(posts);
    let mut runs = Vec::new();
    let mut joined = vec![(0usize, 0usize); 0];
    let mut lay = |rng: &mut Rng, a: usize, b: usize, width: i32| {
        runs.push(Run {
            from: nodes[a],
            to: nodes[b],
            width,
            wet: false,
            line: if rng.percent(slants) {
                Line::Slant
            } else {
                Line::Square
            },
        });
    };
    // The nearest place not reached yet, from whichever has been.
    let mut reached = vec![0usize];
    while reached.len() < nodes.len() {
        let next = reached
            .iter()
            .flat_map(|&a| (0..nodes.len()).map(move |b| (a, b)))
            .filter(|(_, b)| !reached.contains(b))
            .min_by_key(|&(a, b)| (away(nodes[a], nodes[b]), a, b));
        let Some((a, b)) = next else {
            break;
        };
        reached.push(b);
        joined.push((a, b));
        let width = if rng.percent(45) { main } else { side };
        lay(rng, a, b, width);
    }
    // Then a second way out of the places that have only one.
    for a in 0..nodes.len() {
        let ways = joined.iter().filter(|(p, q)| *p == a || *q == a).count();
        if ways >= 2 || !rng.percent(80) {
            continue;
        }
        let other = (0..nodes.len())
            .filter(|&b| b != a && !joined.contains(&(a, b)) && !joined.contains(&(b, a)))
            .filter(|&b| away(nodes[a], nodes[b]) > 12)
            .min_by_key(|&b| (away(nodes[a], nodes[b]), b));
        if let Some(b) = other {
            joined.push((a, b));
            lay(rng, a, b, side);
        }
    }
    runs
}

/// What it costs to go a tile further: through rock, along a corridor
/// that is there already, round a corner, and close beside another.
const ROCK_STEP: u32 = 10;
const WALK_STEP: u32 = 5;
const CORNER: u32 = 18;
const BESIDE: [u32; 3] = [16, 14, 5];

/// The way a mason would dig from any of `from` to a tile `goal`
/// accepts, through the district's own ground: few corners, and never
/// beside a corridor it could join. `toward` hurries the search along
/// when the end is known.
pub(crate) fn route(
    cutter: &Cutter,
    zone: u16,
    from: &[At],
    toward: Option<At>,
    goal: impl Fn(i32, i32) -> bool,
) -> Option<Vec<At>> {
    let mut cost = vec![u32::MAX; cutter.taken.len()];
    let mut came: Vec<u8> = vec![u8::MAX; cutter.taken.len()];
    let left = |x: i32, y: i32| toward.map_or(0, |t| away((x, y), t) as u32 * WALK_STEP);
    let mut heap = BinaryHeap::new();
    for &(x, y) in from {
        if !cutter.passes(zone, x, y) {
            continue;
        }
        let i = cutter.i(x, y);
        cost[i] = 0;
        came[i] = 4;
        heap.push(Reverse((left(x, y), 0u32, x, y)));
    }
    let mut end = None;
    while let Some(Reverse((_, so_far, x, y))) = heap.pop() {
        let i = cutter.i(x, y);
        if so_far > cost[i] {
            continue;
        }
        if goal(x, y) {
            end = Some((x, y));
            break;
        }
        for (d, (dx, dy)) in DIR4.into_iter().enumerate() {
            let (nx, ny) = (x + dx, y + dy);
            if !cutter.passes(zone, nx, ny) {
                continue;
            }
            let mut step = if cutter.is_walk(nx, ny) {
                WALK_STEP
            } else {
                let mut step = ROCK_STEP;
                for (k, more) in BESIDE.into_iter().enumerate() {
                    let k = k as i32 + 1;
                    for s in [-k, k] {
                        if cutter.is_walk(nx + dy * s, ny + dx * s) {
                            step += more;
                        }
                    }
                }
                step
            };
            if came[i] < 4 && came[i] as usize != d {
                step += CORNER;
            }
            let n = cutter.i(nx, ny);
            let total = so_far + step;
            if total < cost[n] {
                cost[n] = total;
                came[n] = d as u8;
                heap.push(Reverse((total + left(nx, ny), total, nx, ny)));
            }
        }
    }
    let (mut x, mut y) = end?;
    let mut tiles = vec![(x, y)];
    while came[cutter.i(x, y)] < 4 {
        let (dx, dy) = DIR4[came[cutter.i(x, y)] as usize];
        (x, y) = (x - dx, y - dy);
        tiles.push((x, y));
    }
    tiles.reverse();
    Some(tiles)
}

/// The tiles from one place to another on the slant, each beside the
/// last.
pub(crate) fn slant(from: At, to: At) -> Vec<At> {
    let (w, h) = ((to.0 - from.0).abs(), (to.1 - from.1).abs());
    let (sx, sy) = ((to.0 - from.0).signum(), (to.1 - from.1).signum());
    let (mut x, mut y) = from;
    let (mut i, mut j) = (0, 0);
    let mut tiles = vec![from];
    while i < w || j < h {
        // Whichever step keeps nearer the line.
        if j >= h || (i < w && (2 * i + 1) * h < (2 * j + 1) * w) {
            x += sx;
            i += 1;
        } else {
            y += sy;
            j += 1;
        }
        tiles.push((x, y));
    }
    tiles
}

/// The tiles a run is cut along, from what stands there now. Empty when
/// there is no ground for it.
pub(crate) fn trace(rng: &mut Rng, cutter: &Cutter, zone: u16, run: &Run) -> Vec<At> {
    let settle = |at: At| -> Option<At> {
        if cutter.passes(zone, at.0, at.1) {
            return Some(at);
        }
        (1..=14).find_map(|r| {
            (-r..=r)
                .flat_map(|k| [(k, -r), (k, r), (-r, k), (r, k)])
                .map(|(dx, dy)| (at.0 + dx, at.1 + dy))
                .filter(|(x, y)| cutter.passes(zone, *x, *y))
                .min_by_key(|p| (away(*p, at), p.1, p.0))
        })
    };
    let (Some(from), Some(to)) = (settle(run.from), settle(run.to)) else {
        return Vec::new();
    };
    let near = |at: At, x: i32, y: i32| (x - at.0).abs().max((y - at.1).abs()) <= NEAR;
    let mut tiles = match run.line {
        Line::Square => Vec::new(),
        Line::Slant => slant(from, to),
        Line::Burrow => crate::works::burrow(rng, from, to),
    };
    if run.line != Line::Square {
        // As far as the ground allows, then round what is in the way.
        let clear = tiles
            .iter()
            .position(|(x, y)| !cutter.passes(zone, *x, *y))
            .unwrap_or(tiles.len());
        if clear == tiles.len() {
            return tiles;
        }
        if run.line == Line::Slant {
            tiles.clear();
        } else {
            tiles.truncate(clear);
        }
    }
    let start = tiles.last().copied().unwrap_or(from);
    let mut starts = vec![start];
    if tiles.is_empty() {
        for y in from.1 - NEAR..=from.1 + NEAR {
            for x in from.0 - NEAR..=from.0 + NEAR {
                if cutter.is_walk(x, y) && cutter.passes(zone, x, y) {
                    starts.push((x, y));
                }
            }
        }
    }
    let rest = route(cutter, zone, &starts, Some(to), |x, y| {
        (x, y) == to || (near(to, x, y) && cutter.is_walk(x, y))
    });
    tiles.extend(rest.unwrap_or_default());
    tiles
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slanting_way_goes_a_tile_over_for_a_tile_on() {
        for to in [(9, 9), (-7, 12), (14, -3), (0, 6), (-5, -5)] {
            let tiles = slant((0, 0), to);
            assert_eq!(tiles.first(), Some(&(0, 0)));
            assert_eq!(tiles.last(), Some(&to));
            assert_eq!(tiles.len() as i32, to.0.abs() + to.1.abs() + 1);
            for pair in tiles.windows(2) {
                assert_eq!(away(pair[0], pair[1]), 1, "{tiles:?}");
            }
            // Never far from the line itself.
            let far = tiles
                .iter()
                .map(|(x, y)| (x * to.1 - y * to.0).abs())
                .max()
                .unwrap();
            assert!(far <= to.0.abs().max(to.1.abs()), "{to:?} strays {far}");
        }
    }
}
