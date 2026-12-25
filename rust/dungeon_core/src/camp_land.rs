//! The land the camp stands on. The camp is the middle of its own hexagon
//! of the country: a smaller hexagon of ground, drawn in letters in
//! `data/camp.ron`, and round it and between its outlying tents the moor as
//! the country has it there. North of it lies the bog that nobody has yet
//! needed a palisade against.

use std::sync::{Arc, Mutex};

use crate::country::map;
use crate::data::data;
use crate::geom::GridPos;
use crate::ground::{chance, middle, swell, Place, Sheet};
use crate::tile::Tile;
use crate::world::World;

/// The tile of the camp's map that lies on the middle of its hexagon.
pub const HEART: (i32, i32) = (98, 77);

/// Tiles of the country seen past the last ground of the camp.
const RIM: i32 = 14;

/// The camp's map, in tiles.
pub fn size() -> (i32, i32) {
    let rows = &data().camp.map;
    (rows[0].len() as i32, rows.len() as i32)
}

/// Where a tile of the camp's map lies in the country.
pub fn place_of(x: i32, y: i32) -> Place {
    let (a, b) = middle(map().camp());
    (a + x - HEART.0, b + y - HEART.1)
}

/// Where a place of the country lies on the camp's map, on it or off.
pub fn tile_of(at: Place) -> (i32, i32) {
    let (a, b) = middle(map().camp());
    (at.0 - a + HEART.0, at.1 - b + HEART.1)
}

/// Whether a tile of the camp's map is the camp's own ground: past that the
/// open country begins.
pub fn inside(x: i32, y: i32) -> bool {
    let (w, h) = size();
    let across = h - 2 * RIM;
    let (dx, dy) = ((2 * x + 1 - w).abs(), (2 * y + 1 - h).abs());
    dy < across && 3 * dx + 2 * dy < 4 * across
}

/// How far into the bog behind the camp a place lies: nothing outside it, and
/// 1 where it is wettest.
pub(crate) fn bog(seed: u64, at: Place) -> f32 {
    let (a, b) = middle(map().camp());
    let (dx, dy) = ((at.0 - a) as f32, (at.1 - b) as f32);
    if dx.abs() > 180. || !(-172. ..12.).contains(&dy) {
        return 0.;
    }
    // It lies straight behind the camp and draws in round its ends.
    let shore = -29.
        + (swell(seed, 90, 17, at.0, at.1) - 0.5) * 12.
        + ((dx.abs() - 60.) * 0.3).clamp(0., 22.);
    let round = (dx / 170.).powi(2)
        + ((dy + 62.) / 104.).powi(2)
        + (swell(seed, 91, 31, at.0, at.1) - 0.5) * 0.5;
    if dy >= shore || round >= 1. {
        return 0.;
    }
    ((shore - dy) / 14.).min((1. - round) * 4.).clamp(0.05, 1.)
}

struct Painted {
    seed: u64,
    tiles: Arc<Vec<Tile>>,
}

/// The land the camp stands on, of the country last asked for: every field
/// has the same camp behind it.
static LAST: Mutex<Vec<Painted>> = Mutex::new(Vec::new());

fn land(seed: u64) -> Arc<Vec<Tile>> {
    let mut kept = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = kept.iter().find(|p| p.seed == seed) {
        return p.tiles.clone();
    }
    let tiles = Arc::new(Sheet::new(seed, place_of(0, 0), size()).tiles());
    if kept.len() >= 4 {
        kept.remove(0);
    }
    kept.push(Painted {
        seed,
        tiles: tiles.clone(),
    });
    tiles
}

/// A tile of the camp's map as its letter has it. A blank is the country's.
fn drawn(letter: u8, country: Tile, at: Place, seed: u64) -> Tile {
    match letter {
        b' ' => country,
        b',' => Tile::Path,
        _ => Tile::Grass {
            variant: (chance(seed, 92, at.0, at.1) * 21.) as u8,
        },
    }
}

impl World {
    /// The seed of the country this world lies in.
    pub(crate) fn country_seed(&self) -> u64 {
        self.region.as_ref().map_or(0, |r| r.seed)
    }

    /// Lays the ground of the camp: the letters of its map, and the country
    /// between and round them. Done again when a field comes to know which
    /// country it lies in.
    pub(crate) fn lay_camp_ground(&mut self) {
        let Some(level) = self.camp.level else {
            return;
        };
        let seed = self.country_seed();
        let country = land(seed);
        let (w, h) = size();
        for y in 0..h {
            let row = data().camp.map[y as usize].as_bytes();
            for x in 0..w {
                let tile = country[(y * w + x) as usize];
                let tile = drawn(row[x as usize], tile, place_of(x, y), seed);
                self.levels[level].set_tile(x, y, tile);
            }
        }
        for (x, y) in self.camp_road(level) {
            self.levels[level].set_tile(x, y, Tile::Path);
        }
    }

    /// From the end of the main street to the road of the country, which
    /// never runs quite where the map has it.
    fn camp_road(&self, level: usize) -> Vec<(i32, i32)> {
        let (w, h) = size();
        let rows = &data().camp.map;
        let street = (0..h * w)
            .map(|n| (n % w, n / w))
            .filter(|(x, y)| {
                (HEART.0..HEART.0 + 24).contains(x) && rows[*y as usize].as_bytes()[*x as usize] == b','
            })
            .max_by_key(|(_, y)| *y);
        let Some((x, y)) = street else {
            return Vec::new();
        };
        let to = (0..w)
            .filter(|a| {
                self.levels[level].tile(*a, y + 5) == Tile::Path
                    && rows[y as usize + 5].as_bytes()[*a as usize] == b' '
            })
            .min_by_key(|a| (a - x).abs())
            .unwrap_or(x);
        (0..=5)
            .flat_map(|n| {
                let at = x + (to - x) * n / 5;
                (at - 1..=at + 1).map(move |a| (a, y + n))
            })
            .collect()
    }

    /// What the trade sign on a tile shows.
    pub fn sign_at(&self, at: GridPos) -> Option<crate::camp::Face> {
        (Some(at.level) == self.camp.level)
            .then(|| data().camp.signs.iter().find(|s| s.at == (at.x, at.y)))?
            .map(|s| s.face)
    }

    /// Whether a place lies past the last ground of the camp.
    pub fn past_the_camp(&self, at: GridPos) -> bool {
        Some(at.level) == self.camp.level && !inside(at.x, at.y)
    }
}
