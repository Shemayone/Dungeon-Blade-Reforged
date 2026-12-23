//! The maze in the new style: floors laid in one piece, walls with a
//! coping, a face and a shadow at the foot. The sheets and their order are
//! in tools/art/stonework.py. A district without a sheet, and every one
//! with the old art asked for, is drawn from its old strip by `Art::tile`.
use dungeon_core::{GridPos, Tile, World};
use godot::classes::CanvasItem;
use godot::prelude::*;

use crate::art::Art;
use crate::crypt::{cell, has_visible_contents, visible_tile};

const FLOOR: i32 = 0;
const FACE: i32 = 4;
const DRESSED: i32 = 5;
const TOP: i32 = 6;
const COPING: i32 = 7;
const SHADOW: i32 = 9;
const WAYS: i32 = 10;
const EARTH: i32 = 11;
/// The edges of the water, on the sheet of its own.
const SHORE: i32 = 8;

/// North, east, south, west, then the corners from the north-east on.
const AROUND: [(i32, i32); 8] = [
    (0, -1),
    (1, 0),
    (0, 1),
    (-1, 0),
    (1, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
];

/// Whatever is drawn is chosen by what the looter remembers, so that
/// nothing shows of a way that has not been found.
pub(crate) fn draw(
    art: &Art,
    world: &World,
    c: &mut Gd<CanvasItem>,
    pos: GridPos,
    (tile, shut): (Tile, bool),
    set: Option<&str>,
    at: Vector2,
) -> bool {
    // The deep has no districts: its caves are one, the Wyrm's hall another.
    let below = world.deep_level() == Some(pos.level)
        && world
            .depths()
            .is_some_and(|d| d.hall_zone() != world.zone_at(pos));
    let set = set.unwrap_or(if below { "the_deep" } else { "old_stone" });
    let Some(texture) = art.sheet(&format!("masonry/{set}")) else {
        return false;
    };
    if let Tile::Water { deep } = tile {
        let Some(water) = art.sheet("masonry/water") else {
            return false;
        };
        let mut put = |x: i32, y: i32| cell(c, &water, at, x, y);
        put(
            pos.x.rem_euclid(8),
            i32::from(deep) * 4 + pos.y.rem_euclid(4),
        );
        for (side, (dx, dy)) in AROUND.into_iter().take(4).enumerate() {
            let p = pos.offset(dx, dy);
            let wet = matches!(world.levels[p.level].tile(p.x, p.y), Tile::Water { .. });
            if world.is_remembered(p) && !wet {
                put(side as i32, SHORE);
            }
        }
        return true;
    }
    let mut put = |x: i32, y: i32| cell(c, &texture, at, x, y);
    let level = &world.levels[pos.level];
    let look = |(dx, dy): (i32, i32)| {
        let p = pos.offset(dx, dy);
        world
            .is_remembered(p)
            .then(|| level.cell(p.x, p.y).map(|cell| visible_tile(world, cell)))
            .flatten()
    };
    let open = AROUND.map(|d| {
        look(d).is_some_and(|t| t.is_walkable() || matches!(t, Tile::Water { .. } | Tile::Pillar))
    });
    let (x, y) = (pos.x, pos.y);
    let chance = (x * 43 + y * 73) ^ (x * y * 17);
    match tile {
        Tile::Wall(_) => {
            if open[2] {
                let bare = level
                    .cell(x, y)
                    .is_some_and(|cell| !has_visible_contents(world, cell));
                let dressed = bare && x.rem_euclid(3) == 1 && chance.rem_euclid(5) < 3;
                if dressed {
                    put(chance.rem_euclid(8), DRESSED);
                } else {
                    put(x.rem_euclid(8), FACE);
                }
                if open[0] {
                    put(0, COPING);
                }
                return true;
            }
            put(x.rem_euclid(8), TOP);
            let row = COPING + (x + y).rem_euclid(2);
            for side in [0, 1, 3] {
                if open[side] {
                    put(side as i32, row);
                }
            }
            for (corner, sides) in [[0, 1], [1, 2], [2, 3], [3, 0]].into_iter().enumerate() {
                if open[4 + corner] && !sides.iter().any(|&s: &usize| open[s]) {
                    put(4 + corner as i32, row);
                }
            }
        }
        Tile::StoneFloor { .. } | Tile::EarthFloor | Tile::Pillar => {
            let from = if tile == Tile::EarthFloor {
                EARTH
            } else {
                FLOOR
            };
            put(x.rem_euclid(8), from + y.rem_euclid(4));
            if chance.rem_euclid(29) == 0 {
                put(4 + (x + y).rem_euclid(4), WAYS);
            }
            let wall = [0, 1, 2, 3, 4, 7]
                .map(|i| matches!(look(AROUND[i]), Some(Tile::Wall(_) | Tile::Doorway)));
            for (side, &walled) in wall.iter().enumerate().take(4) {
                if walled {
                    put(side as i32, SHADOW);
                }
            }
            if wall[4] && !wall[0] && !wall[1] {
                put(4, SHADOW);
            }
            if wall[5] && !wall[0] && !wall[3] {
                put(5, SHADOW);
            }
            if tile == Tile::Pillar {
                art.blit_sheet(c, "structures/pillar", 0, at, false);
            }
        }
        Tile::Doorway => put(shut as i32, WAYS),
        Tile::StairsDown => put(2, WAYS),
        Tile::StairsUp => put(3, WAYS),
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    /// Every district, the halls outside any and the water have their
    /// sheet, eight cells across and as many down as `draw` reaches.
    #[test]
    fn every_district_has_its_stone() {
        let art = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../godot/art");
        let mut sets: Vec<String> = dungeon_core::stamp::content()
            .themes
            .iter()
            .map(|d| d.id.replace("ossuary_galleries", "ossuary"))
            .collect();
        assert!(!sets.is_empty());
        sets.extend(["the_deep", "old_stone", "water"].map(String::from));
        for set in sets {
            let file = art.join(format!("heroic/masonry/{set}.png"));
            let png = std::fs::read(&file).unwrap_or_else(|_| panic!("no sheet for {set}"));
            let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
            let down = if set == "water" { 9 } else { 15 };
            assert_eq!((side(16), side(20)), (8 * 32, down * 32), "{set}");
        }
    }
}
