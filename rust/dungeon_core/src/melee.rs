//! Hand to hand: what a blow does beside taking Hits.
//!
//! Three things meet here. A blow lands on a **part** of a creature, and a
//! part that has had enough is maimed: a maimed arm strikes weakly, a
//! maimed leg halves the pace ([`World::wound_part`]). What the looter
//! strikes **with** decides how: edges bleed, points go past armour,
//! blunt weapons stagger. And creatures have **heavy moves** they show a
//! turn before they land ([`World::winds_up`], [`World::move_lands`]).
//! Whatever keeps one from landing leaves the creature wide open for the
//! looter's next turn.
//!
//! The numbers are in `data/melee.ron` and the words in
//! `data/text/melee.ron`. Nothing here draws on the world's dice: where a
//! blow lands and when a move comes are worked out from the moment itself
//! ([`World::lot`]), so that replays and the rest of the field roll as
//! they did.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::check::Modifier;
use crate::combat::{CreatureStats, Edge, Family, WeaponStats};
use crate::fight::Blow;
use crate::geom::{Dir8, GridPos};
use crate::noise::Sound;
use crate::path;
use crate::rng::Rng;
use crate::rules::{Attribute, Character, Skill};
use crate::schedule::TURN;
use crate::world::{Event, World};
use crate::wound::Location;

// ---- the files -------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    person: Vec<(Location, u32)>,
    beast: Vec<(Location, u32)>,
    beasts: Vec<ActorKind>,
    masses: Vec<ActorKind>,
    head: HeadRule,
    arms: ArmsRule,
    body: BodyRule,
    legs: LegsRule,
    bleed: BleedRule,
    point: PointRule,
    blunt: BluntRule,
    hew: i32,
    read: ReadRule,
    lore: i32,
    grit: GritRule,
    initiative: i32,
    open: i32,
    often: OftenRule,
    leap_again: u64,
    moves: Vec<Move>,
    weak: Vec<(ActorKind, Location)>,
}

#[derive(Debug, Deserialize)]
struct HeadRule {
    lost: u64,
    attack: i32,
}

#[derive(Debug, Deserialize)]
struct ArmsRule {
    attack: i32,
    damage: i32,
}

#[derive(Debug, Deserialize)]
struct BodyRule {
    defence: i32,
}

#[derive(Debug, Deserialize)]
struct LegsRule {
    step: u32,
}

#[derive(Debug, Deserialize)]
struct BleedRule {
    every: u32,
    hits: u8,
}

#[derive(Debug, Deserialize)]
struct PointRule {
    armour: i32,
    degree: i32,
}

#[derive(Debug, Deserialize)]
struct BluntRule {
    armour: i32,
    stagger: u64,
    steady: i32,
}

#[derive(Debug, Deserialize)]
struct ReadRule {
    base: i32,
    dark: i32,
    learnt: u8,
}

#[derive(Debug, Deserialize)]
struct GritRule {
    from: i32,
    step: i32,
}

#[derive(Debug, Deserialize)]
struct OftenRule {
    after: u8,
    chance: u32,
    most: u8,
}

/// The tiles a heavy move comes down on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Shape {
    /// Where the looter stands.
    Tile,
    /// That, and the tile to each side of it round the creature.
    Arc,
    /// Everything beside the creature.
    Around,
    /// Where the looter stands, from two or three tiles off.
    Leap,
    /// The whole line through the looter, as far as an arrow goes.
    Shot,
    /// No tile at all: whoever is in hearing.
    Cry,
}

impl Shape {
    /// Made from a distance, and not in place of a blow.
    fn is_far(self) -> bool {
        matches!(self, Shape::Leap | Shape::Shot | Shape::Cry)
    }
}

/// What a raised guard does against a heavy move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Against {
    /// Counts as it always does.
    Holds,
    /// Stops it dead.
    Turns,
    /// Is no use at all.
    Breaks,
}

/// A heavy move, as `data/melee.ron` has it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Move {
    pub id: String,
    pub by: Vec<ActorKind>,
    pub shape: Shape,
    pub attack: i32,
    pub damage: i32,
    pub guard: Against,
    #[serde(default)]
    pub holds: bool,
    #[serde(default)]
    pub arms: bool,
    #[serde(default)]
    pub fragile: bool,
}

/// The words of a heavy move.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveText {
    pub name: String,
    /// What shows it, for a looter who can read it.
    pub sign: String,
    /// "The ghoul ..." in the line of the roll.
    pub blow: String,
    pub miss: String,
    /// What to do about it.
    pub answer: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    hurt: String,
    maimed: String,
    state: String,
    bleeding: String,
    open: String,
    weak: String,
    maims: BTreeMap<Location, String>,
    bleeds: String,
    bled: String,
    staggers: String,
    unread: String,
    learnt: String,
    broken: String,
    shoved: String,
    turned: String,
    slipped: String,
    at_open: String,
    moves: BTreeMap<String, MoveText>,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let r: Rules = ron::from_str(include_str!("../../../data/melee.ron")).expect("data/melee.ron");
    for of in [&r.person, &r.beast] {
        let all: u32 = of.iter().map(|(_, n)| n).sum();
        assert_eq!(all, 10, "data/melee.ron: a blow lands somewhere, of ten");
    }
    for m in &r.moves {
        assert!(
            WORDS.moves.contains_key(&m.id),
            "data/text/melee.ron: no words for \"{}\"",
            m.id
        );
        for kind in &m.by {
            let far = m.shape.is_far();
            let alike = |o: &&Move| o.by.contains(kind) && o.shape.is_far() == far;
            let n = r.moves.iter().filter(alike).count();
            assert_eq!(n, 1, "data/melee.ron: {kind:?} has two moves for one place");
        }
    }
    r
});

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/melee.ron")).expect("data/text/melee.ron")
});

/// The heavy moves of a creature and their words: one for whoever stands
/// beside it, one to make from a distance, or neither.
pub fn moves_of(kind: ActorKind) -> impl Iterator<Item = (&'static Move, &'static MoveText)> {
    RULES
        .moves
        .iter()
        .filter(move |m| m.by.contains(&kind))
        .map(|m| (m, &WORDS.moves[&m.id]))
}

fn own_move(kind: ActorKind, far: bool) -> Option<&'static Move> {
    moves_of(kind)
        .map(|(m, _)| m)
        .find(|m| m.shape.is_far() == far)
}

/// The part of a creature that an aimed blow finds most easily.
pub fn weak_part(kind: ActorKind) -> Option<Location> {
    RULES.weak.iter().find(|w| w.0 == kind).map(|w| w.1)
}

/// The parts of a creature a blow can land on and ruin: none for a swarm,
/// a heap or a spirit.
pub fn parts_of(kind: ActorKind) -> Vec<Location> {
    odds(kind).iter().map(|(l, _)| *l).collect()
}

fn odds(kind: ActorKind) -> &'static [(Location, u32)] {
    let Some(stats) = kind.stats() else {
        return &[];
    };
    if stats.traits.spirit || RULES.masses.contains(&kind) {
        &[]
    } else if stats.family == Family::Beast || RULES.beasts.contains(&kind) {
        &RULES.beast
    } else {
        &RULES.person
    }
}

/// Armour a weapon ignores on a blow with these degrees of success.
pub fn past_armour(weapon: &WeaponStats, stats: &CreatureStats, degrees: i32) -> i32 {
    weapon.pierce
        + match weapon.edge {
            Edge::Blunt => RULES.blunt.armour,
            Edge::Pointed if !stats.traits.stone => {
                RULES.point.armour + RULES.point.degree * degrees
            }
            _ => 0,
        }
}

/// What an axe does more to a limb.
pub(crate) fn hewn(weapon: &WeaponStats, at: Option<Location>) -> i32 {
    if weapon.hews && matches!(at, Some(Location::Arms | Location::Legs)) {
        RULES.hew
    } else {
        0
    }
}

/// What a weapon is good for beside its damage, in a few words each.
pub fn ways_of(w: &WeaponStats) -> Vec<String> {
    let mut out = Vec::new();
    let mut say = |on: bool, what: String| {
        if on {
            out.push(what);
        }
    };
    say(w.light, "light".into());
    say(w.aim > 0, format!("+{} to aimed blows", w.aim));
    say(
        w.pierce > 0,
        format!("goes through {} more armour", w.pierce),
    );
    say(w.hews, format!("+{} to arms and legs", RULES.hew));
    say(w.gap > 0, format!("+{} into a gap", w.gap));
    say(w.both > 0, format!("+{} with both hands", w.both));
    say(w.close < 0, format!("{} at arm's length", w.close));
    say(w.round, "goes round shields".into());
    say(w.strong > 0, format!("asks for Strength {}", w.strong));
    out
}

impl Character {
    /// Strength, or Agility where that is the better and the weapon is
    /// light: what a blow and a parry go by.
    pub fn weapon_attribute(&self, weapon: &WeaponStats) -> Attribute {
        if weapon.light && self.attribute(Attribute::Agility) > self.attribute(Attribute::Strength)
        {
            Attribute::Agility
        } else {
            Attribute::Strength
        }
    }

    /// How much of a wound penalty Willpower and Guts set aside in a fight.
    pub fn grit(&self) -> i32 {
        let g = &RULES.grit;
        let has = self.attribute(Attribute::Willpower) as i32 + self.skill(Skill::Guts) as i32;
        if has < g.from {
            0
        } else {
            1 + (has - g.from) / g.step
        }
    }
}

// ---- what is remembered ----------------------------------------------------

/// How often each heavy move has been seen to land or miss, by its id. It
/// goes with the looter.
pub type Seen = BTreeMap<String, u8>;

/// Wounds, moves and openings among the creatures of this world.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Melee {
    /// Turns the looter has taken in this fight: an opening lasts for one.
    acts: u64,
    hurts: BTreeMap<ActorId, Hurts>,
    tells: BTreeMap<ActorId, Tell>,
    /// Left open, and the count of `acts` it lasts for.
    open: BTreeMap<ActorId, u64>,
    /// Struck at while it was open, by the last blow: that may be pushed.
    caught: Option<ActorId>,
    rhythm: BTreeMap<ActorId, Rhythm>,
    pub(crate) seen: Seen,
}

/// What the parts of one creature have taken.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Hurts {
    /// Wounds that did not maim the part.
    marks: BTreeMap<Location, u8>,
    maimed: Vec<Location>,
    /// Hits still to bleed away, and turns since the last.
    bleeds: u8,
    clock: u32,
}

/// A heavy move that has been shown and has not come down yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Tell {
    id: String,
    from: GridPos,
    tiles: Vec<GridPos>,
    /// `acts` when it was shown: the looter always has a turn to answer.
    acts: u64,
    read: bool,
}

/// How a creature has been striking lately.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Rhythm {
    /// Plain attacks since the last heavy move.
    plain: u8,
    /// `acts` at the last one.
    last: Option<u64>,
}

/// What has become of a part of a creature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PartState {
    Whole,
    Hurt,
    Maimed,
}

/// A heavy move on its way, for the front end to mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coming {
    pub by: ActorId,
    /// Where it will come down: empty when the looter cannot read it.
    pub tiles: Vec<GridPos>,
    pub name: Option<&'static str>,
    pub answer: Option<&'static str>,
}

/// A heavy move in the act of landing.
#[derive(Clone, Copy)]
pub(crate) struct Heavy {
    pub rule: &'static Move,
    pub text: &'static MoveText,
}

impl World {
    /// A stream of its own for one question about one creature now.
    pub(crate) fn lot(&self, id: ActorId, about: u64) -> Rng {
        Rng::new(
            self.time.wrapping_mul(0x9E37_79B9)
                ^ (u64::from(id.0) << 40)
                ^ about.wrapping_mul(0x1_0000_01B3),
        )
    }

    pub(crate) fn telling(&self, id: ActorId, line: &str) -> String {
        line.replace("{name}", self.actor(id).kind.name())
    }

    // ---- parts ---------------------------------------------------------

    /// What can be aimed at on a creature.
    pub fn parts_to_aim_at(&self, id: ActorId) -> Vec<Location> {
        parts_of(self.actor(id).kind)
    }

    /// Where a blow lands: where it was aimed, or by chance. `None` on
    /// what has no parts.
    pub(crate) fn lands_on(&self, id: ActorId, blow: Blow, dice: (u8, u8)) -> Option<Location> {
        let odds = odds(self.actor(id).kind);
        if odds.is_empty() {
            return None;
        }
        if let Blow::Aimed(at) = blow {
            return odds.iter().any(|(l, _)| *l == at).then_some(at);
        }
        let mut n = self
            .lot(id, 1 + u64::from(dice.0) * 7 + u64::from(dice.1))
            .below_incl(9);
        for (at, share) in odds {
            if n < *share {
                return Some(*at);
            }
            n -= share;
        }
        None
    }

    fn hurts(&self, id: ActorId) -> Option<&Hurts> {
        // Healed is healed: nothing is kept against what has no wounds.
        self.melee
            .hurts
            .get(&id)
            .filter(|_| self.actor(id).hits_taken > 0)
    }

    pub fn is_maimed(&self, id: ActorId, part: Location) -> bool {
        self.hurts(id).is_some_and(|h| h.maimed.contains(&part))
    }

    /// Every part of a creature and what has become of it, top to bottom.
    pub fn creature_parts(&self, id: ActorId) -> Vec<(Location, PartState)> {
        let hurts = self.hurts(id);
        parts_of(self.actor(id).kind)
            .into_iter()
            .map(|at| {
                let state = match hurts {
                    Some(h) if h.maimed.contains(&at) => PartState::Maimed,
                    Some(h) if h.marks.contains_key(&at) => PartState::Hurt,
                    _ => PartState::Whole,
                };
                (at, state)
            })
            .collect()
    }

    pub fn is_bleeding(&self, id: ActorId) -> bool {
        self.actor(id).alive && self.hurts(id).is_some_and(|h| h.bleeds > 0)
    }

    /// What its maimed parts take off a creature's numbers.
    pub(crate) fn maimed_stats(&self, id: ActorId, stats: &mut CreatureStats) {
        let Some(h) = self.hurts(id) else { return };
        for part in &h.maimed {
            match part {
                Location::Head => stats.attack -= RULES.head.attack,
                Location::Arms => {
                    stats.attack -= RULES.arms.attack;
                    stats.damage = (stats.damage - RULES.arms.damage).max(0);
                    stats.grabs = false;
                }
                Location::Body => stats.defence -= RULES.body.defence,
                Location::Legs => {}
            }
        }
    }

    /// What a turn costs a creature that moved in it.
    pub(crate) fn limping(&self, id: ActorId, from: GridPos, spent: u32) -> u32 {
        if self.actor(id).pos != from && self.is_maimed(id, Location::Legs) {
            spent * RULES.legs.step / 100
        } else {
            spent
        }
    }

    /// What a blow that took `hits` does to the part it landed on. Called
    /// once the Hits are off and the creature still stands. A blow that
    /// `maims` ruins the part with any wound at all.
    pub(crate) fn wound_part(
        &mut self,
        id: ActorId,
        part: Option<Location>,
        maims: bool,
        edge: Edge,
        hits: u32,
        events: &mut Vec<Event>,
    ) {
        let Some(stats) = self.actor(id).kind.stats() else {
            return;
        };
        let fresh = self.actor(id).hits_taken <= hits;
        let serious = hits >= 2;
        let mut maimed = None;
        if let Some(at) = part {
            let h = self.melee.hurts.entry(id).or_default();
            if fresh {
                *h = Hurts::default();
            }
            if !h.maimed.contains(&at) {
                let marks = h.marks.entry(at).or_default();
                *marks += 1;
                if serious || maims || *marks >= 2 {
                    h.marks.remove(&at);
                    h.maimed.push(at);
                    maimed = Some(at);
                }
            }
            if serious && edge == Edge::Edged && stats.family.is_flesh() {
                h.bleeds = RULES.bleed.hits;
                events.push(Event::Message(self.telling(id, &WORDS.bleeds)));
            }
        }
        if let Some(at) = maimed {
            let actor = &mut self.actors[id.0 as usize];
            match at {
                Location::Head => actor.next_time += RULES.head.lost * TURN,
                Location::Arms => actor.grabbing = false,
                _ => {}
            }
            events.push(Event::Message(self.telling(id, &WORDS.maims[&at])));
        }
        let staggered = serious && edge == Edge::Blunt && stats.might < RULES.blunt.steady;
        if staggered {
            self.actors[id.0 as usize].next_time += RULES.blunt.stagger * TURN / 100;
            events.push(Event::Message(self.telling(id, &WORDS.staggers)));
        }
        // A wound may stop what it was about to do.
        let stopped = self.melee.tells.get(&id).is_some_and(|t| {
            let rule = rule(&t.id);
            rule.is_none_or(|m| {
                serious || m.fragile || (m.arms && self.is_maimed(id, Location::Arms))
            })
        });
        if stopped {
            self.melee.tells.remove(&id);
            events.push(Event::Message(self.telling(id, &WORDS.broken)));
        }
    }

    /// Creatures lose what they bleed as the turns go by.
    pub(crate) fn bleed_turn(&mut self, turns: u32, events: &mut Vec<Event>) {
        let due: Vec<ActorId> = self
            .melee
            .hurts
            .iter()
            .filter(|(id, h)| h.bleeds > 0 && self.actor(**id).alive)
            .map(|(id, _)| *id)
            .collect();
        for id in due {
            let Some(h) = self.melee.hurts.get_mut(&id) else {
                continue;
            };
            h.clock += turns;
            while self.actor(id).alive {
                let Some(h) = self.melee.hurts.get_mut(&id) else {
                    break;
                };
                if h.bleeds == 0 || h.clock < RULES.bleed.every {
                    break;
                }
                h.clock -= RULES.bleed.every;
                h.bleeds -= 1;
                let seen = self.is_visible(self.actor(id).pos);
                let mut told = Vec::new();
                if seen {
                    told.push(Event::Message(self.telling(id, &WORDS.bled)));
                }
                self.hurt_creature(id, 1, &mut told);
                // Nobody is told of what falls out of sight.
                told.retain(|e| seen || !matches!(e, Event::Message(_)));
                events.extend(told);
            }
        }
    }

    // ---- what the looter knows -----------------------------------------

    /// The weak part of a creature, to a looter with the Lore for it.
    pub fn known_weak_part(&self, id: ActorId) -> Option<Location> {
        let kind = self.actor(id).kind;
        let tier = kind.stats()?.tier as i32;
        let ch = &self.player().character;
        let has = ch.attribute(Attribute::Wisdom) as i32 + ch.skill(Skill::Lore) as i32;
        weak_part(kind).filter(|_| has >= RULES.lore + tier)
    }

    /// Whether the looter can tell what a move is going to be.
    fn can_read(&self, id: ActorId, m: &Move) -> bool {
        let r = &RULES.read;
        if self.melee.seen.get(&m.id).is_some_and(|n| *n >= r.learnt) {
            return true;
        }
        let tier = self.actor(id).kind.stats().map_or(1, |s| s.tier as i32);
        let ch = &self.player().character;
        let has = ch.attribute(Attribute::Wits) as i32 + ch.skill(Skill::Detection) as i32;
        let dark = self.sight().brightness(self.actor(id).pos) == 0;
        has - if dark { r.dark } else { 0 } >= r.base + tier
    }

    /// What Examine adds about a creature: its wounds, and its weak part.
    pub(crate) fn wounds_told(&self, id: ActorId) -> Option<String> {
        let mut said = Vec::new();
        for (at, state) in self.creature_parts(id) {
            let how = match state {
                PartState::Whole => continue,
                PartState::Hurt => &WORDS.hurt,
                PartState::Maimed => &WORDS.maimed,
            };
            said.push(
                WORDS
                    .state
                    .replace("{part}", at.name())
                    .replace("{how}", how),
            );
        }
        if self.is_bleeding(id) {
            said.push(WORDS.bleeding.clone());
        }
        if self.is_open(id) {
            said.push(WORDS.open.clone());
        }
        if let Some(at) = self.known_weak_part(id) {
            said.push(WORDS.weak.replace("{part}", at.name()));
        }
        (!said.is_empty()).then(|| said.join(" "))
    }

    /// What is left of the looter's wound penalty in a fight.
    pub(crate) fn grit_modifier(&self) -> Option<Modifier> {
        let p = self.player();
        let eased = p.character.grit().min(p.health.penalty());
        (eased > 0).then(|| Modifier::new("fighting on", eased))
    }

    /// Ticks a creature takes to get moving once it has seen the looter:
    /// its Initiative against theirs.
    pub(crate) fn reaction(&self, stats: &CreatureStats) -> u64 {
        let quick = self.player().character.initiative() - RULES.initiative;
        (12 - stats.initiative + quick).clamp(0, 14) as u64 * TURN / 20
    }

    // ---- heavy moves ---------------------------------------------------

    /// The looter has had a turn: it is theirs before anything answers.
    pub(crate) fn count_act(&mut self) {
        let actors = &self.actors;
        let m = &mut self.melee;
        // Nothing is kept of the dead, nor of a fight that is over.
        m.hurts.retain(|id, _| actors[id.0 as usize].alive);
        m.rhythm.retain(|id, _| {
            let a = &actors[id.0 as usize];
            a.alive && a.mind.state == State::Hunting
        });
        m.tells.retain(|id, _| actors[id.0 as usize].alive);
        if m.rhythm.is_empty() && m.tells.is_empty() && m.open.is_empty() {
            m.acts = 0;
            m.caught = None;
            return;
        }
        m.acts += 1;
        let acts = m.acts;
        m.open.retain(|_, until| *until >= acts);
    }

    /// Whether a creature is off its balance: its Defence is flat until the
    /// looter has struck or let the turn go by.
    pub fn is_open(&self, id: ActorId) -> bool {
        self.actor(id).alive && self.melee.open.get(&id) == Some(&self.melee.acts)
    }

    /// The looter strikes: whether at something open, which it is no longer.
    pub(crate) fn spend_opening(&mut self, id: ActorId) -> bool {
        let open = self.is_open(id);
        self.melee.open.remove(&id);
        self.melee.caught = open.then_some(id);
        open
    }

    /// Whether the last blow, now pushed, was at something wide open.
    pub(crate) fn caught_open(&self, id: ActorId) -> bool {
        self.melee.caught == Some(id)
    }

    /// Left open by the looter's own doing, for the turn after this one.
    pub(crate) fn lay_open(&mut self, id: ActorId, events: &mut Vec<Event>) {
        if self.melee.tells.contains_key(&id) {
            return self.shove_breaks(id, events);
        }
        self.melee.open.insert(id, self.melee.acts + 1);
    }

    /// Too big to be pulled, pushed or staggered, or with no body or too
    /// many of them.
    pub(crate) fn stands_firm(&self, id: ActorId) -> bool {
        let kind = self.actor(id).kind;
        odds(kind).is_empty() || kind.stats().is_none_or(|s| s.might >= RULES.blunt.steady)
    }

    fn leave_open(&mut self, id: ActorId) {
        self.melee.open.insert(id, self.melee.acts);
    }

    /// Whether a creature is about to bring a heavy move down.
    pub fn is_winding_up(&self, id: ActorId) -> bool {
        self.melee.tells.contains_key(&id) && self.tell_stands(id)
    }

    /// The heavy moves on their way that the looter can see.
    pub fn coming(&self) -> Vec<Coming> {
        self.melee
            .tells
            .iter()
            .filter(|(id, _)| self.tell_stands(**id) && self.is_visible(self.actor(**id).pos))
            .map(|(id, t)| {
                let text = WORDS.moves.get(&t.id).filter(|_| t.read);
                Coming {
                    by: *id,
                    tiles: if t.read { t.tiles.clone() } else { Vec::new() },
                    name: text.map(|m| m.name.as_str()),
                    answer: text.map(|m| m.answer.as_str()),
                }
            })
            .collect()
    }

    /// The Defence a blow of the looter's has to reach.
    pub fn defence_of(&self, id: ActorId) -> i32 {
        let whole = self.combat_stats(id).map_or(6, |s| s.defence) + self.out_of_tier(id);
        if self.is_open(id) {
            whole.min(RULES.open)
        } else {
            whole
        }
    }

    pub(crate) fn open_name(&self, name: &str) -> String {
        WORDS.at_open.replace("{name}", name)
    }

    fn tell_stands(&self, id: ActorId) -> bool {
        let a = self.actor(id);
        self.melee.tells.get(&id).is_some_and(|t| {
            a.alive && !a.freed && a.mind.state == State::Hunting && a.pos == t.from
        })
    }

    /// Whether the looter is in a state to be shown anything.
    fn can_answer(&self) -> bool {
        let p = self.player();
        !p.health.is_down()
            && p.health.paralysed == 0
            && self.asleep_until <= self.time
            && self.held_by().is_none()
            && !self.melee.tells.keys().any(|id| self.tell_stands(*id))
    }

    /// In place of a plain attack, a creature may show a heavy move. True
    /// if it did, and its turn is spent.
    pub(crate) fn winds_up(&mut self, id: ActorId, events: &mut Vec<Event>) -> bool {
        let Some(m) = own_move(self.actor(id).kind, false) else {
            return false;
        };
        let rhythm = self.melee.rhythm.entry(id).or_default();
        let plain = rhythm.plain;
        rhythm.plain = plain.saturating_add(1);
        let o = &RULES.often;
        if plain < o.after
            || !self.can_answer()
            || !self.is_visible(self.actor(id).pos)
            || (m.arms && self.is_maimed(id, Location::Arms))
        {
            return false;
        }
        if plain < o.most && !self.lot(id, 2).percent(o.chance) {
            return false;
        }
        self.show(id, m, events);
        true
    }

    /// From two or three tiles off, a creature that leaps may get ready to.
    pub(crate) fn readies_leap(&mut self, id: ActorId, events: &mut Vec<Event>) -> bool {
        let own = own_move(self.actor(id).kind, true);
        let Some(m) = own.filter(|m| m.shape == Shape::Leap) else {
            return false;
        };
        let (here, there) = (self.actor(id).pos, self.player().pos);
        let far = here.distance(there);
        if here.level != there.level || !(2..=3).contains(&far) || !self.is_visible(here) {
            return false;
        }
        let last = self.melee.rhythm.get(&id).and_then(|r| r.last);
        if last.is_some_and(|l| self.melee.acts < l + RULES.leap_again)
            || !self.can_answer()
            || self.is_maimed(id, Location::Legs)
            || self.leap_path(here, there).is_none()
            || !self.lot(id, 3).percent(RULES.often.chance)
        {
            return false;
        }
        self.show(id, m, events);
        true
    }

    /// An arrow or a cry, `again` turns of the looter's after the last. The
    /// caller has seen to the distance and the line.
    pub(crate) fn readies_from_afar(
        &mut self,
        id: ActorId,
        again: u64,
        events: &mut Vec<Event>,
    ) -> bool {
        let own = own_move(self.actor(id).kind, true);
        let Some(m) = own.filter(|m| m.shape != Shape::Leap) else {
            return false;
        };
        let last = self.melee.rhythm.get(&id).and_then(|r| r.last);
        if last.is_some_and(|l| self.melee.acts < l + again)
            || !self.can_answer()
            || !self.is_visible(self.actor(id).pos)
            || (m.arms && self.is_maimed(id, Location::Arms))
        {
            return false;
        }
        self.show(id, m, events);
        true
    }

    /// The tiles between a leaper and where it means to land, all free.
    fn leap_path(&self, from: GridPos, to: GridPos) -> Option<Vec<GridPos>> {
        let mut way: Vec<GridPos> = path::line_between((from.x, from.y), (to.x, to.y))
            .into_iter()
            .map(|(x, y)| GridPos::new(from.level, x, y))
            .collect();
        way.retain(|p| *p != from && *p != to);
        way.iter()
            .all(|p| self.creature_can_enter(*p))
            .then_some(way)
    }

    fn show(&mut self, id: ActorId, m: &'static Move, events: &mut Vec<Event>) {
        let (here, there) = (self.actor(id).pos, self.player().pos);
        let beside = |d: Dir8| {
            let (dx, dy) = d.delta();
            here.offset(dx, dy)
        };
        let ring: Vec<GridPos> = Dir8::ALL.into_iter().map(beside).collect();
        let tiles: Vec<GridPos> = match m.shape {
            Shape::Tile | Shape::Leap => vec![there],
            Shape::Around => ring,
            Shape::Shot => self.line_of_flight(here, there),
            Shape::Cry => vec![here],
            // The two tiles beside the creature nearest the looter's own.
            Shape::Arc => {
                let near = |p: &GridPos| {
                    let (dx, dy) = (p.x - there.x, p.y - there.y);
                    dx * dx + dy * dy
                };
                let mut arc: Vec<GridPos> = ring;
                arc.sort_by_key(|p| (near(p), p.y, p.x));
                arc.truncate(3);
                arc
            }
        };
        let read = self.can_read(id, m);
        let seen = self.is_visible(here);
        self.melee.tells.insert(
            id,
            Tell {
                id: m.id.clone(),
                from: here,
                tiles,
                acts: self.melee.acts,
                read,
            },
        );
        let last = Some(self.melee.acts);
        self.melee.rhythm.insert(id, Rhythm { plain: 0, last });
        if there.x != here.x {
            self.actors[id.0 as usize].facing_right = there.x > here.x;
        }
        self.make_noise(here, 0, Sound::Swing, id, false, events);
        if seen {
            let line = if read {
                &WORDS.moves[&m.id].sign
            } else {
                &WORDS.unread
            };
            events.push(Event::Message(self.telling(id, line)));
        }
    }

    /// The turn of a creature that has shown a heavy move, or is getting up
    /// from one that did not land. `None` when it has neither on hand.
    pub(crate) fn move_lands(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        if self.is_open(id) {
            return Some(cost::WAIT / 5);
        }
        let tell = self.melee.tells.get(&id)?;
        if !self.tell_stands(id) || self.over.is_some() {
            self.melee.tells.remove(&id);
            return None;
        }
        // However quick it is, the looter has a turn first.
        if self.melee.acts <= tell.acts {
            return Some(cost::WAIT / 5);
        }
        let tell = self.melee.tells.remove(&id)?;
        let rule = rule(&tell.id)?;
        let text = &WORDS.moves[&tell.id];
        let from = self.actor(id).pos;
        if rule.shape == Shape::Leap {
            self.leaps(id, tell.tiles[0], events);
        }
        let seen = self.is_visible(self.actor(id).pos) || self.is_visible(from);
        if seen {
            let n = self.melee.seen.entry(tell.id.clone()).or_default();
            *n = n.saturating_add(1);
            if *n == RULES.read.learnt && !tell.read {
                events.push(Event::Message(WORDS.learnt.clone()));
            }
        }
        let heavy = Heavy { rule, text };
        match rule.shape {
            Shape::Shot => {
                self.arrow_flies(id, &tell.tiles, heavy, events);
                return Some(cost::STEP);
            }
            Shape::Cry => {
                self.cries_out(id, heavy, events);
                return Some(cost::STEP);
            }
            _ => {}
        }
        for h in self.hands_out() {
            if self.hand_pos(h).is_some_and(|p| tell.tiles.contains(&p)) {
                self.creature_strikes_hand(id, h, events);
            }
        }
        let there = self.player().pos;
        let reached = self.actor(id).pos.is_adjacent(there) && tell.tiles.contains(&there);
        let landed = if !reached {
            if seen {
                events.push(Event::Message(self.telling(id, &text.miss)));
                events.push(Event::Message(self.telling(id, &WORDS.slipped)));
            }
            false
        } else if rule.guard == Against::Turns && self.player().guarding {
            self.make_noise(there, 0, Sound::Miss, id, false, events);
            events.push(Event::Message(self.telling(id, &WORDS.turned)));
            false
        } else {
            let landed = self.creature_blow(id, false, Some(heavy), events);
            if !landed && seen && self.over.is_none() {
                events.push(Event::Message(self.telling(id, &WORDS.slipped)));
            }
            landed
        };
        if !landed && self.actor(id).alive {
            self.leave_open(id);
        }
        Some(cost::STEP)
    }

    /// A leap ends beside the looter, or where they were.
    fn leaps(&mut self, id: ActorId, aim: GridPos, events: &mut Vec<Event>) {
        let from = self.actor(id).pos;
        let Some(way) = self.leap_path(from, aim) else {
            return;
        };
        let to = if self.creature_can_enter(aim) {
            Some(aim)
        } else {
            way.last().copied()
        };
        if let Some(to) = to {
            self.move_creature(id, to, events);
        }
    }

    /// A shove in the middle of a heavy move is the end of it.
    pub(crate) fn shove_breaks(&mut self, id: ActorId, events: &mut Vec<Event>) {
        if self.melee.tells.remove(&id).is_some() {
            // It is still the looter's turn: the opening is for the next.
            self.melee.open.insert(id, self.melee.acts + 1);
            events.push(Event::Message(self.telling(id, &WORDS.shoved)));
        }
    }

    /// For the test scripts: the moves on their way, the openings and the
    /// parts maimed.
    pub fn melee_line(&self) -> String {
        let mut out = Vec::new();
        for (id, a) in self.actors().skip(1).filter(|(_, a)| a.alive) {
            let maimed: Vec<&str> = self
                .creature_parts(id)
                .into_iter()
                .filter(|(_, s)| *s == PartState::Maimed)
                .map(|(l, _)| l.name())
                .collect();
            let tell = self.melee.tells.get(&id).filter(|_| self.tell_stands(id));
            if tell.is_none() && maimed.is_empty() && !self.is_open(id) {
                continue;
            }
            out.push(format!(
                "{} {}{}{}{}",
                id.0,
                a.kind.name(),
                tell.map_or(String::new(), |t| format!(
                    " {} {}",
                    if t.read { "shows" } else { "readies" },
                    t.id
                )),
                if self.is_open(id) { " open" } else { "" },
                maimed
                    .iter()
                    .map(|m| format!(" maimed {m}"))
                    .collect::<String>()
            ));
        }
        out.join("; ")
    }
}

fn rule(id: &str) -> Option<&'static Move> {
    RULES.moves.iter().find(|m| m.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::entity::{EquipSlot, ItemKind, ItemLocation};
    use crate::fight::Strike;
    use crate::world::{Interaction, InteractionTarget};

    const HERE: GridPos = GridPos::new(0, 36, 16);

    fn arena(b: Background, seed: u64) -> World {
        let mut w = World::new_practice(seed, "Tester", b.character(), Some(b));
        for actor in w.actors.iter_mut().skip(1) {
            actor.alive = false;
        }
        w.player_mut().pos = HERE;
        w.refresh_sight();
        w
    }

    fn foe(w: &mut World, kind: ActorKind, dx: i32, dy: i32) -> ActorId {
        let id = w.spawn_actor(kind, HERE.offset(dx, dy)).unwrap();
        let (now, at) = (w.time, w.player().pos);
        let a = &mut w.actors[id.0 as usize];
        a.mind.state = State::Hunting;
        a.mind.seen_at = now;
        a.mind.last_known = Some(at);
        a.revealed = true;
        id
    }

    fn arm(w: &mut World, kind: ItemKind) {
        let id = w.spawn_item(kind, ItemLocation::Ground(HERE)).unwrap();
        w.detach(id);
        for slot in [EquipSlot::MainHand, EquipSlot::OffHand] {
            w.player_mut().equipment[slot.index()] = None;
        }
        assert!(w.equip(id, EquipSlot::MainHand), "{kind:?} in hand");
    }

    /// A creature that has shown its move and brings it down next.
    fn shown(w: &mut World, id: ActorId) {
        let far = !w.actor(id).pos.is_adjacent(w.player().pos);
        let m = own_move(w.actor(id).kind, far).expect("it has a move");
        // Its plain attacks are behind it, and the fight is on.
        w.melee.rhythm.entry(id).or_default().plain = RULES.often.most;
        w.fight_on = true;
        w.show(id, m, &mut Vec::new());
        w.actors[id.0 as usize].next_time = w.time + TURN / 2;
    }

    fn blow(w: &mut World, id: ActorId, blow: Blow) -> Vec<Event> {
        w.perform(Action::Interact(
            InteractionTarget::Actor(id),
            Interaction::Attack(blow),
        ))
    }

    fn shove(w: &mut World, id: ActorId) -> Vec<Event> {
        w.perform(Action::Interact(
            InteractionTarget::Actor(id),
            Interaction::Shove,
        ))
    }

    fn said(events: &[Event], what: &str) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(what)))
    }

    fn against_the_looter(events: &[Event]) -> Vec<Strike> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Strike(s) if s.defender.id == ActorId::PLAYER => Some(*s),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn every_move_has_its_words_and_every_weak_part_is_there_to_hit() {
        assert_eq!(RULES.moves.len(), WORDS.moves.len());
        for (kind, at) in &RULES.weak {
            assert!(parts_of(*kind).contains(at), "{kind:?} has no {at:?}");
        }
        for m in &RULES.moves {
            for kind in &m.by {
                assert!(kind.stats().is_some(), "{kind:?}");
                assert!(
                    !m.arms || parts_of(*kind).contains(&Location::Arms),
                    "{kind:?}"
                );
            }
        }
        for part in [
            Location::Head,
            Location::Arms,
            Location::Body,
            Location::Legs,
        ] {
            assert!(WORDS.maims.contains_key(&part));
        }
    }

    #[test]
    fn an_aimed_blow_that_wounds_maims_where_it_was_aimed() {
        let mut maimed = 0;
        for seed in 0..20 {
            let mut w = arena(Background::Warrior, seed);
            let id = foe(&mut w, ActorKind::Wight, 1, 0);
            w.actors[id.0 as usize].next_time = u64::MAX / 2;
            let whole = w.combat_stats(id).unwrap();
            blow(&mut w, id, Blow::Aimed(Location::Arms));
            if w.actor(id).hits_taken == 0 {
                assert!(!w.is_maimed(id, Location::Arms));
                continue;
            }
            assert!(w.is_maimed(id, Location::Arms));
            let now = w.combat_stats(id).unwrap();
            assert_eq!(now.damage, whole.damage - RULES.arms.damage);
            assert_eq!(now.attack, whole.attack - RULES.arms.attack);
            maimed += 1;
            // What has healed is whole again.
            w.actors[id.0 as usize].hits_taken = 0;
            assert_eq!(w.combat_stats(id).unwrap(), whole);
        }
        assert!(maimed > 3, "{maimed}");
    }

    #[test]
    fn a_maimed_leg_halves_the_pace_and_a_maimed_arm_lets_go() {
        let mut w = arena(Background::Warrior, 3);
        let id = foe(&mut w, ActorKind::Shambler, 1, 0);
        w.actors[id.0 as usize].grabbing = true;
        w.actors[id.0 as usize].hits_taken = 1;
        let mut events = Vec::new();
        w.wound_part(id, Some(Location::Arms), true, Edge::Edged, 1, &mut events);
        assert!(!w.actor(id).grabbing && !w.combat_stats(id).unwrap().grabs);
        assert!(said(&events, "arm hangs"));
        assert_eq!(w.limping(id, HERE, 100), 100, "not on its legs yet");
        w.actors[id.0 as usize].hits_taken = 3;
        w.wound_part(id, Some(Location::Legs), false, Edge::Edged, 2, &mut events);
        assert_eq!(w.limping(id, HERE, 100), 200);
        assert_eq!(w.limping(id, HERE.offset(1, 0), 100), 100, "it stood still");
    }

    #[test]
    fn two_light_wounds_to_one_place_maim_it_and_one_does_not() {
        let mut w = arena(Background::Warrior, 3);
        let id = foe(&mut w, ActorKind::Wight, 1, 0);
        let mut events = Vec::new();
        for n in 1..=2 {
            w.actors[id.0 as usize].hits_taken = n;
            w.wound_part(
                id,
                Some(Location::Body),
                false,
                Edge::Pointed,
                1,
                &mut events,
            );
            let state = if n == 1 {
                PartState::Hurt
            } else {
                PartState::Maimed
            };
            assert!(w.creature_parts(id).contains(&(Location::Body, state)));
        }
    }

    #[test]
    fn edges_bleed_flesh_and_leave_the_dead_dry() {
        for (kind, bleeds) in [(ActorKind::Boar, true), (ActorKind::Wight, false)] {
            let mut w = arena(Background::Warrior, 3);
            let id = foe(&mut w, kind, 1, 0);
            w.actors[id.0 as usize].hits_taken = 2;
            let mut events = Vec::new();
            w.wound_part(id, Some(Location::Body), false, Edge::Edged, 2, &mut events);
            assert_eq!(w.is_bleeding(id), bleeds, "{kind:?}");
            w.bleed_turn(RULES.bleed.every - 1, &mut events);
            assert_eq!(w.actor(id).hits_taken, 2);
            w.bleed_turn(1, &mut events);
            assert_eq!(w.actor(id).hits_taken, 2 + bleeds as u32);
            w.bleed_turn(1000, &mut events);
            let all = 2 + if bleeds {
                u32::from(RULES.bleed.hits)
            } else {
                0
            };
            assert_eq!(w.actor(id).hits_taken, all, "and it stops");
            assert!(!w.is_bleeding(id));
        }
    }

    #[test]
    fn each_kind_of_weapon_goes_past_armour_in_its_own_way() {
        let of = |k: ItemKind| k.weapon().unwrap();
        let wight = ActorKind::Wight.stats().unwrap();
        let stone = ActorKind::StoneWarden.stats().unwrap();
        assert_eq!(past_armour(&of(ItemKind::Sword), &wight, 2), 0);
        assert_eq!(past_armour(&of(ItemKind::Mace), &wight, 2), 1);
        assert_eq!(past_armour(&of(ItemKind::TwoHandedMace), &wight, 0), 2);
        assert_eq!(past_armour(&of(ItemKind::Spear), &wight, 0), 1);
        assert_eq!(past_armour(&of(ItemKind::Spear), &wight, 2), 3);
        assert_eq!(past_armour(&of(ItemKind::Spear), &stone, 2), 0);
        assert_eq!(past_armour(&of(ItemKind::Pickaxe), &stone, 0), 2);
        assert_eq!(hewn(&of(ItemKind::Axe), Some(Location::Arms)), RULES.hew);
        assert_eq!(hewn(&of(ItemKind::Axe), Some(Location::Body)), 0);
        assert_eq!(hewn(&of(ItemKind::Sword), Some(Location::Arms)), 0);
    }

    #[test]
    fn a_blunt_weapon_staggers_and_the_log_adds_the_damage_up() {
        let mut staggered = 0;
        for seed in 0..30 {
            let mut w = arena(Background::Barbarian, seed);
            arm(&mut w, ItemKind::Mace);
            let id = foe(&mut w, ActorKind::Ghoul, 1, 0);
            let later = w.time + 50 * TURN;
            w.actors[id.0 as usize].next_time = later;
            let events = blow(&mut w, id, Blow::Heavy);
            if w.actor(id).hits_taken > 0 {
                assert!(said(&events, "mace 3, Strength"), "{events:?}");
                assert!(said(&events, "the heavy swing 3"));
            }
            if w.actor(id).alive && said(&events, "staggering") {
                assert!(w.actor(id).next_time > later);
                staggered += 1;
            }
        }
        assert!(staggered > 3, "{staggered}");
    }

    #[test]
    fn light_weapons_go_by_the_better_of_two_attributes() {
        let thief = Background::Thief.character();
        let sword = ItemKind::Sword.weapon().unwrap();
        let axe = ItemKind::Axe.weapon().unwrap();
        assert_eq!(thief.weapon_attribute(&sword), Attribute::Agility);
        assert_eq!(thief.weapon_attribute(&axe), Attribute::Strength);
        let mut w = arena(Background::Thief, 1);
        let id = foe(&mut w, ActorKind::BoneWalker, 1, 0);
        assert_eq!(w.attack_parts(id, Blow::Strike)[0].label, "Agility");
        arm(&mut w, ItemKind::Axe);
        assert_eq!(w.attack_parts(id, Blow::Strike)[0].label, "Strength");
    }

    #[test]
    fn willpower_and_guts_set_wounds_aside_in_a_fight() {
        let mut w = arena(Background::Thief, 1);
        w.add_wound(
            Location::Legs,
            crate::wound::Severity::Serious,
            &mut Vec::new(),
        );
        let before = w.defence(false).0;
        assert!(w.grit_modifier().is_none());
        let ch = &mut w.player_mut().character;
        while ch.skill(Skill::Guts) < 6 {
            ch.raise_skill(Skill::Guts);
        }
        assert_eq!(ch.grit(), 2);
        assert_eq!(w.defence(false).0, before + 2);
        // Never more than the wounds take.
        w.player_mut().health.wounds.clear();
        assert!(w.grit_modifier().is_none());
    }

    #[test]
    fn lore_finds_the_weak_part_and_aiming_there_costs_nothing() {
        let mut w = arena(Background::Warrior, 1);
        let id = foe(&mut w, ActorKind::BoneWalker, 1, 0);
        assert_eq!(w.known_weak_part(id), None);
        let bonus =
            |w: &World, b: Blow| -> i32 { w.attack_parts(id, b).iter().map(|m| m.value).sum() };
        let head = Blow::Aimed(Location::Head);
        assert_eq!(
            bonus(&w, head),
            bonus(&w, Blow::Strike) + crate::fight::AIMED
        );
        let ch = &mut w.player_mut().character;
        while ch.skill(Skill::Lore) < 3 {
            ch.raise_skill(Skill::Lore);
        }
        assert_eq!(w.known_weak_part(id), Some(Location::Head));
        assert_eq!(bonus(&w, head), bonus(&w, Blow::Strike));
        let events = w.interact(InteractionTarget::Actor(id), Interaction::Examine);
        assert!(said(&events, "the head"));
    }

    #[test]
    fn a_quicker_looter_has_longer_before_a_creature_comes_on() {
        let mut w = arena(Background::Warrior, 1);
        let stats = ActorKind::Ghoul.stats().unwrap();
        while w.player().character.initiative() < 5 {
            w.player_mut().character.raise_attribute(Attribute::Wits);
        }
        let quick = w.player().character.initiative() as u64;
        let slow = w.reaction(&stats);
        assert_eq!(slow, (12 - 8 + quick - 5) * TURN / 20);
        w.player_mut().character.raise_attribute(Attribute::Wits);
        assert_eq!(w.reaction(&stats), slow + TURN / 20);
    }

    #[test]
    fn a_step_off_the_tile_leaves_it_open_and_costs_no_free_strike() {
        let mut w = arena(Background::Warrior, 5);
        let id = foe(&mut w, ActorKind::BoneWalker, 1, 0);
        shown(&mut w, id);
        assert!(w.is_winding_up(id));
        let events = w.perform(Action::Move(Dir8::W));
        assert!(against_the_looter(&events).is_empty(), "{events:?}");
        assert!(said(&events, "wide open"));
        assert!(w.is_open(id) && !w.is_winding_up(id));
        assert_eq!(w.defence_of(id), RULES.open);
        // It is open for one turn of the looter's and no more.
        w.perform(Action::Wait);
        assert!(!w.is_open(id));
    }

    #[test]
    fn a_blow_at_something_open_is_easy_and_is_had_once() {
        let mut w = arena(Background::Warrior, 5);
        let id = foe(&mut w, ActorKind::Wight, 1, 0);
        shown(&mut w, id);
        assert_eq!(
            w.coming()[0].tiles.len(),
            0,
            "a warrior cannot read a wight"
        );
        w.perform(Action::Move(Dir8::W));
        assert!(w.is_open(id));
        // The spear reaches it from there.
        let events = blow(&mut w, id, Blow::Strike);
        let roll = events.iter().find_map(|e| match e {
            Event::Attack(r) if r.label.starts_with("You") => Some(r.clone()),
            _ => None,
        });
        let roll = roll.unwrap();
        assert_eq!(roll.defence, RULES.open);
        assert!(roll.label.contains("reeling wight"), "{}", roll.label);
        assert!(!w.is_open(id));
    }

    #[test]
    fn a_guard_turns_a_spring_and_is_no_use_against_a_sweep() {
        let mut w = arena(Background::Knight, 5);
        let ghoul = foe(&mut w, ActorKind::Ghoul, 2, 0);
        shown(&mut w, ghoul);
        let events = w.perform(Action::Guard);
        assert!(against_the_looter(&events).is_empty());
        assert!(said(&events, "breaks on your guard"));
        assert!(w.actor(ghoul).pos.is_adjacent(HERE) && w.is_open(ghoul));

        let mut w = arena(Background::Knight, 5);
        let wight = foe(&mut w, ActorKind::Wight, 1, 0);
        shown(&mut w, wight);
        let plain = w.defence(false).0;
        let events = w.perform(Action::Guard);
        let roll = events.iter().find_map(|e| match e {
            Event::Attack(r) if r.label.contains("sweeps") => Some(r.clone()),
            _ => None,
        });
        assert_eq!(roll.expect("it comes down").defence, plain);
    }

    #[test]
    fn a_shove_breaks_a_move_off_and_leaves_it_open() {
        let mut broke = 0;
        for seed in 0..20 {
            let mut w = arena(Background::Barbarian, seed);
            let id = foe(&mut w, ActorKind::BoneWalker, 1, 0);
            shown(&mut w, id);
            let events = shove(&mut w, id);
            if said(&events, "middle of its move") {
                assert!(w.is_open(id) && !w.is_winding_up(id));
                assert!(against_the_looter(&events).is_empty());
                broke += 1;
            }
        }
        assert!(broke > 5, "{broke}");
    }

    #[test]
    fn a_feint_breaks_off_for_any_wound() {
        let mut broke = 0;
        for seed in 0..20 {
            let mut w = arena(Background::Warrior, seed);
            let id = foe(&mut w, ActorKind::RivalLooter, 1, 0);
            shown(&mut w, id);
            let events = blow(&mut w, id, Blow::Strike);
            if w.actor(id).alive && w.actor(id).hits_taken > 0 {
                assert!(said(&events, "breaks off"), "{events:?}");
                broke += 1;
            }
        }
        assert!(broke > 3, "{broke}");
    }

    #[test]
    fn a_sweep_takes_three_tiles_and_a_stamp_eight() {
        let mut w = arena(Background::Warrior, 5);
        w.melee.seen.insert("sweep".into(), 2);
        w.melee.seen.insert("stamp".into(), 2);
        let id = foe(&mut w, ActorKind::Wight, 1, 0);
        shown(&mut w, id);
        let coming = w.coming();
        assert_eq!(coming.len(), 1);
        let mut tiles = coming[0].tiles.clone();
        tiles.sort_by_key(|p| (p.y, p.x));
        assert_eq!(
            tiles,
            [HERE.offset(0, -1), HERE, HERE.offset(0, 1)],
            "his side of it, up and down"
        );
        assert_eq!(coming[0].name, Some("sweep"));
        w.actors[id.0 as usize].alive = false;
        w.melee.tells.clear();
        let id = foe(&mut w, ActorKind::StoneWarden, 0, 1);
        shown(&mut w, id);
        assert_eq!(w.coming()[0].tiles.len(), 8);
    }

    #[test]
    fn a_move_seen_twice_is_known_and_goes_with_the_looter() {
        let mut w = arena(Background::Warrior, 5);
        let id = foe(&mut w, ActorKind::BoneWalker, 1, 0);
        shown(&mut w, id);
        assert!(w.coming()[0].name.is_none(), "Wits 2 and Detection 1");
        w.perform(Action::Move(Dir8::W));
        w.player_mut().pos = HERE;
        w.actors[id.0 as usize].pos = HERE.offset(1, 0);
        shown(&mut w, id);
        let events = w.perform(Action::Move(Dir8::W));
        assert!(said(&events, "seen that twice"));
        w.player_mut().pos = HERE;
        w.actors[id.0 as usize].pos = HERE.offset(1, 0);
        shown(&mut w, id);
        assert_eq!(w.coming()[0].name, Some("overhead chop"));
        // A thief sees it for what it is the first time.
        let mut w = arena(Background::Thief, 5);
        let id = foe(&mut w, ActorKind::BoneWalker, 1, 0);
        shown(&mut w, id);
        assert_eq!(w.coming()[0].tiles, [HERE]);
    }

    #[test]
    fn however_quick_it_is_the_looter_has_a_turn_first() {
        let mut w = arena(Background::Thief, 5);
        let id = foe(&mut w, ActorKind::CryptSpider, 2, 0);
        shown(&mut w, id);
        w.actors[id.0 as usize].next_time = w.time;
        let mut events = Vec::new();
        assert_eq!(w.move_lands(id, &mut events), Some(cost::WAIT / 5));
        assert!(events.is_empty() && w.is_winding_up(id));
    }

    /// Two hundred fights with each: the looter who answers what they are
    /// shown does better than the one who only strikes.
    #[test]
    fn answering_beats_trading_blows() {
        for (b, kinds) in [
            (
                Background::Warrior,
                vec![ActorKind::Ghoul, ActorKind::Ghoul],
            ),
            (Background::Warrior, vec![ActorKind::Wight]),
            (Background::Knight, vec![ActorKind::Wight]),
        ] {
            let trade = bouts(b, &kinds, 0, false, 60);
            let answer = bouts(b, &kinds, 0, true, 60);
            assert!(
                answer.0 > trade.0 || (answer.0 == trade.0 && answer.1 < trade.1),
                "{b:?} against {kinds:?}: {trade:?} trading, {answer:?} answering"
            );
        }
    }

    /// The table the numbers in data/melee.ron were set by. Run it with
    /// `cargo test -p dungeon_core --lib -- --ignored --nocapture the_table`.
    #[test]
    #[ignore = "prints a table"]
    fn the_table_of_fights() {
        use ActorKind::*;
        let n = 40;
        for b in [
            Background::Warrior,
            Background::Knight,
            Background::Barbarian,
            Background::Thief,
            Background::Gravedigger,
        ] {
            for kinds in [
                &[BoneWalker][..],
                &[BoneWalker, BoneWalker],
                &[Shambler],
                &[RivalLooter],
                &[Ghoul],
                &[Ghoul, Ghoul],
                &[Wight],
            ] {
                let (won, hurt) = bouts(b, kinds, 0, false, n);
                let (won2, hurt2) = bouts(b, kinds, 0, true, n);
                println!(
                    "{:<12} {:<26} trading {won:>3}% {:.1}   answering {won2:>3}% {:.1}",
                    format!("{b:?}"),
                    format!("{kinds:?}"),
                    f64::from(hurt) / n as f64,
                    f64::from(hurt2) / n as f64,
                );
            }
        }
    }

    /// The six dead of data/barrow_dead.ron, each met from where it likes
    /// to be met.
    #[test]
    #[ignore = "prints a table"]
    fn the_table_of_the_barrow_dead() {
        use ActorKind::*;
        let n = 30;
        for b in [
            Background::Warrior,
            Background::Knight,
            Background::Thief,
            Background::Gravedigger,
        ] {
            for kinds in [
                &[BarrowHound][..],
                &[BarrowHound, BarrowHound],
                &[BoneWalker, BoneWalker],
                &[BoneWalker, BoneWalker, BoneWalker],
                &[BarrowHound, BarrowHound, BarrowHound],
                &[BarrowBowman],
                &[BarrowBowman, BoneWalker],
                &[CairnWalker],
                &[Keener],
                &[Keener, BoneWalker],
                &[PyreDead],
                &[Oathman],
            ] {
                let (won, hurt) = bouts(b, kinds, 0, false, n);
                let (won2, hurt2) = bouts(b, kinds, 0, true, n);
                println!(
                    "{:<12} {:<40} trading {won:>2} of {n} {:.1}   answering {won2:>2} of {n} {:.1}",
                    format!("{b:?}"),
                    format!("{kinds:?}"),
                    f64::from(hurt) / n as f64,
                    f64::from(hurt2) / n as f64,
                );
            }
        }
    }

    /// She is met by somebody who has learned all that Varashi teaches.
    #[test]
    #[ignore = "prints a table"]
    fn the_table_of_the_master() {
        let n = 60;
        for b in [
            Background::Warrior,
            Background::Knight,
            Background::Barbarian,
            Background::Thief,
            Background::Gravedigger,
        ] {
            for kind in [ActorKind::Wight, ActorKind::HalfHand] {
                let (won, hurt) = bouts(b, &[kind], 3, false, n);
                let (won2, hurt2) = bouts(b, &[kind], 3, true, n);
                println!(
                    "{:<12} {:<12} trading {won:>2} of {n} {:.1}   answering {won2:>2} of {n} {:.1}",
                    format!("{b:?}"),
                    format!("{kind:?}"),
                    f64::from(hurt) / n as f64,
                    f64::from(hurt2) / n as f64,
                );
            }
        }
    }

    /// Fights won and wound points taken.
    fn bouts(b: Background, kinds: &[ActorKind], melee: u8, answers: bool, n: u64) -> (u32, u32) {
        let mut out = (0, 0);
        for seed in 0..n {
            let mut w = arena(b, seed);
            if melee > 0 {
                w.player_mut().character.set_skill(Skill::Melee, melee, 99);
            }
            for m in &RULES.moves {
                w.melee.seen.insert(m.id.clone(), 9);
            }
            for (kind, (dx, dy)) in kinds.iter().zip([(3, 0), (-3, 1), (0, 3)]) {
                foe(&mut w, *kind, dx, dy);
            }
            for _ in 0..200 {
                if w.player().health.is_down() {
                    break;
                }
                let foes: Vec<ActorId> = w
                    .actors()
                    .skip(1)
                    .filter(|(_, a)| a.alive && a.mind.state != State::Fleeing)
                    .map(|(id, _)| id)
                    .collect();
                if foes.is_empty() {
                    out.0 += 1;
                    break;
                }
                let action = choose(&w, &foes, answers);
                w.perform(action);
            }
            out.1 += w.player().health.wound_points();
        }
        out
    }

    fn choose(w: &World, foes: &[ActorId], answers: bool) -> Action {
        let hit = |id: ActorId, b: Blow| {
            Action::Interact(InteractionTarget::Actor(id), Interaction::Attack(b))
        };
        let here = w.player().pos;
        if answers {
            let marked: Vec<GridPos> = w.coming().into_iter().flat_map(|c| c.tiles).collect();
            let at_me = w.coming().into_iter().find(|c| c.tiles.contains(&here));
            if let Some(c) = at_me {
                let m = rule(&w.melee.tells[&c.by].id).unwrap();
                if m.guard == Against::Turns {
                    return Action::Guard;
                }
                let out = Dir8::ALL.into_iter().find(|d| {
                    let to = here.offset(d.delta().0, d.delta().1);
                    !marked.contains(&to)
                        && w.is_passable(to)
                        && w.actor_at(to).is_none()
                        && !foes
                            .iter()
                            .any(|f| *f != c.by && w.actor(*f).pos.is_adjacent(to))
                });
                if let (Some(d), false) = (out, m.fragile) {
                    return Action::Move(d);
                }
            }
            if let Some(open) = foes
                .iter()
                .find(|f| w.is_open(**f) && w.in_melee_reach(**f))
            {
                let heavy = w.player().stamina >= 6;
                return hit(*open, if heavy { Blow::Heavy } else { Blow::Strike });
            }
        }
        match foes.iter().find(|f| w.in_melee_reach(**f)) {
            Some(f) => hit(*f, Blow::Strike),
            // What stands off and shoots or cries has to be gone after.
            None => foes
                .iter()
                .find(|f| {
                    matches!(
                        w.actor(**f).kind,
                        ActorKind::BarrowBowman | ActorKind::Keener
                    )
                })
                .and_then(|f| {
                    let to = w.actor(*f).pos;
                    Dir8::ALL
                        .into_iter()
                        .find(|d| d.delta() == ((to.x - here.x).signum(), (to.y - here.y).signum()))
                })
                .map_or(Action::Guard, Action::Move),
        }
    }
}
