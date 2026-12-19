//! Grid positions and the 8 numpad directions used for movement.

/// A cell on a given dungeon level. Level 0 is the surface, 1 is underground.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub struct GridPos {
    pub level: usize,
    pub x: i32,
    pub y: i32,
}

impl GridPos {
    pub const fn new(level: usize, x: i32, y: i32) -> Self {
        Self { level, x, y }
    }

    pub fn offset(self, dx: i32, dy: i32) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
            ..self
        }
    }

    /// Distance as the original computed it: `floor(euclidean)`. Diagonal
    /// neighbours therefore count as distance 1, same as orthogonal ones.
    pub fn distance(self, other: GridPos) -> u32 {
        let dx = (self.x - other.x) as f64;
        let dy = (self.y - other.y) as f64;
        (dx * dx + dy * dy).sqrt().floor() as u32
    }

    /// True if `other` is on the same level and within reach (distance <= 1).
    pub fn is_adjacent(self, other: GridPos) -> bool {
        self.level == other.level && self.distance(other) <= 1
    }
}

/// Movement directions laid out like the numeric keypad:
///
/// ```text
/// 7 8 9
/// 4 . 6
/// 1 2 3
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Dir8 {
    SW = 1,
    S = 2,
    SE = 3,
    W = 4,
    E = 6,
    NW = 7,
    N = 8,
    NE = 9,
}

impl Dir8 {
    pub const ALL: [Dir8; 8] = [
        Self::N,
        Self::E,
        Self::S,
        Self::W,
        Self::NE,
        Self::SE,
        Self::SW,
        Self::NW,
    ];

    pub fn from_numpad(n: u8) -> Option<Self> {
        Some(match n {
            1 => Self::SW,
            2 => Self::S,
            3 => Self::SE,
            4 => Self::W,
            6 => Self::E,
            7 => Self::NW,
            8 => Self::N,
            9 => Self::NE,
            _ => return None,
        })
    }

    pub fn delta(self) -> (i32, i32) {
        let n = self as i32;
        let dy = if n < 4 {
            1
        } else if n > 6 {
            -1
        } else {
            0
        };
        let dx = match n % 3 {
            0 => 1,
            1 => -1,
            _ => 0,
        };
        (dx, dy)
    }

    /// Horizontal facing after a move: `Some(true)` for right, `Some(false)`
    /// for left, `None` when moving straight up or down.
    pub fn faces_right(self) -> Option<bool> {
        match self.delta().0 {
            1 => Some(true),
            -1 => Some(false),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numpad_deltas() {
        assert_eq!(Dir8::NW.delta(), (-1, -1));
        assert_eq!(Dir8::N.delta(), (0, -1));
        assert_eq!(Dir8::NE.delta(), (1, -1));
        assert_eq!(Dir8::W.delta(), (-1, 0));
        assert_eq!(Dir8::E.delta(), (1, 0));
        assert_eq!(Dir8::SW.delta(), (-1, 1));
        assert_eq!(Dir8::S.delta(), (0, 1));
        assert_eq!(Dir8::SE.delta(), (1, 1));
        assert_eq!(Dir8::from_numpad(5), None);
    }

    #[test]
    fn diagonal_is_adjacent() {
        let a = GridPos::new(0, 5, 5);
        assert!(a.is_adjacent(a.offset(1, 1)));
        assert!(!a.is_adjacent(a.offset(2, 0)));
        assert!(!a.is_adjacent(GridPos::new(1, 5, 5)));
    }
}
