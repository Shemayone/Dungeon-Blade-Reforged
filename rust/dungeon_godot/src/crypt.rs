//! The surface gate and all floors of its crypt share a building style.
//! Only observed terrain is painted. The carved room stays aligned to its
//! nine-cell stamp, even when it straddles the boundary of a ground chunk.
use dungeon_core::picture::{ChamberArt, Picture};
use dungeon_core::{
    GridPos, MoundInfo, MoundState, OpenState, Rank, Structure, StructureKind, Tile, World,
};
use godot::classes::{CanvasItem, Texture2D};
use godot::prelude::*;

use crate::art::Art;
use crate::paint::TILE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Style {
    Cairn,
    Barrow,
    Great,
}

impl Style {
    pub fn from_mound(info: &MoundInfo) -> Self {
        match dungeon_core::stamp::content().mounds.sizes[info.size as usize]
            .id
            .as_str()
        {
            "cairn" => Self::Cairn,
            "great_barrow" => Self::Great,
            _ => Self::Barrow,
        }
    }

    pub fn sheet(self) -> &'static str {
        match self {
            Self::Cairn => "tiles/crypt_cairn",
            Self::Barrow => "tiles/crypt_barrow",
            Self::Great => "tiles/crypt_great_barrow",
        }
    }

    pub fn hill(self) -> &'static str {
        match self {
            Self::Cairn => "surface/cairn",
            Self::Barrow => "surface/barrow",
            Self::Great => "surface/great_barrow",
        }
    }
}

// Real field zones are numbered from one, in mound order. The old
// practice level has neither zones nor mound records.
fn mound(world: &World, pos: GridPos) -> Option<(usize, &MoundInfo)> {
    if !world.is_crypt_level(pos.level) {
        return None;
    }
    let i = usize::from(world.zone_at(pos)).checked_sub(1)?;
    Some((i, world.mound_info(i)?))
}

pub(crate) fn size_name(world: &World, pos: GridPos) -> Option<&'static str> {
    let (_, info) = mound(world, pos)?;
    Some(
        &dungeon_core::stamp::content()
            .mounds
            .sizes
            .get(info.size as usize)?
            .name,
    )
}

pub(crate) fn cell(c: &mut Gd<CanvasItem>, texture: &Gd<Texture2D>, at: Vector2, x: i32, y: i32) {
    let side = Vector2::splat(TILE);
    let source = Vector2::new(x as f32, y as f32) * TILE;
    c.draw_texture_rect_region(texture, Rect2::new(at, side), Rect2::new(source, side));
}

pub(crate) fn gate(
    art: &Art,
    c: &mut Gd<CanvasItem>,
    style: Style,
    delta: Vector2i,
    at: Vector2,
) -> bool {
    let Some(texture) = art.sheet(style.sheet()) else {
        return false;
    };
    cell(c, &texture, at, delta.x + 2, delta.y + 17);
    true
}

/// The order of the pairs below the general-purpose tiles in crypts.py.
pub(crate) fn furnishing(
    art: &Art,
    world: &World,
    c: &mut Gd<CanvasItem>,
    st: &Structure,
    hot: bool,
    at: Vector2,
) -> bool {
    if !world.is_crypt_level(st.pos.level) {
        return false;
    }
    let open = st.state == OpenState::Open;
    let (column, row) = match st.kind {
        StructureKind::Urn => (5, 15),
        StructureKind::Sarcophagus if open => (5, 16),
        StructureKind::Sarcophagus => (7, 15),
        StructureKind::Door if open => (5, 17),
        StructureKind::Door => (7, 16),
        StructureKind::Niche if open => (7, 14),
        StructureKind::Niche => (7, 17),
        _ => return false,
    };
    let style = mound(world, st.pos).map_or(Style::Barrow, |(_, m)| Style::from_mound(m));
    let Some(texture) = art.sheet(style.sheet()) else {
        return false;
    };
    cell(c, &texture, at, column + i32::from(hot), row);
    true
}

/// Gold brackets leave the find and any trap on it visible. The dark keyline
/// keeps them readable on both pale plaster and dark stone.
pub(crate) fn mark_find(c: &mut Gd<CanvasItem>, at: Vector2) {
    for x in [0., 1.] {
        for y in [0., 1.] {
            let corner = at + Vector2::splat(1.) + Vector2::new(x, y) * (TILE - 4.);
            let arms = [
                Rect2::new(corner - Vector2::new(x * 6., 0.), Vector2::new(8., 2.)),
                Rect2::new(corner - Vector2::new(0., y * 6.), Vector2::new(2., 8.)),
            ];
            for arm in arms {
                c.draw_rect(arm.grow(1.), Color::from_rgba8(39, 21, 12, 255));
            }
            for arm in arms {
                c.draw_rect(arm, crate::front::GOLD);
            }
        }
    }
}

/// A hidden recess alone must not attract the mouse highlight or open a menu.
pub(crate) fn has_visible_contents(world: &World, cell: &dungeon_core::Cell) -> bool {
    !cell.items.is_empty()
        || cell.structures.iter().any(|&id| {
            let st = world.structure(id);
            !st.hidden && !st.gone
        })
}

fn hidden_way(world: &World, cell: &dungeon_core::Cell) -> Option<GridPos> {
    cell.structures.iter().find_map(|&id| {
        let st = world.structure(id);
        (st.hidden
            && matches!(
                st.kind,
                StructureKind::SecretDoor | StructureKind::VaultSeal
            ))
        .then_some(st.pos)
    })
}

/// The map, the mouse and the painter of the next cell must all see a wall.
/// Face the original room even when only a corner of it has been seen.
pub(crate) fn visible_tile(world: &World, cell: &dungeon_core::Cell) -> Tile {
    let Some(p) = hidden_way(world, cell) else {
        return cell.tile;
    };
    let level = &world.levels[p.level];
    let room = world.rooms().iter().find(|r| r.holds(p));
    Tile::Wall(dungeon_core::field::wall_piece(p.x, p.y, |x, y| {
        let inside = room.map_or_else(
            || level.is_remembered(x, y),
            |r| r.holds(GridPos::new(p.level, x, y)),
        );
        inside
            && level
                .cell(x, y)
                .is_some_and(|c| c.tile.is_walkable() && hidden_way(world, c).is_none())
    }))
}

pub(crate) struct Crypts<'a> {
    world: &'a World,
    octagons: Vec<&'a Picture>,
    centres: Vec<(u16, i32, i32)>,
}

impl<'a> Crypts<'a> {
    pub fn in_chunk(world: &'a World, level: usize, chunk: Rect2i) -> Self {
        let octagons = world
            .pictures()
            .iter()
            .filter(|p| {
                usize::from(p.level) == level
                    && matches!(
                        p.art,
                        ChamberArt::Octagon | ChamberArt::OctagonPassage | ChamberArt::OctagonOpen
                    )
                    && chunk.intersects(Rect2i::new(Vector2i::new(p.x, p.y), Vector2i::splat(9)))
            })
            .collect();
        let centres = world
            .rooms()
            .iter()
            .filter_map(|room| {
                let (x, y, w, h) = room.rect;
                let (cx, cy) = (x + w / 2, y + h / 2);
                (usize::from(room.level) == level
                    && !room.lair
                    && w >= 5
                    && h >= 5
                    && chunk.grow(1).contains_point(Vector2i::new(cx, cy)))
                .then_some((room.zone, cx, cy))
            })
            .collect();
        Self {
            world,
            octagons,
            centres,
        }
    }

    pub fn draw(
        &self,
        art: &Art,
        c: &mut Gd<CanvasItem>,
        pos: GridPos,
        tile: Tile,
        at: Vector2,
    ) -> bool {
        let world = self.world;
        let (style, rank, state) = match mound(world, pos) {
            Some((i, info)) => (
                Style::from_mound(info),
                Some(info.rank),
                world.mounds()[i].1,
            ),
            None if world.mound_info(0).is_none() => (Style::Barrow, None, MoundState::Open),
            None => return false,
        };
        let Some(texture) = art.sheet(style.sheet()) else {
            return false;
        };
        let (x, y) = (pos.x, pos.y);
        let seed = ((x * 43 + y * 73) ^ (x * y * 17)).rem_euclid(17);
        let variation = seed % 4;
        let draw = |c: &mut Gd<CanvasItem>, n: i32| cell(c, &texture, at, n % 9, 9 + n / 9);
        let floor = matches!(tile, Tile::StoneFloor { .. } | Tile::EarthFloor);
        let wall = matches!(tile, Tile::Wall(_));
        let oval = self
            .octagons
            .iter()
            .find(|p| (p.x..p.x + 9).contains(&x) && (p.y..p.y + 9).contains(&y));
        let neighbours = |dx, dy| {
            let p = pos.offset(dx, dy);
            if world.is_remembered(p) {
                world.levels[pos.level]
                    .cell(p.x, p.y)
                    .map_or(Tile::Void, |cell| visible_tile(world, cell))
            } else {
                Tile::Void
            }
        };
        if let Some(pic) = oval.filter(|_| wall || floor) {
            let (u, v) = (x - pic.x, y - pic.y);
            // The passage may have been sealed at either end. A real
            // door, threshold, broken wall or stair wins over the stamp.
            if wall && u == 4 && (v == 0 || v == 8) {
                draw(c, if v == 0 { 16 } else { 24 });
            } else if floor && pic.art.plan()[v as usize].as_bytes()[u as usize] != b'.' {
                draw(c, seed % 8);
            } else {
                cell(c, &texture, at, u, v);
            }
        } else if wall {
            let side = neighbours(1, 0).is_walkable() || neighbours(-1, 0).is_walkable();
            let frame = if neighbours(0, 1).is_walkable() {
                if side {
                    28 + variation
                } else if x.rem_euclid(5) == 2 {
                    18
                } else {
                    16 + seed % 2
                }
            } else if side {
                20 + variation
            } else if neighbours(0, -1).is_walkable() {
                24 + variation
            } else {
                28 + variation
            };
            draw(c, frame);
        } else {
            let n = match tile {
                Tile::StoneFloor { .. } => seed % 8,
                Tile::EarthFloor => 8 + seed % 8,
                Tile::Pillar => 32,
                Tile::StairsUp => 33,
                Tile::StairsDown => 34,
                Tile::Doorway => 35,
                _ => return false,
            };
            draw(c, n);
        }

        if floor {
            if let Some(rank) = rank {
                if let Some(&(_, cx, cy)) = self.centres.iter().find(|&&(zone, cx, cy)| {
                    zone == world.zone_at(pos) && (x - cx).abs() <= 1 && (y - cy).abs() <= 1
                }) {
                    let k = match rank {
                        Rank::Commoner => 0,
                        Rank::Freeholder => 1,
                        Rank::Warrior => 2,
                        Rank::Priest => 3,
                        Rank::Noble => 4,
                        Rank::Royal => 5,
                    };
                    cell(
                        c,
                        &texture,
                        at,
                        k % 3 * 3 + x - cx + 1,
                        18 + k / 3 * 3 + y - cy + 1,
                    );
                }
            }
            if oval.is_none() {
                for (i, (dx, dy)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
                    if matches!(neighbours(dx, dy), Tile::Wall(_) | Tile::Pillar) {
                        draw(c, 36 + i as i32);
                    }
                }
            }
            match state {
                MoundState::Plundered if seed < 3 => draw(c, 40 + variation),
                MoundState::Buried if seed < 10 && matches!(neighbours(0, -1), Tile::Wall(_)) => {
                    draw(c, 44 + variation)
                }
                MoundState::Collapsed if seed < 4 => draw(c, 48 + variation),
                _ => {}
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dungeon_core::{field, FieldParams};

    #[test]
    fn hidden_recesses_and_doors_have_no_map_or_mouse_tell() {
        let world = field::generate(2, &FieldParams::default());
        let mut seen = [false; 4];
        for (id, st) in world.structures() {
            let index = match st.kind {
                StructureKind::Flagstone if world.is_wall_stone(id) => 0,
                StructureKind::Niche if st.hidden => 1,
                StructureKind::SecretDoor => 2,
                StructureKind::Niche => 3,
                _ => continue,
            };
            let p = st.pos;
            let cell = world.levels[p.level].cell(p.x, p.y).unwrap();
            if !cell.items.is_empty() || cell.structures != [id] {
                continue;
            }
            assert_eq!(has_visible_contents(&world, cell), index == 3);
            assert!(matches!(visible_tile(&world, cell), Tile::Wall(_)));
            seen[index] = true;
        }
        assert!(seen.into_iter().all(|found| found));
    }

    #[test]
    fn each_gate_matches_the_crypt_below_it() {
        let world = field::generate(2, &FieldParams::default());
        let mut seen = [false; 3];
        for (i, &(mouth, _)) in world.mounds().iter().enumerate() {
            let foot = GridPos::new(1, mouth.x, mouth.y);
            let info = world.mound_info(i).unwrap();
            let (zone, below) = mound(&world, foot).expect("a crypt below the gate");
            assert_eq!(zone, i);
            assert_eq!(world.zone_at(mouth), world.zone_at(foot));
            assert_eq!(Style::from_mound(info), Style::from_mound(below));
            let (index, hill, sheet) = match size_name(&world, foot).unwrap() {
                "cairn" => (0, "surface/cairn", "tiles/crypt_cairn"),
                "barrow" => (1, "surface/barrow", "tiles/crypt_barrow"),
                "great barrow" => (2, "surface/great_barrow", "tiles/crypt_great_barrow"),
                name => panic!("missing tileset for {name}"),
            };
            assert_eq!(Style::from_mound(info).hill(), hill);
            assert_eq!(Style::from_mound(below).sheet(), sheet);
            assert!(size_name(&world, mouth).is_none());
            assert!(size_name(&world, GridPos::new(2, mouth.x, mouth.y)).is_none());
            seen[index] = true;
        }
        assert!(seen.into_iter().all(|found| found));
    }
}
