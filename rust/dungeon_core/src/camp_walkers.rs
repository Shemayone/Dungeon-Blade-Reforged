//! Other burglars on the camp roads and the moor. Their whereabouts follow the clock,
//! like the occupants of the alehouse. They have no place in the scheduler,
//! cannot be attacked and never take a square away from the player.

use crate::{Background, Dir8, GridPos, Tile, World};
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

#[derive(serde::Deserialize)]
struct FieldWalks {
    every: usize,
    trail: Vec<(i32, i32)>,
    barrow: Vec<(i32, i32)>,
}

fn field_walks() -> &'static FieldWalks {
    static WALKS: OnceLock<FieldWalks> = OnceLock::new();
    WALKS.get_or_init(|| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/field_walkers.ron");
        let source = if cfg!(debug_assertions) && file.exists() {
            std::fs::read_to_string(file).expect("reading data/field_walkers.ron")
        } else {
            include_str!("../../../data/field_walkers.ron").into()
        };
        let walks: FieldWalks = ron::from_str(&source).expect("data/field_walkers.ron");
        assert!(walks.every > 0);
        for lane in [&walks.trail, &walks.barrow] {
            // Leave room to use the post or entrance without hailing a walker.
            assert!(lane.len() > 1 && lane[0].1.abs() >= 3);
            assert!(lane.windows(2).all(|s| s[1] == (s[0].0 + 1, s[0].1)));
        }
        walks
    })
}

impl World {
    /// Only generated fields have passing burglars. Keep the lanes a
    /// function of the terrain, independent of the player's sight and
    /// movement. An unseen walker cannot be drawn, hailed or traded with.
    pub fn walkers(&self) -> Vec<CampWalker> {
        if self.at_camp() {
            return self.camp_walkers();
        }
        let mut crowd = Vec::new();
        if self.player().pos.level != 0 || self.mound_info(0).is_none() {
            return crowd;
        }
        let walks = field_walks();
        let posts = self.camp.trailhead.map(|p| (p, &walks.trail));
        let mouths = self
            .mounds()
            .iter()
            .step_by(walks.every)
            .map(|&(p, _)| (p, &walks.barrow));
        let field = self.region().map_or(0, |r| r.here);
        let level = self.current_level();
        let ghost = self.whisperer_in_view();
        for (i, (anchor, lane)) in posts.into_iter().chain(mouths).enumerate() {
            let at = |&(x, y): &(i32, i32)| anchor.offset(x, y);
            if !lane.iter().any(|offset| self.is_visible(at(offset))) {
                continue;
            }
            // The camp uses small circuit indices. Field accounts use a
            // nonzero field number, the visit and the lane within the field.
            let route = ((u64::from(self.camp.visit) << 24) | ((field as u64 + 1) << 12) | i as u64)
                as usize;
            if self.walker_recruited(route) {
                continue;
            }
            let closed = |offset: &(i32, i32)| {
                let p = at(offset);
                !level.cell(p.x, p.y).is_some_and(|c| {
                    matches!(c.tile, Tile::Grass { .. } | Tile::Path) && c.structures.is_empty()
                })
            };
            let Some(clear) = lane
                .split(closed)
                .filter(|s| s.len() > 1)
                .max_by_key(|s| s.len())
            else {
                continue;
            };
            let end = clear.len() - 1;
            let phase = (self.turn() as usize + end / 2 + i) % (2 * end);
            let x = phase.min(2 * end - phase);
            let pos = at(&clear[x]);
            if !self.is_visible(pos) {
                continue;
            }
            // Step round a hand, a player or loose loot on the side away
            // from the entrance. Wait in the lane if the shoulder is full.
            let shoulder = pos.offset(0, clear[x].1.signum());
            let Some(pos) = [pos, shoulder, pos.offset(-1, 0), pos.offset(1, 0)]
                .into_iter()
                .find(|&p| {
                    self.is_visible(p)
                        && Some(p) != ghost
                        && !crowd.iter().any(|w: &CampWalker| w.pos == p)
                        && level.cell(p.x, p.y).is_some_and(|c| {
                            matches!(c.tile, Tile::Grass { .. } | Tile::Path) && !c.has_entities()
                        })
                        && self.actor_at(p).is_none()
                })
            else {
                continue;
            };
            crowd.push(CampWalker {
                route,
                pos,
                background: if i == 0 {
                    Background::Ranger
                } else {
                    Background::ALL[(i + 1) % Background::ALL.len()]
                },
                facing_right: phase > 0 && phase <= end,
            });
        }
        crowd
    }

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

    #[test]
    fn moor_walkers_follow_clear_lanes_and_stay_out_of_the_fog() {
        assert!(practice().walkers().is_empty());
        let bg = Background::Thief;
        let mut w = World::new_region_game(7, "Ansa", bg.character(), Some(bg), &mut |_| {});
        let post = w.player().pos;
        let first = w.walkers()[0];
        assert!(first.route >= circuits().len());
        assert_eq!(first.pos.y, post.y - 3);
        assert!(w.route_to(first.pos.x, first.pos.y).is_some());
        let mut previous = first;
        let mut turned = false;
        for turn in 1..=field_walks().trail.len() * 2 {
            w.time = turn as u64 * crate::schedule::TURN;
            let crowd = w.walkers();
            let next = crowd[0];
            assert_eq!(first.route, next.route);
            assert!(next.pos.is_adjacent(previous.pos));
            assert_ne!(next.pos, previous.pos);
            assert_eq!(next.facing_right, next.pos.x > previous.pos.x);
            turned |= next.facing_right != first.facing_right;
            for (j, walker) in crowd.iter().enumerate() {
                let p = walker.pos;
                assert!(w.is_visible(p) && w.is_passable(p));
                assert!(!w.current_level().cell(p.x, p.y).unwrap().has_entities());
                assert_eq!(w.actor_at(p), None);
                assert!(!crowd[..j]
                    .iter()
                    .any(|a| a.pos == p || a.route == walker.route));
            }
            previous = next;
        }
        assert!(turned);
        let p = previous.pos;
        w.player_mut().pos = p;
        w.refresh_sight();
        assert!(!w.walkers().iter().any(|a| a.pos == p));
        w.player_mut().pos = post;
        w.spawn_item(ItemKind::Dagger, ItemLocation::Ground(p))
            .unwrap();
        w.refresh_sight();
        assert!(!w.walkers().iter().any(|a| a.pos == p));
        let far = w
            .mounds()
            .iter()
            .step_by(field_walks().every)
            .max_by_key(|(mouth, _)| mouth.distance(post))
            .unwrap()
            .0;
        w.player_mut().pos = far.offset(0, 2);
        w.refresh_sight();
        let far_crowd = w.walkers();
        assert!(far_crowd.iter().any(|a| a.pos.distance(far) <= 5));
        assert!(far_crowd
            .iter()
            .all(|a| a.route != first.route && w.is_visible(a.pos)));
        w.player_mut().pos = post;
        w.refresh_sight();
        w.camp.visit += 1;
        let new_visit = w.walkers()[0];
        assert_ne!(new_visit.route, first.route);
        w.region.as_mut().unwrap().here += 1;
        assert_ne!(w.walkers()[0].route, new_visit.route);
        w.player_mut().pos.level = 1;
        assert!(w.walkers().is_empty());
    }
}
