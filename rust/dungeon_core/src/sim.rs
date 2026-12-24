//! The simulation zone: who is awake to the clock.
//!
//! A field holds several hundred creatures and the looter meets a few
//! dozen of them on an expedition. Only those that could matter this
//! turn take turns: those near the looter, those of a place that has
//! been stirred up, and any that are after something, wherever they
//! are. The rest are parked. Every hundred turns the parked take one
//! coarse step, so that the far end of the maze is not frozen while the
//! near end is looted.

use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::geom::{Dir8, GridPos};
use crate::world::World;

/// How near the looter, on their own level, a creature takes turns.
pub const AWAKE_RADIUS: i32 = 60;

/// Turns between the coarse steps of the parked.
pub const COARSE_TURNS: u64 = 100;

/// Steps a parked pack of vermin strays in one coarse step.
const STRAY_STEPS: usize = 6;

impl World {
    /// Whether a creature takes turns as things stand.
    fn should_be_awake(&self, id: ActorId, stirred: &[(usize, u16)]) -> bool {
        let a = self.actor(id);
        let p = self.player().pos;
        // Hired hands and crews working a rival dig keep their own clocks.
        if self.hand_of(id).is_some() || self.expedition_member(id) {
            return true;
        }
        let close = if a.kind == ActorKind::Bogwalker {
            self.bogwalker_nearby(a.pos)
        } else {
            a.pos.level == p.level
                && (a.pos.x - p.x).abs() <= AWAKE_RADIUS
                && (a.pos.y - p.y).abs() <= AWAKE_RADIUS
        };
        if close {
            return true;
        }
        // After something, or on its way back from it.
        if !matches!(
            a.mind.state,
            State::Dormant | State::Idle | State::Patrolling | State::Guarding
        ) {
            return true;
        }
        a.grabbing || stirred.contains(&(a.pos.level, self.zone_at(a.pos)))
    }

    /// Parks and wakes creatures by where the looter is and what has
    /// been stirred up. One that wakes acts from now, not from when it
    /// was parked.
    pub(crate) fn refresh_zone(&mut self) {
        // The places whose alarm is above nothing: where the looter is,
        // and those they left with it still up.
        let mut stirred: Vec<(usize, u16)> = self
            .alarm_parked
            .iter()
            .filter(|(_, _, alarm, _)| *alarm > 0)
            .map(|(level, zone, _, _)| (*level, *zone))
            .collect();
        let (level, zone) = self.alarm_zone;
        if self.alarm_x100.get(level).copied().unwrap_or(0) > 0 {
            stirred.push((level, zone));
        }
        let now = self.time;
        for n in 1..self.actors.len() {
            if !self.actors[n].alive {
                continue;
            }
            let awake = self.should_be_awake(ActorId(n as u32), &stirred);
            let actor = &mut self.actors[n];
            if awake && actor.parked {
                actor.parked = false;
                actor.next_time = actor.next_time.max(now);
            } else if !awake {
                actor.parked = true;
            }
        }
        if self.turn() >= self.coarse_turn + COARSE_TURNS {
            self.coarse_turn = self.turn();
            self.coarse_step();
        }
    }

    /// One step for everything parked: those on a round go on to its
    /// next stop, vermin and bogwalkers stray a little.
    fn coarse_step(&mut self) {
        for n in 1..self.actors.len() {
            let actor = &self.actors[n];
            if !actor.alive || !actor.parked {
                continue;
            }
            match (actor.mind.state, actor.kind) {
                (State::Patrolling, _) if !actor.mind.route.is_empty() => {
                    let leg = (actor.mind.leg + 1) % actor.mind.route.len();
                    let stop = actor.mind.route[leg];
                    if self.creature_can_enter(stop) {
                        let actor = &mut self.actors[n];
                        actor.pos = stop;
                        actor.mind.leg = leg;
                    }
                }
                (State::Idle, ActorKind::Bogwalker) => {
                    if let Some(to) = self.bogwalker_step(ActorId(n as u32)) {
                        self.actors[n].pos = to;
                    }
                }
                (State::Idle, ActorKind::RatPack) => {
                    for _ in 0..STRAY_STEPS {
                        let roll = self.play_rng.below_incl(7) as usize;
                        let (dx, dy) = Dir8::ALL[roll].delta();
                        let to: GridPos = self.actors[n].pos.offset(dx, dy);
                        if self.creature_can_enter(to) {
                            self.actors[n].pos = to;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// How many creatures take turns as things stand.
    pub fn awake_count(&self) -> usize {
        self.actors
            .iter()
            .skip(1)
            .filter(|a| a.alive && !a.parked)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::field::CRYPTS;
    use crate::maze::MAZE;

    fn game(seed: u64) -> World {
        let thief = Background::Thief;
        World::new_game(seed, "Ansa", thief.character(), Some(thief))
    }

    #[test]
    fn on_the_moor_the_maze_sleeps() {
        let mut w = game(5);
        let all = w.actors().filter(|(_, a)| a.alive).count() - 1;
        w.perform(Action::Wait);
        // Nothing underground is within sixty tiles of anyone standing
        // on the grass: the levels are apart.
        assert!(all > 300, "{all} creatures");
        assert_eq!(w.awake_count(), 0);
        let before: Vec<u64> = w.actors().map(|(_, a)| a.next_time).collect();
        for _ in 0..20 {
            w.perform(Action::Wait);
        }
        let after: Vec<u64> = w.actors().map(|(_, a)| a.next_time).collect();
        assert_eq!(before[1..], after[1..], "a parked creature took a turn");
    }

    #[test]
    fn those_near_the_looter_wake_and_act_from_now() {
        let mut w = game(5);
        for _ in 0..30 {
            w.perform(Action::Wait);
        }
        // Set the looter down in the maze beside something.
        let (id, at) = w
            .actors()
            .find(|(_, a)| a.alive && a.pos.level == MAZE && a.kind == ActorKind::RatPack)
            .map(|(id, a)| (id, a.pos))
            .expect("rats in the maze");
        let beside = crate::field::free_beside(&w, at).expect("room beside it");
        w.player_mut().pos = beside;
        w.refresh_sight();
        w.perform(Action::Wait);
        assert!(!w.actor(id).parked);
        // It did not get thirty turns at once for the time it was away.
        assert!(w.actor(id).next_time + crate::schedule::TURN >= w.time());
        let near = w.awake_count();
        let all = w.actors().filter(|(_, a)| a.alive).count() - 1;
        assert!(near >= 1 && near < all / 2, "{near} of {all} awake");
        // Everything awake is near, or after something. One that has just got
        // home from what it was after is parked at the next look.
        w.refresh_zone();
        for (_, a) in w.actors().skip(1).filter(|(_, a)| a.alive && !a.parked) {
            let close = a.pos.level == MAZE
                && (a.pos.x - beside.x).abs() <= AWAKE_RADIUS
                && (a.pos.y - beside.y).abs() <= AWAKE_RADIUS;
            assert!(
                close || !matches!(a.mind.state, State::Dormant | State::Idle | State::Guarding),
                "{:?} at {:?} is awake",
                a.kind,
                a.pos
            );
        }
    }

    #[test]
    fn a_stirred_district_stays_awake_and_a_hunter_is_never_parked() {
        let mut w = game(5);
        w.perform(Action::Wait);
        let (far, at) = w
            .actors()
            .find(|(_, a)| a.alive && a.pos.level == MAZE)
            .map(|(id, a)| (id, a.pos))
            .unwrap();
        assert!(w.actor(far).parked);
        // Its district was left with the alarm up.
        let zone = w.zone_at(at);
        w.alarm_parked.push((MAZE, zone, 300, 0));
        w.perform(Action::Wait);
        assert!(!w.actor(far).parked);
        let in_zone = w
            .actors()
            .filter(|(_, a)| a.alive && a.pos.level == MAZE && w.zone_at(a.pos) == zone)
            .count();
        assert_eq!(w.awake_count(), in_zone);
        w.alarm_parked.clear();
        w.perform(Action::Wait);
        assert!(w.actor(far).parked);

        // One that is after something is awake wherever it is.
        let hunter = w
            .actors()
            .find(|(_, a)| a.alive && a.pos.level == CRYPTS && a.mind.state == State::Dormant)
            .map(|(id, _)| id)
            .expect("something dormant in a crypt");
        w.actors[hunter.0 as usize].mind.state = State::Investigating;
        w.actors[hunter.0 as usize].mind.last_known = Some(w.actor(hunter).pos);
        w.perform(Action::Wait);
        assert!(!w.actor(hunter).parked);
    }

    #[test]
    fn the_parked_take_a_coarse_step_every_hundred_turns() {
        let mut w = game(5);
        w.perform(Action::Wait);
        let rats: Vec<(ActorId, GridPos)> = w
            .actors()
            .filter(|(_, a)| a.alive && a.parked && a.kind == ActorKind::RatPack)
            .map(|(id, a)| (id, a.pos))
            .collect();
        assert!(rats.len() > 5, "{} packs of rats", rats.len());
        for _ in 0..COARSE_TURNS - 5 {
            w.perform(Action::Wait);
        }
        assert!(rats.iter().all(|(id, at)| w.actor(*id).pos == *at));
        for _ in 0..10 {
            w.perform(Action::Wait);
        }
        let moved = rats
            .iter()
            .filter(|(id, at)| w.actor(*id).pos != *at)
            .count();
        assert!(moved * 2 > rats.len(), "{moved} of {} strayed", rats.len());
        // Nothing strayed into a wall or onto another.
        let mut seen = std::collections::HashSet::new();
        for (_, a) in w.actors().filter(|(_, a)| a.alive) {
            assert!(w.levels[a.pos.level].tile(a.pos.x, a.pos.y).is_walkable());
            assert!(seen.insert(a.pos), "two stand at {:?}", a.pos);
        }
    }
}
