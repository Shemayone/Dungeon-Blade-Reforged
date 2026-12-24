//! The twelve kept houses: mazes by themselves in the open country, each
//! under a hill of its own, with one artifact at the far end.
//!
//! Each lies on one hexagon, another in every game ([`kept_houses`]). It
//! goes on the map when it comes in sight or when somebody tells of it
//! ([`World::hear_of_place`]). Its maze is drawn by hand in
//! `data/delves.ron` and cut by the same makers as a field's
//! (`maze.rs`), so the outline is always the same and the ways through it
//! never are. It lies as drawn or turned over, whichever way it fits.
//!
//! The last chamber is a hand-made tomb (`data/tombs/house_*.ron`). What
//! is kept there lies in one container, put there by [`lay_artifact`] and
//! by nothing else. Lifting it has a price, the house's [`Toll`]s.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::{Action, ItemDest};
use crate::actor::{ActorId, ActorKind};
use crate::country::{load, map, Hex};
use crate::entity::{
    EquipSlot, ItemId, ItemKind, ItemLocation, OpenState, StructureId, StructureKind,
};
use crate::field::stage_rng;
use crate::loot::{Find, Rank};
use crate::maze::{Drawing, MazePlan, MAZE, UNDER_THE_HILL};
use crate::noise::Sound;
use crate::rng::Rng;
use crate::rules::Attribute;
use crate::snare::{Shut, NO_TRAP};
use crate::stamp::{content, ThemeRules};
use crate::tile::Tile;
use crate::tomb::SocketSize;
use crate::wayside::{plan_named, Hill, Stones};
use crate::world::{Event, World};

/// The kind of field a kept house is made as (`data/fields/profiles.ron`).
pub(crate) const PROFILE: &str = "kept_house";
/// The fewest rooms a district of one may have.
const LEAST_ROOMS: u16 = 5;
/// How far from the middle of a hill its stair can come down, in tiles.
const REACH: i32 = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Delve {
    Scales,
    Weirs,
    Hearth,
    Workings,
    Pipes,
    Doors,
    Tally,
    Hushed,
    Muster,
    Linen,
    Weeping,
    LowCourt,
}

/// What comes of lifting what a house keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Toll {
    /// The statues of the last chamber get up.
    Wake,
    /// Its grates come down.
    Shut,
    /// Every flame in the place goes out.
    Dark,
    /// The door shuts and the water comes in.
    Flood,
    /// Something rings, and everybody down there hears it.
    Knell,
    /// The looter is made to feel it.
    Dread,
}

/// What a house changes in the rules of its districts' themes.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Law {
    noise_carry: Option<u32>,
    light_burn: Option<u32>,
    dread_gain: Option<u32>,
    wander_base: Option<u32>,
    gutter_chance: Option<u32>,
    collapse_chance: Option<u32>,
    lit_braziers: Option<u32>,
}

impl Law {
    fn over(&self, own: &ThemeRules) -> ThemeRules {
        ThemeRules {
            noise_carry: self.noise_carry.unwrap_or(own.noise_carry),
            light_burn: self.light_burn.unwrap_or(own.light_burn),
            dread_gain: self.dread_gain.unwrap_or(own.dread_gain),
            wander_base: self.wander_base.unwrap_or(own.wander_base),
            gutter_chance: self.gutter_chance.unwrap_or(own.gutter_chance),
            collapse_chance: self.collapse_chance.unwrap_or(own.collapse_chance),
            lit_braziers: self.lit_braziers.unwrap_or(own.lit_braziers),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct DelveDef {
    delve: Delve,
    ground: Vec<String>,
    far: (u64, u64),
    footprint: (i32, i32),
    plan: String,
    state: String,
    tier: u8,
    rank: Rank,
    #[serde(default)]
    wet: bool,
    stones: Stones,
    cell: i32,
    shape: Vec<String>,
    districts: Vec<(char, String, u8)>,
    heart: (char, String),
    #[serde(default)]
    law: Law,
    toll: Vec<Toll>,
    prize: ItemKind,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct DelveData {
    delves: Vec<DelveDef>,
    knell: i32,
    dread: i32,
}

impl DelveDef {
    /// What is wrong with a row, if anything.
    fn fault(&self) -> Option<String> {
        let kinds: BTreeSet<&str> = map().ground.values().map(|g| g.key.as_str()).collect();
        if let Some(key) = self.ground.iter().find(|k| !kinds.contains(k.as_str())) {
            return Some(format!("no ground is called {key}"));
        }
        if plan_named(&self.plan).is_none() {
            return Some(format!("no floor plan is called {}", self.plan));
        }
        let c = content();
        if !c.mounds.states.iter().any(|s| s.id == self.state) {
            return Some(format!("no mound is {}", self.state));
        }
        if self.shape.is_empty() || self.shape.iter().any(|r| r.len() != self.shape[0].len()) {
            return Some("the rows of its shape are not of one length".into());
        }
        let drawn: Vec<char> = self.shape.iter().flat_map(|r| r.chars()).collect();
        if drawn.iter().filter(|c| **c == UNDER_THE_HILL).count() != 1 {
            return Some("its shape wants one @".into());
        }
        let named = |c: char| self.districts.iter().any(|d| d.0 == c);
        if let Some(c) = drawn
            .iter()
            .find(|c| !matches!(**c, '.' | UNDER_THE_HILL) && !named(**c))
        {
            return Some(format!("no district is '{c}'"));
        }
        for (letter, theme, tier) in &self.districts {
            if !drawn.contains(letter) {
                return Some(format!("'{letter}' is not in its shape"));
            }
            match c.themes.iter().find(|t| t.id == *theme) {
                None => return Some(format!("no theme is called {theme}")),
                Some(t) if !(t.tiers.0..=t.tiers.1).contains(tier) => {
                    return Some(format!("{theme} is not built at tier {tier}"));
                }
                _ => {}
            }
        }
        if !named(self.heart.0) {
            return Some("its last chamber is in no district".into());
        }
        match crate::tomb::tomb(&self.heart.1) {
            Some(t) if t.socket == SocketSize::Heart => None,
            _ => Some(format!("no last chamber is called {}", self.heart.1)),
        }
    }
}

impl DelveData {
    fn parse(source: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(source).map_err(|e| {
            format!(
                "data/delves.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        let bad = |what: &str| Err(format!("data/delves.ron: {what}"));
        for delve in Delve::ALL {
            if d.delves.iter().filter(|r| r.delve == delve).count() != 1 {
                return bad(&format!("{delve:?} wants exactly one row"));
            }
        }
        for row in &d.delves {
            if let Some(fault) = row.fault() {
                return bad(&format!("{:?}: {fault}", row.delve));
            }
        }
        Ok(d)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DelveWords {
    pub name: String,
    pub note: String,
    pub seen: String,
    pub told: String,
    pub down: String,
    pub within: String,
    pub lifted: String,
}

/// The words of `data/text/delves.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DelveText {
    pub houses: BTreeMap<Delve, DelveWords>,
    pub kind: String,
    pub been: String,
    pub taken: String,
    pub shut: String,
    pub dark: String,
    pub flood: String,
    pub held: String,
    pub knell: String,
    pub dread: String,
}

impl DelveText {
    fn parse(source: &str) -> Result<Self, String> {
        let t: Self = ron::from_str(&crate::text::fill(source)).map_err(|e| {
            format!(
                "data/text/delves.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        match Delve::ALL.iter().find(|d| !t.houses.contains_key(d)) {
            Some(d) => Err(format!("data/text/delves.ron has no words for {d:?}")),
            None => Ok(t),
        }
    }
}

fn data() -> &'static DelveData {
    static DATA: OnceLock<DelveData> = OnceLock::new();
    DATA.get_or_init(|| {
        load(
            "data/delves.ron",
            include_str!("../../../data/delves.ron"),
            DelveData::parse,
        )
    })
}

pub fn words() -> &'static DelveText {
    static WORDS: OnceLock<DelveText> = OnceLock::new();
    WORDS.get_or_init(|| {
        load(
            "data/text/delves.ron",
            include_str!("../../../data/text/delves.ron"),
            DelveText::parse,
        )
    })
}

impl Delve {
    pub const ALL: [Delve; 12] = [
        Self::Scales,
        Self::Weirs,
        Self::Hearth,
        Self::Workings,
        Self::Pipes,
        Self::Doors,
        Self::Tally,
        Self::Hushed,
        Self::Muster,
        Self::Linen,
        Self::Weeping,
        Self::LowCourt,
    ];

    fn def(self) -> &'static DelveDef {
        let found = data().delves.iter().find(|d| d.delve == self);
        found.expect("every house has its row")
    }

    /// The artifact kept there.
    pub fn keeps(self) -> ItemKind {
        self.def().prize
    }

    pub fn words(self) -> &'static DelveWords {
        &words().houses[&self]
    }

    /// The hill over it.
    pub(crate) fn hill(self) -> Hill {
        let d = self.def();
        Hill {
            footprint: d.footprint,
            plan: plan_named(&d.plan).expect("checked as it loads"),
            state: &d.state,
            tier: d.tier,
            rank: d.rank,
            lord: false,
            wet: d.wet,
            stones: d.stones,
        }
    }

    /// The rules of a theme in this house.
    pub(crate) fn rules(self, theme: usize) -> &'static ThemeRules {
        static LAWS: OnceLock<BTreeMap<Delve, Vec<ThemeRules>>> = OnceLock::new();
        let laws = LAWS.get_or_init(|| {
            let themes = &content().themes;
            let of = |d: &DelveDef| themes.iter().map(|t| d.law.over(&t.rules)).collect();
            data().delves.iter().map(|d| (d.delve, of(d))).collect()
        });
        &laws[&self][theme]
    }

    fn drawing(self) -> Drawing<'static> {
        let d = self.def();
        let theme = |id: &str| content().themes.iter().position(|t| t.id == id);
        Drawing {
            shape: &d.shape,
            cell: d.cell,
            districts: d
                .districts
                .iter()
                .map(|(c, id, tier)| (*c, theme(id).expect("checked as it loads"), *tier))
                .collect(),
        }
    }

    /// Whether it fits in a level of a size however far from the middle of
    /// its hill the stair comes down.
    pub(crate) fn lies_under(self, middle: (i32, i32), size: (i32, i32)) -> bool {
        [
            (-REACH, -REACH),
            (REACH, -REACH),
            (-REACH, REACH),
            (REACH, REACH),
        ]
        .into_iter()
        .all(|(dx, dy)| {
            let foot = (middle.0 + dx, middle.1 + dy);
            !self.ways_round(foot, size).is_empty()
        })
    }

    /// The ways round it can lie about the foot of its stair, in a level
    /// of a size: turned over or not, and where its corner comes.
    fn ways_round(self, foot: (i32, i32), (w, h): (i32, i32)) -> Vec<((bool, bool), (i32, i32))> {
        let drawing = self.drawing();
        let (dw, dh) = drawing.size();
        [(false, false), (true, false), (false, true), (true, true)]
            .into_iter()
            .map(|over| {
                let (x, y) = drawing.under_hill(over);
                (over, (foot.0 - x, foot.1 - y))
            })
            .filter(|(_, (x, y))| *x >= 0 && *y >= 0 && x + dw <= w && y + dh <= h)
            .collect()
    }

    /// Lays it out about the foot of its stair.
    pub(crate) fn lay_out(self, rng: &mut Rng, foot: (i32, i32), size: (i32, i32)) -> MazePlan {
        let drawing = self.drawing();
        let ways = self.ways_round(foot, size);
        let (over, at) = if ways.is_empty() {
            let (x, y) = drawing.under_hill((false, false));
            ((false, false), (foot.0 - x, foot.1 - y))
        } else {
            rng.choose(&ways)
        };
        crate::maze::drawn(rng, &drawing, over, at, size)
    }

    /// The socket of its last chamber.
    pub(crate) fn heart(self) -> (usize, SocketSize, Option<String>) {
        let d = self.def();
        let at = d.districts.iter().position(|x| x.0 == d.heart.0);
        (
            at.expect("checked as it loads"),
            SocketSize::Heart,
            Some(d.heart.1.clone()),
        )
    }
}

/// The house under the ground in hand, and what goes with whoever walks
/// there.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delves {
    pub(crate) ground: House,
    pub(crate) lore: Lore,
}

/// It stays with the ground.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct House {
    pub(crate) stands: Option<Delve>,
    /// What holds the thing that is kept, and the thing.
    pub(crate) prize: Option<(StructureId, ItemId)>,
    /// The statues that get up, and as what.
    pub(crate) sleepers: Vec<(StructureId, ActorKind)>,
    /// The grates that are up, and fall.
    pub(crate) falls: Vec<StructureId>,
    pub(crate) lifted: bool,
}

/// It goes with the looter and the camp.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lore {
    pub(crate) known: BTreeSet<Delve>,
    pub(crate) entered: BTreeSet<Delve>,
    pub(crate) taken: BTreeSet<Delve>,
}

/// Where the twelve lie in a game of this seed.
pub fn kept_houses(seed: u64) -> BTreeMap<Hex, Delve> {
    let m = map();
    let cairns = crate::wild::lone_cairns(seed);
    let tombs = crate::wayside::lone_tombs(seed);
    let marks = crate::landmarks::landmarks(seed);
    let near = m.near_camp();
    let mut rng = stage_rng(seed, "kept houses");
    let mut found: BTreeMap<Hex, Delve> = BTreeMap::new();
    for def in &data().delves {
        let fit = |h: &Hex, least: u64, most: u64| {
            def.ground.contains(&m.ground(*h).key)
                && m.from_camp(*h)
                    .is_some_and(|far| (least..=most).contains(&far))
                && !m.on_road(*h)
                && !m.is_place(*h)
                && !near.contains(h)
                && !cairns.contains_key(h)
                && !tombs.contains_key(h)
                && !marks.contains_key(h)
                && !found.contains_key(h)
        };
        let apart = |h: &Hex| !m.beside(*h).iter().any(|b| found.contains_key(b));
        let mut free: Vec<Hex> = m
            .hexes()
            .filter(|h| fit(h, def.far.0, def.far.1) && apart(h))
            .collect();
        if free.is_empty() {
            free = m.hexes().filter(|h| fit(h, 0, u64::MAX)).collect();
        }
        if !free.is_empty() {
            found.insert(rng.choose(&free), def.delve);
        }
    }
    found
}

/// Puts what a house was built for into what holds it. This is the only
/// place in the game that lays one of the twelve.
pub(crate) fn lay_artifact(world: &mut World, delve: Delve, holder: StructureId) -> Option<ItemId> {
    let (store, at) = (
        world.structure(holder).container?,
        world.structure(holder).pos,
    );
    let item = world.put(Find::plain(delve.keeps()), ItemLocation::Ground(at))?;
    // A spear is laid along a coffin, not across it.
    let fits = |world: &World| {
        let ((w, h), (cols, rows)) = (
            world.item_size(item),
            (world.container(store).width, world.container(store).height),
        );
        w <= cols && h <= rows
    };
    if !fits(world) {
        world.items[item.0 as usize].rotated ^= true;
    }
    world.detach(item);
    if !fits(world) {
        world.items[item.0 as usize].location = ItemLocation::Gone;
        return None;
    }
    world.reattach(item, ItemLocation::Container(store), None);
    Some(item)
}

fn say(events: &mut Vec<Event>, line: &str) {
    events.push(Event::Message(line.into()));
}

impl World {
    /// The house under the ground in hand.
    pub fn delve_here(&self) -> Option<Delve> {
        self.delves.ground.stands
    }

    /// Notes what holds the thing that is kept, and lays it there.
    pub(crate) fn keep_in(&mut self, holder: StructureId) {
        let laid = self
            .delves
            .ground
            .stands
            .and_then(|d| lay_artifact(self, d, holder));
        self.delves.ground.prize = laid.map(|item| (holder, item));
    }

    // ---- on the map ----------------------------------------------------

    fn houses(&self) -> BTreeMap<Hex, Delve> {
        let seed = self.region.as_ref().map(|r| r.seed);
        seed.map(kept_houses).unwrap_or_default()
    }

    /// The houses on the map, whether the looter has been in each, and
    /// whether they have what it kept.
    pub fn delves_known(&self) -> Vec<(Hex, Delve, bool, bool)> {
        let lore = &self.delves.lore;
        if lore.known.is_empty() {
            return Vec::new();
        }
        self.houses()
            .into_iter()
            .filter(|(_, d)| lore.known.contains(d))
            .map(|(h, d)| (h, d, lore.entered.contains(&d), lore.taken.contains(&d)))
            .collect()
    }

    /// The house nearest to the camp of those not on the map.
    pub(crate) fn unheard_delve(&self) -> Option<(Hex, Delve)> {
        if self.delves.lore.known.len() == Delve::ALL.len() {
            return None;
        }
        self.houses()
            .into_iter()
            .filter(|(_, d)| !self.delves.lore.known.contains(d))
            .min_by_key(|(h, _)| map().from_camp(*h))
    }

    /// Somebody tells the looter of the nearest of them: it is marked,
    /// and what is said of it comes back.
    pub(crate) fn hear_of_delve(&mut self) -> Option<&'static str> {
        let (h, delve) = self.unheard_delve()?;
        self.delves.lore.known.insert(delve);
        self.country.seen.insert(h);
        Some(&delve.words().told)
    }

    /// Marks every house on these hexagons, and names the new ones.
    pub(crate) fn mark_delves(&mut self, view: &BTreeSet<Hex>) -> Vec<String> {
        self.houses()
            .into_iter()
            .filter(|(h, d)| view.contains(h) && self.delves.lore.known.insert(*d))
            .map(|(_, d)| d.words().name.clone())
            .collect()
    }

    /// Marks the houses that can be seen from a hexagon.
    pub(crate) fn look_for_delves(&mut self, h: Hex, events: &mut Vec<Event>) {
        if self.delves.lore.known.len() == Delve::ALL.len() {
            return;
        }
        let m = map();
        let sight = m.round(h, m.ground(h).sight);
        for (at, delve) in self.houses() {
            if sight.contains(&at) && self.delves.lore.known.insert(delve) {
                self.country.seen.insert(at);
                say(events, &delve.words().seen);
            }
        }
    }

    /// What is said on coming down to a hexagon with one under it.
    pub(crate) fn come_to_delve(&mut self, events: &mut Vec<Event>) {
        if let Some(delve) = self.delve_here() {
            self.delves.lore.known.insert(delve);
            if !self.delves.lore.entered.contains(&delve) {
                say(events, &delve.words().down);
            }
        }
    }

    // ---- below ---------------------------------------------------------

    /// After every action on the ground of one: the looter comes in, and
    /// what was kept is lifted.
    pub(crate) fn delve_settle(&mut self, events: &mut Vec<Event>) {
        let Some(delve) = self.delve_here() else {
            return;
        };
        if self.player().pos.level == MAZE && self.delves.lore.entered.insert(delve) {
            say(events, &delve.words().within);
        }
        let Some((holder, item)) = self.delves.ground.prize else {
            return;
        };
        if !self.delves.lore.taken.contains(&delve) && self.carried_items().contains(&item) {
            self.delves.lore.taken.insert(delve);
        }
        if self.delves.ground.lifted {
            return;
        }
        let store = self.structure(holder).container;
        let kept = store.is_some_and(|c| {
            self.item(item).location == ItemLocation::Container(c) && !self.structure(holder).gone
        });
        if !kept {
            self.delves.ground.lifted = true;
            say(events, &delve.words().lifted);
            for toll in &delve.def().toll {
                self.take_toll(*toll, holder, events);
            }
            self.refresh_sight();
        }
    }

    fn take_toll(&mut self, toll: Toll, holder: StructureId, events: &mut Vec<Event>) {
        let at = self.structure(holder).pos;
        let t = words();
        match toll {
            Toll::Wake => {
                for (statue, kind) in std::mem::take(&mut self.delves.ground.sleepers) {
                    if self.structure(statue).gone {
                        continue;
                    }
                    let pos = self.structure(statue).pos;
                    self.structures[statue.0 as usize].gone = true;
                    if let Some(a) = self.spawn_actor(kind, pos) {
                        events.push(Event::Spotted(a));
                        self.start_hunting(a, true, events);
                    }
                }
            }
            Toll::Shut => {
                let mut fell = false;
                for grate in std::mem::take(&mut self.delves.ground.falls) {
                    let pos = self.structure(grate).pos;
                    // It does not come down on anybody.
                    if self.structure(grate).gone || self.actor_at(pos).is_some() {
                        continue;
                    }
                    self.structures[grate.0 as usize].state = OpenState::Closed;
                    self.make_noise(pos, 8, Sound::GateLift, ActorId::PLAYER, true, events);
                    fell = true;
                }
                if fell {
                    say(events, &t.shut);
                }
            }
            Toll::Dark => {
                for n in 0..self.structures.len() {
                    let st = &mut self.structures[n];
                    if st.kind == StructureKind::Brazier && st.pos.level == MAZE {
                        st.state = OpenState::Closed;
                    }
                }
                self.put_out_lights();
                self.make_noise(at, 0, Sound::FlameOut, ActorId::PLAYER, false, events);
                say(events, &t.dark);
            }
            Toll::Flood => match self.flood_room(at, NO_TRAP, events) {
                Shut::Doors(_) => say(events, &t.flood),
                Shut::NoRoom | Shut::Held => say(events, &t.held),
            },
            Toll::Knell => {
                say(events, &t.knell);
                let loud = data().knell;
                self.make_noise(at, loud, Sound::GateLift, ActorId::PLAYER, true, events);
            }
            Toll::Dread => {
                say(events, &t.dread);
                self.add_dread(data().dread, events);
            }
        }
    }

    /// What is wrong with the house under this ground, if there is one:
    /// it wants one stair, every district cut and joined to the first by
    /// ways that open to common tools, rooms and a loop in each, and the
    /// last chamber with what is kept in it.
    pub(crate) fn house_problems(&self) -> Vec<String> {
        let Some(delve) = self.delve_here() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let level = &self.levels[MAZE];
        let stairs = crate::validate::ways_down(self);
        let lands = |(x, y): &(i32, i32)| level.tile(*x, *y) == Tile::StairsUp;
        if stairs.len() != 1 || !stairs.iter().all(lands) {
            out.push(format!("{} stairs into the house", stairs.len()));
        }
        let districts = self.districts();
        if districts.len() != delve.def().districts.len() {
            out.push(format!("{} districts", districts.len()));
        }
        for (n, d) in districts.iter().enumerate() {
            let shape = crate::validate::shape(level, d.rect);
            if d.rooms < LEAST_ROOMS || shape.loops == 0 {
                out.push(format!(
                    "district {n} has {} rooms and {} ways round",
                    d.rooms, shape.loops
                ));
            }
        }
        let mut joined = vec![false; districts.len()];
        if let Some(first) = joined.first_mut() {
            *first = true;
        }
        for _ in 0..districts.len() {
            for g in self.gates().iter().filter(|g| g.tree && g.kind.is_fair()) {
                let (a, b) = (g.between.0 as usize, g.between.1 as usize);
                let either = joined[a] || joined[b];
                (joined[a], joined[b]) = (either, either);
            }
        }
        if joined.contains(&false) {
            out.push("a district cannot be reached with common tools".into());
        }
        let heart = self
            .tombs()
            .placed
            .iter()
            .any(|p| p.id == delve.def().heart.1);
        if !heart || self.delves.ground.prize.is_none() {
            out.push("nothing is kept in the house".into());
        }
        out
    }

    // ---- for the test scripts ------------------------------------------

    /// On the map, "house N" stands the looter on the hexagon of the Nth
    /// house and "all" marks every one; on the ground, "below" puts them
    /// at the foot of the stair, "heart" inside the last chamber, before
    /// what is kept, with a lamp, and "out" puts them back under the sky
    /// with nothing after them.
    pub fn qa_delve(&mut self, what: &str) {
        if what == "all" {
            self.delves.lore.known = Delve::ALL.into();
            self.country.seen.extend(self.houses().into_keys());
            return;
        }
        if let Some(n) = what.strip_prefix("house ") {
            let wanted = n.parse().ok().and_then(|n: usize| Delve::ALL.get(n));
            let at = self.houses().into_iter().find(|(_, d)| Some(d) == wanted);
            if let Some((h, _)) = at.filter(|_| self.country.at.is_some()) {
                self.country.at = Some(h);
                self.look_round(h, &mut Vec::new());
            }
            return;
        }
        let Some((holder, _)) = self.delves.ground.prize else {
            return;
        };
        if what != "out" && self.lit_carried().is_empty() {
            let hand = ItemLocation::Equipped(EquipSlot::OffHand);
            let held = (self.items.iter()).position(|i| i.location == hand);
            let lamp = held.or_else(|| {
                let made = self.spawn_item(ItemKind::OilLamp, hand);
                made.map(|l| l.0 as usize)
            });
            if let Some(lamp) = lamp {
                self.items[lamp].lit = true;
            }
        }
        match what {
            "below" => {
                let foot = crate::validate::ways_down(self).first().copied();
                if let Some((x, y)) = foot {
                    self.player_mut().pos = crate::geom::GridPos::new(MAZE, x, y);
                }
            }
            "heart" => {
                // Whoever is sent round all twelve has to live through it.
                let sheet = &mut self.player_mut().character;
                for a in Attribute::ALL {
                    sheet.force_attribute(a, 30);
                }
                let at = self.structure(holder).pos;
                let beside = [(0, 1), (1, 1), (-1, 1), (1, 0), (-1, 0), (0, -1)]
                    .into_iter()
                    .map(|(dx, dy)| at.offset(dx, dy))
                    .find(|p| self.creature_can_enter(*p));
                if let Some(p) = beside {
                    self.player_mut().pos = p;
                }
            }
            "out" => {
                if let Some(out) = self.camp.trailhead {
                    for a in self.actors.iter_mut().skip(1) {
                        a.alive = false;
                    }
                    self.fight_on = false;
                    let p = self.player_mut();
                    p.pos = out;
                    p.dread = 0;
                    p.stamina = p.stamina_max();
                    p.health = Default::default();
                }
            }
            _ => {}
        }
        self.refresh_sight();
    }

    /// Has what is kept out of what holds it: for the test scripts.
    pub fn qa_lift(&mut self) -> Option<Action> {
        let (holder, item) = self.delves.ground.prize?;
        self.structures[holder.0 as usize].state = OpenState::Open;
        Some(Action::MoveItem(item, ItemDest::Ground))
    }

    /// The houses for the test scripts.
    pub fn delve_line(&self) -> String {
        let (g, l) = (&self.delves.ground, &self.delves.lore);
        let others = self.actors().filter(|(id, _)| *id != ActorId::PLAYER);
        let up = others.filter(|(_, a)| a.alive).count();
        format!(
            "here {:?} known {} entered {} taken {} lifted {} sleepers {} up {up} districts {} level {}",
            g.stands,
            l.known.len(),
            l.entered.len(),
            l.taken.len(),
            g.lifted,
            g.sleepers.len(),
            self.districts().len(),
            self.player().pos.level,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::MemoryShelf;
    use crate::wild::{self, tests::abroad};
    use crate::world::{Interaction, InteractionTarget};

    fn said(events: &[Event]) -> String {
        let lines = events.iter().filter_map(|e| match e {
            Event::Message(m) => Some(m.as_str()),
            _ => None,
        });
        lines.collect::<Vec<_>>().join("\n")
    }

    /// The looter before what a house keeps.
    fn at_heart(n: usize) -> (World, MemoryShelf) {
        let mut w = abroad(7, map().camp());
        w.qa_delve(&format!("house {n}"));
        let mut shelf = MemoryShelf::default();
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(w.delve_here(), Some(Delve::ALL[n]));
        w.qa_delve("heart");
        // Nobody but the statues of the room is to have a say.
        for a in w.actors.iter_mut().skip(1) {
            a.alive = false;
        }
        (w, shelf)
    }

    /// The looter opens what holds it, has it out and takes it up.
    fn lift(w: &mut World) -> Vec<Event> {
        let (_, item) = w.delves.ground.prize.unwrap();
        let out = w.qa_lift().unwrap();
        let mut events = w.perform(out);
        events.extend(w.perform(Action::Interact(
            InteractionTarget::Item(item),
            Interaction::Take,
        )));
        events
    }

    #[test]
    fn twelve_houses_lie_apart_on_their_own_ground_and_elsewhere_every_game() {
        let m = map();
        let mut places = BTreeSet::new();
        for seed in 0..60 {
            let all = kept_houses(seed);
            assert_eq!(all.len(), 12, "seed {seed}");
            let cairns = wild::lone_cairns(seed);
            let tombs = crate::wayside::lone_tombs(seed);
            let marks = crate::landmarks::landmarks(seed);
            for (h, delve) in &all {
                let def = delve.def();
                assert!(def.ground.contains(&m.ground(*h).key), "{seed} {delve:?}");
                assert!(!m.is_place(*h) && !m.on_road(*h));
                assert!(!cairns.contains_key(h) && !tombs.contains_key(h));
                assert!(!marks.contains_key(h));
                let far = m.from_camp(*h).unwrap();
                assert!((def.far.0..=def.far.1).contains(&far), "{delve:?} {far}");
                assert!(!m.beside(*h).iter().any(|b| all.contains_key(b)));
            }
            places.insert(all.into_keys().collect::<Vec<_>>());
        }
        assert!(places.len() > 55, "{}", places.len());
    }

    #[test]
    fn every_house_is_cut_as_it_is_drawn_and_can_be_walked_to_its_end() {
        for (h, delve) in kept_houses(3) {
            let w = wild::generate(3, h);
            let def = delve.def();
            assert_eq!(w.house_problems(), Vec::<String>::new(), "{delve:?}");
            assert_eq!(w.tomb_problems(), Vec::<String>::new(), "{delve:?}");
            assert_eq!(wild::faults(&w), Vec::<String>::new(), "{delve:?}");
            assert_eq!(w.mounds().len(), 1);
            assert!(crate::validate::pits(&w).is_empty(), "it has one door");
            assert!(w.hands().is_empty());
            let tiers: Vec<u8> = w.districts().iter().map(|d| d.tier).collect();
            let drawn: Vec<u8> = def.districts.iter().map(|d| d.2).collect();
            assert_eq!(tiers, drawn, "{delve:?}");
            let (_, item) = w.delves.ground.prize.unwrap();
            let item = w.item(item);
            assert_eq!(item.kind, def.prize);
            // What a house does when it is robbed, it has the means to do.
            let g = &w.delves.ground;
            assert_eq!(def.toll.contains(&Toll::Wake), !g.sleepers.is_empty());
            assert_eq!(def.toll.contains(&Toll::Shut), !g.falls.is_empty());
        }
    }

    #[test]
    fn a_house_lies_turned_over_in_some_games_and_under_its_stair_in_all() {
        let mut ways = BTreeSet::new();
        for seed in 0..20 {
            let mut rng = Rng::new(seed);
            let delve = Delve::Weeping;
            let foot = (250, 190);
            assert!(delve.lies_under(foot, (508, 388)));
            let plan = delve.lay_out(&mut rng, foot, (508, 388));
            assert_eq!(plan.cell_at(foot.0, foot.1, 4), Some(0), "seed {seed}");
            let (x, y, w, h) = plan.cells.last().unwrap().rect;
            ways.insert((x + w / 2 > foot.0, y + h / 2 > foot.1));
        }
        assert!(ways.len() >= 3, "{ways:?}");
        assert!(!Delve::LowCourt.lies_under((60, 60), (300, 200)));
    }

    #[test]
    fn a_house_has_a_law_of_its_own_and_leaves_the_rest_to_the_theme() {
        let themes = &content().themes;
        for (n, theme) in themes.iter().enumerate() {
            let hushed = Delve::Hushed.rules(n);
            assert_eq!(hushed.noise_carry, 260);
            assert_eq!(hushed.dread_gain, theme.rules.dread_gain);
            assert_eq!(Delve::Muster.rules(n).noise_carry, theme.rules.noise_carry);
        }
        let (w, _) = at_heart(7);
        let here = w.player().pos;
        assert_eq!(w.theme_rules_at(here).unwrap().noise_carry, 260);
    }

    #[test]
    fn a_house_goes_on_the_map_in_sight_or_told_of() {
        let mut w = abroad(7, map().camp());
        assert!(w.delves_known().is_empty());
        let (h, delve) = w.houses().into_iter().next().unwrap();
        let mut events = Vec::new();
        w.look_round(h, &mut events);
        assert!(said(&events).contains(&delve.words().seen));
        while let Some(line) = w.hear_of_place() {
            assert!(!line.contains('['));
        }
        assert_eq!(w.delves_known().len(), 12);
        assert!(w.delves_known().iter().all(|(h, ..)| w.country_seen(*h)));
        let kept: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        assert_eq!(kept.delves, w.delves);
    }

    #[test]
    fn what_was_kept_goes_home_with_the_looter_and_the_house_stays_robbed() {
        let (mut w, mut shelf) = at_heart(2);
        let within = said(&w.perform(Action::Wait));
        assert!(within.contains(&Delve::Hearth.words().within), "{within}");
        assert!(!w.delves.ground.lifted);
        let events = lift(&mut w);
        assert!(said(&events).contains(&Delve::Hearth.words().lifted));
        let up = w.actors().filter(|(_, a)| a.alive).count() - 1;
        assert_eq!(up, 7, "the household is on its feet");
        let mut again = Vec::new();
        w.delve_settle(&mut again);
        assert!(again.is_empty(), "once");
        // Out, and home with it.
        for a in w.actors.iter_mut().skip(1) {
            a.alive = false;
        }
        let out = w.camp.trailhead.unwrap();
        w.player_mut().pos = out;
        let h = w.hexagon().unwrap();
        wild::to_map(&mut w, &mut shelf).unwrap();
        assert_eq!(w.delves.ground, House::default(), "that was other ground");
        assert_eq!(w.delves_known(), vec![(h, Delve::Hearth, true, true)]);
        assert!(w
            .carried_items()
            .iter()
            .any(|i| w.item(*i).kind == ItemKind::HearthRing));
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert!(w.delves.ground.lifted);
        assert_eq!(w.delves.ground.sleepers, Vec::new());
    }

    #[test]
    fn a_house_that_was_left_alone_still_keeps_it() {
        let (mut w, mut shelf) = at_heart(8);
        let out = w.camp.trailhead.unwrap();
        w.player_mut().pos = out;
        wild::to_map(&mut w, &mut shelf).unwrap();
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        w.delve_settle(&mut Vec::new());
        assert!(!w.delves.ground.lifted);
        let lift = w.qa_lift().unwrap();
        w.player_mut().pos = w
            .structure(w.delves.ground.prize.unwrap().0)
            .pos
            .offset(0, 1);
        w.perform(lift);
        assert!(w.delves.ground.lifted);
    }

    #[test]
    fn lifting_it_brings_down_the_grate_and_the_way_out_can_be_forced() {
        let (mut w, _) = at_heart(11);
        let grate = w.delves.ground.falls[0];
        assert!(!w.structure(grate).blocks_movement());
        let line = said(&lift(&mut w));
        assert!(line.contains(&words().shut), "{line}");
        assert!(w.structure(grate).blocks_movement());
        assert!(w
            .actors()
            .any(|(_, a)| a.alive && a.kind == ActorKind::BarrowLord));
        assert!(!crate::task::answers(w.structure(grate).kind).is_empty());
    }

    #[test]
    fn the_dark_the_water_the_knell_and_the_dread_come_as_they_are_written() {
        let (mut w, _) = at_heart(3);
        for i in w.carried_items() {
            w.items[i.0 as usize].lit = w.item(i).kind == ItemKind::Torch;
        }
        assert!(said(&lift(&mut w)).contains(&words().dark));
        assert!(w.lit_carried().is_empty());

        // Nobody is at it before the channel has been drained.
        let (mut w, _) = at_heart(1);
        let socket = w.tombs().sockets[0].clone();
        let (x, y, wide, high) = socket.rect();
        for (a, b) in (y..y + high).flat_map(|b| (x..x + wide).map(move |a| (a, b))) {
            if w.levels[MAZE].tile(a, b) == (Tile::Water { deep: true }) {
                w.levels[MAZE].set_tile(a, b, Tile::Water { deep: false });
            }
        }
        assert!(said(&lift(&mut w)).contains(&words().flood));
        assert!(w.in_flood().is_some());

        let (mut w, _) = at_heart(6);
        let rung = w.structure(w.delves.ground.prize.unwrap().0).pos;
        assert!(said(&lift(&mut w)).contains(&words().knell));
        assert_eq!(w.last_loud, Some(rung));

        let (mut w, _) = at_heart(10);
        let before = w.player().dread;
        assert!(said(&lift(&mut w)).contains(&words().dread));
        assert!(w.player().dread > before);
    }

    #[test]
    fn ground_walked_before_there_were_houses_is_made_again_with_one() {
        let mut w = abroad(7, map().camp());
        let (h, _) = w.houses().into_iter().next().unwrap();
        let mut bare = wild::generate(w.region().unwrap().seed, h);
        bare.mounds.clear();
        bare.delves = Delves::default();
        let mut shelf = MemoryShelf::default();
        crate::region::Shelf::put(&mut shelf, wild::SHELF + h as usize, &bare).unwrap();
        w.country.at = Some(h);
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert!(w.delve_here().is_some());
    }
}
