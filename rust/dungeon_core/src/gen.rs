//! Map generation: the grass surface and "barrow" tombs. A barrow is a mound
//! on the surface with an entrance; underneath is an entrance hall with a
//! sarcophagus and stairs back up, and a side room behind a door that may
//! hold chests and swords.

use crate::entity::{
    Condition, ItemCategory, ItemKind, ItemLocation, Material, Quality, StructureKind,
};
use crate::geom::GridPos;
use crate::rng::Rng;
use crate::tile::{Tile, WallPiece};
use crate::world::World;

const SURFACE: usize = 0;
const UNDERGROUND: usize = 1;

/// Fills the surface with grass of random look.
pub fn fill_grass(world: &mut World) {
    let level = &mut world.levels[SURFACE];
    for y in 0..level.height {
        for x in 0..level.width {
            let variant = world.rng.below_incl(20) as u8;
            level.set_tile(x, y, Tile::Grass { variant });
        }
    }
}

/// Mound tileset piece for a surface cell of a barrow, or `None` for grass.
/// Mirrors the cascade of `if`s in `make_barrow_tomb_new`, where later rules
/// override earlier ones.
fn mound_piece(xx: i32, yy: i32, x0: i32, y0: i32, x1: i32, y1: i32, door: i32) -> Option<u8> {
    let mut v: Option<u8> = Some(8);
    let set = |v: &mut Option<u8>, n: u8| *v = Some(n);

    if xx == x0 {
        set(&mut v, 12)
    }
    if xx == x0 + 1 {
        set(&mut v, 13)
    }
    if xx == x1 - 1 {
        set(&mut v, 16)
    }
    if xx == x1 {
        set(&mut v, 17)
    }

    if yy == y0 {
        if xx == x0 || xx == x1 {
            v = None
        }
        if xx == x0 + 1 {
            set(&mut v, 1)
        }
        if xx == x0 + 2 {
            set(&mut v, 2)
        }
        if xx == x1 - 2 {
            set(&mut v, 3)
        }
        if xx == x1 - 1 {
            set(&mut v, 4)
        }
    }
    if yy == y0 + 1 {
        set(&mut v, 8);
        if xx == x0 {
            set(&mut v, 6)
        }
        if xx == x0 + 1 {
            set(&mut v, 7)
        }
        if xx == x0 + 2 {
            set(&mut v, 8)
        }
        if xx == x1 - 2 {
            set(&mut v, 9)
        }
        if xx == x1 - 1 {
            set(&mut v, 10)
        }
        if xx == x1 {
            set(&mut v, 11)
        }
    }
    if yy == y1 - 3 {
        set(&mut v, 8);
        if xx == x0 {
            set(&mut v, 12)
        }
        if xx == x0 + 1 {
            set(&mut v, 13)
        }
        if xx == x0 + 2 {
            set(&mut v, 14)
        }
        if xx == x1 - 2 {
            set(&mut v, 15)
        }
        if xx == x1 - 1 {
            set(&mut v, 16)
        }
        if xx == x1 {
            set(&mut v, 17)
        }
    }
    if yy == y1 - 2 {
        set(&mut v, 7);
        if xx == x0 {
            set(&mut v, 18)
        }
        if xx == x0 + 1 {
            set(&mut v, 19)
        }
        if xx == x0 + 2 {
            set(&mut v, 20)
        }
        if xx == x1 - 2 {
            set(&mut v, 21)
        }
        if xx == x1 - 1 {
            set(&mut v, 22)
        }
        if xx == x1 {
            set(&mut v, 23)
        }
    }
    if yy == y1 - 1 {
        set(&mut v, 28);
        if xx == x0 {
            set(&mut v, 24)
        }
        if xx == x1 {
            set(&mut v, 29)
        }
        if xx == door - 1 {
            set(&mut v, 25)
        }
        if xx == door {
            set(&mut v, 26)
        }
        if xx == door + 1 {
            set(&mut v, 27)
        }
    }
    if yy == y1 {
        set(&mut v, 34);
        if xx == x0 {
            set(&mut v, 30)
        }
        if xx == x1 {
            set(&mut v, 35)
        }
        if xx == door - 1 {
            set(&mut v, 31)
        }
        if xx == door {
            set(&mut v, 32)
        }
        if xx == door + 1 {
            set(&mut v, 33)
        }
    }
    v
}

/// Builds a barrow with its mound at `(x, y)` of the given size. Returns
/// false (and builds nothing) if it is smaller than 6x6.
/// How a mound is found by whoever comes to rob it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MoundState {
    /// The way in stands open.
    Open,
    /// A capstone seals it: a pickaxe, or a crowbar and patience.
    Sealed,
    /// The entrance has slumped shut under earth: a shovel and most of
    /// a day.
    Buried,
    /// Someone got here first. Open, and mostly empty.
    Plundered,
    /// The stair has fallen in and left a hole: a rope.
    Collapsed,
}

/// What shuts off the richer room of a mound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VaultSeal {
    Bricked,
    Rubble,
    Portcullis,
}

/// A barrow in a given state, with a sealed vault off its hall if asked.
pub fn make_barrow_as(
    world: &mut World,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    state: MoundState,
    vault: Option<VaultSeal>,
) -> bool {
    let first_structure = world.structures.len();
    let first_item = world.items.len();
    if !make_barrow(world, x, y, width, height) {
        return false;
    }
    let door = x + width / 2 - 1;
    let entrance = GridPos::new(SURFACE, door, y + height - 1);
    let foot = GridPos::new(UNDERGROUND, door, y + height - 1);
    if let Some(mound) = world.mounds.last_mut() {
        mound.1 = state;
    }
    match state {
        MoundState::Open => {}
        MoundState::Sealed => {
            world.spawn_structure(StructureKind::Capstone, entrance);
        }
        MoundState::Buried => {
            let buried = world.spawn_structure(StructureKind::BuriedEntrance, entrance);
            // Between 900 and 1,800 turns of digging, by how far the
            // mound has slumped.
            let depth = 900 + 100 * world.rng.below_incl(9);
            world.structures[buried.0 as usize].base_turns = depth;
        }
        MoundState::Collapsed => {
            world.spawn_structure(StructureKind::Shaft, entrance);
            world.levels[UNDERGROUND].set_tile(foot.x, foot.y, Tile::StoneFloor { variant: 0 });
            world.spawn_structure(StructureKind::ShaftFoot, foot);
            // What came down with the stair lies about its foot.
            for dx in [-1, 1] {
                let pos = foot.offset(dx, -1);
                if world.is_passable(pos) && world.rng.percent(60) {
                    let rubble = world.spawn_structure(StructureKind::Rubble, pos);
                    world.structures[rubble.0 as usize].base_turns = 120;
                }
            }
        }
        MoundState::Plundered => {
            // Doors stand open, lids are off, and the best is gone. What
            // is left is what the last looters could not carry or did
            // not want.
            for i in first_structure..world.structures.len() {
                let st = &mut world.structures[i];
                st.stuck = crate::entity::Stuck::No;
                if st.kind.is_openable() {
                    st.state = crate::entity::OpenState::Open;
                    st.broken = st.kind == StructureKind::Chest;
                }
            }
            for i in first_item..world.items.len() {
                let id = crate::entity::ItemId(i as u32);
                let keep =
                    world.item(id).kind.category() != ItemCategory::Loot && world.rng.percent(40);
                if !keep {
                    world.destroy_item(id);
                }
            }
            let left = foot.offset(0, -2);
            world.spawn_item_with(
                ItemKind::Pickaxe,
                ItemLocation::Ground(left),
                Quality {
                    material: Material::Iron,
                    condition: Condition::Damaged,
                },
            );
        }
    }
    if let Some(seal) = vault {
        add_vault_right(world, x, y, width, height, seal);
    }
    true
}

/// A richer room east of the hall, behind something that has to be
/// broken, cleared or lifted.
fn add_vault_right(world: &mut World, x: i32, y: i32, w: i32, h: i32, seal: VaultSeal) {
    let room_w = world.rng.range(4, 6);
    let room_h = world.rng.range(4, 5).min(h);
    let entry_x = x + w - 1;
    let entry_y = y + world.rng.range(1, h - 2);
    let room_x = entry_x;
    let room_y = (entry_y - room_h / 2).max(y);
    carve_room(world, room_x, room_y, room_w, room_h, |_, _, _| {});
    // The hall's own east wall stands again where the room cut into it.
    for yy in room_y..room_y + room_h {
        if yy != entry_y && yy > y && yy < y + h - 1 {
            world.levels[UNDERGROUND].set_tile(entry_x, yy, Tile::Wall(WallPiece::Right));
        }
    }
    let entry = GridPos::new(UNDERGROUND, entry_x, entry_y);
    world.levels[UNDERGROUND].set_tile(entry_x, entry_y, Tile::Doorway);
    world.spawn_structure(
        match seal {
            VaultSeal::Bricked => StructureKind::BrickedWall,
            VaultSeal::Rubble => StructureKind::Rubble,
            VaultSeal::Portcullis => StructureKind::Portcullis,
        },
        entry,
    );
    // What was worth shutting away: a coffin and a full chest.
    let mid_y = room_y + room_h / 2;
    let coffin = world.spawn_structure(
        StructureKind::Sarcophagus,
        GridPos::new(UNDERGROUND, room_x + room_w - 2, mid_y),
    );
    fill_storage(world, coffin, 2, 4);
    let chest_y = if mid_y == entry_y {
        room_y + 1
    } else {
        entry_y
    };
    let chest = world.spawn_structure(
        StructureKind::Chest,
        GridPos::new(
            UNDERGROUND,
            room_x + 1,
            chest_y.clamp(room_y + 1, room_y + room_h - 2),
        ),
    );
    fill_storage(world, chest, 3, 6);
}

pub fn make_barrow(world: &mut World, x: i32, y: i32, width: i32, height: i32) -> bool {
    if width < 6 || height < 6 {
        return false;
    }
    let (x0, y0) = (x, y);
    let (x1, y1) = (x + width - 1, y + height - 1);
    let door = x0 + width / 2 - 1;

    for yy in y0..=y1 {
        for xx in x0..=x1 {
            let tile = match mound_piece(xx, yy, x0, y0, x1, y1, door) {
                Some(piece) => Tile::Mound(piece),
                None => Tile::Grass {
                    variant: world.rng.below_incl(20) as u8,
                },
            };
            world.levels[SURFACE].set_tile(xx, yy, tile);
        }
    }

    make_entrance_hall(world, x, y, width, height, door, y1);
    world
        .mounds
        .push((GridPos::new(SURFACE, door, y1), MoundState::Open));
    true
}

fn wall_piece(rng: &mut Rng, xx: i32, yy: i32, x: i32, y: i32, w: i32, h: i32) -> WallPiece {
    let (x1, y1) = (x + w - 1, y + h - 1);
    let mut piece = WallPiece::Right;
    if xx == x {
        piece = WallPiece::Left;
    }
    if yy == y || yy == y1 {
        piece = WallPiece::Horizontal(rng.below_incl(2) as u8);
    }
    if xx == x && yy == y {
        piece = WallPiece::Left;
    }
    if xx == x1 && yy == y {
        piece = WallPiece::Right;
    }
    if xx == x && yy == y1 {
        piece = WallPiece::BottomLeft;
    }
    if xx == x1 && yy == y1 {
        piece = WallPiece::BottomRight;
    }
    piece
}

fn on_outline(xx: i32, yy: i32, x: i32, y: i32, w: i32, h: i32) -> bool {
    xx == x || yy == y || xx == x + w - 1 || yy == y + h - 1
}

/// Walls around, random stone floor inside. Calls `on_floor` for each
/// floor cell.
fn carve_room(
    world: &mut World,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    mut on_floor: impl FnMut(&mut World, i32, i32),
) {
    for yy in y..y + h {
        for xx in x..x + w {
            let tile = if on_outline(xx, yy, x, y, w, h) {
                Tile::Wall(wall_piece(&mut world.rng, xx, yy, x, y, w, h))
            } else {
                Tile::StoneFloor {
                    variant: world.rng.below_incl(3) as u8,
                }
            };
            world.levels[UNDERGROUND].set_tile(xx, yy, tile);
            if matches!(tile, Tile::StoneFloor { .. }) {
                on_floor(world, xx, yy);
            }
        }
    }
}

fn make_entrance_hall(
    world: &mut World,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    stairs_x: i32,
    stairs_y: i32,
) {
    carve_room(world, x, y, w, h, |_, _, _| {});
    world.levels[UNDERGROUND].set_tile(stairs_x, stairs_y, Tile::StairsUp);
    world.spawn_structure(
        StructureKind::Sarcophagus,
        GridPos::new(UNDERGROUND, x + w / 2, y + h / 2),
    );

    let room_w = world.rng.below_incl(4) as i32 + 3;
    let room_h = world.rng.below_incl(4) as i32 + 3;
    add_side_room_left(world, x, y, h, room_w, room_h);
}

/// Something a looter might find in a tomb: mostly grave goods, sometimes
/// old weapons, armour or tools. Metal things down here have seen better
/// days, and good metal is rare.
fn random_find(world: &mut World) -> (ItemKind, Quality) {
    let rng = &mut world.rng;
    let category = match rng.below_incl(9) {
        0..=4 => ItemCategory::Loot,
        5..=6 => ItemCategory::Weapon,
        7 => ItemCategory::Wearable,
        _ => ItemCategory::Tool,
    };
    let pool: Vec<ItemKind> = ItemKind::ALL
        .iter()
        .copied()
        .filter(|k| k.category() == category)
        .collect();
    let kind = rng.choose(&pool);
    let material = match rng.below_incl(99) {
        0..=29 => Material::Copper,
        30..=64 => Material::Bronze,
        65..=89 => Material::Iron,
        90..=96 => Material::Steel,
        97..=98 => Material::NordicSteel,
        _ => Material::MagicalAlloy,
    };
    let condition = match rng.below_incl(99) {
        0..=34 => Condition::Rusted,
        35..=64 => Condition::Damaged,
        65..=89 => Condition::Average,
        90..=97 => Condition::Good,
        _ => Condition::Pristine,
    };
    (
        kind,
        Quality {
            material,
            condition,
        },
    )
}

/// Puts between `min` and `max` random finds into a structure's storage.
fn fill_storage(world: &mut World, structure: crate::entity::StructureId, min: i32, max: i32) {
    let Some(storage) = world.structure(structure).container else {
        return;
    };
    for _ in 0..world.rng.range(min, max) {
        let (kind, quality) = random_find(world);
        world.spawn_item_with(kind, ItemLocation::Container(storage), quality);
    }
}

/// The original had three directions but only ever used "left".
fn add_side_room_left(world: &mut World, x: i32, y: i32, h: i32, room_w: i32, room_h: i32) {
    let entry_x = x;
    let entry_y = y + world.rng.range(1, h - 2);
    let room_x = x - room_w + 1;
    let room_y = entry_y - room_h / 2;

    carve_room(world, room_x, room_y, room_w, room_h, |world, fx, fy| {
        if world.rng.percent(5) {
            let pos = GridPos::new(UNDERGROUND, fx, fy);
            if world.rng.percent(25) {
                let chest = world.spawn_structure(StructureKind::Chest, pos);
                fill_storage(world, chest, 1, 4);
            } else {
                let (kind, quality) = random_find(world);
                world.spawn_item_with(kind, ItemLocation::Ground(pos), quality);
            }
        }
    });

    world.levels[UNDERGROUND].set_tile(entry_x, entry_y, Tile::Doorway);
    world.spawn_structure(
        StructureKind::Door,
        GridPos::new(UNDERGROUND, entry_x, entry_y),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::MOUND_ENTRANCE;

    #[test]
    fn too_small_barrow_is_rejected() {
        let mut w = World::empty(1);
        assert!(!make_barrow(&mut w, 10, 10, 5, 8));
    }

    #[test]
    fn barrow_entrance_lines_up_with_stairs_up() {
        let mut w = World::empty(7);
        fill_grass(&mut w);
        assert!(make_barrow(&mut w, 20, 20, 8, 8));
        let door_x = 20 + 8 / 2 - 1;
        let door_y = 20 + 8 - 1;
        assert_eq!(
            w.levels[SURFACE].tile(door_x, door_y),
            Tile::Mound(MOUND_ENTRANCE)
        );
        assert_eq!(w.levels[UNDERGROUND].tile(door_x, door_y), Tile::StairsUp);
        // Hall interior is floor and has a sarcophagus in the middle.
        let mid = w.levels[UNDERGROUND].cell(24, 24).unwrap();
        assert!(matches!(mid.tile, Tile::StoneFloor { .. }));
        assert_eq!(mid.structures.len(), 1);
        // There is exactly one doorway on the hall's left wall, with a door.
        let doorways: Vec<i32> = (20..28)
            .filter(|&yy| w.levels[UNDERGROUND].tile(20, yy) == Tile::Doorway)
            .collect();
        assert_eq!(doorways.len(), 1);
        assert_eq!(
            w.levels[UNDERGROUND]
                .cell(20, doorways[0])
                .unwrap()
                .structures
                .len(),
            1
        );
    }
}
