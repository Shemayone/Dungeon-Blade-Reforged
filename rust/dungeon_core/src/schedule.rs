//! The clock: who acts next, and how long an action keeps an actor busy.
//!
//! Time is counted in ticks. One turn, the time a looter needs to walk one
//! tile, is [`TURN`] ticks. Every actor carries the time at which it may act
//! again; the one with the earliest time goes next, and the player goes
//! first among equals.

use crate::actor::{Actor, ActorId};

/// Ticks in one turn.
pub const TURN: u64 = 100;

/// Ticks an action of `turns_x100` hundredths of a turn takes at `speed`
/// percent of a looter's pace. Never less than one tick, so nothing acts
/// forever within one moment.
pub fn ticks(turns_x100: u32, speed: u32) -> u64 {
    let speed = speed.max(1) as u64;
    ((turns_x100 as u64 * TURN) / speed).max(1)
}

/// The living actor due to act next: earliest time first, lowest id on
/// ties. The parked are passed over.
pub fn next_actor(actors: &[Actor]) -> Option<ActorId> {
    actors
        .iter()
        .enumerate()
        .filter(|(_, a)| a.alive && !a.parked)
        .min_by_key(|(i, a)| (a.next_time, *i))
        .map(|(i, _)| ActorId(i as u32))
}

/// Whole turns that have passed at clock time `time`.
pub fn turn_number(time: u64) -> u64 {
    time / TURN
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actor::ActorKind;
    use crate::geom::GridPos;

    fn at(kind: ActorKind, time: u64) -> Actor {
        Actor::new(kind, GridPos::new(0, 0, 0), time)
    }

    #[test]
    fn earliest_goes_first_and_player_wins_ties() {
        let mut actors = vec![at(ActorKind::Looter, 100), at(ActorKind::RatPack, 100)];
        assert_eq!(next_actor(&actors), Some(ActorId::PLAYER));
        actors[1].next_time = 99;
        assert_eq!(next_actor(&actors), Some(ActorId(1)));
        actors[1].alive = false;
        assert_eq!(next_actor(&actors), Some(ActorId::PLAYER));
    }

    #[test]
    fn faster_actors_spend_fewer_ticks() {
        assert_eq!(ticks(100, 100), 100);
        assert_eq!(ticks(100, 125), 80);
        assert_eq!(ticks(100, 50), 200);
        assert_eq!(ticks(50, 100), 50);
        assert_eq!(ticks(0, 100), 1);
    }

    #[test]
    fn a_fast_actor_gets_extra_turns() {
        // Over 400 ticks a rat at speed 125 acts five times, a looter four.
        let mut actors = vec![at(ActorKind::Looter, 0), at(ActorKind::RatPack, 0)];
        let mut acted = [0u32; 2];
        while let Some(id) = next_actor(&actors) {
            let a = &mut actors[id.0 as usize];
            if a.next_time >= 400 {
                break;
            }
            a.next_time += ticks(100, a.speed());
            acted[id.0 as usize] += 1;
        }
        assert_eq!(acted, [4, 5]);
    }
}
