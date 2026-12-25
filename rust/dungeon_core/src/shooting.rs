//! What the looter shoots with: bows, a sling and three crossbows.
//!
//! A bow is drawn and loosed in one action and goes by the arm that draws
//! it. A crossbow is slow and strong: it has to be made ready with a bolt
//! first, which can be done long before the fight, and then hits as hard
//! for a scholar as for a smith. A sling costs next to nothing and its
//! stones are blunt, which is what bone minds. Under the open sky there
//! are always stones for it underfoot.
//!
//! The numbers are the weapons' own, in `data/items.ron`, the words in
//! `data/text/shooting.ron`. A crossbow with a bolt in it has a `fuel`
//! of 1.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::action::cost;
use crate::actor::ActorId;
use crate::entity::{EquipSlot, Item, ItemId, ItemKind, ItemLocation};
use crate::geom::GridPos;
use crate::noise::{loud, Sound};
use crate::path;
use crate::world::{Event, World};

/// Stamina it takes to draw a crossbow.
const DRAWING: i32 = 1;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Words {
    /// Nothing in hand that shoots.
    pub nothing: String,
    /// Swinging a thing that shoots.
    pub no_club: String,
    /// None left of what the weapon shoots: `{shots}`.
    none_left: String,
    /// The last one is gone: `{shot}`.
    last: String,
    pub not_ready: String,
    /// On the right-click menu, with `{weapon}` and `{turns}`.
    load: String,
    load_note: String,
    loaded_note: String,
    not_in_hand: String,
    /// Done, by hand, with a stirrup and with a crank.
    by_hand: String,
    by_foot: String,
    by_crank: String,
}

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/shooting.ron")).expect("data/text/shooting.ron")
});

pub(crate) fn words() -> &'static Words {
    &WORDS
}

impl Item {
    /// Whether it is a crossbow with a bolt in it.
    pub fn is_loaded(&self) -> bool {
        self.fuel > 0 && self.kind.weapon().is_some_and(|w| w.load > 0)
    }
}

impl World {
    /// What the weapon in hand shoots, from somewhere on the looter.
    /// Arrows, if it does not shoot.
    pub fn shots(&self) -> Option<ItemId> {
        let kind = self.wielded().1.ammunition().unwrap_or(ItemKind::Arrows);
        self.carried_items()
            .into_iter()
            .find(|i| self.item(*i).kind == kind && self.item(*i).count > 0)
    }

    /// Whether the ground gives the looter something to shoot: a sling
    /// under the open sky.
    fn stones_underfoot(&self) -> bool {
        self.wielded().1.ammunition() == Some(ItemKind::SlingStones)
            && self.player().pos.level == crate::field::SURFACE
    }

    /// How many shots the looter has before they run out, the one in the
    /// groove among them.
    pub fn shots_left(&self) -> u32 {
        if self.stones_underfoot() {
            return u32::MAX;
        }
        let ready = self.wielded().0.is_some_and(|i| self.item(i).is_loaded());
        let kind = self.wielded().1.ammunition().unwrap_or(ItemKind::Arrows);
        let carried: u32 = self
            .carried_items()
            .into_iter()
            .filter(|i| self.item(*i).kind == kind)
            .map(|i| self.item(i).count)
            .sum();
        carried + u32::from(ready)
    }

    /// Whether the weapon in hand has to be made ready before it shoots.
    pub fn must_load(&self) -> bool {
        let (item, weapon) = self.wielded();
        weapon.load > 0 && item.is_some_and(|i| !self.item(i).is_loaded())
    }

    /// Whether it has to be, and there is a bolt to do it with.
    pub(crate) fn could_load(&self) -> bool {
        self.must_load() && self.shots().is_some()
    }

    /// Why there is nothing to shoot, if there is nothing.
    pub(crate) fn nothing_to_shoot(&self) -> Option<String> {
        let kind = self.wielded().1.ammunition()?;
        (self.shots_left() == 0).then(|| WORDS.none_left.replace("{shots}", kind.name()))
    }

    /// True if a shot from where the looter stands would find the target.
    pub(crate) fn can_aim_at(&self, target: ActorId) -> bool {
        let (here, there) = (self.player().pos, self.actor(target).pos);
        self.wielded().1.ranged
            && self.is_visible(there)
            && !self.barrier_between(here, there)
            && self.sight().brightness(there) > 0
            && path::line_clear((here.x, here.y), (there.x, there.y), |x, y| {
                self.blocks_sight(GridPos::new(here.level, x, y))
            })
    }

    /// True if the looter could shoot at the target now.
    pub fn can_shoot(&self, target: ActorId) -> bool {
        self.can_aim_at(target) && !self.must_load() && self.shots_left() > 0
    }

    /// Draws the crossbow in hand and lays a bolt in it. Returns the time.
    pub(crate) fn load_weapon(&mut self, events: &mut Vec<Event>) -> u32 {
        let (Some(item), weapon) = self.wielded() else {
            return cost::FREE;
        };
        let Some(bolts) = self.shots() else {
            events.extend(self.nothing_to_shoot().map(Event::Message));
            return cost::FREE;
        };
        self.take_one(bolts, events);
        self.items[item.0 as usize].fuel = 1;
        let p = self.player_mut();
        p.stamina = (p.stamina - DRAWING).max(0);
        let line = match self.item(item).kind {
            ItemKind::HandCrossbow => &WORDS.by_hand,
            ItemKind::HeavyCrossbow => &WORDS.by_crank,
            _ => &WORDS.by_foot,
        };
        events.push(Event::Message(line.clone()));
        let here = self.player().pos;
        let sound = Sound::CrossbowWind;
        self.make_noise(here, loud::HANDLE, sound, ActorId::PLAYER, true, events);
        weapon.load
    }

    /// Puts a weapon in the looter's hands and what it shoots in the bag,
    /// ready to shoot, for the test scripts.
    pub fn qa_arm(&mut self, kind: ItemKind) -> Option<ItemId> {
        let here = ItemLocation::Ground(self.player().pos);
        let id = self.spawn_item(kind, here)?;
        self.detach(id);
        for slot in [EquipSlot::MainHand, EquipSlot::OffHand] {
            if let Some(old) = self.player_mut().equipment[slot.index()].take() {
                self.items[old.0 as usize].location = here;
            }
        }
        if !self.equip(id, EquipSlot::MainHand) {
            return None;
        }
        let weapon = kind.weapon()?;
        if let Some(shot) = weapon.ammunition() {
            let bag = ItemLocation::Container(self.player_bag()?);
            self.spawn_item(shot, bag)?;
        }
        self.items[id.0 as usize].fuel = u32::from(weapon.load > 0);
        Some(id)
    }

    /// The menu's line for making a crossbow ready.
    pub(crate) fn load_label(&self, id: ItemId) -> Option<(String, String, bool)> {
        let item = self.item(id);
        let weapon = item.kind.weapon().filter(|w| w.load > 0)?;
        let label = WORDS.load.replace("{weapon}", item.kind.name());
        let (note, live) = if item.is_loaded() {
            (WORDS.loaded_note.clone(), false)
        } else if self.wielded().0 != Some(id) {
            (WORDS.not_in_hand.clone(), false)
        } else if let Some(why) = self.nothing_to_shoot() {
            (why, false)
        } else {
            let turns = f64::from(weapon.load) / 100.0;
            (WORDS.load_note.replace("{turns}", &turns.to_string()), true)
        };
        Some((label, note, live))
    }

    pub(crate) fn shot_sound(&self) -> Sound {
        let weapon = self.wielded().1;
        match weapon.ammunition() {
            Some(ItemKind::SlingStones) => Sound::SlingShot,
            _ if weapon.load > 0 => Sound::CrossbowShot,
            _ => Sound::BowShot,
        }
    }

    /// Takes one off a bundle, and says so when it was the last.
    fn take_one(&mut self, bundle: ItemId, events: &mut Vec<Event>) {
        let kind = self.item(bundle).kind;
        self.items[bundle.0 as usize].count -= 1;
        if self.item(bundle).count == 0 {
            self.destroy_item(bundle);
            if self.shots().is_none() {
                events.push(Event::Message(WORDS.last.replace("{shot}", one_of(kind))));
            }
        }
    }

    /// The shot is gone from the bow, the groove or the pouch, and lies
    /// where it flew one time in two.
    pub(crate) fn spend_shot(&mut self, target: ActorId, events: &mut Vec<Event>) {
        let (item, weapon) = self.wielded();
        let Some(kind) = weapon.ammunition() else {
            return;
        };
        if let Some(item) = item.filter(|_| weapon.load > 0) {
            self.items[item.0 as usize].fuel = 0;
        } else if self.stones_underfoot() {
            // One stone among many: nobody looks for it.
            return;
        } else if let Some(bundle) = self.shots() {
            self.take_one(bundle, events);
        }
        if self.play_rng.range(1, 6) < 4 {
            return;
        }
        let pos = self.actor(target).pos;
        let lying = self.levels[pos.level]
            .cell(pos.x, pos.y)
            .and_then(|c| c.items.iter().copied().find(|i| self.item(*i).kind == kind));
        match lying {
            Some(stack) => self.items[stack.0 as usize].count += 1,
            None => {
                if let Some(new) = self.spawn_item(kind, ItemLocation::Ground(pos)) {
                    self.items[new.0 as usize].count = 1;
                }
            }
        }
    }
}

/// "arrow", "bolt", "stone".
fn one_of(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Bolts => "bolt",
        ItemKind::SlingStones => "stone",
        _ => "arrow",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::actor::ActorKind;
    use crate::background::Background;
    use crate::entity::EquipSlot;
    use crate::fight::Blow;
    use crate::rules::Attribute;
    use crate::world::{Interaction, InteractionTarget};

    const HERE: GridPos = GridPos::new(0, 36, 16);

    /// Open ground in daylight, a weapon in hand and some of what it
    /// shoots in the bag.
    fn armed(kind: ItemKind, shots: u32) -> (World, ItemId) {
        let b = Background::Warrior;
        let mut w = World::new_practice(5, "Tester", b.character(), Some(b));
        for actor in w.actors.iter_mut().skip(1) {
            actor.alive = false;
        }
        w.player_mut().pos = HERE;
        for slot in [EquipSlot::MainHand, EquipSlot::OffHand] {
            w.player_mut().equipment[slot.index()] = None;
        }
        let id = w.spawn_item(kind, ItemLocation::Ground(HERE)).unwrap();
        w.detach(id);
        assert!(w.equip(id, EquipSlot::MainHand));
        if shots > 0 {
            let bag = ItemLocation::Container(w.player_bag().unwrap());
            let shot = kind.weapon().unwrap().ammunition().unwrap();
            let bundle = w.spawn_item(shot, bag).unwrap();
            w.items[bundle.0 as usize].count = shots;
        }
        w.refresh_sight();
        (w, id)
    }

    /// A warden that stands and takes it.
    fn mark(w: &mut World, dx: i32) -> ActorId {
        let kind = ActorKind::StoneWarden;
        let id = w.spawn_actor(kind, HERE.offset(dx, 0)).unwrap();
        w.actors[id.0 as usize].next_time = u64::MAX / 2;
        id
    }

    fn shoot(w: &mut World, id: ActorId) -> Vec<Event> {
        w.perform(Action::Interact(
            InteractionTarget::Actor(id),
            Interaction::Attack(Blow::Shot),
        ))
    }

    fn shots_made(events: &[Event]) -> usize {
        let is = |e: &&Event| matches!(e, Event::Attack(_));
        events.iter().filter(is).count()
    }

    #[test]
    fn a_crossbow_is_loaded_and_then_shot() {
        let (mut w, bow) = armed(ItemKind::Crossbow, 2);
        let id = mark(&mut w, 5);
        assert!(w.must_load() && !w.can_shoot(id));
        let before = w.time();
        assert_eq!(shots_made(&shoot(&mut w, id)), 0);
        assert_eq!(w.time() - before, 150);
        assert!(w.item(bow).is_loaded());
        assert_eq!(w.item(bow).display_name(), "loaded crossbow");
        assert_eq!(w.shots_left(), 2);
        let before = w.time();
        assert_eq!(shots_made(&shoot(&mut w, id)), 1);
        assert_eq!(w.time() - before, 50);
        assert!(w.must_load());
        // The last bolt goes in and out, and then there is nothing.
        shoot(&mut w, id);
        assert_eq!(shots_made(&shoot(&mut w, id)), 1);
        assert_eq!(w.shots_left(), 0);
        let before = w.time();
        shoot(&mut w, id);
        assert_eq!(w.time(), before);
    }

    #[test]
    fn it_can_be_made_ready_from_the_pack_and_stays_so() {
        let (mut w, bow) = armed(ItemKind::HandCrossbow, 3);
        let (label, _, live) = w.use_label(bow).unwrap();
        assert_eq!(label, "Load the hand crossbow");
        assert!(live);
        w.perform(Action::UseItem(bow));
        assert!(w.item(bow).is_loaded());
        assert!(!w.use_label(bow).unwrap().2);
        for _ in 0..5 {
            w.perform(Action::Wait);
        }
        assert!(w.item(bow).is_loaded());
        // It leaves the other hand for a light.
        assert!(!w.wielded().1.two_handed);
    }

    #[test]
    fn a_crossbow_is_as_strong_in_weak_hands() {
        // Damage of the first hit against each Strength, on the same dice.
        let hurt = |kind: ItemKind, strength: u8| {
            let (mut w, bow) = armed(kind, 5);
            w.player_mut()
                .character
                .set_attribute(Attribute::Strength, strength, 999);
            w.items[bow.0 as usize].fuel = u32::from(w.wielded().1.load > 0);
            let id = mark(&mut w, 3);
            w.actors[id.0 as usize].mind.state = crate::ai::State::Dormant;
            let events = shoot(&mut w, id);
            events.iter().find_map(|e| match e {
                Event::Message(m) if m.contains('[') || m.contains('(') => Some(m.clone()),
                _ => None,
            })
        };
        assert_eq!(hurt(ItemKind::Crossbow, 1), hurt(ItemKind::Crossbow, 5));
        assert_ne!(hurt(ItemKind::HornBow, 1), hurt(ItemKind::HornBow, 5));
    }

    #[test]
    fn a_sling_finds_its_stones_under_the_sky_and_not_below() {
        let (mut w, _) = armed(ItemKind::Sling, 0);
        let id = mark(&mut w, 4);
        assert!(w.can_shoot(id));
        assert_eq!(shots_made(&shoot(&mut w, id)), 1);
        w.player_mut().pos.level = 1;
        assert_eq!(w.shots_left(), 0);
        assert_eq!(
            w.nothing_to_shoot().as_deref(),
            Some("You have no sling stones.")
        );
    }

    #[test]
    fn arrows_do_not_fit_a_crossbow() {
        let (mut w, _) = armed(ItemKind::Crossbow, 0);
        let bag = ItemLocation::Container(w.player_bag().unwrap());
        w.spawn_item(ItemKind::Arrows, bag).unwrap();
        assert_eq!(w.shots_left(), 0);
        assert!(!w.could_load());
    }

    #[test]
    fn each_has_its_own_range() {
        let far = |k: ItemKind, tiles| k.weapon().unwrap().too_far(tiles);
        assert_eq!(far(ItemKind::Bow, 5), 0);
        assert_eq!(far(ItemKind::Bow, 6), 1);
        assert_eq!(far(ItemKind::LongBow, 8), 0);
        assert_eq!(far(ItemKind::LongBow, 12), 1);
        assert_eq!(far(ItemKind::LongBow, 13), 2);
        assert_eq!(far(ItemKind::HandCrossbow, 9), 2);
    }
}
