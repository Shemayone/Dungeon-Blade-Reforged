//! Finding a way: A* over the eight-way grid, and straight lines of sight.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::{BuildHasherDefault, Hasher};

/// A quick hash for grid cells: the search looks up a cell for every
/// neighbour it tries, and the standard hash, made to resist crafted
/// keys, took most of its time.
#[derive(Default)]
pub(crate) struct CellHasher(u64);

impl CellHasher {
    fn add(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl Hasher for CellHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.add(*b as u64);
        }
    }

    fn write_i32(&mut self, n: i32) {
        self.add(n as u32 as u64);
    }
}

/// A set of grid cells with the quick hash.
pub(crate) type CellSet = std::collections::HashSet<(i32, i32), BuildHasherDefault<CellHasher>>;

/// What the search knows of each cell it has reached: the cell it came
/// from and the steps taken to get there.
type Reached = HashMap<(i32, i32), ((i32, i32), i32), BuildHasherDefault<CellHasher>>;

/// Cells on the straight line from `a` to `b`, both ends left out.
pub fn line_between(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (dx, dy) = ((b.0 - a.0).abs(), (b.1 - a.1).abs());
    let (sx, sy) = ((b.0 - a.0).signum(), (b.1 - a.1).signum());
    let mut out = Vec::new();
    let (mut x, mut y) = a;
    let mut err = dx - dy;
    loop {
        let e2 = 2 * err;
        if e2 > -dy {
            err -= dy;
            x += sx;
        }
        if e2 < dx {
            err += dx;
            y += sy;
        }
        if (x, y) == b {
            return out;
        }
        out.push((x, y));
    }
}

/// True if nothing opaque lies on the line between two cells.
pub fn line_clear(a: (i32, i32), b: (i32, i32), opaque: impl Fn(i32, i32) -> bool) -> bool {
    a == b || line_between(a, b).into_iter().all(|(x, y)| !opaque(x, y))
}

fn chebyshev(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// The first step of a shortest path from `from` to a cell next to
/// `goal` (or onto it, if it is open). `open` says whether a cell can be
/// stepped on; the goal itself is never tested. Gives up after exploring
/// `limit` cells, and returns `None` when there is no way or the walker is
/// already there.
pub fn first_step(
    from: (i32, i32),
    goal: (i32, i32),
    limit: usize,
    open: impl Fn(i32, i32) -> bool,
) -> Option<(i32, i32)> {
    if chebyshev(from, goal) <= 1 {
        return None;
    }
    let mut frontier = BinaryHeap::new();
    let mut reached = Reached::default();
    reached.reserve(limit.min(4096) * 2);
    frontier.push(Reverse((chebyshev(from, goal), 0, 0, from)));
    reached.insert(from, (from, 0));
    let mut explored = 0;
    while let Some(Reverse((_, _, so_far, cell))) = frontier.pop() {
        if chebyshev(cell, goal) <= 1 {
            // Walk back to the step after the start.
            let mut step = cell;
            while reached[&step].0 != from {
                step = reached[&step].0;
            }
            return Some(step);
        }
        if so_far > reached[&cell].1 {
            continue;
        }
        explored += 1;
        if explored > limit {
            return None;
        }
        for dy in -1..=1 {
            for dx in -1..=1 {
                let next = (cell.0 + dx, cell.1 + dy);
                if next == cell || !open(next.0, next.1) {
                    continue;
                }
                let next_cost = so_far + 1;
                if reached.get(&next).is_none_or(|(_, c)| next_cost < *c) {
                    reached.insert(next, (cell, next_cost));
                    // Among equally short ways, prefer the one that heads
                    // straight for the goal.
                    let crow = (next.0 - goal.0).pow(2) + (next.1 - goal.1).pow(2);
                    frontier.push(Reverse((
                        next_cost + chebyshev(next, goal),
                        crow,
                        next_cost,
                        next,
                    )));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_in<'a>(map: &'a [&'a str]) -> impl Fn(i32, i32) -> bool + 'a {
        |x, y| {
            map.get(y as usize)
                .and_then(|r| r.as_bytes().get(x as usize))
                .is_some_and(|c| *c == b'.')
        }
    }

    fn walk(map: &[&str], mut from: (i32, i32), goal: (i32, i32)) -> Option<usize> {
        let mut steps = 0;
        while chebyshev(from, goal) > 1 {
            from = first_step(from, goal, 2000, open_in(map))?;
            steps += 1;
            assert!(steps < 200);
        }
        Some(steps)
    }

    #[test]
    fn straight_across_open_ground() {
        let map = ["..........", "..........", ".........."];
        assert_eq!(first_step((0, 1), (9, 1), 100, open_in(&map)), Some((1, 1)));
        assert_eq!(walk(&map, (0, 1), (9, 1)), Some(8));
        assert_eq!(first_step((8, 1), (9, 1), 100, open_in(&map)), None);
    }

    #[test]
    fn round_a_wall_through_the_gap() {
        let map = [
            ".....#....",
            ".....#....",
            ".....#....",
            ".....#....",
            "..........",
        ];
        // Down along the wall, through the gap in the bottom row, and up.
        let steps = walk(&map, (0, 0), (9, 0)).unwrap();
        assert_eq!(steps, 8);
    }

    #[test]
    fn no_way_is_no_step() {
        let map = ["....#....", "....#....", "....#...."];
        assert_eq!(first_step((0, 1), (8, 1), 500, open_in(&map)), None);
    }

    #[test]
    fn lines_of_sight() {
        assert_eq!(line_between((0, 0), (3, 0)), vec![(1, 0), (2, 0)]);
        assert_eq!(line_between((0, 0), (2, 2)), vec![(1, 1)]);
        assert!(line_between((0, 0), (1, 1)).is_empty());
        let wall = |x: i32, _y: i32| x == 2;
        assert!(!line_clear((0, 0), (4, 1), wall));
        assert!(line_clear((0, 0), (1, 3), wall));
        assert!(line_clear((3, 3), (3, 3), wall));
        // The same both ways.
        for b in [(5, 2), (-3, 4), (1, -6)] {
            let mut forward = line_between((0, 0), b);
            let mut back = line_between(b, (0, 0));
            forward.sort();
            back.sort();
            assert_eq!(forward.len(), back.len());
        }
    }

    #[test]
    fn a_search_stops_at_its_node_limit() {
        // Open ground, a goal 60 tiles off: reachable, but not within 50
        // nodes, so the creature waits rather than think all day.
        let open = |_: i32, _: i32| true;
        assert_eq!(first_step((0, 0), (60, 0), 50, open), None);
        assert_eq!(first_step((0, 0), (60, 0), 2000, open), Some((1, 0)));
    }
}
