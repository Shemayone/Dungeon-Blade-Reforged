//! What goes on in the camp of its own accord: the carts that come up the
//! south road and are unloaded, the newcomers, those who sit at their fires
//! and those who practise in the ring.
//!
//! None of them is an actor and none is saved. Where they are is read off
//! `data/camp_life.ron` and the clock, as the people of the village are, so
//! no dice are rolled for them and the camp is the same for who comes back
//! to it. They step aside for the looter, and so does a cart.

use std::collections::{BTreeMap, BinaryHeap};
use std::sync::{Arc, LazyLock, Mutex};

use serde::Deserialize;

use crate::camp_land;
use crate::data::data;
use crate::geom::{Dir8, GridPos};
use crate::light::{turn_of_day, DAY_TURNS, NIGHT_TURNS};
use crate::settlement::Plot;
use crate::tile::Tile;
use crate::world::{Event, World};

const DAY: u64 = DAY_TURNS + NIGHT_TURNS;

/// The place in the file that means "down the south road, out of sight".
const ROAD: Spot = (0, 0);

/// How many tiles a cart and what draws it take up.
const RIG: i32 = 4;

/// Turns somebody who carries things stands at either end.
const HEAVE: u64 = 4;

type Spot = (i32, i32);

/// What somebody has on their shoulder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Load {
    Sack,
    Crate,
    Cask,
}

/// What somebody is at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Deed {
    Walk,
    Carry(Load),
    Stand,
    Sit,
    Eat,
    Mend,
    Cook,
    Wash,
    Hang,
    Pitch,
    Dig,
    Spar,
    Strike,
    Shoot,
    Watch,
    Guard,
    Sleep,
    /// Not in the camp at all.
    Away,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stint {
    at: u64,
    to: Spot,
    does: Deed,
    #[serde(default)]
    left: bool,
    /// Where a load goes from `to`, again and again.
    #[serde(default)]
    back: Option<Spot>,
    /// Steps about the place, by the clock, one every four turns.
    #[serde(default)]
    round: Vec<Spot>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Person {
    id: String,
    /// The pictures of them. A newcomer is somebody else every day.
    looks: Vec<String>,
    /// Where they are at dawn.
    from: Spot,
    /// Whether they lead a pack mule.
    #[serde(default)]
    mule: bool,
    day: Vec<Stint>,
}

/// What stands between the shafts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Beast {
    Horse,
    Mule,
}

/// A cart's day.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cart {
    at: u64,
    stays: u64,
    bay: Spot,
    beast: Beast,
    /// A wagon with a cover does not show what it has in it.
    #[serde(default)]
    covered: bool,
    /// It comes in empty and goes out laden.
    #[serde(default)]
    fetches: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    /// The bends of the cart road, from the edge of the map in.
    lane: Vec<Spot>,
    carts: Vec<Cart>,
    forewoman: Spot,
    people: Vec<Person>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct PersonText {
    name: String,
    examine: String,
    lines: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct CartText {
    name: String,
    horse: String,
    mule: String,
    coming: String,
    unloading: String,
    loading: String,
    going: String,
    lines: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    doing: BTreeMap<Deed, String>,
    people: BTreeMap<String, PersonText>,
    signs: BTreeMap<crate::camp::Face, String>,
    cart: CartText,
    crew: PersonText,
}

static BOOK: LazyLock<Book> = LazyLock::new(|| {
    crate::country::load(
        "data/camp_life.ron",
        include_str!("../../../data/camp_life.ron"),
        parse,
    )
});

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    crate::country::load(
        "data/text/camp_life.ron",
        include_str!("../../../data/text/camp_life.ron"),
        |s| ron::from_str(s).map_err(|e| format!("data/text/camp_life.ron: {e}")),
    )
});

fn parse(source: &str) -> Result<Book, String> {
    let b: Book = ron::from_str(source).map_err(|e| format!("data/camp_life.ron: {e}"))?;
    if b.lane.len() < 2 || b.lane.windows(2).any(|w| w[0].0 <= w[1].0) {
        return Err("data/camp_life.ron: the lane runs from east to west".into());
    }
    for c in &b.carts {
        let way = (b.lane[0].0 - c.bay.0) as u64;
        if c.at + 2 * way + c.stays + 8 > DAY || c.bay.0 >= b.lane[b.lane.len() - 1].0 {
            return Err(format!("data/camp_life.ron: the cart at {} is wrong", c.at));
        }
    }
    for p in &b.people {
        let sorted = p.day.windows(2).all(|w| w[0].at < w[1].at);
        let home = p.day.last().is_some_and(|s| {
            s.at < DAY
                && matches!(s.does, Deed::Sleep | Deed::Away)
                && (s.to == p.from || p.from == ROAD || p.from == b.lane[0])
        });
        if !sorted || !home || p.looks.is_empty() {
            return Err(format!("data/camp_life.ron: the day of {} is wrong", p.id));
        }
    }
    Ok(b)
}

/// Where the forewoman of the palisade stands, by her timber.
pub fn forewoman_stand() -> (i32, i32) {
    BOOK.forewoman
}

// ---- the ways they go ------------------------------------------------------

/// The camp as somebody on foot has it.
struct Ground {
    w: i32,
    h: i32,
    /// What a tile costs to walk on, and 0 where nobody does.
    cost: Vec<u32>,
    /// The last of the south road that can be walked to.
    road: Spot,
}

impl Ground {
    fn of(world: &World, level: usize) -> Self {
        let (w, h) = camp_land::size();
        let rows = &data().camp.map;
        let cost = (0..w * h)
            .map(|n| {
                let (x, y) = (n % w, n / w);
                match rows[y as usize].as_bytes()[x as usize] {
                    b',' | b':' => 2,
                    b'.' => 3,
                    b' ' if world.levels[level].tile(x, y) == Tile::Path => 2,
                    _ => 0,
                }
            })
            .collect();
        let mut ground = Self {
            w,
            h,
            cost,
            road: ROAD,
        };
        let gate = data().camp.signpost().expect("the camp has a signpost");
        let start = (gate.0 - 1, gate.1);
        let reached = ground.reach(start, None);
        ground.road = (0..w * h)
            .map(|n| (n % w, n / w))
            .filter(|&(x, y)| {
                rows[y as usize].as_bytes()[x as usize] == b' '
                    && camp_land::inside(x, y)
                    && reached[(y * w + x) as usize].is_some()
            })
            .max_by_key(|&(x, y)| (y, -(x - gate.0).abs()))
            .unwrap_or(start);
        ground
    }

    /// Every tile that can be walked to, with the one before it.
    fn reach(&self, from: Spot, to: Option<Spot>) -> Vec<Option<(u32, i32)>> {
        let map = &data().camp;
        let at = |p: Spot| p.1 * self.w + p.0;
        let plots = to.map(|to| (map.plot(from.0, from.1), map.plot(to.0, to.1)));
        let mut best = vec![None; (self.w * self.h) as usize];
        best[at(from) as usize] = Some((0, at(from)));
        let mut queue = BinaryHeap::from([(std::cmp::Reverse(0), at(from))]);
        while let Some((std::cmp::Reverse(gone), n)) = queue.pop() {
            let p = (n % self.w, n / self.w);
            if Some(p) == to {
                break;
            }
            if best[n as usize].is_some_and(|(b, _)| gone > b) {
                continue;
            }
            for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                let q = (p.0 + dx, p.1 + dy);
                if !(0..self.w).contains(&q.0) || !(0..self.h).contains(&q.1) {
                    continue;
                }
                let step = if Some(q) == to {
                    2
                } else {
                    self.cost[at(q) as usize]
                };
                let (a, b) = (map.plot(p.0, p.1), map.plot(q.0, q.1));
                let strange = b.is_some() && plots.is_none_or(|(from, to)| b != from && b != to);
                let (u, v) = (GridPos::new(0, p.0, p.1), GridPos::new(0, q.0, q.1));
                if step == 0 || strange || !Plot::connects(u, v, a, b) {
                    continue;
                }
                let gone = gone + step;
                if best[at(q) as usize].is_none_or(|(b, _)| gone < b) {
                    best[at(q) as usize] = Some((gone, n));
                    queue.push((std::cmp::Reverse(gone), at(q)));
                }
            }
        }
        best
    }

    fn way(&self, from: Spot, to: Spot) -> Option<Vec<Spot>> {
        let best = self.reach(from, Some(to));
        let mut n = to.1 * self.w + to.0;
        let mut way = vec![to];
        while (n % self.w, n / self.w) != from {
            n = best[n as usize]?.1;
            way.push((n % self.w, n / self.w));
        }
        way.reverse();
        Some(way)
    }
}

struct Leg {
    from: u64,
    way: Vec<Spot>,
    then: &'static Stint,
    /// The way of a load, there and back.
    haul: Vec<Spot>,
}

impl Leg {
    /// Where they are after so many turns of what they came for, which way
    /// they face, and what they are doing.
    fn at_work(&self, gone: u64, clock: u64) -> (Spot, Option<bool>, Deed) {
        let s = self.then;
        let to = *self.way.last().expect("a way has an end");
        if let Some(&(dx, dy)) = s.round.get((clock / 4) as usize % s.round.len().max(1)) {
            return ((to.0 + dx, to.1 + dy), Some(!s.left), s.does);
        }
        if self.haul.len() < 2 {
            return (to, Some(!s.left), s.does);
        }
        let last = self.haul.len() as u64 - 1;
        let n = gone % (2 * (last + HEAVE));
        let (step, out) = if n < last + HEAVE {
            (n.saturating_sub(HEAVE), true)
        } else {
            (last - (n - last - HEAVE).saturating_sub(HEAVE), false)
        };
        let pos = self.haul[step as usize];
        let next = if out {
            (step + 1).min(last)
        } else {
            step.saturating_sub(1)
        };
        let dx = self.haul[next as usize].0 - pos.0;
        let does = if out && step > 0 { s.does } else { Deed::Walk };
        (pos, (dx != 0).then_some(dx > 0), does)
    }
}

type Days = Vec<Vec<Leg>>;

/// The ways of everybody through the day, for each country lately walked
/// in: the south road does not run the same in all.
static DAYS: Mutex<Vec<(u64, Arc<Days>)>> = Mutex::new(Vec::new());

fn days(world: &World, level: usize) -> Arc<Days> {
    let seed = world.country_seed();
    let mut kept = DAYS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, days)) = kept.iter().find(|(s, _)| *s == seed) {
        return days.clone();
    }
    let ground = Ground::of(world, level);
    let place = |p: Spot| if p == ROAD { ground.road } else { p };
    let days: Days = BOOK
        .people
        .iter()
        .map(|p| {
            let mut here = place(p.from);
            let mut legs = Vec::new();
            for (n, s) in p.day.iter().enumerate() {
                let to = place(s.to);
                let way = ground
                    .way(here, to)
                    .unwrap_or_else(|| panic!("camp_life.ron: {} cannot get to {to:?}", p.id));
                let there = s.at + way.len() as u64 - 1;
                let until = p.day.get(n + 1).map_or(DAY, |next| next.at);
                assert!(
                    there < until || matches!(s.does, Deed::Sleep | Deed::Away),
                    "camp_life.ron: {} has no time for {s:?}",
                    p.id
                );
                let haul = s.back.map_or(Vec::new(), |b| {
                    ground
                        .way(to, b)
                        .unwrap_or_else(|| panic!("camp_life.ron: {} cannot get to {b:?}", p.id))
                });
                let leg = Leg {
                    from: s.at,
                    way,
                    then: s,
                    haul,
                };
                here = leg.at_work(until.saturating_sub(there), until).0;
                legs.push(leg);
            }
            legs
        })
        .collect();
    let days = Arc::new(days);
    if kept.len() >= 4 {
        kept.remove(0);
    }
    kept.push((seed, days.clone()));
    days
}

/// Somebody of the camp, as they are at one turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Soul {
    /// Their place in the list.
    pub n: usize,
    pub id: &'static str,
    /// The name of their picture.
    pub look: &'static str,
    pub pos: GridPos,
    pub does: Deed,
    pub facing_right: bool,
    /// Where the mule they lead stands.
    pub mule: Option<GridPos>,
}

/// A cart on the road or in the yard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rig {
    pub n: usize,
    /// The tiles it takes up, the west end first.
    pub cells: [GridPos; RIG as usize],
    pub facing_right: bool,
    pub beast: Beast,
    /// 0 is full, 1 half, 2 empty and 3 a covered wagon.
    pub load: u32,
    pub rolling: bool,
    /// Tiles it has come, for the wheels and the legs.
    pub gone: u32,
}

/// How far down the lane lies at a column, for a cart bound for a bay.
fn lane_at(x: i32, bay: Spot) -> i32 {
    let mut a = BOOK.lane[0];
    for &b in BOOK.lane[1..].iter().chain([&bay]) {
        if x >= b.0 {
            let t = (a.0 - x).max(0) as f32 / (a.0 - b.0) as f32;
            return (a.1 as f32 + (b.1 - a.1) as f32 * t).round() as i32;
        }
        a = b;
    }
    bay.1
}

/// Everybody of the camp by the name of their picture.
pub fn looks() -> impl Iterator<Item = &'static str> {
    BOOK.people
        .iter()
        .flat_map(|p| p.looks.iter().map(String::as_str))
        .chain([FOREWOMAN, NAVVY, CARTER])
}

/// The pictures of the forewoman, of her crew and of a carter.
const FOREWOMAN: &str = "folk_aldith";
const NAVVY: &str = "folk_navvy";
pub const CARTER: &str = "folk_carter";

impl World {
    /// The people who are about in the camp, those in sight and those not.
    pub fn camp_souls(&self) -> Vec<Soul> {
        let Some(level) = self.camp.level.filter(|_| self.at_camp()) else {
            return Vec::new();
        };
        let mut taken: Vec<GridPos> = self
            .actors()
            .filter(|(_, a)| a.alive && a.pos.level == level)
            .map(|(_, a)| a.pos)
            .chain(self.camp_walkers().iter().map(|w| w.pos))
            .chain(self.forewoman())
            .collect();
        let rigs = self.camp_rigs();
        taken.extend(rigs.iter().flat_map(|r| r.cells));
        let (turn, t) = (self.turn(), turn_of_day(self.turn()));
        let days = days(self, level);
        let mut all = Vec::new();
        for (n, (person, legs)) in BOOK.people.iter().zip(days.iter()).enumerate() {
            let Some(leg) = legs.iter().rev().find(|l| l.from <= t) else {
                continue;
            };
            let gone = (t - leg.from) as usize;
            let last = leg.way.len() - 1;
            let (at, right, does) = if gone < last {
                (leg.way[gone], None, Deed::Walk)
            } else {
                leg.at_work((gone - last) as u64, t)
            };
            if matches!(does, Deed::Away | Deed::Sleep) {
                continue;
            }
            // Keep the last way they faced through a stretch up or down.
            let facing_right = right.unwrap_or_else(|| {
                leg.way[..(gone + 2).min(last + 1)]
                    .windows(2)
                    .rev()
                    .find(|w| w[0].0 != w[1].0)
                    .is_none_or(|w| w[1].0 > w[0].0)
            });
            let pos = GridPos::new(level, at.0, at.1);
            let Some(pos) = self.stand_aside(pos, &taken) else {
                continue;
            };
            taken.push(pos);
            let mule = person.mule.then(|| {
                let behind = if gone > 0 && gone <= last {
                    leg.way[gone - 1]
                } else {
                    leg.way[last.saturating_sub(1)]
                };
                GridPos::new(level, behind.0, behind.1)
            });
            all.push(Soul {
                n,
                id: &person.id,
                look: &person.looks[(turn / DAY) as usize % person.looks.len()],
                pos,
                does,
                facing_right,
                mule: mule.filter(|m| *m != pos && !taken.contains(m)),
            });
        }
        self.crew_of_the_palisade(&mut all, &taken);
        all
    }

    /// Somebody's place, or the next to it if it is taken.
    fn stand_aside(&self, pos: GridPos, taken: &[GridPos]) -> Option<GridPos> {
        if !taken.contains(&pos) {
            return Some(pos);
        }
        let plot = self.camp_plot(pos);
        Dir8::ALL
            .into_iter()
            .map(|d| d.delta())
            .map(|(dx, dy)| pos.offset(dx, dy))
            .find(|p| {
                matches!(self.camp_tile(*p), Some('.' | ',' | ':'))
                    && self.camp_plot(*p) == plot
                    && !taken.contains(p)
            })
    }

    /// The forewoman by her timber, and two at the part in hand.
    fn crew_of_the_palisade(&self, all: &mut Vec<Soul>, taken: &[GridPos]) {
        let n = BOOK.people.len();
        if let Some(pos) = self.forewoman().filter(|p| self.player().pos != *p) {
            all.push(Soul {
                n,
                id: "aldith",
                look: FOREWOMAN,
                pos,
                does: Deed::Stand,
                facing_right: false,
                mule: None,
            });
        }
        let Some(level) = self.camp.level.filter(|_| self.palisade_crew()) else {
            return;
        };
        let trench = self.palisade_trench();
        for (k, &(x, y)) in trench.iter().step_by(4).take(2).enumerate() {
            // They stand on the camp's side of it.
            let pos = Dir8::ALL
                .into_iter()
                .map(|d| d.delta())
                .map(|(dx, dy)| GridPos::new(level, x + dx, y + dy))
                .filter(|p| {
                    matches!(self.camp_tile(*p), Some('.' | ','))
                        && !taken.contains(p)
                        && !all.iter().any(|s| s.pos == *p)
                })
                .min_by_key(|p| {
                    (p.x - camp_land::HEART.0).pow(2) + (p.y - camp_land::HEART.1).pow(2)
                });
            if let Some(pos) = pos {
                all.push(Soul {
                    n: n + 1 + k,
                    id: "navvy",
                    look: NAVVY,
                    pos,
                    does: Deed::Dig,
                    facing_right: x >= pos.x,
                    mule: None,
                });
            }
        }
    }

    /// The carts on the road through the camp and in the yard. One that
    /// would roll over somebody goes round them.
    pub fn camp_rigs(&self) -> Vec<Rig> {
        let Some(level) = self.camp.level.filter(|_| self.at_camp()) else {
            return Vec::new();
        };
        let t = turn_of_day(self.turn());
        let east = BOOK.lane[0].0;
        let mut out: Vec<Rig> = Vec::new();
        for (n, c) in BOOK.carts.iter().enumerate() {
            let Some(s) = t.checked_sub(c.at) else {
                continue;
            };
            let way = (east - c.bay.0) as u64;
            let (x, facing_right, rolling) = if s < way {
                (east - s as i32, false, true)
            } else if s < way + c.stays {
                // It turns round when the work is half done.
                (c.bay.0, s >= way + c.stays / 2, false)
            } else if s < 2 * way + c.stays {
                (c.bay.0 + (s - way - c.stays) as i32, true, true)
            } else {
                continue;
            };
            let part = if s < way {
                0
            } else {
                (3 * (s - way) / c.stays).min(2) as u32
            };
            let load = match (c.covered, c.fetches) {
                (true, _) => 3,
                (_, true) => 2 - part,
                _ => part,
            };
            let cells = |dy: i32| -> [GridPos; RIG as usize] {
                std::array::from_fn(|k| {
                    let x = x + k as i32;
                    GridPos::new(level, x, lane_at(x, c.bay) + dy)
                })
            };
            let free = |cells: &[GridPos; RIG as usize]| {
                !cells
                    .iter()
                    .any(|p| self.actor_at(*p).is_some() || out.iter().any(|r| r.cells.contains(p)))
            };
            let open = |cells: &[GridPos; RIG as usize]| {
                cells
                    .iter()
                    .all(|p| matches!(self.camp_tile(*p), None | Some('.' | ',')))
            };
            let ways = [0, 1, -1, 2, -2];
            let cells = ways
                .into_iter()
                .map(cells)
                .find(|c| free(c) && open(c))
                .or_else(|| ways.into_iter().map(cells).find(free))
                .unwrap_or_else(|| cells(0));
            out.push(Rig {
                n,
                cells,
                facing_right,
                beast: c.beast,
                load,
                rolling,
                gone: if rolling {
                    (x - east).unsigned_abs()
                } else {
                    0
                },
            });
        }
        out
    }

    /// Whether a cart stands on a tile, or rolls over it this turn.
    pub(crate) fn rig_on(&self, pos: GridPos) -> bool {
        Some(pos.level) == self.camp.level
            && BOOK.lane.iter().map(|p| p.1).min() <= Some(pos.y + 3)
            && self.camp_rigs().iter().any(|r| r.cells.contains(&pos))
    }

    /// Whoever of the camp's own people stands on a tile in plain sight.
    pub fn soul_at(&self, pos: GridPos) -> Option<Soul> {
        (Some(pos.level) == self.camp.level && self.is_visible(pos) && !self.covered(pos))
            .then(|| self.camp_souls().into_iter().find(|s| s.pos == pos))?
    }

    fn soul_text(id: &str) -> &'static PersonText {
        WORDS.people.get(id).unwrap_or(&WORDS.crew)
    }

    /// What is seen of a tile where somebody of the camp or a cart is.
    pub fn camp_life_name(&self, pos: GridPos) -> Option<String> {
        if let Some(s) = self.soul_at(pos) {
            if s.id == "aldith" {
                return Some(crate::palisade::WORDS.forewoman.clone());
            }
            let t = Self::soul_text(s.id);
            return Some(format!("{}, {}", t.examine, WORDS.doing[&s.does]));
        }
        let rig = self.rig_at(pos)?;
        let w = &WORDS.cart;
        let beast = match rig.beast {
            Beast::Horse => &w.horse,
            Beast::Mule => &w.mule,
        };
        let does = match (rig.rolling, rig.facing_right) {
            (true, false) => &w.coming,
            (true, true) => &w.going,
            _ if BOOK.carts[rig.n].fetches => &w.loading,
            _ => &w.unloading,
        };
        Some(format!("{beast}, {does}"))
    }

    fn rig_at(&self, pos: GridPos) -> Option<Rig> {
        if Some(pos.level) != self.camp.level || !self.is_visible(pos) {
            return None;
        }
        self.camp_rigs()
            .into_iter()
            .find(|r| r.cells.contains(&pos))
    }

    /// What a tile of the camp has to tell at a glance: who is there and what
    /// they are at, what a trade sign stands for, or how far the palisade is.
    pub fn camp_caption(&self, pos: GridPos) -> Option<String> {
        if Some(pos.level) != self.camp.level || !self.is_visible(pos) || self.covered(pos) {
            return None;
        }
        self.camp_life_name(pos)
            .or_else(|| self.sign_words(pos).map(str::to_string))
            .or_else(|| self.palisade_name(pos))
    }

    pub(crate) fn sign_words(&self, pos: GridPos) -> Option<&'static str> {
        self.sign_at(pos).map(|face| WORDS.signs[&face].as_str())
    }

    /// Whether somebody on a tile has a word for the looter: one of the
    /// camp's people, or the carter on a cart.
    pub(crate) fn camp_hails(&self, pos: GridPos) -> bool {
        self.soul_at(pos).is_some() || self.rig_at(pos).is_some()
    }

    /// What they are called, for a menu.
    pub fn camp_hail_name(&self, pos: GridPos) -> Option<&'static str> {
        match self.soul_at(pos) {
            Some(s) if s.id == "aldith" => Some("Aldith Crane"),
            Some(s) => Some(&Self::soul_text(s.id).name),
            None => self.rig_at(pos).map(|_| WORDS.cart.name.as_str()),
        }
    }

    /// The looter speaks to whoever of the camp is on a tile. They have a
    /// line for it, and the next day another.
    pub(crate) fn talk_to_soul(&mut self, pos: GridPos, events: &mut Vec<Event>) -> bool {
        let Some(name) = self.camp_hail_name(pos) else {
            return false;
        };
        let hour = (turn_of_day(self.turn()) / 1200) as usize;
        let pick = |lines: &'static [String], n: usize| {
            &lines[(self.day() as usize * 2 + hour + n) % lines.len()]
        };
        let line = match self.soul_at(pos) {
            Some(s) if s.id == "aldith" => self.forewoman_says(),
            Some(s) => format!("\"{}\"", pick(&Self::soul_text(s.id).lines, 0)),
            None => {
                let n = self.rig_at(pos).map_or(0, |r| r.n);
                format!("\"{}\"", pick(&WORDS.cart.lines, n))
            }
        };
        events.push(Event::Message(format!("{name}: {line}")));
        true
    }

    /// For the test scripts: everybody who is about and every cart. "at N"
    /// first moves the clock on to turn N of the day, and "by X,Y" stands
    /// the looter on or near a tile of the camp.
    pub fn qa_camp_life(&mut self, what: &str) -> String {
        if let Some(t) = what.strip_prefix("at ").and_then(|t| t.parse::<u64>().ok()) {
            let today = self.turn() - turn_of_day(self.turn()) + t;
            let to = if today < self.turn() {
                today + DAY
            } else {
                today
            };
            self.qa_clock_to(to);
            self.palisade_turn();
        }
        let place = what.strip_prefix("by ").and_then(|p| p.split_once(','));
        if let (Some((x, y)), Some(level)) = (place, self.camp.level.filter(|_| self.at_camp())) {
            let at = |n: &str| n.trim().parse::<i32>().unwrap_or(0);
            let near = (0..12)
                .flat_map(|r: i32| (-r..=r).flat_map(move |d| [(d, -r), (d, r), (-r, d), (r, d)]))
                .map(|(dx, dy)| GridPos::new(level, at(x) + dx, at(y) + dy))
                .find(|p| self.creature_can_enter(*p) && self.actor_at(*p).is_none());
            if let Some(p) = near {
                self.player_mut().pos = p;
            }
        }
        self.refresh_sight();
        let souls = self.camp_souls();
        let rigs = self.camp_rigs();
        let who = souls
            .iter()
            .map(|s| format!("{} {},{} {:?}", s.id, s.pos.x, s.pos.y, s.does));
        let carts = rigs
            .iter()
            .map(|r| format!("cart {},{} load {}", r.cells[0].x, r.cells[0].y, r.load));
        who.chain(carts).collect::<Vec<_>>().join("; ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::schedule::TURN;
    use crate::world::{Interaction, InteractionTarget};

    fn camp() -> World {
        let bg = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", bg.character(), Some(bg));
        w.start_at_camp(30);
        w
    }

    fn at(w: &mut World, turn: u64) {
        w.time = turn * TURN;
    }

    #[test]
    fn everybody_of_the_camp_gets_where_they_are_going_on_foot() {
        let bg = Background::Thief;
        for seed in [7, 11, 40, 113] {
            let mut w = World::new_region_game(seed, "Ansa", bg.character(), Some(bg), &mut |_| {});
            w.start_at_camp(30);
            let level = w.camp.level.unwrap();
            let days = days(&w, level);
            for (person, legs) in BOOK.people.iter().zip(days.iter()) {
                let mut last: Option<Spot> = None;
                for t in 0..DAY {
                    let Some(leg) = legs.iter().rev().find(|l| l.from <= t) else {
                        continue;
                    };
                    let gone = (t - leg.from) as usize;
                    let end = leg.way.len() - 1;
                    let here = if gone < end {
                        leg.way[gone]
                    } else {
                        leg.at_work((gone - end) as u64, t).0
                    };
                    if let Some(p) = last {
                        let far = (p.0 - here.0).abs().max((p.1 - here.1).abs());
                        assert!(
                            far <= 1,
                            "{} jumps from {p:?} to {here:?} at {t}",
                            person.id
                        );
                    }
                    let seat = "e1".contains(
                        data().camp.map[here.1 as usize].as_bytes()[here.0 as usize] as char,
                    );
                    let place = GridPos::new(level, here.0, here.1);
                    let plot = data().camp.plot(here.0, here.1).is_some();
                    assert!(
                        seat || plot || w.levels[level].tile(place.x, place.y).is_walkable(),
                        "{} walks through {place:?}",
                        person.id
                    );
                    last = Some(here);
                }
            }
        }
    }

    #[test]
    fn everybody_and_every_board_has_words() {
        for p in &BOOK.people {
            let t = WORDS
                .people
                .get(&p.id)
                .unwrap_or_else(|| panic!("{}", p.id));
            assert!(!t.lines.is_empty() && !t.name.is_empty());
            for s in &p.day {
                assert!(WORDS.doing.contains_key(&s.does), "{:?}", s.does);
            }
        }
        for s in &data().camp.signs {
            assert!(WORDS.signs.contains_key(&s.face), "{:?}", s.face);
        }
        assert_eq!(WORDS.people.len(), BOOK.people.len());
    }

    #[test]
    fn a_cart_comes_in_is_unloaded_and_goes_again() {
        let mut w = camp();
        let c = BOOK.carts[0];
        let way = (BOOK.lane[0].0 - c.bay.0) as u64;
        at(&mut w, c.at - 1);
        assert!(w.camp_rigs().is_empty());
        at(&mut w, c.at + 5);
        let first = w.camp_rigs()[0];
        assert!(first.rolling && !first.facing_right && first.load == 0);
        let mut loads = Vec::new();
        for t in (0..c.stays).step_by(20) {
            at(&mut w, c.at + way + t);
            let r = w.camp_rigs()[0];
            assert!(!r.rolling);
            assert_eq!((r.cells[0].x, r.cells[0].y), c.bay);
            assert!(!w.is_passable(r.cells[1]));
            loads.push(r.load);
        }
        assert!(loads.is_sorted() && loads.contains(&1) && loads.last() == Some(&2));
        at(&mut w, c.at + way + c.stays + 10);
        assert!(w.camp_rigs()[0].facing_right && w.camp_rigs()[0].rolling);
        at(&mut w, c.at + 2 * way + c.stays);
        assert!(w.camp_rigs().iter().all(|r| r.n != 0));
    }

    #[test]
    fn nobody_is_rolled_over_or_stood_upon() {
        let mut w = camp();
        let level = w.camp.level.unwrap();
        let c = BOOK.carts[0];
        let way = (BOOK.lane[0].0 - c.bay.0) as u64;
        for s in (10..way + 40).step_by(3) {
            at(&mut w, c.at + s);
            w.player_mut().pos = GridPos::new(level, 1, 1);
            let cells = w.camp_rigs()[0].cells;
            for p in cells
                .into_iter()
                .filter(|p| crate::camp_land::inside(p.x, p.y))
            {
                w.player_mut().pos = p;
                assert!(w.camp_rigs().iter().all(|r| !r.cells.contains(&p)), "{p:?}");
                assert!(w.is_passable(p));
            }
        }
        // At noon somebody is on every tile they go to only once.
        for t in (0..DAY).step_by(97) {
            at(&mut w, t);
            let souls = w.camp_souls();
            for (n, s) in souls.iter().enumerate() {
                assert_ne!(s.pos, w.player().pos);
                assert!(!souls[..n].iter().any(|o| o.pos == s.pos), "{s:?} at {t}");
            }
        }
    }

    #[test]
    fn those_who_are_about_have_a_word_for_the_looter() {
        let mut w = camp();
        at(&mut w, 700);
        let level = w.camp.level.unwrap();
        let cook = w.camp_souls().into_iter().find(|s| s.id == "cook").unwrap();
        assert_eq!(cook.does, Deed::Cook);
        w.player_mut().pos = cook.pos.offset(0, 1);
        w.refresh_sight();
        let talk = (InteractionTarget::Walker(cook.pos), Interaction::Talk);
        assert!(w.interactions_at(cook.pos).contains(&talk));
        assert!(w
            .camp_caption(cook.pos)
            .unwrap()
            .contains("stirring the pot"));
        let before = w.turn();
        let events = w.perform(Action::Interact(talk.0, talk.1));
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.starts_with("cook: \""))));
        assert_eq!(w.turn(), before);
        // And a board says whose door it hangs by.
        let mug = GridPos::new(level, 96, 67);
        w.player_mut().pos = mug.offset(0, 2);
        w.refresh_sight();
        assert!(w.camp_caption(mug).unwrap().contains("alehouse"));
    }

    #[test]
    fn the_two_in_the_ring_stand_against_each_other() {
        let mut w = camp();
        for t in (560..1500).step_by(4) {
            at(&mut w, t);
            let two: Vec<Soul> = w
                .camp_souls()
                .into_iter()
                .filter(|s| s.does == Deed::Spar)
                .collect();
            assert_eq!(two.len(), 2, "at {t}");
            assert!(two[0].pos.distance(two[1].pos) <= 2);
            assert!(two[0].facing_right && !two[1].facing_right);
        }
    }
}
