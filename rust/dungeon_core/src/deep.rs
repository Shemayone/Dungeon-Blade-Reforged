//! The deep dead: the wraith, the bone heap and the blood-bound.
//!
//! A wraith is a spirit that walks through stone. Hurt, it goes back
//! into the wall and comes out again from another side; every serious
//! wound it gives takes a point of Endurance until a night at camp.
//!
//! A bone heap fills a passage from wall to wall. It strikes everything
//! beside it each turn, knocks down what it hits, and grows on the
//! remains it rolls over. It burns, and the roof can be dropped on it:
//! where one lairs there is a ceiling prop in a passage not far off.
//!
//! The blood-bound are living thralls tied to the sorceress by a red
//! thread. They mend a little each time they draw blood. An aimed edge
//! that lands cuts the thread, and what drops is a frightened person
//! who will say what they saw.

use std::collections::VecDeque;

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::camp::RumourTier;
use crate::check::{self, Difficulty};
use crate::combat::Edge;
use crate::entity::{Dressing, StructureId, StructureKind};
use crate::geom::GridPos;
use crate::noise::Sound;
use crate::rules::{Attribute, Skill};
use crate::schedule::TURN;
use crate::tile::{Tile, WallPiece};
use crate::world::{Event, World};

/// Turns a hurt wraith stays in the stone.
pub const AWAY_TURNS: u64 = 20;
/// How near a wraith's frost is seen on the walls.
pub const FROST_RADIUS: u32 = 8;
/// How near a bone heap's swept passage is remarked on.
pub const SWEPT_RADIUS: u32 = 12;
/// Hits a bone heap gains from each set of remains.
pub const HEAP_GROWS: u32 = 2;
/// How far the roof comes down about a prop.
pub const FALL_REACH: i32 = 2;
/// How far from its lair a heap's prop may stand, in steps.
const PROP_SEARCH: u32 = 40;
/// How near to it a wraith out of the stone still comes for the looter.
const RETURN_REACH: u32 = 30;

impl World {
    /// Wound points and serious wounds on the looter, to tell afterwards
    /// what a blow did.
    pub(crate) fn wound_tally(&self) -> (u32, usize) {
        let health = &self.player().health;
        let serious = health
            .wounds
            .iter()
            .filter(|w| w.severity == crate::wound::Severity::Serious)
            .count();
        (health.wound_points(), serious)
    }

    /// What comes with a blow from one of the deep dead that landed.
    pub(crate) fn deep_touch(
        &mut self,
        id: ActorId,
        before: (u32, usize),
        events: &mut Vec<Event>,
    ) {
        let after = self.wound_tally();
        match self.actor(id).kind {
            ActorKind::Wraith if after.1 > before.1 => {
                let endurance = self.player().character.attribute(Attribute::Endurance);
                if self.player().health.chilled + 1 >= endurance {
                    events.push(Event::Message(
                        "The cold goes in, and finds nothing more to take.".into(),
                    ));
                    return;
                }
                let p = self.player_mut();
                p.health.chilled += 1;
                p.stamina = p.stamina.min(p.stamina_max());
                events.push(Event::Message(
                    "The cold of it stays in the wound. You lose a point of Endurance until you have slept a night at camp: 2 off your stamina, 1 off your wound threshold.".into(),
                ));
            }
            ActorKind::BloodBound if after.0 > before.0 && !self.death_marked(id) => {
                let seen = self.is_visible(self.actor(id).pos);
                let actor = &mut self.actors[id.0 as usize];
                if actor.hits_taken > 0 {
                    actor.hits_taken -= 1;
                    if seen {
                        events.push(Event::Message(
                            "The thread at its wrist darkens as your blood runs. Its own wounds close a little.".into(),
                        ));
                    }
                }
            }
            ActorKind::BoneHeap => {
                let character = self.player().character.clone();
                let result = check::check(
                    &mut self.play_rng,
                    &character,
                    Skill::Might,
                    Difficulty::Standard,
                    Vec::new(),
                );
                let held = result.success;
                events.push(Event::Check(result));
                if held {
                    events.push(Event::Message(
                        "The weight of it drives you back a pace, and you keep your feet.".into(),
                    ));
                } else {
                    self.player_mut().next_time += TURN;
                    events.push(Event::Message(
                        "The weight of it throws you down. You lose a turn getting up.".into(),
                    ));
                }
            }
            _ => {}
        }
    }

    // ---- the wraith ----------------------------------------------------

    pub(crate) fn wraith_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let here = self.actor(id).pos;
        let player = self.player().pos;
        if here.level != player.level {
            return cost::WAIT;
        }
        // Its tell: frost where there is no cold to make it.
        if here.distance(player) <= FROST_RADIUS && !self.actor(id).smelled {
            self.actors[id.0 as usize].smelled = true;
            events.push(Event::Message(
                "Frost is creeping over the stone here, though the air is no colder than it was."
                    .into(),
            ));
        }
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
        if here.is_adjacent(player) {
            self.creature_attack(id, false, events);
            return cost::STEP;
        }
        self.drift(id, player, events)
    }

    /// A hurt wraith goes back into the stone for a while.
    pub(crate) fn wraith_withdraws(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let back = self.time + AWAY_TURNS * TURN;
        let at = self.actor(id).pos;
        self.actors[id.0 as usize].alive = false;
        self.withdrawn.push((id, back));
        if self.is_visible(at) {
            events.push(Event::Message(
                "The wraith thins like breath on glass and goes back into the stone. It is not gone."
                    .into(),
            ));
        }
        events.push(Event::Lost(id));
    }

    /// Where a wraith comes out again: by a wall near the looter, as far
    /// from where it went in as there is.
    fn way_out_of_the_stone(&self, was: GridPos) -> Option<GridPos> {
        let player = self.player().pos;
        if player.level != was.level || player.distance(was) > RETURN_REACH {
            return self.creature_can_enter(was).then_some(was);
        }
        let by_wall = |p: GridPos| {
            [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .into_iter()
                .any(|(dx, dy)| !self.levels[p.level].tile(p.x + dx, p.y + dy).is_walkable())
        };
        let mut best: Option<(i32, GridPos)> = None;
        for dy in -3..=3 {
            for dx in -3..=3 {
                let p = player.offset(dx, dy);
                if dx.abs().max(dy.abs()) < 2 || !self.creature_can_enter(p) || !by_wall(p) {
                    continue;
                }
                let far = (p.x - was.x).pow(2) + (p.y - was.y).pow(2);
                if best.is_none_or(|(d, _)| far > d) {
                    best = Some((far, p));
                }
            }
        }
        best.map(|(_, p)| p)
    }

    /// After every action: wraiths whose time in the stone is up.
    pub(crate) fn deep_settle(&mut self, events: &mut Vec<Event>) {
        if self.withdrawn.is_empty() {
            return;
        }
        let now = self.time;
        let due: Vec<ActorId> = self
            .withdrawn
            .iter()
            .filter(|(_, t)| *t <= now)
            .map(|(id, _)| *id)
            .collect();
        for id in due {
            let was = self.actor(id).pos;
            let Some(out) = self.way_out_of_the_stone(was) else {
                continue;
            };
            self.withdrawn.retain(|(w, _)| *w != id);
            let actor = &mut self.actors[id.0 as usize];
            actor.alive = true;
            actor.pos = out;
            actor.next_time = now;
            actor.mind.state = State::Idle;
            if self.is_visible(out) {
                events.push(Event::Message(
                    "Frost runs across the wall, and the wraith steps out of the stone on another side.".into(),
                ));
            }
        }
    }

    // ---- the blood-bound -----------------------------------------------

    /// An aimed blow with an edge that has landed on a thrall cuts the
    /// thread instead of the thrall.
    pub(crate) fn cuts_thread(
        &mut self,
        target: ActorId,
        edge: Edge,
        events: &mut Vec<Event>,
    ) -> bool {
        let actor = self.actor(target);
        if actor.kind != ActorKind::BloodBound || actor.freed {
            return false;
        }
        if edge == Edge::Blunt {
            events.push(Event::Message(
                "The blow lands on the wrist, and the red thread only stretches. It wants an edge."
                    .into(),
            ));
            return false;
        }
        let actor = &mut self.actors[target.0 as usize];
        actor.freed = true;
        actor.grabbing = false;
        actor.mind.state = State::Idle;
        actor.mind.rest = State::Idle;
        actor.mind.last_known = None;
        events.push(Event::Message(
            "Your edge goes through the red thread at its wrist. The thrall drops as if the thread were all that held it up, and what looks up at you is somebody frightened, and their own again.".into(),
        ));
        true
    }

    /// Asks one cut loose what they saw while they were not their own.
    pub(crate) fn question(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let actor = self.actor(id);
        if !actor.freed || !actor.alive || !actor.pos.is_adjacent(self.player().pos) {
            events.push(Event::Message("There is nobody there to ask.".into()));
            return cost::FREE;
        }
        events.push(Event::Message(
            "\"I walked these halls for her and saw all of it through red glass. I know which doors she had us leave shut.\"".into(),
        ));
        self.rumour(RumourTier::DiggersWord, events);
        events.push(Event::Message(
            "They will say no more. They go for the daylight at a stumbling run, and you let them."
                .into(),
        ));
        self.actors[id.0 as usize].alive = false;
        events.push(Event::ActorDied(id));
        cost::WAIT
    }

    // ---- the bone heap -------------------------------------------------

    /// The turn of a bone heap or of a thrall cut loose, where it is not
    /// the common one. `None` leaves the turn to the common rules.
    pub(crate) fn deep_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let actor = self.actor(id);
        if actor.freed {
            return Some(cost::WAIT);
        }
        if actor.kind != ActorKind::BoneHeap {
            return None;
        }
        let here = actor.pos;
        let player = self.player().pos;
        self.heap_feeds(id, events);
        if here.level != player.level {
            return None;
        }
        // Its tell: nothing lies where it has been.
        if here.distance(player) <= SWEPT_RADIUS && !self.actor(id).smelled {
            self.actors[id.0 as usize].smelled = true;
            events.push(Event::Message(
                "The floor here is swept clean: not a bone, not a shard, not a cobweb. Something as wide as the passage has been dragged through, and often.".into(),
            ));
        }
        if self.actor(id).mind.state != State::Hunting {
            return None;
        }
        // It strikes everything beside it, every turn.
        let mut struck = false;
        if here.is_adjacent(player) {
            self.creature_attack(id, false, events);
            struck = true;
        }
        for h in self.hands_out() {
            if self.hand_pos(h).is_some_and(|p| p.is_adjacent(here)) && self.actor(id).alive {
                self.creature_strikes_hand(id, h, events);
                struck = true;
            }
        }
        struck.then_some(cost::STEP)
    }

    /// Takes up the remains it lies on: two Hits for each.
    fn heap_feeds(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let here = self.actor(id).pos;
        let Some(cell) = self.levels[here.level].cell(here.x, here.y) else {
            return;
        };
        let food: Vec<StructureId> = cell
            .structures
            .iter()
            .copied()
            .filter(|s| {
                matches!(
                    self.structure(*s).kind,
                    StructureKind::Remains
                        | StructureKind::DeadLooter
                        | StructureKind::Dressing(Dressing::Bones)
                )
            })
            .collect();
        for s in food {
            self.remove_structure(s);
            self.actors[id.0 as usize].extra_hits += HEAP_GROWS;
            if self.is_visible(here) {
                events.push(Event::Message(
                    "The heap rolls over what lay there and takes it in. It is bigger than it was."
                        .into(),
                ));
            }
        }
    }

    // ---- for the test scripts ------------------------------------------

    /// How the nearest of a kind stands: "wraith alive hits 0+0", with
    /// "freed" or "in the stone" where that is so. With `banish`, every
    /// one of the kind is taken off the field first.
    pub fn deep_line(&mut self, kind: ActorKind, banish: bool) -> String {
        if banish {
            for actor in self.actors.iter_mut().filter(|a| a.kind == kind) {
                actor.alive = false;
            }
            self.withdrawn
                .retain(|(id, _)| self.actors[id.0 as usize].kind != kind);
        }
        let here = self.player().pos;
        let nearest = self
            .actors()
            .filter(|(id, a)| {
                a.kind == kind
                    && a.pos.level == here.level
                    && (a.alive || self.withdrawn.iter().any(|(w, _)| w == id))
            })
            .min_by_key(|(_, a)| a.pos.distance(here));
        match nearest {
            None => format!("{} none", kind.name()),
            Some((_, a)) => format!(
                "{} {} hits {}+{}{}",
                kind.name(),
                if a.alive { "alive" } else { "in the stone" },
                a.hits_taken,
                a.extra_hits,
                if a.freed { " freed" } else { "" }
            ),
        }
    }

    /// Stands a ceiling prop on a free tile beside the looter.
    pub fn stand_prop(&mut self) -> Option<GridPos> {
        let here = self.player().pos;
        let at = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .map(|(dx, dy)| here.offset(dx, dy))
            .find(|p| {
                self.creature_can_enter(*p)
                    && self.levels[p.level]
                        .cell(p.x, p.y)
                        .is_some_and(|c| !c.has_entities())
            })?;
        self.spawn_structure(StructureKind::CeilingProp, at);
        Some(at)
    }

    // ---- the ceiling prop ----------------------------------------------

    fn open_tile(&self, level: usize, x: i32, y: i32) -> bool {
        self.levels[level].tile(x, y).is_walkable()
    }

    /// A passage one tile wide with nothing standing in it: the way it
    /// runs, as a step along it.
    fn passage_at(&self, p: GridPos) -> Option<(i32, i32)> {
        let l = p.level;
        let cell = self.levels[l].cell(p.x, p.y)?;
        if !cell.tile.is_walkable() || cell.tile.level_change().is_some() || cell.has_entities() {
            return None;
        }
        let open = |dx: i32, dy: i32| self.open_tile(l, p.x + dx, p.y + dy);
        match (open(1, 0), open(-1, 0), open(0, 1), open(0, -1)) {
            (true, true, false, false) => Some((1, 0)),
            (false, false, true, true) => Some((0, 1)),
            _ => None,
        }
    }

    /// Whether the two ends of a passage still meet with the roof down
    /// about a tile of it: nothing is to be walled off for good.
    fn goes_round(&self, prop: GridPos, along: (i32, i32)) -> bool {
        let reach = FALL_REACH + 1;
        let a = prop.offset(along.0 * reach, along.1 * reach);
        let b = prop.offset(-along.0 * reach, -along.1 * reach);
        let l = prop.level;
        if !self.open_tile(l, a.x, a.y) || !self.open_tile(l, b.x, b.y) {
            return false;
        }
        let fallen =
            |x: i32, y: i32| (x - prop.x).abs() <= FALL_REACH && (y - prop.y).abs() <= FALL_REACH;
        let mut seen = std::collections::HashSet::from([(a.x, a.y)]);
        let mut queue = VecDeque::from([(a.x, a.y)]);
        while let Some((x, y)) = queue.pop_front() {
            if (x, y) == (b.x, b.y) {
                return true;
            }
            if seen.len() > 6000 {
                return false;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if self.open_tile(l, nx, ny) && !fallen(nx, ny) && seen.insert((nx, ny)) {
                    queue.push_back((nx, ny));
                }
            }
        }
        false
    }

    /// Stands a ceiling prop in a passage near a bone heap's lair, where
    /// the fall of the roof would close nothing for good.
    pub(crate) fn set_prop_near(&mut self, lair: GridPos) -> Option<StructureId> {
        let l = lair.level;
        let mut seen = std::collections::HashSet::from([(lair.x, lair.y)]);
        let mut queue = VecDeque::from([(lair.x, lair.y, 0u32)]);
        let mut tried = 0;
        while let Some((x, y, steps)) = queue.pop_front() {
            let here = GridPos::new(l, x, y);
            if steps >= 4 && tried < 16 {
                if let Some(along) = self.passage_at(here) {
                    tried += 1;
                    if self.goes_round(here, along) {
                        return Some(self.spawn_structure(StructureKind::CeilingProp, here));
                    }
                }
            }
            if steps >= PROP_SEARCH {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if self.open_tile(l, nx, ny) && seen.insert((nx, ny)) {
                    queue.push_back((nx, ny, steps + 1));
                }
            }
        }
        None
    }

    /// The prop is out and the roof comes down: on the prop's own tile
    /// and all within two of it that lie on the far side from the one
    /// who knocked it out. What stands there is under the hill.
    pub(crate) fn bring_down(&mut self, id: StructureId, events: &mut Vec<Event>) {
        let prop = self.structure(id).pos;
        let me = self.player().pos;
        let l = prop.level;
        let d2 = |a: GridPos, b: GridPos| (a.x - b.x).pow(2) + (a.y - b.y).pow(2);
        let mut fallen = Vec::new();
        for dy in -FALL_REACH..=FALL_REACH {
            for dx in -FALL_REACH..=FALL_REACH {
                let p = prop.offset(dx, dy);
                if self.open_tile(l, p.x, p.y) && d2(p, me) > d2(p, prop) {
                    fallen.push(p);
                }
            }
        }
        self.make_noise(
            prop,
            crate::task::din::CAVE_IN,
            Sound::RubbleFall,
            ActorId::PLAYER,
            true,
            events,
        );
        events.push(Event::Message(
            "The post goes. The lintel cracks across, and you throw yourself back as the roof comes down in a roar of stone and earth. When the dust thins there is no passage there, and there will not be again.".into(),
        ));
        for p in fallen {
            if let Some(under) = self.actor_at(p).filter(|a| *a != ActorId::PLAYER) {
                match self.hand_of(under) {
                    Some(h) => self.hand_dies(h, events),
                    None => {
                        let kind = self.actor(under).kind;
                        let actor = &mut self.actors[under.0 as usize];
                        actor.alive = false;
                        actor.grabbing = false;
                        events.push(Event::Message(match kind {
                            ActorKind::BoneHeap => "The bone heap is under it. A hundred dead are part of the hill again.".into(),
                            _ => format!("The {} is under it.", kind.name()),
                        }));
                        events.push(Event::ActorDied(under));
                        self.guardian_falls(under, events);
                        self.gang_morale(under, true, true, events);
                    }
                }
            }
            let (structures, items) = self.levels[l]
                .cell(p.x, p.y)
                .map_or((Vec::new(), Vec::new()), |c| {
                    (c.structures.clone(), c.items.clone())
                });
            for s in structures {
                self.remove_structure(s);
            }
            for i in items {
                self.destroy_item(i);
            }
            self.levels[l].set_tile(p.x, p.y, Tile::Wall(WallPiece::Horizontal(0)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::entity::{ItemKind, ItemLocation};
    use crate::fight::Blow;
    use crate::task::Job;
    use crate::world::{Interaction, InteractionTarget};
    use crate::wound::Location;

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn hall() -> World {
        let rows: &[&str] = &[
            "###############",
            "#.............#",
            "#@............#",
            "#.............#",
            "###############",
        ];
        let mut w = World::from_rows(rows, Background::Warrior, 3);
        w.no_wandering = true;
        w
    }

    fn messages(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Seeds the dice of play so that the next two d6 are these.
    fn dice(w: &mut World, want: (i32, i32)) {
        for seed in 0..100_000 {
            let mut rng = crate::rng::Rng::new(seed);
            if (rng.range(1, 6), rng.range(1, 6)) == want {
                w.play_rng = crate::rng::Rng::new(seed);
                return;
            }
        }
        panic!("no seed rolls {want:?}");
    }

    fn give(w: &mut World, kind: ItemKind) -> crate::entity::ItemId {
        let bag = w.player_bag().expect("a bag");
        w.spawn_item(kind, ItemLocation::Container(bag))
            .expect("room in the bag")
    }

    fn put(w: &mut World, pos: GridPos) {
        w.player_mut().pos = pos;
        w.refresh_sight();
    }

    fn hunting(w: &mut World, kind: ActorKind, pos: GridPos) -> ActorId {
        let id = w.spawn_actor(kind, pos).expect("a free tile");
        let a = &mut w.actors[id.0 as usize];
        a.mind.state = State::Hunting;
        a.revealed = true;
        a.met = true;
        id
    }

    #[test]
    fn a_hurt_wraith_goes_into_the_stone_and_comes_out_on_another_side() {
        let mut w = hall();
        put(&mut w, at(7, 2));
        let wraith = hunting(&mut w, ActorKind::Wraith, at(8, 2));
        let mut events = Vec::new();
        w.hurt_creature(wraith, 1, &mut events);
        assert!(messages(&events).contains("goes back into the stone"));
        assert!(!w.actor(wraith).alive);
        assert_eq!(w.actor_at(at(8, 2)), None);
        // Twenty turns on it is out again, hurt as it was, somewhere else.
        for _ in 0..AWAY_TURNS + 2 {
            w.perform(Action::Wait);
            if w.actor(wraith).alive {
                break;
            }
        }
        let a = w.actor(wraith);
        assert!(a.alive);
        assert_eq!(a.hits_taken, 1);
        assert_ne!(a.pos, at(8, 2));
        assert!(a.pos.distance(w.player().pos) <= 4);
    }

    #[test]
    fn a_wraith_walks_through_a_wall_and_its_serious_wounds_chill() {
        let rows: &[&str] = &[
            "###############",
            "#......#......#",
            "#@.....#......#",
            "#......#......#",
            "###############",
        ];
        let mut w = World::from_rows(rows, Background::Warrior, 3);
        w.no_wandering = true;
        put(&mut w, at(5, 2));
        let wraith = w.spawn_actor(ActorKind::Wraith, at(9, 2)).unwrap();
        // The shaken are sensed through stone.
        w.player_mut().dread = 12;
        w.actors[wraith.0 as usize].met = true;
        let mut said = String::new();
        for _ in 0..12 {
            said += &messages(&w.perform(Action::Wait));
            if w.actor(wraith).pos.is_adjacent(w.player().pos) {
                break;
            }
        }
        assert!(said.contains("Frost is creeping"), "{said}");
        assert!(
            w.actor(wraith).pos.x <= 6,
            "it came through the wall: {:?}",
            w.actor(wraith).pos
        );
        // A serious wound from it takes Endurance until camp.
        let pool = w.player().stamina_max();
        let before = w.wound_tally();
        let mut events = Vec::new();
        w.add_wound(Location::Body, crate::wound::Severity::Serious, &mut events);
        w.deep_touch(wraith, before, &mut events);
        assert!(messages(&events).contains("Endurance"));
        assert_eq!(w.player().health.chilled, 1);
        assert_eq!(w.player().stamina_max(), pool - 2);
    }

    #[test]
    fn an_aimed_edge_cuts_the_thread_and_the_thrall_talks() {
        let mut w = hall();
        put(&mut w, at(7, 2));
        let thrall = hunting(&mut w, ActorKind::BloodBound, at(8, 2));
        let mut freed = None;
        for seed in 0..200 {
            let mut t = w.clone();
            t.play_rng = crate::rng::Rng::new(seed);
            let events = t.perform(Action::Interact(
                InteractionTarget::Actor(thrall),
                Interaction::Attack(Blow::Aimed(Location::Body)),
            ));
            if t.actor(thrall).freed {
                assert!(messages(&events).contains("red thread"));
                freed = Some(t);
                break;
            }
        }
        let mut w = freed.expect("an aimed blow lands within 200 tries");
        assert!(w.actor(thrall).alive);
        assert_eq!(w.actor(thrall).hits_taken, 0, "the thread, not the thrall");
        // It does not fight on.
        for _ in 0..5 {
            let events = w.perform(Action::Wait);
            assert!(!events.iter().any(|e| matches!(e, Event::Attack(_))));
        }
        let target = InteractionTarget::Actor(thrall);
        assert!(w
            .interactions_at(at(8, 2))
            .contains(&(target, Interaction::Question)));
        let events = w.perform(Action::Interact(target, Interaction::Question));
        assert!(messages(&events).contains("red glass"));
        assert!(!w.actor(thrall).alive);
    }

    #[test]
    fn the_blood_bound_mend_when_they_draw_blood() {
        let mut w = hall();
        put(&mut w, at(7, 2));
        let thrall = hunting(&mut w, ActorKind::BloodBound, at(8, 2));
        w.actors[thrall.0 as usize].hits_taken = 3;
        let before = w.wound_tally();
        let mut events = Vec::new();
        w.add_wound(Location::Legs, crate::wound::Severity::Light, &mut events);
        w.deep_touch(thrall, before, &mut events);
        assert_eq!(w.actor(thrall).hits_taken, 2);
        // A blow that draws none mends nothing.
        let before = w.wound_tally();
        w.deep_touch(thrall, before, &mut events);
        assert_eq!(w.actor(thrall).hits_taken, 2);
    }

    #[test]
    fn a_bone_heap_knocks_down_grows_on_remains_and_burns() {
        let mut w = hall();
        put(&mut w, at(7, 2));
        let heap = hunting(&mut w, ActorKind::BoneHeap, at(8, 2));
        // A hit throws down whoever fails Might at Standard.
        dice(&mut w, (1, 2));
        let due = w.player().next_time;
        let mut events = Vec::new();
        let before = w.wound_tally();
        w.deep_touch(heap, before, &mut events);
        assert!(messages(&events).contains("throws you down"));
        assert_eq!(w.player().next_time, due + TURN);
        dice(&mut w, (6, 6));
        let mut events = Vec::new();
        w.deep_touch(heap, before, &mut events);
        assert!(messages(&events).contains("keep your feet"));
        // It takes in the remains it lies on.
        w.spawn_structure(StructureKind::Remains, at(8, 2));
        let mut events = Vec::new();
        w.deep_turn(heap, &mut events);
        assert_eq!(w.actor(heap).extra_hits, HEAP_GROWS);
        assert!(w.levels[1].cell(8, 2).unwrap().structures.is_empty());
        let hits = ActorKind::BoneHeap.stats().unwrap().hits;
        let mut events = Vec::new();
        w.hurt_creature(heap, hits, &mut events);
        assert!(w.actor(heap).alive, "two Hits more than its kind");
        w.hurt_creature(heap, HEAP_GROWS, &mut events);
        assert!(!w.actor(heap).alive);
        // A burning torch does it double.
        let stats = ActorKind::BoneHeap.stats().unwrap();
        assert!(stats.traits.burns);
    }

    #[test]
    fn a_burning_brand_does_double_to_what_burns() {
        let mut w = hall();
        put(&mut w, at(7, 2));
        let heap = hunting(&mut w, ActorKind::BoneHeap, at(8, 2));
        let slot = crate::entity::EquipSlot::MainHand;
        if let Some(old) = w.player().equipment[slot.index()] {
            w.destroy_item(old);
        }
        let torch = w
            .spawn_item(ItemKind::Torch, ItemLocation::Equipped(slot))
            .unwrap();
        let mut lines = (String::new(), String::new());
        for (lit, line) in [(false, &mut lines.0), (true, &mut lines.1)] {
            for seed in 0..300 {
                let mut t = w.clone();
                t.items[torch.0 as usize].lit = lit;
                t.play_rng = crate::rng::Rng::new(seed);
                let events = t.perform(Action::Interact(
                    InteractionTarget::Actor(heap),
                    Interaction::Attack(Blow::Strike),
                ));
                let said = messages(&events);
                if said.contains("Your torch does") {
                    *line = said;
                    break;
                }
            }
        }
        assert!(!lines.0.contains("doubled"), "{}", lines.0);
        assert!(
            lines.1.contains("doubled: it burns like tinder"),
            "{}",
            lines.1
        );
    }

    const PASSAGE: &[&str] = &[
        "#################",
        "#...............#",
        "#.#############.#",
        "#@..............#",
        "#.#############.#",
        "#...............#",
        "#################",
    ];

    #[test]
    fn the_roof_comes_down_on_the_heap_and_closes_the_passage() {
        let mut w = World::from_rows(PASSAGE, Background::Warrior, 3);
        w.no_wandering = true;
        give(&mut w, ItemKind::Pickaxe);
        let prop = w.spawn_structure(StructureKind::CeilingProp, at(6, 3));
        put(&mut w, at(5, 3));
        let heap = hunting(&mut w, ActorKind::BoneHeap, at(12, 3));
        // The work goes on with the heap in plain sight and coming.
        let target = InteractionTarget::Structure(prop);
        assert!(w
            .interactions_at(at(6, 3))
            .contains(&(target, Interaction::Work(Job::BreakProp))));
        let mut said =
            messages(&w.perform(Action::Interact(target, Interaction::Work(Job::BreakProp))));
        assert!(!said.contains("Not with the"), "{said}");
        for _ in 0..60 {
            if w.structure(prop).gone {
                break;
            }
            // Hold the last blow until it is under the roof.
            let st = w.structure(prop);
            if st.work_done + 1 >= st.work_total && w.actor(heap).pos.x > 8 {
                said += &messages(&w.perform(Action::Wait));
                continue;
            }
            said += &messages(&w.perform(if w.task().is_some() {
                Action::Continue
            } else {
                Action::Interact(target, Interaction::Work(Job::BreakProp))
            }));
        }
        assert!(w.structure(prop).gone, "{said}");
        assert!(said.contains("the roof comes down"), "{said}");
        assert!(said.contains("The bone heap is under it"), "{said}");
        assert!(!w.actor(heap).alive);
        assert!(w.over.is_none());
        for x in 6..=8 {
            assert!(matches!(w.levels[1].tile(x, 3), Tile::Wall(_)), "x {x}");
        }
        assert!(
            w.levels[1].tile(5, 3).is_walkable(),
            "the looter's own tile"
        );
        assert!(w.levels[1].tile(9, 3).is_walkable());
    }

    #[test]
    fn a_prop_stands_only_where_there_is_a_way_round() {
        let mut w = World::from_rows(PASSAGE, Background::Warrior, 3);
        let prop = w
            .set_prop_near(at(15, 3))
            .expect("a passage with a way round");
        let pos = w.structure(prop).pos;
        assert!(w.passage_at(GridPos::new(1, pos.x, pos.y + 100)).is_none());
        assert!(w.passage_at(pos).is_none(), "the prop stands in it now");
        assert!(w.goes_round(pos, (1, 0)));
        // A dead end has none.
        let rows: &[&str] = &["#############", "#@..........#", "#############"];
        let mut w = World::from_rows(rows, Background::Warrior, 3);
        assert_eq!(w.set_prop_near(at(11, 1)), None);
    }

    #[test]
    fn the_maze_has_the_deep_dead_and_a_prop_by_every_heap_that_can_have_one() {
        // The near ring stops at the second tier: these are of the far
        // one. A prop needs a lair with a way round it, which not every
        // field has, so the props are counted over a few fields.
        let params = crate::field::FieldParams {
            profile: "maze_field".to_string(),
            ring: "far".to_string(),
            tombs_taken: Vec::new(),
            hand: None,
            ..Default::default()
        };
        let (mut props, mut heaps) = (0, 0);
        for seed in [7, 8, 9, 10] {
            let w = crate::field::roll(seed, &params);
            let count = |kind: ActorKind| w.actors().filter(|(_, a)| a.kind == kind).count();
            let (wraiths, here, thralls) = (
                count(ActorKind::Wraith),
                count(ActorKind::BoneHeap),
                count(ActorKind::BloodBound),
            );
            assert!(
                wraiths > 0 && here > 0 && thralls > 0,
                "seed {seed}: {wraiths} {here} {thralls}"
            );
            let stood = w
                .structures()
                .filter(|(_, s)| s.kind == StructureKind::CeilingProp)
                .count();
            assert!(stood <= here, "seed {seed}: {stood} props for {here} heaps");
            props += stood;
            heaps += here;
        }
        assert!(
            props > 0 && props <= heaps,
            "{props} props for {heaps} heaps"
        );
    }
}
