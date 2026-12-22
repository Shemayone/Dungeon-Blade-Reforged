//! The heavy furniture of the dead (sarcophagi, chests, altars, statues,
//! thrones) is stood beside, not on (playtest finding 12). Where a piece
//! is the only way through to floor beyond it, as in a one-wide passage,
//! the looter and the dead squeeze past it: those pieces are worked out
//! once per world from the walls and the furniture alone, and not saved.

use std::collections::{HashSet, VecDeque};
use std::sync::OnceLock;

use crate::entity::StructureKind;
use crate::map::Level;
use crate::world::World;
use crate::GridPos;

/// Whether a kind of structure is heavy furniture that stands in the way.
pub fn is_furniture(kind: StructureKind) -> bool {
    matches!(
        kind,
        StructureKind::Sarcophagus
            | StructureKind::Chest
            | StructureKind::Altar
            | StructureKind::Statue
            | StructureKind::Throne
            | StructureKind::Bridal(crate::vergevil::Bed::His | crate::vergevil::Bed::Hers)
    )
}

/// Something worked out from the world when first asked for and not
/// saved: equal to any other, and cloned empty (it follows from the
/// world it sits in).
pub struct Derived<T>(OnceLock<T>);

impl<T> Default for Derived<T> {
    fn default() -> Self {
        Self(OnceLock::new())
    }
}

impl<T> Clone for Derived<T> {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl<T> PartialEq for Derived<T> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<T> std::fmt::Debug for Derived<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Derived")
    }
}

impl<T> Derived<T> {
    /// Forgets what was worked out, after the ground has changed.
    pub(crate) fn forget(&mut self) {
        self.0 = OnceLock::new();
    }

    pub(crate) fn get_or_init(&self, make: impl FnOnce() -> T) -> &T {
        self.0.get_or_init(make)
    }
}

/// The furniture that may be squeezed past, by level.
pub type Squeeze = Derived<Vec<HashSet<(i32, i32)>>>;

impl World {
    /// Whether the furniture on this cell may be squeezed past.
    pub(crate) fn squeezed(&self, pos: GridPos) -> bool {
        let all = self.squeeze.get_or_init(|| {
            (0..self.levels.len())
                .map(|level| squeeze_level(self, level))
                .collect()
        });
        all.get(pos.level)
            .is_some_and(|set| set.contains(&(pos.x, pos.y)))
    }
}

/// How high the ground of the surface stands inside a mound's ring of
/// stone, from 0 at the ring to 1 at the crown, for drawing the mound as
/// a hill (playtest finding 23); 0 outside every mound.
impl World {
    pub fn hill_height(&self, pos: GridPos) -> f32 {
        if pos.level != 0 {
            return 0.0;
        }
        let l = &self.levels[0];
        if pos.x < 0 || pos.y < 0 || pos.x >= l.width || pos.y >= l.height {
            return 0.0;
        }
        let h = self.hills.get_or_init(|| hills(l));
        h[(pos.y * l.width + pos.x) as usize]
    }
}

fn hills(l: &Level) -> Vec<f32> {
    use crate::tile::Tile;
    let (w, h) = (l.width, l.height);
    let mound = |x: i32, y: i32| matches!(l.tile(x, y), Tile::Mound(_));
    let mut out = vec![0.0f32; (w * h) as usize];
    let mut seen = vec![false; (w * h) as usize];
    for start in 0..(w * h) as usize {
        let (sx, sy) = ((start as i32) % w, (start as i32) / w);
        if seen[start] || !mound(sx, sy) {
            continue;
        }
        // One mound: its pieces joined side to side.
        let mut cells = vec![(sx, sy)];
        seen[start] = true;
        let mut i = 0;
        while i < cells.len() {
            let (x, y) = cells[i];
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h || !mound(nx, ny) {
                    continue;
                }
                let j = (ny * w + nx) as usize;
                if !seen[j] {
                    seen[j] = true;
                    cells.push((nx, ny));
                }
            }
            i += 1;
        }
        // The ring of stone is the pieces beside the open ground.
        let foot: Vec<(i32, i32)> = cells
            .iter()
            .copied()
            .filter(|&(x, y)| {
                [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    nx < 0 || ny < 0 || nx >= w || ny >= h || !mound(nx, ny)
                })
            })
            .collect();
        // The turf inside rises from the ring, measured straight across
        // so the hill comes out round, and swells like a dome.
        let reach: Vec<f32> = cells
            .iter()
            .map(|&(x, y)| {
                foot.iter()
                    .map(|&(fx, fy)| (((x - fx).pow(2) + (y - fy).pow(2)) as f32).sqrt())
                    .fold(f32::MAX, f32::min)
            })
            .collect();
        let top = reach.iter().copied().fold(0.0f32, f32::max);
        if top < 1.0 {
            continue;
        }
        for (&(x, y), r) in cells.iter().zip(reach) {
            let rise = r / top;
            out[(y * w + x) as usize] = 1.0 - (1.0 - rise) * (1.0 - rise);
        }
    }
    out
}

/// The pieces of one level that must be squeezed past for every floor
/// joined by its walls to stay joined.
fn squeeze_level(world: &World, level: usize) -> HashSet<(i32, i32)> {
    let l = &world.levels[level];
    let mut furniture: HashSet<(i32, i32)> = world
        .structures
        .iter()
        .filter(|s| s.pos.level == level && !s.gone && is_furniture(s.kind))
        .map(|s| (s.pos.x, s.pos.y))
        .collect();
    let mut squeeze = HashSet::new();
    if furniture.is_empty() {
        return squeeze;
    }
    // Floor joined by its walls alone.
    let whole = components(l, |_| true);
    loop {
        let parts = components(l, |p| !furniture.contains(&p));
        // The largest part of each whole: the rest are cut off from it.
        let mut largest: Vec<(u32, u32)> = vec![(0, u32::MAX); whole.count as usize];
        for (n, size) in parts.sizes.iter().enumerate() {
            let Some(w) = parts.first[n].map(|i| whole.of[i]) else {
                continue;
            };
            if w == u32::MAX {
                continue;
            }
            if *size > largest[w as usize].0 {
                largest[w as usize] = (*size, n as u32);
            }
        }
        let cut = |i: usize| {
            let p = parts.of[i];
            p != u32::MAX && {
                let w = whole.of[i];
                largest[w as usize].1 != p
            }
        };
        // Every piece beside a cut-off part opens.
        let mut opened = Vec::new();
        for &(x, y) in &furniture {
            let beside_cut = NEIGHBOURS.iter().any(|(dx, dy)| {
                let (nx, ny) = (x + dx, y + dy);
                nx >= 0
                    && ny >= 0
                    && nx < l.width
                    && ny < l.height
                    && cut((ny * l.width + nx) as usize)
            });
            if beside_cut {
                opened.push((x, y));
            }
        }
        if opened.is_empty() {
            return squeeze;
        }
        for p in opened {
            furniture.remove(&p);
            squeeze.insert(p);
        }
    }
}

const NEIGHBOURS: [(i32, i32); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];

/// Joined parts of a level's floor (walkable or deep water) among the
/// cells `open` lets through.
struct Parts {
    /// The part of each cell, or `u32::MAX` for none.
    of: Vec<u32>,
    sizes: Vec<u32>,
    /// A cell of each part.
    first: Vec<Option<usize>>,
    count: u32,
}

fn components(l: &Level, open: impl Fn((i32, i32)) -> bool) -> Parts {
    let (w, h) = (l.width, l.height);
    let floor = |x: i32, y: i32| {
        let t = l.tile(x, y);
        t.is_walkable() || t == crate::tile::Tile::Water { deep: true }
    };
    let mut of = vec![u32::MAX; (w * h) as usize];
    let (mut sizes, mut first) = (Vec::new(), Vec::new());
    let mut queue = VecDeque::new();
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if of[i] != u32::MAX || !floor(x, y) || !open((x, y)) {
                continue;
            }
            let n = sizes.len() as u32;
            of[i] = n;
            let mut size = 0;
            queue.push_back((x, y));
            while let Some((cx, cy)) = queue.pop_front() {
                size += 1;
                for (dx, dy) in NEIGHBOURS {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h {
                        continue;
                    }
                    let j = (ny * w + nx) as usize;
                    if of[j] == u32::MAX && floor(nx, ny) && open((nx, ny)) {
                        of[j] = n;
                        queue.push_back((nx, ny));
                    }
                }
            }
            sizes.push(size);
            first.push(Some(i));
        }
    }
    let count = sizes.len() as u32;
    Parts {
        of,
        sizes,
        first,
        count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background::Background;

    #[test]
    fn furniture_is_stood_beside_but_squeezed_past_in_a_narrow_way() {
        let rows: &[&str] = &[
            "#########",
            "#@......#",
            "#.......#",
            "####.####",
            "#.......#",
            "#########",
        ];
        let mut w = World::from_rows(rows, Background::Thief, 3);
        // In the open room a chest stands in the way; in the one-wide
        // gap between the rooms a sarcophagus is the only way through.
        let chest = w.spawn_structure(StructureKind::Chest, GridPos::new(1, 3, 1));
        let gap = w.spawn_structure(StructureKind::Sarcophagus, GridPos::new(1, 4, 3));
        assert!(!w.is_passable(w.structure(chest).pos));
        assert!(w.is_passable(w.structure(gap).pos));
    }

    #[test]
    fn generated_fields_leave_no_floor_cut_off_by_furniture() {
        let w = crate::field::generate(1005, &crate::field::FieldParams::default());
        for level in [crate::field::CRYPTS, crate::maze::MAZE] {
            let l = &w.levels[level];
            let whole = components(l, |_| true);
            let parts = components(l, |(x, y)| {
                w.is_passable(GridPos::new(level, x, y)) || {
                    // Other ways (doors, rubble) are dealt with by tools, not
                    // counted here.
                    !w.structures.iter().any(|s| {
                        s.pos == GridPos::new(level, x, y) && !s.gone && is_furniture(s.kind)
                    })
                }
            });
            assert_eq!(whole.count, parts.count, "level {level}");
        }
    }
}
#[cfg(test)]
mod hill_tests {
    use super::*;

    /// Every mound rises from its foot to a crown: heights stay within
    /// 0..=1, the open ground is flat, and each mound has a top.
    #[test]
    fn mounds_stand_as_hills() {
        let w = crate::field::generate(1001, &crate::field::FieldParams::default());
        let l = &w.levels[0];
        for y in 0..l.height {
            for x in 0..l.width {
                let h = w.hill_height(GridPos::new(0, x, y));
                assert!((0.0..=1.0).contains(&h), "height {h} at {x},{y}");
                if !matches!(l.tile(x, y), crate::tile::Tile::Mound(_)) {
                    assert_eq!(h, 0.0, "flat ground at {x},{y}");
                }
            }
        }
        for (m, _) in w.mounds() {
            let top = (m.y - 12..=m.y + 2)
                .flat_map(|y| (m.x - 12..=m.x + 12).map(move |x| (x, y)))
                .map(|(x, y)| w.hill_height(GridPos::new(0, x, y)))
                .fold(0.0f32, f32::max);
            assert!(top > 0.99, "mound at {},{} has no crown ({top})", m.x, m.y);
        }
        assert_eq!(w.hill_height(GridPos::new(1, 5, 5)), 0.0);
    }
}
