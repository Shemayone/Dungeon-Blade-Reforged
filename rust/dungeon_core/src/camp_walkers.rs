//! Other burglars on the camp roads. Their whereabouts follow the clock,
//! like the occupants of the alehouse. They have no place in the scheduler,
//! cannot be attacked and never take a square away from the player.

use crate::{Background, Dir8, GridPos, World};
use std::path::Path;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CampWalker {
    pub route: usize,
    pub pos: GridPos,
    pub background: Background,
    pub facing_right: bool,
}

struct Circuit {
    background: Background,
    steps: Vec<(i32, i32)>,
}

type Stop = (u8, u8, u8);

impl Circuit {
    /// Expand the corners once, including the walk back to the start.
    fn new(background: Background, stops: Vec<Stop>) -> Self {
        assert!(
            stops.len() > 1,
            "camp_walkers.ron: short route for {background:?}"
        );
        let mut steps = Vec::new();
        for (&(x, y, wait), &(u, v, _)) in stops.iter().zip(stops.iter().cycle().skip(1)) {
            assert!(
                (x == u) != (y == v),
                "camp_walkers.ron: invalid leg from {x},{y} to {u},{v}"
            );
            let (x, y) = (i32::from(x), i32::from(y));
            let (dx, dy) = (i32::from(u) - x, i32::from(v) - y);
            steps.extend(std::iter::repeat_n((x, y), wait.into()));
            for n in 0..dx.abs() + dy.abs() {
                steps.push((x + n * dx.signum(), y + n * dy.signum()));
            }
        }
        Self { background, steps }
    }

    fn walker(&self, turn: u64, level: usize) -> CampWalker {
        let n = self.steps.len();
        let i = (turn % n as u64) as usize;
        let (x, y) = self.steps[i];
        // Keep the last horizontal facing through a pause or a vertical leg.
        let facing_right = (1..n)
            .map(|back| self.steps[(i + n - back) % n].0)
            .find(|&previous| previous != x)
            .is_none_or(|previous| previous < x);
        CampWalker {
            route: 0,
            pos: GridPos::new(level, x, y),
            background: self.background,
            facing_right,
        }
    }
}

fn circuits() -> &'static [Circuit] {
    static CIRCUITS: OnceLock<Vec<Circuit>> = OnceLock::new();
    CIRCUITS.get_or_init(|| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/camp_walkers.ron");
        let source = if cfg!(debug_assertions) && file.exists() {
            std::fs::read_to_string(file).expect("reading data/camp_walkers.ron")
        } else {
            include_str!("../../../data/camp_walkers.ron").into()
        };
        let routes: Vec<(Background, Vec<Stop>)> =
            ron::from_str(&source).expect("data/camp_walkers.ron");
        routes
            .into_iter()
            .map(|(who, stops)| Circuit::new(who, stops))
            .collect()
    })
}

impl World {
    /// The street crowd at this turn, in route order. A traveller yields
    /// to a looter or their belongings, staying within a step of the route.
    pub fn camp_walkers(&self) -> Vec<CampWalker> {
        if !self.at_camp() {
            return Vec::new();
        }
        let level = self.player().pos.level;
        let turn = self.turn();
        let mut occupied: Vec<_> = self
            .actors()
            .filter(|(_, actor)| actor.alive && actor.pos.level == level)
            .map(|(_, actor)| actor.pos)
            .collect();
        let mut crowd = Vec::with_capacity(circuits().len());
        for (index, route) in circuits().iter().enumerate() {
            if self.walker_recruited(index) {
                continue;
            }
            let mut walker = route.walker(turn, level);
            walker.route = index;
            let clear = |p: GridPos| {
                matches!(self.camp_tile(p), Some(',' | '.'))
                    && !self.reserved_entrance(p)
                    && self.is_passable(p)
                    && self
                        .current_level()
                        .cell(p.x, p.y)
                        .is_some_and(|c| !c.has_entities())
                    && !occupied.contains(&p)
            };
            if !clear(walker.pos) {
                let prev = route.walker(turn + route.steps.len() as u64 - 1, level).pos;
                let next = route.walker(turn + 1, level).pos;
                // In a one-tile lane, wait on the approach if neither
                // shoulder is clear. Never draw someone on the looter.
                let Some(beside) = Dir8::ALL
                    .into_iter()
                    .map(|dir| dir.delta())
                    .map(|(dx, dy)| walker.pos.offset(dx, dy))
                    .find(|&p| p.is_adjacent(prev) && p.is_adjacent(next) && clear(p))
                    .or_else(|| [prev, next].into_iter().find(|&p| clear(p)))
                else {
                    continue;
                };
                walker.pos = beside;
            }
            occupied.push(walker.pos);
            crowd.push(walker);
        }
        crowd
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, ItemKind, ItemLocation};

    fn practice() -> World {
        World::new_practice(
            7,
            "Ansa",
            Background::Thief.character(),
            Some(Background::Thief),
        )
    }

    #[test]
    fn every_circuit_walks_clear_of_doors_people_and_furniture() {
        let mut w = practice();
        w.start_at_camp(30);
        let level = w.player().pos.level;
        let mut occupied = std::collections::HashMap::new();
        for (i, route) in circuits().iter().enumerate() {
            let mut paused = false;
            let mut previous = route.walker(0, level);
            for turn in 1..=route.steps.len() as u64 {
                let current = route.walker(turn, level);
                let pos = current.pos;
                assert!(pos.is_adjacent(previous.pos));
                assert!(matches!(w.camp_tile(pos), Some(',' | '.')), "{current:?}");
                assert!(
                    w.is_passable(pos) && !w.reserved_entrance(pos),
                    "{current:?}"
                );
                assert!(
                    !w.current_level().cell(pos.x, pos.y).unwrap().has_entities(),
                    "{current:?}"
                );
                assert_eq!(w.actor_at(pos), None);
                assert_eq!(
                    *occupied.entry(pos).or_insert(i),
                    i,
                    "routes cross at {pos:?}"
                );
                if pos.x != previous.pos.x {
                    assert_eq!(current.facing_right, pos.x > previous.pos.x);
                }
                paused |= pos == previous.pos;
                previous = current;
            }
            assert!(paused);
            assert_eq!(previous, route.walker(0, level));
        }
    }

    #[test]
    fn a_looter_on_any_road_can_pass_the_crowd() {
        let mut w = practice();
        w.start_at_camp(30);
        let level = w.player().pos.level;
        for (i, route) in circuits().iter().enumerate() {
            for turn in 0..route.steps.len() as u64 {
                w.time = turn * crate::schedule::TURN;
                let road = route.walker(turn, level).pos;
                w.player_mut().pos = road;
                let crowd = w.camp_walkers();
                assert_eq!(crowd.len(), circuits().len(), "{road:?}");
                assert!(crowd[i].pos.is_adjacent(road));
                for (j, walker) in crowd.iter().enumerate() {
                    assert_ne!(walker.pos, road);
                    assert!(!crowd[..j].iter().any(|other| other.pos == walker.pos));
                }
            }
        }
    }

    #[test]
    fn walkers_follow_the_clock_and_yield_the_road_without_taking_a_turn() {
        let mut w = practice();
        assert!(w.camp_walkers().is_empty());
        w.start_at_camp(30);
        let before = w.camp_walkers();
        assert_eq!(before.len(), circuits().len());
        let road = before[0].pos;
        assert!(w.route_to(road.x, road.y).is_some());
        w.player_mut().pos = road;
        w.refresh_sight();
        let aside = w.camp_walkers();
        assert_eq!(aside.len(), before.len());
        assert!(aside[0].pos.is_adjacent(road));
        assert!(!aside.iter().any(|a| a.pos == road));
        let dropped = before[1].pos;
        w.spawn_item(ItemKind::Dagger, ItemLocation::Ground(dropped))
            .unwrap();
        let save = postcard::to_allocvec(&w).unwrap();
        let restored: World = postcard::from_bytes(&save).unwrap();
        let crowd = w.camp_walkers();
        assert!(!crowd.iter().any(|a| a.pos == dropped));
        assert_eq!(crowd, restored.camp_walkers());
        assert_eq!(save, postcard::to_allocvec(&w).unwrap());
        w.perform(Action::Wait);
        assert_ne!(w.camp_walkers(), crowd);
    }
}
