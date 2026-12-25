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
    /// Farmland under the plough.
    Plough,
}

impl Cover {
    pub const ALL: [Cover; 7] = [
        Cover::Heather,
        Cover::Bracken,
        Cover::Sedge,
        Cover::Scree,
        Cover::HighTurf,
        Cover::Peat,
        Cover::Plough,
    ];

    /// A grass tile with this growing on it.
    pub fn over(self, variant: u8) -> Tile {
        Tile::Grass {
            variant: variant % 32 + 32 * (self as u8 + 1),
        }
    }
}

/// What stands rooted in the ground of the open country. It is kept in
/// the variant of a [`Tile::Tree`], eight looks to a kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Growth {
    Oak,
    Pine,
    /// A blackthorn bush.
    Thorn,
    Dead,
    Hedge,
    Birch,
    /// An old pine, bare to the crown.
    Fir,
    Willow,
    Rowan,
    /// A young spruce, no taller than a man.
    Young,
    /// A trunk that has lain where it fell.
    Log,
    Boulder,
    Stump,
}

impl Growth {
    pub const ALL: [Growth; 13] = [
        Growth::Oak,
        Growth::Pine,
        Growth::Thorn,
        Growth::Dead,
        Growth::Hedge,
        Growth::Birch,
        Growth::Fir,
        Growth::Willow,
        Growth::Rowan,
        Growth::Young,
        Growth::Log,
        Growth::Boulder,
        Growth::Stump,
    ];

    /// The tile of one of these, its look picked by a number.
    pub fn tile(self, look: u32) -> Tile {
        Tile::Tree {
            variant: self as u8 * 8 + (look % 8) as u8,
        }
    }

    /// Whether the wind is heard in it.
    pub(crate) fn is_tree(self) -> bool {
        matches!(
            self,
            Growth::Oak
                | Growth::Pine
                | Growth::Birch
                | Growth::Fir
                | Growth::Willow
                | Growth::Rowan
        )
    }

    /// Whether nothing is seen past it.
    fn hides(self) -> bool {
        matches!(
            self,
            Growth::Oak | Growth::Pine | Growth::Hedge | Growth::Birch | Growth::Willow
        )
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
    /// A tree, a bush or a length of hedge in the open country, by its
    /// [`Growth`].
    Tree {
        variant: u8,
    },
    /// Bare rock standing out of a hillside. Nobody climbs it.
    Crag {
        variant: u8,
    },
    /// Split logs laid side by side over the mire, or over the `water` of
    /// the marsh.
    Boards {
        water: bool,
    },
    /// Nothing underfoot: the floor of some level below shows at the
    /// bottom of it (`drop.rs`).
    Chasm,
    /// A way over a chasm, one tile wide, of stone or of planks.
    Span {
        plank: bool,
    },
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

    /// What stands on a tile of the open country.
    pub fn growth(self) -> Option<Growth> {
        match self {
            Tile::Tree { variant } => Growth::ALL.get(variant as usize / 8).copied(),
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
            | Tile::Boards { .. }
            | Tile::Span { .. }
            | Tile::Water { deep: false } => true,
            Tile::Mound(piece) => piece == MOUND_ENTRANCE,
            Tile::Void
            | Tile::Wall(_)
            | Tile::Pillar
            | Tile::Bog { .. }
            | Tile::Tree { .. }
            | Tile::Crag { .. }
            | Tile::Chasm
            | Tile::Water { deep: true } => false,
        }
    }

    /// Whether the tile itself stops sight.
    pub fn is_opaque(self) -> bool {
        match self.growth() {
            Some(growth) => growth.hides(),
            None => {
                !self.is_walkable()
                    && !matches!(self, Tile::Bog { .. } | Tile::Water { .. } | Tile::Chasm)
            }
        }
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
            Tile::Void | Tile::Chasm => 0,
            Tile::Grass { .. }
            | Tile::Path
            | Tile::Bog { .. }
            | Tile::Tree { .. }
            | Tile::Boards { .. }
            | Tile::Crag { .. } => 1,
            Tile::EarthFloor | Tile::Water { .. } | Tile::Span { .. } => 10,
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
