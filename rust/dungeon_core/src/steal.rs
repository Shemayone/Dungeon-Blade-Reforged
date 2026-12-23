//! Stealing the princess from the Wyrm (part three of 13e).
//!
//! Her chains are struck off as a long task (Might at Hard), with the
//! Wyrm hunting the looter all the while. Freed, she wakes and follows
//! the looter at half a looter's pace, up stairs as hired hands do, or is
//! carried as a weight on the looter's back. A Wyrm that lives comes up
//! after her, a level at a time, until the next dawn sends it back down.
//! She is safe once she is brought to the camp. Her end is kept with the
//! story (`Story.princess`) for the ending.
//!
//! Numbers are in `data/depths.ron` under `steal`, words in
//! `data/text/depths.ron`.

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::ActorId;
use crate::ai::State;
use crate::depths::{rules, words};
use crate::entity::{OpenState, StructureId, StructureKind};
use crate::geom::GridPos;
use crate::noise::Sound;
use crate::ways::WyrmEnd;
use crate::world::{Event, World};

/// The numbers of stealing her, in `data/depths.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StealRules {
    pub chain_turns: u32,
    pub chain_stamina: u32,
    pub weight: u32,
    pub rises_after: u64,
}

/// The words of stealing her, in `data/text/depths.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StealText {
    pub chains_examine: String,
    pub chains_struck: String,
    pub she_wakes: String,
    pub she_sleeps: String,
    pub carry: String,
    pub set_down: String,
    pub out_of_deep: String,
    pub wyrm_rises: String,
    pub wyrm_comes_up: String,
    pub wyrm_goes_down: String,
    pub she_hurt: String,
    pub she_dies: String,
    pub home: String,
}

impl StealText {
    pub(crate) fn fill(&mut self) {
        for s in [
            &mut self.chains_examine,
            &mut self.chains_struck,
            &mut self.she_wakes,
            &mut self.she_sleeps,
            &mut self.carry,
            &mut self.set_down,
            &mut self.out_of_deep,
            &mut self.wyrm_rises,
            &mut self.wyrm_comes_up,
            &mut self.wyrm_goes_down,
            &mut self.she_hurt,
            &mut self.she_dies,
            &mut self.home,
        ] {
            *s = crate::wyrm::sentence(s);
        }
    }
}

/// How it went with the princess, kept with the story for the ending.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrincessFate {
    /// The day she came up out of the deep, alive.
    pub out_day: Option<u64>,
    /// She was brought to the camp alive, and the day.
    pub home_day: Option<u64>,
    /// She died.
    pub lost: bool,
}

/// Where a carried princess is kept: nowhere on any map.
const ON_HIS_BACK: GridPos = GridPos {
    level: 0,
    x: -100,
    y: -100,
};

impl World {
    /// The princess, while she lives.
    pub(crate) fn the_princess(&self) -> Option<ActorId> {
        let id = self.depths.as_ref()?.wyrm.princess?;
        self.actor(id).alive.then_some(id)
    }

    /// Her chains are off.
    pub fn princess_free(&self) -> bool {
        self.depths.as_ref().is_some_and(|d| d.wyrm.chains_off)
    }

    /// She is on the looter's back.
    pub fn carrying_princess(&self) -> bool {
        self.depths.as_ref().is_some_and(|d| d.wyrm.carried) && self.the_princess().is_some()
    }

    /// She is awake: freed before her time ran out (the doom clock of
    /// part four can keep her asleep for good).
    pub(crate) fn princess_awake(&self) -> bool {
        self.princess_free() && self.depths.as_ref().is_some_and(|d| d.wyrm.awake)
    }

    /// Her weight on the looter's back, in tenths of a stone.
    pub(crate) fn princess_weight(&self) -> u32 {
        if self.carrying_princess() {
            rules().steal.weight
        } else {
            0
        }
    }

    /// Where she is: on the map, or where the looter is.
    pub(crate) fn princess_at(&self) -> Option<GridPos> {
        let id = self.the_princess()?;
        Some(if self.carrying_princess() {
            self.player().pos
        } else {
            self.actor(id).pos
        })
    }

    /// The chains are struck off: she is free of the rock and of the
    /// Wyrm's drinking, and wakes unless she is past waking.
    pub(crate) fn chains_struck(&mut self, id: StructureId, events: &mut Vec<Event>) {
        let at = self.structure(id).pos;
        self.structures[id.0 as usize].state = OpenState::Open;
        self.make_noise(at, 6, Sound::LockTurn, ActorId::PLAYER, true, events);
        let w = &words().steal;
        events.push(Event::Message(w.chains_struck.clone()));
        let awake = !self.princess_past_waking();
        if let Some(d) = self.depths.as_mut() {
            d.wyrm.chains_off = true;
            d.wyrm.bound = false;
            d.wyrm.awake = awake;
        }
        events.push(Event::Message(if awake {
            w.she_wakes.clone()
        } else {
            w.she_sleeps.clone()
        }));
        // Nothing sleeps through that.
        if let Some(wyrm) = self.the_wyrm().filter(|w| self.actor(*w).alive) {
            if self.actor(wyrm).mind.state != State::Hunting {
                self.start_hunting(wyrm, false, events);
            }
        }
    }

    /// Past waking: her time ran out (the doom clock, part four).
    pub(crate) fn princess_past_waking(&self) -> bool {
        self.doom_passed()
    }

    /// She goes on the looter's back.
    pub(crate) fn carry_princess(&mut self, events: &mut Vec<Event>) -> u32 {
        let Some(id) = self.the_princess() else {
            return cost::FREE;
        };
        if !self.princess_free() || !self.actor(id).pos.is_adjacent(self.player().pos) {
            return cost::FREE;
        }
        self.actors[id.0 as usize].pos = ON_HIS_BACK;
        if let Some(d) = self.depths.as_mut() {
            d.wyrm.carried = true;
        }
        events.push(Event::Message(words().steal.carry.clone()));
        2 * cost::STEP
    }

    /// She is set down beside the looter.
    pub(crate) fn set_princess_down(&mut self, events: &mut Vec<Event>) -> u32 {
        let Some(id) = self.the_princess() else {
            return cost::FREE;
        };
        if !self.carrying_princess() {
            return cost::FREE;
        }
        let here = self.player().pos;
        let Some(at) = self.free_near(here, 2) else {
            return cost::FREE;
        };
        self.actors[id.0 as usize].pos = at;
        if let Some(d) = self.depths.as_mut() {
            d.wyrm.carried = false;
        }
        events.push(Event::Message(words().steal.set_down.clone()));
        cost::STEP
    }

    /// Her turn: chained, carried or asleep, nothing; awake, she keeps by
    /// the looter, and takes the way they took.
    pub(crate) fn princess_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        if !self.princess_awake() || self.carrying_princess() {
            return cost::WAIT;
        }
        let here = self.actor(id).pos;
        let player = self.player().pos;
        if here.level == player.level {
            if here.distance(player) <= 1 {
                return cost::WAIT;
            }
            return self.step_toward(id, player, events).unwrap_or(cost::WAIT);
        }
        // The way the looter went from her level.
        let way = self
            .hire
            .came_by
            .iter()
            .rev()
            .find(|(from, _)| from.level == here.level)
            .copied();
        let Some((from, to)) = way else {
            return cost::WAIT;
        };
        if here.distance(from) > 1 {
            return self.step_toward(id, from, events).unwrap_or(cost::WAIT);
        }
        let Some(at) = self.free_near(to, 3) else {
            return cost::WAIT;
        };
        self.actors[id.0 as usize].pos = at;
        events.push(Event::ActorMoved {
            actor: id,
            from: here,
            to: at,
        });
        2 * cost::STEP
    }

    /// Grave breath where she is: on the looter's back she takes it with
    /// them, and on her feet as the living do; half of what it does to
    /// those, either way, and two breaths are the end of her.
    pub(crate) fn breath_on_princess(&mut self, caught: bool, events: &mut Vec<Event>) {
        if !caught || !self.princess_free() || self.the_princess().is_none() {
            return;
        }
        // She is behind the looter, or under them: half of it.
        let hits = rules().wyrm.breath_hits.div_ceil(2);
        let most = rules().princess_hits;
        let Some(d) = self.depths.as_mut() else {
            return;
        };
        d.wyrm.princess_hurt += hits;
        if d.wyrm.princess_hurt < most {
            events.push(Event::Message(words().steal.she_hurt.clone()));
            return;
        }
        events.push(Event::Message(words().steal.she_dies.clone()));
        self.princess_dies(events);
    }

    pub(crate) fn princess_dies(&mut self, events: &mut Vec<Event>) {
        let Some(id) = self.the_princess() else {
            return;
        };
        if self.carrying_princess() {
            let here = self.player().pos;
            self.actors[id.0 as usize].pos = self.free_near(here, 2).unwrap_or(here);
        }
        if let Some(d) = self.depths.as_mut() {
            d.wyrm.carried = false;
        }
        self.actors[id.0 as usize].alive = false;
        self.story.princess.lost = true;
        events.push(Event::ActorDied(id));
    }

    /// After every action: she has come out of the deep, or home; the
    /// Wyrm comes up after her, or goes back down at dawn.
    pub(crate) fn steal_settle(&mut self, events: &mut Vec<Event>) {
        let Some(d) = self.depths.clone() else {
            return;
        };
        let deep = d.level as usize;
        let today = self.today();
        if let Some(at) = self.princess_at() {
            let home = self.camp.level.is_some_and(|c| {
                self.player().pos.level == c
                    && (self.carrying_princess() || at.level == crate::field::SURFACE)
            });
            if self.princess_free() && self.story.princess.out_day.is_none() && at.level < deep {
                self.story.princess.out_day = Some(today);
                events.push(Event::Message(words().steal.out_of_deep.clone()));
                if self.story.wyrm_end.is_none()
                    && self.the_wyrm().is_some_and(|w| self.actor(w).alive)
                {
                    self.story.wyrm_end = Some(WyrmEnd::Alive);
                    if let Some(dd) = self.depths.as_mut() {
                        dd.wyrm.abroad = true;
                        dd.wyrm.came_up_at = self.time;
                    }
                    events.push(Event::Message(words().steal.wyrm_rises.clone()));
                }
            }
            if home && self.story.princess.home_day.is_none() {
                self.story.princess.home_day = Some(today);
                events.push(Event::Message(words().steal.home.clone()));
                if let Some(id) = self.the_princess() {
                    self.actors[id.0 as usize].alive = false;
                }
                if let Some(dd) = self.depths.as_mut() {
                    dd.wyrm.carried = false;
                }
            }
        }
        self.wyrm_abroad(events);
    }

    /// The Wyrm out of its hall after her: it comes up behind the looter,
    /// a level at a time, and at the next dawn goes back down for good.
    fn wyrm_abroad(&mut self, events: &mut Vec<Event>) {
        let Some(d) = self.depths.clone() else {
            return;
        };
        if !d.wyrm.abroad {
            return;
        }
        let Some(wyrm) = self.the_wyrm().filter(|w| self.actor(*w).alive) else {
            return;
        };
        let out = self.story.princess.out_day.unwrap_or(0);
        if self.today() > out {
            // Back to its hall, and it does not come up again.
            let home = d.wyrm.home.unwrap_or(self.actor(wyrm).pos);
            let seen = self.is_visible(self.actor(wyrm).pos);
            let at = if self.actor_at(home).is_none() {
                home
            } else {
                self.free_near(home, 3).unwrap_or(home)
            };
            let actor = &mut self.actors[wyrm.0 as usize];
            actor.pos = at;
            actor.mind.state = State::Dormant;
            if let Some(dd) = self.depths.as_mut() {
                dd.wyrm.abroad = false;
            }
            if seen || self.player().pos.level != d.level as usize {
                events.push(Event::Message(words().steal.wyrm_goes_down.clone()));
            }
            return;
        }
        let here = self.player().pos;
        if self.actor(wyrm).pos.level == here.level || self.camp.level == Some(here.level) {
            if let Some(dd) = self.depths.as_mut() {
                dd.wyrm.came_up_at = self.time;
            }
            return;
        }
        let after = rules().steal.rises_after * crate::action::cost::STEP as u64;
        if self.time < d.wyrm.came_up_at + after {
            return;
        }
        // Up the way the looter came; or, out of the deep, its stair.
        let arrived = self
            .hire
            .came_by
            .last()
            .map(|(_, to)| *to)
            .filter(|to| to.level == here.level)
            .or_else(|| (here.level == crate::maze::MAZE).then_some(d.stair));
        let Some(arrived) = arrived else {
            return;
        };
        let Some(at) = self.free_near(arrived, 3) else {
            return;
        };
        let actor = &mut self.actors[wyrm.0 as usize];
        actor.pos = at;
        actor.mind.state = State::Hunting;
        actor.parked = false;
        if let Some(dd) = self.depths.as_mut() {
            dd.wyrm.came_up_at = self.time;
        }
        events.push(Event::Message(words().steal.wyrm_comes_up.clone()));
        events.push(Event::Spotted(wyrm));
    }

    /// For the test scripts: "chains" strikes them off; "carry" and
    /// "down" put her on the looter's back and set her down; "out"
    /// stands the looter, carrying her, on the stair up from the deep;
    /// "away" sends the Wyrm out of its hall, asleep, as if it had gone
    /// hunting elsewhere.
    pub fn qa_steal(&mut self, what: &str) -> Option<Vec<Event>> {
        let mut events = Vec::new();
        match what {
            "away" => {
                let id = self.the_wyrm()?;
                let actor = &mut self.actors[id.0 as usize];
                actor.pos = GridPos::new(0, 1, 1);
                actor.parked = true;
            }
            "chains" => {
                let chains = self
                    .structures()
                    .find(|(_, s)| s.kind == StructureKind::Chains && s.state == OpenState::Closed)
                    .map(|(id, _)| id)?;
                self.chains_struck(chains, &mut events);
            }
            "carry" => {
                let her = self.actor(self.the_princess()?).pos;
                if !her.is_adjacent(self.player().pos) {
                    let at = crate::field::free_beside(self, her)?;
                    self.player_mut().pos = at;
                }
                self.carry_princess(&mut events);
                if !self.carrying_princess() {
                    return None;
                }
            }
            "down" => {
                self.set_princess_down(&mut events);
            }
            "out" => {
                let stair = self.depths.as_ref()?.stair;
                let level = self.depths.as_ref()?.level as usize;
                self.player_mut().pos = GridPos::new(level, stair.x, stair.y);
            }
            _ => return None,
        }
        self.refresh_sight();
        Some(events)
    }

    /// How it goes with her, for the test scripts.
    pub fn steal_line(&self) -> String {
        let d = self.depths.as_ref();
        let f = &self.story.princess;
        format!(
            "free {} awake {} carried {} at {} out {} home {} lost {} abroad {} end {} wyrm {}",
            self.princess_free(),
            self.princess_awake(),
            self.carrying_princess(),
            self.princess_at()
                .map_or("nowhere".to_string(), |p| format!(
                    "{},{},{}",
                    p.level, p.x, p.y
                )),
            f.out_day.is_some(),
            f.home_day.is_some(),
            f.lost,
            d.is_some_and(|d| d.wyrm.abroad),
            self.story.wyrm_end.map_or("none", |e| e.key()),
            self.the_wyrm()
                .filter(|w| self.actor(*w).alive && !self.actor(*w).parked)
                .map_or("none".to_string(), |w| self.actor(w).pos.level.to_string()),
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
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The Wyrm out of the way, on the surface, where it takes no turns.
    fn wyrm_away(w: &mut World) {
        w.qa_steal("away").expect("the Wyrm");
    }

    fn chains(w: &World) -> StructureId {
        w.structures()
            .find(|(_, s)| s.kind == StructureKind::Chains)
            .map(|(id, _)| id)
            .expect("her chains")
    }

    #[test]
    fn her_chains_are_struck_off_while_the_wyrm_hunts() {
        let mut w = deep_field(7);
        w.qa_the_wyrm("her");
        wyrm_away(&mut w);
        let chains = chains(&w);
        let pos = w.structure(chains).pos;
        let target = InteractionTarget::Structure(chains);
        let work = Interaction::Work(crate::task::Job::StrikeChains);
        assert!(w.interactions_at(pos).contains(&(target, work)));
        // Nothing to carry yet.
        assert!(!w
            .interactions_at(pos)
            .iter()
            .any(|(_, i)| *i == Interaction::Carry));
        let mut log = said(&w.perform(Action::Interact(target, work)));
        for _ in 0..100 {
            if w.princess_free() {
                break;
            }
            w.player_mut().stamina = 20;
            log += &said(&w.perform(if w.task().is_some() {
                Action::Continue
            } else {
                Action::Interact(target, work)
            }));
        }
        assert!(w.princess_free(), "{log}");
        assert!(log.contains("opens her eyes"), "{log}");
        assert!(!w.princess_bound(), "the Wyrm drinks from her no longer");
        assert!(w
            .steal_line()
            .starts_with("free true awake true carried false"));
        assert!(w
            .interactions_at(pos)
            .iter()
            .any(|(_, i)| *i == Interaction::Carry));
    }

    #[test]
    fn she_is_carried_as_a_weight_and_set_down_beside() {
        let mut w = deep_field(7);
        w.qa_the_wyrm("her");
        wyrm_away(&mut w);
        w.qa_steal("chains").unwrap();
        let before = w.carried_weight();
        let her = w.the_princess().unwrap();
        let events = w.perform(Action::Interact(
            InteractionTarget::Actor(her),
            Interaction::Carry,
        ));
        assert!(said(&events).contains("across your shoulders"));
        assert!(w.carrying_princess());
        assert_eq!(w.carried_weight(), before + rules().steal.weight);
        assert_eq!(w.princess_at(), Some(w.player().pos));
        let here = w.player().pos;
        assert!(w
            .interactions_at(here)
            .contains(&(InteractionTarget::Actor(her), Interaction::SetDown)));
        w.perform(Action::Interact(
            InteractionTarget::Actor(her),
            Interaction::SetDown,
        ));
        assert!(!w.carrying_princess());
        assert!(w.actor(her).pos.distance(w.player().pos) <= 2);
        assert_eq!(w.carried_weight(), before);
    }

    #[test]
    fn awake_she_keeps_by_the_looter() {
        let mut w = deep_field(7);
        w.qa_the_wyrm("her");
        w.qa_steal("chains").unwrap();
        let her = w.the_princess().unwrap();
        // The looter walks off a way.
        w.qa_the_wyrm("hall 6");
        wyrm_away(&mut w);
        let far = w.actor(her).pos.distance(w.player().pos);
        assert!(far > 3);
        for _ in 0..30 {
            w.perform(Action::Wait);
        }
        assert!(
            w.actor(her).pos.distance(w.player().pos) <= 2,
            "{} from {far}",
            w.actor(her).pos.distance(w.player().pos)
        );
    }

    #[test]
    fn out_of_the_deep_the_wyrm_comes_up_after_her_until_dawn() {
        let mut w = deep_field(7);
        // The dead that may lie at the head of the stair are left out of it.
        for a in w.actors.iter_mut().skip(1) {
            a.alive &= a.pos.level != crate::maze::MAZE;
        }
        let wyrm = w.the_wyrm().unwrap();
        let home = w.actor(wyrm).pos;
        w.qa_the_wyrm("her");
        w.qa_steal("chains").unwrap();
        w.qa_steal("carry").unwrap();
        w.qa_depths("open").unwrap();
        w.qa_steal("out").unwrap();
        let events = w.perform(Action::TakeStair);
        let log = said(&events);
        assert_eq!(
            w.player().pos.level,
            crate::maze::MAZE,
            "{log} {events:?} {:?} {}",
            w.over,
            w.steal_line()
        );
        assert!(log.contains("come up out of the deep"), "{log}");
        assert!(log.contains("begins to climb"), "{log}");
        assert_eq!(w.story.wyrm_end, Some(WyrmEnd::Alive));
        assert!(w.story.princess.out_day.is_some());
        // Some turns later it is on the maze level too.
        let mut log = String::new();
        for _ in 0..10 {
            log += &said(&w.perform(Action::Wait));
            if w.actor(wyrm).pos.level == crate::maze::MAZE {
                break;
            }
        }
        assert_eq!(w.actor(wyrm).pos.level, crate::maze::MAZE, "{log}");
        assert!(log.contains("comes up out of it after her"), "{log}");
        // At the next dawn it goes back down.
        let day = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;
        w.time += day * crate::action::cost::STEP as u64;
        let mut events = Vec::new();
        w.steal_settle(&mut events);
        assert!(said(&events).contains("turns back"));
        assert_eq!(w.actor(wyrm).pos, home);
        assert!(!w.depths.as_ref().unwrap().wyrm.abroad);
        // Killed afterwards, it is slain after all.
        let mut events = Vec::new();
        w.hurt_creature(wyrm, 60, &mut events);
        w.depths_settle(&mut events);
        assert_eq!(w.story.wyrm_end, Some(WyrmEnd::Slain));
    }

    #[test]
    fn the_breath_that_catches_the_looter_catches_her_on_their_back() {
        let mut w = deep_field(7);
        w.qa_the_wyrm("her");
        w.qa_steal("chains").unwrap();
        w.qa_steal("carry").unwrap();
        let mut events = Vec::new();
        w.breath_on_princess(true, &mut events);
        assert!(said(&events).contains("cries out"));
        assert!(!w.story.princess.lost);
        w.breath_on_princess(true, &mut events);
        assert!(said(&events).contains("goes still"));
        assert!(w.story.princess.lost);
        assert!(w.the_princess().is_none());
        assert!(!w.carrying_princess());
    }

    #[test]
    fn brought_to_the_camp_she_is_home() {
        let mut w = deep_field(7);
        w.qa_the_wyrm("her");
        wyrm_away(&mut w);
        w.qa_steal("chains").unwrap();
        w.qa_steal("carry").unwrap();
        let camp = w.camp.level.unwrap();
        let at = w
            .structures()
            .find(|(_, s)| s.pos.level == camp)
            .map(|(_, s)| s.pos)
            .unwrap();
        w.player_mut().pos = crate::field::free_beside(&w, at).unwrap();
        let events = w.perform(Action::Wait);
        assert!(said(&events).contains("king's riders"), "{}", said(&events));
        assert!(w.story.princess.home_day.is_some());
        assert!(!w.story.princess.lost);
    }
}
