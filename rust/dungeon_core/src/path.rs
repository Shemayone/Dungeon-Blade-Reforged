//! Finding a way: A* over the eight-way grid, and straight lines of sight.

use std::cell::Cell;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// What a search knows of a cell it has reached.
#[derive(Clone, Copy, Default)]
struct Known {
    /// The search that wrote it: of an older one it says nothing.
    search: u32,
    cell: (i32, i32),
    from: (i32, i32),
    /// The steps taken to get there, or `SHUT`.
    steps: i32,
}

/// Fewer steps than any way has: a cell that cannot be stepped on, which
/// is asked about once.
const SHUT: i32 = -1;

/// The cells a search has reached: a plain table kept from one search to
/// the next, so that a crowd on the move neither asks for memory nor
/// clears it at every step. A cell's place follows from its low bits,
/// so neighbours lie together, and one that finds its place taken goes
/// on by a fixed stride.
#[derive(Default)]
struct Reached {
    search: u32,
    count: usize,
    /// The low bits of each coordinate that make a place.
    bits: u32,
    known: Vec<Known>,
}

impl Reached {
    const BITS: u32 = 7;
    const STRIDE: usize = 4177;

    /// Forgets the last search.
    fn clear(&mut self) {
        if self.known.is_empty() {
            self.bits = Self::BITS;
            self.known = vec![Known::default(); 1 << (2 * self.bits)];
        }
        self.count = 0;
        self.search = self.search.wrapping_add(1);
        if self.search == 0 {
            self.known.fill(Known::default());
            self.search = 1;
        }
    }

    /// Where a cell is written, or would be.
    fn place(&self, cell: (i32, i32)) -> usize {
        let low = (1usize << self.bits) - 1;
        let mask = self.known.len() - 1;
        let mut at = ((cell.1 as usize & low) << self.bits) | (cell.0 as usize & low);
        while self.known[at].search == self.search && self.known[at].cell != cell {
            at = (at + Self::STRIDE) & mask;
        }
        at
    }

    fn get(&self, cell: (i32, i32)) -> Known {
        self.known[self.place(cell)]
    }

    /// Notes a way to a cell, unless one as short is known or the cell
    /// is not open.
    fn shorter(
        &mut self,
        cell: (i32, i32),
        from: (i32, i32),
        steps: i32,
        open: impl Fn(i32, i32) -> bool,
    ) -> bool {
        let at = self.place(cell);
        let new = self.known[at].search != self.search;
        if !new && steps >= self.known[at].steps {
            return false;
        }
        let open = !new || open(cell.0, cell.1);
        self.known[at] = Known {
            search: self.search,
            cell,
            from,
            steps: if open { steps } else { SHUT },
        };
        self.count += new as usize;
        if self.count * 2 > self.known.len() {
            self.grow();
        }
        open
    }

    fn grow(&mut self) {
        self.bits += 1;
        let larger = vec![Known::default(); 1 << (2 * self.bits)];
        for k in std::mem::replace(&mut self.known, larger) {
            if k.search == self.search {
                let at = self.place(k.cell);
                self.known[at] = k;
            }
        }
    }
}

/// A cell to look at next. Of ways equally long, the one whose cell is
/// nearest the goal as the crow flies goes first, then the fewer steps,
/// then the cell itself: all in one number, which is quick to compare.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Next(Reverse<u128>);

impl Next {
    const HALF: i32 = 0x8000;

    fn new(crow: i32, steps: i32, cell: (i32, i32)) -> Self {
        let half = |n: i32| (n + Self::HALF) as u16 as u128;
        Self(Reverse(
            ((crow as u32 as u128) << 64)
                | ((steps as u32 as u128) << 32)
                | (half(cell.0) << 16)
                | half(cell.1),
        ))
    }

    fn steps(self) -> i32 {
        (self.0 .0 >> 32) as u32 as i32
    }

    fn cell(self) -> (i32, i32) {
        let half = |n: u128| n as u16 as i32 - Self::HALF;
        (half(self.0 .0 >> 16), half(self.0 .0))
    }
}

/// The cells to look at next, shortest way through them first. A step
/// makes the way through a cell longer by two at most and never shorter,
/// so three heaps are enough, and only the first has to be in order.
#[derive(Default)]
struct Frontier {
    now: BinaryHeap<Next>,
    longer: [Vec<Next>; 2],
}

impl Frontier {
    fn clear(&mut self) {
        self.now.clear();
        self.longer.iter_mut().for_each(Vec::clear);
    }

    /// Adds a cell the way through which is `by` longer than now.
    fn push(&mut self, by: i32, next: Next) {
        match by {
            0 => self.now.push(next),
            by => self.longer[by as usize - 1].push(next),
        }
    }

    /// The next cell, and by how much the way has become longer.
    fn pop(&mut self) -> Option<(i32, Next)> {
        let mut by = 0;
        while self.now.is_empty() {
            if by == 2 {
                return None;
            }
            by += 1;
            let spent = std::mem::take(&mut self.now).into_vec();
            self.now = std::mem::replace(&mut self.longer[0], spent).into();
            self.longer.swap(0, 1);
        }
        self.now.pop().map(|next| (by, next))
    }
}

thread_local! {
    /// What the last search leaves for the next one to use again.
    static SPARE: Cell<(Reached, Frontier)> = Cell::default();
}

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
    let (mut reached, mut frontier) = SPARE.take();
    reached.clear();
    frontier.clear();
    let step = search(from, goal, limit, open, &mut reached, &mut frontier);
    SPARE.set((reached, frontier));
    step
}

fn search(
    from: (i32, i32),
    goal: (i32, i32),
    limit: usize,
    open: impl Fn(i32, i32) -> bool,
    reached: &mut Reached,
    frontier: &mut Frontier,
) -> Option<(i32, i32)> {
    let mut length = chebyshev(from, goal);
    frontier.push(0, Next::new(0, 0, from));
    reached.shorter(from, from, 0, |_, _| true);
    let mut explored = 0;
    while let Some((by, next)) = frontier.pop() {
        length += by;
        let (so_far, cell) = (next.steps(), next.cell());
        if chebyshev(cell, goal) <= 1 {
            // Walk back to the step after the start.
            let mut step = cell;
            loop {
                let before = reached.get(step).from;
                if before == from {
                    return Some(step);
                }
                step = before;
            }
        }
        if so_far > reached.get(cell).steps {
            continue;
        }
        explored += 1;
        if explored > limit {
            return None;
        }
        for dy in -1..=1 {
            for dx in -1..=1 {
                let next = (cell.0 + dx, cell.1 + dy);
                let steps = so_far + 1;
                if reached.shorter(next, cell, steps, &open) {
                    // Among equally short ways, prefer the one that heads
                    // straight for the goal.
                    let crow = (next.0 - goal.0).pow(2) + (next.1 - goal.1).pow(2);
                    let by = steps + chebyshev(next, goal) - length;
                    frontier.push(by, Next::new(crow, steps, next));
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

    /// The same search with a map of the standard library, to hold the
    /// quick table to.
    fn plain_first_step(
        from: (i32, i32),
        goal: (i32, i32),
        limit: usize,
        open: impl Fn(i32, i32) -> bool,
    ) -> Option<(i32, i32)> {
        if chebyshev(from, goal) <= 1 {
            return None;
        }
        let mut frontier = BinaryHeap::new();
        let mut reached = std::collections::HashMap::from([(from, (from, 0))]);
        frontier.push(Reverse((chebyshev(from, goal), 0, 0, from)));
        let mut explored = 0;
        while let Some(Reverse((_, _, so_far, cell))) = frontier.pop() {
            if chebyshev(cell, goal) <= 1 {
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
            for (dx, dy) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))) {
                let next = (cell.0 + dx, cell.1 + dy);
                let steps = so_far + 1;
                if next == cell
                    || !open(next.0, next.1)
                    || reached.get(&next).is_some_and(|(_, known)| steps >= *known)
                {
                    continue;
                }
                reached.insert(next, (cell, steps));
                let crow = (next.0 - goal.0).pow(2) + (next.1 - goal.1).pow(2);
                frontier.push(Reverse((steps + chebyshev(next, goal), crow, steps, next)));
            }
        }
        None
    }

    #[test]
    fn the_quick_table_finds_the_same_way() {
        let mut rng = crate::rng::Rng::new(5);
        let mut found = 0;
        // Wider than the table's own side, so that places are shared; the
        // last searches reach more cells than it holds at first.
        for (round, limit) in [(0, 60), (1, 2000), (2, 2000), (3, 40_000)] {
            let (w, h) = (300, 220);
            let rock: Vec<bool> = (0..w * h).map(|_| rng.percent(18 + 6 * round)).collect();
            let open = |x: i32, y: i32| {
                (0..w).contains(&x) && (0..h).contains(&y) && !rock[(y * w + x) as usize]
            };
            for _ in 0..30 {
                let from = (rng.range(0, w - 1), rng.range(0, h - 1));
                let goal = (rng.range(-20, w + 20), rng.range(0, h - 1));
                let step = first_step(from, goal, limit, open);
                assert_eq!(step, plain_first_step(from, goal, limit, open));
                found += step.is_some() as u32;
            }
        }
        assert!(found > 20, "only {found} ways found");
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
