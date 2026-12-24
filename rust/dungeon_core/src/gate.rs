//! Who opened the gate: [sorceress] did, and the looter can find it out.
//!
//! Three things say so. The gate sergeant's last letter is on a dead
//! rider on the moor, the small gate's third key is let fall by one of
//! the Wyrm's great dead, and the sergeant himself sits in a chamber
//! underground. The king's chamberlain comes to camp in the second act
//! to look for the traitor. With all three the looter can face her in
//! her tent, give her to him, take her silver, or say nothing.
//!
//! Once the Wyrm is dealt with, however that was, she comes for its
//! place and makes the looter an offer. Whoever will not stand beside
//! her has to fight her, and what was settled before shapes the fight.
//! Two of [faction_wardens] at the mouth of the last hall will not let
//! [princess_short] by while the Wyrm lives.
//!
//! What was found and settled travels with the camp; the bodies and the
//! last fight stay with the field. The Wyrm's hall and who comes to it
//! are in [`crate::gathering`].
//!
//! Numbers are `gate` in `data/leads.ron`, words in
//! `data/text/gate.ron`, talk in `data/text/leads.ron`.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::combat::{CreatureStats, Family};
use crate::dialogue::{Dialogue, Next, Portrait, Reply, Topic};
use crate::entity::{ItemKind, ItemLocation, StructureId, StructureKind};
use crate::field::SURFACE;
use crate::gathering::BargainAct;
use crate::geom::{Dir8, GridPos};
use crate::leads::{rules, Lead};
use crate::loot::Find;
use crate::talk::{Does, If, Who};
use crate::ways::WyrmEnd;
use crate::world::{Event, World};
use crate::Trader;

/// `gate` in `data/leads.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateRules {
    /// How far from the looter the dead rider lies.
    pub rider: (u32, u32),
    /// Silver, counted whole: for a paper from the castle, and for
    /// keeping quiet.
    pub paper: u32,
    pub hush: u32,
    /// Turns after the Wyrm is dealt with that she comes, and turns she
    /// waits for an answer.
    pub comes: u64,
    pub waits: u64,
    /// Hits she has for each errand, and for a looter who took her
    /// silver or said nothing; and her blood-bound then.
    pub errand_hits: u32,
    pub alone_hits: u32,
    pub alone_escort: usize,
    /// The thread she throws: how far, how often, and how hard it is to
    /// slip.
    pub cast_reach: u32,
    pub cast_every: u64,
    pub cast: crate::Difficulty,
    /// Turns she falters, and what that takes off her Defence.
    pub falters: u64,
    pub open_guard: i32,
    /// Attack she loses to a word that reached her.
    pub shaken: i32,
    /// The bound sword turned on its owner: how often, stamina taken and
    /// Hits given back to her.
    pub hunger_every: u64,
    pub hunger: i32,
    pub hunger_heals: u32,
    /// The chamberlain's men who go below.
    pub riders: usize,
    pub rider_stats: CreatureStats,
}

/// What is settled between the looter and her.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum Gate {
    #[default]
    Open,
    /// Told to her face, and to nobody else.
    Faced,
    /// Named to the chamberlain.
    Given,
    /// Paid for.
    Silver,
}

/// The three things that say who.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Clue {
    Letter,
    Key,
    Body,
}

/// How it ended with her.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Crown {
    /// She has the Wyrm's place, and the looter stood by.
    Taken,
    Beaten,
}

/// The two who can be found dead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Fallen {
    Rider,
    Sergeant,
}

impl Fallen {
    pub fn name(self) -> &'static str {
        &text().fallen[&self].name
    }

    pub fn examine(self) -> &'static str {
        &text().fallen[&self].examine
    }
}

/// What travels with the camp.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateCamp {
    stage: Gate,
    known: Vec<Clue>,
    /// The letter went over her lamp.
    sold: bool,
    /// The visit the chamberlain rode in on.
    came: Option<u32>,
    /// The looter fought the two at the door.
    fought_keepers: bool,
    /// She was told no, and comes again wherever the looter goes.
    refused: bool,
    crown: Option<Crown>,
}

/// How it stands with the two at the mouth of the hall.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
enum Door {
    #[default]
    Held,
    /// They have asked for her to be set down.
    Asked,
    Passed,
    Fought,
}

/// What stays with the field.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateField {
    rider: Option<StructureId>,
    sergeant: Option<StructureId>,
    seen: Vec<Fallen>,
    /// The turn she comes, and the turn she takes silence for an answer.
    due: Option<u64>,
    her: Option<ActorId>,
    bound: Vec<ActorId>,
    answer_by: Option<u64>,
    fighting: bool,
    faltered: bool,
    falters_until: u64,
    /// She has been spoken to; it reached her; her rite was said
    /// backwards.
    spoken: bool,
    shaken: bool,
    unbound: bool,
    cast_at: u64,
    hunger_at: u64,
    riders: Vec<ActorId>,
    door: Door,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateState {
    pub(crate) camp: GateCamp,
    pub(crate) field: GateField,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Named {
    name: String,
    pub(crate) examine: String,
}

/// `data/text/gate.ron`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Text {
    title: String,
    giver: String,
    /// The lead, by what is known and by how it was settled.
    clues: BTreeMap<Clue, String>,
    without: String,
    all: String,
    chamberlain: String,
    settled: BTreeMap<Gate, String>,
    /// Who speaks: the name, and the line under it.
    speakers: BTreeMap<Who, (String, String)>,
    /// Each speaker's first page, by how things stand.
    greetings: BTreeMap<Who, BTreeMap<String, String>>,
    fallen: BTreeMap<Fallen, Named>,
    pub(crate) rider: Named,
    /// Pages the journal gains from the three things.
    pub(crate) pages: BTreeMap<Clue, (String, String)>,
    /// What the ending says of her.
    ends: BTreeMap<String, String>,
    lines: BTreeMap<String, String>,
}

pub(crate) fn text() -> &'static Text {
    static TEXT: OnceLock<Text> = OnceLock::new();
    TEXT.get_or_init(|| {
        let source = crate::text::fill(include_str!("../../../data/text/gate.ron"));
        ron::from_str(&source).expect("data/text/gate.ron")
    })
}

pub(crate) fn line(key: &str) -> &'static str {
    text()
        .lines
        .get(key)
        .unwrap_or_else(|| panic!("data/text/gate.ron: no line {key}"))
}

fn say(events: &mut Vec<Event>, key: &str) {
    events.push(Event::Message(line(key).into()));
}

fn page_id(c: Clue) -> String {
    format!("gate_{c:?}").to_lowercase()
}

/// A journal page left by one of the three.
pub(crate) fn entry(id: &str) -> Option<(String, String)> {
    text()
        .pages
        .iter()
        .find(|(c, _)| page_id(**c) == id)
        .map(|(_, page)| page.clone())
}

/// The name and look of the chamberlain's men.
pub(crate) fn rider_words() -> (&'static str, &'static str) {
    (&text().rider.name, &text().rider.examine)
}

pub(crate) fn rider_stats() -> CreatureStats {
    rules().gate.rider_stats
}

impl World {
    // ---- how it stands -------------------------------------------------------

    pub fn gate(&self) -> Gate {
        self.gate.camp.stage
    }

    pub(crate) fn knows_clue(&self, c: Clue) -> bool {
        self.gate.camp.known.contains(&c)
    }

    /// Whether the looter can say who it was.
    pub(crate) fn knows_who(&self) -> bool {
        self.gate.camp.known.len() == 3
    }

    pub(crate) fn her_crown(&self) -> Option<Crown> {
        self.gate.camp.crown
    }

    pub(crate) fn keepers_fought(&self) -> bool {
        self.gate.camp.fought_keepers
    }

    /// The next looter has the journal and all that is in it. What was
    /// settled between her and the last one went into the ground.
    pub(crate) fn gate_passes_on(&mut self) {
        if matches!(self.gate(), Gate::Faced | Gate::Silver) {
            self.gate.camp.stage = Gate::Open;
        }
    }

    /// The red tent stands empty.
    pub(crate) fn patron_gone(&self) -> bool {
        self.gate() == Gate::Given || self.her_crown().is_some() || self.gate.camp.refused
    }

    fn learn_clue(&mut self, c: Clue) {
        if !self.knows_clue(c) {
            self.gate.camp.known.push(c);
            let id = page_id(c);
            if !self.lore.journal.contains(&id) {
                self.lore.journal.push(id);
            }
        }
    }

    pub(crate) fn gate_lead(&self) -> Option<Lead> {
        let c = &self.gate.camp;
        if c.known.is_empty() && c.came.is_none() {
            return None;
        }
        let t = text();
        let mut clues: Vec<String> = [Clue::Letter, Clue::Key, Clue::Body]
            .into_iter()
            .filter(|k| c.known.contains(k))
            .map(|k| t.clues[&k].clone())
            .collect();
        if c.sold && c.stage != Gate::Given {
            clues.push(t.without.clone());
        }
        // It is not over before she is.
        let open = c.crown.is_none();
        if open && c.stage == Gate::Open {
            if self.knows_who() && self.story.has("buyer_unveils") {
                clues.push(t.all.clone());
            } else if c.came.is_some() && !self.knows_who() {
                clues.insert(0, t.chamberlain.clone());
            }
        } else if let Some(s) = t.settled.get(&c.stage) {
            clues.push(s.clone());
        }
        Some(Lead {
            title: t.title.clone(),
            heard: crate::leads::heard_from(&t.giver),
            clues,
            open,
        })
    }

    // ---- the bodies and the key ---------------------------------------------

    /// One of the two lies where the looter has not looked yet.
    fn lay_the_dead(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        if self.gate.field.rider.is_none()
            && !self.knows_clue(Clue::Letter)
            && here.level == SURFACE
            && self.story.errands >= 1
        {
            let (near, far) = rules().gate.rider;
            let r = far as i32;
            let mid = (near + far) / 2;
            let spot = (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| here.offset(dx, dy)))
                .filter(|p| (near..=far).contains(&p.distance(here)))
                .filter(|p| self.open_ground(*p) && !self.is_visible(*p))
                .min_by_key(|p| (p.distance(here).abs_diff(mid), p.y, p.x));
            if let Some(at) = spot {
                self.gate.field.rider =
                    Some(self.spawn_structure(StructureKind::Fallen(Fallen::Rider), at));
                let dir = self.dir_from_player(at);
                let horse = line("rider_horse").replace("{dir}", &dir);
                events.push(Event::Message(horse));
            }
        }
        if self.gate.field.sergeant.is_none()
            && self.knows_clue(Clue::Letter)
            && !self.knows_clue(Clue::Body)
            && self.story.act >= 2
            && here.level != SURFACE
            && self.deep_level() != Some(here.level)
        {
            if let Some(at) = self.sergeants_corner() {
                self.gate.field.sergeant =
                    Some(self.spawn_structure(StructureKind::Fallen(Fallen::Sergeant), at));
            }
        }
        let seen: Vec<Fallen> = [
            (Fallen::Rider, self.gate.field.rider),
            (Fallen::Sergeant, self.gate.field.sergeant),
        ]
        .into_iter()
        .filter(|(who, _)| !self.gate.field.seen.contains(who))
        .filter(|(_, id)| id.is_some_and(|id| self.is_visible(self.structure(id).pos)))
        .map(|(who, _)| who)
        .collect();
        for who in seen {
            self.gate.field.seen.push(who);
            say(
                events,
                match who {
                    Fallen::Rider => "rider_seen",
                    Fallen::Sergeant => "sergeant_seen",
                },
            );
            self.stop_travel(events);
        }
    }

    /// Somewhere on the moor a horse could have thrown him.
    fn open_ground(&self, p: GridPos) -> bool {
        self.levels[p.level]
            .cell(p.x, p.y)
            .is_some_and(|c| c.tile.is_walkable() && !c.has_entities())
            && self.actor_at(p).is_none()
            && !self.traps.iter().any(|t| t.pos == p)
    }

    /// Against a wall of the nearest chamber nobody has been in, on this
    /// level and under this mound.
    fn sergeants_corner(&self) -> Option<GridPos> {
        let here = self.player().pos;
        let zone = self.zone_at(here);
        self.rooms
            .iter()
            .filter(|r| r.level as usize == here.level && !r.entered && !r.lair)
            .filter(|r| !self.actors.iter().any(|a| a.alive && r.holds(a.pos)))
            .filter_map(|r| {
                let (x, y, w, h) = r.rect;
                (y..y + h)
                    .flat_map(|cy| (x..x + w).map(move |cx| GridPos::new(here.level, cx, cy)))
                    .filter(|p| self.zone_at(*p) == zone && self.bare_floor(*p))
                    .max_by_key(|p| {
                        let walls = Dir8::ALL
                            .into_iter()
                            .filter(|d| {
                                let (dx, dy) = d.delta();
                                !self.is_passable(p.offset(dx, dy))
                            })
                            .count();
                        (walls, std::cmp::Reverse((p.y, p.x)))
                    })
            })
            .min_by_key(|p| (p.distance(here), p.y, p.x))
    }

    /// Whether there is anything still to find on one of them.
    pub(crate) fn can_search_fallen(&self, s: StructureId) -> bool {
        match self.structure(s).kind {
            StructureKind::Fallen(Fallen::Rider) => !self.knows_clue(Clue::Letter),
            StructureKind::Fallen(Fallen::Sergeant) => !self.knows_clue(Clue::Body),
            _ => false,
        }
    }

    pub(crate) fn search_fallen(&mut self, s: StructureId, events: &mut Vec<Event>) -> u32 {
        let near = self.structure(s).pos.distance(self.player().pos) <= 1;
        if !near || !self.can_search_fallen(s) {
            events.push(Event::Blocked);
            return cost::FREE;
        }
        if self.structure(s).kind == StructureKind::Fallen(Fallen::Rider) {
            say(events, "letter_found");
            self.hand(Find::plain(ItemKind::GateLetter), events);
            self.learn_clue(Clue::Letter);
        } else {
            say(events, "sergeant_found");
            self.learn_clue(Clue::Body);
        }
        cost::TAKE * 3
    }

    /// One of the Wyrm's dead goes down, and may have the third key on
    /// it: the great ones do, and any of the others once those are gone.
    pub(crate) fn key_falls(&mut self, id: ActorId, events: &mut Vec<Event>) {
        if !self.knows_clue(Clue::Letter)
            || self.knows_clue(Clue::Key)
            || self.region.is_none()
            || self
                .items
                .iter()
                .any(|i| i.kind == ItemKind::CastleKey && i.location != ItemLocation::Gone)
        {
            return;
        }
        let kind = self.actor(id).kind;
        let served = kind == ActorKind::HandOfTheLich
            || self.story.hands_down.len() >= 3
                && kind
                    .stats()
                    .is_some_and(|s| s.family == Family::Risen && s.tier >= 3);
        if served {
            let at = self.actor(id).pos;
            self.put(Find::plain(ItemKind::CastleKey), ItemLocation::Ground(at));
            if self.is_visible(at) {
                say(events, "key_falls");
            }
        }
    }

    // ---- after every action --------------------------------------------------

    pub(crate) fn gate_settle(&mut self, events: &mut Vec<Event>) {
        if self.over.is_some() || !self.tells_story() {
            return;
        }
        if self.carried_kind(ItemKind::CastleKey).is_some() && !self.knows_clue(Clue::Key) {
            self.learn_clue(Clue::Key);
            say(events, "key_taken");
        }
        if self.at_camp() {
            self.chamberlain_rides_in(events);
            self.empty_the_tent();
            if self.keepers_fought() && self.strike_keepers_tent() {
                say(events, "keepers_gone");
            }
            return;
        }
        self.lay_the_dead(events);
        self.last_stand_settle(events);
        self.door_settle(events);
    }

    fn chamberlain_rides_in(&mut self, events: &mut Vec<Event>) {
        if self.gate.camp.came.is_none()
            && self.story.act >= 2
            && self.story.ending.is_none()
            && self.her_crown().is_none()
        {
            self.gate.camp.came = Some(self.camp.visit);
            say(events, "chamberlain");
        }
    }

    /// Nobody sits in the red tent once she has gone from it.
    fn empty_the_tent(&mut self) {
        if !self.patron_gone() {
            return;
        }
        self.story.open = None;
        for s in &mut self.structures {
            if s.kind == StructureKind::CampFolk(Trader::Patron) {
                s.gone = true;
            }
        }
    }

    /// Where the chamberlain stands, until there is nobody left to look
    /// for.
    pub fn chamberlain_position(&self) -> Option<GridPos> {
        if !self.at_camp()
            || self.gate.camp.came.is_none()
            || self.story.ending.is_some()
            || self.her_crown().is_some()
        {
            return None;
        }
        self.post_spot(&[-5, -6, -7, -8, -9, 8, 9, 10])
    }

    /// Two of his men, near enough to be spoken to and not wanting to be.
    pub fn riders_in_camp(&self) -> Vec<GridPos> {
        let Some(at) = self.chamberlain_position() else {
            return Vec::new();
        };
        let taken = [
            self.fighter_position(),
            self.vergevil_position(),
            self.lighter_position(),
            self.odrun_position(),
        ];
        let walkers = self.camp_walkers();
        [(-1, 1), (1, 1), (-1, 0), (0, 1), (-2, 1)]
            .into_iter()
            .map(|(dx, dy)| at.offset(dx, dy))
            .filter(|p| {
                self.open_ground(*p)
                    && !taken.contains(&Some(*p))
                    && !walkers.iter().any(|w| w.pos == *p)
            })
            .take(2)
            .collect()
    }

    // ---- the last offer ------------------------------------------------------

    /// The Wyrm is dealt with, so she comes. She waits for an answer, and
    /// not for ever.
    fn last_stand_settle(&mut self, events: &mut Vec<Event>) {
        if self.her_crown().is_some() || self.story.ending.is_some() {
            return;
        }
        if self.her_body().is_some_and(|h| !self.actor(h).alive) {
            self.she_is_beaten(events);
            return;
        }
        if self.story.wyrm_end.is_none() {
            return;
        }
        let now = self.turn();
        let r = &rules().gate;
        let Some(due) = self.gate.field.due else {
            self.gate.field.due = Some(now + r.comes);
            return;
        };
        if now < due {
            return;
        }
        let Some(her) = self.claimant() else {
            self.she_comes_to_collect(events);
            return;
        };
        let at = self.actor(her).pos;
        let here = self.player().pos;
        let near = at.level == here.level && at.distance(here) <= 2 && self.is_visible(at);
        match self.gate.field.answer_by {
            None if near && self.gate.camp.refused => self.she_fights(events),
            None if near => {
                self.gate.field.answer_by = Some(now + r.waits);
                self.stop_travel(events);
                events.push(Event::Dialogue(Topic::Below(Who::Claimant)));
            }
            Some(by) if !self.gate.field.fighting && now >= by => {
                say(events, "no_answer");
                self.she_fights(events);
            }
            _ => {}
        }
    }

    /// She who has come for the Wyrm's place, in this field.
    pub(crate) fn claimant(&self) -> Option<ActorId> {
        self.gate.field.her
    }

    pub(crate) fn claimants_escort(&self) -> Option<Vec<ActorId>> {
        self.claimant().map(|_| self.gate.field.bound.clone())
    }

    /// She has come for its place, and has not had it yet.
    pub(crate) fn her_last_stand(&self) -> bool {
        self.claimant().is_some() && self.her_crown().is_none()
    }

    /// She comes up behind the looter, unless she stands there already
    /// with the Wyrm bound at her feet.
    fn she_comes_to_collect(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let before = self.the_sorceress();
        let mut bound = self.her_escort();
        bound.retain(|e| self.actor(*e).alive);
        let stands =
            before.filter(|h| !self.actor(*h).parked && self.actor(*h).pos.level == here.level);
        if stands.is_some() {
            self.gate.field.her = stands;
            self.gate.field.bound = bound;
            return;
        }
        let Some(at) = self.her_way_in() else {
            return;
        };
        let Some(her) = before.or_else(|| self.spawn_actor(ActorKind::BloodSorceress, at)) else {
            return;
        };
        let mut want = crate::depths::rules().end.escort;
        if matches!(self.gate(), Gate::Open | Gate::Silver) {
            want += rules().gate.alone_escort;
        }
        self.come_out(her, at);
        let mut last = at;
        for id in &bound {
            if let Some(p) = self.at_her_back(at, last) {
                self.come_out(*id, p);
                last = p;
            }
        }
        while bound.len() < want {
            let place = self.at_her_back(at, last);
            let Some(id) = place.and_then(|p| self.spawn_actor(ActorKind::BloodBound, p)) else {
                break;
            };
            self.actors[id.0 as usize].mind.state = State::Idle;
            last = self.actor(id).pos;
            bound.push(id);
        }
        self.gate.field.her = Some(her);
        self.gate.field.bound = bound;
        say(
            events,
            if self.gate.camp.refused {
                "comes_again"
            } else if self.story.wyrm_end == Some(WyrmEnd::Alive) {
                "comes_stair"
            } else {
                "comes"
            },
        );
    }

    fn come_out(&mut self, id: ActorId, at: GridPos) {
        let a = &mut self.actors[id.0 as usize];
        a.parked = false;
        a.pos = at;
        a.revealed = true;
        a.mind.state = State::Idle;
        a.next_time = a.next_time.max(self.time);
    }

    /// Where she comes from: the hall's mouth if the looter is in the
    /// hall, and otherwise some way off along a road they could walk.
    fn her_way_in(&self) -> Option<GridPos> {
        let here = self.player().pos;
        if self.in_the_hall(here) {
            if let Some(at) = self.beyond_the_mouth(4) {
                return Some(at);
            }
        }
        const FAR: u32 = 9;
        let mut steps = BTreeMap::from([((here.y, here.x), 0u32)]);
        let mut queue = std::collections::VecDeque::from([here]);
        while let Some(p) = queue.pop_front() {
            let n = steps[&(p.y, p.x)];
            if n == FAR {
                continue;
            }
            for d in Dir8::ALL {
                let q = p.offset(d.delta().0, d.delta().1);
                if self.is_passable(q) && !steps.contains_key(&(q.y, q.x)) {
                    steps.insert((q.y, q.x), n + 1);
                    queue.push_back(q);
                }
            }
        }
        steps
            .into_iter()
            .map(|((y, x), n)| (GridPos::new(here.level, x, y), n))
            .filter(|(p, n)| *n >= 2 && self.creature_can_enter(*p))
            .max_by_key(|(p, n)| {
                let hidden = *n >= 4 && !self.is_visible(*p);
                (hidden, *n, std::cmp::Reverse((p.y, p.x)))
            })
            .map(|(p, _)| p)
    }

    /// Her turn once she has come: up to the looter to ask, and then the
    /// fight.
    pub(crate) fn her_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        if self.gate.field.fighting {
            return self.she_strikes(id, events);
        }
        let (at, here) = (self.actor(id).pos, self.player().pos);
        if at.distance(here) <= 2 && self.is_visible(at) {
            return cost::WAIT;
        }
        self.step_toward(id, here, events).unwrap_or(cost::WAIT)
    }

    pub(crate) fn she_is_beaten(&mut self, events: &mut Vec<Event>) {
        if self.her_crown().is_none() {
            self.gate.camp.crown = Some(Crown::Beaten);
            self.thread_parts(events);
            say(
                events,
                match self.gate() {
                    Gate::Faced => "beaten_faced",
                    Gate::Given => "beaten_given",
                    _ => "beaten",
                },
            );
        }
    }

    /// Where she lies, once she is beaten.
    pub fn where_she_fell(&self) -> Option<GridPos> {
        let her = self.her_body().map(|h| self.actor(h));
        her.filter(|a| !a.alive).map(|a| a.pos)
    }

    /// Whether she means to have it out with the looter.
    pub(crate) fn she_is_fighting(&self) -> bool {
        self.gate.field.fighting
    }

    /// She stands on the stair with her wrist open, and what is below
    /// cannot come up while she does.
    pub(crate) fn she_holds_the_stair(&self) -> bool {
        self.story.wyrm_end == Some(WyrmEnd::Alive)
            && self.her_crown().is_none()
            && self.claimant().is_some()
            && !self.gate.field.fighting
    }

    fn she_fights(&mut self, events: &mut Vec<Event>) {
        if self.gate.field.fighting {
            return;
        }
        self.gate.field.fighting = true;
        self.gate.camp.refused = true;
        let now = self.turn();
        self.gate.field.cast_at = now + 2;
        self.gate.field.hunger_at = now + rules().gate.hunger_every;
        let Some(her) = self.the_sorceress() else {
            return;
        };
        let r = &rules().gate;
        let mut extra = self.story.strength as u32 * r.errand_hits;
        if matches!(self.gate(), Gate::Open | Gate::Silver) {
            extra += r.alone_hits;
        }
        self.actors[her.0 as usize].extra_hits = extra;
        for id in std::iter::once(her).chain(self.her_escort()) {
            if self.actor(id).alive {
                self.start_hunting(id, false, events);
            }
        }
        if self.gate() == Gate::Given {
            self.riders_come(events);
        }
    }

    fn riders_come(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        for _ in 0..rules().gate.riders {
            let Some(id) = self
                .free_near(here, 3)
                .and_then(|p| self.spawn_actor(ActorKind::KingsRider, p))
            else {
                break;
            };
            self.actors[id.0 as usize].revealed = true;
            self.actors[id.0 as usize].mind.state = State::Guarding;
            self.gate.field.riders.push(id);
        }
        if !self.gate.field.riders.is_empty() {
            say(events, "riders_come");
        }
    }

    pub(crate) fn kings_riders(&self) -> &[ActorId] {
        &self.gate.field.riders
    }

    /// One of the king's men goes for whatever goes for the looter, her
    /// first of all, and otherwise stands by them.
    pub(crate) fn rider_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let here = self.actor(id).pos;
        let foe = self
            .actors()
            .filter(|(f, a)| {
                *f != ActorId::PLAYER
                    && a.alive
                    && !a.parked
                    && a.mind.state == State::Hunting
                    && a.pos.level == here.level
                    && a.pos.distance(here) <= 8
                    && a.kind.stats().is_some()
                    && a.kind != ActorKind::KingsRider
                    && self.hand_of(*f).is_none()
            })
            .min_by_key(|(f, a)| {
                let last = a.kind != ActorKind::BloodSorceress;
                (a.pos.distance(here), last, f.0)
            })
            .map(|(f, a)| (f, a.pos));
        match foe {
            Some((foe, at)) if at.is_adjacent(here) => {
                self.strike_one_who_came(id, foe, events);
                cost::STEP
            }
            Some((_, at)) => self.step_toward(id, at, events).unwrap_or(cost::WAIT),
            None => {
                let at = self.player().pos;
                if at.level != here.level || at.distance(here) <= 2 {
                    return cost::WAIT;
                }
                self.step_toward(id, at, events).unwrap_or(cost::WAIT)
            }
        }
    }

    /// Walking into one of those who came to the end: a word with her, or
    /// changing places with one who is on the looter's side.
    pub(crate) fn meet_at_the_end(&mut self, id: ActorId, events: &mut Vec<Event>) -> bool {
        match self.at_the_end(id) {
            Some(Some(who)) => events.push(Event::Dialogue(Topic::Below(who))),
            Some(None) => {
                self.swap_places(id, events);
            }
            None => return false,
        }
        true
    }

    /// Who there is to speak with in one of them, if they are not to be
    /// fought.
    pub(crate) fn at_the_end(&self, id: ActorId) -> Option<Option<Who>> {
        match self.actor(id).kind {
            ActorKind::BloodSorceress if self.claimant() == Some(id) => self
                .within_gate(Who::Claimant)
                .then_some(Some(Who::Claimant)),
            ActorKind::Sealkeeper if !self.keepers_turned() => {
                Some(self.within_gate(Who::Doorkeeper).then_some(Who::Doorkeeper))
            }
            ActorKind::KingsRider => Some(None),
            // Not with something after them.
            ActorKind::Princess if self.within_deep(Who::Maelis) && !self.hunted() => {
                Some(Some(Who::Maelis))
            }
            _ => None,
        }
    }

    /// A blow at one of them, whatever came of it.
    pub(crate) fn gate_struck(&mut self, id: ActorId, events: &mut Vec<Event>) {
        self.wyrm_struck(id, events);
        match self.actor(id).kind {
            ActorKind::BloodSorceress | ActorKind::BloodBound
                if self.her_last_stand()
                    && (self.claimant() == Some(id) || self.gate.field.bound.contains(&id)) =>
            {
                self.she_fights(events);
            }
            ActorKind::Sealkeeper if !self.keepers_turned() => self.they_bar_the_way(events),
            _ => {}
        }
    }

    /// What can still be tried on her with the fight begun.
    pub(crate) fn last_words(&self, her: ActorId) -> Vec<BargainAct> {
        let f = &self.gate.field;
        let at = self.actor(her).pos;
        let here = self.player().pos;
        let mut acts = Vec::new();
        if self.claimant() != Some(her)
            || !f.fighting
            || at.distance(here) > crate::depths::rules().end.speak_reach
            || !self.clear_between(at, here)
        {
            return acts;
        }
        if !f.spoken {
            acts.push(BargainAct::SpeakAgainst);
        }
        if self.letters_whole() && !f.unbound {
            acts.push(BargainAct::BreakRite);
        }
        acts
    }

    pub(crate) fn last_word(&mut self, act: BargainAct, events: &mut Vec<Event>) -> u32 {
        if act == BargainAct::BreakRite {
            say(events, "rite_backwards");
            self.thread_parts(events);
            return cost::STEP;
        }
        self.gate.field.spoken = true;
        let character = self.player().character.clone();
        let roll = crate::check::check(
            &mut self.play_rng,
            &character,
            crate::Skill::Empathy,
            crate::Difficulty::Severe,
            Vec::new(),
        );
        let heard = roll.success;
        events.push(Event::Check(roll));
        if heard {
            self.she_is_shaken(events);
        } else {
            say(events, "unmoved");
        }
        cost::STEP
    }

    /// Her turn in the last fight.
    fn she_strikes(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let r = &rules().gate;
        let now = self.turn();
        let (hits, most) = {
            let a = self.actor(id);
            let most = self.combat_stats(id).map_or(1, |s| s.hits) + a.extra_hits;
            (a.hits_taken, most)
        };
        if self.gate() == Gate::Faced && !self.gate.field.faltered && hits * 2 >= most {
            self.she_falters("falters", events);
        }
        if now < self.gate.field.falters_until {
            return cost::WAIT;
        }
        let here = self.actor(id).pos;
        let player = self.player().pos;
        if here.level != player.level {
            return cost::WAIT;
        }
        let bound = self.carried_kind(ItemKind::HungryBlade).is_some();
        let felt = self.is_visible(here) || here.is_adjacent(player);
        if bound && felt && now >= self.gate.field.hunger_at {
            self.gate.field.hunger_at = now + r.hunger_every;
            let p = self.player_mut();
            p.stamina = (p.stamina - r.hunger).max(0);
            let her = &mut self.actors[id.0 as usize];
            her.hits_taken = her.hits_taken.saturating_sub(r.hunger_heals);
            say(events, "hunger");
            return cost::STEP;
        }
        if here.is_adjacent(player) {
            self.creature_attack(id, false, events);
            return cost::STEP;
        }
        if now >= self.gate.field.cast_at
            && here.distance(player) <= r.cast_reach
            && self.is_visible(here)
        {
            self.gate.field.cast_at = now + r.cast_every;
            self.she_casts(id, events);
            return cost::STEP;
        }
        self.step_toward(id, player, events).unwrap_or(cost::WAIT)
    }

    /// The red thread goes out like a line, and whoever it catches is
    /// pulled in.
    fn she_casts(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let character = self.player().character.clone();
        let roll = crate::check::check(
            &mut self.play_rng,
            &character,
            crate::Skill::Dodge,
            rules().gate.cast,
            Vec::new(),
        );
        let slipped = roll.success;
        events.push(Event::Check(roll));
        if slipped {
            say(events, "thread_slips");
            return;
        }
        let at = self.actor(id).pos;
        let from = self.player().pos;
        let to = Dir8::ALL
            .into_iter()
            .map(|d| at.offset(d.delta().0, d.delta().1))
            .filter(|p| self.is_passable(*p) && self.actor_at(*p).is_none())
            .min_by_key(|p| (p.distance(from), p.y, p.x));
        if let Some(to) = to {
            self.player_mut().pos = to;
            events.push(Event::ActorMoved {
                actor: ActorId::PLAYER,
                from,
                to,
            });
        }
        say(events, "thread_pulls");
        self.refresh_sight();
    }

    fn she_falters(&mut self, key: &str, events: &mut Vec<Event>) {
        self.gate.field.faltered |= key == "falters";
        self.gate.field.falters_until = self.turn() + rules().gate.falters;
        say(events, key);
    }

    /// What was said to her has reached her.
    fn she_is_shaken(&mut self, events: &mut Vec<Event>) {
        self.gate.field.shaken = true;
        self.she_falters("shaken", events);
    }

    /// Her rite said backwards: the thread to her blood-bound parts, and
    /// takes no more of her wounds.
    fn thread_parts(&mut self, events: &mut Vec<Event>) {
        self.gate.field.unbound = true;
        for id in self.her_escort() {
            if self.actor(id).alive {
                self.actors[id.0 as usize].alive = false;
                events.push(Event::ActorDied(id));
            }
        }
    }

    /// What her state takes off her numbers.
    pub(crate) fn her_guard(&self, id: ActorId, stats: &mut CreatureStats) {
        if self.actor(id).kind != ActorKind::BloodSorceress {
            return;
        }
        let r = &rules().gate;
        if self.turn() < self.gate.field.falters_until {
            stats.defence -= r.open_guard;
        }
        if self.gate.field.shaken {
            stats.attack -= r.shaken;
        }
    }

    /// A wound meant for her opens on one of those tied to her instead.
    pub(crate) fn thread_takes(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<ActorId> {
        if self.actor(id).kind != ActorKind::BloodSorceress
            || !self.gate.field.fighting
            || self.gate.field.unbound
        {
            return None;
        }
        let at = self.actor(id).pos;
        let other = self
            .her_escort()
            .into_iter()
            .filter(|e| self.actor(*e).alive && self.actor(*e).pos.level == at.level)
            .min_by_key(|e| (self.actor(*e).pos.distance(at), e.0))?;
        say(events, "thread_takes");
        Some(other)
    }

    // ---- the two at the door -------------------------------------------------

    /// [princess_short] is with the looter, on their back or on her feet.
    fn she_is_being_taken(&self) -> bool {
        self.princess_free()
            && self
                .princess_at()
                .is_some_and(|p| p.level == self.player().pos.level)
    }

    /// The two keepers turn round when she is brought to the mouth of the
    /// hall while the Wyrm lives.
    fn door_settle(&mut self, events: &mut Vec<Event>) {
        let field = &self.gate.field;
        if matches!(field.door, Door::Passed | Door::Fought)
            || self.story.wyrm_end.is_some()
            || !self.she_is_being_taken()
        {
            return;
        }
        let here = self.player().pos;
        let near = |w: &Self, reach| {
            w.keepers_at_the_door().into_iter().any(|k| {
                w.actor(k).pos.level == here.level && w.actor(k).pos.distance(here) <= reach
            })
        };
        if field.door == Door::Held && near(self, 2) {
            self.gate.field.door = Door::Asked;
            self.stop_travel(events);
            events.push(Event::Dialogue(Topic::Below(Who::Doorkeeper)));
        } else if field.door == Door::Asked && !self.in_the_hall(here) && near(self, 3) {
            self.they_bar_the_way(events);
        }
    }

    fn they_bar_the_way(&mut self, events: &mut Vec<Event>) {
        self.gate.field.door = Door::Fought;
        self.gate.camp.fought_keepers = true;
        self.reckon_trust();
        say(events, "they_bar");
        for k in self.keepers_at_the_door() {
            self.start_hunting(k, false, events);
        }
    }

    pub(crate) fn keepers_turned(&self) -> bool {
        self.gate.field.door == Door::Fought
    }

    // ---- talk ----------------------------------------------------------------

    pub(crate) fn within_gate(&self, who: Who) -> bool {
        let here = self.player().pos;
        let by = |id: ActorId, reach| {
            let a = self.actor(id);
            a.alive && a.pos.level == here.level && a.pos.distance(here) <= reach
        };
        match who {
            Who::Chamberlain => self.chamberlain_position().is_some_and(|p| self.beside(p)),
            Who::Claimant => {
                !self.gate.field.fighting
                    && self.gate.field.answer_by.is_some()
                    && self.the_sorceress().is_some_and(|h| by(h, 3))
            }
            Who::Doorkeeper => {
                self.gate.field.door == Door::Asked
                    && self.keepers_at_the_door().into_iter().any(|k| by(k, 3))
            }
            _ => false,
        }
    }

    pub(crate) fn gate_speaker(&self, who: Who) -> (String, String, Portrait) {
        let (name, title) = text().speakers[&who].clone();
        let face = match who {
            Who::Chamberlain => Portrait::Chamberlain,
            Who::Claimant => Portrait::Sorceress,
            _ => Portrait::Trader(Trader::Keepers),
        };
        (name, title, face)
    }

    fn gate_greeting(&self, who: Who) -> &'static str {
        let key = match who {
            Who::Chamberlain => match self.gate() {
                Gate::Given => "given",
                _ if self
                    .quests
                    .camp
                    .heard
                    .contains_key(&crate::talk::Key::of("threlk_night")) =>
                {
                    "again"
                }
                _ => "first",
            },
            Who::Claimant => match (self.story.wyrm_end, self.gate()) {
                (Some(WyrmEnd::Alive), _) => "stair",
                (_, Gate::Given) => "given",
                (_, Gate::Faced) => "faced",
                (_, Gate::Silver) => "silver",
                _ => "first",
            },
            _ => "first",
        };
        &text().greetings[&who][key]
    }

    pub(crate) fn gate_page(&self, who: Who) -> Option<Dialogue> {
        if !self.within_talk(who) {
            return None;
        }
        let (name, place, portrait) = self.gate_speaker(who);
        let mut replies = self.talk_roots(who);
        replies.push(Reply {
            words: crate::leads::text().leave.clone(),
            check: None,
            next: Next::Leave,
        });
        Some(Dialogue {
            name,
            place,
            portrait,
            line: self.gate_greeting(who).into(),
            replies,
            detail: self.talk_refusals(who, None),
        })
    }

    fn princess_gone(&self) -> bool {
        let f = &self.story.princess;
        f.lost || self.princess_past_waking() && f.out_day.is_none()
    }

    pub(crate) fn gate_condition(&self, c: &If) -> bool {
        match c {
            If::Gate(any) => any.contains(&self.gate()),
            If::Clue(c) => self.knows_clue(*c),
            If::Trusted(n) => self.story.trust >= *n,
            If::KnowsWho => self.knows_who(),
            If::Proof => {
                let read = self
                    .quests
                    .camp
                    .heard
                    .contains_key(&crate::talk::Key::of("threlk_letter"));
                self.knows_who()
                    && self.story.has("buyer_unveils")
                    && (read || self.carried_kind(ItemKind::GateLetter).is_some())
            }
            If::Unveiled => self.story.has("buyer_unveils"),
            If::PrincessLives => !self.princess_gone(),
            If::PrincessGone => self.princess_gone(),
            _ => false,
        }
    }

    pub(crate) fn gate_pays(&self, does: Does) -> Option<u32> {
        match does {
            Does::SellPaper => Some(rules().gate.paper * 10),
            Does::TakeSilver => Some(rules().gate.hush * 10),
            _ => None,
        }
    }

    /// Does what a node about the gate promises. True when the speaker is
    /// no longer there to be answered.
    pub(crate) fn gate_deed(&mut self, does: Does, events: &mut Vec<Event>) -> bool {
        match does {
            Does::SellPaper => {
                if let Some(paper) = self.carried_kind(ItemKind::GateLetter) {
                    self.destroy_item(paper);
                    self.gate.camp.sold = true;
                    self.earn(rules().gate.paper * 10, events);
                    events.push(Event::Paid);
                }
            }
            Does::Face => self.gate.camp.stage = Gate::Faced,
            Does::TakeSilver => {
                self.gate.camp.stage = Gate::Silver;
                self.earn(rules().gate.hush * 10, events);
                events.push(Event::Paid);
            }
            Does::GiveHer => {
                self.gate.camp.stage = Gate::Given;
                self.empty_the_tent();
                say(events, "tent_empty");
            }
            Does::StandWithHer => {
                self.gate.camp.crown = Some(Crown::Taken);
                if self.story.wyrm_end == Some(WyrmEnd::Alive) {
                    self.story.wyrm_end = Some(WyrmEnd::Bound);
                    self.wyrm_goes_still(events);
                }
                if let Some(her) = self.the_sorceress() {
                    self.she_goes(her, events);
                }
                return true;
            }
            Does::Refuse => {
                self.she_fights(events);
                return true;
            }
            Does::LetBy => self.gate.field.door = Door::Passed,
            Does::BarTheWay => {
                self.they_bar_the_way(events);
                return true;
            }
            _ => {}
        }
        false
    }

    // ---- the ending ----------------------------------------------------------

    /// For the test scripts: she has it, and no questions asked.
    pub(crate) fn she_is_crowned(&mut self) {
        self.gate.camp.crown = Some(Crown::Taken);
    }

    /// She has the Wyrm's place. Saves from before she had to be answered
    /// know it by their ending.
    pub(crate) fn she_took_it(&self) -> bool {
        self.her_crown() == Some(Crown::Taken)
            || self.her_crown().is_none()
                && self
                    .story
                    .ending
                    .as_deref()
                    .is_some_and(|e| e.ends_with("aided"))
    }

    /// What the ending screen says became of her.
    pub(crate) fn her_end(&self) -> Option<&'static str> {
        let key = match (self.her_crown(), self.gate()) {
            (Some(Crown::Taken), _) => return None,
            (Some(Crown::Beaten), Gate::Given) => "beaten_given",
            (Some(Crown::Beaten), _) => "beaten",
            (None, _) if self.she_took_it() => return None,
            (None, Gate::Given) => "loose_given",
            (None, _) => "loose",
        };
        Some(&text().ends[key])
    }

    // ---- for the test scripts ------------------------------------------------

    /// Moves a scripted run along: `rider`, `sergeant` and `key` find the
    /// three things, `letter` and `iron` put the paper and the key back
    /// in the pack, `act2` opens the second act, `threlk` and `tent`
    /// stand beside him and her in camp, `faced`, `given`, `silver` settle
    /// it, `come` has her come now and `answer` stands the looter beside
    /// her, `fight` refuses her, `door` stands beside the two at the door.
    pub fn qa_gate(&mut self, what: &str) -> Option<Vec<Event>> {
        let mut events = Vec::new();
        match what {
            "act2" => {
                self.story.act = self.story.act.max(2);
                self.story.errands = self.story.errands.max(1);
                if !self.story.fired.iter().any(|f| f == "buyer_unveils") {
                    self.story.fired.push("buyer_unveils".into());
                }
            }
            "slay" => {
                let wyrm = self.the_wyrm()?;
                self.hurt_creature(wyrm, 999, &mut events);
                events.extend(self.perform(crate::action::Action::Wait));
            }
            "beat" => {
                let her = self.the_sorceress().filter(|_| self.she_is_fighting())?;
                self.thread_parts(&mut events);
                self.hurt_creature(her, 999, &mut events);
                events.extend(self.perform(crate::action::Action::Wait));
            }
            "rider" | "sergeant" => {
                let here = self.player().pos;
                let above = here.level == SURFACE || self.at_camp();
                if what == "rider" && here.level != SURFACE {
                    // Out on the moor, as near its middle as may be.
                    let (w, h) = (self.levels[SURFACE].width, self.levels[SURFACE].height);
                    let mid = GridPos::new(SURFACE, w / 2, h / 2);
                    let at = (0..h)
                        .flat_map(|y| (0..w).map(move |x| GridPos::new(SURFACE, x, y)))
                        .filter(|p| self.creature_can_enter(*p) && self.open_ground(*p))
                        .min_by_key(|p| (p.distance(mid), p.y, p.x))?;
                    self.player_mut().pos = at;
                    self.refresh_sight();
                }
                if what == "sergeant" && above {
                    // Down into the first crypt with a chamber to spare.
                    let deep = self.deep_level();
                    let start = self.player().pos;
                    let floors: Vec<GridPos> = self
                        .rooms
                        .iter()
                        .filter(|r| r.level as usize != SURFACE && Some(r.level as usize) != deep)
                        .filter(|r| Some(r.level as usize) != self.camp.level)
                        .map(|r| {
                            let (x, y, w, h) = r.rect;
                            GridPos::new(r.level as usize, x + w / 2, y + h / 2)
                        })
                        .filter(|p| self.bare_floor(*p))
                        .collect();
                    let found = floors.into_iter().find(|p| {
                        self.player_mut().pos = *p;
                        self.sergeants_corner().is_some_and(|c| c.distance(*p) > 6)
                    });
                    if found.is_none() {
                        self.player_mut().pos = start;
                        return None;
                    }
                }
                self.lay_the_dead(&mut events);
                let id = if what == "rider" {
                    self.gate.field.rider
                } else {
                    self.gate.field.sergeant
                }?;
                let at = self.structure(id).pos;
                self.player_mut().pos = self.free_near(at, 1)?;
            }
            "key" => {
                let at = self.player().pos;
                self.put(Find::plain(ItemKind::CastleKey), ItemLocation::Ground(at));
            }
            "letter" | "iron" => {
                let kind = if what == "letter" {
                    ItemKind::GateLetter
                } else {
                    ItemKind::CastleKey
                };
                if self.carried_kind(kind).is_none() {
                    self.hand(Find::plain(kind), &mut events);
                }
            }
            "known" => {
                for c in [Clue::Letter, Clue::Key, Clue::Body] {
                    self.learn_clue(c);
                }
            }
            "threlk" => {
                let at = self.chamberlain_position()?;
                self.player_mut().pos = self.alone_beside(at)?;
            }
            "tent" => {
                let at = self
                    .structures()
                    .find(|(_, s)| s.kind == StructureKind::CampFolk(Trader::Patron) && !s.gone)?
                    .1
                    .pos;
                self.player_mut().pos = self.alone_beside(at)?;
            }
            "faced" => self.gate.camp.stage = Gate::Faced,
            "given" => {
                self.gate_deed(Does::GiveHer, &mut events);
            }
            "silver" => self.gate.camp.stage = Gate::Silver,
            "come" => {
                self.story.wyrm_end?;
                self.gate.field.due = Some(self.turn());
                self.last_stand_settle(&mut events);
            }
            "answer" => {
                let at = self.actor(self.the_sorceress()?).pos;
                self.player_mut().pos = self.free_near(at, 1)?;
                self.refresh_sight();
                self.last_stand_settle(&mut events);
            }
            "fight" => {
                self.the_sorceress()?;
                self.she_fights(&mut events);
            }
            "door" => {
                let k = *self.keepers_at_the_door().first()?;
                let at = self.actor(k).pos;
                self.player_mut().pos = self.free_near(at, 1)?;
            }
            _ => return None,
        }
        self.refresh_sight();
        Some(events)
    }

    /// How it stands, for the test scripts.
    pub fn gate_line(&self) -> String {
        let c = &self.gate.camp;
        let f = &self.gate.field;
        format!(
            "gate {:?} known {} sold {} threlk {} tent {} her {} fighting {} faltered {} riders {} door {:?} crown {}",
            c.stage,
            c.known.len(),
            c.sold,
            self.chamberlain_position().is_some(),
            !self.patron_gone(),
            self.the_sorceress().map_or("none".into(), |h| {
                let a = self.actor(h);
                format!("{}/{}", a.hits_taken, self.combat_stats(h).map_or(0, |s| s.hits) + a.extra_hits)
            }),
            f.fighting,
            f.faltered,
            f.riders.iter().filter(|r| self.actor(**r).alive).count(),
            f.door,
            c.crown.map_or("none".into(), |c| format!("{c:?}")),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::depths::tests::deep_field;
    use crate::entity::EquipSlot;
    use crate::region::Region;
    use crate::talk::Key;
    use crate::world::{Interaction, InteractionTarget};

    fn told(events: &[Event], key: &str) -> bool {
        events.contains(&Event::Message(line(key).into()))
    }

    fn says(w: &mut World, id: &str) -> Vec<Event> {
        let events = w.perform(Action::Say(Key::of(id)));
        assert!(!events.contains(&Event::Blocked), "{id}: {events:?}");
        events
    }

    fn offered(page: &Dialogue, id: &str) -> bool {
        page.replies.iter().any(|r| {
            matches!(r.next, Next::Act(Action::Say(k)) | Next::Page(Topic::Talk(k)) if k == Key::of(id))
        })
    }

    /// A deep field that tells the story, in the act asked for.
    fn storied(act: u8) -> World {
        let mut w = deep_field(7);
        w.region = Some(Region::new(7));
        w.no_wandering = true;
        w.story.act = act;
        w.story.errands = 1;
        w
    }

    fn unveiled(w: &mut World) {
        w.story.fired.push("buyer_unveils".into());
    }

    /// The Wyrm dead and nobody told of anything, the looter in its hall.
    fn wyrm_slain() -> World {
        let mut w = storied(3);
        w.qa_the_wyrm("hall 12").unwrap();
        let wyrm = w.the_wyrm().unwrap();
        w.hurt_creature(wyrm, 999, &mut Vec::new());
        w.perform(Action::Wait);
        assert_eq!(w.story.wyrm_end, Some(WyrmEnd::Slain));
        w
    }

    fn she_asks(w: &mut World) -> ActorId {
        w.qa_gate("come").unwrap();
        let events = w.qa_gate("answer").unwrap();
        assert!(
            events.contains(&Event::Dialogue(Topic::Below(Who::Claimant))),
            "{events:?} {}",
            w.gate_line()
        );
        w.the_sorceress().unwrap()
    }

    #[test]
    fn everybody_has_something_to_say() {
        for who in [Who::Chamberlain, Who::Claimant, Who::Doorkeeper] {
            assert!(text().speakers.contains_key(&who), "{who:?}");
            assert!(!text().greetings[&who].is_empty());
        }
        for c in [Clue::Letter, Clue::Key, Clue::Body] {
            assert!(entry(&page_id(c)).is_some());
            assert!(text().clues.contains_key(&c));
        }
        for g in [Gate::Faced, Gate::Given, Gate::Silver] {
            assert!(text().settled.contains_key(&g));
        }
        for key in ["beaten", "beaten_given", "loose", "loose_given"] {
            assert!(text().ends.contains_key(key));
        }
    }

    #[test]
    fn the_letter_comes_from_a_dead_rider_and_the_key_from_a_dead_hand() {
        let mut w = storied(2);
        w.player_mut().pos = w.camp.trailhead.expect("the moor starts here");
        w.refresh_sight();
        let events = w.qa_gate("rider").expect("a rider on the moor");
        let horse = &text().lines["rider_horse"];
        let start = horse.split("{dir}").next().unwrap();
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.starts_with(start) && !m.contains('{'))));
        assert!(w.gate_lead().is_none(), "nothing is known yet");
        let id = w.gate.field.rider.unwrap();
        let search = (InteractionTarget::Structure(id), Interaction::SearchFallen);
        let at = w.structure(id).pos;
        assert!(w.interactions_at(at).contains(&search));
        // No key until the letter has been read.
        let hand = w.hands[0].actor;
        w.key_falls(hand, &mut Vec::new());
        assert!(!w.items.iter().any(|i| i.kind == ItemKind::CastleKey));

        let events = w.perform(Action::Interact(search.0, search.1));
        assert!(told(&events, "letter_found"));
        assert!(w.knows_clue(Clue::Letter));
        assert!(w.carried_kind(ItemKind::GateLetter).is_some());
        assert!(!w.interactions_at(at).contains(&search));
        let (title, _) = entry("gate_letter").unwrap();
        assert!(w.journal().iter().any(|(t, _)| *t == title));

        w.key_falls(hand, &mut Vec::new());
        w.key_falls(hand, &mut Vec::new());
        let keys = w
            .items
            .iter()
            .filter(|i| i.kind == ItemKind::CastleKey)
            .count();
        assert_eq!(keys, 1, "there is one of it");
        w.qa_gate("iron").unwrap();
        assert!(told(&w.perform(Action::Wait), "key_taken"));
        assert!(w.knows_clue(Clue::Key) && !w.knows_who());
    }

    #[test]
    fn the_sergeant_sits_in_a_chamber_nobody_has_been_in() {
        let mut w = storied(2);
        w.learn_clue(Clue::Letter);
        w.qa_gate("sergeant").expect("somewhere to sit");
        let id = w.gate.field.sergeant.unwrap();
        let events = w.perform(Action::Interact(
            InteractionTarget::Structure(id),
            Interaction::SearchFallen,
        ));
        assert!(told(&events, "sergeant_found"));
        assert!(w.knows_clue(Clue::Body));
    }

    /// In camp in the second act, the chamberlain there, all of it known.
    fn in_camp_knowing() -> World {
        let mut w = storied(2);
        unveiled(&mut w);
        w.qa_story("camp");
        w.qa_gate("known").unwrap();
        w.qa_gate("letter").unwrap();
        w.perform(Action::Wait);
        assert!(w.chamberlain_position().is_some(), "{}", w.gate_line());
        w
    }

    #[test]
    fn given_to_the_chamberlain_she_leaves_the_tent_for_good() {
        let mut w = in_camp_knowing();
        w.qa_gate("threlk").unwrap();
        let page = w.dialogue(&Topic::Below(Who::Chamberlain)).unwrap();
        assert!(offered(&page, "threlk_give"));
        says(&mut w, "threlk_letter");
        let paper = w.carried_kind(ItemKind::GateLetter).unwrap();
        // He has read it, so the paper may burn.
        w.destroy_item(paper);
        let events = says(&mut w, "threlk_give");
        assert!(told(&events, "tent_empty"));
        assert_eq!(w.gate(), Gate::Given);
        assert!(w.patron_gone());
        assert!(!w
            .structures
            .iter()
            .any(|s| s.kind == StructureKind::CampFolk(Trader::Patron) && !s.gone));
        assert!(w.gate_lead().unwrap().open, "she is still somewhere below");
        let page = w.dialogue(&Topic::Below(Who::Chamberlain)).unwrap();
        assert_eq!(page.line, text().greetings[&Who::Chamberlain]["given"]);
    }

    #[test]
    fn without_the_letter_he_will_not_take_her_name() {
        let mut w = in_camp_knowing();
        w.qa_gate("tent").unwrap();
        let before = w.funds();
        says(&mut w, "gate_sell");
        assert_eq!(w.funds(), before + rules().gate.paper * 10);
        assert!(w.carried_kind(ItemKind::GateLetter).is_none());
        w.qa_gate("threlk").unwrap();
        let page = w.dialogue(&Topic::Below(Who::Chamberlain)).unwrap();
        assert!(!offered(&page, "threlk_give"));
        assert!(w.gate_lead().unwrap().clues.contains(&text().without));
    }

    #[test]
    fn she_is_told_to_her_face_or_paid_by_her() {
        for (node, stage) in [("gate_alone", Gate::Faced), ("gate_silver", Gate::Silver)] {
            let mut w = in_camp_knowing();
            w.qa_gate("tent").unwrap();
            // Room in the pack for what she counts out.
            for i in w.carried_items() {
                if w.item(i).kind != ItemKind::Coins {
                    w.destroy_item(i);
                }
            }
            let before = w.funds();
            says(&mut w, "gate_you");
            says(&mut w, node);
            assert_eq!(w.gate(), stage);
            // No more play from her, whatever she feels about the looter.
            for regard in [0, 5, 10] {
                w.quests.camp.regard.insert(Who::Sorceress, regard);
                let line = w.patron_greeting();
                let told = &crate::story::words().patron.told;
                assert!(told.iter().any(|t| line.starts_with(&**t)), "{line}");
                let roots = w.talk_roots(Who::Sorceress);
                for tone in ["tent_cold", "tent_civil", "tent_playful", "tent_fond"] {
                    let page = Next::Page(Topic::Talk(Key::of(tone)));
                    assert!(roots.iter().all(|r| r.next != page), "{tone}");
                }
            }
            let paid = if stage == Gate::Silver {
                rules().gate.hush * 10
            } else {
                0
            };
            assert_eq!(w.funds(), before + paid);
            assert!(!w.patron_gone(), "she stays where she is");
            // She has nothing on whoever has the tent next.
            w.leads_pass_on();
            assert_eq!(w.gate(), Gate::Open);
            assert!(w.knows_who(), "it is all in the journal");
        }
    }

    #[test]
    fn nobody_can_accuse_a_buyer_whose_face_they_have_not_seen() {
        let mut w = storied(2);
        w.qa_story("camp");
        w.qa_gate("known").unwrap();
        w.qa_gate("tent").unwrap();
        assert!(!w.gate_condition(&If::Proof));
        assert!(!w
            .talk_roots(Who::Sorceress)
            .iter()
            .any(|r| r.next == Next::Act(Action::Say(Key::of("gate_you")))));
    }

    #[test]
    fn she_comes_when_the_wyrm_is_dealt_with_and_whoever_agrees_need_not_fight() {
        let mut w = wyrm_slain();
        let mut came = false;
        for _ in 0..rules().gate.comes + 2 {
            came |= told(&w.perform(Action::Wait), "comes");
        }
        assert!(came, "{}", w.gate_line());
        let her = she_asks(&mut w);
        assert!(!w.aided());
        assert!(w
            .interactions_at(w.actor(her).pos)
            .contains(&(InteractionTarget::Actor(her), Interaction::Talk)));
        says(&mut w, "claim_yes");
        assert!(w.aided() && w.patron_gone());
        assert!(w.actor(her).parked);
        for _ in 0..20 {
            w.perform(Action::Wait);
        }
        assert!(!w.she_is_fighting());
        assert!(w.her_end().is_none());
    }

    #[test]
    fn refused_or_left_waiting_she_fights() {
        let mut w = wyrm_slain();
        she_asks(&mut w);
        let events = says(&mut w, "claim_no");
        let no = &crate::talk::node(Key::of("claim_no")).unwrap().answer;
        assert!(events.contains(&Event::Message(no.clone())), "{events:?}");
        assert!(w.she_is_fighting() && w.where_she_fell().is_none());

        let mut w = wyrm_slain();
        w.gate.camp.stage = Gate::Faced;
        she_asks(&mut w);
        for _ in 0..rules().gate.waits + 2 {
            w.player_mut().health = Default::default();
            w.perform(Action::Wait);
        }
        assert!(w.she_is_fighting(), "{}", w.gate_line());
    }

    #[test]
    fn what_was_settled_shapes_the_fight() {
        let r = &rules().gate;
        let fight = |stage: Gate| {
            let mut w = wyrm_slain();
            w.story.strength = 3;
            w.gate.camp.stage = stage;
            let her = she_asks(&mut w);
            says(&mut w, "claim_no");
            let extra = w.actor(her).extra_hits;
            let bound = w.her_escort().len();
            (w, her, extra, bound)
        };
        let escort = crate::depths::rules().end.escort;
        let (_, _, extra, bound) = fight(Gate::Silver);
        assert_eq!(extra, 3 * r.errand_hits + r.alone_hits);
        assert_eq!(bound, escort + r.alone_escort);

        let (mut w, her, extra, bound) = fight(Gate::Faced);
        assert_eq!((extra, bound), (3 * r.errand_hits, escort));
        // Her wounds go down the thread while there is anyone on it.
        w.hurt_creature(her, 1, &mut Vec::new());
        assert_eq!(w.actor(her).hits_taken, 0);
        w.thread_parts(&mut Vec::new());
        let half = (w.combat_stats(her).unwrap().hits + extra).div_ceil(2);
        w.hurt_creature(her, half, &mut Vec::new());
        let guard = w.combat_stats(her).unwrap().defence;
        let mut events = Vec::new();
        w.she_strikes(her, &mut events);
        assert!(told(&events, "falters"));
        assert_eq!(w.combat_stats(her).unwrap().defence, guard - r.open_guard);

        let (mut w, her, ..) = fight(Gate::Given);
        assert_eq!(w.kings_riders().len(), r.riders);
        w.thread_parts(&mut Vec::new());
        for _ in 0..60 {
            w.player_mut().health = Default::default();
            w.perform(Action::Wait);
            if !w.actor(her).alive {
                break;
            }
        }
        assert!(w.actor(her).hits_taken > 0, "{}", w.gate_line());
    }

    #[test]
    fn beaten_she_leaves_the_place_empty() {
        let mut w = wyrm_slain();
        let her = she_asks(&mut w);
        says(&mut w, "claim_no");
        w.thread_parts(&mut Vec::new());
        w.hurt_creature(her, 999, &mut Vec::new());
        let events = w.perform(Action::Wait);
        assert!(told(&events, "beaten"));
        assert_eq!(w.where_she_fell(), Some(w.actor(her).pos));
        assert!(!w.aided() && w.patron_gone());
        assert_eq!(w.her_end(), Some(text().ends["beaten"].as_str()));
        w.learn_clue(Clue::Letter);
        assert!(!w.gate_lead().unwrap().open);
    }

    #[test]
    fn words_shake_her_once_and_her_letters_cut_the_thread() {
        let mut w = wyrm_slain();
        w.qa_gathering("letters").unwrap();
        let her = she_asks(&mut w);
        assert!(w.bargain_acts(her).is_empty(), "she is being asked first");
        says(&mut w, "claim_no");
        assert_eq!(
            w.bargain_acts(her),
            [BargainAct::SpeakAgainst, BargainAct::BreakRite]
        );
        w.withstand(BargainAct::BreakRite, &mut Vec::new());
        assert!(w.her_escort().iter().all(|e| !w.actor(*e).alive));
        assert_eq!(w.bargain_acts(her), [BargainAct::SpeakAgainst]);
        w.withstand(BargainAct::SpeakAgainst, &mut Vec::new());
        assert!(w.bargain_acts(her).is_empty());
        assert!(w.actor(her).alive && w.she_is_fighting());
        let attack = w.combat_stats(her).unwrap().attack;
        w.gate.field.shaken = false;
        let plain = w.combat_stats(her).unwrap().attack;
        w.gate.field.shaken = true;
        assert_eq!(w.combat_stats(her).unwrap().attack, plain - 3);
        assert!(attack == plain || attack == plain - 3);
    }

    #[test]
    fn she_pulls_the_looter_in_and_turns_the_hungry_sword() {
        let mut w = wyrm_slain();
        let her = she_asks(&mut w);
        says(&mut w, "claim_no");
        let at = w.actor(her).pos;
        let away = w
            .levels
            .get(at.level)
            .map(|_| {
                (-6..=6)
                    .flat_map(|dy| (-6..=6).map(move |dx| at.offset(dx, dy)))
                    .filter(|p| p.distance(at) >= 4 && w.creature_can_enter(*p))
                    .min_by_key(|p| (p.distance(at), p.y, p.x))
            })
            .unwrap()
            .unwrap();
        let mut pulled = false;
        for seed in 0..20 {
            w.player_mut().pos = away;
            w.play_rng = crate::rng::Rng::new(seed);
            let mut events = Vec::new();
            w.she_casts(her, &mut events);
            if told(&events, "thread_pulls") {
                assert!(w.player().pos.is_adjacent(at));
                pulled = true;
            } else {
                assert!(told(&events, "thread_slips"));
            }
        }
        assert!(pulled);

        // Her own work, in the looter's hand.
        let slot = EquipSlot::MainHand;
        if let Some(old) = w.player().equipment[slot.index()] {
            w.destroy_item(old);
        }
        let sword = w
            .spawn_item(ItemKind::HungryBlade, ItemLocation::Ground(at))
            .unwrap();
        assert!(w.equip(sword, slot));
        assert!(w.carried_kind(ItemKind::HungryBlade).is_some());
        w.player_mut().pos = w.free_near(at, 1).unwrap();
        w.refresh_sight();
        w.actors[her.0 as usize].hits_taken = 2;
        w.gate.field.hunger_at = 0;
        w.player_mut().stamina = 9;
        let mut events = Vec::new();
        w.she_strikes(her, &mut events);
        assert!(told(&events, "hunger"), "{events:?}");
        assert_eq!(w.player().stamina, 9 - rules().gate.hunger);
        assert_eq!(w.actor(her).hits_taken, 2 - rules().gate.hunger_heals);
    }

    /// The looter carrying her out, the Wyrm awake and two at the door.
    fn at_the_door() -> World {
        let mut w = storied(3);
        w.qa_gathering("trust 6").unwrap();
        w.qa_the_wyrm("her").unwrap();
        w.qa_steal("away").unwrap();
        w.qa_steal("chains").unwrap();
        w.qa_steal("carry").unwrap();
        if w.keepers_at_the_door().is_empty() {
            w.qa_gathering("keepers").unwrap();
        }
        w
    }

    #[test]
    fn the_two_at_the_door_ask_for_her_and_can_be_fought() {
        let mut w = at_the_door();
        w.qa_gate("door").unwrap();
        let events = w.perform(Action::Wait);
        assert!(
            events.contains(&Event::Dialogue(Topic::Below(Who::Doorkeeper))),
            "{events:?} {}",
            w.gate_line()
        );
        let page = w.dialogue(&Topic::Below(Who::Doorkeeper)).unwrap();
        assert!(offered(&page, "door_look") && !offered(&page, "door_told"));
        w.quests.camp.heard.insert(Key::of("keep_facing"), 1);
        let page = w.dialogue(&Topic::Below(Who::Doorkeeper)).unwrap();
        assert!(offered(&page, "door_told") && !offered(&page, "door_look"));
        says(&mut w, "door_fight");
        assert!(w.keepers_turned() && w.keepers_fought());
        assert_eq!(w.story.trust, 0);
        assert!(!w.keepers_here());
        for k in w.keepers_at_the_door() {
            assert_eq!(w.actor(k).mind.state, State::Hunting);
        }
    }

    #[test]
    fn talked_round_or_with_the_wyrm_dead_they_let_her_by() {
        let mut w = at_the_door();
        w.qa_gate("door").unwrap();
        w.perform(Action::Wait);
        w.gate_deed(Does::LetBy, &mut Vec::new());
        w.perform(Action::Wait);
        assert!(!w.keepers_fought());
        // And they change places with whoever walks into them.
        let k = w.keepers_at_the_door()[0];
        let (mine, theirs) = (w.player().pos, w.actor(k).pos);
        assert!(w.meet_at_the_end(k, &mut Vec::new()));
        assert_eq!((w.player().pos, w.actor(k).pos), (theirs, mine));

        let mut w = at_the_door();
        w.story.wyrm_end = Some(WyrmEnd::Slain);
        w.qa_gate("door").unwrap();
        let events = w.perform(Action::Wait);
        assert!(!events.contains(&Event::Dialogue(Topic::Below(Who::Doorkeeper))));
    }

    #[test]
    fn with_the_wyrm_alive_she_holds_it_on_the_stair() {
        let mut w = storied(3);
        w.qa_the_wyrm("hall 12").unwrap();
        w.story.wyrm_end = Some(WyrmEnd::Alive);
        assert!(told(&w.qa_gate("come").unwrap(), "comes_stair"));
        assert!(w.she_holds_the_stair());
        w.qa_gate("answer").unwrap();
        let page = w.dialogue(&Topic::Below(Who::Claimant)).unwrap();
        assert_eq!(page.line, text().greetings[&Who::Claimant]["stair"]);
        let mut other = w.clone();
        says(&mut w, "claim_yes");
        assert_eq!(w.story.wyrm_end, Some(WyrmEnd::Bound));
        says(&mut other, "claim_no");
        assert!(!other.she_holds_the_stair(), "she wants both her hands");
        assert_eq!(other.story.wyrm_end, Some(WyrmEnd::Alive));
    }

    #[test]
    fn she_follows_a_looter_who_ran() {
        let mut w = wyrm_slain();
        she_asks(&mut w);
        says(&mut w, "claim_no");
        // Another field: only what travels comes along.
        w.gate.field = GateField::default();
        if let Some(d) = w.depths.as_mut() {
            d.end = Default::default();
        }
        assert!(told(&w.qa_gate("come").unwrap(), "comes_again"));
        w.qa_gate("answer").unwrap();
        assert!(w.she_is_fighting());
    }
}
