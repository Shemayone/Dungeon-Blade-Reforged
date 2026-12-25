//! What grows and lies low on the open country, under the trees and
//! between them: fern and berry bushes, mushrooms, dead branches, cotton
//! grass, reeds, and the crops of the farms. All of it is walked over.
//!
//! None of it is kept. What is on a tile follows from the tile, from what
//! stands round it and from its place on the sheet of the whole country
//! (`ground.rs`), so it is there on ground that was walked before there
//! was any, and the front end and the rules always see the same.

use crate::field::SURFACE;
use crate::geom::GridPos;
use crate::ground::{self, chance, crop_at, log_way, place_of, roll, swell, trodden, Crop, Place};
use crate::tile::{Cover, Growth, Tile};
use crate::world::World;

/// The rows of `surface/undergrowth.png`, in this order.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Under {
    Fern,
    Bilberry,
    Crowberry,
    Cloudberry,
    Cep,
    Toadstool,
    Twigs,
    Flowers,
    Tussock,
    Reeds,
    Lilies,
    MossStone,
    Thistle,
    Cotton,
    Leaves,
    Nettle,
    Antler,
    Bones,
}

impl Under {
    pub const ALL: [Under; 18] = [
        Under::Fern,
        Under::Bilberry,
        Under::Crowberry,
        Under::Cloudberry,
        Under::Cep,
        Under::Toadstool,
        Under::Twigs,
        Under::Flowers,
        Under::Tussock,
        Under::Reeds,
        Under::Lilies,
        Under::MossStone,
        Under::Thistle,
        Under::Cotton,
        Under::Leaves,
        Under::Nettle,
        Under::Antler,
        Under::Bones,
    ];
}

/// What stands round a tile, as far as the low growth asks.
struct Round {
    needles: u32,
    leaves: u32,
    /// Tiles to the nearest open water and to the nearest mire, 3 for
    /// anything farther.
    water: i32,
    mire: i32,
}

/// How many tiles off the land is listened to.
const HEARD: i32 = 5;

/// What can be heard of the land itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LandSound {
    Water,
    Wood,
    Marsh,
    Heights,
    Farm,
}

impl World {
    /// The seed of the land and the place of a tile on the sheet of the
    /// country, if it is open country with nothing built on it.
    pub(crate) fn open_place(&self, at: GridPos) -> Option<(u64, Place)> {
        let h = self.hexagon()?;
        if !self.on_open_land(at) || self.village_tile(at).is_some() {
            return None;
        }
        Some((self.region.as_ref()?.seed, place_of(h, at.x, at.y)))
    }

    /// What the open country round a tile sounds like, or nothing on plain
    /// moor and wherever people have built.
    pub fn land_sound(&self, at: GridPos) -> Option<LandSound> {
        let (_, place) = self.open_place(at)?;
        let level = &self.levels[SURFACE];
        let (mut water, mut trees) = (0, 0);
        for y in at.y - HEARD..=at.y + HEARD {
            for x in at.x - HEARD..=at.x + HEARD {
                match level.tile(x, y) {
                    Tile::Water { .. } => water += 1,
                    tile if tile.growth().is_some_and(|g| g.is_tree()) => trees += 1,
                    _ => {}
                }
            }
        }
        // The brook is heard over everything, and the wood over the land.
        if water >= 6 {
            return Some(LandSound::Water);
        }
        match ground::key_at(place) {
            Some("marsh") => Some(LandSound::Marsh),
            Some("mountains") => Some(LandSound::Heights),
            _ if trees >= 8 => Some(LandSound::Wood),
            Some("hills") => Some(LandSound::Heights),
            Some("farmland") => Some(LandSound::Farm),
            _ => None,
        }
    }

    /// Whether a path runs over a tile that the wild animals have trodden,
    /// or a household.
    pub fn on_game_trail(&self, at: GridPos) -> bool {
        if self.on_a_lane(at) {
            return matches!(self.levels[SURFACE].tile(at.x, at.y), Tile::Grass { .. });
        }
        self.open_place(at).is_some_and(|(seed, place)| {
            matches!(self.levels[SURFACE].tile(at.x, at.y), Tile::Grass { .. })
                && match ground::key_at(place) {
                    Some("farmland") => false,
                    Some("marsh") => trodden(seed, place) || log_way(seed, place),
                    _ => trodden(seed, place),
                }
        })
    }

    /// Whether a tile is on the way a household goes every day.
    pub fn on_a_lane(&self, at: GridPos) -> bool {
        at.level == SURFACE && self.yard.lanes.contains(&(at.x, at.y))
    }

    /// Whether a tile is one of the logs laid over the marsh.
    pub fn on_the_logs(&self, at: GridPos) -> bool {
        at.level == SURFACE && matches!(self.levels[SURFACE].tile(at.x, at.y), Tile::Boards { .. })
    }

    /// What is sown on a tile of ploughed land.
    pub fn crop_on(&self, at: GridPos) -> Option<Crop> {
        let (seed, place) = self.open_place(at)?;
        let sown = self.levels[SURFACE].tile(at.x, at.y).cover() == Some(Cover::Plough);
        // What was pulled up leaves bare earth.
        (sown && !self.picked_bare(at)).then(|| crop_at(seed, place))?
    }

    /// What grows or lies low on a tile, and which of its looks it has.
    pub fn undergrowth(&self, at: GridPos) -> Option<(Under, u8)> {
        let (seed, place) = self.open_place(at)?;
        let level = &self.levels[SURFACE];
        let cell = level.cell(at.x, at.y)?;
        if !cell.structures.is_empty() {
            return None;
        }
        let what = under(seed, place, cell.tile, &round(level, at))?;
        // What was picked has to grow again; the rest of the bush stands.
        if self.picked_bare(at) {
            return None;
        }
        Some((what, (roll(seed, 60, place.0, place.1) % 4) as u8))
    }

    /// What grows low on the moor round the camp. It is only to be looked
    /// at: whoever lives there has long picked it over.
    pub fn camp_undergrowth(&self, at: GridPos) -> Option<(Under, u8)> {
        if self.camp_tile(at) != Some(' ') {
            return None;
        }
        let level = &self.levels[at.level];
        let place = crate::camp_land::place_of(at.x, at.y);
        let seed = self.country_seed();
        let what = under(
            seed,
            place,
            level.cell(at.x, at.y)?.tile,
            &round(level, at),
        )?;
        Some((what, (roll(seed, 60, place.0, place.1) % 4) as u8))
    }
}

fn round(level: &crate::map::Level, at: GridPos) -> Round {
    let mut r = Round {
        needles: 0,
        leaves: 0,
        water: 3,
        mire: 3,
    };
    for dy in -2i32..=2 {
        for dx in -2i32..=2 {
            if !level.in_bounds(at.x + dx, at.y + dy) {
                continue;
            }
            let far = dx.abs().max(dy.abs());
            match level.tile(at.x + dx, at.y + dy) {
                Tile::Water { .. } => r.water = r.water.min(far),
                Tile::Bog { .. } | Tile::Boards { .. } => r.mire = r.mire.min(far),
                t => match t.growth() {
                    Some(Growth::Pine | Growth::Fir | Growth::Young) => r.needles += 1,
                    Some(Growth::Oak | Growth::Birch | Growth::Rowan | Growth::Willow) => {
                        r.leaves += 1
                    }
                    _ => {}
                },
            }
        }
    }
    r
}

fn under(seed: u64, (x, y): Place, tile: Tile, near: &Round) -> Option<Under> {
    let lot = chance(seed, 61, x, y);
    // Each kind has places it likes, a stone's throw across.
    let bed = |salt, cell| swell(seed, salt, cell, x, y);
    match tile {
        Tile::Water { deep } => {
            return match () {
                _ if near.mire <= 2 && lot < 0.3 => Some(Under::Reeds),
                _ if bed(62, 14) > 0.62 && lot < if deep { 0.16 } else { 0.4 } => {
                    Some(if deep || lot < 0.12 {
                        Under::Lilies
                    } else {
                        Under::Reeds
                    })
                }
                _ => None,
            };
        }
        Tile::Bog { .. } => {
            return match () {
                _ if bed(63, 15) > 0.58 && lot < 0.42 => Some(Under::Cotton),
                _ if bed(64, 12) > 0.66 && lot < 0.36 => Some(Under::Reeds),
                _ if lot < 0.05 => Some(Under::Tussock),
                _ => None,
            };
        }
        Tile::Grass { .. } => {}
        _ => return None,
    }
    if trodden(seed, (x, y)) || ground::key_at((x, y)) == Some("marsh") && log_way(seed, (x, y)) {
        return None;
    }
    let cover = tile.cover();
    if cover == Some(Cover::Plough) {
        // What the plough turned up and what came in from the hedge.
        return match lot {
            _ if crop_at(seed, (x, y)).is_some() => None,
            ..0.014 => Some(Under::MossStone),
            ..0.03 => Some(Under::Thistle),
            ..0.05 => Some(Under::Tussock),
            _ => None,
        };
    }
    if near.water == 1 && lot < 0.16 {
        return Some(if lot < 0.1 {
            Under::Reeds
        } else {
            Under::MossStone
        });
    }
    let rare = roll(seed, 65, x, y) % 4000;
    let key = ground::key_at((x, y)).unwrap_or("moor");
    if rare < 2 {
        return Some(Under::Bones);
    }
    if rare < 4 && matches!(key, "pines" | "oaks" | "hills") {
        return Some(Under::Antler);
    }
    if near.mire <= 2 && bed(66, 18) > 0.6 && lot < 0.3 {
        return Some(Under::Cloudberry);
    }
    let first = |kinds: &[(Under, f32)]| {
        let mut left = lot;
        kinds.iter().find_map(|&(what, share)| {
            left -= share;
            (left < 0.).then_some(what)
        })
    };
    // The share of a bed that a patch of something takes up.
    let patch = |salt, cell, from: f32, share: f32| {
        if bed(salt, cell) > from {
            share
        } else {
            0.
        }
    };
    if near.needles + near.leaves > 0 {
        let needles = near.needles >= near.leaves;
        let berries = if needles { 0.58 } else { 0.72 };
        return first(&[
            (Under::Twigs, 0.035),
            (Under::Cep, patch(67, 12, 0.7, 0.05)),
            (
                Under::Toadstool,
                if near.leaves > 0 { 0.012 } else { 0.004 },
            ),
            (Under::Bilberry, patch(68, 22, berries, 0.34)),
            (
                Under::Fern,
                patch(69, 20, if needles { 0.6 } else { 0.42 }, 0.34),
            ),
            (Under::MossStone, 0.02),
            (Under::Nettle, patch(72, 16, 0.74, 0.2)),
            (Under::Leaves, if needles { 0.05 } else { 0.13 }),
        ]);
    }
    match (key, cover) {
        (_, Some(Cover::Heather)) => first(&[
            (Under::Crowberry, patch(73, 17, 0.6, 0.28)),
            (Under::MossStone, 0.02),
            (Under::Tussock, 0.04),
        ]),
        (_, Some(Cover::Sedge | Cover::Peat)) => first(&[
            (Under::Cotton, patch(63, 15, 0.62, 0.2)),
            (Under::Tussock, 0.09),
        ]),
        (_, Some(Cover::Bracken)) => first(&[(Under::Fern, 0.1), (Under::Twigs, 0.012)]),
        ("meadow" | "farmland", _) => first(&[
            (Under::Flowers, 0.02 + patch(74, 19, 0.52, 0.24)),
            (Under::Nettle, patch(72, 16, 0.78, 0.18)),
            (Under::Thistle, 0.012),
            (Under::Tussock, 0.02),
        ]),
        ("mountains", _) => first(&[
            (Under::MossStone, 0.05),
            (Under::Crowberry, patch(73, 17, 0.72, 0.18)),
            (Under::Flowers, patch(74, 19, 0.6, 0.12)),
            (Under::Tussock, 0.05),
        ]),
        _ => first(&[
            (Under::Tussock, 0.05 + patch(75, 21, 0.55, 0.12)),
            (Under::Flowers, patch(74, 19, 0.74, 0.12)),
            (Under::Thistle, 0.006),
            (Under::MossStone, 0.014),
            (Under::Crowberry, patch(73, 17, 0.74, 0.14)),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::country::map;
    use crate::geom::Dir8;
    use crate::region::MemoryShelf;
    use crate::wild;
    use std::collections::BTreeSet;

    /// A looter down on the first dry hexagon of a kind of ground.
    fn on(key: &str) -> World {
        let m = map();
        let h = m
            .hexes()
            .find(|h| m.ground(*h).key == key && !m.is_place(*h) && !m.on_road(*h))
            .unwrap();
        let mut w = wild::tests::abroad(7, h);
        wild::enter(&mut w, &mut MemoryShelf::default(), &mut |_| {}).unwrap();
        w
    }

    fn all(w: &World) -> impl Iterator<Item = GridPos> {
        let (width, height) = (w.levels[SURFACE].width, w.levels[SURFACE].height);
        (0..width * height).map(move |n| GridPos::new(SURFACE, n % width, n / width))
    }

    #[test]
    fn every_kind_of_ground_can_be_heard() {
        for (key, own) in [
            ("oaks", LandSound::Wood),
            ("pines", LandSound::Wood),
            ("marsh", LandSound::Marsh),
            ("mountains", LandSound::Heights),
            ("farmland", LandSound::Farm),
        ] {
            let w = on(key);
            let heard: Vec<LandSound> = all(&w)
                .filter(|p| (p.x + p.y * 7) % 101 == 0)
                .filter_map(|p| w.land_sound(p))
                .collect();
            let mine = heard.iter().filter(|s| **s == own).count();
            assert!(mine * 2 > heard.len(), "{key}: {mine} of {}", heard.len());
        }
        let mut w = crate::field::roll_field_for_test(7);
        w.player_mut().pos.level = 1;
        assert_eq!(w.land_sound(w.player().pos), None);
    }

    #[test]
    fn every_kind_of_ground_has_a_growth_of_its_own() {
        let mut met = BTreeSet::new();
        for (key, must) in [
            ("pines", vec![Under::Bilberry, Under::Fern, Under::Twigs]),
            ("oaks", vec![Under::Fern, Under::Leaves, Under::Twigs]),
            (
                "marsh",
                vec![Under::Cotton, Under::Reeds, Under::Cloudberry],
            ),
            ("meadow", vec![Under::Flowers]),
            ("moor", vec![Under::Tussock, Under::Crowberry]),
        ] {
            let w = on(key);
            let here: Vec<(GridPos, Under)> = all(&w)
                .filter_map(|p| Some((p, w.undergrowth(p)?.0)))
                .collect();
            let kinds: BTreeSet<Under> = here.iter().map(|(_, u)| *u).collect();
            for kind in must {
                assert!(kinds.contains(&kind), "{kind:?} in the {key}");
            }
            let share = here.len() * 100 / (ground::WIDTH * ground::HEIGHT) as usize;
            assert!((2..45).contains(&share), "{key}: {share} in a hundred");
            for (p, kind) in here {
                let tile = w.levels[SURFACE].tile(p.x, p.y);
                let wet = matches!(tile, Tile::Water { .. });
                assert!(!wet || matches!(kind, Under::Reeds | Under::Lilies));
                assert!(kind != Under::Lilies || wet);
                assert!(!w.on_game_trail(p), "a path is bare");
                met.insert(kind);
            }
        }
        assert!(met.len() >= Under::ALL.len() - 1, "{met:?}");
    }

    #[test]
    fn a_path_of_the_deer_is_as_quick_as_the_open_moor() {
        let w = on("pines");
        let trail: Vec<GridPos> = all(&w).filter(|p| w.on_game_trail(*p)).collect();
        assert!((150..6000).contains(&trail.len()), "{}", trail.len());
        assert_eq!(w.wild_pace(trail[0]), 100);
        let beside = all(&w)
            .find(|p| !w.on_game_trail(*p) && w.on_open_land(*p))
            .unwrap();
        assert!(w.wild_pace(beside) > 300);
    }

    #[test]
    fn logs_lie_over_the_marsh_and_nowhere_else() {
        let w = on("marsh");
        let logs: Vec<GridPos> = all(&w).filter(|p| w.on_the_logs(*p)).collect();
        assert!((60..3000).contains(&logs.len()), "{}", logs.len());
        let way = |p: GridPos| w.on_the_logs(p) || w.on_game_trail(p);
        let step = |p: GridPos, d: &Dir8| p.offset(d.delta().0, d.delta().1);
        let joined = logs
            .iter()
            .filter(|p| Dir8::ALL[..4].iter().any(|d| way(step(**p, d))))
            .count();
        assert!(joined * 100 > logs.len() * 97, "{joined} of {}", logs.len());
        for p in &logs {
            assert!(w.levels[SURFACE].tile(p.x, p.y).is_walkable());
            assert_eq!(w.wild_pace(*p), 100, "no harder than the open moor");
            assert!(w.undergrowth(*p).is_none());
        }
        // They lead over what nobody could have crossed.
        let mire = |p: GridPos| !w.levels[SURFACE].tile(p.x, p.y).is_walkable();
        let over = logs
            .iter()
            .filter(|p| Dir8::ALL.iter().filter(|d| mire(step(**p, d))).count() >= 4);
        assert!(over.count() * 2 > logs.len());
        for key in ["moor", "pines", "hills"] {
            let w = on(key);
            assert!(all(&w).filter(|p| w.on_the_logs(*p)).count() < 200, "{key}");
        }
    }

    #[test]
    fn nothing_grows_wild_in_the_furrows() {
        let w = on("farmland");
        let mut crops = BTreeSet::new();
        for p in all(&w) {
            if let Some(crop) = w.crop_on(p) {
                crops.insert(format!("{crop:?}"));
                assert!(w.undergrowth(p).is_none());
            }
        }
        assert!(crops.len() >= 3, "{crops:?}");
        // The strips lie apart, with grass at their ends and between them.
        let ploughed = |p: GridPos| w.levels[SURFACE].tile(p.x, p.y).cover() == Some(Cover::Plough);
        for p in all(&w).filter(|p| ploughed(*p)) {
            let deep = (0..9).take_while(|d| ploughed(p.offset(0, *d))).count();
            assert!(deep <= 8, "no field without a balk: {p:?}");
        }
    }
}
