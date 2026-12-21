//! Optional side passages outside the walls of ordinary burial chambers.
//! Existing ways, including every stair and vault entrance, stay intact.
use crate::field::{self, CRYPTS, SURFACE};
use crate::maze::MAZE;
use crate::rng::Rng;
use crate::tile::WallPiece;
use crate::{Find, GridPos, ItemKind, ItemLocation, Room, StructureKind, Tile, TrapKind, World};
use std::sync::OnceLock;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    cairn: u32,
    crypt: u32,
    maze: u32,
    finds: Vec<ItemKind>,
    passages: Vec<Vec<String>>,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/secrets.ron");
        let source = if cfg!(debug_assertions) && file.exists() {
            std::fs::read_to_string(file).expect("reading data/secrets.ron")
        } else {
            include_str!("../../../data/secrets.ron").into()
        };
        let r: Rules = ron::from_str(&source).expect("data/secrets.ron");
        assert!(r.cairn <= 100 && r.crypt <= 100 && r.maze <= 100);
        assert!(!r.finds.is_empty() && !r.passages.is_empty());
        for rows in &r.passages {
            assert!(rows.len() >= 3 && rows[0].contains('?'));
            for (y, row) in rows.iter().enumerate() {
                assert!(row.len() == rows[0].len() && row.starts_with('#') && row.ends_with('#'));
                assert!(row.bytes().all(|ch| match ch {
                    b'#' => true,
                    b'?' => y == 0,
                    b'.' | b'*' => y > 0 && y + 1 < rows.len(),
                    _ => false,
                }));
            }
        }
        r
    })
}

/// A stamp turned so its first row lies along an outer wall.
#[derive(Clone, Copy)]
struct Site {
    corner: GridPos,
    out: (i32, i32),
}

impl Site {
    fn at(self, x: i32, y: i32) -> GridPos {
        let (dx, dy) = self.out;
        self.corner.offset(dx * y - dy * x, dy * y + dx * x)
    }

    fn fits(self, world: &World, room: &Room, rows: &[String]) -> bool {
        let map = &world.levels[self.corner.level];
        for (y, row) in rows.iter().enumerate() {
            for (x, glyph) in row.bytes().enumerate() {
                let p = self.at(x as i32, y as i32);
                let Some(cell) = map.cell(p.x, p.y) else {
                    return false;
                };
                if y == 0 {
                    if !matches!(cell.tile, Tile::Wall(_)) || world.zone_at(p) != room.zone {
                        return false;
                    }
                    if glyph == b'?' {
                        let inside = self.at(x as i32, -1);
                        if cell.has_entities()
                            || !map.cell(inside.x, inside.y).is_some_and(|c| {
                                matches!(c.tile, Tile::StoneFloor { .. } | Tile::EarthFloor)
                                    && c.structures.is_empty()
                            })
                        {
                            return false;
                        }
                    }
                } else {
                    if cell.tile != Tile::Void || cell.has_entities() {
                        return false;
                    }
                    // Neither cut into another mound's footprint nor
                    // tunnel through the shaft from the moor to the maze.
                    if p.level == CRYPTS {
                        let top = &world.levels[SURFACE];
                        if !field::free(top.zone(p.x, p.y), room.zone)
                            || top.cell(p.x, p.y).is_some_and(|c| {
                                c.structures
                                    .iter()
                                    .any(|&s| world.structure(s).kind == StructureKind::Shaft)
                            })
                        {
                            return false;
                        }
                    } else {
                        let (x, y, w, h) = world.districts()[room.zone as usize - 1].rect;
                        if !(x..x + w).contains(&p.x) || !(y..y + h).contains(&p.y) {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    fn cut(self, world: &mut World, rows: &[String], zone: u16, rng: &mut Rng) {
        for (y, row) in rows.iter().enumerate() {
            for (x, glyph) in row.bytes().enumerate() {
                let p = self.at(x as i32, y as i32);
                let tile = match glyph {
                    b'#' if y == 0 => continue,
                    b'#' => Tile::Wall(WallPiece::Horizontal(0)),
                    b'?' => {
                        let door = world.spawn_structure(StructureKind::SecretDoor, p);
                        world.structures[door.0 as usize].hidden = true;
                        Tile::Doorway
                    }
                    _ => {
                        if glyph == b'*' {
                            world.put(
                                Find::plain(rng.choose(&rules().finds)),
                                ItemLocation::Ground(p),
                            );
                        }
                        Tile::StoneFloor {
                            variant: rng.below_incl(3) as u8,
                        }
                    }
                };
                world.levels[p.level].set_tile(p.x, p.y, tile);
                world.levels[p.level].set_zone(p.x, p.y, zone);
            }
        }
    }
}

fn fit(world: &World, room: &Room, rows: &[String], rng: &mut Rng) -> Option<Site> {
    let (x, y, w, h) = room.rect;
    let width = rows[0].len() as i32;
    // Keep the blind, single-file passages out of the maze's loop network.
    if room.level as usize == MAZE && width == 3 {
        return None;
    }
    let mut sites = Vec::new();
    for (x, y, out, length) in [
        (x, y, (0, -1), w),
        (x + w - 1, y, (1, 0), h),
        (x + w - 1, y + h - 1, (0, 1), w),
        (x, y + h - 1, (-1, 0), h),
    ] {
        let side = Site {
            corner: GridPos::new(room.level as usize, x, y),
            out,
        };
        for k in 0..=length - width {
            let site = Site {
                corner: side.at(k, 0),
                out,
            };
            if site.fits(world, room, rows) {
                sites.push(site);
            }
        }
    }
    (!sites.is_empty()).then(|| rng.choose(&sites))
}

/// Append the doors and finds after all ordinary population, leaving the
/// earlier streams and the IDs of all existing structures and items alone.
pub(crate) fn place(world: &mut World, seed: u64) {
    let r = rules();
    let mut rng = field::stage_rng(seed, "secret-passages");
    let cairns: Vec<_> = world
        .mounds()
        .iter()
        .enumerate()
        .filter(|(i, _)| world.mound_info(*i).is_some_and(|m| m.chambers == 1))
        .map(|(_, (mouth, _))| world.zone_at(*mouth))
        .collect();
    // A single water trap may depend on several connected chambers
    // being sealed. Keep the whole flood basin clear of new openings.
    let flooded: Vec<_> = world
        .traps()
        .iter()
        .filter(|t| t.kind == TrapKind::Water && t.is_armed())
        .filter_map(|t| world.water_room(t.pos))
        .flat_map(|(cells, _)| cells)
        .collect();
    let mut dressed = [false; MAZE + 1];
    for n in 0..world.rooms().len() {
        let room = &world.rooms()[n];
        let level = room.level as usize;
        let chance = match level {
            CRYPTS if cairns.contains(&room.zone) => r.cairn,
            CRYPTS => r.crypt,
            MAZE => r.maze,
            _ => continue,
        };
        if room.zone == 0
            || !rng.percent(chance)
            || world
                .pictures()
                .iter()
                .any(|p| p.level == room.level && (p.x, p.y) == (room.rect.0, room.rect.1))
            || world
                .puzzles
                .iter()
                .any(|p| p.level == room.level && p.room == room.rect)
            || flooded.iter().any(|&p| room.holds(p))
        {
            continue;
        }
        let first = rng.below_incl(r.passages.len() as u32 - 1) as usize;
        for rows in r.passages.iter().cycle().skip(first).take(r.passages.len()) {
            if let Some(site) = fit(world, room, rows, &mut rng) {
                let zone = room.zone;
                site.cut(world, rows, zone, &mut rng);
                dressed[level] = true;
                break;
            }
        }
    }
    for (level, changed) in dressed.into_iter().enumerate() {
        if changed {
            field::dress_walls(world, level);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Background, FieldParams, Interaction};

    #[test]
    fn every_passage_hides_its_find_until_a_door_is_discovered_and_opened() {
        let site = Site {
            corner: GridPos::new(CRYPTS, 2, 6),
            out: (0, -1),
        };
        for rows in &rules().passages {
            let mut w = World::from_rows(
                &[
                    "",
                    "",
                    "",
                    "",
                    "",
                    "",
                    "  #########",
                    "  #@......#",
                    "  #.......#",
                    "  #########",
                ],
                Background::Thief,
                7,
            );
            w.record_room(CRYPTS, (2, 6, 9, 4), 1, false);
            for x in 2..11 {
                for y in 6..10 {
                    w.levels[CRYPTS].set_zone(x, y, 1);
                }
            }
            assert!(site.fits(&w, &w.rooms()[0], rows));
            let streams = (w.rng.clone(), w.play_rng.clone());
            site.cut(&mut w, rows, 1, &mut field::stage_rng(7, "secret-passages"));
            assert_eq!(streams, (w.rng.clone(), w.play_rng.clone()));
            let door = site.at(1, 0);
            let id = w.levels[CRYPTS].cell(door.x, door.y).unwrap().structures[0];
            assert!(w.structure(id).hidden && !w.is_passable(door));
            let reached_find = |w: &World| {
                let map = &w.levels[CRYPTS];
                let reached = field::flood(map, &[(3, 7)], |x, y| {
                    w.is_passable(GridPos::new(CRYPTS, x, y))
                });
                map.cells
                    .iter()
                    .zip(reached)
                    .any(|(c, seen)| seen && !c.items.is_empty())
            };
            assert!(!reached_find(&w));
            assert_eq!(w.find_caches(&mut Vec::new()), 1);
            assert_eq!(w.structure(id).kind, StructureKind::Door);
            assert!(!w.structure(id).hidden && !w.is_passable(door));
            assert!(w.set_open(id, Interaction::Open).1);
            assert!(reached_find(&w));
        }
    }

    #[test]
    fn generated_cairns_and_larger_tombs_have_optional_passages() {
        let mut cairns = 0;
        let mut crypts = 0;
        let mut maze = 0;
        for (seed, profile) in [(7, "cairn_scatter"), (19, "maze_field")] {
            let params = FieldParams {
                profile: profile.into(),
                ..FieldParams::default()
            };
            let w = field::generate(seed, &params);
            assert_eq!(crate::validate::validate(&w, &params), Vec::<String>::new());
            // Before opening any new doors, a looter coming down the
            // ordinary stairs must be able to stand by each one.
            let added = w
                .structures
                .iter()
                .rev()
                .take_while(|s| s.kind == StructureKind::SecretDoor)
                .count();
            let first = w.structures.len() - added;
            let mut floors = Vec::new();
            for level in [CRYPTS, MAZE] {
                let map = &w.levels[level];
                let stairs = if level == CRYPTS {
                    w.mounds().iter().map(|(p, _)| (p.x, p.y)).collect()
                } else {
                    crate::validate::ways_down(&w)
                };
                floors.push(field::flood(map, &stairs, |x, y| {
                    map.cell(x, y).is_some_and(|c| {
                        (c.tile.is_walkable() || matches!(c.tile, Tile::Water { .. }))
                            && c.structures.iter().all(|s| (s.0 as usize) < first)
                    })
                }));
            }
            for st in &w.structures[first..] {
                assert!(st.hidden && !w.is_passable(st.pos));
                assert!(w.picture_at(st.pos).is_none());
                let p = st.pos;
                let map = &w.levels[p.level];
                assert!(
                    [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .into_iter()
                        .any(|(dx, dy)| {
                            let near = p.offset(dx, dy);
                            floors[p.level - CRYPTS][field::index(map, near.x, near.y)]
                                && w.is_passable(near)
                        }),
                    "unreachable door at {p:?}"
                );
                if st.pos.level == MAZE {
                    maze += 1;
                } else {
                    let zone = w.zone_at(st.pos);
                    let i = w
                        .mounds()
                        .iter()
                        .position(|(p, _)| w.zone_at(*p) == zone)
                        .unwrap();
                    if w.mound_info(i).unwrap().chambers == 1 {
                        cairns += 1;
                    } else {
                        crypts += 1;
                    }
                }
            }
        }
        assert!(
            cairns > 0 && crypts > 0 && maze > 0,
            "{cairns}, {crypts}, {maze}"
        );
    }
}
