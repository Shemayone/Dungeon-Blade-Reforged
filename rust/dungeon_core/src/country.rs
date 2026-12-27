//! The country round the camp, as hexagons, and walking over it.
//!
//! From a signpost the looter can go anywhere: a stretch at a time from
//! one hexagon to the next, by the ground's own pace, with the ground's
//! own chance of meeting something. The fields of the region lie on it,
//! the near ones a short walk from the camp and the far ones most of a
//! day. Ground that has been near is marked as seen, and a field that is
//! walked into is found without paying the old diggers for the way.
//!
//! While the looter is out there they stand on the camp's level by its
//! gate, and [`World::at_camp`] says that they are not in camp. The only
//! actions are the country's own: [`Action::Cross`], [`Action::ComeIn`],
//! [`Action::AnswerRoad`] and [`Action::Bivouac`]. Everything that
//! belongs to coming home or reaching a field happens on
//! [`Action::ComeIn`], as it does for a walk taken whole
//! ([`World::travel`], for the rules' own tests and the simulated
//! campaign).
//!
//! The map is `data/country.ron` and the words `data/text/country.ron`.

use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::actor::ActorKind;
use crate::check::{self, Difficulty};
use crate::dialogue::{Dialogue, Next, Portrait, Preview, Reply, Topic};
use crate::entity::ItemKind;
use crate::geom::GridPos;
use crate::light::{self, DayPhase};
use crate::road::Trouble;
use crate::rules::Skill;
use crate::world::{Event, World};
use crate::Action;

/// A hexagon by its number: its row times the width, and its column.
pub type Hex = u16;

/// The ground of a hexagon.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    pub key: String,
    pub turns: u64,
    pub risk: u32,
    pub sight: u32,
}

/// What a name on the map belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum LabelKind {
    Region,
    Land,
    Water,
    Road,
}

/// A name set along the land.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Label {
    pub key: String,
    pub size: i32,
    pub at: [(f32, f32); 3],
    pub kind: LabelKind,
}

/// The map of `data/country.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Country {
    pub rows: Vec<String>,
    pub ground: BTreeMap<char, Ground>,
    pub night: u32,
    road: Vec<(u16, u16)>,
    pub road_turns: u64,
    pub road_risk: u32,
    camp: (u16, u16),
    /// The village on the road (`village.rs`).
    village: (u16, u16),
    camp_sight: u32,
    fields: Vec<(u16, u16)>,
    beyond: Vec<(u16, u16)>,
    pub astray: u64,
    pub followed: u64,
    pub drowned: u32,
    /// By the key of the ground: who is met there, whether by night, and in
    /// how many of a hundred meetings.
    pub meets: BTreeMap<String, Vec<(Trouble, bool, u32)>>,
    /// How many hexagons of the moor have lone cairns, least and most.
    pub lone_cairns: (u8, u8),
    pub labels: Vec<Label>,
    /// The turns from the camp to every hexagon by the quickest way.
    #[serde(skip)]
    from_camp: Vec<Option<u64>>,
}

impl Country {
    pub fn parse(source: &str) -> Result<Country, String> {
        let mut c: Country = ron::from_str(source).map_err(|e| {
            format!(
                "data/country.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        let bad = |what: &str| Err(format!("data/country.ron: {what}"));
        let width = c.rows.first().map_or(0, |r| r.len());
        if width == 0 || c.rows.iter().any(|r| r.len() != width) {
            return bad("every row has the same length");
        }
        if let Some(letter) = c
            .rows
            .iter()
            .flat_map(|r| r.chars())
            .find(|l| !c.ground.contains_key(l))
        {
            return bad(&format!("no ground is called '{letter}'"));
        }
        let mut places = vec![c.camp, c.village];
        places.extend(c.fields.iter().chain(&c.beyond));
        if places
            .iter()
            .chain(&c.road)
            .any(|(q, r)| *q as usize >= width || *r as usize >= c.rows.len())
        {
            return bad("a place lies off the map");
        }
        let n = places.len();
        places.sort();
        places.dedup();
        if places.len() != n {
            return bad("two places share a hexagon");
        }
        if c.fields.len() != crate::region::rules().fields() {
            return bad("it needs a place for each field of data/region.ron");
        }
        if !c.road.contains(&c.village) {
            return bad("the village lies on the road");
        }
        c.from_camp = c.distances(c.camp());
        if places
            .iter()
            .any(|p| c.from_camp[c.hex(*p) as usize].is_none())
        {
            return bad("a place cannot be walked to");
        }
        Ok(c)
    }

    pub fn width(&self) -> usize {
        self.rows[0].len()
    }

    pub fn height(&self) -> usize {
        self.rows.len()
    }

    pub fn hexes(&self) -> impl Iterator<Item = Hex> {
        0..(self.width() * self.height()) as Hex
    }

    pub fn hex(&self, (q, r): (u16, u16)) -> Hex {
        r * self.width() as u16 + q
    }

    /// The column and the row of a hexagon.
    pub fn place(&self, h: Hex) -> (i32, i32) {
        let w = self.width() as i32;
        (h as i32 % w, h as i32 / w)
    }

    pub fn camp(&self) -> Hex {
        self.hex(self.camp)
    }

    pub fn village(&self) -> Hex {
        self.hex(self.village)
    }

    pub fn ground(&self, h: Hex) -> &Ground {
        let (q, r) = self.place(h);
        &self.ground[&(self.rows[r as usize].as_bytes()[q as usize] as char)]
    }

    /// Whether the camp, the village or a field has its place there.
    pub fn is_place(&self, h: Hex) -> bool {
        let named = self.fields.iter().chain(&self.beyond);
        named
            .chain([&self.camp, &self.village])
            .any(|p| self.hex(*p) == h)
    }

    /// The ground round the camp that everybody knows.
    pub fn near_camp(&self) -> BTreeSet<Hex> {
        self.round(self.camp(), self.camp_sight)
    }

    pub fn on_road(&self, h: Hex) -> bool {
        self.road.iter().any(|p| self.hex(*p) == h)
    }

    /// The turns it takes to walk across a hexagon; none where nobody can.
    pub fn turns(&self, h: Hex) -> Option<u64> {
        if self.on_road(h) {
            return Some(self.road_turns);
        }
        Some(self.ground(h).turns).filter(|t| *t > 0)
    }

    /// The chance in percent of meeting something on a hexagon.
    pub fn risk(&self, h: Hex, night: bool) -> u32 {
        // Nobody is robbed among houses.
        let day = if h == self.camp() || h == self.village() {
            0
        } else if self.on_road(h) {
            self.road_risk
        } else {
            self.ground(h).risk
        };
        if night {
            day * self.night / 100
        } else {
            day
        }
    }

    /// The hexagons that share a side with one.
    pub fn beside(&self, h: Hex) -> Vec<Hex> {
        let (q, r) = self.place(h);
        let low = q & 1;
        [
            (q, r - 1),
            (q, r + 1),
            (q - 1, r - 1 + low),
            (q - 1, r + low),
            (q + 1, r - 1 + low),
            (q + 1, r + low),
        ]
        .into_iter()
        .filter(|(q, r)| {
            (0..self.width() as i32).contains(q) && (0..self.height() as i32).contains(r)
        })
        .map(|(q, r)| self.hex((q as u16, r as u16)))
        .collect()
    }

    /// Every hexagon within so many of one, itself with them.
    pub fn round(&self, h: Hex, reach: u32) -> BTreeSet<Hex> {
        let mut all = BTreeSet::from([h]);
        for _ in 0..reach {
            for at in all.clone() {
                all.extend(self.beside(at));
            }
        }
        all
    }

    /// From the middle of one hexagon to the middle of the next: half of
    /// each, so a way is as long back as it was out.
    pub fn stretch(&self, from: Hex, to: Hex) -> Option<u64> {
        self.stretch_at(from, to, |_| 100)
    }

    /// The same for somebody who takes so many percent of a walker's time
    /// over a hexagon.
    pub fn stretch_at(&self, from: Hex, to: Hex, pace: impl Fn(Hex) -> u32) -> Option<u64> {
        let half = |h: Hex| Some(self.turns(h)? * pace(h) as u64);
        Some((half(from)? + half(to)?) / 200)
    }

    /// The turns of the quickest way on foot, at such a pace.
    pub fn paced(&self, from: Hex, to: Hex, pace: impl Fn(Hex) -> u32) -> Option<u64> {
        let (way, _) = self.route(from, to)?;
        let mut at = from;
        let mut turns = 0;
        for next in way {
            turns += self.stretch_at(at, next, &pace)?;
            at = next;
        }
        Some(turns)
    }

    fn search(&self, from: Hex) -> (Vec<Option<u64>>, Vec<Hex>) {
        let n = self.width() * self.height();
        let (mut best, mut before) = (vec![None; n], vec![from; n]);
        best[from as usize] = Some(0);
        let mut open = BinaryHeap::from([(std::cmp::Reverse(0u64), from)]);
        while let Some((std::cmp::Reverse(gone), at)) = open.pop() {
            if best[at as usize].is_some_and(|b| b < gone) {
                continue;
            }
            for next in self.beside(at) {
                let Some(step) = self.stretch(at, next) else {
                    continue;
                };
                let far = gone + step;
                if best[next as usize].is_none_or(|b| far < b) {
                    best[next as usize] = Some(far);
                    before[next as usize] = at;
                    open.push((std::cmp::Reverse(far), next));
                }
            }
        }
        (best, before)
    }

    fn distances(&self, from: Hex) -> Vec<Option<u64>> {
        self.search(from).0
    }

    /// The quickest way from one hexagon to another: every hexagon after
    /// the first, and the turns it takes.
    pub fn route(&self, from: Hex, to: Hex) -> Option<(Vec<Hex>, u64)> {
        let (best, before) = self.search(from);
        let turns = (*best.get(to as usize)?)?;
        let mut way = Vec::new();
        let mut at = to;
        while at != from {
            way.push(at);
            at = before[at as usize];
        }
        way.reverse();
        Some((way, turns))
    }

    /// The turns from the camp to a hexagon.
    pub fn from_camp(&self, h: Hex) -> Option<u64> {
        self.from_camp.get(h as usize).copied().flatten()
    }

    /// Where a field of the region lies. The fields past the far ring
    /// have places of their own, and when those run out they take the
    /// farthest ground nothing lies on.
    pub fn field(&self, slot: usize) -> Hex {
        if let Some(at) = self.fields.iter().chain(&self.beyond).nth(slot) {
            return self.hex(*at);
        }
        let mut free: Vec<Hex> = self
            .hexes()
            .filter(|h| *h != self.camp() && !self.on_road(*h) && self.from_camp(*h).is_some())
            .filter(|h| {
                !self
                    .fields
                    .iter()
                    .chain(&self.beyond)
                    .any(|p| self.hex(*p) == *h)
            })
            .collect();
        free.sort_by_key(|h| (std::cmp::Reverse(self.from_camp(*h)), *h));
        let n = slot - self.fields.len() - self.beyond.len();
        free[n % free.len()]
    }
}

/// The words of `data/text/country.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountryText {
    pub ground: BTreeMap<String, (String, String)>,
    /// What a looter could live on, by the key of the ground.
    pub yields: BTreeMap<String, String>,
    pub found_here: String,
    pub beasts: BTreeMap<ActorKind, String>,
    pub on_road: String,
    pub camp_note: String,
    pub village: String,
    pub village_note: String,
    pub unknown: String,
    pub unknown_note: String,
    pub labels: BTreeMap<String, String>,
    pub abroad: String,
    pub no_crossing: String,
    /// Out of the camp on foot, past its last tents.
    pub past_the_tents: String,
    pub not_beside: String,
    pub not_here: String,
    pub home_first: String,
    pub found: String,
    /// One lone cairn, two of them, more.
    pub cairns: Vec<String>,
    pub cairns_note: String,
    /// On coming down onto each kind of ground.
    pub down: BTreeMap<String, String>,
    pub look: String,
    pub enter_village: String,
    pub from_above: String,
    pub to_map: String,
    pub exit_field: String,
    pub mound: String,
    pub bearing: String,
    pub back: String,
    pub camp_made: String,
    pub camp_broken: String,
    pub home_again: String,
    pub met: BTreeMap<String, (String, String)>,
    pub asks: BTreeMap<String, String>,
    pub ends: BTreeMap<String, String>,
    pub title: String,
    pub journal: String,
    pub here: String,
    pub wild: String,
    pub cross: String,
    pub walk: String,
    pub by_day: String,
    pub by_night: String,
    pub none: String,
    pub no_boat: String,
    pub travel: String,
    pub enter_camp: String,
    pub enter_field: String,
    pub rest: String,
    pub walking: String,
    pub whole: String,
    pub keys: String,
    pub keys_abroad: String,
    /// The same with a horse or a mule along.
    pub keys_mounted: String,
    pub known: String,
    pub after: String,
}

impl CountryText {
    pub fn parse(source: &str) -> Result<CountryText, String> {
        // Names stand in the source as keys, and none holds a quote.
        let t: CountryText = ron::from_str(&crate::text::fill(source)).map_err(|e| {
            format!(
                "data/text/country.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        for t in [&t.met, &t.ground] {
            if t.values().any(|(a, b)| a.is_empty() || b.is_empty()) {
                return Err("data/text/country.ron: a line is empty".into());
            }
        }
        if t.cairns.is_empty() || t.exit_field.trim().is_empty() || map_needs(&t) {
            return Err("data/text/country.ron: the open country wants a line".into());
        }
        Ok(t)
    }
}

fn map_needs(t: &CountryText) -> bool {
    t.ground
        .keys()
        .any(|k| k != "mere" && t.down.get(k).is_none_or(|l| l.is_empty()))
}

static MAP: OnceLock<Country> = OnceLock::new();
static WORDS: OnceLock<CountryText> = OnceLock::new();

pub(crate) fn load<T>(name: &str, built_in: &str, parse: fn(&str) -> Result<T, String>) -> T {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../")
        .join(name);
    let loaded = if cfg!(debug_assertions) && file.exists() {
        match std::fs::read_to_string(&file) {
            Ok(source) => parse(&source),
            Err(e) => Err(format!("{name}: {e}")),
        }
    } else {
        parse(built_in)
    };
    loaded.unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
}

pub fn map() -> &'static Country {
    MAP.get_or_init(|| {
        load(
            "data/country.ron",
            include_str!("../../../data/country.ron"),
            Country::parse,
        )
    })
}

pub fn words() -> &'static CountryText {
    WORDS.get_or_init(|| {
        load(
            "data/text/country.ron",
            include_str!("../../../data/text/country.ron"),
            CountryText::parse,
        )
    })
}

/// What the looter has met and not yet answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Met {
    pub trouble: Trouble,
    pub night: bool,
}

/// The looter in the country.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Abroad {
    /// The hexagon they stand on, out of camp and field.
    pub(crate) at: Option<Hex>,
    /// They set out from the camp, not from a field.
    pub(crate) from_camp: bool,
    /// Turns on foot since they set out.
    pub(crate) walked: u64,
    pub(crate) met: Option<Met>,
    /// The ground that has been near, by hexagon. It goes with the camp.
    pub(crate) seen: BTreeSet<Hex>,
}

/// How far off they are, least and most, when it comes to blows.
const STAND: (i32, i32) = (5, 8);

/// What can be said or done about an encounter, and what it rolls.
type Ask = (&'static str, Option<Skill>);

impl Trouble {
    fn key(self) -> &'static str {
        match self {
            Self::Footpads => "footpads",
            Self::Lost => "lost",
            Self::Fellow => "fellow",
            Self::Dogs => "dogs",
            Self::Dropped => "dropped",
            Self::Dead => "dead",
            Self::CorpseLight => "light",
            Self::Burners => "burners",
            Self::Drover => "drover",
            Self::Fisher => "fisher",
            Self::Pack => "pack",
            Self::Shepherd => "shepherd",
            Self::Stags => "stags",
            Self::Gatherer => "gatherer",
            Self::Chain => "chain",
            Self::Bearers => "bearers",
            Self::Hurt => "hurt",
            Self::Peddler => "peddler",
            Self::Procession => "procession",
            Self::Fire => "fire",
        }
    }

    /// Its picture in godot/art/portraits. A dropped purse has no page.
    pub fn picture(self) -> String {
        format!("road_{}", self.key())
    }

    fn asks(self) -> &'static [Ask] {
        match self {
            Self::Footpads => &[
                ("stare", Some(Skill::Guts)),
                ("pay", None),
                ("run", Some(Skill::Dodge)),
                ("fight", None),
            ],
            Self::Lost => &[("read", Some(Skill::Lore)), ("back", None)],
            Self::Fellow => &[("stop", Some(Skill::Empathy)), ("pass", None)],
            Self::Dogs => &[("stone", Some(Skill::Dodge)), ("ration", None)],
            Self::Dropped => &[],
            Self::Burners => &[("sit", Some(Skill::Empathy)), ("pass", None)],
            Self::Drover => &[("turn", Some(Skill::Might)), ("pass", None)],
            Self::Fisher => &[("water", Some(Skill::Lore)), ("pass", None)],
            Self::Shepherd => &[("ewe", Some(Skill::Detection)), ("pass", None)],
            Self::Stags => &[("watch", Some(Skill::Stealth)), ("wait", None)],
            Self::Gatherer => &[("plants", Some(Skill::Healing)), ("pass", None)],
            Self::Pack => &[
                ("shout", Some(Skill::Guts)),
                ("torch", Some(Skill::Guts)),
                ("meat", None),
                ("fight", None),
            ],
            Self::Dead => &[
                ("still", Some(Skill::Guts)),
                ("round", Some(Skill::Stealth)),
                ("fight", None),
            ],
            Self::Chain => &[
                ("open", None),
                ("talk", Some(Skill::Bargain)),
                ("skirt", Some(Skill::Stealth)),
            ],
            Self::Bearers => &[
                ("carry", Some(Skill::Might)),
                ("who", Some(Skill::Empathy)),
                ("pass", None),
            ],
            Self::Hurt => &[
                ("bind", Some(Skill::Healing)),
                ("rob", None),
                ("pass", None),
            ],
            Self::Peddler => &[
                ("news", Some(Skill::Bargain)),
                ("torches", None),
                ("bandages", None),
                ("pass", None),
            ],
            Self::Procession => &[
                ("lie", Some(Skill::Guts)),
                ("kneel", Some(Skill::Lore)),
                ("behind", Some(Skill::Stealth)),
            ],
            Self::Fire => &[
                ("fireside", Some(Skill::Empathy)),
                ("spy", Some(Skill::Stealth)),
                ("pass", None),
            ],
            Self::CorpseLight => &[
                ("away", Some(Skill::Guts)),
                ("follow", Some(Skill::Detection)),
            ],
        }
    }

    /// How hard its checks are: the kind ones are the same at any hour,
    /// and a light is never easy to keep in sight.
    pub(crate) fn difficulty(self, answer: &str, night: bool) -> Difficulty {
        match self {
            Self::CorpseLight if answer == "follow" => Difficulty::Hard,
            Self::Pack if answer == "torch" => Difficulty::Easy,
            Self::Fellow
            | Self::CorpseLight
            | Self::Burners
            | Self::Drover
            | Self::Fisher
            | Self::Shepherd
            | Self::Stags
            | Self::Gatherer
            | Self::Chain
            | Self::Bearers
            | Self::Hurt
            | Self::Peddler
            | Self::Fire => Difficulty::Standard,
            _ if night => Difficulty::Hard,
            _ => Difficulty::Standard,
        }
    }
}

fn say(events: &mut Vec<Event>, line: &str) {
    events.push(Event::Message(line.into()));
}

impl World {
    /// The hexagon the looter stands on, if they are out in the country.
    pub fn abroad(&self) -> Option<Hex> {
        self.country.at
    }

    /// Why a walk to a field cannot end in it, if it cannot: asked before
    /// the looter sets out, so that nobody walks a day for nothing.
    pub fn no_way_into(&self, slot: usize) -> Option<String> {
        let region = self.region.as_ref()?;
        let stays = if self.abroad().is_some() {
            self.country.from_camp
        } else {
            self.at_camp()
        };
        if slot == region.here {
            None
        } else if !stays {
            Some(words().home_first.clone())
        } else if self.abroad().is_none() {
            self.cannot_leave(slot)
        } else {
            None
        }
    }

    /// Where on the map the looter is: out in the country, in camp, or in
    /// the field in hand.
    pub fn country_here(&self) -> Hex {
        if let Some(at) = self.country.at {
            return at;
        }
        if let Some(h) = self.wild.ground.filter(|_| !self.at_camp()) {
            return h;
        }
        match &self.region {
            Some(r) if !self.at_camp() => map().field(r.here),
            _ => map().camp(),
        }
    }

    /// The field that lies on a hexagon, known or not.
    pub fn field_on(&self, h: Hex) -> Option<usize> {
        let n = self.region.as_ref()?.slots.len();
        (0..n).find(|slot| map().field(*slot) == h)
    }

    /// Whether the looter has been near enough to a hexagon to know what
    /// stands on it.
    pub fn country_seen(&self, h: Hex) -> bool {
        let m = map();
        // The camp's eggs come from the village: anybody can say where it is.
        h == map().village()
            || self.country.seen.contains(&h)
            || m.round(m.camp(), m.camp_sight).contains(&h)
            || self
                .field_on(h)
                .is_some_and(|n| self.region.as_ref().is_some_and(|r| r.slots[n].known))
    }

    /// Whether the middle of the next stretch is walked in the dark.
    pub fn country_night(&self) -> bool {
        light::day_phase(self.turn()) == DayPhase::Night
    }

    /// Whether an encounter waits for an answer.
    pub fn road_waits(&self) -> bool {
        self.country.met.is_some()
    }

    pub(crate) fn look_round(&mut self, h: Hex, events: &mut Vec<Event>) {
        let m = map();
        self.country.seen.extend(m.round(h, m.ground(h).sight));
        self.look_for_cairns(h, events);
        self.look_for_tombs(h, events);
        self.look_for_landmarks(h, events);
        self.look_for_homes(h, events);
        self.look_for_delves(h, events);
        if let Some(n) = self.field_on(h) {
            if self.learn_field(n).is_some() {
                let slot = &self.region.as_ref().expect("a region").slots[n];
                say(
                    events,
                    &words()
                        .found
                        .replace("{name}", &slot.name)
                        .replace("{kind}", &slot.kind().to_lowercase()),
                );
            }
        }
    }

    /// Keep the map button visible even out on the rim of this hex.
    pub fn first_field_surface(&self) -> bool {
        self.player().pos.level == crate::field::SURFACE && self.starter_field()
    }

    /// Among the mounds, use the country departure rules. The surrounding
    /// open ground has its own walk back to the middle of the hex.
    pub fn on_first_cairns(&self) -> bool {
        self.first_field_surface() && !self.on_open_land(self.player().pos)
    }

    /// Whether an action is one of the country's own.
    pub(crate) fn is_country(action: Action) -> bool {
        matches!(
            action,
            Action::Cross(_)
                | Action::LeaveCairns
                | Action::ComeIn
                | Action::AnswerRoad(_)
                | Action::Bivouac
                | Action::Forage
        )
    }

    /// Carries out what the looter does out in the country. The time it
    /// takes goes by here.
    pub(crate) fn country_act(&mut self, action: Action, events: &mut Vec<Event>) {
        if let Some(met) = self.country.met {
            match action {
                Action::AnswerRoad(n) => self.answer_road(met, n as usize, events),
                _ => events.push(Event::Dialogue(Topic::Road)),
            }
            return;
        }
        match action {
            Action::Cross(to) => self.cross(to, events),
            Action::LeaveCairns => {
                if !self.on_first_cairns() {
                    events.push(Event::Blocked);
                } else if self.set_out(events) {
                    self.refresh_sight();
                }
            }
            Action::ComeIn => self.come_in(events),
            Action::Bivouac if self.country.at.is_some() => self.bivouac(events),
            Action::Forage if self.country.at.is_some() => self.forage(events),
            Action::Beast(act) if self.country.at.is_some() => {
                self.beast_act(act, events);
            }
            _ if self.country.at.is_some() => say(events, &words().abroad),
            _ => events.push(Event::Blocked),
        }
    }

    /// From the first field or a signpost out into the country.
    fn set_out(&mut self, events: &mut Vec<Event>) -> bool {
        let first = self.on_first_cairns();
        if self.region.is_none() || self.camp.gate.is_none() || !(first || self.by_signpost()) {
            say(events, "The trail begins at the signpost.");
            return false;
        }
        if let Some(topic) = self.goods_question() {
            events.push(Event::Dialogue(topic));
            return false;
        }
        if let Some(why) = self.cannot_walk() {
            say(events, &why);
            return false;
        }
        let (here, camp) = (self.country_here(), self.at_camp());
        self.beasts_gather(events);
        self.mount_for_the_road(events);
        self.put_out_lights();
        if let Some(gate) = self.camp.gate {
            self.player_mut().pos = gate;
        }
        self.country.at = Some(here);
        self.beasts_settle(1, events);
        self.country.from_camp = camp;
        self.country.walked = 0;
        self.set_on_trail(true);
        true
    }

    /// Walks one stretch, to a hexagon beside this one.
    fn cross(&mut self, to: Hex, events: &mut Vec<Event>) {
        let m = map();
        if to as usize >= m.width() * m.height() {
            events.push(Event::Blocked);
            return;
        }
        let from = self.country_here();
        if !m.beside(from).contains(&to) {
            say(events, &words().not_beside);
            return;
        }
        if m.stretch(from, to).is_none() {
            say(events, &words().no_crossing);
            return;
        }
        if self.country.at.is_none() && !self.set_out(events) {
            return;
        }
        // As they go now: up in the saddle since the gate, it may be.
        let turns = self.stretch(from, to).unwrap_or(0);
        self.pass_on_foot(turns, events);
        if self.over.is_some() {
            return;
        }
        self.country.at = Some(to);
        self.look_round(to, events);
        self.risk_here(100, events);
    }

    fn pass_on_foot(&mut self, turns: u64, events: &mut Vec<Event>) {
        self.country.walked += turns;
        self.skip(turns, events);
    }

    /// The ground's one roll for an encounter, at a share of its chance.
    pub(crate) fn risk_here(&mut self, percent: u32, events: &mut Vec<Event>) {
        let on_foot = self
            .hexagon()
            .filter(|_| self.on_open_land(self.player().pos));
        let at = self.country.at.or(on_foot);
        let Some(at) = at.filter(|_| !self.no_wandering) else {
            return;
        };
        let night = self.country_night();
        let chance = map().risk(at, night) * percent / 100;
        if chance == 0 || self.play_rng.range(1, 100) as u32 > chance {
            return;
        }
        let roll = self.play_rng.range(1, 6);
        let mut trouble = Trouble::from_d6(roll, night);
        // The bog keeps its lights by day as well.
        if trouble == Trouble::Dropped && map().ground(at).key == "marsh" {
            trouble = Trouble::CorpseLight;
        }
        // Some meetings keep to their own ground, and the road has its own.
        let key = if map().on_road(at) {
            "road"
        } else {
            &map().ground(at).key
        };
        let own = map().meets.get(key);
        for &(who, by_night, share) in own.into_iter().flatten() {
            if by_night == night && self.play_rng.percent(share) {
                trouble = who;
                break;
            }
        }
        self.meet_abroad(trouble, night, events);
    }

    /// Something stands in the way. A purse is only picked up; anything
    /// else waits for an answer.
    pub(crate) fn meet_abroad(&mut self, trouble: Trouble, night: bool, events: &mut Vec<Event>) {
        if trouble == Trouble::Dropped {
            let mut none = 0;
            self.meet_on_trail(trouble, night, &mut none, events);
            return;
        }
        say(events, trouble.meeting());
        self.country.met = Some(Met { trouble, night });
        events.push(Event::Dialogue(Topic::Road));
    }

    /// Why an answer is not to be had now, if it is not.
    fn ask_barred(&self, ask: &str) -> bool {
        match ask {
            "pay" => self.road_toll() == 0,
            "ration" => self.road_ration().is_none(),
            "torch" => self.count_flames() == 0,
            "meat" => self.wolf_meat().is_none(),
            "torches" => self.funds() < crate::road::rules().torches * 10,
            "bandages" => self.funds() < crate::road::rules().bandages * 10,
            "fight" => !self.can_stand_here(),
            _ => false,
        }
    }

    fn road_ration(&self) -> Option<crate::ItemId> {
        self.carried_items()
            .into_iter()
            .find(|i| self.item(*i).kind == ItemKind::Rations)
    }

    /// Torches in the pack, and anything alight in the hand.
    fn count_flames(&self) -> u32 {
        self.carried_count(ItemKind::Torch) + u32::from(self.carried_light().is_some())
    }

    /// What a pack would rather have than the looter.
    fn wolf_meat(&self) -> Option<ItemKind> {
        [ItemKind::RawMeat, ItemKind::RawFish, ItemKind::RoastMeat]
            .into_iter()
            .find(|k| self.carried_count(*k) > 0)
    }

    pub(crate) fn drop_meat_for_wolves(&mut self) {
        if let Some(kind) = self.wolf_meat() {
            self.spend(kind, 1);
        }
    }

    /// The page of what stands in the way.
    pub(crate) fn road_page(&self) -> Option<Dialogue> {
        let Met { trouble, night } = self.country.met?;
        let t = words();
        let (name, place) = t.met.get(trouble.key())?.clone();
        let character = &self.player().character;
        let modifiers = self.trail_modifiers();
        let replies = trouble
            .asks()
            .iter()
            .enumerate()
            .map(|(n, (key, skill))| {
                let difficulty = trouble.difficulty(key, night);
                Reply {
                    words: t
                        .asks
                        .get(*key)
                        .cloned()
                        .unwrap_or_default()
                        .replace("{silver}", &crate::camp::silver(self.road_toll()))
                        .replace("{share}", &crate::camp::silver(self.kings_share()))
                        .replace("{torches}", &crate::road::rules().torches.to_string())
                        .replace("{bandages}", &crate::road::rules().bandages.to_string()),
                    check: skill.map(|skill| Preview {
                        label: skill.name(),
                        skill,
                        difficulty,
                        chance: check::chance(character, skill, difficulty, &modifiers),
                        modifier: check::standing_modifiers(character, skill)
                            .iter()
                            .chain(&modifiers)
                            .map(|m| m.value)
                            .sum(),
                    }),
                    next: if self.ask_barred(key) {
                        Next::Unavailable
                    } else {
                        Next::Act(Action::AnswerRoad(n as u8))
                    },
                }
            })
            .collect();
        Some(Dialogue {
            name,
            place,
            portrait: Portrait::Road(trouble),
            line: trouble.meeting().to_string(),
            replies,
            detail: String::new(),
        })
    }

    fn answer_road(&mut self, met: Met, n: usize, events: &mut Vec<Event>) {
        let Some((key, _)) = met.trouble.asks().get(n) else {
            events.push(Event::Blocked);
            return;
        };
        if self.ask_barred(key) {
            events.push(Event::Blocked);
            return;
        }
        self.country.met = None;
        let mut turns = map().astray;
        let whole = turns;
        self.settle_trouble(met.trouble, key, met.night, &mut turns, events);
        if turns > whole && self.over.is_none() {
            self.pass_on_foot(turns - whole, events);
        }
    }

    /// Whether there is ground under the looter to stand and fight on: out
    /// on it already, or a hexagon that can be gone down onto.
    fn can_stand_here(&self) -> bool {
        self.on_open_land(self.player().pos) && self.country.at.is_none()
            || self
                .country
                .at
                .is_some_and(|h| crate::wild::ground_shut(self, h).is_none())
    }

    /// The looter does not give way. On the ground of the hexagon it comes
    /// to blows then and there; from the map they are set down on it first
    /// ([`crate::wild::take_stand`]).
    pub(crate) fn stand_ground(&mut self, trouble: Trouble, events: &mut Vec<Event>) {
        if self.country.at.is_some() {
            say(events, &words().ends["stand"]);
            events.push(Event::Stand(trouble));
            return;
        }
        let line = match trouble {
            Trouble::Footpads => "stand_footpads",
            Trouble::Pack => "stand_pack",
            _ => "stand_dead",
        };
        say(events, &words().ends[line]);
        let (kind, few, many) = match trouble {
            Trouble::Footpads => (ActorKind::RivalLooter, 2, 3),
            Trouble::Pack => (ActorKind::Wolf, 2, 3),
            _ if self.play_rng.percent(65) => (ActorKind::BoneWalker, 1, 2),
            _ => (ActorKind::Shambler, 1, 1),
        };
        let many = self.play_rng.range(few, many) as usize;
        let here = self.player().pos;
        let from = |w: &World, near: i32, far: i32| -> Vec<GridPos> {
            (-far..=far)
                .flat_map(|dy| (-far..=far).map(move |dx| here.offset(dx, dy)))
                .filter(|p| {
                    p.distance(here) as i32 >= near
                        && w.on_open_land(*p)
                        && w.creature_can_enter(*p)
                        && w.in_plain_view(*p, here)
                })
                .collect()
        };
        let mut places = from(self, STAND.0, STAND.1);
        if places.is_empty() {
            places = from(self, 2, STAND.1);
        }
        if places.is_empty() {
            return;
        }
        let at = self.play_rng.choose(&places);
        let mut came = Vec::new();
        self.muster(at, many, kind, &mut came);
        if trouble == Trouble::Footpads {
            if let Some(g) = self.form_gang(&came) {
                self.set_gang_mood(g, crate::faction::Mood::Hostile);
                self.make_foes(g, events);
            }
        } else {
            for id in came {
                self.start_hunting(id, true, events);
            }
        }
        self.refresh_sight();
    }

    /// Sleeps out until the dawn, if nothing comes in the night.
    fn bivouac(&mut self, events: &mut Vec<Event>) {
        let before = events.len();
        self.risk_here(100, events);
        if self.country.met.is_some() {
            events.insert(before, Event::Message(words().camp_broken.clone()));
            return;
        }
        say(events, &words().camp_made);
        self.sleep(1, events);
        if self.over.is_none() {
            self.player_mut().stamina = self.player().stamina_max();
        }
    }

    /// Goes in at the camp's gate or among the mounds of the field in
    /// hand. The way into another field is [`crate::region::move_field`].
    pub(crate) fn come_in(&mut self, events: &mut Vec<Event>) {
        let Some(at) = self.country.at else {
            events.push(Event::Blocked);
            return;
        };
        let (walked, from_camp) = (self.country.walked, self.country.from_camp);
        if at == map().camp() {
            self.leave_country();
            if from_camp {
                self.beasts_arrive(events);
                // Out for a walk and back: nobody keeps count of that.
                say(
                    events,
                    &words()
                        .home_again
                        .replace("{clock}", &crate::road::clock(self.turn()))
                        .replace("{duration}", &crate::road::duration(walked)),
                );
                self.refresh_sight();
            } else {
                self.arrive_at_camp(walked, events);
            }
            return;
        }
        let here = self.region.as_ref().map(|r| r.here);
        match self.field_on(at) {
            Some(n) if Some(n) == here => {
                let Some(trailhead) = self.camp.trailhead else {
                    return;
                };
                self.leave_country();
                self.player_mut().pos = trailhead;
                if from_camp {
                    self.arrive_in_field(walked, events);
                } else {
                    // Back among the mounds they were digging an hour ago.
                    self.beasts_arrive(events);
                    if n == 0 {
                        self.company_closes_up();
                    }
                    say(events, &self.field_arrival(walked));
                    events.push(Event::Travelled { to_camp: false });
                    self.refresh_sight();
                }
            }
            Some(n) => {
                let why = self
                    .cannot_leave(n)
                    .unwrap_or_else(|| words().not_here.clone());
                say(events, &why);
            }
            None => say(events, &words().not_here),
        }
    }

    pub(crate) fn leave_country(&mut self) {
        self.country.at = None;
        self.country.walked = 0;
        self.country.met = None;
        self.set_on_trail(false);
    }

    /// The country for the test scripts. "meet N": the Nth trouble by day
    /// or, from 7, by night; "quiet": no more of them on their own.
    pub fn qa_country(&mut self, what: &str) -> Vec<Event> {
        let mut events = Vec::new();
        if what == "quiet" {
            self.no_wandering = true;
        }
        if let Some(n) = what
            .strip_prefix("meet ")
            .and_then(|n| n.parse::<i32>().ok())
        {
            // From 13 on, those who keep to their own ground.
            let own = match n {
                13 => Some(Trouble::Burners),
                14 => Some(Trouble::Drover),
                15 => Some(Trouble::Fisher),
                16 => Some(Trouble::Pack),
                17 => Some(Trouble::Shepherd),
                18 => Some(Trouble::Stags),
                19 => Some(Trouble::Gatherer),
                20 => Some(Trouble::Chain),
                21 => Some(Trouble::Bearers),
                22 => Some(Trouble::Hurt),
                23 => Some(Trouble::Peddler),
                24 => Some(Trouble::Procession),
                25 => Some(Trouble::Fire),
                _ => None,
            };
            let night = n > 6 && (n < 13 || matches!(n, 16 | 24 | 25));
            let trouble =
                own.unwrap_or_else(|| Trouble::from_d6(if night { n - 6 } else { n }, night));
            if self.country.at.is_some() || self.on_open_land(self.player().pos) {
                self.meet_abroad(trouble, night, &mut events);
            }
        }
        events
    }

    pub fn country_line(&self) -> String {
        let (q, r) = map().place(self.country_here());
        format!(
            "at {q},{r} abroad {} walked {} seen {} met {}",
            self.country.at.is_some(),
            self.country.walked,
            self.country.seen.len(),
            self.country.met.map_or("none", |m| m.trouble.key()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background::Background;
    use crate::region::{move_field, MemoryShelf};

    fn start(seed: u64) -> World {
        let b = Background::Thief;
        let mut w = World::new_region_game(seed, "Ansa", b.character(), Some(b), &mut |_| {});
        w.no_wandering = true;
        w
    }

    fn in_camp(seed: u64) -> World {
        let mut w = start(seed);
        if !w.at_camp() {
            w.travel(&mut Vec::new());
        }
        w.player_mut().pos = w.camp.gate.unwrap();
        w
    }

    /// Walks the whole way, and answers what is met with the first answer.
    fn walk(w: &mut World, to: Hex) -> Vec<Event> {
        let (way, _) = map().route(w.country_here(), to).expect("a way");
        let mut all = Vec::new();
        for h in way {
            all.extend(w.perform(Action::Cross(h)));
            while w.road_waits() {
                all.extend(w.perform(Action::AnswerRoad(0)));
            }
        }
        all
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
    fn the_map_loads_and_every_field_is_as_far_as_its_ring() {
        let m = map();
        assert_eq!((m.width(), m.height()), (26, 12));
        let mut slot = 0;
        let mut average = Vec::new();
        for ring in &crate::region::rules().rings {
            let far: Vec<u64> = (0..ring.fields.len())
                .map(|i| m.from_camp(m.field(slot + i)).unwrap())
                .collect();
            slot += far.len();
            if !far.is_empty() {
                average.push(far.iter().sum::<u64>() / far.len() as u64);
            }
        }
        assert_eq!(
            m.from_camp(m.field(0)),
            Some(720),
            "the first is two hours off"
        );
        assert!((720..=1400).contains(&average[0]), "{average:?}");
        assert!((2400..=3000).contains(&average[1]), "{average:?}");
        assert!((5400..=7000).contains(&average[2]), "{average:?}");
        // Past the last place beyond, the ground nothing lies on.
        let mut places: Vec<Hex> = (0..60).map(|n| m.field(n)).collect();
        places.sort();
        places.dedup();
        assert_eq!(places.len(), 60);
        assert!(!places.contains(&m.camp()));
    }

    #[test]
    fn every_word_the_map_needs_is_there() {
        let (m, t) = (map(), words());
        for g in m.ground.values() {
            assert!(t.ground.contains_key(&g.key), "{}", g.key);
            assert!(t.yields.contains_key(&g.key) || g.turns == 0, "{}", g.key);
        }
        for l in &m.labels {
            assert!(t.labels.contains_key(&l.key), "{}", l.key);
            assert!(!t.labels[&l.key].contains('['), "{}", t.labels[&l.key]);
        }
        for trouble in [
            Trouble::Footpads,
            Trouble::Lost,
            Trouble::Fellow,
            Trouble::Dogs,
            Trouble::Dead,
            Trouble::CorpseLight,
            Trouble::Burners,
            Trouble::Drover,
            Trouble::Fisher,
            Trouble::Pack,
            Trouble::Shepherd,
            Trouble::Stags,
            Trouble::Gatherer,
            Trouble::Chain,
            Trouble::Bearers,
            Trouble::Hurt,
            Trouble::Peddler,
            Trouble::Procession,
            Trouble::Fire,
        ] {
            assert!(t.met.contains_key(trouble.key()));
            assert!(trouble.asks().len() >= 2);
            for (key, _) in trouble.asks() {
                assert!(t.asks.contains_key(*key), "{key}");
            }
        }
    }

    #[test]
    fn a_way_is_as_long_back_as_out_and_goes_round_the_water() {
        let m = map();
        for slot in 0..20 {
            let to = m.field(slot);
            let (way, turns) = m.route(m.camp(), to).unwrap();
            assert_eq!(m.route(to, m.camp()).unwrap().1, turns);
            assert!(way.iter().all(|h| m.turns(*h).is_some()));
            let mut at = m.camp();
            for h in way {
                assert!(m.beside(at).contains(&h));
                assert!(m.beside(h).contains(&at));
                at = h;
            }
        }
    }

    #[test]
    fn a_looter_walks_out_a_stretch_at_a_time_and_goes_into_the_field() {
        let mut w = in_camp(7);
        let (turn, visit) = (w.turn(), w.camp.visit);
        let to = map().field(0);
        walk(&mut w, to);
        assert_eq!(w.turn() - turn, 720);
        assert_eq!(w.abroad(), Some(to));
        assert!(!w.at_camp());
        // Nothing else can be done out here.
        let events = w.perform(Action::Wait);
        assert_eq!(said(&events), words().abroad);
        assert_eq!(w.turn() - turn, 720);
        // It is kept in a save.
        let kept: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        assert_eq!(kept.country, w.country);
        let events = w.perform(Action::ComeIn);
        assert!(events.contains(&Event::Travelled { to_camp: false }));
        assert!(w.abroad().is_none() && !w.at_camp());
        assert_eq!(w.player().pos, w.camp.trailhead.unwrap());
        // And home the same way.
        walk(&mut w, map().camp());
        assert_eq!(w.camp.visit, visit, "not home before the gate");
        let events = w.perform(Action::ComeIn);
        assert!(events.contains(&Event::Travelled { to_camp: true }));
        assert!(w.at_camp());
        assert_eq!(w.camp.visit, visit + 1);
        assert_eq!(w.turn() - turn, 1440);
    }

    #[test]
    fn the_first_cairns_open_the_map_from_a_mound_and_keep_the_same_trip() {
        let mut w = start(7);
        let m = map();
        let trail = w.trailhead().unwrap();
        let mound = w
            .mounds()
            .iter()
            .map(|(p, _)| *p)
            .max_by_key(|p| p.distance(trail))
            .unwrap();
        let at = crate::Dir8::ALL
            .into_iter()
            .map(|d| mound.offset(d.delta().0, d.delta().1))
            .find(|p| w.is_passable(*p) && w.actor_at(*p).is_none())
            .unwrap();
        w.player_mut().pos = at;
        w.refresh_sight();
        assert!(w.on_first_cairns() && !w.by_signpost() && at.distance(trail) > 10);
        assert!(w.is_passable(trail) && !w.creature_can_enter(trail));
        let hand = w.new_hand("Orr".into(), crate::hire::Trade::Porter, 0);
        w.hire.hands[hand].lot = crate::hire::Lot::Out;
        assert!(w.muster_hand(hand) && w.hand_within(hand, 5));
        let before = (w.turn(), w.camp.visit, w.carried_items());
        let mut replay = crate::save::Replay::new(&w);
        replay.actions.push(Action::LeaveCairns);
        w.perform(Action::LeaveCairns);
        assert!(w == replay.run());
        assert_eq!(w.abroad(), Some(m.field(0)));
        assert!(!w.at_camp() && !w.on_first_cairns() && !w.country.from_camp);
        assert_eq!((w.turn(), w.camp.visit, w.carried_items()), before);
        let mut same: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        same.perform(Action::ComeIn);
        assert!(same.on_first_cairns());
        assert_eq!(same.player().pos, trail);
        assert!(same.hand_within(hand, 5));
        assert_eq!(same.hire.hands[hand].trips, 0);
        assert_eq!(same.mounds(), w.mounds());
        assert_eq!(same.camp.visit, before.1);
        walk(&mut w, m.camp());
        assert_eq!(w.camp.visit, before.1);
        w.perform(Action::ComeIn);
        assert!(w.at_camp());
        assert_eq!(w.camp.visit, before.1 + 1);
        assert_eq!(w.turn(), before.0 + m.from_camp(m.field(0)).unwrap());
    }

    #[test]
    fn leaving_the_cairns_respects_danger_depth_and_other_fields() {
        use crate::spells::{Aim, Power, Spell};
        let mut w = start(7);
        let trail = w.trailhead().unwrap();
        let denied = |w: &mut World| {
            let before = (w.turn(), w.player().pos, w.camp.visit);
            let result = w.perform(Action::LeaveCairns);
            assert!(result.contains(&Event::Blocked) || !said(&result).is_empty());
            assert_eq!(w.abroad(), None);
            assert_eq!((w.turn(), w.player().pos, w.camp.visit), before);
        };
        w.fight_on = true;
        denied(&mut w);
        w.fight_on = false;
        for (spell, power) in [
            (Spell::GraspOfTheGrave, Power::Reversed),
            (Spell::BorrowedEyes, Power::Normal),
        ] {
            let mut bound = w.clone();
            bound.necro_cast(spell, Aim::new(trail), power, &mut Vec::new());
            denied(&mut bound);
        }
        w.player_mut().pos = crate::GridPos::new(crate::field::CRYPTS, trail.x, trail.y);
        denied(&mut w);
        w.player_mut().pos = trail;
        w.region.as_mut().unwrap().here = 1;
        denied(&mut w);
        let mut camp = in_camp(7);
        assert!(camp.by_signpost());
        denied(&mut camp);
    }

    #[test]
    fn a_walk_round_the_camp_is_no_homecoming() {
        let mut w = in_camp(7);
        let (visit, restocks) = (w.camp.visit, w.restocks);
        let out = map().beside(map().camp())[0];
        w.perform(Action::Cross(out));
        w.perform(Action::Cross(map().camp()));
        let events = w.perform(Action::ComeIn);
        assert!(w.at_camp());
        assert!(!events.contains(&Event::Travelled { to_camp: true }));
        assert_eq!((w.camp.visit, w.restocks), (visit, restocks));
    }

    #[test]
    fn walking_into_an_unknown_field_finds_it_and_the_next_world_takes_the_walk() {
        let mut w = in_camp(7);
        assert!(!w.region().unwrap().slots[1].known);
        let to = map().field(1);
        assert!(!w.country_seen(to) || map().round(map().camp(), 2).contains(&to));
        let events = walk(&mut w, to);
        let name = w.region().unwrap().slots[1].name.clone();
        assert!(said(&events).contains(&name), "{}", said(&events));
        assert!(w.region().unwrap().slots[1].known);
        let turn = w.turn();
        let seen = w.country.seen.clone();
        let mut shelf = MemoryShelf::default();
        move_field(&mut w, 1, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(w.turn(), turn, "the walk was walked already");
        assert_eq!(w.region().unwrap().here, 1);
        assert!(w.abroad().is_none() && !w.at_camp());
        assert_eq!(w.country.seen, seen);
        // From one field to another the way is by the camp.
        w.learn_field(0);
        walk(&mut w, map().field(0));
        assert_eq!(
            w.cannot_leave(0).as_deref(),
            Some(words().home_first.as_str())
        );
        walk(&mut w, map().camp());
        w.perform(Action::ComeIn);
        assert!(w.at_camp());
    }

    #[test]
    fn every_answer_to_every_trouble_settles() {
        for (n, trouble) in [
            Trouble::Footpads,
            Trouble::Lost,
            Trouble::Fellow,
            Trouble::Dogs,
            Trouble::Dead,
            Trouble::CorpseLight,
            Trouble::Burners,
            Trouble::Drover,
            Trouble::Fisher,
            Trouble::Pack,
            Trouble::Shepherd,
            Trouble::Stags,
            Trouble::Gatherer,
            Trouble::Chain,
            Trouble::Bearers,
            Trouble::Hurt,
            Trouble::Peddler,
            Trouble::Procession,
            Trouble::Fire,
        ]
        .into_iter()
        .enumerate()
        {
            for answer in 0..trouble.asks().len() {
                for seed in 0..6 {
                    let mut w = in_camp(7);
                    w.play_rng = crate::rng::Rng::new(seed + 10 * n as u64);
                    w.earn(300, &mut Vec::new());
                    let out = map().beside(map().camp())[0];
                    w.perform(Action::Cross(out));
                    let mut events = Vec::new();
                    w.meet_abroad(trouble, seed % 2 == 0, &mut events);
                    assert!(events.contains(&Event::Dialogue(Topic::Road)));
                    let page = w.dialogue(&Topic::Road).expect("a page");
                    assert_eq!(page.replies.len(), trouble.asks().len());
                    assert!(page.replies.iter().all(|r| !r.words.contains('{')));
                    // Walking on is not an answer.
                    let turn = w.turn();
                    w.perform(Action::Cross(map().camp()));
                    assert_eq!((w.turn(), w.abroad()), (turn, Some(out)));
                    if page.replies[answer].next == Next::Unavailable {
                        w.perform(Action::AnswerRoad(answer as u8));
                        assert!(w.road_waits());
                        continue;
                    }
                    let events = w.perform(Action::AnswerRoad(answer as u8));
                    assert!(!w.road_waits() && w.dialogue(&Topic::Road).is_none());
                    let words = said(&events);
                    assert!(!words.is_empty() && !words.contains('{'), "{words}");
                    if trouble.asks()[answer].1.is_some() {
                        assert!(events.iter().any(|e| matches!(e, Event::Check(_))));
                    }
                }
            }
        }
    }

    #[test]
    fn whoever_stands_their_ground_gets_the_fight_on_that_ground() {
        for (trouble, kinds) in [
            (Trouble::Footpads, &[ActorKind::RivalLooter][..]),
            (Trouble::Pack, &[ActorKind::Wolf]),
            (Trouble::Dead, &[ActorKind::BoneWalker, ActorKind::Shambler]),
        ] {
            let mut w = in_camp(7);
            let out = *map()
                .beside(map().camp())
                .iter()
                .find(|h| w.field_on(**h).is_none() && map().turns(**h).is_some())
                .unwrap();
            w.perform(Action::Cross(out));
            w.meet_abroad(trouble, true, &mut Vec::new());
            let n = trouble.asks().iter().position(|a| a.0 == "fight").unwrap();
            let events = w.perform(Action::AnswerRoad(n as u8));
            assert!(events.contains(&Event::Stand(trouble)), "{events:?}");
            // The front end sets them down on the hexagon.
            let mut shelf = crate::region::MemoryShelf::default();
            let events = crate::wild::take_stand(&mut w, trouble, &mut shelf, &mut |_| {}).unwrap();
            assert!(!said(&events).contains('{'));
            assert!(w.abroad().is_none() && w.in_the_wild() == Some(out));
            let here = w.player().pos;
            let foes: Vec<_> = w
                .actors()
                .filter(|(_, a)| a.alive && kinds.contains(&a.kind) && a.pos.distance(here) < 14)
                .collect();
            assert!(!foes.is_empty(), "{trouble:?}: nobody came");
            assert!(foes
                .iter()
                .all(|(_, a)| a.mind.state == crate::ai::State::Hunting));
            let hurt = |w: &World| !w.player().health.wounds.is_empty() || w.over.is_some();
            for _ in 0..60 {
                if hurt(&w) {
                    break;
                }
                w.perform(Action::Wait);
            }
            assert!(hurt(&w), "{trouble:?}: they mean it");
        }
        // Among the mounds of a field there is no such ground to go down to.
        let mut w = in_camp(7);
        w.country.at = Some(map().field(0));
        w.country.met = Some(Met {
            trouble: Trouble::Footpads,
            night: false,
        });
        let page = w.dialogue(&Topic::Road).unwrap();
        assert_eq!(page.replies[3].next, Next::Unavailable);
    }

    #[test]
    fn the_kings_men_ask_for_a_share_of_grave_goods_only() {
        let mut w = in_camp(7);
        w.earn(1000, &mut Vec::new());
        assert_eq!(w.kings_share(), 0);
        w.hand(
            crate::loot::Find::made(ItemKind::Torc, crate::entity::Make::Gold),
            &mut Vec::new(),
        );
        let share = w.kings_share();
        assert!(share > 0 && share < w.purse());
        w.country.at = Some(map().beside(map().camp())[0]);
        w.country.met = Some(Met {
            trouble: Trouble::Chain,
            night: false,
        });
        let before = w.purse();
        w.perform(Action::AnswerRoad(0));
        assert_eq!(w.purse(), before - share);
    }

    #[test]
    fn the_marsh_by_night_is_worse_than_the_moor_by_day() {
        let count = |ground: &str, night: bool| {
            let mut w = in_camp(7);
            w.no_wandering = false;
            let at = map()
                .hexes()
                .find(|h| map().ground(*h).key == ground)
                .unwrap();
            if night {
                w.time = (light::DAY_TURNS + 100) * crate::schedule::TURN;
            }
            w.country.at = Some(at);
            (0..2000)
                .filter(|_| {
                    let mut events = Vec::new();
                    w.risk_here(100, &mut events);
                    w.country.met.take().is_some() || !events.is_empty()
                })
                .count()
        };
        let (moor, marsh) = (count("moor", false), count("marsh", true));
        assert!((110..=215).contains(&moor), "{moor}");
        assert!((430..=620).contains(&marsh), "{marsh}");
    }

    #[test]
    fn a_night_out_ends_at_dawn() {
        let mut w = in_camp(7);
        let out = map().beside(map().camp())[0];
        let turn = w.turn();
        assert!(w.perform(Action::Bivouac).contains(&Event::Blocked));
        assert_eq!(w.turn(), turn);
        w.perform(Action::Cross(out));
        let day = w.today();
        w.perform(Action::Bivouac);
        assert_eq!(w.today(), day + 1);
        assert_eq!(light::turn_of_day(w.turn()), 0);
        assert_eq!(w.abroad(), Some(out));
    }

    #[test]
    fn nobody_sets_out_from_the_middle_of_the_camp_or_with_a_fight_on() {
        let mut w = in_camp(7);
        let out = map().beside(map().camp())[0];
        w.fight_on = true;
        w.country_act(Action::Cross(out), &mut Vec::new());
        assert!(w.abroad().is_none());
        w.fight_on = false;
        let gate = w.camp.gate.unwrap();
        w.player_mut().pos = gate.offset(0, -12);
        w.country_act(Action::Cross(out), &mut Vec::new());
        assert!(w.abroad().is_none());
        // Nor over the water, nor two at once.
        w.player_mut().pos = gate;
        let far = map().field(5);
        assert!(said(&w.perform(Action::Cross(far))).contains(&words().not_beside));
    }
}
