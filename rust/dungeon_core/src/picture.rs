//! Chambers that are drawn whole, from one picture, rather than tile by
//! tile: the octagonal graves and the long halls of the old builders.
//!
//! The rules know such a chamber as walls and floor like any other. What
//! is kept here is only where each was cut and which picture belongs to
//! it, so that the front end can lay the picture over the tiles.

use serde::{Deserialize, Serialize};

use crate::geom::GridPos;
use crate::world::World;

/// Which picture a chamber is drawn from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChamberArt {
    /// The eight-sided grave, closed but for the nubs of its passage.
    Octagon,
    /// The eight-sided grave with a passage through it, top to bottom.
    OctagonPassage,
    /// The long hall with its carved back wall.
    Hall,
    /// The eight-sided grave with its floor slabs gone: walls and
    /// passage only, laid over whatever floor the field has there.
    OctagonOpen,
    /// The long hall drawn without a floor, laid over the paving of the
    /// district it was cut in.
    HallOpen,
}

const OCTAGON: [&str; 9] = [
    "         ",
    "  ##.##  ",
    " ##...## ",
    "##.....##",
    "#.......#",
    "##.....##",
    " ##...## ",
    "  ##.##  ",
    "         ",
];

const OCTAGON_PASSAGE: [&str; 9] = [
    "    .    ",
    "  ##.##  ",
    " ##...## ",
    "##.....##",
    "#.......#",
    "##.....##",
    " ##...## ",
    "  ##.##  ",
    "    .    ",
];

const HALL: [&str; 5] = [
    "#########",
    "#.......#",
    "#.......#",
    "#.......#",
    "#########",
];

impl ChamberArt {
    /// The picture a stamp asks for with its `art_...` tag.
    pub fn of_tag(tag: &str) -> Option<Self> {
        match tag {
            "art_octagon" => Some(Self::Octagon),
            "art_octagon_passage" => Some(Self::OctagonPassage),
            "art_hall" => Some(Self::Hall),
            "art_octagon_open" => Some(Self::OctagonOpen),
            "art_hall_open" => Some(Self::HallOpen),
            _ => None,
        }
    }

    /// The file under `godot/art/chambers`, without its ending.
    pub fn file(self) -> &'static str {
        match self {
            Self::Octagon => "octagon",
            Self::OctagonPassage => "octagon_passage",
            Self::Hall => "hall",
            Self::OctagonOpen => "octagon_open",
            Self::HallOpen => "hall_open",
        }
    }

    /// The picture's own plan, one character a cell: `.` floor, `#`
    /// stone, a space where the picture shows nothing.
    pub fn plan(self) -> &'static [&'static str] {
        match self {
            Self::Octagon => &OCTAGON,
            Self::OctagonPassage | Self::OctagonOpen => &OCTAGON_PASSAGE,
            Self::Hall | Self::HallOpen => &HALL,
        }
    }

    /// Whether the picture leaves its floor out, so that the field's own
    /// ground is drawn first and the picture laid over it.
    pub fn floorless(self) -> bool {
        matches!(self, Self::OctagonOpen | Self::HallOpen)
    }

    /// The picture a chamber cut at this corner is drawn from. Half the
    /// eight-sided tombs with a passage have lost their floor slabs to
    /// robbers long ago, and show the bare ground under the walls: which
    /// half goes by where the tomb lies, so no roll is spent on it.
    pub fn as_cut(self, x: i32, y: i32) -> Self {
        match self {
            Self::OctagonPassage if (x + y).rem_euclid(2) == 1 => Self::OctagonOpen,
            other => other,
        }
    }

    /// Width and height in cells.
    pub fn size(self) -> (i32, i32) {
        let plan = self.plan();
        (plan[0].len() as i32, plan.len() as i32)
    }
}

/// One drawn chamber where it lies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Picture {
    pub level: u8,
    /// The tile under the picture's top left cell.
    pub x: i32,
    pub y: i32,
    pub art: ChamberArt,
}

/// One cell of a drawn chamber: which picture, which cell of it, and
/// what the picture shows there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PictureCell {
    pub art: ChamberArt,
    pub column: i32,
    pub row: i32,
    /// `.` or `#`; cells the picture leaves empty are not reported.
    pub shows: char,
}

impl World {
    /// Remembers that a chamber drawn from one picture was cut here.
    pub(crate) fn record_picture(&mut self, level: usize, x: i32, y: i32, art: ChamberArt) {
        self.pictures.push(Picture {
            level: level as u8,
            x,
            y,
            art,
        });
    }

    /// The chambers of the field that are drawn from one picture.
    pub fn pictures(&self) -> &[Picture] {
        &self.pictures
    }

    /// A place to stand inside the first chamber drawn from the named
    /// picture, with nothing alive left in that chamber. For the test
    /// scripts.
    pub fn picture_spot(&mut self, file: &str) -> Option<GridPos> {
        let p = *self.pictures.iter().find(|p| p.art.file() == file)?;
        let (w, h) = p.art.size();
        for actor in self.actors.iter_mut() {
            let (dx, dy) = (actor.pos.x - p.x, actor.pos.y - p.y);
            if actor.kind != crate::actor::ActorKind::Looter
                && actor.pos.level == p.level as usize
                && (-1..=w).contains(&dx)
                && (-1..=h).contains(&dy)
            {
                actor.alive = false;
            }
        }
        Some(GridPos::new(p.level as usize, p.x + w / 2, p.y + h / 2 + 1))
    }

    /// The cell of a drawn chamber that lies over a tile, if one does.
    pub fn picture_at(&self, pos: GridPos) -> Option<PictureCell> {
        self.pictures.iter().find_map(|p| {
            if p.level as usize != pos.level {
                return None;
            }
            let (w, h) = p.art.size();
            let (column, row) = (pos.x - p.x, pos.y - p.y);
            if column < 0 || row < 0 || column >= w || row >= h {
                return None;
            }
            let shows = p.art.plan()[row as usize].as_bytes()[column as usize] as char;
            (shows != ' ').then_some(PictureCell {
                art: p.art,
                column,
                row,
                shows,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background::Background;
    use crate::tile::Tile;

    #[test]
    fn drawn_chambers_lie_where_their_pictures_say() {
        let bg = Background::Thief;
        let world = World::new_game(7, "Ansa", bg.character(), Some(bg));
        let pictures = world.pictures();
        assert!(
            pictures.len() >= 5,
            "only {} drawn chambers in the field",
            pictures.len()
        );
        for art in [ChamberArt::Octagon, ChamberArt::Hall] {
            assert!(pictures.iter().any(|p| p.art == art), "no {art:?}");
        }
        assert!(pictures
            .iter()
            .any(|p| matches!(p.art, ChamberArt::OctagonPassage | ChamberArt::OctagonOpen)));
        for p in pictures {
            assert_eq!(p.art, p.art.as_cut(p.x, p.y), "{p:?} was not cut as drawn");
        }
        for p in pictures {
            let (w, h) = p.art.size();
            for row in 0..h {
                for column in 0..w {
                    let pos = GridPos::new(p.level as usize, p.x + column, p.y + row);
                    let Some(cell) = world.picture_at(pos) else {
                        continue;
                    };
                    assert_eq!((cell.column, cell.row), (column, row));
                    let tile = world.levels[pos.level].tile(pos.x, pos.y);
                    let wall = matches!(tile, Tile::Wall(_));
                    let edge = column == 0 || row == 0 || column == w - 1 || row == h - 1;
                    if cell.shows == '#' && !edge {
                        assert!(wall, "{:?} at {column},{row} is {tile:?}", p.art);
                    }
                    if cell.shows == '.' && !edge {
                        assert!(!wall, "{:?} at {column},{row} is {tile:?}", p.art);
                    }
                }
            }
        }
    }

    #[test]
    fn a_tile_outside_every_picture_has_none() {
        let mut world = World::from_rows(&["#####", "#...#", "#####"], Background::Thief, 1);
        assert!(world.picture_at(GridPos::new(1, 1, 1)).is_none());
        world.record_picture(1, 0, 0, ChamberArt::Hall);
        let cell = world.picture_at(GridPos::new(1, 1, 1)).unwrap();
        assert_eq!((cell.column, cell.row, cell.shows), (1, 1, '.'));
        assert!(world.picture_at(GridPos::new(0, 1, 1)).is_none());
        assert!(world.picture_at(GridPos::new(1, 9, 1)).is_none());
    }
}
