//! The small places of the open country: an old camp, a bee tree, a
//! sheepfold on the hill. Each kind of ground has its own, a few to a
//! hexagon, always in the same places. Most can be gone over once for what
//! somebody left; some keep the rain off, one can be drunk from, and at
//! some people leave a coin. The numbers are in `data/spots.ron`, the
//! words in `data/text/spots.ron`.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::ActorKind;
use crate::ai::State;
use crate::check::{Difficulty, Modifier};
use crate::country::Hex;
use crate::entity::{ItemKind, OpenState, StructureId, StructureKind};
use crate::field::SURFACE;
use crate::geom::GridPos;
use crate::ground;
use crate::rules::Skill;
use crate::tile::{Cover, Tile};
use crate::world::{Event, World};

/// One of the small places. New ones go at the end: they are saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Spot {
    OldCamp,
    Hide,
    Charcoal,
    BeeTree,
    HollowOak,
    Den,
    Boundary,
    Peat,
    Bothy,
    Fold,
    Spring,
    Overhang,
    Cart,
    Weir,
    Boat,
    Haystack,
    Shrine,
    Offerings,
    Scarecrow,
    Plough,
    Pitfall,
    Windfall,
    Landing,
    Eyrie,
}

impl Spot {
    pub const ALL: [Spot; 24] = [
        Self::OldCamp,
        Self::Hide,
        Self::Charcoal,
        Self::BeeTree,
        Self::HollowOak,
        Self::Den,
        Self::Boundary,
        Self::Peat,
        Self::Bothy,
        Self::Fold,
        Self::Spring,
        Self::Overhang,
        Self::Cart,
        Self::Weir,
        Self::Boat,
        Self::Haystack,
        Self::Shrine,
        Self::Offerings,
        Self::Scarecrow,
        Self::Plough,
        Self::Pitfall,
        Self::Windfall,
        Self::Landing,
        Self::Eyrie,
    ];

    fn def(self) -> &'static SpotDef {
        &DATA.spots[self as usize]
    }

    fn words(self) -> &'static SpotWords {
        &WORDS.spots[&self]
    }

    pub fn name(self) -> &'static str {
        &self.words().name
    }

    pub fn examine(self) -> &'static str {
        &self.words().look
    }

    pub(crate) fn is_solid(self) -> bool {
        self.def().solid
    }

    pub(crate) fn has_roof(self) -> bool {
        self.def().roof
    }

    pub(crate) fn has_water(self) -> bool {
        self.def().water
    }
}

/// What can be done at one, besides what living out allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SpotAct {
    Search,
    Offer,
    /// A share of what was caught.
    Share,
}

impl SpotAct {
    pub fn label(self) -> &'static str {
        match self {
            Self::Search => &WORDS.search,
            Self::Offer => &WORDS.offer,
            Self::Share => &WORDS.share,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpotDef {
    spot: Spot,
    #[serde(default)]
    shore: bool,
    #[serde(default)]
    over: bool,
    #[serde(default)]
    furrow: bool,
    #[serde(default)]
    solid: bool,
    #[serde(default)]
    roof: bool,
    #[serde(default)]
    water: bool,
    #[serde(default)]
    offer: bool,
    #[serde(default)]
    finds: Vec<(ItemKind, (i32, i32), u32)>,
    #[serde(default)]
    silver: (i32, i32),
    #[serde(default)]
    again: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OfferDef {
    silver: u32,
    calm: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShareDef {
    days: u64,
    catches: u32,
    stealth: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpotData {
    lot: i32,
    stands: BTreeMap<String, Vec<(Spot, u32)>>,
    shore: Vec<(Spot, u32)>,
    spots: Vec<SpotDef>,
    search_turns: u32,
    offer_turns: u32,
    offer: OfferDef,
    share: ShareDef,
    stings: i32,
    seen_at: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpotWords {
    name: String,
    look: String,
    sight: String,
    found: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpotText {
    not_now: String,
    search: String,
    offer: String,
    share: String,
    shared: String,
    pub(crate) favour: String,
    more: String,
    silver: String,
    gone_over: String,
    not_yet: String,
    offered: String,
    offered_today: String,
    offer_poor: String,
    smoked_out: String,
    stung: String,
    slow_hand: String,
    bear_home: String,
    spots: BTreeMap<Spot, SpotWords>,
}

static DATA: LazyLock<SpotData> = LazyLock::new(|| {
    let data: SpotData =
        ron::from_str(include_str!("../../../data/spots.ron")).expect("data/spots.ron");
    let in_order = data.spots.iter().map(|d| d.spot).eq(Spot::ALL);
    assert!(in_order, "data/spots.ron: a row for each, in their order");
    data
});

static WORDS: LazyLock<SpotText> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/spots.ron")).expect("data/text/spots.ron")
});

fn say(events: &mut Vec<Event>, line: &str) {
    events.push(Event::Message(line.into()));
}

/// "bothies", "bog posts".
fn plural(name: &str) -> String {
    match name.strip_suffix('y') {
        _ if name.ends_with('s') => name.to_string(),
        Some(stem) => format!("{stem}ies"),
        None => format!("{name}s"),
    }
}

/// Draws one from a list of shares in a hundred, or none.
fn drawn(list: &[(Spot, u32)], roll: u32) -> Option<Spot> {
    let mut left = roll % 100;
    for &(spot, share) in list {
        if left < share {
            return Some(spot);
        }
        left -= share;
    }
    None
}

/// Which of them a kind of ground has, for the map of the country.
pub fn spots_of(key: &str) -> impl Iterator<Item = Spot> {
    DATA.stands
        .get(key)
        .into_iter()
        .flatten()
        .map(|(spot, _)| *spot)
}

impl World {
    /// Whether the ground is clear enough for one here: its own tile and
    /// those beside and behind it, which its picture covers.
    fn room_for_spot(&self, at: GridPos, spot: Spot) -> bool {
        let level = &self.levels[SURFACE];
        let clear = |x: i32, y: i32| {
            level.cell(x, y).is_some_and(|c| {
                matches!(c.tile, Tile::Grass { .. })
                    && c.tile.growth().is_none()
                    && !c.has_entities()
            }) && self.actor_at(GridPos::new(SURFACE, x, y)).is_none()
        };
        let wet = |x: i32, y: i32| matches!(level.tile(x, y), Tile::Water { .. });
        let apart = at.distance(self.player().pos) > 3;
        apart
            && self.open_place(at).is_some()
            && clear(at.x, at.y)
            && clear(at.x, at.y + 1)
            && (!spot.def().furrow || level.tile(at.x, at.y).cover() == Some(Cover::Plough))
            && if spot.def().over {
                (1..=2).all(|d| wet(at.x, at.y - d))
            } else if spot.def().shore {
                (-1..=1).any(|d| wet(at.x + d, at.y - 1) || wet(at.x + d, at.y))
            } else {
                (-1..=1).all(|dx| (-1..=0).all(|dy| clear(at.x + dx, at.y + dy)))
            }
    }

    /// Stands the small places of a hexagon on its ground, once.
    pub(crate) fn set_spots(&mut self) {
        if self.bush.patch.spots.is_some() {
            return;
        }
        let (Some(h), Some(region)) = (self.in_the_wild(), &self.region) else {
            return;
        };
        let seed = region.seed;
        let mut stands = Vec::new();
        for (at, spot) in self.spot_places(seed, h) {
            let id = self.spawn_structure(StructureKind::Spot(spot), at);
            self.structures[id.0 as usize].state = OpenState::Open;
            stands.push((id, false));
        }
        self.bush.patch.spots = Some(stands);
    }

    fn spot_places(&self, seed: u64, h: Hex) -> Vec<(GridPos, Spot)> {
        let lot = DATA.lot;
        let (a, b) = ground::place_of(h, 0, 0);
        let mut out: Vec<(GridPos, Spot)> = Vec::new();
        for cy in b.div_euclid(lot)..=(b + ground::HEIGHT).div_euclid(lot) {
            for cx in a.div_euclid(lot)..=(a + ground::WIDTH).div_euclid(lot) {
                let n = ground::roll(seed, 81, cx, cy);
                let place = (
                    cx * lot + (n >> 8) as i32 % lot,
                    cy * lot + (n >> 20) as i32 % lot,
                );
                let at = GridPos::new(SURFACE, place.0 - a, place.1 - b);
                if !ground::inside(at.x, at.y) {
                    continue;
                }
                let by_water = drawn(&DATA.shore, ground::roll(seed, 82, cx, cy) >> 4)
                    .and_then(|spot| self.spot_near(at, spot, lot / 3).map(|p| (p, spot)));
                let inland = || {
                    let list = ground::key_at(place).and_then(|key| DATA.stands.get(key))?;
                    let spot = drawn(list, ground::roll(seed, 83, cx, cy) >> 4)?;
                    self.spot_near(at, spot, 14).map(|p| (p, spot))
                };
                let one = by_water.or_else(inland);
                out.extend(one.filter(|(p, _)| out.iter().all(|(q, _)| p.distance(*q) > 6)));
            }
        }
        out
    }

    /// The nearest place to a tile where one can stand.
    fn spot_near(&self, at: GridPos, spot: Spot, reach: i32) -> Option<GridPos> {
        (0..=reach).find_map(|r| {
            (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)))
                .filter(|(dx, dy)| dx.abs().max(dy.abs()) == r)
                .map(|(dx, dy)| at.offset(dx, dy))
                .find(|p| ground::inside(p.x, p.y) && self.room_for_spot(*p, spot))
        })
    }

    /// The small place a structure is, if it is one.
    pub fn spot_of(&self, s: StructureId) -> Option<Spot> {
        match self.structure(s) {
            st if st.gone => None,
            st => match st.kind {
                StructureKind::Spot(spot) => Some(spot),
                _ => None,
            },
        }
    }

    /// The small place on a tile.
    pub(crate) fn spot_at(&self, at: GridPos) -> Option<(StructureId, Spot)> {
        let cell = self.levels.get(at.level)?.cell(at.x, at.y)?;
        cell.structures
            .iter()
            .find_map(|&s| Some((s, self.spot_of(s)?)))
    }

    /// Whether there is something in one, as far as anybody has looked.
    pub fn spot_is_full(&self, s: StructureId) -> bool {
        let st = self.structure(s);
        let Some(def) = self.spot_of(s).map(Spot::def) else {
            return false;
        };
        let back = def
            .again
            .is_some_and(|days| self.today() >= u64::from(st.base_turns + days));
        !def.finds.is_empty() && (st.state == OpenState::Open || back)
    }

    pub(crate) fn spot_acts(&self, s: StructureId) -> Vec<SpotAct> {
        let Some(def) = self.spot_of(s).map(Spot::def) else {
            return Vec::new();
        };
        let mut acts = Vec::new();
        if !def.finds.is_empty() {
            acts.push(SpotAct::Search);
        }
        if def.offer {
            acts.push(SpotAct::Offer);
            if self.share_at_hand().is_some() {
                acts.push(SpotAct::Share);
            }
        }
        acts
    }

    /// Tells of the small places that have come into view.
    pub(crate) fn notice_spots(&mut self, events: &mut Vec<Event>) {
        if self
            .bush
            .patch
            .spots
            .as_ref()
            .is_none_or(|s| s.iter().all(|(_, seen)| *seen))
        {
            return;
        }
        let here = self.player().pos;
        let mut spots = self.bush.patch.spots.take().unwrap_or_default();
        for (id, seen) in &mut spots {
            let at = self.structure(*id).pos;
            if !*seen && at.distance(here) <= DATA.seen_at && self.is_visible(at) {
                *seen = true;
                if let Some(spot) = self.spot_of(*id) {
                    say(events, &spot.words().sight);
                    if let Some(h) = self.hexagon() {
                        self.bush.living.places.entry(h).or_default().push(spot);
                    }
                }
            }
        }
        self.bush.patch.spots = Some(spots);
    }

    /// The small places within so many tiles of a treetop, each by name.
    /// Those that were not known yet are now.
    pub(crate) fn spots_from_above(&mut self, at: GridPos, sees: u32) -> Vec<(String, GridPos)> {
        let mut found = Vec::new();
        let Some(mut spots) = self.bush.patch.spots.take() else {
            return found;
        };
        for (id, seen) in &mut spots {
            let pos = self.structure(*id).pos;
            let Some(spot) = self.spot_of(*id) else {
                continue;
            };
            if at.distance(pos) > sees {
                continue;
            }
            found.push((crate::band::with_article(spot.name()), pos));
            if !*seen {
                *seen = true;
                if let Some(h) = self.hexagon() {
                    self.bush.living.places.entry(h).or_default().push(spot);
                }
            }
        }
        self.bush.patch.spots = Some(spots);
        found
    }

    /// Notes a wolf pack or a bear on the map of the country.
    pub(crate) fn note_beast(&mut self, kind: ActorKind) {
        let Some(h) = self.hexagon() else {
            return;
        };
        let known = self.bush.living.beasts.entry(h).or_default();
        if !known.contains(&kind) {
            known.push(kind);
        }
    }

    /// The beasts of prey in sight are noted.
    pub(crate) fn note_beasts_in_sight(&mut self) {
        let kinds = [ActorKind::Wolf, ActorKind::Bear];
        let seen: Vec<ActorKind> = self
            .actors()
            .filter(|(_, a)| a.alive && kinds.contains(&a.kind) && self.is_visible(a.pos))
            .map(|(_, a)| a.kind)
            .collect();
        seen.into_iter().for_each(|kind| self.note_beast(kind));
    }

    /// What the looter has found on a hexagon, in a line, or nothing.
    pub fn found_on(&self, h: Hex) -> String {
        let living = &self.bush.living;
        let mut out: Vec<String> = Vec::new();
        let places = living.places.get(&h).map_or(&[][..], Vec::as_slice);
        for spot in Spot::ALL {
            match places.iter().filter(|s| **s == spot).count() {
                0 => {}
                1 => out.push(spot.name().to_string()),
                n => out.push(format!("{n} {}", plural(spot.name()))),
            }
        }
        let beasts = &crate::country::words().beasts;
        out.extend(
            living
                .beasts
                .get(&h)
                .into_iter()
                .flatten()
                .filter_map(|kind| beasts.get(kind).cloned()),
        );
        let line = out.join(", ");
        let mut letters = line.chars();
        letters.next().map_or(String::new(), |first| {
            format!("{}{}.", first.to_uppercase(), letters.as_str())
        })
    }

    pub(crate) fn spot_act(
        &mut self,
        s: StructureId,
        act: SpotAct,
        events: &mut Vec<Event>,
    ) -> u32 {
        let near = self.player().pos.distance(self.structure(s).pos) <= 1;
        let Some(spot) = self
            .spot_of(s)
            .filter(|_| near && self.spot_acts(s).contains(&act))
        else {
            events.push(Event::Blocked);
            return cost::FREE;
        };
        if let Some(hunter) = self.hunter_in_view() {
            let who = self.actor_name(hunter);
            say(events, &WORDS.not_now.replace("{who}", who));
            return cost::FREE;
        }
        match act {
            SpotAct::Search => self.search_spot(s, spot, events),
            SpotAct::Offer => self.offer_at_spot(s, events),
            SpotAct::Share => self.share_at_spot(s, events),
        }
    }

    fn search_spot(&mut self, s: StructureId, spot: Spot, events: &mut Vec<Event>) -> u32 {
        let (def, t) = (spot.def(), &*WORDS);
        let turns = DATA.search_turns * cost::STEP;
        if !self.spot_is_full(s) {
            let line = if def.again.is_some() {
                &t.not_yet
            } else {
                &t.gone_over
            };
            say(events, line);
            return cost::FREE;
        }
        if spot == Spot::Den && self.bear_comes_out(s, events) {
            return cost::STEP;
        }
        let smoke =
            spot == Spot::BeeTree && (self.carried_light().is_some() || self.camp_fire_within(3));
        let good = if smoke {
            say(events, &t.smoked_out);
            true
        } else {
            if spot != Spot::BeeTree {
                say(events, &spot.words().found);
            }
            let skill = if spot == Spot::BeeTree {
                Skill::Lore
            } else {
                Skill::Detection
            };
            self.gather_check(skill, Difficulty::Standard, events)
                .success
        };
        if spot == Spot::BeeTree && !smoke {
            say(events, if good { &t.slow_hand } else { &t.stung });
            if !good {
                let p = self.player_mut();
                p.stamina = (p.stamina - DATA.stings).max(0);
            }
        }
        let today = self.today() as u32;
        let st = &mut self.structures[s.0 as usize];
        (st.state, st.base_turns) = (OpenState::Closed, today);
        let mut more = false;
        for (n, &(kind, (least, most), chance)) in def.finds.iter().enumerate() {
            if (n == 0 || good) && self.play_rng.percent(chance) {
                let count = self.play_rng.range(least, most) as u32;
                self.hand_some(kind, count, events);
                more |= n > 0;
            }
        }
        if more && spot != Spot::BeeTree {
            say(events, &t.more);
        }
        let silver = if good {
            self.play_rng.range(def.silver.0, def.silver.1) as u32
        } else {
            0
        };
        if silver > 0 {
            say(events, &t.silver.replace("{silver}", &silver.to_string()));
            self.earn(silver * 10, events);
        }
        turns
    }

    /// Where a bear lives on the hexagon, a den may be its own.
    fn bear_comes_out(&mut self, s: StructureId, events: &mut Vec<Event>) -> bool {
        let at = self.structure(s).pos;
        let bear = self
            .actors()
            .find(|(_, a)| a.alive && a.kind == ActorKind::Bear && !self.is_visible(a.pos))
            .map(|(id, _)| id);
        let (Some(id), Some(place)) = (bear, self.free_near(at, 2)) else {
            return false;
        };
        let now = self.time;
        let bear = &mut self.actors[id.0 as usize];
        bear.pos = place;
        bear.next_time = now + 100;
        bear.mind.home = place;
        bear.mind.state = State::Investigating;
        bear.mind.arrived_at = Some(now);
        self.refresh_sight();
        say(events, &WORDS.bear_home);
        true
    }

    fn offer_at_spot(&mut self, s: StructureId, events: &mut Vec<Event>) -> u32 {
        let t = &*WORDS;
        let today = self.today() as u32 + 1;
        // For these the day somebody last left something, from one.
        if self.structure(s).base_turns == today {
            say(events, &t.offered_today);
            return cost::FREE;
        }
        let price = DATA.offer.silver * 10;
        if self.purse() < price || !self.pay(price, events) {
            say(events, &t.offer_poor);
            return cost::FREE;
        }
        let favoured = self.is_favoured_at(s);
        let st = &mut self.structures[s.0 as usize];
        st.base_turns = today;
        if !favoured {
            st.state = OpenState::Open;
        }
        let p = self.player_mut();
        p.dread = (p.dread - DATA.offer.calm).max(0);
        say(events, &t.offered);
        DATA.offer_turns * cost::STEP
    }

    /// Meat, fish or honey out of the open country, to leave a share of.
    fn share_at_hand(&self) -> Option<ItemKind> {
        [ItemKind::RawFish, ItemKind::RawMeat, ItemKind::Honeycomb]
            .into_iter()
            .find(|k| self.carried_count(*k) > 0)
    }

    fn share_at_spot(&mut self, s: StructureId, events: &mut Vec<Event>) -> u32 {
        let today = self.today() as u32 + 1;
        if self.structure(s).base_turns == today {
            say(events, &WORDS.offered_today);
            return cost::FREE;
        }
        let Some(kind) = self.share_at_hand() else {
            return cost::FREE;
        };
        self.spend(kind, 1);
        // Shut for as long as whoever eats there is content.
        let st = &mut self.structures[s.0 as usize];
        (st.base_turns, st.state) = (today, OpenState::Closed);
        let p = self.player_mut();
        p.dread = (p.dread - DATA.offer.calm).max(0);
        say(events, &WORDS.shared);
        DATA.offer_turns * cost::STEP
    }

    fn is_favoured_at(&self, s: StructureId) -> bool {
        let st = self.structure(s);
        self.spot_of(s).is_some_and(|spot| spot.def().offer)
            && st.state == OpenState::Closed
            && self.today() < u64::from(st.base_turns) + DATA.share.days
    }

    /// Whether somebody has left a share on this hexagon and it still counts.
    pub(crate) fn land_is_kind(&self) -> bool {
        let spots = self.bush.patch.spots.iter().flatten();
        spots.into_iter().any(|(s, _)| self.is_favoured_at(*s))
    }

    /// What it adds to every snare, in a hundred.
    pub(crate) fn kindness(&self) -> u32 {
        if self.land_is_kind() {
            DATA.share.catches
        } else {
            0
        }
    }

    pub(crate) fn favour_modifier(&self) -> Option<Modifier> {
        self.land_is_kind()
            .then(|| Modifier::new(WORDS.favour.as_str(), DATA.share.stealth))
    }

    // ---- for the test scripts ------------------------------------------

    /// Stands the looter beside the nearest small place of a name, putting
    /// one up near them if the hexagon has none. False if there is no room.
    pub fn qa_spot(&mut self, name: &str) -> bool {
        let Some(spot) = Spot::ALL
            .into_iter()
            .find(|s| format!("{s:?}").eq_ignore_ascii_case(name))
        else {
            return false;
        };
        let here = self.player().pos;
        let there = self
            .structures()
            .filter(|(_, s)| s.kind == StructureKind::Spot(spot) && !s.gone)
            .map(|(_, s)| s.pos)
            .min_by_key(|p| p.distance(here));
        let at = there.or_else(|| {
            let at = self.spot_near(here, spot, 200)?;
            let id = self.spawn_structure(StructureKind::Spot(spot), at);
            self.structures[id.0 as usize].state = OpenState::Open;
            if let Some(all) = &mut self.bush.patch.spots {
                all.push((id, false));
            }
            Some(at)
        });
        let Some(beside) = at.and_then(|p| self.free_near(p.offset(0, 1), 1)) else {
            return false;
        };
        self.player_mut().pos = beside;
        self.refresh_sight();
        true
    }

    /// The small places of the ground in hand, for the test scripts.
    pub fn spots_line(&self) -> String {
        self.bush
            .patch
            .spots
            .iter()
            .flatten()
            .filter_map(|(id, seen)| {
                let s = self.structure(*id);
                let spot = self.spot_of(*id)?;
                let full = self.spot_is_full(*id);
                Some(format!(
                    "{} {},{} seen {seen} full {full}",
                    spot.name(),
                    s.pos.x,
                    s.pos.y
                ))
            })
            .collect::<Vec<_>>()
            .join("; ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::bushcraft::Work;
    use crate::country::map;
    use crate::loot::Find;
    use crate::region::MemoryShelf;
    use crate::wild::{self, tests::abroad};
    use crate::world::{Interaction, InteractionTarget};

    fn on(key: &str) -> World {
        let m = map();
        let h = m
            .hexes()
            .find(|h| m.ground(*h).key == key && !m.is_place(*h) && !m.on_road(*h))
            .unwrap();
        let mut w = abroad(7, h);
        w.no_wandering = true;
        wild::enter(&mut w, &mut MemoryShelf::default(), &mut |_| {}).unwrap();
        for a in w.actors.iter_mut().skip(1) {
            a.alive = false;
        }
        w
    }

    fn standing(w: &World) -> Vec<(StructureId, Spot, GridPos)> {
        w.structures()
            .filter_map(|(id, s)| Some((id, w.spot_of(id)?, s.pos)))
            .collect()
    }

    fn beside(w: &World) -> StructureId {
        let here = w.player().pos;
        let near = standing(w).into_iter().min_by_key(|s| s.2.distance(here));
        near.unwrap().0
    }

    fn does(w: &mut World, act: Interaction) -> String {
        let target = InteractionTarget::Structure(beside(w));
        let events = w.perform(Action::Interact(target, act));
        let lines = events.iter().filter_map(|e| match e {
            Event::Message(m) => Some(m.as_str()),
            _ => None,
        });
        lines.collect::<Vec<_>>().join(" / ")
    }

    #[test]
    fn every_ground_has_a_few_and_always_the_same() {
        for key in DATA.stands.keys() {
            let w = on(key);
            let all = standing(&w);
            assert!((1..=12).contains(&all.len()), "{key}: {all:?}");
            assert_eq!(all, standing(&on(key)), "{key}");
            let own: Vec<Spot> = spots_of(key).collect();
            for (id, spot, at) in &all {
                assert!(
                    own.contains(spot)
                        || spot.def().shore
                        || crate::ground::key_at(crate::ground::place_of(
                            w.hexagon().unwrap(),
                            at.x,
                            at.y
                        ))
                        .is_some_and(|k| spots_of(k).any(|s| s == *spot)),
                    "{key}: {spot:?}"
                );
                assert!(
                    w.free_near(*at, 1).is_some(),
                    "{spot:?} can be stood beside"
                );
                assert_eq!(w.structure(*id).blocks_movement(), spot.is_solid());
            }
        }
        // Each of them has a ground to stand on.
        let mut listed = DATA.stands.values().flatten().chain(&DATA.shore);
        for spot in Spot::ALL {
            assert!(listed.clone().any(|(s, _)| *s == spot), "{spot:?}");
        }
        assert!(listed.all(|(_, share)| *share > 0));
    }

    #[test]
    fn the_words_are_there_for_what_each_can_do() {
        for spot in Spot::ALL {
            let (d, t) = (spot.def(), spot.words());
            assert!(!t.name.is_empty() && !t.look.is_empty() && !t.sight.is_empty());
            let said = !t.found.is_empty() || spot == Spot::BeeTree;
            assert_eq!(!d.finds.is_empty(), said, "{spot:?}");
            assert!(
                !d.finds.is_empty() || d.offer || d.water,
                "{spot:?} is of no use"
            );
        }
    }

    #[test]
    fn a_share_of_the_catch_makes_the_ground_kinder_for_three_days() {
        let mut w = on("meadow");
        assert!(w.qa_spot("boundary"));
        let s = beside(&w);
        w.hand_some(ItemKind::RawMeat, 1, &mut Vec::new());
        w.earn(50, &mut Vec::new());
        assert_eq!(w.spot_acts(s), [SpotAct::Offer, SpotAct::Share]);
        assert!(w.favour_modifier().is_none());
        let share = Interaction::Spot(SpotAct::Share);
        assert!(does(&mut w, share).contains(&WORDS.shared));
        assert_eq!(w.carried_count(ItemKind::RawMeat), 0);
        assert_eq!(w.kindness(), DATA.share.catches);
        // A silver the next day does not undo it, and three days do.
        let later = |w: &mut World| {
            w.structures[s.0 as usize].base_turns -= 1;
        };
        later(&mut w);
        let offer = Interaction::Spot(SpotAct::Offer);
        assert!(does(&mut w, offer).contains(&WORDS.offered));
        assert!(w.land_is_kind());
        w.structures[s.0 as usize].base_turns = 0;
        w.larder.on_trail = true;
        w.skip(9000 * 4, &mut Vec::new());
        assert!(!w.land_is_kind());
        does(&mut w, offer);
        assert!(!w.land_is_kind(), "nor does silver bring it back");
    }

    #[test]
    fn a_place_is_gone_over_once_and_a_trap_fills_again() {
        let mut w = on("hills");
        assert!(w.qa_spot("bothy"));
        let wood = w.carried_count(ItemKind::Firewood);
        let search = Interaction::Spot(SpotAct::Search);
        does(&mut w, search);
        assert!(w.carried_count(ItemKind::Firewood) > wood);
        let had = w.carried_count(ItemKind::Firewood);
        assert!(does(&mut w, search).contains(&WORDS.not_yet));
        assert_eq!(w.carried_count(ItemKind::Firewood), had);
        assert!(w.sheltered(), "it has a roof");

        let mut w = on("marsh");
        assert!(w.qa_spot("weir"));
        does(&mut w, search);
        assert!(w.carried_count(ItemKind::RawFish) > 0);
        let s = beside(&w);
        assert!(!w.spot_is_full(s));
        w.structures[s.0 as usize].base_turns = 0;
        w.time += 9 * 8640 * crate::schedule::TURN;
        assert!(w.spot_is_full(s));
    }

    #[test]
    fn bees_keep_off_from_smoke() {
        let search = Interaction::Spot(SpotAct::Search);
        let mut w = on("oaks");
        assert!(w.qa_spot("beetree"));
        while let Some(light) = w.carried_light() {
            w.destroy_item(light);
        }
        w.qa_bushcraft("fire");
        let said = does(&mut w, search);
        assert!(said.contains(&WORDS.smoked_out), "{said}");
        assert!(w.carried_count(ItemKind::Honeycomb) > 0);
    }

    #[test]
    fn a_spring_is_drunk_from_and_a_coin_left_there_once_a_day() {
        let mut w = on("hills");
        assert!(w.qa_spot("spring"));
        w.hand(Find::plain(ItemKind::Waterskin), &mut Vec::new());
        let s = InteractionTarget::Structure(beside(&w));
        let at = w.structure(beside(&w)).pos;
        assert!(w
            .interactions_at(at)
            .contains(&(s, Interaction::Outdoors(Work::Drink))));
        w.earn(50, &mut Vec::new());
        w.player_mut().dread = 5;
        let (purse, offer) = (w.purse(), Interaction::Spot(SpotAct::Offer));
        does(&mut w, offer);
        assert_eq!(
            (w.purse(), w.player().dread),
            (purse - 10, 5 - DATA.offer.calm)
        );
        assert!(does(&mut w, offer).contains(&WORDS.offered_today));
        assert_eq!(w.purse(), purse - 10);
    }

    #[test]
    fn a_den_may_not_be_empty() {
        let mut w = on("pines");
        assert!(w.qa_spot("den"));
        let far = w.free_near(w.player().pos.offset(60, 0), 6).unwrap();
        let bear = w.spawn_actor(ActorKind::Bear, far).unwrap();
        let said = does(&mut w, Interaction::Spot(SpotAct::Search));
        assert!(said.contains(&WORDS.bear_home), "{said}");
        assert!(w.actor(bear).pos.distance(w.player().pos) < 5);
        assert!(w.spot_is_full(beside(&w)), "nobody has looked in yet");
    }

    #[test]
    fn they_are_told_of_when_they_come_in_sight() {
        let mut w = on("moor");
        assert!(w.qa_spot("oldcamp"));
        let mut events = Vec::new();
        w.notice_spots(&mut events);
        let line = &Spot::OldCamp.words().sight;
        assert!(events.contains(&Event::Message(line.clone())));
        events.clear();
        w.notice_spots(&mut events);
        assert!(events.is_empty());
        w.note_beast(ActorKind::Bear);
        let h = w.hexagon().unwrap();
        let line = w.found_on(h);
        assert!(
            line.starts_with("Old camp") && line.ends_with("a bear."),
            "{line}"
        );
        assert!(w.found_on(h + 1).is_empty());
    }
}
