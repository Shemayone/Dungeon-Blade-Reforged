//! Looter gangs: the living under the earth, who are not always enemies.
//!
//! A gang is three to five looters and a leader with a tomb in mind. It
//! has a mood, rolled when it first sees the looter and shifted by what
//! earlier gangs have had from them. Met, it can be talked to with
//! Empathy, paid or haggled with by Bargain, threatened, helped, struck
//! or left alone, and what is done to one gang is remembered by the
//! next. Left alone, a gang works at its tomb and either gives it up
//! or goes home with some or all of the haul.

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::check::{self, Difficulty};
use crate::entity::{ItemKind, OpenState, StructureId, StructureKind};
use crate::geom::{Dir8, GridPos};
use crate::loot::{Find, Lying, TombState};
use crate::noise::Sound;
use crate::raids::Outcome;
use crate::rules::Skill;
use crate::text::text;
use crate::world::{Event, World};

/// Chances in a hundred of each mood, before reputation: hostile,
/// greedy, wary, desperate, and the rest friendly.
pub const MOODS: [(Mood, u32); 5] = [
    (Mood::Hostile, 15),
    (Mood::Greedy, 25),
    (Mood::Wary, 40),
    (Mood::Desperate, 5),
    (Mood::Friendly, 15),
];
/// What a point of reputation moves the mood roll by.
pub const REPUTE_SHIFT: i32 = 10;
/// Reputation runs from robber to friend of every digger.
pub const REPUTE_MAX: i32 = 3;
/// How near a gang hails the looter.
pub const HAIL: u32 = 8;
/// Turns a gang waits for an answer before it takes silence for one.
pub const PATIENCE: u32 = 15;
/// Turns before a gang that was backed away from asks again.
pub const COOL: u32 = 30;
/// Turns of work to get a tomb open.
pub const WORK_TURNS: u32 = 40;
/// Turns a gang rests by the way out before it goes up.
pub const LINGER: u32 = 60;
/// Turns with no way forward before a gang gives a tomb up.
pub const STUCK: u32 = 4;
/// How many tombs a gang considers before it settles for none.
pub const LOOKS: usize = 8;
/// How far a gang looks for a tomb to open.
pub const REACH: u32 = 60;
/// Silver a wary gang takes to look the other way, for each of them.
pub const BRIBE_EACH: u32 = 3;
/// The least a greedy gang asks, in silver.
pub const TOLL_MIN: u32 = 10;
pub const TOLL_MAX: u32 = 200;
/// What a leader's word is worth against the looter's.
pub const LEADER_TARGET: i32 = 9;
/// Morale of a gang, and of one that has lost its leader.
pub const MORALE: i32 = 7;
pub const LEADERLESS: i32 = 5;
/// The cult's people are promised more than the looter can take.
pub const CULT_MORALE: i32 = 8;
/// A scavenger's nerve.
pub const SCAVENGER_MORALE: i32 = 5;
/// A talk action: two turns, at loudness 3.
pub const TALK_COST: u32 = 2 * cost::WAIT;
pub const TALK_LOUD: i32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Mood {
    Wary,
    Greedy,
    Friendly,
    Hostile,
    Desperate,
}

impl Mood {
    pub fn name(self) -> &'static str {
        match self {
            Self::Wary => "wary",
            Self::Greedy => "greedy",
            Self::Friendly => "friendly",
            Self::Hostile => "hostile",
            Self::Desperate => "desperate",
        }
    }

    /// The mood for a roll of d100 with reputation already in it.
    pub fn from_roll(roll: i32) -> Self {
        let mut top = 0;
        for (mood, chance) in MOODS {
            top += chance as i32;
            if roll <= top {
                return mood;
            }
        }
        Mood::Friendly
    }
}

/// How a gang and the looter stand to each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Standing {
    /// It has not seen the looter, or was backed away from.
    Unmet,
    /// It has asked its question and waits for an answer.
    Parley,
    /// It lets the looter be.
    Truce,
    Friends,
    Foes,
    /// Broken or sent off: on its way out.
    Routed,
}

/// What the looter can try with a gang.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Approach {
    /// Empathy, to keep it at talk.
    Talk,
    /// Hand over what is asked.
    Pay,
    /// Bargain, to bring the sum down.
    Haggle,
    Refuse,
    /// Empathy again, with a hand on the hilt.
    Threaten,
    /// Healing, for the one of them who is hurt.
    Help,
    News,
    /// Back away, or say farewell.
    Leave,
    /// Buy one of what a cell of the cult sells.
    Buy(ItemKind),
    /// Sell it something out of the pack.
    Sell(crate::entity::ItemId),
    /// Have back what a scavenger took.
    TakeBack,
    /// Five silver to a scavenger for what they have seen.
    Rumour,
    /// Ask a scavenger to carry, for half a porter's pay.
    Hire,
    /// Give up: the purse and everything dug up, for being let go.
    Yield,
    /// Give one of the dead back what is its own.
    GiveBack,
    /// Bargain with one of the dead to keep a piece.
    KeepOne,
    /// Speak the old words of rest over one of the dead.
    WordsOfRest,
    BuyClaim(usize, StructureId),
    ContestClaim(usize, StructureId),
    Compact(usize, StructureId),
    BargainCompact(usize, StructureId),
}

/// Who a band of the living under the earth are.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum Band {
    /// Rival looters after a tomb.
    #[default]
    Looters,
    /// A cell of tomb cultists keeping a rite.
    Cult,
    /// One scavenger, alone.
    Scavenger,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Gang {
    pub name: String,
    pub leader_name: String,
    pub leader: ActorId,
    /// Everyone in it, the leader too, the dead too.
    pub members: Vec<ActorId>,
    /// `None` until it has seen the looter.
    pub mood: Option<Mood>,
    pub standing: Standing,
    /// The tomb it is after, and how long it has worked at the lid.
    pub goal: Option<StructureId>,
    pub work: u32,
    /// Where it came in, and goes out.
    pub home: GridPos,
    /// What it has taken out of tombs, in whole silver.
    pub haul: u32,
    /// What it asks of the looter, in whole silver.
    pub demand: u32,
    pub haggled: bool,
    pub told: bool,
    /// The looter has read its mood.
    pub read: bool,
    /// Turns it has waited for an answer, or until it asks again.
    pub waited: u32,
    /// The one of them who is hurt, for a gang that begs.
    pub hurt_name: String,
    /// Turns its leader has found no way on, and the tombs given up
    /// for that.
    pub stuck: u32,
    pub given_up: Vec<StructureId>,
    pub band: Band,
    /// Those of a cult's cell who know a rite.
    pub adepts: Vec<ActorId>,
    /// The dead thing an adept is calling up, who calls, and for how
    /// many turns.
    pub rite: Option<(StructureId, ActorId, u32)>,
    /// How many the cell has raised, and the turn black fire can be
    /// thrown again.
    pub raised: u8,
    pub fire_at: u64,
    /// What a scavenger carries, and what of it was the looter's.
    pub pouch: Option<crate::container::ContainerId>,
    pub stolen: Option<crate::entity::ItemId>,
}

/// One thing that can be tried, for the list on the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParleyOffer {
    pub approach: Approach,
    pub label: String,
    pub note: String,
    pub live: bool,
}

/// The gang being spoken with, for the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParleyView {
    pub gang: usize,
    pub title: String,
    /// How many of them stand, and what the looter makes of them.
    pub about: String,
    pub means: String,
}

pub(crate) fn pick(rng: &mut crate::rng::Rng, lines: &[String]) -> String {
    if lines.is_empty() {
        return String::new();
    }
    lines[rng.below_incl(lines.len() as u32 - 1) as usize].clone()
}

impl World {
    pub fn gangs(&self) -> &[Gang] {
        &self.gangs
    }

    /// What the gangs make of the looter: -3 a robber, +3 a friend.
    pub fn repute(&self) -> i32 {
        self.repute
    }

    pub fn gang_of(&self, id: ActorId) -> Option<usize> {
        self.gangs.iter().position(|g| g.members.contains(&id))
    }

    pub(crate) fn standing(&self, g: usize) -> Standing {
        self.gangs[g].standing
    }

    /// Those of a gang still on their feet.
    pub fn gang_alive(&self, g: usize) -> Vec<ActorId> {
        self.gangs[g]
            .members
            .iter()
            .copied()
            .filter(|m| self.actor(*m).alive)
            .collect()
    }

    pub(crate) fn living_name(&mut self) -> String {
        let t = text();
        let given = pick(&mut self.rng, &t.living_given);
        if self.rng.percent(60) && !t.living_bynames.is_empty() {
            let by = pick(&mut self.rng, &t.living_bynames);
            // "Long Wat" is a whole name; "the Mole" goes after one.
            if by.starts_with("the ") || by.contains('-') || !by.contains(' ') {
                return format!("{given} {by}");
            }
            return by;
        }
        given
    }

    /// The nearest burial nobody has opened that can be walked to, for
    /// a gang to go after. What is walled up is left to those with the
    /// patience for it.
    fn tomb_for(&self, from: GridPos) -> Option<StructureId> {
        let taken: Vec<StructureId> = self
            .gangs
            .iter()
            .flat_map(|g| g.goal.into_iter().chain(g.given_up.iter().copied()))
            .collect();
        let mut near: Vec<(u32, StructureId, GridPos)> = self
            .structures()
            .filter(|(id, st)| {
                st.pos.level == from.level
                    && !st.gone
                    && !st.hidden
                    && st.burial.is_some_and(|b| b.state != TombState::Plundered)
                    && matches!(
                        st.kind,
                        StructureKind::Sarcophagus | StructureKind::Coffin | StructureKind::Chest
                    )
                    && st.pos.distance(from) <= REACH
                    && st.pos.distance(from) > 3
                    && !taken.contains(id)
            })
            .map(|(id, st)| (st.pos.distance(from), id, st.pos))
            .collect();
        near.sort_by_key(|(far, id, _)| (*far, id.0));
        let open = |x: i32, y: i32| {
            let cell = GridPos::new(from.level, x, y);
            self.is_passable(cell) || self.door_to_open(cell).is_some()
        };
        near.into_iter()
            .take(LOOKS)
            .find(|(_, _, at)| {
                crate::path::first_step((from.x, from.y), (at.x, at.y), crate::ai::PATH_LIMIT, open)
                    .is_some()
            })
            .map(|(_, id, _)| id)
    }

    /// Makes a gang of creatures already standing in the world: the
    /// first is its leader. Uses the generator's dice, so that a field
    /// is the same field whoever walks it.
    pub fn form_gang(&mut self, members: &[ActorId]) -> Option<usize> {
        self.form_band(members, Band::Looters)
    }

    /// Makes a band of creatures already set down: looters after a
    /// tomb, a cell of the cult, or a scavenger alone.
    pub fn form_band(&mut self, members: &[ActorId], band: Band) -> Option<usize> {
        if band != Band::Looters {
            return self.form_other(members, band);
        }
        self.form_looters(members, None)
    }

    /// Marchers keep the announced crew's identity and destination.
    /// Only uncommitted parties choose a nearby burial of their own.
    pub(crate) fn form_looters(
        &mut self,
        members: &[ActorId],
        rival: Option<usize>,
    ) -> Option<usize> {
        let leader = *members.first()?;
        let home = self.actor(leader).pos;
        self.actors[leader.0 as usize].kind = ActorKind::GangLeader;
        // One of the camp's own gangs, where one is not out already.
        let named = rival.or_else(|| self.rival_afield(members.len()));
        let (name, leader_name) = match named {
            Some(r) => (self.rivals[r].name.clone(), self.rivals[r].leader.clone()),
            None => {
                let leader_name = self.living_name();
                let name =
                    pick(&mut self.rng, &text().gang_names).replace("{leader}", &leader_name);
                (name, leader_name)
            }
        };
        let hurt_name = self.living_name();
        self.actors[leader.0 as usize].name = leader_name.clone();
        for m in members {
            let mind = &mut self.actors[m.0 as usize].mind;
            mind.state = State::Idle;
            mind.rest = State::Idle;
            mind.home = home;
        }
        let goal = if rival.is_some() {
            None
        } else {
            self.tomb_for(home)
        };
        self.gangs.push(Gang {
            name,
            leader_name,
            leader,
            members: members.to_vec(),
            mood: None,
            standing: Standing::Unmet,
            goal,
            work: 0,
            home,
            haul: 0,
            demand: 0,
            haggled: false,
            told: false,
            read: false,
            // Give the looter room to set out or approach by choice,
            // instead of forcing a parley at the signpost.
            waited: if rival.is_some() { COOL } else { 0 },
            hurt_name,
            stuck: 0,
            given_up: Vec::new(),
            band: Band::Looters,
            adepts: Vec::new(),
            rite: None,
            raised: 0,
            fire_at: 0,
            pouch: None,
            stolen: None,
        });
        let g = self.gangs.len() - 1;
        if named.is_some() {
            self.bind_crew(g, named);
        }
        Some(g)
    }

    /// Sets a gang of `size` down at and around a place.
    pub fn spawn_gang(&mut self, at: GridPos, size: u32) -> Option<usize> {
        let mut members = Vec::new();
        let want = (size as usize).min(self.open_crew_places());
        if want == 0 {
            return None;
        }
        self.muster(at, want, ActorKind::RivalLooter, &mut members);
        self.form_gang(&members)
    }

    /// Stands looters at and around a place, in plain view of it, until
    /// there are `want` of them.
    pub(crate) fn muster(
        &mut self,
        at: GridPos,
        want: usize,
        kind: ActorKind,
        members: &mut Vec<ActorId>,
    ) {
        let mut spots = vec![at];
        for ring in 1..=3i32 {
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    if dx.abs().max(dy.abs()) == ring {
                        spots.push(at.offset(dx, dy));
                    }
                }
            }
        }
        for spot in spots {
            if members.len() >= want {
                break;
            }
            let near = crate::path::line_clear((at.x, at.y), (spot.x, spot.y), |x, y| {
                self.blocks_sight(GridPos::new(at.level, x, y))
            });
            if near && self.creature_can_enter(spot) && spot != self.player().pos {
                members.extend(self.spawn_actor(kind, spot));
            }
        }
    }

    /// Fixes a gang's mood before it is met, whatever the dice would
    /// have said: for scripted runs.
    pub fn set_gang_mood(&mut self, g: usize, mood: Mood) {
        if let Some(gang) = self.gangs.get_mut(g) {
            gang.mood = Some(mood);
        }
    }

    /// The looter and one of the living change places: for scripted
    /// runs, to get out of a doorway.
    pub fn change_places(&mut self, id: ActorId) {
        let (here, there) = (self.player().pos, self.actor(id).pos);
        self.actors[id.0 as usize].pos = here;
        self.player_mut().pos = there;
        self.refresh_sight();
    }

    /// Whether one place can be seen from another on the same level.
    pub fn in_plain_view(&self, from: GridPos, to: GridPos) -> bool {
        from.level == to.level
            && crate::path::line_clear((from.x, from.y), (to.x, to.y), |x, y| {
                self.blocks_sight(GridPos::new(from.level, x, y))
            })
    }

    /// Where the gangs' lanterns burn, for the light of the place.
    pub fn gang_lights(&self) -> Vec<GridPos> {
        self.gangs
            .iter()
            .filter(|g| g.band != Band::Scavenger)
            .filter(|g| g.standing != Standing::Routed || self.actor(g.leader).alive)
            .filter_map(|g| {
                g.members
                    .iter()
                    .map(|m| self.actor(*m))
                    .find(|a| a.alive)
                    .map(|a| a.pos)
            })
            .collect()
    }

    pub(crate) fn slots(&self, g: usize, line: &str) -> String {
        let gang = &self.gangs[g];
        line.replace("{gang}", &gang.name)
            .replace("{leader}", &gang.leader_name)
            .replace("{hurt}", &gang.hurt_name)
            .replace("{name}", &gang.leader_name)
            .replace("{demand}", &gang.demand.to_string())
    }

    pub(crate) fn say(&mut self, g: usize, lines: &[String], events: &mut Vec<Event>) {
        let line = pick(&mut self.play_rng, lines);
        let line = self.slots(g, &line);
        // The first letter of a line may be a name's or a slot's.
        let mut chars = line.chars();
        let line = match chars.next() {
            Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            None => line,
        };
        events.push(Event::Message(line));
    }

    /// What a band's own kind make of the looter.
    pub(crate) fn regard(&self, g: usize) -> i32 {
        match self.gangs[g].band {
            Band::Looters => self.repute,
            Band::Cult => self.cult_standing,
            Band::Scavenger => 0,
        }
    }

    pub(crate) fn shift_regard(&mut self, g: usize, by: i32) {
        match self.gangs[g].band {
            Band::Looters => {
                self.repute = (self.repute + by).clamp(-REPUTE_MAX, REPUTE_MAX);
            }
            Band::Cult => {
                self.cult_standing = (self.cult_standing + by).clamp(-REPUTE_MAX, REPUTE_MAX);
            }
            Band::Scavenger => {}
        }
    }

    pub(crate) fn dir_from_player(&self, to: GridPos) -> String {
        match Dir8::toward(self.player().pos, to) {
            Some(d) => format!("to the {}", d.name()),
            None => "right here".to_string(),
        }
    }

    // ---- meeting -------------------------------------------------------

    /// The gang has seen the looter: its mood is rolled, and it opens.
    pub(crate) fn meet(&mut self, g: usize, events: &mut Vec<Event>) {
        if self.gangs[g].band == Band::Scavenger {
            // Seen and spoken to, a scavenger gives up at once.
            self.scavenger_yields(g, events);
            return;
        }
        let mood = match self.gangs[g].mood {
            Some(mood) => mood,
            None if self.gangs[g].band == Band::Cult => self.cult_mood(),
            None => {
                let roll = self.play_rng.range(1, 100) + self.crew_reaction(g) * REPUTE_SHIFT;
                Mood::from_roll(roll.clamp(1, 100))
            }
        };
        let alive = self.gang_alive(g).len() as u32;
        let seen = self
            .gang_alive(g)
            .iter()
            .any(|m| self.is_visible(self.actor(*m).pos));
        let purse = self.purse() / 10;
        {
            let gang = &mut self.gangs[g];
            gang.mood = Some(mood);
            gang.waited = 0;
            gang.demand = match mood {
                Mood::Greedy if gang.demand == 0 => (purse / 3).clamp(TOLL_MIN, TOLL_MAX),
                Mood::Wary if gang.demand == 0 => BRIBE_EACH * alive,
                _ => gang.demand,
            };
        }
        for m in self.gang_alive(g) {
            self.actors[m.0 as usize].revealed = true;
        }
        let open = &self.voice(g).open;
        match mood {
            Mood::Hostile => {
                self.say(g, &open.hostile, events);
                // They saw the light first: the looter is taken unawares.
                if !seen {
                    self.surprised = true;
                }
                self.make_foes(g, events);
                return;
            }
            Mood::Wary => self.say(g, &open.wary, events),
            Mood::Greedy => self.say(g, &open.greedy, events),
            Mood::Friendly => self.say(g, &open.friendly, events),
            Mood::Desperate => self.say(g, &open.desperate, events),
        }
        // Judging a stranger's mood: Empathy at Standard, or at a glance
        // for one who reads rooms.
        let character = self.player().character.clone();
        if character.skill(Skill::Empathy) >= 4 {
            self.gangs[g].read = true;
        } else if !self.gangs[g].read {
            let result = check::check(
                &mut self.play_rng,
                &character,
                Skill::Empathy,
                Difficulty::Standard,
                Vec::new(),
            );
            self.gangs[g].read = result.success;
            events.push(Event::Check(result));
        }
        self.gangs[g].standing = if mood == Mood::Friendly {
            Standing::Friends
        } else {
            Standing::Parley
        };
        self.talking = Some(g);
        // Being hailed stops whatever was in hand.
        self.stop_travel(&mut Vec::new());
        events.push(Event::Parley);
        self.crew_says(g, events, true);
    }

    /// The whole gang comes for the looter.
    pub(crate) fn make_foes(&mut self, g: usize, events: &mut Vec<Event>) {
        self.gangs[g].standing = Standing::Foes;
        if self.talking == Some(g) {
            self.talking = None;
        }
        for m in self.gang_alive(g) {
            self.start_hunting(m, false, events);
        }
    }

    /// The gang draws off the way it came.
    pub(crate) fn send_off(&mut self, g: usize) {
        self.gangs[g].standing = Standing::Routed;
        self.gangs[g].goal = None;
        if self.talking == Some(g) {
            self.talking = None;
        }
        let now = self.time;
        for m in self.gang_alive(g) {
            let actor = &mut self.actors[m.0 as usize];
            actor.mind.state = State::Fleeing;
            actor.mind.seen_at = now;
            actor.grabbing = false;
        }
    }

    /// A blow at one of a gang: whatever stood between them is over.
    pub(crate) fn gang_struck(&mut self, target: ActorId, events: &mut Vec<Event>) {
        let Some(g) = self.gang_of(target) else {
            return;
        };
        self.rite_broken(g, target, events);
        if self.gangs[g].band == Band::Scavenger {
            if self.standing(g) != Standing::Foes {
                self.make_foes(g, events);
            }
            return;
        }
        match self.standing(g) {
            Standing::Foes => {}
            Standing::Truce | Standing::Friends => {
                self.crew_betrayal(g, target, events);
                self.say(g, &self.voice(g).betrayed, events);
                self.blade_minds(-2, "minds_betrayed", events);
                self.shift_regard(g, -2);
                self.make_foes(g, events);
            }
            Standing::Routed => {
                // Cutting down people who are leaving is remembered too.
                self.crew_assault(g, target, events);
                self.shift_regard(g, -1);
                self.make_foes(g, events);
            }
            Standing::Unmet | Standing::Parley => {
                self.crew_assault(g, target, events);
                if self.gangs[g].mood.is_some() {
                    self.say(g, &self.voice(g).struck, events);
                }
                self.shift_regard(g, -1);
                self.make_foes(g, events);
            }
        }
    }

    /// The nerve of a gang as one body: tried when one of them falls or
    /// takes a bad wound, by the looter's doing or not. True when it was
    /// the gang's to settle.
    pub(crate) fn gang_morale(
        &mut self,
        id: ActorId,
        fell: bool,
        looters: bool,
        events: &mut Vec<Event>,
    ) -> bool {
        let Some(g) = self.gang_of(id) else {
            return false;
        };
        if fell {
            self.crew_death(g, id, looters, events);
        }
        if self.standing(g) == Standing::Routed {
            return true;
        }
        let alive = self.gang_alive(g);
        if alive.is_empty() {
            if self.talking == Some(g) {
                self.talking = None;
            }
            return true;
        }
        let leader_down = !self.actor(self.gangs[g].leader).alive;
        // Whoever takes the lantern up after them is not mourned by name.
        let known =
            self.gangs[g].band != Band::Looters || self.actor(id).name == self.gangs[g].leader_name;
        if fell && id == self.gangs[g].leader && known {
            if looters {
                self.say(g, &self.voice(g).leader_falls, events);
            } else {
                self.leader_lost(id, events);
            }
        }
        let morale = match self.gangs[g].band {
            Band::Scavenger => SCAVENGER_MORALE,
            Band::Cult if !leader_down => CULT_MORALE,
            _ if leader_down => LEADERLESS,
            _ => MORALE,
        };
        let roll = self.play_rng.range(1, 6) + self.play_rng.range(1, 6);
        if roll > morale && self.gangs[g].band == Band::Scavenger {
            self.scavenger_breaks(g, events);
        } else if roll > morale {
            let seen = alive.iter().any(|m| self.is_visible(self.actor(*m).pos));
            if seen {
                if looters {
                    self.say(g, &self.voice(g).routed, events);
                } else {
                    self.gang_breaks(alive[0], events);
                }
                events.push(Event::Message(format!(
                    "(Morale: rolled {roll} over {morale}.)"
                )));
            }
            // They remember who did it.
            if looters {
                self.shift_regard(g, -1);
            }
            self.send_off(g);
        } else if leader_down {
            // Somebody takes the lantern up.
            if self.expedition_member(id) || self.crew_slot(g).is_some() {
                self.pass_lantern(g, alive[0]);
            } else {
                self.gangs[g].leader = alive[0];
            }
        }
        true
    }

    /// What a fallen looter of a gang had on them.
    pub(crate) fn gang_drops(&mut self, id: ActorId, at: GridPos) -> bool {
        let Some(g) = self.gang_of(id) else {
            return false;
        };
        if self.gangs[g].band != Band::Looters {
            self.band_drops(g, at);
            return true;
        }
        let left = self.gang_alive(g).len() as u32 + 1;
        let share = self.gangs[g].haul / left;
        self.gangs[g].haul -= share;
        let silver = self.play_rng.range(5, 30) as u32 + share;
        let mut finds = vec![Find {
            count: silver,
            ..Find::plain(ItemKind::Coins)
        }];
        finds[0].make = Some(crate::entity::Make::Silver);
        if self.play_rng.percent(50) {
            finds.push(Find::plain(ItemKind::Torch));
        }
        // The last of a gang carried one of her letters.
        if left == 1 {
            self.crew_gives_blade(at);
        }
        if left == 1 && self.gang_carries_letter() {
            finds.push(Find::plain(ItemKind::Letter));
        }
        let bare = self.levels[at.level]
            .cell(at.x, at.y)
            .is_some_and(|c| c.structures.is_empty());
        if bare {
            let body = self.spawn_structure(StructureKind::Remains, at);
            self.stock(body, finds);
        } else {
            for find in finds {
                self.put(find, crate::entity::ItemLocation::Ground(at));
            }
        }
        true
    }

    // ---- what a gang does with its turn --------------------------------

    /// One of a gang takes its turn, unless the gang is at war, when it
    /// fights like anything else.
    pub(crate) fn gang_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let g = self.gang_of(id)?;
        let here = self.actor(id).pos;
        let player = self.player().pos;
        let same = here.level == player.level;
        let far = here.distance(player);
        let leads = id == self.gangs[g].leader;
        if let Some(spent) = self.stands_its_ground(id, g, events) {
            return Some(spent);
        }
        match (self.gangs[g].band, self.standing(g)) {
            (Band::Scavenger, Standing::Unmet) => {
                return Some(self.scavenger_prowls(id, g, events));
            }
            (Band::Cult, Standing::Foes) => return self.cult_rite(id, g, events),
            _ => {}
        }
        match self.standing(g) {
            Standing::Foes => None,
            Standing::Routed => {
                // Out of sight and well away, they are gone up.
                if !same || (far > 12 && !self.is_visible(here)) {
                    self.expedition_escape(g);
                    self.procession_escape(g);
                    self.actors[id.0 as usize].alive = false;
                    if self.gang_alive(g).is_empty() && same {
                        let voice = self.voice(g);
                        let line = pick(&mut self.play_rng, &voice.gone);
                        events.push(Event::Message(self.slots(g, &line)));
                    }
                    return Some(cost::WAIT);
                }
                self.actors[id.0 as usize].mind.state = State::Fleeing;
                None
            }
            Standing::Parley => {
                if leads {
                    let near = same && far <= HAIL + 2 && self.creature_sees_player(id);
                    let gang = &mut self.gangs[g];
                    gang.waited = if near { 0 } else { gang.waited + 1 };
                    if gang.waited > PATIENCE {
                        self.unanswered(g, events);
                    }
                }
                Some(cost::WAIT)
            }
            Standing::Unmet => {
                let waits = self.gangs[g].waited;
                if waits > 0 {
                    if leads {
                        self.gangs[g].waited -= 1;
                    }
                } else if same
                    && far <= HAIL
                    && !self.player().health.is_down()
                    && self.creature_sees_player(id)
                {
                    self.meet(g, events);
                    return Some(cost::WAIT);
                }
                Some(self.gang_work(id, g, events))
            }
            Standing::Truce | Standing::Friends => Some(self.gang_work(id, g, events)),
        }
    }

    /// No answer came: a toll unpaid is a fight, anything else is let be.
    fn unanswered(&mut self, g: usize, events: &mut Vec<Event>) {
        match self.gangs[g].mood {
            Some(Mood::Greedy) => {
                let seen = self
                    .gang_alive(g)
                    .iter()
                    .any(|m| self.is_visible(self.actor(*m).pos));
                if seen {
                    self.say(g, &self.voice(g).walked_off, events);
                }
                self.make_foes(g, events);
            }
            Some(Mood::Desperate) => {
                self.gangs[g].standing = Standing::Truce;
            }
            _ => {
                self.gangs[g].standing = Standing::Unmet;
                self.gangs[g].waited = COOL;
            }
        }
        if self.talking == Some(g) {
            self.talking = None;
        }
    }

    /// The gang's own business: to its tomb, the lid off, and out.
    fn gang_work(&mut self, id: ActorId, g: usize, events: &mut Vec<Event>) -> u32 {
        if let Some(spent) = self.procession_step(g, id, events) {
            return spent;
        }
        if let Some(spent) = self.expedition_step(g, id, events) {
            return spent;
        }
        if let Some(spent) = self.guest_step(id, g, events) {
            return spent;
        }
        match self.gangs[g].band {
            Band::Looters => {}
            Band::Cult => return self.cult_keeps(id, g, events),
            Band::Scavenger => return cost::WAIT,
        }
        let here = self.actor(id).pos;
        let leader = self.gangs[g].leader;
        if id != leader {
            let lead = self.actor(leader).pos;
            return if self.actor(leader).alive && here.distance(lead) > 2 {
                self.walk_creature_toward(id, lead, events)
            } else {
                cost::WAIT
            };
        }
        let Some(goal) = self.gangs[g].goal else {
            // With nothing to show for the day, they look about again
            // now and then for a lid they can get at.
            if self.gangs[g].haul == 0 {
                self.gangs[g].work += 1;
                if self.gangs[g].work.is_multiple_of(LINGER) {
                    self.gangs[g].goal = self.tomb_for(here);
                    self.gangs[g].work = 0;
                }
                return cost::WAIT;
            }
            // Done here: back to where they came in, and up.
            let home = self.gangs[g].home;
            if here.distance(home) > 1 {
                return self.walk_creature_toward(id, home, events);
            }
            // They rest a while by the way out before they take it.
            self.gangs[g].work += 1;
            let unseen = self
                .gang_alive(g)
                .iter()
                .all(|m| !self.is_visible(self.actor(*m).pos));
            if unseen && self.gangs[g].work > LINGER {
                for m in self.gang_alive(g) {
                    self.actors[m.0 as usize].alive = false;
                }
                if self.talking == Some(g) {
                    self.talking = None;
                }
            }
            return cost::WAIT;
        };
        let at = self.structure(goal).pos;
        // Somebody got there first, or it is gone.
        if self.structure(goal).gone || self.structure(goal).burial.is_none() {
            self.gangs[g].goal = self.tomb_for(here);
            self.gangs[g].work = 0;
            return cost::WAIT;
        }
        if here.distance(at) > 1 {
            let spent = self.walk_creature_toward(id, at, events);
            // Hemmed in by its own: the leader changes places with one
            // of them who has a way on.
            if self.actors[id.0 as usize].pos == here {
                let level = here.level;
                let way = self.gang_alive(g).into_iter().find(|m| {
                    let p = self.actor(*m).pos;
                    *m != id
                        && p.is_adjacent(here)
                        && crate::path::first_step(
                            (p.x, p.y),
                            (at.x, at.y),
                            crate::ai::PATH_LIMIT,
                            |x, y| {
                                let cell = GridPos::new(level, x, y);
                                self.creature_can_enter(cell)
                                    || (self.door_to_open(cell).is_some()
                                        && self.actor_at(cell).is_none())
                            },
                        )
                        .is_some()
                });
                if let Some(m) = way {
                    let there = self.actor(m).pos;
                    self.actors[m.0 as usize].pos = here;
                    self.actors[id.0 as usize].pos = there;
                    events.push(Event::ActorMoved {
                        actor: id,
                        from: here,
                        to: there,
                    });
                    return spent;
                }
            }
            // No way to it: after a while they settle on another.
            let gang = &mut self.gangs[g];
            gang.stuck = if self.actors[id.0 as usize].pos == here {
                gang.stuck + 1
            } else {
                0
            };
            if gang.stuck > STUCK {
                gang.stuck = 0;
                // Somebody standing in the way is waited for; a way
                // that is not there is not.
                let level = here.level;
                let way = crate::path::first_step(
                    (here.x, here.y),
                    (at.x, at.y),
                    crate::ai::PATH_LIMIT,
                    |x, y| {
                        let cell = GridPos::new(level, x, y);
                        self.is_passable(cell) || self.door_to_open(cell).is_some()
                    },
                );
                if way.is_none() {
                    self.gangs[g].given_up.push(goal);
                    self.gangs[g].goal = None;
                    let next = self.tomb_for(here);
                    self.gangs[g].goal = next;
                }
            }
            return spent;
        }
        let hands = self.compact_help(g, goal);
        self.gangs[g].work += 1 + hands;
        let work = self.gangs[g].work;
        let seen = self.is_visible(here);
        if (1..=1 + hands).any(|n| (work - n).is_multiple_of(8)) {
            self.make_noise(here, 5, Sound::CrowbarPry, id, false, events);
            if !seen && work == 1 + hands && here.level == self.player().pos.level {
                let voice = self.voice(g);
                let line = pick(&mut self.play_rng, &voice.at_work);
                let dir = self.dir_from_player(at);
                events.push(Event::Message(line.replace("{dir}", &dir)));
            }
        }
        if work >= WORK_TURNS {
            self.plunder(g, goal, events);
        }
        cost::WAIT
    }

    /// Resolve a single attempt after the last turn at the lid. A failed
    /// crew cannot come back for another roll at the same burial.
    pub(crate) fn plunder(&mut self, g: usize, tomb: StructureId, events: &mut Vec<Event>) {
        if self.compact_plunder(g, tomb, events) {
            return;
        }
        let at = self.structure(tomb).pos;
        let Some(burial) = self.structure(tomb).burial else {
            return;
        };
        let outcome = self.raid_outcome();
        let gang = &mut self.gangs[g];
        gang.goal = None;
        gang.work = 0;
        gang.stuck = 0;
        gang.told = false;
        let leader = gang.leader;
        let sound = match outcome {
            Outcome::Fail => {
                gang.given_up.push(tomb);
                let here = self.actor(leader).pos;
                let spike = Find {
                    count: 1,
                    ..Find::plain(ItemKind::Spikes)
                };
                self.put(spike, crate::entity::ItemLocation::Ground(here));
                if !self.procession_member(leader) {
                    if let Some(next) = self.tomb_for(here) {
                        self.gangs[g].goal = Some(next);
                    } else {
                        self.send_off(g);
                    }
                }
                Sound::CrowbarPry
            }
            Outcome::Partial | Outcome::Full => {
                let st = &mut self.structures[tomb.0 as usize];
                st.state = OpenState::Open;
                if outcome == Outcome::Full {
                    st.burial = Some(crate::loot::Burial {
                        lying: Some(Lying::Robbed),
                        state: TombState::Plundered,
                        ..burial
                    });
                    self.unseal(tomb, &mut Vec::new(), false);
                } else {
                    // The remainder replaces the unopened burial. It must
                    // never roll a second time when the looter rummages.
                    st.burial = None;
                }
                let worth =
                    self.play_rng.range(50, 150) as u32 * self.reckoned_at(burial, at) / 100;
                let took = if outcome == Outcome::Partial {
                    let worth = worth.max(1);
                    let took = worth * crate::raids::rules().partial_percent / 100;
                    self.stock(tomb, crate::loot::coins((worth - took) as i32));
                    took
                } else {
                    worth
                };
                self.gangs[g].haul += took;
                Sound::StoneLid
            }
        };
        self.record_live_raid(g, at, outcome);
        let before = events.len();
        self.make_noise(at, 6, sound, leader, false, events);
        if at.level == self.player().pos.level
            && events[before..]
                .iter()
                .any(|e| matches!(e, Event::Heard(_) | Event::Sound { .. }))
        {
            let voice = self.voice(g);
            let lines = match outcome {
                Outcome::Fail => &voice.work_failed,
                Outcome::Partial => &voice.work_partial,
                Outcome::Full => &voice.work_done,
            };
            let line = pick(&mut self.play_rng, lines);
            let dir = self.dir_from_player(at);
            events.push(Event::Message(line.replace("{dir}", &dir)));
        }
    }

    // ---- talk ----------------------------------------------------------

    /// The gang the looter is speaking with, while it is near enough to
    /// be spoken with.
    pub fn parley(&self) -> Option<ParleyView> {
        if let Some(view) = self.dead_view() {
            return Some(view);
        }
        let g = self.talking?;
        let gang = &self.gangs[g];
        if matches!(
            gang.standing,
            Standing::Foes | Standing::Routed | Standing::Unmet
        ) {
            return None;
        }
        let here = self.player().pos;
        let alive = self.gang_alive(g);
        let near = alive.iter().any(|m| {
            let p = self.actor(*m).pos;
            p.level == here.level && p.distance(here) <= HAIL + 2
        });
        if !near {
            return None;
        }
        let mood = match (gang.read, gang.mood) {
            (true, Some(mood)) => {
                if self.player().character.skill(Skill::Empathy) >= 4 {
                    format!("They are {}. Morale {MORALE}.", mood.name())
                } else {
                    format!("They are {}.", mood.name())
                }
            }
            _ => "You cannot read them.".to_string(),
        };
        let standing = match gang.standing {
            Standing::Truce => "  They let you be.",
            Standing::Friends => "  They count you a friend.",
            _ => "",
        };
        if gang.band != Band::Looters {
            return Some(self.band_view(g, alive.len(), &mood, standing));
        }
        let mut about = format!(
            "{} of them, with a light of their own. {mood}{standing}",
            alive.len()
        );
        if let Some(destination) = self
            .expedition_destination(g)
            .or_else(|| self.procession_destination(g))
        {
            about.push(' ');
            about.push_str(&destination);
        }
        if let Some(line) = self.compact_caption(g).or_else(|| self.claim_caption(g)) {
            about.push(' ');
            about.push_str(&line);
        }
        Some(ParleyView {
            gang: g,
            title: format!("{} of {}", gang.leader_name, gang.name),
            about,
            means: format!(
                "Your purse: {} silver   Among the gangs you are {}",
                crate::camp::silver(self.purse()),
                match self.repute {
                    i32::MIN..=-2 => "a robber of the living",
                    -1 => "not to be trusted",
                    0 => "nobody yet",
                    1 => "known to keep a bargain",
                    _ => "a friend to anyone with a spade",
                }
            ),
        })
    }

    /// What can be tried with the gang in front of the looter.
    pub fn parley_offers(&self) -> Vec<ParleyOffer> {
        if self.dead_view().is_some() {
            return self.dead_offers();
        }
        let Some(view) = self.parley() else {
            return Vec::new();
        };
        let gang = &self.gangs[view.gang];
        if gang.band == Band::Scavenger {
            return self.scavenger_offers(view.gang);
        }
        let c = &self.player().character;
        let purse = self.purse() / 10;
        let offer = |approach, label: String, note: String, live| ParleyOffer {
            approach,
            label,
            note,
            live,
        };
        let pay = |what: &str| {
            offer(
                Approach::Pay,
                format!("{what}: {} silver", gang.demand),
                if purse >= gang.demand {
                    "A bargain kept is remembered.".into()
                } else {
                    "You do not carry that much.".into()
                },
                purse >= gang.demand,
            )
        };
        let threaten = offer(
            Approach::Threaten,
            "Threaten them".into(),
            format!(
                "Empathy {} against their nerve. It ends in their going or in steel.",
                c.skill(Skill::Empathy)
            ),
            true,
        );
        let news = offer(
            Approach::News,
            "Ask what they have seen".into(),
            if gang.told {
                "They have said what they had to say.".into()
            } else {
                String::new()
            },
            !gang.told,
        );
        match (gang.standing, gang.mood) {
            (Standing::Parley, Some(Mood::Wary)) => vec![
                offer(
                    Approach::Talk,
                    "Answer them fairly".into(),
                    format!(
                        "Empathy {} at Standard. Fail, and it will cost silver.",
                        c.skill(Skill::Empathy)
                    ),
                    true,
                ),
                pay("Smooth it over"),
                threaten,
                offer(
                    Approach::Leave,
                    "Back away the way you came".into(),
                    "They hold the passage, and will ask again.".into(),
                    true,
                ),
            ],
            (Standing::Parley, Some(Mood::Greedy)) => vec![
                pay(if gang.band == Band::Cult {
                    "Make the offering"
                } else {
                    "Pay the toll"
                }),
                offer(
                    Approach::Yield,
                    "Hand over everything".into(),
                    "Your purse and all you have dug up. They let you by.".into(),
                    gang.band == Band::Looters,
                ),
                offer(
                    Approach::Haggle,
                    "Haggle".into(),
                    if gang.haggled {
                        "The sum has been talked over once already.".into()
                    } else {
                        format!("Bargain {} against the leader's.", c.skill(Skill::Bargain))
                    },
                    !gang.haggled,
                ),
                offer(
                    Approach::Refuse,
                    "Refuse".into(),
                    "Steel decides.".into(),
                    true,
                ),
                threaten,
            ],
            (Standing::Parley, Some(Mood::Desperate)) => vec![
                offer(
                    Approach::Help,
                    format!("See to {}", gang.hurt_name),
                    format!(
                        "Healing {} at Standard. They will not forget it.",
                        c.skill(Skill::Healing)
                    ),
                    true,
                ),
                offer(
                    Approach::Leave,
                    "Leave them to it".into(),
                    String::new(),
                    true,
                ),
            ],
            (Standing::Truce | Standing::Friends, _) => {
                let mut rows = vec![news];
                if gang.band == Band::Looters {
                    rows.extend(self.claim_offers(view.gang));
                    rows.extend(self.compact_offers(view.gang));
                }
                if gang.band == Band::Cult {
                    rows.extend(self.cult_trade(view.gang));
                }
                let aside = self.hailed.is_some_and(|m| self.can_pass(view.gang, m));
                rows.push(offer(
                    Approach::Leave,
                    "Go your way".into(),
                    if aside {
                        "They stand aside to let you by.".into()
                    } else {
                        String::new()
                    },
                    true,
                ));
                rows
            }
            _ => Vec::new(),
        }
    }

    /// The looter walks up to one of a gang to speak.
    pub(crate) fn hail(&mut self, id: ActorId, events: &mut Vec<Event>) -> bool {
        let Some(g) = self.gang_of(id) else {
            return false;
        };
        match self.standing(g) {
            Standing::Foes | Standing::Routed => false,
            Standing::Unmet => {
                self.gangs[g].waited = 0;
                self.meet(g, events);
                true
            }
            Standing::Parley | Standing::Truce | Standing::Friends => {
                self.hailed = Some(id);
                self.talking = Some(g);
                self.talking_dead = None;
                events.push(Event::Parley);
                self.crew_says(g, events, true);
                true
            }
        }
    }

    /// Whether one of a gang at peace stands beside the looter, to step
    /// aside for them.
    fn can_pass(&self, g: usize, m: ActorId) -> bool {
        matches!(self.standing(g), Standing::Truce | Standing::Friends)
            && self.gang_of(m) == Some(g)
            && self.actor(m).alive
            && self.actor(m).pos.is_adjacent(self.player().pos)
            && !self.in_pit()
    }

    /// One thing tried with the gang in front of the looter.
    pub(crate) fn player_parley(&mut self, approach: Approach, events: &mut Vec<Event>) -> u32 {
        if let Some(spent) = self.dead_parley(approach, events) {
            return spent;
        }
        // Quarter can be asked with steel already out.
        if approach == Approach::Yield && self.talking.is_none() {
            return self.yield_in_a_fight(events);
        }
        let live = self
            .parley_offers()
            .into_iter()
            .any(|o| o.approach == approach && o.live);
        let Some(g) = self.talking.filter(|_| live) else {
            events.push(Event::Message("There is nobody to say that to.".into()));
            return cost::FREE;
        };
        let p = self.voice(g);
        let character = self.player().character.clone();
        let here = self.player().pos;
        // A word for a word: the leader's against the looter's, kinder
        // to those the gangs speak well of.
        let target = LEADER_TARGET - self.crew_reaction(g);
        match approach {
            Approach::BuyClaim(..) | Approach::ContestClaim(..) => {
                return self.negotiate_claim(g, approach, events);
            }
            Approach::Compact(..) | Approach::BargainCompact(..) => {
                self.make_compact(g, matches!(approach, Approach::BargainCompact(..)), events);
            }
            Approach::Talk => {
                let result = check::check(
                    &mut self.play_rng,
                    &character,
                    Skill::Empathy,
                    Difficulty::Standard,
                    Vec::new(),
                );
                let won = result.success;
                events.push(Event::Check(result));
                if won {
                    self.say(g, &p.calmed, events);
                    self.gangs[g].standing = Standing::Truce;
                } else {
                    let purse = self.purse() / 10;
                    let gang = &mut self.gangs[g];
                    gang.mood = Some(Mood::Greedy);
                    gang.demand = (purse / 3).clamp(TOLL_MIN, TOLL_MAX);
                    self.say(g, &p.soured, events);
                }
            }
            Approach::Pay => {
                let sum = self.gangs[g].demand * 10;
                if self.purse() < sum {
                    self.say(g, &p.cannot_pay, events);
                    return cost::FREE;
                }
                // Out of the purse, not out of what the fence holds.
                let banked = std::mem::take(&mut self.camp.banked);
                self.pay(sum, events);
                self.camp.banked = banked;
                self.gangs[g].haul += sum / 10;
                self.gangs[g].standing = Standing::Truce;
                self.shift_regard(g, 1);
                self.crew_paid(g, events);
                self.say(g, &p.paid, events);
                events.push(Event::Paid);
            }
            Approach::Haggle => {
                let result = check::check_against(
                    &mut self.play_rng,
                    &character,
                    Skill::Bargain,
                    target,
                    Vec::new(),
                );
                let won = result.success;
                events.push(Event::Check(result));
                self.gangs[g].haggled = true;
                if won {
                    let gang = &mut self.gangs[g];
                    gang.demand = (gang.demand / 2).max(1);
                    self.say(g, &p.haggled, events);
                } else {
                    self.say(g, &p.haggle_failed, events);
                }
            }
            Approach::Refuse => {
                self.say(g, &p.refused, events);
                self.make_foes(g, events);
            }
            Approach::Threaten => {
                // One against several is a hard thing to make sound true.
                let odds = self.gang_alive(g).len() as i32 / 2;
                let result = check::check_against(
                    &mut self.play_rng,
                    &character,
                    Skill::Empathy,
                    target + odds,
                    Vec::new(),
                );
                let won = result.success;
                events.push(Event::Check(result));
                self.shift_regard(g, -1);
                self.crew_threatened(g, events);
                if won {
                    self.say(g, &p.threatened_off, events);
                    self.send_off(g);
                } else {
                    self.say(g, &p.threat_failed, events);
                    self.make_foes(g, events);
                }
            }
            Approach::Help => {
                let result = check::check(
                    &mut self.play_rng,
                    &character,
                    Skill::Healing,
                    Difficulty::Standard,
                    Vec::new(),
                );
                let won = result.success;
                events.push(Event::Check(result));
                self.crew_healed(g, won, events);
                if won {
                    self.say(g, &p.helped, events);
                    self.gangs[g].standing = Standing::Friends;
                    self.shift_regard(g, 2);
                    let thanks = self.play_rng.range(10, 30) as u32 * 10;
                    self.earn(thanks, events);
                } else {
                    self.say(g, &p.help_failed, events);
                    self.gangs[g].standing = Standing::Truce;
                    self.shift_regard(g, 1);
                }
                self.crew_says(g, events, false);
                return self.talked(here, 10, events);
            }
            Approach::News => {
                self.gangs[g].told = true;
                let friends = self.standing(g) == Standing::Friends;
                match self.gangs[g].goal {
                    Some(tomb) => {
                        let dir = self.dir_from_player(self.structure(tomb).pos);
                        let line = pick(&mut self.play_rng, &p.news_goal);
                        let line = self.slots(g, &line).replace("{dir}", &dir);
                        events.push(Event::Message(line));
                    }
                    None => self.say(g, &p.news_done, events),
                }
                // A friend is told what to keep clear of as well.
                if friends {
                    let danger = self
                        .actors()
                        .filter(|(id, a)| {
                            *id != ActorId::PLAYER
                                && a.alive
                                && a.pos.level == here.level
                                && a.pos.distance(here) <= 30
                                && !self.is_visible(a.pos)
                                && self.gang_of(*id).is_none()
                        })
                        .min_by_key(|(_, a)| a.pos.distance(here))
                        .map(|(_, a)| (a.kind.name(), a.pos));
                    match danger {
                        Some((name, at)) => {
                            let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
                                "An"
                            } else {
                                "A"
                            };
                            let line = pick(&mut self.play_rng, &p.news_danger);
                            let line = self
                                .slots(g, &line)
                                .replace("{what}", &format!("{article} {name}"))
                                .replace("{dir}", &self.dir_from_player(at));
                            // A slot in the middle of a line is not a
                            // sentence's first word.
                            let line = line.replace(" heard A", " heard a").replace(" An ", " an ");
                            events.push(Event::Message(line));
                        }
                        None => self.say(g, &p.news_quiet, events),
                    }
                }
            }
            Approach::Buy(kind) => return self.cult_sells(g, kind, events),
            Approach::Sell(item) => return self.cult_buys(g, item, events),
            Approach::TakeBack => return self.scavenger_gives_back(g, events),
            Approach::Rumour => return self.scavenger_tells(g, events),
            Approach::Hire => {
                let (id, name) = (self.gangs[g].leader, self.gangs[g].leader_name.clone());
                if self.hire_scavenger(id, name, events) {
                    self.talking = None;
                }
                return self.talked(self.player().pos, 2, events);
            }
            Approach::Leave if self.gangs[g].band == Band::Scavenger => {
                let own = &self.basic_temper(&self.gangs[g].leader_name).scavenger;
                let line = pick(&mut self.play_rng, &own.let_go);
                events.push(Event::Message(self.slots(g, &line)));
                self.send_off(g);
                return cost::FREE;
            }
            // Words for the dead; nothing to a gang.
            Approach::GiveBack | Approach::KeepOne | Approach::WordsOfRest => return cost::FREE,
            Approach::Yield => {
                self.say(g, &p.yielded, events);
                self.strip_looter(g, events);
                self.make_truce(g);
            }
            Approach::Leave => {
                match (self.standing(g), self.gangs[g].mood) {
                    (Standing::Parley, Some(Mood::Desperate)) => {
                        self.say(g, &p.no_help, events);
                        self.gangs[g].standing = Standing::Truce;
                    }
                    (Standing::Parley, _) => {
                        self.gangs[g].standing = Standing::Unmet;
                        self.gangs[g].waited = COOL;
                    }
                    _ => {
                        self.say(g, &p.farewell, events);
                        // In a narrow way the one walked into stands aside.
                        if let Some(m) = self.hailed.take().filter(|m| self.can_pass(g, *m)) {
                            self.say(g, &p.stand_aside, events);
                            self.talking = None;
                            return self.swap_places(m, events);
                        }
                    }
                }
                self.talking = None;
                return cost::FREE;
            }
        }
        self.crew_says(g, events, false);
        self.talked(here, 2, events)
    }

    // ---- yielding, and the fallen --------------------------------------

    /// The gang lets the looter be, and goes back to what it came for.
    pub(crate) fn make_truce(&mut self, g: usize) {
        self.gangs[g].standing = Standing::Truce;
        if self.talking == Some(g) {
            self.talking = None;
        }
        for m in self.gang_alive(g) {
            let actor = &mut self.actors[m.0 as usize];
            actor.mind.state = State::Idle;
            actor.mind.rest = State::Idle;
            actor.grabbing = false;
        }
    }

    /// What a gang takes off a looter who yields or lies dying: every
    /// coin carried and everything dug up, worn or packed. Tools, arms
    /// and clothes are left. It goes into the gang's haul, and whoever
    /// cuts them down later finds a share of it. Its worth, in whole
    /// silver.
    pub(crate) fn strip_looter(&mut self, g: usize, events: &mut Vec<Event>) -> u32 {
        let taken: Vec<crate::entity::ItemId> = self
            .carried_items()
            .into_iter()
            .filter(|i| self.item(*i).kind.category() == crate::entity::ItemCategory::Loot)
            .collect();
        let coin = self.purse();
        let worth: u32 = taken.iter().map(|i| self.true_value(*i)).sum();
        let things = taken
            .iter()
            .filter(|i| self.item(**i).kind != ItemKind::Coins)
            .count();
        for item in taken {
            self.destroy_item(item);
        }
        self.gangs[g].haul += worth / 10;
        let line = match (coin, things) {
            (0, 0) => "They find nothing on you worth the carrying.".to_string(),
            (_, 0) => format!(
                "They take your purse: {} silver.",
                crate::camp::silver(coin)
            ),
            (0, n) => format!(
                "They take {n} {} out of your pack, worth {} silver to a fence.",
                if n == 1 { "thing" } else { "things" },
                crate::camp::silver(worth)
            ),
            (_, n) => format!(
                "They take your purse, {} silver, and {n} {} out of your pack: {} silver in all.",
                crate::camp::silver(coin),
                if n == 1 { "thing" } else { "things" },
                crate::camp::silver(worth)
            ),
        };
        events.push(Event::Message(line));
        if coin > 0 {
            events.push(Event::Paid);
        }
        worth / 10
    }

    /// The looter throws down what they hold and asks for their life,
    /// of the nearest gang at war with them that can see it. Looters
    /// take the offer unless one of theirs lies dead; a cell of the
    /// cult never does, and the dead do not hear it.
    fn yield_in_a_fight(&mut self, events: &mut Vec<Event>) -> u32 {
        let here = self.player().pos;
        let nearest = |w: &World, g: usize| {
            w.gang_alive(g)
                .into_iter()
                .filter(|m| w.actor(*m).pos.level == here.level && w.creature_sees_player(*m))
                .map(|m| w.actor(m).pos.distance(here))
                .min()
        };
        let foe = (0..self.gangs.len())
            .filter(|g| self.standing(*g) == Standing::Foes)
            .filter(|g| self.gangs[*g].band != Band::Scavenger)
            .filter_map(|g| Some((nearest(self, g)?, g)))
            .min();
        let Some((_, g)) = foe else {
            events.push(Event::Message(
                "You show your open hands. Nobody here is of a mind to take a surrender.".into(),
            ));
            return cost::FREE;
        };
        let p = self.voice(g);
        let blood = self.gang_alive(g).len() < self.gangs[g].members.len();
        if self.gangs[g].band == Band::Cult || blood {
            self.say(g, &p.no_quarter, events);
            return self.talked(here, 1, events);
        }
        self.say(g, &p.yielded, events);
        self.strip_looter(g, events);
        self.make_truce(g);
        self.talked(here, 2, events)
    }

    /// One of a gang of looters stands over the looter, who is down:
    /// the gang takes what there is and leaves the rest to the dark.
    /// False when it is not theirs to do, and the blow falls.
    pub(crate) fn rob_the_fallen(&mut self, id: ActorId, events: &mut Vec<Event>) -> bool {
        let Some(g) = self.gang_of(id) else {
            return false;
        };
        if self.gangs[g].band != Band::Looters || self.standing(g) != Standing::Foes {
            return false;
        }
        self.say(g, &self.voice(g).stripped, events);
        self.strip_looter(g, events);
        self.make_truce(g);
        true
    }

    /// Talk takes time and carries.
    pub(crate) fn talked(&mut self, at: GridPos, turns: u32, events: &mut Vec<Event>) -> u32 {
        self.make_noise(at, TALK_LOUD, Sound::Step, ActorId::PLAYER, true, events);
        turns * cost::WAIT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::loot::{Burial, Rank};

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn hall() -> World {
        let rows: &[&str] = &[
            "##############################",
            "#............................#",
            "#@...........................#",
            "#............................#",
            "##############################",
        ];
        let mut w = World::from_rows(rows, Background::Thief, 5);
        w.no_wandering = true;
        w
    }

    /// A hall with a gang of four at its far end, in the mood given.
    fn met(mood: Mood) -> (World, usize) {
        let mut w = hall();
        let g = w.spawn_gang(at(20, 2), 4).expect("room for a gang");
        w.gangs[g].mood = Some(mood);
        w.gangs[g].goal = None;
        w.player_mut().pos = at(14, 2);
        // Thirty silver in the purse.
        let purse = w.purse();
        w.earn(300 - purse.min(300), &mut Vec::new());
        w.refresh_sight();
        (w, g)
    }

    fn said(events: &[Event], lines: &[String], w: &World, g: usize) -> bool {
        events.iter().any(|e| match e {
            Event::Message(m) => lines.iter().any(|l| {
                let l = w.slots(g, l);
                m.eq_ignore_ascii_case(&l)
            }),
            _ => false,
        })
    }

    /// Sets the looter's skill so that a check cannot fail, or cannot
    /// succeed.
    fn sure(w: &mut World, skill: Skill, good: bool) {
        let c = &mut w.player_mut().character;
        let budget = 100_000;
        if good {
            c.set_attribute(skill.attribute(), 5, budget);
            c.set_skill(skill, 6, budget);
        } else {
            c.set_skill(skill, 0, budget);
            c.set_attribute(skill.attribute(), 1, budget);
        }
        // And dice to match: two sixes, or a two and a one.
        let want = if good { (6, 6) } else { (2, 1) };
        let seed = (0..100_000u64)
            .find(|seed| {
                let mut rng = crate::rng::Rng::new(*seed);
                (rng.range(1, 6), rng.range(1, 6)) == want
            })
            .expect("some seed rolls that");
        w.play_rng = crate::rng::Rng::new(seed);
    }

    #[test]
    fn the_mood_table_adds_up_and_reputation_moves_it() {
        let count = |repute: i32, mood: Mood| {
            (1..=100)
                .filter(|r| Mood::from_roll((r + repute * REPUTE_SHIFT).clamp(1, 100)) == mood)
                .count()
        };
        assert_eq!(count(0, Mood::Wary), 40);
        assert_eq!(count(0, Mood::Greedy), 25);
        assert_eq!(count(0, Mood::Friendly), 15);
        assert_eq!(count(0, Mood::Hostile), 15);
        assert_eq!(count(0, Mood::Desperate), 5);
        // A robber meets blades; a friend of diggers meets friends.
        assert!(count(-3, Mood::Hostile) > 40);
        assert_eq!(count(3, Mood::Hostile), 0);
        assert!(count(3, Mood::Friendly) > 40);
    }

    #[test]
    fn a_gang_hails_the_looter_it_sees_and_waits_for_an_answer() {
        let (mut w, g) = met(Mood::Wary);
        let events = w.perform(Action::Wait);
        assert!(events.contains(&Event::Parley));
        assert!(said(&events, &w.voice(g).open.wary, &w, g));
        assert_eq!(w.gangs[g].standing, Standing::Parley);
        assert_eq!(w.gangs[g].demand, BRIBE_EACH * 4);
        let view = w.parley().expect("someone to talk to");
        assert!(view.title.contains(&w.gangs[g].leader_name));
        let labels: Vec<Approach> = w.parley_offers().iter().map(|o| o.approach).collect();
        assert_eq!(
            labels,
            [
                Approach::Talk,
                Approach::Pay,
                Approach::Threaten,
                Approach::Leave
            ]
        );
        // They stand where they are while they wait.
        let before: Vec<GridPos> = w.gang_alive(g).iter().map(|m| w.actor(*m).pos).collect();
        w.perform(Action::Wait);
        let after: Vec<GridPos> = w.gang_alive(g).iter().map(|m| w.actor(*m).pos).collect();
        assert_eq!(before, after);
    }

    #[test]
    fn a_fair_answer_keeps_it_at_talk_and_a_poor_one_costs_silver() {
        let (mut w, g) = met(Mood::Wary);
        w.perform(Action::Wait);
        sure(&mut w, Skill::Empathy, true);
        let events = w.perform(Action::Parley(Approach::Talk));
        assert!(said(&events, &w.voice(g).calmed, &w, g));
        assert_eq!(w.gangs[g].standing, Standing::Truce);
        // Under a truce they tell where they are bound, once.
        assert!(w
            .parley_offers()
            .iter()
            .any(|o| o.approach == Approach::News && o.live));
        w.perform(Action::Parley(Approach::News));
        assert!(!w
            .parley_offers()
            .iter()
            .any(|o| o.approach == Approach::News && o.live));

        let (mut w, g) = met(Mood::Wary);
        w.perform(Action::Wait);
        sure(&mut w, Skill::Empathy, false);
        let events = w.perform(Action::Parley(Approach::Talk));
        assert!(said(&events, &w.voice(g).soured, &w, g));
        assert_eq!(w.gangs[g].mood, Some(Mood::Greedy));
        assert_eq!(w.gangs[g].standing, Standing::Parley);
        assert!(w.gangs[g].demand >= TOLL_MIN);
    }

    #[test]
    fn a_toll_can_be_haggled_once_paid_or_refused() {
        let (mut w, g) = met(Mood::Greedy);
        w.perform(Action::Wait);
        // A third of the purse is the toll.
        assert_eq!(w.gangs[g].demand, 10);
        sure(&mut w, Skill::Bargain, true);
        let events = w.perform(Action::Parley(Approach::Haggle));
        assert_eq!(w.gangs[g].demand, 5);
        assert!(events.iter().any(|e| matches!(e, Event::Check(_))));
        assert!(!w
            .parley_offers()
            .iter()
            .any(|o| o.approach == Approach::Haggle && o.live));
        let purse = w.purse();
        let events = w.perform(Action::Parley(Approach::Pay));
        assert!(events.contains(&Event::Paid));
        assert_eq!(w.purse(), purse - 50);
        assert_eq!(w.gangs[g].standing, Standing::Truce);
        assert_eq!(w.repute(), 1, "a bargain kept is remembered");
        // They do not touch the looter now, however close.
        w.player_mut().pos = at(19, 2);
        for _ in 0..20 {
            w.perform(Action::Wait);
        }
        assert_eq!(w.player().health.wound_points(), 0);

        let (mut w, g) = met(Mood::Greedy);
        w.perform(Action::Wait);
        let events = w.perform(Action::Parley(Approach::Refuse));
        assert!(said(&events, &w.voice(g).refused, &w, g));
        assert_eq!(w.gangs[g].standing, Standing::Foes);
        assert!(w
            .gang_alive(g)
            .iter()
            .all(|m| w.actor(*m).mind.state == State::Hunting));
    }

    #[test]
    fn a_toll_left_unanswered_is_a_fight_and_a_question_is_asked_again() {
        let (mut w, g) = met(Mood::Greedy);
        w.perform(Action::Wait);
        w.player_mut().pos = at(2, 2);
        for _ in 0..PATIENCE + 2 {
            w.perform(Action::Wait);
        }
        assert_eq!(w.gangs[g].standing, Standing::Foes);

        let (mut w, g) = met(Mood::Wary);
        w.perform(Action::Wait);
        w.perform(Action::Parley(Approach::Leave));
        assert_eq!(w.gangs[g].standing, Standing::Unmet);
        assert!(w.parley().is_none());
        let mut asked = 0;
        for _ in 0..COOL + 3 {
            asked += w.perform(Action::Wait).contains(&Event::Parley) as u32;
        }
        assert_eq!(asked, 1, "they ask again, once, when they have cooled");
        assert_eq!(w.gangs[g].mood, Some(Mood::Wary), "in the same mood");
    }

    #[test]
    fn a_threat_sends_them_off_or_starts_the_fight_and_is_remembered() {
        let (mut w, g) = met(Mood::Wary);
        w.perform(Action::Wait);
        sure(&mut w, Skill::Empathy, true);
        let events = w.perform(Action::Parley(Approach::Threaten));
        assert!(said(&events, &w.voice(g).threatened_off, &w, g));
        assert_eq!(w.gangs[g].standing, Standing::Routed);
        assert_eq!(w.repute(), -1);
        // They go, and do not come back.
        let near = |w: &World| {
            w.gang_alive(g)
                .iter()
                .map(|m| w.actor(*m).pos.distance(w.player().pos))
                .min()
        };
        let was = near(&w).unwrap();
        for _ in 0..6 {
            w.perform(Action::Wait);
        }
        assert!(near(&w).is_none_or(|d| d > was));

        let (mut w, g) = met(Mood::Wary);
        w.perform(Action::Wait);
        sure(&mut w, Skill::Empathy, false);
        w.perform(Action::Parley(Approach::Threaten));
        assert_eq!(w.gangs[g].standing, Standing::Foes);
    }

    #[test]
    fn helping_the_desperate_makes_a_lasting_friend() {
        let (mut w, g) = met(Mood::Desperate);
        let events = w.perform(Action::Wait);
        assert!(said(&events, &w.voice(g).open.desperate, &w, g));
        sure(&mut w, Skill::Healing, true);
        let purse = w.purse();
        let turn = w.turn();
        let events = w.perform(Action::Parley(Approach::Help));
        assert!(said(&events, &w.voice(g).helped, &w, g));
        assert_eq!(w.gangs[g].standing, Standing::Friends);
        assert_eq!(w.repute(), 2);
        assert!(w.purse() > purse);
        assert_eq!(w.turn(), turn + 10, "binding a wound takes ten turns");
    }

    #[test]
    fn the_hostile_come_at_once_and_take_the_unwary_by_surprise() {
        let (mut w, g) = met(Mood::Hostile);
        // In the dark the looter has not seen them; they have a lantern.
        assert!(!w.is_visible(at(20, 2)) || w.sight().brightness(at(20, 2)) > 0);
        let events = w.perform(Action::Wait);
        assert!(!events.contains(&Event::Parley));
        assert_eq!(w.gangs[g].standing, Standing::Foes);
        assert!(w.parley().is_none());
    }

    #[test]
    fn striking_those_at_truce_is_betrayal_and_the_next_gang_knows() {
        let (mut w, g) = met(Mood::Friendly);
        w.perform(Action::Wait);
        assert_eq!(w.gangs[g].standing, Standing::Friends);
        let victim = w.gang_alive(g)[1];
        w.player_mut().pos = w.actor(victim).pos.offset(-1, 0);
        if w.actor_at(w.player().pos)
            .is_some_and(|a| a != ActorId::PLAYER)
        {
            w.player_mut().pos = w.actor(victim).pos.offset(0, -1);
        }
        w.refresh_sight();
        let mut events = Vec::new();
        w.player_attack(victim, crate::fight::Blow::Strike, &mut events);
        assert!(said(&events, &w.voice(g).betrayed, &w, g));
        // At war, or already broken by the blow.
        assert!(matches!(
            w.gangs[g].standing,
            Standing::Foes | Standing::Routed
        ));
        assert!(w.repute() <= -2);
    }

    /// Everything of worth the looter carries, coin and finds.
    fn carried_loot(w: &World) -> usize {
        w.carried_items()
            .into_iter()
            .filter(|i| w.item(*i).kind.category() == crate::entity::ItemCategory::Loot)
            .count()
    }

    fn struck_at(events: &[Event]) -> bool {
        events.iter().any(|e| matches!(e, Event::Attack(_)))
    }

    #[test]
    fn looters_rob_a_fallen_looter_and_do_not_strike_them() {
        let (mut w, g) = met(Mood::Hostile);
        w.make_foes(g, &mut Vec::new());
        w.hand(Find::plain(ItemKind::Gem), &mut Vec::new());
        let worth = w.purse() / 10
            + w.carried_items()
                .into_iter()
                .filter(|i| w.item(*i).kind == ItemKind::Gem)
                .map(|i| w.true_value(i))
                .sum::<u32>()
                / 10;
        let haul = w.gangs[g].haul;
        // Down, with a long count, so that only they can end it.
        w.player_mut().health.dying = Some(200);
        let mut all = Vec::new();
        for _ in 0..40 {
            all.extend(w.perform(Action::Wait));
            if w.gangs[g].standing != Standing::Foes {
                break;
            }
        }
        assert_eq!(w.gangs[g].standing, Standing::Truce);
        assert!(said(&all, &w.voice(g).stripped, &w, g));
        assert!(!struck_at(&all), "nobody hacks at a body");
        assert!(w.player().health.wounds.is_empty());
        assert_eq!(w.purse(), 0);
        assert_eq!(carried_loot(&w), 0);
        assert!(w.gangs[g].haul >= haul + worth - 1, "it is in their haul");
        // And they leave the looter to live or die of it.
        let mut after = Vec::new();
        for _ in 0..20 {
            after.extend(w.perform(Action::Wait));
        }
        assert!(!struck_at(&after));
        assert!(w.death().is_none());
    }

    #[test]
    fn a_looter_can_yield_in_a_fight_and_is_stripped_and_let_go() {
        let (mut w, g) = met(Mood::Hostile);
        w.make_foes(g, &mut Vec::new());
        w.hand(Find::plain(ItemKind::Gem), &mut Vec::new());
        let tools = w.carried_items().len() - carried_loot(&w);
        let events = w.perform(Action::Parley(Approach::Yield));
        assert!(said(&events, &w.voice(g).yielded, &w, g));
        assert_eq!(w.gangs[g].standing, Standing::Truce);
        assert_eq!(w.purse(), 0);
        assert_eq!(carried_loot(&w), 0);
        assert_eq!(w.carried_items().len(), tools, "tools and arms are left");
        assert!(w.gangs[g].haul >= 30);
        let mut after = Vec::new();
        for _ in 0..15 {
            after.extend(w.perform(Action::Wait));
        }
        assert!(!struck_at(&after), "a surrender taken is kept");

        // With one of theirs dead there is no quarter.
        let (mut w, g) = met(Mood::Hostile);
        w.make_foes(g, &mut Vec::new());
        let victim = w.gang_alive(g)[1];
        w.actors[victim.0 as usize].alive = false;
        let purse = w.purse();
        let events = w.perform(Action::Parley(Approach::Yield));
        assert!(said(&events, &w.voice(g).no_quarter, &w, g));
        assert_eq!(w.gangs[g].standing, Standing::Foes);
        assert_eq!(w.purse(), purse);

        // With nobody to yield to, nothing happens and no time passes.
        let mut w = hall();
        let (time, purse) = (w.time(), w.purse());
        w.perform(Action::Parley(Approach::Yield));
        assert_eq!((w.time(), w.purse()), (time, purse));
    }

    #[test]
    fn a_toll_that_cannot_be_paid_can_be_answered_with_everything() {
        let (mut w, g) = met(Mood::Greedy);
        w.perform(Action::Wait);
        let offer = w
            .parley_offers()
            .into_iter()
            .find(|o| o.approach == Approach::Yield)
            .expect("offered beside the toll");
        assert!(offer.live);
        let events = w.perform(Action::Parley(Approach::Yield));
        assert!(said(&events, &w.voice(g).yielded, &w, g));
        assert_eq!(w.gangs[g].standing, Standing::Truce);
        assert_eq!(w.purse(), 0);
        assert!(w.parley().is_none());
    }

    #[test]
    fn walking_into_one_of_a_gang_at_peace_is_talk_not_a_blow() {
        let (mut w, g) = met(Mood::Friendly);
        let hail = w.perform(Action::Wait);
        let popup = |w: &World, events: &[Event]| {
            events
                .iter()
                .find_map(|e| match e {
                    Event::Dialogue(t) => w.dialogue(t),
                    _ => None,
                })
                .expect("a living crew speaks through numbered dialogue")
        };
        let first = popup(&w, &hail);
        assert_eq!(first.name, w.gangs[g].leader_name);
        assert!(first.replies.iter().any(|r| matches!(&r.next, crate::dialogue::Next::Parley(o) if o.live && o.approach == Approach::News)));
        w.perform(Action::Parley(Approach::Leave));
        assert!(w.parley().is_none());
        let leader = w.gangs[g].leader;
        w.player_mut().pos = w.actor(leader).pos.offset(-1, 0);
        w.refresh_sight();
        let pos = w.actor(leader).pos;
        let talk = (
            crate::InteractionTarget::Actor(leader),
            crate::Interaction::Talk,
        );
        assert_eq!(w.default_interaction(pos), Some(talk));
        let mut clicked = w.clone();
        let response = clicked.interact(talk.0, talk.1);
        assert_eq!(popup(&clicked, &response).name, first.name);
        let news = clicked.perform(Action::Parley(Approach::News));
        assert!(popup(&clicked, &news)
            .replies
            .iter()
            .any(|r| matches!(&r.next,
            crate::dialogue::Next::Parley(o) if !o.live && o.approach == Approach::News)));
        clicked.gangs[g].standing = Standing::Foes;
        assert!(!clicked.can_hail(leader));
        assert!(!clicked.interactions_at(pos).contains(&talk));
        let events = w.perform(Action::Move(Dir8::E));
        assert!(events.contains(&Event::Parley));
        assert_eq!(popup(&w, &events).name, first.name);
        assert_eq!(w.actor(leader).hits_taken, 0);
        assert_eq!(w.gangs[g].standing, Standing::Friends);
    }

    #[test]
    fn a_gang_breaks_as_one_and_goes_in_good_order() {
        let mut broke = 0;
        for seed in 0..40 {
            let (mut w, g) = met(Mood::Greedy);
            w.play_rng = crate::rng::Rng::new(seed);
            w.perform(Action::Wait);
            w.perform(Action::Parley(Approach::Refuse));
            let victim = w.gang_alive(g)[1];
            w.gang_morale(victim, false, true, &mut Vec::new());
            if w.gangs[g].standing == Standing::Routed {
                broke += 1;
                assert!(w
                    .gang_alive(g)
                    .iter()
                    .all(|m| w.actor(*m).mind.state == State::Fleeing));
                assert_eq!(w.repute(), -1, "they remember who did it");
            }
        }
        // Two dice over seven: fifteen times in thirty-six.
        assert!((8..=26).contains(&broke), "{broke} of 40 broke");
    }

    #[test]
    fn a_gang_at_peace_stands_aside_in_a_narrow_way() {
        let rows: &[&str] = &[
            "##############################",
            "##############################",
            "#@...........................#",
            "##############################",
            "##############################",
        ];
        let mut w = World::from_rows(rows, Background::Thief, 5);
        w.no_wandering = true;
        let g = w.spawn_gang(at(6, 2), 2).expect("room for a gang");
        w.gangs[g].mood = Some(Mood::Friendly);
        w.gangs[g].standing = Standing::Truce;
        w.gangs[g].goal = None;
        let first = w
            .gang_alive(g)
            .into_iter()
            .min_by_key(|m| w.actor(*m).pos.x)
            .expect("one of them");
        let theirs = w.actor(first).pos;
        w.player_mut().pos = theirs.offset(-1, 0);
        w.refresh_sight();
        let events = w.perform(Action::Move(Dir8::E));
        assert!(
            events.contains(&Event::Parley),
            "walking into one is a word"
        );
        let leave = w
            .parley_offers()
            .into_iter()
            .find(|o| o.approach == Approach::Leave)
            .expect("a way to go on");
        assert!(leave.note.contains("stand aside"), "{}", leave.note);
        let events = w.perform(Action::Parley(Approach::Leave));
        assert!(said(&events, &w.voice(g).stand_aside, &w, g));
        assert_eq!(w.player().pos, theirs, "the looter is past");
        assert_eq!(w.actor(first).pos, theirs.offset(-1, 0));
        assert!(w.parley().is_none());
    }

    #[test]
    fn a_gang_left_alone_opens_its_tomb_and_leaves_it_robbed() {
        let mut w = hall();
        let tomb = w.spawn_structure(StructureKind::Sarcophagus, at(26, 2));
        w.bury(tomb, Burial::new(Rank::Warrior, 2, TombState::SealedDry));
        let g = w.spawn_gang(at(12, 2), 3).unwrap();
        assert_eq!(w.gangs[g].goal, Some(tomb));
        // The looter stands off in the dark, unseen behind them.
        w.gangs[g].mood = Some(Mood::Friendly);
        w.gangs[g].standing = Standing::Truce;
        let leader = w.gangs[g].leader;
        let mut heard = false;
        for _ in 0..WORK_TURNS + 40 {
            let events = w.perform(Action::Wait);
            heard |= events.iter().any(|e| {
                matches!(e, Event::Heard(_))
                    || matches!(
                        e,
                        Event::Sound {
                            sound: Sound::CrowbarPry | Sound::StoneLid,
                            ..
                        }
                    )
            });
            if w.gangs[g].goal.is_none() {
                break;
            }
        }
        assert!(w.gangs[g].goal.is_none(), "the lid is off");
        assert!(heard, "and it was not done quietly");
        assert!(w.actor(leader).pos.distance(at(26, 2)) <= 1);
        let st = w.structure(tomb);
        assert_eq!(st.state, OpenState::Open);
        assert!(st.burial.is_none());
        assert!(w.gangs[g].haul >= 40);
        // Then they go back the way they came, and with them their light.
        for _ in 0..60 {
            w.perform(Action::Wait);
        }
        assert!(w.actor(leader).pos.distance(at(12, 2)) <= 2 || !w.actor(leader).alive);
    }

    #[test]
    fn a_failed_raid_leaves_the_lid_shut_and_a_partial_haul_leaves_real_coin() {
        let mut hall = hall();
        let tomb = hall.spawn_structure(StructureKind::Sarcophagus, at(26, 2));
        hall.bury(tomb, Burial::new(Rank::Warrior, 2, TombState::SealedDry));
        let g = hall.spawn_gang(at(12, 2), 3).unwrap();
        let leader = hall.gangs[g].leader;
        hall.actor_mut(leader).pos = at(25, 2);
        hall.player_mut().pos = at(24, 2);
        hall.refresh_sight();
        let before = hall.structure(tomb).clone();
        for _ in 1..WORK_TURNS {
            hall.gang_work(leader, g, &mut Vec::new());
            assert_eq!(hall.structure(tomb), &before);
        }
        for outcome in [Outcome::Fail, Outcome::Partial] {
            let mut probe = hall.clone();
            let seed = (0..1000)
                .find(|&seed| {
                    probe.play_rng = crate::rng::Rng::new(seed);
                    probe.raid_outcome() == outcome
                })
                .unwrap();
            let mut w = hall.clone();
            w.play_rng = crate::rng::Rng::new(seed);
            let mut events = Vec::new();
            w.gang_work(leader, g, &mut events);
            assert_eq!(w.gangs[g].goal, None);
            assert_eq!(w.gangs[g].work, 0);
            assert!(events
                .iter()
                .any(|e| matches!(e, Event::Message(s) if s.contains("east"))));
            if outcome == Outcome::Fail {
                assert_eq!(w.structure(tomb), &before);
                assert_eq!(w.gangs[g].haul, 0);
                assert_eq!(w.gangs[g].standing, Standing::Routed);
                assert!(w.gangs[g].given_up.contains(&tomb));
                assert_eq!(w.tomb_for(w.gangs[g].home), None);
                let cell = w.current_level().cell(25, 2).unwrap();
                assert!(cell
                    .items
                    .iter()
                    .any(|&i| w.item(i).kind == ItemKind::Spikes && w.item(i).count == 1));
            } else {
                let worth =
                    probe.play_rng.range(50, 150) as u32 * before.burial.unwrap().reckoned() / 100;
                let took = worth * crate::raids::rules().partial_percent / 100;
                assert!(took > 0 && took < worth);
                assert_eq!(w.gangs[g].haul, took);
                let st = w.structure(tomb);
                assert!(st.burial.is_none() && st.state == OpenState::Open);
                let c = st.container.unwrap();
                let stash = w.container(c).clone();
                let left: u32 = stash
                    .items()
                    .into_iter()
                    .map(|(i, _, _)| w.item(i).value())
                    .sum();
                assert_eq!(left, (worth - took) * 10);
                w.unseal(tomb, &mut Vec::new(), false);
                assert_eq!(w.container(c), &stash);
            }
        }
    }

    #[test]
    fn the_fallen_of_a_gang_leave_silver_and_a_share_of_the_haul() {
        let (mut w, g) = met(Mood::Greedy);
        w.gangs[g].haul = 400;
        w.perform(Action::Wait);
        w.perform(Action::Parley(Approach::Refuse));
        let victim = w.gang_alive(g)[1];
        let pos = w.actor(victim).pos;
        w.hurt_creature(victim, 99, &mut Vec::new());
        assert!(!w.actor(victim).alive);
        let silver: u32 = w
            .items
            .iter()
            .filter(|i| i.kind == ItemKind::Coins)
            .filter(|i| match i.location {
                crate::entity::ItemLocation::Ground(p) => p == pos,
                crate::entity::ItemLocation::Container(c) => w
                    .structures()
                    .any(|(_, st)| st.pos == pos && st.container == Some(c)),
                _ => false,
            })
            .map(|i| i.value() / 10)
            .sum();
        assert!((105..=130).contains(&silver), "{silver} silver on the body");
        assert_eq!(w.gangs[g].haul, 300);
    }

    #[test]
    fn a_gang_carries_a_light_of_its_own() {
        let mut w = hall();
        w.player_mut().pos = at(2, 2);
        w.refresh_sight();
        assert_eq!(w.sight().brightness(at(20, 2)), 0);
        let g = w.spawn_gang(at(20, 2), 3).unwrap();
        w.gangs[g].standing = Standing::Truce;
        w.gangs[g].goal = None;
        w.refresh_sight();
        assert!(w.sight().brightness(at(20, 2)) > 0);
        assert_eq!(w.gang_lights().len(), 1);
    }
}
