//! Wall caches, passages and sealed rooms beside ordinary burial chambers.
//! Existing ways, including every stair and vault entrance, stay intact.
use crate::data::pick;
use crate::field::{self, CRYPTS, SURFACE};
use crate::loot::{self, Burial, Lying, Rank, TombState};
use crate::maze::MAZE;
use crate::rng::Rng;
use crate::tile::WallPiece;
use crate::{
    ActorKind, Find, GridPos, ItemKind, ItemLocation, Make, Room, StructureKind, Tile, TrapKind,
    World,
};
use std::sync::OnceLock;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Chances {
    stone: u32,
    niche: u32,
    chamber: u32,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Discoveries {
    cairn: Chances,
    crypt: Chances,
    maze: Chances,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    cairn: u32,
    crypt: u32,
    maze: u32,
    finds: Vec<ItemKind>,
    passages: Vec<Vec<String>>,
    discoveries: Discoveries,
    stone: Vec<(ItemKind, u32)>,
    silver: (i32, i32),
    offerings: Vec<(ItemKind, u32)>,
    precious: u32,
    chamber: Vec<String>,
    burials: Vec<(Rank, u32)>,
    guarded: u32,
    trapped: u32,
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
        let d = &r.discoveries;
        for c in [&d.cairn, &d.crypt, &d.maze] {
            assert!(c.stone + c.niche + c.chamber <= 100);
        }
        assert!(r.guarded + r.trapped <= 100 && r.precious <= 100);
        assert!(r.silver.0 > 0 && r.silver.0 <= r.silver.1 && r.silver.1 <= 100);
        assert!(r.burials.iter().any(|(_, w)| *w > 0));
        for table in [&r.stone, &r.offerings] {
            assert!(table.iter().any(|(_, w)| *w > 0));
            assert!(table.iter().all(|(item, _)| {
                let (w, h) = item.grid_size();
                w <= 2 && h <= 2
            }));
        }
        let layout = r.chamber.concat();
        for mark in ['?', 'S', 'G'] {
            assert_eq!(layout.matches(mark).count(), 1);
        }
        for rows in r.passages.iter().chain([&r.chamber]) {
            assert!(rows.len() >= 3 && rows[0].contains('?'));
            for (y, row) in rows.iter().enumerate() {
                assert!(row.len() == rows[0].len() && row.starts_with('#') && row.ends_with('#'));
                assert!(row.bytes().all(|ch| match ch {
                    b'#' => true,
                    b'?' => y == 0,
                    b'.' | b'*' => y > 0 && y + 1 < rows.len(),
                    b'S' | b'G' => rows == &r.chamber && y > 0 && y + 1 < rows.len(),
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

    fn clear_face(self, world: &World, x: i32) -> bool {
        let map = &world.levels[self.corner.level];
        let wall = self.at(x, 0);
        let inside = self.at(x, -1);
        map.cell(wall.x, wall.y).is_some_and(|c| !c.has_entities())
            && map.cell(inside.x, inside.y).is_some_and(|c| {
                matches!(c.tile, Tile::StoneFloor { .. } | Tile::EarthFloor)
                    && c.structures.is_empty()
            })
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
                    if glyph == b'?' && !self.clear_face(world, x as i32) {
                        return false;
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

    fn chamber(self, world: &mut World, n: usize, rng: &mut Rng) {
        let r = rules();
        let tier = world.room_tier(n);
        let zone = world.rooms()[n].zone;
        self.cut(world, &r.chamber, zone, rng);
        let mark = |glyph| {
            r.chamber
                .iter()
                .enumerate()
                .find_map(|(y, row)| row.find(glyph).map(|x| self.at(x as i32, y as i32)))
                .unwrap()
        };
        let tomb = world.spawn_structure(StructureKind::Sarcophagus, mark('S'));
        let mut burial = Burial::new(pick(rng, &r.burials), tier, TombState::SealedDry);
        // Even in a plundered mound the seal held. Do not reroll this
        // coffin as robbed or draw a second hazard from the ordinary table.
        let roll = rng.below_incl(99);
        burial.lying = Some(if roll < r.guarded {
            world.spawn_actor(ActorKind::BoneWalker, mark('G'));
            Lying::Quiet
        } else if roll < r.guarded + r.trapped
            && world
                .burial_profile_at(mark('S'))
                .is_none_or(|p| p.hazards != crate::burials::Hazards::Clear)
        {
            world.attach_trap(TrapKind::Crossbow, tomb, tier.min(3));
            Lying::TrappedLid
        } else {
            Lying::Quiet
        });
        world.bury(tomb, burial);
    }

    fn wall_cache(self, world: &mut World, kind: StructureKind, rng: &mut Rng) {
        let r = rules();
        let id = world.spawn_structure(kind, self.at(1, 0));
        let st = &mut world.structures[id.0 as usize];
        st.hidden = true;
        let storage = st.container.unwrap();
        let find = if kind == StructureKind::Niche {
            let make = if rng.percent(r.precious) {
                Make::Silver
            } else {
                Make::Copper
            };
            Find::made(pick(rng, &r.offerings), make)
        } else {
            match pick(rng, &r.stone) {
                ItemKind::Coins => loot::coins(rng.range(r.silver.0, r.silver.1))[0],
                item if item.has_make() => Find::made(item, Make::Bronze),
                item => Find::plain(item),
            }
        };
        // A hidden find must fit in the recess. Never spill onto the floor.
        world
            .put(find, ItemLocation::Container(storage))
            .expect("wall cache fits");
    }
}

fn fit(room: &Room, width: i32, rng: &mut Rng, usable: impl Fn(Site) -> bool) -> Option<Site> {
    let (x, y, w, h) = room.rect;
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
            if usable(site) {
                sites.push(site);
            }
        }
    }
    (!sites.is_empty()).then(|| rng.choose(&sites))
}

fn discover(world: &mut World, n: usize, chances: &Chances, rng: &mut Rng) -> bool {
    let roll = rng.below_incl(99);
    let room = &world.rooms()[n];
    let walls = chances.stone + chances.niche;
    if roll < walls {
        let map = &world.levels[room.level as usize];
        let site = fit(room, 3, rng, |site| {
            // A recess needs one unoccupied block, clear of doors and corners.
            site.clear_face(world, 1)
                && (0..3).all(|x| {
                    let wall = site.at(x, 0);
                    world.zone_at(wall) == room.zone
                        && matches!(map.tile(wall.x, wall.y), Tile::Wall(_))
                })
        });
        if let Some(site) = site {
            let kind = if roll < chances.stone {
                StructureKind::Flagstone
            } else {
                StructureKind::Niche
            };
            site.wall_cache(world, kind, rng);
        }
    } else if roll < walls + chances.chamber {
        let rows = &rules().chamber;
        if let Some(site) = fit(room, rows[0].len() as i32, rng, |s| {
            s.fits(world, room, rows)
        }) {
            site.chamber(world, n, rng);
            return true;
        }
    }
    false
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
    let mut eligible = Vec::new();
    for n in 0..world.rooms().len() {
        let room = &world.rooms()[n];
        let level = room.level as usize;
        let (chance, discoveries) = match level {
            CRYPTS if cairns.contains(&room.zone) => (r.cairn, &r.discoveries.cairn),
            CRYPTS => (r.crypt, &r.discoveries.crypt),
            MAZE if !world.districts().is_empty() && world.sunk_here().is_none() => {
                (r.maze, &r.discoveries.maze)
            }
            _ => continue,
        };
        let passage = room.zone != 0 && rng.percent(chance);
        if room.zone == 0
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
        eligible.push((n, level, discoveries));
        if !passage {
            continue;
        }
        let first = rng.below_incl(r.passages.len() as u32 - 1) as usize;
        for rows in r.passages.iter().cycle().skip(first).take(r.passages.len()) {
            let width = rows[0].len() as i32;
            // Keep blind, single-file passages out of the maze's loop network.
            if level == MAZE && width == 3 {
                continue;
            }
            if let Some(site) = fit(room, width, &mut rng, |s| s.fits(world, room, rows)) {
                let zone = room.zone;
                site.cut(world, rows, zone, &mut rng);
                dressed[level] = true;
                break;
            }
        }
    }
    // Fit old passages first. Discoveries cannot take their space, consume
    // their random rolls or change the IDs of their doors and loose finds.
    let mut rng = field::stage_rng(seed, "hidden-burials");
    for (n, level, chances) in eligible {
        dressed[level] |= discover(world, n, chances, &mut rng);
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
    fn the_sealed_coffin_has_at_most_one_of_a_guard_and_a_live_lid_trap() {
        let site = Site {
            corner: GridPos::new(CRYPTS, 2, 6),
            out: (0, -1),
        };
        let mut seen = [false; 3];
        for seed in 0..64 {
            let mut w = World::from_rows(
                &["", "", "", "", "", "", "  #####", "  #.@.#", "  #####"],
                Background::Thief,
                seed,
            );
            w.record_room(CRYPTS, (2, 6, 5, 3), 1, false);
            site.chamber(&mut w, 0, &mut Rng::new(seed));
            let door = site.at(2, 0);
            let grave = site.at(2, 2);
            let id = w.levels[CRYPTS].cell(door.x, door.y).unwrap().structures[0];
            let tomb = w.levels[CRYPTS].cell(grave.x, grave.y).unwrap().structures[0];
            let burial = w.structure(tomb).burial.unwrap();
            let guard = w.actor_at(site.at(3, 3));
            let trap = w.traps().iter().any(|t| t.on == Some(tomb) && t.is_armed());
            assert!(!(guard.is_some() && trap));
            assert_eq!(trap, burial.lying == Some(Lying::TrappedLid));
            if let Some(guard) = guard {
                assert_eq!(w.actor(guard).kind, ActorKind::BoneWalker);
            }
            seen[usize::from(guard.is_some()) + 2 * usize::from(trap)] = true;
            w.refresh_sight();
            assert!(!w.is_visible(grave) && !w.is_passable(door));
            assert_eq!(w.find_caches(&mut Vec::new()), 1);
            assert!(w.set_open(id, Interaction::Open).1);
            assert!(w.is_passable(door) && w.is_passable(site.at(2, 1)));
            if seen.iter().all(|&s| s) {
                break;
            }
        }
        assert_eq!(seen, [true; 3]);
    }

    #[test]
    fn generated_cairns_and_larger_tombs_have_optional_passages() {
        let mut cairns = 0;
        let mut crypts = 0;
        let mut maze = 0;
        let mut caches = [[0; 3]; 2];
        for (seed, profile) in [(7, "cairn_scatter"), (19, "maze_field")] {
            let params = FieldParams {
                profile: profile.into(),
                ..FieldParams::default()
            };
            let mut w = field::before_secrets(seed, &params, &mut |_| {});
            let first = w.structures.len();
            let streams = (w.rng.clone(), w.play_rng.clone());
            place(&mut w, seed);
            assert_eq!(streams, (w.rng.clone(), w.play_rng.clone()));
            assert_eq!(crate::validate::validate(&w, &params), Vec::<String>::new());
            // Before opening any new doors, a looter coming down the
            // ordinary stairs must be able to stand by each one.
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
                if st.kind == StructureKind::Sarcophagus {
                    let p = st.pos;
                    let map = &w.levels[p.level];
                    let burial = st.burial.unwrap();
                    assert_eq!(burial.state, TombState::SealedDry);
                    assert!(!floors[p.level - CRYPTS][field::index(map, p.x, p.y)]);
                    assert!(matches!(
                        burial.lying,
                        Some(Lying::Quiet | Lying::TrappedLid)
                    ));
                    assert_eq!(
                        burial.lying == Some(Lying::TrappedLid),
                        w.traps()
                            .iter()
                            .any(|t| t.pos == p && t.is_armed() && t.kind == TrapKind::Crossbow)
                    );
                    caches[p.level - CRYPTS][2] += 1;
                    continue;
                }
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
                    "unreachable discovery at {p:?}"
                );
                if st.kind != StructureKind::SecretDoor {
                    assert!(matches!(
                        st.kind,
                        StructureKind::Niche | StructureKind::Flagstone
                    ));
                    assert!(matches!(map.tile(p.x, p.y), Tile::Wall(_)));
                    assert!(!w.container(st.container.unwrap()).is_empty());
                    assert!(map.cell(p.x, p.y).unwrap().items.is_empty());
                    caches[p.level - CRYPTS][usize::from(st.kind == StructureKind::Niche)] += 1;
                } else if st.pos.level == MAZE {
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
        assert!(
            caches.iter().flatten().all(|&count| count > 0),
            "{caches:?}"
        );
    }
}
