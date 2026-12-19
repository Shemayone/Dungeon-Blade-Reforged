//! The stamp legend and the geometry questions asked of a stamp's grid.

use std::collections::VecDeque;

/// How the checker treats a glyph. The game maps each glyph to a tile or a
/// structure of its own; this is only what matters for walking through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// Not part of the stamp.
    Outside,
    /// Never walked through.
    Solid,
    /// Walked through freely.
    Open,
    /// Walked through at a price: a tool, a search, a climb.
    Obstacle,
    /// A structure standing on the stamp's ground. Counted as in the way.
    Furniture,
}

pub struct Glyph {
    pub ch: char,
    pub class: Class,
    pub name: &'static str,
    pub meaning: &'static str,
}

const fn glyph(ch: char, class: Class, name: &'static str, meaning: &'static str) -> Glyph {
    Glyph {
        ch,
        class,
        name,
        meaning,
    }
}

/// Every character a stamp may use. `data/stamps/README.md` repeats this
/// table for people; a test keeps the two in step.
pub const LEGEND: &[Glyph] = &[
    glyph(' ', Class::Outside, "blank", "not part of the stamp"),
    glyph('#', Class::Solid, "wall", "solid wall"),
    glyph('N', Class::Solid, "niche wall", "wall cut with burial niches, searched from the floor beside it"),
    glyph('F', Class::Solid, "fresco", "painted or inscribed wall that can carry lore or a puzzle clue"),
    glyph('o', Class::Solid, "pillar", "blocks the way and the view"),
    glyph('.', Class::Open, "paved floor", "dressed stone floor"),
    glyph(',', Class::Open, "earth floor", "bare earth or cave floor"),
    glyph('~', Class::Open, "shallow water", "wading depth: slow, and hard on torches"),
    glyph('+', Class::Open, "door", "a door that is always there"),
    glyph('\'', Class::Open, "archway", "an open doorway that is always there"),
    glyph('e', Class::Open, "exit", "may be joined to a corridor or a neighbour; walled up if unused"),
    glyph('E', Class::Open, "front exit", "must be joined; the stamp is turned so that it faces the route"),
    glyph('<', Class::Open, "way up", "foot of the stair or shaft from the level above"),
    glyph('>', Class::Open, "way down", "where a stair, shaft or pit to the level below may be cut"),
    glyph('m', Class::Open, "occupant socket", "where the room's occupant waits, if it has one"),
    glyph('^', Class::Open, "trap socket", "where the room's trap is set, if it has one"),
    glyph('g', Class::Open, "goods socket", "where loose goods or a looter's body lie, if any"),
    glyph('h', Class::Open, "cache socket", "a loose flagstone or false niche that may hide goods"),
    glyph('@', Class::Open, "special socket", "reserved for a boss, a puzzle part or an authored piece"),
    glyph('=', Class::Obstacle, "deep water", "too deep to wade"),
    glyph('%', Class::Obstacle, "rubble", "cleared with shovel and pickaxe"),
    glyph('X', Class::Obstacle, "bricked wall", "broken through with a pickaxe"),
    glyph('?', Class::Obstacle, "secret door", "found with Detection or a hint"),
    glyph('G', Class::Obstacle, "portcullis", "lifted with a crowbar and Might, or by a lever"),
    glyph(':', Class::Obstacle, "open pit", "crossed or climbed with a rope"),
    glyph('S', Class::Furniture, "sarcophagus", "stone coffin with a lid to lift"),
    glyph('U', Class::Furniture, "urn", "burial urn or organ jar"),
    glyph('C', Class::Furniture, "chest", "chest or coffer"),
    glyph('A', Class::Furniture, "altar", "altar or offering slab"),
    glyph('T', Class::Furniture, "statue", "statue; some wear goods, some wake"),
    glyph('P', Class::Furniture, "plinth", "stand that shows off one piece"),
    glyph('K', Class::Furniture, "tablet", "standing tablet or stele"),
    glyph('L', Class::Furniture, "lever", "works a portcullis or a trap reset"),
    glyph('H', Class::Furniture, "throne", "seat of the honoured dead"),
    glyph('t', Class::Furniture, "table", "table, bench or slab that things lie on"),
    glyph('*', Class::Furniture, "brazier", "fire bowl that can be lit"),
    glyph('d', Class::Furniture, "dressing socket", "furnished from the district's dressing list"),
];

pub fn lookup(ch: char) -> Option<&'static Glyph> {
    LEGEND.iter().find(|g| g.ch == ch)
}

/// Glyphs that are a way in or out when they sit on the stamp's edge.
pub const EXIT_GLYPHS: &[char] = &['e', 'E', '+', '\'', 'X', '?', 'G', '%'];

/// A stamp's rows as a rectangle of characters.
#[derive(Debug, Clone)]
pub struct Grid {
    pub w: i32,
    pub h: i32,
    cells: Vec<char>,
}

pub const DIR4: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// A way in or out: one or more exit glyphs side by side on the same edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exit {
    pub tiles: Vec<(i32, i32)>,
    /// Unit step that leaves the stamp.
    pub facing: (i32, i32),
    pub glyph: char,
}

impl Grid {
    pub fn from_rows(rows: &[String]) -> Grid {
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32;
        let h = rows.len() as i32;
        let mut cells = Vec::with_capacity((w * h) as usize);
        for row in rows {
            let mut n = 0;
            for ch in row.chars() {
                cells.push(ch);
                n += 1;
            }
            for _ in n..w {
                cells.push(' ');
            }
        }
        Grid { w, h, cells }
    }

    pub fn at(&self, x: i32, y: i32) -> char {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            ' '
        } else {
            self.cells[(y * self.w + x) as usize]
        }
    }

    pub fn class(&self, x: i32, y: i32) -> Class {
        lookup(self.at(x, y)).map(|g| g.class).unwrap_or(Class::Solid)
    }

    pub fn positions(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        (0..self.h).flat_map(move |y| (0..self.w).map(move |x| (x, y)))
    }

    pub fn count(&self, ch: char) -> usize {
        self.cells.iter().filter(|&&c| c == ch).count()
    }

    pub fn find(&self, ch: char) -> Vec<(i32, i32)> {
        self.positions().filter(|&(x, y)| self.at(x, y) == ch).collect()
    }

    /// Tiles a looter can stand on once every obstacle is dealt with.
    pub fn open_area(&self) -> usize {
        self.positions()
            .filter(|&(x, y)| matches!(self.class(x, y), Class::Open | Class::Obstacle))
            .count()
    }

    /// The direction in which this tile leaves the stamp, if it is on the
    /// edge with open ground straight behind it.
    pub fn exit_facing(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        if !EXIT_GLYPHS.contains(&self.at(x, y)) {
            return None;
        }
        let out: Vec<(i32, i32)> = DIR4
            .iter()
            .copied()
            .filter(|&(dx, dy)| self.class(x + dx, y + dy) == Class::Outside)
            .collect();
        match out.as_slice() {
            [(dx, dy)] => Some((*dx, *dy)),
            _ => None,
        }
    }

    /// Exits, with neighbours on the same edge merged into one opening.
    pub fn exits(&self) -> Vec<Exit> {
        let mut seen = vec![false; self.cells.len()];
        let mut exits = Vec::new();
        for (x, y) in self.positions() {
            let i = (y * self.w + x) as usize;
            if seen[i] {
                continue;
            }
            let Some(facing) = self.exit_facing(x, y) else {
                continue;
            };
            let glyph = self.at(x, y);
            // Walk along the edge, at right angles to the facing.
            let (sx, sy) = (facing.1.abs(), facing.0.abs());
            let mut tiles = Vec::new();
            let (mut cx, mut cy) = (x, y);
            while self.exit_facing(cx, cy) == Some(facing) && self.at(cx, cy) == glyph {
                seen[(cy * self.w + cx) as usize] = true;
                tiles.push((cx, cy));
                cx += sx;
                cy += sy;
            }
            exits.push(Exit {
                tiles,
                facing,
                glyph,
            });
        }
        exits
    }

    /// Every tile reachable from `start` in four directions over tiles that
    /// `pass` accepts. `start` itself is always included.
    pub fn flood(&self, start: &[(i32, i32)], pass: impl Fn(char, Class) -> bool) -> Vec<bool> {
        let mut seen = vec![false; self.cells.len()];
        let mut queue = VecDeque::new();
        for &(x, y) in start {
            seen[(y * self.w + x) as usize] = true;
            queue.push_back((x, y));
        }
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in DIR4 {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= self.w || ny >= self.h {
                    continue;
                }
                let i = (ny * self.w + nx) as usize;
                if seen[i] {
                    continue;
                }
                if pass(self.at(nx, ny), self.class(nx, ny)) {
                    seen[i] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
        seen
    }

    pub fn reached(&self, seen: &[bool], x: i32, y: i32) -> bool {
        seen[(y * self.w + x) as usize]
    }

    /// The grid turned a quarter turn clockwise `turns` times, and mirrored
    /// left to right first if asked.
    pub fn transformed(&self, turns: u8, mirror: bool) -> Grid {
        let mut g = self.clone();
        if mirror {
            let mut cells = Vec::with_capacity(g.cells.len());
            for y in 0..g.h {
                for x in (0..g.w).rev() {
                    cells.push(g.at(x, y));
                }
            }
            g.cells = cells;
        }
        for _ in 0..turns % 4 {
            let (w, h) = (g.h, g.w);
            let mut cells = Vec::with_capacity(g.cells.len());
            for y in 0..h {
                for x in 0..w {
                    cells.push(g.at(y, g.h - 1 - x));
                }
            }
            g = Grid { w, h, cells };
        }
        g
    }

    pub fn rows(&self) -> Vec<String> {
        (0..self.h)
            .map(|y| (0..self.w).map(|x| self.at(x, y)).collect())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> Grid {
        Grid::from_rows(&rows.iter().map(|r| r.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn legend_has_no_duplicate_glyphs() {
        for (i, a) in LEGEND.iter().enumerate() {
            for b in &LEGEND[i + 1..] {
                assert_ne!(a.ch, b.ch, "{} and {} share a glyph", a.name, b.name);
            }
        }
    }

    #[test]
    fn short_rows_are_padded() {
        let g = grid(&["####", "#.#", "####"]);
        assert_eq!((g.w, g.h), (4, 3));
        assert_eq!(g.at(3, 1), ' ');
    }

    #[test]
    fn neighbouring_exits_merge_into_one_opening() {
        let g = grid(&["#ee#", "#..#", "#..e", "####"]);
        let exits = g.exits();
        assert_eq!(exits.len(), 2);
        assert_eq!(exits[0].tiles, vec![(1, 0), (2, 0)]);
        assert_eq!(exits[0].facing, (0, -1));
        assert_eq!(exits[1].facing, (1, 0));
    }

    #[test]
    fn a_door_inside_the_stamp_is_not_an_exit() {
        let g = grid(&["#####", "#.+.e", "#####"]);
        assert_eq!(g.exits().len(), 1);
    }

    #[test]
    fn four_quarter_turns_come_back_to_the_start() {
        let g = grid(&["###", "#.e", "#S#", "###"]);
        assert_eq!(g.transformed(4, false).rows(), g.rows());
        assert_eq!(g.transformed(0, true).transformed(0, true).rows(), g.rows());
        let turned = g.transformed(1, false);
        assert_eq!((turned.w, turned.h), (4, 3));
        assert_eq!(turned.exits()[0].facing, (0, 1));
    }
}
