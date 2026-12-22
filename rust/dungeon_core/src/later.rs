//! The later rites, found on scrolls only in tier 3 and deeper, and the
//! witch who teaches the book's eight for silver.
//!
//! Grave-sight sees through one wall; borrowed strength lends Strength
//! now and takes it back as a day of weakness; name the dead reads a
//! shut burial; call the bones stands remains up to fight for the
//! looter; the shroud hides the looter from the dead; sever the thread
//! cuts a thrall loose without a blade; and the long sleep lays a whole
//! room of the risen down at once.

use crate::actor::ActorId;
use crate::ai::State;
use crate::combat::Family;
use crate::entity::{StructureId, StructureKind};
use crate::geom::GridPos;
use crate::loot::{Lying, TombState};
use crate::rite::{rites, RiteId, Target};
use crate::rules::{Attribute, Skill};
use crate::world::Event;
use crate::world::World;
use crate::ActorKind;

/// What the later rites leave running, and the witch's lessons.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Later {
    /// The turn grave-sight fades; 0 for none.
    pub grave_until: u64,
    /// The turn borrowed strength runs out; 0 for none.
    pub strong_until: u64,
    /// Strength the rites have put on or taken off the sheet, as it
    /// stands now: given back when the loan or the weakness ends.
    pub strength: i32,
    /// The loan is to be paid back as weakness when it runs out.
    pub weak_owed: bool,
    /// The weakness is on the looter until they next sleep.
    pub weak: bool,
    /// The turn the shroud lifts; 0 for none.
    pub shroud_until: u64,
    /// Bones called up to fight, and the turn they fall apart.
    pub called: Option<(ActorId, u64)>,
    /// The camp visit of the witch's last lesson.
    pub lesson_visit: Option<u32>,
}

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

/// The words for how a tomb has kept.
fn kept(state: TombState) -> &'static str {
    match state {
        TombState::SealedDry => "sealed and dry, as the day it was shut",
        TombState::Damp => "damp: water has been at the goods",
        TombState::Flooded => "flooded, and the goods lie under water",
        TombState::Plundered => "already broken into, and little is left",
        TombState::Collapsed => "fallen in on itself",
    }
}

/// The words for how its dead lie.
fn lies(lying: Option<Lying>) -> &'static str {
    match lying {
        None | Some(Lying::Quiet) => "They lie quiet.",
        Some(Lying::Restless) => "They do not lie quiet. Lift the lid and they will sit up.",
        Some(Lying::Robbed) => "Someone has been in before you and left them tumbled.",
        Some(Lying::TrappedLid) => {
            "There is a bow set in the lid, waiting for whoever lifts it. It is marked for you."
        }
        Some(Lying::FalseBottom) => {
            "There is more under them than over them: the coffin has a second floor."
        }
        Some(Lying::Odd) => "Nobody lies there at all. Something was buried that was not a person.",
    }
}

impl World {
    pub fn later(&self) -> &Later {
        &self.later
    }

    /// Whether grave-sight is on the looter.
    pub fn grave_sight(&self) -> bool {
        self.later.grave_until > self.turn()
    }

    /// Whether the shroud is on the looter.
    pub fn shrouded(&self) -> bool {
        self.later.shroud_until > self.turn()
    }

    /// Whether the shroud hides the looter from this one of the dead:
    /// it does until the thing is struck.
    pub(crate) fn shrouded_from(&self, id: ActorId) -> bool {
        if id == ActorId::PLAYER || !(self.shrouded() || self.necro_shrouded(id)) {
            return false;
        }
        let a = self.actor(id);
        a.hits_taken == 0 && Self::is_the_dead(a.kind)
    }

    /// Whether the looter's Strength is borrowed or owed just now.
    pub fn strength_borrowed(&self) -> i32 {
        self.later.strength
    }

    fn shift_strength(&mut self, by: i32) {
        let now = self.player().character.attribute(Attribute::Strength) as i32;
        let to = (now + by).clamp(1, 12);
        self.player_mut()
            .character
            .force_attribute(Attribute::Strength, to as u8);
        self.later.strength += to - now;
        let pool = self.player().stamina_max();
        let player = self.player_mut();
        player.stamina = player.stamina.min(pool);
    }

    /// Gives back whatever the rites put on or took off the sheet.
    fn even_strength(&mut self) {
        let by = -self.later.strength;
        if by != 0 {
            self.shift_strength(by);
        }
        self.later.strength = 0;
    }

    fn fall_weak(&mut self, events: &mut Vec<Event>) {
        self.even_strength();
        self.later.weak_owed = false;
        self.later.weak = true;
        self.shift_strength(-rites().strength_lent);
        say(
            events,
            "The strength you borrowed is asked back. Your arms are heavy, and will be until you have slept.",
        );
    }

    /// The price of borrowed strength: paid at once if nothing was lent,
    /// and owed if the rite works.
    pub(crate) fn owe_weakness(&mut self, _events: &mut Vec<Event>) {
        self.later.weak_owed = true;
    }

    /// A night's sleep ends the weakness.
    pub(crate) fn later_slept(&mut self, events: &mut Vec<Event>) {
        if self.later.weak {
            self.later.weak = false;
            self.even_strength();
            say(events, "You wake with your own strength back.");
        }
    }

    /// What wears off with the turns.
    pub(crate) fn later_turn(&mut self, events: &mut Vec<Event>) {
        let now = self.turn();
        if self.later.grave_until != 0 && self.later.grave_until <= now {
            self.later.grave_until = 0;
            say(events, "The walls are only walls again.");
        }
        if self.later.shroud_until != 0 && self.later.shroud_until <= now {
            self.later.shroud_until = 0;
            say(
                events,
                "The shroud slips from you. The dead can see you again.",
            );
        }
        if self.later.strong_until != 0 && self.later.strong_until <= now {
            self.later.strong_until = 0;
            if self.later.weak_owed {
                self.fall_weak(events);
            } else {
                self.even_strength();
            }
        } else if self.later.weak_owed && self.later.strong_until == 0 {
            // The rite failed, and the loan is asked back at once.
            self.fall_weak(events);
        }
    }

    /// Bones called up fall when the looter leaves the field.
    pub(crate) fn dismiss_called(&mut self) {
        if let Some((id, _)) = self.later.called.take() {
            self.actors[id.0 as usize].alive = false;
        }
    }

    /// The bones the looter called up, on their leash until they fall.
    pub(crate) fn called_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let (called, until) = self.later.called?;
        if called != id {
            return None;
        }
        if !self.actor(id).alive {
            self.later.called = None;
            return None;
        }
        if self.turn() >= until {
            self.later.called = None;
            let here = self.actor(id).pos;
            self.actors[id.0 as usize].alive = false;
            if self.is_visible(here) {
                say(
                    events,
                    "The bones you called come apart at every joint and fall in a heap. They are only bones.",
                );
            }
            events.push(Event::ActorDied(id));
            return Some(crate::action::cost::WAIT);
        }
        Some(self.follow_and_strike(id, events))
    }

    // ---- targets -------------------------------------------------------

    pub(crate) fn later_target(&self, rite: RiteId) -> Result<Target, String> {
        let here = self.player().pos;
        let d = rites();
        let near = |p: GridPos| p.level == here.level && p.distance(here) <= 1;
        match rite {
            RiteId::GraveSight | RiteId::BorrowedStrength | RiteId::Shroud => {
                if rite == RiteId::BorrowedStrength
                    && (self.later.strength != 0 || self.later.weak_owed)
                {
                    Err("You have borrowed already, and not paid it back.".into())
                } else {
                    Ok(Target::Nothing)
                }
            }
            RiteId::TheLongSleep => {
                if self.at_camp() || self.is_open_sky(here.level) {
                    Err("The long sleep is said under the earth, among the dead.".into())
                } else {
                    Ok(Target::Nothing)
                }
            }
            RiteId::NameTheDead => self
                .structures()
                .filter(|(_, s)| !s.gone && !s.hidden && near(s.pos) && s.burial.is_some())
                .min_by_key(|(id, _)| id.0)
                .map(|(id, _)| Target::Grave(id))
                .ok_or_else(|| "There is no shut burial beside you.".to_string()),
            RiteId::CallTheBones => {
                if self.later.called.is_some_and(|(a, _)| self.actor(a).alive) {
                    return Err("The bones you called already stand.".into());
                }
                self.structures()
                    .filter(|(_, s)| {
                        !s.gone
                            && !s.hidden
                            && near(s.pos)
                            && s.kind == StructureKind::Remains
                            && self.free_beside(s.pos).is_some()
                    })
                    .min_by_key(|(id, _)| id.0)
                    .map(|(id, _)| Target::Bones(id))
                    .ok_or_else(|| "There are no bones beside you to call.".to_string())
            }
            RiteId::SeverTheThread => self
                .actors()
                .filter(|(id, a)| {
                    *id != ActorId::PLAYER
                        && a.alive
                        && a.kind == ActorKind::BloodBound
                        && !a.freed
                        && a.pos.level == here.level
                        && a.pos.distance(here) <= d.sever_reach
                        && self.is_visible(a.pos)
                })
                .min_by_key(|(id, a)| (a.pos.distance(here), id.0))
                .map(|(id, _)| Target::Dead(id))
                .ok_or_else(|| {
                    format!(
                        "None of the blood-bound is within {} tiles of you.",
                        d.sever_reach
                    )
                }),
            _ => Err("That rite is not done that way.".into()),
        }
    }

    /// A free cell beside a place, for something to stand up in.
    fn free_beside(&self, at: GridPos) -> Option<GridPos> {
        std::iter::once(at)
            .chain(crate::geom::Dir8::ALL.into_iter().map(|d| {
                let (dx, dy) = d.delta();
                at.offset(dx, dy)
            }))
            .find(|p| self.is_passable(*p) && self.actor_at(*p).is_none())
    }

    /// The risen dead the long sleep reaches from here: the room the
    /// looter stands in, or near about them outside one.
    pub fn long_sleepers(&self) -> Vec<ActorId> {
        let here = self.player().pos;
        let room = (0..self.rooms.len()).find(|n| self.rooms[*n].holds(here));
        let reach = rites().sleep_reach;
        self.actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.pos.level == here.level
                    && a.kind
                        .stats()
                        .is_some_and(|s| s.family == Family::Risen && s.tier < 5)
                    && !self.necro_servant(*id)
                    && a.mind.state != State::Dormant
                    && self.hand_of_actor(*id).is_none()
                    && self.lord_of(*id).is_none()
                    && self.hand_of(*id).is_none()
                    && self.later.called.is_none_or(|(c, _)| c != *id)
                    && self.sorcery.bound_dead.is_none_or(|(b, _)| b != *id)
                    && match room {
                        Some(n) => self.rooms[n].holds(a.pos),
                        None => a.pos.distance(here) <= reach,
                    }
            })
            .map(|(id, _)| id)
            .collect()
    }

    // ---- what they do ----------------------------------------------------

    pub(crate) fn later_works(
        &mut self,
        rite: RiteId,
        target: Target,
        strength: u32,
        events: &mut Vec<Event>,
    ) {
        let d = rites();
        let now = self.turn();
        match (rite, target) {
            (RiteId::GraveSight, _) => {
                self.later.grave_until = now + d.grave_turns * strength as u64;
                say(
                    events,
                    "The stone goes thin as smoke before your eyes. For a while you see as the dead see out of their graves.",
                );
            }
            (RiteId::BorrowedStrength, _) => {
                self.later.strong_until = now + d.strength_turns * strength as u64;
                self.shift_strength(d.strength_lent);
                say(
                    events,
                    format!(
                        "Strength that is yours, from a day not yet come, runs into your arms. Strength {} for now.",
                        self.player().character.attribute(Attribute::Strength)
                    ),
                );
            }
            (RiteId::NameTheDead, Target::Grave(grave)) => self.name_the_dead(grave, events),
            (RiteId::CallTheBones, Target::Bones(bones)) => {
                let at = self.structure(bones).pos;
                let Some(stand) = self.free_beside(at) else {
                    return;
                };
                let Some(id) = self.spawn_actor(ActorKind::BoneWalker, stand) else {
                    return;
                };
                self.structures[bones.0 as usize].gone = true;
                let a = &mut self.actors[id.0 as usize];
                a.mind.state = State::Idle;
                a.revealed = true;
                a.met = true;
                a.next_time = self.time;
                self.later.called = Some((id, now + d.call_turns * strength as u64));
                say(
                    events,
                    "The bones draw together with a sound like dice in a cup, and stand. It waits for you to move, and moves with you.",
                );
            }
            (RiteId::Shroud, _) => {
                self.later.shroud_until = now + d.shroud_turns * strength as u64;
                // Those that hunted the looter lose them where they stood.
                let hunting: Vec<ActorId> = self
                    .actors()
                    .filter(|(id, a)| {
                        *id != ActorId::PLAYER
                            && a.alive
                            && a.mind.state == State::Hunting
                            && Self::is_the_dead(a.kind)
                            && a.hits_taken == 0
                    })
                    .map(|(id, _)| id)
                    .collect();
                let here = self.player().pos;
                for id in &hunting {
                    let a = &mut self.actors[id.0 as usize];
                    a.mind.state = State::Investigating;
                    a.mind.last_known = Some(here);
                    a.mind.arrived_at = None;
                    a.grabbing = false;
                }
                say(
                    events,
                    if hunting.is_empty() {
                        "A grey cloth that is not there settles over you. To the dead you are one of them, and not worth a look."
                    } else {
                        "A grey cloth that is not there settles over you. What hunted you stops, and casts about for the living it was after."
                    },
                );
            }
            (RiteId::SeverTheThread, Target::Dead(thrall)) => {
                let a = &mut self.actors[thrall.0 as usize];
                a.freed = true;
                a.grabbing = false;
                a.mind.state = State::Idle;
                a.mind.rest = State::Idle;
                a.mind.last_known = None;
                say(
                    events,
                    "You find the red thread at its wrist without touching it, and say it apart. The thrall drops to its knees, and what looks up at you is somebody frightened, and their own again.",
                );
            }
            (RiteId::TheLongSleep, _) => {
                let sleepers = self.long_sleepers();
                for id in &sleepers {
                    let actor = &mut self.actors[id.0 as usize];
                    actor.mind.state = State::Dormant;
                    actor.mind.last_known = None;
                    actor.mind.arrived_at = None;
                    actor.grabbing = false;
                }
                say(
                    events,
                    match sleepers.len() {
                        0 => "The words go out through the room and find nothing awake to lay down.".to_string(),
                        1 => "The one risen thing here folds down where it stands, and sleeps.".to_string(),
                        n => format!("All {n} of the risen here fold down where they stand, together, as if a bell had rung for them. They will sleep until they are disturbed."),
                    },
                );
            }
            _ => {}
        }
    }

    /// Who lies in a shut burial, how it has kept and how they lie.
    fn name_the_dead(&mut self, grave: StructureId, events: &mut Vec<Event>) {
        let Some(burial) = self.structure(grave).burial else {
            return;
        };
        let t = crate::text::text();
        let mixed = (grave.0 as u64 ^ self.levels.len() as u64 ^ 0x51_7CC1)
            .wrapping_mul(0x2545_F491_4F6C_DD1D)
            >> 24;
        let given = if t.dead_given.is_empty() {
            "No-Name".to_string()
        } else {
            t.dead_given[(mixed % t.dead_given.len() as u64) as usize].clone()
        };
        let name = if t.dead_epithets.is_empty() {
            given
        } else {
            let n = ((mixed >> 16) % t.dead_epithets.len() as u64) as usize;
            format!("{given} {}", t.dead_epithets[n])
        };
        let rank = burial.rank.name();
        let article = if rank.starts_with(['a', 'e', 'i', 'o', 'u']) {
            "an"
        } else {
            "a"
        };
        say(
            events,
            format!(
                "A name comes up out of the stone into your mouth: {name}, {article} {rank}. The tomb is {}. {}",
                kept(burial.state),
                lies(burial.lying)
            ),
        );
        // The bow in a trapped lid is shown for what it is.
        if burial.lying == Some(Lying::TrappedLid) {
            for trap in self.traps.iter_mut() {
                if trap.on == Some(grave) {
                    trap.found = true;
                }
            }
        }
    }

    /// The later rites turned inside out. Says whether it was one of
    /// theirs.
    pub(crate) fn later_reversed(
        &mut self,
        rite: RiteId,
        target: Target,
        events: &mut Vec<Event>,
    ) -> bool {
        match (rite, target) {
            (RiteId::CallTheBones, Target::Bones(bones)) => {
                let at = self.structure(bones).pos;
                let riser = self
                    .free_beside(at)
                    .and_then(|p| self.spawn_actor(ActorKind::BoneWalker, p));
                self.structures[bones.0 as usize].gone = true;
                say(
                    events,
                    "The bones stand, and they are nobody's servant. They turn toward the warm thing that called them.",
                );
                if let Some(id) = riser {
                    self.actors[id.0 as usize].revealed = true;
                    self.actors[id.0 as usize].next_time = self.time;
                    self.start_hunting(id, true, events);
                }
                true
            }
            (RiteId::Shroud, _) => {
                let here = self.player().pos;
                let reach = rites().miscast_wakes;
                let woken: Vec<ActorId> = self
                    .actors()
                    .filter(|(id, a)| {
                        *id != ActorId::PLAYER
                            && a.alive
                            && Self::is_the_dead(a.kind)
                            && a.pos.level == here.level
                            && a.pos.distance(here) <= reach
                            && a.mind.state != State::Dormant
                    })
                    .map(|(id, _)| id)
                    .collect();
                say(
                    events,
                    "The shroud goes on inside out: to every dead thing near, you burn like a lamp.",
                );
                for id in woken {
                    self.start_hunting(id, true, events);
                }
                true
            }
            _ => false,
        }
    }

    // ---- the witch's lessons ---------------------------------------------

    /// What the witch asks to teach a rite of the book, in tenths, with
    /// the marked paying more.
    pub fn lesson_price(&self, rite: RiteId) -> u32 {
        let steps = rite.def().study() as u32;
        let silver = rites().lesson_silver * steps.max(1);
        silver * 10 * (100 + self.mark_surcharge()) / 100
    }

    /// Why the witch will not teach this rite now, if she will not.
    fn lesson_bar(&self, rite: RiteId) -> Option<String> {
        if self.knows_ritual(crate::ritual::Ritual::from_legacy(rite)) {
            return Some("You know it already.".into());
        }
        if self.player().character.skill(Skill::Witchcraft) == 0 {
            return Some("She will not waste the words on one with no Witchcraft in them.".into());
        }
        if self.known_ritual_count() >= self.rite_limit() {
            return Some(format!(
                "You can hold no more rites than {}: Wisdom plus Witchcraft.",
                self.rite_limit()
            ));
        }
        if self.later.lesson_visit == Some(self.camp.visit) {
            return Some(
                "One lesson a visit. She says your head will hold no more tonight.".into(),
            );
        }
        None
    }

    /// The witch's lessons: the book's eight, each a row.
    pub(crate) fn lesson_offers(&self, funds: u32) -> Vec<crate::camp::Offer> {
        RiteId::ALL
            .into_iter()
            .filter(|r| !self.knows_ritual(crate::ritual::Ritual::from_legacy(*r)))
            .map(|rite| {
                let price = self.lesson_price(rite);
                let bar = self.lesson_bar(rite).or_else(|| {
                    (price > funds).then(|| format!("You cannot afford {} silver.", price / 10))
                });
                crate::camp::Offer {
                    label: crate::ritual::line("learn")
                        .replace("{rite}", crate::ritual::Ritual::from_legacy(rite).name()),
                    price: Some(price),
                    deal: crate::camp::Deal::Lesson(rite),
                    live: bar.is_none(),
                    note: bar.unwrap_or_else(|| {
                        crate::ritual::line("lesson")
                            .replace("{effect}", crate::ritual::Ritual::from_legacy(rite).about())
                    }),
                }
            })
            .collect()
    }

    /// The witch teaches a rite, and is paid.
    pub(crate) fn take_lesson(&mut self, rite: RiteId, events: &mut Vec<Event>) -> bool {
        if let Some(bar) = self.lesson_bar(rite) {
            say(events, bar);
            return false;
        }
        let price = self.lesson_price(rite);
        if !self.pay(price, events) {
            return false;
        }
        self.learn_ritual(rite);
        self.later.lesson_visit = Some(self.camp.visit);
        say(
            events,
            crate::ritual::line("learned")
                .replace("{rite}", crate::ritual::Ritual::from_legacy(rite).name()),
        );
        events.push(Event::Paid);
        true
    }

    /// For the test scripts: the later rites' state in a line, with how
    /// many cells are seen and how many risen are awake near.
    pub fn later_line(&self) -> String {
        let l = &self.later;
        let seen = self.sight().seen();
        format!(
            "grave {} strength {} weak {} shroud {} called {} lesson {} known {} seen {seen} awake {}",
            self.grave_sight(),
            l.strength,
            l.weak || l.weak_owed,
            self.shrouded(),
            l.called.is_some_and(|(a, _)| self.actor(a).alive),
            l.lesson_visit.is_some_and(|v| v == self.camp.visit),
            self.sorcery.known.len(),
            self.long_sleepers().len()
        )
    }

    /// For the test scripts. "witchcraft" gives the looter Witchcraft 3
    /// and silver for a lesson; "camp" walks them to camp; "crypt"
    /// stands them in a crypt room;
    /// "learn" teaches the seven later rites; "grave", "strength",
    /// "shroud", "bones" and "sleep" work that rite as if it took (for
    /// "bones", over remains laid beside the looter). "raise" stands two
    /// bone-walkers up near the looter, for "sleep" to lay down.
    pub fn qa_later(&mut self, what: &str) -> Vec<Event> {
        let mut events = Vec::new();
        let here = self.player().pos;
        match what {
            "witchcraft" => {
                let mut c = self.player().character.clone();
                if c.skill(Skill::Witchcraft) < 3 {
                    c.set_skill(Skill::Witchcraft, 3, i32::MAX);
                    self.player_mut().set_character(c);
                }
                self.camp.banked += 2_000;
            }
            "camp" => {
                if !self.at_camp() {
                    self.travel(&mut events);
                }
            }
            "crypt" => {
                // A floor cell of the crypts with a wall one course thick
                // beside it and floor beyond.
                let level = crate::field::CRYPTS;
                let (w, h) = (self.levels[level].width, self.levels[level].height);
                let spot = (1..h - 1)
                    .flat_map(|y| (1..w - 1).map(move |x| GridPos::new(level, x, y)))
                    .find(|p| {
                        self.is_passable(*p)
                            && self.actor_at(*p).is_none()
                            && crate::geom::Dir8::ALL.into_iter().any(|d| {
                                let (dx, dy) = d.delta();
                                dx * dy == 0
                                    && self.blocks_sight(p.offset(dx, dy))
                                    && self.is_passable(p.offset(dx * 2, dy * 2))
                            })
                    });
                if let Some(spot) = spot {
                    self.player_mut().pos = spot;
                    self.refresh_sight();
                }
            }
            "learn" => {
                for rite in RiteId::LATER {
                    self.teach(rite);
                }
            }
            "grave" | "strength" | "shroud" => {
                let rite = match what {
                    "grave" => RiteId::GraveSight,
                    "strength" => {
                        self.later.weak_owed = true;
                        RiteId::BorrowedStrength
                    }
                    _ => RiteId::Shroud,
                };
                self.later_works(rite, Target::Nothing, 1, &mut events);
            }
            "bones" => {
                if let Some(spot) = crate::geom::Dir8::ALL
                    .into_iter()
                    .map(|d| {
                        let (dx, dy) = d.delta();
                        here.offset(dx, dy)
                    })
                    .find(|p| self.is_passable(*p) && self.actor_at(*p).is_none())
                {
                    let bones = self.spawn_structure(StructureKind::Remains, spot);
                    self.later_works(RiteId::CallTheBones, Target::Bones(bones), 1, &mut events);
                }
            }
            "raise" => {
                let mut raised = 0;
                for d in crate::geom::Dir8::ALL {
                    let (dx, dy) = d.delta();
                    let p = here.offset(dx * 2, dy * 2);
                    if raised < 2 && self.is_passable(p) && self.actor_at(p).is_none() {
                        if let Some(id) = self.spawn_actor(ActorKind::BoneWalker, p) {
                            let a = &mut self.actors[id.0 as usize];
                            a.mind.state = State::Idle;
                            a.revealed = true;
                            raised += 1;
                        }
                    }
                }
            }
            "sleep" => self.later_works(RiteId::TheLongSleep, Target::Nothing, 1, &mut events),
            _ => {}
        }
        self.refresh_sight();
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::camp::{Deal, Trader};
    use crate::entity::{ItemKind, ItemLocation};
    use crate::geom::Dir8;
    use crate::loot::{Burial, Rank};
    use crate::rite::RiteChoice;
    use crate::ItemId;

    const ROOM: &[&str] = &[
        "##########",
        "#@...#...#",
        "#....#...#",
        "#....#...#",
        "##########",
    ];

    fn world() -> World {
        let mut w = World::from_rows(ROOM, Background::Sorcerer, 3);
        w.player_mut().dread = 0;
        w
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

    fn wait(w: &mut World) -> String {
        messages(&w.perform(Action::Wait))
    }

    #[test]
    fn the_later_rites_lie_only_on_deep_scrolls() {
        for id in RiteId::LATER {
            assert!(id.is_later());
            assert!(!id.def().prices.is_empty(), "{id:?}");
            assert_eq!(RiteId::from_id(id.id()), Some(id));
        }
        // Tier 1 and 2 scrolls carry only the book's eight.
        for tier in [1, 2] {
            assert!((0..400).all(|n| !RiteId::of_scroll_in(n, tier).is_later()));
        }
        // Deeper, about the share in the file carry a later rite, and
        // every one of the seven turns up.
        let deep: Vec<RiteId> = (0..2000).map(|n| RiteId::of_scroll_in(n, 4)).collect();
        let later = deep.iter().filter(|r| r.is_later()).count() as u32;
        let share = rites().later_share * 20;
        assert!(later > share * 8 / 10 && later < share * 12 / 10, "{later}");
        for id in RiteId::LATER {
            assert!(deep.contains(&id), "{id:?}");
        }
        assert!(deep.iter().all(|r| !RiteId::HERS.contains(r)));
    }

    #[test]
    fn grave_sight_sees_through_one_wall_for_a_while() {
        let mut w = world();
        put(&mut w, 4, 2);
        let behind = GridPos::new(1, 7, 2);
        assert!(!w.is_visible(behind));
        let said = rite(&mut w, RiteId::GraveSight, RiteChoice::None, (5, 4));
        assert!(said.contains("thin as smoke"), "{said}");
        assert_eq!(w.player().dread, 2);
        assert!(w.grave_sight());
        assert!(w.is_visible(behind));
        assert!(w.later_line().starts_with("grave true"));
        w.later.grave_until = w.turn() + 1;
        let said = wait(&mut w);
        assert!(said.contains("only walls again"), "{said}");
        assert!(!w.is_visible(behind));
    }

    #[test]
    fn borrowed_strength_is_paid_back_in_weakness_until_sleep() {
        let mut w = world();
        let base = w.player().character.attribute(Attribute::Strength);
        let said = rite(&mut w, RiteId::BorrowedStrength, RiteChoice::None, (6, 5));
        assert!(said.contains("runs into your arms"), "{said}");
        assert_eq!(
            w.player().character.attribute(Attribute::Strength),
            base + 2
        );
        assert_eq!(w.strength_borrowed(), 2);
        // Not twice while it is owed.
        let said = messages(&w.perform(Action::Rite(RiteId::BorrowedStrength, RiteChoice::None)));
        assert!(said.contains("borrowed already"), "{said}");
        // It runs out, and the weakness comes.
        w.later.strong_until = w.turn() + 1;
        let said = wait(&mut w);
        assert!(said.contains("asked back"), "{said}");
        assert_eq!(
            w.player().character.attribute(Attribute::Strength),
            base.saturating_sub(2).max(1)
        );
        // Sleep ends it.
        let mut events = Vec::new();
        w.later_slept(&mut events);
        assert!(messages(&events).contains("own strength back"));
        assert_eq!(w.player().character.attribute(Attribute::Strength), base);
        assert_eq!(w.strength_borrowed(), 0);

        // A failed working asks the loan back at once.
        let mut w = world();
        let said = rite(&mut w, RiteId::BorrowedStrength, RiteChoice::None, (1, 2));
        assert!(said.contains("failed"), "{said}");
        let said = said + &wait(&mut w);
        assert!(said.contains("asked back"), "{said}");
        assert_eq!(
            w.player().character.attribute(Attribute::Strength),
            base.saturating_sub(2).max(1)
        );
    }

    #[test]
    fn name_the_dead_reads_a_shut_coffin_and_shows_the_bow_in_its_lid() {
        let mut w = world();
        put(&mut w, 2, 2);
        let coffin = w.spawn_structure(StructureKind::Sarcophagus, GridPos::new(1, 3, 2));
        w.structures[coffin.0 as usize].burial = Some(Burial {
            lying: Some(Lying::TrappedLid),
            ..Burial::new(Rank::Noble, 2, TombState::Damp)
        });
        let trap = w.attach_trap(crate::trap::TrapKind::Crossbow, coffin, 2);
        // It wants its offering.
        w.teach(RiteId::NameTheDead);
        let said = messages(&w.perform(Action::Rite(RiteId::NameTheDead, RiteChoice::None)));
        assert!(said.contains("worth 30 silver"), "{said}");
        give(&mut w, ItemKind::BurialMask);
        let said = rite(&mut w, RiteId::NameTheDead, RiteChoice::None, (5, 4));
        assert!(said.contains("a noble"), "{said}");
        assert!(said.contains("water has been at the goods"), "{said}");
        assert!(said.contains("bow set in the lid"), "{said}");
        assert!(w.traps()[trap].found);
        // The coffin is still shut.
        assert!(w.structure(coffin).burial.is_some());
    }

    #[test]
    fn called_bones_fight_for_the_looter_and_fall_apart() {
        let mut w = world();
        put(&mut w, 2, 2);
        let bones = w.spawn_structure(StructureKind::Remains, GridPos::new(1, 3, 2));
        let said = rite(&mut w, RiteId::CallTheBones, RiteChoice::None, (6, 5));
        assert!(said.contains("dice in a cup"), "{said}");
        assert!(w.structure(bones).gone);
        let (called, _) = w.later.called.expect("bones called");
        assert_eq!(w.actor(called).kind, ActorKind::BoneWalker);
        assert!(w.later_line().contains("called true"));
        // It follows rather than hunts.
        put(&mut w, 1, 3);
        for _ in 0..10 {
            wait(&mut w);
        }
        assert!(w.actor(called).alive);
        assert!(w.actor(called).pos.distance(w.player().pos) <= 3);
        assert_ne!(w.actor(called).mind.state, State::Hunting);
        // Its time runs out.
        w.later.called = Some((called, w.turn()));
        for _ in 0..3 {
            wait(&mut w);
        }
        assert!(!w.actor(called).alive);
        assert!(w.later.called.is_none());

        // Turned inside out, the bones come for the looter.
        let mut w = world();
        put(&mut w, 2, 2);
        w.spawn_structure(StructureKind::Remains, GridPos::new(1, 3, 2));
        let mut events = Vec::new();
        let target = w.later_target(RiteId::CallTheBones).unwrap();
        assert!(w.later_reversed(RiteId::CallTheBones, target, &mut events));
        assert!(w
            .actors()
            .any(|(_, a)| a.kind == ActorKind::BoneWalker && a.mind.state == State::Hunting));
    }

    #[test]
    fn the_shroud_hides_the_looter_from_the_dead_until_one_is_struck() {
        let mut w = world();
        put(&mut w, 2, 2);
        w.sorcery.light_until = w.turn() + 5_000;
        w.refresh_sight();
        let walker = risen(&mut w, ActorKind::BoneWalker, 4, 2, State::Hunting);
        assert!(w.creature_sees_player(walker));
        let said = rite(&mut w, RiteId::Shroud, RiteChoice::None, (6, 5));
        assert!(said.contains("casts about"), "{said}");
        assert!(w.shrouded());
        assert_ne!(w.actor(walker).mind.state, State::Hunting);
        assert!(!w.creature_sees_player(walker));
        // Struck, it sees through it.
        w.actors[walker.0 as usize].hits_taken = 1;
        assert!(w.creature_sees_player(walker));
        w.later.shroud_until = w.turn() + 1;
        let said = wait(&mut w);
        assert!(said.contains("shroud slips"), "{said}");
    }

    #[test]
    fn a_thread_is_severed_and_the_long_sleep_lays_the_room_down() {
        let mut w = world();
        put(&mut w, 2, 2);
        w.sorcery.light_until = w.turn() + 5_000;
        w.refresh_sight();
        let thrall = risen(&mut w, ActorKind::BloodBound, 4, 2, State::Hunting);
        let said = rite(&mut w, RiteId::SeverTheThread, RiteChoice::None, (6, 6));
        assert!(said.contains("their own again"), "{said}");
        assert!(w.actor(thrall).freed);

        let mut w = world();
        put(&mut w, 2, 2);
        let a = risen(&mut w, ActorKind::BoneWalker, 4, 2, State::Hunting);
        let b = risen(&mut w, ActorKind::BoneWalker, 7, 3, State::Idle);
        let said = rite(
            &mut w,
            RiteId::TheLongSleep,
            RiteChoice::Give(Attribute::Wits),
            (6, 5),
        );
        assert!(said.contains("All 2 of the risen"), "{said}");
        assert_eq!(w.actor(a).mind.state, State::Dormant);
        assert_eq!(w.actor(b).mind.state, State::Dormant);
        // Its years are chosen like Unseal's.
        assert!(w
            .rite_rows()
            .iter()
            .any(|r| r.label.contains("The long sleep, paid out of")));
    }

    #[test]
    fn the_witch_teaches_a_rite_of_the_book_once_a_visit() {
        let bg = Background::Sorcerer;
        let mut w = World::new_practice(11, "Ansa", bg.character(), Some(bg));
        w.start_at_camp(3000);
        w.no_wandering = true;
        let posts: Vec<GridPos> = w
            .structures()
            .filter(|(_, s)| s.kind == StructureKind::CampFolk(Trader::Witch) && !s.gone)
            .map(|(_, s)| s.pos)
            .collect();
        let spot = posts
            .iter()
            .flat_map(|post| {
                Dir8::ALL.into_iter().map(move |d| {
                    let (dx, dy) = d.delta();
                    post.offset(dx, dy)
                })
            })
            .find(|p| {
                let mut probe = w.clone();
                probe.player_mut().pos = *p;
                w.is_passable(*p) && probe.person_in_reach(Trader::Witch)
            })
            .expect("somewhere to stand at the witch's");
        w.player_mut().pos = spot;
        w.refresh_sight();
        let offers = w.offers(Trader::Witch);
        let lessons: Vec<_> = offers
            .iter()
            .filter(|o| matches!(o.deal, Deal::Lesson(_)))
            .collect();
        // Every rite of the book she has not taught yet, and none later.
        assert_eq!(lessons.len(), 7);
        assert!(lessons
            .iter()
            .all(|o| matches!(o.deal, Deal::Lesson(r) if RiteId::ALL.contains(&r))));
        let light = w.lesson_price(RiteId::CorpseLight);
        let seal = w.lesson_price(RiteId::Unseal);
        assert_eq!(seal, light * 3);
        let purse = w.funds();
        let said = messages(&w.perform(Action::Deal(Deal::Lesson(RiteId::CorpseLight))));
        assert!(said.contains("You know Eternal Flame now"), "{said}");
        assert!(w.knows(RiteId::CorpseLight));
        assert_eq!(w.funds(), purse - light);
        // One a visit.
        let said = messages(&w.perform(Action::Deal(Deal::Lesson(RiteId::WardTheThreshold))));
        assert!(said.contains("One lesson a visit"), "{said}");
        assert!(!w.knows(RiteId::WardTheThreshold));
    }
}
