//! Ground tiles. The original used plain integers (1 = grass, 10..=24 wall
//! tileset, 25+ barrow mound tileset); here they are a typed enum, and
//! [`Tile::legacy_id`] maps back to the old numbers so art can be laid out in
//! the same atlas order.

/// Piece of an underground tomb wall outline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum WallPiece {
    /// Top or bottom edge; the variant (0..=2) picks one of three looks.
    Horizontal(u8),
    /// Left edge and the top-left corner.
    Left,
    /// Right edge and the top-right corner.
    Right,
    BottomLeft,
    BottomRight,
}

/// What grows on the moor. It is kept in the variant of a grass tile, 32
/// to a kind, so that every grass tile is still grass to the rules and to
/// the saves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cover {
    Heather,
    Bracken,
    /// Rank wet grass by water and mire.
    Sedge,
    /// Broken stone through thin turf.
    Scree,
    /// The short, wind-cut turf of the high ground.
    HighTurf,
    /// Bare black earth.
    Peat,
}

impl Cover {
    pub const ALL: [Cover; 6] = [
        Cover::Heather,
        Cover::Bracken,
        Cover::Sedge,
        Cover::Scree,
        Cover::HighTurf,
        Cover::Peat,
    ];

    /// A grass tile with this growing on it.
    pub fn over(self, variant: u8) -> Tile {
        Tile::Grass {
            variant: variant % 32 + 32 * (self as u8 + 1),
        }
    }
}

/// Index of the walkable entrance piece inside the barrow mound tileset.
pub const MOUND_ENTRANCE: u8 = 32;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum Tile {
    /// Nothing (solid rock underground).
    #[default]
    Void,
    /// Surface grass. `variant` only affects looks.
    Grass {
        variant: u8,
    },
    /// Trodden earth: the paths of the camp.
    Path,
    /// Underground floor, four looks.
    StoneFloor {
        variant: u8,
    },
    /// Bare earth underground: unpaved graves and caves.
    EarthFloor,
    /// A column left standing in a room. Nothing passes and nothing is
    /// seen past it.
    Pillar,
    /// Standing water and sucking mud at the edge of the field. Nobody
    /// walks it; anyone can see across it.
    Bog {
        variant: u8,
    },
    /// Standing water under the earth. The shallows are waded; the deep
    /// is not crossed.
    Water {
        deep: bool,
    },
    Wall(WallPiece),
    /// Stairs leading one level down.
    StairsDown,
    /// Stairs leading one level up.
    StairsUp,
    /// A door frame. Whether it can be walked through depends on the door
    /// structure standing in it.
    Doorway,
    /// Piece of the above-ground barrow mound, index into its 6x6 tileset.
    /// Piece [`MOUND_ENTRANCE`] is the way down.
    Mound(u8),
}

impl Tile {
    /// What grows on a grass tile, where it is more than grass.
    pub fn cover(self) -> Option<Cover> {
        match self {
            Tile::Grass { variant } => (variant / 32)
                .checked_sub(1)
                .and_then(|k| Cover::ALL.get(k as usize).copied()),
            _ => None,
        }
    }

    /// Whether an actor may stand on this tile, ignoring structures.
    pub fn is_walkable(self) -> bool {
        match self {
            Tile::Grass { .. }
            | Tile::Path
            | Tile::StoneFloor { .. }
            | Tile::EarthFloor
            | Tile::StairsDown
            | Tile::StairsUp
            | Tile::Doorway
            | Tile::Water { deep: false } => true,
            Tile::Mound(piece) => piece == MOUND_ENTRANCE,
            Tile::Void
            | Tile::Wall(_)
            | Tile::Pillar
            | Tile::Bog { .. }
            | Tile::Water { deep: true } => false,
        }
    }

    /// Whether the tile itself stops sight.
    pub fn is_opaque(self) -> bool {
        !self.is_walkable() && !matches!(self, Tile::Bog { .. } | Tile::Water { .. })
    }

    /// Level change caused by stepping onto this tile: `+1` goes down,
    /// `-1` goes up.
    pub fn level_change(self) -> Option<i32> {
        match self {
            Tile::StairsDown => Some(1),
            Tile::Mound(MOUND_ENTRANCE) => Some(1),
            Tile::StairsUp => Some(-1),
            _ => None,
        }
    }

    /// The tile number the GameMaker project used for this tile.
    pub fn legacy_id(self) -> u32 {
        match self {
            Tile::Void => 0,
            Tile::Grass { .. } | Tile::Path | Tile::Bog { .. } => 1,
            Tile::EarthFloor | Tile::Water { .. } => 10,
            Tile::Pillar => 14,
            Tile::StoneFloor { variant } => 10 + variant as u32,
            Tile::Wall(WallPiece::Horizontal(v)) => 14 + v as u32,
            Tile::Wall(WallPiece::Left) => 17,
            Tile::Wall(WallPiece::Right) => 18,
            Tile::Wall(WallPiece::BottomLeft) => 19,
            Tile::Wall(WallPiece::BottomRight) => 20,
            Tile::StairsDown => 21,
            Tile::StairsUp => 22,
            Tile::Doorway => 23,
            Tile::Mound(piece) => 25 + piece as u32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walkability_matches_original() {
        // Original stepable ids: 1, 10..=13, 21, 22, 23, 57.
        assert!(Tile::Grass { variant: 0 }.is_walkable());
        assert!(Tile::StoneFloor { variant: 3 }.is_walkable());
        assert!(Tile::StairsDown.is_walkable());
        assert!(Tile::StairsUp.is_walkable());
        assert!(Tile::Doorway.is_walkable());
        assert!(Tile::Mound(MOUND_ENTRANCE).is_walkable());
        assert_eq!(Tile::Mound(MOUND_ENTRANCE).legacy_id(), 57);
        assert!(!Tile::Mound(8).is_walkable());
        assert!(!Tile::Wall(WallPiece::Left).is_walkable());
        assert!(!Tile::Void.is_walkable());
    }
}
