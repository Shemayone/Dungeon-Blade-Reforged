//! The village on the Spade Road: ground that is built on, and people who
//! were there before anybody dug for silver.
//!
//! It lies on a hexagon of the open country (`wild.rs`) and is stamped on
//! that ground when the hexagon is made ([`raise`]). The map, the houses
//! and the plan of everybody's day are in `data/village.ron`, the words in
//! `data/text/village.ron`. Its roofs, edges and doors are those of the
//! camp (`settlement.rs`): a house is shut to the eye until the looter is
//! under its roof.
//!
//! Where a villager is follows from the hour alone, as with the burglars
//! of the camp: nobody here is in the scheduler, can be struck, or keeps a
//! square from the looter. The smith deals only at his anvil and the
//! alewife only behind her bar.

use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::camp::{silver, Fare, Lodging, Offer, Trader};
use crate::country::{map, Hex};
use crate::dialogue::{Dialogue, Portrait, Topic};
use crate::entity::{Condition, Material};
use crate::entity::{ItemId, ItemKind, StructureKind};
use crate::field::SURFACE;
use crate::geom::{Dir8, GridPos};
use crate::jobs::Regard;
use crate::light::{turn_of_day, LightKind, DAY_TURNS, DUSK_TURNS, NIGHT_TURNS};
use crate::loot::Find;
use crate::settlement::{Plan, Plot, Site};
use crate::talk::{Does, Who};
use crate::tile::{Cover, Growth, Tile};
use crate::world::{Event, World};
use crate::Deal;

const DAY: u64 = DAY_TURNS + NIGHT_TURNS;
/// When the lamps are lit, and when the last of them is put out.
const LAMPS: std::ops::Range<u64> = DAY_TURNS - DUSK_TURNS..5900;

// ---- the files -------------------------------------------------------------

/// What somebody is at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Doing {
    Walk,
    Stand,
    Sit,
    Eat,
    Drink,
    Sleep,
    /// At the anvil, and behind the bar.
    Smith,
    Serve,
    Draw,
    Milk,
    Feed,
    Hoe,
    Dig,
    Pick,
    /// Running at the crows.
    Scare,
    Play,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stint {
    at: u64,
    to: (i32, i32),
    does: Doing,
    #[serde(default)]
    left: bool,
    #[serde(default)]
    along: i32,
    #[serde(default = "one")]
    rows: i32,
    #[serde(default = "one_turn")]
    pace: u64,
}

fn one() -> i32 {
    1
}

fn one_turn() -> u64 {
    1
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Person {
    id: String,
    #[serde(default)]
    who: Option<Who>,
    bed: (i32, i32),
    day: Vec<Stint>,
}

/// What walks about the place on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum FowlKind {
    Goose,
    Hen,
    Dog,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Flock {
    kind: FowlKind,
    many: usize,
    ground: (i32, i32, i32, i32),
    out: (u64, u64),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lists {
    pub farrier: u32,
    pub alewife: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prices {
    pub list: Lists,
    pub iron: u32,
    pub mend: u32,
    pub spikes: u32,
    pub fare: HashMap<Fare, u32>,
    pub bed: u32,
    pub round: u32,
    /// What Tam Reddle would take for his door weight, and what it is
    /// worth.
    pub weight: (u32, u32),
}

/// Everything in `data/village.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    at: (i32, i32),
    /// The map with the houses stamped on it.
    pub map: Vec<String>,
    pub plans: HashMap<Site, Plan>,
    pub plots: Vec<Plot>,
    pub prices: Prices,
    people: Vec<Person>,
    fowl: Vec<Flock>,
    #[serde(skip)]
    plot_index: Vec<Option<usize>>,
}

/// One of the village: who they are, and what is said of and by them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonText {
    pub name: String,
    pub place: String,
    pub examine: String,
    /// On the first meeting, later by day, and over a mug. Who has no
    /// conversation says these and nothing else.
    pub first: String,
    /// On a first meeting under a roof, where `first` would not do.
    #[serde(default)]
    pub within: String,
    pub day: Vec<String>,
    pub evening: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FareWords {
    pub label: String,
    pub note: String,
    pub served: String,
}

/// The words of `data/text/village.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    pub title: String,
    pub green: String,
    pub fields: String,
    pub plots: BTreeMap<String, String>,
    pub fittings: BTreeMap<char, String>,
    pub doing: BTreeMap<Doing, String>,
    pub people: BTreeMap<String, PersonText>,
    pub fowl: BTreeMap<String, String>,
    pub arrive: Vec<String>,
    pub well: (String, String),
    pub no_digging: String,
    pub asleep: String,
    pub iron_only: String,
    pub iron_bid: String,
    pub mend: String,
    pub mended: String,
    pub spikes: String,
    pub spiked: String,
    pub fare: BTreeMap<Fare, FareWords>,
    pub bed: FareWords,
    pub round: FareWords,
    pub round_done: String,
    pub round_alone: String,
    /// One cairn, two, or more: how they are spoken of in `cairn`.
    pub heaps: Vec<String>,
    pub cairn: String,
    pub tomb: String,
    /// What is told over a round when no cairn and no tomb is left.
    pub tales: Vec<String>,
    pub marked: String,
    pub weight_gone: String,
}

fn parse(source: &str) -> Result<Book, String> {
    let mut b: Book = ron::from_str(source).map_err(|e| {
        format!(
            "data/village.ron, line {}, column {}: {}",
            e.span.start.line, e.span.start.col, e.code
        )
    })?;
    (b.map, b.plot_index) = crate::settlement::stamp("village.ron", &b.map, &b.plans, &b.plots)?;
    let letters = ".,: skowt~hObLWYqc+vexX#1234HCTi=KlNPSuMGRFBAQEIZD";
    if let Some(ch) = b
        .map
        .iter()
        .flat_map(|r| r.chars())
        .find(|c| !letters.contains(*c))
    {
        return Err(format!("data/village.ron: '{ch}' is not in the legend"));
    }
    for p in &b.people {
        let sorted = p.day.windows(2).all(|w| w[0].at < w[1].at);
        let last = p.day.last();
        if !sorted
            || last.is_none_or(|s| s.does != Doing::Sleep || s.to != p.bed || s.at >= DAY)
            || p.day
                .iter()
                .any(|s| s.pace == 0 || s.rows < 1 || s.along < 0)
        {
            return Err(format!("data/village.ron: the day of {} is wrong", p.id));
        }
    }
    Ok(b)
}

fn parse_words(source: &str) -> Result<Words, String> {
    ron::from_str(&crate::text::fill(source)).map_err(|e| {
        format!(
            "data/text/village.ron, line {}, column {}: {}",
            e.span.start.line, e.span.start.col, e.code
        )
    })
}

pub fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(|| {
        crate::country::load(
            "data/village.ron",
            include_str!("../../../data/village.ron"),
            parse,
        )
    })
}

pub fn words() -> &'static Words {
    static WORDS: OnceLock<Words> = OnceLock::new();
    WORDS.get_or_init(|| {
        crate::country::load(
            "data/text/village.ron",
            include_str!("../../../data/text/village.ron"),
            parse_words,
        )
    })
}

/// What meets somebody who comes down the road at this hour.
pub(crate) fn arrival(turn: u64) -> &'static str {
    let t = turn_of_day(turn);
    let hour = [LAMPS.start, LAMPS.end].iter().filter(|h| t >= **h).count();
    &words().arrive[hour]
}

// ---- the map ---------------------------------------------------------------

/// What the plan has at a tile of the ground.
pub fn letter(x: i32, y: i32) -> char {
    let b = book();
    let row = usize::try_from(y - b.at.1).ok().and_then(|y| b.map.get(y));
    let at = usize::try_from(x - b.at.0).ok();
    row.zip(at)
        .and_then(|(r, x)| r.as_bytes().get(x))
        .map_or(' ', |b| *b as char)
}

pub(crate) fn plot_at(pos: GridPos) -> Option<&'static Plot> {
    let b = book();
    let (x, y) = (pos.x - b.at.0, pos.y - b.at.1);
    let width = b.map[0].len() as i32;
    if !(0..width).contains(&x) || !(0..b.map.len() as i32).contains(&y) {
        return None;
    }
    b.plot_index[(y * width + x) as usize].map(|i| &placed()[i])
}

/// The houses where they stand on the ground of the hexagon.
pub fn placed() -> &'static [Plot] {
    static PLACED: OnceLock<Vec<Plot>> = OnceLock::new();
    PLACED.get_or_init(|| {
        let b = book();
        b.plots
            .iter()
            .map(|p| Plot {
                x: p.x + b.at.0,
                y: p.y + b.at.1,
                ..*p
            })
            .collect()
    })
}

pub(crate) fn plot_name(p: &Plot) -> &'static str {
    let b = book();
    let key = format!("{},{}", p.x - b.at.0, p.y - b.at.1);
    &words().plots[&key]
}

/// Whether the looter, or a beast, can stand on what a letter means.
fn open(ch: char) -> bool {
    ".,: skowt~bi".contains(ch)
}

fn crop(ch: char) -> bool {
    ":skowt".contains(ch)
}

fn at_map(at: (i32, i32)) -> GridPos {
    let b = book();
    GridPos::new(SURFACE, at.0 + b.at.0, at.1 + b.at.1)
}

fn hash(x: i32, y: i32) -> u32 {
    let n = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D) >> 9
}

/// Builds the village on the ground of its hexagon. A ground that has it
/// already is left as it is, so an old game's is built when it is next
/// walked on.
pub(crate) fn raise(world: &mut World) {
    let b = book();
    let anvil = b
        .map
        .iter()
        .enumerate()
        .find_map(|(y, r)| r.find('A').map(|x| at_map((x as i32, y as i32))))
        .expect("the village has an anvil");
    let stands = |world: &World, at: GridPos| {
        world.levels[SURFACE].cell(at.x, at.y).is_some_and(|c| {
            c.structures
                .iter()
                .any(|s| world.structure(*s).kind == StructureKind::BuildingPart)
        })
    };
    if stands(world, anvil) {
        return;
    }
    let mut moved: Vec<ItemId> = Vec::new();
    for (y, row) in b.map.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            let at = at_map((x as i32, y as i32));
            let roll = hash(at.x, at.y);
            let turf = Tile::Grass {
                variant: (roll % 21) as u8,
            };
            let tile = match ch {
                'h' => Growth::Hedge.tile(roll),
                'O' => Growth::Oak.tile(roll),
                ',' => Tile::Path,
                '~' => Tile::Water { deep: false },
                ch if crop(ch) => Cover::Plough.over((roll % 32) as u8),
                _ if plot_at(at).is_some() => Tile::Path,
                _ => turf,
            };
            world.levels[SURFACE].set_tile(at.x, at.y, tile);
            if let Some(cell) = world.levels[SURFACE].cell_mut(at.x, at.y) {
                let old = std::mem::take(&mut cell.structures);
                if !open(ch) {
                    moved.append(&mut cell.items);
                }
                for s in old {
                    world.structures[s.0 as usize].gone = true;
                }
            }
            if !open(ch) && ch != 'h' && ch != 'O' {
                world.spawn_structure(StructureKind::BuildingPart, at);
            }
        }
    }
    // The street runs on until it meets the road.
    let (left, middle) = (
        b.at.0 + b.map[0].len() as i32,
        b.at.1
            + b.map
                .iter()
                .position(|r| r.ends_with(','))
                .expect("a street to the road") as i32
            + 1,
    );
    let road = (left..left + 60)
        .find(|x| world.levels[SURFACE].tile(*x, middle) == Tile::Path)
        .unwrap_or(left);
    for x in left..road {
        for y in middle - 1..=middle + 1 {
            world.levels[SURFACE].set_tile(x, y, Tile::Path);
            if let Some(cell) = world.levels[SURFACE].cell_mut(x, y) {
                for s in std::mem::take(&mut cell.structures) {
                    world.structures[s.0 as usize].gone = true;
                }
            }
        }
    }
    // Whoever or whatever was where a wall is now stands on the green.
    let green = world.village_green();
    for id in moved {
        world.items[id.0 as usize].location = crate::ItemLocation::Ground(green);
        if let Some(cell) = world.levels[SURFACE].cell_mut(green.x, green.y) {
            cell.items.push(id);
        }
    }
    for actor in &mut world.actors {
        let p = actor.pos;
        if p.level == SURFACE && !open(letter(p.x, p.y)) {
            actor.pos = green;
        }
    }
}

// ---- everybody's day -------------------------------------------------------

struct Leg {
    from: u64,
    way: Vec<GridPos>,
    then: Stint,
    start: GridPos,
}

/// The way from one place to another by the lanes, through no house but
/// the first and the last.
fn way(from: GridPos, to: GridPos) -> Vec<GridPos> {
    let (first, last) = (plot_at(from), plot_at(to));
    let mut best: HashMap<GridPos, (u32, GridPos)> = HashMap::from([(from, (0, from))]);
    let key = |gone: u32, p: GridPos| std::cmp::Reverse((gone, p.x, p.y));
    let mut queue = BinaryHeap::from([key(0, from)]);
    while let Some(std::cmp::Reverse((gone, x, y))) = queue.pop() {
        let p = GridPos::new(SURFACE, x, y);
        if p == to {
            let mut way = vec![to];
            let mut step = to;
            while step != from {
                step = best[&step].1;
                way.push(step);
            }
            way.reverse();
            return way;
        }
        if gone > best[&p].0 {
            continue;
        }
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let q = p.offset(dx, dy);
            let plot = plot_at(q);
            let cost = match letter(q.x, q.y) {
                _ if q == to => 2,
                ',' => 2,
                '.' => 3,
                ch if crop(ch) => 6,
                _ => continue,
            };
            if plot.is_some() && plot != first && plot != last
                || !Plot::connects(p, q, plot_at(p), plot)
            {
                continue;
            }
            let gone = gone + cost;
            if best.get(&q).is_none_or(|(b, _)| gone < *b) {
                best.insert(q, (gone, p));
                queue.push(key(gone, q));
            }
        }
    }
    panic!("village.ron: no way from {from:?} to {to:?}");
}

impl Stint {
    /// Where the work has got to after so many turns of it, and whether
    /// they face right.
    fn place(&self, gone: u64) -> (GridPos, bool) {
        let to = at_map(self.to);
        let width = i64::from(self.along) + 1;
        let cells = width * i64::from(self.rows);
        if cells == 1 {
            return (to, !self.left);
        }
        let step = (gone / self.pace) as i64 % (2 * (cells - 1));
        let back = step >= cells - 1;
        let n = if back { 2 * (cells - 1) - step } else { step };
        let (row, col) = (n / width, n % width);
        let right = row % 2 == 0;
        let x = if right { col } else { width - 1 - col };
        (to.offset(x as i32, row as i32), right != back)
    }
}

fn days() -> &'static [Vec<Leg>] {
    static DAYS: OnceLock<Vec<Vec<Leg>>> = OnceLock::new();
    DAYS.get_or_init(|| {
        book()
            .people
            .iter()
            .map(|p| {
                let mut here = at_map(p.bed);
                let mut legs = Vec::new();
                for (n, s) in p.day.iter().enumerate() {
                    let to = at_map(s.to);
                    let way = way(here, to);
                    let there = s.at + way.len() as u64 - 1;
                    let until = p.day.get(n + 1).map_or(DAY, |next| next.at);
                    assert!(there < until, "village.ron: {} has no time for {s:?}", p.id);
                    legs.push(Leg {
                        from: s.at,
                        way,
                        then: s.clone(),
                        start: here,
                    });
                    here = s.place(until - there).0;
                }
                legs
            })
            .collect()
    })
}

/// Everybody of the village by the name of their picture.
pub fn ids() -> impl Iterator<Item = &'static str> {
    book().people.iter().map(|p| p.id.as_str())
}

/// Somebody of the village, as they are at one turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Villager {
    /// Their place in the list.
    pub n: usize,
    pub id: &'static str,
    pub who: Option<Who>,
    pub pos: GridPos,
    pub does: Doing,
    pub facing_right: bool,
}

fn scheduled(n: usize, turn: u64) -> Villager {
    let t = turn_of_day(turn);
    let person = &book().people[n];
    let at = |pos, does, facing_right| Villager {
        n,
        id: &person.id,
        who: person.who,
        pos,
        does,
        facing_right,
    };
    let Some(leg) = days()[n].iter().rev().find(|l| l.from <= t) else {
        return at(at_map(person.bed), Doing::Sleep, true);
    };
    let gone = (t - leg.from) as usize;
    let last = leg.way.len() - 1;
    if gone < last {
        let pos = leg.way[gone];
        // Keep the last way they faced through a stretch up or down.
        let right = leg.way[..=gone + 1]
            .windows(2)
            .rev()
            .find(|w| w[0].x != w[1].x)
            .map_or(leg.start.x <= leg.way[last].x, |w| w[1].x > w[0].x);
        return at(pos, Doing::Walk, right);
    }
    let (pos, right) = leg.then.place((gone - last) as u64);
    at(pos, leg.then.does, right)
}

/// A bird, or the dog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fowl {
    pub kind: FowlKind,
    pub pos: GridPos,
    pub facing_right: bool,
    /// Standing still, with its head down.
    pub idle: bool,
}

/// Each bird's round of its ground, out and back the same way.
fn rounds() -> &'static [Vec<GridPos>] {
    static ROUNDS: OnceLock<Vec<Vec<GridPos>>> = OnceLock::new();
    ROUNDS.get_or_init(|| {
        let mut rng = crate::rng::Rng::new(0xF0_71);
        let mut all = Vec::new();
        for flock in &book().fowl {
            let (x, y, w, h) = flock.ground;
            let free: Vec<GridPos> = (y..y + h)
                .flat_map(|b| (x..x + w).map(move |a| at_map((a, b))))
                .filter(|p| {
                    let ch = letter(p.x, p.y);
                    plot_at(*p).is_none()
                        && (".,".contains(ch) || ch == '~' && flock.kind == FowlKind::Goose)
                })
                .collect();
            for _ in 0..flock.many {
                let mut p = rng.choose(&free);
                let mut round = vec![p];
                while round.len() < 40 {
                    let near: Vec<GridPos> = free
                        .iter()
                        .copied()
                        .filter(|q| q.distance(p) == 1)
                        .collect();
                    if near.is_empty() || rng.percent(45) {
                        round.push(p);
                        continue;
                    }
                    p = rng.choose(&near);
                    round.push(p);
                }
                let back: Vec<GridPos> = round.iter().rev().skip(1).copied().collect();
                round.extend(back);
                all.push(round);
            }
        }
        all
    })
}

// ---- what is remembered ----------------------------------------------------

/// What the village and the looter have had to do with each other. It
/// goes with the looter.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Village {
    /// The day the prices were last talked over.
    day: Option<u32>,
    /// The evening of the last round they stood.
    round: Option<u32>,
    /// How many stories they have had for one.
    told: u8,
    /// Who has been spoken with, and on which turn first.
    met: BTreeMap<Who, u64>,
}

/// Something done with the village's smith or its alewife.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Service {
    Mend(ItemId),
    Spikes(ItemId),
    Order(Fare),
    Bed,
    Round,
}

impl Service {
    pub(crate) fn trader(self) -> Trader {
        match self {
            Self::Mend(_) | Self::Spikes(_) => Trader::Farrier,
            _ => Trader::Alewife,
        }
    }
}

impl Trader {
    /// Whether they live in the village and not in the camp.
    pub fn of_village(self) -> bool {
        matches!(self, Self::Farrier | Self::Alewife)
    }

    /// What they ask of the price of a thing, in the hundred.
    pub(crate) fn list(self) -> u32 {
        match self {
            Self::Farrier => book().prices.list.farrier,
            Self::Alewife => book().prices.list.alewife,
            _ => 100,
        }
    }
}

impl Who {
    pub fn of_village(self) -> bool {
        matches!(
            self,
            Self::Farrier
                | Self::Alewife
                | Self::Hob
                | Self::Jenet
                | Self::Corm
                | Self::Sele
                | Self::Tam
                | Self::Nan
        )
    }
}

impl World {
    // ---- the place ---------------------------------------------------------

    /// Whether a place is on the ground of the village's hexagon.
    pub(crate) fn on_village_ground(&self, at: GridPos) -> bool {
        at.level == SURFACE && self.in_the_wild() == Some(map().village())
    }

    /// Whether a place is in the village or its fields.
    pub fn village_tile(&self, at: GridPos) -> Option<char> {
        if !self.on_village_ground(at) {
            return None;
        }
        Some(letter(at.x, at.y)).filter(|c| *c != ' ')
    }

    /// Whether the looter is in the village or its fields.
    pub fn in_village(&self) -> bool {
        self.village_tile(self.player().pos).is_some() && self.abroad().is_none()
    }

    /// Whether the looter walks on the hexagon of the village.
    pub fn village_ground(&self) -> bool {
        self.on_village_ground(self.player().pos)
    }

    /// Whether they are where people live and trade.
    pub fn among_people(&self) -> bool {
        self.at_camp() || self.in_village()
    }

    /// Whether a place in the village hides what is behind it: a hayrick
    /// does, and a house with its roof on. A bench or a rail does not.
    pub(crate) fn village_hides(&self, at: GridPos) -> Option<bool> {
        let ch = self.village_tile(at)?;
        Some(ch == 'Y' || self.covered(at))
    }

    fn village_green(&self) -> GridPos {
        let middle = GridPos::new(SURFACE, crate::ground::WIDTH / 2, crate::ground::HEIGHT / 2);
        (0..12)
            .flat_map(|r: i32| (-r..=r).flat_map(move |d| [(d, -r), (d, r), (-r, d), (r, d)]))
            .map(|(dx, dy)| middle.offset(dx, dy))
            .find(|p| open(letter(p.x, p.y)))
            .expect("the green is open")
    }

    /// A place to stand inside the Hallams' croft.
    pub(crate) fn village_croft(&self) -> Option<GridPos> {
        let p = placed().iter().find(|p| p.site == Site::Croft)?;
        let (x, y) = p.outside();
        (2..p.size().1)
            .map(|up| GridPos::new(SURFACE, x, y - up))
            .find(|at| self.is_passable(*at) && self.actor_at(*at).is_none())
    }

    /// The name of the ground the looter stands on.
    pub fn village_place(&self) -> Option<String> {
        let here = self.player().pos;
        let ch = self.village_tile(here)?;
        let w = words();
        Some(match self.camp_plot(here) {
            Some(plot) => plot_name(plot).to_string(),
            None if crop(ch) || self.in_a_field(here) => w.fields.clone(),
            None => w.green.clone(),
        })
    }

    fn in_a_field(&self, p: GridPos) -> bool {
        Dir8::ALL.iter().any(|d| {
            let (dx, dy) = d.delta();
            crop(letter(p.x + dx, p.y + dy))
        })
    }

    /// The houses by name, each with its middle, for the map.
    pub fn village_labels(&self) -> Vec<((f32, f32), String)> {
        placed()
            .iter()
            .map(|p| {
                let (w, h) = p.size();
                (
                    (p.x as f32 + w as f32 / 2.0, p.y as f32 + h as f32 / 2.0),
                    plot_name(p).to_string(),
                )
            })
            .collect()
    }

    /// What is to be seen on a tile of the village.
    pub(crate) fn village_fitting(&self, at: GridPos) -> Option<String> {
        let ch = self.village_tile(at)?;
        if self.covered(at) {
            return self.camp_plot(at).map(|p| plot_name(p).to_string());
        }
        if let Some(v) = self.villagers().into_iter().find(|v| v.pos == at) {
            return Some(self.villager_description(v));
        }
        // The far half of a cart is still the cart.
        let ch = if ch == '+' {
            letter(at.x - 1, at.y)
        } else {
            ch
        };
        words().fittings.get(&ch).cloned()
    }

    pub(crate) fn at_village_well(&self) -> bool {
        let here = self.player().pos;
        self.in_village()
            && Dir8::ALL.iter().any(|d| {
                let (dx, dy) = d.delta();
                letter(here.x + dx, here.y + dy) == 'W'
            })
    }

    /// Whether the lamps of the village are lit at this hour.
    pub fn village_lamps_lit(&self) -> bool {
        LAMPS.contains(&turn_of_day(self.turn()))
    }

    /// The lamps, the hearths and the forge that are burning now.
    pub(crate) fn village_lights(&self) -> Vec<(GridPos, i32, LightKind)> {
        if !self.village_ground() {
            return Vec::new();
        }
        let lamps = self.village_lamps_lit();
        let mut out = Vec::new();
        for (y, row) in book().map.iter().enumerate() {
            for (x, ch) in row.bytes().enumerate() {
                let at = at_map((x as i32, y as i32));
                let light = match ch {
                    b'L' if lamps => (4, LightKind::Lamp),
                    b'l' if lamps && !self.covered(at) => (4, LightKind::Lamp),
                    // A hearth is banked for the night and does not go out.
                    b'H' if !self.covered(at) => (if lamps { 5 } else { 2 }, LightKind::Flame),
                    b'F' if !self.covered(at) => (3, LightKind::Flame),
                    _ => continue,
                };
                out.push((at, light.0, light.1));
            }
        }
        if lamps {
            // What falls out of the alehouse door.
            for p in placed().iter().filter(|p| p.site == Site::Tavern) {
                let (x, y) = p.outside();
                out.push((GridPos::new(SURFACE, x, y), 2, LightKind::Lamp));
            }
        }
        out
    }

    // ---- its people --------------------------------------------------------

    /// Everybody of the village where they are now, those under a shut
    /// roof with them. Who would stand on the looter stands beside.
    pub fn villagers(&self) -> Vec<Villager> {
        if !self.village_ground() {
            return Vec::new();
        }
        let mut taken: BTreeSet<(i32, i32)> = self
            .actors()
            .filter(|(_, a)| a.alive && a.pos.level == SURFACE)
            .map(|(_, a)| (a.pos.x, a.pos.y))
            .collect();
        let mut all = Vec::new();
        for n in 0..book().people.len() {
            let mut v = scheduled(n, self.turn());
            if self.villager_away(v.who) {
                continue;
            }
            if v.does != Doing::Sleep && taken.contains(&(v.pos.x, v.pos.y)) {
                let plot = plot_at(v.pos);
                let beside = Dir8::ALL
                    .into_iter()
                    .map(|d| d.delta())
                    .map(|(dx, dy)| v.pos.offset(dx, dy))
                    .find(|p| {
                        let ch = letter(p.x, p.y);
                        (".,b".contains(ch) || ch == 'i' || crop(ch))
                            && plot_at(*p) == plot
                            && !taken.contains(&(p.x, p.y))
                    });
                let Some(beside) = beside else {
                    continue;
                };
                v.pos = beside;
            }
            taken.insert((v.pos.x, v.pos.y));
            all.push(v);
        }
        all
    }

    /// The geese, the hens and the dog that are about.
    pub fn village_fowl(&self) -> Vec<Fowl> {
        if !self.village_ground() {
            return Vec::new();
        }
        let t = turn_of_day(self.turn());
        let kinds = book()
            .fowl
            .iter()
            .flat_map(|f| std::iter::repeat_n(f, f.many));
        rounds()
            .iter()
            .zip(kinds)
            .enumerate()
            .filter(|(_, (_, f))| (f.out.0..f.out.1).contains(&t))
            .map(|(n, (round, f))| {
                let pace = if f.kind == FowlKind::Dog { 5 } else { 3 };
                let step =
                    |k: u64| round[((t / pace + k + 7 * n as u64) % round.len() as u64) as usize];
                let (pos, next) = (step(0), step(1));
                let turned = (1..round.len() as u64)
                    .map(|k| step(round.len() as u64 - k))
                    .find(|p| p.x != pos.x);
                Fowl {
                    kind: f.kind,
                    pos,
                    facing_right: if next.x == pos.x {
                        turned.is_none_or(|p| p.x < pos.x)
                    } else {
                        next.x > pos.x
                    },
                    idle: next == pos,
                }
            })
            .filter(|f| f.pos != self.player().pos && self.actor_at(f.pos).is_none())
            .collect()
    }

    pub(crate) fn villager(&self, who: Who) -> Option<Villager> {
        self.villagers().into_iter().find(|v| v.who == Some(who))
    }

    /// Whether somebody is near enough to be spoken with, and awake.
    fn hails(&self, v: &Villager) -> bool {
        v.does != Doing::Sleep
            && (self.beside(v.pos)
                || v.does == Doing::Serve && self.at_the_bar() && !self.covered(v.pos))
    }

    /// Whether the looter leans on the bar.
    fn at_the_bar(&self) -> bool {
        let here = self.player().pos;
        self.village_ground()
            && Dir8::ALL.iter().any(|d| {
                let (dx, dy) = d.delta();
                let p = here.offset(dx, dy);
                letter(p.x, p.y) == '=' && self.camp_edge(here, p)
            })
    }

    /// Who is served over a piece of the bar, while she is behind it.
    pub(crate) fn village_bar(&self, at: GridPos) -> Option<Trader> {
        (letter(at.x, at.y) == '='
            && self
                .villager(Who::Alewife)
                .is_some_and(|v| v.does == Doing::Serve))
        .then_some(Trader::Alewife)
    }

    /// The villager on a tile, if they can be spoken with from here.
    pub fn villager_at(&self, at: GridPos) -> Option<Villager> {
        self.villagers()
            .into_iter()
            .find(|v| v.pos == at && self.hails(v))
    }

    /// Whether one of the two who trade is at work and in reach.
    pub(crate) fn village_trader(&self, trader: Trader) -> bool {
        let (who, does) = match trader {
            Trader::Farrier => (Who::Farrier, Doing::Smith),
            Trader::Alewife => (Who::Alewife, Doing::Serve),
            _ => return false,
        };
        self.villager(who)
            .is_some_and(|v| v.does == does && self.hails(&v))
    }

    pub(crate) fn within_village(&self, who: Who) -> bool {
        self.villager(who).is_some_and(|v| self.hails(&v)) || who == Who::Corm && self.boy_near()
    }

    /// What a villager is called.
    pub fn villager_name(&self, v: Villager) -> &'static str {
        match v.who.and_then(Who::trader) {
            Some(t) => &t.person().name,
            None => &words().people[v.id].name,
        }
    }

    /// What is seen of somebody: who it is, and what they are at.
    pub fn villager_description(&self, v: Villager) -> String {
        let w = words();
        format!("{} {}", w.people[v.id].examine, w.doing[&v.does])
    }

    pub(crate) fn village_speaker(&self, who: Who) -> (String, String, Portrait) {
        if let Some(t) = who.trader() {
            let p = t.person();
            return (p.name.clone(), p.place.clone(), Portrait::Trader(t));
        }
        let person = book().people.iter().find(|p| p.who == Some(who));
        let t = &words().people[&person.expect("one of the village").id];
        (t.name.clone(), t.place.clone(), Portrait::Villager(who))
    }

    /// The first line of one of the village, by how well they know the
    /// looter and the time of day.
    fn village_line(&self, v: &Villager) -> &'static str {
        let t = &words().people[v.id];
        let met = v.who.and_then(|w| self.village.met.get(&w).copied());
        let new = v.who.is_some() && met.is_none_or(|m| m == self.turn());
        let turn = self.day() as usize + v.n;
        if let Some(line) = self.village_mind(v.id, v.who, !new, turn) {
            return line;
        }
        if new {
            let housed = plot_at(v.pos).is_some() && !t.within.is_empty();
            return if housed { &t.within } else { &t.first };
        }
        let lines = if matches!(v.does, Doing::Drink) && !t.evening.is_empty() {
            &t.evening
        } else {
            &t.day
        };
        &lines[turn % lines.len()]
    }

    /// The first page of a talk with one of the village.
    pub(crate) fn village_page(&self, who: Who) -> Option<Dialogue> {
        let line = match self.villager(who).filter(|v| self.hails(v)) {
            Some(v) => self.village_line(&v),
            // Not in the village at all, but where he went to dig.
            None if who == Who::Corm && self.boy_near() => {
                self.village_mind("corm", Some(who), true, 0)?
            }
            None => return None,
        };
        let (name, place, portrait) = self.village_speaker(who);
        let mut replies = self.talk_roots(who);
        replies.push(self.parting(who));
        Some(Dialogue {
            name,
            place,
            portrait,
            line: line.into(),
            replies,
            detail: self.talk_refusals(who, None),
        })
    }

    /// The looter speaks to whoever of the village is on a tile.
    pub(crate) fn talk_to_villager(&mut self, at: GridPos, events: &mut Vec<Event>) -> bool {
        let Some(v) = self.villager_at(at) else {
            return false;
        };
        let turn = self.turn();
        if let Some(who) = v.who {
            if *self.village.met.entry(who).or_insert(turn) < turn || who.trader().is_some() {
                self.village_told(who);
            }
            match who.trader().filter(|t| self.village_trader(*t)) {
                Some(trader) => {
                    self.talk(trader, events);
                }
                None => events.push(Event::Dialogue(Topic::Below(who))),
            }
        } else {
            let line = self.village_line(&v);
            events.push(Event::Message(format!(
                "{}: \"{line}\"",
                words().people[v.id].name
            )));
        }
        true
    }

    /// A new day's prices: what was talked down yesterday is forgotten.
    pub(crate) fn village_morning(&mut self) {
        let today = self.day();
        if self.village.day.replace(today) == Some(today) {
            return;
        }
        self.camp.haggled.retain(|(t, _)| !t.of_village());
        let stock = &crate::data::data().camp.stock;
        self.camp
            .bought
            .retain(|(row, _)| !stock[*row as usize].trader.of_village());
        self.kept.0.retain(|(t, _, _)| !t.of_village());
    }

    // ---- what is dealt in --------------------------------------------------

    /// What the farrier gives for a thing: iron, by the weight of it and
    /// whatever its state.
    pub(crate) fn iron_bid(&self, id: ItemId) -> Option<(u32, String)> {
        let item = self.item(id);
        let q = item.quality?;
        let share = book().prices.iron;
        (q.material == Material::Iron && item.kind.category() != crate::ItemCategory::Loot).then(
            || {
                (
                    crate::camp::whole(self.true_value(id) * share / 100),
                    words().iron_bid.replace("{percent}", &share.to_string()),
                )
            },
        )
    }

    /// Whether a thing is of a metal the farrier will not have in the
    /// forge.
    pub(crate) fn not_iron(&self, id: ItemId) -> bool {
        self.item(id)
            .quality
            .is_some_and(|q| q.material != Material::Iron)
    }

    /// What the farrier asks for a step of wear off iron. He brings it back
    /// to sound and no further.
    fn mend_price(&self, id: ItemId) -> Option<u32> {
        let item = self.item(id);
        let q = item.quality?;
        (q.material == Material::Iron && q.condition < Condition::Average).then(|| {
            let price = crate::camp::whole(item.kind.def().price * 10 * book().prices.mend / 100);
            self.village_charge(price * self.mending_percent() / 100)
        })
    }

    /// What the village charges this looter of a price.
    pub(crate) fn village_charge(&self, price: u32) -> u32 {
        (price * self.village_percent() + 50) / 100
    }

    fn village_fare(&self, fare: Fare) -> u32 {
        if fare == Fare::HotMeal && self.fed_for_nothing() {
            return 0;
        }
        self.village_charge(book().prices.fare[&fare])
    }

    /// Who sits in the alehouse now.
    fn tavern_company(&self) -> Vec<Villager> {
        self.villagers()
            .into_iter()
            .filter(|v| {
                v.does == Doing::Drink && plot_at(v.pos).is_some_and(|p| p.site == Site::Tavern)
            })
            .collect()
    }

    pub(crate) fn village_offers(&self, trader: Trader) -> Vec<Offer> {
        let (w, prices, funds) = (words(), &book().prices, self.funds());
        let shut = self.village_regard() == Regard::Shunned;
        let extra = crate::jobs::text();
        let offer =
            |label: String, price: u32, service: Service, note: String, bar: Option<String>| {
                let bar = bar.or_else(|| (price > funds).then(|| cannot_pay().to_string()));
                Offer {
                    label,
                    price: (price > 0).then_some(price),
                    deal: Deal::Village(service),
                    live: bar.is_none(),
                    note: bar.unwrap_or(note),
                }
            };
        let mut out = Vec::new();
        if trader == Trader::Farrier {
            for id in self.carried_items() {
                let name = self.item(id).display_name();
                if let Some(price) = self.mend_price(id) {
                    let label = w.mend.replace("{item}", &name);
                    out.push(offer(label, price, Service::Mend(id), String::new(), None));
                }
                if self.fit_for_spikes(id) {
                    let label = w.spikes.replace("{item}", &name);
                    let service = Service::Spikes(id);
                    let price = self.village_charge(prices.spikes);
                    out.push(offer(label, price, service, String::new(), None));
                }
            }
            out.extend(self.stable_offers(trader));
            return out;
        }
        for (fare, words) in &w.fare {
            let bar = self.vessel(*fare).err().map(str::to_string);
            let dread = crate::data::data().camp.fare[*fare as usize].dread;
            let note = words
                .note
                .replace("{meal}", &self.meal_note(*fare, dread))
                .replace(
                    "{drinks}",
                    &crate::provisions::rules().skin_drinks.to_string(),
                );
            let price = self.village_fare(*fare);
            out.push(offer(
                words.label.clone(),
                price,
                Service::Order(*fare),
                note,
                bar,
            ));
        }
        out.push(offer(
            w.bed.label.clone(),
            self.village_charge(prices.bed),
            Service::Bed,
            w.bed.note.clone(),
            shut.then(|| extra.no_bed.clone()),
        ));
        let bar = if shut {
            Some(extra.no_round.clone())
        } else if self.village.round == Some(self.day()) {
            Some(w.round_done.clone())
        } else {
            (self.tavern_company().len() < 2).then(|| w.round_alone.clone())
        };
        out.push(offer(
            w.round.label.clone(),
            self.village_charge(prices.round),
            Service::Round,
            w.round.note.clone(),
            bar,
        ));
        out
    }

    /// Carries out what [`World::village_offers`] has just found live.
    pub(crate) fn village_deal(&mut self, service: Service, events: &mut Vec<Event>) {
        let (w, prices) = (words(), &book().prices);
        let say = |events: &mut Vec<Event>, line: String| events.push(Event::Message(line));
        match service {
            Service::Mend(id) => {
                let price = self.mend_price(id).unwrap_or(0);
                self.pay(price, events);
                if let Some(q) = &mut self.items[id.0 as usize].quality {
                    q.condition = Condition::ALL[q.condition as usize + 1];
                }
                let what = self.item(id).display_name();
                say(events, w.mended.replace("{item}", &what));
            }
            Service::Spikes(id) => {
                self.pay(self.village_charge(prices.spikes), events);
                let what = self.item(id).display_name();
                self.destroy_item(id);
                self.hand(Find::plain(ItemKind::Spikes), events);
                say(events, w.spiked.replace("{item}", &what));
            }
            Service::Order(fare) => {
                let price = self.village_fare(fare);
                self.serve_at(fare, price, &w.fare[&fare].served, events);
                return;
            }
            Service::Bed => {
                self.pay(self.village_charge(prices.bed), events);
                self.enjoy_lodging(Lodging::Bed);
                self.sleep(1, events);
                let row = &crate::data::data().camp.lodging[Lodging::Bed as usize];
                let watched = self.whisperer().is_some();
                let p = self.player_mut();
                let pool = p.stamina_max();
                p.stamina = (p.stamina + pool * row.stamina as i32 / 100).min(pool);
                if !watched {
                    p.dread = (p.dread - row.dread).max(0);
                }
                self.breakfast();
                say(events, w.bed.served.clone());
            }
            Service::Round => {
                self.pay(self.village_charge(prices.round), events);
                self.village.round = Some(self.day());
                say(events, w.round.served.clone());
                for v in self.tavern_company() {
                    if let Some(who) = v.who {
                        self.warm(who, 1, events);
                    }
                }
                self.tale_for_a_round(events);
            }
        }
        events.push(Event::Paid);
    }

    /// One of them knows the moor better than the camp does.
    fn tale_for_a_round(&mut self, events: &mut Vec<Event>) {
        let w = words();
        // One evening of a tomb and the next of a cairn, while there are both.
        let cairn = self.unheard_cairn();
        if cairn.is_none() || self.day().is_multiple_of(2) {
            if let Some(place) = self.hear_of_place() {
                events.push(Event::Message(w.tomb.replace("{place}", place)));
                return;
            }
        }
        if let Some((h, n)) = cairn {
            self.wild.roam.cairns.insert(h);
            let (m, here) = (map(), map().village());
            let ((q, r), (a, b)) = (m.place(h), m.place(here));
            let heap = &w.heaps;
            events.push(Event::Message(
                w.cairn
                    .replace(
                        "{way}",
                        crate::camp::compass(q - a, 2 * (r - b) + (q & 1) - (a & 1)),
                    )
                    .replace("{heap}", &heap[(n as usize - 1).min(heap.len() - 1)])
                    .replace(
                        "{far}",
                        &crate::road::duration(m.route(here, h).map_or(0, |(_, t)| t)),
                    ),
            ));
            return;
        }
        let n = self.village.told as usize;
        self.village.told = self.village.told.wrapping_add(1);
        events.push(Event::Message(w.tales[n % w.tales.len()].clone()));
    }

    /// The nearest lone cairn that the looter does not know of.
    pub(crate) fn unheard_cairn(&self) -> Option<(Hex, u8)> {
        let seed = self.region().map(|r| r.seed)?;
        let m = map();
        crate::wild::lone_cairns(seed)
            .into_iter()
            .filter(|(h, _)| !self.wild.roam.cairns.contains(h))
            .min_by_key(|(h, _)| (m.route(m.village(), *h).map(|(_, t)| t), *h))
    }

    // ---- Tam's door weight -------------------------------------------------

    pub(crate) fn village_price(&self, does: Does) -> Option<u32> {
        let (little, fair) = book().prices.weight;
        match does {
            Does::WeightCheap => Some(little),
            Does::WeightFair => Some(fair),
            _ => None,
        }
    }

    pub(crate) fn village_deed(&mut self, does: Does, events: &mut Vec<Event>) {
        let price = self.village_price(does).unwrap_or(0);
        self.pay(price, events);
        let mut find = Find::plain(ItemKind::Figurine);
        find.make = Some(crate::entity::Make::Silver);
        self.hand(find, events);
        events.push(Event::Message(words().weight_gone.clone()));
        events.push(Event::Paid);
    }

    // ---- for the test scripts ----------------------------------------------

    /// "noon", "dusk", "night" or "dawn" waits for that hour; a name
    /// stands the looter beside somebody, "bar" at the bar and "door" on
    /// the alehouse step.
    #[doc(hidden)]
    pub fn qa_village(&mut self, what: &str) {
        if !self.village_ground() {
            return;
        }
        let hour = match what {
            "dawn" => Some(600),
            "noon" => Some(2100),
            "dusk" => Some(DAY_TURNS - DUSK_TURNS / 2),
            "evening" => Some(4300),
            "night" => Some(6400),
            _ => None,
        };
        if let Some(hour) = hour {
            let wait = (hour + DAY - turn_of_day(self.turn())) % DAY;
            self.skip(wait, &mut Vec::new());
        }
        let b = book();
        let near = match what {
            "bar" => b
                .map
                .iter()
                .enumerate()
                .find_map(|(y, r)| r.find('=').map(|x| at_map((x as i32 + 3, y as i32 + 1)))),
            "door" => placed()
                .iter()
                .find(|p| p.site == Site::Tavern)
                .map(|p| GridPos::new(SURFACE, p.outside().0, p.outside().1 + 3)),
            "green" => Some(self.village_green()),
            "street" => Some(at_map((57, 30))),
            id => self
                .villagers()
                .into_iter()
                .find(|v| v.id == id)
                .and_then(|v| {
                    Dir8::ALL.iter().rev().find_map(|d| {
                        let (dx, dy) = d.delta();
                        let p = v.pos.offset(dx, dy);
                        (self.is_passable(p) && self.camp_edge(p, v.pos)).then_some(p)
                    })
                }),
        };
        if let Some(at) = near {
            self.player_mut().pos = at;
        }
        self.refresh_sight();
    }

    /// The village for the test scripts.
    pub fn village_line_qa(&self) -> String {
        let here = self.player().pos;
        format!(
            "in {} at {},{} plot {} turn {} purse {} people {} fowl {}",
            self.in_village(),
            here.x - book().at.0,
            here.y - book().at.1,
            self.camp_plot(here).map_or("none", plot_name),
            turn_of_day(self.turn()),
            silver(self.purse()),
            self.villagers()
                .iter()
                .map(|v| format!(
                    "{}:{:?}@{},{}",
                    v.id,
                    v.does,
                    v.pos.x - book().at.0,
                    v.pos.y - book().at.1
                ))
                .collect::<Vec<_>>()
                .join(" "),
            self.village_fowl().len(),
        )
    }
}

pub(crate) fn cannot_pay() -> &'static str {
    "You cannot pay for it."
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::entity::{Make, Quality};
    use crate::region::MemoryShelf;
    use crate::talk::Key;
    use crate::{Interaction, InteractionTarget};

    /// A looter come down from the map into the village.
    fn arrived(seed: u64) -> (World, MemoryShelf, Vec<Event>) {
        let b = Background::Thief;
        let mut w = World::new_region_game(seed, "Ansa", b.character(), Some(b), &mut |_| {});
        w.no_wandering = true;
        w.player_mut().pos = w.camp.gate.unwrap();
        let mut silver = Find::plain(ItemKind::Coins);
        (silver.make, silver.count) = (Some(Make::Silver), 60);
        w.hand(silver, &mut Vec::new());
        w.country.at = Some(map().village());
        w.set_on_trail(true);
        let mut shelf = MemoryShelf::default();
        let events = crate::wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        (w, shelf, events)
    }

    fn at_hour(w: &mut World, hour: u64) {
        let wait = (hour + DAY - turn_of_day(w.turn())) % DAY;
        w.skip(wait, &mut Vec::new());
        w.refresh_sight();
    }

    fn iron(w: &mut World, kind: ItemKind, material: Material, condition: Condition) -> ItemId {
        let mut find = Find::plain(kind);
        find.quality = Some(Quality {
            material,
            condition,
        });
        w.hand(find, &mut Vec::new()).unwrap()
    }

    fn said(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn the_village_stands_on_its_hexagon_and_can_be_walked_through() {
        let (mut w, _, events) = arrived(7);
        assert!(said(&events).starts_with("You put the map away."));
        assert!(w.in_village() && w.among_people() && !w.at_camp());
        assert_eq!(placed().len(), 9);
        for p in placed() {
            assert!(!plot_name(p).is_empty());
        }
        // Every door is reached on foot from the green.
        let mut seen = BTreeSet::from([(w.player().pos.x, w.player().pos.y)]);
        let mut next = vec![w.player().pos];
        while let Some(p) = next.pop() {
            for d in Dir8::ALL {
                let (dx, dy) = d.delta();
                let q = p.offset(dx, dy);
                if w.village_tile(q).is_some()
                    && w.is_passable(q)
                    && w.camp_edge(p, q)
                    && seen.insert((q.x, q.y))
                {
                    next.push(q);
                }
            }
        }
        for p in placed() {
            let (x, y) = p.outside();
            assert!(seen.contains(&(x, y)), "{}", plot_name(p));
            assert!(seen.contains(&(x, y - 1)), "inside {}", plot_name(p));
        }
        // Down the street to the road, and nothing is dug on the green.
        let (x, y) = (book().at.0 + book().map[0].len() as i32, book().at.1 + 32);
        assert_eq!(w.levels[SURFACE].tile(x, y), Tile::Path);
        let spade = w.hand(Find::plain(ItemKind::Shovel), &mut Vec::new());
        assert!(spade.is_some());
        let stood = w.clone();
        raise(&mut w);
        assert_eq!(w, stood, "it is built once");
    }

    #[test]
    fn no_wild_animal_comes_in_among_the_houses() {
        let (mut w, _, _) = arrived(7);
        let wild = |w: &World| -> Vec<(crate::ActorKind, GridPos)> {
            w.actors()
                .filter(|(_, a)| a.alive && a.kind.way().is_some())
                .map(|(_, a)| (a.kind, a.pos))
                .collect()
        };
        assert!(wild(&w).iter().all(|(_, p)| w.village_tile(*p).is_none()));
        // At the west end of the street, with some of them just outside.
        let street = at_map((4, 32));
        w.player_mut().pos = street;
        for (n, kind) in [
            crate::ActorKind::Boar,
            crate::ActorKind::Deer,
            crate::ActorKind::Rabbit,
            crate::ActorKind::Fox,
        ]
        .into_iter()
        .enumerate()
        {
            let at = at_map((-1, 30 + n as i32));
            assert!(w.village_tile(at).is_none());
            w.spawn_actor(kind, at).unwrap();
        }
        w.refresh_sight();
        for _ in 0..60 {
            w.perform(Action::Wait);
            for (kind, p) in wild(&w) {
                assert!(w.village_tile(p).is_none(), "{kind:?} at {p:?}");
            }
        }
        assert_eq!(w.player().pos, street);
        assert!(w.player().hits_taken == 0);
    }

    #[test]
    fn everybody_has_somewhere_to_be_at_every_turn_of_the_day() {
        let (w, _, _) = arrived(7);
        for (n, person) in book().people.iter().enumerate() {
            let mut before = scheduled(n, DAY - 1);
            assert_eq!(before.does, Doing::Sleep, "{}", person.id);
            let mut work = 0;
            for t in 0..DAY {
                let v = scheduled(n, t);
                assert!(v.pos.distance(before.pos) <= 1, "{} at {t}", person.id);
                assert!(
                    v.pos == before.pos
                        || Plot::connects(before.pos, v.pos, plot_at(before.pos), plot_at(v.pos)),
                    "{} goes through a wall at {t}",
                    person.id
                );
                let ch = letter(v.pos.x, v.pos.y);
                let lies = "1234".contains(ch) && v.pos == at_map(person.bed);
                assert!(
                    lies || w.is_passable(v.pos),
                    "{} stands on '{ch}' at {t}",
                    person.id
                );
                work += u64::from(crop(ch));
                before = v;
            }
            // The six who farm are out in the rows for most of the light.
            if !["farrier", "alewife", "hob"].contains(&person.id.as_str()) {
                assert!(work > 1500, "{} works {work} turns", person.id);
            }
        }
    }

    #[test]
    fn nobody_stands_on_the_looter_or_on_another() {
        let (mut w, _, _) = arrived(7);
        for hour in (0..DAY).step_by(97) {
            at_hour(&mut w, hour);
            let all = w.villagers();
            assert_eq!(all.len(), book().people.len(), "at {hour}");
            for v in all.iter().filter(|v| v.does != Doing::Sleep) {
                w.player_mut().pos = v.pos;
                let now = w.villagers();
                assert!(now.iter().all(|o| o.pos != v.pos), "{} at {hour}", v.id);
            }
            let spots: BTreeSet<(i32, i32)> = all.iter().map(|v| (v.pos.x, v.pos.y)).collect();
            assert_eq!(spots.len(), all.len(), "at {hour}");
            for f in w.village_fowl() {
                assert!(letter(f.pos.x, f.pos.y) == '~' || w.is_passable(f.pos));
            }
        }
    }

    #[test]
    fn the_smith_deals_by_day_and_drinks_by_night() {
        let (mut w, _, _) = arrived(7);
        w.qa_village("noon");
        w.qa_village("farrier");
        let v = w.villager(Who::Farrier).unwrap();
        assert_eq!(v.does, Doing::Smith);
        let talk = Action::Interact(InteractionTarget::Walker(v.pos), Interaction::Talk);
        let e = w.perform(talk);
        assert!(
            e.iter()
                .any(|e| matches!(e, Event::Dialogue(_) | Event::Trade(_))),
            "{e:?}"
        );
        w.camp.haggled.clear();
        // Iron goes by weight, whatever its state, and nothing else will do.
        let rust = iron(&mut w, ItemKind::Sword, Material::Iron, Condition::Rusted);
        let bronze = iron(
            &mut w,
            ItemKind::Sword,
            Material::Bronze,
            Condition::Average,
        );
        let (bid, _) = w.bid(Trader::Farrier, rust).unwrap();
        assert_eq!(bid, crate::camp::whole(w.true_value(rust) * 60 / 100));
        assert!(w.bid(Trader::Farrier, bronze).is_none());
        // He mends for less than the camp asks, and only as far as sound.
        let price = w.mend_price(rust).unwrap();
        assert!(price < w.repair_price(rust).unwrap());
        let before = w.purse();
        let e = w.perform(Action::Deal(Deal::Village(Service::Mend(rust))));
        assert!(e.contains(&Event::Paid), "{e:?}");
        assert_eq!(w.purse(), before - price);
        assert_eq!(w.item(rust).quality.unwrap().condition, Condition::ALL[1]);
        while let Some(q) = w
            .item(rust)
            .quality
            .filter(|q| q.condition < Condition::Average)
        {
            w.items[rust.0 as usize].quality = Some(Quality {
                condition: Condition::ALL[q.condition as usize + 1],
                ..q
            });
        }
        assert!(w.mend_price(rust).is_none());
        // In the evening the fire is banked.
        w.qa_village("evening");
        w.qa_village("farrier");
        assert_eq!(w.villager(Who::Farrier).unwrap().does, Doing::Drink);
        assert!(!w.village_trader(Trader::Farrier));
        assert!(w.within_talk(Who::Farrier));
        let e = w.perform(Action::Deal(Deal::Village(Service::Mend(rust))));
        assert!(!e.contains(&Event::Paid), "{e:?}");
    }

    #[test]
    fn nothing_is_bought_in_the_village_to_be_sold_for_more() {
        let (mut w, _, _) = arrived(7);
        let d = &crate::data::data().camp;
        for trader in [Trader::Farrier, Trader::Alewife] {
            w.camp.haggled.push((trader, -d.buying.most));
        }
        for (row, stock) in d.stock.iter().enumerate() {
            if !stock.trader.of_village() {
                continue;
            }
            let price = w.buy_price(row).unwrap();
            let id = w.hand(World::stock_find(stock), &mut Vec::new()).unwrap();
            let most = w.true_value(id) * (d.fence.most as u32).max(d.smith.pays) / 100;
            assert!(price >= most, "{:?}: {price} and {most}", stock.item);
            if let Some((bid, _)) = w.bid(Trader::Farrier, id) {
                assert!(price >= bid, "{:?}: {price} and {bid}", stock.item);
            }
            w.destroy_item(id);
        }
    }

    #[test]
    fn the_alehouse_feeds_beds_and_tells_of_a_cairn() {
        let (mut w, _, _) = arrived(7);
        w.qa_village("evening");
        w.qa_village("bar");
        assert!(w.village_trader(Trader::Alewife));
        assert!(w.tavern_company().len() >= 4);
        let order = |s| Action::Deal(Deal::Village(s));
        for fare in [Fare::HotMeal, Fare::Mug] {
            let before = w.purse();
            let e = w.perform(order(Service::Order(fare)));
            assert!(e.contains(&Event::Paid), "{fare:?}: {e:?}");
            assert_eq!(w.purse(), before - book().prices.fare[&fare]);
        }
        // A jug for the tables, once an evening.
        let places = |w: &World| {
            let told = w.wayside.rambles.tombs.len() + w.landmarks.lore.known.len();
            w.wild.roam.cairns.len() + told + w.delves.lore.known.len()
        };
        let known = places(&w);
        let liked = w.fondness(Who::Hob);
        let e = w.perform(order(Service::Round));
        assert!(e.contains(&Event::Paid), "{e:?}");
        assert!(said(&e).contains("You mark it on the map."), "{e:?}");
        assert!(!said(&e).contains('{'));
        assert_eq!(places(&w), known + 1);
        assert_eq!(w.fondness(Who::Hob), liked + 1);
        let e = w.perform(order(Service::Round));
        assert_eq!(said(&e), words().round_done);
        // Told of every cairn there is, they tell of the lone tombs and the
        // kept houses.
        let seed = w.region().unwrap().seed;
        w.wild
            .roam
            .cairns
            .extend(crate::wild::lone_cairns(seed).into_keys());
        while places(&w) < w.wild.roam.cairns.len() + crate::wayside::Tomb::ALL.len() + 2 + 12 {
            let mut events = Vec::new();
            w.tale_for_a_round(&mut events);
            assert!(said(&events).starts_with("They ask where you have dug"));
            assert!(!said(&events).contains('{'), "{events:?}");
        }
        // And after that they tell stories.
        let mut events = Vec::new();
        w.tale_for_a_round(&mut events);
        assert_eq!(said(&events), words().tales[0]);
        // The bed, until the morning.
        w.player_mut().stamina = 1;
        let e = w.perform(order(Service::Bed));
        assert!(e.contains(&Event::Paid), "{e:?}");
        assert!(turn_of_day(w.turn()) < 60, "{}", turn_of_day(w.turn()));
        assert_eq!(w.player().stamina, w.player().stamina_max());
        // She is not served to anybody at that hour, being out at the well.
        w.qa_village("night");
        assert!(!w.village_trader(Trader::Alewife));
    }

    #[test]
    fn each_of_them_can_be_talked_with_and_tam_sells_his_door_weight_once() {
        let (mut w, _, _) = arrived(7);
        w.qa_village("noon");
        for who in Who::ALL.into_iter().filter(|w| w.of_village()) {
            let id = book()
                .people
                .iter()
                .find(|p| p.who == Some(who))
                .map(|p| p.id.clone())
                .unwrap();
            w.qa_village(&id);
            let v = w.villager(who).unwrap();
            let e = w.perform(Action::Interact(
                InteractionTarget::Walker(v.pos),
                Interaction::Talk,
            ));
            assert!(!e.contains(&Event::Blocked), "{id}: {e:?}");
            if who.trader().is_none() {
                let page = w.village_page(who).unwrap();
                assert_eq!(page.line, words().people[&id].first, "{id}");
                assert!(page.replies.len() > 1, "{id}");
            }
        }
        w.qa_village("tam");
        assert!(w.within_talk(Who::Tam));
        let before = w.purse();
        let e = w.perform(Action::Say(Key::of("tam_cheap")));
        assert!(e.contains(&Event::Paid), "{e:?}");
        assert_eq!(before - w.purse(), 20);
        let got = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Figurine)
            .unwrap();
        assert_eq!(w.item(got).make, Some(Make::Silver));
        for again in ["tam_cheap", "tam_fair"] {
            let e = w.perform(Action::Say(Key::of(again)));
            assert!(e.contains(&Event::Blocked), "{e:?}");
        }
        // The next time they are known.
        w.skip(5, &mut Vec::new());
        let line = w.village_page(Who::Tam).unwrap().line;
        assert_ne!(line, words().people["tam"].first);
    }

    #[test]
    fn what_was_talked_down_lasts_until_the_next_dawn() {
        let (mut w, _, _) = arrived(7);
        w.qa_village("noon");
        w.village_morning();
        w.camp.haggled.push((Trader::Farrier, -10));
        w.camp.haggled.push((Trader::Smith, -10));
        w.village_morning();
        assert_eq!(w.haggle(Trader::Farrier), -10);
        w.skip(DAY, &mut Vec::new());
        w.village_morning();
        assert_eq!(w.haggle(Trader::Farrier), 0);
        assert_eq!(w.haggle(Trader::Smith), -10, "the camp keeps its own");
    }

    #[test]
    fn an_old_farmland_gets_its_village_when_it_is_next_walked_on() {
        let (w, mut shelf, _) = arrived(7);
        // The ground as it was before there was a village on it.
        let mut old = w.clone();
        let wide = book().map[0].len() as i32;
        for y in book().at.1..book().at.1 + book().map.len() as i32 {
            for x in book().at.0..book().at.0 + wide {
                old.levels[SURFACE].set_tile(x, y, Tile::Grass { variant: 0 });
                let cell = old.levels[SURFACE].cell_mut(x, y).unwrap();
                for s in std::mem::take(&mut cell.structures) {
                    old.structures[s.0 as usize].gone = true;
                }
            }
        }
        let anvil = (0..wide)
            .flat_map(|x| (0..book().map.len() as i32).map(move |y| at_map((x, y))))
            .find(|p| letter(p.x, p.y) == 'A')
            .unwrap();
        old.player_mut().pos = anvil;
        let mut events = crate::wild::to_map(&mut old, &mut shelf).unwrap();
        events.extend(crate::wild::enter(&mut old, &mut shelf, &mut |_| {}).unwrap());
        assert!(old.in_village() && !old.is_passable(anvil));
        assert_eq!(old.villagers().len(), book().people.len());
    }

    #[test]
    fn the_village_burns_its_lamps_in_the_evening_and_no_longer() {
        let (mut w, _, _) = arrived(7);
        let lamps = |w: &World| {
            w.village_lights()
                .iter()
                .filter(|l| l.2 == LightKind::Lamp)
                .count()
        };
        w.qa_village("noon");
        assert_eq!(lamps(&w), 0);
        w.qa_village("evening");
        assert!(lamps(&w) >= 3);
        w.qa_village("night");
        assert_eq!(lamps(&w), 0);
        // Under its open roof the alehouse is lit.
        w.qa_village("evening");
        let outside = lamps(&w);
        w.qa_village("bar");
        assert!(lamps(&w) > outside);
    }

    #[test]
    fn the_day_of_the_village_is_the_same_after_a_save() {
        let (mut w, _, _) = arrived(11);
        w.qa_village("evening");
        w.qa_village("bar");
        w.perform(Action::Deal(Deal::Village(Service::Order(Fare::HotMeal))));
        let bytes = postcard::to_allocvec(&w).unwrap();
        let mut back: World = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(back.village, w.village);
        assert_eq!(back.villagers(), w.villagers());
        let bed = Action::Deal(Deal::Village(Service::Bed));
        assert_eq!(back.perform(bed), w.perform(bed));
        assert_eq!(back, w);
    }
}
