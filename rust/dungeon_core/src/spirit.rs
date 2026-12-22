//! Spirits: the mourning shade and the swarm out of a broken jar.
//!
//! Plain steel passes through a spirit, and a wall is nothing to it. It
//! senses the living within ten tiles, through stone if the living are
//! shaken. A mourning shade puts out flames near it and strikes only in
//! the dark, past armour, at the nerve as much as the body. A swarm is a
//! cloud that makes no attack at all: what breathes in it weakens.

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::entity::{ItemId, ItemKind};
use crate::geom::{Dir8, GridPos};
use crate::noise::Sound;
use crate::path;
use crate::schedule::TURN;
use crate::world::{Event, World};

/// How far a spirit senses the living.
pub const SENSE: u32 = 10;
/// How near a mourning shade flames go out.
pub const SNUFF_RADIUS: u32 = 3;
/// How near its flames lean.
pub const LEAN_RADIUS: u32 = 8;
/// Dread from each hit of a mourning shade.
pub const SHADE_DREAD: i32 = 2;
/// Stamina a swarm takes from what stands in it, each turn.
pub const SWARM_STAMINA: i32 = 2;
/// Dread a swarm gives each turn.
pub const SWARM_DREAD: i32 = 1;
/// Turns a swarm lasts.
pub const SWARM_TURNS: u64 = 60;
/// Chance in a hundred that a broken jar had something in it.
pub const JAR_HAUNTED: u32 = 50;

impl World {
    /// Whether a spirit knows where the looter is.
    pub(crate) fn spirit_senses(&self, id: ActorId) -> bool {
        let (from, to) = (self.actor(id).pos, self.player().pos);
        if from.level != to.level || from.distance(to) > SENSE {
            return false;
        }
        self.fear() != crate::dread::Fear::Steady
            || path::line_clear((from.x, from.y), (to.x, to.y), |x, y| {
                self.blocks_sight(GridPos::new(from.level, x, y))
            })
    }

    /// One tile straight toward a place, through whatever is there.
    pub(crate) fn drift(&mut self, id: ActorId, goal: GridPos, events: &mut Vec<Event>) -> u32 {
        let from = self.actor(id).pos;
        let Some(dir) = Dir8::toward(from, goal) else {
            return cost::WAIT;
        };
        let to = from.offset(dir.delta().0, dir.delta().1);
        if self.levels[to.level].cell(to.x, to.y).is_none()
            || self.actor_at(to).is_some()
            || self.force_wall(to)
            || self.salted(to)
            || self.stopped_by_ward(id, to, events)
        {
            return cost::WAIT;
        }
        let actor = &mut self.actors[id.0 as usize];
        actor.pos = to;
        if to.x != from.x {
            actor.facing_right = to.x > from.x;
        }
        events.push(Event::ActorMoved {
            actor: id,
            from,
            to,
        });
        cost::STEP
    }

    pub(crate) fn lights_near(&self, at: GridPos, radius: u32) -> Vec<ItemId> {
        let mut out: Vec<ItemId> = Vec::new();
        if self.player().pos.level == at.level && self.player().pos.distance(at) <= radius {
            out.extend(
                self.carried_items()
                    .into_iter()
                    .filter(|i| self.item(*i).lit),
            );
        }
        for (item, pos) in self.light_sources() {
            if pos.level == at.level && pos.distance(at) <= radius && !out.contains(&item) {
                out.push(item);
            }
        }
        out
    }

    /// Flames near a mourning shade: torches go out at once, lamps on
    /// the toss of a coin each turn.
    pub(crate) fn snuff_near(&mut self, at: GridPos, events: &mut Vec<Event>) {
        for item in self.lights_near(at, SNUFF_RADIUS) {
            if self.item(item).eternal() {
                continue;
            }
            let kind = self.item(item).kind;
            let out = match kind {
                ItemKind::Torch => true,
                ItemKind::OilLamp => self.play_rng.percent(50),
                _ => false,
            };
            if !out {
                continue;
            }
            self.items[item.0 as usize].lit = false;
            let here = self.item_pos(item).unwrap_or(at);
            self.make_noise(here, 0, Sound::FlameOut, ActorId::PLAYER, false, events);
            events.push(Event::Message(match kind {
                ItemKind::Torch => "Your torch goes out as if a hand had closed on it.".into(),
                _ => "The lamp flame shrinks to a blue bead and is gone.".into(),
            }));
        }
    }

    /// The turn of a spirit. `None` for anything that is not one.
    pub(crate) fn spirit_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        match self.actor(id).kind {
            ActorKind::MourningShade => Some(self.shade_turn(id, events)),
            ActorKind::Poltergeist => Some(self.poltergeist_turn(id, events)),
            ActorKind::UrnSwarm => Some(self.swarm_turn(id, events)),
            ActorKind::Wraith => Some(self.wraith_turn(id, events)),
            _ => None,
        }
    }

    fn shade_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let here = self.actor(id).pos;
        let player = self.player().pos;
        if here.level != player.level {
            return cost::WAIT;
        }
        let far = here.distance(player);
        // Its tell: flames that lean with no draught.
        if far <= LEAN_RADIUS && !self.actor(id).smelled && self.carried_light().is_some() {
            self.actors[id.0 as usize].smelled = true;
            events.push(Event::Message(
                "Your flame leans over, though there is no draught.".into(),
            ));
        }
        self.snuff_near(here, events);
        if !self.spirit_senses(id) {
            if self.actor(id).mind.state == State::Hunting {
                self.actors[id.0 as usize].mind.state = State::Idle;
                events.push(Event::Lost(id));
            }
            return cost::WAIT;
        }
        if self.actor(id).mind.state != State::Hunting {
            let now = self.time;
            let actor = &mut self.actors[id.0 as usize];
            actor.mind.state = State::Hunting;
            actor.mind.seen_at = now;
            actor.revealed = true;
            events.push(Event::Spotted(id));
        }
        let dark = self.carried_light().is_none() && self.sight().brightness(player) == 0;
        if here.is_adjacent(player) {
            if dark {
                self.creature_attack(id, false, events);
                return cost::STEP;
            }
            return cost::WAIT;
        }
        // In the light it comes only near enough to put the light out.
        if !dark && far <= SNUFF_RADIUS.saturating_sub(1) {
            return cost::WAIT;
        }
        self.drift(id, player, events)
    }

    fn swarm_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let here = self.actor(id).pos;
        if self.actor(id).expires.is_some_and(|t| self.time >= t) {
            self.actors[id.0 as usize].alive = false;
            if self.is_visible(here) {
                events.push(Event::Message(
                    "The swarm thins like smoke in a draught, and is gone.".into(),
                ));
            }
            events.push(Event::ActorDied(id));
            return cost::WAIT;
        }
        let player = self.player().pos;
        if here.level != player.level {
            return cost::WAIT;
        }
        // The cloud is the three by three about its middle.
        if here.distance(player) <= 1 {
            let p = self.player_mut();
            let lost = SWARM_STAMINA.min(p.stamina.max(0));
            p.stamina -= lost;
            events.push(Event::Message(if lost > 0 {
                format!("The swarm is all about you, small and cold and hungry. You lose {lost} stamina.")
            } else {
                "The swarm is all about you. You have nothing left for it to take but your nerve."
                    .into()
            }));
            self.add_dread(SWARM_DREAD, events);
            return cost::STEP;
        }
        if !self.spirit_senses(id) {
            return cost::WAIT;
        }
        self.drift(id, player, events)
    }

    /// A jar of the dead breaks. One in two had something kept in it.
    pub(crate) fn break_jar(&mut self, at: GridPos, events: &mut Vec<Event>) {
        if !self.play_rng.percent(JAR_HAUNTED) {
            return;
        }
        self.loose_swarm(at, events);
    }

    /// Looses a swarm at a place, or as near to it as there is room.
    pub(crate) fn loose_swarm(&mut self, at: GridPos, events: &mut Vec<Event>) -> Option<ActorId> {
        let place = Dir8::ALL
            .into_iter()
            .map(|d| at.offset(d.delta().0, d.delta().1))
            .chain([at])
            .find(|p| self.creature_can_enter(*p))?;
        let id = self.spawn_actor(ActorKind::UrnSwarm, place)?;
        let until = self.time + SWARM_TURNS * TURN;
        let actor = &mut self.actors[id.0 as usize];
        actor.expires = Some(until);
        actor.mind.state = State::Hunting;
        actor.revealed = true;
        events.push(Event::Message(
            "Something comes out of the shards that is not ash: a cloud of small hungry things, and it turns toward you."
                .into(),
        ));
        events.push(Event::Spotted(id));
        Some(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::fight::Blow;

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    const WALLED: &[&str] = &[
        "###############",
        "#......#......#",
        "#@.....#......#",
        "#......#......#",
        "###############",
    ];

    fn hall() -> World {
        let rows: &[&str] = &[
            "###############",
            "#.............#",
            "#@............#",
            "#.............#",
            "###############",
        ];
        let mut w = World::from_rows(rows, Background::Thief, 3);
        w.no_wandering = true;
        w
    }

    fn said(events: &[Event], what: &str) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(what)))
    }

    fn light_up(w: &mut World) -> ItemId {
        let torch = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Torch)
            .expect("a thief carries a torch");
        w.perform(Action::Interact(
            crate::world::InteractionTarget::Item(torch),
            crate::world::Interaction::Light,
        ));
        assert!(w.item(torch).lit);
        torch
    }

    #[test]
    fn a_shade_puts_the_torch_out_and_then_strikes_in_the_dark() {
        let mut w = hall();
        let torch = light_up(&mut w);
        let shade = w.spawn_actor(ActorKind::MourningShade, at(10, 2)).unwrap();
        w.actors[shade.0 as usize].met = true;
        let mut leaned = false;
        let mut struck = false;
        for _ in 0..30 {
            let events = w.perform(Action::Wait);
            leaned |= said(&events, "leans over");
            if w.item(torch).lit {
                // While the flame lives it keeps its distance.
                assert!(!w.actor(shade).pos.is_adjacent(w.player().pos));
            }
            struck |= events
                .iter()
                .any(|e| matches!(e, Event::Attack(a) if a.label.contains("strikes")));
            if struck {
                break;
            }
        }
        assert!(leaned, "the flame leaned first");
        assert!(!w.item(torch).lit, "the torch went out");
        assert!(struck, "and then it came in");
    }

    #[test]
    fn a_shade_goes_through_walls_but_does_not_sense_the_steady_through_them() {
        let mut w = World::from_rows(WALLED, Background::Thief, 3);
        w.no_wandering = true;
        let shade = w.spawn_actor(ActorKind::MourningShade, at(10, 2)).unwrap();
        w.actors[shade.0 as usize].met = true;
        for _ in 0..5 {
            w.perform(Action::Wait);
        }
        assert_eq!(w.actor(shade).pos, at(10, 2));
        // Shaken, the looter is plain to it through the stone.
        w.player_mut().dread = w.nerve() / 2 + 1;
        for _ in 0..12 {
            w.perform(Action::Wait);
            w.player_mut().dread = w.nerve() / 2 + 1;
        }
        assert!(w.actor(shade).pos.x < 7, "it came through the wall");
    }

    #[test]
    fn steel_does_nothing_to_a_spirit_and_its_touch_is_past_armour() {
        let mut w = hall();
        let shade = w.spawn_actor(ActorKind::MourningShade, at(2, 2)).unwrap();
        w.actors[shade.0 as usize].met = true;
        for _ in 0..10 {
            w.player_mut().stamina = 20;
            w.player_attack(shade, Blow::Strike, &mut Vec::new());
        }
        assert_eq!(w.actor(shade).hits_taken, 0);
        let stats = ActorKind::MourningShade.stats().unwrap();
        assert!(stats.traits.spirit && stats.traits.ignores_armour);
        // Every hit is at the nerve too.
        let mut hits = 0;
        for _ in 0..30 {
            w.player_mut().health = Default::default();
            w.player_mut().dread = 0;
            let mut events = Vec::new();
            w.creature_attack(shade, false, &mut events);
            if events
                .iter()
                .any(|e| matches!(e, Event::Attack(a) if a.hit))
            {
                hits += 1;
                assert_eq!(w.player().dread, SHADE_DREAD);
            }
        }
        assert!(hits > 0);
    }

    #[test]
    fn a_swarm_drinks_stamina_and_nerve_and_fades() {
        let mut w = hall();
        light_up(&mut w);
        let mut events = Vec::new();
        let swarm = w.loose_swarm(at(4, 2), &mut events).unwrap();
        w.actors[swarm.0 as usize].met = true;
        assert!(said(&events, "small hungry things"));
        let (stamina, dread) = (w.player().stamina, w.player().dread);
        let mut drunk = 0;
        for _ in 0..SWARM_TURNS + 5 {
            let events = w.perform(Action::Wait);
            if said(&events, "all about you") {
                drunk += 1;
            }
            if !w.actor(swarm).alive {
                break;
            }
        }
        assert!(drunk > 3);
        assert!(w.player().stamina < stamina);
        assert!(w.player().dread > dread || w.panicking() > 0);
        assert!(!w.actor(swarm).alive, "it fades after sixty turns");
    }

    #[test]
    fn a_dropped_jar_may_have_something_in_it() {
        let mut out = 0;
        for seed in 0..40 {
            let mut w = hall();
            w.play_rng = crate::rng::Rng::new(seed);
            let before = w.actors().count();
            w.break_jar(at(3, 2), &mut Vec::new());
            if w.actors().count() > before {
                out += 1;
            }
        }
        assert!(out > 10 && out < 30, "{out} of 40 jars held a swarm");
    }
}
