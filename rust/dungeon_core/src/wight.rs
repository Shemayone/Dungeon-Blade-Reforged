//! Parley with the dead that claim their goods (milestone 14b): a wight,
//! or the masked dead with its mask gone, hunting what was taken from
//! its tomb can be spoken to while it is in view. Give the goods back,
//! bargain to keep one piece, or speak the old words of rest over it.
//! One that has been failed once will not hear the looter again.
//!
//! The talk reuses the parley screen of the gangs. Who is being spoken
//! to and who will not listen are not saved.

use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::check::{self, Difficulty, Modifier};
use crate::entity::{ItemId, ItemLocation};
use crate::faction::{Approach, ParleyOffer, ParleyView};
use crate::rules::Skill;
use crate::world::{Event, World};

/// How far off a claimant can be spoken to.
pub const REACH: u32 = 6;
/// What three marks of the sorcerer are worth to the dead: they hear
/// one of their own.
pub const MARKED: i32 = 2;
/// Marks that make the looter one of their own.
pub const MARKS: u8 = 3;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeadText {
    pub title: String,
    pub about: String,
    pub means: String,
    pub give_back: String,
    pub give_back_note: String,
    pub keep_one: String,
    pub keep_one_note: String,
    pub rest: String,
    pub rest_note: String,
    pub leave: String,
    pub marked: String,
    pub gave_back: String,
    pub kept_one: String,
    pub refused: String,
    pub rested: String,
    pub unrested: String,
}

static WORDS: OnceLock<DeadText> = OnceLock::new();

pub fn words() -> &'static DeadText {
    WORDS.get_or_init(|| {
        let name = "data/text/dead.ron";
        let file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../")
            .join(name);
        let source = if cfg!(debug_assertions) && file.exists() {
            std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{name}: {e}"))
        } else {
            include_str!("../../../data/text/dead.ron").to_string()
        };
        ron::from_str(&source)
            .unwrap_or_else(|e| panic!("The game's data does not load. {name}: {e}"))
    })
}

fn named(line: &str, name: &str) -> String {
    line.replace("{name}", name)
}

impl World {
    /// Whether a creature claims goods and can be spoken to about them
    /// from where the looter stands.
    pub fn can_parley_dead(&self, id: ActorId) -> bool {
        let a = self.actor(id);
        let here = self.player().pos;
        a.alive
            && matches!(a.kind, ActorKind::Wight | ActorKind::MaskedDead)
            && !a.masked
            && a.mind.state == State::Hunting
            && a.pos.level == here.level
            && a.pos.distance(here) <= REACH
            && self.is_visible(a.pos)
            && !self.unheeding.contains(&id)
            && !self.claims_carried(id).is_empty()
    }

    /// The goods of a claimant the looter has on them.
    fn claims_carried(&self, owner: ActorId) -> Vec<ItemId> {
        let carried = self.carried_items();
        self.claims
            .iter()
            .filter(|c| c.owner == owner && !c.borne && carried.contains(&c.item))
            .map(|c| c.item)
            .collect()
    }

    /// Opens the talk with a claimant.
    pub(crate) fn hail_dead(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        if !self.can_parley_dead(id) {
            events.push(Event::Message("It is not listening.".into()));
            return cost::FREE;
        }
        self.talking = None;
        self.talking_dead = Some(id);
        events.push(Event::Parley);
        cost::FREE
    }

    /// The claimant being spoken with, for the screen.
    pub(crate) fn dead_view(&self) -> Option<ParleyView> {
        let id = self.talking_dead.filter(|id| self.can_parley_dead(*id))?;
        let t = words();
        let name = self.actor_name(id);
        Some(ParleyView {
            gang: usize::MAX,
            title: named(&t.title, name),
            about: t.about.clone(),
            means: t
                .means
                .replace("{count}", &self.claims_carried(id).len().to_string()),
        })
    }

    /// What can be said to the claimant.
    pub(crate) fn dead_offers(&self) -> Vec<ParleyOffer> {
        if self.dead_view().is_none() {
            return Vec::new();
        }
        let t = words();
        let c = &self.player().character;
        let marked = if self.sorcerer_marks() >= MARKS {
            format!(" +{MARKED}, {}.", t.marked)
        } else {
            String::new()
        };
        let offer = |approach, label: &str, note: String| ParleyOffer {
            approach,
            label: label.to_string(),
            note,
            live: true,
        };
        vec![
            offer(Approach::GiveBack, &t.give_back, t.give_back_note.clone()),
            offer(
                Approach::KeepOne,
                &t.keep_one,
                format!(
                    "{} (Empathy {}){marked}",
                    t.keep_one_note,
                    c.skill(Skill::Empathy)
                ),
            ),
            offer(
                Approach::WordsOfRest,
                &t.rest,
                format!("{} (Lore {}){marked}", t.rest_note, c.skill(Skill::Lore)),
            ),
            offer(Approach::Leave, &t.leave, String::new()),
        ]
    }

    /// One thing said to the claimant. None when no claimant is being
    /// spoken with.
    pub(crate) fn dead_parley(
        &mut self,
        approach: Approach,
        events: &mut Vec<Event>,
    ) -> Option<u32> {
        let id = self.talking_dead?;
        if !self.can_parley_dead(id) {
            self.talking_dead = None;
            return None;
        }
        let t = words();
        let name = self.actor_name(id);
        let say = |events: &mut Vec<Event>, line: &str| {
            events.push(Event::Message(named(line, name)));
        };
        let mut goods = self.claims_carried(id);
        let spent = match approach {
            Approach::GiveBack => {
                say(events, &t.gave_back);
                self.hand_back(id, &goods);
                self.village_hears(crate::jobs::News::Given, events);
                cost::STEP
            }
            Approach::KeepOne => {
                if self.dead_check(Skill::Empathy, events) {
                    // The best piece stays with the looter, and is no
                    // longer its.
                    goods.sort_by_key(|i| std::cmp::Reverse(self.item(*i).value()));
                    let kept = goods.remove(0);
                    self.claims.retain(|c| c.item != kept);
                    say(events, &t.kept_one);
                    self.hand_back(id, &goods);
                } else {
                    say(events, &t.refused);
                    self.unheeding.push(id);
                }
                cost::STEP
            }
            Approach::WordsOfRest => {
                if self.dead_check(Skill::Lore, events) {
                    say(events, &t.rested);
                    // Everything it claimed is let go, wherever it is.
                    self.claims.retain(|c| c.owner != id);
                    let actor = &mut self.actors[id.0 as usize];
                    actor.grabbing = false;
                    actor.mind.state = State::Returning;
                    actor.mind.rest = State::Dormant;
                    actor.mind.last_known = None;
                    events.push(Event::Lost(id));
                    self.rested.push(id);
                } else {
                    say(events, &t.unrested);
                    self.unheeding.push(id);
                    self.add_dread(1, events);
                }
                2 * cost::STEP
            }
            _ => cost::FREE,
        };
        self.talking_dead = None;
        Some(spent)
    }

    /// The claimant takes its goods out of the looter's hands and goes
    /// home with them.
    fn hand_back(&mut self, id: ActorId, goods: &[ItemId]) {
        let masked = self.actor(id).kind == ActorKind::MaskedDead;
        for item in goods {
            self.detach(*item);
            self.items[item.0 as usize].location = ItemLocation::Gone;
            if masked {
                // The mask goes back on its face.
                self.claims.retain(|c| c.item != *item);
                self.actors[id.0 as usize].masked = true;
            } else if let Some(c) = self.claims.iter_mut().find(|c| c.item == *item) {
                c.borne = true;
            }
        }
        let actor = &mut self.actors[id.0 as usize];
        actor.grabbing = false;
        actor.mind.state = State::Returning;
        actor.mind.last_known = None;
        // Paid back, it passes the looter by on its way home.
        self.rested.push(id);
    }

    /// A check for talk with the dead: Hard, kinder to the marked, and
    /// wounds count.
    fn dead_check(&mut self, skill: Skill, events: &mut Vec<Event>) -> bool {
        let character = self.player().character.clone();
        let mut modifiers = Vec::new();
        if self.sorcerer_marks() >= MARKS {
            modifiers.push(Modifier::new(&words().marked, MARKED));
        }
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new("wounds", -hurt));
        }
        let result = check::check(
            &mut self.play_rng,
            &character,
            skill,
            Difficulty::Hard,
            modifiers,
        );
        let ok = result.success;
        events.push(Event::Check(result));
        ok
    }
}

impl World {
    /// For the test scripts: "wight" sets a wight three steps off,
    /// hunting the looter for a chalice put in their pack.
    pub fn qa_dead(&mut self, what: &str) -> Vec<Event> {
        let mut events = Vec::new();
        if what != "wight" {
            return events;
        }
        let here = self.player().pos;
        let Some(at) = (2..6)
            .flat_map(|d| {
                [
                    here.offset(d, 0),
                    here.offset(-d, 0),
                    here.offset(0, d),
                    here.offset(0, -d),
                ]
            })
            .find(|p| self.creature_can_enter(*p))
        else {
            return events;
        };
        let Some(wight) = self.spawn_actor(ActorKind::Wight, at) else {
            return events;
        };
        let Some(cup) = self.hand(
            crate::loot::Find::plain(crate::entity::ItemKind::Chalice),
            &mut events,
        ) else {
            return events;
        };
        self.claims.push(crate::guardian::Claim {
            item: cup,
            owner: wight,
            borne: false,
        });
        self.start_hunting(wight, false, &mut events);
        events
    }

    /// For the test scripts: the nearest wight's state and the talk.
    pub fn dead_line(&self) -> String {
        let here = self.player().pos;
        let wight = self
            .actors()
            .filter(|(_, a)| a.alive && a.kind == ActorKind::Wight && a.pos.level == here.level)
            .min_by_key(|(_, a)| a.pos.distance(here));
        match wight {
            Some((id, a)) => format!(
                "wight {:?} speak {} talking {} carried {}",
                a.mind.state,
                self.can_parley_dead(id),
                self.parley().is_some(),
                self.claims_carried(id).len()
            ),
            None => "wight none".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::entity::ItemKind;
    use crate::world::{Interaction, InteractionTarget};

    /// A practice world with a wight hunting the looter for a chalice
    /// they carry, three steps off.
    fn wight_after_cup(empathy: u8, lore: u8) -> (World, ActorId, ItemId) {
        let mut c = Background::Thief.character();
        while c.skill(Skill::Empathy) < empathy {
            c.raise_skill(Skill::Empathy);
        }
        while c.skill(Skill::Lore) < lore {
            c.raise_skill(Skill::Lore);
        }
        let mut w = World::new_practice(4, "Tester", c, None);
        w.no_wandering = true;
        for actor in w.actors.iter_mut().skip(1) {
            actor.alive = false;
        }
        let here = w.player().pos;
        let at = (2..6)
            .flat_map(|d| {
                [
                    here.offset(d, 0),
                    here.offset(-d, 0),
                    here.offset(0, d),
                    here.offset(0, -d),
                ]
            })
            .find(|p| w.creature_can_enter(*p) && p.distance(here) >= 2)
            .expect("room for a wight");
        let wight = w.spawn_actor(ActorKind::Wight, at).unwrap();
        let mut events = Vec::new();
        let cup = w
            .hand(crate::loot::Find::plain(ItemKind::Chalice), &mut events)
            .expect("a cup in the pack");
        w.claims.push(crate::guardian::Claim {
            item: cup,
            owner: wight,
            borne: false,
        });
        w.start_hunting(wight, false, &mut events);
        w.refresh_sight();
        (w, wight, cup)
    }

    fn talk(w: &mut World, id: ActorId) {
        let events = w.perform(Action::Interact(
            InteractionTarget::Actor(id),
            Interaction::Parley,
        ));
        assert!(events.contains(&Event::Parley), "{events:?}");
        assert!(w.parley().is_some());
    }

    #[test]
    fn a_wight_hunting_its_goods_can_be_spoken_to_and_given_them_back() {
        let (mut w, wight, cup) = wight_after_cup(1, 1);
        assert!(w.can_parley_dead(wight));
        let pos = w.actor(wight).pos;
        assert!(w
            .interactions_at(pos)
            .contains(&(InteractionTarget::Actor(wight), Interaction::Parley)));
        talk(&mut w, wight);
        let offers: Vec<Approach> = w.parley_offers().iter().map(|o| o.approach).collect();
        assert_eq!(
            offers,
            vec![
                Approach::GiveBack,
                Approach::KeepOne,
                Approach::WordsOfRest,
                Approach::Leave
            ]
        );
        w.perform(Action::Parley(Approach::GiveBack));
        // Taken from the looter's hands, and laid down again in its tomb.
        assert!(!w.carried_items().contains(&cup));
        assert_ne!(w.actor(wight).mind.state, State::Hunting);
        assert!(w.parley().is_none());
    }

    #[test]
    fn words_of_rest_let_the_goods_go_or_close_its_ears() {
        let mut rested = 0;
        let mut deaf = 0;
        for seed in 0..40 {
            let (mut w, wight, cup) = wight_after_cup(1, 4);
            w.play_rng = crate::rng::Rng::new(seed);
            talk(&mut w, wight);
            w.perform(Action::Parley(Approach::WordsOfRest));
            if w.claims.iter().all(|c| c.item != cup) {
                rested += 1;
                assert_ne!(w.actor(wight).mind.state, State::Hunting);
                assert!(w.carried_items().contains(&cup));
            } else {
                deaf += 1;
                assert!(!w.can_parley_dead(wight), "it will not hear again");
            }
        }
        assert!(rested > 0 && deaf > 0, "{rested} rested, {deaf} not");
    }

    #[test]
    fn a_bargain_keeps_the_best_piece() {
        for seed in 0..30 {
            let (mut w, wight, cup) = wight_after_cup(6, 1);
            w.play_rng = crate::rng::Rng::new(seed);
            let mut events = Vec::new();
            let ring = w
                .hand(crate::loot::Find::plain(ItemKind::Ring), &mut events)
                .unwrap();
            w.claims.push(crate::guardian::Claim {
                item: ring,
                owner: wight,
                borne: false,
            });
            talk(&mut w, wight);
            w.perform(Action::Parley(Approach::KeepOne));
            let carried = w.carried_items();
            if w.unheeding.contains(&wight) {
                continue;
            }
            let best = if w.item(cup).value() >= w.item(ring).value() {
                cup
            } else {
                ring
            };
            let other = if best == cup { ring } else { cup };
            assert!(carried.contains(&best) && !carried.contains(&other));
            assert!(w.claims.iter().all(|c| c.item != best));
            return;
        }
        panic!("Empathy 6 never kept a piece in thirty tries");
    }
}
