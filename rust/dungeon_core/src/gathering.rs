//! Who comes to the end (part three of 13e, second half).
//!
//! Once the Wyrm has woken, the others come down the long way behind the
//! looter: every hand of the lich still standing in the region with half
//! its retinue, and, if her strength is 5 or more, the sorceress herself
//! with blood-bound at her back, to bind the Wyrm with her blood and take
//! its place. The looter stops her by speaking against her (Empathy at
//! Severe, once) or by killing her; with her letters whole, they can
//! break her rite outright or take the binding for themselves. A looter
//! who says the blood rite in the hall calls her down to the bargain. At
//! trust 6 two of the keepers come into the deep with the looter and hold
//! the hall's mouth against what comes after.
//!
//! None of that is the last of her. Once the Wyrm is dealt with, however
//! that was, she comes for its place ([`crate::gate`]); what is said or
//! done to her before then only sends her off.
//!
//! Numbers are in `data/depths.ron` under `end`, words in
//! `data/text/depths.ron`.

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::check::{self, Difficulty, Modifier};
use crate::combat::{self, CreatureStats};
use crate::depths::{rules, words};
use crate::geom::GridPos;
use crate::hand::HandKind;
use crate::noise::{loud, Sound};
use crate::rules::Skill;
use crate::threads::Thread;
use crate::ways::WyrmEnd;
use crate::world::{Event, World};
use crate::wound::{self, Hurt};

/// The numbers of the end, in `data/depths.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EndRules {
    /// Turns after the Wyrm wakes that the others come.
    pub gather_after: u64,
    /// The least strength at which she comes herself.
    pub her_strength: u8,
    /// The least trust at which the keepers come.
    pub keepers_trust: u8,
    pub keepers: usize,
    /// Her blood-bound.
    pub escort: usize,
    /// How near the Wyrm she must stand, and how long she bleeds.
    pub bargain_reach: u32,
    pub bargain_turns: u64,
    /// How near her the looter must be to speak or work against her.
    pub speak_reach: u32,
    pub sorceress: CreatureStats,
    pub keeper: CreatureStats,
}

/// One of the two who come with words of their own.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Who {
    pub name: String,
    pub examine: String,
}

/// The words of the end, in `data/text/depths.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EndText {
    pub sorceress: Who,
    pub keeper: Who,
    pub keepers_come: String,
    pub hands_come: String,
    /// "{hand}" is the hand's title.
    pub hand_comes: String,
    pub she_comes: String,
    pub she_called: String,
    pub bargain_begins: String,
    pub bargain_done: String,
    pub spoken_down: String,
    pub not_heard: String,
    pub rite_broken: String,
    pub rite_taken: String,
    pub she_falls: String,
    pub keeper_falls: String,
}

impl EndText {
    pub(crate) fn fill(&mut self) {
        use crate::wyrm::sentence;
        for s in [
            &mut self.sorceress.examine,
            &mut self.keeper.examine,
            &mut self.keepers_come,
            &mut self.hands_come,
            &mut self.hand_comes,
            &mut self.she_comes,
            &mut self.she_called,
            &mut self.bargain_begins,
            &mut self.bargain_done,
            &mut self.spoken_down,
            &mut self.not_heard,
            &mut self.rite_broken,
            &mut self.rite_taken,
            &mut self.she_falls,
            &mut self.keeper_falls,
        ] {
            *s = sentence(s);
        }
    }
}

/// What she can be met with, standing near her in the hall.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BargainAct {
    /// Talk her out of it: Empathy at Severe, once.
    SpeakAgainst,
    /// With her letters whole: undo her rite before it closes.
    BreakRite,
    /// With her letters whole: take the binding for the looter.
    TakeRite,
}

impl BargainAct {
    pub fn label(self) -> &'static str {
        match self {
            Self::SpeakAgainst => "Speak against her bargain",
            Self::BreakRite => "Break her rite",
            Self::TakeRite => "Take the binding for yourself",
        }
    }
}

/// How it stands with those who came to the end, kept with the deep.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gathering {
    /// The turn the others come, once the Wyrm is awake.
    pub gather_at: Option<u64>,
    pub gathered: bool,
    /// The hands of the lich that came, with the field each came from.
    pub hands: Vec<(ActorId, u16, HandKind)>,
    pub sorceress: Option<ActorId>,
    pub escort: Vec<ActorId>,
    /// The looter called her with the blood rite.
    pub called: bool,
    /// The turn her binding closes, once she has begun it.
    pub bargain_at: Option<u64>,
    /// She was spoken to once; she was turned back; she fell.
    pub spoken: bool,
    pub turned: bool,
    pub fell: bool,
    pub keepers: Vec<ActorId>,
    /// Where the keepers hold.
    pub posts: Vec<GridPos>,
    pub keepers_came: bool,
}

/// The stat block of a kind that has none among the creatures: hers and
/// the keepers'.
pub(crate) fn stats_of(kind: ActorKind) -> Option<CreatureStats> {
    let r = &rules().end;
    match kind {
        ActorKind::BloodSorceress => Some(r.sorceress),
        ActorKind::Sealkeeper => Some(r.keeper),
        ActorKind::KingsRider => Some(crate::gate::rider_stats()),
        _ => None,
    }
}

impl World {
    fn gathering(&self) -> Option<&Gathering> {
        self.depths.as_ref().map(|d| &d.end)
    }

    fn gathering_mut(&mut self) -> Option<&mut Gathering> {
        self.depths.as_mut().map(|d| &mut d.end)
    }

    /// The sorceress, while she lives and has come to this field.
    pub fn the_sorceress(&self) -> Option<ActorId> {
        self.her_body().filter(|id| self.actor(*id).alive)
    }

    /// She who came here, alive or dead.
    pub(crate) fn her_body(&self) -> Option<ActorId> {
        self.claimant()
            .or_else(|| self.gathering().and_then(|g| g.sorceress))
    }

    /// Those at the other end of her thread.
    pub(crate) fn her_escort(&self) -> Vec<ActorId> {
        self.claimants_escort()
            .or_else(|| self.gathering().map(|g| g.escort.clone()))
            .unwrap_or_default()
    }

    /// The two in the mouth of the hall, while they live.
    pub(crate) fn keepers_at_the_door(&self) -> Vec<ActorId> {
        let keepers = self.gathering().map(|g| g.keepers.clone());
        keepers
            .unwrap_or_default()
            .into_iter()
            .filter(|k| self.actor(*k).alive)
            .collect()
    }

    /// The Wyrm is bound by blood, hers or the looter's.
    pub fn wyrm_bound_by_blood(&self) -> bool {
        matches!(self.story.wyrm_end, Some(WyrmEnd::Bound | WyrmEnd::Held))
    }

    /// The tiles of the hall that open onto the deep outside it, and the
    /// tiles just outside them.
    pub(crate) fn hall_mouth(&self) -> (Vec<GridPos>, Vec<GridPos>) {
        let Some(d) = self.depths.as_ref() else {
            return (Vec::new(), Vec::new());
        };
        let level = d.level as usize;
        let hall = d.hall_zone();
        let (x0, y0, w, h) = d.hall;
        let walk = |p: GridPos| {
            self.levels[level]
                .cell(p.x, p.y)
                .is_some_and(|_| self.levels[level].tile(p.x, p.y).is_walkable())
        };
        let mut inside = Vec::new();
        let mut outside = Vec::new();
        for y in y0 - 1..=y0 + h {
            for x in x0 - 1..=x0 + w {
                let p = GridPos::new(level, x, y);
                if !walk(p) || self.zone_at(p) != hall {
                    continue;
                }
                for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                    let q = p.offset(dx, dy);
                    if walk(q) && self.zone_at(q) != hall {
                        if !inside.contains(&p) {
                            inside.push(p);
                        }
                        if !outside.contains(&q) {
                            outside.push(q);
                        }
                    }
                }
            }
        }
        (inside, outside)
    }

    /// Somewhere free beyond the hall's mouth, for one who comes.
    pub(crate) fn beyond_the_mouth(&self, reach: i32) -> Option<GridPos> {
        let (_, outside) = self.hall_mouth();
        let at = *outside.get(outside.len() / 2)?;
        self.free_near(at, reach)
    }

    /// After every action: the keepers come in with the looter, the
    /// others come after the Wyrm wakes, her binding closes, she falls.
    pub(crate) fn gathering_settle(&mut self, events: &mut Vec<Event>) {
        let Some(d) = self.depths.as_ref() else {
            return;
        };
        let r = &rules().end;
        let now = self.turn();
        let (woke, end) = (d.wyrm.woke, d.end.clone());

        if !end.keepers_came
            && self.story.trust >= r.keepers_trust
            && self.in_the_hall(self.player().pos)
        {
            self.keepers_come(events);
        }
        if woke && end.gather_at.is_none() {
            if let Some(g) = self.gathering_mut() {
                g.gather_at = Some(now + r.gather_after);
            }
        }
        let due = self.gathering().and_then(|g| g.gather_at);
        if !end.gathered && due.is_some_and(|t| now >= t) && self.story.wyrm_end.is_none() {
            self.they_gather(events);
        }

        // Her binding, if she lives to finish it.
        let her = self.the_sorceress();
        let end = self.gathering().cloned().unwrap_or_default();
        if let (Some(_), Some(at)) = (her, end.bargain_at) {
            if now >= at && !end.turned && self.story.wyrm_end.is_none() {
                self.bind_the_wyrm(WyrmEnd::Bound, events);
            }
        }
        // Her fall, and the red thread with her.
        if let Some(id) = end.sorceress {
            if !self.actor(id).alive && !end.fell {
                if let Some(g) = self.gathering_mut() {
                    g.fell = true;
                    g.bargain_at = None;
                }
                events.push(Event::Message(words().end.she_falls.clone()));
                for e in end.escort {
                    if self.actor(e).alive {
                        self.actors[e.0 as usize].alive = false;
                        events.push(Event::ActorDied(e));
                    }
                }
            }
        }
    }

    /// Two keepers come into the hall behind the looter and take its
    /// mouth.
    fn keepers_come(&mut self, events: &mut Vec<Event>) {
        let (inside, _) = self.hall_mouth();
        let want = rules().end.keepers;
        let mut posts: Vec<GridPos> = Vec::new();
        let mut keepers = Vec::new();
        let middle = inside.len() / 2;
        let mut order: Vec<usize> = (0..inside.len()).collect();
        order.sort_by_key(|i| (*i as i32 - middle as i32).abs());
        for i in order {
            if keepers.len() >= want {
                break;
            }
            let p = inside[i];
            if self.actor_at(p).is_some() {
                continue;
            }
            if let Some(id) = self.spawn_actor(ActorKind::Sealkeeper, p) {
                self.actors[id.0 as usize].revealed = true;
                self.actors[id.0 as usize].mind.state = State::Guarding;
                keepers.push(id);
                posts.push(p);
            }
        }
        if let Some(g) = self.gathering_mut() {
            g.keepers_came = true;
            g.keepers = keepers;
            g.posts = posts;
        }
        events.push(Event::Message(words().end.keepers_come.clone()));
    }

    /// The hands that still stand, and she if she is strong enough, come
    /// down after the looter.
    fn they_gather(&mut self, events: &mut Vec<Event>) {
        if let Some(g) = self.gathering_mut() {
            g.gathered = true;
        }
        let here = self.here_slot();
        let coming = self.hands_for_the_end();
        if !coming.is_empty() {
            events.push(Event::Message(words().end.hands_come.clone()));
        }
        for (slot, kind) in coming {
            // The hand of this field is a hand of this world: it comes
            // itself, if it stands.
            let local = (slot == here)
                .then(|| {
                    self.hands
                        .iter()
                        .find(|h| h.kind == kind && h.stands() && self.actor(h.actor).alive)
                        .map(|h| h.actor)
                })
                .flatten();
            if slot == here && local.is_none() {
                continue;
            }
            let Some(at) = self.beyond_the_mouth(6) else {
                continue;
            };
            let hand = match local {
                Some(id) => {
                    self.actors[id.0 as usize].pos = at;
                    Some(id)
                }
                None => self.spawn_actor(ActorKind::HandOfTheLich, at),
            };
            let Some(hand) = hand else {
                continue;
            };
            self.actors[hand.0 as usize].parked = false;
            self.start_hunting(hand, false, events);
            // Half its dead, every other one of them.
            for (what, mailed) in kind.retinue().iter().step_by(2) {
                let Some(id) = self
                    .beyond_the_mouth(8)
                    .and_then(|p| self.spawn_actor(*what, p))
                else {
                    break;
                };
                if *mailed {
                    self.actors[id.0 as usize].extra_hits = crate::lord::MAIL_HITS;
                }
                self.start_hunting(id, false, events);
            }
            let line = words().end.hand_comes.replace("{hand}", kind.title());
            events.push(Event::Message(crate::wyrm::sentence(&line)));
            if let Some(g) = self.gathering_mut() {
                g.hands.push((hand, slot, kind));
            }
        }
        if self.story.strength >= rules().end.her_strength {
            self.she_comes(false, events);
        }
    }

    /// A place for the next of her blood-bound when she comes to `at`, one
    /// behind the other from `last` and no nearer to the looter than she
    /// is: in a narrow way they would shut her in otherwise, and she comes
    /// to ask first.
    pub(crate) fn at_her_back(&self, at: GridPos, last: GridPos) -> Option<GridPos> {
        let here = self.player().pos;
        let off = |p: GridPos| (p.x - here.x).pow(2) + (p.y - here.y).pow(2);
        let back = |p: GridPos| off(p) >= off(at);
        self.free_near_where(last, 2, back)
            .or_else(|| self.free_near_where(at, 3, back))
            .or_else(|| self.free_near(at, 3))
    }

    /// She comes into the deep with her blood-bound, for the Wyrm.
    fn she_comes(&mut self, called: bool, events: &mut Vec<Event>) {
        if self.gathering().is_none_or(|g| g.sorceress.is_some()) {
            return;
        }
        let Some(at) = self.beyond_the_mouth(4) else {
            return;
        };
        let Some(her) = self.spawn_actor(ActorKind::BloodSorceress, at) else {
            return;
        };
        self.actors[her.0 as usize].revealed = true;
        self.actors[her.0 as usize].mind.state = State::Idle;
        let mut escort = Vec::new();
        let mut last = at;
        for _ in 0..rules().end.escort {
            if let Some(id) = self
                .at_her_back(at, last)
                .and_then(|p| self.spawn_actor(ActorKind::BloodBound, p))
            {
                self.actors[id.0 as usize].mind.state = State::Idle;
                last = self.actor(id).pos;
                escort.push(id);
            }
        }
        if let Some(g) = self.gathering_mut() {
            g.sorceress = Some(her);
            g.escort = escort;
            g.called = called;
        }
        let w = &words().end;
        events.push(Event::Message(if called {
            w.she_called.clone()
        } else {
            w.she_comes.clone()
        }));
    }

    /// The blood rite said in the Wyrm's hall: she comes to the bargain.
    pub(crate) fn call_her(&mut self, events: &mut Vec<Event>) {
        self.she_comes(true, events);
        self.story.blood_rite = true;
    }

    /// Whether the blood rite said here calls her to the bargain.
    pub(crate) fn may_call_her(&self) -> bool {
        self.in_the_hall(self.player().pos)
            && self.story.wyrm_end.is_none()
            && self.gathering().is_some_and(|g| g.sorceress.is_none())
    }

    /// The Wyrm is bound with blood: it goes still where it lies, and
    /// drinks from no one.
    fn bind_the_wyrm(&mut self, how: WyrmEnd, events: &mut Vec<Event>) {
        self.story.wyrm_end = Some(how);
        self.wyrm_goes_still(events);
        if let Some(g) = self.gathering_mut() {
            g.bargain_at = None;
        }
        let w = &words().end;
        events.push(Event::Message(match how {
            WyrmEnd::Held => w.rite_taken.clone(),
            _ => w.bargain_done.clone(),
        }));
    }

    pub(crate) fn wyrm_goes_still(&mut self, events: &mut Vec<Event>) {
        if let Some(wyrm) = self.the_wyrm() {
            let a = &mut self.actors[wyrm.0 as usize];
            a.mind.state = State::Dormant;
            a.mind.last_known = None;
            a.grabbing = false;
            events.push(Event::Lost(wyrm));
        }
    }

    /// The turns of those who came: hers, her blood-bound's, the
    /// keepers'; and the dead going for a keeper in their way. `None`
    /// leaves the turn to the ordinary hunt.
    pub(crate) fn gathering_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let kind = self.actor(id).kind;
        if kind == ActorKind::KingsRider {
            return Some(self.rider_turn(id, events));
        }
        if self.gathering().is_none() && self.her_body().is_none() {
            return None;
        }
        let g = self.gathering().cloned().unwrap_or_default();
        if kind == ActorKind::BloodSorceress {
            return Some(if self.her_last_stand() {
                self.her_turn(id, events)
            } else {
                self.sorceress_turn(id, &g, events)
            });
        }
        if kind == ActorKind::Sealkeeper {
            if self.keepers_turned() {
                return None;
            }
            return Some(self.keeper_turn(id, &g, events));
        }
        if self.actor(id).mind.state != State::Hunting && self.her_escort().contains(&id) {
            let Some(her) = self.the_sorceress() else {
                return Some(cost::WAIT);
            };
            let at = self.actor(her).pos;
            if self.actor(id).pos.distance(at) > 2 {
                return Some(self.step_toward(id, at, events).unwrap_or(cost::WAIT));
            }
            return Some(cost::WAIT);
        }
        // What hunts the looter strikes at a keeper, or one of the king's
        // men, in its way.
        if self.actor(id).mind.state != State::Hunting || kind == ActorKind::LichDragon {
            return None;
        }
        let here = self.actor(id).pos;
        let keeper = g
            .keepers
            .iter()
            .chain(self.kings_riders())
            .copied()
            .find(|k| self.actor(*k).alive && self.actor(*k).pos.is_adjacent(here))?;
        if here.is_adjacent(self.player().pos) && self.play_rng.below_incl(1) == 0 {
            return None;
        }
        self.strike_one_who_came(id, keeper, events);
        Some(cost::STEP)
    }

    fn sorceress_turn(&mut self, id: ActorId, g: &Gathering, events: &mut Vec<Event>) -> u32 {
        let here = self.actor(id).pos;
        let player = self.player().pos;
        if g.turned || self.story.wyrm_end.is_some() {
            return cost::WAIT;
        }
        // Struck, she strikes back at whoever stands in her reach.
        if self.actor(id).hits_taken > 0 && here.is_adjacent(player) && g.bargain_at.is_none() {
            self.creature_attack(id, false, events);
            return cost::STEP;
        }
        let Some(wyrm) = self.the_wyrm().filter(|w| self.actor(*w).alive) else {
            return cost::WAIT;
        };
        let at = self.actor(wyrm).pos;
        let r = &rules().end;
        // Near it and in its sight: a wall between them will not do.
        if here.distance(at) > r.bargain_reach || !self.clear_between(here, at) {
            return self.step_toward(id, at, events).unwrap_or(cost::WAIT);
        }
        if g.bargain_at.is_none() {
            let close = self.turn() + r.bargain_turns;
            if let Some(g) = self.gathering_mut() {
                g.bargain_at = Some(close);
            }
            events.push(Event::Message(words().end.bargain_begins.clone()));
        }
        cost::WAIT
    }

    fn keeper_turn(&mut self, id: ActorId, g: &Gathering, events: &mut Vec<Event>) -> u32 {
        let here = self.actor(id).pos;
        let foe = self
            .actors()
            .filter(|(f, a)| {
                *f != ActorId::PLAYER
                    && a.alive
                    && a.mind.state == State::Hunting
                    && a.pos.level == here.level
                    && a.pos.is_adjacent(here)
                    && !matches!(
                        a.kind,
                        ActorKind::Sealkeeper | ActorKind::Princess | ActorKind::KingsRider
                    )
                    && (a.kind != ActorKind::BloodSorceress || self.she_is_fighting())
                    && self.hand_of(*f).is_none()
            })
            .map(|(f, _)| f)
            .min_by_key(|f| f.0);
        if let Some(foe) = foe {
            self.strike_one_who_came(id, foe, events);
            return cost::STEP;
        }
        let post = g
            .keepers
            .iter()
            .position(|k| *k == id)
            .and_then(|i| g.posts.get(i).copied());
        match post {
            Some(p) if p != here => self.step_toward(id, p, events).unwrap_or(cost::WAIT),
            _ => cost::WAIT,
        }
    }

    /// One blow between those who came and what they meet: a keeper at
    /// the dead, the dead at a keeper.
    pub(crate) fn strike_one_who_came(
        &mut self,
        id: ActorId,
        foe: ActorId,
        events: &mut Vec<Event>,
    ) {
        let (Some(me), Some(them)) = (self.combat_stats(id), self.combat_stats(foe)) else {
            return;
        };
        let (who, whom) = (self.actor(id).kind.name(), self.actor(foe).kind.name());
        let at = self.actor(id).pos;
        let seen = self.is_visible(at);
        self.make_noise(at, loud::FIGHT, Sound::Swing, id, false, events);
        let roll = combat::roll_attack(
            &mut self.play_rng,
            format!("The {who} strikes at the {whom}"),
            vec![Modifier::new("Attack", me.attack)],
            them.defence,
        );
        let (hit, degrees) = (roll.hit, roll.degrees as i32);
        let slot = seen.then(|| self.record_attack(id, foe, crate::Blow::Strike, &roll, events));
        if !hit {
            return;
        }
        let armour = if me.traits.ignores_armour {
            0
        } else {
            them.armour
        };
        let mut dealt = me.damage + 2 * degrees - armour;
        if them.bone {
            dealt /= 2;
        }
        let hits = match wound::classify(dealt, them.threshold) {
            Hurt::None => 0,
            Hurt::Graze(_) | Hurt::Light => 1,
            Hurt::Serious => 2,
            Hurt::Mortal => them.hits + self.actor(foe).extra_hits,
        };
        let fallen = match self.actor(foe).kind {
            ActorKind::Sealkeeper => Some(words().end.keeper_falls.as_str()),
            ActorKind::KingsRider => Some(crate::gate::line("rider_falls")),
            _ => None,
        };
        if fallen.is_none() {
            self.hurt_creature(foe, hits, events);
        } else if hits > 0 {
            let keeper = &mut self.actors[foe.0 as usize];
            keeper.hits_taken += hits;
            if keeper.hits_taken >= them.hits {
                keeper.alive = false;
                events.push(Event::ActorDied(foe));
                events.push(Event::Message(fallen.unwrap_or_default().to_string()));
            }
        }
        if let Some(slot) = slot {
            slot.creature(self, events);
        }
    }

    /// What can be done to her from where the looter stands.
    pub(crate) fn bargain_acts(&self, her: ActorId) -> Vec<BargainAct> {
        if self.her_last_stand() {
            return self.last_words(her);
        }
        let Some(g) = self.gathering() else {
            return Vec::new();
        };
        if self.the_sorceress() != Some(her)
            || g.turned
            || self.story.wyrm_end.is_some()
            || self.actor(her).pos.distance(self.player().pos) > rules().end.speak_reach
            || !self.clear_between(self.actor(her).pos, self.player().pos)
        {
            return Vec::new();
        }
        let mut acts = Vec::new();
        if !g.spoken {
            acts.push(BargainAct::SpeakAgainst);
        }
        if self.letters_whole() {
            acts.push(BargainAct::BreakRite);
            if g.bargain_at.is_some() {
                acts.push(BargainAct::TakeRite);
            }
        }
        acts
    }

    /// The looter meets her bargain.
    pub(crate) fn withstand(&mut self, act: BargainAct, events: &mut Vec<Event>) -> u32 {
        let Some(her) = self.the_sorceress() else {
            return cost::WAIT;
        };
        if !self.bargain_acts(her).contains(&act) {
            return cost::WAIT;
        }
        if self.her_last_stand() {
            return self.last_word(act, events);
        }
        let w = &words().end;
        match act {
            BargainAct::SpeakAgainst => {
                if let Some(g) = self.gathering_mut() {
                    g.spoken = true;
                }
                let character = self.player().character.clone();
                let result = check::check(
                    &mut self.play_rng,
                    &character,
                    Skill::Empathy,
                    Difficulty::Severe,
                    Vec::new(),
                );
                let ok = result.success;
                events.push(Event::Check(result));
                if ok {
                    self.she_turns(her, w.spoken_down.clone(), events);
                } else {
                    events.push(Event::Message(w.not_heard.clone()));
                }
                cost::STEP
            }
            BargainAct::BreakRite => {
                self.she_turns(her, w.rite_broken.clone(), events);
                cost::STEP
            }
            BargainAct::TakeRite => {
                if let Some(g) = self.gathering_mut() {
                    g.turned = true;
                }
                self.bind_the_wyrm(WyrmEnd::Held, events);
                cost::STEP
            }
        }
    }

    /// She gives up the bargain and goes back up the way she came, and
    /// her blood-bound with her.
    fn she_turns(&mut self, her: ActorId, line: String, events: &mut Vec<Event>) {
        if let Some(g) = self.gathering_mut() {
            g.turned = true;
            g.bargain_at = None;
        }
        events.push(Event::Message(line));
        self.she_goes(her, events);
    }

    /// She is gone from here, and her blood-bound with her.
    pub(crate) fn she_goes(&mut self, her: ActorId, events: &mut Vec<Event>) {
        let escort = self.her_escort();
        for id in std::iter::once(her).chain(escort) {
            if self.actor(id).alive {
                let a = &mut self.actors[id.0 as usize];
                a.parked = true;
                a.pos = GridPos::new(0, 1, 1);
                events.push(Event::Lost(id));
            }
        }
    }

    /// For the test scripts: "strength N", "trust N"; "letters" makes her
    /// letters whole; "region" gives a lone field the region round it;
    /// "gather" brings the others now; "keepers" brings the keepers to
    /// the hall's mouth; "mouth" stands the looter just inside it; "come"
    /// brings her now, whatever her strength; "her" stands the looter
    /// beside her; "begin" has her begin her binding where she is;
    /// "bargain" closes it now.
    pub fn qa_gathering(&mut self, what: &str) -> Option<Vec<Event>> {
        let mut events = Vec::new();
        let (verb, n) = match what.split_once(' ') {
            Some((v, n)) => (v, n.parse::<u8>().ok()),
            None => (what, None),
        };
        match (verb, n) {
            ("strength", Some(n)) => self.story.strength = n.min(6),
            ("trust", Some(n)) => self.story.trust = n.min(6),
            ("letters", None) => {
                let whole = crate::threads::rules().whole;
                if !self.lore.paid.contains(&(Thread::Letters, whole)) {
                    self.lore.paid.push((Thread::Letters, whole));
                }
            }
            ("region", None) => {
                if self.region.is_none() {
                    self.region = Some(crate::region::Region::new(7));
                }
            }
            ("gather", None) => {
                self.depths.as_ref()?;
                self.they_gather(&mut events);
            }
            ("keepers", None) => {
                self.depths.as_ref()?;
                self.keepers_come(&mut events);
            }
            ("mouth", None) => {
                let (inside, _) = self.hall_mouth();
                let at = *inside.get(inside.len() / 2)?;
                let level = at.level;
                // A step into the hall from its mouth, clear of the keepers.
                let to = (2..6)
                    .flat_map(|r| (-r..=r).flat_map(move |dx| (-r..=r).map(move |dy| (dx, dy))))
                    .map(|(dx, dy)| GridPos::new(level, at.x + dx, at.y + dy))
                    .find(|p| {
                        self.in_the_hall(*p)
                            && self.levels[level].tile(p.x, p.y).is_walkable()
                            && self.actor_at(*p).is_none()
                            && !inside.contains(p)
                    })?;
                self.player_mut().pos = to;
            }
            ("come", None) => {
                self.depths.as_ref()?;
                self.she_comes(false, &mut events);
                self.the_sorceress()?;
            }
            ("begin", None) => {
                self.the_sorceress()?;
                let at = self.turn() + rules().end.bargain_turns;
                self.gathering_mut()?.bargain_at = Some(at);
                events.push(Event::Message(words().end.bargain_begins.clone()));
            }
            ("her", None) => {
                let at = self.actor(self.the_sorceress()?).pos;
                let to = crate::field::free_beside(self, at)?;
                self.player_mut().pos = to;
            }
            ("bargain", None) => {
                self.the_sorceress()?;
                let now = self.turn();
                self.gathering_mut()?.bargain_at = Some(now);
                self.gathering_settle(&mut events);
            }
            _ => return None,
        }
        self.refresh_sight();
        Some(events)
    }

    /// Who came to the end, for the test scripts.
    pub fn gathering_line(&self) -> String {
        let Some(g) = self.gathering() else {
            return "no deep".to_string();
        };
        let alive = |ids: &[ActorId]| ids.iter().filter(|i| self.actor(**i).alive).count();
        let hands: Vec<ActorId> = g.hands.iter().map(|(a, _, _)| *a).collect();
        let her = match g.sorceress {
            None => "none",
            Some(_) if g.fell => "fallen",
            Some(_) if self.story.wyrm_end == Some(WyrmEnd::Held) => "outdone",
            Some(_) if g.turned && !self.wyrm_bound_by_blood() => "turned",
            Some(_) if g.bargain_at.is_some() => "binding",
            Some(_) => "come",
        };
        format!(
            "gathered {} hands {} of {} keepers {} of {} her {} escort {} end {}",
            g.gathered,
            alive(&hands),
            hands.len(),
            alive(&g.keepers),
            g.keepers.len(),
            her,
            alive(&g.escort),
            self.story.wyrm_end.map_or("none", |e| e.key()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::depths::tests::deep_field;
    use crate::world::{Interaction, InteractionTarget};

    fn said(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The next two d6 of play are these.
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

    /// The looter in the hall, the Wyrm awake.
    fn in_the_hall(seed: u64) -> World {
        let mut w = deep_field(seed);
        w.qa_the_wyrm("hall 12").expect("the hall");
        if let Some(d) = w.depths.as_mut() {
            d.wyrm.woke = true;
        }
        w
    }

    #[test]
    fn the_data_loads() {
        let r = &rules().end;
        assert_eq!(r.her_strength, 5);
        assert_eq!(r.keepers_trust, 6);
        assert_eq!(ActorKind::BloodSorceress.stats().unwrap().hits, 10);
        assert_eq!(ActorKind::Sealkeeper.name(), "sealkeeper");
        assert!(!words().end.she_comes.contains('['));
    }

    #[test]
    fn the_hall_has_a_mouth() {
        let w = deep_field(7);
        let (inside, outside) = w.hall_mouth();
        assert!(inside.len() >= 2, "{inside:?}");
        assert!(!outside.is_empty());
    }

    #[test]
    fn every_hand_still_standing_comes_with_half_its_dead() {
        let mut w = in_the_hall(7);
        w.qa_gathering("region").unwrap();
        let coming = w.hands_for_the_end();
        assert_eq!(coming.len(), 3, "{coming:?}");
        let before = w.actors().filter(|(_, a)| a.alive).count();
        let mut events = Vec::new();
        let gather_at = w.turn();
        if let Some(g) = w.gathering_mut() {
            g.gather_at = Some(gather_at);
        }
        w.gathering_settle(&mut events);
        let log = said(&events);
        assert!(log.contains("marshal"), "{log}");
        let g = w.gathering().unwrap();
        assert!(g.gathered);
        assert_eq!(g.hands.len(), 3);
        // Marshal 3 of 6, hierophant 2 of 3, seneschal 2 of 4: three
        // hands and seven of their dead.
        let after = w.actors().filter(|(_, a)| a.alive).count();
        let retinues: usize = coming
            .iter()
            .map(|(_, k)| k.retinue().len().div_ceil(2))
            .sum();
        assert_eq!(after - before, 3 + retinues);
        for (id, _, _) in &g.hands {
            assert_eq!(w.actor(*id).mind.state, State::Hunting);
        }
        // Weak, she does not come.
        assert!(g.sorceress.is_none());
    }

    #[test]
    fn strong_she_comes_and_binds_it_unless_stopped() {
        let mut w = in_the_hall(7);
        w.qa_gathering("strength 5").unwrap();
        let log = said(&w.qa_gathering("gather").unwrap());
        assert!(log.contains("Stand aside"), "{log}");
        let her = w.the_sorceress().expect("she comes");
        assert_eq!(w.gathering().unwrap().escort.len(), 2);
        // She walks the whole of the Coil to the Wyrm and begins.
        let mut log = String::new();
        for _ in 0..240 {
            log += &said(&w.perform(Action::Wait));
            if w.gathering().unwrap().bargain_at.is_some() {
                break;
            }
            w.player_mut().health = Default::default();
        }
        assert!(w.gathering().unwrap().bargain_at.is_some(), "{log}");
        assert!(w.gathering_line().contains("her binding"));
        let wyrm = w.the_wyrm().unwrap();
        assert!(w.actor(her).pos.distance(w.actor(wyrm).pos) <= rules().end.bargain_reach);
        let log = said(&w.qa_gathering("bargain").unwrap());
        assert!(log.contains("goes still"), "{log}");
        assert_eq!(w.story.wyrm_end, Some(WyrmEnd::Bound));
        assert!(w.wyrm_bound_by_blood());
        assert_eq!(w.actor(wyrm).mind.state, State::Dormant);
        // Bound, it hunts no more.
        let before = w.actor(wyrm).pos;
        for _ in 0..5 {
            w.perform(Action::Wait);
        }
        assert_eq!(w.actor(wyrm).pos, before);
    }

    #[test]
    fn a_wall_of_the_hall_keeps_her_from_it() {
        let mut w = in_the_hall(7);
        w.qa_gathering("strength 5").unwrap();
        w.qa_gathering("gather").unwrap();
        let her = w.the_sorceress().unwrap();
        let wyrm = w.the_wyrm().unwrap();
        // Two turns of the passage with a wall between them, nearer than
        // she needs to be.
        let level = w.actor(wyrm).pos.level;
        let (x, y, ww, h) = w.depths.as_ref().unwrap().hall;
        let floor: Vec<_> = (y..y + h)
            .flat_map(|py| (x..x + ww).map(move |px| crate::geom::GridPos::new(level, px, py)))
            .filter(|p| w.in_the_hall(*p) && w.is_passable(*p))
            .collect();
        let near = rules().end.bargain_reach;
        let (a, b) = floor
            .iter()
            .flat_map(|a| floor.iter().map(move |b| (*a, *b)))
            .find(|(a, b)| {
                a.distance(*b) <= near && !w.clear_between(*a, *b) && !w.clear_between(*b, *a)
            })
            .expect("the turns lie close");
        w.actors[wyrm.0 as usize].pos = a;
        w.actors[her.0 as usize].pos = b;
        let g = w.gathering().unwrap().clone();
        let mut events = Vec::new();
        w.sorceress_turn(her, &g, &mut events);
        assert!(w.gathering().unwrap().bargain_at.is_none());
        // Nor can she be spoken to through it.
        w.player_mut().pos = a;
        w.actors[her.0 as usize].pos = b;
        assert!(w.bargain_acts(her).is_empty());
    }

    #[test]
    fn she_is_spoken_against_once() {
        let mut w = in_the_hall(7);
        w.qa_gathering("strength 6").unwrap();
        w.qa_gathering("gather").unwrap();
        let her = w.the_sorceress().unwrap();
        w.qa_gathering("her").unwrap();
        let target = InteractionTarget::Actor(her);
        let speak = Interaction::Bargain(BargainAct::SpeakAgainst);
        assert!(w
            .interactions_at(w.actor(her).pos)
            .contains(&(target, speak)));
        // No letters, nothing more to try.
        assert!(!w
            .interactions_at(w.actor(her).pos)
            .contains(&(target, Interaction::Bargain(BargainAct::BreakRite))));
        // A sure success.
        dice(&mut w, (6, 6));
        let log = said(&w.perform(Action::Interact(target, speak)));
        assert!(log.contains("Empathy"), "{log}");
        assert!(w.gathering().unwrap().turned, "{log}");
        assert!(w.the_sorceress().is_some_and(|h| w.actor(h).parked));
        assert!(w.gathering_line().contains("her turned"));
        assert!(w.story.wyrm_end.is_none());
    }

    #[test]
    fn a_failed_word_is_not_said_twice() {
        let mut w = in_the_hall(7);
        w.qa_gathering("strength 6").unwrap();
        w.qa_gathering("gather").unwrap();
        let her = w.the_sorceress().unwrap();
        w.qa_gathering("her").unwrap();
        dice(&mut w, (1, 1));
        let target = InteractionTarget::Actor(her);
        let speak = Interaction::Bargain(BargainAct::SpeakAgainst);
        let log = said(&w.perform(Action::Interact(target, speak)));
        assert!(!w.gathering().unwrap().turned, "{log}");
        assert!(!w
            .interactions_at(w.actor(her).pos)
            .iter()
            .any(|(_, i)| matches!(i, Interaction::Bargain(_))));
    }

    #[test]
    fn with_her_letters_whole_the_binding_is_broken_or_taken() {
        let mut w = in_the_hall(7);
        w.qa_gathering("strength 6").unwrap();
        w.qa_gathering("letters").unwrap();
        w.qa_gathering("gather").unwrap();
        let her = w.the_sorceress().unwrap();
        if let Some(g) = w.gathering_mut() {
            g.bargain_at = Some(u64::MAX);
        }
        w.qa_gathering("her").unwrap();
        let target = InteractionTarget::Actor(her);
        let acts = w.interactions_at(w.actor(her).pos);
        assert!(acts.contains(&(target, Interaction::Bargain(BargainAct::BreakRite))));
        let take = Interaction::Bargain(BargainAct::TakeRite);
        assert!(acts.contains(&(target, take)));
        let log = said(&w.perform(Action::Interact(target, take)));
        assert!(log.contains("yours"), "{log}");
        assert_eq!(w.story.wyrm_end, Some(WyrmEnd::Held));
        assert_eq!(WyrmEnd::Held.key(), "held");
    }

    #[test]
    fn killed_she_takes_her_blood_bound_with_her() {
        let mut w = in_the_hall(7);
        w.qa_gathering("strength 6").unwrap();
        w.qa_gathering("gather").unwrap();
        let her = w.the_sorceress().unwrap();
        w.hurt_creature(her, 99, &mut Vec::new());
        let log = said(&w.perform(Action::Wait));
        assert!(log.contains("red thread"), "{log}");
        let g = w.gathering().unwrap();
        assert!(g.fell);
        assert!(g.escort.iter().all(|e| !w.actor(*e).alive));
        assert!(w.gathering_line().contains("her fallen"));
    }

    #[test]
    fn the_blood_rite_said_in_the_hall_calls_her_down() {
        let mut w = in_the_hall(7);
        assert!(w.may_call_her());
        let mut events = Vec::new();
        w.call_her(&mut events);
        assert!(said(&events).contains("You called"), "{}", said(&events));
        assert!(w.gathering().unwrap().called);
        assert!(w.story.blood_rite);
        assert!(!w.may_call_her());
    }

    #[test]
    fn at_trust_six_two_keepers_hold_the_mouth_and_strike_what_comes() {
        let mut w = deep_field(7);
        w.qa_gathering("trust 6").unwrap();
        let log = said(&w.qa_the_wyrm("hall 12").unwrap());
        assert!(log.contains("keepers"), "{log}");
        let g = w.gathering().unwrap().clone();
        assert_eq!(g.keepers.len(), 2);
        let (inside, _) = w.hall_mouth();
        for k in &g.keepers {
            assert!(inside.contains(&w.actor(*k).pos));
            assert_eq!(w.actor(*k).kind, ActorKind::Sealkeeper);
        }
        // A bone-walker that comes to the mouth meets them.
        let keeper = g.keepers[0];
        let at = w.free_near(w.actor(keeper).pos, 1).unwrap();
        let walker = w.spawn_actor(ActorKind::BoneWalker, at).unwrap();
        w.actors[walker.0 as usize].mind.state = State::Hunting;
        let mut events = Vec::new();
        for _ in 0..30 {
            w.keeper_turn(keeper, &g, &mut events);
            if !w.actor(walker).alive {
                break;
            }
        }
        assert!(!w.actor(walker).alive, "{}", said(&events));
    }
}
