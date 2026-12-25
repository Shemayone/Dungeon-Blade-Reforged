//! Two places in the open country that are worth the walk and are no
//! graves: the Counting Stones and the Toll Tower.
//!
//! Each stands on one hexagon, another in every game ([`landmarks`]). It
//! goes on the map when it comes in sight or when somebody tells of it
//! ([`World::hear_of_place`]), and is raised on the hexagon's ground when
//! somebody first walks there ([`raise`]).
//!
//! The stones can be counted once a day, and what the count comes to does
//! the looter good or ill. Twelve silver show which of the twelve is no
//! stone. Under it is a grave, and whoever digs it up has no more counts.
//!
//! The tower can be climbed by day to see the country, its hearth can be
//! looked over, and it is a roof of sorts for the night. It has other
//! guests: on half the nights somebody comes to the fire, and what
//! comes of that is settled as it is with anybody met in the field.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::check::Difficulty;
use crate::country::{load, map, Hex};
use crate::entity::{ItemKind, Make, StructureId, StructureKind};
use crate::faction::Standing;
use crate::field::{stage_rng, SURFACE};
use crate::geom::GridPos;
use crate::ground;
use crate::light::{turn_of_day, DAY_TURNS, NIGHT_TURNS};
use crate::loot::Find;
use crate::rules::Skill;

use crate::world::{Event, World};
use crate::wound::{Location, Severity};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Landmark {
    Stones,
    Tower,
}

impl Landmark {
    pub const ALL: [Landmark; 2] = [Self::Stones, Self::Tower];

    fn def(self) -> &'static PlaceDef {
        let found = data().places.iter().find(|p| p.place == self);
        found.expect("every place has its row")
    }

    pub fn words(self) -> &'static PlaceWords {
        &words().places[&self]
    }

    /// Tiles from side to side and from top to bottom.
    fn size(self) -> (i32, i32) {
        let d = data();
        match self {
            Self::Stones => (d.ring * 2 + 1, d.ring * 2 + 1),
            Self::Tower => (d.tower[0].len() as i32, d.tower.len() as i32),
        }
    }
}

/// The pieces the two are made of. Nothing walks through any of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Fixture {
    /// One of the twelve, from the north round by the east.
    Stone(u8),
    /// The one that is no stone, once the looter knows.
    Odd(u8),
    King,
    /// How high it still stands, 1 to 5.
    Wall(u8),
    Low,
    Stair,
    Hearth,
}

impl Fixture {
    fn words(self) -> &'static (String, String) {
        &words().fixtures[match self {
            Self::Stone(_) => "stone",
            Self::Odd(_) => "odd",
            Self::King => "king",
            Self::Wall(_) => "wall",
            Self::Low => "low",
            Self::Stair => "stair",
            Self::Hearth => "hearth",
        }]
    }

    pub fn name(self) -> &'static str {
        &self.words().0
    }

    pub fn examine(self) -> &'static str {
        &self.words().1
    }

    /// Walls over head height hide what is behind them.
    pub fn hides(self) -> bool {
        matches!(self, Self::Wall(high) if high >= 3)
    }
}

/// What can be done at them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LandmarkAct {
    Count,
    Lay,
    Climb,
    Look,
    Sleep,
}

impl LandmarkAct {
    pub fn label(self) -> &'static str {
        let t = words();
        match self {
            Self::Count => &t.count,
            Self::Lay => &t.lay,
            Self::Climb => &t.climb,
            Self::Look => &t.look,
            Self::Sleep => &t.sleep,
        }
    }
}

/// What the stones come to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Count {
    Eleven,
    Twelve,
    Thirteen,
    Fourteen,
    Fifteen,
}

/// Who comes to the tower's fire on a night.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Guests {
    Nobody,
    Crew,
    Scavenger,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaceDef {
    place: Landmark,
    ground: Vec<String>,
    far: (u64, u64),
    seen: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Grave {
    item: ItemKind,
    make: Make,
    silver: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct LandmarkData {
    places: Vec<PlaceDef>,
    ring: i32,
    count_turns: u32,
    counts: Vec<(Count, u32)>,
    uneasy: i32,
    calm: i32,
    coins: (u32, u32),
    coin_turns: u32,
    grave: Grave,
    tower: Vec<String>,
    climb_turns: u32,
    view: u32,
    look_turns: u32,
    toll: u32,
    guests: Vec<(Guests, u32)>,
    late: u64,
    fire_light: i32,
}

impl LandmarkData {
    fn parse(source: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(source).map_err(|e| {
            format!(
                "data/landmarks.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        let bad = |what: &str| Err(format!("data/landmarks.ron: {what}"));
        for place in Landmark::ALL {
            if d.places.iter().filter(|p| p.place == place).count() != 1 {
                return bad(&format!("{place:?} wants exactly one row"));
            }
        }
        let kinds: BTreeSet<&str> = map().ground.values().map(|g| g.key.as_str()).collect();
        let mut named = d.places.iter().flat_map(|p| &p.ground);
        if let Some(key) = named.find(|k| !kinds.contains(k.as_str())) {
            return bad(&format!("no ground is called {key}"));
        }
        if !(5..=12).contains(&d.ring) {
            return bad("the ring is from 5 to 12 tiles wide each way");
        }
        let plan: Vec<char> = d.tower.iter().flat_map(|r| r.chars()).collect();
        if d.tower.is_empty() || d.tower.iter().any(|r| r.len() != d.tower[0].len()) {
            return bad("the tower's rows are not of one length");
        }
        if let Some(c) = plan.iter().find(|c| !"12345rSh.".contains(**c)) {
            return bad(&format!("the tower has a {c} in it"));
        }
        if plan.iter().filter(|c| **c == 'h').count() != 1 || !plan.contains(&'S') {
            return bad("the tower wants one hearth and a stair");
        }
        let nothing = d.counts.iter().map(|c| c.1).sum::<u32>() == 0
            || d.guests.iter().map(|g| g.1).sum::<u32>() == 0;
        if nothing || d.coins.1 > d.coins.0 || d.late >= NIGHT_TURNS {
            return bad("counts, guests, coins or late is out of bounds");
        }
        Ok(d)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaceWords {
    pub name: String,
    pub kind: String,
    pub note: String,
    pub seen: String,
    pub told: String,
    pub down: String,
    pub within: String,
}

/// The words of `data/text/landmarks.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LandmarkText {
    pub places: BTreeMap<Landmark, PlaceWords>,
    pub been: String,
    pub marked: String,
    pub cairn: String,
    pub fixtures: BTreeMap<String, (String, String)>,
    pub not_now: String,
    pub count: String,
    pub counted_today: String,
    pub count_dark: String,
    pub counts: BTreeMap<Count, String>,
    pub fifteen_none: String,
    pub count_after: String,
    pub lay: String,
    pub lay_poor: String,
    pub laid: String,
    pub laid_again: String,
    pub laid_after: String,
    pub unearthed: String,
    pub climb: String,
    pub climb_dark: String,
    pub climb_loaded: String,
    pub climb_fail: String,
    pub climb_slip: String,
    pub climbed: String,
    pub cairns_one: String,
    pub cairns: String,
    pub climbed_none: String,
    pub look: String,
    pub looked_today: String,
    pub ash_warm: String,
    pub ash_cold: String,
    #[serde(rename = "box")]
    pub toll_box: String,
    pub box_place: String,
    pub sleep: String,
    pub sleep_bleeding: String,
    pub sleep_company: String,
    pub slept: String,
    pub woken: String,
    pub arrive: String,
}

impl LandmarkText {
    fn parse(source: &str) -> Result<Self, String> {
        let t: Self = ron::from_str(&crate::text::fill(source)).map_err(|e| {
            format!(
                "data/text/landmarks.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        let pieces = ["stone", "odd", "king", "wall", "low", "stair", "hearth"];
        if t.places.len() != Landmark::ALL.len()
            || t.counts.len() != 5
            || pieces.iter().any(|p| !t.fixtures.contains_key(*p))
        {
            return Err("data/text/landmarks.ron: a place, a count or a piece has no words".into());
        }
        Ok(t)
    }
}

fn data() -> &'static LandmarkData {
    static DATA: OnceLock<LandmarkData> = OnceLock::new();
    DATA.get_or_init(|| {
        load(
            "data/landmarks.ron",
            include_str!("../../../data/landmarks.ron"),
            LandmarkData::parse,
        )
    })
}

pub fn words() -> &'static LandmarkText {
    static WORDS: OnceLock<LandmarkText> = OnceLock::new();
    WORDS.get_or_init(|| {
        load(
            "data/text/landmarks.ron",
            include_str!("../../../data/text/landmarks.ron"),
            LandmarkText::parse,
        )
    })
}

/// The tower's plan, for whoever draws it: see data/landmarks.ron.
pub fn tower_plan() -> &'static [String] {
    &data().tower
}

const DAY: u64 = DAY_TURNS + NIGHT_TURNS;
/// Tiles from the middle at which the looter has come to a place.
const NEAR: u32 = 10;
/// Tiles from the hearth past which nobody sees guests come or go.
const AWAY: u32 = 24;

/// What the ground in hand has standing on it, and what goes with whoever
/// walks there.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Landmarks {
    pub(crate) ground: Raised,
    pub(crate) lore: Lore,
}

/// It stays with the ground.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Raised {
    /// What was raised, and its left and top tile.
    pub(crate) stands: Option<(Landmark, i32, i32)>,
    /// The grave under the odd stone is open.
    pub(crate) opened: bool,
    /// The day the hearth was last gone over, and whether the toll is out.
    pub(crate) looked: Option<u64>,
    pub(crate) toll: bool,
    /// The last night that was seen to, and the gang that came, if any.
    pub(crate) night: Option<(u64, Option<usize>)>,
}

/// It goes with the looter and the camp.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lore {
    pub(crate) known: BTreeSet<Landmark>,
    pub(crate) been: BTreeSet<Landmark>,
    /// The day of the last count.
    pub(crate) counted: Option<u64>,
}

/// Where the two stand in a game of this seed.
pub fn landmarks(seed: u64) -> BTreeMap<Hex, Landmark> {
    let m = map();
    let cairns = crate::wild::lone_cairns(seed);
    let tombs = crate::wayside::lone_tombs(seed);
    let near = m.near_camp();
    let mut rng = stage_rng(seed, "landmarks");
    let mut found: BTreeMap<Hex, Landmark> = BTreeMap::new();
    for def in &data().places {
        let fit = |h: &Hex, least: u64, most: u64| {
            def.ground.contains(&m.ground(*h).key)
                && m.from_camp(*h)
                    .is_some_and(|far| (least..=most).contains(&far))
                && !m.on_road(*h)
                && !m.is_place(*h)
                && !near.contains(h)
                && !cairns.contains_key(h)
                && !tombs.contains_key(h)
                && !found.contains_key(h)
        };
        let mut free: Vec<Hex> = m.hexes().filter(|h| fit(h, def.far.0, def.far.1)).collect();
        if free.is_empty() {
            free = m.hexes().filter(|h| fit(h, 0, u64::MAX)).collect();
        }
        if !free.is_empty() {
            found.insert(rng.choose(&free), def.place);
        }
    }
    found
}

/// Where each of the twelve stands from the one in the middle.
fn ring() -> [(i32, i32); 12] {
    // The sine of every twelfth part of a turn, in thousandths.
    let sine = |n: i32| [0, 500, 866, 1000, 866, 500][n as usize % 6] * [1, -1][n as usize / 6 % 2];
    let whole = |v: i32| v.signum() * ((v.abs() + 500) / 1000);
    std::array::from_fn(|n| {
        let n = n as i32;
        let r = data().ring;
        (whole(sine(n) * r), -whole(sine(n + 3) * r))
    })
}

/// Which of the twelve is no stone.
fn odd_one(seed: u64, h: Hex) -> usize {
    ground::roll(seed, 71, h as i32, 0) as usize % 12
}

/// One of a list by its chance, always the same for one roll.
fn drawn<T: Copy>(list: &[(T, u32)], roll: u32) -> T {
    let mut lot = roll % list.iter().map(|l| l.1).sum::<u32>();
    for &(what, chance) in list {
        if lot < chance {
            return what;
        }
        lot -= chance;
    }
    list[0].0
}

/// Stands the landmark of a hexagon on its ground, unless it is there
/// already, and gives a tile in the middle of it that has to be reached.
pub(crate) fn raise(world: &mut World, seed: u64, h: Hex) -> Option<(i32, i32)> {
    let place = landmarks(seed).get(&h).copied()?;
    if world.landmarks.ground.stands.is_some() {
        return None;
    }
    let (wide, high) = place.size();
    let mut rng = stage_rng(seed ^ h as u64, "a landmark");
    let (x, y) = ground::seat(world, &mut rng, &[(wide, high)], false, |_, _| true)[0];
    // On ground that has been walked something may stand or graze there.
    for b in y - 1..=y + high {
        for a in x - 1..=x + wide {
            let there = world.levels[SURFACE].cell(a, b);
            let there = there.map_or(Vec::new(), |c| c.structures.clone());
            for s in there {
                if matches!(world.structure(s).kind, StructureKind::Scenery(_)) {
                    world.remove_structure(s);
                }
            }
        }
    }
    let within = |p: GridPos| {
        p.level == SURFACE && (x..x + wide).contains(&p.x) && (y..y + high).contains(&p.y)
    };
    for n in 1..world.actors.len() {
        if within(world.actors[n].pos) {
            world.actors[n].pos = GridPos::new(SURFACE, x + wide / 2 + n as i32 % 3, y + high + 3);
        }
    }
    let mut set = |what: Fixture, a: i32, b: i32| {
        world.spawn_structure(StructureKind::Landmark(what), GridPos::new(SURFACE, a, b));
    };
    let mouth = match place {
        Landmark::Stones => {
            let (cx, cy) = (x + wide / 2, y + high / 2);
            for (n, (dx, dy)) in ring().into_iter().enumerate() {
                set(Fixture::Stone(n as u8), cx + dx, cy + dy);
            }
            set(Fixture::King, cx, cy);
            (cx, cy + 1)
        }
        Landmark::Tower => {
            let mut mouth = (x, y);
            for (dy, row) in data().tower.iter().enumerate() {
                for (dx, c) in row.bytes().enumerate() {
                    let (a, b) = (x + dx as i32, y + dy as i32);
                    match c {
                        b'1'..=b'5' => set(Fixture::Wall(c - b'0'), a, b),
                        b'r' => set(Fixture::Low, a, b),
                        b'S' => set(Fixture::Stair, a, b),
                        b'h' => {
                            set(Fixture::Hearth, a, b);
                            mouth = (a, b + 1);
                        }
                        _ => {}
                    }
                }
            }
            mouth
        }
    };
    world.landmarks.ground.stands = Some((place, x, y));
    Some(mouth)
}

fn say(events: &mut Vec<Event>, line: &str) {
    events.push(Event::Message(line.into()));
}

impl World {
    fn land_seed(&self) -> Option<u64> {
        self.region.as_ref().map(|r| r.seed)
    }

    // ---- on the map ----------------------------------------------------

    /// The landmarks on the map, and whether the looter has been to each.
    pub fn landmarks_known(&self) -> Vec<(Hex, Landmark, bool)> {
        let lore = &self.landmarks.lore;
        self.land_seed()
            .map(landmarks)
            .unwrap_or_default()
            .into_iter()
            .filter(|(_, p)| lore.known.contains(p))
            .map(|(h, p)| (h, p, lore.been.contains(&p)))
            .collect()
    }

    /// The landmark that is nearest to the camp of those nobody has told
    /// the looter of.
    pub(crate) fn unheard_landmark(&self) -> Option<(Hex, Landmark)> {
        landmarks(self.land_seed()?)
            .into_iter()
            .filter(|(_, p)| !self.landmarks.lore.known.contains(p))
            .min_by_key(|(h, _)| map().from_camp(*h))
    }

    /// Marks the landmarks that can be seen from a hexagon.
    pub(crate) fn look_for_landmarks(&mut self, h: Hex, events: &mut Vec<Event>) {
        if self.landmarks.lore.known.len() == Landmark::ALL.len() {
            return;
        }
        let m = map();
        for (at, place) in self.land_seed().map(landmarks).unwrap_or_default() {
            let sight = m.round(h, m.ground(h).sight.max(place.def().seen));
            if sight.contains(&at) && self.landmarks.lore.known.insert(place) {
                self.country.seen.insert(at);
                say(events, &place.words().seen);
            }
        }
    }

    /// Somebody tells the looter of a lone tomb, a landmark or a kept house
    /// that is not on their map, the nearest first: it is marked, and what
    /// is said of it comes back. None if there is no more to tell.
    pub fn hear_of_place(&mut self) -> Option<&'static str> {
        let m = map();
        let mark = self.unheard_landmark();
        let tomb = self.unheard_tomb();
        let nearer = |h: Hex, other: Option<Hex>| {
            other.is_none_or(|other| m.from_camp(h) <= m.from_camp(other))
        };
        let others = [mark.map(|p| p.0), tomb.map(|t| t.0)];
        let house = self.unheard_delve();
        if house.is_some_and(|(h, _)| others.iter().all(|other| nearer(h, *other))) {
            return self.hear_of_delve();
        }
        match mark {
            Some((h, place)) if nearer(h, tomb.map(|t| t.0)) => {
                self.landmarks.lore.known.insert(place);
                self.country.seen.insert(h);
                Some(&place.words().told)
            }
            _ => self.hear_of_tomb(),
        }
    }

    /// Shows the looter one more place on the map, or a cairn when there
    /// are no places left, and says what was marked.
    fn shown_a_place(&mut self) -> Option<String> {
        let t = words();
        let line = match self.hear_of_place() {
            Some(line) => line,
            None => {
                let (h, _) = self.unheard_cairn()?;
                self.wild.roam.cairns.insert(h);
                self.country.seen.insert(h);
                &t.cairn
            }
        };
        Some(t.marked.replace("{place}", line))
    }

    /// What is said on coming down to a hexagon with one on it.
    pub(crate) fn come_to_landmark(&mut self, events: &mut Vec<Event>) {
        if let Some((place, ..)) = self.landmarks.ground.stands {
            self.landmarks.lore.known.insert(place);
            if !self.landmarks.lore.been.contains(&place) {
                say(events, &place.words().down);
            }
        }
    }

    // ---- on the ground -------------------------------------------------

    /// What stands on the ground in hand, with its left and top tile.
    pub fn landmark_here(&self) -> Option<(Landmark, i32, i32)> {
        let down = !self.at_camp() && self.country.at.is_none() && self.in_the_wild().is_some();
        self.landmarks.ground.stands.filter(|_| down)
    }

    /// The tile of the one stone in the middle, or of the hearth.
    fn heart(&self) -> Option<GridPos> {
        let (place, x, y) = self.landmarks.ground.stands?;
        let (dx, dy) = match place {
            Landmark::Stones => (data().ring, data().ring),
            Landmark::Tower => {
                let mut rows = data().tower.iter().enumerate();
                rows.find_map(|(y, row)| Some((row.find('h')? as i32, y as i32)))?
            }
        };
        Some(GridPos::new(SURFACE, x + dx, y + dy))
    }

    /// What stands on the ground in hand, and its middle.
    pub fn landmark_middle(&self) -> Option<(Landmark, GridPos)> {
        Some((self.landmark_here()?.0, self.heart()?))
    }

    /// After every action on the open country: the looter comes to the
    /// place, and guests come and go.
    pub(crate) fn landmark_turn(&mut self, events: &mut Vec<Event>) {
        let Some((place, ..)) = self.landmark_here() else {
            return;
        };
        let here = self.player().pos;
        let Some(heart) = self.heart().filter(|p| p.level == here.level) else {
            return;
        };
        if here.distance(heart) <= NEAR && self.landmarks.lore.been.insert(place) {
            self.landmarks.lore.known.insert(place);
            say(events, &place.words().within);
        }
        if place == Landmark::Tower {
            self.guests_come_and_go(heart, events);
        }
    }

    /// Who the fire belongs to on the night that ends this day.
    fn guests_tonight(&self) -> Guests {
        let seed = self.land_seed().unwrap_or(0);
        let day = (self.turn() / DAY) as i32;
        drawn(&data().guests, ground::roll(seed, 72, day, 0) >> 4)
    }

    /// Turns until the guests of tonight are at the fire, if any are due
    /// that have not come yet.
    fn guests_due(&self) -> Option<u64> {
        let today = self.turn() / DAY;
        let seen_to = self.landmarks.ground.night.is_some_and(|n| n.0 == today);
        let due = DAY_TURNS + data().late;
        (!self.no_wandering && !seen_to && self.guests_tonight() != Guests::Nobody)
            .then(|| due.saturating_sub(turn_of_day(self.turn())))
    }

    fn guests_come_and_go(&mut self, hearth: GridPos, events: &mut Vec<Event>) {
        let today = self.turn() / DAY;
        let hour = turn_of_day(self.turn());
        let near = self.player().pos.distance(hearth) <= AWAY;
        if hour < DAY_TURNS {
            // By day they are gone, once nobody sees them go.
            if let Some((_, Some(g))) = self.landmarks.ground.night {
                let staying = self.gang_alive(g);
                let unseen = staying.iter().all(|m| {
                    let at = self.actor(*m).pos;
                    !self.is_visible(at) && (!near || at.distance(hearth) > 6)
                });
                if unseen && self.standing(g) != Standing::Foes {
                    for m in staying {
                        self.actors[m.0 as usize].alive = false;
                    }
                    if self.talking == Some(g) {
                        self.talking = None;
                    }
                    self.landmarks.ground.night = None;
                }
            }
            return;
        }
        let seen_to = self.landmarks.ground.night.is_some_and(|n| n.0 == today);
        if seen_to || self.no_wandering {
            return;
        }
        let who = self.guests_tonight();
        if who == Guests::Nobody {
            self.landmarks.ground.night = Some((today, None));
        } else if !near || hour >= DAY_TURNS + data().late {
            self.bring_guests(who, hearth, near, events);
        }
    }

    /// Puts tonight's guests by the hearth, or on the way to it when there
    /// is somebody to see them come.
    fn bring_guests(&mut self, who: Guests, hearth: GridPos, near: bool, events: &mut Vec<Event>) {
        let today = self.turn() / DAY;
        let level = hearth.level;
        let stands = |w: &World, p: GridPos| {
            w.creature_can_enter(p)
                && (!near || !w.is_visible(p) && p.distance(w.player().pos) > 8)
                && crate::path::first_step(
                    (p.x, p.y),
                    (hearth.x, hearth.y + 1),
                    crate::ai::PATH_LIMIT,
                    |x, y| w.creature_can_enter(GridPos::new(level, x, y)),
                )
                .is_some()
        };
        let far = if near { 14..=20 } else { 1..=4 };
        let at = far
            .flat_map(|r: i32| (-r..=r).flat_map(move |d| [(d, r), (r, d), (-r, d), (d, -r)]))
            .map(|(dx, dy)| hearth.offset(dx, dy))
            .find(|p| stands(self, *p));
        let gang = at.and_then(|at| match who {
            Guests::Nobody => None,
            Guests::Crew => {
                let seed = self.land_seed().unwrap_or(0);
                let size = 2 + ground::roll(seed, 73, today as i32, 0) % 2;
                self.spawn_gang(at, size)
            }
            Guests::Scavenger => self.spawn_scavenger(at),
        });
        self.landmarks.ground.night = Some((today, gang));
        if near && gang.is_some() {
            say(events, &words().arrive);
        }
    }

    /// The guests at the tower while they mean no harm: to the fire at
    /// night, and back the way they came in the morning.
    pub(crate) fn guest_step(
        &mut self,
        id: ActorId,
        g: usize,
        events: &mut Vec<Event>,
    ) -> Option<u32> {
        if self.landmarks.ground.night?.1 != Some(g) {
            return None;
        }
        let here = self.actor(id).pos;
        let night = turn_of_day(self.turn()) >= DAY_TURNS;
        let goal = if night {
            self.heart()?
        } else {
            self.gangs[g].home.offset(0, 12)
        };
        let close = if night { 2 } else { 1 };
        Some(if here.distance(goal) > close {
            self.walk_creature_toward(id, goal, events)
        } else {
            cost::WAIT
        })
    }

    /// Where the fire burns, while there is somebody sitting at it.
    pub fn guest_fire(&self) -> Option<GridPos> {
        let (_, gang) = self.landmarks.ground.night?;
        self.landmark_here()?;
        let hearth = self.heart()?;
        self.gang_alive(gang?)
            .iter()
            .any(|m| self.actor(*m).pos.distance(hearth) <= 3)
            .then_some(hearth)
    }

    pub(crate) fn guest_light(&self) -> Option<(GridPos, i32)> {
        Some((self.guest_fire()?, data().fire_light))
    }

    pub(crate) fn landmark_acts(&self, s: StructureId) -> Vec<LandmarkAct> {
        let st = self.structure(s);
        match st.kind {
            _ if st.gone => Vec::new(),
            StructureKind::Landmark(Fixture::Stone(_) | Fixture::Odd(_) | Fixture::King) => {
                vec![LandmarkAct::Count, LandmarkAct::Lay]
            }
            StructureKind::Landmark(Fixture::Stair) => vec![LandmarkAct::Climb],
            StructureKind::Landmark(Fixture::Hearth) => {
                vec![LandmarkAct::Look, LandmarkAct::Sleep]
            }
            _ => Vec::new(),
        }
    }

    pub(crate) fn landmark_act(
        &mut self,
        s: StructureId,
        act: LandmarkAct,
        events: &mut Vec<Event>,
    ) -> u32 {
        let near = self.player().pos.is_adjacent(self.structure(s).pos);
        if !near || !self.landmark_acts(s).contains(&act) {
            events.push(Event::Blocked);
            return cost::FREE;
        }
        if let Some(hunter) = self.hunter_in_view() {
            let who = self.actor_name(hunter);
            say(events, &words().not_now.replace("{who}", who));
            return cost::FREE;
        }
        match act {
            LandmarkAct::Count => self.count_stones(events),
            LandmarkAct::Lay => self.lay_coins(events),
            LandmarkAct::Climb => self.climb_tower(events),
            LandmarkAct::Look => self.look_over_hearth(events),
            LandmarkAct::Sleep => self.sleep_at_hearth(events),
        }
    }

    // ---- the Counting Stones -------------------------------------------

    fn count_stones(&mut self, events: &mut Vec<Event>) -> u32 {
        let (d, t) = (data(), words());
        let today = self.turn() / DAY;
        if self.country_night() {
            say(events, &t.count_dark);
            return cost::FREE;
        }
        if self.landmarks.ground.opened {
            say(events, &t.count_after);
            return d.count_turns * cost::STEP;
        }
        if self.landmarks.lore.counted == Some(today) {
            say(events, &t.counted_today);
            return cost::FREE;
        }
        self.landmarks.lore.counted = Some(today);
        let seed = self.land_seed().unwrap_or(0);
        let count = drawn(&d.counts, ground::roll(seed, 70, today as i32, 0) >> 4);
        self.stones_come_to(count, events);
        d.count_turns * cost::STEP
    }

    fn stones_come_to(&mut self, count: Count, events: &mut Vec<Event>) {
        let (d, t) = (data(), words());
        match count {
            Count::Eleven => {
                say(events, &t.counts[&count]);
                self.add_dread(d.uneasy, events);
            }
            Count::Twelve => say(events, &t.counts[&count]),
            Count::Thirteen => {
                say(events, &t.counts[&count]);
                let p = self.player_mut();
                p.dread = (p.dread - d.calm).max(0);
            }
            Count::Fourteen => {
                say(events, &t.counts[&count]);
                self.change_mood(1);
            }
            Count::Fifteen => match self.shown_a_place() {
                Some(line) => {
                    say(events, &t.counts[&count]);
                    say(events, &line);
                }
                None => {
                    say(events, &t.fifteen_none);
                    self.change_mood(1);
                }
            },
        }
    }

    fn lay_coins(&mut self, events: &mut Vec<Event>) -> u32 {
        let (d, t) = (data(), words());
        let odd = self.structures().find_map(|(id, s)| match s.kind {
            StructureKind::Landmark(Fixture::Stone(n)) if Some(n) == self.odd_here() => {
                Some((id, n))
            }
            _ => None,
        });
        if self.purse() < d.coins.0 * 10 {
            say(events, &t.lay_poor);
            return cost::FREE;
        }
        if self.landmarks.ground.opened {
            say(events, &t.laid_after);
            return d.coin_turns * cost::STEP;
        }
        // It has been shown already.
        let Some((id, n)) = odd else {
            say(events, &t.laid_again);
            return cost::FREE;
        };
        if !self.pay(d.coins.1 * 10, events) {
            return cost::FREE;
        }
        self.structures[id.0 as usize].kind = StructureKind::Landmark(Fixture::Odd(n));
        say(events, &t.laid);
        d.coin_turns * cost::STEP
    }

    fn odd_here(&self) -> Option<u8> {
        let (h, seed) = (self.in_the_wild()?, self.land_seed()?);
        Some(odd_one(seed, h) as u8)
    }

    /// The tile before the odd stone, on the side of the middle, while
    /// nobody has dug there.
    pub fn odd_foot(&self) -> Option<GridPos> {
        let odd = self.odd_here()?;
        let king = self.heart()?;
        if self.landmarks.ground.opened || self.landmark_here()?.0 != Landmark::Stones {
            return None;
        }
        let (dx, dy) = ring()[odd as usize];
        Some(king.offset(dx - dx.signum(), dy - dy.signum()))
    }

    /// The same tile, once the looter knows which it is.
    pub fn marked_foot(&self) -> Option<GridPos> {
        let foot = self.odd_foot()?;
        let (dx, dy) = ring()[self.odd_here()? as usize];
        let stone = foot.offset(dx.signum(), dy.signum());
        let cell = self.levels[stone.level].cell(stone.x, stone.y)?;
        let mut there = cell.structures.iter().map(|s| self.structure(*s).kind);
        there
            .any(|k| matches!(k, StructureKind::Landmark(Fixture::Odd(_))))
            .then_some(foot)
    }

    /// Digs at a tile. If it is the foot of the odd stone, the grave is
    /// open and its owner up.
    pub(crate) fn open_odd_grave(&mut self, at: GridPos, events: &mut Vec<Event>) -> bool {
        if self.odd_foot() != Some(at) {
            return false;
        }
        let (d, t) = (data(), words());
        let odd = self.odd_here();
        let stone = self.structures().find_map(|(id, s)| match s.kind {
            StructureKind::Landmark(Fixture::Stone(n) | Fixture::Odd(n)) if Some(n) == odd => {
                Some((id, s.pos))
            }
            _ => None,
        });
        self.landmarks.ground.opened = true;
        say(events, &t.unearthed);
        let mut find = Find::made(d.grave.item, d.grave.make);
        find.notable = true;
        self.hand(find, events);
        self.earn(d.grave.silver * 10, events);
        if let Some((id, pos)) = stone {
            self.remove_structure(id);
            if let Some(wight) = self.spawn_actor(ActorKind::Wight, pos) {
                // The digger has the time it takes to look up.
                self.actors[wight.0 as usize].next_time += crate::schedule::TURN;
                self.start_hunting(wight, false, events);
            }
        }
        true
    }

    // ---- the Toll Tower ------------------------------------------------

    fn climb_tower(&mut self, events: &mut Vec<Event>) -> u32 {
        let (d, t) = (data(), words());
        if self.country_night() {
            say(events, &t.climb_dark);
            return cost::FREE;
        }
        if self.is_loaded() {
            say(events, &t.climb_loaded);
            return cost::FREE;
        }
        let spent = d.climb_turns * cost::STEP;
        let result = self.gather_check(Skill::Dodge, Difficulty::Standard, events);
        if result.fumble {
            say(events, &t.climb_fail);
            self.add_wound(Location::Legs, Severity::Light, events);
        } else if !result.success {
            say(events, &t.climb_slip);
        } else if let Some(h) = self.in_the_wild() {
            self.look_from_the_top(h, events);
        }
        spent
    }

    fn look_from_the_top(&mut self, h: Hex, events: &mut Vec<Event>) {
        let t = words();
        let Some(seed) = self.land_seed() else {
            return;
        };
        let view = map().round(h, data().view);
        self.country.seen.extend(view.iter().copied());
        let mut what: Vec<String> = Vec::new();
        for (_, place) in landmarks(seed)
            .into_iter()
            .filter(|(h, _)| view.contains(h))
        {
            if self.landmarks.lore.known.insert(place) {
                what.push(place.words().name.clone());
            }
        }
        what.extend(self.mark_tombs(&view));
        what.extend(self.mark_delves(&view));
        let cairns = crate::wild::lone_cairns(seed);
        let new = cairns.keys().filter(|h| view.contains(h));
        let new = new.filter(|h| self.wild.roam.cairns.insert(**h)).count();
        match new {
            0 => {}
            1 => what.push(t.cairns_one.clone()),
            n => what.push(t.cairns.replace("{n}", &n.to_string())),
        }
        match what.pop() {
            None => say(events, &t.climbed_none),
            Some(last) => {
                let all = if what.is_empty() {
                    last
                } else {
                    format!("{} and {last}", what.join(", "))
                };
                say(events, &t.climbed.replace("{what}", &all));
            }
        }
    }

    fn look_over_hearth(&mut self, events: &mut Vec<Event>) -> u32 {
        let (d, t) = (data(), words());
        let today = self.turn() / DAY;
        if self.landmarks.ground.looked == Some(today) {
            say(events, &t.looked_today);
            return cost::FREE;
        }
        self.landmarks.ground.looked = Some(today);
        let warm = self.guests_due().is_some() || self.guest_fire().is_some();
        say(events, if warm { &t.ash_warm } else { &t.ash_cold });
        if !self.landmarks.ground.toll {
            let result = self.gather_check(Skill::Detection, Difficulty::Standard, events);
            if result.success {
                self.landmarks.ground.toll = true;
                say(events, &t.toll_box.replace("{silver}", &d.toll.to_string()));
                self.earn(d.toll * 10, events);
                if let Some(place) = self.shown_a_place() {
                    say(events, &t.box_place.replace("{place}", &place));
                }
            }
        }
        d.look_turns * cost::STEP
    }

    fn sleep_at_hearth(&mut self, events: &mut Vec<Event>) -> u32 {
        let t = words();
        let health = &self.player().health;
        if health.is_down() || health.is_bleeding() {
            say(events, &t.sleep_bleeding);
            return cost::FREE;
        }
        let company = self.landmarks.ground.night.and_then(|n| n.1);
        let company = company.filter(|g| !self.gang_alive(*g).is_empty());
        let settled = |g: &usize| matches!(self.standing(*g), Standing::Truce | Standing::Friends);
        if company.is_some_and(|g| !settled(&g)) {
            say(events, &t.sleep_company);
            return cost::FREE;
        }
        if let Some(turns) = self.guests_due() {
            self.put_out_lights();
            self.skip(turns, events);
            if self.over.is_some() {
                return cost::FREE;
            }
            self.refresh_sight();
            say(events, &t.woken);
            let (who, hearth) = (self.guests_tonight(), self.heart());
            if let Some(hearth) = hearth {
                self.bring_guests(who, hearth, true, &mut Vec::new());
            }
            return cost::FREE;
        }
        self.enjoy_lodging(crate::camp::Lodging::Fire);
        self.sleep(1, events);
        if self.death().is_none() {
            self.player_mut().stamina = self.player().stamina_max();
            say(events, &t.slept);
        }
        cost::FREE
    }

    // ---- for the test scripts ------------------------------------------

    /// On the map, "stones" and "tower" stand the looter on the hexagon of
    /// each. On the ground, "king", "odd", "stair" and "hearth" stand them
    /// beside that piece, "count N" has the stones come to N, and "crew"
    /// and "scavenger" bring guests to the fire. "night" waits for the dark.
    pub fn qa_landmark(&mut self, what: &str) {
        let place = match what {
            "stones" => Some(Landmark::Stones),
            "tower" => Some(Landmark::Tower),
            _ => None,
        };
        if let Some(place) = place {
            let all = self.land_seed().map(landmarks).unwrap_or_default();
            let at = all.into_iter().find(|(_, p)| *p == place).map(|(h, _)| h);
            if let Some(h) = at.filter(|_| self.country.at.is_some()) {
                self.country.at = Some(h);
                self.look_round(h, &mut Vec::new());
            }
            return;
        }
        let Some(heart) = self.landmark_here().and_then(|_| self.heart()) else {
            return;
        };
        if let Some(n) = what.strip_prefix("count ") {
            let all = [
                Count::Eleven,
                Count::Twelve,
                Count::Thirteen,
                Count::Fourteen,
                Count::Fifteen,
            ];
            let n: usize = n.parse().unwrap_or(12);
            self.stones_come_to(all[n.clamp(11, 15) - 11], &mut Vec::new());
            return;
        }
        if what == "night" {
            let due = DAY_TURNS + data().late;
            let wait = (due + DAY - turn_of_day(self.turn())) % DAY;
            self.skip(wait, &mut Vec::new());
            self.refresh_sight();
            return;
        }
        let guests = match what {
            "crew" => Some(Guests::Crew),
            "scavenger" => Some(Guests::Scavenger),
            _ => None,
        };
        if let Some(who) = guests {
            self.bring_guests(who, heart, false, &mut Vec::new());
            self.refresh_sight();
            return;
        }
        let piece = match what {
            "king" | "hearth" => Some(heart),
            "odd" => self.odd_foot(),
            "stair" => self
                .structures
                .iter()
                .find(|s| s.kind == StructureKind::Landmark(Fixture::Stair))
                .map(|s| s.pos),
            _ => None,
        };
        let beside = piece.and_then(|p| {
            [(0, 1), (1, 0), (-1, 0), (1, 1), (-1, 1), (0, -1)]
                .into_iter()
                .map(|(dx, dy)| p.offset(dx, dy))
                .find(|p| self.creature_can_enter(*p))
        });
        if let Some(at) = beside {
            self.player_mut().pos = at;
            self.refresh_sight();
        }
    }

    /// The two places for the test scripts.
    pub fn landmark_line(&self) -> String {
        let g = &self.landmarks.ground;
        let l = &self.landmarks.lore;
        let marked = self
            .structures
            .iter()
            .any(|s| matches!(s.kind, StructureKind::Landmark(Fixture::Odd(_))));
        let guests = g
            .night
            .and_then(|n| n.1)
            .map_or(0, |g| self.gang_alive(g).len());
        format!(
            "here {:?} known {} been {} marked {marked} opened {} toll {} guests {guests} fire {}",
            self.landmark_here().map(|s| s.0),
            l.known.len(),
            l.been.len(),
            g.opened,
            g.toll,
            self.guest_fire().is_some(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::camp::silver;
    use crate::region::MemoryShelf;
    use crate::wild::{self, tests::abroad};
    use crate::world::{Interaction, InteractionTarget};

    fn said(events: &[Event]) -> String {
        let mut all = Vec::new();
        for e in events {
            if let Event::Message(line) = e {
                all.push(line.clone());
            }
        }
        all.join("\n")
    }

    /// The looter beside a piece of a landmark, by day.
    fn at(place: Landmark, piece: &str) -> World {
        let mut w = abroad(7, map().camp());
        w.qa_landmark(if place == Landmark::Stones {
            "stones"
        } else {
            "tower"
        });
        wild::enter(&mut w, &mut MemoryShelf::default(), &mut |_| {}).unwrap();
        w.qa_landmark(piece);
        assert_eq!(turn_of_day(w.turn()) / DAY_TURNS, 0, "it is day");
        w
    }

    fn act(w: &mut World, act: LandmarkAct) -> String {
        let here = w.player().pos;
        let target = (-1..=1)
            .flat_map(|y| (-1..=1).map(move |x| here.offset(x, y)))
            .flat_map(|p| w.interactions_at(p))
            .find(|(_, i)| *i == Interaction::Landmark(act));
        let (target, what) = target.unwrap_or_else(|| panic!("{act:?} is not to be had"));
        assert!(matches!(target, InteractionTarget::Structure(_)));
        said(&w.perform(Action::Interact(target, what)))
    }

    /// Straight on to an hour of the day in hand, or of the next.
    fn until(w: &mut World, hour: u64) {
        let now = turn_of_day(w.turn());
        w.skip((hour + DAY - now) % DAY, &mut Vec::new());
    }

    #[test]
    fn the_two_stand_apart_on_their_own_ground_in_every_game() {
        let mut stones = BTreeSet::new();
        for seed in 0..60 {
            let all = landmarks(seed);
            assert_eq!(all.len(), 2, "seed {seed}");
            let cairns = wild::lone_cairns(seed);
            let tombs = crate::wayside::lone_tombs(seed);
            for (h, place) in all {
                let m = map();
                assert!(place.def().ground.contains(&m.ground(h).key), "seed {seed}");
                assert!(!m.on_road(h) && !m.is_place(h));
                assert!(!cairns.contains_key(&h) && !tombs.contains_key(&h));
                if place == Landmark::Stones {
                    stones.insert(h);
                }
            }
        }
        assert!(stones.len() > 5, "other places in other games");
    }

    #[test]
    fn both_are_whole_and_can_be_walked_to_from_every_side() {
        for seed in 0..8 {
            for (h, place) in landmarks(seed) {
                let w = wild::generate(seed, h);
                assert_eq!(wild::faults(&w), Vec::<String>::new(), "{place:?} {seed}");
                let pieces: Vec<Fixture> = w
                    .structures
                    .iter()
                    .filter_map(|s| match s.kind {
                        StructureKind::Landmark(f) => Some(f),
                        _ => None,
                    })
                    .collect();
                let heart = w.heart().unwrap();
                match place {
                    Landmark::Stones => assert_eq!(pieces.len(), 13),
                    Landmark::Tower => {
                        assert!(pieces.contains(&Fixture::Stair) && pieces.len() > 25)
                    }
                }
                let from = w.camp.trailhead.unwrap();
                let way = crate::path::first_step(
                    (from.x, from.y),
                    (heart.x, heart.y + 1),
                    200_000,
                    |x, y| w.creature_can_enter(GridPos::new(SURFACE, x, y)),
                );
                assert!(way.is_some(), "{place:?} {seed}");
            }
        }
    }

    #[test]
    fn a_landmark_goes_on_the_map_in_sight_or_told_of_and_is_remembered() {
        let mut w = abroad(7, map().camp());
        assert!(w.landmarks_known().is_empty());
        let mut told = 0;
        while let Some(line) = w.hear_of_place() {
            assert!(!line.contains('['));
            told += 1;
        }
        assert_eq!(
            (told, w.landmarks_known().len()),
            (crate::wayside::Tomb::ALL.len() + 12 + 2, 2)
        );
        let kept: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        assert_eq!(kept.landmarks, w.landmarks);
        // The tower is seen from two hexagons off.
        let mut w = abroad(7, map().camp());
        let all = landmarks(w.land_seed().unwrap());
        let tower = all.iter().find(|(_, p)| **p == Landmark::Tower).unwrap().0;
        let m = map();
        let off = m
            .round(*tower, 2)
            .into_iter()
            .find(|h| !m.round(*tower, 1).contains(h));
        let mut events = Vec::new();
        w.look_round(off.unwrap(), &mut events);
        assert!(said(&events).contains(&Landmark::Tower.words().seen));
    }

    #[test]
    fn what_the_looter_knows_goes_home_and_what_they_did_stays_there() {
        let mut w = abroad(7, map().camp());
        w.qa_landmark("stones");
        let mut shelf = MemoryShelf::default();
        let down = wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert!(said(&down).contains(&Landmark::Stones.words().down));
        w.qa_landmark("king");
        let within = said(&w.perform(Action::Wait));
        assert!(
            within.contains(&Landmark::Stones.words().within),
            "{within}"
        );
        assert!(!said(&w.perform(Action::Wait)).contains(&Landmark::Stones.words().within));
        w.landmarks.ground.opened = true;
        wild::to_map(&mut w, &mut shelf).unwrap();
        assert_eq!(
            w.landmarks.ground,
            Raised::default(),
            "that was other ground"
        );
        assert!(w
            .landmarks_known()
            .iter()
            .any(|(_, p, been)| *p == Landmark::Stones && *been));
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert!(w.landmarks.ground.opened);
        assert_eq!(w.landmark_here().map(|l| l.0), Some(Landmark::Stones));
    }

    #[test]
    fn ground_that_was_walked_before_gets_its_landmark_once() {
        for name in ["stones", "tower"] {
            let mut w = abroad(7, map().camp());
            w.qa_landmark(name);
            let mut shelf = MemoryShelf::default();
            wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
            // As it was in an older game: the same ground with nothing on it.
            for n in 0..w.structures.len() as u32 {
                if matches!(w.structure(StructureId(n)).kind, StructureKind::Landmark(_)) {
                    w.remove_structure(StructureId(n));
                }
            }
            w.landmarks.ground = Raised::default();
            let standing = |w: &World| {
                let all = w.structures().filter(|(_, s)| !s.gone);
                all.filter(|(_, s)| matches!(s.kind, StructureKind::Landmark(_)))
                    .count()
            };
            assert_eq!(standing(&w), 0);
            wild::to_map(&mut w, &mut shelf).unwrap();
            wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
            let n = standing(&w);
            assert!(n >= 13, "{name} {n}");
            assert_eq!(wild::faults(&w), Vec::<String>::new());
            wild::to_map(&mut w, &mut shelf).unwrap();
            wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
            assert_eq!(standing(&w), n);
        }
    }

    #[test]
    fn the_stones_are_counted_once_a_day_and_not_in_the_dark() {
        let mut w = at(Landmark::Stones, "king");
        let t = words();
        let turn = w.turn();
        let line = act(&mut w, LandmarkAct::Count);
        assert!(t.counts.values().any(|c| line.contains(c)) || line.contains(&t.fifteen_none));
        assert_eq!(w.turn() - turn, data().count_turns as u64);
        assert!(act(&mut w, LandmarkAct::Count).contains(&t.counted_today));
        until(&mut w, DAY_TURNS + 10);
        assert!(act(&mut w, LandmarkAct::Count).contains(&t.count_dark));
        until(&mut w, 10);
        let line = act(&mut w, LandmarkAct::Count);
        assert!(!line.contains(&t.counted_today), "{line}");
    }

    #[test]
    fn every_count_does_what_it_says() {
        let mut w = at(Landmark::Stones, "king");
        w.player_mut().dread = 5;
        w.stones_come_to(Count::Thirteen, &mut Vec::new());
        assert_eq!(w.player().dread, 5 - data().calm);
        w.stones_come_to(Count::Twelve, &mut Vec::new());
        assert_eq!(w.player().dread, 5 - data().calm);
        w.stones_come_to(Count::Eleven, &mut Vec::new());
        assert!(w.player().dread > 5 - data().calm);
        let places =
            |w: &World| w.tombs_known().len() + w.landmarks_known().len() + w.cairns_known().len();
        let before = places(&w);
        w.stones_come_to(Count::Fifteen, &mut Vec::new());
        assert_eq!(places(&w), before + 1);
        // Everything comes up over the weeks.
        let seen: BTreeSet<Count> = (0..60)
            .map(|day| drawn(&data().counts, ground::roll(7, 70, day, 0) >> 4))
            .collect();
        assert_eq!(seen.len(), 5);
    }

    #[test]
    fn a_coin_at_each_shows_the_odd_one_and_a_shovel_what_is_under_it() {
        let mut w = at(Landmark::Stones, "king");
        let t = words();
        for coin in w.carried_coins() {
            w.destroy_item(coin);
        }
        assert!(act(&mut w, LandmarkAct::Lay).contains(&t.lay_poor));
        w.earn(200, &mut Vec::new());
        assert!(act(&mut w, LandmarkAct::Lay).contains(&t.laid));
        assert_eq!(w.purse(), 190, "one of twelve is gone: {}", silver(190));
        assert!(act(&mut w, LandmarkAct::Lay).contains(&t.laid_again));
        assert_eq!(w.purse(), 190);
        // At the foot of any other there is what there is in any field.
        let foot = w.odd_foot().unwrap();
        assert!(!w.open_odd_grave(foot.offset(1, 1), &mut Vec::new()));
        w.qa_landmark("odd");
        let mut events = Vec::new();
        w.finish_dig(foot, &mut events);
        assert!(said(&events).contains(&t.unearthed));
        assert_eq!(w.purse(), 190 + data().grave.silver * 10);
        assert!(w.carried_count(data().grave.item) == 1);
        let up = w
            .actors()
            .filter(|(_, a)| a.alive && a.kind == ActorKind::Wight);
        assert_eq!(up.count(), 1);
        assert_eq!(w.odd_foot(), None);
        for n in 1..w.actors.len() {
            w.actors[n].alive = false;
        }
        // One stone is short now, and there are no more numbers in them.
        w.qa_landmark("king");
        assert!(act(&mut w, LandmarkAct::Count).contains(&t.count_after));
        assert!(act(&mut w, LandmarkAct::Lay).contains(&t.laid_after));
    }

    #[test]
    fn the_tower_shows_the_country_by_day() {
        let mut w = at(Landmark::Tower, "stair");
        let t = words();
        let h = w.in_the_wild().unwrap();
        let far: Vec<Hex> = map().round(h, data().view).into_iter().collect();
        let mut tries = 0;
        while far.iter().any(|h| !w.country_seen(*h)) {
            act(&mut w, LandmarkAct::Climb);
            w.player_mut().health.wounds.clear();
            tries += 1;
            assert!(tries < 60, "nobody gets up there");
            assert!(turn_of_day(w.turn()) < DAY_TURNS, "it got dark");
        }
        until(&mut w, DAY_TURNS + 10);
        assert!(act(&mut w, LandmarkAct::Climb).contains(&t.climb_dark));
    }

    #[test]
    fn the_hearth_gives_up_the_toll_once() {
        let mut w = at(Landmark::Tower, "hearth");
        let before = w.purse();
        for _ in 0..30 {
            act(&mut w, LandmarkAct::Look);
            assert!(act(&mut w, LandmarkAct::Look).contains(&words().looked_today));
            until(&mut w, 10);
        }
        assert!(w.landmarks.ground.toll);
        assert_eq!(w.purse(), before + data().toll * 10);
    }

    /// A day from now on whose night has these guests.
    fn day_with(w: &mut World, who: Guests) {
        until(w, 10);
        for _ in 0..60 {
            if w.guests_tonight() == who {
                return;
            }
            w.skip(DAY, &mut Vec::new());
        }
        panic!("{who:?} never come");
    }

    #[test]
    fn a_night_at_the_hearth_is_quiet_or_it_is_not() {
        let mut w = at(Landmark::Tower, "hearth");
        w.no_wandering = false;
        day_with(&mut w, Guests::Nobody);
        assert!(act(&mut w, LandmarkAct::Look).contains(&words().ash_cold));
        until(&mut w, DAY_TURNS - 5);
        let day = w.turn() / DAY;
        assert!(act(&mut w, LandmarkAct::Sleep).contains(&words().slept));
        assert_eq!((w.turn() / DAY, turn_of_day(w.turn())), (day + 1, 0));

        day_with(&mut w, Guests::Crew);
        w.qa_landmark("hearth");
        assert!(act(&mut w, LandmarkAct::Look).contains(&words().ash_warm));
        assert!(act(&mut w, LandmarkAct::Sleep).contains(&words().woken));
        assert_eq!(turn_of_day(w.turn()), DAY_TURNS + data().late);
        let gang = w.landmarks.ground.night.unwrap().1.expect("they came");
        assert!((2..=3).contains(&w.gang_alive(gang).len()));
        // Nobody lies down again beside people they have not spoken to.
        if w.standing(gang) == Standing::Unmet && w.hunter_in_view().is_none() {
            assert!(act(&mut w, LandmarkAct::Sleep).contains(&words().sleep_company));
        }
    }

    #[test]
    fn guests_come_to_the_fire_and_are_gone_in_the_morning() {
        for who in [Guests::Crew, Guests::Scavenger] {
            let mut w = at(Landmark::Tower, "hearth");
            w.no_wandering = false;
            day_with(&mut w, who);
            // Seen from the dark, a good way off.
            let hearth = w.heart().unwrap();
            let far = (30..60)
                .map(|n| hearth.offset(0, n))
                .find(|p| w.creature_can_enter(*p))
                .unwrap();
            w.player_mut().pos = far;
            w.refresh_sight();
            until(&mut w, DAY_TURNS + 5);
            w.landmark_turn(&mut Vec::new());
            let gang = w.landmarks.ground.night.unwrap().1.expect("they came");
            assert!(w.guest_fire().is_some(), "{who:?} sit by it");
            assert_eq!(w.guest_light(), Some((hearth, data().fire_light)));
            until(&mut w, 5);
            w.landmark_turn(&mut Vec::new());
            assert!(w.gang_alive(gang).is_empty() && w.guest_fire().is_none());
        }
    }

    #[test]
    fn guests_that_are_seen_coming_walk_to_the_fire() {
        let mut w = at(Landmark::Tower, "hearth");
        w.no_wandering = false;
        day_with(&mut w, Guests::Crew);
        until(&mut w, DAY_TURNS + data().late);
        let hearth = w.heart().unwrap();
        w.landmark_turn(&mut Vec::new());
        let gang = w.landmarks.ground.night.unwrap().1.expect("they came");
        let off = |w: &World| {
            let all = w.gang_alive(gang).into_iter();
            all.map(|m| w.actor(m).pos.distance(hearth)).min().unwrap()
        };
        assert!(off(&w) > 10 && w.guest_fire().is_none());
        // Somebody out of their sight, who would be spoken to.
        w.player_mut().pos = hearth.offset(0, -30);
        for _ in 0..40 {
            for m in w.gang_alive(gang) {
                w.guest_step(m, gang, &mut Vec::new());
            }
        }
        assert!(off(&w) <= 3 && w.guest_fire().is_some());
    }
}
