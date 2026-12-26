//! The draughts left in the barrows, in vials and potion flasks, and the
//! things of use that are carried beside them.
//!
//! Nobody has written on the glass what is in it. Each potion has a look
//! of its own for the whole of a game, dealt out by the seed: whoever has
//! learned what the cloudy amber liquid does knows it again in the next
//! mound. It is learned by drinking it, by a good nose, from the witch, or
//! by what it does where it breaks. The next looter starts knowing nothing.
//!
//! What a vessel holds is packed into [`Item::fuel`], which nothing burns
//! in it (see [`Contents`]). Whether its owner knows what it is stands in
//! `Item::identified`. Both follow [`Potions`], which goes with the looter.

use crate::action::{cost, Action};
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::brew::{Patch, Venom};
use crate::check::{self, Difficulty, Modifier};
use crate::combat::{Edge, Family};
use crate::entity::{Item, ItemId, ItemKind, OpenState, StructureId, StructureKind, Stuck};
use crate::loot::Find;
use crate::menu::MenuLine;
use crate::noise::{loud, Sound};
use crate::rules::{Attribute, Skill};
use crate::schedule::TURN;
use crate::trap::TrapKind;
use crate::world::{Event, World};
use crate::wound::{Location, Severity};
use crate::{GridPos, ItemLocation};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// What a draught is. New ones go at the end: vessels hold the number.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Potion {
    Mending,
    Vigour,
    OxStrength,
    Quickness,
    StoneSkin,
    OwlSight,
    StillHeart,
    Courage,
    BatEars,
    Thistledown,
    FireWard,
    ClearBreath,
    Purging,
    Finding,
    HallowedWater,
    Venom,
    Slumber,
    Blindness,
    Terror,
    Palsy,
    BottledFire,
    Vitriol,
    CaptiveShade,
    Dregs,
}

impl Potion {
    pub const ALL: [Potion; 24] = [
        Self::Mending,
        Self::Vigour,
        Self::OxStrength,
        Self::Quickness,
        Self::StoneSkin,
        Self::OwlSight,
        Self::StillHeart,
        Self::Courage,
        Self::BatEars,
        Self::Thistledown,
        Self::FireWard,
        Self::ClearBreath,
        Self::Purging,
        Self::Finding,
        Self::HallowedWater,
        Self::Venom,
        Self::Slumber,
        Self::Blindness,
        Self::Terror,
        Self::Palsy,
        Self::BottledFire,
        Self::Vitriol,
        Self::CaptiveShade,
        Self::Dregs,
    ];

    pub fn row(self) -> &'static PotionRow {
        &RULES.potions[self as usize]
    }

    pub fn words(self) -> &'static PotionWords {
        &TEXT.potions[&self]
    }

    pub fn name(self) -> &'static str {
        &self.words().name
    }

    /// What it does, with the numbers in.
    pub fn about(self) -> String {
        self.told(&self.words().about)
    }

    fn told(self, line: &str) -> String {
        let row = self.row();
        line.replace("{turns}", &row.turns.to_string())
            .replace("{amount}", &row.amount.to_string())
    }

    /// What it does drunk and what it does thrown, as the encyclopedia has
    /// it.
    pub fn told_plainly(self) -> (String, String) {
        let (drunk, thrown) = &self.words().wiki;
        let slots = [
            ("{mends}", RULES.mends.to_string()),
            ("{dead}", RULES.holy_hits.0.to_string()),
            ("{ghost}", RULES.holy_hits.1.to_string()),
            ("{acid}", RULES.acid_hits.to_string()),
            ("{blind}", RULES.blind_turns.to_string()),
            ("{palsy}", RULES.palsy_turns.to_string()),
        ];
        let thrown = slots
            .iter()
            .fold(self.told(thrown), |line, (slot, n)| line.replace(slot, n));
        (self.told(drunk), thrown)
    }

    /// The name as the scripted runs know it.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|p| format!("{p:?}").eq_ignore_ascii_case(id))
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PotionRow {
    pub id: Potion,
    pub price: u32,
    pub weight: u32,
    #[serde(default = "one")]
    pub from: u8,
    #[serde(default)]
    pub turns: u64,
    #[serde(default)]
    pub amount: i32,
    #[serde(default)]
    pub foul: bool,
}

fn one() -> u8 {
    1
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Goods {
    pub salts_stamina: i32,
    pub whet_damage: i32,
    pub whet_blows: u32,
    pub whet_uses: u32,
    pub caltrops_bites: u32,
    pub caltrops_hurt: i32,
    pub candle_reach: u32,
    pub candle_every: u32,
    pub clatter_reach: u32,
    pub clatter_loudness: i32,
    pub grease_turns: u64,
    pub dust_reach: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub flask: u8,
    pub taste_turns: u32,
    pub near: i32,
    pub throw_reach: u32,
    pub naming: u32,
    pub sip: i32,
    pub holy_hits: (u32, u32),
    pub acid_hits: u32,
    pub blind_turns: u64,
    pub palsy_turns: u64,
    pub mends: u32,
    pub potions: Vec<PotionRow>,
    pub goods: Goods,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PotionWords {
    pub name: String,
    about: String,
    tongue: String,
    drink: String,
    thrown: String,
    #[serde(default)]
    ends: String,
    /// Drunk and thrown, for the encyclopedia.
    wiki: (String, String),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    potions: BTreeMap<Potion, PotionWords>,
    looks: Vec<(String, (u8, u8, u8))>,
    words: BTreeMap<String, String>,
    goods: BTreeMap<String, String>,
    witch: BTreeMap<String, String>,
    dodge: String,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let rules: Rules =
        ron::from_str(include_str!("../../../data/potions.ron")).expect("data/potions.ron");
    for (row, potion) in rules.potions.iter().zip(Potion::ALL) {
        assert_eq!(row.id, potion, "data/potions.ron keeps the order of Potion");
    }
    assert_eq!(rules.potions.len(), Potion::ALL.len(), "data/potions.ron");
    rules
});

static TEXT: LazyLock<Text> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/potions.ron")).expect("data/text/potions.ron")
});

pub fn rules() -> &'static Rules {
    &RULES
}

/// A line of the text file, by its key, with its slots filled.
fn word(key: &str, slots: &[(&str, &str)]) -> String {
    fill(&TEXT.words, key, slots)
}

fn good(key: &str, slots: &[(&str, &str)]) -> String {
    fill(&TEXT.goods, key, slots)
}

pub(crate) fn witch(key: &str, slots: &[(&str, &str)]) -> String {
    fill(&TEXT.witch, key, slots)
}

fn fill(from: &BTreeMap<String, String>, key: &str, slots: &[(&str, &str)]) -> String {
    let mut line = from
        .get(key)
        .unwrap_or_else(|| panic!("data/text/potions.ron has no {key}"))
        .clone();
    for (slot, with) in slots {
        line = line.replace(&format!("{{{slot}}}"), with);
    }
    line
}

/// What the log says while a place to throw it to is chosen.
pub fn aim_line() -> String {
    word("aim", &[])
}

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

/// How many looks there are to deal out.
pub fn looks() -> usize {
    TEXT.looks.len()
}

/// The colour of a look, for the glass.
pub fn look_colour(look: u8) -> (u8, u8, u8) {
    TEXT.looks[look as usize % TEXT.looks.len()].1
}

// ---- what is in a vessel -------------------------------------------------

/// What a vial or a flask holds. An empty flask has no draughts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contents {
    pub potion: Potion,
    pub draughts: u8,
    /// Its place among the looks.
    pub look: u8,
    /// Whether a nose has told it for good or bad, without a name.
    pub hunch: Option<bool>,
}

const FILLED: u32 = 1 << 31;

impl Contents {
    fn pack(self) -> u32 {
        FILLED
            | u32::from(self.draughts & 7)
            | (self.potion as u32) << 3
            | u32::from(self.look & 63) << 9
            | match self.hunch {
                None => 0,
                Some(true) => 1 << 15,
                Some(false) => 2 << 15,
            }
    }

    fn unpack(from: u32) -> Option<Self> {
        if from & FILLED == 0 || from & 7 == 0 {
            return None;
        }
        Some(Self {
            potion: *Potion::ALL.get((from >> 3 & 63) as usize)?,
            draughts: (from & 7) as u8,
            look: (from >> 9 & 63) as u8,
            hunch: match from >> 15 & 3 {
                1 => Some(true),
                2 => Some(false),
                _ => None,
            },
        })
    }
}

impl ItemKind {
    /// Whether it is glass that holds a draught.
    pub fn is_vessel(self) -> bool {
        matches!(self, Self::Vial | Self::PotionFlask)
    }
}

impl Item {
    /// What is in a vial or a flask. `None` for an empty one, for one that
    /// has not been laid anywhere yet, and for anything else.
    pub fn contents(&self) -> Option<Contents> {
        self.kind
            .is_vessel()
            .then(|| Contents::unpack(self.fuel))
            .flatten()
    }

    /// What it holds, as far as its owner can tell: "mending", or "cloudy
    /// amber liquid".
    fn draught_name(&self, c: Contents) -> &'static str {
        if self.identified {
            c.potion.name()
        } else {
            &TEXT.looks[c.look as usize % TEXT.looks.len()].0
        }
    }

    pub(crate) fn vessel_name(&self) -> Option<String> {
        if !self.kind.is_vessel() || self.fuel == 0 {
            return None;
        }
        let flask = self.kind == ItemKind::PotionFlask;
        let Some(c) = self.contents() else {
            return Some(word("flask_empty", &[]));
        };
        let what = self.draught_name(c);
        let mut name = word(if flask { "flask" } else { "vial" }, &[("what", what)]);
        if flask {
            name += &match c.draughts {
                1 => word("last_draught", &[]),
                n => word("draughts", &[("n", &n.to_string())]),
            };
        }
        if !self.identified {
            name += match c.hunch {
                Some(true) => &TEXT.words["wholesome"],
                Some(false) => &TEXT.words["foul"],
                None => "",
            };
        }
        Some(name)
    }

    /// What is seen when it is held up to the light.
    pub(crate) fn vessel_words(&self) -> Option<Vec<String>> {
        if !self.kind.is_vessel() || self.fuel == 0 {
            return None;
        }
        let Some(c) = self.contents() else {
            return Some(vec![word("empty_flask", &[])]);
        };
        if self.identified {
            return Some(vec![c.potion.about()]);
        }
        let n = match c.draughts {
            1 => word("one", &[]),
            n => word("many", &[("n", &n.to_string())]),
        };
        let what = self.draught_name(c);
        let mut lines = vec![if self.kind == ItemKind::Vial {
            word("unknown_vial", &[("what", what)])
        } else {
            word("unknown_flask", &[("what", what), ("n", &n)])
        }];
        lines.extend(c.hunch.map(hint));
        Some(lines)
    }

    /// Silver for a vessel, by what its owner can tell of it: an unknown
    /// draught is worth what any unknown draught is.
    pub(crate) fn vessel_price(&self) -> Option<u32> {
        if !self.kind.is_vessel() || self.fuel == 0 {
            return None;
        }
        let glass = ItemKind::EmptyVial.def().price
            * if self.kind == ItemKind::PotionFlask {
                4
            } else {
                1
            };
        Some(self.contents().map_or(glass, |c| {
            let each = if self.identified {
                c.potion.row().price
            } else {
                ItemKind::Vial.def().price - ItemKind::EmptyVial.def().price
            };
            glass + each * u32::from(c.draughts)
        }))
    }

    /// Whether this is a bag of caltrops shaken out over the floor.
    pub fn is_scattered(&self) -> bool {
        self.kind == ItemKind::Caltrops
            && self.fuel > 0
            && matches!(self.location, ItemLocation::Ground(_))
    }

    /// Blows left of the edge a whetstone put on it.
    fn edge_left(&self) -> u32 {
        if takes_an_edge(self.kind) {
            self.fuel
        } else {
            0
        }
    }
}

/// So many percent of a number, rounded up.
fn part(of: i32, percent: i32) -> i32 {
    (of * percent + 99) / 100
}

fn hint(good: bool) -> String {
    word(if good { "hint_good" } else { "hint_bad" }, &[])
}

/// Whether a whetstone does anything for it. What is loaded or holds
/// something else in its `fuel` has no edge to give.
fn takes_an_edge(kind: ItemKind) -> bool {
    kind.weapon()
        .is_some_and(|w| w.edge != Edge::Blunt && w.load == 0 && !w.ranged)
        && !kind.is_dungeon_blade()
        && kind.has_quality()
}

// ---- what the looter knows and what is in them ---------------------------

/// Goes with the looter. The next one starts with nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Potions {
    pub known: Vec<Potion>,
    /// Told for good or bad by the nose, without a name.
    hunches: Vec<Potion>,
    /// Tasted without an answer, and on what day.
    tasted: Vec<(Potion, u64)>,
    /// What is at work in the looter, and the turn it wears off.
    running: Vec<(Potion, u64)>,
    /// What the ox has put on the sheet.
    strength: i32,
    /// The serious wound to the legs is in a splint.
    pub(crate) splinted: bool,
    greased_until: u64,
    /// Turns spent beside a watch candle since it last helped.
    candle_clock: u32,
}

/// The look of a potion in the game with this seed. Ranked by a hash, so
/// that each has its own.
fn look_of(seed: u64, potion: Potion) -> u8 {
    let mut order: Vec<(u64, u8)> = (0..looks() as u8)
        .map(|l| (stir(seed ^ stir(u64::from(l) + 1)), l))
        .collect();
    order.sort_unstable();
    order[potion as usize % order.len()].1
}

fn stir(x: u64) -> u64 {
    let x = (x ^ (x >> 30)).wrapping_add(0x9e37_79b9_7f4a_7c15);
    let x = (x ^ (x >> 27)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let x = (x ^ (x >> 31)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 29)
}

/// What is done with a vessel besides drinking from it, which is
/// `Action::UseItem`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PotionAct {
    /// Smell and taste it.
    Taste(ItemId),
    /// Throw it, or a clatter pot, at a tile.
    Throw(ItemId, GridPos),
    /// A draught of a flask into an empty vial.
    Decant(ItemId),
    /// A vial into a flask.
    Fill(ItemId, ItemId),
    /// Venom on the blade in hand.
    Coat(ItemId),
    /// Vitriol into a lock beside the looter.
    Lock(ItemId, StructureId),
}

impl PotionAct {
    /// What it is done with.
    pub fn item(self) -> ItemId {
        match self {
            Self::Taste(i)
            | Self::Throw(i, _)
            | Self::Decant(i)
            | Self::Fill(i, _)
            | Self::Coat(i)
            | Self::Lock(i, _) => i,
        }
    }

    pub fn needs_aim(self) -> bool {
        matches!(self, Self::Throw(..))
    }

    pub fn aimed(self, at: GridPos) -> Self {
        match self {
            Self::Throw(id, _) => Self::Throw(id, at),
            _ => self,
        }
    }
}

impl World {
    // ---- vessels -------------------------------------------------------

    /// Fills a new vial or flask with whatever it held all along. Drawn
    /// beside the stream of the world, which is not moved on.
    pub(crate) fn fill_vessel(&mut self, id: ItemId, tier: u8) {
        if !self.item(id).kind.is_vessel() || self.item(id).fuel != 0 {
            return;
        }
        let mut rng = crate::craft::beside(&self.rng, stir(u64::from(id.0) + 0x7071));
        let rows = || RULES.potions.iter().filter(|r| r.from <= tier.max(1));
        let all: u32 = rows().map(|r| r.weight).sum();
        let mut roll = rng.range(0, all as i32 - 1) as u32;
        let potion = rows()
            .find(|r| {
                let here = roll < r.weight;
                roll = roll.wrapping_sub(if here { 0 } else { r.weight });
                here
            })
            .map_or(Potion::Dregs, |r| r.id);
        let draughts = if self.item(id).kind == ItemKind::PotionFlask {
            rng.range(1, i32::from(RULES.flask)) as u8
        } else {
            1
        };
        self.set_contents(id, potion, draughts);
    }

    /// Puts so many draughts of a potion in a vessel, in place of what was
    /// in it.
    pub fn set_contents(&mut self, id: ItemId, potion: Potion, draughts: u8) {
        let contents = Contents {
            potion,
            draughts,
            look: self.look_here(potion),
            hunch: self
                .potions
                .hunches
                .contains(&potion)
                .then(|| !potion.row().foul),
        };
        let known = draughts == 0 || self.knows_potion(potion);
        let item = &mut self.items[id.0 as usize];
        item.fuel = contents.pack();
        item.identified = known;
    }

    /// Every vessel in the world is looked at anew: the looter has learned
    /// something, or has come from another field with what they know.
    pub(crate) fn relabel_vessels(&mut self) {
        let vessels: Vec<(ItemId, Contents)> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, it)| Some((ItemId(i as u32), it.contents()?)))
            .collect();
        for (id, c) in vessels {
            self.set_contents(id, c.potion, c.draughts);
        }
    }

    /// Draughts of a potion in everything that is carried.
    pub fn carried_draughts(&self, potion: Potion) -> u32 {
        self.carried_items()
            .into_iter()
            .filter_map(|i| self.item(i).contents())
            .filter(|c| c.potion == potion)
            .map(|c| u32::from(c.draughts))
            .sum()
    }

    pub fn knows_potion(&self, potion: Potion) -> bool {
        self.potions.known.contains(&potion)
    }

    /// Potions the looter knows, or has at least seen the look of, for the
    /// encyclopedia: the look of each in this game.
    pub fn potion_look(&self, potion: Potion) -> &'static str {
        &TEXT.looks[self.look_here(potion) as usize].0
    }

    /// Dealt by the seed of the country, which every field of it shares.
    fn look_here(&self, potion: Potion) -> u8 {
        look_of(self.region().map_or(0, |r| r.seed), potion)
    }

    /// The looter knows a potion from now on, wherever they meet it.
    pub(crate) fn learn_potion(&mut self, potion: Potion, events: &mut Vec<Event>) {
        if self.knows_potion(potion) {
            return;
        }
        self.potions.known.push(potion);
        self.relabel_vessels();
        let what = capital(self.potion_look(potion));
        let mut line = word("learned", &[("what", &what), ("name", potion.name())]);
        let more = self.carried_draughts(potion);
        if more > 0 {
            line += &word("learned_more", &[("n", &more.to_string())]);
        }
        say(events, line);
    }

    /// A draught goes out of a vessel. A vial is left empty, and so is a
    /// flask after its last.
    fn take_draught(&mut self, id: ItemId) {
        let Some(c) = self.item(id).contents() else {
            return;
        };
        if self.item(id).kind == ItemKind::PotionFlask {
            self.set_contents(id, c.potion, c.draughts - 1);
        } else {
            let item = &mut self.items[id.0 as usize];
            item.kind = ItemKind::EmptyVial;
            item.fuel = 0;
            item.identified = true;
        }
    }

    // ---- what a potion is doing ----------------------------------------

    /// Turns a draught still has to run, 0 if it is not at work.
    pub fn potion_left(&self, potion: Potion) -> u64 {
        self.potions
            .running
            .iter()
            .find(|(p, _)| *p == potion)
            .map_or(0, |(_, until)| until.saturating_sub(self.turn()))
    }

    pub(crate) fn under(&self, potion: Potion) -> bool {
        self.potion_left(potion) > 0
    }

    /// Everything at work in the looter, in the order it was drunk.
    pub fn potions_running(&self) -> Vec<(Potion, u64)> {
        self.potions
            .running
            .iter()
            .map(|(p, _)| (*p, self.potion_left(*p)))
            .filter(|(_, left)| *left > 0)
            .collect()
    }

    pub fn greased_left(&self) -> u64 {
        self.potions.greased_until.saturating_sub(self.turn())
    }

    pub fn is_splinted(&self) -> bool {
        self.potions.splinted && self.broken_leg()
    }

    fn broken_leg(&self) -> bool {
        self.player()
            .health
            .wounds
            .iter()
            .any(|w| w.location == Location::Legs && w.severity == Severity::Serious)
    }

    /// Percent of the usual time a step takes for wounds.
    pub(crate) fn walk_percent(&self) -> u32 {
        let health = &self.player().health;
        if self.is_splinted() && !health.is_down() {
            100
        } else {
            health.move_cost_percent()
        }
    }

    /// Percent of the usual pace the looter goes at.
    pub(crate) fn quickness(&self) -> u32 {
        if self.under(Potion::Quickness) {
            Potion::Quickness.row().amount as u32
        } else {
            100
        }
    }

    /// Armour that is skin.
    pub(crate) fn stone_skin(&self) -> i32 {
        if self.under(Potion::StoneSkin) {
            Potion::StoneSkin.row().amount
        } else {
            0
        }
    }

    pub(crate) fn stone_stiff(&self) -> Option<Modifier> {
        self.under(Potion::StoneSkin)
            .then(|| Modifier::new(&TEXT.dodge, -1))
    }

    /// How far the looter sees with no light at all.
    pub(crate) fn owl_reach(&self) -> i32 {
        if self.under(Potion::OwlSight) {
            Potion::OwlSight.row().amount
        } else {
            0
        }
    }

    /// Whether the looter hears where a creature is, through any wall.
    pub fn heard_through(&self, id: ActorId) -> bool {
        let here = self.player().pos;
        let a = self.actor(id);
        self.under(Potion::BatEars)
            && id != ActorId::PLAYER
            && a.alive
            && a.mind.state != State::Dormant
            && a.pos.level == here.level
            && a.pos.distance(here) <= Potion::BatEars.row().amount as u32
    }

    /// Whether one of the dead takes the looter for its own kind.
    pub(crate) fn passes_for_dead(&self, id: ActorId) -> bool {
        let a = self.actor(id);
        self.under(Potion::StillHeart)
            && a.hits_taken == 0
            && a.mind.state != State::Hunting
            && a.kind
                .stats()
                .is_some_and(|s| matches!(s.family, Family::Risen | Family::Spirit))
    }

    fn sets_in(&mut self, potion: Potion, turns: u64) {
        let until = self.turn() + turns;
        match self.potions.running.iter_mut().find(|(p, _)| *p == potion) {
            Some((_, u)) => *u = until.max(*u),
            None => self.potions.running.push((potion, until)),
        }
    }

    fn ox(&mut self, to: i32) {
        let by = to - self.potions.strength;
        if by == 0 {
            return;
        }
        let now = self.player().character.attribute(Attribute::Strength) as i32;
        let then = (now + by).clamp(1, 14);
        self.potions.strength += then - now;
        let p = self.player_mut();
        p.character.force_attribute(Attribute::Strength, then as u8);
        p.stamina = p.stamina.min(p.stamina_max());
    }

    /// What wears off with the turns, and what a watch candle does.
    pub(crate) fn potion_turn(&mut self, turns: u32, events: &mut Vec<Event>) {
        let now = self.turn();
        let over: Vec<Potion> = self
            .potions
            .running
            .iter()
            .filter(|(_, until)| *until <= now)
            .map(|(p, _)| *p)
            .collect();
        if !over.is_empty() {
            self.potions.running.retain(|(_, until)| *until > now);
            for p in over {
                if p == Potion::OxStrength {
                    self.ox(0);
                }
                say(events, &p.words().ends);
            }
            self.refresh_sight();
        }
        if self.potions.greased_until != 0 && self.potions.greased_until <= now {
            self.potions.greased_until = 0;
            say(events, good("grease_ends", &[]));
        }
        if self.potions.splinted && !self.broken_leg() {
            self.potions.splinted = false;
        }
        self.candle_eases(turns, events);
    }

    /// The next looter knows nothing of it, and nothing is at work in them.
    pub(crate) fn potions_pass_on(&mut self) {
        self.potions = Potions::default();
        self.relabel_vessels();
    }

    // ---- drinking ------------------------------------------------------

    /// How drinking from a vessel shows in the menus.
    pub(crate) fn drink_label(&self, id: ItemId) -> (String, String, bool) {
        let item = self.item(id);
        let name = item.display_name();
        match item.contents() {
            None => (
                word("drink", &[("name", item.kind.name())]),
                word("fill_first", &[]),
                false,
            ),
            Some(c) => (
                word("drink", &[("name", &name)]),
                if item.identified {
                    c.potion.about()
                } else {
                    c.hunch.map_or_else(|| word("drink_unknown", &[]), hint)
                },
                true,
            ),
        }
    }

    pub(crate) fn drink_potion(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let Some(c) = self.item(id).contents() else {
            say(events, word("fill_first", &[]));
            return cost::FREE;
        };
        self.take_draught(id);
        say(events, &c.potion.words().drink);
        self.swallow(c.potion, 100, events);
        self.learn_potion(c.potion, events);
        crate::provisions::rules().drink_turns * cost::STEP
    }

    /// What a draught does to whoever gets it down, at so many percent of
    /// its strength.
    fn swallow(&mut self, potion: Potion, percent: i32, events: &mut Vec<Event>) {
        let row = potion.row();
        let turns = row.turns * percent as u64 / 100;
        let amount = part(row.amount, percent);
        match potion {
            Potion::Mending => self.mend_wound(events),
            Potion::Vigour => {
                let p = self.player_mut();
                p.stamina = p.stamina_max();
                self.sets_in(potion, turns);
            }
            Potion::OxStrength => {
                self.sets_in(potion, turns);
                self.ox(row.amount);
            }
            Potion::Quickness
            | Potion::StoneSkin
            | Potion::OwlSight
            | Potion::StillHeart
            | Potion::BatEars
            | Potion::Thistledown
            | Potion::FireWard
            | Potion::ClearBreath => {
                self.sets_in(potion, turns);
                self.refresh_sight();
            }
            Potion::Courage => {
                self.ease_dread(amount);
                self.sets_in(potion, turns);
            }
            Potion::HallowedWater => self.ease_dread(amount),
            Potion::Purging => {
                self.clear_the_head();
                let p = self.player_mut();
                p.health.poison = None;
                p.health.diseased = false;
                p.stamina = (p.stamina - amount).max(0);
            }
            Potion::Finding => {
                let n = self.find_hidden(row.amount as u32);
                say(
                    events,
                    match n {
                        0 => word("found_none", &[]),
                        1 => word("found_one", &[]),
                        n => word("found", &[("n", &n.to_string())]),
                    },
                );
            }
            Potion::Venom => {
                self.last_harm = "a draught of venom".into();
                self.poison(percent >= 100, events);
            }
            Potion::Slumber => {
                let until = self.player().next_time + turns * TURN;
                self.player_mut().next_time = until;
                self.asleep_until = until;
            }
            Potion::Blindness => {
                let until = self.turn() + turns;
                self.lore.blind_until = self.lore.blind_until.max(until);
            }
            Potion::Terror => self.add_dread(amount, events),
            Potion::Palsy => {
                for _ in 0..part(3, percent) {
                    self.numb(events);
                }
            }
            Potion::BottledFire => {
                if self.under(Potion::FireWard) {
                    say(events, word("fire_nothing", &[]));
                } else {
                    self.last_harm = "a mouthful of bottled fire".into();
                    self.hurt_player_with(amount, Location::Body, ActorKind::Looter, false, events);
                }
            }
            Potion::Vitriol => {
                self.last_harm = "a mouthful of vitriol".into();
                self.hurt_player_with(amount, Location::Body, ActorKind::Looter, false, events);
            }
            Potion::CaptiveShade => {
                let here = self.player().pos;
                self.loose_swarm(here, events);
            }
            Potion::Dregs => {}
        }
    }

    fn ease_dread(&mut self, by: i32) {
        let p = self.player_mut();
        p.dread = (p.dread - by).max(0);
    }

    /// Drink, a sore head and numb limbs are gone.
    fn clear_the_head(&mut self) {
        self.brew.tipsy_until = 0;
        self.camp.sore_until = 0;
        let p = self.player_mut();
        p.character.set_tipsy(false);
        p.health.sore_head = false;
        p.health.numb.clear();
        p.health.paralysed = 0;
        if let Some(was) = p.health.agility_was.take() {
            p.character.force_attribute(Attribute::Agility, was);
        }
    }

    /// A wound point off the worst wound, as a healing draught does.
    fn mend_wound(&mut self, events: &mut Vec<Event>) {
        let health = &mut self.player_mut().health;
        if health.is_down() {
            health.dying = None;
            health.stabilised = true;
            say(events, word("out_of_dying", &[]));
            self.add_dread(crate::dread::MORTAL_WOUND, events);
            return;
        }
        let Some((index, wound)) =
            health
                .wounds
                .iter()
                .copied()
                .enumerate()
                .max_by_key(|(_, w)| {
                    (
                        w.severity,
                        w.location == Location::Body && !w.treated,
                        !w.treated,
                    )
                })
        else {
            say(events, word("unhurt", &[]));
            return;
        };
        let more = match wound.severity {
            Severity::Light => {
                self.remove_wound(index);
                word("closes_all", &[])
            }
            Severity::Serious => {
                self.change_wound_severity(index, Severity::Light);
                word("closes_light", &[])
            }
        };
        say(
            events,
            word(
                "closes",
                &[
                    ("severity", wound.severity.name()),
                    ("place", wound.location.name()),
                    ("more", &more),
                ],
            ),
        );
    }

    /// Whatever is hidden within so many tiles stands out: traps, doors
    /// and hollows, and what only plays at being dead. The parts of a
    /// puzzle and a seal are found by their own rules.
    fn find_hidden(&mut self, reach: u32) -> u32 {
        let here = self.player().pos;
        let near = |p: GridPos| p.level == here.level && p.distance(here) <= reach;
        let mut found = Vec::new();
        for t in &mut self.traps {
            if !t.found && !t.sprung && near(t.pos) && t.kind != TrapKind::Ward {
                t.found = true;
                found.push(t.pos);
            }
        }
        for a in &mut self.actors {
            if a.alive && !a.revealed && near(a.pos) {
                a.revealed = true;
                found.push(a.pos);
            }
        }
        for i in 0..self.structures.len() {
            let st = &self.structures[i];
            if st.hidden
                && !st.gone
                && near(st.pos)
                && !matches!(
                    st.kind,
                    StructureKind::VaultSeal | StructureKind::Mosaic | StructureKind::RiteAnchor
                )
            {
                found.push(st.pos);
                self.uncover_structure(StructureId(i as u32));
            }
        }
        let level = &mut self.levels[here.level];
        for p in &found {
            let at = (p.y * level.width + p.x) as usize;
            level.remember(at);
        }
        self.refresh_sight();
        found.len() as u32
    }

    // ---- everything else that is done with a vessel --------------------

    /// The better of the two skills that know a brew by its smell.
    fn nose(&self) -> Skill {
        let c = &self.player().character;
        let worth = |s: Skill| c.attribute(s.attribute()) + c.skill(s);
        if worth(Skill::Poisons) > worth(Skill::Witchcraft) {
            Skill::Poisons
        } else {
            Skill::Witchcraft
        }
    }

    fn potion_day(&self) -> u64 {
        self.turn() / (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS)
    }

    fn tasted_today(&self, potion: Potion) -> bool {
        self.potions.tasted.contains(&(potion, self.potion_day()))
    }

    /// The lines a vessel or a clatter pot has on its menu besides being
    /// drunk or used.
    pub(crate) fn potion_lines(&self, id: ItemId) -> Vec<MenuLine> {
        let item = self.item(id);
        let act = Action::Potion;
        let here = self.player().pos;
        let mut lines = Vec::new();
        if !self.carried_items().contains(&id) {
            return lines;
        }
        if item.kind == ItemKind::ClatterPot {
            lines.push(MenuLine::new(
                good("clatter", &[]),
                good(
                    "clatter_note",
                    &[("reach", &RULES.goods.clatter_reach.to_string())],
                ),
                true,
                act(PotionAct::Throw(id, here)),
            ));
        }
        let Some(c) = item.contents() else {
            return lines;
        };
        let name = item.display_name();
        if !item.identified {
            let skill = self.nose();
            let fresh = !self.tasted_today(c.potion);
            let odds = check::chance(&self.player().character, skill, Difficulty::Standard, &[]);
            lines.push(MenuLine::new(
                word("taste", &[("name", &name)]),
                if fresh {
                    word(
                        "taste_note",
                        &[
                            ("skill", skill.name()),
                            ("turns", &RULES.taste_turns.to_string()),
                            ("chance", &odds.to_string()),
                        ],
                    )
                } else {
                    word("taste_again", &[])
                },
                fresh,
                act(PotionAct::Taste(id)),
            ));
        }
        lines.push(MenuLine::new(
            word("throw", &[("name", &name)]),
            word("throw_note", &[("reach", &RULES.throw_reach.to_string())]),
            true,
            act(PotionAct::Throw(id, here)),
        ));
        if item.kind == ItemKind::PotionFlask {
            let empty = self.carried_count(ItemKind::EmptyVial);
            lines.push(MenuLine::new(
                word("decant", &[]),
                if empty > 0 {
                    word("decant_note", &[("n", &empty.to_string())])
                } else {
                    word("no_vial", &[])
                },
                empty > 0,
                act(PotionAct::Decant(id)),
            ));
        } else {
            for flask in self.carried_items() {
                let into = self.item(flask);
                if into.kind != ItemKind::PotionFlask {
                    continue;
                }
                let bar = self.fill_bar(c, flask);
                // Anybody can see that it is not the same thing.
                if bar == Some("fill_other") {
                    continue;
                }
                lines.push(MenuLine::new(
                    word("fill", &[("flask", &into.display_name())]),
                    bar.map_or_else(|| word("fill_note", &[]), |key| word(key, &[])),
                    bar.is_none(),
                    act(PotionAct::Fill(id, flask)),
                ));
            }
        }
        if item.identified && c.potion == Potion::Venom {
            let blade = self.wielded().0;
            let weapon = blade.map_or("weapon", |b| self.item(b).kind.name());
            lines.push(MenuLine::new(
                word("coat", &[("weapon", weapon)]),
                if blade.is_some() {
                    word("coat_note", &[("n", &self.venom_doses().to_string())])
                } else {
                    word("no_weapon", &[])
                },
                blade.is_some(),
                act(PotionAct::Coat(id)),
            ));
        }
        if item.identified && c.potion == Potion::Vitriol {
            for lock in self.locks_beside() {
                lines.push(MenuLine::new(
                    word("lock", &[("thing", self.structure(lock).kind.name())]),
                    word("lock_note", &[]),
                    true,
                    act(PotionAct::Lock(id, lock)),
                ));
            }
        }
        lines
    }

    fn fill_bar(&self, c: Contents, flask: ItemId) -> Option<&'static str> {
        match self.item(flask).contents() {
            None => None,
            Some(there) if there.potion != c.potion => Some("fill_other"),
            Some(there) if there.draughts >= RULES.flask => Some("fill_full"),
            Some(_) => None,
        }
    }

    /// Locks within reach of a poured vial: whatever a pick would open.
    fn locks_beside(&self) -> Vec<StructureId> {
        let here = self.player().pos;
        self.structures()
            .filter(|(_, s)| {
                s.locked
                    && !s.gone
                    && !s.hidden
                    && s.pos.is_adjacent(here)
                    && matches!(s.kind, StructureKind::Door | StructureKind::Chest)
            })
            .map(|(id, _)| id)
            .collect()
    }

    pub(crate) fn resolve_potion(&mut self, act: PotionAct, events: &mut Vec<Event>) -> u32 {
        let id = act.item();
        if !self.carried_items().contains(&id) {
            say(events, "You are not carrying that.");
            return cost::FREE;
        }
        if let PotionAct::Throw(_, at) = act {
            return self.throw_vessel(id, at, events);
        }
        let Some(c) = self.item(id).contents() else {
            say(events, word("fill_first", &[]));
            return cost::FREE;
        };
        match act {
            PotionAct::Taste(_) => return self.taste(id, c, events),
            PotionAct::Throw(..) => {}
            PotionAct::Decant(_) => {
                let vial = self.best_tool(ItemKind::EmptyVial).map(|(v, _)| v);
                let Some(vial) = vial.filter(|_| self.item(id).kind == ItemKind::PotionFlask)
                else {
                    say(events, word("no_vial", &[]));
                    return cost::FREE;
                };
                let what = self.item(id).draught_name(c);
                self.take_draught(id);
                self.use_up(vial);
                say(events, word("poured", &[("what", what)]));
                self.hand_potion(c.potion, events);
            }
            PotionAct::Fill(_, flask) => {
                if self.item(flask).kind != ItemKind::PotionFlask
                    || !self.carried_items().contains(&flask)
                    || self.item(id).kind != ItemKind::Vial
                {
                    return cost::FREE;
                }
                if let Some(bar) = self.fill_bar(c, flask) {
                    say(events, word(bar, &[]));
                    return cost::FREE;
                }
                let n = self.item(flask).contents().map_or(0, |f| f.draughts) + 1;
                self.set_contents(flask, c.potion, n);
                self.take_draught(id);
                let held = if n == 1 {
                    word("one", &[])
                } else {
                    word("many", &[("n", &n.to_string())])
                };
                say(events, word("filled", &[("n", &held)]));
            }
            PotionAct::Coat(_) => {
                let Some(blade) = self.wielded().0.filter(|_| c.potion == Potion::Venom) else {
                    say(events, word("no_weapon", &[]));
                    return cost::FREE;
                };
                self.take_draught(id);
                self.brew.venom = Some(Venom {
                    item: blade,
                    strong: true,
                    doses: self.venom_doses(),
                });
                let weapon = self.item(blade).kind.name();
                say(events, word("coated", &[("weapon", weapon)]));
            }
            PotionAct::Lock(_, lock) => {
                if c.potion != Potion::Vitriol || !self.locks_beside().contains(&lock) {
                    return cost::FREE;
                }
                self.take_draught(id);
                self.structures[lock.0 as usize].locked = false;
                let thing = self.structure(lock).kind.name();
                say(events, word("lock_opens", &[("thing", thing)]));
                return cost::REFILL;
            }
        }
        if self.adjacent_enemies().is_empty() {
            cost::MOVE_ITEM
        } else {
            cost::MOVE_ITEM_IN_A_FIGHT
        }
    }

    /// Hands the looter a vial of a potion.
    pub fn hand_potion(&mut self, potion: Potion, events: &mut Vec<Event>) -> Option<ItemId> {
        let mut quiet = Vec::new();
        let id = self.hand(Find::plain(ItemKind::Vial), &mut quiet)?;
        self.set_contents(id, potion, 1);
        if !quiet.is_empty() {
            let name = self.item(id).display_name();
            say(
                events,
                format!("The {name} does not fit in what you carry. It lies at your feet."),
            );
        }
        Some(id)
    }

    fn taste(&mut self, id: ItemId, c: Contents, events: &mut Vec<Event>) -> u32 {
        if self.item(id).identified {
            say(events, c.potion.about());
            return cost::FREE;
        }
        if self.tasted_today(c.potion) {
            say(events, word("taste_again", &[]));
            return cost::FREE;
        }
        let day = self.potion_day();
        self.potions.tasted.retain(|(p, _)| *p != c.potion);
        self.potions.tasted.push((c.potion, day));
        let character = self.player().character.clone();
        let skill = self.nose();
        let result = check::check(
            &mut self.play_rng,
            &character,
            skill,
            Difficulty::Standard,
            Vec::new(),
        );
        events.push(Event::Check(result.clone()));
        if result.success {
            say(events, &c.potion.words().tongue);
            self.learn_potion(c.potion, events);
        } else if result.fumble {
            say(events, word("swallowed", &[]));
            self.take_draught(id);
            say(events, &c.potion.words().drink);
            self.swallow(c.potion, RULES.sip, events);
            self.learn_potion(c.potion, events);
        } else if result.total + RULES.near >= result.target {
            if !self.potions.hunches.contains(&c.potion) {
                self.potions.hunches.push(c.potion);
                self.relabel_vessels();
            }
            say(
                events,
                word("near", &[("hint", &hint(!c.potion.row().foul))]),
            );
        } else {
            say(events, word("nothing", &[]));
        }
        RULES.taste_turns * cost::STEP
    }

    // ---- throwing ------------------------------------------------------

    /// How far a thing is thrown by hand at a tile, if it is one of these.
    pub fn throw_reach(&self, id: ItemId) -> Option<u32> {
        match self.item(id).kind {
            ItemKind::ClatterPot => Some(RULES.goods.clatter_reach),
            _ if self.item(id).contents().is_some() => Some(RULES.throw_reach),
            _ => None,
        }
    }

    pub fn can_throw_vessel(&self, id: ItemId, at: GridPos) -> bool {
        self.throw_reach(id)
            .is_some_and(|reach| self.can_throw_to(at, reach))
    }

    fn throw_vessel(&mut self, id: ItemId, at: GridPos, events: &mut Vec<Event>) -> u32 {
        let Some(reach) = self.throw_reach(id) else {
            say(events, word("fill_first", &[]));
            return cost::FREE;
        };
        if !self.can_throw_to(at, reach) {
            say(
                events,
                crate::liquids::aim_words().replace("{reach}", &reach.to_string()),
            );
            return cost::FREE;
        }
        if self.item(id).kind == ItemKind::ClatterPot {
            self.use_up(id);
            say(events, good("clatter_done", &[]));
            self.make_noise(
                at,
                RULES.goods.clatter_loudness,
                Sound::PotBreak,
                ActorId::PLAYER,
                true,
                events,
            );
            self.clatter_draws(at);
            return cost::STEP;
        }
        let Some(c) = self.item(id).contents() else {
            return cost::FREE;
        };
        let name = self.item(id).display_name();
        self.destroy_item(id);
        let (_, true_throw) = self.throw_roll(events);
        let at = if true_throw { at } else { self.goes_wide(at) };
        self.make_noise(
            at,
            loud::FIGHT,
            Sound::PotBreak,
            ActorId::PLAYER,
            true,
            events,
        );
        let hit = self.actor_at(at).filter(|a| *a != ActorId::PLAYER);
        let place = match hit {
            _ if !true_throw => word("wide", &[]),
            Some(a) => word("at_feet", &[("who", &self.actor_name(a))]),
            None => word("on_floor", &[]),
        };
        say(
            events,
            word("bursts", &[("name", &name), ("where", &place)]) + &c.potion.words().thrown,
        );
        if self.splashes(c.potion, at, events) {
            self.learn_potion(c.potion, events);
        }
        self.refresh_sight();
        cost::STEP
    }

    /// What nobody is hunting by goes to see what the noise was, and what
    /// is looking for the looter looks there.
    fn clatter_draws(&mut self, at: GridPos) {
        let reach = RULES.goods.clatter_loudness as u32;
        for i in 1..self.actors.len() {
            let a = &mut self.actors[i];
            if a.alive
                && a.pos.level == at.level
                && a.pos.distance(at) <= reach
                && a.mind.state == State::Investigating
            {
                a.mind.last_known = Some(at);
                a.mind.arrived_at = None;
            }
        }
    }

    /// What a potion does to the tile it breaks on and those around it.
    /// Tells whether anybody could see what it was by that.
    fn splashes(&mut self, potion: Potion, at: GridPos, events: &mut Vec<Event>) -> bool {
        let patch = Patch { pos: at, until: 0 };
        let mut shown = false;
        let under: Vec<ActorId> = self
            .actors()
            .filter(|(id, a)| *id != ActorId::PLAYER && a.alive && patch.covers(a.pos))
            .map(|(id, _)| id)
            .collect();
        let cells = self.splash_cells(at);
        match potion {
            Potion::BottledFire => {
                self.land_firepot(at, events);
                return true;
            }
            Potion::Slumber => {
                self.dust_falls(at, events);
                return true;
            }
            Potion::CaptiveShade => {
                self.loose_swarm(at, events);
                return true;
            }
            Potion::FireWard => {
                for p in &cells {
                    if self.burning(*p) {
                        self.extinguish_at(*p);
                        shown = true;
                    }
                }
                if shown {
                    say(events, word("fires_out", &[]));
                }
            }
            Potion::ClearBreath => {
                let had = self.clouds.len() + self.brew.smokes.len();
                self.clouds.retain(|c| !patch.covers(c.pos));
                self.brew.smokes.retain(|s| !patch.covers(s.pos));
                if self.clouds.len() + self.brew.smokes.len() < had {
                    shown = true;
                    say(events, word("air_clears", &[]));
                }
            }
            Potion::Finding => {
                let mut seams = 0;
                for t in &mut self.traps {
                    if !t.found && !t.sprung && patch.covers(t.pos) {
                        t.found = true;
                        seams += 1;
                    }
                }
                shown = seams > 0;
            }
            _ => {}
        }
        for id in under {
            let Some(stats) = self.actor(id).kind.stats() else {
                continue;
            };
            let who = self.actor_name(id);
            let spirit = stats.family == Family::Spirit || stats.traits.spirit;
            let flesh = stats.family.is_flesh();
            let line = |key: &str| word(key, &[("who", &who)]);
            let now = self.time;
            match potion {
                Potion::HallowedWater if spirit || stats.family == Family::Risen => {
                    let (dead, ghost) = RULES.holy_hits;
                    say(events, line(if spirit { "tears" } else { "burns_dead" }));
                    self.hurt_creature(id, if spirit { ghost } else { dead }, events);
                    shown = true;
                }
                Potion::Vitriol if !spirit => {
                    say(events, line("eats"));
                    self.hurt_creature(id, RULES.acid_hits, events);
                    shown = true;
                }
                Potion::Mending if flesh && self.actor(id).hits_taken > 0 => {
                    let a = &mut self.actors[id.0 as usize];
                    a.hits_taken = a.hits_taken.saturating_sub(RULES.mends);
                    say(events, line("heals"));
                    shown = true;
                }
                Potion::Blindness if flesh => {
                    let a = &mut self.actors[id.0 as usize];
                    a.mind.state = State::Idle;
                    a.mind.last_known = None;
                    a.mind.unnoticed_until = now + RULES.blind_turns * TURN;
                    a.grabbing = false;
                    say(events, line("blinded"));
                    shown = true;
                }
                Potion::Terror if flesh => {
                    let a = &mut self.actors[id.0 as usize];
                    a.mind.state = State::Fleeing;
                    a.mind.seen_at = now;
                    a.grabbing = false;
                    say(events, line("runs"));
                    shown = true;
                }
                Potion::Terror => say(events, line("no_fear")),
                Potion::Palsy if !spirit => {
                    let a = &mut self.actors[id.0 as usize];
                    a.next_time = a.next_time.max(now) + RULES.palsy_turns * TURN;
                    a.grabbing = false;
                    say(events, line("locks"));
                    shown = true;
                }
                _ => {}
            }
        }
        if potion != Potion::Dregs && patch.covers(self.player().pos) && self.over.is_none() {
            say(events, word("splashed", &[]));
            self.swallow(potion, RULES.sip, events);
            shown = true;
        }
        shown
    }

    // ---- salts, splints and the rest -----------------------------------

    fn stuck_door_beside(&self) -> Option<StructureId> {
        let here = self.player().pos;
        self.structures()
            .find(|(_, s)| {
                s.kind == StructureKind::Door
                    && !s.gone
                    && !s.hidden
                    && s.stuck == Stuck::Known
                    && s.pos.is_adjacent(here)
            })
            .map(|(id, _)| id)
    }

    fn sharpened(&self) -> Option<(ItemId, bool)> {
        let blade = self.wielded().0?;
        takes_an_edge(self.item(blade).kind).then(|| {
            (
                blade,
                self.item(blade).edge_left() >= RULES.goods.whet_blows,
            )
        })
    }

    fn rattles(&self) -> bool {
        self.worn_loud() > 0
    }

    /// How a thing of use shows in the menus.
    pub(crate) fn goods_label(&self, id: ItemId) -> Option<(String, String, bool)> {
        let g = &RULES.goods;
        let item = self.item(id);
        let n = |x: u32| x.to_string();
        Some(match item.kind {
            ItemKind::SmellingSalts => {
                let live = self.foggy();
                (
                    good("salts", &[]),
                    if live {
                        good("salts_note", &[("n", &g.salts_stamina.to_string())])
                    } else {
                        good("salts_idle", &[])
                    },
                    live,
                )
            }
            ItemKind::Splint => {
                let live = self.broken_leg() && !self.potions.splinted;
                let key = if live {
                    "splint_note"
                } else if self.is_splinted() {
                    "splint_on"
                } else {
                    "splint_idle"
                };
                (good("splint", &[]), good(key, &[]), live)
            }
            ItemKind::Whetstone => {
                let blade = self.sharpened();
                let weapon = blade.map_or("weapon", |(b, _)| self.item(b).kind.name());
                let (live, note) = match blade {
                    None => (false, good("stone_idle", &[])),
                    Some((_, true)) => (false, good("stone_on", &[])),
                    Some(_) => (
                        true,
                        good(
                            "stone_note",
                            &[
                                ("n", &g.whet_damage.to_string()),
                                ("uses", &n(g.whet_blows)),
                                ("left", &n(item.fuel)),
                            ],
                        ),
                    ),
                };
                (good("stone", &[("weapon", weapon)]), note, live)
            }
            ItemKind::Caltrops => {
                let live = self.caltrops_at(self.player().pos).is_none();
                (
                    good("caltrops", &[]),
                    if live {
                        good("caltrops_note", &[("n", &n(g.caltrops_bites))])
                    } else {
                        good("caltrops_on", &[])
                    },
                    live,
                )
            }
            ItemKind::WatchCandle => (
                good("candle", &[]),
                good(
                    "candle_note",
                    &[
                        ("turns", &n(item.fuel)),
                        ("reach", &n(g.candle_reach)),
                        ("every", &n(g.candle_every)),
                    ],
                ),
                true,
            ),
            ItemKind::Grease => {
                if self.stuck_door_beside().is_some() {
                    (
                        good("grease_door", &[]),
                        good("grease_door_note", &[]),
                        true,
                    )
                } else {
                    let on = self.greased_left() > 0;
                    let live = !on && self.rattles();
                    (
                        good("grease_worn", &[]),
                        if live {
                            good(
                                "grease_worn_note",
                                &[("turns", &g.grease_turns.to_string())],
                            )
                        } else if on {
                            good("grease_on", &[])
                        } else {
                            good("grease_idle", &[])
                        },
                        live,
                    )
                }
            }
            ItemKind::ChalkDust => (
                good("dust", &[]),
                good("dust_note", &[("reach", &n(g.dust_reach))]),
                true,
            ),
            _ => return None,
        })
    }

    /// Whether there is anything in the looter's head for salts to clear.
    fn foggy(&self) -> bool {
        let h = &self.player().health;
        self.brew.tipsy_until > self.turn() || h.sore_head || !h.numb.is_empty()
    }

    /// Uses one of them. `None` for anything else.
    pub(crate) fn use_goods(&mut self, id: ItemId, events: &mut Vec<Event>) -> Option<u32> {
        let g = &RULES.goods;
        let here = self.player().pos;
        Some(match self.item(id).kind {
            ItemKind::SmellingSalts => {
                self.use_up(id);
                self.clear_the_head();
                let p = self.player_mut();
                p.stamina = (p.stamina + g.salts_stamina).min(p.stamina_max());
                say(events, good("salts_used", &[]));
                cost::STEP
            }
            ItemKind::Splint => {
                self.use_up(id);
                self.potions.splinted = true;
                say(events, good("splint_done", &[]));
                10 * cost::STEP
            }
            ItemKind::Whetstone => {
                let (blade, _) = self.sharpened()?;
                self.items[blade.0 as usize].fuel = g.whet_blows;
                let weapon = self.item(blade).kind.name();
                say(events, good("stone_done", &[("weapon", weapon)]));
                self.items[id.0 as usize].fuel -= 1;
                if self.item(id).fuel == 0 {
                    say(events, good("stone_gone", &[]));
                    self.use_up(id);
                }
                self.make_noise(
                    here,
                    loud::HANDLE,
                    Sound::ItemTake,
                    ActorId::PLAYER,
                    true,
                    events,
                );
                10 * cost::STEP
            }
            ItemKind::Caltrops => {
                self.use_up(id);
                let bag = self.spawn_item(ItemKind::Caltrops, ItemLocation::Ground(here))?;
                self.items[bag.0 as usize].fuel = g.caltrops_bites;
                say(events, good("caltrops_done", &[]));
                cost::STEP
            }
            ItemKind::WatchCandle => {
                let fuel = self.item(id).fuel;
                self.use_up(id);
                let candle = self.spawn_item(ItemKind::WatchCandle, ItemLocation::Ground(here))?;
                let candle = &mut self.items[candle.0 as usize];
                candle.fuel = fuel;
                candle.lit = true;
                self.potions.candle_clock = 0;
                say(events, good("candle_done", &[]));
                self.refresh_sight();
                cost::LIGHT_FLINT
            }
            ItemKind::Grease => {
                self.use_up(id);
                if let Some(door) = self.stuck_door_beside() {
                    let st = &mut self.structures[door.0 as usize];
                    st.stuck = Stuck::No;
                    st.state = OpenState::Open;
                    say(events, good("grease_door_done", &[]));
                    self.refresh_sight();
                } else {
                    self.potions.greased_until = self.turn() + g.grease_turns;
                    say(events, good("grease_worn_done", &[]));
                }
                5 * cost::STEP
            }
            ItemKind::ChalkDust => {
                self.use_up(id);
                say(events, good("dust_done", &[]));
                let seams: Vec<usize> = (0..self.traps.len())
                    .filter(|i| {
                        let t = &self.traps[*i];
                        !t.found
                            && !t.sprung
                            && t.kind != TrapKind::Ward
                            && t.pos.level == here.level
                            && t.pos.distance(here) <= g.dust_reach
                            && self.is_visible(t.pos)
                    })
                    .collect();
                say(
                    events,
                    match seams.len() {
                        0 => good("dust_none", &[]),
                        1 => good("dust_found_one", &[]),
                        n => good("dust_found", &[("n", &n.to_string())]),
                    },
                );
                for trap in seams {
                    self.reveal_trap(trap, events);
                }
                cost::STEP
            }
            _ => return None,
        })
    }

    /// Salts that are carried break by themselves when the nerve goes.
    /// Tells whether that was the end of it.
    pub(crate) fn salts_save(&mut self, events: &mut Vec<Event>) -> bool {
        let Some((salts, _)) = self.best_tool(ItemKind::SmellingSalts) else {
            return false;
        };
        self.use_up(salts);
        let nerve = self.nerve();
        self.player_mut().dread = nerve * 3 / 4;
        say(events, good("salts_save", &[]));
        true
    }

    /// Damage the edge adds to a blow of a weapon, for the sum in the log.
    pub(crate) fn whetted(&self, item: Option<ItemId>) -> i32 {
        item.filter(|i| self.item(*i).edge_left() > 0)
            .map_or(0, |_| RULES.goods.whet_damage)
    }

    /// A blow of it wounded something: the edge is a little less.
    pub(crate) fn dulls(&mut self, item: Option<ItemId>, events: &mut Vec<Event>) {
        let Some(id) = item.filter(|i| self.item(*i).edge_left() > 0) else {
            return;
        };
        let item = &mut self.items[id.0 as usize];
        item.fuel -= 1;
        if item.fuel == 0 {
            let weapon = item.kind.name();
            say(events, good("stone_dull", &[("weapon", weapon)]));
        }
    }

    pub(crate) fn caltrops_at(&self, at: GridPos) -> Option<ItemId> {
        self.levels[at.level]
            .cell(at.x, at.y)?
            .items
            .iter()
            .copied()
            .find(|i| self.item(*i).is_scattered())
    }

    fn caltrops_wear(&mut self, id: ItemId, events: &mut Vec<Event>) {
        self.items[id.0 as usize].fuel -= 1;
        if self.item(id).fuel == 0 {
            self.destroy_item(id);
            say(events, good("caltrops_gone", &[]));
        }
    }

    /// Something has walked onto a tile that may have caltrops on it.
    pub(crate) fn treads_on_caltrops(&mut self, id: ActorId, to: GridPos, events: &mut Vec<Event>) {
        let Some(iron) = self.caltrops_at(to) else {
            return;
        };
        let Some(stats) = self.actor(id).kind.stats() else {
            return;
        };
        if self.hand_of(id).is_some()
            || stats.family == Family::Spirit
            || stats.traits.spirit
            || stats.swarm
        {
            return;
        }
        let who = self.actor_name(id);
        say(
            events,
            if self.is_visible(to) {
                good("caltrops_bite", &[("who", &who)])
            } else {
                good("caltrops_bite_unseen", &[])
            },
        );
        self.caltrops_wear(iron, events);
        self.hurt_creature(id, 1, events);
        if self.actor(id).alive {
            self.wound_part(id, Some(Location::Legs), true, Edge::Pointed, 1, events);
        }
    }

    /// The looter knows where they lie, and is hurt only by running.
    pub(crate) fn runs_on_caltrops(&mut self, events: &mut Vec<Event>) {
        let Some(iron) = self.caltrops_at(self.player().pos) else {
            return;
        };
        if self.under(Potion::Thistledown) {
            return;
        }
        say(events, good("caltrops_you", &[]));
        self.caltrops_wear(iron, events);
        self.last_harm = "caltrops of your own".into();
        self.hurt_player_with(
            RULES.goods.caltrops_hurt,
            Location::Legs,
            ActorKind::Looter,
            false,
            events,
        );
    }

    /// Whether a watch candle burns close enough to look into.
    pub fn by_a_watch_candle(&self) -> bool {
        let here = self.player().pos;
        self.light_sources().into_iter().any(|(i, at)| {
            self.item(i).kind == ItemKind::WatchCandle
                && at.level == here.level
                && at.distance(here) <= RULES.goods.candle_reach
        })
    }

    fn candle_eases(&mut self, turns: u32, events: &mut Vec<Event>) {
        if turns == 0 || !self.by_a_watch_candle() {
            return;
        }
        self.potions.candle_clock += turns;
        let every = RULES.goods.candle_every;
        while self.potions.candle_clock >= every {
            self.potions.candle_clock -= every;
            if self.player().dread > 0 {
                self.ease_dread(1);
                say(events, good("candle_eases", &[]));
            }
        }
    }

    // ---- where the potions meet other rules ----------------------------

    /// A plate in the floor under somebody who weighs nothing. True if it
    /// stays up.
    pub(crate) fn plate_stays_up(&mut self, trap: usize, events: &mut Vec<Event>) -> bool {
        if !self.under(Potion::Thistledown) {
            return false;
        }
        self.traps[trap].found = true;
        say(events, word("plate", &[]));
        true
    }

    pub(crate) fn falls_soft(&self, events: &mut Vec<Event>) -> bool {
        let soft = self.under(Potion::Thistledown);
        if soft {
            say(events, word("soft_fall", &[]));
        }
        soft
    }

    /// Whether fire is nothing to the looter, and says so.
    pub(crate) fn fire_is_nothing(&self, events: &mut Vec<Event>) -> bool {
        let cold = self.under(Potion::FireWard);
        if cold {
            say(events, word("fire_nothing", &[]));
        }
        cold
    }

    /// Whether bad air and water are nothing to the looter.
    pub(crate) fn breath_holds(&self, events: &mut Vec<Event>) -> bool {
        let clear = self.under(Potion::ClearBreath);
        if clear {
            say(events, word("breath_holds", &[]));
        }
        clear
    }

    // ---- the scripted runs ---------------------------------------------

    /// Sets things up for a scripted run: "know NAME", "vial NAME", "flask
    /// NAME", "drink NAME", "drop NAME", "all" for a vial of every kind,
    /// "foe KIND X Y" for a creature so far off, "heard" for some that are
    /// out of sight, "clean", "grease" and "splint".
    pub fn qa_potions(&mut self, what: &str) -> bool {
        let mut words = what.split_whitespace();
        let (verb, name) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
        if verb == "foe" {
            let mut far = || words.next().and_then(|n| n.parse().ok()).unwrap_or(0);
            let at = self.player().pos.offset(far(), far());
            let foe = ActorKind::from_id(name).and_then(|k| self.spawn_actor(k, at));
            if let Some(id) = foe {
                let foe = self.actor_mut(id);
                foe.revealed = true;
                foe.met = true;
                foe.mind.state = State::Idle;
            }
            self.refresh_sight();
            return foe.is_some();
        }
        let potion = Potion::from_id(name);
        let mut events = Vec::new();
        match (verb, potion) {
            ("know", Some(p)) => self.learn_potion(p, &mut events),
            ("vial", Some(p)) => return self.hand_potion(p, &mut events).is_some(),
            ("flask", Some(p)) => {
                let Some(id) = self.hand(Find::plain(ItemKind::PotionFlask), &mut events) else {
                    return false;
                };
                self.set_contents(id, p, RULES.flask);
            }
            ("drink", Some(p)) => {
                self.swallow(p, 100, &mut events);
                self.learn_potion(p, &mut events);
            }
            ("all", None) => {
                for p in Potion::ALL {
                    self.hand_potion(p, &mut events);
                }
            }
            ("drop", Some(p)) => {
                for id in self.carried_items() {
                    if self.item(id).contents().is_some_and(|c| c.potion == p) {
                        self.destroy_item(id);
                    }
                }
            }
            ("heard", None) => {
                let here = self.player().pos;
                let near = (-8..=8).flat_map(|y| (-8..=8).map(move |x| here.offset(x, y)));
                let hidden: Vec<GridPos> = near
                    .filter(|p| self.creature_can_enter(*p) && !self.is_visible(*p))
                    .collect();
                let mut stood = 0;
                for at in hidden.into_iter().step_by(9).take(4) {
                    if let Some(id) = self.spawn_actor(ActorKind::Ghoul, at) {
                        self.actor_mut(id).mind.state = State::Idle;
                        stood += 1;
                    }
                }
                return stood > 0;
            }
            ("clean", None) => {
                self.ox(0);
                self.potions.running.clear();
                self.potions.greased_until = 0;
                self.potions.splinted = false;
            }
            ("grease", None) => self.potions.greased_until = self.turn() + 90,
            ("splint", None) => self.potions.splinted = true,
            _ => return false,
        }
        self.refresh_sight();
        true
    }

    /// What the last carried vessel of a potion goes by. For the scripted
    /// runs.
    pub fn qa_potion_name(&self, name: &str) -> Option<String> {
        let potion = Potion::from_id(name)?;
        self.carried_items()
            .into_iter()
            .map(|i| self.item(i))
            .filter(|i| i.contents().is_some_and(|c| c.potion == potion))
            .max_by_key(|i| i.kind == ItemKind::PotionFlask)
            .map(Item::display_name)
    }

    /// The action that does this with the first carried vessel of a potion,
    /// or with the first carried thing of a kind. For the scripted runs.
    pub fn qa_potion_act(&self, name: &str, what: &str, dx: i32, dy: i32) -> Option<Action> {
        let potion = Potion::from_id(name);
        let id = self.carried_items().into_iter().find(|i| {
            let item = self.item(*i);
            match (potion, item.contents()) {
                (Some(p), Some(c)) => c.potion == p,
                _ => format!("{:?}", item.kind) == name,
            }
        })?;
        let act = match what {
            "drink" | "use" => return Some(Action::UseItem(id)),
            "taste" => PotionAct::Taste(id),
            "throw" => PotionAct::Throw(id, self.player().pos.offset(dx, dy)),
            "decant" => PotionAct::Decant(id),
            "coat" => PotionAct::Coat(id),
            _ => return None,
        };
        Some(Action::Potion(act))
    }

    /// One line about the draughts, for the scripted runs.
    pub fn potion_line(&self) -> String {
        let running: Vec<String> = self
            .potions_running()
            .into_iter()
            .map(|(p, left)| format!("{p:?}:{left}"))
            .collect();
        let carried = |k: ItemKind| self.carried_count(k);
        format!(
            "known={} vials={} flasks={} empty={} running={} greased={} splinted={}",
            self.potions.known.len(),
            carried(ItemKind::Vial),
            carried(ItemKind::PotionFlask),
            carried(ItemKind::EmptyVial),
            if running.is_empty() {
                "none".to_string()
            } else {
                running.join(",")
            },
            self.greased_left(),
            self.is_splinted(),
        )
    }
}

/// The name of a bag of caltrops that lies shaken out.
pub(crate) fn scattered_name() -> String {
    good("caltrops_scattered", &[])
}

pub(crate) fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background::Background;
    use crate::brew::RecipeId;
    use crate::entity::EquipSlot;
    use crate::wound::Wound;
    use std::collections::BTreeSet;

    const ROOM: &[&str] = &[
        "############",
        "#@.........#",
        "#..........#",
        "#..........#",
        "#..........#",
        "############",
    ];

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn world() -> World {
        lit(ROOM)
    }

    fn lit(rows: &[&str]) -> World {
        let mut w = World::from_rows(rows, Background::Thief, 3);
        w.no_wandering = true;
        w.player_mut().dread = 0;
        let bag = w.player_bag().expect("a bag");
        let torch = w
            .spawn_item(ItemKind::Torch, ItemLocation::Container(bag))
            .expect("a torch");
        for slot in [EquipSlot::OffHand, EquipSlot::MainHand] {
            if w.player().equipment[slot.index()].is_none() {
                assert!(w.equip(torch, slot));
                break;
            }
        }
        w.items[torch.0 as usize].lit = true;
        w.refresh_sight();
        w
    }

    fn said(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Seeds the dice of play so that the next two d6 are these.
    fn dice(w: &mut World, want: (i32, i32)) {
        let seed = (0..100_000)
            .find(|s| {
                let mut rng = crate::rng::Rng::new(*s);
                (rng.range(1, 6), rng.range(1, 6)) == want
            })
            .expect("a seed for the dice");
        w.play_rng = crate::rng::Rng::new(seed);
    }

    fn vial(w: &mut World, potion: Potion) -> ItemId {
        let id = w.hand_potion(potion, &mut Vec::new()).expect("a vial");
        assert!(w.carried_items().contains(&id), "{potion:?} on the ground");
        id
    }

    fn drink(w: &mut World, potion: Potion) -> String {
        let id = vial(w, potion);
        said(&w.perform(Action::UseItem(id)))
    }

    fn throw(w: &mut World, id: ItemId, to: GridPos) -> String {
        dice(w, (6, 6));
        said(&w.perform(Action::Potion(PotionAct::Throw(id, to))))
    }

    fn give(w: &mut World, kind: ItemKind) -> ItemId {
        assert!(w.give(kind), "{kind:?}");
        w.best_tool(kind).expect("it is carried").0
    }

    fn foe(w: &mut World, kind: ActorKind, to: GridPos) -> ActorId {
        let id = w.spawn_actor(kind, to).expect("room for it");
        w.actor_mut(id).revealed = true;
        id
    }

    fn break_leg(w: &mut World) {
        w.record_wound(Wound {
            location: Location::Legs,
            severity: Severity::Serious,
            treated: true,
        });
    }

    #[test]
    fn each_potion_has_a_look_of_its_own_in_every_game() {
        assert!(looks() >= Potion::ALL.len() && looks() <= 64);
        let words: BTreeSet<_> = TEXT.looks.iter().map(|l| &l.0).collect();
        assert_eq!(words.len(), looks(), "two looks read the same");
        let mut mending = BTreeSet::new();
        for seed in 0..40 {
            let all: BTreeSet<u8> = Potion::ALL.iter().map(|p| look_of(seed, *p)).collect();
            assert_eq!(all.len(), Potion::ALL.len(), "seed {seed}");
            mending.insert(look_of(seed, Potion::Mending));
        }
        assert!(mending.len() > 12, "the looks hardly change: {mending:?}");
    }

    #[test]
    fn every_line_is_filled_in() {
        for p in Potion::ALL {
            let w = p.words();
            for line in [&w.about, &w.tongue, &w.drink, &w.thrown] {
                assert!(line.ends_with('.'), "{p:?}: {line}");
            }
            let (drunk, thrown) = p.told_plainly();
            for line in [p.about(), drunk, thrown] {
                assert!(!line.contains('{'), "{p:?}: {line}");
            }
            // What lasts says when it is over, and nothing else does.
            let lasts = p.row().turns > 0 && !matches!(p, Potion::Slumber | Potion::Blindness);
            assert_eq!(!w.ends.is_empty(), lasts, "{p:?}");
            assert!(!w.tongue.is_empty());
        }
    }

    #[test]
    fn what_is_in_a_vessel_survives_the_packing() {
        for p in Potion::ALL {
            for draughts in 1..=3 {
                for hunch in [None, Some(true), Some(false)] {
                    let c = Contents {
                        potion: p,
                        draughts,
                        look: 29,
                        hunch,
                    };
                    assert_eq!(Contents::unpack(c.pack()), Some(c));
                }
            }
        }
        assert_eq!(Contents::unpack(0), None);
    }

    #[test]
    fn what_is_found_is_filled_and_nobody_knows_with_what() {
        let mut w = world();
        let mut kinds = BTreeSet::new();
        let mut draughts = BTreeSet::new();
        for i in 0..400 {
            let kind = if i % 2 == 0 {
                ItemKind::Vial
            } else {
                ItemKind::PotionFlask
            };
            let id = w
                .spawn_item(kind, ItemLocation::Ground(at(1 + i % 9, 1 + i % 4)))
                .unwrap();
            let item = w.item(id);
            let c = item.contents().expect("it is full");
            assert!(!item.identified);
            let name = item.display_name();
            assert!(
                !name.contains(c.potion.name()),
                "{name} gives {:?} away",
                c.potion
            );
            assert!(c.potion.row().from <= 1, "{:?} on the first tier", c.potion);
            // The price of an unknown one says nothing either.
            let price = item.vessel_price().unwrap();
            let each = ItemKind::Vial.def().price - 1;
            assert_eq!(
                price,
                each * u32::from(c.draughts) + if kind == ItemKind::Vial { 1 } else { 4 }
            );
            kinds.insert(c.potion);
            draughts.insert(c.draughts);
        }
        assert!(kinds.len() >= 14, "{kinds:?}");
        assert_eq!(draughts.into_iter().collect::<Vec<_>>(), [1, 2, 3]);
    }

    #[test]
    fn drinking_one_names_every_other_of_its_kind() {
        let mut w = world();
        let first = vial(&mut w, Potion::Vigour);
        let second = vial(&mut w, Potion::Vigour);
        let far = w
            .spawn_item(ItemKind::PotionFlask, ItemLocation::Ground(at(9, 4)))
            .unwrap();
        w.set_contents(far, Potion::Vigour, 2);
        let look = w.potion_look(Potion::Vigour);
        for id in [first, second, far] {
            assert!(w.item(id).display_name().contains(look));
        }
        w.player_mut().stamina = 1;
        let heard = said(&w.perform(Action::UseItem(first)));
        assert!(heard.contains("Now you know it"), "{heard}");
        assert!(heard.contains("carrying 1 more"), "{heard}");
        assert_eq!(w.player().stamina, w.player().stamina_max());
        assert_eq!(w.item(first).kind, ItemKind::EmptyVial);
        assert_eq!(w.item(second).display_name(), "vial of vigour");
        assert_eq!(w.item(far).display_name(), "flask of vigour (2 draughts)");
        assert!(w.knows_potion(Potion::Vigour));
        // The second one teaches nothing.
        let heard = said(&w.perform(Action::UseItem(second)));
        assert!(!heard.contains("Now you know it"), "{heard}");
    }

    #[test]
    fn every_potion_can_be_drunk_and_does_what_it_says() {
        for p in Potion::ALL {
            let mut w = world();
            w.player_mut().dread = 6;
            w.player_mut().stamina = 5;
            w.record_wound(Wound {
                location: Location::Arms,
                severity: Severity::Light,
                treated: false,
            });
            let strength = w.player().character.attribute(Attribute::Strength);
            let turn = w.turn();
            let heard = drink(&mut w, p);
            assert!(w.knows_potion(p), "{p:?}");
            assert!(heard.contains(&p.words().drink), "{p:?}: {heard}");
            assert!(w.over.is_none(), "{p:?} killed outright");
            let lasts = !p.words().ends.is_empty();
            assert_eq!(w.under(p), lasts, "{p:?}");
            let player = w.player();
            match p {
                Potion::Mending => assert!(player.health.wounds.is_empty()),
                Potion::Vigour => assert_eq!(player.stamina, player.stamina_max()),
                Potion::OxStrength => assert_eq!(
                    player.character.attribute(Attribute::Strength),
                    strength + 2
                ),
                Potion::Courage => assert_eq!(player.dread, 2),
                Potion::HallowedWater => assert_eq!(player.dread, 3),
                Potion::Purging => assert_eq!(player.stamina, 2),
                Potion::Venom => assert!(player.health.poison.is_some()),
                Potion::Slumber => assert!(w.turn() - turn >= 20, "{}", w.turn() - turn),
                Potion::Blindness => assert!(w.lore.blind_until > w.turn()),
                Potion::Terror => assert!(player.dread > 6),
                Potion::Palsy => assert!(!player.health.numb.is_empty()),
                Potion::BottledFire | Potion::Vitriol => {
                    assert!(
                        player.health.wounds.len() > 1 || heard.contains("wound"),
                        "{heard}"
                    )
                }
                Potion::CaptiveShade => assert!(w.actors().count() > 1),
                _ => {}
            }
        }
    }

    #[test]
    fn what_lasts_wears_off_and_leaves_nothing_behind() {
        for p in Potion::ALL
            .into_iter()
            .filter(|p| !p.words().ends.is_empty())
        {
            let mut w = world();
            let before = w.player().character.clone();
            drink(&mut w, p);
            let mut heard = String::new();
            for _ in 0..p.row().turns * 5 / 4 + 4 {
                heard += &said(&w.perform(Action::Wait));
            }
            assert!(heard.contains(&p.words().ends), "{p:?}: {heard}");
            assert!(!w.under(p));
            assert_eq!(
                w.player().character.attribute(Attribute::Strength),
                before.attribute(Attribute::Strength)
            );
        }
    }

    #[test]
    fn a_second_draught_of_the_ox_adds_time_and_not_strength() {
        let mut w = world();
        let strength = w.player().character.attribute(Attribute::Strength);
        drink(&mut w, Potion::OxStrength);
        for _ in 0..30 {
            w.perform(Action::Wait);
        }
        drink(&mut w, Potion::OxStrength);
        assert_eq!(
            w.player().character.attribute(Attribute::Strength),
            strength + 2
        );
        assert!(w.potion_left(Potion::OxStrength) > 110);
        assert!(w.qa_potions("clean"));
        assert_eq!(
            w.player().character.attribute(Attribute::Strength),
            strength
        );
    }

    #[test]
    fn a_quick_looter_does_five_things_while_others_do_four() {
        let mut w = world();
        let from = w.time();
        for _ in 0..20 {
            w.perform(Action::Wait);
        }
        let usual = w.time() - from;
        assert!(w.qa_potions("drink Quickness"));
        let from = w.time();
        for _ in 0..20 {
            w.perform(Action::Wait);
        }
        assert_eq!((w.time() - from) * 5, usual * 4);
    }

    #[test]
    fn owl_sight_sees_without_a_light() {
        let mut w = world();
        for id in w.lit_carried() {
            w.items[id.0 as usize].lit = false;
        }
        w.refresh_sight();
        assert!(!w.is_visible(at(6, 1)));
        assert!(w.qa_potions("drink OwlSight"));
        assert!(w.is_visible(at(6, 1)));
        assert!(!w.is_visible(at(10, 1)), "it sees no further than it says");
    }

    #[test]
    fn stone_skin_is_armour_and_a_still_heart_fools_the_dead() {
        let mut w = world();
        // A blow that would cut deep is only a scratch.
        let blow = w.player().character.wound_threshold() + w.armour_met(Location::Body) + 1;
        let mut hard = w.clone();
        assert!(hard.qa_potions("drink StoneSkin"));
        for (who, hurt) in [(&mut w, Severity::Serious), (&mut hard, Severity::Light)] {
            who.hurt_player_with(
                blow,
                Location::Body,
                ActorKind::BoneWalker,
                true,
                &mut Vec::new(),
            );
            assert_eq!(who.player().health.wounds[0].severity, hurt);
        }

        let dead = foe(&mut w, ActorKind::BoneWalker, at(8, 3));
        w.actor_mut(dead).mind.state = State::Idle;
        assert!(!w.passes_for_dead(dead));
        assert!(w.qa_potions("drink StillHeart"));
        assert!(w.passes_for_dead(dead));
        for _ in 0..30 {
            w.perform(Action::Wait);
        }
        assert_ne!(w.actor(dead).mind.state, State::Hunting);
        w.actor_mut(dead).hits_taken = 1;
        assert!(!w.passes_for_dead(dead), "it was struck");
        let living = foe(&mut w, ActorKind::RatPack, at(9, 4));
        assert!(!w.passes_for_dead(living));
    }

    #[test]
    fn courage_keeps_dread_off() {
        let mut w = world();
        assert!(w.qa_potions("drink Courage"));
        w.add_dread(5, &mut Vec::new());
        assert_eq!(w.player().dread, 0);
        assert!(w.qa_potions("clean"));
        w.add_dread(5, &mut Vec::new());
        assert!(w.player().dread > 0);
    }

    #[test]
    fn bat_ears_hear_through_walls_and_thistledown_carries_more() {
        let mut w = world();
        let rat = foe(&mut w, ActorKind::RatPack, at(9, 4));
        w.actor_mut(rat).mind.state = State::Idle;
        assert!(!w.heard_through(rat));
        assert!(w.qa_potions("drink BatEars"));
        assert!(w.heard_through(rat));
        w.actor_mut(rat).mind.state = State::Dormant;
        assert!(!w.heard_through(rat), "it does not move");

        let limit = w.carry_limit();
        assert!(w.qa_potions("drink Thistledown"));
        assert_eq!(w.carry_limit(), limit * 3 / 2);
    }

    #[test]
    fn thistledown_keeps_a_plate_up() {
        let mut w = world();
        w.add_trap(TrapKind::Pit, at(2, 1), 1);
        assert!(w.qa_potions("drink Thistledown"));
        let heard = said(&w.perform(Action::Move(crate::Dir8::E)));
        assert!(heard.contains("do not weigh enough"), "{heard}");
        assert_eq!(w.player().pos, at(2, 1));
        assert!(w.traps[0].found && !w.traps[0].sprung);
    }

    #[test]
    fn finding_shows_what_is_hidden() {
        let mut w = world();
        w.add_trap(TrapKind::Pit, at(6, 3), 1);
        let heard = drink(&mut w, Potion::Finding);
        assert!(w.traps[0].found);
        assert!(heard.contains("One hidden thing"), "{heard}");
        let heard = drink(&mut w, Potion::Finding);
        assert!(heard.contains("nothing hidden"), "{heard}");
    }

    #[test]
    fn a_nose_gets_one_try_a_day() {
        let mut w = world();
        let id = vial(&mut w, Potion::Mending);
        let taste = Action::Potion(PotionAct::Taste(id));
        assert!(w.potion_lines(id)[0].live);
        dice(&mut w, (1, 2));
        said(&w.perform(taste.clone()));
        assert!(!w.knows_potion(Potion::Mending));
        assert!(!w.potion_lines(id)[0].live, "a second try the same day");
        let heard = said(&w.perform(taste.clone()));
        assert!(heard.contains("needs a night"), "{heard}");
        w.time += (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS) * TURN;
        w.player_mut().next_time = w.time;
        dice(&mut w, (6, 6));
        let heard = said(&w.perform(taste));
        assert!(w.knows_potion(Potion::Mending), "{heard}");
        // It is still full.
        assert_eq!(w.item(id).display_name(), "vial of mending");
        assert!(!w
            .potion_lines(id)
            .iter()
            .any(|l| matches!(l.act, Action::Potion(PotionAct::Taste(_)))));
    }

    #[test]
    fn a_near_miss_tells_good_from_bad_and_ones_swallow_some() {
        // Which roll is a near miss hangs on the looter's own nose.
        let mut hints = 0;
        for (a, b) in [(1, 2), (1, 3), (2, 2), (2, 3), (3, 3), (3, 4), (4, 4)] {
            let mut w = world();
            let id = vial(&mut w, Potion::Venom);
            dice(&mut w, (a, b));
            let heard = said(&w.perform(Action::Potion(PotionAct::Taste(id))));
            if heard.contains("The smell of it is foul") {
                hints += 1;
                let name = w.item(id).display_name();
                assert!(name.contains("smells foul"), "{name}");
                assert!(!w.knows_potion(Potion::Venom));
                // The next one of the kind smells the same.
                let other = vial(&mut w, Potion::Venom);
                assert!(w.item(other).display_name().contains("smells foul"));
            }
        }
        assert!(hints > 0);

        let mut w = world();
        let id = vial(&mut w, Potion::Venom);
        dice(&mut w, (1, 1));
        w.perform(Action::Potion(PotionAct::Taste(id)));
        assert_eq!(w.item(id).kind, ItemKind::EmptyVial);
        assert!(w.player().health.poison.is_some());
        assert!(w.knows_potion(Potion::Venom));
    }

    #[test]
    fn flasks_and_vials_pour_into_each_other() {
        let mut w = world();
        let flask = give(&mut w, ItemKind::PotionFlask);
        w.set_contents(flask, Potion::Vigour, 2);
        let decant = Action::Potion(PotionAct::Decant(flask));
        let heard = said(&w.perform(decant.clone()));
        assert!(heard.contains("no empty vial"), "{heard}");
        give(&mut w, ItemKind::EmptyVial);
        w.perform(decant);
        assert_eq!(w.item(flask).contents().unwrap().draughts, 1);
        assert_eq!(w.carried_count(ItemKind::EmptyVial), 0);
        assert_eq!(w.carried_draughts(Potion::Vigour), 2);
        let small = w.best_tool(ItemKind::Vial).unwrap().0;
        assert!(!w.item(small).identified, "pouring teaches nothing");

        w.perform(Action::Potion(PotionAct::Fill(small, flask)));
        assert_eq!(w.item(flask).contents().unwrap().draughts, 2);
        assert_eq!(w.carried_count(ItemKind::EmptyVial), 1);
        // Two kinds do not mix, and three draughts are full.
        let other = vial(&mut w, Potion::Venom);
        w.perform(Action::Potion(PotionAct::Fill(other, flask)));
        assert_eq!(w.item(flask).contents().unwrap().draughts, 2);
        for want in [3, 3] {
            let more = vial(&mut w, Potion::Vigour);
            w.perform(Action::Potion(PotionAct::Fill(more, flask)));
            assert_eq!(w.item(flask).contents().unwrap().draughts, want);
        }

        // Drunk to the bottom, it is a flask that can be filled again.
        for _ in 0..3 {
            w.perform(Action::UseItem(flask));
        }
        assert_eq!(w.item(flask).display_name(), "potion flask, empty");
        let heard = said(&w.perform(Action::UseItem(flask)));
        assert!(heard.contains("It is empty"), "{heard}");
        w.perform(Action::Potion(PotionAct::Fill(other, flask)));
        assert_eq!(w.item(flask).contents().unwrap().potion, Potion::Venom);
    }

    #[test]
    fn a_thrown_one_does_its_work_where_it_breaks() {
        for (potion, kind, sign) in [
            (Potion::HallowedWater, ActorKind::BoneWalker, "smokes where"),
            (Potion::Vitriol, ActorKind::BoneWalker, "eats into"),
            (Potion::Blindness, ActorKind::RatPack, "claws at its eyes"),
            (Potion::Terror, ActorKind::RatPack, "turns and runs"),
            (Potion::Palsy, ActorKind::BoneWalker, "joints locked"),
            (Potion::Slumber, ActorKind::RatPack, ""),
            (Potion::BottledFire, ActorKind::RatPack, ""),
            (Potion::CaptiveShade, ActorKind::RatPack, ""),
        ] {
            let mut w = world();
            let id = vial(&mut w, potion);
            let it = foe(&mut w, kind, at(5, 2));
            w.actor_mut(it).mind.state = State::Hunting;
            let heard = throw(&mut w, id, at(5, 2));
            assert!(heard.contains(sign), "{potion:?}: {heard}");
            assert!(heard.contains("breaks"), "{potion:?}: {heard}");
            assert!(w.knows_potion(potion), "{potion:?} was plain to see");
            assert!(!w.carried_items().contains(&id));
            assert_eq!(w.carried_count(ItemKind::EmptyVial), 0, "the glass is gone");
        }
        // One that does nothing to a floor leaves the looter none the wiser.
        let mut w = world();
        let id = vial(&mut w, Potion::OwlSight);
        throw(&mut w, id, at(5, 2));
        assert!(!w.knows_potion(Potion::OwlSight));
        // And there is a limit to an arm.
        let id = vial(&mut w, Potion::Venom);
        let turn = w.turn();
        throw(&mut w, id, at(9, 1));
        assert_eq!(w.turn(), turn);
        assert!(w.carried_items().contains(&id));
    }

    #[test]
    fn venom_goes_on_a_blade_and_vitriol_through_a_lock() {
        let mut w = World::from_rows(&["######", "#@+..#", "######"], Background::Thief, 3);
        w.no_wandering = true;
        let (door, _) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Door)
            .expect("a door");
        w.structures[door.0 as usize].locked = true;
        let acid = vial(&mut w, Potion::Vitriol);
        let line = |w: &World, id| {
            w.potion_lines(id)
                .iter()
                .any(|l| matches!(l.act, Action::Potion(PotionAct::Lock(..))))
        };
        assert!(!line(&w, acid), "nobody knows what it is yet");
        w.learn_potion(Potion::Vitriol, &mut Vec::new());
        assert!(line(&w, acid));
        w.perform(Action::Potion(PotionAct::Lock(acid, door)));
        assert!(!w.structure(door).locked);

        w.learn_potion(Potion::Venom, &mut Vec::new());
        let venom = vial(&mut w, Potion::Venom);
        assert!(w.wielded().0.is_some());
        w.perform(Action::Potion(PotionAct::Coat(venom)));
        assert!(w.brew.venom.as_ref().is_some_and(|v| v.strong));
        assert_eq!(w.item(venom).kind, ItemKind::EmptyVial);
    }

    #[test]
    fn a_recipe_is_only_there_for_whoever_knows_the_draught() {
        let mut w = world();
        let hidden = |w: &World| {
            !w.making_rows()
                .iter()
                .any(|r| r.act == Action::Make(RecipeId::Vigour))
        };
        assert!(hidden(&w));
        w.learn_potion(Potion::Vigour, &mut Vec::new());
        assert!(!hidden(&w));
        for row in &crate::brew::recipes().recipes {
            if let Some(p) = row.potion {
                assert_eq!(row.makes, (ItemKind::Vial, 1), "{p:?}");
                assert!(
                    row.needs.contains(&(ItemKind::EmptyVial, 1)),
                    "{p:?} needs glass"
                );
            }
        }
    }

    #[test]
    fn the_next_looter_starts_from_nothing_with_the_same_looks() {
        let mut w = world();
        drink(&mut w, Potion::OxStrength);
        let lying = w
            .spawn_item(ItemKind::Vial, ItemLocation::Ground(at(4, 4)))
            .unwrap();
        w.set_contents(lying, Potion::OxStrength, 1);
        assert_eq!(w.item(lying).display_name(), "vial of the ox");
        let look = w.potion_look(Potion::OxStrength);
        w.potions_pass_on();
        assert!(!w.knows_potion(Potion::OxStrength));
        assert_eq!(w.potion_look(Potion::OxStrength), look);
        assert_eq!(w.item(lying).display_name(), format!("vial of {look}"));
        assert!(w.potions_running().is_empty());
    }

    #[test]
    fn what_is_known_and_running_is_kept_in_a_save() {
        let mut w = world();
        drink(&mut w, Potion::StoneSkin);
        vial(&mut w, Potion::Terror);
        let dir = std::env::temp_dir().join(format!("dungeon-potions-{}", std::process::id()));
        crate::save::save(&dir, &w).expect("it saves");
        let back = crate::save::load(&dir).expect("it reads back");
        std::fs::remove_dir_all(&dir).expect("the test's own folder");
        assert!(back == w);
        assert!(back.under(Potion::StoneSkin) && back.knows_potion(Potion::StoneSkin));
        assert_eq!(back.carried_draughts(Potion::Terror), 1);
    }

    // ---- the other things of use ---------------------------------------

    #[test]
    fn salts_clear_the_head_and_catch_the_nerve() {
        let mut w = world();
        let salts = give(&mut w, ItemKind::SmellingSalts);
        assert!(!w.goods_label(salts).unwrap().2, "a clear head");
        w.numb(&mut Vec::new());
        assert!(w.goods_label(salts).unwrap().2);
        w.perform(Action::UseItem(salts));
        assert!(w.player().health.numb.is_empty());
        assert_eq!(w.carried_count(ItemKind::SmellingSalts), 0);

        give(&mut w, ItemKind::SmellingSalts);
        let nerve = w.nerve();
        w.player_mut().dread = nerve + 3;
        let heard = said(&w.perform(Action::Wait));
        assert!(heard.contains("already broken the salts"), "{heard}");
        assert_eq!(w.carried_count(ItemKind::SmellingSalts), 0);
        assert_eq!(w.panic_left, 0);
        assert!(w.player().dread < nerve);
    }

    #[test]
    fn a_splint_takes_the_weight_until_the_leg_has_healed() {
        let mut w = world();
        let splint = give(&mut w, ItemKind::Splint);
        assert!(!w.goods_label(splint).unwrap().2);
        break_leg(&mut w);
        assert!(w.walk_percent() > 100);
        assert!(w.goods_label(splint).unwrap().2);
        w.perform(Action::UseItem(splint));
        assert_eq!(w.walk_percent(), 100);
        w.remove_wound(0);
        w.perform(Action::Wait);
        break_leg(&mut w);
        assert!(w.walk_percent() > 100, "a new wound needs a new splint");
    }

    #[test]
    fn a_whetted_edge_bites_for_six_blows() {
        let mut w = world();
        let stone = give(&mut w, ItemKind::Whetstone);
        let blade = w.wielded().0.expect("a weapon in hand");
        assert_eq!(w.whetted(Some(blade)), 0);
        w.perform(Action::UseItem(stone));
        assert_eq!(w.whetted(Some(blade)), 1);
        assert_eq!(w.item(stone).fuel, 4);
        assert!(!w.goods_label(stone).unwrap().2, "it is sharp already");
        let mut events = Vec::new();
        for _ in 0..6 {
            assert_eq!(w.whetted(Some(blade)), 1);
            w.dulls(Some(blade), &mut events);
        }
        assert_eq!(w.whetted(Some(blade)), 0);
        assert!(said(&events).contains("fine edge is gone"));
        for _ in 0..4 {
            w.items[blade.0 as usize].fuel = 0;
            w.perform(Action::UseItem(stone));
        }
        assert_eq!(w.carried_count(ItemKind::Whetstone), 0, "worn through");
    }

    #[test]
    fn caltrops_lame_what_walks_on_them() {
        let mut w = world();
        let bag = give(&mut w, ItemKind::Caltrops);
        w.perform(Action::UseItem(bag));
        assert_eq!(w.carried_count(ItemKind::Caltrops), 0);
        let lying = w.caltrops_at(at(1, 1)).expect("they lie there");
        assert_eq!(w.item(lying).display_name(), "scattered caltrops");
        let mut events = Vec::new();
        let dead = foe(&mut w, ActorKind::Ghoul, at(1, 2));
        let before = w.actor(dead).hits_taken;
        w.treads_on_caltrops(dead, at(1, 1), &mut events);
        assert!(w.actor(dead).hits_taken > before);
        assert!(said(&events).contains("treads on your caltrops"));
        assert_eq!(w.item(lying).fuel, 3);
        // A spirit has no feet.
        let ghost = foe(&mut w, ActorKind::Wraith, at(2, 2));
        w.treads_on_caltrops(ghost, at(1, 1), &mut events);
        assert_eq!(w.item(lying).fuel, 3);
        for _ in 0..3 {
            w.caltrops_wear(lying, &mut events);
        }
        assert!(w.caltrops_at(at(1, 1)).is_none());
    }

    #[test]
    fn a_watch_candle_takes_the_dread_down_and_burns_out() {
        let mut w = world();
        w.player_mut().dread = 5;
        let candle = give(&mut w, ItemKind::WatchCandle);
        assert!(!w.by_a_watch_candle(), "it is in the pack");
        w.perform(Action::UseItem(candle));
        assert!(w.by_a_watch_candle());
        for _ in 0..41 {
            w.perform(Action::Wait);
        }
        assert!(w.player().dread <= 3, "{}", w.player().dread);
        for _ in 0..120 {
            w.perform(Action::Wait);
        }
        assert!(!w.by_a_watch_candle());
        assert!(!w
            .items
            .iter()
            .any(|i| i.kind == ItemKind::WatchCandle
                && matches!(i.location, ItemLocation::Ground(_))));
    }

    #[test]
    fn a_clatter_pot_sends_them_the_wrong_way() {
        // It lies out of sight behind a wall, and gets up for the noise.
        let mut w = lit(&[
            "############",
            "#@.........#",
            "##########.#",
            "#..........#",
            "############",
        ]);
        let pot = give(&mut w, ItemKind::ClatterPot);
        assert_eq!(w.potion_lines(pot).len(), 1);
        let dead = foe(&mut w, ActorKind::BoneWalker, at(3, 3));
        w.actor_mut(dead).mind.state = State::Idle;
        let spot = at(7, 1);
        let heard = said(&w.perform(Action::Potion(PotionAct::Throw(pot, spot))));
        assert!(heard.contains("pot bursts"), "{heard}");
        assert_eq!(w.actor(dead).mind.last_known, Some(spot));
    }

    #[test]
    fn grease_opens_a_stuck_door_and_quiets_a_buckle() {
        let mut w = World::from_rows(&["######", "#@+..#", "######"], Background::Thief, 3);
        w.no_wandering = true;
        let (door, _) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Door)
            .expect("a door");
        w.structures[door.0 as usize].stuck = Stuck::Known;
        let grease = give(&mut w, ItemKind::Grease);
        w.perform(Action::UseItem(grease));
        assert_eq!(w.structure(door).state, OpenState::Open);
        assert_eq!(w.carried_count(ItemKind::Grease), 0);

        let mut w = world();
        let grease = give(&mut w, ItemKind::Grease);
        assert!(!w.goods_label(grease).unwrap().2, "nothing rattles");
        let slot = ItemKind::ChainmailCoat.equip_slots()[0];
        if let Some(old) = w.player().equipment[slot.index()] {
            w.destroy_item(old);
        }
        w.spawn_item(ItemKind::ChainmailCoat, ItemLocation::Equipped(slot))
            .unwrap();
        assert!(w.worn_loud() > 0);
        w.perform(Action::UseItem(grease));
        assert_eq!(w.worn_loud(), 0);
        for _ in 0..301 {
            w.perform(Action::Wait);
        }
        assert!(w.worn_loud() > 0, "it dries out");
    }

    #[test]
    fn chalk_dust_shows_the_seams() {
        let mut w = world();
        w.add_trap(TrapKind::Pit, at(4, 2), 1);
        w.add_trap(TrapKind::Pit, at(9, 4), 1);
        let dust = give(&mut w, ItemKind::ChalkDust);
        let heard = said(&w.perform(Action::UseItem(dust)));
        assert!(heard.contains("one seam"), "{heard}");
        assert!(w.traps[0].found && !w.traps[1].found);
    }
}
