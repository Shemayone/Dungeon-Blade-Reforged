//! The region round the camp: twelve fields in three rings, each a
//! world of its own.
//!
//! A field is made the first time someone walks to it and is kept from
//! then on, in a file of its own. Only one is in hand at a time. The
//! looter changes field at the camp's signpost: they, what they carry,
//! the hands with them, what lies in the camp and its chest, and all
//! that the camp knows are lifted out of one world and set down in the
//! next. Everything else of a field stays with it and goes on without
//! them, a restock for every few days away.
//!
//! The numbers are in `data/region.ron` and the names in
//! `data/text/names.ron`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::actor::{Actor, ActorId};
use crate::camp::{silver, CampState};
use crate::container::{Container, ContainerId};
use crate::entity::{EquipSlot, Item, ItemId, ItemLocation, StructureKind};
use crate::field::FieldParams;
use crate::geom::GridPos;
use crate::hand::HandKind;
use crate::hire::{Hire, Lot};
use crate::rng::Rng;
use crate::stamp::content;
use crate::text::text;
use crate::world::{Event, World};

/// A ring of `data/region.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RingRule {
    pub id: String,
    /// Silver for the way to a field of this ring.
    pub word: u32,
    /// The profiles of its fields, nearest first.
    pub fields: Vec<String>,
}

/// The numbers of `data/region.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionRules {
    pub rings: Vec<RingRule>,
    pub restock_days: u32,
    pub restock_most: u32,
}

impl RegionRules {
    pub fn parse(source: &str) -> Result<RegionRules, String> {
        let data: RegionRules = ron::from_str(source).map_err(|e| {
            format!(
                "data/region.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        if data.rings.is_empty() || data.rings[0].fields.is_empty() {
            return Err("data/region.ron: the near ring has a field to start in".into());
        }
        if data.restock_days == 0 {
            return Err("data/region.ron: restock_days is at least 1".into());
        }
        let c = content();
        for ring in &data.rings {
            if c.ring(&ring.id).is_none() {
                return Err(format!(
                    "data/region.ron: no ring \"{}\" in data/fields/profiles.ron",
                    ring.id
                ));
            }
            for field in &ring.fields {
                let Some(profile) = c.profile(field) else {
                    return Err(format!("data/region.ron: no field profile \"{field}\""));
                };
                if !profile.rings.contains(&ring.id) {
                    return Err(format!(
                        "data/region.ron: a {field} does not lie in the {} ring",
                        ring.id
                    ));
                }
            }
        }
        Ok(data)
    }

    /// How many fields the region has.
    pub fn fields(&self) -> usize {
        self.rings.iter().map(|r| r.fields.len()).sum()
    }
}

static RULES: OnceLock<RegionRules> = OnceLock::new();

/// The numbers, read once: from the file beside the source in a debug
/// build, and from the copy built in otherwise.
pub fn rules() -> &'static RegionRules {
    RULES.get_or_init(|| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/region.ron");
        let built_in = include_str!("../../../data/region.ron");
        let loaded = if cfg!(debug_assertions) && file.exists() {
            match std::fs::read_to_string(&file) {
                Ok(source) => RegionRules::parse(&source),
                Err(e) => Err(format!("data/region.ron: {e}")),
            }
        } else {
            RegionRules::parse(built_in)
        };
        loaded.unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
    })
}

/// One field of the region.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slot {
    /// The ring it lies in, by its place in the rules.
    pub ring: u8,
    pub profile: String,
    pub seed: u64,
    pub name: String,
    /// The looters know the way there.
    pub known: bool,
    /// Someone has been there, and it is kept.
    pub visited: bool,
    /// The day it was last left.
    pub left_day: u32,
    /// Whether it was made with a hand of the lich in it; `None` until
    /// it is made.
    pub made_hand: Option<bool>,
    /// A field beyond the far ring found after the new serpent's ending:
    /// it lies a tier deeper.
    pub dark: bool,
}

impl Slot {
    pub fn params(&self) -> FieldParams {
        let ring = &rules().rings[self.ring as usize].id;
        FieldParams {
            profile: self.profile.clone(),
            ring: if self.dark {
                format!("{ring}_dark")
            } else {
                ring.clone()
            },
            tombs_taken: Vec::new(),
            hand: None,
            ..FieldParams::default()
        }
    }

    /// What kind of field it is, in words.
    pub fn kind(&self) -> &'static str {
        content()
            .profile(&self.profile)
            .map_or("field", |p| p.name.as_str())
    }

    pub fn ring_name(&self) -> &'static str {
        content()
            .ring(&rules().rings[self.ring as usize].id)
            .map_or("ring", |r| r.name.as_str())
    }
}

/// The fields round the camp, and which one the looter is in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Region {
    pub seed: u64,
    pub slots: Vec<Slot>,
    pub here: usize,
    /// The hand-made tombs laid in its fields, and the field of each: no
    /// field made later lays one of them again.
    pub tombs: Vec<(String, u8)>,
}

impl Region {
    /// The region of a world's seed: the same fields in the same places
    /// every time, and only the nearest known.
    pub fn new(seed: u64) -> Region {
        let d = rules();
        let names = &text().field_names;
        let mut rng = crate::field::stage_rng(seed, "region");
        // The names go round in an order of the seed's, but the first
        // field is always the first name: it is the one the camp was
        // pitched for.
        let mut order: Vec<usize> = (1..names.len().max(1)).collect();
        for i in (1..order.len()).rev() {
            let j = rng.range(0, i as i32) as usize;
            order.swap(i, j);
        }
        order.insert(0, 0);
        let mut slots = Vec::new();
        for (r, ring) in d.rings.iter().enumerate() {
            for profile in &ring.fields {
                let n = slots.len();
                let name = names
                    .get(order[n % order.len()])
                    .cloned()
                    .unwrap_or_else(|| format!("the field {}", n + 1));
                slots.push(Slot {
                    ring: r as u8,
                    profile: profile.clone(),
                    seed: seed ^ (n as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15),
                    name,
                    known: n == 0,
                    visited: n == 0,
                    left_day: 0,
                    made_hand: None,
                    dark: false,
                });
            }
        }
        Region {
            seed,
            slots,
            here: 0,
            tombs: Vec::new(),
        }
    }

    /// How the mounds of a field are laid out. It follows from the
    /// region's seed, so no save has to keep it.
    pub fn lie(&self, slot: usize) -> &'static crate::lie::Lie {
        let dealt = |n: usize| crate::lie::dealt(self.seed, n);
        // Rings round one hill leave a river no way through.
        let mut id = dealt(slot);
        if id == crate::lie::CROWN
            && crate::ground::river_through(crate::country::map().field(slot))
        {
            id = [slot + 1, slot + 2]
                .map(dealt)
                .into_iter()
                .find(|other| *other != crate::lie::CROWN)
                .unwrap_or(id);
        }
        crate::lie::lie(id)
    }

    /// What to make a field of the region with: its slot's profile and
    /// ring, and the tombs laid already elsewhere.
    pub fn params(&self, slot: usize) -> FieldParams {
        FieldParams {
            tombs_taken: self.tombs.iter().map(|(id, _)| id.clone()).collect(),
            hand: self.hand_kind(slot),
            lie: self.lie(slot).id.clone(),
            land: Some(crate::wild::Site {
                hex: crate::country::map().field(slot),
                seed: self.seed,
            }),
            ..self.slots[slot].params()
        }
    }

    /// The fields whose maze may go deep enough for a hand of the lich,
    /// in the order of the region.
    pub fn maze_slots(&self) -> Vec<usize> {
        // The fields beyond the far ring came after the lich's hands.
        (0..self.slots.len().min(rules().fields()))
            .filter(|n| matches!(self.slots[*n].profile.as_str(), "maze_field" | "deep_field"))
            .collect()
    }

    /// Which of the three hands a field's would be: each maze field of
    /// the region has another, in an order of the region's seed.
    pub fn hand_kind(&self, slot: usize) -> Option<HandKind> {
        let k = self.maze_slots().iter().position(|n| *n == slot)?;
        let mut kinds = HandKind::ALL;
        let mut rng = crate::field::stage_rng(self.seed, "hands of the region");
        for i in (1..kinds.len()).rev() {
            let j = rng.range(0, i as i32) as usize;
            kinds.swap(i, j);
        }
        Some(kinds[k % kinds.len()])
    }

    /// Notes the tombs a newly made field laid.
    pub fn note_tombs(&mut self, slot: usize, laid: Vec<String>) {
        self.tombs
            .extend(laid.into_iter().map(|id| (id, slot as u8)));
    }

    pub fn current(&self) -> &Slot {
        &self.slots[self.here]
    }

    /// The nearest field nobody knows the way to yet.
    pub fn next_unknown(&self) -> Option<usize> {
        self.slots.iter().position(|s| !s.known)
    }

    /// The ring past the far ring, by its place in the rules.
    pub fn beyond_ring() -> Option<usize> {
        rules().rings.iter().position(|r| r.fields.is_empty())
    }

    /// Finds a new field beyond the far ring, not yet known: of a kind
    /// drawn by the profiles' weights, from the region's seed and its
    /// number alone. Its slot.
    pub fn add_beyond(&mut self, dark: bool) -> Option<usize> {
        let ring = Region::beyond_ring()?;
        let id = &rules().rings[ring].id;
        let n = self.slots.len();
        let mut rng = crate::field::stage_rng(self.seed, &format!("beyond {n}"));
        let kinds: Vec<(&str, u32)> = content()
            .fields
            .profiles
            .iter()
            .filter(|p| p.weight > 0 && p.rings.contains(id))
            .map(|p| (p.id.as_str(), p.weight))
            .collect();
        let total: u32 = kinds.iter().map(|(_, w)| w).sum();
        if total == 0 {
            return None;
        }
        let mut roll = rng.range(0, total as i32 - 1) as u32;
        let profile = kinds
            .iter()
            .find(|(_, w)| {
                let hit = roll < *w;
                roll = roll.saturating_sub(*w);
                hit
            })
            .map_or(kinds[0].0, |(p, _)| p);
        let k = n - rules().fields();
        let names = &text().beyond_names;
        let name = names
            .get(k)
            .cloned()
            .unwrap_or_else(|| format!("the outer field {}", k + 1));
        self.slots.push(Slot {
            ring: ring as u8,
            profile: profile.to_string(),
            seed: self.seed ^ (n as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15),
            name,
            known: false,
            visited: false,
            left_day: 0,
            made_hand: Some(false),
            dark,
        });
        Some(n)
    }
}

/// A line of the signpost's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldRow {
    pub slot: usize,
    pub label: String,
    /// How long the walk is.
    pub price: String,
    pub note: String,
    pub live: bool,
    /// The field the looter came in from.
    pub here: bool,
}

/// Where the fields that are not in hand are kept.
pub trait Shelf {
    fn put(&mut self, slot: usize, world: &World) -> Result<(), String>;
    /// The field kept for a slot, if one was ever put there.
    fn take(&mut self, slot: usize) -> Result<Option<World>, String>;
}

/// A shelf that lives and dies with the program: for tests.
#[derive(Default)]
pub struct MemoryShelf(pub HashMap<usize, World>);

impl Shelf for MemoryShelf {
    fn put(&mut self, slot: usize, world: &World) -> Result<(), String> {
        self.0.insert(slot, world.clone());
        Ok(())
    }

    fn take(&mut self, slot: usize) -> Result<Option<World>, String> {
        Ok(self.0.get(&slot).cloned())
    }
}

/// Things lifted out of a world, numbered among themselves.
#[derive(Debug, Clone, Default)]
struct Parcel {
    items: Vec<Item>,
    containers: Vec<Container>,
}

/// Everything that walks from one field to the next.
#[derive(Debug, Clone)]
pub struct Traveller {
    player: Actor,
    recovery: Vec<Option<u64>>,
    /// The looter's hands and slots, as numbers of the parcel.
    equipment: [Option<u32>; EquipSlot::COUNT],
    parcel: Parcel,
    /// What lay on the camp's ground: where, and its number.
    lying: Vec<((i32, i32), u32)>,
    /// What the camp's chests held, by the chest's place.
    chests: Vec<((i32, i32), u32)>,
    /// The hands along: their place in the list, themselves, their
    /// pack.
    hands: Vec<(usize, Actor, Option<u32>)>,
    hire: Hire,
    street: std::collections::BTreeMap<usize, crate::burglars::Account>,
    shares: std::collections::BTreeMap<usize, u32>,
    tallies: std::collections::BTreeMap<usize, crate::silver::Tally>,
    camp: CampState,
    settlement: crate::settlement::Settlement,
    time: u64,
    play_rng: Rng,
    region: Region,
    repute: i32,
    cult_standing: i32,
    background: Option<crate::background::Background>,
    lore: crate::testament::Lore,
    sorcery: crate::rite::Sorcery,
    magic: crate::spells::Magic,
    ritual_bag: crate::ritual::Traveller,
    later: crate::later::Later,
    forgiving: bool,
    hints: crate::hints::Hints,
    guests: crate::world::CampGuests,
    meetings: crate::world::Personal,
    voices: crate::voices::Voices,
    claims: Vec<(ItemId, crate::haunt::Origin)>,
    haunt: Option<crate::Whisperer>,
    salted_until: u64,
    story: crate::story::Story,
    pages: Vec<crate::pages::Page>,
    past_dead: Vec<(String, String)>,
    tipsy_until: u64,
    leads: crate::leads::CampLeads,
    elven: crate::elven::ElvenCamp,
    blade: crate::blade::BladeCamp,
    below: crate::below::BelowCamp,
    gate: crate::gate::GateCamp,
    drank_day: Option<u64>,
    country: crate::country::Abroad,
    roam: crate::wild::Roam,
    rambles: crate::wayside::Rambles,
    landmarks: crate::landmarks::Lore,
    delves: crate::delves::Lore,
    village: crate::village::Village,
    moves_seen: crate::melee::Seen,
    jobs: crate::jobs::Jobs,
    odrun: crate::odrun::Odrun,
    living: crate::bushcraft::Living,
    training: crate::trainer::Training,
    kennel: crate::dog::Kennel,
    /// Horses and mules, their bags as numbers of the parcel.
    stable: crate::beasts::Stable,
    pales: crate::palisade::Palisade,
    looks: crate::look::Looks,
    potions: crate::potions::Potions,
    /// The ground they left, as [`World::here_slot`] numbers it.
    slot: u16,
}

/// Lifts things out of a world into a parcel, each once.
struct Lift<'a> {
    world: &'a World,
    parcel: Parcel,
    items: HashMap<u32, u32>,
    containers: HashMap<u32, u32>,
}

impl Lift<'_> {
    fn item(&mut self, id: ItemId) -> u32 {
        if let Some(n) = self.items.get(&id.0) {
            return *n;
        }
        let n = self.parcel.items.len() as u32;
        self.items.insert(id.0, n);
        self.parcel.items.push(self.world.item(id).clone());
        if let Some(inside) = self.world.item(id).container {
            self.container(inside);
        }
        n
    }

    fn container(&mut self, id: ContainerId) -> u32 {
        if let Some(n) = self.containers.get(&id.0) {
            return *n;
        }
        let n = self.parcel.containers.len() as u32;
        self.containers.insert(id.0, n);
        self.parcel
            .containers
            .push(self.world.container(id).clone());
        for (item, _, _) in self.world.container(id).items() {
            self.item(item);
        }
        n
    }

    /// Renumbers what points from one lifted thing to another.
    fn finish(mut self) -> (Parcel, HashMap<u32, u32>, HashMap<u32, u32>) {
        let (items, containers) = (self.items, self.containers);
        for item in self.parcel.items.iter_mut() {
            item.container = item
                .container
                .and_then(|c| containers.get(&c.0))
                .map(|n| ContainerId(*n));
            if let ItemLocation::Container(c) = item.location {
                item.location = match containers.get(&c.0) {
                    Some(n) => ItemLocation::Container(ContainerId(*n)),
                    None => ItemLocation::Gone,
                };
            }
            // A key opens something in the field it was found in.
            item.opens = None;
            item.lit = false;
        }
        for c in self.parcel.containers.iter_mut() {
            c.renumber(&|i| items.get(&i.0).map(|n| ItemId(*n)));
        }
        (self.parcel, items, containers)
    }
}

impl World {
    pub fn region(&self) -> Option<&Region> {
        self.region.as_ref()
    }

    /// The camp's trail to the field in hand, in turns.
    pub fn trail_turns(&self) -> u64 {
        match &self.region {
            Some(region) => self.trail_turns_of(region.here),
            None => crate::data::data().camp.trail_turns,
        }
    }

    /// The same trail as the looter goes now, on foot or in the saddle.
    pub fn trail_ridden(&self) -> u64 {
        let m = crate::country::map();
        self.region
            .as_ref()
            .and_then(|r| self.way_turns(m.camp(), m.field(r.here)))
            .unwrap_or_else(|| self.trail_turns())
    }

    /// The walk from the camp to a field of the region, in turns, as the
    /// map of the country has it.
    pub fn trail_turns_of(&self, slot: usize) -> u64 {
        let m = crate::country::map();
        self.region
            .as_ref()
            .filter(|r| slot < r.slots.len())
            .and_then(|_| m.from_camp(m.field(slot)))
            .unwrap_or(crate::data::data().camp.trail_turns)
    }

    /// The looter's first field: the nearest of a new region.
    pub fn new_region_game(
        seed: u64,
        name: &str,
        character: crate::rules::Character,
        background: Option<crate::background::Background>,
        watch: &mut dyn FnMut(&'static str),
    ) -> World {
        let mut region = Region::new(seed);
        let slot = region.current().clone();
        let mut w = World::new_game_in(
            slot.seed,
            name,
            character,
            background,
            &region.params(region.here),
            watch,
        );
        region.note_tombs(region.here, w.tombs_laid());
        let here = region.here;
        region.slots[here].made_hand = Some(!w.hands.is_empty());
        w.region = Some(region);
        // The looks of the potions are those of the country.
        w.relabel_vessels();
        w.lay_camp_ground();
        w
    }

    /// Remove the first field's trail marker and any old chalk boards.
    /// During generation only the hex is known. A save from before fields
    /// had hexes still knows its slot. Practice games have no mound records.
    /// Leave the trailhead and the IDs of all other structures intact.
    pub(crate) fn clear_first_cairn_signs(&mut self) {
        if self.mound_info(0).is_none() || self.in_the_wild().is_some() {
            return;
        }
        let first = self.region().map_or_else(
            || {
                self.hexagon()
                    .is_some_and(|h| h == crate::country::map().field(0))
            },
            |r| r.here == 0,
        );
        if !first {
            return;
        }
        let signs: Vec<_> = self
            .structures()
            .filter(|(_, s)| {
                !s.gone
                    && s.pos.level == crate::field::SURFACE
                    && matches!(
                        s.kind,
                        StructureKind::Signpost | StructureKind::DiggersTip(_)
                    )
            })
            .map(|(id, _)| id)
            .collect();
        for id in signs {
            self.remove_structure(id);
        }
    }

    /// The signpost's list: the field the looter came from first, then
    /// every other they know the way to, nearest first.
    pub fn field_rows(&self) -> Vec<FieldRow> {
        let Some(region) = &self.region else {
            return Vec::new();
        };
        let can = self.at_camp() && !self.fight_on;
        let mut rows: Vec<FieldRow> = region
            .slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.known)
            .map(|(n, s)| {
                let turns = self.trail_turns_of(n);
                FieldRow {
                    slot: n,
                    label: s.name.clone(),
                    price: crate::road::duration(turns),
                    note: format!(
                        "{}, in the {}. {}",
                        s.kind(),
                        s.ring_name(),
                        // Fields laid out before the lies of the land came
                        // in keep their rings, so what was seen on the
                        // ground is not told here.
                        if n == region.here {
                            "You came in from there."
                        } else if s.visited {
                            "You have been there."
                        } else {
                            &region.lie(n).line
                        }
                    ),
                    live: can,
                    here: n == region.here,
                }
            })
            .collect();
        rows.sort_by_key(|r| (!r.here, r.slot));
        rows
    }

    /// What the old diggers ask for the way to the nearest field nobody
    /// here knows: the field, and the price in tenths of silver.
    pub fn field_word(&self) -> Option<(usize, u32)> {
        let region = self.region.as_ref()?;
        if let Some(n) = region.next_unknown() {
            return Some((n, rules().rings[region.slots[n].ring as usize].word * 10));
        }
        // After the ending, the old diggers know of ground past the far
        // ring.
        self.after()?;
        let ring = Region::beyond_ring()?;
        Some((region.slots.len(), rules().rings[ring].word * 10))
    }

    /// What the old diggers say of the next field they would sell.
    pub fn field_word_note(&self) -> Option<String> {
        let (n, _) = self.field_word()?;
        let region = self.region.as_ref()?;
        Some(match region.slots.get(n) {
            Some(slot) => format!("Where the next ground lies, in the {}.", slot.ring_name()),
            None => crate::story::words().after.beyond_note.clone(),
        })
    }

    /// Pays the old diggers for the way to another field.
    pub(crate) fn buy_field_word(&mut self, events: &mut Vec<Event>) -> bool {
        let Some((n, price)) = self.field_word() else {
            return false;
        };
        if !self.pay(price, events) {
            events.push(Event::Message(format!(
                "That is {} silver, and you have not got it.",
                silver(price)
            )));
            return false;
        }
        let beyond = n == self.region.as_ref().map_or(0, |r| r.slots.len());
        if beyond {
            let dark = self.after_is(crate::after::After::NewSerpent);
            let made = self.region.as_mut().and_then(|r| r.add_beyond(dark));
            if made != Some(n) {
                return false;
            }
        }
        let name = self.learn_field(n).unwrap_or_default();
        let slot = &self.region.as_ref().expect("a region").slots[n];
        if beyond {
            events.push(Event::Message(
                crate::story::words()
                    .after
                    .beyond_sold
                    .replace("{silver}", &silver(price))
                    .replace("{name}", &name)
                    .replace("{kind}", &slot.kind().to_lowercase()),
            ));
            return true;
        }
        events.push(Event::Message(format!(
            "The old diggers take {} silver and scratch the way in the dirt with a stick: {name}, a {} in the {}. \"Past the second standing stone, and keep the water on your left.\"",
            silver(price),
            slot.kind().to_lowercase(),
            slot.ring_name()
        )));
        true
    }

    /// The way to a field becomes known. Its name, if it was news.
    pub(crate) fn learn_field(&mut self, n: usize) -> Option<String> {
        let slot = self.region.as_mut()?.slots.get_mut(n)?;
        if slot.known {
            return None;
        }
        slot.known = true;
        Some(slot.name.clone())
    }

    /// The way to the nearest unknown field, as a map or a rumour would
    /// give it.
    pub fn learn_next_field(&mut self) -> Option<String> {
        let n = self.region.as_ref()?.next_unknown()?;
        self.learn_field(n)
    }

    /// Why the looter cannot set out for another field, if they cannot.
    pub fn cannot_leave(&self, to: usize) -> Option<String> {
        if let Some(reason) = self.silver_block().or_else(|| self.goods_block()) {
            return Some(reason);
        }
        let Some(region) = &self.region else {
            return Some("There is one trail out of the camp.".into());
        };
        // Walking there already, by the map: they stand on its hexagon.
        if let Some(at) = self.abroad() {
            if at != crate::country::map().field(to) {
                return Some(crate::country::words().not_here.clone());
            }
            if !self.country.from_camp {
                return Some(crate::country::words().home_first.clone());
            }
        } else if !self.at_camp() {
            return Some("The ways to the other fields start at the camp.".into());
        }
        if self.fight_on {
            return Some("Not with something at your heels.".into());
        }
        if self.over.is_some() {
            return Some("The dead walk nowhere.".into());
        }
        match region.slots.get(to) {
            None => Some("There is no such field.".into()),
            Some(s) if !s.known => Some("You do not know the way there.".into()),
            Some(_) if to == region.here => Some("You are on its trail already.".into()),
            Some(_) if self.burden() >= crate::carry::Burden::Pinned => {
                Some("You cannot move under this load, let alone walk the trail.".into())
            }
            Some(_) => None,
        }
    }

    /// Whether the looter stands by a signpost.
    pub fn by_signpost(&self) -> bool {
        let at = self.player().pos;
        self.structures().any(|(_, s)| {
            s.kind == StructureKind::Signpost
                && !s.gone
                && s.pos.level == at.level
                && at.is_adjacent(s.pos)
        })
    }

    /// The whole trail for scripted journeys and the campaign looter.
    pub(crate) fn take_trail_to(&mut self, to: usize, events: &mut Vec<Event>) -> u32 {
        if !self.on_first_cairns() && !self.by_signpost() {
            events.push(Event::Message("The trail begins at the signpost.".into()));
            return crate::action::cost::FREE;
        }
        if let Some(topic) = self.goods_question() {
            events.push(Event::Dialogue(topic));
            return crate::action::cost::FREE;
        }
        if self.region.as_ref().is_none_or(|r| r.here == to) {
            return self.travel(events);
        }
        let why = self
            .cannot_leave(to)
            .unwrap_or_else(|| "That way is another day's walking.".into());
        events.push(Event::Message(why));
        crate::action::cost::FREE
    }

    /// Lifts the looter and all that goes with them out of this world,
    /// which is left as the field alone.
    pub(crate) fn depart(&mut self) -> Traveller {
        let necro = self.necro_depart();
        let mut magic = self.depart_magic(necro);
        self.dismiss_called();
        let camp = self.camp.level.expect("a camp");
        let mut lift = Lift {
            world: self,
            parcel: Parcel::default(),
            items: HashMap::new(),
            containers: HashMap::new(),
        };
        if let Some(c) = &mut magic.necro.travelling_pack {
            *c = ContainerId(lift.container(*c));
        }
        let mut equipment = [None; EquipSlot::COUNT];
        for (slot, item) in self.player().equipment.iter().enumerate() {
            equipment[slot] = item.map(|i| lift.item(i));
        }
        let mut stable = self.stable.clone();
        for beast in &mut stable.beasts {
            beast.bags = ContainerId(lift.container(beast.bags));
        }
        let mut lying = Vec::new();
        let mut chests = Vec::new();
        let level = &self.levels[camp];
        for y in 0..level.height {
            for x in 0..level.width {
                let Some(cell) = level.cell(x, y) else {
                    continue;
                };
                for item in &cell.items {
                    lying.push(((x, y), lift.item(*item)));
                }
                for s in &cell.structures {
                    let st = self.structure(*s);
                    if st.kind == StructureKind::Chest && !st.gone {
                        if let Some(c) = st.container {
                            chests.push(((x, y), lift.container(c)));
                        }
                    }
                }
            }
        }
        let mut hands = Vec::new();
        for (h, hand) in self.hire.hands.iter().enumerate() {
            let Some(id) = hand.actor else {
                continue;
            };
            let actor = self.actor(id);
            if !actor.alive || actor.pos.level != camp || !matches!(hand.lot, Lot::Out | Lot::Home)
            {
                continue;
            }
            hands.push((h, actor.clone(), hand.pack.map(|c| lift.container(c))));
        }
        let (parcel, items, containers) = lift.finish();

        // Keep both numbers until the next field assigns its own. The grave
        // belongs to the field of origin, even across several journeys.
        let mut claims = Vec::new();
        self.origins.retain(|o| {
            let Some(&n) = items.get(&o.item.0) else {
                return true;
            };
            if o.wanted == Some(true) {
                claims.push((
                    o.item,
                    crate::haunt::Origin {
                        item: ItemId(n),
                        ..*o
                    },
                ));
            }
            false
        });

        // What was lifted is no longer here.
        for old in items.keys() {
            self.destroy_item(ItemId(*old));
        }
        for old in containers.keys() {
            self.containers[*old as usize].clear();
        }
        let mut hire = self.hire.clone();
        for (h, _, _) in &hands {
            if let Some(id) = self.hire.hands[*h].actor {
                self.actors[id.0 as usize].alive = false;
            }
        }
        // Places and people of this field mean nothing in the next.
        for hand in hire.hands.iter_mut() {
            hand.post = None;
            hand.job = None;
        }
        hire.came_by.clear();
        hire.was_at = None;
        hire.refused.clear();
        hire.sharing.clear();
        self.hire = Hire::default();
        self.stable = Default::default();
        self.goods = Default::default();

        let mut camp_state = self.camp.clone();
        // What was said of this field's mounds stays with it.
        camp_state.rumours.clear();
        self.kept.0.clear();
        let mut lore = self.lore.clone();
        lore.stones.clear();
        lore.judged.clear();
        let mut sorcery = self.sorcery.clone();
        sorcery.wards.clear();
        sorcery.tried.clear();
        // What was bound in this field stays in it.
        sorcery.bound_dead = None;
        let today = (self.turn() / (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS)) as u32;
        let wild = self.in_the_wild().is_some();
        if let Some(region) = self.region.as_mut().filter(|_| !wild) {
            let here = region.here;
            region.slots[here].left_day = today;
        }
        let region = self.region.clone().expect("a region");
        Traveller {
            player: self.player().clone(),
            recovery: std::mem::take(&mut self.recovery),
            equipment,
            parcel,
            lying,
            chests,
            hands,
            hire,
            street: std::mem::take(&mut self.dealings.street),
            shares: std::mem::take(&mut self.loot_shares),
            tallies: std::mem::take(&mut self.silver.partners),
            camp: camp_state,
            settlement: self.settlement,
            time: self.time,
            play_rng: self.play_rng.clone(),
            region,
            repute: self.repute,
            cult_standing: self.cult_standing,
            background: self.background,
            lore,
            sorcery,
            ritual_bag: self.rituals.bag.clone(),
            magic,
            // Bones called up stay in the field they were called in.
            later: crate::later::Later {
                called: None,
                ..self.later.clone()
            },
            forgiving: self.forgiving,
            hints: self.hints.clone(),
            guests: self.guests.clone(),
            meetings: std::mem::take(&mut self.meetings),
            voices: self.voices.clone(),
            claims,
            haunt: self.haunt.clone(),
            salted_until: self.brew.salted_until,
            story: self.story.clone(),
            pages: self.pages.clone(),
            past_dead: self.past_dead.clone(),
            tipsy_until: self.brew.tipsy_until,
            leads: std::mem::take(&mut self.quests.camp),
            elven: std::mem::take(&mut self.elven.camp),
            blade: std::mem::take(&mut self.blade.camp),
            below: std::mem::take(&mut self.below.camp),
            gate: std::mem::take(&mut self.gate.camp),
            drank_day: self.brew.drank_day,
            country: std::mem::take(&mut self.country),
            roam: std::mem::take(&mut self.wild.roam),
            rambles: std::mem::take(&mut self.wayside.rambles),
            landmarks: std::mem::take(&mut self.landmarks.lore),
            delves: std::mem::take(&mut self.delves.lore),
            village: std::mem::take(&mut self.village),
            moves_seen: std::mem::take(&mut self.melee.seen),
            jobs: std::mem::take(&mut self.jobs),
            odrun: std::mem::take(&mut self.odrun),
            living: std::mem::take(&mut self.bush.living),
            training: std::mem::take(&mut self.training),
            kennel: std::mem::take(&mut self.kennel),
            stable,
            pales: self.pales.clone(),
            looks: self.looks.clone(),
            potions: self.potions.clone(),
            slot: self.here_slot(),
        }
    }

    /// Sets a traveller down in this world's camp. The field has gone
    /// on without them since it was left.
    pub(crate) fn set_down(&mut self, t: Traveller, to: usize) -> Vec<Event> {
        let camp = self.camp.level.expect("a camp");
        let first = !t.region.slots[to].visited;
        let away = (t.time
            / crate::schedule::TURN
            / (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS)) as u32;
        let left = t.region.slots[to].left_day;

        // The clock is the traveller's, and nothing of the field acts
        // for the time it stood still.
        self.time = self.time.max(t.time);
        let now = self.time;
        for actor in self.actors.iter_mut() {
            actor.next_time = actor.next_time.max(now);
        }
        self.coarse_turn = self.turn();
        self.play_rng = t.play_rng;

        // The things, under this world's numbers.
        let item_base = self.items.len() as u32;
        let box_base = self.containers.len() as u32;
        for mut item in t.parcel.items {
            item.container = item.container.map(|c| ContainerId(c.0 + box_base));
            if let ItemLocation::Container(c) = item.location {
                item.location = ItemLocation::Container(ContainerId(c.0 + box_base));
            }
            self.items.push(item);
        }
        for mut c in t.parcel.containers {
            c.renumber(&|i| Some(ItemId(i.0 + item_base)));
            self.containers.push(c);
        }

        // The looter, where the last one stood.
        let mut player = t.player;
        player.pos = GridPos::new(camp, player.pos.x, player.pos.y);
        player.next_time = now;
        for (slot, item) in t.equipment.iter().enumerate() {
            player.equipment[slot] = item.map(|n| ItemId(n + item_base));
        }
        self.actors[0] = player;
        self.recovery = t.recovery;

        for ((x, y), n) in t.lying {
            let id = ItemId(n + item_base);
            let pos = GridPos::new(camp, x, y);
            self.items[id.0 as usize].location = ItemLocation::Ground(pos);
            if let Some(cell) = self.levels[camp].cell_mut(x, y) {
                cell.items.push(id);
            }
        }
        for ((x, y), n) in t.chests {
            let chest = self.levels[camp].cell(x, y).and_then(|c| {
                c.structures
                    .iter()
                    .copied()
                    .find(|s| self.structure(*s).kind == StructureKind::Chest)
            });
            if let Some(chest) = chest {
                self.structures[chest.0 as usize].container = Some(ContainerId(n + box_base));
            }
        }

        // Those who stayed behind in the other field are not here, and the
        // number each had there is somebody else's here.
        let mut hire = t.hire;
        for hand in hire.hands.iter_mut() {
            hand.actor = None;
        }
        for (h, mut actor, pack) in t.hands {
            actor.pos = GridPos::new(camp, actor.pos.x, actor.pos.y);
            actor.next_time = now;
            let id = ActorId(self.actors.len() as u32);
            self.actors.push(actor);
            hire.hands[h].actor = Some(id);
            hire.hands[h].pack = pack.map(|n| ContainerId(n + box_base));
        }
        self.hire = hire;
        self.dealings.street = t.street;
        self.loot_shares = t.shares;
        self.silver.partners = t.tallies;

        // What the camp knows, on this world's ground.
        let rumours = std::mem::take(&mut self.camp.rumours);
        self.settlement = t.settlement;
        self.camp = CampState {
            level: self.camp.level,
            gate: self.camp.gate,
            trailhead: self.camp.trailhead,
            rumours,
            ..t.camp
        };
        self.pales = t.pales;
        self.looks = t.looks;
        self.potions = t.potions;
        self.palisade_turn();
        self.seat_old_hands();
        let stones = std::mem::take(&mut self.lore.stones);
        self.lore = t.lore;
        self.lore.stones = stones;
        let wards = std::mem::take(&mut self.sorcery.wards);
        // A pledge identifies an actor in this field. Time away counts
        // towards the pledge, just as it does for a waiting circle.
        let pledge = self
            .sorcery
            .bound_dead
            .filter(|(id, until)| *until > self.turn() && self.actor(*id).alive);
        self.sorcery = t.sorcery;
        self.sorcery.bound_dead = pledge;
        self.rituals.bag = t.ritual_bag;
        let previous_necro = std::mem::take(&mut self.magic.necro);
        self.arrive_magic(t.magic);
        if let Some(c) = &mut self.magic.necro.travelling_pack {
            c.0 += box_base;
        }
        self.sorcery.wards = wards;
        self.later = t.later;
        self.forgiving = t.forgiving;
        self.hints = t.hints;
        self.guests = t.guests;
        self.meetings = t.meetings;
        self.refresh_mood();
        self.voices = t.voices;
        self.brew.salted_until = t.salted_until;
        self.haunt = t.haunt;
        let piece = self.haunt.as_mut().and_then(|h| h.piece.take());
        for (old, mut origin) in t.claims {
            origin.item.0 += item_base;
            self.voices.move_claim(
                (t.slot, old),
                (
                    self.wild
                        .ground
                        .map_or(to as u16, |h| crate::wild::SHELF as u16 + h),
                    origin.item,
                ),
            );
            if let Some(h) = self
                .haunt
                .as_mut()
                .filter(|_| piece.is_some_and(|p| p.0 == old))
            {
                h.piece = Some((origin.item, origin.tomb));
            }
            self.origins.push(origin);
        }
        if let Some(h) = &mut self.haunt {
            h.zone = None;
            h.pos = self.actors[0].pos;
            h.at_camp = true;
        }
        self.story = t.story;
        self.pages = t.pages;
        self.pitch_keepers_tent();
        self.repute = t.repute;
        self.cult_standing = t.cult_standing;
        self.background = t.background;
        self.past_dead = t.past_dead;
        self.brew.tipsy_until = t.tipsy_until;
        self.brew.drank_day = t.drank_day;
        self.country = t.country;
        self.wild.roam = t.roam;
        self.wayside.rambles = t.rambles;
        self.landmarks.lore = t.landmarks;
        self.delves.lore = t.delves;
        self.village = t.village;
        self.melee.seen = t.moves_seen;
        self.jobs = t.jobs;
        self.odrun = t.odrun;
        self.bush.living = t.living;
        self.refresh_cold();
        self.training = t.training;
        // Until save 88 the dog was left on the ground it was got on, where
        // it is found again.
        if t.kennel.had {
            self.kennel = t.kennel;
        }
        self.stable = t.stable;
        for beast in &mut self.stable.beasts {
            beast.bags.0 += box_base;
        }
        self.quests.camp = t.leads;
        self.elven.camp = t.elven;
        self.blade.camp = t.blade;
        self.below.camp = t.below;
        self.gate.camp = t.gate;
        self.kept.0.clear();
        self.task = None;
        self.pending = None;
        self.over = None;
        self.fight_on = false;

        let mut region = t.region;
        region.here = to;
        region.slots[to].visited = true;
        region.slots[to].known = true;
        self.region = Some(region);
        self.clear_first_cairn_signs();
        self.relabel_vessels();
        self.lay_camp_ground();
        // The open country has nobody in it to go on without them.
        if self.in_the_wild().is_some() {
            self.necro_arrive(previous_necro);
            self.refresh_sight();
            return Vec::new();
        }

        // The field went on while nobody was in it: the spread first, by
        // the days alone, then the restocks.
        let mut told = Vec::new();
        let woke = self.advance_spread();
        if let Some(line) = self.spread_heard_away(&woke) {
            told.push(Event::Message(line));
        }
        if !first {
            let d = rules();
            let passes = (away.saturating_sub(left) / d.restock_days).min(d.restock_most);
            for _ in 0..passes {
                self.restock(&mut Vec::new());
            }
        }
        self.after_arrives();
        self.necro_arrive(previous_necro);
        self.refresh_sight();
        told
    }
}

/// Takes the looter from the camp to another field: the one in hand is
/// put on the shelf as it stands, the other is taken down or made, and
/// the trail is walked. On an error nothing has changed.
pub fn move_field(
    world: &mut World,
    to: usize,
    shelf: &mut dyn Shelf,
    watch: &mut dyn FnMut(&'static str),
) -> Result<Vec<Event>, String> {
    if let Some(why) = world.cannot_leave(to) {
        return Err(why);
    }
    let here = world.region.as_ref().expect("a region").here;
    let slot = world.region.as_ref().expect("a region").slots[to].clone();
    // The next field first: if it cannot be had, nobody has left.
    let params = world.region.as_ref().expect("a region").params(to);
    let (mut next, fresh) = match shelf.take(to)? {
        Some(kept) => (kept, false),
        None => (
            crate::field::generate_watched(slot.seed, &params, watch),
            true,
        ),
    };
    let mut left = world.clone();
    let traveller = left.depart();
    shelf.put(here, &left)?;
    let told = next.set_down(traveller, to);
    if fresh {
        let laid = next.tombs_laid();
        let handed = !next.hands.is_empty();
        if let Some(region) = next.region.as_mut() {
            region.note_tombs(to, laid);
            region.slots[to].made_hand = Some(handed);
        }
    }
    *world = next;
    let mut events = vec![Event::Message(format!(
        "You take the way to {}.",
        slot.name
    ))];
    events.extend(told);
    let before = world.player().pos;
    match (world.abroad(), world.camp.trailhead) {
        (Some(_), Some(trailhead)) => {
            let walked = world.country.walked;
            world.leave_country();
            world.player_mut().pos = trailhead;
            world.arrive_in_field(walked, &mut events);
        }
        _ => {
            world.travel(&mut events);
        }
    }
    world.tutorial_settle(before, crate::Action::TakeWay(to as u8), &mut events);
    if world.whisperer().is_some() {
        world.haunt_settle(&mut events);
    }
    Ok(events)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::entity::ItemKind;
    use crate::world::{Interaction, InteractionTarget};

    fn start(seed: u64) -> World {
        let b = Background::Thief;
        let mut w = World::new_region_game(seed, "Ansa", b.character(), Some(b), &mut |_| {});
        w.no_wandering = true;
        w
    }

    fn messages(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn to_camp(w: &mut World) {
        if !w.at_camp() {
            let mut events = Vec::new();
            w.travel(&mut events);
        }
        assert!(w.at_camp());
    }

    #[test]
    fn the_region_has_twelve_fields_in_three_rings_and_starts_in_a_cairn_scatter() {
        let d = rules();
        assert_eq!(d.fields(), 12);
        let region = Region::new(7);
        assert_eq!(region.slots.len(), 12);
        let ring = |r: u8, p: &str| {
            region
                .slots
                .iter()
                .filter(|s| s.ring == r && s.profile == p)
                .count()
        };
        assert_eq!((ring(0, "cairn_scatter"), ring(0, "barrow_field")), (2, 2));
        assert_eq!(
            (
                ring(1, "cairn_scatter"),
                ring(1, "barrow_field"),
                ring(1, "maze_field")
            ),
            (2, 2, 1)
        );
        assert_eq!(
            (
                ring(2, "barrow_field"),
                ring(2, "maze_field"),
                ring(2, "deep_field")
            ),
            (1, 1, 1)
        );
        assert_eq!(region.slots[0].profile, "cairn_scatter");
        assert!(region.slots[0].known && region.slots[0].visited);
        assert!(region.slots[1..].iter().all(|s| !s.known && !s.visited));
        // Every field has a name of its own and a seed of its own.
        let mut names: Vec<&str> = region.slots.iter().map(|s| s.name.as_str()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 12);
        let mut seeds: Vec<u64> = region.slots.iter().map(|s| s.seed).collect();
        seeds.sort();
        seeds.dedup();
        assert_eq!(seeds.len(), 12);
        // The same seed, the same region; another seed, other names.
        assert_eq!(Region::new(7), region);
        assert_eq!(Region::new(8).slots[0].name, region.slots[0].name);
        assert_ne!(
            Region::new(8)
                .slots
                .iter()
                .map(|s| &s.name)
                .collect::<Vec<_>>(),
            region.slots.iter().map(|s| &s.name).collect::<Vec<_>>()
        );
        assert!(RegionRules::parse("(rings: [], restock_days: 1, restock_most: 1)").is_err());
    }

    #[test]
    fn a_new_looter_stands_in_the_nearest_field_and_knows_no_other() {
        let w = start(7);
        let region = w.region().expect("a region");
        assert_eq!(region.here, 0);
        assert_eq!(w.levels.len(), 4, "surface, two crypt floors and the camp");
        assert!(w.is_lower_cairn_level(2));
        assert_eq!(w.camp().level, Some(3));
        assert!(w.districts().is_empty());
        assert!(!crate::validate::ways_down(&w).is_empty());
        let rows = w.field_rows();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].here);
        assert_eq!(w.trail_turns(), 720);
        assert!(w.cannot_leave(1).is_some());
    }

    #[test]
    fn returning_to_the_first_field_clears_its_old_signs_but_keeps_both_camp_gates() {
        let mut w = start(7);
        let trail = w.camp.trailhead.unwrap();
        let has_post = |w: &World, level| {
            w.structures()
                .any(|(_, s)| !s.gone && s.pos.level == level && s.kind == StructureKind::Signpost)
        };
        assert_eq!(w.player().pos, trail);
        assert!(!w.by_signpost());
        assert!(has_post(&w, w.camp.level.unwrap()));
        w.perform(Action::TakeWay(0));
        assert!(w.at_camp());
        w.learn_field(1);
        let mut shelf = MemoryShelf::default();
        move_field(&mut w, 1, &mut shelf, &mut |_| {}).unwrap();
        assert!(!w.is_lower_cairn_level(2));
        assert!(w.by_signpost());
        assert!(has_post(&w, w.camp.level.unwrap()));
        // A first field left on the shelf by an older build.
        let first = shelf.0.get_mut(&0).unwrap();
        assert!(first.is_lower_cairn_level(2));
        let stairs = crate::validate::ways_down(first);
        first.lay_old_signs();
        assert!(has_post(first, trail.level));
        to_camp(&mut w);
        move_field(&mut w, 0, &mut shelf, &mut |_| {}).unwrap();
        assert!(w.is_lower_cairn_level(2));
        assert_eq!(crate::validate::ways_down(&w), stairs);
        assert_eq!(w.player().pos, trail);
        assert!(has_post(&w, w.camp.level.unwrap()));
        assert!(!has_post(&w, trail.level));
        assert!(!w.by_signpost());
        assert!(!w
            .structures()
            .any(|(_, s)| !s.gone && matches!(s.kind, StructureKind::DiggersTip(_))));
    }

    #[test]
    fn the_old_diggers_sell_the_way_to_the_next_field() {
        let mut w = start(7);
        to_camp(&mut w);
        let (n, price) = w.field_word().expect("a field to hear of");
        assert_eq!((n, price), (1, 200));
        let mut events = Vec::new();
        assert!(!w.buy_field_word(&mut events), "nothing in the purse");
        w.earn(price, &mut Vec::new());
        assert!(w.buy_field_word(&mut events));
        let said = messages(&events);
        assert!(said.contains(&w.region().unwrap().slots[1].name), "{said}");
        assert_eq!(w.funds(), 0);
        assert_eq!(w.field_rows().len(), 2);
        assert_eq!(w.field_word().map(|(n, _)| n), Some(2));
        assert!(w.cannot_leave(1).is_none());
    }

    #[test]
    fn after_the_end_the_old_diggers_sell_fields_beyond_the_far_ring() {
        let mut w = start(7);
        to_camp(&mut w);
        while w.learn_next_field().is_some() {}
        assert_eq!(
            w.field_word(),
            None,
            "twelve fields and no more before the end"
        );
        w.qa_after("quiet_moor").unwrap();
        let (n, price) = w.field_word().expect("ground past the far ring");
        assert_eq!((n, price), (12, 4000));
        assert!(w.field_word_note().unwrap().contains("far ring"));
        w.earn(price * 2, &mut Vec::new());
        let mut events = Vec::new();
        assert!(w.buy_field_word(&mut events));
        let said = messages(&events);
        assert!(said.contains("past the far ring"), "{said}");
        let region = w.region().unwrap().clone();
        assert_eq!(region.slots.len(), 13);
        let slot = &region.slots[12];
        assert!(slot.known && !slot.visited && !slot.dark);
        assert!(said.contains(&slot.name), "{said}");
        assert_eq!(slot.params().ring, "beyond");
        assert_eq!(region.hand_kind(12), None, "no hand of the lich out there");
        assert_eq!(w.field_word().map(|(n, _)| n), Some(13));
        assert_eq!(w.field_rows().len(), 13);

        // It is made like any other field, and its crypts lie deeper.
        let mut shelf = MemoryShelf::default();
        move_field(&mut w, 12, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(w.region().unwrap().here, 12);
        let least = w
            .structures()
            .filter(|(_, s)| s.pos.level == crate::field::CRYPTS)
            .filter_map(|(_, s)| s.burial.map(|b| b.tier))
            .min()
            .expect("burials under its mounds");
        assert!(least >= 2, "{least}");
    }

    #[test]
    fn the_fields_beyond_come_from_the_seed_and_lie_deeper_after_the_serpent() {
        let mut a = Region::new(9);
        let mut b = Region::new(9);
        for _ in 0..5 {
            let (x, y) = (a.add_beyond(false).unwrap(), b.add_beyond(false).unwrap());
            assert_eq!(a.slots[x], b.slots[y]);
            assert!(a.slots[x].profile != "deep_field");
        }
        let names: std::collections::HashSet<&str> =
            a.slots.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names.len(), a.slots.len(), "every field its own name");
        let dark = a.add_beyond(true).unwrap();
        assert_eq!(a.slots[dark].params().ring, "beyond_dark");
        let c = crate::stamp::content();
        let (light, deep) = (c.ring("beyond").unwrap(), c.ring("beyond_dark").unwrap());
        assert!(deep.tiers.0 > light.tiers.0 && deep.crypt_tier_bonus > light.crypt_tier_bonus);
        // The serpent's ending makes the next one dark.
        let mut w = start(7);
        while w.learn_next_field().is_some() {}
        w.qa_after("new_serpent").unwrap();
        w.earn(10_000, &mut Vec::new());
        assert!(w.buy_field_word(&mut Vec::new()));
        assert!(w.region().unwrap().slots[12].dark);
    }

    #[test]
    fn the_way_is_bought_as_a_deal_and_the_trail_is_taken_at_the_signpost() {
        use crate::camp::{Deal, Trader};
        let mut w = start(7);
        to_camp(&mut w);
        let stand = |w: &mut World, kind: StructureKind| {
            let at = w
                .structures()
                .find(|(_, s)| s.kind == kind && s.pos.level == w.player().pos.level)
                .map(|(_, s)| s.pos)
                .expect("it stands in camp");
            let free = [(0, 1), (-1, 0), (1, 0), (0, -1)]
                .into_iter()
                .map(|(dx, dy)| at.offset(dx, dy))
                .find(|p| w.is_passable(*p))
                .expect("somewhere to stand");
            w.player_mut().pos = free;
            w.refresh_sight();
        };
        stand(&mut w, StructureKind::CampFolk(Trader::Diggers));
        w.earn(500, &mut Vec::new());
        let offer = w
            .offers(Trader::Diggers)
            .into_iter()
            .find(|o| o.deal == Deal::FieldWord)
            .expect("the diggers know of another field");
        assert_eq!(offer.price, Some(200));
        assert!(offer.live);
        let events = w.perform(Action::Deal(Deal::FieldWord));
        assert!(events.contains(&Event::Paid));
        assert_eq!(w.funds(), 300);
        assert_eq!(w.field_rows().len(), 2);

        // Away from the post nobody sets out; at it, the field in hand
        // is a walk and another is the game's to fetch.
        let said = messages(&w.perform(Action::TakeWay(0)));
        assert!(said.contains("begins at the signpost"), "{said}");
        assert!(w.at_camp());
        stand(&mut w, StructureKind::Signpost);
        assert!(w.by_signpost());
        let turn = w.turn();
        w.perform(Action::TakeWay(1));
        assert!(w.at_camp(), "another field is not in this world");
        assert_eq!(w.turn(), turn);
        w.perform(Action::TakeWay(0));
        assert!(!w.at_camp());
        assert_eq!(w.turn() - turn, w.trail_turns());

        // A testament that is a map shows the next field in its margin.
        let mut events = Vec::new();
        w.testament_result(crate::testament::Fate::Map, &mut events);
        let said = messages(&events);
        let name = w.region().unwrap().slots[2].name.clone();
        assert!(said.contains(&name), "{said}");
        assert!(w.region().unwrap().slots[2].known);
    }

    #[test]
    fn a_pledged_ghost_travels_with_the_looter_in_both_directions() {
        use crate::voices::Choice;
        let mut w = start(7);
        to_camp(&mut w);
        w.learn_field(2);
        w.travel(&mut vec![]);
        let tomb = w.player().pos;
        let bag = w.player_bag().unwrap();
        let ring = w
            .spawn_item(ItemKind::Ring, ItemLocation::Container(bag))
            .unwrap();
        w.origins.push(crate::haunt::Origin {
            item: ring,
            tomb,
            wanted: Some(true),
        });
        w.haunt_settle(&mut vec![]);
        let Some(crate::dialogue::Topic::Ghost(id, _)) = w.ghost_topic() else {
            panic!("no follower")
        };
        for choice in [Choice::Name, Choice::Listen, Choice::Promise] {
            assert!(!w.perform(Action::AnswerGhost(id, choice)).is_empty());
        }
        let name = w.whisperer().unwrap().name.clone();
        let mut shelf = MemoryShelf::default();
        for dest in [2, 0] {
            to_camp(&mut w);
            move_field(&mut w, dest, &mut shelf, &mut |_| {}).unwrap();
            assert_eq!(w.whisperer().unwrap().name, name);
            let (item, grave) = w.whisperer().unwrap().piece.unwrap();
            assert_eq!(grave, tomb);
            assert_eq!(w.item(item).kind, ItemKind::Ring);
            assert!(w.carried_items().contains(&item));
            assert_eq!(w.voices.in_home_field(w.here_slot(), item), dest == 0);
            let d = w.dialogue(&w.ghost_topic().unwrap()).unwrap();
            assert!(d.replies.iter().any(|r| matches!(
                r.next,
                crate::dialogue::Next::Page(crate::dialogue::Topic::Ghost(
                    _,
                    crate::voices::Page::Task
                ))
            )));
        }
        let (item, _) = w.whisperer().unwrap().piece.unwrap();
        w.detach(item);
        w.reattach(item, ItemLocation::Ground(tomb), None);
        w.haunt_settle(&mut vec![]);
        assert!(w.whisperer().is_none());
        assert!(!w.origins.iter().any(|o| o.item == item));
    }

    #[test]
    fn the_looter_walks_to_another_field_with_all_they_have_and_back() {
        use crate::wound::{Location, Severity};
        let mut w = start(7);
        to_camp(&mut w);
        w.meetings.met.insert("smith".into());
        w.enjoy_fine_meal();
        w.add_wound(Location::Body, Severity::Light, &mut Vec::new());
        let first = w.recovery[0].unwrap();
        w.learn_field(2);
        w.settlement.palisade = Some(0);
        // A sword in hand, a ring in the bag, a torc on the camp's
        // ground and a brooch in the camp's chest.
        let bag = w.player_bag().expect("a bag");
        let ring = w
            .spawn_item(ItemKind::Ring, ItemLocation::Container(bag))
            .unwrap();
        let here = w.player().pos;
        w.spawn_item(ItemKind::Torc, ItemLocation::Ground(here))
            .unwrap();
        let chest = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Chest && s.pos.level == here.level)
            .map(|(id, _)| id)
            .expect("the camp has a chest");
        let store = w.structure(chest).container.unwrap();
        w.spawn_item(ItemKind::Brooch, ItemLocation::Container(store))
            .unwrap();
        let (carried, weight) = (w.carried_items().len(), w.carried_weight());
        let name = w.player().name.clone();
        let skills = w.player().character.clone();
        w.camp.banked = 55;
        let turn = w.turn();
        let first_mounds = w.mounds().len();
        let _ = ring;

        let mut shelf = MemoryShelf::default();
        let events = move_field(&mut w, 2, &mut shelf, &mut |_| {}).unwrap();
        let said = messages(&events);
        assert!(said.contains("You take the way to"), "{said}");
        let region = w.region().unwrap();
        assert_eq!(region.here, 2);
        assert!(region.slots[2].visited);
        assert_eq!(region.slots[2].profile, "barrow_field");
        assert!(!w.at_camp(), "the trail was walked");
        assert_eq!(w.turn() - turn, w.trail_turns_of(2));
        assert_ne!(w.mounds().len(), first_mounds, "another field");
        assert_eq!(w.player().name, name);
        assert_eq!(w.player().character, skills);
        assert_eq!(w.carried_items().len(), carried);
        assert_eq!(w.carried_weight(), weight);
        assert_eq!(w.carried_count(ItemKind::Ring), 1);
        assert_eq!(w.camp.banked, 55);
        assert!(w.meetings.met.contains("smith"));
        assert_eq!(w.recovery, [Some(first)]);
        assert_eq!(w.mood(), 2);
        assert_eq!(w.player().character.mood_check(), 1);
        w.meetings.met.insert("keeper".into());
        // The camp is the same camp.
        to_camp(&mut w);
        let camp = w.player().pos.level;
        assert!(w.items.iter().any(|i| i.kind == ItemKind::Torc
            && matches!(i.location, ItemLocation::Ground(p) if p.level == camp && (p.x, p.y) == (here.x, here.y))));
        let chest = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Chest && s.pos.level == camp)
            .map(|(id, _)| id)
            .unwrap();
        let store = w.structure(chest).container.unwrap();
        let held: Vec<ItemKind> = w
            .container(store)
            .items()
            .iter()
            .map(|(i, _, _)| w.item(*i).kind)
            .collect();
        assert_eq!(held, vec![ItemKind::Brooch]);
        assert_eq!(w.settlement.palisade, Some(0));
        w.settlement.town = Some(0);
        // The pack still works: the ring comes out and goes on the
        // ground.
        let ring = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Ring)
            .unwrap();
        w.perform(Action::MoveItem(ring, crate::action::ItemDest::Ground));
        assert_eq!(w.carried_count(ItemKind::Ring), 0);
        // The first field is on the shelf without the looter's things.
        let kept = shelf.0.get(&0).expect("the first field is kept");
        assert!(kept.recovery.is_empty());
        assert_eq!(kept.mounds().len(), first_mounds);
        let old_chest = kept
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Chest && Some(s.pos.level) == kept.camp.level)
            .map(|(_, s)| s.container.unwrap())
            .unwrap();
        assert!(kept.container(old_chest).is_empty());
        assert!(!kept.items.iter().any(|i| i.kind == ItemKind::Torc
            && matches!(i.location, ItemLocation::Ground(p) if Some(p.level) == kept.camp.level)));

        // And back: the first field is as it was left.
        w.add_wound(Location::Head, Severity::Light, &mut Vec::new());
        let second = w.recovery[1].unwrap();
        assert!(first < second);
        let events = move_field(&mut w, 0, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(w.recovery, [Some(first), Some(second)]);
        assert!(messages(&events).contains("You take the way to"));
        assert_eq!(w.region().unwrap().here, 0);
        assert_eq!(w.mounds().len(), first_mounds);
        assert_eq!(w.player().name, name);
        assert_eq!(w.carried_items().len(), carried - 1);
        assert_eq!(w.settlement.town, Some(0));
        assert!(w.meetings.met.contains("smith") && w.meetings.met.contains("keeper"));
        assert_eq!(w.mood(), 2);
        assert_eq!(w.player().character.mood_check(), 1);
        assert!(w.player().equipment[EquipSlot::Bag.index()].is_some());
    }

    #[test]
    fn what_is_done_in_a_field_is_kept_while_the_looter_is_away() {
        let mut w = start(11);
        // A mark that only this field has: a chalk line by the trail.
        let at = w.player().pos;
        let marker = w.spawn_structure(StructureKind::Rubble, at.offset(1, 0));
        to_camp(&mut w);
        let door = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::SecretDoor)
            .unwrap()
            .0;
        w.cairns.glanced.push(door);
        let unrest = w.cairns.zones.entry(1).or_default();
        unrest.level = 29;
        unrest.turns = 7;
        let local = w.cairns.clone();
        w.learn_field(1);
        let mut shelf = MemoryShelf::default();
        move_field(&mut w, 1, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(w.cairns, crate::disturbance::Cairns::default());
        assert!(!w
            .structures()
            .any(|(_, s)| s.kind == StructureKind::Rubble && s.pos == at.offset(1, 0)));
        to_camp(&mut w);
        move_field(&mut w, 0, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(w.structure(marker).kind, StructureKind::Rubble);
        assert_eq!(w.structure(marker).pos, at.offset(1, 0));
        assert_eq!(w.cairns, local);
        assert_eq!(w.player().pos, at, "the trail comes out where it did");
    }

    #[test]
    fn a_field_left_for_days_is_restocked_and_the_same_absence_gives_the_same_field() {
        let run = || {
            let mut w = start(5);
            to_camp(&mut w);
            w.learn_field(1);
            let mut shelf = MemoryShelf::default();
            move_field(&mut w, 1, &mut shelf, &mut |_| {}).unwrap();
            to_camp(&mut w);
            // Nine days in the other field.
            let mut events = Vec::new();
            w.skip(
                9 * (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS),
                &mut events,
            );
            move_field(&mut w, 0, &mut shelf, &mut |_| {}).unwrap();
            w
        };
        let (a, b) = (run(), run());
        assert_eq!(a.restocks, b.restocks);
        assert!(a.restocks >= 4, "four passes for nine days: {}", a.restocks);
        assert!(a == b, "the same absence gives the same field");
    }

    #[test]
    fn a_far_field_is_a_long_walk_and_nobody_leaves_from_the_field() {
        let mut w = start(7);
        assert!(w.cannot_leave(0).is_some());
        w.learn_field(9);
        assert_eq!(
            w.cannot_leave(9).as_deref(),
            Some("The ways to the other fields start at the camp.")
        );
        to_camp(&mut w);
        let mut shelf = MemoryShelf::default();
        let turn = w.turn();
        move_field(&mut w, 9, &mut shelf, &mut |_| {}).unwrap();
        let far = w.trail_turns_of(9);
        assert!(far > 2000);
        assert_eq!(w.turn() - turn, far);
        assert_eq!(w.trail_turns(), far);
        assert_eq!(w.region().unwrap().slots[9].ring, 2);
        // The signpost of this camp takes the same trail home.
        let turn = w.turn();
        to_camp(&mut w);
        assert_eq!(w.turn() - turn, far);
        let sign = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Signpost)
            .map(|(id, _)| id)
            .unwrap();
        let _ = (
            sign,
            Interaction::Travel,
            InteractionTarget::Structure(sign),
        );
    }
}
