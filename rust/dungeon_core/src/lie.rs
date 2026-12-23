//! The lie of the land: the shape a field's mounds are laid out in, and
//! what that leaves open between them. [`crate::rings`] lays the oldest of
//! the shapes, the hill with its rings; the rest are drawn here as fields
//! of numbers over the moor. [`crate::moorland`] then paints the ground.

use crate::field::stage_rng;
use crate::rings::{gap, Plan};
use crate::rng::Rng;
use crate::stamp::{content, FieldProfile};
use crate::World;
use std::sync::OnceLock;

/// The lie of a field nothing else was asked for: the rings.
pub const CROWN: &str = "crown";

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lie {
    pub id: String,
    pub name: String,
    pub line: String,
    pub marsh: u32,
    pub pools: u32,
    pub woods: u32,
    pub heath: u32,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Lies {
    lies: Vec<Lie>,
}

/// Every lie there is, the rings first.
pub fn lies() -> &'static [Lie] {
    static LIES: OnceLock<Lies> = OnceLock::new();
    &LIES
        .get_or_init(|| {
            let l: Lies = ron::from_str(include_str!("../../../data/fields/lies.ron"))
                .expect("data/fields/lies.ron");
            assert_eq!(l.lies[0].id, CROWN);
            l
        })
        .lies
}

/// A lie by its name in the file. One nobody knows is the rings.
pub fn lie(id: &str) -> &'static Lie {
    lies().iter().find(|l| l.id == id).unwrap_or(&lies()[0])
}

/// The lie of the `n`th field of a region: the whole list is dealt out in
/// an order of the region's own before any comes round again.
pub fn dealt(region_seed: u64, n: usize) -> &'static str {
    let all = lies();
    let round = n / all.len();
    let mut rng = stage_rng(region_seed, &format!("lies of the land {round}"));
    let mut order: Vec<usize> = (0..all.len()).collect();
    for i in (1..order.len()).rev() {
        order.swap(i, rng.below_incl(i as u32) as usize);
    }
    &all[order[n % all.len()]].id
}

/// Smooth noise from 0 to 1 over the moor, two octaves.
pub(crate) struct Noise {
    step: f32,
    across: usize,
    at: Vec<f32>,
}

impl Noise {
    pub fn new(rng: &mut Rng, (w, h): (i32, i32), step: i32) -> Self {
        let across = (w * 2 / step + 3) as usize;
        let down = (h * 2 / step + 3) as usize;
        Self {
            step: step as f32,
            across,
            at: (0..across * down)
                .map(|_| rng.below_incl(1000) as f32 / 1000.)
                .collect(),
        }
    }

    fn octave(&self, x: f32, y: f32) -> f32 {
        let (i, j) = (x.floor() as usize, y.floor() as usize);
        let ease = |t: f32| t * t * (3. - 2. * t);
        let (s, t) = (ease(x.fract()), ease(y.fract()));
        let v = |i: usize, j: usize| self.at[(j * self.across + i) % self.at.len()];
        let top = v(i, j) * (1. - s) + v(i + 1, j) * s;
        let low = v(i, j + 1) * (1. - s) + v(i + 1, j + 1) * s;
        top * (1. - t) + low * t
    }

    pub fn get(&self, x: i32, y: i32) -> f32 {
        let (x, y) = (x.max(0) as f32 / self.step, y.max(0) as f32 / self.step);
        self.octave(x, y) * 0.68 + self.octave(x * 2., y * 2.) * 0.32
    }
}

pub(crate) type Course = Vec<(i32, i32)>;

/// How far a stream runs on past the field.
const RUN_ON: i32 = 26;

/// The ground of the hexagon a field lies on, and where on it the field's
/// own begins.
pub(crate) struct Around {
    pub land: crate::ground::Land,
    pub shift: (i32, i32),
}

/// What a lie makes of a moor, before anything stands on it.
pub(crate) struct Lay {
    pub size: (i32, i32),
    /// How far down the order of places a tile is: the greatest mounds
    /// take the lowest.
    rank: Vec<f32>,
    /// Ground the shape leaves open, given up only when a crowded field
    /// has nowhere else for its last mounds.
    open: Vec<bool>,
    /// Ground no mound may ever have.
    pub never: Vec<bool>,
    /// Middles of the plots the mounds are shared out among, if any.
    plots: Course,
    /// Where the greatest mound goes.
    seat: Option<(i32, i32)>,
    /// How high and dry a tile lies, 0 to 1, and how low and wet.
    pub high: Vec<f32>,
    pub low: Vec<f32>,
    /// Depth of standing water, over nothing where there is none.
    pub water: Vec<f32>,
    /// Where streams rise and where they run to.
    pub streams: Vec<Course>,
    /// The old roads, by the places they go through.
    pub ways: Vec<Course>,
    /// Stones set up by hand, the carved ones first in each group.
    pub stones: Vec<Course>,
}

impl Lay {
    fn bare((w, h): (i32, i32)) -> Self {
        let n = (w * h) as usize;
        Self {
            size: (w, h),
            rank: vec![0.; n],
            open: vec![false; n],
            never: vec![false; n],
            plots: Vec::new(),
            seat: None,
            high: vec![0.; n],
            low: vec![0.; n],
            water: vec![0.; n],
            streams: Vec::new(),
            ways: Vec::new(),
            stones: Vec::new(),
        }
    }

    /// Lets the river of the map through, and keeps the mounds off it and
    /// out of the corners that belong to the next hexagon.
    fn set_in(&mut self, around: &Around) {
        const BANK: i32 = 4;
        let (w, h) = self.size;
        let (dx, dy) = around.shift;
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                self.never[i] |= !crate::ground::inside(x + dx, y + dy);
                let depth = around.land.river(x + dx, y + dy);
                if depth <= 0. {
                    continue;
                }
                self.water[i] = depth;
                for b in (y - BANK).max(0)..=(y + BANK).min(h - 1) {
                    for a in (x - BANK).max(0)..=(x + BANK).min(w - 1) {
                        self.never[(b * w + a) as usize] = true;
                    }
                }
            }
        }
    }

    /// The same lie as a part of the hexagon's whole ground. A stream that
    /// ran to the edge of the field runs on a way, and sinks into the moor.
    pub fn embed(&mut self, (dx, dy): (i32, i32), (w, h): (i32, i32)) {
        let (iw, ih) = self.size;
        fn wider<T: Copy + Default>(
            from: &[T],
            (iw, ih): (i32, i32),
            (dx, dy): (i32, i32),
            (w, h): (i32, i32),
        ) -> Vec<T> {
            let mut out = vec![T::default(); (w * h) as usize];
            for y in 0..ih {
                let (a, b) = ((y * iw) as usize, ((y + dy) * w + dx) as usize);
                out[b..b + iw as usize].copy_from_slice(&from[a..a + iw as usize]);
            }
            out
        }
        self.never = wider(&self.never, (iw, ih), (dx, dy), (w, h));
        self.high = wider(&self.high, (iw, ih), (dx, dy), (w, h));
        self.low = wider(&self.low, (iw, ih), (dx, dy), (w, h));
        self.water = wider(&self.water, (iw, ih), (dx, dy), (w, h));
        for stream in &mut self.streams {
            let on = |(x, y): (i32, i32)| {
                let by = |v: i32, n: i32| match v {
                    v if v <= 4 => -RUN_ON,
                    v if v >= n - 5 => RUN_ON,
                    _ => 0,
                };
                (x + by(x, iw), y + by(y, ih))
            };
            if let Some(head) = stream.first().map(|p| on(*p)).filter(|p| *p != stream[0]) {
                stream.insert(0, head);
            }
            let last = stream.last().copied();
            if let Some(foot) = last.map(on).filter(|p| Some(*p) != last) {
                stream.push(foot);
            }
        }
        for course in self
            .streams
            .iter_mut()
            .chain(&mut self.ways)
            .chain(&mut self.stones)
        {
            for p in course {
                *p = (p.0 + dx, p.1 + dy);
            }
        }
        self.size = (w, h);
    }

    /// Fills the shape in, tile by tile.
    fn each(&mut self, mut f: impl FnMut(&mut Spot, f32, f32)) {
        for y in 0..self.size.1 {
            for x in 0..self.size.0 {
                let i = (y * self.size.0 + x) as usize;
                let mut s = Spot::default();
                f(&mut s, x as f32, y as f32);
                self.rank[i] = s.rank;
                self.open[i] = s.open;
                self.never[i] = s.never;
                self.high[i] = s.high.clamp(0., 1.);
                self.low[i] = s.low.clamp(0., 1.);
                self.water[i] = s.water;
            }
        }
    }
}

#[derive(Default)]
struct Spot {
    rank: f32,
    open: bool,
    never: bool,
    high: f32,
    low: f32,
    water: f32,
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// How far a point lies from a course of straight runs.
fn from_course(p: (f32, f32), course: &[(i32, i32)]) -> f32 {
    course
        .windows(2)
        .map(|run| {
            let a = (run[0].0 as f32, run[0].1 as f32);
            let b = (run[1].0 as f32, run[1].1 as f32);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let along = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1.);
            let t = along.clamp(0., 1.);
            dist(p, (a.0 + dx * t, a.1 + dy * t))
        })
        .fold(f32::MAX, f32::min)
}

fn circle_of_stones(mid: (i32, i32), radius: f32, count: i32) -> Course {
    (0..count)
        .map(|k| {
            // The gap in the ring faces the trail.
            let a = std::f32::consts::TAU * (k as f32 + 0.5) / count as f32 + 1.571;
            (
                mid.0 + (a.cos() * radius).round() as i32,
                mid.1 + (a.sin() * radius).round() as i32,
            )
        })
        .collect()
}

/// Draws a lie over a moor of the profile's size.
fn draw(id: &str, seed: u64, profile: &FieldProfile, mounds: usize) -> Lay {
    use std::f32::consts::TAU;
    let mut rng = stage_rng(seed, "lie of the land");
    let size = (i32::from(profile.size.0), i32::from(profile.size.1));
    let (w, h) = size;
    let margin = i32::from(profile.margin);
    let mut lay = Lay::bare(size);
    let noise = Noise::new(&mut rng, size, 24);
    let (cx, cy) = (w as f32 / 2., h as f32 / 2.);
    // Half the ground inside the margin, each way.
    let (hw, hh) = (cx - margin as f32, cy - margin as f32);
    let side = rng.choose(&[-1.0f32, 1.0]);
    let trail = (w / 2, h - margin - 6);
    let mut some = |lo: i32, hi: i32| rng.range(lo, hi) as f32 / 100.;
    let spot = |x: f32, y: f32| (x.round() as i32, y.round() as i32);
    match id {
        "ridge" => {
            let (slope, sway) = (side * some(18, 34), hh * some(18, 30));
            let (wave, phase) = (TAU / (w as f32 * some(70, 110)), some(0, 628));
            let spine = |x: f32| {
                cy - hh * 0.08 + slope * (x - cx) * hh / hw + sway * ((x - cx) * wave + phase).sin()
            };
            let pass = cx + side * hw * some(15, 35);
            lay.each(|s, x, y| {
                let d = y - spine(x);
                s.rank = d.abs() + (x - cx).abs() * 0.04 + 5. * noise.get(x as i32, y as i32);
                // A road under the south face, and one way over the top.
                s.open = (d - 17.).abs() < 3.5 || (x - pass).abs() < 4.;
                s.high = 1.15 - d.abs() / (hh * 0.42);
                s.low = (d.abs() - hh * 0.62) / (hh * 0.5);
            });
            let road = |x: f32| spot(x, spine(x) + 17.);
            lay.ways = vec![
                (0..=8)
                    .map(|k| road(cx + hw * 0.92 * (k as f32 / 4. - 1.)))
                    .collect(),
                vec![trail, road(pass), spot(pass, spine(pass) - 22.)],
            ];
            lay.seat = Some(spot(cx - side * hw * 0.12, spine(cx - side * hw * 0.12)));
            lay.streams = vec![vec![
                spot(cx - side * hw * 0.5, spine(cx - side * hw * 0.5) + 24.),
                spot(cx - side * hw * 0.7, h as f32 - 2.),
            ]];
        }
        "kin_plots" => {
            let many = (mounds / 10).clamp(4, 10);
            // The best of a handful of throws each time, so that no two
            // plots crowd each other.
            for _ in 0..many {
                let throw = |rng: &mut Rng| {
                    (
                        rng.range(margin + 18, w - margin - 18),
                        rng.range(margin + 16, h - margin - 22),
                    )
                };
                let far = |p: (i32, i32)| {
                    lay.plots
                        .iter()
                        .chain([&trail])
                        .map(|q| (p.0 - q.0).pow(2) + (p.1 - q.1).pow(2))
                        .min()
                };
                let best = (0..24)
                    .map(|_| throw(&mut rng))
                    .max_by_key(|&p| far(p))
                    .unwrap();
                lay.plots.push(best);
            }
            let plots = lay.plots.clone();
            lay.each(|s, x, y| {
                let bend = 14. * (noise.get(x as i32, y as i32) - 0.5);
                let mut near: Vec<f32> = plots
                    .iter()
                    .map(|&(a, b)| dist((x, y), (a as f32, b as f32)))
                    .collect();
                near.sort_by(f32::total_cmp);
                s.rank = near[0];
                s.open = near[1] - near[0] + bend < 7.;
                s.high = 0.8 - near[0] / 34.;
                s.low = if near[1] - near[0] < 12. { 0.35 } else { 0. };
            });
            // Paths from the trail to the nearest plot and on from plot
            // to plot, each by its shortest way to one already joined.
            let mut joined = vec![trail];
            let mut left = plots;
            while !left.is_empty() {
                let far = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2);
                let (i, from) = (0..left.len())
                    .flat_map(|i| joined.iter().map(move |&q| (i, q)))
                    .min_by_key(|&(i, q)| far(left[i], q))
                    .unwrap();
                let to = left.swap_remove(i);
                lay.ways.push(vec![from, to]);
                joined.push(to);
            }
        }
        "avenue" => {
            let head = (cx + side * hw * some(0, 14), margin as f32 + 16.);
            let axis =
                |y: f32| cx + (head.0 - cx) * (trail.1 as f32 - y) / (trail.1 as f32 - head.1);
            let court = (head.0, head.1 + 25.);
            let lane = hh * some(52, 60);
            lay.each(|s, x, y| {
                let off = (x - axis(y)).abs();
                let round = dist((x, y), court);
                let cross = ((y - court.1 - 8.).rem_euclid(lane) - lane / 2.).abs();
                s.rank = off + 0.12 * (y - head.1).max(0.) + 5. * noise.get(x as i32, y as i32);
                s.open = cross < 3.5 && y > court.1;
                s.never = (off < 5.5 && y > head.1 + 11.) || round < 13.;
                s.high = 0.95 - dist((x, y), head) / 60.;
                s.low = (off - hw * 0.62) / (hw * 0.6);
            });
            lay.seat = Some(spot(head.0, head.1));
            lay.ways = vec![vec![trail, spot(court.0, court.1 + 10.)]];
            let mut y = court.1 + lane / 2. + 8.;
            while y < trail.1 as f32 - 14. {
                lay.ways.push(vec![
                    spot(cx - hw * 0.8, y),
                    spot(axis(y), y),
                    spot(cx + hw * 0.8, y),
                ]);
                y += lane;
            }
            lay.stones
                .push(circle_of_stones(spot(court.0, court.1), 9., 10));
            // Stones in pairs down both sides of the walk.
            let mut y = court.1 + 18.;
            while y < trail.1 as f32 - 8. {
                lay.stones
                    .push(vec![spot(axis(y) - 4., y), spot(axis(y) + 4., y)]);
                y += 9.;
            }
        }
        "mere" => {
            let mid = (cx + side * hw * some(8, 26), cy - hh * some(4, 16));
            let (a, b) = (hw * some(29, 34), hh * some(38, 44));
            let reach = |x: f32, y: f32| {
                (((x - mid.0) / a).powi(2) + ((y - mid.1) / b).powi(2)).sqrt()
                    + 0.5 * (noise.get(x as i32, y as i32) - 0.5)
            };
            lay.each(|s, x, y| {
                let shore = (reach(x, y) - 1.) * (a + b) / 2.;
                let island = dist((x, y), mid) - 14.;
                s.rank = if island < 0. { 60. } else { shore.abs() };
                s.water = (-shore).min(island).max(0.);
                s.never = (shore < 2.5 && island > -1.) || island.abs() < 1.;
                s.high = if island < 0. { 0.9 } else { 0. };
                s.low = 0.75 - shore.max(0.) / 22.;
            });
            lay.seat = Some(spot(mid.0, mid.1));
            let landing = spot(mid.0, mid.1 + b * 1.3 + 4.);
            lay.ways = vec![
                vec![trail, landing, spot(mid.0, mid.1 + 11.)],
                vec![
                    landing,
                    spot(mid.0 - side * (a * 1.35 + 5.), mid.1 + b * 0.4),
                    spot(mid.0 - side * (a * 1.2 + 5.), mid.1 - b * 0.8),
                ],
            ];
            let edge = if side > 0. { w - 2 } else { 1 };
            lay.streams = vec![vec![
                spot(mid.0 + side * a * 0.8, mid.1 + b * 0.2),
                (edge, (mid.1 + hh * 0.5) as i32),
            ]];
        }
        "stream" => {
            let (from, to) = (cx + side * hw * some(35, 60), cy + hh * some(35, 60));
            let mut main = Vec::new();
            for k in 0..=10 {
                let t = k as f32 / 10.;
                // Down from the north and away over the far side, clear of
                // the trail.
                let x = from + (cx - side * (cx - 2.) - from) * t.powf(1.25);
                let y = 2. + (to - 2.) * t.powf(0.72);
                let bow = hh * 0.13 * (t * TAU * 1.75).sin() * (1. - t).min(t * 4.).min(1.);
                main.push(spot(x + bow, y - bow * 0.6));
            }
            let join = main[5];
            let beck = vec![
                spot(cx - side * hw * 0.45, 2.),
                {
                    let (x, y) = main[3];
                    spot(
                        (x + join.0) as f32 / 2. - side * hw * 0.25,
                        (y + join.1) as f32 / 2. - hh * 0.3,
                    )
                },
                join,
            ];
            lay.each(|s, x, y| {
                let d = from_course((x, y), &main).min(from_course((x, y), &beck));
                s.rank = (d - 13.).abs() + 6. * noise.get(x as i32, y as i32);
                s.never = d < 5.;
                s.open = d < 7.5;
                s.low = 0.85 - d / 20.;
                s.high = (d - 40.) / 50.;
            });
            let ford = main[6];
            let above = main[2];
            lay.ways = vec![
                vec![trail, (ford.0, ford.1 + 9), (ford.0, ford.1 - 9)],
                vec![
                    trail,
                    spot(cx + side * hw * 0.55, cy + hh * 0.2),
                    (above.0 + side as i32 * 9, above.1),
                    (above.0 - side as i32 * 9, above.1),
                ],
            ];
            lay.streams = vec![main, beck];
        }
        "horseshoe" => {
            let mid = (cx, cy + hh * 0.06);
            let wide = (hw / hh * 0.82).max(1.);
            let court = hh * some(34, 40);
            let ring = 31.;
            let e = |x: f32, y: f32| {
                (((x - mid.0) / wide).powi(2) + (y - mid.1).powi(2)).sqrt()
                    + 5. * (noise.get(x as i32, y as i32) - 0.5)
            };
            lay.each(|s, x, y| {
                let e = e(x, y);
                let mouth = y > mid.1 && (x - mid.0).abs() < court * 0.45 * wide;
                s.rank = (e - court - 11.).abs();
                s.never = e < court - 1.;
                s.open = mouth || ((e - court).rem_euclid(ring) - ring + 3.).abs() < 3.;
                s.high = 1. - (e - court - 11.).abs() / 26.;
                s.low = if e < court {
                    0.25
                } else {
                    (e - hh * 0.9) / 40.
                };
            });
            let at = spot(mid.0, mid.1);
            lay.seat = Some(spot(mid.0, mid.1 - court - 11.));
            lay.stones = vec![vec![at], circle_of_stones(at, court * 0.55, 14)];
            // The lane behind the first arc, from one arm to the other.
            let lane = court + ring - 3.;
            lay.ways = vec![
                vec![trail, spot(mid.0, mid.1 + court * 0.75)],
                (0..=8)
                    .map(|k| {
                        let a = TAU * (0.40 + 0.70 * k as f32 / 8.);
                        spot(mid.0 + a.cos() * lane * wide, mid.1 + a.sin() * lane)
                    })
                    .collect(),
            ];
        }
        "spiral" => {
            let wide = (hw / hh * 0.88).max(1.);
            let pitch = 33.;
            // The way comes out of the spiral straight above the trail.
            let turn = |x: f32, y: f32| {
                let a = (side * (x - cx) / wide).atan2(y - cy);
                a.rem_euclid(TAU) / TAU
            };
            let start = 19.;
            lay.each(|s, x, y| {
                let e = (((x - cx) / wide).powi(2) + (y - cy).powi(2)).sqrt();
                let along = e - start - pitch * turn(x, y);
                let off = (along + pitch / 2.).rem_euclid(pitch) - pitch / 2.;
                s.rank = e;
                s.never = off.abs() < 3.2 && along > -4. && e < hh + 2.;
                s.high = 1. - e / (hh * 0.75);
                s.low = (e - hh * 0.95) / 45.;
            });
            lay.seat = Some(spot(cx, cy));
            let mut way = Vec::new();
            let mut t = 0.0f32;
            while start + pitch * t < hh {
                let (r, a) = (start + pitch * t, t.fract() * TAU);
                way.push(spot(cx + side * a.sin() * r * wide, cy + a.cos() * r));
                t += 1. / 16.;
            }
            // It meets the trail at the end of its last whole turn.
            while way.len() > 1 && (way.len() - 1) % 16 != 0 {
                way.pop();
            }
            way.push(trail);
            lay.ways = vec![way];
        }
        "twins" => {
            let lift = hh * some(5, 22);
            let hills = [
                (cx - hw * 0.5, cy - side * lift),
                (cx + hw * 0.5, cy + side * lift - hh * 0.08),
            ];
            lay.plots = hills.iter().map(|h| spot(h.0, h.1)).collect();
            let ring = 30.;
            lay.each(|s, x, y| {
                let n = 8. * (noise.get(x as i32, y as i32) - 0.5);
                let (a, b) = (dist((x, y), hills[0]), dist((x, y), hills[1]));
                let d = a.min(b);
                s.rank = d;
                s.never = (a - b).abs() + n < 5.;
                s.open = (a - b).abs() + n < 12. || ((d + n) % ring - ring + 2.).abs() < 2.;
                s.high = 1.1 - d / (hh * 0.62);
                s.low = 1. - (a - b).abs() / 34.;
            });
            let hollow = spot(cx, cy - hh * 0.1);
            lay.ways = hills
                .iter()
                .map(|h| vec![trail, spot(h.0, h.1 + 14.)])
                .chain([vec![
                    spot(hills[0].0 + 15., hills[0].1),
                    hollow,
                    spot(hills[1].0 - 15., hills[1].1),
                ]])
                .collect();
            lay.streams = vec![vec![(w / 2, 1), hollow, spot(cx, cy + hh * 0.35)]];
        }
        "ranks" => {
            let tilt = side * some(16, 34);
            let (sin, cos) = tilt.sin_cos();
            let row = 25.;
            let turned = |x: f32, y: f32| {
                let (dx, dy) = (x - cx, y - cy);
                (dx * cos + dy * sin, dy * cos - dx * sin)
            };
            lay.each(|s, x, y| {
                let (p, q) = turned(x, y);
                let band = q.rem_euclid(row);
                s.open = band < 4.5 || (p.abs() < 5.);
                // The chiefs lie at the head of each row, by the lane that
                // cuts them all.
                s.rank = p.abs() + q.abs() * 0.15;
                s.high = 0.7 - p.abs() / (hw * 0.7);
                s.low = (p.abs() - hw * 0.75) / (hw * 0.5);
            });
            let back = |p: f32, q: f32| spot(cx + p * cos - q * sin, cy + q * cos + p * sin);
            lay.ways = vec![vec![trail, back(0., hh * 0.7), back(0., -hh * 0.85)]];
            for k in -4..=4 {
                let q = k as f32 * row + 2.;
                if q.abs() < hh * 0.7 && k % 2 == 0 {
                    lay.ways.push(vec![back(-hw * 0.7, q), back(hw * 0.7, q)]);
                }
            }
        }
        _ => {
            let r = hh * 0.36;
            lay.each(|s, x, y| {
                let d = dist((x, y), (cx, cy));
                s.high = 0.8 - (d - r).max(0.) / 26.;
                s.low = (d - hh) / 60.;
            });
            lay.ways = vec![
                vec![trail, spot(cx, cy + r * 0.4)],
                vec![
                    spot(cx - side * hw * 0.85, cy - hh * 0.4),
                    spot(cx - side * r, cy),
                ],
            ];
            lay.streams = vec![vec![
                spot(cx + side * hw * 0.35, 2.),
                spot(cx + side * hw * 0.62, cy - hh * 0.1),
                spot(cx + side * (cx - 2.), cy + hh * 0.3),
            ]];
        }
    }
    lay
}

/// Where a mound's middle lies.
fn middle(r: (i32, i32, i32, i32)) -> (i32, i32) {
    (r.0 + r.2 / 2, r.1 + r.3 / 2)
}

/// Lays the mounds of a field out by its lie. The rings go on as they
/// always have; every other shape is filled from its best places outward,
/// the greatest mounds first.
pub(crate) fn layout(
    world: &mut World,
    seed: u64,
    profile: &FieldProfile,
    id: &str,
    land: Option<&Around>,
    mut wanted: Vec<Plan>,
) -> (Vec<Plan>, Lay) {
    let id = &lie(id).id;
    let mut lay = draw(id, seed, profile, wanted.len());
    if let Some(around) = land {
        lay.set_in(around);
    }
    let lay = lay;
    if id == CROWN {
        return (crate::rings::layout(world, seed, profile, wanted), lay);
    }
    let c = &content().mounds;
    let mut rng = stage_rng(seed, "mounds on the land");
    let (w, h) = lay.size;
    let margin = i32::from(profile.margin);
    let spacing = i32::from(profile.mound_spacing);
    let trail = (w / 2 - 5, h - margin - 8, 11, margin + 8);
    let real = |p: &Plan| c.states[p.state].has_crypt;
    wanted.sort_by_key(|p| {
        let prestige = (
            c.states[p.state].traps_armed,
            p.rank as u8,
            c.states[p.state].goods_value,
        );
        (real(p), p.size, prestige, p.rect.2 * p.rect.3)
    });

    // Counts of kept ground, summed from the corner, so that a whole
    // footprint is looked up at once.
    let sums = |mask: &[bool]| {
        let mut sum = vec![0i32; ((w + 1) * (h + 1)) as usize];
        for y in 0..h {
            for x in 0..w {
                let at = |x: i32, y: i32| sum[(y * (w + 1) + x) as usize];
                let v =
                    at(x + 1, y) + at(x, y + 1) - at(x, y) + i32::from(mask[(y * w + x) as usize]);
                sum[((y + 1) * (w + 1) + x + 1) as usize] = v;
            }
        }
        sum
    };
    let (open, never) = (sums(&lay.open), sums(&lay.never));
    let any = |sum: &[i32], (x, y, mw, mh): (i32, i32, i32, i32)| {
        let at = |x: i32, y: i32| sum[(y * (w + 1) + x) as usize];
        at(x + mw, y + mh) + at(x, y) - at(x + mw, y) - at(x, y + mh) > 0
    };
    let fits = |plans: &[Plan], r: (i32, i32, i32, i32), space: i32, strict: bool| {
        !any(&never, r)
            && !(strict && any(&open, r))
            && gap(r, trail) >= 1
            && plans.iter().all(|o| gap(r, o.rect) >= space)
    };
    let stray = Noise::new(&mut rng, lay.size, 6);
    let best = |plans: &[Plan], p: &Plan, plot: Option<(i32, i32)>, space: i32, strict: bool| {
        let (mw, mh) = (p.rect.2, p.rect.3);
        let mut best: Option<(f32, (i32, i32, i32, i32))> = None;
        for y in margin..h - margin - mh {
            for x in margin..=w - margin - mw {
                let rect = (x, y, mw, mh);
                let (a, b) = middle(rect);
                let cost = match plot {
                    // Kin lie where there was room, not in rows.
                    Some(q) => {
                        dist((a as f32, b as f32), (q.0 as f32, q.1 as f32)) + 14. * stray.get(a, b)
                    }
                    None => lay.rank[(b * w + a) as usize],
                };
                if best.is_none_or(|(least, _)| cost < least) && fits(plans, rect, space, strict) {
                    best = Some((cost, rect));
                }
            }
        }
        best.map(|(_, rect)| rect)
    };

    let mut plans: Vec<Plan> = Vec::with_capacity(wanted.len());
    // The greatest mound in its seat, or as near as it goes.
    if let Some(mut p) = wanted.pop() {
        let seat = lay.seat.or(lay.plots.first().copied());
        // An island's shore is kept ground, so the seat itself is not asked.
        let (x, y) = seat.unwrap_or((w / 2, h / 2));
        p.rect.0 = (x - p.rect.2 / 2).clamp(margin, w - margin - p.rect.2);
        p.rect.1 = (y - p.rect.3 / 2).clamp(margin, h - margin - p.rect.3 - 1);
        let (x, y, mw, mh) = p.rect;
        let washed = land.is_some_and(|around| {
            let (dx, dy) = around.shift;
            (y - 4..y + mh + 4)
                .any(|b| (x - 4..x + mw + 4).any(|a| around.land.river(a + dx, b + dy) > 0.))
        });
        if washed {
            p.rect = best(&plans, &p, None, spacing, false).unwrap_or(p.rect);
        }
        plans.push(p);
    }
    // A cairn by the trail, robbed already if the field rolled any robbed.
    if let Some(i) = wanted.iter().position(real) {
        if let Some(robbed) = wanted
            .iter()
            .position(|p| c.states[p.state].id == "plundered")
        {
            let state = wanted[robbed].state;
            wanted[robbed].state = wanted[i].state;
            wanted[i].state = state;
        }
        let side = rng.choose(&[-1, 1]);
        let (mw, mh) = (wanted[i].rect.2, wanted[i].rect.3);
        let mut tries = [side, -side].into_iter().flat_map(|s| {
            (spacing..spacing * 2).flat_map(move |dx| {
                (0..5).map(move |up| {
                    let y = h - margin - spacing / 2 - mh / 2 - up * 2;
                    (w / 2 + s * dx - mw / 2, y.min(h - margin - mh - 1), mw, mh)
                })
            })
        });
        if let Some(rect) = tries.find(|&r| fits(&plans, r, spacing, false)) {
            let mut p = wanted.remove(i);
            p.rect = rect;
            plans.push(p);
        }
    }
    let mut turn = 1;
    while let Some(mut p) = wanted.pop() {
        let plot = (!lay.plots.is_empty()).then(|| lay.plots[turn % lay.plots.len()]);
        turn += 1;
        let rect = best(&plans, &p, plot, spacing, true)
            .or_else(|| best(&plans, &p, None, spacing, false))
            .or_else(|| {
                // The last few of a crowded field stand closer.
                (spacing * 2 / 3..spacing)
                    .rev()
                    .find_map(|space| best(&plans, &p, None, space, false))
            });
        if let Some(rect) = rect {
            p.rect = rect;
            plans.push(p);
        }
    }
    (plans, lay)
}
