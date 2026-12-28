//! Sorcery. There is no mana and there are no slots: a rite works when
//! its price is paid, and the price is always something the looter would
//! rather keep. Rites are rows of `data/rites.ron`; this is what learns
//! them, performs them, takes the six prices, counts the marks and rolls
//! the miscasts.

use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::check::{self, Difficulty, Modifier};
use crate::combat::Family;
use crate::entity::{ItemCategory, ItemId, ItemKind, OpenState, StructureId, StructureKind, Stuck};
use crate::geom::{Dir8, GridPos};
use crate::maze::MAZE;
use crate::noise::Sound;
use crate::remains::{self, Speaker};
use crate::rules::{Attribute, Skill};
use crate::world::{Event, World};
use crate::wound::{self, Hurt, Location, Severity};

/// A rite, by its row in `data/rites.ron`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, PartialOrd, Ord,
)]
pub enum RiteId {
    CorpseLight,
    SpeakWithTheDead,
    WardTheThreshold,
    StillTheRestless,
    Unseal,
    BloodMend,
    BindAWhisperer,
    BlackFire,
    BindTheRisen,
    RedSight,
    BloodRite,
    GraveSight,
    BorrowedStrength,
    NameTheDead,
    CallTheBones,
    Shroud,
    SeverTheThread,
    TheLongSleep,
}

impl RiteId {
    pub const ALL: [RiteId; 8] = [
        Self::CorpseLight,
        Self::SpeakWithTheDead,
        Self::WardTheThreshold,
        Self::StillTheRestless,
        Self::Unseal,
        Self::BloodMend,
        Self::BindAWhisperer,
        Self::BlackFire,
    ];

    /// The sorceress's own: taught by her and on no scroll.
    pub const HERS: [RiteId; 3] = [Self::BindTheRisen, Self::RedSight, Self::BloodRite];

    /// The later rites: found on scrolls only in tier 3 and deeper.
    pub const LATER: [RiteId; 7] = [
        Self::GraveSight,
        Self::BorrowedStrength,
        Self::NameTheDead,
        Self::CallTheBones,
        Self::Shroud,
        Self::SeverTheThread,
        Self::TheLongSleep,
    ];

    /// Every rite there is: the book's eight, hers, and the later ones.
    pub fn every() -> impl Iterator<Item = RiteId> {
        Self::ALL.into_iter().chain(Self::HERS).chain(Self::LATER)
    }

    pub fn def(self) -> &'static RiteDef {
        rites()
            .rites
            .iter()
            .find(|r| r.id == self)
            .expect("every rite has its row")
    }

    pub fn name(self) -> &'static str {
        &self.def().name
    }

    /// The word the test scripts and the save's readers know it by.
    pub fn id(self) -> &'static str {
        match self {
            Self::CorpseLight => "corpse_light",
            Self::SpeakWithTheDead => "speak_with_the_dead",
            Self::WardTheThreshold => "ward_the_threshold",
            Self::StillTheRestless => "still_the_restless",
            Self::Unseal => "unseal",
            Self::BloodMend => "blood_mend",
            Self::BindAWhisperer => "bind_a_whisperer",
            Self::BlackFire => "black_fire",
            Self::BindTheRisen => "bind_the_risen",
            Self::RedSight => "red_sight",
            Self::BloodRite => "blood_rite",
            Self::GraveSight => "grave_sight",
            Self::BorrowedStrength => "borrowed_strength",
            Self::NameTheDead => "name_the_dead",
            Self::CallTheBones => "call_the_bones",
            Self::Shroud => "shroud",
            Self::SeverTheThread => "sever_the_thread",
            Self::TheLongSleep => "the_long_sleep",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::every().find(|r| r.id() == id)
    }

    /// The rite written on a scroll, settled by which scroll it is.
    pub fn of_scroll(item: u32) -> Self {
        let mixed = (item as u64 ^ 0x9E37_79B9).wrapping_mul(0x2545_F491_4F6C_DD1D);
        Self::ALL[((mixed >> 33) % Self::ALL.len() as u64) as usize]
    }

    /// The rite on a scroll that lies in a place of this tier: in tier 3
    /// and deeper some of them carry one of the later rites.
    pub fn of_scroll_in(item: u32, tier: u8) -> Self {
        let mixed = (item as u64 ^ 0x7F4A_7C15).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let later = tier >= 3 && (mixed >> 40) % 100 < rites().later_share as u64;
        if later {
            Self::LATER[((mixed >> 20) % Self::LATER.len() as u64) as usize]
        } else {
            Self::of_scroll(item)
        }
    }

    /// Whether it is one of the later rites.
    pub fn is_later(self) -> bool {
        Self::LATER.contains(&self)
    }
}

/// What a rite's check is rolled against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Hardness {
    Fixed(Difficulty),
    /// 8 plus twice the tier of the dead thing it is done to.
    ByTier,
    /// The Defence of what it is thrown at.
    Defence,
}

/// The dread that Second price pays in place of a light wound.
pub const BLOOD_AS_NERVE: i32 = 2;

/// One component of a rite's price.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, Deserialize)]
pub enum Price {
    Blood,
    Nerve(i32),
    Offering(u32),
    Attention(i32),
    Years,
    Mark(u8),
    /// Strength lent now and paid back: a weakness from when the loan
    /// runs out until the next sleep.
    Weakness,
}

impl Price {
    pub(crate) fn words(self, tier: u8) -> String {
        match self {
            Self::Blood => "blood: a light wound".to_string(),
            Self::Nerve(n) => format!("nerve: {n} dread"),
            Self::Offering(n) => format!(
                "an offering: grave goods worth {} silver",
                n * tier.max(1) as u32
            ),
            Self::Attention(n) => format!("attention: the dead hear it at {n}"),
            Self::Years => "years: a point of an attribute, for good".to_string(),
            Self::Weakness => format!(
                "a day of weakness: {} Strength from when it runs out until you next sleep",
                -rites().strength_lent
            ),
            Self::Mark(1) => "a mark".to_string(),
            Self::Mark(n) => format!("{n} marks"),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiteDef {
    pub id: RiteId,
    pub name: String,
    pub hardness: Hardness,
    pub turns: u32,
    pub prices: Vec<Price>,
    pub about: String,
}

impl RiteDef {
    /// What a scroll of it is learned against.
    pub fn study(&self) -> Difficulty {
        match self.hardness {
            Hardness::Fixed(d) => d,
            Hardness::ByTier | Hardness::Defence => Difficulty::Hard,
        }
    }
}

/// Who will not deal with the marked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Refuse {
    Nobody,
    Hired,
    Most,
    All,
}

/// A rung of the ladder of marks.
#[derive(Debug, Clone, Deserialize)]
pub struct Rung {
    pub from: u8,
    pub sign: String,
    pub prices: u32,
    pub wake: i32,
    pub ignored: u32,
    pub refuse: Refuse,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiteData {
    pub rites: Vec<RiteDef>,
    pub study_turns: u32,
    pub light_radius: i32,
    pub light_turns: u64,
    pub dark_turns: u64,
    pub ward_turns: u64,
    pub ward_calls: u32,
    pub still_reach: u32,
    pub bind_reach: u32,
    pub bind_turns: u64,
    pub red_reach: u32,
    pub red_turns: u64,
    pub fire_reach: u32,
    pub fire_damage: i32,
    pub ask_dread: i32,
    pub ask_reach: u32,
    pub body_knows: u32,
    pub miscast_wakes: u32,
    /// Percent of the scrolls in tier 3 and deeper that carry a later rite.
    pub later_share: u32,
    pub grave_turns: u64,
    pub grave_reach: u32,
    pub strength_lent: i32,
    pub strength_turns: u64,
    pub shroud_turns: u64,
    pub call_turns: u64,
    pub sever_reach: u32,
    pub sleep_reach: u32,
    /// Silver the witch asks for a lesson, for each step of how hard
    /// the rite is to learn.
    pub lesson_silver: u32,
    pub ladder: Vec<Rung>,
}

impl RiteData {
    pub fn parse(text: &str) -> Result<RiteData, String> {
        let data: RiteData = ron::from_str(text).map_err(|e| {
            format!(
                "data/rites.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        for id in RiteId::every() {
            if data.rites.iter().filter(|r| r.id == id).count() != 1 {
                return Err(format!("data/rites.ron: {id:?} wants exactly one row"));
            }
        }
        for rite in &data.rites {
            if rite.prices.is_empty() {
                return Err(format!(
                    "data/rites.ron: {} has no price, and every rite has one",
                    rite.name
                ));
            }
            if rite.turns == 0 {
                return Err(format!("data/rites.ron: {} takes no time", rite.name));
            }
        }
        if data.ladder.is_empty() || data.ladder.windows(2).any(|w| w[0].from >= w[1].from) {
            return Err("data/rites.ron: the ladder wants rungs in rising order".into());
        }
        Ok(data)
    }
}

static RITES: OnceLock<RiteData> = OnceLock::new();

/// The rites, read once: from the file beside the source in a debug
/// build, so that it can be changed without building, and from the
/// copy built in otherwise.
pub fn rites() -> &'static RiteData {
    RITES.get_or_init(|| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/rites.ron");
        let built_in = include_str!("../../../data/rites.ron");
        let loaded = if cfg!(debug_assertions) && file.exists() {
            match std::fs::read_to_string(&file) {
                Ok(text) => RiteData::parse(&text),
                Err(e) => Err(format!("data/rites.ron: {e}")),
            }
        } else {
            RiteData::parse(built_in)
        };
        loaded.unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
    })
}

/// What can be asked of a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Question {
    WhatKilledYou,
    WhatDidYouGuard,
    WhereIsTheWay,
    WhoLiesBeyond,
}

impl Question {
    pub const ALL: [Question; 4] = [
        Self::WhatKilledYou,
        Self::WhatDidYouGuard,
        Self::WhereIsTheWay,
        Self::WhoLiesBeyond,
    ];

    pub fn words(self) -> &'static str {
        match self {
            Self::WhatKilledYou => "What killed you?",
            Self::WhatDidYouGuard => "What did you guard?",
            Self::WhereIsTheWay => "Where is the way?",
            Self::WhoLiesBeyond => "Who lies beyond?",
        }
    }
}

/// What the looter settles before a rite begins.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum RiteChoice {
    #[default]
    None,
    /// The attribute that pays in years.
    Give(Attribute),
    Ask(Question),
}

/// A doorway nothing dead may cross for a while.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ward {
    pub pos: GridPos,
    /// The turn it fails.
    pub until: u64,
    /// The dead of this tier and under are held.
    pub tier: u32,
    /// The looter has seen it hold something.
    pub told: bool,
}

/// What sorcery has made of the looter and left standing in the world.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Sorcery {
    pub known: Vec<RiteId>,
    pub marks: u8,
    /// The turn the corpse-light goes out; 0 for none.
    pub light_until: u64,
    /// The turn a light that turned to darkness lifts; 0 for none.
    pub dark_until: u64,
    pub wards: Vec<Ward>,
    /// The whisperer is bound and scouts.
    pub bound: bool,
    /// The whisperer came of a miscast and cannot be bound.
    pub unbindable: bool,
    /// Scrolls read and not understood, with the visit to camp it was.
    pub tried: Vec<(ItemId, u32)>,
    /// Points of attributes paid in years.
    pub years: u8,
    /// One of the risen bound to follow, and the turn it is free again.
    pub bound_dead: Option<(ActorId, u64)>,
    /// The turn red sight fades; 0 for none.
    pub red_until: u64,
}

/// What a rite is done to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    Nothing,
    /// A burial still shut.
    Grave(StructureId),
    /// Bones on the floor.
    Bones(StructureId),
    Body(StructureId),
    Doorway(GridPos),
    Dead(ActorId),
    Seal(StructureId),
    Foe(ActorId),
}

/// A line of the rites screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiteRow {
    pub label: String,
    pub price: String,
    pub note: String,
    pub live: bool,
    pub act: crate::action::Action,
}

/// What a miscast does, by the d6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, Deserialize)]
pub enum Miscast {
    PriceTwice,
    Reversed,
    Whisperer,
    WakesTheDead,
    Marked,
    DoubleAndAged,
}

/// Presentation only. Never kept in the world or used to select a target.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, Deserialize)]
pub struct Cast {
    pub ritual: Option<crate::ritual::Ritual>,
    pub spell: Option<crate::spells::Spell>,
    pub area: Vec<GridPos>,
    pub rite: RiteId,
    pub from: GridPos,
    pub to: GridPos,
    pub subject: Option<crate::fight::Combatant>,
    pub hits_after: u32,
    pub fell: bool,
    pub raised: Option<ActorId>,
    pub prices: Vec<Price>,
    pub outcome: CastOutcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, Deserialize)]
pub enum CastOutcome {
    Success,
    Critical,
    Failed,
    Miscast(Miscast),
    /// Paying the price ended the game before the rite could work.
    Interrupted,
    Learned,
    KeptScroll,
    LostScroll,
}

impl Miscast {
    pub fn from_d6(roll: u32) -> Self {
        match roll {
            1 => Self::PriceTwice,
            2 => Self::Reversed,
            3 => Self::Whisperer,
            4 => Self::WakesTheDead,
            5 => Self::Marked,
            _ => Self::DoubleAndAged,
        }
    }
}

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

impl World {
    pub fn sorcery(&self) -> &Sorcery {
        &self.sorcery
    }

    pub fn sorcerer_marks(&self) -> u8 {
        self.sorcery.marks
    }

    pub fn knows(&self, rite: RiteId) -> bool {
        self.sorcery.known.contains(&rite)
    }

    /// How many rites the looter can hold: Wisdom plus Witchcraft.
    pub fn rite_limit(&self) -> usize {
        let c = &self.player().character;
        c.attribute(Attribute::Wisdom) as usize + c.skill(Skill::Witchcraft) as usize
    }

    /// The rung of the ladder the looter stands on, if any.
    pub fn mark_rung(&self) -> Option<&'static Rung> {
        rites()
            .ladder
            .iter()
            .rev()
            .find(|r| self.sorcery.marks >= r.from)
    }

    /// Percent worse that camp prices are for the marked.
    pub fn mark_surcharge(&self) -> u32 {
        // Under the two queens nobody counts marks against a looter.
        if self.after_is(crate::after::After::TwoQueens) {
            return 0;
        }
        self.mark_rung().map_or(0, |r| r.prices)
    }

    /// Who will not deal with the looter as they are.
    pub fn mark_refusal(&self) -> Refuse {
        self.mark_rung().map_or(Refuse::Nobody, |r| r.refuse)
    }

    /// Loudness more that the dormant dead need before they wake.
    pub(crate) fn mark_hush(&self) -> i32 {
        self.mark_rung().map_or(0, |r| r.wake)
    }

    /// Whether whisperers have stopped weighing on the looter's nerve.
    pub(crate) fn whisperers_are_company(&self) -> bool {
        self.sorcery.bound
            || self.voice_friend()
            || self.mark_rung().is_some_and(|r| r.ignored >= 1)
    }

    /// Whether one of the dead leaves the looter be for the marks on
    /// them. It ends when the thing is struck or its goods are touched.
    pub(crate) fn dead_ignore(&self, id: ActorId) -> bool {
        if self.shrouded_from(id) {
            return true;
        }
        let actor = self.actor(id);
        if self.passes_for_dead(id) {
            return true;
        }
        // Laid to rest by the old words, it walks home past the looter.
        if self.rested.contains(&id) && actor.mind.state != State::Hunting {
            return true;
        }
        // Under the two queens her patrols let the looter pass.
        if self.her_patrol_ignores(id) {
            return true;
        }
        // Her thralls know one who serves her, until it strikes them.
        if actor.kind == ActorKind::BloodBound
            && self.kin_to_her()
            && actor.hits_taken == 0
            && actor.mind.state != State::Hunting
        {
            return true;
        }
        if self.mourned_by(id) && actor.hits_taken == 0 && actor.mind.state != State::Hunting {
            return true;
        }
        let Some(rung) = self.mark_rung() else {
            return false;
        };
        let Some(stats) = actor.kind.stats() else {
            return false;
        };
        if actor.hits_taken > 0 || actor.mind.state == State::Hunting {
            return false;
        }
        // The sorceress's thralls know their own.
        if actor.kind == ActorKind::BloodBound {
            return rung.refuse == Refuse::All;
        }
        matches!(stats.family, Family::Risen | Family::Spirit) && stats.tier <= rung.ignored
    }

    /// Teaches a rite outright: a background's, or a test's.
    pub fn teach(&mut self, rite: RiteId) {
        if !self.knows(rite) {
            self.sorcery.known.push(rite);
        }
    }

    /// The risen dead the looter has bound: it follows, and strikes at
    /// what comes for the looter, until its day is out.
    pub(crate) fn bound_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        if let Some(spent) = self.necro_actor_turn(id, events) {
            return Some(spent);
        }
        if let Some(spent) = self.called_turn(id, events) {
            return Some(spent);
        }
        let (bound, until) = self.sorcery.bound_dead?;
        if bound != id {
            return None;
        }
        if !self.actor(id).alive {
            self.sorcery.bound_dead = None;
            return None;
        }
        if self.turn() >= until {
            self.sorcery.bound_dead = None;
            let name = self.actor(id).kind.name();
            say(
                events,
                format!(
                    "The {name} that followed you stops, and lifts its head. It is its own again."
                ),
            );
            return None;
        }
        Some(self.follow_and_strike(id, events))
    }

    /// One of the looter's own dead, on a leash: it strikes what hunts
    /// beside it, and otherwise keeps near the looter.
    pub(crate) fn follow_and_strike(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let here = self.actor(id).pos;
        let player = self.player().pos;
        let foe = self
            .actors()
            .filter(|(f, a)| {
                *f != ActorId::PLAYER
                    && *f != id
                    && a.alive
                    && a.kind.stats().is_some()
                    && a.mind.state == State::Hunting
                    && self.hand_of(*f).is_none()
                    && a.pos.level == here.level
                    && a.pos.is_adjacent(here)
            })
            .min_by_key(|(f, a)| (a.pos.distance(player), f.0))
            .map(|(f, _)| f);
        if let Some(foe) = foe {
            self.bound_strikes(id, foe, events);
            return crate::action::cost::STEP;
        }
        if here.level != player.level || here.distance(player) <= 2 {
            return crate::action::cost::WAIT;
        }
        self.step_toward(id, player, events)
            .unwrap_or(crate::action::cost::WAIT)
    }

    pub(crate) fn bound_strikes(&mut self, id: ActorId, foe: ActorId, events: &mut Vec<Event>) {
        let (Some(me), Some(them)) = (self.combat_stats(id), self.combat_stats(foe)) else {
            return;
        };
        let foe_name = self.actor(foe).kind.name();
        let here = self.actor(id).pos;
        self.make_noise(
            here,
            crate::noise::loud::FIGHT,
            crate::noise::Sound::Swing,
            id,
            false,
            events,
        );
        let description = self.servant_strike_description(id, foe);
        let defence = them.defence - self.marked_defence(foe);
        let roll = crate::combat::roll_attack(
            &mut self.play_rng,
            description,
            vec![Modifier::new("Attack", me.attack)],
            defence,
        );
        let slot = self.record_attack(id, foe, crate::Blow::Strike, &roll, events);
        if !roll.hit {
            return;
        }
        let through = me.damage + 2 * roll.degrees as i32 - them.armour;
        let dealt = if them.traits.spirit && !self.necro_touch(id, foe) {
            0
        } else if them.bone {
            through / 2
        } else {
            through
        };
        let (hits, how) = match wound::classify(dealt, them.threshold) {
            Hurt::None => (0, format!("It glances off the {foe_name}.")),
            Hurt::Graze(_) | Hurt::Light => (1, format!("The {foe_name} is hurt.")),
            Hurt::Serious => (2, format!("The {foe_name} is badly hurt.")),
            Hurt::Mortal => (them.hits, "A killing blow.".to_string()),
        };
        say(events, how);
        self.hurt_creature(foe, hits, events);
        slot.creature(self, events);
    }

    /// Whether red sight shows this one of the living or the risen
    /// through the stone.
    pub fn red_sighted(&self, id: ActorId) -> bool {
        let here = self.player().pos;
        let a = self.actor(id);
        (self.sorcery.red_until > self.turn() || self.scrying_reach() > 0)
            && id != ActorId::PLAYER
            && a.alive
            && a.pos.level == here.level
            && a.pos.distance(here) <= self.red_reach()
            && a.kind
                .stats()
                .is_some_and(|s| s.family != Family::Spirit && !s.traits.spirit)
    }

    /// Marks are for good, and each rung is told once.
    pub(crate) fn add_marks(&mut self, n: u8, events: &mut Vec<Event>) {
        let was = self.mark_rung().map(|r| r.from);
        self.sorcery.marks = self.sorcery.marks.saturating_add(n);
        let marks = self.sorcery.marks;
        say(
            events,
            format!(
                "The rite leaves its mark on you. {marks} {}.",
                if marks == 1 { "mark" } else { "marks" }
            ),
        );
        if let Some(rung) = self.mark_rung().filter(|r| Some(r.from) != was) {
            say(events, rung.sign.clone());
        }
    }

    /// The tier of the place the looter stands in.
    pub fn tier_here(&self) -> u8 {
        self.tier_at(self.player().pos)
    }

    /// The tier of the place a cell is in.
    pub fn tier_at(&self, here: GridPos) -> u8 {
        if self.is_lower_cairn_level(here.level) {
            return self.cairn_tier(self.zone_at(here));
        }
        if here.level == MAZE && self.sunk_here().is_none() {
            return self.district_at(here).map_or(1, |d| d.tier).clamp(1, 5);
        }
        (0..self.rooms.len())
            .find(|n| self.rooms[*n].holds(here))
            .map_or(1, |n| self.room_tier(n))
    }

    /// Whether the cold light burns over the looter.
    pub fn corpse_light(&self) -> bool {
        self.sorcery.light_until > self.turn()
    }

    /// Whether a rite gone wrong has put out all light about the looter.
    pub fn darkened(&self) -> bool {
        self.sorcery.dark_until > self.turn()
    }

    /// Turns of corpse-light left.
    pub fn corpse_light_left(&self) -> u64 {
        self.sorcery.light_until.saturating_sub(self.turn())
    }

    pub fn wards(&self) -> &[Ward] {
        &self.sorcery.wards
    }

    /// Whether a ward stops this creature stepping onto a cell.
    pub(crate) fn warded(&self, id: ActorId, to: GridPos) -> bool {
        let Some(stats) = self.actor(id).kind.stats() else {
            return false;
        };
        matches!(stats.family, Family::Risen | Family::Spirit)
            && self
                .sorcery
                .wards
                .iter()
                .any(|w| w.pos == to && stats.tier <= w.tier)
    }

    /// A ward has turned something back: said the first time it is seen.
    pub(crate) fn ward_holds(&mut self, id: ActorId, to: GridPos, events: &mut Vec<Event>) {
        let name = self.actor(id).kind.name();
        let seen = self.is_visible(self.actor(id).pos);
        if let Some(w) = self.sorcery.wards.iter_mut().find(|w| w.pos == to) {
            if seen && !w.told {
                w.told = true;
                say(
                    events,
                    format!("The {name} comes up to the threshold and stops as if at a wall."),
                );
            }
        }
    }

    /// What wears off with the turns.
    pub(crate) fn sorcery_turn(&mut self, events: &mut Vec<Event>) {
        let now = self.turn();
        if self.sorcery.light_until != 0 && self.sorcery.light_until <= now {
            self.sorcery.light_until = 0;
            say(events, "The corpse-light thins and is gone.");
        }
        if self.sorcery.dark_until != 0 && self.sorcery.dark_until <= now {
            self.sorcery.dark_until = 0;
            say(events, "The dark that came of the rite lifts.");
        }
        let had = self.sorcery.wards.len();
        self.sorcery.wards.retain(|w| w.until > now);
        if self.sorcery.wards.len() < had {
            say(events, "A ward you laid has worn away.");
        }
        // The fifth rung: daylight sits badly on the marked.
        let shy = self.mark_rung().is_some_and(|r| r.ignored >= 2)
            && self.is_open_sky(self.player().pos.level)
            && crate::light::daylight(now) > 0;
        self.player_mut().character.set_sun_shy(shy);
        self.later_turn(events);
    }

    // ---- learning ------------------------------------------------------

    /// The scrolls the looter carries, with what is written on each.
    pub fn carried_scrolls(&self) -> Vec<(ItemId, RiteId)> {
        self.carried_items()
            .into_iter()
            .filter_map(|i| self.item(i).rite.map(|r| (i, r)))
            .collect()
    }

    /// Sets what is written on the first scroll the looter carries, for
    /// the prepared scenes of the magic probe. What a found scroll holds
    /// follows from its number, and so from everything made before it.
    pub fn qa_write_scroll(&mut self, rite: RiteId) -> Option<()> {
        let (scroll, _) = *self.carried_scrolls().first()?;
        self.items[scroll.0 as usize].rite = Some(rite);
        Some(())
    }

    /// Why a scroll cannot be studied now, if it cannot.
    pub(crate) fn study_bar(&self, item: ItemId, rite: RiteId) -> Option<String> {
        if self.knows_ritual(crate::ritual::Ritual::from_legacy(rite)) {
            return Some(crate::ritual::line("known").into());
        }
        if self.known_ritual_count() >= self.rite_limit() {
            return Some(format!(
                "You can hold no more rites than {}: Wisdom plus Witchcraft.",
                self.rite_limit()
            ));
        }
        if self
            .sorcery
            .tried
            .iter()
            .any(|(i, visit)| *i == item && *visit == self.camp.visit)
        {
            return Some(
                "You have been over it and it will not come. Try again after the next expedition."
                    .into(),
            );
        }
        if self.hunted() {
            return Some("Not with something coming for you.".into());
        }
        None
    }

    /// Whether anything is after the looter and near.
    pub(crate) fn hunted(&self) -> bool {
        let here = self.player().pos;
        self.actors().any(|(id, a)| {
            id != ActorId::PLAYER
                && a.alive
                && a.mind.state == State::Hunting
                && a.pos.level == here.level
                && a.pos.distance(here) <= 12
        })
    }

    /// Reads a scroll through with Lore: learned, not yet, or ruined.
    pub(crate) fn study_scroll(&mut self, item: ItemId, events: &mut Vec<Event>) -> u32 {
        let Some(rite) = self.item(item).rite else {
            say(events, "There is no rite written on that.");
            return 0;
        };
        if !self.carried_items().contains(&item) {
            say(events, "You are not carrying that.");
            return 0;
        }
        if let Some(bar) = self.study_bar(item, rite) {
            say(events, bar);
            return 0;
        }
        let def = rite.def();
        let character = self.player().character.clone();
        let mut modifiers = Vec::new();
        if !self.has_light_to_read() {
            modifiers.push(Modifier::new("no light to read by", -3));
        }
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Lore,
            def.study(),
            modifiers,
        );
        let (success, fumble) = (result.success, result.fumble);
        events.push(Event::Check(result));
        if success {
            self.learn_ritual(rite);
            self.destroy_item(item);
            say(
                events,
                format!(
                    "The words of {} come clear and stay. The scroll goes to ash in your hands as the last of them is read.",
                    crate::ritual::Ritual::from_legacy(rite).name()
                ),
            );
        } else if fumble {
            self.destroy_item(item);
            say(
                events,
                "You say a line aloud that should not be said aloud. The scroll blackens, curls and is gone.",
            );
        } else {
            self.sorcery.tried.push((item, self.camp.visit));
            say(
                events,
                "The words will not hold still. You roll the scroll up again: another day, with a clearer head.",
            );
        }
        let mut cast = self.cast_snapshot(rite, Target::Nothing);
        cast.ritual = Some(crate::ritual::Ritual::from_legacy(rite));
        cast.outcome = match (success, fumble) {
            (true, _) => CastOutcome::Learned,
            (_, true) => CastOutcome::LostScroll,
            _ => CastOutcome::KeptScroll,
        };
        events.push(Event::Cast(Box::new(cast)));
        rites().study_turns * 100
    }

    pub(crate) fn has_light_to_read(&self) -> bool {
        let here = self.player().pos;
        self.carried_light().is_some()
            || self.corpse_light()
            || self.ambient_light(here.level) > 0
            || self.sight().brightness(here) > 0
    }

    // ---- targets -------------------------------------------------------

    pub(crate) fn is_the_dead(kind: ActorKind) -> bool {
        kind.stats()
            .is_some_and(|s| matches!(s.family, Family::Risen | Family::Spirit))
    }

    /// Whether a cell is a doorway: a door, or floor with wall on two
    /// facing sides.
    pub(crate) fn is_doorway(&self, pos: GridPos) -> bool {
        let level = &self.levels[pos.level];
        let Some(cell) = level.cell(pos.x, pos.y) else {
            return false;
        };
        if !cell.tile.is_walkable() {
            return false;
        }
        if cell.structures.iter().any(|s| {
            let st = self.structure(*s);
            !st.gone && matches!(st.kind, StructureKind::Door | StructureKind::Portcullis)
        }) {
            return true;
        }
        let solid = |dx: i32, dy: i32| !level.tile(pos.x + dx, pos.y + dy).is_walkable();
        let open = |dx: i32, dy: i32| level.tile(pos.x + dx, pos.y + dy).is_walkable();
        (solid(-1, 0) && solid(1, 0) && open(0, -1) && open(0, 1))
            || (solid(0, -1) && solid(0, 1) && open(-1, 0) && open(1, 0))
    }

    pub(crate) fn rite_target(&self, rite: RiteId) -> Result<Target, String> {
        let here = self.player().pos;
        let d = rites();
        let near = |p: GridPos| p.level == here.level && p.distance(here) <= 1;
        if rite.is_later() {
            return self.later_target(rite);
        }
        match rite {
            RiteId::CorpseLight | RiteId::RedSight => Ok(Target::Nothing),
            RiteId::BloodRite => {
                if self.under_the_deepest_field() || self.may_call_her() {
                    Ok(Target::Nothing)
                } else {
                    Err("The blood rite is said only under the deepest field of all.".into())
                }
            }
            RiteId::BindTheRisen => {
                let most = self.player().character.skill(Skill::Witchcraft) as u32;
                self.actors()
                    .filter(|(id, a)| {
                        *id != ActorId::PLAYER
                            && a.alive
                            && a.kind
                                .stats()
                                .is_some_and(|s| s.family == Family::Risen && s.tier <= most)
                            && a.kind != ActorKind::HalfHand
                            && self.hand_of(*id).is_none()
                            && self.hand_of_actor(*id).is_none()
                            && self.lord_of(*id).is_none()
                            && !self.necro_servant(*id)
                            && a.pos.level == here.level
                            && a.pos.distance(here) <= d.bind_reach
                            && self.is_visible(a.pos)
                            && self.sorcery.bound_dead.is_none_or(|(b, _)| b != *id)
                    })
                    .min_by_key(|(id, a)| (a.pos.distance(here), id.0))
                    .map(|(id, _)| Target::Dead(id))
                    .ok_or_else(|| {
                        format!(
                            "None of the risen within {} tiles is of a tier your Witchcraft can hold.",
                            d.bind_reach
                        )
                    })
            }
            RiteId::BloodMend => {
                let h = &self.player().health;
                let serious = h.wounds.iter().any(|w| w.severity == Severity::Serious);
                if serious || h.dying.is_some() {
                    Ok(Target::Nothing)
                } else {
                    Err("You have no serious wound to close.".into())
                }
            }
            RiteId::BindAWhisperer => {
                if self.haunt.as_ref().is_none_or(|h| h.at_camp) {
                    Err("Nothing follows you to be bound.".into())
                } else if self.sorcery.bound {
                    Err("It is bound already.".into())
                } else if self.sorcery.unbindable {
                    Err("This one came of a rite gone wrong, and will not be bound.".into())
                } else {
                    Ok(Target::Nothing)
                }
            }
            RiteId::SpeakWithTheDead => self
                .structures()
                .filter(|(id, s)| {
                    !s.gone
                        && !s.hidden
                        && near(s.pos)
                        && !self.is_false_grave(*id)
                        && matches!(
                            s.kind,
                            StructureKind::Remains
                                | StructureKind::DeadLooter
                                | StructureKind::Sarcophagus
                                | StructureKind::Coffin
                                | StructureKind::Niche
                                | StructureKind::Urn
                                | StructureKind::PitGrave
                        )
                        && (!s.kind.is_burial() || self.dead_in(*id).is_some())
                })
                .min_by_key(|(id, s)| {
                    (
                        !matches!(s.kind, StructureKind::Remains | StructureKind::DeadLooter),
                        id.0,
                    )
                })
                .map(|(id, _)| Target::Body(id))
                .ok_or_else(|| "There is no body beside you to ask.".to_string()),
            RiteId::WardTheThreshold => Dir8::ALL
                .into_iter()
                .map(|dir| here.offset(dir.delta().0, dir.delta().1))
                .chain([here])
                .filter(|p| self.is_doorway(*p))
                .filter(|p| !self.sorcery.wards.iter().any(|w| w.pos == *p))
                .min_by_key(|p| {
                    (
                        p.distance(here) == 0,
                        (p.x - here.x).abs() + (p.y - here.y).abs(),
                    )
                })
                .map(Target::Doorway)
                .ok_or_else(|| "There is no doorway beside you to ward.".to_string()),
            RiteId::StillTheRestless => self
                .actors()
                .filter(|(id, a)| {
                    *id != ActorId::PLAYER
                        && a.alive
                        && Self::is_the_dead(a.kind)
                        && a.mind.state != State::Dormant
                        && a.pos.level == here.level
                        && a.pos.distance(here) <= d.still_reach
                        && self.is_visible(a.pos)
                })
                .min_by_key(|(id, a)| (a.pos.distance(here), id.0))
                .map(|(id, _)| Target::Dead(id))
                .ok_or_else(|| {
                    format!(
                        "None of the risen dead is within {} tiles of you.",
                        d.still_reach
                    )
                }),
            RiteId::Unseal => self
                .structures()
                .filter(|(_, s)| {
                    !s.gone
                        && !s.hidden
                        && near(s.pos)
                        && (s.locked
                            || (s.state == OpenState::Closed
                                && matches!(
                                    s.kind,
                                    StructureKind::BrickedWall
                                        | StructureKind::Capstone
                                        | StructureKind::Portcullis
                                        | StructureKind::VaultSeal
                                        | StructureKind::VaultGate
                                )))
                })
                .min_by_key(|(id, _)| id.0)
                .map(|(id, _)| Target::Seal(id))
                .ok_or_else(|| {
                    "There is no lock, bricked wall, capstone or portcullis beside you.".to_string()
                }),
            RiteId::BlackFire => self
                .actors()
                .filter(|(id, a)| {
                    *id != ActorId::PLAYER
                        && a.alive
                        && a.kind.stats().is_some()
                        && !a.freed
                        && self.hand_of(*id).is_none()
                        && self.gang_of(*id).is_none_or(|g| {
                            self.gangs[g].standing == crate::faction::Standing::Foes
                        })
                        && a.pos.level == here.level
                        && a.pos.distance(here) <= d.fire_reach
                        && self.is_visible(a.pos)
                        && (a.revealed || a.mind.state != State::Dormant)
                        && !self.barrier_between(here, a.pos)
                        && self.in_plain_view(here, a.pos)
                })
                .min_by_key(|(id, a)| (a.mind.state != State::Hunting, a.pos.distance(here), id.0))
                .map(|(id, _)| Target::Foe(id))
                .ok_or_else(|| {
                    format!(
                        "There is nothing within {} tiles to throw it at.",
                        d.fire_reach
                    )
                }),
            _ => Err("That rite is not done that way.".into()),
        }
    }

    /// Grave goods to burn for an offering worth at least `tenths`: the
    /// single cheapest piece that covers it, or else the cheapest pieces
    /// until it is covered. Coin is not an offering.
    pub(crate) fn offering_goods(&self, tenths: u32) -> Option<Vec<ItemId>> {
        let mut goods: Vec<(u32, ItemId)> = self
            .carried_items()
            .into_iter()
            .filter(|i| {
                let item = self.item(*i);
                item.kind.category() == ItemCategory::Loot
                    && self.is_valuable(*i)
                    && item.piece.is_none()
                    && item.opens.is_none()
                    && item.kind != ItemKind::BlackJar
                    && (item.kind != ItemKind::Amphora || item.liquid_tag() == 0)
                    && !self.player().equipment.contains(&Some(*i))
            })
            .map(|i| (self.true_value(i), i))
            .filter(|(v, _)| *v > 0)
            .collect();
        goods.sort();
        if let Some((_, one)) = goods.iter().find(|(v, _)| *v >= tenths) {
            return Some(vec![*one]);
        }
        let mut out = Vec::new();
        let mut sum = 0;
        for (v, i) in goods {
            out.push(i);
            sum += v;
            if sum >= tenths {
                return Some(out);
            }
        }
        None
    }

    /// Why the price cannot be paid, if it cannot.
    fn price_bar(&self, def: &RiteDef, choice: RiteChoice) -> Option<String> {
        for price in &def.prices {
            match *price {
                Price::Offering(per) => {
                    let silver = per * self.tier_here() as u32;
                    if self.offering_goods(silver * 10).is_none() {
                        return Some(format!(
                            "The rite wants grave goods worth {silver} silver to burn, and you do not carry them."
                        ));
                    }
                }
                Price::Years => {
                    let RiteChoice::Give(a) = choice else {
                        return Some("Choose what the years are taken from.".into());
                    };
                    if self.player().character.attribute(a) <= 1 {
                        return Some(format!("You have no {} left to give.", a.name()));
                    }
                }
                _ => {}
            }
        }
        None
    }

    fn price_words(&self, def: &RiteDef) -> String {
        let tier = self.tier_here();
        def.prices
            .iter()
            .map(|p| p.words(tier))
            .collect::<Vec<_>>()
            .join(", and ")
    }

    /// The rites screen: every rite known, each choice of it a row, the
    /// bound whisperer, and the scrolls that could be studied.
    pub fn rite_rows(&self) -> Vec<RiteRow> {
        use crate::action::Action;
        let mut rows = Vec::new();
        for &rite in &self.sorcery.known {
            let def = rite.def();
            let target = self.rite_target(rite);
            let choices: Vec<(String, RiteChoice)> = match rite {
                RiteId::SpeakWithTheDead => Question::ALL
                    .into_iter()
                    .map(|q| {
                        (
                            format!("{}: \"{}\"", def.name, q.words()),
                            RiteChoice::Ask(q),
                        )
                    })
                    .collect(),
                _ if def.prices.contains(&Price::Years) => Attribute::ALL
                    .into_iter()
                    .map(|a| {
                        (
                            format!("{}, paid out of {}", def.name, a.name()),
                            RiteChoice::Give(a),
                        )
                    })
                    .collect(),
                _ => vec![(def.name.clone(), RiteChoice::None)],
            };
            for (label, choice) in choices {
                let bar = target.clone().err().or_else(|| self.price_bar(def, choice));
                rows.push(RiteRow {
                    label,
                    price: if def.turns == 1 {
                        "1 turn".to_string()
                    } else {
                        format!("{} turns", def.turns)
                    },
                    note: bar.clone().unwrap_or_else(|| {
                        let again = if rite == RiteId::CorpseLight && self.corpse_light() {
                            format!(
                                " One burns already, with {} turns left in it; another takes its place and its price.",
                                self.corpse_light_left()
                            )
                        } else {
                            String::new()
                        };
                        format!("{} Price: {}.{again}", def.about, self.price_words(def))
                    }),
                    live: bar.is_none(),
                    act: Action::Rite(rite, choice),
                });
            }
        }
        if self.sorcery.bound && self.haunt.is_some() {
            rows.push(RiteRow {
                label: "Ask the bound whisperer what is in the next room".into(),
                price: "1 turn".into(),
                note: format!("It answers, and it costs {} dread.", rites().ask_dread),
                live: !self.at_camp(),
                act: Action::AskScout,
            });
        }
        for (item, rite) in self.carried_scrolls() {
            let def = rite.def();
            let bar = self.study_bar(item, rite);
            rows.push(RiteRow {
                label: format!("Study the scroll of {}", def.name),
                price: format!("{} turns", rites().study_turns),
                note: bar.clone().unwrap_or_else(|| {
                    format!(
                        "Lore at {}. {} Price when performed: {}.",
                        def.study().name(),
                        def.about,
                        self.price_words(def)
                    )
                }),
                live: bar.is_none(),
                act: Action::Study(item),
            });
        }
        rows
    }

    // ---- paying --------------------------------------------------------

    /// Second price: blood paid as nerve while the nerve will bear it,
    /// and nerve paid as blood when it would not and the body will.
    fn second_price(&self, price: Price, events: &mut Vec<Event>) -> Price {
        if !self.perk(crate::perk::Perk::SecondPrice) {
            return price;
        }
        self.trade_price(price, events)
    }
    pub(crate) fn trade_price(&self, price: Price, events: &mut Vec<Event>) -> Price {
        let (dread, nerve) = (self.player().dread, self.nerve());
        let hale = self.player().health.wound_points() + 2 < crate::wound::DOWN_AT;
        match price {
            Price::Blood if dread + BLOOD_AS_NERVE < nerve => {
                say(events, crate::perk::words().say("second_price_blood", &[]));
                Price::Nerve(BLOOD_AS_NERVE)
            }
            Price::Nerve(n) if dread + n >= nerve && hale => {
                say(events, crate::perk::words().say("second_price_nerve", &[]));
                Price::Blood
            }
            other => other,
        }
    }

    /// Takes one price. `half` is a critical's mercy, where the price
    /// can be halved.
    pub(crate) fn pay_price(
        &mut self,
        price: Price,
        half: bool,
        choice: RiteChoice,
        events: &mut Vec<Event>,
        paid: &mut Vec<Price>,
    ) {
        let price = self.second_price(price, events);
        self.take_price(price, half, choice, events, paid);
    }

    pub(crate) fn take_price(
        &mut self,
        price: Price,
        half: bool,
        choice: RiteChoice,
        events: &mut Vec<Event>,
        paid: &mut Vec<Price>,
    ) {
        match price {
            Price::Blood => {
                paid.push(price);
                say(
                    events,
                    "You open the back of your arm for it. The blood does not fall: it goes somewhere.",
                );
                self.last_harm = "blood given to a rite".to_string();
                let here = self.player().pos;
                crate::noise::cue(events, Sound::BloodPrice, here);
                self.add_wound(Location::Body, Severity::Light, events);
            }
            Price::Nerve(n) => {
                let n = if half { (n + 1) / 2 } else { n };
                paid.push(Price::Nerve(n));
                let nerve = self.nerve();
                let player = self.player_mut();
                player.dread += n;
                let dread = player.dread.min(nerve);
                say(
                    events,
                    format!(
                        "Something looks back at you while you work. Dread {dread} of {nerve}."
                    ),
                );
            }
            Price::Offering(per) => {
                let silver = per * self.tier_here() as u32;
                let tenths = if half { silver * 5 } else { silver * 10 };
                if let Some(goods) = self.offering_goods(tenths) {
                    paid.push(Price::Offering(tenths / 10));
                    let names: Vec<String> =
                        goods.iter().map(|i| self.item(*i).display_name()).collect();
                    for item in goods {
                        self.destroy_item(item);
                    }
                    say(
                        events,
                        format!(
                            "The offering is taken: the {} is ash and a smell of hot metal.",
                            names.join(", the ")
                        ),
                    );
                }
            }
            Price::Attention(loud) => {
                let loud = if half { (loud + 1) / 2 } else { loud };
                paid.push(Price::Attention(loud));
                say(
                    events,
                    "The rite rings out through the stone, in no sound the living can hear.",
                );
                let here = self.player().pos;
                self.call_the_dead(here, loud, events);
                // What listens for such things sometimes comes.
                if self.haunt.is_none() && self.play_rng.range(1, 6) == 1 {
                    self.whisperer_comes(None, events);
                }
            }
            Price::Years => {
                if let RiteChoice::Give(a) = choice {
                    let now = self.player().character.attribute(a);
                    if now > 1 {
                        paid.push(price);
                        self.player_mut().character.force_attribute(a, now - 1);
                        self.sorcery.years += 1;
                        let pool = self.player().stamina_max();
                        let player = self.player_mut();
                        player.stamina = player.stamina.min(pool);
                        say(
                            events,
                            format!(
                                "Years go out of you in a breath. {} is {} now, and it will not come back.",
                                a.name(),
                                now - 1
                            ),
                        );
                    }
                }
            }
            Price::Mark(n) => {
                paid.push(price);
                self.add_marks(n, events);
            }
            Price::Weakness => {
                paid.push(price);
                self.owe_weakness(events);
            }
        }
    }

    // ---- performing ----------------------------------------------------

    pub(crate) fn cast_snapshot(&self, rite: RiteId, target: Target) -> Cast {
        let from = self.player().pos;
        let subject = match target {
            Target::Dead(id) | Target::Foe(id) => Some(self.combatant(id)),
            _ => None,
        };
        let to = match target {
            Target::Body(id) | Target::Bones(id) | Target::Grave(id) | Target::Seal(id) => {
                self.structure(id).pos
            }
            Target::Doorway(pos) => pos,
            _ => subject.map_or(from, |s| s.at),
        };
        Cast {
            ritual: None,
            spell: None,
            area: Vec::new(),
            rite,
            from,
            to: if self.is_visible(to) { to } else { from },
            subject: subject.filter(|s| s.visible),
            hits_after: 0,
            fell: false,
            raised: None,
            prices: Vec::new(),
            outcome: CastOutcome::Interrupted,
        }
    }

    /// The looter performs a rite they know.
    pub(crate) fn perform_rite(
        &mut self,
        rite: RiteId,
        choice: RiteChoice,
        events: &mut Vec<Event>,
    ) -> u32 {
        if !self.knows(rite) {
            say(events, "You do not know that rite.");
            return 0;
        }
        let def = rite.def();
        let target = match self.rite_target(rite) {
            Ok(t) => t,
            Err(why) => {
                say(events, why);
                return 0;
            }
        };
        if let Some(bar) = self.price_bar(def, choice) {
            say(events, bar);
            return 0;
        }
        let character = self.player().character.clone();
        let result = match (def.hardness, target) {
            (Hardness::Fixed(d), _) => check::check(
                &mut self.play_rng,
                &character,
                Skill::Witchcraft,
                d,
                Vec::new(),
            ),
            (Hardness::ByTier, Target::Dead(id)) => {
                let tier = self.actor(id).kind.stats().map_or(1, |s| s.tier) as i32;
                check::check_against(
                    &mut self.play_rng,
                    &character,
                    Skill::Witchcraft,
                    8 + 2 * tier,
                    Vec::new(),
                )
            }
            (Hardness::Defence, Target::Foe(id)) => {
                let defence = self.combat_stats(id).map_or(10, |s| s.defence);
                check::check_against(
                    &mut self.play_rng,
                    &character,
                    Skill::Witchcraft,
                    defence,
                    Vec::new(),
                )
            }
            _ => check::check(
                &mut self.play_rng,
                &character,
                Skill::Witchcraft,
                Difficulty::Hard,
                Vec::new(),
            ),
        };
        let (success, critical, fumble) = (result.success, result.critical, result.fumble);
        say(events, format!("You begin {}.", def.name));
        let here = self.player().pos;
        crate::noise::cue(events, Sound::RiteCast, here);
        events.push(Event::Check(result));
        let mut cast = self.cast_snapshot(rite, target);

        // The price is taken whatever comes of it, but from a steady
        // hand a Standard rite that only fails takes nothing.
        let standard = matches!(def.hardness, Hardness::Fixed(Difficulty::Standard));
        let spared = !success && !fumble && standard && self.perk(crate::perk::Perk::SteadyRite);
        if spared {
            say(events, crate::perk::words().say("steady_rite", &[]));
        } else {
            for price in &def.prices {
                self.pay_price(*price, critical, choice, events, &mut cast.prices);
            }
        }
        if self.over.is_some() {
            events.push(Event::Cast(Box::new(cast)));
            return def.turns * 100;
        }
        if !success {
            crate::noise::cue(events, Sound::RiteFail, here);
        }
        cast.outcome = CastOutcome::Failed;
        if success {
            cast.outcome = if critical {
                CastOutcome::Critical
            } else {
                CastOutcome::Success
            };
            self.rite_works(rite, target, choice, 1, events);
        } else if fumble {
            let roll = self.play_rng.range(1, 6) as u32;
            let what = Miscast::from_d6(roll);
            cast.outcome = CastOutcome::Miscast(what);
            self.miscast(what, rite, target, choice, events, &mut cast.prices);
        } else if spared {
            say(events, "Nothing answers. The rite has failed.");
        } else {
            say(
                events,
                "The price is taken and nothing answers. The rite has failed.",
            );
        }
        if let Some(who) = cast.subject {
            let actor = self.actor(who.id);
            cast.hits_after = actor.hits_taken;
            cast.fell = !actor.alive;
        }
        if rite == RiteId::CallTheBones
            && matches!(
                cast.outcome,
                CastOutcome::Success
                    | CastOutcome::Critical
                    | CastOutcome::Miscast(Miscast::DoubleAndAged)
            )
        {
            cast.raised = self.later.called.map(|(id, _)| id);
        }
        events.push(Event::Cast(Box::new(cast)));
        self.refresh_sight();
        def.turns * 100
    }

    /// A fumbled rite: the price is gone, and something else comes of it.
    pub(crate) fn miscast(
        &mut self,
        what: Miscast,
        rite: RiteId,
        target: Target,
        choice: RiteChoice,
        events: &mut Vec<Event>,
        paid: &mut Vec<Price>,
    ) {
        say(events, "The rite slips out of your hands. A miscast.");
        match what {
            Miscast::PriceTwice => {
                say(events, "It takes its price a second time.");
                let def = rite.def();
                for price in &def.prices {
                    // Years are not taken twice from one who has none to give.
                    self.pay_price(*price, false, choice, events, paid);
                }
            }
            Miscast::Reversed => self.rite_reversed(rite, target, events),
            Miscast::Whisperer => {
                if self.haunt.is_none() && self.whisperer_comes(None, events) {
                    self.voice_binding(false);
                    self.sorcery.unbindable = true;
                    self.sorcery.bound = false;
                } else if self.haunt.is_some() {
                    self.sorcery.bound = false;
                    self.voice_binding(false);
                    self.sorcery.unbindable = true;
                    say(
                        events,
                        "What follows you comes a step nearer, and is nobody's servant now.",
                    );
                } else {
                    say(
                        events,
                        "Something turns its head toward you, far off, and turns away.",
                    );
                }
            }
            Miscast::WakesTheDead => {
                let here = self.player().pos;
                let reach = rites().miscast_wakes;
                let sleepers: Vec<ActorId> = self
                    .actors()
                    .filter(|(id, a)| {
                        *id != ActorId::PLAYER
                            && a.alive
                            && Self::is_the_dead(a.kind)
                            && a.mind.state == State::Dormant
                            && a.pos.level == here.level
                            && a.pos.distance(here) <= reach
                    })
                    .map(|(id, _)| id)
                    .collect();
                say(
                    events,
                    if sleepers.is_empty() {
                        "A shudder goes out through the stone, and finds nothing asleep to wake."
                            .to_string()
                    } else {
                        format!(
                            "A shudder goes out through the stone. Within {reach} tiles, everything that slept is awake."
                        )
                    },
                );
                for id in sleepers {
                    self.actors[id.0 as usize].revealed = true;
                    self.actors[id.0 as usize].parked = false;
                    self.start_hunting(id, true, events);
                }
            }
            Miscast::Marked => self.add_marks(1, events),
            Miscast::DoubleAndAged => {
                self.spell_age(events);
                self.rite_works(rite, target, choice, 2, events);
            }
        }
    }

    pub(crate) fn spell_age(&mut self, events: &mut Vec<Event>) {
        say(
            events,
            "It works, and more than works, and you feel a year go out of you in a breath.",
        );
        let now = self.player().character.attribute(Attribute::Endurance);
        if now > 1 {
            self.player_mut()
                .character
                .force_attribute(Attribute::Endurance, now - 1);
            self.sorcery.years += 1;
            let pool = self.player().stamina_max();
            let player = self.player_mut();
            player.stamina = player.stamina.min(pool);
            say(events, format!("Endurance is {} now, for good.", now - 1));
        }
    }

    /// The rite turned inside out.
    fn rite_reversed(&mut self, rite: RiteId, target: Target, events: &mut Vec<Event>) {
        if self.later_reversed(rite, target, events) {
            return;
        }
        let d = rites();
        let here = self.player().pos;
        match (rite, target) {
            (RiteId::CorpseLight, _) => {
                self.sorcery.light_until = 0;
                self.sorcery.dark_until = self.turn() + d.dark_turns;
                say(
                    events,
                    "The light comes, and it is darkness: every flame about you burns and shows nothing.",
                );
            }
            (RiteId::WardTheThreshold, Target::Doorway(door)) => {
                say(
                    events,
                    "The ward takes, and it is an invitation. Things turn toward the doorway.",
                );
                let called: Vec<ActorId> = self
                    .actors()
                    .filter(|(id, a)| {
                        *id != ActorId::PLAYER
                            && a.alive
                            && Self::is_the_dead(a.kind)
                            && a.pos.level == door.level
                            && a.pos.distance(door) <= d.ward_calls
                            && a.mind.state != State::Hunting
                            && a.mind.state != State::Guarding
                    })
                    .map(|(id, _)| id)
                    .collect();
                for id in called {
                    let actor = &mut self.actors[id.0 as usize];
                    actor.revealed = true;
                    actor.parked = false;
                    actor.mind.state = State::Investigating;
                    actor.mind.last_known = Some(door);
                    actor.mind.arrived_at = None;
                }
            }
            (RiteId::StillTheRestless, Target::Dead(id)) => {
                let name = self.actor(id).kind.name();
                say(
                    events,
                    format!("The {name} does not lie down. It rages, and it is stronger for it."),
                );
                self.actors[id.0 as usize].extra_hits += 2;
                self.start_hunting(id, false, events);
            }
            _ => {
                say(
                    events,
                    "It turns in your hands like a knife held by the blade.",
                );
                self.last_harm = "a rite turned inside out".to_string();
                self.add_wound(Location::Body, Severity::Light, events);
                let _ = here;
            }
        }
    }

    /// The rite does what it is for. `strength` is 2 for the one kind
    /// of miscast that works too well.
    pub(crate) fn rite_works(
        &mut self,
        rite: RiteId,
        target: Target,
        choice: RiteChoice,
        strength: u32,
        events: &mut Vec<Event>,
    ) {
        if rite.is_later() {
            self.later_works(rite, target, strength, events);
            return;
        }
        let d = rites();
        let sound = match rite {
            RiteId::BlackFire => Some(Sound::BlackFire),
            RiteId::WardTheThreshold => Some(Sound::Ward),
            RiteId::Unseal => Some(Sound::Unseal),
            _ => None,
        };
        if let Some(sound) = sound {
            let here = self.player().pos;
            crate::noise::cue(events, sound, here);
        }
        match (rite, target) {
            (RiteId::RedSight, _) => {
                self.sorcery.red_until = self.turn() + d.red_turns * strength as u64;
                say(
                    events,
                    "Your eyes fill with red. Through the stone, the blood of the living shows like coals, and the risen like threads pulled tight.",
                );
            }
            (RiteId::BindTheRisen, Target::Dead(id)) => {
                let until = self.turn() + d.bind_turns * strength as u64;
                if let Some((old, _)) = self.sorcery.bound_dead.take() {
                    if old != id && self.actor(old).alive {
                        say(events, "What you bound before is its own again.");
                    }
                }
                self.sorcery.bound_dead = Some((id, until));
                let a = &mut self.actors[id.0 as usize];
                a.mind.state = State::Idle;
                a.parked = false;
                a.revealed = true;
                let name = self.actor(id).kind.name();
                say(
                    events,
                    format!("The {name} stops, and turns its head toward you as a dog does. It will follow you until tomorrow."),
                );
            }
            (RiteId::BloodRite, _) if self.may_call_her() => self.call_her(events),
            (RiteId::BloodRite, _) => {
                self.story.blood_rite = true;
                say(
                    events,
                    "Your blood runs down into the cracks of the floor and does not stop where it should. Far below, something that was shut is not shut. You feel her, somewhere above, feel it too.",
                );
            }
            (RiteId::CorpseLight, _) => {
                self.sorcery.dark_until = 0;
                self.sorcery.light_until = self.turn() + d.light_turns * strength as u64;
                say(
                    events,
                    "A grey light stands up over your shoulder, cold as a cellar. It throws no warmth and wants no oil.",
                );
            }
            (RiteId::BloodMend, _) => {
                let mut closed = 0;
                for _ in 0..strength {
                    if let Some(index) = self
                        .player()
                        .health
                        .wounds
                        .iter()
                        .position(|w| w.severity == Severity::Serious)
                    {
                        self.change_wound_severity(index, Severity::Light);
                        self.treat_wound(index);
                        closed += 1;
                    }
                }
                let health = &mut self.player_mut().health;
                let was_dying = health.dying.is_some();
                if was_dying && health.wound_points() >= wound::DOWN_AT {
                    health.dying = None;
                    health.stabilised = true;
                } else if was_dying {
                    health.dying = None;
                }
                say(
                    events,
                    match (closed, was_dying) {
                        (0, true) => "The bleeding stops as if a hand had closed on it. You will not die of this today.",
                        (_, true) => "The wound draws shut under your fingers, and the dying stops with it.",
                        _ => "The wound draws shut under your fingers like a mouth. What is left is a light hurt, and clean.",
                    },
                );
            }
            (RiteId::BindAWhisperer, _) => {
                self.voice_binding(true);
                self.sorcery.bound = true;
                let name = self
                    .haunt
                    .as_ref()
                    .map_or("It".to_string(), |h| h.name.clone());
                say(
                    events,
                    format!(
                        "{name} stops at the edge of the light, and bows its head. It will go ahead of you now, and tell what it sees."
                    ),
                );
            }
            (RiteId::SpeakWithTheDead, Target::Body(body)) => {
                let question = match choice {
                    RiteChoice::Ask(q) => q,
                    _ => Question::WhereIsTheWay,
                };
                let who = Speaker::Body(body);
                self.the_dead_answer(who, question, events);
                self.has_answered(who, false);
                let at = self.structure(body).pos;
                self.name_from_the_dead(at, events);
            }
            (RiteId::WardTheThreshold, Target::Doorway(door)) => {
                let tier = self.player().character.skill(Skill::Witchcraft) as u32;
                self.sorcery.wards.push(Ward {
                    pos: door,
                    until: self.turn() + d.ward_turns * strength as u64,
                    tier,
                    told: false,
                });
                say(
                    events,
                    format!(
                        "You draw the line across the threshold in ash. For {} turns nothing dead of tier {tier} or less will cross it.",
                        d.ward_turns * strength as u64
                    ),
                );
            }
            (RiteId::StillTheRestless, Target::Dead(first)) => {
                let here = self.player().pos;
                let mut stilled = vec![first];
                if strength > 1 {
                    stilled.extend(
                        self.actors()
                            .filter(|(id, a)| {
                                *id != first
                                    && *id != ActorId::PLAYER
                                    && a.alive
                                    && Self::is_the_dead(a.kind)
                                    && a.mind.state != State::Dormant
                                    && a.pos.level == here.level
                                    && a.pos.distance(here) <= d.still_reach
                            })
                            .map(|(id, _)| id),
                    );
                }
                for id in stilled {
                    let name = self.actor(id).kind.name();
                    let actor = &mut self.actors[id.0 as usize];
                    actor.mind.state = State::Dormant;
                    actor.mind.last_known = None;
                    actor.mind.arrived_at = None;
                    actor.grabbing = false;
                    say(
                        events,
                        format!("The {name} stops, sways, and folds down where it stands. It will lie until it is disturbed."),
                    );
                }
            }
            (RiteId::Unseal, Target::Seal(seal)) => {
                let st = &mut self.structures[seal.0 as usize];
                let name = st.kind.name();
                if st.locked {
                    st.locked = false;
                    say(
                        events,
                        format!("Something in the {name} turns over, slowly, with no sound at all. It is unlocked."),
                    );
                } else {
                    st.state = OpenState::Open;
                    st.stuck = Stuck::No;
                    say(
                        events,
                        format!("The {name} is simply no longer shut. There was no sound."),
                    );
                }
                self.vault_forced(seal);
            }
            (RiteId::BlackFire, Target::Foe(foe)) => {
                let Some(stats) = self.actor(foe).kind.stats() else {
                    return;
                };
                let name = self.actor(foe).kind.name();
                let dealt = d.fire_damage * strength as i32;
                let mut line = format!(
                    "Black fire goes from your hand to the {name} and climbs it: {dealt}, and armour is nothing to it. "
                );
                let hits = match wound::classify(dealt, stats.threshold) {
                    Hurt::None => {
                        line += "It shrugs the fire off.";
                        0
                    }
                    Hurt::Graze(_) | Hurt::Light => {
                        line += &format!("The {name} is hurt.");
                        1
                    }
                    Hurt::Serious => {
                        line += &format!("The {name} is badly hurt.");
                        2
                    }
                    Hurt::Mortal => {
                        line += "It is enough.";
                        stats.hits
                    }
                };
                say(events, line);
                self.hurt_creature(foe, hits, events);
            }
            _ => {}
        }
    }

    // ---- the dead speak ------------------------------------------------

    pub(crate) fn the_dead_answer(
        &mut self,
        who: Speaker,
        question: Question,
        events: &mut Vec<Event>,
    ) {
        let d = rites();
        let at = self.speaker_pos(who);
        let dead = self.dead_of(who);
        let here = self.player().pos;
        let knows = d.body_knows;
        say(
            events,
            match dead {
                Some(dead) => dead.asked(question.words()),
                None => format!(
                    "You ask: \"{}\" The jaw does not move. The answer is in your own mouth, in a voice that is not yours.",
                    question.words()
                ),
            },
        );
        let (spoken, told): (String, String) = match question {
            Question::WhatKilledYou => {
                let traps: Vec<usize> = (0..self.traps.len())
                    .filter(|t| {
                        let trap = &self.traps[*t];
                        !trap.found
                            && !trap.disarmed
                            && trap.pos.level == at.level
                            && trap.pos.distance(at) <= knows
                    })
                    .collect();
                let worst = self
                    .actors()
                    .filter(|(id, a)| {
                        *id != ActorId::PLAYER
                            && a.alive
                            && a.pos.level == at.level
                            && a.pos.distance(at) <= knows
                            && a.kind.stats().is_some()
                            && self.gang_of(*id).is_none()
                            && self.hand_of(*id).is_none()
                    })
                    .max_by_key(|(id, a)| (a.kind.stats().map_or(0, |s| s.tier), id.0))
                    .map(|(_, a)| (a.kind.name(), Dir8::toward(at, a.pos)));
                if !traps.is_empty() {
                    let n = traps.len();
                    for t in traps {
                        self.traps[t].found = true;
                    }
                    if let Some(dead) = dead {
                        let t = remains::words();
                        let line = if n == 1 { &t.traps_one } else { &t.traps };
                        (
                            dead.tells_death().to_string(),
                            line.replace("{n}", &n.to_string()),
                        )
                    } else {
                        (
                            "The place itself. I did not see it.".to_string(),
                            format!(
                                "You know, as it knew too late, where {} near here: {}.",
                                if n == 1 {
                                    "the trap lies"
                                } else {
                                    "the traps lie"
                                },
                                if n == 1 {
                                    "it is marked for you now".to_string()
                                } else {
                                    format!("all {n} are marked for you now")
                                }
                            ),
                        )
                    }
                } else if let Some(dead) = dead {
                    let near = worst.map_or(String::new(), |(name, dir)| {
                        let way = dir.map_or(String::new(), |d| format!(", to the {}", d.name()));
                        remains::words()
                            .near
                            .replace("{name}", name)
                            .replace("{dir}", &way)
                    });
                    (dead.tells_death().to_string(), near)
                } else if let Some((name, dir)) = worst {
                    (
                        format!(
                            "The {name}. It is still here{}.",
                            dir.map_or(String::new(), |d| format!(", to the {}", d.name()))
                        ),
                        String::new(),
                    )
                } else {
                    (
                        "Fever, and the dark, and nobody coming.".to_string(),
                        "Nothing near here would kill you the same way.".to_string(),
                    )
                }
            }
            Question::WhatDidYouGuard => {
                let hidden: Vec<StructureId> = self
                    .structures()
                    .filter(|(_, s)| {
                        s.hidden
                            && !s.gone
                            && s.pos.level == at.level
                            && s.pos.distance(at) <= knows
                    })
                    .map(|(id, _)| id)
                    .collect();
                let sealed = self
                    .structures()
                    .filter(|(_, s)| {
                        !s.gone
                            && !s.hidden
                            && s.burial.is_some()
                            && s.pos.level == at.level
                            && s.pos.distance(at) <= knows
                    })
                    .count();
                if hidden.is_empty() {
                    (
                        "Only what you see.".to_string(),
                        format!(
                            "There is nothing hidden within {knows} tiles, and {sealed} of the dead near here still lie with their goods."
                        ),
                    )
                } else {
                    let n = hidden.len();
                    for id in hidden {
                        let st = &mut self.structures[id.0 as usize];
                        st.hidden = false;
                        if st.kind == StructureKind::SecretDoor {
                            st.kind = StructureKind::Door;
                        }
                    }
                    (
                        "What they walled up. What they put under the floor.".to_string(),
                        format!(
                            "{} within {knows} tiles {} shown to you.",
                            if n == 1 {
                                "One hidden place".to_string()
                            } else {
                                format!("{n} hidden places")
                            },
                            if n == 1 { "is" } else { "are" }
                        ),
                    )
                }
            }
            Question::WhereIsTheWay => {
                let level = &self.levels[here.level];
                let mut best: Option<(u32, GridPos, i32)> = None;
                for y in 0..level.height {
                    for x in 0..level.width {
                        let Some(change) = level.tile(x, y).level_change() else {
                            continue;
                        };
                        let p = GridPos::new(here.level, x, y);
                        let far = p.distance(here);
                        // Up before down: the dead are asked the way out.
                        let key = far + if change > 0 { 10_000 } else { 0 };
                        if best.is_none_or(|(b, _, _)| key < b) {
                            best = Some((key, p, change));
                        }
                    }
                }
                match best {
                    Some((_, p, change)) => {
                        let width = self.levels[p.level].width;
                        self.levels[p.level].remember((p.y * width + p.x) as usize);
                        let paces = p.distance(here);
                        let spoken = format!(
                            "{}, {paces} {}. {}.",
                            Dir8::toward(here, p).map_or("Here", |d| match d {
                                Dir8::N => "North",
                                Dir8::NE => "North-east",
                                Dir8::E => "East",
                                Dir8::SE => "South-east",
                                Dir8::S => "South",
                                Dir8::SW => "South-west",
                                Dir8::W => "West",
                                Dir8::NW => "North-west",
                            }),
                            if paces == 1 { "pace" } else { "paces" },
                            if change < 0 {
                                "The way up"
                            } else {
                                "The way down, and no other"
                            }
                        );
                        (spoken, "It is on your map now.".to_string())
                    }
                    None => (
                        "There is no way. There was never a way.".to_string(),
                        "This level has no stair.".to_string(),
                    ),
                }
            }
            Question::WhoLiesBeyond => {
                let room = (0..self.rooms.len()).find(|n| self.rooms[*n].holds(at));
                let mut kinds: Vec<(&'static str, u32, Option<Dir8>)> = Vec::new();
                for (id, a) in self.actors() {
                    if id == ActorId::PLAYER
                        || !a.alive
                        || a.pos.level != at.level
                        || a.pos.distance(at) > knows
                        || a.kind.stats().is_none()
                        || self.hand_of(id).is_some()
                        || room.is_some_and(|n| self.rooms[n].holds(a.pos))
                    {
                        continue;
                    }
                    let name = a.kind.name();
                    match kinds.iter_mut().find(|(n, _, _)| *n == name) {
                        Some(row) => row.1 += 1,
                        None => kinds.push((name, 1, Dir8::toward(at, a.pos))),
                    }
                }
                if kinds.is_empty() {
                    (
                        "Nobody. We are alone.".to_string(),
                        format!("Nothing walks or waits within {knows} tiles of this room."),
                    )
                } else {
                    let list: Vec<String> = kinds
                        .iter()
                        .map(|(name, n, dir)| {
                            format!(
                                "{n} {name}{}",
                                dir.map_or(String::new(), |d| format!(" to the {}", d.name()))
                            )
                        })
                        .collect();
                    (format!("{}.", list.join("; ")), String::new())
                }
            }
        };
        events.push(Event::Whisper(spoken));
        if !told.is_empty() {
            say(events, told);
        }
    }

    // ---- the bound whisperer --------------------------------------------

    /// The bound whisperer goes ahead and tells what is in the nearest
    /// room the looter is not standing in.
    pub(crate) fn ask_scout(&mut self, events: &mut Vec<Event>) -> u32 {
        if !self.sorcery.bound || self.haunt.is_none() {
            say(events, "Nothing is bound to you to ask.");
            return 0;
        }
        self.scout_room(false, events)
    }
    pub(crate) fn scout_room(&mut self, volunteer: bool, events: &mut Vec<Event>) -> u32 {
        let d = rites();
        let here = self.player().pos;
        let centre = |r: &crate::restock::Room| {
            GridPos::new(
                r.level as usize,
                r.rect.0 + r.rect.2 / 2,
                r.rect.1 + r.rect.3 / 2,
            )
        };
        let room = (0..self.rooms.len())
            .filter(|n| {
                let r = &self.rooms[*n];
                r.level as usize == here.level
                    && !r.holds(here)
                    && centre(r).distance(here) <= d.ask_reach
            })
            .min_by_key(|n| (centre(&self.rooms[*n]).distance(here), *n));
        let nerve = self.nerve();
        let player = self.player_mut();
        if !volunteer {
            player.dread += d.ask_dread;
        } else if room.is_none() {
            return 0;
        }
        let dread = player.dread.min(nerve);
        let Some(n) = room else {
            say(
                events,
                format!("It goes, and comes back with nothing: there is no room near enough. Dread {dread} of {nerve}."),
            );
            return 100;
        };
        let room = self.rooms[n].clone();
        let mut kinds: Vec<(&'static str, u32)> = Vec::new();
        for (id, a) in self.actors() {
            if id == ActorId::PLAYER || !a.alive || !room.holds(a.pos) || a.kind.stats().is_none() {
                continue;
            }
            let name = a.kind.name();
            match kinds.iter_mut().find(|(k, _)| *k == name) {
                Some(row) => row.1 += 1,
                None => kinds.push((name, 1)),
            }
        }
        let stores = self
            .structures()
            .filter(|(_, s)| {
                !s.gone
                    && room.holds(s.pos)
                    && (s.burial.is_some()
                        || s.container
                            .is_some_and(|c| !self.container(c).items().is_empty()))
            })
            .count();
        let loose = {
            let (x, y, w, h) = room.rect;
            let level = &self.levels[here.level];
            (y..y + h)
                .flat_map(|py| (x..x + w).map(move |px| (px, py)))
                .filter_map(|(px, py)| level.cell(px, py))
                .map(|c| c.items.len())
                .sum::<usize>()
        };
        let dir = Dir8::toward(here, centre(&room)).map_or("close by", |d| d.name());
        let who = if kinds.is_empty() {
            "nothing that moves".to_string()
        } else {
            kinds
                .iter()
                .map(|(k, n)| format!("{n} {k}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        say(events, "It goes ahead, and is back at your shoulder.");
        events.push(Event::Whisper(format!(
            "The room to the {dir}: {who}. {} that hold something, and {} lying loose.",
            match stores {
                0 => "No tombs or chests".to_string(),
                1 => "One tomb or chest".to_string(),
                n => format!("{n} tombs or chests"),
            },
            match loose {
                0 => "nothing".to_string(),
                1 => "one thing".to_string(),
                n => format!("{n} things"),
            }
        )));
        if !volunteer {
            say(events, format!("Dread {dread} of {nerve}."));
        }
        100
    }

    // ---- for the tests and the scripts -----------------------------------

    /// How the looter stands with sorcery, on one line.
    pub fn sorcery_line(&self) -> String {
        let s = &self.sorcery;
        format!(
            "marks {} rites {} light {} dark {} wards {} bound {} years {}",
            s.marks,
            s.known.iter().map(|r| r.id()).collect::<Vec<_>>().join(","),
            self.corpse_light_left(),
            self.darkened(),
            s.wards.len(),
            s.bound,
            s.years
        )
    }

    /// Sets the looter's marks outright.
    pub fn set_marks(&mut self, marks: u8) {
        self.sorcery.marks = marks;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::camp::{Deal, Trader};
    use crate::entity::ItemLocation;

    const ROOM: &[&str] = &[
        "##########",
        "#@...+...#",
        "#....#...#",
        "#....#...#",
        "##########",
    ];

    fn world(background: Background) -> World {
        let mut w = World::from_rows(ROOM, background, 3);
        w.player_mut().dread = 0;
        w
    }

    /// A cold light to see by, with nothing paid for it.
    fn lit(w: &mut World) {
        w.sorcery.light_until = w.turn() + 5_000;
        w.refresh_sight();
    }

    fn messages(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) | Event::Whisper(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Seeds the dice of play so that the next two d6 are these.
    fn dice(w: &mut World, want: (i32, i32)) {
        for seed in 0..100_000 {
            let mut rng = crate::rng::Rng::new(seed);
            if (rng.range(1, 6), rng.range(1, 6)) == want {
                w.play_rng = crate::rng::Rng::new(seed);
                return;
            }
        }
        panic!("no seed rolls {want:?}");
    }

    fn give(w: &mut World, kind: ItemKind) -> ItemId {
        let bag = w.player_bag().expect("a bag");
        w.spawn_item(kind, ItemLocation::Container(bag))
            .expect("room in the bag")
    }

    fn put(w: &mut World, x: i32, y: i32) {
        w.player_mut().pos = GridPos::new(1, x, y);
        w.refresh_sight();
    }

    fn risen(w: &mut World, kind: ActorKind, x: i32, y: i32, state: State) -> ActorId {
        let id = w
            .spawn_actor(kind, GridPos::new(1, x, y))
            .expect("a free tile");
        let a = &mut w.actors[id.0 as usize];
        a.mind.state = state;
        a.revealed = true;
        a.met = true;
        id
    }

    fn rite(w: &mut World, rite: RiteId, choice: RiteChoice, roll: (i32, i32)) -> String {
        w.teach(rite);
        dice(w, roll);
        messages(&w.perform(Action::Rite(rite, choice)))
    }

    #[test]
    fn cast_reports_only_real_payments_and_never_a_refused_action() {
        let mut w = world(Background::Mage);
        let events = w.perform(Action::Rite(RiteId::BlackFire, RiteChoice::None));
        assert!(!events.iter().any(|e| matches!(e, Event::Cast(_))));
        w.teach(RiteId::CorpseLight);
        dice(&mut w, (6, 6));
        let events = w.perform(Action::Rite(RiteId::CorpseLight, RiteChoice::None));
        let cast = events
            .iter()
            .find_map(|e| match e {
                Event::Cast(c) => Some(c),
                _ => None,
            })
            .unwrap();
        assert_eq!(cast.prices, [Price::Nerve(1)]);
        assert_eq!(cast.outcome, CastOutcome::Critical);
        assert_eq!(cast.from, w.player().pos);
        assert_eq!(cast.to, cast.from);
    }

    #[test]
    fn the_file_holds_the_eight_rites_and_every_one_has_a_price() {
        let d = rites();
        // Eight that anyone may learn, three of hers and seven later.
        assert_eq!(d.rites.len(), 18);
        assert_eq!(RiteId::every().count(), 18);
        for id in RiteId::every() {
            assert!(!id.def().prices.is_empty(), "{id:?}");
            assert_eq!(RiteId::from_id(id.id()), Some(id));
        }
        assert!(RiteData::parse("(rites: [])").is_err());
        // Scrolls are spread over all eight.
        let mut seen: Vec<RiteId> = (0..200).map(RiteId::of_scroll).collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), 8);
        // None of hers is ever found on a scroll.
        assert!(seen.iter().all(|r| !RiteId::HERS.contains(r)));
    }

    #[test]
    fn a_sorcerer_begins_with_a_mark_and_the_rite_it_bought() {
        let w = world(Background::Sorcerer);
        assert_eq!(w.sorcerer_marks(), 1);
        assert!(w.knows(RiteId::BloodMend));
        let scrolls = w.carried_scrolls();
        assert_eq!(scrolls.len(), 1);
        assert_ne!(scrolls[0].1, RiteId::BloodMend);
        assert!(w
            .item(scrolls[0].0)
            .display_name()
            .starts_with("scroll of "));
        // Nobody else has made a bargain.
        let w = world(Background::Thief);
        assert_eq!(w.sorcerer_marks(), 0);
        assert!(w.sorcery().known.is_empty());
        assert!(w.rite_rows().is_empty());
    }

    #[test]
    fn nerve_is_paid_in_dread_and_the_corpse_light_burns_its_turns() {
        let mut w = world(Background::Sorcerer);
        assert!(!w.is_visible(GridPos::new(1, 4, 3)));
        let said = rite(&mut w, RiteId::CorpseLight, RiteChoice::None, (5, 4));
        assert!(said.contains("grey light"), "{said}");
        assert_eq!(w.player().dread, 2);
        assert!(w.corpse_light());
        assert_eq!(w.corpse_light_left(), rites().light_turns - 5);
        assert!(w.is_visible(GridPos::new(1, 4, 3)));
        assert!(w.carried_light().is_none());
        // It wears off.
        w.sorcery.light_until = w.turn() + 1;
        let said = messages(&w.perform(Action::Wait));
        assert!(said.contains("thins and is gone"), "{said}");
        assert!(!w.corpse_light());
    }

    #[test]
    fn a_failed_rite_takes_its_price_and_a_critical_takes_half() {
        // A thief with no craft: 2d6 of 5 plus 3 against Standard.
        let mut w = world(Background::Thief);
        let said = rite(&mut w, RiteId::CorpseLight, RiteChoice::None, (2, 3));
        assert!(said.contains("has failed"), "{said}");
        assert_eq!(w.player().dread, 2);
        assert!(!w.corpse_light());
        // Double sixes: it works whatever the craft, for half the dread.
        let mut w = world(Background::Thief);
        rite(&mut w, RiteId::CorpseLight, RiteChoice::None, (6, 6));
        assert_eq!(w.player().dread, 1);
        assert!(w.corpse_light());
    }

    #[test]
    fn a_steady_rite_that_fails_takes_nothing_and_a_second_price_trades() {
        let skilled = |rating: u8| {
            let mut w = world(Background::Thief);
            while w.player().character.skill(Skill::Witchcraft) < rating {
                w.player_mut().character.raise_skill(Skill::Witchcraft);
            }
            w
        };
        // Standard and failed: nothing taken from the steady.
        let mut w = skilled(4);
        let said = rite(&mut w, RiteId::CorpseLight, RiteChoice::None, (1, 2));
        assert!(said.contains("Nothing answers"), "{said}");
        assert_eq!(w.player().dread, 0);
        // A fumble still costs.
        let mut w = skilled(4);
        rite(&mut w, RiteId::CorpseLight, RiteChoice::None, (1, 1));
        assert!(w.player().dread > 0);

        // Second price: blood as nerve while the nerve holds, nerve as
        // blood when it would not.
        let mut w = skilled(6);
        let mut events = Vec::new();
        assert_eq!(
            w.second_price(Price::Blood, &mut events),
            Price::Nerve(BLOOD_AS_NERVE)
        );
        w.player_mut().dread = w.nerve() - 1;
        assert_eq!(w.second_price(Price::Nerve(2), &mut events), Price::Blood);
        assert_eq!(w.second_price(Price::Blood, &mut events), Price::Blood);
        let w = skilled(5);
        assert_eq!(w.second_price(Price::Blood, &mut events), Price::Blood);
    }

    #[test]
    fn a_false_grave_has_neither_a_voice_nor_wrappings() {
        use crate::brew::Gather;
        use crate::burials::{Decoy, Hazards, Kind, Profile, Wealth};

        let mut w = world(Background::Sorcerer);
        let false_grave = w.spawn_structure(StructureKind::Sarcophagus, GridPos::new(1, 2, 1));
        let coffin = w.spawn_structure(StructureKind::Coffin, GridPos::new(1, 1, 2));
        w.levels[1].set_zone(2, 1, 1);
        w.levels[1].set_zone(1, 2, 1);
        w.burial_profiles.push(Profile {
            kind: Kind::Priest,
            wealth: Wealth::Modest,
            hazards: Hazards::Clear,
            decoy: Some(Decoy {
                false_grave,
                coffin,
            }),
        });
        w.structures[coffin.0 as usize].hidden = true;
        assert!(w.rite_target(RiteId::SpeakWithTheDead).is_err());
        w.structures[false_grave.0 as usize].state = OpenState::Open;
        assert!(!w.gatherable().contains(&Gather::Cloth));
        assert!(w.rite_target(RiteId::SpeakWithTheDead).is_err());

        w.structures[coffin.0 as usize].hidden = false;
        assert!(matches!(
            w.rite_target(RiteId::SpeakWithTheDead),
            Ok(Target::Body(id)) if id == coffin
        ));
        w.structures[coffin.0 as usize].state = OpenState::Open;
        assert!(w.gatherable().contains(&Gather::Cloth));
    }

    #[test]
    fn blood_is_a_light_wound_and_the_dead_answer_truly() {
        let mut w = world(Background::Sorcerer);
        let body = w.spawn_structure(StructureKind::Remains, GridPos::new(1, 2, 1));
        // Nothing to ask, away from it.
        put(&mut w, 3, 3);
        let said = rite(
            &mut w,
            RiteId::SpeakWithTheDead,
            RiteChoice::Ask(Question::WhoLiesBeyond),
            (5, 4),
        );
        assert!(said.contains("no body beside you"), "{said}");
        assert!(w.player().health.wounds.is_empty());

        put(&mut w, 1, 1);
        risen(&mut w, ActorKind::BoneWalker, 7, 2, State::Dormant);
        let said = rite(
            &mut w,
            RiteId::SpeakWithTheDead,
            RiteChoice::Ask(Question::WhoLiesBeyond),
            (5, 4),
        );
        assert!(said.contains("1 bone-walker to the east"), "{said}");
        assert_eq!(w.player().health.wounds.len(), 1);
        assert_eq!(w.player().health.wounds[0].severity, Severity::Light);

        // What it guarded: the hidden place is shown.
        let niche = w.spawn_structure(StructureKind::Niche, GridPos::new(1, 4, 3));
        w.structures[niche.0 as usize].hidden = true;
        let said = rite(
            &mut w,
            RiteId::SpeakWithTheDead,
            RiteChoice::Ask(Question::WhatDidYouGuard),
            (5, 4),
        );
        assert!(said.contains("One hidden place"), "{said}");
        assert!(!w.structure(niche).hidden);
        assert!(!w.structure(body).gone);
    }

    #[test]
    fn asking_the_dead_reveals_wall_caches_but_leaves_the_goods_out_of_reach() {
        let mut w = world(Background::Sorcerer);
        w.spawn_structure(StructureKind::Remains, GridPos::new(1, 2, 1));
        let stone = w.spawn_structure(StructureKind::Flagstone, GridPos::new(1, 1, 0));
        let niche = w.spawn_structure(StructureKind::Niche, GridPos::new(1, 0, 1));
        for id in [stone, niche] {
            w.structures[id.0 as usize].hidden = true;
        }
        rite(
            &mut w,
            RiteId::SpeakWithTheDead,
            RiteChoice::Ask(Question::WhatDidYouGuard),
            (5, 4),
        );
        for id in [stone, niche] {
            let st = w.structure(id);
            assert!(!st.hidden);
            assert!(!w.storage_in_reach(st.container.unwrap()));
        }
        assert!(w.masonry_command(stone).is_some());
    }

    #[test]
    fn an_offering_is_burned_and_the_ward_holds_the_lesser_dead() {
        let mut w = world(Background::Sorcerer);
        put(&mut w, 4, 1);
        // With nothing to burn it is not begun.
        w.teach(RiteId::WardTheThreshold);
        let events = w.perform(Action::Rite(RiteId::WardTheThreshold, RiteChoice::None));
        let said = messages(&events);
        assert!(said.contains("worth 50 silver"), "{said} {events:?}");
        assert!(w.wards().is_empty());

        let cheap = give(&mut w, ItemKind::Ring);
        let mask = give(&mut w, ItemKind::BurialMask);
        let said = rite(&mut w, RiteId::WardTheThreshold, RiteChoice::None, (5, 4));
        assert!(said.contains("offering is taken"), "{said}");
        assert!(!w.carried_items().contains(&mask));
        assert!(w.carried_items().contains(&cheap));
        let door = GridPos::new(1, 5, 1);
        assert_eq!(w.wards().len(), 1);
        assert_eq!(w.wards()[0].pos, door);
        assert_eq!(w.wards()[0].tier, 4);

        // A bone-walker hunting from the far room does not cross.
        w.structures
            .iter_mut()
            .filter(|s| s.kind == StructureKind::Door)
            .for_each(|s| s.state = OpenState::Open);
        let walker = risen(&mut w, ActorKind::BoneWalker, 7, 1, State::Hunting);
        lit(&mut w);
        let mut said = String::new();
        for _ in 0..12 {
            said += &messages(&w.perform(Action::Wait));
        }
        assert!(w.actor(walker).pos.x > 5, "{:?}", w.actor(walker).pos);
        assert!(said.contains("stops as if at a wall"), "{said}");
        // It wears away, and then it comes.
        w.sorcery.wards[0].until = w.turn() + 1;
        let said = messages(&w.perform(Action::Wait));
        assert!(said.contains("worn away"), "{said}");
        for _ in 0..6 {
            w.perform(Action::Wait);
        }
        assert!(w.actor(walker).pos.x <= 5);
    }

    #[test]
    fn attention_is_heard_by_the_dead_and_the_restless_are_stilled() {
        let mut w = world(Background::Sorcerer);
        put(&mut w, 2, 2);
        lit(&mut w);
        let walker = risen(&mut w, ActorKind::BoneWalker, 4, 2, State::Hunting);
        let sleeper = risen(&mut w, ActorKind::BoneWalker, 1, 3, State::Dormant);
        w.actors[sleeper.0 as usize].revealed = false;
        let said = rite(&mut w, RiteId::StillTheRestless, RiteChoice::None, (5, 4));
        assert!(said.contains("folds down where it stands"), "{said}");
        assert!(said.contains("no sound the living can hear"), "{said}");
        assert_eq!(w.actor(walker).mind.state, State::Dormant);
        // The one that slept heard the price being paid.
        assert_ne!(w.actor(sleeper).mind.state, State::Dormant);
    }

    #[test]
    fn years_come_off_an_attribute_for_good_and_the_seal_opens_in_silence() {
        let mut w = world(Background::Sorcerer);
        put(&mut w, 4, 1);
        let wall = w.spawn_structure(StructureKind::BrickedWall, GridPos::new(1, 4, 2));
        let was = w.player().character.attribute(Attribute::Strength);
        // The choice must be made.
        let said = rite(&mut w, RiteId::Unseal, RiteChoice::None, (6, 5));
        assert!(said.contains("Choose what the years"), "{said}");
        let said = rite(
            &mut w,
            RiteId::Unseal,
            RiteChoice::Give(Attribute::Strength),
            (6, 5),
        );
        assert!(said.contains("no longer shut"), "{said}");
        assert_eq!(w.structure(wall).state, OpenState::Open);
        assert_eq!(w.player().character.attribute(Attribute::Strength), was - 1);
        assert_eq!(w.sorcery().years, 1);
        assert_eq!(w.loudest, 0);
        // A lock, the same way.
        let chest = w.spawn_structure(StructureKind::Chest, GridPos::new(1, 3, 2));
        w.structures[chest.0 as usize].locked = true;
        rite(
            &mut w,
            RiteId::Unseal,
            RiteChoice::Give(Attribute::Agility),
            (6, 5),
        );
        assert!(!w.structure(chest).locked);
    }

    #[test]
    fn a_mark_closes_a_wound_and_the_ladder_is_climbed_a_rung_at_a_time() {
        let mut w = world(Background::Sorcerer);
        let said = rite(&mut w, RiteId::BloodMend, RiteChoice::None, (5, 4));
        assert!(said.contains("no serious wound"), "{said}");
        assert_eq!(w.sorcerer_marks(), 1);
        let mut events = Vec::new();
        w.add_wound(Location::Legs, Severity::Serious, &mut events);
        let cast_at = w.time().div_ceil(crate::schedule::TURN);
        let said = rite(&mut w, RiteId::BloodMend, RiteChoice::None, (5, 4));
        assert!(said.contains("draws shut"), "{said}");
        let wound = w.player().health.wounds[0];
        assert_eq!(wound.severity, Severity::Light);
        let day = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;
        assert_eq!(w.light_wound_due(0), Some(cast_at + day / 2));
        assert!(wound.treated);
        assert_eq!(w.sorcerer_marks(), 2);
        assert_eq!(w.mark_surcharge(), 10);
        assert_eq!(w.mark_hush(), 1);
        assert_eq!(w.mark_refusal(), Refuse::Nobody);

        // The third mark is a new rung, and it is told.
        let mut events = Vec::new();
        w.add_marks(1, &mut events);
        assert!(messages(&events).contains("no longer fogs"));
        assert_eq!(w.mark_surcharge(), 25);
        assert_eq!(w.mark_refusal(), Refuse::Hired);
        assert!(w.whisperers_are_company());
        w.set_marks(5);
        assert_eq!(w.mark_refusal(), Refuse::Most);
        w.set_marks(9);
        assert_eq!(w.mark_refusal(), Refuse::All);
    }

    #[test]
    fn the_lesser_dead_leave_the_marked_alone_until_they_are_struck() {
        let mut w = world(Background::Sorcerer);
        put(&mut w, 2, 2);
        let walker = risen(&mut w, ActorKind::BoneWalker, 4, 2, State::Idle);
        assert!(w.creature_sees_player(walker));
        w.set_marks(3);
        assert!(w.dead_ignore(walker));
        assert!(!w.creature_sees_player(walker));
        for _ in 0..5 {
            w.perform(Action::Wait);
        }
        assert_ne!(w.actor(walker).mind.state, State::Hunting);
        // Struck, it remembers what the living are.
        let mut events = Vec::new();
        w.hurt_creature(walker, 1, &mut events);
        assert!(!w.dead_ignore(walker));
        assert!(w.creature_sees_player(walker));
        // The living are not fooled.
        let rats = risen(&mut w, ActorKind::RatPack, 3, 3, State::Idle);
        assert!(!w.dead_ignore(rats));
    }

    #[test]
    fn a_bound_risen_follows_for_a_day_and_strikes_what_hunts_the_looter() {
        let mut w = world(Background::Sorcerer);
        lit(&mut w);
        put(&mut w, 2, 2);
        let walker = risen(&mut w, ActorKind::BoneWalker, 4, 2, State::Idle);
        // Nothing within reach that the rite can hold: refused.
        let mut far = world(Background::Sorcerer);
        lit(&mut far);
        let said = rite(&mut far, RiteId::BindTheRisen, RiteChoice::None, (6, 6));
        assert!(said.contains("None of the risen"), "{said}");
        let said = rite(&mut w, RiteId::BindTheRisen, RiteChoice::None, (6, 6));
        assert!(said.contains("follow you until tomorrow"), "{said}");
        let (bound, until) = w.sorcery.bound_dead.expect("one is bound");
        assert_eq!(bound, walker);
        assert!(until + 100 >= w.turn() + rites().bind_turns);
        // It keeps near the looter as the looter goes.
        put(&mut w, 1, 3);
        for _ in 0..6 {
            w.perform(Action::Wait);
        }
        assert!(w.actor(walker).pos.distance(w.player().pos) <= 2);
        assert_ne!(w.actor(walker).mind.state, State::Hunting);
        // What comes for the looter meets it first.
        let at = w.actor(walker).pos;
        let spot = [
            (1, 0),
            (0, 1),
            (-1, 0),
            (0, -1),
            (1, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
        ]
        .into_iter()
        .map(|(dx, dy)| at.offset(dx, dy))
        .find(|p| w.is_passable(*p) && *p != w.player().pos)
        .unwrap();
        let rats = risen(&mut w, ActorKind::RatPack, spot.x, spot.y, State::Hunting);
        let mut struck = false;
        for _ in 0..6 {
            struck |= w
                .perform(Action::Wait)
                .iter()
                .any(|e| matches!(e, Event::Attack(r) if r.label.starts_with("Your bound")));
        }
        assert!(struck);
        assert!(!w.actor(rats).alive || w.actor(rats).hits_taken > 0);
        // Its day out, it is its own again.
        w.sorcery.bound_dead = Some((walker, w.turn() + 1));
        let mut said = String::new();
        for _ in 0..3 {
            said.push_str(&messages(&w.perform(Action::Wait)));
        }
        assert!(w.sorcery.bound_dead.is_none());
        assert!(
            said.contains("its own again") || !w.actor(walker).alive,
            "{said}"
        );
    }

    #[test]
    fn red_sight_shows_the_living_through_stone_and_the_blood_rite_wants_the_deep() {
        let mut w = world(Background::Sorcerer);
        lit(&mut w);
        put(&mut w, 2, 2);
        let rats = risen(&mut w, ActorKind::RatPack, 7, 3, State::Idle);
        assert!(!w.is_visible(w.actor(rats).pos));
        assert!(!w.red_sighted(rats));
        let said = rite(&mut w, RiteId::RedSight, RiteChoice::None, (6, 6));
        assert!(said.contains("fill with red"), "{said}");
        assert!(w.red_sighted(rats));
        // Not the dead that have no blood or body.
        w.sorcery.red_until = w.turn();
        assert!(!w.red_sighted(rats));
        // The blood rite is said only under the deepest field.
        let said = rite(&mut w, RiteId::BloodRite, RiteChoice::None, (6, 6));
        assert!(said.contains("deepest field"), "{said}");
        assert!(!w.story.blood_rite);
    }

    #[test]
    fn the_camp_charges_the_marked_more_and_then_shuts_its_doors() {
        let mut w = World::new_practice(
            5,
            "Ansa",
            Background::Sorcerer.character(),
            Some(Background::Sorcerer),
        );
        w.start_at_camp(300);
        let row = crate::data::data()
            .camp
            .stock
            .iter()
            .position(|s| s.trader == Trader::Smith && s.item == ItemKind::Sword)
            .expect("the smith sells swords");
        w.set_marks(0);
        let plain = w.buy_price(row).unwrap();
        w.set_marks(1);
        // To the nearest whole silver piece.
        let near = |a: u32, b: u32| a.abs_diff(b) <= 10;
        assert!(near(w.buy_price(row).unwrap(), plain * 110 / 100));
        w.set_marks(3);
        assert!(near(w.buy_price(row).unwrap(), plain * 125 / 100));
        assert!(w
            .mark_bar(Trader::Hiring, Deal::Hire(crate::hire::Trade::Porter))
            .is_some());
        assert!(w.mark_bar(Trader::Smith, Deal::Buy(row as u16)).is_none());
        w.set_marks(5);
        assert!(w.mark_bar(Trader::Smith, Deal::Buy(row as u16)).is_some());
        assert!(w.mark_bar(Trader::Fence, Deal::Deposit).is_none());
        assert!(w.mark_bar(Trader::Witch, Deal::Cleanse).is_none());
        w.set_marks(6);
        assert!(w.mark_bar(Trader::Fence, Deal::Deposit).is_some());
        // Daylight sits badly on the fifth rung.
        w.set_marks(5);
        let mut events = Vec::new();
        w.sorcery_turn(&mut events);
        let lit = crate::light::daylight(w.turn()) > 0;
        assert_eq!(w.player().character.sun_shy(), lit);
        if lit {
            let mods = check::standing_modifiers(&w.player().character, Skill::Lore);
            assert!(mods.iter().any(|m| m.label == "the mark in daylight"));
        }
    }

    #[test]
    fn black_fire_burns_through_armour_and_spirit_alike() {
        let mut w = world(Background::Sorcerer);
        put(&mut w, 1, 2);
        lit(&mut w);
        let wraith = risen(&mut w, ActorKind::Wraith, 4, 2, State::Hunting);
        let said = rite(&mut w, RiteId::BlackFire, RiteChoice::None, (6, 5));
        assert!(said.contains("Black fire goes from your hand"), "{said}");
        assert!(w.actor(wraith).hits_taken > 0 || !w.actor(wraith).alive);
        // Blood, and the dead hear it.
        assert_eq!(w.player().health.wounds.len(), 1);
        assert!(said.contains("no sound the living can hear"), "{said}");
        // Nothing to throw it at: nothing is paid.
        let mut w = world(Background::Sorcerer);
        let said = rite(&mut w, RiteId::BlackFire, RiteChoice::None, (6, 5));
        assert!(said.contains("nothing within"), "{said}");
        assert!(w.player().health.wounds.is_empty());
    }

    #[test]
    fn a_bound_whisperer_scouts_the_next_room_for_a_point_of_dread() {
        let mut w = world(Background::Sorcerer);
        let said = rite(&mut w, RiteId::BindAWhisperer, RiteChoice::None, (6, 5));
        assert!(said.contains("Nothing follows you"), "{said}");
        let mut events = Vec::new();
        assert!(w.whisperer_comes(None, &mut events));
        let said = rite(&mut w, RiteId::BindAWhisperer, RiteChoice::None, (6, 5));
        assert!(said.contains("bows its head"), "{said}");
        assert!(w.sorcery().bound);
        assert_eq!(w.sorcerer_marks(), 2);
        assert!(w.player().dread >= 3);
        assert!(w.whisperers_are_company());

        w.rooms.push(crate::restock::Room {
            level: 1,
            rect: (5, 0, 5, 5),
            zone: 0,
            lair: false,
            entered: false,
            news: None,
        });
        risen(&mut w, ActorKind::Shambler, 7, 2, State::Dormant);
        w.spawn_item(ItemKind::Ring, ItemLocation::Ground(GridPos::new(1, 8, 3)));
        assert!(w
            .rite_rows()
            .iter()
            .any(|r| r.act == Action::AskScout && r.live));
        let before = w.player().dread;
        let said = messages(&w.perform(Action::AskScout));
        assert!(said.contains("1 shambler"), "{said}");
        assert!(said.contains("one thing lying loose"), "{said}");
        assert!(w.player().dread > before);
    }

    #[test]
    fn every_miscast_does_what_the_table_says() {
        let fresh = || {
            let mut w = world(Background::Sorcerer);
            w.teach(RiteId::CorpseLight);
            w
        };
        let go = |w: &mut World, m: Miscast| {
            let mut events = Vec::new();
            w.miscast(
                m,
                RiteId::CorpseLight,
                Target::Nothing,
                RiteChoice::None,
                &mut events,
                &mut Vec::new(),
            );
            messages(&events)
        };
        assert_eq!(Miscast::from_d6(1), Miscast::PriceTwice);
        assert_eq!(Miscast::from_d6(6), Miscast::DoubleAndAged);

        let mut w = fresh();
        go(&mut w, Miscast::PriceTwice);
        assert_eq!(w.player().dread, 2);

        let mut w = fresh();
        let said = go(&mut w, Miscast::Reversed);
        assert!(said.contains("it is darkness"), "{said}");
        assert!(w.darkened() && !w.corpse_light());
        w.spawn_item(ItemKind::Torch, ItemLocation::Ground(GridPos::new(1, 3, 1)));
        let torch = ItemId(w.items.len() as u32 - 1);
        w.items[torch.0 as usize].lit = true;
        w.refresh_sight();
        assert!(!w.is_visible(GridPos::new(1, 4, 1)));
        w.sorcery.dark_until = w.turn() + 1;
        assert!(messages(&w.perform(Action::Wait)).contains("lifts"));
        w.refresh_sight();
        assert!(w.is_visible(GridPos::new(1, 4, 1)));

        let mut w = fresh();
        go(&mut w, Miscast::Whisperer);
        assert!(w.whisperer().is_some());
        assert!(w.sorcery().unbindable);
        let said = rite(&mut w, RiteId::BindAWhisperer, RiteChoice::None, (6, 5));
        assert!(said.contains("will not be bound"), "{said}");

        let mut w = fresh();
        let near = risen(&mut w, ActorKind::BoneWalker, 3, 3, State::Dormant);
        go(&mut w, Miscast::WakesTheDead);
        assert_eq!(w.actor(near).mind.state, State::Hunting);

        let mut w = fresh();
        go(&mut w, Miscast::Marked);
        assert_eq!(w.sorcerer_marks(), 2);

        let mut w = fresh();
        let was = w.player().character.attribute(Attribute::Endurance);
        go(&mut w, Miscast::DoubleAndAged);
        assert_eq!(
            w.player().character.attribute(Attribute::Endurance),
            was - 1
        );
        assert_eq!(w.corpse_light_left(), 2 * rites().light_turns);

        // Over many fumbles every row of the table comes up, and the
        // price is always gone.
        let mut seen = std::collections::HashSet::new();
        for seed in 0..60 {
            let mut w = fresh();
            w.play_rng = crate::rng::Rng::new(seed);
            let roll = w.play_rng.range(1, 6) as u32;
            seen.insert(roll);
        }
        assert_eq!(seen.len(), 6);
        let mut w = fresh();
        let said = rite(&mut w, RiteId::CorpseLight, RiteChoice::None, (1, 1));
        assert!(said.contains("A miscast"), "{said}");
        assert!(w.player().dread >= 2);
    }

    #[test]
    fn a_scroll_is_learned_kept_for_another_day_or_ruined() {
        let scroll_of = |w: &World| w.carried_scrolls()[0];
        // Learned: the scroll is used up.
        let mut w = world(Background::Sorcerer);
        let (scroll, _) = scroll_of(&w);
        let what = RiteId::CorpseLight;
        w.items[scroll.0 as usize].rite = Some(what);
        assert!(w
            .rite_rows()
            .iter()
            .any(|r| r.act == Action::Study(scroll) && r.live));
        dice(&mut w, (6, 5));
        let before = w.turn();
        let said = messages(&w.perform(Action::Study(scroll)));
        assert!(said.contains("come clear and stay"), "{said}");
        assert!(w.knows(what));
        assert!(w.carried_scrolls().is_empty());
        assert_eq!(w.turn() - before, rites().study_turns as u64);

        // Not understood: kept, and not tried again this expedition.
        let mut w = world(Background::Thief);
        let scroll = give(&mut w, ItemKind::Scroll);
        w.items[scroll.0 as usize].rite = Some(RiteId::Unseal);
        dice(&mut w, (2, 1));
        let said = messages(&w.perform(Action::Study(scroll)));
        assert!(said.contains("will not hold still"), "{said}");
        assert!(!w.knows(RiteId::Unseal));
        let said = messages(&w.perform(Action::Study(scroll)));
        assert!(said.contains("after the next expedition"), "{said}");
        w.camp.visit += 1;
        // A fumble ruins it.
        dice(&mut w, (1, 1));
        let said = messages(&w.perform(Action::Study(scroll)));
        assert!(said.contains("blackens"), "{said}");
        assert!(w.carried_scrolls().is_empty());

        // No more rites than Wisdom plus Witchcraft.
        let mut w = world(Background::Thief);
        let limit = w.rite_limit();
        for r in RiteId::ALL.into_iter().take(limit) {
            w.teach(r);
        }
        let scroll = give(&mut w, ItemKind::Scroll);
        w.items[scroll.0 as usize].rite = Some(RiteId::ALL[limit]);
        let said = messages(&w.perform(Action::Study(scroll)));
        assert!(said.contains("no more rites"), "{said}");
    }

    #[test]
    fn the_rites_screen_lists_each_choice_and_says_why_not() {
        let mut w = world(Background::Sorcerer);
        w.teach(RiteId::Unseal);
        w.teach(RiteId::SpeakWithTheDead);
        let rows = w.rite_rows();
        // Blood-mend, six ways to pay for Unseal, four questions, a scroll.
        assert_eq!(rows.len(), 1 + 6 + 4 + 1);
        let mend = &rows[0];
        assert!(!mend.live);
        assert!(mend.note.contains("no serious wound"));
        let study = rows.last().unwrap();
        assert!(study.label.starts_with("Study the scroll of"));
        assert!(study.note.contains("Lore at"));
        // An unknown rite is not performed.
        let said = messages(&w.perform(Action::Rite(RiteId::BlackFire, RiteChoice::None)));
        assert!(said.contains("do not know"), "{said}");
    }
}
