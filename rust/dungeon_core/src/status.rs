//! The state of the looter as a row of icons: every wound, sickness,
//! mood, place and spell that helps or hinders them now, with what it is,
//! what it does to the rules and how it ends.
//!
//! This module decides nothing. It reads the live state and the live
//! numbers, and fills in the words of `data/text/status.ron`. A new rule
//! that changes what the looter can do gets a [`Status`] here, a row of
//! words there and a picture in `tools/art/status.py`; the tests below
//! fail when any of the three is missing.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::actor::ActorId;
use crate::carry::Burden;
use crate::dread::Fear;
use crate::light::DIM_LIGHT;
use crate::potions::Potion;
use crate::rite::{rites, Refuse, RiteId};
use crate::ritual::Ritual;
use crate::road::Weather;
use crate::rules::Attribute;
use crate::spells::Spell;
use crate::task::Pace;
use crate::trap::TrapKind;
use crate::world::World;
use crate::wound::{self, Severity};

/// Whether a state helps the looter, hinders them, or cuts both ways.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tone {
    Good,
    Bad,
    Plain,
}

macro_rules! statuses {
    ($($name:ident $id:literal $tone:ident,)*) => {
        /// Everything that has an icon, in the order of the frames of
        /// `ui/status.png`. The icons are shown worst first.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Status { $($name,)* }

        impl Status {
            pub const ALL: &'static [Status] = &[$(Status::$name,)*];

            /// Its key in `data/text/status.ron` and `tools/art/status.py`.
            pub fn id(self) -> &'static str {
                match self { $(Status::$name => $id,)* }
            }

            /// Its name in `data/text/status.ron`. Empty for one that goes
            /// by the name of its spell or rite.
            pub fn name(self) -> &'static str {
                words().rows.get(self.id()).map_or("", |row| row.name.as_str())
            }

            pub fn tone(self) -> Tone {
                match self { $(Status::$name => Tone::$tone,)* }
            }
        }
    };
}

statuses! {
    // What will kill the looter first.
    Dying "dying" Bad,
    Bleeding "bleeding" Bad,
    Panic "panic" Bad,
    Paralysed "paralysed" Bad,
    Held "held" Bad,
    InGas "in_gas" Bad,
    Dizzy "dizzy" Bad,
    StrongPoison "strong_poison" Bad,
    Poisoned "poisoned" Bad,
    // The body.
    SeriousWound "serious_wound" Bad,
    LightWound "light_wound" Bad,
    PulledBack "pulled_back" Bad,
    Exhausted "exhausted" Bad,
    Numb "numb" Bad,
    Blinded "blinded" Bad,
    // The place.
    InTheDark "in_the_dark" Bad,
    DimLight "dim_light" Bad,
    Darkened "darkened" Bad,
    InAPit "in_a_pit" Bad,
    Outnumbered "outnumbered" Bad,
    OffBalance "off_balance" Bad,
    ShieldBroken "shield_broken" Bad,
    HeavyBlood "heavy_blood" Bad,
    // The load, the belly and the long ills.
    Pinned "pinned" Bad,
    Overloaded "overloaded" Bad,
    Burdened "burdened" Bad,
    BladeHunger "blade_hunger" Bad,
    Haunted "haunted" Bad,
    Shaken "shaken" Bad,
    Hungry "hungry" Bad,
    Thirsty "thirsty" Bad,
    Miserable "miserable" Bad,
    LowMood "low_mood" Bad,
    SoreHead "sore_head" Bad,
    Tipsy "tipsy" Bad,
    Sick "sick" Bad,
    SporeLung "spore_lung" Bad,
    Drained "drained" Bad,
    BreathGiven "breath_given" Bad,
    Chilled "chilled" Bad,
    Cold "cold" Bad,
    Freezing "freezing" Bad,
    Weakened "weakened" Bad,
    StrengthOwed "strength_owed" Bad,
    Cursed "cursed" Bad,
    Awaited "awaited" Bad,
    SunShy "sun_shy" Bad,
    Scarred "scarred" Bad,
    NerveLost "nerve_lost" Bad,
    // What cuts both ways.
    Marked "marked" Plain,
    Fog "fog" Plain,
    Rain "rain" Plain,
    Wind "wind" Plain,
    Sneaking "sneaking" Plain,
    Running "running" Plain,
    Careful "careful" Plain,
    Hasty "hasty" Plain,
    ForceWall "force_wall" Plain,
    BorrowedEyes "borrowed_eyes" Plain,
    Mistform "mistform" Plain,
    // What helps.
    Guarding "guarding" Good,
    TheStep "the_step" Good,
    Cheerful "cheerful" Good,
    GoodMood "good_mood" Good,
    Blessed "blessed" Good,
    SpellShield "spell_shield" Good,
    Ironblood "ironblood" Good,
    BloodMirror "blood_mirror" Good,
    BloodPact "blood_pact" Good,
    LastService "last_service" Good,
    BorrowedStrength "borrowed_strength" Good,
    Shroud "shroud" Good,
    DeadShroud "dead_shroud" Good,
    CorpseLight "corpse_light" Good,
    LightOrb "light_orb" Good,
    GraveSight "grave_sight" Good,
    RedSight "red_sight" Good,
    Scrying "scrying" Good,
    NoMark "no_mark" Good,
    Footsteps "footsteps" Good,
    CalledBones "called_bones" Good,
    BoundRisen "bound_risen" Good,
    RaisedDead "raised_dead" Good,
    Pallbearers "pallbearers" Good,
    GhostSalt "ghost_salt" Good,
    BreathStilled "breath_stilled" Good,
    // What is drunk, rubbed on or tied up.
    Vigour "vigour" Good,
    OxStrength "ox_strength" Good,
    Quickness "quickness" Good,
    StoneSkin "stone_skin" Good,
    OwlSight "owl_sight" Good,
    StillHeart "still_heart" Good,
    Courage "courage" Good,
    BatEars "bat_ears" Good,
    Thistledown "thistledown" Good,
    FireWard "fire_ward" Good,
    ClearBreath "clear_breath" Good,
    Greased "greased" Good,
    Splinted "splinted" Good,
}

/// One icon with everything there is to say about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusCard {
    pub status: Status,
    pub name: String,
    /// What it is.
    pub about: String,
    /// What it does to the rules, a line each.
    pub effects: Vec<String>,
    /// How it ends.
    pub ends: String,
    /// Turns it has left, when that is known.
    pub left: Option<u64>,
    /// How many of it there are: wounds, marks, charges.
    pub count: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Headings {
    pub title: String,
    pub none: String,
    pub good: String,
    pub bad: String,
    pub plain: String,
    pub ends: String,
    pub left: String,
    pub last_turn: String,
    /// Under a single card.
    pub hint: String,
    /// Under the whole list.
    pub controls: String,
    pub pages: String,
    pub more: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    name: String,
    about: String,
    effects: Vec<String>,
    ends: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    headings: Headings,
    rows: BTreeMap<String, Row>,
}

fn words() -> &'static Words {
    static WORDS: OnceLock<Words> = OnceLock::new();
    WORDS.get_or_init(|| {
        ron::from_str(include_str!("../../../data/text/status.ron")).expect("data/text/status.ron")
    })
}

pub fn headings() -> &'static Headings {
    &words().headings
}

/// What fills the slots of one row.
#[derive(Default)]
struct Slots {
    values: Vec<(&'static str, String)>,
    left: Option<u64>,
    count: Option<u32>,
    name: Option<&'static str>,
}

impl Slots {
    fn set(mut self, key: &'static str, value: impl ToString) -> Self {
        self.values.push((key, value.to_string()));
        self
    }

    /// Sets a slot, and with it the flag of the same name, only if it
    /// has something in it.
    fn maybe(self, key: &'static str, value: Option<impl ToString>) -> Self {
        match value {
            Some(v) => self.set(key, v),
            None => self,
        }
    }

    /// A signed number, as the log writes a modifier.
    fn signed(self, key: &'static str, value: i32) -> Self {
        self.set(key, format!("{value:+}"))
    }

    fn flag(self, key: &'static str, on: bool) -> Self {
        if on {
            self.set(key, "")
        } else {
            self
        }
    }

    fn left(mut self, turns: u64) -> Self {
        self.left = Some(turns);
        self
    }

    fn count(mut self, n: u32) -> Self {
        self.count = Some(n);
        self
    }

    fn named(mut self, name: &'static str) -> Self {
        self.name = Some(name);
        self
    }

    /// A line with its slots filled, or nothing when it waits for a flag
    /// that is not set.
    fn fill(&self, line: &str) -> Option<String> {
        let mut line = line;
        if let Some(rest) = line.strip_prefix("{?") {
            let (flag, text) = rest.split_once('}')?;
            if !self.values.iter().any(|(k, _)| *k == flag) {
                return None;
            }
            line = text;
        }
        let mut out = crate::text::fill(line);
        for (key, value) in &self.values {
            out = out.replace(&format!("{{{key}}}"), value);
        }
        Some(out)
    }

    fn card(self, status: Status) -> StatusCard {
        let row = &words().rows[status.id()];
        StatusCard {
            status,
            name: match self.name {
                Some(name) => name.to_string(),
                None => self.fill(&row.name).unwrap_or_default(),
            },
            about: self.fill(&row.about).unwrap_or_default(),
            effects: row.effects.iter().filter_map(|l| self.fill(l)).collect(),
            ends: row
                .ends
                .iter()
                .filter_map(|l| self.fill(l))
                .collect::<Vec<_>>()
                .join(" "),
            left: self.left,
            count: self.count,
        }
    }
}

impl StatusCard {
    /// Turns left in full: "120 turns left (20 min)."
    pub fn time_left(&self) -> Option<String> {
        let h = headings();
        Some(match self.left? {
            0 | 1 => h.last_turn.clone(),
            n => h
                .left
                .replace("{turns}", &n.to_string())
                .replace("{time}", &crate::road::duration(n)),
        })
    }

    /// The few letters in the corner of the icon: turns left, hours or
    /// days when they are many, or else how many of it there are.
    pub fn badge(&self) -> String {
        const DAY: u64 = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;
        const HOUR: u64 = DAY / 24;
        match (self.left, self.count) {
            (Some(n), _) if n >= DAY => format!("{}d", n / DAY),
            (Some(n), _) if n >= 1000 => format!("{}h", n / HOUR),
            (Some(n), _) => n.to_string(),
            (None, Some(n)) if n > 1 => n.to_string(),
            _ => String::new(),
        }
    }
}

/// How the looter goes about on the map. It is a choice of the player's
/// that the front end keeps: the world only sees each step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stride {
    #[default]
    Walk,
    Sneak,
    Run,
}

impl World {
    /// Everything that helps or hinders the looter now, worst first.
    pub fn statuses(&self, stride: Stride) -> Vec<StatusCard> {
        let mut found: Vec<(Status, Slots)> = Vec::new();
        self.body_statuses(&mut found);
        self.mind_statuses(&mut found);
        self.place_statuses(&mut found);
        self.stance_statuses(stride, &mut found);
        self.magic_statuses(&mut found);
        self.potion_statuses(&mut found);
        let mut cards: Vec<StatusCard> = found.into_iter().map(|(s, w)| w.card(s)).collect();
        cards.sort_by_key(|c| c.status as usize);
        cards
    }

    fn wound_slots(&self, severity: Severity) -> Option<Slots> {
        let health = &self.player().health;
        let these: Vec<_> = health
            .wounds
            .iter()
            .filter(|w| w.severity == severity)
            .collect();
        if these.is_empty() {
            return None;
        }
        let places: Vec<String> = these
            .iter()
            .map(|w| {
                let dressed = if w.treated { " (dressed)" } else { "" };
                format!("{}{dressed}", w.location.name())
            })
            .collect();
        let penalty: i32 = these.iter().map(|w| w.penalty()).sum();
        Some(
            Slots::default()
                .count(these.len() as u32)
                .set("where", places.join(", "))
                .maybe("penalty", (penalty > 0).then(|| format!("{:+}", -penalty)))
                .flag("dressed", penalty == 0)
                .flag("open", these.iter().any(|w| !w.treated))
                .maybe(
                    "heals",
                    self.next_recovery(severity).map(crate::road::clock),
                ),
        )
    }

    fn body_statuses(&self, found: &mut Vec<(Status, Slots)>) {
        let p = self.player();
        let health = &p.health;
        let mut add = |s: Status, w: Slots| found.push((s, w));
        let new = Slots::default;

        if let Some(w) = self.wound_slots(Severity::Light) {
            add(Status::LightWound, w);
        }
        if let Some(w) = self.wound_slots(Severity::Serious) {
            let walk = self.walk_percent();
            let slow = walk > 100 && !health.is_down();
            add(
                Status::SeriousWound,
                w.maybe("walk", slow.then_some(walk))
                    .set("days", wound::serious_days()),
            );
        }
        if let Some(left) = health.dying {
            add(Status::Dying, new().left(left.into()));
        } else if health.is_bleeding() && self.iron_armour() == 0 {
            add(
                Status::Bleeding,
                new()
                    .set("every", wound::BLEED_STAMINA_TURNS)
                    .set("wound", wound::BLEED_WOUND_TURNS),
            );
        }
        if health.stabilised {
            add(Status::PulledBack, new());
        }
        if health.scars > 0 {
            add(
                Status::Scarred,
                new()
                    .count(health.scars.into())
                    .signed("n", -i32::from(health.scars)),
            );
        }

        let food = crate::provisions::rules();
        if health.hungry {
            add(
                Status::Hungry,
                new()
                    .count(self.larder().hunger.into())
                    .set("after", food.starve_after),
            );
        }
        let thirst = p.character.thirst();
        if thirst > 0 {
            add(
                Status::Thirsty,
                new()
                    .count(self.larder().thirst.into())
                    .signed("n", -i32::from(thirst))
                    .set("most", food.most_thirst)
                    .set("after", food.parch_after),
            );
        }

        if let Some(poison) = health.poison {
            let (status, every) = if poison.strong {
                (Status::StrongPoison, crate::roster::STRONG_EVERY)
            } else {
                (Status::Poisoned, crate::roster::WEAK_EVERY)
            };
            add(status, new().left(poison.left.into()).set("every", every));
        }
        if health.paralysed > 0 {
            add(Status::Paralysed, new().left(health.paralysed.into()));
        }
        if let Some(last) = health.numb.iter().max() {
            let each = i32::from(crate::roster::NUMB_AGILITY);
            let was = health
                .agility_was
                .unwrap_or_else(|| p.character.attribute(Attribute::Agility));
            let lost = i32::from(was) - i32::from(p.character.attribute(Attribute::Agility));
            add(
                Status::Numb,
                new()
                    .left((*last).into())
                    .signed("n", -lost)
                    .set("each", each),
            );
        }
        if health.spore_lung {
            add(
                Status::SporeLung,
                new()
                    .set("pool", crate::roster::SPORE_POOL)
                    .set("noise", crate::roster::SPORE_NOISE),
            );
        }
        let lore = self.lore();
        let weak = lore.weak_until > self.turn();
        if weak {
            add(
                Status::Weakened,
                new()
                    .left(lore.weak_until - self.turn())
                    .set("n", lore.weak_pool),
            );
        }
        let lost = (health.pool_lost - if weak { lore.weak_pool } else { 0 }).max(0);
        if health.diseased || lost > 0 {
            add(
                Status::Sick,
                new().set("lost", lost).flag("worse", health.diseased),
            );
        }
        if health.drained > 0 {
            add(Status::Drained, new().set("n", health.drained));
        }
        if health.breath_given > 0 {
            add(Status::BreathGiven, new().set("n", health.breath_given));
        }
        if health.chilled > 0 {
            let n = i32::from(health.chilled);
            add(Status::Chilled, new().set("pool", 2 * n).signed("n", -n));
        }
        if self.is_freezing() {
            add(Status::Freezing, new());
        } else if self.is_cold() {
            add(Status::Cold, new());
        }
        if health.sore_head {
            let left = self.camp().sore_until.saturating_sub(self.turn());
            add(Status::SoreHead, new().left(left));
        }
        if p.character.tipsy() {
            let left = self.brewing().tipsy_until.saturating_sub(self.turn());
            add(Status::Tipsy, new().left(left));
        }
        let starved = self.blade_hunger();
        if starved > 0 {
            add(Status::BladeHunger, new().set("n", starved));
        }
        if p.stamina <= 0 && !health.is_down() {
            add(Status::Exhausted, new());
        }
        let burden = self.burden();
        let status = match burden {
            Burden::Unburdened => None,
            Burden::Burdened => Some(Status::Burdened),
            Burden::Overloaded => Some(Status::Overloaded),
            Burden::Pinned => Some(Status::Pinned),
        };
        if let Some(status) = status {
            add(
                status,
                new()
                    .signed("n", -burden.penalty())
                    .set("step", burden.step_percent())
                    .set("haul", crate::carry::HAUL_STEPS),
            );
        }
    }

    fn mind_statuses(&self, found: &mut Vec<(Status, Slots)>) {
        let mut add = |s: Status, w: Slots| found.push((s, w));
        let new = Slots::default;
        let ch = &self.player().character;

        let strong = crate::provisions::rules().mood.strong;
        let mood = match self.mood() {
            0 => None,
            n if n <= -strong => Some(Status::Miserable),
            n if n < 0 => Some(Status::LowMood),
            n if n < strong => Some(Status::GoodMood),
            _ => Some(Status::Cheerful),
        };
        if let Some(status) = mood {
            add(
                status,
                new()
                    .signed("score", self.mood().into())
                    .signed("n", ch.mood_check().into()),
            );
        }
        if self.panicking() > 0 {
            add(Status::Panic, new().left(self.panicking().into()));
        }
        match self.fear() {
            Fear::Steady => {}
            Fear::Shaken => add(Status::Shaken, new()),
            Fear::Haunted => add(Status::Haunted, new()),
        }
        if self.nerve_lost > 0 {
            add(
                Status::NerveLost,
                new()
                    .count(self.nerve_lost.into())
                    .signed("n", -i32::from(self.nerve_lost)),
            );
        }
        let lore = self.lore();
        if lore.blessed {
            add(
                Status::Blessed,
                new().set("n", crate::testament::rules().blessing_eases),
            );
        }
        if !lore.cursed.is_empty() {
            let skills: Vec<&str> = lore.cursed.iter().map(|s| s.name()).collect();
            add(
                Status::Cursed,
                new()
                    .count(skills.len() as u32)
                    .set("skills", skills.join(", ")),
            );
        }
        let quest = &crate::leads::rules().vergevil;
        if self.is_awaited() {
            add(
                Status::Awaited,
                new()
                    .set("dread", quest.awaited_dread)
                    .set("mood", quest.awaited_mood),
            );
        }
        if self.knows_the_step() {
            add(Status::TheStep, new().signed("n", quest.step));
        }
        if self.blinded() {
            add(Status::Blinded, new().left(lore.blind_until - self.turn()));
        }
        if let Some(rung) = self.mark_rung() {
            let refuse = self.mark_refusal();
            let prices = self.mark_surcharge();
            add(
                Status::Marked,
                new()
                    .count(self.sorcerer_marks().into())
                    .set("sign", &rung.sign)
                    .maybe("prices", (prices > 0).then_some(prices))
                    .flag("hired", refuse == Refuse::Hired)
                    .flag("most", refuse == Refuse::Most)
                    .flag("all", refuse == Refuse::All)
                    .maybe("ignored", (rung.ignored > 0).then_some(rung.ignored)),
            );
        }
        if ch.sun_shy() {
            add(Status::SunShy, new());
        }
    }

    fn place_statuses(&self, found: &mut Vec<(Status, Slots)>) {
        let mut add = |s: Status, w: Slots| found.push((s, w));
        let new = Slots::default;
        let here = self.player().pos;

        // The blind do not see the dark: one -3 covers both.
        match self.sight().brightness(here) {
            _ if self.blinded() => {}
            0 => add(
                Status::InTheDark,
                new()
                    .flag("unlit", self.carried_light().is_none())
                    .flag("below", !self.is_open_sky(here.level))
                    .set("every", crate::dread::DARK_EVERY),
            ),
            b if b <= DIM_LIGHT => add(Status::DimLight, new()),
            _ => {}
        }
        if self.darkened() {
            let left = self.sorcery().dark_until - self.turn();
            add(Status::Darkened, new().left(left));
        }
        if self.in_pit() {
            add(Status::InAPit, new());
        }
        if let Some(holder) = self.held_by() {
            add(Status::Held, new().set("holder", self.actor_name(holder)));
        }
        if let Some((gas, until)) = self.gas_here() {
            let left = until.saturating_sub(self.turn());
            add(
                Status::InGas,
                new()
                    .left(left)
                    .set("gas", gas.name())
                    .set("turns", left)
                    .flag("choking", gas == TrapKind::ChokingGas)
                    .flag("sleeping", gas == TrapKind::SleepingGas)
                    .flag("panic", gas == TrapKind::PanicGas),
            );
        }
        let road = crate::road::rules();
        match self.weather_here() {
            None | Some(Weather::Clear) => {}
            Some(Weather::Fog) => add(
                Status::Fog,
                new()
                    .set("sight", road.fog_sight)
                    .signed("trail", road.fog_trail),
            ),
            Some(Weather::Rain) => add(Status::Rain, new().set("dig", road.rain_dig_percent)),
            Some(Weather::Wind) => add(Status::Wind, new().set("burn", road.wind_torch_percent)),
        }
    }

    fn stance_statuses(&self, stride: Stride, found: &mut Vec<(Status, Slots)>) {
        let mut add = |s: Status, w: Slots| found.push((s, w));
        let new = Slots::default;
        let p = self.player();
        match stride {
            Stride::Walk => {}
            Stride::Sneak => {
                use crate::action::cost;
                let step = if self.perk(crate::perk::Perk::SoftStep) {
                    cost::SNEAK_SOFT
                } else {
                    cost::SNEAK
                };
                add(Status::Sneaking, new().set("step", step * 100 / cost::STEP));
            }
            Stride::Run => add(Status::Running, new()),
        }
        if p.guarding {
            add(Status::Guarding, new());
        }
        if p.fumbled {
            add(Status::OffBalance, new());
        }
        let foes = self.adjacent_enemies().len() as i32;
        if foes > 1 {
            add(
                Status::Outnumbered,
                new()
                    .count(foes as u32)
                    .set("foes", foes)
                    .signed("n", -2 * (foes - 1)),
            );
        }
        match self.chosen_pace() {
            Pace::Usual => {}
            Pace::Careful => add(Status::Careful, new()),
            Pace::Hasty => add(Status::Hasty, new()),
        }
    }

    /// What a draught is doing, and what is rubbed on or tied up.
    fn potion_statuses(&self, found: &mut Vec<(Status, Slots)>) {
        for (potion, left) in self.potions_running() {
            let status = match potion {
                Potion::Vigour => Status::Vigour,
                Potion::OxStrength => Status::OxStrength,
                Potion::Quickness => Status::Quickness,
                Potion::StoneSkin => Status::StoneSkin,
                Potion::OwlSight => Status::OwlSight,
                Potion::StillHeart => Status::StillHeart,
                Potion::Courage => Status::Courage,
                Potion::BatEars => Status::BatEars,
                Potion::Thistledown => Status::Thistledown,
                Potion::FireWard => Status::FireWard,
                Potion::ClearBreath => Status::ClearBreath,
                // The others are over as soon as they are down.
                _ => continue,
            };
            let amount = potion.row().amount;
            found.push((status, Slots::default().left(left).set("amount", amount)));
        }
        if self.greased_left() > 0 {
            found.push((Status::Greased, Slots::default().left(self.greased_left())));
        }
        if self.is_splinted() {
            found.push((Status::Splinted, Slots::default()));
        }
    }

    fn magic_statuses(&self, found: &mut Vec<(Status, Slots)>) {
        let now = self.turn();
        let new = Slots::default;
        // Adds a state that runs until a turn, if it still runs.
        let mut until = |s: Status, turn: u64, w: Slots| {
            if turn > now {
                found.push((s, w.left(turn - now)));
            }
        };
        let living = |pair: Option<(ActorId, u64)>| {
            pair.filter(|(id, _)| self.actor(*id).alive)
                .map_or(0, |(_, turn)| turn)
        };
        let (sorcery, later, arcane, blood) =
            (self.sorcery(), self.later(), self.arcane(), self.blood());
        let r = rites();

        until(
            Status::CorpseLight,
            sorcery.light_until,
            new()
                .named(RiteId::CorpseLight.name())
                .set("radius", r.light_radius),
        );
        until(
            Status::LightOrb,
            arcane.orb_until,
            new()
                .named(Spell::WizardLightOrb.name())
                .set("radius", crate::arcane::orb_reach()),
        );
        until(
            Status::Shroud,
            later.shroud_until,
            new().named(RiteId::Shroud.name()),
        );
        until(
            Status::GraveSight,
            later.grave_until,
            new()
                .named(RiteId::GraveSight.name())
                .set("reach", r.grave_reach),
        );
        until(
            Status::RedSight,
            sorcery.red_until,
            new()
                .named(RiteId::RedSight.name())
                .set("reach", self.red_reach()),
        );
        until(
            Status::Scrying,
            self.scry_until(),
            new()
                .named(Ritual::BloodScrying.name())
                .set("reach", self.scrying_reach()),
        );
        until(
            Status::BorrowedStrength,
            later.strong_until,
            new()
                .named(RiteId::BorrowedStrength.name())
                .signed("n", later.strength)
                .maybe("owed", later.weak_owed.then_some(r.strength_lent)),
        );
        until(
            Status::Mistform,
            arcane.mist_until,
            new().named(Spell::Mistform.name()),
        );
        until(
            Status::NoMark,
            self.no_mark_until(),
            new()
                .named(Spell::LeaveNoMark.name())
                .signed("n", crate::leads::rules().elven.no_mark_stealth),
        );
        until(Status::Dizzy, arcane.dizzy_until(), new());
        until(
            Status::ForceWall,
            arcane.wall_until,
            new().named(Spell::WallOfForce.name()),
        );
        until(
            Status::Footsteps,
            arcane.footsteps.as_ref().map_or(0, |f| f.until),
            new().named(Spell::PhantomFootsteps.name()),
        );
        until(
            Status::ShieldBroken,
            arcane.penalty_until(),
            new().signed("n", self.arcane_defence()),
        );
        let stiff = self.iron_penalty();
        until(
            Status::Ironblood,
            blood.iron_until,
            new()
                .named(Spell::Ironblood.name())
                .set("armour", self.iron_armour())
                .maybe("n", (stiff > 0).then(|| format!("{:+}", -stiff))),
        );
        until(Status::HeavyBlood, blood.heavy_until(), new());
        let mirrored = living(blood.mirror);
        until(
            Status::BloodMirror,
            mirrored,
            new()
                .named(Spell::BloodMirror.name())
                .maybe(
                    "foe",
                    blood
                        .mirror
                        .map(|(id, _)| format!("the {}", self.actor_name(id))),
                )
                .set("reach", crate::blood::mirror_reach()),
        );
        until(
            Status::CalledBones,
            living(later.called),
            new().named(RiteId::CallTheBones.name()),
        );
        until(
            Status::BoundRisen,
            living(sorcery.bound_dead),
            new().named(RiteId::BindTheRisen.name()),
        );
        until(Status::GhostSalt, self.brewing().salted_until, new());
        until(
            Status::BreathStilled,
            self.story().breath_stilled_until,
            new(),
        );

        // One icon for the raised dead however many there are, with the
        // time of the first to lie down.
        let timers = self.necro_timers();
        for (spell, status) in [
            (Spell::ShroudOfTheDead, Status::DeadShroud),
            (Spell::Pallbearers, Status::Pallbearers),
            (Spell::LastService, Status::LastService),
            (Spell::BorrowedEyes, Status::BorrowedEyes),
            (Spell::RaiseDead, Status::RaisedDead),
        ] {
            let first = timers.iter().filter(|(s, _)| *s == spell).map(|(_, t)| *t);
            until(status, first.min().unwrap_or(0), new().named(spell.name()));
        }

        if arcane.shield > 0 {
            found.push((
                Status::SpellShield,
                new()
                    .named(Spell::SpellShield.name())
                    .count(arcane.shield.into())
                    .set("n", arcane.shield),
            ));
        }
        if self.blood_pact() {
            found.push((Status::BloodPact, new().named(Ritual::BloodPact.name())));
        }
        if later.weak {
            found.push((Status::StrengthOwed, new().signed("n", later.strength)));
        }
    }

    /// For the test scripts: puts many states on the looter at once.
    /// "body weak" and "body strong" are the ills of the body and the mind
    /// in their two degrees, "magic" every spell and rite that runs for a
    /// while (it needs a free cell on either side), "potions" every draught
    /// that does, "mood N" sets the
    /// score, and "clean" takes the ills of the body and the mind away.
    #[doc(hidden)]
    pub fn qa_statuses(&mut self, what: &str) -> bool {
        use crate::wound::{Location, Wound};
        let now = self.turn();
        if let Some(score) = what.strip_prefix("mood ") {
            let Ok(score) = score.trim().parse() else {
                return false;
            };
            self.meetings.mood = score;
            self.refresh_mood();
            return true;
        }
        match what {
            "clean" => {
                self.qa_awaited(false);
                while !self.player().health.wounds.is_empty() {
                    self.remove_wound(0);
                }
                self.panic_left = 0;
                self.nerve_lost = 0;
                self.lore.blessed = false;
                self.lore.cursed.clear();
                self.lore.weak_until = 0;
                self.lore.weak_pool = 0;
                self.lore.blind_until = 0;
                self.larder.hunger = 0;
                self.qa_blade_hunger(0);
                self.larder.thirst = 0;
                self.sorcery.marks = 0;
                self.sorcery.dark_until = 0;
                self.pace = Pace::Usual;
                let p = self.player_mut();
                p.health = Default::default();
                p.dread = 0;
                p.guarding = false;
                p.fumbled = false;
                p.character.set_tipsy(false);
                p.character.set_sun_shy(false);
                p.character.set_thirst(0);
                p.character.set_fear(0);
                p.stamina = p.stamina_max();
                self.qa_cold(0);
                self.meetings.mood = 0;
                self.refresh_mood();
            }
            "body weak" | "body strong" => {
                let strong = what == "body strong";
                self.qa_awaited(true);
                for (location, severity) in [
                    (Location::Body, Severity::Serious),
                    (Location::Head, Severity::Light),
                ] {
                    self.record_wound(Wound {
                        location,
                        severity,
                        treated: false,
                    });
                }
                self.larder.hunger = 1;
                self.qa_blade_hunger(2);
                self.larder.thirst = 2;
                // A panic runs off by itself, and lays down any work in hand.
                self.panic_left = if strong { 4 } else { 0 };
                self.nerve_lost = 1;
                self.sorcery.marks = if strong { 6 } else { 1 };
                self.sorcery.dark_until = now + 60;
                self.lore.weak_until = now + 200;
                self.lore.weak_pool = 4;
                self.lore.blessed = true;
                self.lore.cursed = vec![crate::rules::Skill::Lore];
                self.pace = if strong { Pace::Hasty } else { Pace::Careful };
                self.camp.sore_until = now + 300;
                self.brew.tipsy_until = now + 100;
                self.qa_cold(if strong { 2 } else { 1 });
                let half = (self.nerve() + 1) / 2;
                let p = self.player_mut();
                p.stamina = 0;
                p.dread = if strong { 2 * half } else { half };
                p.guarding = true;
                p.fumbled = true;
                p.character.set_tipsy(true);
                p.character.set_sun_shy(true);
                p.character.set_thirst(2);
                let h = &mut p.health;
                h.stabilised = true;
                h.scars = 1;
                h.hungry = true;
                h.diseased = strong;
                h.pool_lost = 6;
                h.sore_head = true;
                h.spore_lung = true;
                h.drained = 2;
                h.breath_given = 1;
                h.chilled = 1;
                h.paralysed = 3;
                h.numb = vec![20, 50];
                h.agility_was = Some(5);
                h.poison = Some(crate::roster::Poison {
                    strong,
                    left: 80,
                    clock: 0,
                });
            }
            "potions" => {
                for p in Potion::ALL {
                    if p.row().turns > 0 && !p.row().foul {
                        self.qa_potions(&format!("drink {p:?}"));
                    }
                }
                self.qa_potions("grease");
                self.record_wound(Wound {
                    location: Location::Legs,
                    severity: Severity::Serious,
                    treated: true,
                });
                self.qa_potions("splint");
            }
            "magic" => {
                let at = self.player().pos;
                let mut beside = [1, -1]
                    .into_iter()
                    .filter_map(|x| self.spawn_actor(crate::ActorKind::RatPack, at.offset(x, 0)));
                let (Some(one), Some(two)) = (beside.next(), beside.next()) else {
                    return false;
                };
                drop(beside);
                for id in [one, two] {
                    self.actor_mut(id).mind.state = crate::ai::State::Hunting;
                }
                self.actor_mut(one).grabbing = true;
                self.sorcery.light_until = now + 900;
                self.sorcery.red_until = now + 50;
                self.sorcery.bound_dead = Some((one, now + 8640));
                self.later.shroud_until = now + 60;
                self.later.grave_until = now + 20;
                self.later.strong_until = now + 200;
                self.later.strength = 2;
                self.later.weak_owed = true;
                self.later.called = Some((two, now + 100));
                self.rituals.bag.pact = true;
                self.rituals.bag.qa_scry(now + 300);
                self.brew.salted_until = now + 30;
                self.story.breath_stilled_until = now + 5;
                self.magic.arcane.qa_all(at, now);
                self.qa_no_mark(now + 60);
                self.magic.blood.qa_all(one, now);
                let Some(cargo) = self.new_container(Some((2, 2))) else {
                    return false;
                };
                self.magic.necro.qa_all(one, at, cargo, now);
                self.in_pit = Some(0);
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wound::{Location, Wound};
    use crate::{Action, Background};

    fn practice() -> World {
        let b = Background::Thief;
        World::new_practice(7, "Ansa", b.character(), Some(b))
    }

    fn card(w: &World, status: Status) -> Option<StatusCard> {
        w.statuses(Stride::Walk)
            .into_iter()
            .find(|c| c.status == status)
    }

    fn has(w: &World, status: Status) -> bool {
        card(w, status).is_some()
    }

    fn wound(w: &mut World, location: Location, severity: Severity, treated: bool) {
        w.record_wound(Wound {
            location,
            severity,
            treated,
        });
    }

    /// Every slot and flag a row uses, in the order written.
    fn slots(row: &Row) -> Vec<String> {
        let all = [&row.name, &row.about]
            .into_iter()
            .chain(&row.effects)
            .chain(&row.ends);
        all.flat_map(|l| l.split('{').skip(1))
            .filter_map(|s| s.split_once('}'))
            .map(|(s, _)| s.trim_start_matches('?').to_string())
            .collect()
    }

    fn is_key(slot: &str) -> bool {
        slot.len() == 1 && slot.chars().all(|c| c.is_ascii_uppercase())
    }

    /// A card with nothing left to fill in, and something to say.
    fn whole(c: &StatusCard) {
        let id = c.status.id();
        assert!(!c.name.is_empty(), "{id} has no name");
        assert!(!c.about.is_empty(), "{id} has nothing about it");
        assert!(!c.effects.is_empty(), "{id} says no effect");
        assert!(!c.ends.is_empty(), "{id} does not say how it ends");
        let all = [&c.name, &c.about, &c.ends].into_iter().chain(&c.effects);
        for line in all {
            for slot in line.split('{').skip(1) {
                let slot = slot.split('}').next().unwrap();
                assert!(is_key(slot), "{id}: {{{slot}}} is not filled in {line:?}");
            }
            assert!(!line.contains('['), "{id}: a term is not named in {line:?}");
        }
    }

    #[test]
    fn every_status_has_its_words_and_no_words_lie_idle() {
        let rows = &words().rows;
        for s in Status::ALL {
            let row = rows
                .get(s.id())
                .unwrap_or_else(|| panic!("data/text/status.ron has no row {}", s.id()));
            assert!(!row.about.is_empty() && !row.effects.is_empty() && !row.ends.is_empty());
            for line in row.effects.iter().chain(&row.ends) {
                for bad in ["\u{2014}", " - ", "!"] {
                    assert!(!line.contains(bad), "{}: {bad:?} in {line:?}", s.id());
                }
            }
        }
        assert_eq!(rows.len(), Status::ALL.len(), "a row without a status");
        let mut ids: Vec<&str> = Status::ALL.iter().map(|s| s.id()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), Status::ALL.len(), "two statuses share an id");
        for (i, s) in Status::ALL.iter().enumerate() {
            assert_eq!(*s as usize, i);
        }
    }

    #[test]
    fn a_fresh_looter_by_day_has_no_icons() {
        let w = practice();
        assert_eq!(w.statuses(Stride::Walk), vec![]);
        // How the looter walks is the player's choice, passed in.
        let sneaking = w.statuses(Stride::Sneak);
        assert_eq!(sneaking.len(), 1);
        assert_eq!(sneaking[0].status, Status::Sneaking);
        whole(&sneaking[0]);
        whole(&w.statuses(Stride::Run)[0]);
    }

    #[test]
    fn wounds_say_where_they_are_and_what_they_cost() {
        let mut w = practice();
        wound(&mut w, Location::Head, Severity::Light, false);
        wound(&mut w, Location::Legs, Severity::Light, true);
        let light = card(&w, Status::LightWound).unwrap();
        whole(&light);
        assert_eq!((light.count, light.badge()), (Some(2), "2".into()));
        assert!(light.about.contains("head, legs (dressed)"), "{light:?}");
        assert!(light.effects[0].starts_with("-1 to attacks"), "{light:?}");
        assert_eq!(light.effects.len(), 1);

        // Dressed, it costs nothing and says so.
        w.treat_wound(0);
        let light = card(&w, Status::LightWound).unwrap();
        whole(&light);
        assert!(light.effects[0].starts_with("It is dressed"), "{light:?}");
        assert_eq!(w.player().health.penalty(), 0);

        wound(&mut w, Location::Legs, Severity::Serious, false);
        let deep = card(&w, Status::SeriousWound).unwrap();
        whole(&deep);
        assert!(deep.effects[0].starts_with("-2 "));
        assert!(deep.effects[1].contains("200%"), "{deep:?}");
        assert!(deep.ends.contains("does not start to heal"), "{deep:?}");
        assert!(!has(&w, Status::Bleeding), "only the body bleeds");
        w.treat_wound(2);
        let deep = card(&w, Status::SeriousWound).unwrap();
        assert!(deep.effects[1].contains("150%"), "{deep:?}");
        assert!(!deep.ends.contains("does not start to heal"), "{deep:?}");

        wound(&mut w, Location::Body, Severity::Serious, false);
        whole(&card(&w, Status::Bleeding).unwrap());
        // The worst comes first.
        assert_eq!(w.statuses(Stride::Walk)[0].status, Status::Bleeding);
    }

    #[test]
    fn mood_shows_in_four_faces_and_a_steady_one_shows_none() {
        let mut w = practice();
        for (score, want) in [
            (-5, Some(Status::Miserable)),
            (-3, Some(Status::Miserable)),
            (-1, Some(Status::LowMood)),
            (0, None),
            (2, Some(Status::GoodMood)),
            (3, Some(Status::Cheerful)),
        ] {
            assert!(w.qa_statuses(&format!("mood {score}")));
            let moods: Vec<StatusCard> = w
                .statuses(Stride::Walk)
                .into_iter()
                .filter(|c| {
                    matches!(
                        c.status,
                        Status::Miserable | Status::LowMood | Status::GoodMood | Status::Cheerful
                    )
                })
                .collect();
            assert_eq!(moods.first().map(|c| c.status), want, "mood {score}");
            assert!(moods.len() <= 1);
            if let Some(c) = moods.first() {
                whole(c);
                // The number shown is the one the dice get.
                let check = format!("{:+} to", w.player().character.mood_check());
                assert!(c.effects[0].starts_with(&check), "{c:?}");
            }
        }
    }

    #[test]
    fn the_dark_and_its_edge_are_told_apart() {
        let mut w = practice();
        w.time = (crate::light::DAY_TURNS + 1000) * crate::schedule::TURN;
        w.refresh_sight();
        let here = w.player().pos;
        assert_eq!(w.sight().brightness(here), 0, "night on the moor");
        let dark = card(&w, Status::InTheDark).unwrap();
        whole(&dark);
        assert!(dark.effects[0].starts_with("-3 to Defence"));
        assert!(w
            .defence(false)
            .1
            .iter()
            .any(|m| m.label == "darkness" && m.value == -3));
        assert!(
            !dark.effects.iter().any(|l| l.starts_with("Dread")),
            "dread does not rise in the dark under the sky"
        );
        // Blinded, the two do not add up, and only one is shown.
        w.lore.blind_until = w.turn() + 40;
        assert!(!has(&w, Status::InTheDark));
        let blind = card(&w, Status::Blinded).unwrap();
        whole(&blind);
        assert_eq!(blind.left, Some(40));
        assert_eq!(blind.badge(), "40");
    }

    #[test]
    fn long_times_are_shown_short() {
        let mut c = Slots::default().card(Status::Guarding);
        for (left, want) in [(1, "1"), (999, "999"), (1000, "2h"), (8640, "1d")] {
            c.left = Some(left);
            assert_eq!(c.badge(), want);
            assert!(c.time_left().is_some_and(|t| !t.contains('{')));
        }
        (c.left, c.count) = (None, Some(1));
        assert_eq!(c.badge(), "", "one of a thing needs no number");
        assert_eq!(c.time_left(), None);
    }

    /// Puts every state on a looter at once, but for those that shut
    /// each other out, and reads every card.
    #[test]
    fn every_status_can_be_reached_and_is_filled_in() {
        let mut seen = std::collections::BTreeSet::new();
        let mut read = |w: &World, stride: Stride| {
            for c in w.statuses(stride) {
                whole(&c);
                // Each line shown carries every number it was written for.
                assert!(slots(&words().rows[c.status.id()])
                    .iter()
                    .all(|s| !s.is_empty()));
                seen.insert(c.status.id());
            }
        };

        // The body and the mind, in their two degrees.
        for degree in ["body weak", "body strong"] {
            let mut w = practice();
            assert!(w.qa_statuses(degree));
            let strong = degree == "body strong";
            let sick = card(&w, Status::Sick).unwrap();
            assert!(sick.effects[0].contains("2 smaller"), "{sick:?}");
            assert_eq!(sick.effects.len(), 1 + strong as usize);
            assert_eq!(card(&w, Status::Numb).unwrap().left, Some(50));
            assert_eq!(has(&w, Status::Haunted), strong);
            assert_eq!(has(&w, Status::Shaken), !strong);
            read(&w, if strong { Stride::Run } else { Stride::Sneak });
            w.player_mut().health.dying = Some(12);
            assert!(has(&w, Status::Dying) && !has(&w, Status::Bleeding));
            read(&w, Stride::Walk);
            for score in [-4, -1, 1, 4] {
                assert!(w.qa_statuses(&format!("mood {score}")));
                read(&w, Stride::Walk);
            }
            w.lore.blind_until = w.turn() + 9;
            read(&w, Stride::Walk);
            assert!(w.qa_statuses("clean"));
            assert_eq!(w.statuses(Stride::Walk), vec![]);
        }

        // Every spell and rite that runs for a while.
        let mut w = practice();
        let at = w.player().pos;
        assert!(w.qa_statuses("magic"));
        read(&w, Stride::Walk);
        assert_eq!(card(&w, Status::Outnumbered).unwrap().count, Some(2));
        w.later.weak = true;
        w.later.strength = -2;
        read(&w, Stride::Walk);

        // What a draught does for a while, and what is tied up.
        let mut w = practice();
        assert!(w.qa_statuses("potions"));
        read(&w, Stride::Walk);
        assert_eq!(card(&w, Status::Vigour).unwrap().left, Some(100));

        // The load, by what is carried against the limit.
        let mut w = practice();
        let bag = w.player_bag().unwrap();
        let mut bands = std::collections::BTreeSet::new();
        let coins = w
            .spawn_item(
                crate::ItemKind::Coins,
                crate::entity::ItemLocation::Container(bag),
            )
            .unwrap();
        for n in 1..200 {
            w.items[coins.0 as usize].count = n * 100;
            if bands.insert(w.burden()) {
                read(&w, Stride::Walk);
            }
        }
        assert_eq!(bands.len(), 4, "{bands:?}");

        // Each kind of gas and of weather, and the light's edge.
        let mut w = practice();
        for kind in [
            TrapKind::ChokingGas,
            TrapKind::SleepingGas,
            TrapKind::PanicGas,
        ] {
            w.clouds = vec![crate::trap::Cloud {
                kind,
                pos: at,
                until: w.turn() + 20,
                spent: false,
            }];
            read(&w, Stride::Walk);
            assert_eq!(card(&w, Status::InGas).unwrap().effects.len(), 1);
        }
        w.clouds.clear();
        let day = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;
        for d in 0..60 {
            w.time = d * day * crate::schedule::TURN;
            read(&w, Stride::Walk);
        }
        for t in 0..crate::light::DUSK_TURNS {
            w.time = (crate::light::DAY_TURNS - t) * crate::schedule::TURN;
            w.refresh_sight();
            read(&w, Stride::Walk);
        }
        w.time = (crate::light::DAY_TURNS + 900) * crate::schedule::TURN;
        w.refresh_sight();
        read(&w, Stride::Walk);

        let missing: Vec<&str> = Status::ALL
            .iter()
            .map(|s| s.id())
            .filter(|id| !seen.contains(id))
            .collect();
        assert!(missing.is_empty(), "never shown: {missing:?}");
    }

    #[test]
    fn asking_changes_nothing_and_an_action_can_end_a_status() {
        let mut w = practice();
        w.perform(Action::Guard);
        assert!(has(&w, Status::Guarding));
        let before = w.clone();
        let _ = w.statuses(Stride::Sneak);
        assert!(w == before, "reading the icons touched the world");
        w.perform(Action::Wait);
        assert!(!has(&w, Status::Guarding));
    }
}
