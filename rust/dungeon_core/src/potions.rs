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

/// Goes with the looter. The next one keeps the seed and nothing else.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Potions {
    /// What deals the looks out.
    seed: u64,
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

impl Potions {
    pub(crate) fn new(seed: u64) -> Self {
        Self {
            seed,
            ..Default::default()
        }
    }

    /// The look of a potion in this game. Ranked by a hash, so that each
    /// has its own.
    fn look(&self, potion: Potion) -> u8 {
        let mut order: Vec<(u64, u8)> = (0..looks() as u8)
            .map(|l| (stir(self.seed ^ stir(u64::from(l) + 1)), l))
            .collect();
        order.sort_unstable();
        order[potion as usize % order.len()].1
    }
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

/// One line of the potions page of the encyclopedia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PotionLine {
    pub potion: Potion,
    pub look: u8,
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
            look: self.potions.look(potion),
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
        &TEXT.looks[self.potions.look(potion) as usize].0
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
        self.potions = Potions::new(self.potions.seed);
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
                false,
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
    /// NAME", "drink NAME", "all" for a vial of every kind.
    pub fn qa_potions(&mut self, what: &str) -> bool {
        let mut words = what.split_whitespace();
        let (verb, name) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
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
