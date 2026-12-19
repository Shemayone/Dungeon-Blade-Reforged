//! Field of view by symmetric shadowcasting.
//!
//! If a floor cell A can see floor cell B, then B can see A, which keeps
//! sight fair between the looter and whatever is looking back. Walls are
//! shown when any part of them faces a visible floor cell. Slopes are kept
//! as exact integer fractions, so the result does not depend on rounding.

/// A slope as a fraction `num / den`, `den > 0`.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Slope {
    num: i64,
    den: i64,
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Row {
    depth: i64,
    start: Slope,
    end: Slope,
}

impl Row {
    /// First column in the row: `depth * start`, halves rounded up.
    fn min_col(&self) -> i64 {
        (2 * self.depth * self.start.num + self.start.den).div_euclid(2 * self.start.den)
    }

    /// Last column in the row: `depth * end`, halves rounded down.
    fn max_col(&self) -> i64 {
        -(-(2 * self.depth * self.end.num - self.end.den)).div_euclid(2 * self.end.den)
    }

    /// True if the centre of `col` lies inside the row's slopes.
    fn is_symmetric(&self, col: i64) -> bool {
        col * self.start.den >= self.depth * self.start.num
            && col * self.end.den <= self.depth * self.end.num
    }

    fn next(&self) -> Row {
        Row {
            depth: self.depth + 1,
            ..*self
        }
    }
}

/// Slope of the line from the origin to the near-left corner of a cell.
fn edge_slope(depth: i64, col: i64) -> Slope {
    Slope {
        num: 2 * col - 1,
        den: 2 * depth,
    }
}

/// True if a cell at this offset is within a round radius.
pub fn in_radius(dx: i32, dy: i32, radius: i32) -> bool {
    dx * dx + dy * dy <= radius * radius + radius
}

/// Calls `mark` for every cell visible from `origin` within `radius`,
/// the origin included. `opaque` says whether a cell blocks sight; opaque
/// cells are themselves marked when seen, so walls show.
pub fn field_of_view(
    origin: (i32, i32),
    radius: i32,
    opaque: impl Fn(i32, i32) -> bool,
    mut mark: impl FnMut(i32, i32),
) {
    mark(origin.0, origin.1);
    for quadrant in 0..4 {
        let cell = |depth: i64, col: i64| -> (i32, i32) {
            let (d, c) = (depth as i32, col as i32);
            match quadrant {
                0 => (origin.0 + c, origin.1 - d),
                1 => (origin.0 + c, origin.1 + d),
                2 => (origin.0 + d, origin.1 + c),
                _ => (origin.0 - d, origin.1 + c),
            }
        };
        let mut stack = vec![Row {
            depth: 1,
            start: Slope { num: -1, den: 1 },
            end: Slope { num: 1, den: 1 },
        }];
        while let Some(mut row) = stack.pop() {
            if row.depth > radius as i64 {
                continue;
            }
            let mut prev_wall: Option<bool> = None;
            for col in row.min_col()..=row.max_col() {
                let (x, y) = cell(row.depth, col);
                let wall = opaque(x, y);
                if (wall || row.is_symmetric(col)) && in_radius(x - origin.0, y - origin.1, radius)
                {
                    mark(x, y);
                }
                if prev_wall == Some(true) && !wall {
                    row.start = edge_slope(row.depth, col);
                }
                if prev_wall == Some(false) && wall {
                    let mut next = row.next();
                    next.end = edge_slope(row.depth, col);
                    stack.push(next);
                }
                prev_wall = Some(wall);
            }
            if prev_wall == Some(false) {
                stack.push(row.next());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::HashSet;

    fn see(map: &[&str], from: (i32, i32), radius: i32) -> HashSet<(i32, i32)> {
        let opaque = |x: i32, y: i32| {
            map.get(y as usize)
                .and_then(|row| row.as_bytes().get(x as usize))
                .is_none_or(|c| *c == b'#')
        };
        let mut out = HashSet::new();
        field_of_view(from, radius, opaque, |x, y| {
            out.insert((x, y));
        });
        out
    }

    #[test]
    fn open_ground_is_a_disc() {
        let map = vec!["....................."; 21];
        let seen = see(&map, (10, 10), 5);
        for y in 0..21 {
            for x in 0..21 {
                assert_eq!(
                    seen.contains(&(x, y)),
                    in_radius(x - 10, y - 10, 5),
                    "at {x},{y}"
                );
            }
        }
    }

    #[test]
    fn walls_are_seen_but_hide_what_is_behind() {
        let map = [
            "#########",
            "#...#...#",
            "#...#...#",
            "#...#...#",
            "#########",
        ];
        let seen = see(&map, (2, 2), 10);
        // The whole room and its walls.
        for y in 0..5 {
            for x in 0..5 {
                assert!(seen.contains(&(x, y)), "room cell {x},{y}");
            }
        }
        // Nothing of the room next door.
        for y in 0..5 {
            for x in 5..9 {
                assert!(!seen.contains(&(x, y)), "hidden cell {x},{y}");
            }
        }
    }

    #[test]
    fn a_doorway_shows_a_slice_of_the_next_room() {
        let closed = [
            "#########",
            "#...#...#",
            "#...#...#",
            "#...#...#",
            "#########",
        ];
        let open = [
            "#########",
            "#...#...#",
            "#.......#",
            "#...#...#",
            "#########",
        ];
        assert!(!see(&closed, (1, 2), 10).contains(&(6, 2)));
        let seen = see(&open, (1, 2), 10);
        assert!(seen.contains(&(6, 2)), "straight through the door");
        assert!(seen.contains(&(7, 2)));
        assert!(!seen.contains(&(5, 1)), "the corner behind the jamb");
        // Standing in the doorway shows the whole far room.
        let seen = see(&open, (4, 2), 10);
        for y in 1..4 {
            for x in 5..8 {
                assert!(seen.contains(&(x, y)));
            }
        }
    }

    #[test]
    fn a_pillar_casts_a_shadow() {
        let map = [
            ".........",
            ".........",
            "....#....",
            ".........",
            ".........",
            ".........",
        ];
        let seen = see(&map, (4, 0), 10);
        assert!(seen.contains(&(4, 2)), "the pillar itself");
        assert!(!seen.contains(&(4, 3)));
        assert!(!seen.contains(&(4, 5)));
        assert!(seen.contains(&(1, 5)));
        assert!(seen.contains(&(7, 5)));
    }

    #[test]
    fn sight_between_floor_cells_is_symmetric() {
        let mut rng = Rng::new(99);
        for _ in 0..30 {
            // A random cave: one cell in four is rock.
            let rows: Vec<String> = (0..24)
                .map(|_| {
                    (0..24)
                        .map(|_| if rng.percent(25) { '#' } else { '.' })
                        .collect()
                })
                .collect();
            let map: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
            let floor = |x: i32, y: i32| map[y as usize].as_bytes()[x as usize] == b'.';
            for _ in 0..12 {
                let a = (rng.range(0, 23), rng.range(0, 23));
                if !floor(a.0, a.1) {
                    continue;
                }
                for b in see(&map, a, 9) {
                    if b.0 < 0 || b.1 < 0 || b.0 > 23 || b.1 > 23 || !floor(b.0, b.1) {
                        continue;
                    }
                    assert!(
                        see(&map, b, 9).contains(&a),
                        "{a:?} sees {b:?} but not the other way round"
                    );
                }
            }
        }
    }
}
