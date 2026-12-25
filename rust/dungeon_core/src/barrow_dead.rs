//! Six of the dead with ways of their own.
//!
//! The **barrow hound** howls and wakes the rest, and would sooner have a
//! piece of meat than a looter. The **barrow bowman** draws along a line
//! and looses a turn later, so that a step to the side is as good as a
//! wall. The **cairn walker** wears the stones it was buried under, and
//! loses them as it is hurt. The **keener** keeps her distance and cries
//! out, which frightens the living and wakes the dead. The **pyre-dead**
//! burn, light their own way and set the floor alight where they fall,
//! until water puts them out. The **oathman** stands behind a shield that
//! stops every blow but one at his legs, until something splits it.
//!
//! Their moves are heavy moves like any other (`melee.rs`): the bow and
//! the cry are made from a distance. The numbers are in
//! `data/barrow_dead.ron` and the words in `data/text/barrow_dead.ron`.
//!
//! They stand where a bone-walker or a shambler would have. [`place`] goes
//! over a finished field on a stream of its own, so that fields are laid
//! out as they always were; whoever comes later is looked at in
//! [`World::another_of_the_dead`].

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::combat::{CreatureStats, Edge, WeaponStats};
use crate::entity::{ItemId, ItemKind, ItemLocation};
use crate::field::CRYPTS;
use crate::fight::{Blow, Caught};
use crate::geom::GridPos;
use crate::liquids::Liquid;
use crate::melee::Heavy;
use crate::noise::Sound;
use crate::path;
use crate::rng::Rng;
use crate::world::{Event, World};
use crate::wound::Location;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    places: Vec<Place>,
    roused: u32,
    hound: Hound,
    bowman: Bowman,
    cairn: Cairn,
    keener: Keener,
    pyre: Pyre,
    oathman: Oathman,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Place {
    kind: ActorKind,
    was: ActorKind,
    tiers: (u8, u8),
    #[serde(default)]
    cairns: bool,
    share: u32,
    most: u32,
}

#[derive(Debug, Deserialize)]
struct Hound {
    howl: i32,
    smells: u32,
    gnaws: u32,
}

#[derive(Debug, Deserialize)]
struct Bowman {
    near: u32,
    far: u32,
    again: u64,
    leaves: (i32, i32),
}

#[derive(Debug, Deserialize)]
struct Cairn {
    sheds: i32,
}

#[derive(Debug, Deserialize)]
struct Keener {
    keeps: u32,
    again: u64,
    carries: u32,
    dread: i32,
    loud: i32,
}

#[derive(Debug, Deserialize)]
struct Pyre {
    light: i32,
    leaves: u64,
    out: Out,
}

#[derive(Debug, Deserialize)]
struct Out {
    attack: i32,
    defence: i32,
    damage: i32,
}

#[derive(Debug, Deserialize)]
struct Oathman {
    splits: i32,
    open: i32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    lies_as: BTreeMap<ActorKind, String>,
    stirs: BTreeMap<ActorKind, String>,
    /// From where it lay, and otherwise.
    finds: BTreeMap<ActorKind, (String, String)>,
    falls: BTreeMap<ActorKind, String>,
    gnaws: String,
    fed: String,
    in_the_way: String,
    sheds: String,
    bare: String,
    cry: String,
    cry_felt: String,
    quenched: String,
    leaves_fire: String,
    stopped: String,
    splits: String,
    roused: String,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/barrow_dead.ron")).expect("data/barrow_dead.ron")
});

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/barrow_dead.ron"))
        .expect("data/text/barrow_dead.ron")
});

/// What is said when a sound wakes one in sight.
pub(crate) fn stirs(kind: ActorKind) -> Option<String> {
    WORDS.stirs.get(&kind).cloned()
}

/// What is said when it finds the looter, `lying` until then or not.
pub(crate) fn finds(kind: ActorKind, lying: bool) -> Option<String> {
    let (lay, stood) = WORDS.finds.get(&kind)?;
    Some(if lying { lay } else { stood }.clone())
}

pub(crate) fn falls(kind: ActorKind) -> Option<String> {
    WORDS.falls.get(&kind).cloned()
}

/// How loud its call is, where that is not as loud as any other's.
pub(crate) fn call(kind: ActorKind) -> Option<i32> {
    (kind == ActorKind::BarrowHound).then_some(RULES.hound.howl)
}

impl ActorKind {
    /// What it is taken for while it lies still and has not been found out.
    pub fn lies_as(self) -> Option<&'static str> {
        match self {
            Self::BoneWalker => Some("heap of bones"),
            _ => WORDS.lies_as.get(&self).map(String::as_str),
        }
    }
}

/// Goes over a new field and gives some places of the common dead to these.
pub(crate) fn place(w: &mut World, seed: u64) {
    let mut rng = crate::field::stage_rng(seed, "barrow dead");
    let mut there: BTreeMap<(usize, u16, ActorKind), u32> = BTreeMap::new();
    let all: Vec<ActorId> = w.actors().skip(1).map(|(id, _)| id).collect();
    for id in all {
        let Some(row) = w.instead_of(id, &mut rng) else {
            continue;
        };
        let at = w.actor(id).pos;
        // The dead a hand of the lich chose for itself stay as it had them.
        let kept = |h: &crate::hand::Hand| h.home.level == at.level && h.home.distance(at) <= 6;
        if w.hands().iter().any(kept) {
            continue;
        }
        let n = there
            .entry((at.level, w.zone_at(at), row.kind))
            .or_default();
        if *n < row.most {
            *n += 1;
            w.becomes(id, row.kind);
        }
    }
}

impl World {
    // ---- where they stand ----------------------------------------------

    /// Which of these, if any, takes the place of one of the common dead.
    /// One draw for each that could give its place up.
    fn instead_of(&self, id: ActorId, rng: &mut Rng) -> Option<&'static Place> {
        let a = self.actor(id);
        // Not one with a mail coat, goods to mind or a round to walk.
        if !a.alive
            || a.pos.level == 0
            || a.extra_hits > 0
            || !a.mind.route.is_empty()
            || self.claims.iter().any(|c| c.owner == id)
            || !RULES.places.iter().any(|p| p.was == a.kind)
        {
            return None;
        }
        let tier = self.tier_at(a.pos);
        let mut n = rng.below_incl(99);
        for p in &RULES.places {
            if p.was != a.kind
                || !(p.tiers.0..=p.tiers.1).contains(&tier)
                || (p.cairns && a.pos.level != CRYPTS)
            {
                continue;
            }
            if n < p.share {
                return Some(p);
            }
            n -= p.share;
        }
        None
    }

    fn becomes(&mut self, id: ActorId, kind: ActorKind) {
        let now = self.time;
        let actor = &mut self.actors[id.0 as usize];
        let was = std::mem::replace(actor, crate::actor::Actor::new(kind, actor.pos, now));
        actor.facing_right = was.facing_right;
        actor.next_time = was.next_time;
        actor.parked = was.parked;
        // It lies or stands as its kind does, unless it is up to something.
        let resting = matches!(was.mind.state, State::Dormant | State::Idle);
        if !resting {
            actor.mind.state = was.mind.state;
            actor.revealed = true;
        }
        actor.mind.home = was.mind.home;
        actor.mind.last_known = was.mind.last_known;
        actor.mind.heard = was.mind.heard;
    }

    /// One of the common dead has come in or got up after the field was laid
    /// out: it may be one of these. Which, goes by who it is and where it
    /// stands and not by the hour, so that a field left alone for days comes
    /// out the same as one that was watched.
    pub(crate) fn another_of_the_dead(&mut self, id: ActorId) {
        let at = self.actor(id).pos;
        let place = (at.level as u64) << 32 | (at.x as u64 & 0xFFFF) << 16 | (at.y as u64 & 0xFFFF);
        let mut rng = Rng::new(place.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ u64::from(id.0) << 8);
        if let Some(p) = self.instead_of(id, &mut rng) {
            self.becomes(id, p.kind);
        }
    }

    /// Whether what a robbed mound sends up brings the stones along.
    pub(crate) fn comes_with_its_cairn(
        &self,
        kind: ActorKind,
        zone: u16,
    ) -> Option<(ActorKind, &'static String)> {
        let next = ActorId(self.actors.len() as u32);
        (kind == ActorKind::BoneWalker
            && self.cairn_tier(zone) >= 2
            && self.lot(next, 41).percent(RULES.roused))
        .then_some((ActorKind::CairnWalker, &WORDS.roused))
    }

    // ---- their turns ---------------------------------------------------

    /// What one of these does before it thinks of the looter at all.
    pub(crate) fn barrow_dead_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        match self.actor(id).kind {
            ActorKind::BarrowHound => self.hound_turn(id, events),
            ActorKind::PyreDead => {
                self.minds_its_fire(id, events);
                None
            }
            ActorKind::Keener => {
                let a = self.actor(id);
                let pressed = a.mind.state == State::Hunting
                    && a.pos.is_adjacent(self.player().pos)
                    && self.lot(id, 42).percent(60);
                if !pressed {
                    return None;
                }
                let from = a.pos;
                let spent = self.step_away_from_player(id, events);
                (self.actor(id).pos != from).then_some(spent)
            }
            _ => None,
        }
    }

    /// What one of these does in place of closing in on the looter.
    pub(crate) fn keeps_its_distance(
        &mut self,
        id: ActorId,
        sees: bool,
        events: &mut Vec<Event>,
    ) -> Option<u32> {
        let (here, there) = (self.actor(id).pos, self.player().pos);
        if !sees || here.level != there.level {
            return None;
        }
        let far = here.distance(there);
        match self.actor(id).kind {
            ActorKind::BarrowBowman => {
                let r = &RULES.bowman;
                if !(r.near..=r.far).contains(&far) || self.is_maimed(id, Location::Arms) {
                    return None;
                }
                if self.readies_from_afar(id, r.again, events) {
                    return Some(cost::STEP);
                }
                // It stands and feels for the next arrow while it is seen.
                self.is_visible(here).then_some(cost::WAIT)
            }
            ActorKind::Keener => {
                let r = &RULES.keener;
                if far <= r.carries && self.readies_from_afar(id, r.again, events) {
                    return Some(cost::STEP);
                }
                if far < r.keeps {
                    return Some(self.step_away_from_player(id, events));
                }
                (far == r.keeps || self.is_visible(here)).then_some(cost::WAIT)
            }
            _ => None,
        }
    }

    // ---- the barrow hound ----------------------------------------------

    /// The nearest piece of meat a hound can smell and get to.
    fn meat_near(&self, id: ActorId) -> Option<(ItemId, GridPos)> {
        let here = self.actor(id).pos;
        let r = RULES.hound.smells as i32;
        let mut best: Option<(u32, ItemId, GridPos)> = None;
        for dy in -r..=r {
            for dx in -r..=r {
                let p = here.offset(dx, dy);
                let Some(cell) = self.levels[p.level].cell(p.x, p.y) else {
                    continue;
                };
                if p != here && !self.creature_can_enter(p) {
                    continue;
                }
                let meat = cell.items.iter().copied().find(|i| {
                    matches!(self.item(*i).kind, ItemKind::RawMeat | ItemKind::RoastMeat)
                });
                let clear = || {
                    path::line_clear((here.x, here.y), (p.x, p.y), |x, y| {
                        !self.is_passable(GridPos::new(p.level, x, y))
                    })
                };
                if let Some(item) = meat.filter(|_| clear()) {
                    let far = here.distance(p);
                    if best.is_none_or(|(d, ..)| far < d) {
                        best = Some((far, item, p));
                    }
                }
            }
        }
        best.map(|(_, item, p)| (item, p))
    }

    fn hound_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let state = self.actor(id).mind.state;
        if state == State::Dormant {
            return None;
        }
        if self.actor(id).smelled {
            // Fed. Only a blow gets it up again.
            if state == State::Hunting {
                return None;
            }
            let mind = &mut self.actors[id.0 as usize].mind;
            mind.state = State::Dormant;
            return Some(cost::WAIT);
        }
        let (item, at) = self.meat_near(id)?;
        let here = self.actor(id).pos;
        if at != here {
            return self.step_toward(id, at, events);
        }
        let food = self.item(item).kind.name();
        if self.item(item).count > 1 {
            self.items[item.0 as usize].count -= 1;
        } else {
            self.destroy_item(item);
        }
        let actor = &mut self.actors[id.0 as usize];
        actor.smelled = true;
        actor.mind.state = State::Dormant;
        actor.mind.last_known = None;
        if state == State::Hunting {
            events.push(Event::Lost(id));
        }
        if self.is_visible(here) {
            events.push(Event::Message(WORDS.gnaws.replace("{food}", food)));
        }
        Some(RULES.hound.gnaws * cost::WAIT)
    }

    /// What Examine adds about one of these.
    pub(crate) fn barrow_dead_told(&self, id: ActorId) -> Option<&'static str> {
        let a = self.actor(id);
        (a.kind == ActorKind::BarrowHound && a.smelled && a.mind.state == State::Dormant)
            .then_some(WORDS.fed.as_str())
    }

    // ---- the barrow bowman ---------------------------------------------

    /// The tiles an arrow goes over, from beside the bow on through the
    /// looter until something stops it.
    pub(crate) fn line_of_flight(&self, from: GridPos, through: GridPos) -> Vec<GridPos> {
        let far = RULES.bowman.far;
        let times = far.div_ceil(from.distance(through).max(1)) as i32;
        let end = from.offset((through.x - from.x) * times, (through.y - from.y) * times);
        path::line_between((from.x, from.y), (end.x, end.y))
            .into_iter()
            .chain([(end.x, end.y)])
            .map(|(x, y)| GridPos::new(from.level, x, y))
            .take_while(|p| from.distance(*p) <= far && self.is_passable(*p))
            .collect()
    }

    /// An arrow goes down the line it was drawn along, into the first body
    /// on it.
    pub(crate) fn arrow_flies(
        &mut self,
        id: ActorId,
        line: &[GridPos],
        heavy: Heavy,
        events: &mut Vec<Event>,
    ) {
        let from = self.actor(id).pos;
        let mut last = from;
        for &p in line {
            if !self.is_passable(p) {
                break;
            }
            last = p;
            let Some(hit) = self.actor_at(p) else {
                continue;
            };
            if hit == ActorId::PLAYER {
                self.creature_blow(id, false, Some(heavy), events);
                return;
            }
            if let Some(h) = self.hand_of(hit) {
                self.creature_strikes_hand(id, h, events);
                return;
            }
            self.make_noise(from, 0, Sound::BowShot, id, false, events);
            if self.is_visible(p) {
                let line = WORDS.in_the_way.replace("{name}", self.actor_name(hit));
                events.push(Event::Message(line));
            }
            self.hurt_by(hit, 1, false, events);
            return;
        }
        self.make_noise(from, 0, Sound::BowShot, id, false, events);
        if self.is_visible(from) {
            events.push(Event::Message(self.telling(id, &heavy.text.miss)));
        }
        if last != from {
            // It lies where it came down.
            let item = self.arrows_at(last, 1);
            if item.is_some() {
                events.push(Event::Hurled {
                    actor: id,
                    from,
                    to: last,
                    item,
                    bone: false,
                });
            }
        }
    }

    fn arrows_at(&mut self, at: GridPos, n: u32) -> Option<ItemId> {
        let lying = self.levels[at.level].cell(at.x, at.y).and_then(|c| {
            c.items
                .iter()
                .copied()
                .find(|i| self.item(*i).kind == ItemKind::Arrows)
        });
        let id = match lying {
            Some(stack) => {
                self.items[stack.0 as usize].count += n;
                stack
            }
            None => {
                let new = self.spawn_item(ItemKind::Arrows, ItemLocation::Ground(at))?;
                self.items[new.0 as usize].count = n;
                new
            }
        };
        Some(id)
    }

    // ---- the cairn walker ----------------------------------------------

    /// Says what a wound has cost a cairn walker in stones.
    pub(crate) fn sheds_stones(&mut self, id: ActorId, before: u32, events: &mut Vec<Event>) {
        if self.actor(id).kind != ActorKind::CairnWalker {
            return;
        }
        let armour = |hits: u32| cairn_armour(hits, ActorKind::CairnWalker.stats().unwrap().armour);
        let now = armour(self.actor(id).hits_taken);
        if now < armour(before) {
            let line = if now == 0 { &WORDS.bare } else { &WORDS.sheds };
            events.push(Event::Message(line.clone()));
            let at = self.actor(id).pos;
            self.make_noise(at, 0, Sound::RubbleFall, id, false, events);
        }
    }

    // ---- the keener ----------------------------------------------------

    pub(crate) fn cries_out(&mut self, id: ActorId, heavy: Heavy, events: &mut Vec<Event>) {
        let r = &RULES.keener;
        let (here, there) = (self.actor(id).pos, self.player().pos);
        self.make_noise(here, r.loud, Sound::Keening, id, true, events);
        if here.level != there.level || here.distance(there) > r.carries {
            events.push(Event::Message(self.telling(id, &heavy.text.miss)));
            return;
        }
        events.push(Event::Message(WORDS.cry.clone()));
        if self.player().dread < self.nerve() {
            events.push(Event::Message(WORDS.cry_felt.clone()));
        }
        self.add_dread(r.dread, events);
    }

    // ---- the pyre-dead -------------------------------------------------

    /// Whether a creature is burning, and none the worse for it.
    pub fn is_alight(&self, id: ActorId) -> bool {
        let a = self.actor(id);
        a.kind == ActorKind::PyreDead && a.masked && a.alive
    }

    /// Where the pyre-dead give light, and how far.
    pub(crate) fn walking_fires(&self) -> impl Iterator<Item = (GridPos, i32)> + '_ {
        self.actors()
            .filter(|(id, _)| self.is_alight(*id))
            .map(|(_, a)| (a.pos, RULES.pyre.light))
    }

    /// Water puts it out, and it sets spilt oil going.
    fn minds_its_fire(&mut self, id: ActorId, events: &mut Vec<Event>) {
        if !self.is_alight(id) {
            return;
        }
        let at = self.actor(id).pos;
        match self.liquid_at(at) {
            Some(Liquid::Water) => {
                self.actors[id.0 as usize].masked = false;
                self.make_noise(
                    at,
                    crate::noise::loud::DRAG,
                    Sound::EmberHiss,
                    id,
                    false,
                    events,
                );
                if self.is_visible(at) {
                    events.push(Event::Message(WORDS.quenched.clone()));
                }
                self.refresh_sight();
            }
            Some(Liquid::Oil) => self.ignite_at(at, 1, events),
            _ => {}
        }
    }

    // ---- the oathman ---------------------------------------------------

    /// What the oathman's shield does with a blow: `None` if it does
    /// nothing, else what to say of it. `damage` is before armour.
    pub(crate) fn shield_takes(
        &mut self,
        id: ActorId,
        blow: Blow,
        weapon: &WeaponStats,
        damage: i32,
        part: Option<Location>,
        caught: Caught,
    ) -> Option<&'static str> {
        let a = self.actor(id);
        if a.kind != ActorKind::Oathman
            || !a.masked
            || part == Some(Location::Legs)
            || caught.unaware
            || caught.open
            || weapon.round
        {
            return None;
        }
        let heavy = blow == Blow::Heavy && weapon.edge != Edge::Pointed;
        if weapon.hews || heavy || damage >= RULES.oathman.splits {
            self.actors[id.0 as usize].masked = false;
            Some(&WORDS.splits)
        } else {
            Some(&WORDS.stopped)
        }
    }

    // ---- all of them ---------------------------------------------------

    /// What stones shed, fire put out or a split shield do to the numbers.
    pub(crate) fn barrow_dead_stats(&self, id: ActorId, stats: &mut CreatureStats) {
        let a = self.actor(id);
        match a.kind {
            ActorKind::CairnWalker => stats.armour = cairn_armour(a.hits_taken, stats.armour),
            ActorKind::PyreDead if !a.masked => {
                let out = &RULES.pyre.out;
                stats.attack -= out.attack;
                stats.defence -= out.defence;
                stats.damage -= out.damage;
            }
            ActorKind::Oathman if !a.masked => stats.defence -= RULES.oathman.open,
            _ => {}
        }
    }

    /// What one of these leaves where it falls.
    pub(crate) fn barrow_dead_falls(&mut self, id: ActorId, at: GridPos, events: &mut Vec<Event>) {
        match self.actor(id).kind {
            ActorKind::PyreDead if self.actor(id).masked => {
                self.ignite_at(at, RULES.pyre.leaves, events);
                if self.burning(at) && self.is_visible(at) {
                    events.push(Event::Message(WORDS.leaves_fire.clone()));
                }
            }
            ActorKind::BarrowBowman if !self.necro_servant(id) => {
                let (low, high) = RULES.bowman.leaves;
                let n = self.lot(id, 43).range(low, high) as u32;
                self.arrows_at(at, n);
            }
            _ => {}
        }
    }

    /// Whether one of these has lost what it had on: the last stone, the
    /// fire or the shield.
    pub fn stripped(&self, id: ActorId) -> bool {
        let a = self.actor(id);
        match a.kind {
            ActorKind::CairnWalker => {
                a.alive && self.combat_stats(id).is_some_and(|s| s.armour == 0)
            }
            ActorKind::PyreDead | ActorKind::Oathman => !a.masked,
            _ => false,
        }
    }

    /// For the test scripts: water where the first pyre-dead stands.
    pub fn qa_soak_the_fire(&mut self) {
        let fire = self.actors().find(|(id, _)| self.is_alight(*id));
        if let Some(at) = fire.map(|(_, a)| a.pos) {
            self.splash(at, Liquid::Water, &mut Vec::new());
        }
    }

    /// For the test scripts: each of the six that is about, what it is
    /// doing and what is left of what it wears.
    pub fn barrow_dead_line(&self) -> String {
        let mut out = Vec::new();
        for (id, a) in self.actors().skip(1) {
            let more = match a.kind {
                ActorKind::BarrowHound if a.smelled => " fed",
                ActorKind::PyreDead if a.masked => " alight",
                ActorKind::Oathman if a.masked => " shield",
                ActorKind::BarrowHound
                | ActorKind::BarrowBowman
                | ActorKind::Keener
                | ActorKind::PyreDead
                | ActorKind::Oathman => "",
                ActorKind::CairnWalker => {
                    let left = self.combat_stats(id).map_or(0, |s| s.armour);
                    ["", " stones 1", " stones 2", " stones 3"][left.clamp(0, 3) as usize]
                }
                _ => continue,
            };
            out.push(format!(
                "{} {}{}{more} {} {},{}",
                id.0,
                a.kind.name(),
                if a.alive { "" } else { " fallen" },
                a.mind.state.name(),
                a.pos.x,
                a.pos.y
            ));
        }
        out.join("; ")
    }
}

fn cairn_armour(hits: u32, whole: i32) -> i32 {
    (whole - RULES.cairn.sheds * hits as i32).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::entity::EquipSlot;
    use crate::field::{roll_field_for_test, FieldParams};
    use crate::geom::Dir8;
    use crate::schedule::TURN;
    use crate::world::{Interaction, InteractionTarget};

    const HERE: GridPos = GridPos::new(0, 36, 16);

    /// A looter alone on open grass by day.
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

    fn said(events: &[Event], what: &str) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(what)))
    }

    fn arm(w: &mut World, kind: ItemKind) {
        let id = w.spawn_item(kind, ItemLocation::Ground(HERE)).unwrap();
        w.detach(id);
        for slot in [EquipSlot::MainHand, EquipSlot::OffHand] {
            w.player_mut().equipment[slot.index()] = None;
        }
        assert!(w.equip(id, EquipSlot::MainHand), "{kind:?} in hand");
    }

    /// Blows of one kind until one of them hits.
    fn hit(w: &mut World, id: ActorId, blow: Blow) -> Vec<Event> {
        for _ in 0..60 {
            w.player_mut().stamina = 20;
            w.player_mut().health = Default::default();
            // Nothing answers: the blow is all there is to see.
            w.actors[id.0 as usize].next_time = w.time + 50 * TURN;
            let events = w.perform(Action::Interact(
                InteractionTarget::Actor(id),
                Interaction::Attack(blow),
            ));
            let landed = events
                .iter()
                .any(|e| matches!(e, Event::Attack(r) if r.hit && r.label.starts_with("You")));
            if landed {
                return events;
            }
        }
        panic!("sixty blows and not a hit");
    }

    #[test]
    fn every_one_of_them_has_its_words() {
        for p in &RULES.places {
            assert!(finds(p.kind, true).is_some() && falls(p.kind).is_some());
            assert!(p.tiers.0 <= p.tiers.1 && p.share < 100 && p.most > 0);
            let tier = p.kind.stats().unwrap().tier;
            assert!(u32::from(p.tiers.0) >= tier, "{:?} above its tier", p.kind);
        }
        for kind in [
            ActorKind::BoneWalker,
            ActorKind::BarrowHound,
            ActorKind::BarrowBowman,
            ActorKind::CairnWalker,
        ] {
            assert!(kind.lies_as().is_some());
            assert_eq!(kind.rest_state(), State::Dormant);
        }
        assert!(ActorKind::Shambler.lies_as().is_none());
    }

    #[test]
    fn they_stand_in_the_fields_and_no_field_has_more_dead_for_it() {
        let mut seen: BTreeMap<ActorKind, u32> = BTreeMap::new();
        for seed in [1, 2, 3] {
            let w = roll_field_for_test(seed);
            assert_eq!(w, roll_field_for_test(seed), "the same field twice");
            for (id, a) in w.actors().skip(1) {
                *seen.entry(a.kind).or_default() += 1;
                let Some(p) = RULES.places.iter().find(|p| p.kind == a.kind) else {
                    continue;
                };
                let tier = w.tier_at(a.pos);
                assert!(
                    (p.tiers.0..=5).contains(&tier),
                    "{:?} in tier {tier}",
                    a.kind
                );
                assert!(a.pos.level > 0);
                assert!(!w.claims.iter().any(|c| c.owner == id));
                assert_eq!(a.mind.home, a.pos);
                assert_eq!(a.mind.state, a.kind.rest_state());
            }
            // The same places, whoever lies in them.
            let mut plain =
                crate::field::before_secrets(seed, &FieldParams::default(), &mut |_| {});
            crate::secrets::place(&mut plain, seed);
            crate::unmarked::place(&mut plain, seed, &FieldParams::default());
            let at = |w: &World| -> Vec<GridPos> {
                w.actors()
                    .skip(1)
                    .filter(|(_, a)| a.pos.level > 0)
                    .map(|(_, a)| a.pos)
                    .collect()
            };
            assert_eq!(at(&w), at(&plain));
        }
        for p in &RULES.places {
            assert!(seen.contains_key(&p.kind), "no {:?} anywhere", p.kind);
        }
        // The common dead are still the common dead.
        let new: u32 = RULES
            .places
            .iter()
            .map(|p| p.kind)
            .collect::<std::collections::BTreeSet<_>>()
            .iter()
            .map(|k| seen[k])
            .sum();
        let old = seen[&ActorKind::BoneWalker] + seen[&ActorKind::Shambler];
        eprintln!("{seen:?}");
        assert!(new * 4 > old && new < old, "{new} of them and {old} others");
    }

    #[test]
    fn a_hound_howls_and_wakes_what_lies_near() {
        let mut w = arena(Background::Warrior, 5);
        let hound = w
            .spawn_actor(ActorKind::BarrowHound, HERE.offset(4, 0))
            .unwrap();
        let bones = w
            .spawn_actor(ActorKind::BoneWalker, HERE.offset(7, 0))
            .unwrap();
        assert_eq!(w.actor_name(hound), "heap of bones");
        let mut events = Vec::new();
        w.start_hunting(hound, false, &mut events);
        assert!(said(&events, "howl"));
        assert_ne!(w.actor(bones).mind.state, State::Dormant);
        assert!(!ActorKind::BarrowHound.opens_doors());
        assert!(crate::melee::parts_of(ActorKind::BarrowHound)
            .iter()
            .all(|p| *p != Location::Arms));
    }

    #[test]
    fn a_hound_leaves_the_looter_for_meat_and_a_blow_brings_it_back() {
        let mut w = arena(Background::Warrior, 5);
        let hound = foe(&mut w, ActorKind::BarrowHound, 2, 0);
        let meat = w
            .spawn_item(ItemKind::RawMeat, ItemLocation::Ground(HERE.offset(4, 1)))
            .unwrap();
        let mut events = Vec::new();
        for _ in 0..6 {
            w.creature_turn(hound, &mut events);
        }
        assert!(said(&events, "forgets you"), "{events:?}");
        assert_eq!(w.actor(hound).pos, HERE.offset(4, 1));
        assert_ne!(
            w.item(meat).location,
            ItemLocation::Ground(HERE.offset(4, 1))
        );
        assert_eq!(w.actor(hound).mind.state, State::Dormant);
        assert!(w.sleeps_through(hound) && w.barrow_dead_told(hound).is_some());
        // Nothing but a blow moves it now.
        w.make_noise(HERE, 9, Sound::Bell, ActorId::PLAYER, true, &mut events);
        assert_eq!(w.actor(hound).mind.state, State::Dormant);
        w.hurt_creature(hound, 1, &mut events);
        assert_eq!(w.actor(hound).mind.state, State::Hunting);
        w.creature_turn(hound, &mut events);
        assert_eq!(w.actor(hound).mind.state, State::Hunting);
    }

    /// A bowman five tiles east with its bow drawn.
    fn drawn(seed: u64) -> (World, ActorId) {
        let mut w = arena(Background::Warrior, seed);
        let id = foe(&mut w, ActorKind::BarrowBowman, 5, 0);
        let mut events = Vec::new();
        w.creature_turn(id, &mut events);
        assert!(w.is_winding_up(id), "{events:?}");
        w.count_act();
        (w, id)
    }

    fn shot(events: &[Event]) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::Strike(s) if s.blow == Blow::Shot))
    }

    #[test]
    fn an_arrow_goes_down_its_line_and_nowhere_else() {
        // Along the line it finds the looter, further off or nearer.
        for dx in [-1, 0, 1] {
            let (mut w, id) = drawn(3);
            w.player_mut().pos = HERE.offset(dx, 0);
            let mut events = Vec::new();
            w.creature_turn(id, &mut events);
            assert!(shot(&events), "{dx}: {events:?}");
            assert_eq!(w.actor(id).pos, HERE.offset(5, 0));
            // Then it has to find another, and says nothing for a while.
            w.count_act();
            w.creature_turn(id, &mut events);
            assert!(!w.is_winding_up(id));
        }
        // A step to the side, and it lies on the grass behind.
        let (mut w, id) = drawn(3);
        w.player_mut().pos = HERE.offset(0, 1);
        let mut events = Vec::new();
        w.creature_turn(id, &mut events);
        assert!(!shot(&events) && said(&events, "without you"), "{events:?}");
        let lies = events.iter().find_map(|e| match e {
            Event::Hurled { item, to, .. } => Some((item.unwrap(), *to)),
            _ => None,
        });
        let (item, to) = lies.expect("an arrow in the grass");
        assert_eq!(w.item(item).kind, ItemKind::Arrows);
        assert_eq!((to.y, to.x < HERE.x), (HERE.y, true));
    }

    #[test]
    fn an_arrow_stops_in_whatever_stands_in_front() {
        let (mut w, id) = drawn(3);
        let other = foe(&mut w, ActorKind::Shambler, 2, 0);
        let mut events = Vec::new();
        w.creature_turn(id, &mut events);
        assert!(!shot(&events) && said(&events, "in front of it"));
        assert_eq!(w.actor(other).hits_taken, 1);
    }

    #[test]
    fn a_bowman_with_no_arms_to_draw_with_comes_on_like_the_rest() {
        let mut w = arena(Background::Warrior, 3);
        let id = foe(&mut w, ActorKind::BarrowBowman, 5, 0);
        w.actors[id.0 as usize].hits_taken = 1;
        w.wound_part(
            id,
            Some(Location::Arms),
            true,
            Edge::Blunt,
            1,
            &mut Vec::new(),
        );
        w.creature_turn(id, &mut Vec::new());
        assert!(!w.is_winding_up(id));
        assert_eq!(w.actor(id).pos.distance(HERE), 4);
        let mut events = Vec::new();
        w.hurt_creature(id, 9, &mut events);
        let left = w.actor(id).pos;
        let cell = w.levels[0].cell(left.x, left.y).unwrap();
        assert!(cell
            .items
            .iter()
            .any(|i| w.item(*i).kind == ItemKind::Arrows && w.item(*i).count >= 2));
    }

    #[test]
    fn the_cairn_comes_off_a_stone_at_a_time() {
        let mut w = arena(Background::Warrior, 7);
        let id = foe(&mut w, ActorKind::CairnWalker, 1, 0);
        let mut last = w.combat_stats(id).unwrap().armour;
        assert_eq!(last, 3);
        arm(&mut w, ItemKind::Mace);
        let mut events = Vec::new();
        while w.actor(id).alive && w.actor(id).hits_taken < 3 {
            events.extend(hit(&mut w, id, Blow::Strike));
            let now = w.combat_stats(id).unwrap().armour;
            assert_eq!(now, (3 - w.actor(id).hits_taken as i32).max(0));
            assert!(now <= last);
            last = now;
        }
        assert!(said(&events, "Stones slide") || said(&events, "last of its stones"));
    }

    #[test]
    fn a_cry_frightens_and_wakes_and_a_wound_stops_it() {
        let mut w = arena(Background::Warrior, 7);
        let id = foe(&mut w, ActorKind::Keener, 4, 0);
        let bones = w
            .spawn_actor(ActorKind::BoneWalker, HERE.offset(7, 1))
            .unwrap();
        w.creature_turn(id, &mut Vec::new());
        assert!(w.is_winding_up(id));
        let dread = w.player().dread;
        w.count_act();
        let mut events = Vec::new();
        w.creature_turn(id, &mut events);
        assert!(said(&events, "cries out"), "{events:?}");
        assert!(w.player().dread > dread);
        assert_ne!(w.actor(bones).mind.state, State::Dormant);
        // Not again at once.
        w.count_act();
        w.creature_turn(id, &mut events);
        assert!(!w.is_winding_up(id));
        // The next one is cut off.
        for _ in 0..RULES.keener.again {
            w.count_act();
        }
        w.creature_turn(id, &mut events);
        assert!(w.is_winding_up(id));
        w.actors[id.0 as usize].hits_taken = 1;
        w.wound_part(id, Some(Location::Body), false, Edge::Blunt, 1, &mut events);
        assert!(!w.is_winding_up(id));
    }

    #[test]
    fn a_keener_gives_ground_to_whoever_comes_near() {
        let mut w = arena(Background::Warrior, 7);
        let id = foe(&mut w, ActorKind::Keener, 2, 0);
        // As if she had only now cried.
        w.creature_turn(id, &mut Vec::new());
        w.count_act();
        w.creature_turn(id, &mut Vec::new());
        w.count_act();
        for _ in 0..3 {
            w.creature_turn(id, &mut Vec::new());
        }
        assert_eq!(w.actor(id).pos.distance(HERE), RULES.keener.keeps);
    }

    #[test]
    fn water_puts_out_the_pyre_dead_and_nothing_else_does() {
        let mut w = arena(Background::Warrior, 9);
        let id = foe(&mut w, ActorKind::PyreDead, 3, 0);
        let whole = w.combat_stats(id).unwrap();
        assert!(w.is_alight(id));
        assert_eq!(w.walking_fires().count(), 1);
        let mut events = Vec::new();
        // Fire is nothing to it.
        w.ignite_at(w.actor(id).pos, 5, &mut events);
        w.brew_turn(2, &mut events);
        assert_eq!(w.actor(id).hits_taken, 0);
        let at = w.actor(id).pos;
        w.splash(at, Liquid::Water, &mut events);
        w.creature_turn(id, &mut events);
        assert!(!w.is_alight(id) && said(&events, "steam"));
        assert_eq!(w.walking_fires().count(), 0);
        let out = w.combat_stats(id).unwrap();
        assert!(out.attack < whole.attack && out.damage < whole.damage);
        // Out, it leaves no fire behind.
        let at = w.actor(id).pos;
        w.hurt_creature(id, 9, &mut events);
        assert!(!w.burning(at));
        let id = foe(&mut w, ActorKind::PyreDead, -4, 0);
        let at = w.actor(id).pos;
        w.hurt_creature(id, 9, &mut events);
        assert!(w.burning(at) && said(&events, "floor burns"));
    }

    #[test]
    fn a_shield_stops_a_blow_until_something_splits_it() {
        // One with no great arm, whose knife splits nothing.
        let mut w = arena(Background::Thief, 11);
        let id = foe(&mut w, ActorKind::Oathman, 1, 0);
        arm(&mut w, ItemKind::Dagger);
        // The legs are under it.
        let events = hit(&mut w, id, Blow::Aimed(Location::Legs));
        assert!(!said(&events, "shield"), "{events:?}");
        w.actors[id.0 as usize].hits_taken = 0;
        let whole = w.combat_stats(id).unwrap().defence;
        let events = hit(&mut w, id, Blow::Aimed(Location::Head));
        assert!(said(&events, "shield takes it"), "{events:?}");
        assert_eq!(w.actor(id).hits_taken, 0);
        // A chain goes round it and leaves it whole.
        arm(&mut w, ItemKind::Flail);
        let events = hit(&mut w, id, Blow::Aimed(Location::Head));
        assert!(!said(&events, "shield"), "{events:?}");
        assert!(w.actor(id).masked);
        w.actors[id.0 as usize].hits_taken = 0;
        // An axe is what splits one.
        arm(&mut w, ItemKind::TwoHandedAxe);
        let events = hit(&mut w, id, Blow::Aimed(Location::Head));
        assert!(said(&events, "splits"), "{events:?}");
        assert_eq!(w.actor(id).hits_taken, 0);
        assert_eq!(w.combat_stats(id).unwrap().defence, whole - 1);
        let events = hit(&mut w, id, Blow::Aimed(Location::Head));
        assert!(!said(&events, "shield"));
        // Nobody can take the mask off a man with a shield.
        assert!(!w
            .interactions_at(HERE.offset(1, 0))
            .iter()
            .any(|(_, i)| *i == Interaction::TakeMask));
    }

    #[test]
    fn a_line_of_flight_goes_through_the_looter() {
        let w = arena(Background::Warrior, 1);
        for d in Dir8::ALL {
            let (dx, dy) = d.delta();
            for (x, y) in [(dx * 3, dy * 3), (dx * 4 + dy, dy * 4 + dx)] {
                let from = HERE.offset(x, y);
                let line = w.line_of_flight(from, HERE);
                assert!(line.contains(&HERE), "{x},{y}: {line:?}");
                assert!(line.iter().all(|p| from.distance(*p) <= RULES.bowman.far));
            }
        }
    }
}
