//! The dead on the stairs (milestone 14b): a creature with the `stairs`
//! trait that is hunting the looter follows them up or down by the way
//! they went, and comes back the same way. The dead come out under the
//! sky only at night: by day they stop at the foot of the way up, and
//! one caught above at dawn goes back below.
//!
//! The way the looter took between levels is the one the hired hands
//! already follow (`Hire::came_by`), so nothing new is saved.

use crate::action::cost;
use crate::actor::ActorId;
use crate::ai::State;
use crate::combat::Family;
use crate::geom::GridPos;
use crate::light::{self, DayPhase};
use crate::world::{Event, World};

/// What a stair costs a creature, in hundredths of a turn.
pub const CLIMB: u32 = 2 * cost::STEP;

impl World {
    /// Whether a creature may go to a level by a stair now: never into
    /// the camp or past the maze, and the dead into the open only after
    /// dusk.
    pub(crate) fn may_climb_to(&self, id: ActorId, level: usize) -> bool {
        if self.camp.level == Some(level) || level > crate::maze::MAZE && self.sunk_here().is_none()
        {
            return false;
        }
        let Some(stats) = self.actor(id).kind.stats() else {
            return false;
        };
        if !stats.traits.stairs {
            return false;
        }
        let dead = stats.family != Family::Living;
        !(dead && self.is_open_sky(level) && self.daylight())
    }

    /// Whether the sun is up over the field.
    pub(crate) fn daylight(&self) -> bool {
        light::day_phase(self.turn()) != DayPhase::Night
    }

    /// The hunt goes on by the stair the looter took from this level.
    /// None when it is nothing to this creature.
    pub(crate) fn follow_by_stair(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let here = self.actor(id).pos;
        let player = self.player().pos;
        if here.level == player.level {
            return None;
        }
        let (from, to) = self
            .hire
            .came_by
            .iter()
            .rev()
            .find(|(from, _)| from.level == here.level)
            .copied()?;
        if !self.may_climb_to(id, to.level) {
            return None;
        }
        if here.distance(from) > 1 {
            // Going after the looter is still the hunt.
            let now = self.time;
            self.actors[id.0 as usize].mind.seen_at = now;
            return Some(self.step_toward(id, from, events).unwrap_or(cost::WAIT));
        }
        if self.stopped_by_ward(id, from, events) || self.stopped_by_ward(id, to, events) {
            return Some(cost::WAIT);
        }
        Some(self.climb_stair(id, to, true, events))
    }

    /// Takes a creature by a stair to the cell beside `to`.
    fn climb_stair(
        &mut self,
        id: ActorId,
        to: GridPos,
        hunting: bool,
        events: &mut Vec<Event>,
    ) -> u32 {
        let here = self.actor(id).pos;
        let Some(at) = self.free_near(to, 3) else {
            return cost::WAIT;
        };
        let up = to.level < here.level;
        let now = self.time;
        let actor = &mut self.actors[id.0 as usize];
        actor.pos = at;
        if hunting {
            actor.mind.last_known = Some(to);
            actor.mind.seen_at = now;
        }
        events.push(Event::ActorMoved {
            actor: id,
            from: here,
            to: at,
        });
        if hunting && self.is_visible(at) {
            let name = self.actor_name(id);
            let way = if up { "up" } else { "down" };
            events.push(Event::Message(format!("The {name} comes {way} after you.")));
        }
        CLIMB
    }

    /// One turn of a creature that is away from the level of its home:
    /// the dead turn from daylight, and whatever has stopped hunting
    /// goes back by the way it came. None when it is at home.
    pub(crate) fn way_back(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let (here, home, state, kind) = {
            let a = self.actor(id);
            (a.pos, a.mind.home, a.mind.state, a.kind)
        };
        if here.level == home.level {
            return None;
        }
        let stats = kind.stats()?;
        if !stats.traits.stairs {
            return None;
        }
        let dead = stats.family != Family::Living;
        if state == State::Hunting {
            if !(dead && self.is_open_sky(here.level) && self.daylight()) {
                return None;
            }
            // Caught above by the dawn.
            if self.is_visible(here) {
                let name = self.actor_name(id);
                events.push(Event::Message(format!(
                    "The {name} turns from the light and goes back below."
                )));
            }
            let actor = &mut self.actors[id.0 as usize];
            actor.grabbing = false;
            actor.mind.state = State::Returning;
            actor.mind.last_known = None;
            events.push(Event::Lost(id));
        } else if state != State::Returning {
            self.actors[id.0 as usize].mind.state = State::Returning;
        }
        // The way between this level and the one below or above it,
        // toward home, as the looter went it.
        let way = self
            .hire
            .came_by
            .iter()
            .rev()
            .find(|(from, to)| {
                to.level == here.level
                    && from.level.abs_diff(home.level) < here.level.abs_diff(home.level)
            })
            .copied();
        match way {
            Some((from, to)) => {
                if here.distance(to) > 1 {
                    if let Some(spent) = self.step_toward(id, to, events) {
                        return Some(spent);
                    }
                }
                if self.stopped_by_ward(id, to, events) || self.stopped_by_ward(id, from, events) {
                    return Some(cost::WAIT);
                }
                Some(self.climb_stair(id, from, false, events))
            }
            None => {
                // The way is forgotten: once nobody sees it, it is home.
                if self.is_visible(here) {
                    return Some(cost::WAIT);
                }
                let at = if self.actor_at(home).is_none() {
                    Some(home)
                } else {
                    self.free_near(home, 3)
                };
                if let Some(at) = at {
                    self.actors[id.0 as usize].pos = at;
                }
                Some(cost::WAIT)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::actor::ActorKind;

    /// A field, the looter at a mound's way down and a ghoul hunting
    /// them in the crypts below.
    fn below_with(kind: ActorKind, night: bool) -> (World, ActorId, GridPos, GridPos) {
        let mut w = crate::field::generate(3, &crate::field::FieldParams::default());
        w.no_wandering = true;
        for actor in w.actors.iter_mut().skip(1) {
            actor.alive = false;
        }
        let whole = light::DAY_TURNS + light::NIGHT_TURNS;
        let at = if night { light::DAY_TURNS + 400 } else { 300 };
        w.time = (whole + at) * crate::schedule::TURN;
        let now = w.time;
        w.player_mut().next_time = now;
        // The first mound's mouth and the cell under it.
        let (mouth, _) = w.mounds[0];
        let stand = crate::geom::Dir8::ALL
            .into_iter()
            .map(|d| mouth.offset(d.delta().0, d.delta().1))
            .find(|p| w.is_passable(*p))
            .expect("ground by the mouth");
        w.player_mut().pos = stand;
        // Into the crypts under it, standing on the way up.
        let below = GridPos::new(crate::field::CRYPTS, mouth.x, mouth.y);
        assert!(
            w.levels[below.level]
                .tile(below.x, below.y)
                .level_change()
                .is_some(),
            "a way up under the mouth"
        );
        w.player_mut().pos = below;
        w.perform(Action::Wait);
        let near = w.free_near(below, 3).expect("room below");
        let mut events = Vec::new();
        let id = w.spawn_actor(kind, near).expect("a creature");
        w.actors[id.0 as usize].next_time = now;
        w.start_hunting(id, false, &mut events);
        (w, id, stand, below)
    }

    #[test]
    fn a_ghoul_follows_up_the_mound_by_night_and_not_by_day() {
        for night in [true, false] {
            let (mut w, id, _, _) = below_with(ActorKind::Ghoul, night);
            w.perform(Action::TakeStair);
            assert_eq!(w.player().pos.level, crate::field::SURFACE);
            let mut came = false;
            for _ in 0..12 {
                w.perform(Action::Wait);
                if w.actor(id).pos.level == crate::field::SURFACE {
                    came = true;
                    break;
                }
            }
            assert_eq!(came, night, "night {night}");
        }
    }

    #[test]
    fn a_ward_on_either_landing_stops_a_hunting_ghoul_but_lets_the_looter_pass() {
        for level in [crate::field::SURFACE, crate::field::CRYPTS] {
            let (mut w, id, _, below) = below_with(ActorKind::Ghoul, true);
            w.sorcery.wards.push(crate::rite::Ward {
                pos: GridPos::new(level, below.x, below.y),
                until: w.turn() + 100,
                tier: 6,
                told: false,
            });
            w.perform(Action::TakeStair);
            assert_eq!(w.player().pos.level, crate::field::SURFACE);
            for _ in 0..12 {
                w.perform(Action::Wait);
                assert_eq!(w.actor(id).pos.level, crate::field::CRYPTS);
            }
        }
    }

    #[test]
    fn a_bone_walker_does_not_take_stairs() {
        let (mut w, id, _, _) = below_with(ActorKind::BoneWalker, true);
        w.perform(Action::TakeStair);
        for _ in 0..12 {
            w.perform(Action::Wait);
        }
        assert_eq!(w.actor(id).pos.level, crate::field::CRYPTS);
    }

    #[test]
    fn caught_above_at_dawn_the_dead_go_back_below() {
        let (mut w, id, _, _) = below_with(ActorKind::Ghoul, true);
        w.perform(Action::TakeStair);
        for _ in 0..12 {
            w.perform(Action::Wait);
            if w.actor(id).pos.level == crate::field::SURFACE {
                break;
            }
        }
        assert_eq!(w.actor(id).pos.level, crate::field::SURFACE);
        // The sun comes up.
        let whole = light::DAY_TURNS + light::NIGHT_TURNS;
        let dawn = (w.turn() / whole + 1) * whole + 5;
        w.time = dawn * crate::schedule::TURN;
        let now = w.time;
        for actor in w.actors.iter_mut() {
            actor.next_time = now;
        }
        for _ in 0..30 {
            w.perform(Action::Wait);
            if w.actor(id).pos.level == crate::field::CRYPTS {
                break;
            }
        }
        assert_eq!(w.actor(id).pos.level, crate::field::CRYPTS);
        assert_ne!(w.actor(id).mind.state, State::Hunting);
    }

    #[test]
    fn the_deeper_a_creature_lies_than_its_kind_the_harder_it_is() {
        let thief = crate::background::Background::Thief;
        let mut w = World::new_game(5, "Ansa", thief.character(), Some(thief));
        let floor_in = |w: &World, tier: u8| {
            let n = w.districts().iter().position(|d| d.tier == tier)?;
            let level = &w.levels[crate::maze::MAZE];
            (0..level.height)
                .flat_map(|y| (0..level.width).map(move |x| (x, y)))
                .map(|(x, y)| GridPos::new(crate::maze::MAZE, x, y))
                .find(|p| level.zone(p.x, p.y) as usize == n + 1 && w.creature_can_enter(*p))
        };
        let shallow = floor_in(&w, 1).expect("a tier 1 district");
        let deep = floor_in(&w, 2).expect("a tier 2 district");
        let a = w.spawn_actor(ActorKind::BoneWalker, shallow).unwrap();
        let b = w.spawn_actor(ActorKind::BoneWalker, deep).unwrap();
        assert_eq!(w.out_of_tier(a), 0);
        assert_eq!(w.out_of_tier(b), 1);
        let blow = crate::fight::Blow::Strike;
        w.actors[a.0 as usize].mind.state = State::Hunting;
        w.actors[b.0 as usize].mind.state = State::Hunting;
        assert!(w.attack_chance(b, blow) < w.attack_chance(a, blow));
        // A hit more to put down.
        let mut events = Vec::new();
        let hits = ActorKind::BoneWalker.stats().unwrap().hits;
        w.hurt_creature(a, hits, &mut events);
        w.hurt_creature(b, hits, &mut events);
        assert!(!w.actor(a).alive && w.actor(b).alive);
        w.hurt_creature(b, 1, &mut events);
        assert!(!w.actor(b).alive);
    }
}
