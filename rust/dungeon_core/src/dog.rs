//! The looter's dog. Bryde at the goat hut has one that is no use with goats
//! (`homes.rs`). It walks at heel wherever there is sky, and waits at the
//! mouth of anything that goes down. It smells what cannot be seen: game,
//! which it points at, and danger, which it growls at. It brings small game
//! that has been shot, gets under a beast that comes at the looter, wakes a
//! sleeper before the wolves do, and is warm. It eats once a day, and when
//! it has had nothing for some days it goes home, where it can be fetched.
//!
//! It is not a creature of the field: it takes up no tile, nothing hunts it
//! and it cannot be killed, only lamed for some days. The numbers are in
//! `data/dog.ron`, the words in `data/text/dog.ron`.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::camp::compass;
use crate::check::Modifier;
use crate::entity::ItemKind;
use crate::field::SURFACE;
use crate::geom::GridPos;
use crate::noise::{cue, Sound};
use crate::road::Weather;
use crate::wildlife::Carcass;
use crate::world::{Event, World};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    price: u32,
    heel: usize,
    nose: u32,
    foul: u32,
    again: u64,
    fetch: u32,
    beside: u32,
    harries: i32,
    hurt: u32,
    lame: u64,
    wakes: u32,
    warm: i32,
    leaves: u8,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    pub name: String,
    look: String,
    lame_look: String,
    asleep_look: String,
    offer: String,
    offer_free: String,
    given: String,
    comes: String,
    offer_back: String,
    back: String,
    waits: String,
    waited: String,
    points: [String; 2],
    growls: [String; 2],
    fetched: String,
    harries: String,
    hurt: String,
    sound: String,
    woke: String,
    scratch: String,
    scratched: String,
    scratched_again: String,
    ate: String,
    hungry: String,
    leaves: String,
}

static RULES: LazyLock<Rules> =
    LazyLock::new(|| ron::from_str(include_str!("../../../data/dog.ron")).expect("data/dog.ron"));

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/dog.ron")).expect("data/text/dog.ron")
});

pub fn words() -> &'static Words {
    &WORDS
}

/// What it is given in the morning, the first of these there is.
const FOOD: [ItemKind; 6] = [
    ItemKind::RawMeat,
    ItemKind::RawFish,
    ItemKind::RoastMeat,
    ItemKind::RoastFish,
    ItemKind::SmokedMeat,
    ItemKind::Rations,
];

/// The dog of a looter who has one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dog {
    /// Where it is, on the ground in hand.
    at: Option<GridPos>,
    /// The looter's last steps, the oldest first: it walks in them.
    steps: Vec<GridPos>,
    /// The day it last ate, and how many it has gone without.
    ate: u64,
    without: u8,
    /// The first day it is sound again.
    lame: u64,
    /// The day it was last made a fuss of.
    scratched: u64,
    /// What it has pointed at or growled at lately, and when.
    told: Vec<(ActorId, u64)>,
    /// The turn since which it has been waiting for the looter to come up.
    waiting: Option<u64>,
    /// What it has just brought.
    brought: Option<Carcass>,
}

/// Appended to the world: the dog, and whether there ever was one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kennel {
    pub(crate) dog: Option<Dog>,
    pub(crate) had: bool,
}

/// What the dog is seen doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DogPose {
    Stands,
    /// With its nose to something out of sight.
    Points,
    Sleeps,
}

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

impl World {
    // ---- where it is -------------------------------------------------------

    /// Where the dog is, if the looter has one and it is on this ground.
    pub fn dog_at(&self) -> Option<GridPos> {
        self.kennel.dog.as_ref()?.at
    }

    pub fn has_dog(&self) -> bool {
        self.kennel.dog.is_some()
    }

    pub fn dog_is_lame(&self) -> bool {
        let today = self.today();
        self.kennel.dog.as_ref().is_some_and(|d| d.lame > today)
    }

    pub fn dog_pose(&self) -> DogPose {
        let Some(dog) = &self.kennel.dog else {
            return DogPose::Stands;
        };
        let now = self.turn();
        let scent = dog.told.last().is_some_and(|(id, turn)| {
            now < turn + 12 && self.actors.get(id.0 as usize).is_some_and(|a| a.alive)
        });
        if scent {
            DogPose::Points
        } else if dog.waiting.is_some() || self.resting {
            DogPose::Sleeps
        } else {
            DogPose::Stands
        }
    }

    /// What there is to see of it.
    pub fn dog_look(&self) -> &'static str {
        match self.dog_pose() {
            DogPose::Sleeps => &WORDS.asleep_look,
            _ if self.dog_is_lame() => &WORDS.lame_look,
            _ => &WORDS.look,
        }
    }

    /// Beside the looter, and sound.
    fn dog_beside(&self, reach: u32) -> bool {
        let here = self.player().pos;
        !self.dog_is_lame()
            && self
                .dog_at()
                .is_some_and(|at| at.level == here.level && at.distance(here) <= reach)
    }

    // ---- after every action ------------------------------------------------

    pub(crate) fn dog_settle(&mut self, spent: u32, events: &mut Vec<Event>) {
        let Some(mut dog) = self.kennel.dog.take() else {
            return;
        };
        if spent > 0 && self.over.is_none() {
            self.dog_goes(&mut dog, events);
        }
        self.kennel.dog = Some(dog);
    }

    fn dog_goes(&mut self, dog: &mut Dog, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let now = self.turn();
        if self.country.at.is_some() {
            // On the map of the country it is simply there.
            (dog.at, dog.waiting) = (None, None);
            dog.steps.clear();
            return;
        }
        if !self.is_open_sky(here.level) {
            if dog.waiting.is_none() {
                dog.waiting = Some(now);
                if dog.at.is_some() {
                    say(events, &WORDS.waits);
                }
            }
            return;
        }
        if dog.waiting.take().is_some_and(|since| now > since + 60) {
            say(events, &WORDS.waited);
        }
        if let Some(what) = dog.brought.take() {
            say(events, WORDS.fetched.replace("{beast}", what.name()));
        }
        // It walks in the looter's steps, and so never stands before a wall.
        let last = dog.steps.last().copied();
        if last.is_some_and(|p| p.level != here.level || p.distance(here) > 2) {
            dog.steps.clear();
        }
        if last != Some(here) {
            dog.steps.push(here);
        }
        let behind = dog.steps.len().saturating_sub(RULES.heel + 1);
        dog.steps.drain(..behind);
        let heel = dog.steps[0];
        let lost = |at: GridPos| at.level != here.level || at.distance(here) > 6;
        dog.at = match dog.at.filter(|at| !lost(*at)) {
            Some(at) if at == here || at.distance(here) > RULES.heel as u32 => Some(heel),
            Some(at) => Some(at),
            None => None,
        }
        .filter(|at| *at != here)
        .or_else(|| self.free_near(here, 1));
        self.dog_smells(dog, events);
    }

    /// The nearest thing upwind that the looter has not seen.
    fn dog_smells(&mut self, dog: &mut Dog, events: &mut Vec<Event>) {
        let Some(at) = dog.at else {
            return;
        };
        if at.level != SURFACE || self.at_camp() || self.in_village() {
            return;
        }
        let now = self.turn();
        dog.told.retain(|(_, turn)| now < turn + RULES.again);
        let foul = matches!(self.weather(), Weather::Rain | Weather::Wind);
        let reach = if foul { RULES.foul } else { RULES.nose };
        let found = self
            .actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.pos.level == at.level
                    && a.pos.distance(at) <= reach
                    && !dog.told.iter().any(|(told, _)| told == id)
                    && a.kind != ActorKind::Sheep
                    && (a.kind.way().is_some()
                        || matches!(a.mind.state, State::Hunting | State::Investigating)
                            && a.kind.stats().is_some())
                    && self.hand_of(*id).is_none()
                    && !self.necro_servant(*id)
            })
            .min_by_key(|(id, a)| (a.pos.distance(at), id.0))
            .map(|(id, a)| (id, a.kind, a.pos));
        let Some((id, kind, pos)) = found else {
            return;
        };
        dog.told.push((id, now));
        // What the looter sees as well is nothing to say anything about.
        if self.is_visible(pos) {
            return;
        }
        // A herd is one smell.
        let herd: Vec<ActorId> = self
            .actors()
            .filter(|(_, a)| a.alive && a.kind == kind && a.pos.distance(pos) <= 12)
            .map(|(id, _)| id)
            .collect();
        dog.told.extend(
            herd.into_iter()
                .filter(|other| *other != id)
                .map(|other| (other, now)),
        );
        let lines = if kind.is_shy() {
            &WORDS.points
        } else {
            &WORDS.growls
        };
        let sound = if kind.is_shy() {
            Sound::DogWhine
        } else {
            Sound::DogGrowl
        };
        cue(events, sound, at);
        let line = &lines[(now / 7 % 2) as usize];
        let dir = compass(pos.x - at.x, pos.y - at.y);
        say(events, line.replace("{dir}", dir));
    }

    // ---- what it does ------------------------------------------------------

    /// Small game that falls near enough is brought to the looter's feet:
    /// where it then lies.
    pub(crate) fn dog_fetches(&mut self, what: Carcass, at: GridPos) -> GridPos {
        let here = self.player().pos;
        let small = matches!(what, Carcass::Rabbit | Carcass::Grouse | Carcass::Duck);
        let far = at.distance(here);
        if !small
            || !(2..=RULES.fetch).contains(&far)
            || at.level != here.level
            || !self.dog_beside(4)
        {
            return at;
        }
        let Some(to) = self.free_near(here, 1) else {
            return at;
        };
        if let Some(dog) = &mut self.kennel.dog {
            dog.brought = Some(what);
        }
        to
    }

    /// What the dog takes off the blow of a beast.
    pub(crate) fn dog_harries(&self, kind: ActorKind) -> Option<Modifier> {
        (kind.way().is_some() && self.dog_beside(RULES.beside))
            .then(|| Modifier::new(WORDS.harries.as_str(), RULES.harries))
    }

    /// A beast has struck and missed, with the dog about its legs.
    pub(crate) fn dog_risks(&mut self, kind: ActorKind, events: &mut Vec<Event>) {
        if self.dog_harries(kind).is_none() || !self.play_rng.percent(RULES.hurt) {
            return;
        }
        let until = self.today() + RULES.lame;
        if let Some(dog) = &mut self.kennel.dog {
            dog.lame = until;
        }
        cue(events, Sound::DogWhine, self.player().pos);
        say(events, WORDS.hurt.replace("{beast}", kind.name()));
    }

    /// Whether it wakes a sleeper before the wolves are there.
    pub(crate) fn dog_wakes(&mut self, events: &mut Vec<Event>) -> bool {
        if !self.dog_beside(6) || !self.play_rng.percent(RULES.wakes) {
            return false;
        }
        cue(events, Sound::DogBark, self.player().pos);
        say(events, &WORDS.woke);
        true
    }

    /// What it takes off the cold of a night.
    pub(crate) fn dog_warms(&self) -> i32 {
        let here = self.player().pos;
        let close = self
            .dog_at()
            .is_some_and(|at| at.level == here.level && at.distance(here) <= 4);
        if close {
            RULES.warm
        } else {
            0
        }
    }

    // ---- food and fuss -----------------------------------------------------

    /// Every dawn. Where people eat there is always something under the
    /// table.
    pub(crate) fn dog_at_dawn(&mut self, at_table: bool, events: &mut Vec<Event>) {
        let today = self.today();
        let Some(dog) = &self.kennel.dog else {
            return;
        };
        let (days, was_lame) = (today.saturating_sub(dog.ate), dog.lame == today);
        if days == 0 {
            return;
        }
        if was_lame {
            say(events, &WORDS.sound);
        }
        let food = FOOD
            .into_iter()
            .find(|kind| self.carried_count(*kind) > 0)
            .filter(|_| !at_table);
        if let Some(kind) = food {
            self.spend(kind, 1);
            say(events, WORDS.ate.replace("{food}", &kind.counted(1)));
        }
        let Some(dog) = &mut self.kennel.dog else {
            return;
        };
        dog.ate = today;
        if food.is_some() || at_table {
            dog.without = 0;
            return;
        }
        dog.without = dog.without.saturating_add(days.min(9) as u8);
        if dog.without >= RULES.leaves {
            self.kennel.dog = None;
            say(events, &WORDS.leaves);
        } else {
            say(events, &WORDS.hungry);
        }
    }

    /// The line over the tile it is on.
    pub(crate) fn dog_line(&self, at: GridPos) -> Option<String> {
        (self.dog_at() == Some(at)).then(|| WORDS.scratch.replace("{name}", &WORDS.name))
    }

    pub(crate) fn scratch_dog(&mut self, events: &mut Vec<Event>) -> u32 {
        let (here, today) = (self.player().pos, self.today());
        let near = self
            .dog_at()
            .is_some_and(|at| at.level == here.level && at.distance(here) <= 1);
        let Some(dog) = self.kennel.dog.as_mut().filter(|_| near) else {
            events.push(Event::Blocked);
            return cost::FREE;
        };
        if dog.scratched == today {
            say(events, &WORDS.scratched_again);
        } else {
            dog.scratched = today;
            self.change_mood(1);
            say(events, &WORDS.scratched);
        }
        cost::STEP
    }

    // ---- where it comes from -----------------------------------------------

    /// What to ask Bryde about the dog, and what it costs: nothing for a
    /// friend, and nothing when it has run home.
    pub(crate) fn dog_offer(&self, friend: bool) -> Option<(String, u32)> {
        if self.has_dog() {
            return None;
        }
        Some(if self.kennel.had {
            (WORDS.offer_back.clone(), 0)
        } else if friend {
            (WORDS.offer_free.clone(), 0)
        } else {
            let price = crate::camp::silver(RULES.price);
            let line = WORDS.offer.replace("{silver}", &format!("{price} silver"));
            (line, RULES.price)
        })
    }

    /// Hands it over, and gives what is said.
    pub(crate) fn take_dog(&mut self, events: &mut Vec<Event>) -> &'static str {
        let line = if self.kennel.had {
            &WORDS.back
        } else {
            &WORDS.given
        };
        let at = self.free_near(self.player().pos, 1);
        self.kennel = Kennel {
            dog: Some(Dog {
                at,
                ate: self.today(),
                scratched: u64::MAX,
                ..Dog::default()
            }),
            had: true,
        };
        say(events, &WORDS.comes);
        line
    }

    // ---- for the test scripts ----------------------------------------------

    /// "take" gives the looter the dog, "lame" lames it, "hungry" leaves it
    /// a day from going home, "game" and "danger" set something down out of
    /// sight for it to smell.
    #[doc(hidden)]
    pub fn qa_dog(&mut self, what: &str) {
        match what {
            "take" => {
                self.take_dog(&mut Vec::new());
            }
            "game" | "danger" => {
                let here = self.player().pos;
                let kinds: &[ActorKind] = if what == "game" {
                    &[ActorKind::Rabbit, ActorKind::Grouse, ActorKind::Deer]
                } else {
                    &[ActorKind::Boar, ActorKind::Wolf, ActorKind::Bear]
                };
                let at = (10..18)
                    .flat_map(|d| [(d, 0), (0, d), (-d, 0), (0, -d), (d, d), (-d, -d)])
                    .map(|(dx, dy)| here.offset(dx, dy))
                    .find(|p| self.creature_can_enter(*p) && !self.is_visible(*p));
                if let Some(at) = at {
                    let one = self
                        .actors()
                        .find(|(_, a)| a.alive && kinds.contains(&a.kind))
                        .map(|(id, _)| id);
                    // Some ground has none of them.
                    let Some(id) = one.or_else(|| self.spawn_actor(kinds[0], at)) else {
                        return;
                    };
                    self.actors[id.0 as usize].pos = at;
                    if let Some(dog) = &mut self.kennel.dog {
                        dog.told.clear();
                    }
                }
            }
            _ => {
                let today = self.today();
                if let Some(dog) = &mut self.kennel.dog {
                    match what {
                        "lame" => dog.lame = today + RULES.lame,
                        "hungry" => dog.without = RULES.leaves - 1,
                        _ => {}
                    }
                }
            }
        }
    }

    /// How the dog is, for the test scripts.
    pub fn dog_state(&self) -> String {
        match &self.kennel.dog {
            None => format!("no dog, had {}", self.kennel.had),
            Some(d) => format!(
                "dog at {:?} pose {:?} lame {} without {} told {}",
                d.at.map(|p| (p.level, p.x, p.y)),
                self.dog_pose(),
                self.dog_is_lame(),
                d.without,
                d.told.len()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::bushcraft::tests::later;
    use crate::country::map;
    use crate::geom::Dir8;
    use crate::region::MemoryShelf;
    use crate::wild::{self, tests::abroad};

    /// A looter with the dog on a hexagon of pinewood, with nothing about.
    fn out() -> World {
        let m = map();
        let h = m
            .hexes()
            .find(|h| m.ground(*h).key == "pines" && !m.is_place(*h) && !m.on_road(*h))
            .unwrap();
        let mut w = abroad(7, h);
        w.no_wandering = true;
        wild::enter(&mut w, &mut MemoryShelf::default(), &mut |_| {}).unwrap();
        for a in w.actors.iter_mut().skip(1) {
            a.alive = false;
        }
        w.take_dog(&mut Vec::new());
        w
    }

    fn told(events: &[Event], line: &str) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(line)))
    }

    fn walk(w: &mut World, steps: usize) {
        for n in 0..steps * 3 {
            if n >= steps {
                break;
            }
            let dir = Dir8::ALL.into_iter().find(|d| {
                let p = w.player().pos.offset(d.delta().0, d.delta().1);
                w.creature_can_enter(p) && Some(p) != w.dog_at()
            });
            w.perform(Action::Move(dir.unwrap()));
        }
    }

    #[test]
    fn it_walks_at_heel_and_in_nobodys_way() {
        let mut w = out();
        for _ in 0..12 {
            walk(&mut w, 1);
            let (at, here) = (w.dog_at().unwrap(), w.player().pos);
            assert_ne!(at, here);
            assert!(at.distance(here) <= 3, "{at:?} {here:?}");
            assert!(w.is_passable(at));
        }
        // Onto its tile: it steps aside.
        let at = w.dog_at().unwrap();
        w.player_mut().pos = at;
        w.perform(Action::Wait);
        assert_ne!(w.dog_at(), Some(at));
        // Somewhere else altogether: it is there as well.
        let far = w.free_near(at.offset(40, 0), 20).unwrap();
        w.player_mut().pos = far;
        w.perform(Action::Wait);
        assert!(w.dog_at().unwrap().distance(far) <= 1);
    }

    #[test]
    fn it_waits_where_something_goes_down() {
        let mut w = out();
        let up = w.player().pos;
        let mut dog = w.kennel.dog.clone().unwrap();
        w.player_mut().pos.level = 1;
        let mut events = Vec::new();
        w.dog_goes(&mut dog, &mut events);
        assert!(told(&events, &WORDS.waits));
        assert_eq!(dog.at.unwrap().level, SURFACE);
        later(&mut w, 500);
        w.player_mut().pos = up;
        events.clear();
        w.dog_goes(&mut dog, &mut events);
        assert!(told(&events, &WORDS.waited));
        assert!(dog.waiting.is_none());
    }

    #[test]
    fn it_points_at_game_once_and_growls_at_wolves() {
        for (kind, says) in [(ActorKind::Deer, "Burr"), (ActorKind::Wolf, "growls")] {
            let mut w = out();
            let here = w.player().pos;
            let at = (8..18)
                .flat_map(|d| [(d, 0), (0, d), (-d, 0), (0, -d), (d, d), (-d, -d)])
                .map(|(dx, dy)| here.offset(dx, dy))
                .find(|p| w.creature_can_enter(*p) && !w.is_visible(*p))
                .unwrap();
            w.spawn_actor(kind, at);
            let mut dog = w.kennel.dog.clone().unwrap();
            let mut events = Vec::new();
            w.dog_smells(&mut dog, &mut events);
            assert_eq!(events.len(), 2, "{kind:?}");
            assert!(told(&events, says), "{events:?}");
            assert!(!told(&events, "{"));
            w.dog_smells(&mut dog, &mut events);
            assert_eq!(events.len(), 2, "it has said so");
            w.kennel.dog = Some(dog);
            assert_eq!(w.dog_pose(), DogPose::Points);
        }
    }

    #[test]
    fn it_brings_small_game_and_leaves_a_deer_where_it_is() {
        let mut w = out();
        let here = w.player().pos;
        let far = w.free_near(here.offset(9, 0), 5).unwrap();
        assert_eq!(w.dog_fetches(Carcass::Stag, far), far);
        let to = w.dog_fetches(Carcass::Grouse, far);
        assert!(to.distance(here) <= 1);
        let events = w.perform(Action::Wait);
        assert!(told(&events, "on your foot"));
        w.qa_dog("lame");
        assert_eq!(w.dog_fetches(Carcass::Grouse, far), far);
    }

    #[test]
    fn a_beast_strikes_worse_with_it_about_and_may_lame_it() {
        let mut w = out();
        assert!(w.dog_harries(ActorKind::Wolf).is_some());
        assert!(
            w.dog_harries(ActorKind::Shambler).is_none(),
            "it knows better"
        );
        let mut events = Vec::new();
        for _ in 0..200 {
            w.dog_risks(ActorKind::Wolf, &mut events);
        }
        assert_eq!(events.len(), 2, "a lame dog keeps out of it");
        assert!(w.dog_is_lame() && w.dog_harries(ActorKind::Wolf).is_none());
        later(&mut w, 8640 * RULES.lame);
        assert!(!w.dog_is_lame());
    }

    #[test]
    fn it_eats_what_there_is_and_goes_home_when_there_is_nothing() {
        let mut w = out();
        for kind in FOOD {
            let n = w.carried_count(kind);
            w.spend(kind, n);
        }
        w.hand_some(ItemKind::RawFish, 1, &mut Vec::new());
        w.hand_some(ItemKind::SmokedMeat, 1, &mut Vec::new());
        let dawn = |w: &mut World| {
            later(w, 8640);
            let mut events = Vec::new();
            w.dog_at_dawn(false, &mut events);
            events
        };
        assert!(told(&dawn(&mut w), "fish"), "what will not keep goes first");
        assert!(told(&dawn(&mut w), "smoked"));
        for _ in 1..RULES.leaves {
            assert!(told(&dawn(&mut w), &WORDS.hungry));
        }
        assert!(told(&dawn(&mut w), &WORDS.leaves));
        assert!(!w.has_dog());
        assert_eq!(w.dog_offer(false).unwrap().1, 0, "it can be fetched");
        assert_eq!(w.take_dog(&mut Vec::new()), WORDS.back);
        later(&mut w, 8640);
        w.dog_at_dawn(true, &mut Vec::new());
        assert_eq!(w.kennel.dog.as_ref().unwrap().without, 0, "under the table");
    }

    #[test]
    fn a_fuss_is_made_of_it_once_a_day() {
        let mut w = out();
        let at = w.dog_at().unwrap();
        let line = w.uses_at(at).into_iter().find(|l| l.act == Action::Scratch);
        assert!(line.unwrap().label.contains(&WORDS.name));
        assert!(told(&w.perform(Action::Scratch), &WORDS.scratched));
        assert!(told(&w.perform(Action::Scratch), &WORDS.scratched_again));
        assert!(w.dog_warms() > 0);
    }

    #[test]
    fn bryde_sells_it_and_gives_it_to_a_friend() {
        let mut w = out();
        w.kennel = Kennel::default();
        let (line, price) = w.dog_offer(false).unwrap();
        assert!(line.contains("8 silver") && price == RULES.price);
        assert_eq!(w.dog_offer(true).unwrap().1, 0);
        w.take_dog(&mut Vec::new());
        assert!(w.dog_offer(true).is_none(), "she has the one");
    }
}
