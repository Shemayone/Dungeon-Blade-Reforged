//! What stands by the way in the open country: nine lone tombs, and what
//! grows wild and is worth picking.
//!
//! A lone tomb is one great barrow by itself, laid out to a plan of its
//! own, with stones set before it and something laid inside for whoever
//! it was raised for. Five of them are sunk: built down round a chasm
//! ([`crate::shafts`]). The nine are the same in every game and lie in
//! other places in each ([`all_tombs`]). They go on the map when they
//! come in sight, or when somebody tells of one ([`World::hear_of_tomb`]).
//!
//! Plants stand on the ground of the hexagons, each kind on its own kind
//! of ground, and are sown when somebody walks there. Where they stand
//! follows from the seed of the land alone, so it costs nothing to keep;
//! only what has been picked is remembered, until it has grown again.
//! They can be looked for from the map as well ([`World::forage`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::barrows::PlanKind;
use crate::check::Difficulty;
use crate::country::{load, map, Hex};
use crate::entity::{ItemKind, ItemLocation, Make, Scenery, StructureId, StructureKind};
use crate::field::{stage_rng, SURFACE};
use crate::geom::GridPos;
use crate::ground;
use crate::loot::{Find, Rank};
use crate::rules::Skill;
use crate::tile::Tile;
use crate::world::{Event, World};
use crate::wound::Severity;

/// One of the lone tombs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tomb {
    Howe,
    Table,
    Ring,
    Door,
    /// The five with a chasm under them (`shafts.rs`).
    Well,
    Split,
    Steps,
    Post,
    Drop,
}

impl Tomb {
    pub const ALL: [Tomb; 9] = [
        Self::Howe,
        Self::Table,
        Self::Ring,
        Self::Door,
        Self::Well,
        Self::Split,
        Self::Steps,
        Self::Post,
        Self::Drop,
    ];

    /// Whether floors lie under its crypt, round a chasm.
    pub fn is_sunk(self) -> bool {
        self.def().sunk.is_some()
    }

    pub(crate) fn def(self) -> &'static TombDef {
        let found = data().tombs.iter().find(|t| t.tomb == self);
        found.expect("every tomb has its row")
    }

    pub fn words(self) -> &'static TombWords {
        &words().tombs[&self]
    }
}

/// What can be picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Plant {
    BogHerbs,
    Woundwort,
    Vervain,
    Monkshood,
    Resin,
}

impl Plant {
    pub const ALL: [Plant; 5] = [
        Self::BogHerbs,
        Self::Woundwort,
        Self::Vervain,
        Self::Monkshood,
        Self::Resin,
    ];

    /// What comes of picking it.
    pub fn item(self) -> ItemKind {
        match self {
            Self::BogHerbs => ItemKind::BogHerbs,
            Self::Woundwort => ItemKind::Woundwort,
            Self::Vervain => ItemKind::Vervain,
            Self::Monkshood => ItemKind::Monkshood,
            Self::Resin => ItemKind::PineResin,
        }
    }

    pub fn words(self) -> &'static PlantWords {
        &words().plants[&self]
    }
}

/// A hill by itself in the open country, a lone tomb's or a kept house's
/// (`delves.rs`): what the generator is to know to raise it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hill {
    pub footprint: (i32, i32),
    pub(crate) plan: PlanKind,
    pub state: &'static str,
    pub tier: u8,
    pub rank: Rank,
    pub lord: bool,
    pub wet: bool,
    pub(crate) stones: Stones,
}

/// The floor plan of a name, if there is one.
pub(crate) fn plan_named(name: &str) -> Option<PlanKind> {
    PlanKind::ALL.into_iter().find(|k| format!("{k:?}") == name)
}

/// How the ground before a tomb is set with stones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub(crate) enum Stones {
    /// Two rows that lead to the door.
    Avenue,
    /// Four great ones close before it.
    Table,
    /// All the way round.
    Ring,
    /// One on either side of the way in.
    Gate,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TombDef {
    pub tomb: Tomb,
    ground: Vec<String>,
    far: (u64, u64),
    pub footprint: (i32, i32),
    plan: String,
    pub state: String,
    pub tier: u8,
    pub rank: Rank,
    pub lord: bool,
    pub wet: bool,
    stones: Stones,
    prize: ItemKind,
    make: Make,
    /// What lies under the crypt, if anything does.
    #[serde(default)]
    pub sunk: Option<crate::shafts::Sunk>,
}

impl TombDef {
    #[cfg(test)]
    pub(crate) fn prize_kind(&self) -> ItemKind {
        self.prize
    }

    pub fn hill(&'static self) -> Hill {
        Hill {
            footprint: self.footprint,
            plan: plan_named(&self.plan).expect("checked as it loads"),
            state: &self.state,
            tier: self.tier,
            rank: self.rank,
            lord: self.lord,
            wet: self.wet,
            stones: self.stones,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WaysideData {
    tombs: Vec<TombDef>,
    told: u32,
    lot: i32,
    grows: BTreeMap<String, Vec<(Plant, u32)>>,
    pick_turns: u32,
    again_days: u64,
    pub forage_turns: u64,
    forage: (i32, u32),
    calm: i32,
}

impl WaysideData {
    fn parse(source: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(source).map_err(|e| {
            format!(
                "data/wayside.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        let bad = |what: &str| Err(format!("data/wayside.ron: {what}"));
        for tomb in Tomb::ALL {
            let rows: Vec<_> = d.tombs.iter().filter(|t| t.tomb == tomb).collect();
            let [row] = rows[..] else {
                return bad(&format!("{tomb:?} wants exactly one row"));
            };
            if plan_named(&row.plan).is_none() {
                return bad(&format!("no floor plan is called {}", row.plan));
            }
            if let Some(sunk) = &row.sunk {
                if !(1..=4).contains(&sunk.floors.len()) || sunk.half.0 < 5 || sunk.half.1 < 5 {
                    return bad(&format!("{tomb:?} has no chasm that can be cut"));
                }
            }
            if row.footprint.0 < 8 || row.footprint.1 < 8 {
                return bad(&format!("{tomb:?} is too small for a crypt"));
            }
        }
        let kinds: BTreeSet<&str> = map().ground.values().map(|g| g.key.as_str()).collect();
        let named = d.tombs.iter().flat_map(|t| &t.ground).chain(d.grows.keys());
        if let Some(key) = named.into_iter().find(|k| !kinds.contains(k.as_str())) {
            return bad(&format!("no ground is called {key}"));
        }
        if d.lot < 8 || d.again_days == 0 || d.forage.0 < 1 {
            return bad("lot, again_days and forage are more than nothing");
        }
        if d.grows
            .values()
            .any(|g| g.iter().map(|(_, n)| n).sum::<u32>() > 100)
        {
            return bad("more than every square has something growing in it");
        }
        Ok(d)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TombWords {
    pub name: String,
    pub note: String,
    pub seen: String,
    pub told: String,
    pub down: String,
    pub within: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantWords {
    pub name: String,
    pub look: String,
    pub found: String,
    pub spoiled: String,
}

/// How long it takes to go over a hexagon for herbs.
pub fn forage_turns() -> u64 {
    data().forage_turns
}

/// The words of `data/text/wayside.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaysideText {
    pub tombs: BTreeMap<Tomb, TombWords>,
    pub kind: String,
    pub on_the_way: String,
    pub been: String,
    pub plants: BTreeMap<Plant, PlantWords>,
    pub pick: String,
    pub not_now: String,
    pub forage: String,
    pub none_here: String,
    pub picked_over: String,
    pub picked_over_one: String,
    pub too_dark: String,
    pub foraged: String,
    pub foraged_none: String,
    pub calm: String,
    pub calmed_today: String,
    pub calm_note: String,
    pub calm_use: String,
    pub salve_use: String,
    pub salve_note: String,
    pub salve_none: String,
    pub salve_light: String,
    pub salve_serious: String,
}

impl WaysideText {
    fn parse(source: &str) -> Result<Self, String> {
        let t: Self = ron::from_str(&crate::text::fill(source)).map_err(|e| {
            format!(
                "data/text/wayside.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        if t.tombs.len() != Tomb::ALL.len() || t.plants.len() != Plant::ALL.len() {
            return Err("data/text/wayside.ron: a tomb or a plant wants its words".into());
        }
        Ok(t)
    }
}

pub(crate) fn data() -> &'static WaysideData {
    static DATA: OnceLock<WaysideData> = OnceLock::new();
    DATA.get_or_init(|| {
        load(
            "data/wayside.ron",
            include_str!("../../../data/wayside.ron"),
            WaysideData::parse,
        )
    })
}

pub fn words() -> &'static WaysideText {
    static WORDS: OnceLock<WaysideText> = OnceLock::new();
    WORDS.get_or_init(|| {
        load(
            "data/text/wayside.ron",
            include_str!("../../../data/text/wayside.ron"),
            WaysideText::parse,
        )
    })
}

const DAY: u64 = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;

/// What the ground in hand has growing on it, and what goes with whoever
/// walks there.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wayside {
    pub(crate) ground: Growing,
    pub(crate) rambles: Rambles,
}

/// It stays with the ground.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Growing {
    /// The day it was last seen to.
    pub(crate) sown: Option<u64>,
    /// Where something was picked, and the turn.
    pub(crate) picked: BTreeMap<(i32, i32), u64>,
}

/// It goes with the looter and the camp.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rambles {
    /// The lone tombs that are on the map, and those that were gone into.
    pub(crate) tombs: BTreeSet<Tomb>,
    pub(crate) entered: BTreeSet<Tomb>,
    /// The hexagons gone over from the map, and those where something was
    /// picked by hand, with the turn.
    pub(crate) foraged: BTreeMap<Hex, u64>,
    pub(crate) gathered: BTreeMap<Hex, u64>,
    /// The day of the last calming draught.
    pub(crate) calmed: Option<u64>,
}

/// Where the four tombs that are not sunk lie in a game of this seed.
pub fn lone_tombs(seed: u64) -> BTreeMap<Hex, Tomb> {
    let cairns = crate::wild::lone_cairns(seed);
    let rng = stage_rng(seed, "lone tombs");
    spread(false, rng, |h| cairns.contains_key(h))
}

/// Where the sunk ones lie: chosen after everything else that stands in
/// the open country, so that nothing of it had to move for them.
fn sunk_tombs(seed: u64) -> BTreeMap<Hex, Tomb> {
    let mut held: BTreeSet<Hex> = crate::wild::lone_cairns(seed).into_keys().collect();
    held.extend(lone_tombs(seed).into_keys());
    held.extend(crate::landmarks::landmarks(seed).into_keys());
    held.extend(crate::delves::kept_houses(seed).into_keys());
    held.extend(crate::homes::homes(seed).into_keys());
    let rng = stage_rng(seed, "sunk tombs");
    spread(true, rng, |h| held.contains(h))
}

/// Every tomb that lies by itself in the country, the sunk ones too. It is
/// asked for with every step over the map, so the last answer is kept.
pub fn all_tombs(seed: u64) -> BTreeMap<Hex, Tomb> {
    static LAST: Mutex<Option<(u64, BTreeMap<Hex, Tomb>)>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, tombs)) = last.as_ref().filter(|(s, _)| *s == seed) {
        return tombs.clone();
    }
    let mut tombs = lone_tombs(seed);
    tombs.extend(sunk_tombs(seed));
    *last = Some((seed, tombs.clone()));
    tombs
}

fn spread(
    sunk: bool,
    mut rng: crate::rng::Rng,
    held: impl Fn(&Hex) -> bool,
) -> BTreeMap<Hex, Tomb> {
    let m = map();
    let near = m.near_camp();
    let mut found: BTreeMap<Hex, Tomb> = BTreeMap::new();
    for def in data().tombs.iter().filter(|t| t.sunk.is_some() == sunk) {
        let fit = |h: &Hex, least: u64, most: u64| {
            def.ground.contains(&m.ground(*h).key)
                && m.from_camp(*h)
                    .is_some_and(|far| (least..=most).contains(&far))
                && !m.on_road(*h)
                && !m.is_place(*h)
                && !near.contains(h)
                && !held(h)
                && !found.contains_key(h)
                && !m.beside(*h).iter().any(|b| found.contains_key(b))
        };
        let mut free: Vec<Hex> = m.hexes().filter(|h| fit(h, def.far.0, def.far.1)).collect();
        if free.is_empty() {
            free = m.hexes().filter(|h| fit(h, 0, u64::MAX)).collect();
        }
        if !free.is_empty() {
            found.insert(rng.choose(&free), def.tomb);
        }
    }
    found
}

/// Sets the stones about a tomb, whose hill is `(x, y, w, h)`.
pub(crate) fn set_stones(world: &mut World, stones: Stones, (x, y, w, h): (i32, i32, i32, i32)) {
    let door = x + w / 2 - 1;
    let foot = y + h - 1;
    let mut at: Vec<(i32, i32, bool)> = Vec::new();
    match stones {
        Stones::Avenue => {
            for n in 0..5 {
                at.push((door - 3, foot + 3 + 4 * n, n == 0));
                at.push((door + 3, foot + 3 + 4 * n, n == 0));
            }
        }
        Stones::Table => {
            for (dx, dy) in [(-2, 3), (2, 3), (-2, 6), (2, 6)] {
                at.push((door + dx, foot + dy, true));
            }
        }
        Stones::Gate => {
            at.push((door - 2, foot + 2, true));
            at.push((door + 2, foot + 2, true));
        }
        Stones::Ring => {
            // An even step along an oval four tiles off the hill, open
            // before the door.
            let (cx, cy) = (x + w / 2, y + h / 2);
            let (rx, ry) = (w / 2 + 4, h / 2 + 4);
            for n in 0..20i32 {
                // The sine of every twentieth part of a turn, in thousandths.
                let sine = |n: i32| {
                    let n = n.rem_euclid(20);
                    let up = [0, 309, 588, 809, 951, 1000, 951, 809, 588, 309];
                    up[n as usize % 10] * if n < 10 { 1 } else { -1 }
                };
                let whole = |v: i32| (v + 500).div_euclid(1000);
                let a = cx + whole(sine(n) * rx);
                let b = cy - whole(sine(n + 5) * ry);
                if (a - door).abs() > 1 || b < foot {
                    at.push((a, b, n % 5 == 0));
                }
            }
        }
    }
    for (a, b, carved) in at {
        let pos = GridPos::new(SURFACE, a, b);
        let surface = &mut world.levels[SURFACE];
        let free = surface
            .cell(a, b)
            .is_some_and(|c| c.structures.is_empty() && !matches!(c.tile, Tile::Mound(_)));
        if !free || !ground::inside(a, b) {
            continue;
        }
        if !matches!(surface.tile(a, b), Tile::Grass { .. }) {
            surface.set_tile(a, b, Tile::Grass { variant: 3 });
        }
        world.spawn_structure(
            StructureKind::Scenery(if carved {
                Scenery::CarvedStone
            } else {
                Scenery::StandingStone
            }),
            pos,
        );
    }
}

/// Lays the piece a tomb is known for with whoever it was raised for, or
/// in whatever else in it has room.
pub(crate) fn lay_prize(world: &mut World, tomb: Tomb, chief: Option<StructureId>) {
    let def = tomb.def();
    let mut find = Find::made(def.prize, def.make);
    find.notable = true;
    if def.prize == ItemKind::GemNecklace {
        find.gem = Some(crate::entity::GemKind::Ruby);
    }
    let all = (0..world.structures.len() as u32).map(StructureId);
    let stores: Vec<_> = chief
        .into_iter()
        .chain(all)
        .filter_map(|s| {
            let st = world.structure(s);
            matches!(
                st.kind,
                StructureKind::Sarcophagus | StructureKind::Coffin | StructureKind::Chest
            )
            .then_some(st.container)?
        })
        .collect();
    for store in stores {
        if world.put(find, ItemLocation::Container(store)).is_some() {
            return;
        }
    }
}

/// What stands on a hexagon's ground, picked or not.
fn plants(seed: u64, h: Hex) -> Vec<(i32, i32, Plant)> {
    let d = data();
    let (a, b) = ground::place_of(h, 0, 0);
    let mut out = Vec::new();
    for cy in b.div_euclid(d.lot)..=(b + ground::HEIGHT).div_euclid(d.lot) {
        for cx in a.div_euclid(d.lot)..=(a + ground::WIDTH).div_euclid(d.lot) {
            let n = ground::roll(seed, 60, cx, cy);
            let (gx, gy) = (
                cx * d.lot + (n >> 8) as i32 % d.lot,
                cy * d.lot + (n >> 20) as i32 % d.lot,
            );
            let (x, y) = (gx - a, gy - b);
            if !ground::inside(x, y) {
                continue;
            }
            let mut lot = n % 100;
            let grows = ground::key_at((gx, gy)).and_then(|key| d.grows.get(key));
            for &(plant, chance) in grows.into_iter().flatten() {
                if lot < chance {
                    out.push((x, y, plant));
                    break;
                }
                lot -= chance;
            }
        }
    }
    out
}

/// What may be found on a hexagon by looking for it from the map.
fn finds_on(h: Hex) -> &'static [(Plant, u32)] {
    data()
        .grows
        .get(&map().ground(h).key)
        .map_or(&[], |g| g.as_slice())
}

fn say(events: &mut Vec<Event>, line: &str) {
    events.push(Event::Message(line.into()));
}

impl World {
    // ---- the tombs -----------------------------------------------------

    /// The lone tomb on a hexagon, known or not.
    pub(crate) fn tomb_on(&self, h: Hex) -> Option<Tomb> {
        all_tombs(self.region.as_ref()?.seed).get(&h).copied()
    }

    /// The lone tombs on the map, and whether each has been gone into.
    pub fn tombs_known(&self) -> Vec<(Hex, Tomb, bool)> {
        let Some(region) = &self.region else {
            return Vec::new();
        };
        let known = &self.wayside.rambles;
        all_tombs(region.seed)
            .into_iter()
            .filter(|(_, t)| known.tombs.contains(t))
            .map(|(h, t)| (h, t, known.entered.contains(&t)))
            .collect()
    }

    /// Marks the tombs that can be seen from a hexagon.
    pub(crate) fn look_for_tombs(&mut self, h: Hex, events: &mut Vec<Event>) {
        let Some(region) = &self.region else {
            return;
        };
        let all = all_tombs(region.seed);
        if self.wayside.rambles.tombs.len() == all.len() {
            return;
        }
        let m = map();
        let sight = m.round(h, m.ground(h).sight);
        for (at, tomb) in all {
            if sight.contains(&at) && self.wayside.rambles.tombs.insert(tomb) {
                say(events, &tomb.words().seen);
            }
        }
    }

    /// The lone tomb nearest to the camp that is not on the map.
    pub(crate) fn unheard_tomb(&self) -> Option<(Hex, Tomb)> {
        all_tombs(self.region.as_ref()?.seed)
            .into_iter()
            .filter(|(_, t)| !self.wayside.rambles.tombs.contains(t))
            .min_by_key(|(h, _)| map().from_camp(*h))
    }

    /// Marks every lone tomb on these hexagons, and names the new ones.
    pub(crate) fn mark_tombs(&mut self, view: &BTreeSet<Hex>) -> Vec<String> {
        let all = self.region.as_ref().map(|r| all_tombs(r.seed));
        let near = all.unwrap_or_default().into_iter();
        near.filter(|(h, t)| view.contains(h) && self.wayside.rambles.tombs.insert(*t))
            .map(|(_, t)| t.words().name.clone())
            .collect()
    }

    /// Somebody tells the looter of a lone tomb that is not on their map:
    /// it is marked, and what is said of it comes back. None if there is
    /// no more to tell.
    pub fn hear_of_tomb(&mut self) -> Option<&'static str> {
        let (at, tomb) = self.unheard_tomb()?;
        self.wayside.rambles.tombs.insert(tomb);
        self.country.seen.insert(at);
        Some(&tomb.words().told)
    }

    /// A digger who has been got to talk may know of one.
    pub(crate) fn told_on_the_way(&mut self, events: &mut Vec<Event>) {
        let more = self.unheard_tomb().is_some()
            || self.unheard_landmark().is_some()
            || self.unheard_delve().is_some();
        if more && self.play_rng.percent(data().told) {
            if let Some(line) = self.hear_of_place() {
                say(events, &words().on_the_way.replace("{place}", line));
            }
        }
    }

    /// What is said on coming to a hexagon with a tomb on it.
    pub(crate) fn come_to_tomb(&mut self, h: Hex, events: &mut Vec<Event>) {
        if let Some(tomb) = self.tomb_on(h).filter(|_| !self.mounds.is_empty()) {
            if !self.wayside.rambles.entered.contains(&tomb) {
                say(events, &tomb.words().down);
            }
        }
    }

    /// The first time below, in the crypt of a hexagon's tomb.
    pub(crate) fn within_tomb(&mut self, h: Hex, events: &mut Vec<Event>) {
        if let Some(tomb) = self.tomb_on(h) {
            self.wayside.rambles.tombs.insert(tomb);
            if self.wayside.rambles.entered.insert(tomb) {
                say(events, &tomb.words().within);
            }
        }
    }

    // ---- what grows ----------------------------------------------------

    /// Turns until what was picked at one time has grown again, if it has
    /// not.
    fn still_bare(&self, picked: Option<&u64>) -> Option<u64> {
        let again = picked? + data().again_days * DAY;
        again.checked_sub(self.turn()).filter(|n| *n > 0)
    }

    /// Stands up what grows on the open ground in hand, once a day.
    pub(crate) fn sow(&mut self) {
        let today = self.turn() / DAY;
        let (Some(h), Some(region)) = (self.hexagon(), &self.region) else {
            return;
        };
        if self.wayside.ground.sown == Some(today) {
            return;
        }
        let foraged = self.wayside.rambles.foraged.get(&h).copied();
        let bare = self.still_bare(foraged.as_ref()).is_some();
        let fresh = |since: Option<u64>| foraged.is_some_and(|f| since.is_none_or(|s| s * DAY < f));
        // Gone over from the map since anybody was down here.
        let stripped = bare && fresh(self.wayside.ground.sown);
        for (x, y, plant) in plants(region.seed, h) {
            let at = GridPos::new(SURFACE, x, y);
            let kind = StructureKind::Scenery(Scenery::Herb(plant));
            let Some(cell) = self.levels[SURFACE].cell(x, y) else {
                continue;
            };
            let standing = cell
                .structures
                .iter()
                .copied()
                .find(|s| self.structure(*s).kind == kind);
            if let Some(s) = standing {
                if stripped {
                    self.remove_structure(s);
                }
                continue;
            }
            let room = cell.structures.is_empty() && matches!(cell.tile, Tile::Grass { .. });
            let picked = self.wayside.ground.picked.get(&(x, y));
            let wild = self.on_open_land(at) && self.village_tile(at).is_none();
            if room && !bare && self.still_bare(picked).is_none() && wild {
                self.wayside.ground.picked.remove(&(x, y));
                self.spawn_structure(kind, at);
            }
        }
        self.wayside.ground.sown = Some(today);
    }

    /// The plant a structure is, if it is one.
    pub fn plant_of(&self, s: StructureId) -> Option<Plant> {
        match self.structure(s) {
            st if st.gone => None,
            st => match st.kind {
                StructureKind::Scenery(Scenery::Herb(plant)) => Some(plant),
                _ => None,
            },
        }
    }

    /// Picks what stands on or beside the looter's tile.
    pub(crate) fn pick_plant(&mut self, s: StructureId, events: &mut Vec<Event>) -> u32 {
        let Some(plant) = self.plant_of(s) else {
            events.push(Event::Blocked);
            return cost::FREE;
        };
        if let Some(near) = self.hunter_in_view() {
            let who = self.actor_name(near);
            say(events, &words().not_now.replace("{who}", who));
            return cost::FREE;
        }
        let at = self.structure(s).pos;
        let now = self.turn();
        self.remove_structure(s);
        self.wayside.ground.picked.insert((at.x, at.y), now);
        if let Some(h) = self.hexagon() {
            self.wayside.rambles.gathered.insert(h, now);
        }
        let result = self.gather_check(Skill::Lore, Difficulty::Easy, events);
        let t = plant.words();
        if result.success {
            say(events, &t.found);
            for _ in 0..1 + u32::from(result.degrees >= 1) {
                self.hand(Find::plain(plant.item()), events);
            }
        } else {
            say(events, &t.spoiled);
        }
        data().pick_turns * cost::STEP
    }

    /// Why the looter cannot look for herbs on the hexagon they stand on
    /// in the country, if they cannot.
    pub fn cannot_forage(&self) -> Option<String> {
        let t = words();
        let Some(h) = self.abroad().filter(|h| !finds_on(*h).is_empty()) else {
            return Some(t.none_here.clone());
        };
        let r = &self.wayside.rambles;
        let bare = [&r.foraged, &r.gathered]
            .into_iter()
            .filter_map(|times| self.still_bare(times.get(&h)))
            .max();
        if let Some(turns) = bare {
            return Some(match turns.div_ceil(DAY) {
                1 => t.picked_over_one.clone(),
                days => t.picked_over.replace("{days}", &days.to_string()),
            });
        }
        self.country_night().then(|| t.too_dark.clone())
    }

    /// Whether anything grows where the looter stands in the country.
    pub fn herbs_here(&self) -> bool {
        self.abroad().is_some_and(|h| {
            !finds_on(h).is_empty() && h != map().camp() && self.field_on(h).is_none()
        })
    }

    /// Goes over a hexagon from the map for what grows on it.
    pub(crate) fn forage(&mut self, events: &mut Vec<Event>) {
        let (Some(h), true) = (self.abroad(), self.herbs_here()) else {
            say(events, &words().none_here);
            return;
        };
        if let Some(why) = self.cannot_forage() {
            say(events, &why);
            return;
        }
        let d = data();
        self.skip(d.forage_turns, events);
        if self.over.is_some() {
            return;
        }
        let now = self.turn();
        self.wayside.rambles.foraged.insert(h, now);
        let result = self.gather_check(Skill::Lore, Difficulty::Standard, events);
        if result.success {
            let count = self.play_rng.range(1, d.forage.0) as u32 + d.forage.1;
            let mut got: BTreeMap<Plant, u32> = BTreeMap::new();
            for _ in 0..count + result.degrees.min(2) {
                let plant = crate::data::pick(&mut self.play_rng, finds_on(h));
                *got.entry(plant).or_default() += 1;
            }
            let what: Vec<String> = got
                .iter()
                .map(|(plant, n)| format!("{n} {}", plant.item().name()))
                .collect();
            say(
                events,
                &words().foraged.replace("{what}", &what.join(" and ")),
            );
            for (plant, n) in got {
                for _ in 0..n {
                    self.hand(Find::plain(plant.item()), events);
                }
            }
        } else {
            say(events, &words().foraged_none);
        }
        self.risk_here(100, events);
    }

    // ---- what is made of them ------------------------------------------

    /// The line for a salve or a calming draught in the pack: what it is
    /// called, a note, and whether it can be used.
    pub(crate) fn remedy_label(&self, kind: ItemKind) -> Option<(String, String, bool)> {
        let t = words();
        match kind {
            ItemKind::WoundSalve => {
                let live = self.salve_goes_on().is_some();
                let note = if live { &t.salve_note } else { &t.salve_none };
                Some((t.salve_use.clone(), note.clone(), live))
            }
            ItemKind::CalmingDraught => {
                let live = self.wayside.rambles.calmed != Some(self.turn() / DAY);
                let note = if live {
                    t.calm_note.replace("{calm}", &data().calm.to_string())
                } else {
                    t.calmed_today.clone()
                };
                Some((t.calm_use.clone(), note, live))
            }
            _ => None,
        }
    }

    /// The wound a salve is best put on: a serious one that nobody has
    /// dressed, then a light one.
    fn salve_goes_on(&self) -> Option<usize> {
        let wounds = &self.player().health.wounds;
        let serious = wounds
            .iter()
            .position(|w| w.severity == Severity::Serious && !w.treated);
        serious.or_else(|| wounds.iter().position(|w| w.severity == Severity::Light))
    }

    pub(crate) fn use_salve(&mut self, events: &mut Vec<Event>) {
        let Some(n) = self.salve_goes_on() else {
            return;
        };
        let wound = self.player().health.wounds[n];
        let line = if wound.severity == Severity::Light {
            self.remove_wound(n);
            &words().salve_light
        } else {
            self.treat_wound(n);
            &words().salve_serious
        };
        say(events, &line.replace("{place}", wound.location.name()));
    }

    pub(crate) fn drink_calm(&mut self, events: &mut Vec<Event>) {
        self.wayside.rambles.calmed = Some(self.turn() / DAY);
        let p = self.player_mut();
        let eased = data().calm.min(p.dread).max(0);
        p.dread -= eased;
        say(events, &words().calm.replace("{eased}", &eased.to_string()));
    }

    // ---- for the test scripts ------------------------------------------

    /// On the map, "tomb N" stands the looter on the hexagon of the Nth
    /// lone tomb and "herbs KEY" on the nearest of a kind of ground; on
    /// the ground, "plant" stands them beside the nearest thing to pick.
    pub fn qa_wayside(&mut self, what: &str) {
        let m = map();
        let on_map = if let Some(n) = what.strip_prefix("tomb ") {
            let n: usize = n.parse().unwrap_or(0);
            let seed = self.region.as_ref().map_or(0, |r| r.seed);
            all_tombs(seed)
                .into_iter()
                .find(|(_, t)| Tomb::ALL.get(n) == Some(t))
                .map(|(h, _)| h)
        } else if let Some(key) = what.strip_prefix("herbs ") {
            m.hexes()
                .filter(|h| m.ground(*h).key == key && !m.is_place(*h) && !m.on_road(*h))
                .filter(|h| m.from_camp(*h).is_some())
                .min_by_key(|h| m.from_camp(*h))
        } else {
            None
        };
        if let Some(h) = on_map.filter(|_| self.country.at.is_some()) {
            self.country.at = Some(h);
            self.look_round(h, &mut Vec::new());
        }
        if what == "plant" && self.country.at.is_none() {
            let from = self.player().pos;
            let near = (0..self.structures.len() as u32)
                .map(StructureId)
                .filter(|s| self.plant_of(*s).is_some())
                .map(|s| self.structure(s).pos)
                .min_by_key(|p| p.distance(from));
            let beside = near.and_then(|p| {
                [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .into_iter()
                    .map(|(dx, dy)| p.offset(dx, dy))
                    .find(|p| self.creature_can_enter(*p))
            });
            if let Some(at) = beside {
                self.player_mut().pos = at;
                self.refresh_sight();
            }
        }
    }

    /// The tombs and the herbs for the test scripts.
    pub fn wayside_line(&self) -> String {
        let standing = (0..self.structures.len() as u32)
            .filter(|s| self.plant_of(StructureId(*s)).is_some())
            .count();
        let carried: u32 = Plant::ALL
            .iter()
            .map(|p| self.carried_count(p.item()))
            .sum();
        let r = &self.wayside.rambles;
        format!(
            "tombs {} entered {} plants {standing} picked {} foraged {} carried {carried}",
            r.tombs.len(),
            r.entered.len(),
            self.wayside.ground.picked.len(),
            r.foraged.len(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::region::MemoryShelf;
    use crate::wild;
    use crate::world::{Interaction, InteractionTarget};

    /// A looter out on the map on a hexagon, by day, whatever the way.
    fn abroad(seed: u64, h: Hex) -> World {
        let b = Background::Thief;
        let mut w = World::new_region_game(seed, "Ansa", b.character(), Some(b), &mut |_| {});
        w.no_wandering = true;
        if !w.at_camp() {
            w.travel(&mut Vec::new());
        }
        w.player_mut().pos = w.camp.gate.unwrap();
        w.country.at = Some(h);
        w.set_on_trail(true);
        w
    }

    fn seed_of(w: &World) -> u64 {
        w.region().unwrap().seed
    }

    fn said(events: &[Event]) -> String {
        let lines = events.iter().filter_map(|e| match e {
            Event::Message(m) => Some(m.as_str()),
            _ => None,
        });
        lines.collect::<Vec<_>>().join(" ")
    }

    fn nearest(key: &str) -> Hex {
        let m = map();
        m.hexes()
            .filter(|h| m.ground(*h).key == key && !m.is_place(*h) && !m.on_road(*h))
            .filter(|h| m.from_camp(*h).is_some())
            .min_by_key(|h| m.from_camp(*h))
            .unwrap()
    }

    #[test]
    fn the_tombs_lie_apart_on_ground_of_their_own_and_elsewhere_every_game() {
        let m = map();
        let mut places = BTreeSet::new();
        for seed in 0..60 {
            let all = all_tombs(seed);
            assert_eq!(all.len(), Tomb::ALL.len(), "seed {seed}");
            assert_eq!(all, all_tombs(seed));
            let cairns = wild::lone_cairns(seed);
            for (h, tomb) in &all {
                let def = tomb.def();
                assert!(def.ground.contains(&m.ground(*h).key));
                assert!(!m.is_place(*h) && !m.on_road(*h) && !cairns.contains_key(h));
                let far = m.from_camp(*h).unwrap();
                assert!((def.far.0..=def.far.1).contains(&far), "{tomb:?} {far}");
            }
            places.insert(all.into_keys().collect::<Vec<_>>());
        }
        assert!(places.len() > 50, "{}", places.len());
    }

    #[test]
    fn every_tomb_is_one_great_barrow_as_its_row_has_it() {
        for seed in 1..4 {
            for (h, tomb) in all_tombs(seed) {
                let def = tomb.def();
                let w = wild::generate(seed, h);
                assert_eq!(wild::faults(&w), Vec::<String>::new(), "{seed} {tomb:?}");
                assert_eq!(w.mounds().len(), 1);
                let info = &w.mound_info[0];
                assert_eq!(info.tier, def.tier);
                assert_eq!(info.lair, def.lord);
                assert_eq!(w.lords().len(), usize::from(def.lord));
                assert!((3..=8).contains(&info.chambers), "{} rooms", info.chambers);
                let prize = (0..w.items.len()).any(|i| {
                    let item = &w.items[i];
                    item.kind == def.prize
                        && item.make == Some(def.make)
                        && matches!(item.location, ItemLocation::Container(_))
                });
                assert!(prize, "{seed} {tomb:?} has no {:?}", def.prize);
                let stones = w
                    .structures
                    .iter()
                    .filter(|s| {
                        matches!(
                            s.kind,
                            StructureKind::Scenery(Scenery::CarvedStone | Scenery::StandingStone)
                        ) && s.pos.distance(w.mounds()[0].0) < 26
                    })
                    .count();
                assert!(stones >= 2, "{tomb:?} has {stones} stones");
            }
        }
    }

    #[test]
    fn a_tomb_goes_on_the_map_when_it_is_in_sight_or_told_of() {
        let mut w = abroad(7, map().camp());
        let all = all_tombs(seed_of(&w));
        assert!(w.tombs_known().is_empty());
        let (h, tomb) = all.iter().next().unwrap();
        let mut events = Vec::new();
        w.look_round(*h, &mut events);
        assert!(said(&events).contains(&tomb.words().seen));
        let before = w.tombs_known().len();
        let mut told = 0;
        while let Some(line) = w.hear_of_tomb() {
            assert!(!line.contains('['));
            told += 1;
        }
        assert_eq!(before + told, Tomb::ALL.len());
        assert!(w.tombs_known().iter().all(|(h, ..)| w.country_seen(*h)));
        let kept: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        assert_eq!(kept.wayside, w.wayside);
    }

    #[test]
    fn a_looter_goes_down_to_a_tomb_and_what_they_know_goes_home_with_them() {
        let mut w = abroad(7, map().camp());
        let (h, tomb) = all_tombs(seed_of(&w)).into_iter().next().unwrap();
        w.country.at = Some(h);
        let mut shelf = MemoryShelf::default();
        let events = wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert!(
            said(&events).contains(&tomb.words().down),
            "{}",
            said(&events)
        );
        assert_eq!(w.mounds().len(), 1);
        let mut events = Vec::new();
        w.within_tomb(h, &mut events);
        w.within_tomb(h, &mut events);
        assert_eq!(said(&events), tomb.words().within);
        wild::to_map(&mut w, &mut shelf).unwrap();
        let been: Vec<_> = w.tombs_known().into_iter().filter(|t| t.2).collect();
        assert_eq!(been, vec![(h, tomb, true)]);
    }

    #[test]
    fn ground_walked_before_there_were_tombs_is_made_again_with_one() {
        let mut w = abroad(7, map().camp());
        let seed = seed_of(&w);
        let h = *all_tombs(seed).keys().next().unwrap();
        let mut bare = wild::generate(seed, nearest("hills"));
        bare.mounds.clear();
        bare.wild.ground = Some(h);
        let mut shelf = MemoryShelf::default();
        crate::region::Shelf::put(&mut shelf, wild::SHELF + h as usize, &bare).unwrap();
        w.country.at = Some(h);
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(w.mounds().len(), 1);
    }

    #[test]
    fn every_kind_of_ground_grows_its_own_and_not_too_much_of_it() {
        for (key, grows) in &data().grows {
            let h = nearest(key);
            let mut own = 0;
            for seed in 0..6 {
                let all = plants(seed, h);
                assert_eq!(all, plants(seed, h));
                assert!(all.len() < 40, "{key} {}", all.len());
                own += all
                    .iter()
                    .filter(|(_, _, p)| grows.iter().any(|(g, _)| g == p))
                    .count();
            }
            assert!(own >= 12, "{key} grows {own} in six games");
        }
    }

    /// Down on the ground of the nearest hexagon of a kind.
    fn down(key: &str) -> (World, MemoryShelf, Hex) {
        let h = nearest(key);
        let mut w = abroad(11, h);
        let mut shelf = MemoryShelf::default();
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        (w, shelf, h)
    }

    fn standing(w: &World) -> Vec<StructureId> {
        (0..w.structures.len() as u32)
            .map(StructureId)
            .filter(|s| {
                w.plant_of(*s).is_some() && {
                    let p = w.structure(*s).pos;
                    let cell = w.levels[p.level].cell(p.x, p.y).unwrap();
                    cell.structures.contains(s)
                }
            })
            .collect()
    }

    #[test]
    fn a_plant_is_picked_once_and_grows_again_in_a_week() {
        let (mut w, mut shelf, h) = down("oaks");
        let all = standing(&w);
        assert!(all.len() >= 3, "{}", all.len());
        w.qa_wayside("plant");
        let here = w.player().pos;
        let plant = *all
            .iter()
            .min_by_key(|s| w.structure(**s).pos.distance(here))
            .unwrap();
        let at = w.structure(plant).pos;
        let pick = (InteractionTarget::Structure(plant), Interaction::Pick);
        assert_eq!(w.default_interaction(at), Some(pick));
        assert!(w.is_passable(at), "it is no wall");
        let turn = w.turn();
        w.player_mut().character.set_skill(Skill::Lore, 6, 999);
        let events = w.perform(Action::Interact(pick.0, pick.1));
        assert_eq!(w.turn() - turn, data().pick_turns as u64);
        assert!(events.iter().any(|e| matches!(e, Event::Check(_))));
        assert_eq!(standing(&w).len(), all.len() - 1);
        // The map gives nothing more of this ground now.
        wild::to_map(&mut w, &mut shelf).unwrap();
        assert!(w.cannot_forage().unwrap().contains("7 more days"));
        w.time += DAY * crate::schedule::TURN;
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(standing(&w).len(), all.len() - 1, "a day is too soon");
        wild::to_map(&mut w, &mut shelf).unwrap();
        w.time += 7 * DAY * crate::schedule::TURN;
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(standing(&w).len(), all.len());
        assert_eq!(w.hexagon(), Some(h));
    }

    #[test]
    fn looking_from_the_map_takes_two_hours_and_strips_the_ground() {
        let h = nearest("oaks");
        let mut found = 0;
        for seed in 0..12 {
            let mut w = abroad(11, h);
            w.play_rng = crate::rng::Rng::new(seed);
            assert!(w.herbs_here() && w.cannot_forage().is_none());
            let turn = w.turn();
            w.perform(Action::Forage);
            assert_eq!(w.turn() - turn, data().forage_turns);
            let n = w.carried_count(ItemKind::Woundwort);
            assert!(n == 0 || n >= 2, "{n}");
            found += n;
            // And once only.
            assert!(w.cannot_forage().is_some());
            w.perform(Action::Forage);
            assert_eq!(w.turn() - turn, data().forage_turns);
        }
        assert!(found > 0);
        // Whoever was there before finds it bare, and later grown again.
        let (mut w, mut shelf, _) = down("oaks");
        let all = standing(&w).len();
        wild::to_map(&mut w, &mut shelf).unwrap();
        w.perform(Action::Forage);
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(standing(&w).len(), all, "the same day nobody looks again");
        wild::to_map(&mut w, &mut shelf).unwrap();
        w.time += DAY * crate::schedule::TURN;
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(standing(&w).len(), 0);
    }

    #[test]
    fn nothing_is_picked_in_the_dark_or_where_nothing_grows() {
        let mut w = abroad(11, nearest("oaks"));
        w.time += (crate::light::DAY_TURNS + 600) * crate::schedule::TURN;
        assert!(w.country_night());
        assert_eq!(
            w.cannot_forage().as_deref(),
            Some(words().too_dark.as_str())
        );
        let w = abroad(11, nearest("farmland"));
        assert!(!w.herbs_here());
        assert_eq!(
            w.cannot_forage().as_deref(),
            Some(words().none_here.as_str())
        );
    }

    #[test]
    fn a_salve_closes_a_light_wound_and_a_draught_calms_once_a_day() {
        use crate::wound::Location;
        let (mut w, _, _) = down("oaks");
        for kind in [ItemKind::WoundSalve, ItemKind::CalmingDraught] {
            for _ in 0..2 {
                w.hand(Find::plain(kind), &mut Vec::new());
            }
        }
        let id = |w: &World, kind| {
            let all = w.carried_items();
            all.into_iter().find(|i| w.item(*i).kind == kind).unwrap()
        };
        let salve = id(&w, ItemKind::WoundSalve);
        w.perform(Action::UseItem(salve));
        assert_eq!(w.carried_count(ItemKind::WoundSalve), 2, "no wound, no use");
        w.add_wound(Location::Legs, Severity::Light, &mut Vec::new());
        w.add_wound(Location::Body, Severity::Serious, &mut Vec::new());
        w.perform(Action::UseItem(salve));
        assert!(w.player().health.wounds.iter().any(|x| x.treated));
        let salve = id(&w, ItemKind::WoundSalve);
        w.perform(Action::UseItem(salve));
        assert_eq!(w.player().health.wounds.len(), 1);
        w.player_mut().dread = 5;
        for left in [2, 2] {
            let draught = id(&w, ItemKind::CalmingDraught);
            w.perform(Action::UseItem(draught));
            assert_eq!(w.player().dread, left);
        }
        assert_eq!(w.carried_count(ItemKind::CalmingDraught), 1);
    }
}
