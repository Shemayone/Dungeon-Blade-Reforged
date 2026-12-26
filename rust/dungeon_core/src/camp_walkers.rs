//! Other burglars on the camp roads and the moor. Their whereabouts follow the clock,
//! like the occupants of the alehouse. They have no place in the scheduler,
//! cannot be attacked and never take a square away from the player.

use crate::light::{turn_of_day, DAY_TURNS, NIGHT_TURNS};
use crate::settlement::Plot;
use crate::{Background, Dir8, GridPos, Tile, World};
use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CampWalker {
    pub route: usize,
    pub pos: GridPos,
    pub background: Background,
    pub facing_right: bool,
    pub activity: Activity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize)]
pub enum Activity {
    Walking,
    Mug,
    BeerSkin,
    Water,
    Sleep,
}

struct Circuit {
    background: Background,
    steps: Vec<(i32, i32)>,
    trips: Vec<Trip>,
}

type Stop = (u8, u8, u8);
type Errand = (u64, u64, Activity, (i32, i32));

struct Trip {
    leave: u64,
    back: u64,
    activity: Activity,
    path: Vec<GridPos>,
}

/// Plan each there-and-back trip once on the permanent ground plan.
/// Enter only the destination tent, using its flap even on the way home.
fn trip_path(from: (i32, i32), to: (i32, i32)) -> Vec<GridPos> {
    let map = &crate::data::data().camp;
    let start = GridPos::new(0, from.0, from.1);
    let end = GridPos::new(0, to.0, to.1);
    let destination = map.plot(end.x, end.y);
    let mut queue = VecDeque::from([start]);
    let mut previous = HashMap::from([(start, start)]);
    while let Some(p) = queue.pop_front() {
        if p == end {
            let mut path = vec![end];
            let mut step = end;
            while step != start {
                step = previous[&step];
                path.push(step);
            }
            path.reverse();
            return path;
        }
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let q = p.offset(dx, dy);
            let plot = map.plot(q.x, q.y);
            let tile = map
                .map
                .get(q.y as usize)
                .and_then(|row| row.as_bytes().get(q.x as usize));
            if previous.contains_key(&q)
                || plot.is_some() && plot != destination
                || !Plot::connects(p, q, map.plot(p.x, p.y), plot)
                || (q != end && !matches!(tile, Some(b'.' | b',')))
            {
                continue;
            }
            previous.insert(q, p);
            queue.push_back(q);
        }
    }
    panic!("camp_walkers.ron: no way from {from:?} to {to:?}");
}

impl Circuit {
    /// Expand the corners once, including the walk back to the start.
    fn new(background: Background, stops: Vec<Stop>, errands: Vec<Errand>) -> Self {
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
        // Leave and rejoin at the same corner so nobody jumps across the
        // lane when their business is done. Dawn restarts every circuit.
        let lap = steps.len() as u64;
        let mut trips = Vec::new();
        let mut last = 0;
        for (leave, back, activity, to) in errands {
            let leave = leave.div_ceil(lap) * lap;
            let back = (back.div_ceil(lap) * lap).min(DAY_TURNS + NIGHT_TURNS);
            let path = trip_path(steps[0], to);
            assert!(
                last <= leave && leave + 2 * path.len() as u64 <= back,
                "camp_walkers.ron: no time for {background:?} to visit {to:?}"
            );
            trips.push(Trip {
                leave,
                back,
                activity,
                path,
            });
            last = back;
        }
        Self {
            background,
            steps,
            trips,
        }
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
            activity: Activity::Walking,
        }
    }

    fn scheduled(&self, turn: u64, level: usize) -> CampWalker {
        let t = turn_of_day(turn);
        let Some(trip) = self
            .trips
            .iter()
            .find(|trip| (trip.leave..trip.back).contains(&t))
        else {
            return self.walker(t, level);
        };
        let out = t - trip.leave;
        let home = trip.back - t;
        let last = trip.path.len() - 1;
        let n = (out.min(home) as usize).min(last);
        let pos = GridPos {
            level,
            ..trip.path[n]
        };
        let activity = if n == last {
            trip.activity
        } else {
            Activity::Walking
        };
        let facing_right = if n == last {
            !matches!(activity, Activity::BeerSkin)
        } else {
            (trip.path[n + 1].x >= pos.x) == (out < home)
        };
        CampWalker {
            route: 0,
            pos,
            background: self.background,
            facing_right,
            activity,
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
        let routes: Vec<(Background, Vec<Stop>, Vec<Errand>)> =
            ron::from_str(&source).expect("data/camp_walkers.ron");
        routes
            .into_iter()
            .map(|(who, stops, trips)| Circuit::new(who, stops, trips))
            .collect()
    })
}

/// Silver already paid at the counter today. Use the actual arrival,
/// including the walk from the street, and never charge for well water.
pub(crate) fn purchases(route: usize, turn: u64) -> u32 {
    use crate::camp::Fare;
    let Some(circuit) = circuits().get(route) else {
        return 0; // A field walker.
    };
    circuit
        .trips
        .iter()
        .filter(|t| turn_of_day(turn) >= t.leave + t.path.len() as u64 - 1)
        .filter_map(|t| match t.activity {
            Activity::Mug => Some(Fare::Mug),
            Activity::BeerSkin => Some(Fare::Beer),
            _ => None,
        })
        .map(|fare| crate::data::data().camp.fare[fare as usize].tenths)
        .sum()
}

/// The class of whoever walks a route, in camp or on the moor.
pub(crate) fn class_of(route: usize) -> Background {
    if let Some(circuit) = circuits().get(route) {
        return circuit.background;
    }
    match route & 0xfff {
        0 => Background::Ranger,
        lane => Background::ALL[(lane + 1) % Background::ALL.len()],
    }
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
            let mut crowd = self.camp_walkers();
            crowd.retain(|w| !self.covered(w.pos));
            return crowd;
        }
        let mut crowd = Vec::new();
        // Nor does anybody pass a lone cairn: no crew knows of it.
        let wild = self.in_the_wild().is_some();
        if self.player().pos.level != 0 || self.mound_info(0).is_none() || wild {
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
                background: class_of(route),
                facing_right: phase > 0 && phase <= end,
                activity: Activity::Walking,
            });
        }
        crowd
    }

    // Keep occupied beds out of the street crowd. A sleeper cannot hail
    // the looter, be hired or be reached through a closed roof.
    pub fn camp_sleepers(&self) -> impl Iterator<Item = CampWalker> + '_ {
        circuits().iter().enumerate().filter_map(|(index, route)| {
            if !self.at_camp() || self.walker_recruited(index) {
                return None;
            }
            let mut walker = route.scheduled(self.turn(), self.player().pos.level);
            walker.route = index;
            (walker.activity == Activity::Sleep && !self.covered(walker.pos)).then_some(walker)
        })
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
            let mut walker = route.scheduled(turn, level);
            if walker.activity == Activity::Sleep {
                continue;
            }
            walker.route = index;
            let clear = |p: GridPos| {
                matches!(self.camp_tile(p), Some(',' | '.'))
                    && self.camp_plot(p) == self.camp_plot(walker.pos)
                    && self.is_passable(p)
                    && self
                        .current_level()
                        .cell(p.x, p.y)
                        .is_some_and(|c| !c.has_entities())
                    && !occupied.contains(&p)
            };
            if !clear(walker.pos) {
                let prev = route
                    .scheduled(turn + DAY_TURNS + NIGHT_TURNS - 1, level)
                    .pos;
                let next = route.scheduled(turn + 1, level).pos;
                // In a one-tile lane, wait on the approach if neither
                // shoulder is clear. Never draw someone on the looter.
                let Some(beside) = Dir8::ALL
                    .into_iter()
                    .map(|dir| dir.delta())
                    .map(|(dx, dy)| walker.pos.offset(dx, dy))
                    .find(|&p| {
                        p.is_adjacent(prev)
                            && p.is_adjacent(next)
                            && clear(p)
                            && self.camp_edge(p, prev)
                            && self.camp_edge(p, next)
                            && (self.camp_plot(p).is_some() || !self.reserved_entrance(p))
                    })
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
    fn customers_walk_through_the_flap_pay_on_arrival_and_return_by_dawn() {
        use crate::camp::Fare;
        use Activity::*;
        let mut w = practice();
        w.start_at_camp(30);
        let level = w.player().pos.level;
        let mut beds = std::collections::HashSet::new();
        for (i, route) in circuits().iter().enumerate() {
            let mut last = route.scheduled(0, level);
            let mut paid = 0;
            let mut filled = false;
            let mut mug = false;
            for turn in 1..DAY_TURNS + NIGHT_TURNS {
                let current = route.scheduled(turn, level);
                let p = current.pos;
                assert!(
                    last.pos.is_adjacent(p) && w.camp_edge(last.pos, p),
                    "{last:?} to {current:?}"
                );
                if current.activity != Sleep {
                    assert!(w.is_passable(p), "{current:?}");
                }
                if current.activity != last.activity {
                    if matches!(current.activity, Water | BeerSkin) {
                        assert!(!filled, "a second fill without emptying the skin");
                        filled = true;
                    }
                    match current.activity {
                        Mug | BeerSkin => {
                            assert_eq!(
                                w.table_service(p.offset(0, -1)),
                                Some(crate::Trader::Keeper)
                            );
                            let fare = if current.activity == Mug {
                                assert!(!mug);
                                mug = true;
                                Fare::Mug
                            } else {
                                Fare::Beer
                            };
                            paid += crate::data::data().camp.fare[fare as usize].tenths;
                        }
                        Water => assert!([-1, 1]
                            .iter()
                            .any(|&dx| w.camp_tile(p.offset(dx, 0)) == Some('u'))),
                        Sleep => {
                            assert_eq!(w.camp_tile(p), Some('1'));
                            assert!(beds.insert(p));
                        }
                        Walking => (),
                    }
                }
                assert_eq!(purchases(i, turn), paid);
                last = current;
            }
            assert!(filled && mug);
            assert!(last
                .pos
                .is_adjacent(route.scheduled(DAY_TURNS + NIGHT_TURNS, level).pos));
            assert_eq!(purchases(i, DAY_TURNS + NIGHT_TURNS), 0);
        }
        assert_eq!(beds.len(), circuits().len());
        assert_eq!(purchases(usize::MAX, 2000), 0);
    }

    #[test]
    fn first_orders_and_occupied_beds_can_be_seen_but_never_through_canvas() {
        use crate::{Event, Interaction, InteractionTarget};
        let mut w = practice();
        w.start_at_camp(30);
        let level = w.player().pos.level;
        let pos = |x, y| GridPos::new(level, x, y);
        w.time = 70 * crate::schedule::TURN;
        assert!(w.walkers().iter().any(|w| w.activity == Activity::Water));
        assert!(!w.walkers().iter().any(|w| w.activity == Activity::Mug));
        for (x, activity, line) in [(95, Activity::Mug, "mug"), (98, Activity::BeerSkin, "beer")] {
            w.player_mut().pos = pos(if x == 95 { 96 } else { 97 }, 62);
            w.refresh_sight();
            let at = pos(x, 62);
            let customer = w.walkers().into_iter().find(|w| w.pos == at);
            let customer = customer.unwrap_or_else(|| panic!("{at:?}: {:?}", w.walkers()));
            assert_eq!(customer.activity, activity);
            assert!(w.walker_description(customer).contains(line));
            let events = w.interact(InteractionTarget::Walker(at), Interaction::Talk);
            let page = events
                .iter()
                .find_map(|e| match e {
                    Event::Dialogue(topic) => w.opening_dialogue(topic),
                    _ => None,
                })
                .unwrap()
                .0;
            assert!(page.line.contains(line));
            assert_eq!(page.name, w.walker_name(customer.route));
        }
        w.time = 4100 * crate::schedule::TURN;
        assert!(w.camp_walkers().is_empty());
        assert!(w.camp_sleepers().next().is_none(), "seen through canvas");
        // In at the flap of the tent by the south gate.
        w.player_mut().pos = pos(97, 92);
        w.refresh_sight();
        let before: Vec<_> = w.camp_sleepers().collect();
        assert_eq!(before.len(), 1);
        let guest = before[0];
        assert_eq!((guest.route, guest.pos), (0, pos(96, 92)));
        let saved = postcard::to_allocvec(&w).unwrap();
        let restored: World = postcard::from_bytes(&saved).unwrap();
        assert_eq!(restored.camp_sleepers().collect::<Vec<_>>(), before);
        assert!(w
            .camp_fitting(guest.pos)
            .unwrap()
            .contains(&w.walker_name(guest.route)));
        assert!(w.walker_at(guest.pos).is_none());
        assert!(!w
            .interactions_at(guest.pos)
            .iter()
            .any(|(_, i)| *i == Interaction::Talk));
        let (x, y) = w.camp_plot(guest.pos).unwrap().outside();
        w.player_mut().pos = pos(x, y);
        assert!(w.camp_sleepers().next().is_none());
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
