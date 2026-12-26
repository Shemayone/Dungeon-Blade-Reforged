//! The elven cup, Radnar's quest: old cups of blood that never dried,
//! pouring from one vessel into another, and what the blood is for.
//!
//! Cups stand in the crypts of the middle tiers and are set down the
//! first time a looter comes into one, from the seed of the field and the
//! number of the mound, so that no other die is moved. A cup of blood
//! cannot be carried. It is poured into an empty skin, where it keeps for
//! a day. The stages of the quest are in [`Elven`], the talk in
//! `data/text/leads.ron`, the rest of the words in `data/text/elven.ron`
//! and the numbers under `elven` in `data/leads.ron`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::{cost, Action};
use crate::entity::{Item, ItemKind, ItemLocation, Make};
use crate::field::{CRYPTS, SURFACE};
use crate::leads::rules;
use crate::light::{DAY_TURNS, NIGHT_TURNS};
use crate::liquids::{Liquid, LiquidAction};
use crate::menu::MenuLine;
use crate::noise::Sound;
use crate::spells::{Power, Spell};
use crate::talk::Does;
use crate::tile::Tile;
use crate::world::{Event, World};
use crate::{ActorId, GridPos, ItemId};

/// How far Radnar's quest has come.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum Elven {
    /// No cup has been seen.
    #[default]
    Unseen,
    /// One has, and he has not heard of it yet.
    Seen,
    /// He has asked, and taught the looter to pour.
    Wanted,
    /// He has his three skins and has said what for.
    Told,
    /// The search found him and nobody else.
    Last,
    /// It found a carter.
    Failed,
}

/// Whose blood it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Blood {
    Human = 1,
    Animal,
    Elf,
}

impl Blood {
    const ALL: [Self; 3] = [Self::Human, Self::Animal, Self::Elf];

    fn from_tag(tag: u32) -> Option<Self> {
        Self::ALL.into_iter().find(|b| *b as u32 == tag)
    }

    fn key(self) -> &'static str {
        match self {
            Self::Human => "man",
            Self::Animal => "beast",
            Self::Elf => "elf",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ElvenRules {
    pub tiers: (u8, u8),
    pub chance: u32,
    pub kinds: (u32, u32, u32),
    /// Silver, counted whole.
    pub pays: (u32, u32, u32),
    pub her_price: u32,
    pub pool_bonus: i32,
    pub no_mark: (u64, u64),
    pub no_mark_stealth: i32,
    pub no_mark_backlash: i32,
}

/// What travels with the camp.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElvenCamp {
    pub(crate) stage: Elven,
    /// Skins he has been given, and whether one of them was a lie.
    given: u8,
    cheated: bool,
    /// Skins the red tent has bought.
    pub(crate) sold: u8,
    /// He has come to meet the looter over the first cup.
    met: bool,
    /// Leave No Mark lasts until this turn.
    no_mark_until: u64,
}

/// What stays with the field.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElvenField {
    /// Mounds whose crypts have been gone over for a cup.
    looked: BTreeSet<u16>,
    cups: Vec<ItemId>,
    /// Elven blood poured out, and when.
    pools: Vec<(GridPos, u64)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElvenCups {
    pub(crate) camp: ElvenCamp,
    pub(crate) field: ElvenField,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Text {
    pub title: String,
    pub giver: String,
    pub stages: BTreeMap<Elven, String>,
    pub had: String,
    pub where_from: String,
    greetings: BTreeMap<Elven, String>,
    names: BTreeMap<String, String>,
    lines: BTreeMap<String, String>,
    into: String,
    empty: String,
    out: String,
    wash: String,
    pour: String,
}

pub(crate) fn text() -> &'static Text {
    static TEXT: OnceLock<Text> = OnceLock::new();
    TEXT.get_or_init(|| {
        let source = crate::text::fill(include_str!("../../../data/text/elven.ron"));
        ron::from_str(&source).expect("data/text/elven.ron")
    })
}

pub(crate) fn line(key: &str) -> &'static str {
    text()
        .lines
        .get(key)
        .unwrap_or_else(|| panic!("data/text/elven.ron: no line {key}"))
}

fn say(events: &mut Vec<Event>, key: &str) {
    events.push(Event::Message(line(key).to_string()));
}

/// What is in a vessel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Drink {
    Water,
    Beer,
    Oil,
    Blood(Blood),
}

/// The day blood keeps in leather.
const KEEPS: u64 = DAY_TURNS + NIGHT_TURNS;
/// A mug of water, told from a mug of beer by its tag.
pub(crate) const MUG_OF_WATER: u32 = 2;

impl Item {
    /// Blood in a cup or a skin, whatever the looter makes of it.
    pub fn blood(&self) -> Option<Blood> {
        match self.kind {
            ItemKind::BurialCup => Blood::from_tag(self.fuel),
            ItemKind::BloodSkin => Blood::from_tag(self.fuel & 3),
            _ => None,
        }
    }

    /// The turn it went into the skin.
    fn poured_on(&self) -> u64 {
        u64::from(self.fuel >> 2)
    }

    /// The name of a cup or skin of blood, or of a mug of water.
    pub(crate) fn poured_name(&self) -> Option<String> {
        let name = |k: &str| Some(text().names[k].clone());
        match self.kind {
            ItemKind::WoodenMug if self.fuel == MUG_OF_WATER => name("mug_water"),
            ItemKind::BurialCup | ItemKind::BloodSkin => {
                let what = if self.kind == ItemKind::BurialCup {
                    "cup"
                } else {
                    "skin"
                };
                match self.blood().filter(|_| self.identified) {
                    Some(b) => name(&format!("{what}_{}", b.key())),
                    None => name(what),
                }
            }
            _ => None,
        }
    }

    fn drink(&self) -> Option<(Drink, u32)> {
        let some = |d| (self.fuel > 0).then_some((d, self.fuel));
        match self.kind {
            ItemKind::Waterskin => some(Drink::Water),
            ItemKind::BeerSkin => some(Drink::Beer),
            ItemKind::WoodenMug if self.fuel == MUG_OF_WATER => Some((Drink::Water, 1)),
            ItemKind::WoodenMug => some(Drink::Beer),
            ItemKind::Amphora => Some((
                match Liquid::in_amphora(self)? {
                    Liquid::Water => Drink::Water,
                    Liquid::Oil => Drink::Oil,
                    // Clay does not remember whose it was.
                    Liquid::Blood => Drink::Blood(Blood::Human),
                },
                1,
            )),
            ItemKind::BurialCup | ItemKind::BloodSkin => self.blood().map(|b| (Drink::Blood(b), 1)),
            _ => None,
        }
    }

    /// How much more of something a vessel takes.
    fn room_for(&self, what: Drink) -> u32 {
        let full = crate::provisions::rules().skin_drinks;
        match (self.kind, what) {
            (ItemKind::Waterskin, Drink::Water) => full.saturating_sub(self.fuel),
            (ItemKind::Waterskin, Drink::Beer) if self.fuel == 0 => full,
            (ItemKind::Waterskin, Drink::Blood(_)) if self.fuel == 0 => 1,
            (ItemKind::BeerSkin, Drink::Beer) => full.saturating_sub(self.fuel),
            (ItemKind::WoodenMug, Drink::Water | Drink::Beer) if self.fuel == 0 => 1,
            (ItemKind::Amphora, Drink::Water | Drink::Oil | Drink::Blood(_))
                if self.liquid_tag() == 0 && !self.eternal() =>
            {
                1
            }
            _ => 0,
        }
    }
}

impl World {
    // ---- how it stands ---------------------------------------------------

    pub(crate) fn elven_stage(&self) -> Elven {
        self.elven.camp.stage
    }

    fn can_pour_blood(&self) -> bool {
        self.elven_stage() >= Elven::Wanted
    }

    pub(crate) fn elven_given(&self) -> u8 {
        self.elven.camp.given
    }

    pub(crate) fn elven_cheated(&self) -> bool {
        self.elven.camp.cheated
    }

    /// A skin of this blood in the pack; of any that is not elven for
    /// `None`.
    pub(crate) fn blood_skin(&self, what: Option<Blood>) -> Option<ItemId> {
        self.carried_items().into_iter().find(|i| {
            let it = self.item(*i);
            it.kind == ItemKind::BloodSkin
                && it.blood().is_some_and(|b| match what {
                    Some(w) => b == w,
                    None => b != Blood::Elf,
                })
        })
    }

    pub(crate) fn knows_elven_spells(&self) -> bool {
        [Spell::LeaveNoMark, Spell::TheWayWeCame]
            .into_iter()
            .all(|s| self.knows_spell(s))
    }

    /// What Radnar says first, where the quest has given him a line.
    pub(crate) fn elven_greeting(&self) -> Option<&'static str> {
        text()
            .greetings
            .get(&self.elven_stage())
            .map(|s| s.as_str())
    }

    /// The quest on the Leads page.
    pub(crate) fn elven_lead(&self) -> Option<crate::leads::Lead> {
        let (t, stage) = (text(), self.elven_stage());
        let mut clues = vec![t.stages.get(&stage)?.clone()];
        if stage == Elven::Wanted {
            if self.elven.camp.given > 0 {
                let n = ["none", "one", "two"][self.elven.camp.given.min(2) as usize];
                clues.push(t.had.replace("{n}", n));
            }
            clues.push(t.where_from.clone());
        }
        Some(crate::leads::Lead {
            title: t.title.clone(),
            heard: crate::leads::heard_from(&t.giver),
            clues,
            open: matches!(stage, Elven::Wanted | Elven::Told),
        })
    }

    // ---- the cups ----------------------------------------------------------

    /// A number for a mound of this field that moves no die: the same
    /// every time it is asked.
    fn mound_number(&self, m: usize, salt: u64) -> u64 {
        let seed = self
            .region
            .as_ref()
            .map_or(0, |r| r.slots[r.here].seed)
            .wrapping_add(salt)
            .wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ (m as u64 + 1).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let x = (seed ^ (seed >> 30)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^ (x >> 31)
    }

    fn cup_kind(&self, m: usize) -> Blood {
        let (human, animal, elf) = rules().elven.kinds;
        let n = (self.mound_number(m, 2) % u64::from(human + animal + elf)) as u32;
        if n < human {
            Blood::Human
        } else if n < human + animal {
            Blood::Animal
        } else {
            Blood::Elf
        }
    }

    /// Sets a cup down in the furthest chamber nobody has been in.
    fn lay_cup(&mut self, m: usize, blood: Blood) -> Option<ItemId> {
        let at = self
            .chambers_of(m)
            .into_iter()
            .filter(|r| !self.rooms[*r].entered)
            .find_map(|r| self.coffin_spot(r, 1))?;
        let id = self.spawn_item(ItemKind::BurialCup, ItemLocation::Ground(at))?;
        let known = self.can_pour_blood();
        let cup = &mut self.items[id.0 as usize];
        cup.fuel = blood as u32;
        cup.make = Some(Make::Silver);
        cup.identified = known;
        self.elven.field.cups.push(id);
        Some(id)
    }

    /// After every action: a new crypt is looked over for its cup, a cup
    /// is seen, Radnar hears of it, and blood turns in its skin.
    pub(crate) fn elven_settle(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        if here.level == CRYPTS && !self.at_camp() {
            let zone = self.zone_at(here);
            let m = (0..self.mounds.len())
                .find(|m| zone != 0 && self.zone_at(self.mounds[*m].0) == zone);
            if let Some(m) = m.filter(|m| self.elven.field.looked.insert(*m as u16)) {
                let r = &rules().elven;
                let tier = self.mound_info.get(m).map_or(1, |i| i.tier);
                if (r.tiers.0..=r.tiers.1).contains(&tier)
                    && self.mound_number(m, 1) % 100 < u64::from(r.chance)
                {
                    self.lay_cup(m, self.cup_kind(m));
                }
            }
        }
        if self.elven_stage() == Elven::Unseen {
            let seen = self.elven.field.cups.iter().any(|c| {
                matches!(self.item(*c).location, ItemLocation::Ground(p)
                    if p.level == here.level && self.item(*c).kind == ItemKind::BurialCup && self.is_visible(p))
            });
            if seen {
                self.elven.camp.stage = Elven::Seen;
                say(events, "seen");
                self.stop_travel(events);
            }
        }
        if self.elven_stage() == Elven::Seen
            && !self.elven.camp.met
            && self.radnar_at_alehouse().is_some()
        {
            self.elven.camp.met = true;
            say(events, "home");
        }
        let now = self.turn();
        let turned: Vec<ItemId> = self
            .carried_items()
            .into_iter()
            .filter(|i| {
                let it = self.item(*i);
                it.kind == ItemKind::BloodSkin && now.saturating_sub(it.poured_on()) > KEEPS
            })
            .collect();
        for i in &turned {
            self.empty_vessel(*i);
        }
        if !turned.is_empty() {
            say(events, "turned");
        }
        let until = self.elven.camp.no_mark_until;
        if until != 0 && until <= now {
            self.elven.camp.no_mark_until = 0;
            say(events, "no_mark_ends");
        }
        if !self.elven.field.pools.is_empty() {
            let mut pools = std::mem::take(&mut self.elven.field.pools);
            pools.retain(|(at, born)| {
                self.spills()
                    .iter()
                    .any(|s| s.at == *at && s.born == *born && s.liquid == Liquid::Blood)
            });
            self.elven.field.pools = pools;
        }
    }

    /// What a pool here adds to blood sorcery if it is elven and fresh.
    pub(crate) fn elven_pool(&self, at: GridPos, born: u64) -> Option<i32> {
        self.elven
            .field
            .pools
            .contains(&(at, born))
            .then(|| rules().elven.pool_bonus)
    }

    // ---- pouring -------------------------------------------------------------

    /// Takes one measure out of a cup or skin of blood, or all of what is
    /// left of any other vessel.
    pub(crate) fn empty_vessel(&mut self, id: ItemId) {
        let it = &mut self.items[id.0 as usize];
        it.set_liquid_tag(0);
        it.identified = true;
        it.kind = match it.kind {
            ItemKind::BurialCup => ItemKind::Goblet,
            ItemKind::BloodSkin => ItemKind::FoulSkin,
            ItemKind::BeerSkin => ItemKind::Waterskin,
            k => k,
        };
    }

    /// Cups and skins of blood at hand.
    pub(crate) fn blood_in_reach(&self) -> Vec<ItemId> {
        let here = self.player().pos;
        let lying = (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| here.offset(dx, dy)))
            .filter_map(|p| self.levels[p.level].cell(p.x, p.y))
            .flat_map(|c| c.items.iter().copied());
        self.carried_items()
            .into_iter()
            .chain(lying)
            .filter(|i| self.item(*i).blood().is_some() && self.vessel_in_hand(*i))
            .collect()
    }

    fn vessel_in_hand(&self, id: ItemId) -> bool {
        self.carried_items().contains(&id)
            || (self.item(id).kind == ItemKind::BurialCup && self.item_in_reach(id))
    }

    /// Everything that can be done with what is in a vessel by pouring:
    /// a line for each vessel it could go into, then the ground.
    pub(crate) fn pouring_lines(&self, id: ItemId) -> Vec<MenuLine> {
        let t = text();
        let it = self.item(id);
        let pour = |act| Action::Liquid(act);
        if it.kind == ItemKind::FoulSkin && self.carried_items().contains(&id) {
            let live = self.at_well();
            let note = line(if live { "wash_note" } else { "wash_far" });
            return vec![MenuLine::new(
                &t.wash,
                note,
                live,
                pour(LiquidAction::Wash(id)),
            )];
        }
        let Some((what, have)) = it.drink().filter(|_| self.vessel_in_hand(id)) else {
            return Vec::new();
        };
        let cup = it.kind == ItemKind::BurialCup;
        if cup && !self.can_pour_blood() {
            let act = pour(LiquidAction::Decant(id, id));
            return vec![MenuLine::new(&t.pour, line("untaught"), false, act)];
        }
        let mut lines: Vec<MenuLine> = Vec::new();
        for to in self.carried_items() {
            let into = self.item(to);
            let room = into.room_for(what).min(have);
            let name = if into.fuel == 0 {
                t.empty.replace("{vessel}", into.kind.name())
            } else {
                into.display_name()
            };
            let label = t.into.replace("{vessel}", &name);
            if to == id || room == 0 || lines.iter().any(|l| l.label == label) {
                continue;
            }
            let note = match (what, into.kind) {
                (Drink::Blood(_), ItemKind::Amphora) => line("jar_note").to_string(),
                (Drink::Blood(_), _) => line("blood_note").to_string(),
                _ => line("drink_note").replace("{n}", &room.to_string()),
            };
            lines.push(MenuLine::new(
                label,
                note,
                true,
                pour(LiquidAction::Decant(id, to)),
            ));
        }
        if matches!(it.kind, ItemKind::BurialCup | ItemKind::BloodSkin) {
            if lines.is_empty() {
                let act = pour(LiquidAction::Decant(id, id));
                lines.push(MenuLine::new(&t.pour, line("no_vessel"), false, act));
            }
            lines.push(MenuLine::new(
                &t.out,
                line("out_note"),
                true,
                pour(LiquidAction::Pour(id)),
            ));
        }
        lines
    }

    pub(crate) fn decant(&mut self, from: ItemId, to: ItemId, events: &mut Vec<Event>) -> u32 {
        let known = |w: &Self, i: ItemId| (i.0 as usize) < w.items.len();
        if !known(self, from) || !known(self, to) || !self.vessel_in_hand(from) {
            events.push(Event::Message(line("no_vessel").into()));
            return cost::FREE;
        }
        if self.item(from).kind == ItemKind::BurialCup && !self.can_pour_blood() {
            events.push(Event::Message(line("untaught").into()));
            return cost::FREE;
        }
        let drink = self.item(from).drink();
        let n = drink.map_or(0, |(what, have)| self.item(to).room_for(what).min(have));
        let Some((what, have)) =
            drink.filter(|_| n > 0 && from != to && self.carried_items().contains(&to))
        else {
            events.push(Event::Message(line("no_vessel").into()));
            return cost::FREE;
        };
        let (now, told) = (self.turn(), self.item(from).identified);
        // Blood in a skin has been on its way since it was first poured.
        let since = match self.item(from).kind {
            ItemKind::BloodSkin => self.item(from).poured_on(),
            _ => now,
        };
        let into = &mut self.items[to.0 as usize];
        match (what, into.kind) {
            (Drink::Blood(b), ItemKind::Waterskin) => {
                into.kind = ItemKind::BloodSkin;
                into.fuel = (since as u32) << 2 | b as u32;
                into.identified = told;
                say(events, "poured_blood");
            }
            (Drink::Blood(_), _) => {
                into.set_liquid_tag(Liquid::Blood as u32);
                say(events, "poured_jar");
            }
            (Drink::Oil, _) => {
                into.set_liquid_tag(Liquid::Oil as u32);
                say(events, "poured");
            }
            (Drink::Beer, ItemKind::Waterskin) => {
                into.kind = ItemKind::BeerSkin;
                into.fuel = n;
                say(events, "poured");
            }
            (Drink::Water, ItemKind::WoodenMug) => {
                into.fuel = MUG_OF_WATER;
                say(events, "poured");
            }
            (Drink::Water, ItemKind::Amphora) => {
                into.set_liquid_tag(Liquid::Water as u32);
                say(events, "poured");
            }
            _ => {
                into.fuel += n;
                say(events, "poured");
            }
        }
        if n >= have {
            self.empty_vessel(from);
        } else {
            self.items[from.0 as usize].fuel -= n;
        }
        cost::STEP
    }

    /// Pours the blood out of a cup or a skin onto the ground.
    pub(crate) fn pour_blood_out(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let blood = self.item(id).blood();
        let Some(blood) = blood.filter(|_| {
            self.vessel_in_hand(id)
                && (self.item(id).kind != ItemKind::BurialCup || self.can_pour_blood())
        }) else {
            events.push(Event::Message(line("untaught").into()));
            return cost::FREE;
        };
        let here = self.player().pos;
        self.empty_vessel(id);
        self.pool_of_blood(here);
        let born = self.turn();
        let lies = self
            .spills()
            .iter()
            .any(|s| s.at == here && s.born == born && s.liquid == Liquid::Blood);
        if blood == Blood::Elf && lies {
            self.elven.field.pools.push((here, born));
        }
        say(events, "out");
        cost::STEP
    }

    pub(crate) fn wash_skin(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        if !self.carried_items().contains(&id)
            || self.item(id).kind != ItemKind::FoulSkin
            || !self.at_well()
        {
            events.push(Event::Message(line("wash_far").into()));
            return cost::FREE;
        }
        self.items[id.0 as usize].kind = ItemKind::Waterskin;
        say(events, "washed");
        crate::provisions::rules().fill_turns * cost::STEP
    }

    // ---- what is said and done in camp ------------------------------------

    /// What a deed of talk brings in, in tenths of silver.
    pub(crate) fn deed_pays(&self, does: Does) -> Option<u32> {
        let r = &rules().elven;
        let next = match self.elven.camp.given {
            0 => r.pays.0,
            1 => r.pays.1,
            _ => r.pays.2,
        };
        match does {
            Does::TeachPour | Does::GiveElf | Does::GiveFalse => Some(next * 10),
            Does::SellHer => Some(r.her_price * 10),
            _ => self.gate_pays(does).or_else(|| self.below_pays(does)),
        }
    }

    pub(crate) fn elven_deed(&mut self, does: Does, events: &mut Vec<Event>) {
        let pays = self.deed_pays(does).unwrap_or(0);
        match does {
            Does::TeachPour => {
                self.elven.camp.stage = Elven::Wanted;
                for it in &mut self.items {
                    if matches!(it.kind, ItemKind::BurialCup | ItemKind::BloodSkin) {
                        it.identified = true;
                    }
                }
            }
            Does::GiveElf | Does::GiveFalse => {
                let what = (does == Does::GiveElf).then_some(Blood::Elf);
                let Some(skin) = self.blood_skin(what) else {
                    return;
                };
                self.destroy_item(skin);
                self.earn(pays, events);
                events.push(Event::Paid);
                let c = &mut self.elven.camp;
                c.given += 1;
                c.cheated |= does == Does::GiveFalse;
                if c.given >= 3 {
                    c.stage = Elven::Told;
                }
            }
            Does::FalseCaught => {
                if let Some(skin) = self.blood_skin(None) {
                    let it = &mut self.items[skin.0 as usize];
                    it.kind = ItemKind::Waterskin;
                    it.fuel = 0;
                    it.identified = true;
                }
            }
            Does::SellHer => {
                let Some(skin) = self.blood_skin(Some(Blood::Elf)) else {
                    return;
                };
                self.destroy_item(skin);
                self.earn(pays, events);
                events.push(Event::Paid);
                say(events, "sold");
                self.elven.camp.sold = self.elven.camp.sold.saturating_add(1);
            }
            Does::Search => self.elven.camp.stage = Elven::Last,
            Does::SearchFails => self.elven.camp.stage = Elven::Failed,
            Does::LearnSpells => {
                for s in [Spell::LeaveNoMark, Spell::TheWayWeCame] {
                    self.learn_spell(s);
                }
                events.push(Event::Advanced);
            }
            _ => {}
        }
    }

    /// Another looter has the tent. The quest goes on; what the last one
    /// had under a spell does not.
    pub(crate) fn elven_passes_on(&mut self) {
        self.elven.camp.no_mark_until = 0;
    }

    // ---- the two spells ------------------------------------------------------

    /// The turn Leave No Mark ends, or 0.
    pub fn no_mark_until(&self) -> u64 {
        self.elven.camp.no_mark_until
    }

    /// For [`World::qa_statuses`].
    pub(crate) fn qa_no_mark(&mut self, until: u64) {
        self.elven.camp.no_mark_until = until;
    }

    pub(crate) fn leaves_no_mark(&self) -> bool {
        self.elven.camp.no_mark_until > self.turn()
    }

    /// The nearest way out of here: the stair up on a level below, or
    /// the foot of the shaft where the stair has fallen in, and the trail
    /// on the moor.
    fn way_we_came(&self) -> Option<GridPos> {
        let here = self.player().pos;
        if here.level == SURFACE {
            return self.camp.trailhead;
        }
        let level = &self.levels[here.level];
        let zone = self.zone_at(here);
        (0..level.height)
            .flat_map(|y| (0..level.width).map(move |x| GridPos::new(here.level, x, y)))
            .filter(|p| level.tile(p.x, p.y) == Tile::StairsUp || self.at_shaft_foot(*p))
            .filter(|p| zone == 0 || self.zone_at(*p) == zone)
            .min_by_key(|p| (p.distance(here), p.y, p.x))
    }

    fn at_shaft_foot(&self, p: GridPos) -> bool {
        self.levels[p.level].cell(p.x, p.y).is_some_and(|c| {
            c.structures.iter().any(|s| {
                let s = self.structure(*s);
                !s.gone && s.kind == crate::StructureKind::ShaftFoot
            })
        })
    }

    fn step_by(&self, to: GridPos) -> Option<GridPos> {
        let free = |p: &GridPos| self.is_passable(*p) && self.actor_at(*p).is_none();
        let beside = || {
            crate::Dir8::ALL.into_iter().map(|d| {
                let (x, y) = d.delta();
                to.offset(x, y)
            })
        };
        // Dry ground first: what is poured out in water is gone.
        beside()
            .find(|p| free(p) && !self.standing_water(*p))
            .or_else(|| beside().find(free))
            .or(Some(to).filter(free))
    }

    pub(crate) fn elven_valid(&self, s: Spell) -> Result<(), String> {
        if s != Spell::TheWayWeCame {
            return Ok(());
        }
        if self.at_camp() {
            return Err(line("way_camp").into());
        }
        self.way_we_came()
            .and_then(|p| self.step_by(p))
            .map(|_| ())
            .ok_or_else(|| line("way_none").into())
    }

    pub(crate) fn elven_cast(&mut self, s: Spell, power: Power, events: &mut Vec<Event>) {
        let r = &rules().elven;
        let here = self.player().pos;
        match (s, power) {
            (Spell::LeaveNoMark, Power::Reversed) => {
                say(events, "no_mark_back");
                self.make_noise(
                    here,
                    r.no_mark_backlash,
                    Sound::Step,
                    ActorId::PLAYER,
                    true,
                    events,
                );
            }
            (Spell::LeaveNoMark, _) => {
                let turns = match power {
                    Power::Critical => r.no_mark.1,
                    Power::Doubled => r.no_mark.0 * 2,
                    _ => r.no_mark.0,
                };
                self.elven.camp.no_mark_until = self.turn() + turns;
                say(events, "no_mark");
            }
            (Spell::TheWayWeCame, Power::Reversed) => say(events, "way_back"),
            (Spell::TheWayWeCame, _) => {
                let Some(at) = self.way_we_came().and_then(|p| self.step_by(p)) else {
                    return;
                };
                self.in_pit = None;
                for a in &mut self.actors {
                    a.grabbing = false;
                }
                self.player_mut().pos = at;
                say(events, "way");
                self.refresh_sight();
            }
            _ => {}
        }
    }

    // ---- for the scripted runs -----------------------------------------------

    /// Moves a scripted run along: `cup` stands the looter by a cup of
    /// elven blood with an empty skin, `carter` by one of the other sort,
    /// `home` walks the trail, `radnar` stands by him, and `skins` skips
    /// to the third skin.
    #[doc(hidden)]
    pub fn qa_elven(&mut self, what: &str) -> Option<Vec<Event>> {
        let mut events = Vec::new();
        match what {
            "cup" | "carter" => {
                let blood = if what == "cup" {
                    Blood::Elf
                } else {
                    Blood::Human
                };
                let r = &rules().elven;
                let m = (0..self.mounds.len()).find(|m| {
                    self.mound_info
                        .get(*m)
                        .is_some_and(|i| (r.tiers.0..=r.tiers.1).contains(&i.tier) && !i.lair)
                        && !self.elven.field.looked.contains(&(*m as u16))
                        && self
                            .chambers_of(*m)
                            .into_iter()
                            .any(|c| !self.rooms[c].entered && self.coffin_spot(c, 1).is_some())
                })?;
                self.elven.field.looked.insert(m as u16);
                let cup = self.lay_cup(m, blood)?;
                let at = self.item_pos(cup)?;
                self.player_mut().pos = self.step_by(at)?;
                let off = ItemLocation::Equipped(crate::entity::EquipSlot::OffHand);
                let held = self
                    .items
                    .iter()
                    .position(|i| i.kind == ItemKind::Torch && i.location == off)
                    .or_else(|| self.spawn_item(ItemKind::Torch, off).map(|t| t.0 as usize));
                if let Some(t) = held {
                    self.items[t].lit = true;
                }
                let empty = self
                    .carried_items()
                    .into_iter()
                    .any(|i| self.item(i).kind == ItemKind::Waterskin && self.item(i).fuel == 0);
                if !empty {
                    let bag = self.player_bag()?;
                    let skin =
                        self.spawn_item(ItemKind::Waterskin, ItemLocation::Container(bag))?;
                    self.items[skin.0 as usize].fuel = 0;
                }
            }
            "home" => {
                self.player_mut().pos = self.camp.trailhead?;
                self.refresh_sight();
                self.travel(&mut events);
            }
            "radnar" => {
                let at = self.radnar_at_alehouse()?;
                self.player_mut().pos = self.step_by(at)?;
            }
            // What is left of the errand: two more skins, and a third.
            "skins" => {
                self.elven.camp.given = 2;
                let bag = self.player_bag()?;
                let skin = self.spawn_item(ItemKind::BloodSkin, ItemLocation::Container(bag))?;
                self.items[skin.0 as usize].fuel = (self.turn() as u32) << 2 | Blood::Elf as u32;
            }
            _ => return None,
        }
        self.refresh_sight();
        self.elven_settle(&mut events);
        Some(events)
    }

    #[doc(hidden)]
    pub fn elven_line(&self) -> String {
        let c = &self.elven.camp;
        let here = self.player().pos;
        let cup = self
            .elven
            .field
            .cups
            .last()
            .and_then(|i| self.item_pos(*i))
            .filter(|p| p.level == here.level)
            .map_or_else(
                || "none".into(),
                |p| format!("{},{}", p.x - here.x, p.y - here.y),
            );
        format!(
            "stage {:?} given {} cheated {} sold {} skins {} cup {cup} no_mark {} spells {}",
            c.stage,
            c.given,
            c.cheated,
            c.sold,
            self.carried_count(ItemKind::BloodSkin),
            self.leaves_no_mark(),
            self.knows_elven_spells(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialogue::Topic;
    use crate::talk::{Key, Who};
    use crate::{Background, Interaction, InteractionTarget, ItemDest};

    fn camp() -> World {
        let b = Background::Knight;
        let mut w = World::new_region_game(11, "Ansa", b.character(), Some(b), &mut |_| {});
        w.no_wandering = true;
        w.start_at_camp(400);
        w.answer_guide(crate::tutorial::Choice::Refuse, &mut Vec::new());
        w
    }

    fn pack(w: &mut World, kind: ItemKind, fuel: u32) -> ItemId {
        let bag = w.player_bag().unwrap();
        let id = w.spawn_item(kind, ItemLocation::Container(bag)).unwrap();
        w.items[id.0 as usize].fuel = fuel;
        id
    }

    fn skin_of(w: &mut World, blood: Blood) -> ItemId {
        let fuel = (w.turn() as u32) << 2 | blood as u32;
        pack(w, ItemKind::BloodSkin, fuel)
    }

    fn say_it(w: &mut World, id: &str) -> Vec<Event> {
        w.perform(Action::Say(Key::of(id)))
    }

    /// The answer the page shows, whichever node gave it.
    fn answered(events: &[Event]) -> Option<Key> {
        events.iter().find_map(|e| match e {
            Event::Dialogue(Topic::Talk(k)) => Some(*k),
            _ => None,
        })
    }

    /// By Radnar, who has asked for the blood.
    fn asked() -> World {
        let mut w = camp();
        w.elven.camp.stage = Elven::Seen;
        w.qa_elven("radnar").expect("Radnar at the alehouse");
        say_it(&mut w, "cup_want");
        assert_eq!(w.elven_stage(), Elven::Wanted);
        w
    }

    fn cup(w: &World) -> ItemId {
        *w.elven.field.cups.last().expect("a cup")
    }

    fn decant(from: ItemId, to: ItemId) -> Action {
        Action::Liquid(LiquidAction::Decant(from, to))
    }

    #[test]
    fn a_cup_is_seen_and_cannot_be_carried_or_poured_before_the_lesson() {
        let mut w = camp();
        let events = w.qa_elven("cup").expect("a crypt for it");
        assert_eq!(w.elven_stage(), Elven::Seen);
        assert!(events
            .iter()
            .any(|e| *e == Event::Message(line("seen").into())));
        assert!(w.leads().is_empty(), "nobody has asked for it");
        let cup = cup(&w);
        assert_eq!(w.item(cup).display_name(), "cup of fresh blood");
        let take = Action::Interact(InteractionTarget::Item(cup), Interaction::Take);
        let bag = w.player_bag().unwrap();
        for act in [take, Action::MoveItem(cup, ItemDest::Container(bag, None))] {
            w.perform(act);
            assert!(matches!(w.item(cup).location, ItemLocation::Ground(_)));
        }
        let lines = w.item_menu(cup, None);
        let pour = lines.iter().find(|l| l.note == line("untaught"));
        assert!(!pour.expect("a line that says why not").live);
        let skin = pack(&mut w, ItemKind::Waterskin, 0);
        w.perform(decant(cup, skin));
        w.perform(Action::Liquid(LiquidAction::Pour(cup)));
        assert_eq!(w.item(cup).kind, ItemKind::BurialCup);
        assert_eq!(w.item(skin).kind, ItemKind::Waterskin);
    }

    #[test]
    fn blood_goes_from_the_cup_into_a_skin_and_the_cup_is_silver() {
        let mut w = asked();
        w.qa_elven("cup").unwrap();
        let cup = cup(&w);
        assert_eq!(w.item(cup).display_name(), "cup of elven blood");
        let full = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Waterskin && w.item(*i).fuel > 0);
        if let Some(full) = full {
            w.perform(decant(cup, full));
            assert_eq!(w.item(full).kind, ItemKind::Waterskin, "it has water in it");
        }
        let line = w
            .item_uses(cup)
            .into_iter()
            .find(|l| matches!(l.act, Action::Liquid(LiquidAction::Decant(..))) && l.live)
            .expect("a skin to pour it into");
        w.perform(line.act);
        let skin = w.blood_skin(Some(Blood::Elf)).expect("in the pack");
        assert_eq!(w.item(skin).display_name(), "skin of elven blood");
        assert_eq!(w.item(cup).display_name(), "silver goblet");
        let take = Action::Interact(InteractionTarget::Item(cup), Interaction::Take);
        w.perform(take);
        assert!(w.carried_items().contains(&cup));
    }

    #[test]
    fn blood_turns_in_a_day_and_the_skin_must_be_washed_at_the_well() {
        let mut w = asked();
        let skin = skin_of(&mut w, Blood::Human);
        w.elven_settle(&mut Vec::new());
        assert_eq!(w.item(skin).kind, ItemKind::BloodSkin);
        w.skip(KEEPS + 1, &mut Vec::new());
        let mut events = Vec::new();
        w.elven_settle(&mut events);
        assert_eq!(w.item(skin).kind, ItemKind::FoulSkin);
        assert_eq!(events, [Event::Message(line("turned").into())]);
        let wash = Action::Liquid(LiquidAction::Wash(skin));
        if !w.at_well() {
            w.perform(wash);
            assert_eq!(w.item(skin).kind, ItemKind::FoulSkin);
        }
        let well = w
            .structures()
            .find(|(_, s)| s.kind == crate::StructureKind::Prop(crate::Prop::Well))
            .map(|(_, s)| s.pos)
            .unwrap();
        w.player_mut().pos = w.step_by(well).unwrap();
        assert!(w.item_uses(skin).iter().any(|l| l.act == wash && l.live));
        w.perform(wash);
        assert_eq!(w.item(skin).kind, ItemKind::Waterskin);
        assert_eq!(w.item(skin).fuel, 0);
    }

    #[test]
    fn a_vessel_takes_only_what_it_has_room_for() {
        let mut w = camp();
        for i in w.carried_items() {
            if w.item(i).kind == ItemKind::Waterskin {
                w.destroy_item(i);
            }
        }
        let max = crate::provisions::rules().skin_drinks;
        let (a, b) = (
            pack(&mut w, ItemKind::Waterskin, max - 1),
            pack(&mut w, ItemKind::Waterskin, 2),
        );
        w.perform(decant(a, b));
        assert_eq!(w.item(b).fuel, max);
        assert_eq!(w.item(a).fuel, 1);
        let mug = pack(&mut w, ItemKind::WoodenMug, 0);
        w.perform(decant(b, mug));
        assert_eq!(w.item(mug).display_name(), "wooden mug of water");
        assert_eq!(w.item(b).fuel, max - 1);
        // Beer and water do not mix, and oil goes into no skin.
        let beer = pack(&mut w, ItemKind::BeerSkin, 2);
        w.perform(decant(beer, a));
        assert_eq!((w.item(beer).fuel, w.item(a).fuel), (2, 1));
        w.perform(decant(a, a));
        assert_eq!(w.item(a).fuel, 1);
        let jar = pack(&mut w, ItemKind::Amphora, Liquid::Oil as u32);
        let empty = pack(&mut w, ItemKind::Waterskin, 0);
        w.perform(decant(jar, empty));
        assert_eq!(w.item(jar).fuel, Liquid::Oil as u32);
        // The last of the beer leaves a waterskin.
        w.perform(decant(beer, empty));
        assert_eq!(w.item(empty).display_name(), "beer skin (2 drinks)");
        assert_eq!(w.item(beer).display_name(), "waterskin, empty");
        // A mug of water is a day's water, and is empty after.
        w.perform(Action::UseItem(mug));
        assert_eq!(w.item(mug).display_name(), "wooden mug, empty");
    }

    #[test]
    fn elven_blood_on_the_floor_is_the_best_pool_there_is() {
        let mut w = asked();
        w.qa_elven("cup").unwrap();
        let (cup, here) = (cup(&w), w.player().pos);
        let told = w.perform(Action::Liquid(LiquidAction::Pour(cup)));
        assert_eq!(
            w.blood_bonus(here),
            Some(rules().elven.pool_bonus),
            "{told:?}"
        );
        w.consume_blood(here);
        w.elven_settle(&mut Vec::new());
        assert!(w.elven.field.pools.is_empty());
        let skin = skin_of(&mut w, Blood::Human);
        w.perform(Action::Liquid(LiquidAction::Pour(skin)));
        assert!(w
            .blood_bonus(here)
            .is_some_and(|b| b < rules().elven.pool_bonus));
        assert_eq!(w.item(skin).kind, ItemKind::FoulSkin);
    }

    #[test]
    fn three_true_skins_find_the_last_of_them() {
        let mut w = asked();
        assert!(w.leads()[0].open);
        for (n, node) in ["elf_1", "elf_2", "elf_3"].into_iter().enumerate() {
            assert!(
                matches!(say_it(&mut w, node)[..], [Event::Blocked]) || w.elven_given() == n as u8
            );
            skin_of(&mut w, Blood::Elf);
            let (before, pays) = (w.funds(), w.deed_pays(Does::GiveElf).unwrap());
            say_it(&mut w, node);
            assert_eq!(w.funds(), before + pays, "{node}");
            assert_eq!(w.elven_given(), n as u8 + 1);
            assert!(w.blood_skin(Some(Blood::Elf)).is_none());
        }
        assert_eq!(w.elven_stage(), Elven::Told);
        assert!(w.fondness(Who::Guide) > rules().regard[&Who::Guide]);
        for id in ["search_1", "search_2"] {
            assert!(w.talk_page(Key::of(id)).is_some(), "{id}");
        }
        say_it(&mut w, "search_3");
        assert_eq!(w.elven_stage(), Elven::Last);
        assert!(!w.leads()[0].open);
        say_it(&mut w, "last_spells");
        assert!(w.knows_elven_spells());
        // Another looter finds him as he is, and can learn them too.
        w.elven_passes_on();
        assert_eq!(w.elven_stage(), Elven::Last);
    }

    #[test]
    fn a_lie_that_is_believed_ruins_the_search() {
        let mut w = asked();
        for _ in 0..2 {
            w.elven.camp.given += 1;
        }
        // The dice decide whether he believes it: one seed of each.
        let (mut believed, mut caught) = (None, None);
        for seed in 0..200 {
            let mut t = w.clone();
            t.play_rng = crate::rng::Rng::new(seed);
            let skin = skin_of(&mut t, Blood::Human);
            let said = answered(&say_it(&mut t, "false_give")).expect("an answer");
            if said == Key::of("false_give") {
                believed = Some(t);
            } else {
                assert_eq!(said, Key::of("false_caught"));
                assert_eq!(t.item(skin).display_name(), "waterskin, empty");
                caught = Some(t);
            }
            if believed.is_some() && caught.is_some() {
                break;
            }
        }
        let caught = caught.expect("a seed that fails");
        assert_eq!(caught.elven_given(), 2);
        assert!(!caught.elven_cheated());
        assert_eq!(caught.fondness(Who::Guide), rules().regard[&Who::Guide] - 3);
        let mut w = believed.expect("a seed that succeeds");
        assert_eq!(w.elven_stage(), Elven::Told);
        let page = w.talk_page(Key::of("search_1")).unwrap();
        assert!(page.replies.iter().any(|r| r.words == "What is it doing?"));
        assert!(matches!(say_it(&mut w, "search_3")[..], [Event::Blocked]));
        say_it(&mut w, "search_2f");
        assert_eq!(w.elven_stage(), Elven::Failed);
        assert_eq!(w.fondness(Who::Guide), 0);
        assert!(!w.knows_elven_spells());
    }

    #[test]
    fn the_red_tent_pays_more_than_he_does() {
        let mut w = asked();
        assert!(w.deed_pays(Does::SellHer) > w.deed_pays(Does::GiveElf));
        let at = w
            .structures()
            .find(|(_, s)| s.kind == crate::StructureKind::CampFolk(crate::Trader::Patron))
            .map(|(_, s)| s.pos)
            .expect("the red tent");
        let ways = crate::Dir8::ALL.map(|d| at.offset(d.delta().0, d.delta().1));
        for p in ways {
            w.player_mut().pos = p;
            if w.is_passable(p) && w.within_talk(Who::Sorceress) {
                break;
            }
        }
        assert!(w.within_talk(Who::Sorceress));
        skin_of(&mut w, Blood::Elf);
        let before = w.funds();
        say_it(&mut w, "her_buys");
        assert_eq!(w.funds(), before + w.deed_pays(Does::SellHer).unwrap());
        assert_eq!((w.elven.camp.sold, w.elven_given()), (1, 0));
    }

    #[test]
    fn cups_come_to_the_middling_mounds_by_the_field_and_not_by_the_dice() {
        let mut w = camp();
        w.qa_elven("cup").unwrap();
        w.elven = ElvenCups::default();
        let (rng, play) = (w.rng.clone(), w.play_rng.clone());
        w.elven_settle(&mut Vec::new());
        assert_eq!((&w.rng, &w.play_rng), (&rng, &play));
        assert_eq!(w.elven.field.looked.len(), 1);
        // Over all mounds: about as many as the numbers say, of each kind.
        let r = &rules().elven;
        let have = (0..1000).filter(|m| w.mound_number(*m, 1) % 100 < u64::from(r.chance));
        assert!((350..450).contains(&have.count()));
        let elf = (0..1000).filter(|m| w.cup_kind(*m) == Blood::Elf).count();
        assert!((300..400).contains(&elf), "{elf}");
    }

    #[test]
    fn the_two_spells_do_what_they_say() {
        let mut w = asked();
        w.qa_elven("cup").unwrap();
        let start = w.player().pos;
        assert!(w.elven_valid(Spell::TheWayWeCame).is_ok());
        w.elven_cast(Spell::TheWayWeCame, Power::Reversed, &mut Vec::new());
        assert_eq!(w.player().pos, start);
        w.elven_cast(Spell::TheWayWeCame, Power::Normal, &mut Vec::new());
        let at = w.player().pos;
        let up = crate::Dir8::ALL.into_iter().any(|d| {
            let (x, y) = d.delta();
            let p = at.offset(x, y);
            w.levels[p.level].tile(p.x, p.y) == Tile::StairsUp || w.at_shaft_foot(p)
        });
        assert!(up && at.level == start.level, "beside the stair");
        assert!(!w.leaves_no_mark());
        let before: i32 = w
            .stealth_modifiers(ActorId::PLAYER)
            .iter()
            .map(|m| m.value)
            .sum();
        w.elven_cast(Spell::LeaveNoMark, Power::Normal, &mut Vec::new());
        assert!(w.leaves_no_mark());
        let after: i32 = w
            .stealth_modifiers(ActorId::PLAYER)
            .iter()
            .map(|m| m.value)
            .sum();
        assert_eq!(after - before, rules().elven.no_mark_stealth);
        let step = crate::Dir8::ALL.into_iter().find(|d| {
            let (x, y) = d.delta();
            let p = at.offset(x, y);
            w.is_passable(p) && w.levels[p.level].tile(p.x, p.y) != Tile::StairsUp
        });
        let events = w.perform(Action::Move(step.expect("a way to step")));
        assert!(
            !events.iter().any(|e| matches!(
                e,
                Event::Sound {
                    sound: Sound::Step,
                    ..
                }
            )),
            "{events:?}"
        );
        w.time += (rules().elven.no_mark.0 + 1) * crate::schedule::TURN;
        w.elven_settle(&mut Vec::new());
        assert!(!w.leaves_no_mark());
    }

    #[test]
    fn a_rite_drinks_human_blood_from_a_skin_and_never_elven() {
        let mut w = asked();
        let elf = skin_of(&mut w, Blood::Elf);
        let man = skin_of(&mut w, Blood::Human);
        w.empty_vessel(man);
        assert_eq!(w.item(man).kind, ItemKind::FoulSkin);
        assert_eq!(w.blood_skin(Some(Blood::Elf)), Some(elf));
        assert_eq!(w.blood_skin(None), None);
    }
}
