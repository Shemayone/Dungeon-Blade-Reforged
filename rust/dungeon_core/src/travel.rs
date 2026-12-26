//! Going back the way that is known, and what the looter writes down.
//!
//! A travel order walks the looter to a remembered cell of the level
//! they are on, over remembered cells only, a step a turn. It is laid
//! down by anything that would make a careful walker stop: a creature
//! coming into view, a noise, a blow, a wound, a failing light, a
//! district not walked before, dusk. Chalk marks are made in the world
//! and stay there; notes are made on the map and cost nothing.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::ActorId;
use crate::entity::{ItemKind, StructureKind, Stuck};
use crate::geom::{Dir8, GridPos};
use crate::world::{Event, World};

/// How the line begins that a walk sets out with, and the line it ends
/// with. A walk of a few steps ordered by a click has no need of either.
pub const SET_OUT: &str = "You set out:";
pub const ARRIVED: &str = "You are there.";

/// A walk in hand: the cells still to step on, last first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Travel {
    pub(crate) route: Vec<(i32, i32)>,
    /// What was in view when the walk began, and so is no news.
    pub(crate) known: Vec<ActorId>,
    /// Times in a row a step did not move the looter.
    pub(crate) balked: u8,
}

impl Travel {
    /// Steps left to take.
    pub fn left(&self) -> usize {
        self.route.len()
    }
}

/// Something written down: chalk on the stone, or a note on the map.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    pub pos: GridPos,
    /// Chalk is there in the world for anyone to read. A note is only
    /// on the looter's map.
    pub chalk: bool,
    /// What it says. Chalk without words is an arrow and no more.
    pub text: String,
}

/// The longest note the map takes.
pub const NOTE_LENGTH: usize = 40;
/// Marks a stick of chalk makes before it is a stub.
pub const CHALK_MARKS: u8 = 20;

/// The cells from `from` to `goal`, both ends left out of and put into
/// the route in that order, over cells that `open` allows. `None` when
/// there is no such way.
pub fn route(
    from: (i32, i32),
    goal: (i32, i32),
    open: impl Fn(i32, i32) -> bool,
) -> Option<Vec<(i32, i32)>> {
    route_edges(from, goal, open, |_, _| true)
}

fn route_edges(
    from: (i32, i32),
    goal: (i32, i32),
    open: impl Fn(i32, i32) -> bool,
    edge: impl Fn((i32, i32), (i32, i32)) -> bool,
) -> Option<Vec<(i32, i32)>> {
    if from == goal {
        return Some(Vec::new());
    }
    let far = |a: (i32, i32)| (a.0 - goal.0).abs().max((a.1 - goal.1).abs());
    let mut frontier = BinaryHeap::new();
    let mut came: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
    let mut cost_to: HashMap<(i32, i32), i32> = HashMap::new();
    frontier.push(Reverse((far(from), 0, from)));
    cost_to.insert(from, 0);
    while let Some(Reverse((_, so_far, cell))) = frontier.pop() {
        if cell == goal {
            let mut back = vec![cell];
            let mut step = cell;
            while let Some(prev) = came.get(&step) {
                if *prev == from {
                    break;
                }
                back.push(*prev);
                step = *prev;
            }
            // Last step first, so the next is taken off the end.
            return Some(back);
        }
        if so_far > cost_to[&cell] {
            continue;
        }
        for dy in -1..=1 {
            for dx in -1..=1 {
                let next = (cell.0 + dx, cell.1 + dy);
                if next == cell || !open(next.0, next.1) || !edge(cell, next) {
                    continue;
                }
                // A straight step is a little shorter than a slant, so
                // routes do not wander.
                let step = so_far + if dx == 0 || dy == 0 { 10 } else { 11 };
                if cost_to.get(&next).is_none_or(|c| step < *c) {
                    cost_to.insert(next, step);
                    came.insert(next, cell);
                    frontier.push(Reverse((step + far(next) * 10, step, next)));
                }
            }
        }
    }
    None
}

impl World {
    /// The walk in hand, if there is one.
    pub fn walk(&self) -> Option<&Travel> {
        self.travel.as_ref()
    }

    /// Chalk marks and map notes, of every level.
    pub fn marks(&self) -> &[Mark] {
        &self.marks
    }

    /// Whether the looter knows a cell as somewhere to walk: seen, with
    /// a floor, and nothing known to stand in the way but a door that
    /// opens.
    fn known_way(&self, pos: GridPos) -> bool {
        let Some(cell) = self.levels[pos.level].cell(pos.x, pos.y) else {
            return false;
        };
        if self.camp_tile(pos) == Some('x') || !self.is_remembered(pos) || !cell.tile.is_walkable()
        {
            return false;
        }
        cell.structures.iter().all(|s| {
            let st = self.structure(*s);
            if st.hidden || !st.blocks_movement() {
                return true;
            }
            st.kind == StructureKind::Door && !st.locked && st.stuck != Stuck::Known
        })
    }

    /// The way the looter would walk to a cell of this level, or `None`.
    pub fn route_to(&self, x: i32, y: i32) -> Option<Vec<(i32, i32)>> {
        let here = self.player().pos;
        let goal = GridPos::new(here.level, x, y);
        if !self.known_way(goal) {
            return None;
        }
        let at = |(x, y)| GridPos::new(here.level, x, y);
        let traps: HashSet<(i32, i32)> = self
            .traps()
            .iter()
            .filter(|t| t.pos.level == here.level && self.known_trap_ahead(t.pos).is_some())
            .map(|t| (t.pos.x, t.pos.y))
            .collect();
        // Round a trap the looter knows of, if there is a way round.
        let way = |past: bool| {
            route_edges(
                (here.x, here.y),
                (x, y),
                |x, y| self.known_way(at((x, y))) && (past || !traps.contains(&(x, y))),
                |a, b| self.camp_edge(at(a), at(b)),
            )
        };
        way(false).or_else(|| (!traps.is_empty()).then(|| way(true)).flatten())
    }

    /// Sets out for a remembered cell and takes the first step.
    pub(crate) fn start_travel(&mut self, x: i32, y: i32, events: &mut Vec<Event>) -> u32 {
        let here = self.player().pos;
        if (here.x, here.y) == (x, y) {
            events.push(Event::Message("You are there already.".into()));
            return cost::FREE;
        }
        if self.in_pit() || self.held_by().is_some() || self.player().health.is_down() {
            events.push(Event::Message("You are going nowhere like this.".into()));
            return cost::FREE;
        }
        if let Some(seen) = self.creature_in_view(&[]) {
            events.push(Event::Message(format!(
                "Not with a {} in sight.",
                self.actor(seen).kind.name()
            )));
            return cost::FREE;
        }
        let Some(route) = self.route_to(x, y) else {
            events.push(Event::Message("You know no way there.".into()));
            return cost::FREE;
        };
        events.push(Event::Message(format!(
            "{SET_OUT} {} {} by the way you know.",
            route.len(),
            if route.len() == 1 { "step" } else { "steps" }
        )));
        self.travel = Some(Travel {
            route,
            known: Vec::new(),
            balked: 0,
        });
        self.travel_step(events)
    }

    /// One more step of the walk.
    pub(crate) fn travel_step(&mut self, events: &mut Vec<Event>) -> u32 {
        let Some(travel) = &mut self.travel else {
            events.push(Event::Message("You have no work in hand.".into()));
            return cost::FREE;
        };
        let Some(next) = travel.route.last().copied() else {
            self.travel = None;
            return cost::FREE;
        };
        let here = self.player().pos;
        let delta = (next.0 - here.x, next.1 - here.y);
        let Some(dir) = Dir8::ALL.into_iter().find(|d| d.delta() == delta) else {
            self.travel = None;
            events.push(Event::Message("You have lost the way.".into()));
            return cost::FREE;
        };
        // Never into something standing there unseen: that is a blow.
        let there = GridPos::new(here.level, next.0, next.1);
        if self.actor_at(there).is_some() {
            self.travel = None;
            events.push(Event::Message(
                "Something stands in the way. You stop.".into(),
            ));
            return cost::FREE;
        }
        // Nor under a blade, nor out over a drop, without thinking of it.
        if self.under_a_work(there) || self.is_span(there) && !self.is_span(here) {
            self.travel = None;
            events.push(Event::Message(crate::engines::words().travel_stops.clone()));
            return cost::FREE;
        }
        let spent = self.player_step_walking(dir, events);
        let now = self.player().pos;
        let open_now = self.is_passable(there);
        let Some(travel) = &mut self.travel else {
            return spent;
        };
        if (now.x, now.y) == next && now.level == here.level {
            travel.route.pop();
            travel.balked = 0;
            if travel.route.is_empty() {
                self.travel = None;
                events.push(Event::Message(ARRIVED.into()));
            }
        } else if now != here || spent == cost::FREE || travel.balked >= 1 {
            // Somewhere else altogether, or a way that is shut.
            self.travel = None;
            if now == here {
                events.push(Event::Message(
                    "The way is not as you remember it. You stop.".into(),
                ));
            }
        } else if open_now {
            // A door took the turn to open; the step comes next.
            travel.balked += 1;
        } else {
            self.travel = None;
            events.push(Event::Message("The way is shut. You stop.".into()));
        }
        spent
    }

    /// Lays the walk down, saying so.
    pub(crate) fn stop_travel(&mut self, events: &mut Vec<Event>) {
        if let Some(travel) = self.travel.take() {
            events.push(Event::Message(format!(
                "You stop, {} steps short.",
                travel.route.len()
            )));
        }
    }

    /// A living creature in view that is not among those already known.
    fn creature_in_view(&self, known: &[ActorId]) -> Option<ActorId> {
        self.actors()
            .find(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.kind.stats().is_some()
                    && !a.kind.is_shy()
                    && self.is_visible(a.pos)
                    && !known.contains(id)
            })
            .map(|(id, _)| id)
    }

    /// Whether what just happened stops the looter in their tracks.
    /// Called once the world has had its turn.
    pub(crate) fn interrupt_travel(&mut self, events: &mut Vec<Event>) {
        let Some(travel) = &self.travel else {
            return;
        };
        // The walk's own lines are no news; anything else said is.
        let own = |text: &str| text.starts_with(SET_OUT);
        let why = events.iter().find_map(|e| match e {
            Event::Spotted(_) => Some("You have been seen."),
            Event::Attack(_) => Some("You are attacked."),
            Event::Heard(_) => Some("You stop to listen."),
            Event::Check(_) => Some("You stop where you are."),
            Event::LevelChanged { .. } | Event::Travelled { .. } => Some(""),
            // A door on the way says it opens, and that is no news.
            Event::Message(text) if !own(text) && travel.balked == 0 => Some(""),
            _ => None,
        });
        let why = why.or_else(|| {
            self.creature_in_view(&travel.known)
                .map(|_| "Something moves ahead.")
        });
        let why = why.or_else(|| {
            let health = &self.player().health;
            (health.is_down() || health.is_bleeding()).then_some("You are bleeding.")
        });
        let why = why.or_else(|| (self.player().stamina <= 0).then_some("You are spent."));
        if let Some(why) = why {
            let left = self.travel.take().map_or(0, |t| t.route.len());
            if left > 0 {
                let said = if why.is_empty() {
                    format!("You stop, {left} steps short.")
                } else {
                    format!("{why} You stop, {left} steps short.")
                };
                events.push(Event::Message(said));
            }
        }
    }

    /// What the next chalk mark is to say. Without it the mark is an
    /// arrow and no more.
    pub fn chalk_words(&mut self, text: &str) {
        self.chalk_text = text.trim().chars().take(NOTE_LENGTH).collect();
    }

    /// Chalks the stone where the looter stands.
    pub(crate) fn chalk_mark(&mut self, events: &mut Vec<Event>) -> u32 {
        let text = std::mem::take(&mut self.chalk_text);
        let at = self.player().pos;
        if self.at_camp() {
            events.push(Event::Message(
                "Nobody in camp wants your marks on their walls.".into(),
            ));
            return cost::FREE;
        }
        let Some((chalk, _)) = self.best_tool(ItemKind::Chalk) else {
            events.push(Event::Message("You have no chalk.".into()));
            return cost::FREE;
        };
        self.marks.retain(|m| !(m.chalk && m.pos == at));
        self.marks.push(Mark {
            pos: at,
            chalk: true,
            text: text.clone(),
        });
        self.chalk_used += 1;
        if self.chalk_used >= CHALK_MARKS {
            self.chalk_used = 0;
            self.destroy_item(chalk);
            events.push(Event::Message(
                "You chalk your mark. The stick is down to a stub and you drop it.".into(),
            ));
        } else if text.is_empty() {
            events.push(Event::Message("You chalk your mark on the stone.".into()));
        } else {
            events.push(Event::Message(format!("You chalk on the stone: {text}")));
        }
        cost::WAIT
    }

    /// Writes a note on the map at a remembered cell of this level, or
    /// with no words rubs out the one there. Takes no time.
    pub fn write_note(&mut self, x: i32, y: i32, text: &str) -> Vec<Event> {
        let mut events = Vec::new();
        let pos = GridPos::new(self.player().pos.level, x, y);
        let text: String = text.trim().chars().take(NOTE_LENGTH).collect();
        let had = self.marks.len();
        self.marks.retain(|m| m.chalk || m.pos != pos);
        if text.is_empty() {
            if self.marks.len() < had {
                events.push(Event::Message("You strike the note from your map.".into()));
            }
            return events;
        }
        if !self.is_remembered(pos) {
            events.push(Event::Message(
                "You have not been there to know what to write.".into(),
            ));
            return events;
        }
        self.marks.push(Mark {
            pos,
            chalk: false,
            text: text.clone(),
        });
        events.push(Event::Message(format!("You note on your map: {text}")));
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::actor::ActorKind;
    use crate::background::Background;
    use crate::entity::{EquipSlot, ItemLocation};

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    /// Two rooms and a long way round between them.
    fn two_rooms() -> World {
        let rows: &[&str] = &[
            "###############",
            "#@....#.......#",
            "#.....#.......#",
            "#.....#.......#",
            "#..#######....#",
            "#.............#",
            "###############",
        ];
        let mut w = World::from_rows(rows, Background::Thief, 3);
        w.no_wandering = true;
        w.refresh_sight();
        w
    }

    /// Remembers the whole level, as if it had been walked.
    fn walked(w: &mut World) {
        let level = &mut w.levels[1];
        for i in 0..(level.width * level.height) as usize {
            level.remember(i);
        }
    }

    #[test]
    fn a_known_trap_is_walked_round_where_there_is_a_way_round() {
        let pit = |found: bool, y: i32| {
            let mut w = two_rooms();
            walked(&mut w);
            let n = w.add_trap(crate::trap::TrapKind::ALL[0], at(3, y), 1);
            w.traps[n].found = found;
            w
        };
        // In the open: round it once it is known, and nobody dodges what
        // they do not know of.
        let w = pit(true, 1);
        let way = w.route_to(5, 1).unwrap();
        assert!(!way.contains(&(3, 1)), "{way:?}");
        assert!(w.route_to(3, 1).is_some(), "it can still be walked to");
        assert!(pit(false, 1).route_to(5, 1).is_some());
        // In the one gap there is, the way goes past it as before.
        let mut w = pit(true, 1);
        w.traps[0].pos = at(1, 4);
        let other = w.add_trap(crate::trap::TrapKind::ALL[0], at(2, 4), 1);
        w.traps[other].found = true;
        assert!(w.route_to(9, 1).is_some());
    }

    /// Lights a torch and puts it in the looter's hand.
    fn light_up(w: &mut World) {
        let bag = w.player_bag().expect("a bag");
        let torch = w
            .spawn_item(ItemKind::Torch, ItemLocation::Container(bag))
            .expect("room for a torch");
        if let (Some(_), Some(left)) = (
            w.player().equipment[EquipSlot::MainHand.index()],
            w.player().equipment[EquipSlot::OffHand.index()],
        ) {
            w.destroy_item(left);
        }
        for slot in [EquipSlot::OffHand, EquipSlot::MainHand] {
            if w.player().equipment[slot.index()].is_none() {
                assert!(w.equip(torch, slot));
                break;
            }
        }
        w.items[torch.0 as usize].lit = true;
        w.refresh_sight();
    }

    fn walk_on(w: &mut World) -> Vec<Event> {
        let mut all = Vec::new();
        for _ in 0..200 {
            if w.walk().is_none() {
                break;
            }
            all.extend(w.perform(Action::Continue));
        }
        all
    }

    fn said(events: &[Event], what: &str) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(what)))
    }

    #[test]
    fn a_route_goes_round_and_is_as_short_as_it_can_be() {
        let open = |x: i32, y: i32| (0..5).contains(&x) && (0..5).contains(&y) && (x, y) != (2, 2);
        let way = route((0, 0), (4, 4), open).expect("a way");
        assert_eq!(way.first(), Some(&(4, 4)));
        // Four slanting steps with the middle shut is five.
        assert_eq!(way.len(), 5);
        assert!(!way.contains(&(2, 2)));
        assert_eq!(route((0, 0), (9, 9), open), None);
        assert_eq!(route((1, 1), (1, 1), open), Some(Vec::new()));
    }

    #[test]
    fn the_looter_walks_a_known_way_on_one_order() {
        let mut w = two_rooms();
        walked(&mut w);
        let turn = w.turn();
        let mut events = w.perform(Action::Travel(12, 1));
        assert!(said(&events, "You set out"), "{events:?}");
        assert!(w.walk().is_some());
        events.extend(walk_on(&mut w));
        assert_eq!(w.player().pos, at(12, 1));
        assert!(said(&events, "You are there."));
        // Down the west room, along the passage, up the east room.
        let steps = w.turn() - turn;
        assert!((14..=17).contains(&steps), "{steps} turns");
    }

    #[test]
    fn there_is_no_order_to_somewhere_never_seen() {
        let mut w = two_rooms();
        // From the corner of the west room the east room is unseen.
        let events = w.perform(Action::Travel(12, 1));
        assert!(said(&events, "You know no way there."), "{events:?}");
        assert!(w.walk().is_none());
        assert_eq!(w.player().pos, at(1, 1));
        // Nor into the rock.
        let events = w.perform(Action::Travel(0, 0));
        assert!(said(&events, "You know no way there."));
    }

    #[test]
    fn a_creature_coming_into_view_stops_the_walk() {
        let mut w = two_rooms();
        walked(&mut w);
        light_up(&mut w);
        w.spawn_actor(ActorKind::BoneWalker, at(12, 2));
        w.perform(Action::Travel(12, 1));
        let events = walk_on(&mut w);
        assert!(w.walk().is_none());
        assert_ne!(w.player().pos, at(12, 1), "walked on up to it");
        assert!(said(&events, "steps short"), "{events:?}");
        assert!(w.actors().all(|(_, a)| a.alive), "the walk came to blows");
        // And there is no setting out again while it is in view.
        let events = w.perform(Action::Travel(1, 1));
        assert!(said(&events, "in sight"), "{events:?}");
    }

    #[test]
    fn the_walk_never_strikes_what_stands_unseen_on_the_way() {
        let mut w = two_rooms();
        walked(&mut w);
        // In the dark, in the passage, on the way.
        let it = w.spawn_actor(ActorKind::BoneWalker, at(8, 5)).unwrap();
        w.actors[it.0 as usize].parked = true;
        w.perform(Action::Travel(12, 1));
        let events = walk_on(&mut w);
        assert!(w.walk().is_none());
        assert_ne!(w.player().pos, at(12, 1));
        assert!(
            !events.iter().any(|e| matches!(e, Event::Attack(_))),
            "{events:?}"
        );
    }

    #[test]
    fn any_other_action_lays_the_walk_down() {
        let mut w = two_rooms();
        walked(&mut w);
        w.perform(Action::Travel(12, 1));
        assert!(w.walk().is_some());
        w.perform(Action::Wait);
        assert!(w.walk().is_none());
        w.perform(Action::Travel(12, 1));
        let events = w.perform(Action::Stop);
        assert!(said(&events, "steps short"));
        assert!(w.walk().is_none());
    }

    #[test]
    fn a_shut_door_on_the_way_is_opened_and_walked_through() {
        let rows: &[&str] = &["#########", "#@......#", "#########"];
        let mut w = World::from_rows(rows, Background::Thief, 3);
        w.no_wandering = true;
        let door = w.spawn_structure(StructureKind::Door, at(4, 1));
        w.structures[door.0 as usize].stuck = Stuck::No;
        walked(&mut w);
        w.refresh_sight();
        w.perform(Action::Travel(7, 1));
        walk_on(&mut w);
        assert_eq!(w.player().pos, at(7, 1));
    }

    #[test]
    fn chalk_marks_the_stone_and_a_stick_wears_down() {
        let mut w = two_rooms();
        let events = w.perform(Action::Chalk);
        assert!(said(&events, "no chalk"));
        let bag = w.player_bag().expect("a bag");
        w.spawn_item(ItemKind::Chalk, ItemLocation::Container(bag))
            .expect("room");
        let turn = w.turn();
        w.chalk_words("this way out");
        let events = w.perform(Action::Chalk);
        assert!(said(&events, "this way out"), "{events:?}");
        assert_eq!(w.turn(), turn + 1);
        assert_eq!(
            w.marks(),
            &[Mark {
                pos: at(1, 1),
                chalk: true,
                text: "this way out".into()
            }]
        );
        // A second mark on the same stone takes the place of the first.
        w.perform(Action::Chalk);
        assert_eq!(w.marks().len(), 1);
        assert_eq!(w.marks()[0].text, "");
        for _ in 0..CHALK_MARKS {
            w.perform(Action::Chalk);
        }
        assert!(w.best_tool(ItemKind::Chalk).is_none(), "the stick lasts");
    }

    #[test]
    fn a_note_on_the_map_costs_nothing_and_can_be_struck_out() {
        let mut w = two_rooms();
        light_up(&mut w);
        let turn = w.turn();
        w.write_note(3, 2, "urns, not opened");
        assert_eq!(w.turn(), turn);
        assert_eq!(w.marks().len(), 1);
        assert!(!w.marks()[0].chalk);
        // Not where the looter has never been.
        let events = w.write_note(12, 1, "treasure?");
        assert!(said(&events, "not been there"));
        assert_eq!(w.marks().len(), 1);
        w.write_note(3, 2, "");
        assert!(w.marks().is_empty());
    }
}
