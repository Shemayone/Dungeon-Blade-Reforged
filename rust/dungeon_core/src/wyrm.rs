//! The Wyrm in the last tomb, and the princess it holds.
//!
//! The lich-dragon lies asleep on its hoard in the middle of the hall at
//! the far end of the deep (`depths.rs`). The way in winds, so it is
//! heard long before it is seen. It wakes when the looter comes near it
//! with nothing between them, when something loud reaches it, or when
//! the looter does harm in its hall. Awake, it fights as any creature
//! does, with three powers of its own: grave breath, a cone it breathes
//! every few turns that the looter must throw themselves clear of; the
//! beat of its wings, which puts out every flame near it; and renewal, by which
//! its wounds close for as long as the princess is chained to it. Its
//! true name spoken (`threads.rs`) holds its breath for a while.
//!
//! The princess is an actor of her own kind with no row among the
//! creatures: nothing hunts her and she strikes at nothing. She lies
//! chained a few steps from it. Freeing and carrying her are the
//! ways to win's (part three of 13e).
//!
//! Numbers are in `data/depths.ron` under `wyrm`, words in
//! `data/text/depths.ron`.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::check::{self, Difficulty, Modifier};
use crate::combat::Family;
use crate::depths::{rules, words, HEARD_TOLD};
use crate::geom::{Dir8, GridPos};
use crate::noise::Sound;
use crate::rules::Skill;
use crate::world::{Event, World};
use crate::wound::{Location, Severity};

/// The numbers of the Wyrm, in `data/depths.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WyrmRules {
    /// The looter this near, with nothing between, wakes it.
    pub wakes_within: u32,
    /// Steps from it at which each of the lines in `heard` is said, the
    /// farthest first.
    pub heard_at: Vec<u32>,
    /// How far off its wings put out a flame.
    pub wing_reach: u32,
    pub breath_every: u64,
    pub breath_reach: i32,
    pub breath_dread: i32,
    pub breath_hits: u32,
    pub wing_every: u64,
    pub renew_every: u64,
}

/// The words of the Wyrm, in `data/text/depths.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WyrmText {
    /// It is heard breathing, nearer and nearer, before it is seen.
    pub heard: Vec<String>,
    pub wakes: String,
    /// It wakes somewhere out of sight.
    pub wakes_far: String,
    pub breath: String,
    pub breath_dodged: String,
    pub breath_hits: String,
    /// `{who}` is the name of what the breath caught.
    pub breath_others: String,
    pub breath_held: String,
    pub wingbeat: String,
    pub flames_out: String,
    pub renews: String,
}

/// The words of the princess.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrincessText {
    pub name: String,
    pub examine: String,
    pub bound: String,
}

/// The setting's terms filled in, and the first letter made a capital,
/// for words that open with a term such as "the Pale Wyrm".
pub(crate) fn sentence(s: &str) -> String {
    let filled = crate::text::fill(s);
    // A term filled in at the head of a sentence ("[wyrm] goes still")
    // starts it with a capital, wherever the sentence falls.
    let mut out = String::with_capacity(filled.len());
    let mut head = true;
    let mut last = ' ';
    for c in filled.chars() {
        if head && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            head = false;
        } else {
            out.push(c);
            if !c.is_whitespace() {
                head = false;
            }
        }
        if c == ' ' && matches!(last, '.' | '!' | '?') {
            head = true;
        }
        last = c;
    }
    out
}

impl WyrmText {
    pub(crate) fn fill(&mut self) {
        for s in [
            &mut self.wakes,
            &mut self.wakes_far,
            &mut self.breath,
            &mut self.breath_dodged,
            &mut self.breath_hits,
            &mut self.breath_others,
            &mut self.breath_held,
            &mut self.wingbeat,
            &mut self.flames_out,
            &mut self.renews,
        ] {
            *s = sentence(s);
        }
        for s in &mut self.heard {
            *s = sentence(s);
        }
    }
}

impl PrincessText {
    pub(crate) fn fill(&mut self) {
        self.examine = sentence(&self.examine);
        self.bound = sentence(&self.bound);
    }
}

/// How the Wyrm and the princess stand, kept with the deep.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WyrmState {
    /// It has woken, and does not sleep again.
    pub woke: bool,
    /// The looter's turn from which it can breathe again.
    pub breath_at: u64,
    /// The turn from which it beats its wings again.
    pub wing_at: u64,
    /// The turn at which its wounds next close.
    pub renew_at: u64,
    /// The princess, once she is laid in the hall.
    pub princess: Option<ActorId>,
    /// She is chained, and the Wyrm drinks from her.
    pub bound: bool,
    /// Times it has breathed, beaten its wings and renewed, for the
    /// test scripts.
    pub breaths: u32,
    pub wingbeats: u32,
    pub renewed: u32,
    /// The four marked pillars are down: the turn the roof of the hall
    /// comes down, and whether it has been heard to creak.
    pub roof_falls_at: Option<u64>,
    pub roof_creaked: bool,
    /// Her chains are struck off; she woke when they were; she is on the
    /// looter's back; the Wyrm's breath has hurt her this much.
    pub chains_off: bool,
    pub awake: bool,
    pub carried: bool,
    pub princess_hurt: u32,
    /// The Wyrm has come up out of the deep after her, until dawn; where
    /// it lay in its hall; the clock time it last came up a level, or
    /// the looter last stood on its level.
    pub abroad: bool,
    pub home: Option<GridPos>,
    pub came_up_at: u64,
}

impl World {
    /// The princess laid in the hall by the last tomb's map is chained
    /// there, and the Wyrm holds her; the anchors of its rite are hidden.
    pub(crate) fn chain_the_princess(&mut self) {
        let Some(level) = self.depths.as_ref().map(|d| d.level as usize) else {
            return;
        };
        let princess = self
            .actors()
            .find(|(_, a)| a.kind == ActorKind::Princess && a.pos.level == level)
            .map(|(id, _)| id);
        if let Some(d) = self.depths.as_mut() {
            d.wyrm.princess = princess;
            d.wyrm.bound = princess.is_some();
        }
        if let Some(id) = princess {
            let actor = &mut self.actors[id.0 as usize];
            actor.mind.state = State::Guarding;
            actor.revealed = true;
            let at = actor.pos;
            self.spawn_structure(crate::entity::StructureKind::Chains, at);
        }
        let home = self
            .actors()
            .find(|(_, a)| a.kind == ActorKind::LichDragon && a.pos.level == level)
            .map(|(_, a)| a.pos);
        if let Some(d) = self.depths.as_mut() {
            d.wyrm.home = home;
        }
        if let Some(id) = self.the_wyrm() {
            self.actors[id.0 as usize].mind.state = State::Dormant;
        }
        // The anchors of the rite are not to be seen until found.
        let Some(zone) = self.depths.as_ref().map(|d| d.hall_zone()) else {
            return;
        };
        let anchors: Vec<usize> = self
            .structures()
            .filter(|(_, s)| {
                s.kind == crate::entity::StructureKind::RiteAnchor
                    && s.pos.level == level
                    && self.zone_at(s.pos) == zone
            })
            .map(|(id, _)| id.0 as usize)
            .collect();
        for i in anchors {
            self.structures[i].hidden = true;
        }
    }

    /// Whether a tile is in the hall of the last tomb.
    pub(crate) fn in_the_hall(&self, pos: GridPos) -> bool {
        self.depths
            .as_ref()
            .is_some_and(|d| pos.level == d.level as usize && self.zone_at(pos) == d.hall_zone())
    }

    /// Whether the hall is the Coil, one long passage wound round the
    /// Wyrm. A deep cut before that was thought of holds an open cavern.
    pub(crate) fn hall_winds(&self) -> bool {
        self.depths
            .as_ref()
            .is_some_and(|d| d.hall.2.max(d.hall.3) > 44)
    }

    /// Whether two tiles of a level have nothing opaque between them.
    pub(crate) fn clear_between(&self, a: GridPos, b: GridPos) -> bool {
        a.level == b.level
            && crate::path::line_clear((a.x, a.y), (b.x, b.y), |x, y| {
                self.blocks_sight(GridPos::new(a.level, x, y))
            })
    }

    /// Something was done to the hall at `at`: the Wyrm wakes if it was
    /// asleep, and awake it comes to see, unless it has the looter in
    /// sight already.
    pub(crate) fn rouse_the_wyrm(&mut self, at: GridPos) {
        let Some(id) = self.the_wyrm() else {
            return;
        };
        let lies = self.actor(id).pos;
        if !self.actor(id).alive
            || lies.level != at.level
            || self.wyrm_bound_by_blood()
            || self.she_holds_the_stair()
            || (self.actor(id).mind.state == State::Hunting && self.creature_sees_player(id))
        {
            return;
        }
        let now = self.time;
        let mind = &mut self.actors[id.0 as usize].mind;
        mind.state = State::Hunting;
        mind.seen_at = now;
        mind.last_known = Some(at);
        mind.arrived_at = None;
    }

    /// Whether a hunter in the hall is still on its way to where it last
    /// knew the looter to be. The way round the Coil is long, and it
    /// does not give up until it has gone and looked.
    pub(crate) fn still_coming(&self, id: ActorId) -> bool {
        let a = self.actor(id);
        self.hall_winds()
            && a.mind.last_known.is_some_and(|p| {
                p.level == a.pos.level && self.in_the_hall(p) && p.distance(a.pos) > 1
            })
    }

    /// The Wyrm heard asleep, from farther off than it can be seen: each
    /// of the lines once, and never a farther one after a nearer.
    pub(crate) fn wyrm_heard(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let Some(d) = self.depths.as_ref().filter(|d| !d.wyrm.woke) else {
            return;
        };
        if !self.hall_winds() || !self.in_the_hall(here) {
            return;
        }
        let r = &rules().wyrm;
        let next = (0..r.heard_at.len())
            .rposition(|k| d.visited.contains(&(HEARD_TOLD + k as u16)))
            .map_or(0, |k| k + 1);
        if next >= r.heard_at.len() {
            return;
        }
        let Some(at) = self
            .the_wyrm()
            .map(|id| self.actor(id))
            .filter(|a| a.alive)
            .map(|a| a.pos)
        else {
            return;
        };
        let Some(steps) = self.steps_to(here, None, |p| p == at) else {
            return;
        };
        let Some(k) = r.heard_at.iter().rposition(|far| steps <= *far) else {
            return;
        };
        if k < next {
            return;
        }
        self.tell_once(HEARD_TOLD + k as u16);
        self.stop_travel(events);
        events.push(Event::Message(words().wyrm.heard[k].clone()));
    }

    /// Steps the looter would walk from a tile to the nearest one of its
    /// level that will do, with `open` out of the way if it stands in it.
    pub(crate) fn steps_to(
        &self,
        from: GridPos,
        open: Option<GridPos>,
        goal: impl Fn(GridPos) -> bool,
    ) -> Option<u32> {
        let level = self.levels.get(from.level)?;
        let index = |p: GridPos| (p.y * level.width + p.x) as usize;
        let mut seen = vec![false; (level.width * level.height) as usize];
        let mut queue = VecDeque::from([(from, 0)]);
        *seen.get_mut(index(from))? = true;
        while let Some((p, steps)) = queue.pop_front() {
            if goal(p) {
                return Some(steps);
            }
            for d in Dir8::ALL {
                let (dx, dy) = d.delta();
                let n = p.offset(dx, dy);
                if level.cell(n.x, n.y).is_none() || seen[index(n)] {
                    continue;
                }
                if Some(n) == open || self.is_passable(n) {
                    seen[index(n)] = true;
                    queue.push_back((n, steps + 1));
                }
            }
        }
        None
    }

    /// Whether the princess is still chained and drunk from.
    pub fn princess_bound(&self) -> bool {
        self.depths
            .as_ref()
            .is_some_and(|d| d.wyrm.bound && d.wyrm.princess.is_some())
    }

    /// The Wyrm's turn. `None` for anything that is not the Wyrm, or
    /// for a turn it leaves to the ordinary hunt (closing in, biting).
    pub(crate) fn wyrm_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        if self.actor(id).kind != ActorKind::LichDragon {
            return None;
        }
        // A Wyrm put down outside the deep (the tests', the old scripts')
        // fights as a plain creature.
        let wyrm = self.depths.as_ref()?.wyrm.clone();
        // Bound with blood, or held back by hers, it lies where it is and
        // does nothing.
        if self.wyrm_bound_by_blood() || self.she_holds_the_stair() {
            return Some(cost::WAIT);
        }
        let r = &rules().wyrm;
        let now = self.turn();
        let untouched = self.actor(id).hits_taken == 0;
        self.wyrm_renews(id, now, events);

        let here = self.actor(id).pos;
        let player = self.player().pos;
        if !wyrm.woke {
            // A looter come near it with nothing between them, a sound
            // loud enough, or harm done to it or in its hall.
            let near = self.in_the_hall(player)
                && here.distance(player) <= r.wakes_within
                && self.clear_between(here, player);
            let roused =
                near || matches!(
                    self.actor(id).mind.state,
                    State::Investigating | State::Hunting
                ) || !self.wyrm_unprovoked(id);
            if !roused {
                // One from a save made before it slept lies down now.
                self.actors[id.0 as usize].mind.state = State::Dormant;
                return Some(cost::WAIT);
            }
            // Somebody who only walked in is company.
            let called = near
                && untouched
                && self.region.is_some()
                && self.actor(id).mind.state != State::Hunting
                && self.wyrm_unprovoked(id)
                && !self.hunted();
            self.wyrm_wakes(id, near, events);
            if called {
                self.wyrm_invites(events);
            }
            return Some(cost::STEP);
        }
        if self.wyrm_sits(id, events) {
            return Some(cost::WAIT);
        }
        if here.level != player.level {
            return Some(cost::WAIT);
        }
        // The wings first: a flame lit in the hall, near enough.
        if now >= wyrm.wing_at && self.in_the_hall(player) && !self.hall_lights().is_empty() {
            self.wingbeat(id, events);
            return Some(cost::STEP);
        }
        let in_reach = here.distance(player) as i32 <= r.breath_reach
            && !here.is_adjacent(player)
            && self.creature_sees_player(id);
        if now >= wyrm.breath_at && in_reach {
            if self.wyrm_breath_stilled() {
                if let Some(d) = self.depths.as_mut() {
                    d.wyrm.breath_at = now + r.breath_every;
                }
                if self.is_visible(here) {
                    events.push(Event::Message(words().wyrm.breath_held.clone()));
                }
                return None;
            }
            self.grave_breath(id, player, events);
            return Some(cost::STEP);
        }
        None
    }

    /// It wakes, with the looter in front of it or somewhere out of its
    /// sight.
    fn wyrm_wakes(&mut self, id: ActorId, near: bool, events: &mut Vec<Event>) {
        let now = self.turn();
        let time = self.time;
        let player = self.player().pos;
        let actor = &mut self.actors[id.0 as usize];
        actor.mind.state = State::Hunting;
        actor.mind.seen_at = time;
        if near {
            actor.mind.last_known = Some(player);
        }
        actor.revealed = true;
        if let Some(d) = self.depths.as_mut() {
            d.wyrm.woke = true;
            // It does not breathe as it wakes: there is a moment to run.
            d.wyrm.breath_at = now + 2;
        }
        events.push(Event::Spotted(id));
        let w = &words().wyrm;
        if near || self.is_visible(self.actor(id).pos) {
            events.push(Event::Message(w.wakes.clone()));
        } else if self.in_the_hall(player) {
            self.stop_travel(events);
            events.push(Event::Message(w.wakes_far.clone()));
        }
        self.add_dread(rules().wyrm.breath_dread, events);
        self.wingbeat(id, events);
    }

    /// Every flame in the hall its wings would reach, carried or set
    /// down.
    fn hall_lights(&self) -> Vec<crate::entity::ItemId> {
        let Some(at) = self.the_wyrm().map(|id| self.actor(id).pos) else {
            return Vec::new();
        };
        let player = self.player().pos;
        self.lights_near(at, rules().wyrm.wing_reach)
            .into_iter()
            .filter(|item| {
                let at = self.item_pos(*item).unwrap_or(player);
                self.in_the_hall(at)
            })
            .collect()
    }

    /// The beat of its wings: every flame near it goes out.
    fn wingbeat(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let now = self.turn();
        let every = rules().wyrm.wing_every;
        if let Some(d) = self.depths.as_mut() {
            d.wyrm.wing_at = now + every;
            d.wyrm.wingbeats += 1;
        }
        let lights = self.hall_lights();
        let here = self.actor(id).pos;
        let player = self.player().pos;
        if self.in_the_hall(player)
            && player.level == here.level
            && player.distance(here) <= rules().wyrm.wing_reach
        {
            events.push(Event::Message(words().wyrm.wingbeat.clone()));
        }
        if lights.is_empty() {
            return;
        }
        for item in lights {
            self.items[item.0 as usize].lit = false;
        }
        self.make_noise(here, 0, Sound::FlameOut, id, false, events);
        events.push(Event::Message(words().wyrm.flames_out.clone()));
        self.refresh_sight();
    }

    /// Whether a tile lies in the cone of a breath from `from` toward
    /// `toward`: within reach, a quarter turn wide, and in the open.
    pub(crate) fn in_breath(&self, from: GridPos, toward: GridPos, p: GridPos) -> bool {
        if p.level != from.level || p == from {
            return false;
        }
        let reach = rules().wyrm.breath_reach;
        if p.distance(from) as i32 > reach {
            return false;
        }
        let (ax, ay) = (toward.x - from.x, toward.y - from.y);
        let (bx, by) = (p.x - from.x, p.y - from.y);
        let dot = ax * bx + ay * by;
        // Within 45 degrees of the aim: cos^2 >= 1/2.
        if dot <= 0 || 2 * dot * dot < (ax * ax + ay * ay) * (bx * bx + by * by) {
            return false;
        }
        self.clear_between(from, p)
    }

    /// Grave breath: the looter throws themselves flat (Dodge at Severe)
    /// or takes a serious wound and dread; the living beside them are
    /// caught too.
    fn grave_breath(&mut self, id: ActorId, aim: GridPos, events: &mut Vec<Event>) {
        let r = &rules().wyrm;
        let now = self.turn();
        if let Some(d) = self.depths.as_mut() {
            d.wyrm.breath_at = now + r.breath_every;
            d.wyrm.breaths += 1;
        }
        let from = self.actor(id).pos;
        events.push(Event::Message(words().wyrm.breath.clone()));
        // The others first, so that a looter who falls is still told.
        let caught: Vec<ActorId> = self
            .actors()
            .filter(|(other, a)| {
                *other != id
                    && *other != ActorId::PLAYER
                    && a.alive
                    && a.kind.stats().is_some_and(|s| s.family == Family::Living)
                    && self.in_breath(from, aim, a.pos)
            })
            .map(|(other, _)| other)
            .collect();
        let her = self
            .the_princess()
            .filter(|_| !self.carrying_princess())
            .is_some_and(|h| self.in_breath(from, aim, self.actor(h).pos));
        self.breath_on_princess(her, events);
        for other in caught {
            if self.is_visible(self.actor(other).pos) {
                let who = self.actor_name(other);
                events.push(Event::Message(
                    words().wyrm.breath_others.replace("{who}", who),
                ));
            }
            self.hurt_creature(other, r.breath_hits, events);
        }
        if !self.in_breath(from, aim, self.player().pos) {
            return;
        }
        let character = self.player().character.clone();
        let mut modifiers = Vec::new();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new("wounds", -hurt));
        }
        modifiers.extend(self.burden_modifier());
        modifiers.extend(self.breath_warning());
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Dodge,
            Difficulty::Severe,
            modifiers,
        );
        let clear = result.success;
        events.push(Event::Check(result));
        if clear {
            events.push(Event::Message(words().wyrm.breath_dodged.clone()));
            return;
        }
        events.push(Event::Message(words().wyrm.breath_hits.clone()));
        let carried = self.carrying_princess();
        self.breath_on_princess(carried, events);
        self.last_harm = "the grave breath".to_string();
        let location = Location::from_d6(self.play_rng.range(1, 6) as u32);
        self.add_dread(r.breath_dread, events);
        self.add_wound(location, Severity::Serious, events);
    }

    /// While the princess is chained, the Wyrm's wounds close a Hit at a
    /// time.
    fn wyrm_renews(&mut self, id: ActorId, now: u64, events: &mut Vec<Event>) {
        let every = rules().wyrm.renew_every;
        let closes = self.princess_bound() && !self.wound_stays_open(id);
        let Some(d) = self.depths.as_mut() else {
            return;
        };
        if now < d.wyrm.renew_at {
            return;
        }
        d.wyrm.renew_at = now + every;
        if !closes || self.actors[id.0 as usize].hits_taken == 0 {
            return;
        }
        d.wyrm.renewed += 1;
        self.actors[id.0 as usize].hits_taken -= 1;
        if self.is_visible(self.actor(id).pos) {
            events.push(Event::Message(words().wyrm.renews.clone()));
        }
    }

    /// Walking into the princess: she does not wake, or on her own feet
    /// she makes way as anybody does who came along.
    pub(crate) fn meet_princess(&mut self, other: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        if self.actor(other).kind != ActorKind::Princess {
            return None;
        }
        if !self.princess_awake() {
            events.push(Event::Message(words().princess.bound.clone()));
            return Some(cost::FREE);
        }
        if self.is_passable(self.actor(other).pos) {
            return Some(self.swap_places(other, events));
        }
        self.meet_at_the_end(other, events);
        Some(cost::FREE)
    }

    /// A free tile of the hall about `away` tiles from the Wyrm, in clear
    /// sight of it if there is one: for the tests and their scripts.
    pub(crate) fn before_the_wyrm(&self, away: i32) -> Option<GridPos> {
        let wyrm = self.actor(self.the_wyrm()?).pos;
        let (x, y, w, h) = self.depths.as_ref()?.hall;
        (y..y + h)
            .flat_map(|py| (x..x + w).map(move |px| GridPos::new(wyrm.level, px, py)))
            .filter(|p| self.in_the_hall(*p) && self.is_passable(*p) && self.actor_at(*p).is_none())
            .min_by_key(|p| {
                let off = (p.distance(wyrm) as i32 - away).abs();
                (!self.clear_between(wyrm, *p), off)
            })
    }

    /// For the test scripts: "hall N" stands the looter in the hall N
    /// tiles from the Wyrm and in its sight; "door" just inside the way
    /// in; "her" beside the princess; "breathe" makes its breath ready; "hurt N"
    /// wounds it N Hits.
    pub fn qa_the_wyrm(&mut self, what: &str) -> Option<Vec<Event>> {
        let d = self.depths.clone()?;
        let id = self
            .actors()
            .find(|(_, a)| a.kind == ActorKind::LichDragon && a.pos.level == d.level as usize)?
            .0;
        let mut events = Vec::new();
        let mut words = what.split_whitespace();
        match (
            words.next()?,
            words.next().and_then(|n| n.parse::<i32>().ok()),
        ) {
            ("hall", Some(away)) => {
                self.player_mut().pos = self.before_the_wyrm(away)?;
                self.refresh_sight();
                self.depths_settle(&mut events);
            }
            ("door", None) => {
                let (inside, _) = self.hall_mouth();
                self.player_mut().pos = *inside.get(inside.len() / 2)?;
                self.refresh_sight();
                self.depths_settle(&mut events);
            }
            ("her", None) => {
                let her = self.actor(d.wyrm.princess?).pos;
                let at = crate::field::free_beside(self, her)?;
                self.player_mut().pos = at;
                self.refresh_sight();
            }
            ("breathe", None) => {
                let now = self.turn();
                if let Some(d) = self.depths.as_mut() {
                    d.wyrm.breath_at = now;
                }
            }
            ("hurt", Some(n)) => {
                self.actors[id.0 as usize].hits_taken += n.max(0) as u32;
            }
            _ => return None,
        }
        Some(events)
    }

    /// How the Wyrm stands, for the test scripts.
    pub fn wyrm_line(&self) -> String {
        let Some(d) = self.depths.as_ref() else {
            return "no deep".to_string();
        };
        let w = &d.wyrm;
        let wyrm = self
            .actors()
            .find(|(_, a)| a.kind == ActorKind::LichDragon && a.pos.level == d.level as usize);
        let hits = wyrm.map_or(0, |(_, a)| {
            let total = a.kind.stats().map_or(0, |s| s.hits) + a.extra_hits;
            total.saturating_sub(a.hits_taken)
        });
        format!(
            "woke {} alive {} hits {} breaths {} wingbeats {} renewed {} bound {} lights {}",
            w.woke,
            wyrm.is_some_and(|(_, a)| a.alive),
            hits,
            w.breaths,
            w.wingbeats,
            w.renewed,
            self.princess_bound(),
            self.hall_lights().len()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::depths::tests::deep_field;
    use crate::entity::{EquipSlot, ItemKind, ItemLocation};

    /// A lit torch in hand, the old one put out of the way. True when
    /// it is lit and held.
    fn light(w: &mut World) -> bool {
        let at = w.player().pos;
        let torch = w
            .spawn_item(ItemKind::Torch, ItemLocation::Ground(at))
            .expect("room for a torch");
        for slot in [EquipSlot::OffHand, EquipSlot::MainHand] {
            if let Some(old) = w.player().equipment[slot.index()] {
                if w.item(old).kind == ItemKind::Torch {
                    w.destroy_item(old);
                }
            }
        }
        if let (Some(_), Some(left)) = (
            w.player().equipment[EquipSlot::MainHand.index()],
            w.player().equipment[EquipSlot::OffHand.index()],
        ) {
            w.destroy_item(left);
        }
        for slot in [EquipSlot::OffHand, EquipSlot::MainHand] {
            if w.player().equipment[slot.index()].is_none() {
                assert!(w.equip(torch, slot));
                break;
            }
        }
        w.items[torch.0 as usize].lit = true;
        w.refresh_sight();
        w.carried_light().is_some()
    }

    fn wyrm_of(w: &World) -> ActorId {
        w.actors()
            .find(|(_, a)| a.kind == ActorKind::LichDragon)
            .map(|(id, _)| id)
            .expect("the Wyrm is in its hall")
    }

    /// The looter set down in the hall, `away` tiles from the Wyrm and in
    /// its sight.
    fn in_hall(w: &mut World, away: i32) -> GridPos {
        let at = w.before_the_wyrm(away).unwrap();
        w.player_mut().pos = at;
        w.refresh_sight();
        at
    }

    #[test]
    fn the_princess_lies_chained_in_the_hall() {
        let w = deep_field(7);
        let d = w.depths.as_ref().unwrap();
        let princess = d.wyrm.princess.expect("she is in the hall");
        assert!(w.princess_bound());
        assert!(w.in_the_hall(w.actor(princess).pos));
        assert_eq!(w.actor(princess).kind.stats(), None);
        // In the middle of the Coil beside the Wyrm, not next to it, and
        // nobody comes to her but past its eyes.
        let wyrm = w.actor(wyrm_of(&w)).pos;
        let her = w.actor(princess).pos;
        assert!((4..=9).contains(&her.distance(wyrm)), "{her:?} {wyrm:?}");
        let near = rules().wyrm.wakes_within;
        for d in Dir8::ALL {
            let (dx, dy) = d.delta();
            let p = her.offset(dx, dy);
            if w.is_passable(p) {
                assert!(p.distance(wyrm) <= near && w.clear_between(wyrm, p));
            }
        }
    }

    /// The first tile inside the door of the hall.
    fn at_the_door(w: &mut World) -> GridPos {
        let (inside, _) = w.hall_mouth();
        let at = inside[inside.len() / 2];
        w.player_mut().pos = at;
        w.refresh_sight();
        at
    }

    #[test]
    fn the_way_in_winds_round_it() {
        for seed in [7, 11, 23] {
            let mut w = deep_field(seed);
            assert!(w.hall_winds());
            let door = at_the_door(&mut w);
            let wyrm = w.actor(wyrm_of(&w)).pos;
            let steps = w.steps_to(door, None, |p| p == wyrm).expect("a way in");
            assert!(steps > 100, "{steps}");
            assert!(steps > 4 * door.distance(wyrm), "{steps}");
            assert_eq!(w.actor(wyrm_of(&w)).mind.state, State::Dormant);
        }
    }

    #[test]
    fn it_is_heard_before_it_is_seen_and_each_line_once() {
        let mut w = deep_field(7);
        let door = at_the_door(&mut w);
        let wyrm = w.actor(wyrm_of(&w)).pos;
        let mut heard = Vec::new();
        // In along the shortest way, a step at a time.
        let mut at = door;
        for _ in 0..400 {
            let left = w.steps_to(at, None, |p| p == wyrm).unwrap();
            if left < 3 {
                break;
            }
            let mut events = Vec::new();
            w.player_mut().pos = at;
            w.wyrm_heard(&mut events);
            w.wyrm_heard(&mut events);
            for e in events {
                if let Event::Message(m) = e {
                    heard.push((left, m));
                }
            }
            at = Dir8::ALL
                .into_iter()
                .map(|d| at.offset(d.delta().0, d.delta().1))
                .filter(|p| w.is_passable(*p))
                .min_by_key(|p| w.steps_to(*p, None, |q| q == wyrm).unwrap_or(u32::MAX))
                .unwrap();
        }
        let lines: Vec<_> = heard.iter().map(|(_, m)| m.clone()).collect();
        assert_eq!(lines, words().wyrm.heard);
        let steps: Vec<_> = heard.iter().map(|(n, _)| *n).collect();
        assert_eq!(steps, rules().wyrm.heard_at);
        // Back at the door, nothing more; and awake it is not heard so.
        let mut events = Vec::new();
        w.player_mut().pos = door;
        w.wyrm_heard(&mut events);
        assert!(events.is_empty());
        let mut w = deep_field(7);
        in_hall(&mut w, 12);
        w.depths.as_mut().unwrap().wyrm.woke = true;
        w.wyrm_heard(&mut events);
        assert!(events.is_empty());
    }

    #[test]
    fn harm_done_in_its_hall_wakes_it_and_it_comes_to_look() {
        let mut w = deep_field(7);
        let id = wyrm_of(&w);
        at_the_door(&mut w);
        assert!(light(&mut w));
        let mut events = Vec::new();
        assert_eq!(w.wyrm_turn(id, &mut events), Some(cost::WAIT));
        // The pillar farthest from its bed is broken.
        let bed = w.actor(id).pos;
        let pillar = w
            .structures()
            .filter(|(_, s)| s.kind == crate::entity::StructureKind::MarkedPillar)
            .max_by_key(|(_, s)| s.pos.distance(bed))
            .map(|(id, _)| id)
            .unwrap();
        w.pillar_broken(pillar, &mut events);
        let at = w.structure(pillar).pos;
        let mut events = Vec::new();
        w.wyrm_turn(id, &mut events);
        assert!(w.depths.as_ref().unwrap().wyrm.woke);
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if *m == words().wyrm.wakes_far)));
        // No company, and its wings are too far off to put a torch out.
        assert!(!events.iter().any(|e| matches!(e, Event::Dialogue(_))));
        assert!(w.carried_light().is_some());
        // Round the turns to where the sound was, however long that is.
        let mut nearest = u32::MAX;
        for _ in 0..200 {
            let mut events = Vec::new();
            w.time += crate::schedule::TURN;
            w.creature_turn(id, &mut events);
            nearest = nearest.min(w.actor(id).pos.distance(at));
            if nearest <= 1 {
                break;
            }
            assert_eq!(w.actor(id).mind.state, State::Hunting);
        }
        assert!(nearest <= 1, "{nearest}");
    }

    #[test]
    fn something_loud_wakes_it_and_a_footstep_does_not() {
        let mut w = deep_field(7);
        let id = wyrm_of(&w);
        at_the_door(&mut w);
        let near = w.actor(id).pos.offset(3, 0);
        let mut events = Vec::new();
        w.make_noise(near, 2, Sound::Step, ActorId::PLAYER, true, &mut events);
        assert_eq!(w.wyrm_turn(id, &mut events), Some(cost::WAIT));
        assert!(!w.depths.as_ref().unwrap().wyrm.woke);
        w.make_noise(
            near,
            crate::task::din::PICKAXE,
            Sound::RubbleFall,
            ActorId::PLAYER,
            true,
            &mut events,
        );
        w.wyrm_turn(id, &mut events);
        assert!(w.depths.as_ref().unwrap().wyrm.woke);
    }

    #[test]
    fn the_wyrm_sleeps_until_the_looter_comes_near() {
        let mut w = deep_field(7);
        let id = wyrm_of(&w);
        let mut events = Vec::new();
        // Outside the hall, nothing.
        w.qa_depths("hall").unwrap();
        assert_eq!(w.wyrm_turn(id, &mut events), Some(cost::WAIT));
        assert!(!w.depths.as_ref().unwrap().wyrm.woke);
        // Inside the door, with the turns of the hall between: nothing.
        at_the_door(&mut w);
        assert_eq!(w.wyrm_turn(id, &mut events), Some(cost::WAIT));
        assert_eq!(w.actor(id).mind.state, State::Dormant);
        in_hall(&mut w, 12);
        assert_eq!(w.wyrm_turn(id, &mut events), Some(cost::STEP));
        assert!(w.depths.as_ref().unwrap().wyrm.woke);
        assert_eq!(w.actor(id).mind.state, State::Hunting);
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if *m == words().wyrm.wakes)));
    }

    #[test]
    fn its_wings_put_out_every_flame_in_the_hall() {
        let mut w = deep_field(7);
        let id = wyrm_of(&w);
        in_hall(&mut w, 12);
        assert!(light(&mut w));
        assert!(!w.hall_lights().is_empty());
        let mut events = Vec::new();
        w.wyrm_turn(id, &mut events);
        assert!(w.hall_lights().is_empty(), "{}", w.wyrm_line());
        assert!(w.carried_light().is_none());
        assert_eq!(w.depths.as_ref().unwrap().wyrm.wingbeats, 1);
        // Lit again, it beats them again when its time comes round.
        assert!(light(&mut w));
        let mut events = Vec::new();
        w.depths.as_mut().unwrap().wyrm.breath_at = u64::MAX;
        w.wyrm_turn(id, &mut events);
        assert!(w.carried_light().is_some(), "not yet");
        let now = w.turn();
        w.depths.as_mut().unwrap().wyrm.wing_at = now;
        w.wyrm_turn(id, &mut events);
        assert!(w.carried_light().is_none());
    }

    #[test]
    fn the_breath_wounds_whoever_does_not_get_clear() {
        let mut hit = 0;
        let mut clear = 0;
        for seed in 0..40 {
            let mut w = deep_field(7);
            w.play_rng = crate::rng::Rng::new(seed);
            let id = wyrm_of(&w);
            in_hall(&mut w, 4);
            w.depths.as_mut().unwrap().wyrm.woke = true;
            w.depths.as_mut().unwrap().wyrm.wing_at = u64::MAX;
            w.actors[id.0 as usize].mind.state = State::Hunting;
            let before = w.player().health.wounds.len();
            let dread = w.player().dread;
            let mut events = Vec::new();
            assert_eq!(
                w.wyrm_turn(id, &mut events),
                Some(cost::STEP),
                "seed {seed}"
            );
            assert_eq!(w.depths.as_ref().unwrap().wyrm.breaths, 1);
            if w.player().health.wounds.len() > before {
                hit += 1;
                assert_eq!(w.player().health.wounds[before].severity, Severity::Serious);
                assert!(w.player().dread > dread);
            } else {
                clear += 1;
            }
            // Not again until its time is out.
            let mut events = Vec::new();
            assert_ne!(
                w.wyrm_turn(id, &mut events),
                Some(cost::STEP),
                "it breathed twice in a row"
            );
        }
        // Severe is hard: most are caught, but not all.
        assert!(hit > clear && clear > 0, "hit {hit} clear {clear}");
    }

    #[test]
    fn its_spoken_name_holds_the_breath() {
        let mut w = deep_field(7);
        let id = wyrm_of(&w);
        in_hall(&mut w, 4);
        w.depths.as_mut().unwrap().wyrm.woke = true;
        w.depths.as_mut().unwrap().wyrm.wing_at = u64::MAX;
        w.actors[id.0 as usize].mind.state = State::Hunting;
        w.story.breath_stilled_until = w.turn() + 20;
        let mut events = Vec::new();
        assert_ne!(w.wyrm_turn(id, &mut events), Some(cost::STEP));
        assert_eq!(w.depths.as_ref().unwrap().wyrm.breaths, 0);
        assert!(w.player().health.wounds.is_empty());
    }

    #[test]
    fn the_cone_is_a_quarter_turn_wide_and_stops_at_walls() {
        let w = deep_field(7);
        let from = w.actor(wyrm_of(&w)).pos;
        let her = w
            .actor(w.depths.as_ref().unwrap().wyrm.princess.unwrap())
            .pos;
        // Along the hall toward her, and the way across it.
        let (ax, ay) = (her.x - from.x, her.y - from.y);
        let dir = if ax.abs() > ay.abs() {
            (ax.signum(), 0)
        } else {
            (0, ay.signum())
        };
        let across = (-dir.1, dir.0);
        let at = |along: i32, side: i32| {
            from.offset(
                along * dir.0 + side * across.0,
                along * dir.1 + side * across.1,
            )
        };
        let aim = at(6, 0);
        assert!(w.in_breath(from, aim, at(3, 0)));
        assert!(w.in_breath(from, aim, at(4, 2)));
        assert!(!w.in_breath(from, aim, at(1, 4)), "too wide");
        assert!(!w.in_breath(from, aim, at(-3, 0)), "behind");
        assert!(!w.in_breath(from, aim, at(8, 0)), "too far");
    }

    #[test]
    fn its_wounds_close_while_she_is_bound() {
        let mut w = deep_field(7);
        let id = wyrm_of(&w);
        w.actors[id.0 as usize].hits_taken = 5;
        let mut events = Vec::new();
        let now = w.turn();
        w.wyrm_renews(id, now, &mut events);
        assert_eq!(w.actor(id).hits_taken, 4);
        // Not again for ten turns.
        w.wyrm_renews(id, now + 5, &mut events);
        assert_eq!(w.actor(id).hits_taken, 4);
        w.wyrm_renews(id, now + 10, &mut events);
        assert_eq!(w.actor(id).hits_taken, 3);
        // Freed, she feeds it no longer.
        w.depths.as_mut().unwrap().wyrm.bound = false;
        w.wyrm_renews(id, now + 20, &mut events);
        assert_eq!(w.actor(id).hits_taken, 3);
    }
}
