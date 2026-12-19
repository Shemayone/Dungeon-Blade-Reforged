//! The one way into the simulation.
//!
//! The front end hands [`World::perform`] an [`Action`] for the player. The
//! world checks it, charges its cost in time, lets every other actor act
//! until the player is due again, and returns what happened as a list of
//! [`Event`]s. An action that cannot be done costs nothing.

use crate::actor::{ActorId, ActorKind};
use crate::container::ContainerId;
use crate::entity::{EquipSlot, ItemId, ItemLocation, OpenState};
use crate::geom::{Dir8, GridPos};
use crate::schedule;
use crate::world::{Event, Interaction, InteractionTarget, World};

/// Where a dragged item is put down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemDest {
    /// Into a storage, at a cell or the first free spot.
    Container(ContainerId, Option<(u32, u32)>),
    Equip(EquipSlot),
    /// On the ground under the player.
    Ground,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Move(Dir8),
    /// Stand still for one turn.
    Wait,
    Interact(InteractionTarget, Interaction),
    MoveItem(ItemId, ItemDest),
}

/// Costs in hundredths of a turn.
pub mod cost {
    pub const FREE: u32 = 0;
    pub const STEP: u32 = 100;
    pub const WAIT: u32 = 100;
    pub const OPEN_CLOSE: u32 = 100;
    /// Picking up, per item, so "Take all" on a pile is a slow choice.
    pub const TAKE: u32 = 100;
    /// Moving an item between hands, pack, storage and ground.
    pub const MOVE_ITEM: u32 = 100;
    /// Striking a light with flint and steel.
    pub const LIGHT: u32 = 100;
    pub const REFILL: u32 = 200;
}

impl World {
    /// Carries out a player action and everything that follows from it.
    pub fn perform(&mut self, action: Action) -> Vec<Event> {
        let mut events = Vec::new();
        let spent = self.resolve(action, &mut events);
        if spent > 0 {
            self.pass_time(spent, &mut events);
        }
        self.refresh_sight();
        events
    }

    /// Applies the player's action and returns its cost.
    fn resolve(&mut self, action: Action, events: &mut Vec<Event>) -> u32 {
        match action {
            Action::Move(dir) => self.player_step(dir, events),
            Action::Wait => cost::WAIT,
            Action::Interact(target, interaction) => {
                self.player_interact(target, interaction, events)
            }
            Action::MoveItem(item, dest) => self.player_move_item(item, dest, events),
        }
    }

    fn player_step(&mut self, dir: Dir8, events: &mut Vec<Event>) -> u32 {
        if let Some(right) = dir.faces_right() {
            self.player_mut().facing_right = right;
        }
        let (dx, dy) = dir.delta();
        let from = self.player().pos;
        let target = from.offset(dx, dy);
        if let Some(other) = self.actor_at(target) {
            events.push(Event::Message(format!(
                "A {} is in the way.",
                self.actor(other).kind.name()
            )));
            return cost::FREE;
        }
        if !self.is_passable(target) {
            events.push(Event::Blocked);
            return cost::FREE;
        }
        self.player_mut().pos = target;
        events.push(Event::ActorMoved {
            actor: ActorId::PLAYER,
            from,
            to: target,
        });

        // Stairs: same x/y, neighbouring level.
        if let Some(change) = self.levels[target.level]
            .tile(target.x, target.y)
            .level_change()
        {
            let new_level = target.level as i32 + change;
            if new_level >= 0 && (new_level as usize) < self.levels.len() {
                let arrival = GridPos::new(new_level as usize, target.x, target.y);
                // Whatever sits at the foot of the stairs keeps the player
                // on them until it moves off.
                if self.actor_at(arrival).is_none() {
                    self.player_mut().pos = arrival;
                    events.push(Event::LevelChanged { down: change > 0 });
                }
            }
        }
        cost::STEP
    }

    fn player_interact(
        &mut self,
        target: InteractionTarget,
        interaction: Interaction,
        events: &mut Vec<Event>,
    ) -> u32 {
        match (target, interaction) {
            (InteractionTarget::Structure(s), Interaction::Examine) => {
                events.push(Event::Message(
                    self.structure(s).kind.description().to_string(),
                ));
                cost::FREE
            }
            (InteractionTarget::Item(i), Interaction::Examine) => {
                events.push(Event::Message(format!(
                    "You see: {}.",
                    self.item(i).display_name()
                )));
                cost::FREE
            }
            (InteractionTarget::Actor(a), Interaction::Examine) => {
                events.push(Event::Message(self.actor(a).kind.description().to_string()));
                cost::FREE
            }
            (InteractionTarget::Structure(s), Interaction::Open | Interaction::Close) => {
                let (new, done) = self.set_open(s, interaction);
                events.extend(new);
                if done {
                    cost::OPEN_CLOSE
                } else {
                    cost::FREE
                }
            }
            (InteractionTarget::Item(i), Interaction::Take) => {
                let (event, done) = self.take(i);
                events.push(event);
                if done {
                    cost::TAKE
                } else {
                    cost::FREE
                }
            }
            (InteractionTarget::Item(i), Interaction::Light) => self.light_item(i, events),
            (InteractionTarget::Item(i), Interaction::Snuff) => {
                if self.item(i).lit && self.item_in_reach(i) {
                    self.items[i.0 as usize].lit = false;
                    events.push(Event::Message(format!(
                        "You put out the {}.",
                        self.item(i).kind.name()
                    )));
                }
                cost::FREE
            }
            (InteractionTarget::Item(i), Interaction::Refill) => self.refill_item(i, events),
            (InteractionTarget::ItemsAt(pos), Interaction::TakeAll) => {
                let items: Vec<ItemId> = self.levels[pos.level]
                    .cell(pos.x, pos.y)
                    .map(|c| c.items.iter().rev().copied().collect())
                    .unwrap_or_default();
                let mut spent = cost::FREE;
                for i in items {
                    let (event, done) = self.take(i);
                    events.push(event);
                    if done {
                        spent += cost::TAKE;
                    }
                }
                spent
            }
            _ => cost::FREE,
        }
    }

    /// True if the player can lay hands on a storage: their own pack, a
    /// container inside something they can reach, or an open structure
    /// next to them.
    pub fn storage_in_reach(&self, id: ContainerId) -> bool {
        if let Some(st) = self.structures.iter().find(|s| s.container == Some(id)) {
            return st.state == OpenState::Open && self.player().pos.is_adjacent(st.pos);
        }
        self.items
            .iter()
            .position(|i| i.container == Some(id))
            .is_some_and(|i| self.item_in_reach(ItemId(i as u32)))
    }

    /// True if the player can lay hands on an item where it is now.
    pub fn item_in_reach(&self, id: ItemId) -> bool {
        match self.item(id).location {
            ItemLocation::Ground(pos) => self.player().pos.is_adjacent(pos),
            ItemLocation::Equipped(_) => true,
            ItemLocation::Container(c) => self.storage_in_reach(c),
            ItemLocation::Gone => false,
        }
    }

    /// Sets a torch or lamp burning. One from the pack goes into a free
    /// hand first; one lying on the ground burns where it lies.
    fn light_item(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let name = self.item(id).kind.name();
        let mut fail = |text: String| {
            events.push(Event::Message(text));
            cost::FREE
        };
        if !self.item_in_reach(id) {
            return fail("You can't reach that.".into());
        }
        if self.light_interaction(id) != Some(Interaction::Light) {
            return fail(format!("The {name} will not light."));
        }
        if let ItemLocation::Container(_) = self.item(id).location {
            let free = [EquipSlot::OffHand, EquipSlot::MainHand]
                .into_iter()
                .find(|s| self.player().equipment[s.index()].is_none());
            let Some(slot) = free else {
                return fail(format!("You need a free hand to hold the {name}."));
            };
            self.equip(id, slot);
        }
        self.items[id.0 as usize].lit = true;
        events.push(Event::Message(format!(
            "You strike a spark and the {name} catches. It will burn for {} turns.",
            self.item(id).fuel
        )));
        cost::LIGHT
    }

    /// Fills an empty lamp from a flask of oil in the pack.
    fn refill_item(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let kind = self.item(id).kind;
        if !self.item_in_reach(id) || self.light_interaction(id) != Some(Interaction::Refill) {
            events.push(Event::Message("You have nothing to fill it with.".into()));
            return cost::FREE;
        }
        let Some(flask) = self.oil_at_hand() else {
            return cost::FREE;
        };
        self.destroy_item(flask);
        self.items[id.0 as usize].fuel = kind.burn_turns();
        events.push(Event::Message(format!(
            "You empty a flask of oil into the {}.",
            kind.name()
        )));
        cost::REFILL
    }

    fn player_move_item(&mut self, item: ItemId, dest: ItemDest, events: &mut Vec<Event>) -> u32 {
        let name = self.item(item).display_name();
        if !self.item_in_reach(item) {
            events.push(Event::Message("You can't reach that.".into()));
            return cost::FREE;
        }
        let from = self.item(item).location;
        match dest {
            ItemDest::Container(c, at) => {
                if !self.storage_in_reach(c) {
                    events.push(Event::Message("You can't reach that.".into()));
                    return cost::FREE;
                }
                if !self.move_to_container(item, c, at) {
                    events.push(Event::Message(format!("The {name} does not fit there.")));
                    return cost::FREE;
                }
                // Shuffling things about inside one storage is free.
                if from == ItemLocation::Container(c) {
                    cost::FREE
                } else {
                    cost::MOVE_ITEM
                }
            }
            ItemDest::Equip(slot) => {
                if from == ItemLocation::Equipped(slot) {
                    return cost::FREE;
                }
                if !self.equip(item, slot) {
                    events.push(Event::Message(format!("The {name} can't go there.")));
                    return cost::FREE;
                }
                cost::MOVE_ITEM
            }
            ItemDest::Ground => {
                self.drop_item(item);
                events.push(Event::Message(format!("You drop the {name}.")));
                // Letting go of something is free, as in a fight it must be.
                cost::FREE
            }
        }
    }

    /// Charges the player `spent` hundredths of a turn and runs every other
    /// actor that is due before the player may act again.
    fn pass_time(&mut self, spent: u32, events: &mut Vec<Event>) {
        let before = self.time;
        let speed = self.player().speed();
        self.player_mut().next_time += schedule::ticks(spent, speed);
        while let Some(id) = schedule::next_actor(&self.actors) {
            if id == ActorId::PLAYER {
                break;
            }
            self.time = self.actor(id).next_time;
            let spent = self.creature_turn(id, events);
            let actor = &mut self.actors[id.0 as usize];
            actor.next_time += schedule::ticks(spent, actor.speed());
        }
        self.time = self.player().next_time;

        for item in self.burn(before, self.time) {
            let name = self.item(item).kind.name();
            let seen = self.item_in_reach(item);
            if self.item(item).kind.burns_away() {
                self.destroy_item(item);
                if seen {
                    events.push(Event::Message(format!(
                        "Your {name} gutters and burns out."
                    )));
                }
            } else if seen {
                events.push(Event::Message(format!("The {name} runs dry and goes out.")));
            }
        }
        let left = crate::light::daylight_left(self.turn());
        let was = crate::light::daylight_left(before / schedule::TURN);
        let dusk = crate::light::DUSK_TURNS;
        if was > dusk && left <= dusk {
            events.push(Event::Message("The sun is low. Dusk is coming on.".into()));
        } else if was > 0 && left == 0 {
            events.push(Event::Message("Night falls over the barrows.".into()));
        } else if was == 0 && left > 0 {
            events.push(Event::Message("The sun comes up.".into()));
        }
    }

    /// One creature decides and acts. Returns the cost of what it did.
    fn creature_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        match self.actor(id).kind {
            ActorKind::Looter => cost::WAIT,
            ActorKind::Rat => self.wander(id, events),
        }
    }

    /// Steps to a random free neighbouring cell, or sits still. Creatures
    /// keep to their own level.
    fn wander(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        const DIRS: [Dir8; 8] = [
            Dir8::N,
            Dir8::NE,
            Dir8::E,
            Dir8::SE,
            Dir8::S,
            Dir8::SW,
            Dir8::W,
            Dir8::NW,
        ];
        let roll = self.play_rng.below_incl(9) as usize;
        let Some(dir) = DIRS.get(roll).copied() else {
            return cost::WAIT;
        };
        let (dx, dy) = dir.delta();
        let from = self.actor(id).pos;
        let to = from.offset(dx, dy);
        let stairs = self.levels[to.level]
            .tile(to.x, to.y)
            .level_change()
            .is_some();
        if stairs || !self.is_passable(to) || self.actor_at(to).is_some() {
            return cost::WAIT;
        }
        let actor = &mut self.actors[id.0 as usize];
        actor.pos = to;
        if let Some(right) = dir.faces_right() {
            actor.facing_right = right;
        }
        events.push(Event::ActorMoved {
            actor: id,
            from,
            to,
        });
        cost::STEP
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::ItemKind;
    use crate::schedule::TURN;

    fn demo() -> World {
        World::new_demo(77)
    }

    fn rats(w: &World) -> Vec<(ActorId, GridPos)> {
        w.actors()
            .filter(|(_, a)| a.kind == ActorKind::Rat)
            .map(|(id, a)| (id, a.pos))
            .collect()
    }

    #[test]
    fn the_demo_has_rats_on_both_levels() {
        let w = demo();
        let levels: Vec<usize> = rats(&w).iter().map(|(_, p)| p.level).collect();
        assert_eq!(levels, vec![0, 1]);
    }

    #[test]
    fn time_only_passes_when_the_player_acts() {
        let mut w = demo();
        let before = rats(&w);
        assert_eq!(w.time(), 0);
        // Looking at things and walking into walls costs nothing.
        w.perform(Action::Interact(
            InteractionTarget::Actor(before[0].0),
            Interaction::Examine,
        ));
        w.player_mut().pos = GridPos::new(0, 0, 0);
        assert_eq!(w.perform(Action::Move(Dir8::W)), vec![Event::Blocked]);
        assert_eq!(w.time(), 0);
        assert_eq!(rats(&w), before);

        w.perform(Action::Wait);
        assert_eq!(w.time(), TURN);
        assert_eq!(w.turn(), 1);
    }

    #[test]
    fn rats_wander_while_the_player_waits() {
        let mut w = demo();
        let before = rats(&w);
        let mut moves = 0;
        for _ in 0..40 {
            for e in w.perform(Action::Wait) {
                if let Event::ActorMoved { actor, from, to } = e {
                    assert_ne!(actor, ActorId::PLAYER);
                    assert!(from.is_adjacent(to));
                    assert!(w.is_passable(to));
                    moves += 1;
                }
            }
        }
        assert!(
            moves > 40,
            "two rats over 40 turns moved only {moves} times"
        );
        assert_ne!(rats(&w), before);
        // They never leave their level.
        let levels: Vec<usize> = rats(&w).iter().map(|(_, p)| p.level).collect();
        assert_eq!(levels, vec![0, 1]);
    }

    #[test]
    fn a_rat_is_faster_than_a_looter() {
        let mut w = demo();
        for _ in 0..40 {
            w.perform(Action::Wait);
        }
        // 40 turns at speed 125 is 50 rat actions, the last one due at or
        // after the player's time.
        let (rat, _) = rats(&w)[0];
        assert_eq!(w.time(), 40 * TURN);
        assert!(w.actor(rat).next_time >= w.time());
        assert!(w.actor(rat).next_time < w.time() + TURN);
    }

    #[test]
    fn actors_do_not_share_a_cell() {
        let mut w = demo();
        let (rat, pos) = rats(&w)[0];
        w.player_mut().pos = pos.offset(-1, 0);
        let events = w.perform(Action::Move(Dir8::E));
        assert_eq!(events, vec![Event::Message("A rat is in the way.".into())]);
        assert_eq!(w.time(), 0);
        assert_eq!(w.actor(rat).pos, pos);
        assert!(w.spawn_actor(ActorKind::Rat, pos).is_none());

        for _ in 0..200 {
            w.perform(Action::Wait);
            let mut seen = std::collections::HashSet::new();
            for (_, a) in w.actors() {
                assert!(seen.insert(a.pos), "two actors at {:?}", a.pos);
            }
        }
    }

    #[test]
    fn actions_have_turn_costs() {
        let mut w = demo();
        // A step.
        w.perform(Action::Move(Dir8::W));
        assert_eq!(w.time(), TURN);
        // Opening the chest at (4, 4), next to the player at (4, 5).
        let chest = w.levels[0].cell(4, 4).unwrap().structures[0];
        w.interact(InteractionTarget::Structure(chest), Interaction::Open);
        assert_eq!(w.time(), 2 * TURN);
        // Moving a sword from the chest to the pack, then to a free hand.
        let storage = w.structure(chest).container.unwrap();
        let sword = w
            .container(storage)
            .items()
            .iter()
            .map(|(i, _, _)| *i)
            .find(|i| w.item(*i).kind == ItemKind::Sword)
            .unwrap();
        let bag = w.player_bag().unwrap();
        w.perform(Action::MoveItem(sword, ItemDest::Container(bag, None)));
        assert_eq!(w.time(), 3 * TURN);
        // Rearranging inside the pack is free.
        w.perform(Action::MoveItem(
            sword,
            ItemDest::Container(bag, Some((4, 1))),
        ));
        assert_eq!(w.time(), 3 * TURN);
        w.perform(Action::MoveItem(sword, ItemDest::Equip(EquipSlot::OffHand)));
        assert_eq!(w.time(), 4 * TURN);
        // A slot that is taken: nothing happens, no time passes.
        let events = w.perform(Action::MoveItem(
            sword,
            ItemDest::Equip(EquipSlot::MainHand),
        ));
        assert_eq!(events.len(), 1);
        assert_eq!(w.time(), 4 * TURN);
        // Dropping is free.
        w.perform(Action::MoveItem(sword, ItemDest::Ground));
        assert_eq!(w.time(), 4 * TURN);
        assert_eq!(w.item(sword).location, ItemLocation::Ground(w.player().pos));
    }

    #[test]
    fn take_all_costs_a_turn_per_item() {
        let mut w = demo();
        let pos = GridPos::new(0, 6, 6);
        w.interact(InteractionTarget::ItemsAt(pos), Interaction::TakeAll);
        assert_eq!(w.time(), 4 * TURN);
    }

    #[test]
    fn items_out_of_reach_cannot_be_moved() {
        let mut w = demo();
        let chest = w.levels[0].cell(4, 4).unwrap().structures[0];
        let storage = w.structure(chest).container.unwrap();
        let inside = w.container(storage).items()[0].0;
        let bag = w.player_bag().unwrap();
        // The chest is closed.
        let events = w.perform(Action::MoveItem(inside, ItemDest::Container(bag, None)));
        assert_eq!(events, vec![Event::Message("You can't reach that.".into())]);
        assert_eq!(w.item(inside).location, ItemLocation::Container(storage));
        // Open it, walk away, and it is out of reach again.
        w.interact(InteractionTarget::Structure(chest), Interaction::Open);
        assert!(w.storage_in_reach(storage));
        w.player_mut().pos = GridPos::new(0, 20, 20);
        assert!(!w.item_in_reach(inside));
        // A sword far off on the ground.
        let far = *w.levels[0].cell(6, 6).unwrap().items.last().unwrap();
        w.perform(Action::MoveItem(far, ItemDest::Equip(EquipSlot::OffHand)));
        assert_eq!(
            w.item(far).location,
            ItemLocation::Ground(GridPos::new(0, 6, 6))
        );
        assert_eq!(w.time(), TURN);
    }

    /// A walk that uses every kind of action: down into the first barrow,
    /// through its door, and back out.
    fn script(w: &World) -> Vec<Action> {
        let chest = w.levels[0].cell(4, 4).unwrap().structures[0];
        let mut actions = vec![
            Action::Move(Dir8::W),
            Action::Interact(InteractionTarget::Structure(chest), Interaction::Open),
            Action::Interact(
                InteractionTarget::ItemsAt(GridPos::new(0, 5, 5)),
                Interaction::TakeAll,
            ),
            Action::Wait,
            Action::Move(Dir8::E),
        ];
        // Round the first mound to its entrance at (10, 13) and go down.
        actions.extend([Action::Move(Dir8::S); 9]);
        actions.extend([Action::Move(Dir8::E); 5]);
        actions.extend([Action::Move(Dir8::N); 3]);
        actions.extend([Action::Wait; 30]);
        actions.extend([Action::Move(Dir8::S); 3]);
        actions
    }

    #[test]
    fn a_recorded_expedition_replays_to_the_same_state() {
        let run = |seed| {
            let mut w = World::new_demo(seed);
            let mut log = Vec::new();
            for action in script(&w) {
                log.extend(w.perform(action));
            }
            (w, log)
        };
        let (a, log_a) = run(2026);
        let (b, log_b) = run(2026);
        assert_eq!(log_a, log_b);
        assert_eq!(format!("{a:?}"), format!("{b:?}"));
        assert!(a.time() > 40 * TURN, "the script should mostly succeed");
        for down in [true, false] {
            assert!(log_a.contains(&Event::LevelChanged { down }));
        }

        // Another seed gives another story.
        let (c, _) = run(2027);
        assert_ne!(format!("{a:?}"), format!("{c:?}"));
    }
}
