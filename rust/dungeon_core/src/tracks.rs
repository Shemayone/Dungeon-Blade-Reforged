//! What the animals leave behind them on the ground, and the snares set for
//! the small ones.
//!
//! A herd that is set down on a hexagon has come from somewhere, and its
//! prints lie on the tiles it came over, pointing the way it went: whoever
//! follows them comes to it. An animal that runs leaves prints as it goes.
//! They fade in a day or two. A snare is one of the things of `bushcraft.rs`
//! put up on the ground; what it has caught is settled once a day, for the
//! days nobody was there as well. The numbers are in `data/wildlife.ron`
//! and `data/bushcraft.ron`, the words in `data/text/wildlife.ron`.

use serde::{Deserialize, Serialize};

use crate::actor::ActorKind;
use crate::bushcraft::Raised;
use crate::country::Hex;
use crate::entity::{OpenState, StructureId, StructureKind};
use crate::field::{stage_rng, SURFACE};
use crate::geom::{Dir8, GridPos};
use crate::ground;
use crate::rng::Rng;
use crate::wildlife::{herds, Carcass};
use crate::world::{Event, World};

/// One print, or the pair of them that a tile holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Print {
    pub kind: ActorKind,
    /// The way it went: from north round by the east, 0 to 7.
    pub dir: u8,
    /// The turn it was made on.
    pub turn: u32,
}

/// Turns between two prints that still count as one trail.
const ONE_TRAIL: u32 = 400;

/// The eight ways in the order they come round.
const ROUND: [Dir8; 8] = [
    Dir8::N,
    Dir8::NE,
    Dir8::E,
    Dir8::SE,
    Dir8::S,
    Dir8::SW,
    Dir8::W,
    Dir8::NW,
];

fn dir_to(from: GridPos, to: GridPos) -> Option<u8> {
    let step = ((to.x - from.x).signum(), (to.y - from.y).signum());
    ROUND
        .iter()
        .position(|d| d.delta() == step)
        .map(|n| n as u8)
}

impl World {
    /// The print on a tile of the open country, if there is one.
    pub fn print_at(&self, at: GridPos) -> Option<Print> {
        if at.level != SURFACE || self.hexagon().is_none() {
            return None;
        }
        self.bush.patch.prints.get(&(at.x, at.y)).copied()
    }

    /// An animal goes from one tile to another.
    pub(crate) fn leave_print(&mut self, kind: ActorKind, from: GridPos, to: GridPos) {
        let leaves = kind.way().is_some_and(|w| w.print.is_some());
        if let (true, Some(dir)) = (leaves, dir_to(from, to)) {
            let turn = self.turn() as u32;
            self.bush
                .patch
                .prints
                .insert((from.x, from.y), Print { kind, dir, turn });
        }
    }

    /// The way a herd came, some hours ago, to where it is now.
    pub(crate) fn lay_trail(&mut self, kind: ActorKind, to: GridPos, rng: &mut Rng) {
        let rules = crate::wildlife::trails();
        if kind.way().is_none_or(|w| w.print.is_none()) {
            return;
        }
        let ago = rng.range(rules.ago.0 as i32, rules.ago.1 as i32) as u64;
        let turn = self.turn().saturating_sub(ago) as u32;
        // Backwards from where it stands, with a turn now and then.
        let mut heading = rng.range(0, 7);
        let mut at = to;
        for _ in 0..rng.range(rules.long.0 as i32, rules.long.1 as i32) {
            if rng.percent(22) {
                heading += if rng.percent(50) { 1 } else { 7 };
            }
            let next = [0, 1, 7, 2, 6].into_iter().find_map(|bend| {
                let (dx, dy) = ROUND[((heading + bend) % 8) as usize].delta();
                let p = at.offset(dx, dy);
                (ground::inside(p.x, p.y)
                    && self.on_open_land(p)
                    && self.village_tile(p).is_none()
                    && self.creature_can_enter(p))
                .then_some((p, (heading + bend) % 8))
            });
            let Some((from, way)) = next else {
                break;
            };
            heading = way;
            if let Some(dir) = dir_to(from, at) {
                self.bush
                    .patch
                    .prints
                    .entry((from.x, from.y))
                    .or_insert(Print { kind, dir, turn });
            }
            at = from;
        }
    }

    /// Rain, dew and other feet: old prints are gone in the morning.
    pub(crate) fn prints_fade(&mut self) {
        let oldest = self.turn().saturating_sub(crate::wildlife::trails().keep) as u32;
        self.bush.patch.prints.retain(|_, p| p.turn >= oldest);
    }

    /// What a print says to somebody who bends down to it.
    pub fn print_line(&self, print: Print) -> String {
        let words = crate::wildlife::track_words();
        let old = (self.turn() as u32).saturating_sub(print.turn);
        let age = match old {
            0..360 => &words.fresh,
            360..2400 => &words.hours,
            2400..5400 => &words.half_a_day,
            _ => &words.old,
        };
        let what = words
            .of
            .iter()
            .find(|(kind, _)| *kind == print.kind)
            .map_or(print.kind.name(), |(_, line)| line.as_str());
        words
            .line
            .replace("{what}", what)
            .replace("{dir}", ROUND[print.dir as usize % 8].name())
            .replace("{age}", age)
    }

    /// Says once what trail the looter has come upon.
    pub(crate) fn notice_prints(&mut self, events: &mut Vec<Event>) {
        let Some(print) = self.print_at(self.player().pos) else {
            return;
        };
        let noted = self.bush.patch.noted.replace((print.kind, print.turn));
        let same = noted.is_some_and(|(kind, turn)| {
            kind == print.kind && turn.abs_diff(print.turn) < ONE_TRAIL
        });
        if !same && self.sight_modifier().is_none() {
            events.push(Event::Message(self.print_line(print)));
            if matches!(print.kind, ActorKind::Wolf | ActorKind::Bear) {
                self.note_beast(print.kind);
            }
        }
    }

    // ---- snares ------------------------------------------------------------

    /// How often in a hundred a snare on a tile takes something in a night:
    /// best on a path of the animals and beside cover, and worse the more
    /// of them stand together.
    pub fn snare_chance(&self, at: GridPos) -> u32 {
        let r = crate::bushcraft::snare_rules();
        let Some(h) = self.hexagon() else {
            return 0;
        };
        if small_game(h).is_empty() {
            return 0;
        }
        let path = self.on_game_trail(at)
            || Dir8::ALL
                .iter()
                .any(|d| self.on_game_trail(at.offset(d.delta().0, d.delta().1)));
        let cover = Dir8::ALL.iter().any(|d| {
            let p = at.offset(d.delta().0, d.delta().1);
            self.levels[SURFACE].tile(p.x, p.y).growth().is_some()
        });
        let others = self
            .structures()
            .filter(|(_, s)| {
                s.kind == StructureKind::Raised(Raised::Snare)
                    && !s.gone
                    && s.pos != at
                    && s.pos.distance(at) <= r.apart
            })
            .count() as u32;
        (r.catches
            + self.kindness()
            + if path { r.on_a_path } else { 0 }
            + if cover { r.by_cover } else { 0 })
        .saturating_sub(others * r.crowded)
    }

    /// What the nights since they were last looked at have done to the
    /// snares of this ground.
    pub(crate) fn snares_by_morning(&mut self, h: Hex, today: u64) {
        let game = small_game(h);
        let set: Vec<(StructureId, GridPos, u64)> = self
            .structures()
            .filter(|(_, s)| {
                s.kind == StructureKind::Raised(Raised::Snare)
                    && !s.gone
                    && s.state == OpenState::Open
            })
            .map(|(id, s)| (id, s.pos, u64::from(s.base_turns)))
            .collect();
        let seed = self.region.as_ref().map_or(0, |r| r.seed);
        for (id, at, since) in set {
            let chance = self.snare_chance(at);
            for day in since + 1..=today {
                let mut rng = stage_rng(
                    seed ^ (h as u64) << 48 ^ day << 24 ^ (at.x as u64) << 12 ^ at.y as u64,
                    "snares",
                );
                if !rng.percent(chance) {
                    continue;
                }
                let kind = rng.choose(&game);
                // Whatever has hung there for a day or two, a fox may have
                // had.
                let left = (day..today).all(|_| rng.percent(50));
                let st = &mut self.structures[id.0 as usize];
                st.state = OpenState::Closed;
                if left {
                    let lying = self.spawn_structure(StructureKind::Carcass(kind), at);
                    self.structures[lying.0 as usize].base_turns = today as u32;
                    self.taken_from_the_herds(kind, today);
                }
                break;
            }
            let st = &mut self.structures[id.0 as usize];
            if st.state == OpenState::Open {
                st.base_turns = today as u32;
            }
        }
    }
}

/// What may go into a snare on a hexagon, each as often as it has herds.
fn small_game(h: Hex) -> Vec<Carcass> {
    herds(h)
        .into_iter()
        .filter_map(|(kind, n)| match kind {
            ActorKind::Rabbit => Some((Carcass::Rabbit, n)),
            ActorKind::Grouse => Some((Carcass::Grouse, n)),
            _ => None,
        })
        .flat_map(|(kind, n)| std::iter::repeat_n(kind, n as usize))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::bushcraft::Work;
    use crate::entity::ItemKind;
    use crate::region::MemoryShelf;
    use crate::wild::{self, tests::abroad};
    use crate::world::{Interaction, InteractionTarget};

    fn on(key: &str) -> World {
        let m = crate::country::map();
        let h = m
            .hexes()
            .find(|h| m.ground(*h).key == key && !m.is_place(*h) && !m.on_road(*h))
            .unwrap();
        let mut w = abroad(7, h);
        w.no_wandering = true;
        wild::enter(&mut w, &mut MemoryShelf::default(), &mut |_| {}).unwrap();
        w
    }

    #[test]
    fn a_trail_leads_to_the_herd_that_made_it() {
        let w = on("pines");
        assert!(w.bush.patch.prints.len() > 200);
        let mut found = 0;
        let starts: Vec<_> = w.bush.patch.prints.iter().step_by(40).collect();
        for (&(x, y), print) in &starts {
            let mut at = GridPos::new(SURFACE, x, y);
            for _ in 0..200 {
                let Some(p) = w.print_at(at) else { break };
                let (dx, dy) = ROUND[p.dir as usize].delta();
                at = at.offset(dx, dy);
            }
            found += usize::from(
                w.actors()
                    .any(|(_, a)| a.alive && a.pos.distance(at) <= 6 && a.kind == print.kind),
            );
        }
        // Where two trails cross the one may lead over into the other.
        assert!(found * 4 >= starts.len() * 3, "{found} of {}", starts.len());
    }

    #[test]
    fn prints_are_told_once_and_fade() {
        let mut w = on("pines");
        let (&(x, y), print) = w
            .bush
            .patch
            .prints
            .iter()
            .find(|(_, p)| p.kind == ActorKind::Deer)
            .unwrap();
        let line = w.print_line(*print);
        assert!(!line.contains('{'), "{line}");
        w.player_mut().pos = GridPos::new(SURFACE, x, y);
        let mut events = Vec::new();
        w.notice_prints(&mut events);
        assert!(matches!(&events[..], [Event::Message(m)] if *m == line));
        w.notice_prints(&mut events);
        assert_eq!(events.len(), 1);
        w.time += 4 * crate::schedule::TURN * 8640;
        w.prints_fade();
        assert!(w.bush.patch.prints.is_empty());
    }

    #[test]
    fn an_animal_that_runs_leaves_prints() {
        let mut w = on("pines");
        w.bush.patch.prints.clear();
        let from = w.player().pos;
        w.leave_print(ActorKind::Deer, from, from.offset(1, 0));
        w.leave_print(ActorKind::Rabbit, from.offset(3, 0), from.offset(4, 0));
        let print = w.print_at(from).unwrap();
        assert_eq!(ROUND[print.dir as usize].delta(), (1, 0));
        assert_eq!(w.bush.patch.prints.len(), 1, "a rabbit is too light");
    }

    #[test]
    fn a_snare_fills_by_the_night_and_is_set_again() {
        let mut w = on("pines");
        for a in w.actors.iter_mut().skip(1) {
            a.alive = false;
        }
        w.give(ItemKind::Snare);
        let at = w.building_place().unwrap();
        let act = |w: &mut World, target, work| {
            w.perform(Action::Interact(target, Interaction::Outdoors(work)));
            while w.task.is_some() {
                w.perform(Action::Continue);
            }
        };
        act(&mut w, InteractionTarget::Ground(at), Work::SetSnare);
        assert_eq!(w.carried_count(ItemKind::Snare), 0);
        let (id, _) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Raised(Raised::Snare))
            .unwrap();
        let h = w.hexagon().unwrap();
        assert!(w.snare_chance(at) >= crate::bushcraft::snare_rules().catches);
        // It takes nothing the day it is set, and something in the end.
        let day = w.today();
        w.snares_by_morning(h, day);
        assert_eq!(w.structure(id).state, OpenState::Open);
        let caught = (day + 1..day + 40)
            .find(|d| {
                w.snares_by_morning(h, *d);
                w.structure(id).state == OpenState::Closed
            })
            .unwrap();
        assert!(caught > day);
        assert!(w.structures().any(|(_, s)| {
            s.pos == at && !s.gone && matches!(s.kind, StructureKind::Carcass(_))
        }));
        act(&mut w, InteractionTarget::Structure(id), Work::Reset);
        assert_eq!(w.structure(id).state, OpenState::Open);
        act(&mut w, InteractionTarget::Structure(id), Work::TakeDown);
        assert_eq!(w.carried_count(ItemKind::Snare), 1);
        assert!(w.structure(id).gone);
    }

    #[test]
    fn snares_take_about_as_many_as_they_should_and_crowd_each_other() {
        let mut w = on("pines");
        let h = w.hexagon().unwrap();
        let at = w.building_place().unwrap();
        let chance = w.snare_chance(at);
        let id = w.spawn_structure(StructureKind::Raised(Raised::Snare), at);
        let mut taken = 0;
        for day in 100..500 {
            let st = &mut w.structures[id.0 as usize];
            (st.state, st.base_turns) = (OpenState::Open, day - 1);
            w.snares_by_morning(h, u64::from(day));
            taken += u32::from(w.structure(id).state == OpenState::Closed);
        }
        assert!((taken / 4).abs_diff(chance) < 8, "{taken} of 400, {chance}");
        let next = w.free_near(at.offset(2, 0), 2).unwrap();
        assert!(w.snare_chance(next) < 100);
        let alone = w.snare_chance(next) + crate::bushcraft::snare_rules().crowded;
        w.remove_structure(id);
        assert_eq!(w.snare_chance(next), alone);
    }
}
