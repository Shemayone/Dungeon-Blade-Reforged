//! The ground of the country, tile by tile, as the drawn map has it.
//!
//! The whole country is one great sheet of tiles: a hexagon's middle lies
//! [`APART`] tiles from the middle of each hexagon beside it, and every
//! tile belongs to exactly one hexagon. What lies on a tile follows from
//! its place on that sheet and the world's seed alone, so two hexagons
//! painted apart agree along the edge they share: a river, a wood or the
//! road that leaves one comes into the next where it left off.
//!
//! Where the woods, the ranges, the water and the road run is read from
//! the drawing itself (`data/country_ground.png` and
//! `data/country_ways.ron`, both written by `tools/art/country.py`).

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::country::{map, Hex};
use crate::entity::{Scenery, StructureKind};
use crate::field::{flood, SURFACE};
use crate::rng::Rng;
use crate::tile::{Cover, Growth, Tile};
use crate::{Dir8, GridPos, World};

/// Tiles from the middle of one hexagon to the middle of the next: an
/// hour's walk on open moor.
pub const APART: i32 = 360;
/// Tiles of the neighbours' ground painted round a hexagon, so that the
/// land is seen to go on.
pub const RIM: i32 = 14;
/// The map of a hexagon, the rim with it.
pub const WIDTH: i32 = 480 + 2 * RIM;
pub const HEIGHT: i32 = APART + 2 * RIM;

/// A place on the sheet of the whole country.
pub type Place = (i32, i32);

/// The middle of a hexagon.
pub fn middle(h: Hex) -> Place {
    let (q, r) = map().place(h);
    (q * APART, r * APART + (q & 1) * APART / 2)
}

/// The place of the first tile of a hexagon's map.
fn corner(h: Hex) -> Place {
    let (x, y) = middle(h);
    (x - WIDTH / 2, y - HEIGHT / 2)
}

pub fn place_of(h: Hex, x: i32, y: i32) -> Place {
    let (a, b) = corner(h);
    (a + x, b + y)
}

/// Where a place lies on a hexagon's map, on it or off.
pub fn tile_of(h: Hex, at: Place) -> (i32, i32) {
    let (a, b) = corner(h);
    (at.0 - a, at.1 - b)
}

/// Whether a tile of a hexagon's map belongs to the hexagon.
pub fn inside(x: i32, y: i32) -> bool {
    // Measured between tiles, so that none lies on the line.
    let (dx, dy) = ((2 * x + 1 - WIDTH).abs(), (2 * y + 1 - HEIGHT).abs());
    dy < APART && 3 * dx + 2 * dy < 4 * APART
}

/// The hexagon a place belongs to, if it is on the map.
pub fn hex_at(at: Place) -> Option<Hex> {
    let q = at.0.div_euclid(APART);
    (q..=q + 1).find_map(|q| {
        let r = (at.1 - (q & 1) * APART / 2 + APART / 2).div_euclid(APART);
        let m = map();
        if q < 0 || r < 0 || q >= m.width() as i32 || r >= m.height() as i32 {
            return None;
        }
        let h = m.hex((q as u16, r as u16));
        let (x, y) = tile_of(h, at);
        inside(x, y).then_some(h)
    })
}

// ---- the drawing --------------------------------------------------------

const LETTERS: &[u8; 9] = b".gamFPHML";
const COPSE: u8 = 16;
const POOL: u8 = 32;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct River {
    /// Pixels wide where it rises, and where it ends.
    head: f32,
    foot: f32,
    line: Vec<Place>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ways {
    rivers: Vec<River>,
    road: Vec<Place>,
}

struct Drawing {
    width: usize,
    height: usize,
    kinds: Vec<u8>,
    ways: Ways,
}

impl Drawing {
    /// The kind of ground under a place: every pixel kept is two of the
    /// picture's, and 72 by 83 of those are a hexagon's step.
    fn kind(&self, x: f32, y: f32) -> u8 {
        let across = (x / 5. + 48.) / 2.;
        let down = (y * 83. / 360. + 42.) / 2.;
        let at = |v: f32, n: usize| (v.max(0.) as usize).min(n - 1);
        self.kinds[at(down, self.height) * self.width + at(across, self.width)]
    }
}

/// Reads a picture of one byte a pixel, as the painter writes it.
fn read_png(bytes: &[u8]) -> Result<(usize, usize, Vec<u8>), String> {
    let mut packed = Vec::new();
    let (mut w, mut h) = (0, 0);
    let mut at = 8;
    while at + 12 <= bytes.len() {
        let long = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        let body = bytes.get(at + 8..at + 8 + long).ok_or("it is cut short")?;
        match &bytes[at + 4..at + 8] {
            b"IHDR" => {
                w = u32::from_be_bytes(body[..4].try_into().unwrap()) as usize;
                h = u32::from_be_bytes(body[4..8].try_into().unwrap()) as usize;
                if body[8..13] != [8, 3, 0, 0, 0] {
                    return Err("it wants one byte a pixel and a palette".into());
                }
            }
            b"IDAT" => packed.extend_from_slice(body),
            _ => {}
        }
        at += long + 12;
    }
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&packed).map_err(|e| e.to_string())?;
    if w == 0 || raw.len() != (w + 1) * h {
        return Err("its size is wrong".into());
    }
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        let line = &raw[y * (w + 1)..(y + 1) * (w + 1)];
        for x in 0..w {
            let left = if x > 0 { out[y * w + x - 1] } else { 0 };
            let up = if y > 0 { out[(y - 1) * w + x] } else { 0 };
            let slant = if x > 0 && y > 0 {
                out[(y - 1) * w + x - 1]
            } else {
                0
            };
            let guess = match line[0] {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((left as u16 + up as u16) / 2) as u8,
                4 => {
                    let p = left as i32 + up as i32 - slant as i32;
                    let far = |v: u8| (p - v as i32).abs();
                    if far(left) <= far(up) && far(left) <= far(slant) {
                        left
                    } else if far(up) <= far(slant) {
                        up
                    } else {
                        slant
                    }
                }
                _ => return Err("a line of it is packed in no known way".into()),
            };
            out[y * w + x] = line[x + 1].wrapping_add(guess);
        }
    }
    Ok((w, h, out))
}

fn drawing() -> &'static Drawing {
    static DRAWING: OnceLock<Drawing> = OnceLock::new();
    DRAWING.get_or_init(|| {
        let (width, height, kinds) = read_png(include_bytes!("../../../data/country_ground.png"))
            .unwrap_or_else(|e| panic!("data/country_ground.png does not load: {e}"));
        let ways: Ways = ron::from_str(include_str!("../../../data/country_ways.ron"))
            .unwrap_or_else(|e| panic!("data/country_ways.ron does not load: {e}"));
        Drawing {
            width,
            height,
            kinds,
            ways,
        }
    })
}

/// What the map calls the ground at a place, a copse going for oak wood.
pub(crate) fn key_at((x, y): Place) -> Option<&'static str> {
    let kind = drawing().kind(x as f32, y as f32);
    if kind & POOL != 0 {
        return None;
    }
    let letter = LETTERS[(kind % 16) as usize % LETTERS.len()] as char;
    let letter = if kind & COPSE != 0 { 'F' } else { letter };
    map().ground.get(&letter).map(|g| g.key.as_str())
}

// ---- chance by place ----------------------------------------------------

/// A number for a place on the sheet, the same whoever asks.
pub(crate) fn roll(seed: u64, salt: u64, x: i32, y: i32) -> u32 {
    let mut n =
        seed ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (x as u32 as u64) << 32 ^ y as u32 as u64;
    n = (n ^ n >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    n = (n ^ n >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
    (n ^ n >> 31) as u32
}

pub(crate) fn chance(seed: u64, salt: u64, x: i32, y: i32) -> f32 {
    (roll(seed, salt, x, y) >> 8) as f32 / (1u32 << 24) as f32
}

/// Smooth noise over the whole sheet, 0 to 1, with hills this far apart.
/// Its net lies aslant, another way for each use, and is bent, so that no
/// edge drawn along it runs with the tiles.
pub(crate) fn swell(seed: u64, salt: u64, cell: i32, x: i32, y: i32) -> f32 {
    const TURNS: [(f32, f32); 4] = [
        (4. / 5., 3. / 5.),
        (12. / 13., 5. / 13.),
        (15. / 17., 8. / 17.),
        (20. / 29., 21. / 29.),
    ];
    // Much like a sine, and the same on every machine.
    let wave = |t: f32| {
        let t = (t - t.floor()) * 2. - 1.;
        4. * t * (1. - t.abs())
    };
    let (c, s) = TURNS[salt as usize % TURNS.len()];
    let (x, y) = (x as f32 / cell as f32, y as f32 / cell as f32);
    let (x, y) = (x * c - y * s, x * s + y * c);
    let (x, y) = (x + 0.24 * wave(y * 0.61), y + 0.24 * wave(x * 0.53));
    let (cx, cy) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3. - 2. * t);
    let (tx, ty) = (ease(x - cx), ease(y - cy));
    let at = |a, b| chance(seed, salt, cx as i32 + a, cy as i32 + b);
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * tx;
    let foot = at(0, 1) + (at(1, 1) - at(0, 1)) * tx;
    top + (foot - top) * ty
}

/// How many tiles a place lies from the line where a swell is at half its
/// height: such lines wind over the country for a long way, as a brook
/// does or a path that deer have made.
fn off_the_line(seed: u64, salt: u64, cell: i32, x: i32, y: i32) -> f32 {
    let at = |dx, dy| swell(seed, salt, cell, x + dx, y + dy);
    let slope = ((at(2, 0) - at(-2, 0)).powi(2) + (at(0, 2) - at(0, -2)).powi(2)).sqrt() / 4.;
    (at(0, 0) - 0.5).abs() / slope.max(0.002)
}

/// Whether the animals of the woods and the hills have trodden a path over
/// a place. It is nothing but bare earth in the grass, and is worked out
/// rather than kept.
pub(crate) fn trodden(seed: u64, (x, y): Place) -> bool {
    swell(seed, 71, 150, x, y) > 0.4 && off_the_line(seed, 70, 104, x, y) < 0.75
}

/// Whether the old way of split logs over the marsh runs over a place. It
/// is the edge of a swell, one tile wide, and every tile of it has the next
/// at its side. Where the marsh is dry it is no more than a beaten path.
pub(crate) fn log_way(seed: u64, (x, y): Place) -> bool {
    let up = |x, y| swell(seed, 84, 110, x, y) > 0.5;
    swell(seed, 85, 170, x, y) > 0.24
        && up(x, y)
        && (-1..=1).any(|dy| (-1..=1).any(|dx| !up(x + dx, y + dy)))
}

/// What a plot of farmland is under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Crop {
    Wheat,
    Green,
    Cabbage,
    Onion,
    Turnip,
    /// Cut, or not sown this year.
    Stubble,
}

/// A place among the fields.
struct Plot {
    hedge: bool,
    /// The number of the plot, which says whether it is under the plough.
    kind: u32,
    /// The number of the strip within it, and none on the grass where the
    /// ox is turned and between one strip and the next.
    strip: Option<u32>,
}

/// The hedges, the plots and the strips of the farmland.
fn plot_at(seed: u64, (x, y): Place) -> Option<Plot> {
    if swell(seed, 24, 58, x, y) * 0.75 + swell(seed, 25, 13, x, y) * 0.25 < 0.42 {
        return None;
    }
    // No hedge was ever set with a rule.
    let bent = |salt, over: i32| ((swell(seed, salt, 34, over, 0) - 0.5) * 12.) as i32;
    let (gx, gy) = (x + bent(26, y), y + bent(27, x));
    let row = gy.div_euclid(26);
    let shift = (roll(seed, 20, 0, row) % 40) as i32;
    let column = (gx + shift).div_euclid(40);
    let (px, py) = ((gx + shift).rem_euclid(40), gy.rem_euclid(26));
    let kind = roll(seed, 21, column, row);
    // A gateway in each side, wide enough for a cart.
    let gate = |along: i32, long: i32, salt: u64, a: i32, b: i32| {
        let from = 4 + (roll(seed, salt, a, b) % (long as u32 - 12)) as i32;
        (from..from + 4).contains(&along)
    };
    let hedge =
        (py == 0 && !gate(px, 40, 22, column, row)) || (px == 0 && !gate(py, 26, 23, column, row));
    let turf = !(3..38).contains(&px) || py == 0 || py % 8 == 1;
    Some(Plot {
        hedge,
        kind,
        strip: (!turf).then(|| roll(seed, 89, column * 4 + (py - 1).div_euclid(8), row)),
    })
}

/// What grows in the furrows at a place that is under the plough.
pub(crate) fn crop_at(seed: u64, at: Place) -> Option<Crop> {
    Some(match plot_at(seed, at)?.strip? % 12 {
        0..=3 => Crop::Wheat,
        4 | 5 => Crop::Green,
        6 => Crop::Cabbage,
        7 => Crop::Onion,
        8 => Crop::Turnip,
        9 | 10 => Crop::Stubble,
        _ => return None,
    })
}

// ---- painting -----------------------------------------------------------

/// How near a tile is to a line on the ground.
#[derive(Clone, Copy)]
struct Near {
    /// Tiles from its edge; below nothing, on it.
    off: f32,
    /// On a stretch that is waded.
    ford: bool,
}

const FAR: Near = Near {
    off: 99.,
    ford: false,
};

/// Tiles of a river from one ford to the next, and how long a ford is.
const FORDS: f32 = 76.;
const FORD: f32 = 7.;

pub(crate) struct Sheet {
    seed: u64,
    from: Place,
    w: i32,
    h: i32,
    letter: Vec<u8>,
    kind: Vec<u8>,
    river: Vec<Near>,
    road: Vec<Near>,
    /// How far into the bog behind the camp, 0 to 1.
    behind: Vec<f32>,
    /// Water, by whether it lies over a man's waist.
    water: Vec<bool>,
    deep: Vec<bool>,
}

impl Sheet {
    fn i(&self, x: i32, y: i32) -> usize {
        (y * self.w + x) as usize
    }

    fn on(&self, x: i32, y: i32) -> bool {
        (0..self.w).contains(&x) && (0..self.h).contains(&y)
    }

    fn swell(&self, salt: u64, cell: i32, x: i32, y: i32) -> f32 {
        swell(self.seed, salt, cell, self.from.0 + x, self.from.1 + y)
    }

    fn chance(&self, salt: u64, x: i32, y: i32) -> f32 {
        chance(self.seed, salt, self.from.0 + x, self.from.1 + y)
    }

    /// Lays a line on the sheet: for each tile near it, how near.
    fn trace(&self, line: &[Place], half: impl Fn(f32) -> f32, sway: f32) -> Vec<Near> {
        let mut near = vec![FAR; (self.w * self.h) as usize];
        let reach = 12i32;
        let whole: f32 = line.windows(2).map(|p| apart(p[0], p[1])).sum();
        let mut gone = 0.;
        for leg in line.windows(2) {
            let long = apart(leg[0], leg[1]);
            let steps = long.ceil().max(1.) as i32;
            for n in 0..steps {
                let t = n as f32 / steps as f32;
                let x = leg[0].0 as f32 + (leg[1].0 - leg[0].0) as f32 * t;
                let y = leg[0].1 as f32 + (leg[1].1 - leg[0].1) as f32 * t;
                let (gx, gy) = (x.round() as i32, y.round() as i32);
                let edge = reach * 3;
                if !(self.from.0 - edge..self.from.0 + self.w + edge).contains(&gx)
                    || !(self.from.1 - edge..self.from.1 + self.h + edge).contains(&gy)
                {
                    continue;
                }
                // It never runs quite as the pen drew it.
                let x = x + (swell(self.seed, 1, 23, gx, gy) - 0.5) * sway;
                let y = y + (swell(self.seed, 2, 23, gx, gy) - 0.5) * sway;
                let run = gone + long * t;
                let half =
                    half(run / whole.max(1.)) * (0.8 + 0.4 * swell(self.seed, 3, 11, gx, gy));
                let ford = run.rem_euclid(FORDS) < FORD;
                let (cx, cy) = (x - self.from.0 as f32, y - self.from.1 as f32);
                for ty in cy as i32 - reach..=cy as i32 + reach {
                    for tx in cx as i32 - reach..=cx as i32 + reach {
                        if !self.on(tx, ty) {
                            continue;
                        }
                        let off = ((tx as f32 - cx).powi(2) + (ty as f32 - cy).powi(2)).sqrt();
                        let at = &mut near[(ty * self.w + tx) as usize];
                        if off - half < at.off {
                            *at = Near {
                                off: off - half,
                                ford,
                            };
                        }
                    }
                }
            }
            gone += long;
        }
        near
    }

    pub(crate) fn new(seed: u64, from: Place, (w, h): (i32, i32)) -> Sheet {
        let n = (w * h) as usize;
        let mut s = Sheet {
            seed,
            from,
            w,
            h,
            letter: vec![0; n],
            kind: vec![0; n],
            river: vec![FAR; n],
            road: Vec::new(),
            behind: vec![0.; n],
            water: vec![false; n],
            deep: vec![false; n],
        };
        let d = drawing();
        for river in &d.ways.rivers {
            let (head, foot) = (river.head, river.foot);
            let near = s.trace(
                &river.line,
                |t| ((head + (foot - head) * t) * 0.72).max(1.1),
                9.,
            );
            for (at, new) in s.river.iter_mut().zip(near) {
                if new.off < at.off {
                    *at = new;
                }
            }
        }
        s.road = s.trace(&d.ways.road, |_| 1.6, 5.);
        for y in 0..h {
            for x in 0..w {
                let i = s.i(x, y);
                // The pixels of the drawing are ten tiles wide: their edges
                // are worn away.
                let wx = (s.swell(4, 17, x, y) - 0.5) * 26. + (s.swell(5, 5, x, y) - 0.5) * 9.;
                let wy = (s.swell(6, 17, x, y) - 0.5) * 26. + (s.swell(7, 5, x, y) - 0.5) * 9.;
                let kind = d.kind((from.0 + x) as f32 + wx, (from.1 + y) as f32 + wy);
                s.kind[i] = kind;
                s.letter[i] = LETTERS[(kind % 16) as usize % LETTERS.len()];
                s.behind[i] = crate::camp_land::bog(seed, (from.0 + x, from.1 + y));
                if s.behind[i] > 0. {
                    s.letter[i] = b'm';
                    s.kind[i] = 0;
                }
                s.water[i] = s.river[i].off <= 0. || s.kind[i] & POOL != 0 || s.letter[i] == b'L';
            }
        }
        for y in 0..h {
            for x in 0..w {
                let i = s.i(x, y);
                s.water[i] |= s.little_water(x, y);
            }
        }
        for y in 0..h {
            for x in 0..w {
                let i = s.i(x, y);
                s.deep[i] = s.water[i]
                    && !(s.river[i].off < 3. && s.river[i].ford)
                    && (-2i32..=2).all(|dy| {
                        (-2i32..=2).all(|dx| !s.on(x + dx, y + dy) || s.water[s.i(x + dx, y + dy)])
                    });
            }
        }
        s
    }

    /// Bare rock that nobody climbs.
    fn crag(&self, x: i32, y: i32) -> bool {
        let least = match self.letter[self.i(x, y)] {
            b'M' => 0.57,
            b'H' => 0.76,
            _ => return false,
        };
        self.swell(10, 21, x, y) * 0.62 + self.swell(11, 7, x, y) * 0.38 > least
    }

    /// Mire: most of the marsh, and the odd wet hollow elsewhere.
    fn mire(&self, x: i32, y: i32) -> bool {
        let i = self.i(x, y);
        let least = match self.letter[i] {
            // Behind the camp it is wetter than any marsh of the map.
            b'm' => 0.54 - 0.24 * self.behind[i],
            b'.' => 0.8,
            b'g' => 0.84,
            _ => return false,
        };
        self.river[i].off > 2.
            && self.swell(12, 16, x, y) * 0.6 + self.swell(13, 6, x, y) * 0.4 > least
    }

    /// What would like to grow here, and how thickly. `shore` is how many
    /// tiles off the nearest water is.
    fn growth(&self, x: i32, y: i32, shore: i32) -> (Growth, f32) {
        use Growth::*;
        let i = self.i(x, y);
        let glade = self.swell(14, 24, x, y);
        // Clearings, some of them wide enough to camp in.
        let bare = ((self.swell(17, 52, x, y) - 0.2) * 9.).clamp(0., 1.);
        let wood = ((glade - 0.18) * 5.).clamp(0.05, 1.) * bare;
        let mixed = self.chance(15, x, y);
        // The first whose share the lot falls in, the shares in percent.
        let of = |shares: &[(Growth, u32)]| {
            let mut left = (mixed * 100.) as u32;
            for (what, share) in shares {
                if left < *share {
                    return *what;
                }
                left -= share;
            }
            shares[0].0
        };
        let letter = self.letter[i];
        // Willows keep their feet wet.
        if shore <= 4 && letter != b'M' && self.chance(18, x, y) < 0.3 {
            return (Willow, if letter == b'a' { 0.03 } else { 0.09 });
        }
        // A wood is not one kind of tree from end to end.
        let stand = self.swell(41, 64, x, y);
        if self.kind[i] & COPSE != 0 {
            return match stand {
                s if s > 0.6 => (of(&[(Birch, 76), (Rowan, 12), (Oak, 12)]), 0.3 * wood),
                _ => (
                    of(&[(Oak, 80), (Pine, 9), (Rowan, 6), (Log, 3), (Stump, 2)]),
                    0.3 * wood,
                ),
            };
        }
        match letter {
            b'P' if stand > 0.64 => (
                of(&[(Birch, 74), (Young, 14), (Pine, 9), (Log, 3)]),
                0.42 * wood,
            ),
            b'P' if stand < 0.36 => (
                of(&[(Fir, 84), (Young, 8), (Boulder, 4), (Stump, 2), (Log, 2)]),
                0.2 * wood.max(0.4),
            ),
            b'P' => (
                of(&[
                    (Pine, 77),
                    (Young, 11),
                    (Dead, 5),
                    (Log, 3),
                    (Stump, 2),
                    (Boulder, 2),
                ]),
                0.52 * wood,
            ),
            b'F' if stand > 0.68 => (
                of(&[(Birch, 60), (Oak, 20), (Rowan, 14), (Log, 4), (Stump, 2)]),
                0.38 * wood,
            ),
            b'F' => (
                of(&[
                    (Oak, 80),
                    (Rowan, 5),
                    (Pine, 4),
                    (Dead, 3),
                    (Log, 4),
                    (Stump, 2),
                    (Boulder, 2),
                ]),
                0.42 * wood,
            ),
            // Where the marsh is a little less wet, small pines try.
            b'm' if stand > 0.62 => (of(&[(Young, 45), (Fir, 35), (Dead, 20)]), 0.1),
            b'm' => (of(&[(Dead, 46), (Birch, 34), (Young, 20)]), 0.018),
            b'M' => (
                of(&[(Boulder, 55), (Pine, 20), (Young, 15), (Dead, 10)]),
                0.03,
            ),
            b'H' => (
                of(&[(Thorn, 42), (Boulder, 32), (Rowan, 14), (Birch, 12)]),
                0.026,
            ),
            b'g' | b'a' => (
                of(&[
                    (Oak, 34),
                    (Thorn, 32),
                    (Birch, 14),
                    (Rowan, 12),
                    (Boulder, 8),
                ]),
                0.011,
            ),
            // A few birches stand together on the moor, out of the wind.
            _ if self.swell(42, 46, x, y) > 0.83 => {
                (of(&[(Birch, 80), (Rowan, 10), (Thorn, 10)]), 0.24)
            }
            _ => (
                of(&[
                    (Thorn, 42),
                    (Boulder, 26),
                    (Rowan, 12),
                    (Birch, 10),
                    (Dead, 10),
                ]),
                0.011,
            ),
        }
    }

    /// Whether the trees stand close here. Everywhere else a tree keeps the
    /// eight tiles round it for itself; in a thicket only those it could be
    /// walked round by, so that it can still be got through aslant.
    fn thicket(&self, x: i32, y: i32) -> bool {
        self.swell(19, 30, x, y) > 0.66
    }

    fn plot(&self, x: i32, y: i32) -> Option<Plot> {
        plot_at(self.seed, (self.from.0 + x, self.from.1 + y))
    }

    /// The little water no map shows: brooks that can be stepped into and
    /// out of again, and here and there a pool.
    fn little_water(&self, x: i32, y: i32) -> bool {
        let i = self.i(x, y);
        if self.behind[i] > 0.25 {
            return self.swell(44, 22, x, y) * 0.75 + self.swell(45, 7, x, y) * 0.25 > 0.68;
        }
        let (brooks, pools) = match self.letter[i] {
            b'P' => (0.5, 0.8),
            b'F' => (0.5, 0.86),
            b'H' => (0.52, 0.86),
            b'g' => (0.6, 0.88),
            b'.' => (0.6, 0.84),
            _ => return false,
        };
        if self.road[i].off < 4. {
            return false;
        }
        if self.swell(44, 40, x, y) * 0.8 + self.swell(45, 9, x, y) * 0.2 > pools {
            return true;
        }
        // It runs from side to side as it goes.
        let sway = |salt| ((self.swell(salt, 12, x, y) - 0.5) * 11.) as i32;
        let (gx, gy) = (self.from.0 + x + sway(48), self.from.1 + y + sway(49));
        // It comes up out of the ground and goes back into it.
        let half = 0.55 + 0.7 * self.swell(47, 15, x, y);
        self.swell(43, 170, x, y) > brooks && off_the_line(self.seed, 46, 128, gx, gy) < half
    }

    /// Tiles from standing water, up to four.
    fn shores(&self, wet: &[bool]) -> Vec<i32> {
        let mut shore = vec![9; wet.len()];
        for y in 0..self.h {
            for x in 0..self.w {
                if !wet[self.i(x, y)] {
                    continue;
                }
                for dy in -4i32..=4 {
                    for dx in -4i32..=4 {
                        if self.on(x + dx, y + dy) {
                            let at = &mut shore[((y + dy) * self.w + x + dx) as usize];
                            *at = (*at).min(dx.abs().max(dy.abs()));
                        }
                    }
                }
            }
        }
        shore
    }

    fn cover(&self, x: i32, y: i32, shore: i32) -> Option<Cover> {
        let i = self.i(x, y);
        let broad = self.swell(30, 26, x, y) * 0.7 + self.swell(31, 8, x, y) * 0.3;
        let other = self.swell(32, 19, x, y) * 0.7 + self.swell(33, 6, x, y) * 0.3;
        let fine = self.swell(34, 6, x, y);
        if shore as f32 <= 1. + 2.6 * fine {
            return Some(if other > 0.66 {
                Cover::Peat
            } else {
                Cover::Sedge
            });
        }
        let copse = self.kind[i] & COPSE != 0;
        match self.letter[i] {
            _ if copse => (broad > 0.52).then_some(Cover::Bracken),
            b'P' => match () {
                _ if broad > 0.55 => Some(Cover::Bracken),
                _ if other > 0.62 => Some(Cover::Peat),
                _ => None,
            },
            b'F' => (broad > 0.48).then_some(Cover::Bracken),
            b'M' => match () {
                // The rubble lies in tongues, with turf and ling between.
                _ if broad > 0.42 && fine > 0.36 => Some(Cover::Scree),
                _ if other > 0.6 => Some(Cover::Heather),
                _ => Some(Cover::HighTurf),
            },
            b'H' => match () {
                _ if other > 0.66 => Some(Cover::Scree),
                _ if broad > 0.6 => Some(Cover::Heather),
                _ => Some(Cover::HighTurf),
            },
            b'm' => Some(if other > 0.6 {
                Cover::Peat
            } else {
                Cover::Sedge
            }),
            b'g' => match () {
                _ if other > 0.7 => Some(Cover::Bracken),
                _ => None,
            },
            b'a' => None,
            _ => match () {
                _ if other > 0.7 => Some(Cover::Scree),
                _ if self.swell(35, 60, x, y) * 0.8 + broad * 0.2 + fine * 0.06 > 0.66 => {
                    Some(Cover::HighTurf)
                }
                _ if broad > 0.56 => Some(Cover::Heather),
                _ if broad < 0.33 => Some(Cover::Bracken),
                _ => None,
            },
        }
    }

    /// Every tile of the sheet.
    pub(crate) fn tiles(&self) -> Vec<Tile> {
        let n = self.water.len();
        let mut wet = self.water.clone();
        let mut mire = vec![false; n];
        let mut crag = vec![false; n];
        let mut logs = vec![false; n];
        for y in 0..self.h {
            for x in 0..self.w {
                let i = self.i(x, y);
                if self.water[i] || self.road[i].off <= 1.5 {
                    continue;
                }
                logs[i] = self.letter[i] == b'm'
                    && log_way(self.seed, (self.from.0 + x, self.from.1 + y));
                mire[i] = self.mire(x, y);
                wet[i] |= mire[i];
                crag[i] = self.river[i].off > 3. && self.road[i].off > 3. && self.crag(x, y);
            }
        }
        let shore = self.shores(&wet);
        let mut wants = vec![None; n];
        for y in 0..self.h {
            for x in 0..self.w {
                let i = self.i(x, y);
                if wet[i]
                    || logs[i]
                    || crag[i]
                    || shore[i] < 2
                    || self.road[i].off < 2.5
                    || self.letter[i] == b'a'
                        && self.kind[i] & COPSE == 0
                        && self.plot(x, y).is_some()
                {
                    continue;
                }
                let (what, thick) = self.growth(x, y, shore[i]);
                let lot = self.chance(16, x, y);
                if lot < thick {
                    wants[i] = Some((lot, what));
                }
            }
        }
        let mut out = Vec::with_capacity(n);
        for y in 0..self.h {
            for x in 0..self.w {
                let i = self.i(x, y);
                let look = roll(self.seed, 40, self.from.0 + x, self.from.1 + y);
                if self.road[i].off <= 0. {
                    out.push(Tile::Path);
                    continue;
                }
                if logs[i] && wet[i] {
                    out.push(Tile::Boards {
                        water: self.water[i],
                    });
                    continue;
                }
                if self.water[i] {
                    out.push(Tile::Water { deep: self.deep[i] });
                    continue;
                }
                if mire[i] {
                    out.push(Tile::Bog {
                        variant: (look % 2) as u8,
                    });
                    continue;
                }
                if crag[i] {
                    out.push(Tile::Crag {
                        variant: (look % 8) as u8,
                    });
                    continue;
                }
                let grass = (look % 21) as u8;
                let plot = (self.letter[i] == b'a' && shore[i] >= 2 && self.road[i].off > 2.)
                    .then(|| self.plot(x, y))
                    .flatten();
                if let Some(plot) = plot {
                    out.push(if plot.hedge {
                        // An oak left standing in it, now and then.
                        let tree = if look.is_multiple_of(23) {
                            Growth::Oak
                        } else {
                            Growth::Hedge
                        };
                        tree.tile(look >> 8)
                    } else if plot.kind % 5 < 3 && plot.strip.is_some() {
                        Cover::Plough.over(grass)
                    } else {
                        Tile::Grass { variant: grass }
                    });
                    continue;
                }
                let close = self.thicket(x, y);
                let first = |lot: f32| {
                    (-1..=1).all(|dy| {
                        (-1..=1).all(|dx: i32| {
                            (dx, dy) == (0, 0)
                                || close && dx != 0 && dy != 0
                                || !self.on(x + dx, y + dy)
                                || wants[self.i(x + dx, y + dy)].is_none_or(|(l, _)| l > lot)
                        })
                    })
                };
                if let Some((_, what)) = wants[i].filter(|(lot, _)| first(*lot)) {
                    out.push(what.tile(look));
                    continue;
                }
                out.push(match self.cover(x, y, shore[i]) {
                    Some(cover) => cover.over(grass),
                    None => Tile::Grass { variant: grass },
                });
            }
        }
        out
    }
}

fn apart(a: Place, b: Place) -> f32 {
    (((b.0 - a.0).pow(2) + (b.1 - a.1).pow(2)) as f32).sqrt()
}

/// Whether a river of the map runs through the ground where a hexagon's
/// field would lie.
pub fn river_through(h: Hex) -> bool {
    let (x, y) = middle(h);
    drawing().ways.rivers.iter().any(|river| {
        river.line.windows(2).any(|leg| {
            (0..=8).any(|n| {
                let at = |a: i32, b: i32| a + (b - a) * n / 8;
                (at(leg[0].0, leg[1].0) - x).abs() < 175 && (at(leg[0].1, leg[1].1) - y).abs() < 115
            })
        })
    })
}

/// Whether the ground of a tile can be walked, whatever stands on it.
fn open(t: Tile) -> bool {
    t.is_walkable() && !matches!(t, Tile::Mound(_))
}

/// The ground of a hexagon as the country has it, before anybody has dug
/// or built on it.
pub(crate) struct Land {
    seed: u64,
    from: Place,
    sheet: Sheet,
    tiles: Vec<Tile>,
}

impl Land {
    pub fn new(seed: u64, h: Hex) -> Self {
        let sheet = Sheet::new(seed, corner(h), (WIDTH, HEIGHT));
        let tiles = sheet.tiles();
        Self {
            seed,
            from: corner(h),
            sheet,
            tiles,
        }
    }

    pub fn tile(&self, x: i32, y: i32) -> Tile {
        self.tiles[self.sheet.i(x, y)]
    }

    /// How deep the river of the map runs here: nothing off it, 1 where it
    /// is waded.
    pub fn river(&self, x: i32, y: i32) -> f32 {
        let i = self.sheet.i(x, y);
        match (self.sheet.river[i].off <= 0., self.sheet.deep[i]) {
            (false, _) => 0.,
            (_, false) => 1.,
            (_, true) => 3.,
        }
    }

    /// The stones set up long ago, here and there on the high open ground.
    pub fn stones(&self) -> Vec<(i32, i32, Scenery)> {
        const LOT: i32 = 96;
        let (a, b) = self.from;
        let mut out = Vec::new();
        for cy in b.div_euclid(LOT)..=(b + HEIGHT).div_euclid(LOT) {
            for cx in a.div_euclid(LOT)..=(a + WIDTH).div_euclid(LOT) {
                let n = roll(self.seed, 50, cx, cy);
                if n % 100 >= 34 {
                    continue;
                }
                let at = (
                    cx * LOT + 8 + (n >> 8) as i32 % (LOT - 16),
                    cy * LOT + 8 + (n >> 20) as i32 % (LOT - 16),
                );
                let (x, y) = (at.0 - a, at.1 - b);
                if !self.sheet.on(x, y)
                    || !matches!(self.sheet.letter[self.sheet.i(x, y)], b'.' | b'H')
                    || !matches!(self.tile(x, y), Tile::Grass { .. })
                {
                    continue;
                }
                let kind = if n.is_multiple_of(5) {
                    Scenery::CarvedStone
                } else {
                    Scenery::StandingStone
                };
                out.push((x, y, kind));
            }
        }
        out
    }
}

/// Lays the country's own ground over the surface of a world.
pub(crate) fn paint(world: &mut World, seed: u64, h: Hex) {
    let land = Land::new(seed, h);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            world.levels[SURFACE].set_tile(x, y, land.tile(x, y));
        }
    }
    for (x, y, kind) in land.stones() {
        world.spawn_structure(StructureKind::Scenery(kind), GridPos::new(SURFACE, x, y));
    }
}

/// Finds room for mounds of these sizes on dry open ground, well inside
/// the hexagon, and clears it.
/// A hill in the marsh may stand in the bog.
pub(crate) fn seat(
    world: &mut World,
    rng: &mut Rng,
    sizes: &[(i32, i32)],
    marsh: bool,
    suits: impl Fn(i32, i32) -> bool,
) -> Vec<(i32, i32)> {
    let mut seats: Vec<(i32, i32, i32, i32)> = Vec::new();
    for &(w, h) in sizes {
        // Ever closer to water and trees, until there is room.
        let seat = (0..1200).find_map(|n| {
            let room = 9 - n / 200;
            let x = rng.range(60, WIDTH - 60 - w);
            let y = rng.range(40, HEIGHT - 40 - h);
            let deep = [(x, y), (x + w, y), (x, y + h), (x + w, y + h)]
                .iter()
                .all(|&(a, b)| {
                    [(-34, 0), (34, 0), (0, -34), (0, 34)]
                        .iter()
                        .all(|(dx, dy)| inside(a + dx, b + dy))
                });
            let apart = seats.iter().all(|&(a, b, c, d)| {
                x > a + c + 16 || a > x + w + 16 || y > b + d + 16 || b > y + h + 16
            });
            let dry = (y - room..y + h + room + 2).all(|b| {
                (x - room..x + w + room).all(|a| {
                    let surface = &world.levels[SURFACE];
                    let tile = surface.tile(a, b);
                    let wet = matches!(tile, Tile::Bog { .. }) && !marsh;
                    !wet && !matches!(tile, Tile::Water { .. } | Tile::Path | Tile::Void)
                        && surface.cell(a, b).is_some_and(|c| c.structures.is_empty())
                })
            });
            // The middle is where whoever comes from the map stands.
            let clear = (x + w / 2 - WIDTH / 2)
                .abs()
                .max((y + h / 2 - HEIGHT / 2).abs())
                > 30;
            (deep && apart && dry && clear && suits(x, y)).then_some((x, y))
        });
        let (x, y) = seat.unwrap_or_else(|| {
            let n = seats.len() as i32;
            (WIDTH / 2 - 90 + 60 * n, HEIGHT / 2 + 50)
        });
        for b in y - 3..y + h + 5 {
            for a in x - 3..x + w + 3 {
                let tile = world.levels[SURFACE].tile(a, b);
                if !matches!(tile, Tile::Grass { .. }) {
                    let variant = rng.below_incl(20) as u8;
                    world.levels[SURFACE].set_tile(a, b, Tile::Grass { variant });
                }
            }
        }
        seats.push((x, y, w, h));
    }
    seats.into_iter().map(|(x, y, _, _)| (x, y)).collect()
}

/// The tiles along each side of a hexagon, with the way out over it: the
/// step that leaves, and the hexagon it leads to.
fn sides(h: Hex) -> Vec<(Hex, Vec<(i32, i32)>)> {
    let mut all: std::collections::BTreeMap<Hex, Vec<(i32, i32)>> = Default::default();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if !inside(x, y) {
                continue;
            }
            for d in Dir8::ALL {
                let (dx, dy) = d.delta();
                if inside(x + dx, y + dy) {
                    continue;
                }
                if let Some(next) = hex_at(place_of(h, x + dx, y + dy)) {
                    let side = all.entry(next).or_default();
                    if side.last() != Some(&(x, y)) {
                        side.push((x, y));
                    }
                }
            }
        }
    }
    all.into_iter().collect()
}

fn reached(world: &World, from: (i32, i32)) -> Vec<bool> {
    let surface = &world.levels[SURFACE];
    flood(surface, &[from], |x, y| {
        inside(x, y)
            && surface.cell(x, y).is_some_and(|c| {
                open(c.tile)
                    && !c
                        .structures
                        .iter()
                        .any(|s| world.structure(*s).blocks_movement())
            })
    })
}

/// Makes sure that whoever stands on a hexagon can walk to its mounds and
/// out over every side that leads somewhere, and says where its middle is:
/// the open tile nearest to it.
pub(crate) fn open_ways(world: &mut World, h: Hex, mouths: &[(i32, i32)]) -> GridPos {
    open_ways_from(world, h, (WIDTH / 2, HEIGHT / 2), mouths)
}

/// As [`open_ways`], for whoever sets out from another place.
pub(crate) fn open_ways_from(
    world: &mut World,
    h: Hex,
    from: (i32, i32),
    mouths: &[(i32, i32)],
) -> GridPos {
    let surface = &world.levels[SURFACE];
    let mid = (0..60)
        .flat_map(|r: i32| (-r..=r).flat_map(move |d| [(d, -r), (d, r), (-r, d), (r, d)]))
        .map(|(dx, dy)| (from.0 + dx, from.1 + dy))
        .find(|&(x, y)| {
            surface.cell(x, y).is_some_and(|c| {
                matches!(c.tile, Tile::Grass { .. } | Tile::Path) && c.structures.is_empty()
            })
        })
        .unwrap_or(from);
    if !open(world.levels[SURFACE].tile(mid.0, mid.1)) {
        world.levels[SURFACE].set_tile(mid.0, mid.1, Tile::Path);
    }
    let mut goals: Vec<Vec<(i32, i32)>> = mouths.iter().map(|m| vec![*m]).collect();
    goals.extend(
        sides(h)
            .into_iter()
            .filter(|(next, _)| map().turns(*next).is_some())
            .map(|(_, side)| side),
    );
    for goal in goals {
        let known = reached(world, mid);
        let at = |x: i32, y: i32| (y * WIDTH + x) as usize;
        let ways = goal.iter().filter(|(x, y)| known[at(*x, *y)]).count();
        if ways * 6 >= goal.len().min(60) {
            continue;
        }
        let from = goal[goal.len() / 2];
        for (x, y) in beaten_way(world, from, &known) {
            if !open(world.levels[SURFACE].tile(x, y)) {
                world.levels[SURFACE].set_tile(x, y, Tile::Path);
            }
        }
    }
    GridPos::new(SURFACE, mid.0, mid.1)
}

/// What the feet of a household wear into the ground (`Yard::lanes`): a path from its door
/// down to the nearest water, and one the way they go to the road, which is
/// lost in the grass where they no longer all walk the same line.
pub(crate) fn lanes(world: &mut World, seed: u64, h: Hex, door: (i32, i32)) {
    const TO_WATER: usize = 60;
    const TROD: usize = 50;
    const LOST: usize = 130;
    let at = |x: i32, y: i32| (y * WIDTH + x) as usize;
    let from = corner(h);
    let n = (WIDTH * HEIGHT) as usize;
    let (mut least, mut came) = (vec![u32::MAX; n], vec![usize::MAX; n]);
    let mut queue = BinaryHeap::from([(Reverse(0u32), door)]);
    least[at(door.0, door.1)] = 0;
    while let Some((Reverse(gone), (x, y))) = queue.pop() {
        if gone > least[at(x, y)] {
            continue;
        }
        for d in Dir8::ALL {
            let (dx, dy) = d.delta();
            let (a, b) = (x + dx, y + dy);
            if !inside(a, b) {
                continue;
            }
            let surface = &world.levels[SURFACE];
            let taken = surface.cell(a, b).is_none_or(|c| !c.structures.is_empty());
            let cost = match surface.tile(a, b) {
                _ if taken => continue,
                Tile::Path | Tile::Boards { .. } => 6,
                Tile::Grass { .. } => 10,
                Tile::Water { deep: false } => 40,
                _ => continue,
            };
            // Nobody walks a straight line over open ground.
            let sway = swell(seed, 87, 9, from.0 + a, from.1 + b) * 14.;
            let cost = gone + (cost + sway as u32) * if dx != 0 && dy != 0 { 7 } else { 5 };
            if cost < least[at(a, b)] {
                least[at(a, b)] = cost;
                came[at(a, b)] = at(x, y);
                queue.push((Reverse(cost), (a, b)));
            }
        }
    }
    let nearest = |goals: &mut dyn Iterator<Item = (i32, i32)>| {
        goals
            .filter(|(x, y)| least[at(*x, *y)] != u32::MAX)
            .min_by_key(|(x, y)| (least[at(*x, *y)], *y, *x))
    };
    let whole = |want: fn(Tile) -> bool| {
        let surface = &world.levels[SURFACE];
        (0..HEIGHT)
            .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
            .filter(move |(x, y)| inside(*x, *y) && want(surface.tile(*x, *y)))
    };
    let water = nearest(&mut whole(|t| matches!(t, Tile::Water { .. })));
    let road = map()
        .on_road(h)
        .then(|| nearest(&mut whole(|t| t == Tile::Path)));
    let out = road.flatten().or_else(|| {
        let near = |next: Hex| match map().on_road(next) {
            true => Some(0),
            false => map().from_camp(next).map(|t| t.max(1)),
        };
        let all = sides(h);
        let (_, side) = all
            .iter()
            .filter(|s| near(s.0).is_some())
            .min_by_key(|s| near(s.0))?;
        nearest(&mut side.iter().copied())
    });
    let way = |to: (i32, i32)| {
        let mut way = Vec::new();
        let mut i = at(to.0, to.1);
        while i != usize::MAX {
            way.push((i as i32 % WIDTH, i as i32 / WIDTH));
            i = came[i];
        }
        way.reverse();
        way
    };
    let water = water.map(way).filter(|w| w.len() <= TO_WATER);
    let out = out.map(way).unwrap_or_default();
    world.yard.lanes.extend(water.unwrap_or_default());
    for (n, (x, y)) in out.into_iter().enumerate().take(LOST) {
        let left = 1. - n.saturating_sub(TROD) as f32 / (LOST - TROD) as f32;
        if chance(seed, 88, from.0 + x, from.1 + y) < left {
            world.yard.lanes.insert((x, y));
        }
    }
}

/// The mounds and the sides of a hexagon that cannot be walked to.
pub(crate) fn cut_off(
    world: &World,
    h: Hex,
    from: (i32, i32),
    mouths: &[(i32, i32)],
) -> Vec<String> {
    let known = reached(world, from);
    let at = |&(x, y): &(i32, i32)| known[(y * WIDTH + x) as usize];
    let mut faults: Vec<String> = mouths
        .iter()
        .filter(|m| !at(m))
        .map(|(x, y)| format!("the mound at {x}, {y} is cut off"))
        .collect();
    for (next, side) in sides(h) {
        if map().turns(next).is_some() && !side.iter().any(at) {
            faults.push(format!("the side toward {next} is cut off"));
        }
    }
    faults
}

/// The easiest line from a tile to ground already reached.
fn beaten_way(world: &World, from: (i32, i32), known: &[bool]) -> Vec<(i32, i32)> {
    let at = |x: i32, y: i32| (y * WIDTH + x) as usize;
    let n = (WIDTH * HEIGHT) as usize;
    let (mut least, mut came) = (vec![u32::MAX; n], vec![usize::MAX; n]);
    let mut queue = BinaryHeap::from([(Reverse(0u32), from)]);
    least[at(from.0, from.1)] = 0;
    while let Some((Reverse(gone), (x, y))) = queue.pop() {
        let here = at(x, y);
        if known[here] {
            let mut way = Vec::new();
            let mut i = here;
            while i != usize::MAX {
                way.push((i as i32 % WIDTH, i as i32 / WIDTH));
                i = came[i];
            }
            return way;
        }
        if gone > least[here] {
            continue;
        }
        for d in &Dir8::ALL[..4] {
            let (dx, dy) = d.delta();
            let (a, b) = (x + dx, y + dy);
            if !inside(a, b) {
                continue;
            }
            let cost = match world.levels[SURFACE].tile(a, b) {
                Tile::Mound(_) => continue,
                Tile::Water { deep: true } => 9,
                Tile::Bog { .. } => 5,
                t if open(t) => 1,
                _ => 4,
            };
            if gone + cost < least[at(a, b)] {
                least[at(a, b)] = gone + cost;
                came[at(a, b)] = here;
                queue.push((Reverse(gone + cost), (a, b)));
            }
        }
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_belongs_to_one_hexagon_and_a_step_is_an_hour() {
        let m = map();
        for h in m.hexes() {
            assert_eq!(hex_at(middle(h)), Some(h));
            for next in m.beside(h) {
                let (a, b) = (middle(h), middle(next));
                assert_eq!((a.0 - b.0).abs().max((a.1 - b.1).abs()), APART);
            }
        }
        let h = m.camp();
        let own = (0..HEIGHT)
            .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
            .filter(|(x, y)| inside(*x, *y));
        let mut n = 0;
        for (x, y) in own {
            n += 1;
            assert_eq!(hex_at(place_of(h, x, y)), Some(h), "{x} {y}");
        }
        assert_eq!(n, APART * APART, "no tile is shared or left out");
        let around = m.beside(h);
        for y in 0..HEIGHT {
            for x in (0..WIDTH).filter(|x| !inside(*x, y)) {
                let next = hex_at(place_of(h, x, y)).expect("the camp lies inland");
                assert!(around.contains(&next));
            }
        }
    }

    #[test]
    fn two_hexagons_agree_along_the_edge_they_share() {
        let m = map();
        // The river and a wood, the road, the marsh.
        for (q, r) in [(15, 9), (13, 6), (21, 5), (3, 8)] {
            let h = m.hex((q, r));
            let next = m.beside(h)[1];
            let paint_on = |h| {
                let s = Sheet::new(7, corner(h), (WIDTH, HEIGHT));
                s.tiles()
            };
            let (a, b) = (paint_on(h), paint_on(next));
            let (mut same, mut all) = (0, 0);
            for y in 6..HEIGHT - 6 {
                for x in 6..WIDTH - 6 {
                    let (c, d) = tile_of(next, place_of(h, x, y));
                    if (6..WIDTH - 6).contains(&c) && (6..HEIGHT - 6).contains(&d) {
                        all += 1;
                        same +=
                            i32::from(a[(y * WIDTH + x) as usize] == b[(d * WIDTH + c) as usize]);
                    }
                }
            }
            assert!(all > 3000);
            assert_eq!(same, all, "{q} {r}");
        }
    }
}
