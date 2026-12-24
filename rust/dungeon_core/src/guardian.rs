//! The dead that guard something of their own: the wight and its grave
//! goods, the masked dead and its mask, the stone warden and its hall.
//!
//! A wight knows who carries what was buried with it and comes for them
//! wherever they are on its level; put the goods down and it takes them
//! home instead. The masked dead sleeps through anything while the mask
//! is on its face, and wants it back the moment it is not. A stone
//! warden wakes when its threshold is crossed and never leaves its hall.

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::entity::{ItemId, ItemKind, ItemLocation, Make};
use crate::geom::GridPos;
use crate::loot::Find;
use crate::path;
use crate::world::{Event, World};

/// How near its tomb goods must lie to be a wight's.
pub const CLAIM_RADIUS: u32 = 3;
/// How close to a stone warden its threshold lies.
pub const THRESHOLD: u32 = 4;
/// How far from its plinth a stone warden's hall reaches.
pub const HALL: u32 = 7;
/// Stamina a wight's wound takes besides.
pub const DRAIN_STAMINA: i32 = 2;
/// How near a wight's tomb the cold is felt.
pub const COLD_RADIUS: u32 = 5;
/// A stone warden's eyes: gems by its tier.
pub const EYES: u32 = 2;

/// Something one of the dead will come for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Claim {
    pub item: ItemId,
    pub owner: ActorId,
    /// The owner is carrying it home.
    pub borne: bool,
}

impl World {
    pub fn claims(&self) -> &[Claim] {
        &self.claims
    }

    /// Whose an item is, if one of the dead wants it back.
    pub fn claimed_by(&self, item: ItemId) -> Option<ActorId> {
        self.claims
            .iter()
            .find(|c| c.item == item && self.actor(c.owner).alive)
            .map(|c| c.owner)
    }

    /// Goods laid in a tomb belong to the wight that lies by it.
    pub(crate) fn claim_goods(&mut self, at: GridPos, goods: &[ItemId]) {
        let owner = self
            .actors()
            .filter(|(_, a)| a.alive && a.kind == ActorKind::Wight && a.pos.level == at.level)
            .filter(|(_, a)| a.mind.home.distance(at) <= CLAIM_RADIUS)
            .min_by_key(|(_, a)| a.mind.home.distance(at))
            .map(|(id, _)| id);
        if let Some(owner) = owner {
            self.claims.extend(goods.iter().map(|item| Claim {
                item: *item,
                owner,
                borne: false,
            }));
        }
    }

    /// Whether noise and the handling of goods leave a sleeper asleep.
    pub(crate) fn sleeps_through(&self, id: ActorId) -> bool {
        let actor = self.actor(id);
        match actor.kind {
            ActorKind::MaskedDead => actor.masked,
            ActorKind::StoneWarden => true,
            // A hound that has eaten stays where it is.
            ActorKind::BarrowHound => actor.smelled,
            _ => false,
        }
    }

    /// Whether one of the dead knows where the looter is without
    /// seeing or hearing them: no soft step shakes it off.
    pub(crate) fn knows_where(&self, id: ActorId) -> bool {
        match self.actor(id).kind {
            ActorKind::Wight | ActorKind::MaskedDead => self.carried_claims(id),
            ActorKind::StoneWarden => true,
            _ => false,
        }
    }

    fn carried_claims(&self, owner: ActorId) -> bool {
        let carried = self.carried_items();
        self.claims
            .iter()
            .any(|c| c.owner == owner && !c.borne && carried.contains(&c.item))
    }

    /// Its goods lying where the looter left them, away from its tomb.
    fn loose_claims(&self, owner: ActorId) -> Vec<(ItemId, GridPos)> {
        let home = self.actor(owner).mind.home;
        self.claims
            .iter()
            .filter(|c| c.owner == owner && !c.borne)
            .filter_map(|c| match self.item(c.item).location {
                ItemLocation::Ground(p) if p.level == home.level && p.distance(home) > 1 => {
                    Some((c.item, p))
                }
                _ => None,
            })
            .collect()
    }

    /// The turn of one of the guarding dead, if what it guards decides
    /// it. `None` leaves the turn to the common run of things.
    pub(crate) fn guardian_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        match self.actor(id).kind {
            ActorKind::StoneWarden => self.warden_turn(id, events),
            ActorKind::Wight | ActorKind::MaskedDead => self.claimant_turn(id, events),
            _ => None,
        }
    }

    fn warden_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let (here, home, state) = {
            let a = self.actor(id);
            (a.pos, a.mind.home, a.mind.state)
        };
        let player = self.player().pos;
        let same = player.level == here.level;
        match state {
            State::Dormant => {
                let crossed = same
                    && player.distance(here) <= THRESHOLD
                    && path::line_clear((here.x, here.y), (player.x, player.y), |x, y| {
                        self.blocks_sight(GridPos::new(here.level, x, y))
                    });
                if !crossed {
                    return None;
                }
                if self.is_visible(here) {
                    events.push(Event::Message(
                        "Stone grinds on stone. The statue steps down from its plinth.".into(),
                    ));
                }
                self.start_hunting(id, false, events);
                Some(cost::WAIT)
            }
            State::Hunting => {
                if !same || player.distance(home) > HALL {
                    if self.is_visible(here) {
                        events.push(Event::Message(
                            "The stone warden stops at the edge of its hall, and turns back."
                                .into(),
                        ));
                    }
                    let actor = &mut self.actors[id.0 as usize];
                    actor.mind.state = State::Returning;
                    actor.mind.last_known = None;
                    events.push(Event::Lost(id));
                    return Some(cost::WAIT);
                }
                // Inside its hall nothing is hidden from it.
                let now = self.time;
                let mind = &mut self.actors[id.0 as usize].mind;
                mind.seen_at = now;
                mind.last_known = Some(player);
                None
            }
            // Sounds elsewhere are nothing to it.
            State::Investigating => {
                self.actors[id.0 as usize].mind.state = State::Returning;
                None
            }
            _ => None,
        }
    }

    fn claimant_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let (kind, here, home, state) = {
            let a = self.actor(id);
            (a.kind, a.pos, a.mind.home, a.mind.state)
        };
        if self.actor(id).masked {
            return None;
        }
        let player = self.player().pos;
        // The cold of a wight's tomb is felt before the wight is seen.
        if kind == ActorKind::Wight
            && state == State::Dormant
            && !self.actor(id).smelled
            && player.level == here.level
            && player.distance(here) <= COLD_RADIUS
        {
            self.actors[id.0 as usize].smelled = true;
            events.push(Event::Message(
                "It is colder here than it was in the passage.".into(),
            ));
        }
        if self.carried_claims(id) {
            if player.level != here.level {
                return None;
            }
            if state != State::Hunting {
                if self.is_visible(here) {
                    events.push(Event::Message(format!(
                        "The {} turns its head to what you are carrying. It knows whose that is.",
                        kind.name()
                    )));
                } else {
                    events.push(Event::Message(
                        "Somewhere behind you something has missed what you took.".into(),
                    ));
                }
                self.start_hunting(id, false, events);
            }
            // It does not need to see whoever has its goods.
            let now = self.time;
            let mind = &mut self.actors[id.0 as usize].mind;
            mind.seen_at = now;
            mind.last_known = Some(player);
            return None;
        }
        // Bearing its goods home, it wants nothing else.
        let bearing = self.claims.iter().any(|c| c.owner == id && c.borne);
        if bearing && here == home {
            self.lay_down_claims(id, home);
            let mind = &mut self.actors[id.0 as usize].mind;
            mind.state = mind.rest;
            mind.last_known = None;
            return Some(cost::WAIT);
        }
        if state == State::Dormant {
            return None;
        }
        let loose = self.loose_claims(id);
        let Some((_, at)) = loose.iter().min_by_key(|(_, p)| p.distance(here)).copied() else {
            if bearing {
                self.actors[id.0 as usize].mind.state = State::Returning;
            }
            return None;
        };
        if state == State::Hunting {
            self.actors[id.0 as usize].grabbing = false;
            events.push(Event::Lost(id));
            if self.is_visible(here) {
                events.push(Event::Message(format!(
                    "The {} leaves you for what you put down.",
                    kind.name()
                )));
            }
        }
        self.actors[id.0 as usize].mind.state = State::Returning;
        if here.distance(at) <= 1 {
            let mine: Vec<ItemId> = loose
                .iter()
                .filter(|(_, p)| *p == at)
                .map(|(i, _)| *i)
                .collect();
            for item in mine {
                self.detach(item);
                self.items[item.0 as usize].location = ItemLocation::Gone;
                if kind == ActorKind::MaskedDead {
                    // The mask goes back on its face.
                    self.claims.retain(|c| c.item != item);
                    self.actors[id.0 as usize].masked = true;
                } else if let Some(c) = self.claims.iter_mut().find(|c| c.item == item) {
                    c.borne = true;
                }
            }
            if self.is_visible(here) {
                events.push(Event::Message(match kind {
                    ActorKind::MaskedDead => {
                        "The dead thing lifts the mask in both hands and sets it back on its face."
                            .into()
                    }
                    _ => format!("The {} gathers up what is its own.", kind.name()),
                }));
            }
            if kind == ActorKind::MaskedDead {
                self.actors[id.0 as usize].mind.rest = State::Dormant;
            }
            return Some(cost::STEP);
        }
        Some(self.walk_creature_toward(id, at, events))
    }

    /// Puts what a wight carried home down by its tomb.
    fn lay_down_claims(&mut self, owner: ActorId, at: GridPos) {
        let borne: Vec<ItemId> = self
            .claims
            .iter()
            .filter(|c| c.owner == owner && c.borne)
            .map(|c| c.item)
            .collect();
        for item in borne {
            self.reattach(item, ItemLocation::Ground(at), None);
        }
        for c in &mut self.claims {
            if c.owner == owner {
                c.borne = false;
            }
        }
    }

    /// What one of the guarding dead leaves when it is ended: the goods
    /// it was carrying, its mask, the gems of its eyes.
    pub(crate) fn guardian_falls(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let (kind, at, masked) = {
            let a = self.actor(id);
            (a.kind, a.pos, a.masked)
        };
        self.lay_down_claims(id, at);
        self.claims.retain(|c| c.owner != id);
        match kind {
            ActorKind::MaskedDead if masked => {
                let make = self.mask_make();
                self.put(mask(make), ItemLocation::Ground(at));
                events.push(Event::Message(
                    "The mask rings on the stone and lies there, face up.".into(),
                ));
            }
            ActorKind::StoneWarden => {
                let tier = self.district_at(at).map_or(3, |d| d.tier as i32);
                let burial = crate::loot::Burial::new(
                    crate::loot::Rank::Noble,
                    tier.clamp(1, 5) as u8,
                    crate::loot::TombState::SealedDry,
                );
                for _ in 0..EYES {
                    let finds = crate::loot::good(
                        &mut self.play_rng,
                        crate::loot::Good::Gems,
                        60 * tier,
                        burial,
                    );
                    // One stone to an eye.
                    for find in finds.into_iter().take(1) {
                        self.put(Find { count: 1, ..find }, ItemLocation::Ground(at));
                    }
                }
                events.push(Event::Message(
                    "The stone warden breaks across the middle. Its eyes are cut stones, and they have come loose."
                        .into(),
                ));
            }
            _ => {}
        }
    }

    fn mask_make(&mut self) -> Make {
        if self.play_rng.percent(30) {
            Make::Gold
        } else {
            Make::Silver
        }
    }

    /// Lifts the mask off the masked dead. It wakes at once, and goes
    /// for whoever has it.
    pub(crate) fn take_mask(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let actor = self.actor(id);
        if actor.kind != ActorKind::MaskedDead
            || !actor.masked
            || !actor.alive
            || !self.player().pos.is_adjacent(actor.pos)
        {
            events.push(Event::Message("There is no mask in reach.".into()));
            return cost::FREE;
        }
        let at = actor.pos;
        let make = self.mask_make();
        let pack = self.player_bag();
        let item = pack
            .and_then(|c| self.put(mask(make), ItemLocation::Container(c)))
            .or_else(|| self.put(mask(make), ItemLocation::Ground(self.player().pos)));
        let Some(item) = item else {
            return cost::FREE;
        };
        self.actors[id.0 as usize].masked = false;
        self.actors[id.0 as usize].revealed = true;
        self.claims.push(Claim {
            item,
            owner: id,
            borne: false,
        });
        let stowed = matches!(self.item(item).location, ItemLocation::Container(_));
        events.push(Event::Message(format!(
            "You lift the {} from the dead face. {} Under it the eyes are open.",
            self.item(item).display_name(),
            if stowed {
                "It goes into your pack."
            } else {
                "There is no room for it in your pack: it lies at your feet."
            }
        )));
        self.handled(Some(at), crate::noise::Sound::ItemTake, events);
        self.start_hunting(id, false, events);
        cost::TAKE
    }
}

/// The mask of the masked dead.
fn mask(make: Make) -> Find {
    Find {
        make: Some(make),
        ..Find::plain(ItemKind::BurialMask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::entity::StructureKind;
    use crate::geom::Dir8;
    use crate::world::{Interaction, InteractionTarget};

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn hall() -> World {
        let rows: &[&str] = &[
            "####################",
            "#..................#",
            "#@.................#",
            "#..................#",
            "####################",
        ];
        let mut w = World::from_rows(rows, Background::Barbarian, 3);
        w.no_wandering = true;
        w
    }

    fn said(events: &[Event], what: &str) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(what)))
    }

    fn state(w: &World, id: ActorId) -> State {
        w.actor(id).mind.state
    }

    #[test]
    fn a_wight_comes_for_its_goods_and_takes_them_home_when_they_are_put_down() {
        let mut w = hall();
        let wight = w.spawn_actor(ActorKind::Wight, at(4, 1)).unwrap();
        w.actors[wight.0 as usize].met = true;
        assert_eq!(state(&w, wight), State::Dormant);
        let tomb = w.spawn_structure(StructureKind::Sarcophagus, at(4, 2));
        w.stock(tomb, vec![Find::plain(ItemKind::Torc)]);
        let torc = w
            .claims()
            .iter()
            .find(|c| c.owner == wight)
            .map(|c| c.item)
            .expect("the torc is the wight's");
        // Carried off, out of its sight.
        w.detach(torc);
        let pack = w.player_bag().unwrap();
        w.reattach(torc, ItemLocation::Container(pack), None);
        w.player_mut().pos = at(16, 2);
        w.refresh_sight();
        let events = w.perform(Action::Wait);
        assert!(said(&events, "missed what you took"));
        assert_eq!(state(&w, wight), State::Hunting);
        // It never loses the track.
        for _ in 0..40 {
            w.perform(Action::Wait);
            if w.actor(wight).pos.is_adjacent(w.player().pos) {
                break;
            }
        }
        assert!(w.actor(wight).pos.is_adjacent(w.player().pos));
        // Put down, the goods end the hunt.
        w.player_mut().stamina = 30;
        w.detach(torc);
        w.reattach(torc, ItemLocation::Ground(at(16, 3)), None);
        for _ in 0..60 {
            w.player_mut().health = Default::default();
            w.perform(Action::Wait);
            if state(&w, wight) == State::Dormant {
                break;
            }
        }
        assert_eq!(state(&w, wight), State::Dormant);
        assert_eq!(w.actor(wight).pos, at(4, 1));
        assert_eq!(w.item(torc).location, ItemLocation::Ground(at(4, 1)));
        assert!(w.claims().iter().all(|c| !c.borne));
    }

    #[test]
    fn a_wights_wound_drains() {
        let mut w = hall();
        let before = (w.player().stamina, w.player().stamina_max());
        let mut events = Vec::new();
        w.wound_effects(ActorKind::Wight, &mut events);
        assert_eq!(w.player().stamina, before.0 - DRAIN_STAMINA);
        assert_eq!(w.player().stamina_max(), before.1 - 1);
        assert!(said(&events, "cold"));
    }

    #[test]
    fn the_masked_dead_sleeps_until_the_mask_is_taken_and_wants_it_back() {
        let mut w = hall();
        let dead = w.spawn_actor(ActorKind::MaskedDead, at(2, 2)).unwrap();
        w.actors[dead.0 as usize].met = true;
        assert!(w.actor(dead).masked);
        // Noise and looting beside it are nothing to it.
        let chest = w.spawn_structure(StructureKind::Chest, at(2, 1));
        let mut events = Vec::new();
        w.make_noise(
            at(1, 2),
            9,
            crate::noise::Sound::WoodBreak,
            ActorId::PLAYER,
            true,
            &mut events,
        );
        w.disturb(w.structure(chest).pos, &mut events);
        assert_eq!(state(&w, dead), State::Dormant);
        // The mask is there to be taken.
        let target = InteractionTarget::Actor(dead);
        assert!(w
            .interactions_at(at(2, 2))
            .contains(&(target, Interaction::TakeMask)));
        let events = w.perform(Action::Interact(target, Interaction::TakeMask));
        assert!(said(&events, "eyes are open"));
        assert!(!w.actor(dead).masked);
        assert_eq!(state(&w, dead), State::Hunting);
        let mask = w.best_tool(ItemKind::BurialMask).expect("the mask").0;
        assert!(matches!(w.item(mask).make, Some(Make::Silver | Make::Gold)));
        assert_eq!(w.claimed_by(mask), Some(dead));
        // Dropped and left, it goes back on the face and the thing lies
        // down again.
        w.detach(mask);
        w.reattach(mask, ItemLocation::Ground(at(6, 3)), None);
        w.player_mut().pos = at(17, 2);
        for _ in 0..60 {
            w.perform(Action::Wait);
            if state(&w, dead) == State::Dormant {
                break;
            }
        }
        assert!(w.actor(dead).masked);
        assert_eq!(state(&w, dead), State::Dormant);
        assert_eq!(w.item(mask).location, ItemLocation::Gone);
    }

    #[test]
    fn a_stone_warden_wakes_at_its_threshold_and_keeps_to_its_hall() {
        let mut w = hall();
        w.player_mut().pos = at(18, 2);
        let warden = w.spawn_actor(ActorKind::StoneWarden, at(6, 2)).unwrap();
        w.actors[warden.0 as usize].met = true;
        // A din far off does not wake it.
        let mut events = Vec::new();
        w.make_noise(
            at(18, 2),
            9,
            crate::noise::Sound::WoodBreak,
            ActorId::PLAYER,
            true,
            &mut events,
        );
        for _ in 0..3 {
            w.perform(Action::Wait);
        }
        assert_eq!(state(&w, warden), State::Dormant);
        // Its threshold crossed, it comes.
        w.player_mut().pos = at(6 + THRESHOLD as i32, 2);
        w.perform(Action::Wait);
        w.perform(Action::Wait);
        assert_eq!(state(&w, warden), State::Hunting);
        // Out of its hall, it turns back to its plinth.
        w.player_mut().pos = at(18, 2);
        for _ in 0..40 {
            w.perform(Action::Wait);
            assert!(w.actor(warden).pos.distance(at(6, 2)) <= HALL);
            if state(&w, warden) == State::Dormant {
                break;
            }
        }
        assert_eq!(state(&w, warden), State::Dormant);
        assert_eq!(w.actor(warden).pos, at(6, 2));
    }

    #[test]
    fn a_broken_warden_leaves_its_eyes_and_a_felled_masked_dead_its_mask() {
        let mut w = hall();
        let warden = w.spawn_actor(ActorKind::StoneWarden, at(3, 2)).unwrap();
        let mut events = Vec::new();
        w.actors[warden.0 as usize].alive = false;
        w.guardian_falls(warden, &mut events);
        let gems = w.levels[1].cell(3, 2).unwrap().items.len();
        assert_eq!(gems as u32, EYES);
        let dead = w.spawn_actor(ActorKind::MaskedDead, at(5, 2)).unwrap();
        w.actors[dead.0 as usize].alive = false;
        w.guardian_falls(dead, &mut events);
        let lying = &w.levels[1].cell(5, 2).unwrap().items;
        assert!(lying
            .iter()
            .any(|i| w.item(*i).kind == ItemKind::BurialMask));
        let _ = Dir8::E;
    }
}
