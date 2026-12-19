//! Dread and Nerve: the one meter that armour and steel do nothing for.
//!
//! Dread rises underground: at the first sight of each group of the
//! dead, in the dark, from signs, traps and what spirits do. It falls
//! in daylight and at camp. Nerve is how much of it a looter can hold.
//! At half of Nerve the looter is shaken, at three quarters haunted, and
//! at all of it they drop what they hold and run.

use crate::action::ItemDest;
use crate::actor::ActorId;
use crate::check::{self, Difficulty};
use crate::combat::Family;
use crate::entity::EquipSlot;
use crate::geom::{Dir8, GridPos};
use crate::noise::Sound;
use crate::rules::Skill;
use crate::world::{Event, World};

/// Turns in the dark for a point of dread.
pub const DARK_EVERY: u32 = 30;
/// Turns of daylight on the surface that take a point off.
pub const DAY_EVERY: u32 = 200;
/// How loud a scream is.
pub const SCREAM: i32 = 7;
/// Dread for opening a restless tomb.
pub const RESTLESS_TOMB: i32 = 1;
/// Dread for living through a mortal wound.
pub const MORTAL_WOUND: i32 = 3;
/// How far apart creatures of one kind count as one group.
pub const GROUP_RADIUS: u32 = 8;
/// Guts at which the sight of the lesser dead is nothing.
pub const STEADY_GUTS: u8 = 4;
/// Guts at which panic is one frozen turn.
pub const UNBROKEN_GUTS: u8 = 6;
/// Turns between faint whispers when shaken, about.
pub const WHISPER_EVERY: u32 = 40;

/// What dread has done to the looter so far.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Default,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum Fear {
    #[default]
    Steady,
    /// Half of Nerve: -1 to Willpower checks, and faint whispers.
    Shaken,
    /// Three quarters: -1 to all checks, and the log starts to lie.
    Haunted,
}

impl Fear {
    pub fn name(self) -> &'static str {
        match self {
            Self::Steady => "steady",
            Self::Shaken => "shaken",
            Self::Haunted => "haunted",
        }
    }

    pub fn of(dread: i32, nerve: i32) -> Fear {
        if dread * 4 >= nerve * 3 {
            Fear::Haunted
        } else if dread * 2 >= nerve {
            Fear::Shaken
        } else {
            Fear::Steady
        }
    }
}

/// What the dark says to the shaken.
const WHISPERS: [&str; 6] = [
    "Someone says your name, quite close, and there is no one.",
    "A whisper runs along the wall beside you and is gone.",
    "You hear breathing that keeps time with your own, a little late.",
    "Something behind you says a word in a voice you almost know.",
    "A murmur, as of many people praying in another room. It stops when you stop.",
    "You are sure, for a moment, that something laughed.",
];

/// Sounds that are not there, for the haunted.
const FALSE_SOUNDS: [&str; 5] = [
    "You hear bone scrape on stone {dir}.",
    "Slow steps {dir}, coming this way.",
    "A door grates open {dir}.",
    "Something heavy is dragged over stone {dir}.",
    "A shape stands at the edge of your light {dir}. When you look, it is a shadow.",
];

/// The difficulty of holding one's nerve at the sight of a creature.
pub fn sight_difficulty(tier: u32) -> Difficulty {
    match tier {
        0 | 1 => Difficulty::Easy,
        2 => Difficulty::Standard,
        3 => Difficulty::Hard,
        4 => Difficulty::Severe,
        _ => Difficulty::Heroic,
    }
}

impl World {
    /// How much dread the looter can hold: the character's Nerve, less
    /// what panic has scarred off it.
    pub fn nerve(&self) -> i32 {
        (self.player().character.nerve() - self.nerve_lost as i32).max(1)
    }

    pub fn fear(&self) -> Fear {
        Fear::of(self.player().dread, self.nerve())
    }

    /// Turns of running still to come.
    pub fn panicking(&self) -> u32 {
        self.panic_left
    }

    /// Adds dread from one source, by the rules of the place, and says so.
    pub(crate) fn add_dread(&mut self, base: i32, events: &mut Vec<Event>) {
        let rise = self.dread_rise(base);
        if rise <= 0 {
            return;
        }
        let nerve = self.nerve();
        let player = self.player_mut();
        player.dread += rise;
        events.push(Event::Message(format!(
            "Dread {} of {nerve}.",
            player.dread.min(nerve)
        )));
    }

    /// One turn of what the dark and the daylight do, and of what dread
    /// does to the log.
    pub(crate) fn dread_turn(&mut self, events: &mut Vec<Event>) {
        if self.at_camp() || self.player().health.is_down() {
            return;
        }
        let here = self.player().pos;
        if self.is_open_sky(here.level) {
            self.dark_turns = 0;
            if crate::light::daylight(self.turn()) > 0 && self.player().dread > 0 {
                self.day_turns += 1;
                if self.day_turns >= DAY_EVERY {
                    self.day_turns = 0;
                    self.player_mut().dread -= 1;
                    events.push(Event::Message(
                        "Daylight and open sky. A little of the dread goes out of you.".into(),
                    ));
                }
            }
            return;
        }
        self.day_turns = 0;
        // No light at all: not in the hand, not on the stone around.
        let lit = self.carried_light().is_some() || self.sight().brightness(here) > 0;
        if lit {
            self.dark_turns = 0;
        } else {
            self.dark_turns += 1;
            if self.dark_turns >= DARK_EVERY {
                self.dark_turns = 0;
                events.push(Event::Message(
                    "The dark presses on you. It has been dark for too long.".into(),
                ));
                self.add_dread(1, events);
            }
        }
        match self.fear() {
            Fear::Steady => {}
            Fear::Shaken => {
                if self.play_rng.below_incl(WHISPER_EVERY - 1) == 0 {
                    let line = self.play_rng.choose(&WHISPERS);
                    events.push(Event::Message(line.into()));
                }
            }
            Fear::Haunted => {
                if self.play_rng.below_incl(WHISPER_EVERY - 1) == 0 {
                    let dir = Dir8::ALL[self.play_rng.below_incl(7) as usize];
                    let line = self.play_rng.choose(&FALSE_SOUNDS);
                    events.push(Event::Message(
                        line.replace("{dir}", &format!("to the {}", dir.name())),
                    ));
                }
            }
        }
    }

    /// The first sight of each group of the dead or of spirits: Guts
    /// against the creature's tier, or its dread.
    pub(crate) fn first_sights(&mut self, events: &mut Vec<Event>) {
        if self.over.is_some() {
            return;
        }
        let level = self.player().pos.level;
        let new: Vec<ActorId> = self
            .actors()
            .filter(|(_, a)| a.alive && a.revealed && !a.met && a.pos.level == level)
            .filter(|(_, a)| {
                a.kind
                    .stats()
                    .is_some_and(|s| matches!(s.family, Family::Risen | Family::Spirit))
            })
            .filter(|(_, a)| self.is_visible(a.pos))
            .map(|(id, _)| id)
            .collect();
        for id in new {
            if self.actor(id).met {
                continue;
            }
            let (kind, at) = (self.actor(id).kind, self.actor(id).pos);
            // The whole group is met at once.
            for other in &mut self.actors {
                if other.kind == kind && other.pos.level == at.level {
                    let near = other.pos.distance(at) <= GROUP_RADIUS;
                    other.met |= near;
                }
            }
            let Some(stats) = kind.stats() else { continue };
            let guts = self.player().character.skill(Skill::Guts);
            if stats.tier <= 2 && guts >= STEADY_GUTS {
                continue;
            }
            let dread = stats.dread.unwrap_or(stats.tier) as i32;
            let character = self.player().character.clone();
            let result = check::check(
                &mut self.play_rng,
                &character,
                Skill::Guts,
                sight_difficulty(stats.tier),
                Vec::new(),
            );
            let (success, fumble) = (result.success, result.fumble);
            events.push(Event::Check(result));
            if success {
                events.push(Event::Message(format!(
                    "You look at the {} and hold your nerve.",
                    kind.name()
                )));
            } else {
                events.push(Event::Message(format!(
                    "The sight of the {} goes through you like cold water.",
                    kind.name()
                )));
                self.add_dread(if fumble { dread * 2 } else { dread }, events);
            }
        }
    }

    /// After every action: remembers the way in, tells the looter when
    /// their state changes, and breaks them when dread reaches Nerve.
    pub(crate) fn settle_dread(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        if here.level != self.was_level {
            self.was_level = here.level;
            self.last_entrance = Some(here);
        }
        if self.at_camp() {
            self.panics = 0;
            self.panic_left = 0;
        }
        self.first_sights(events);
        let fear = self.fear();
        if fear != self.fear_was {
            let line = match (self.fear_was < fear, fear) {
                (true, Fear::Shaken) => {
                    "Your hands are not quite steady. You are shaken: -1 to checks of Willpower."
                }
                (true, _) => {
                    "The dark is full of things that are not there. You are haunted: -1 to every check."
                }
                (false, Fear::Steady) => "Your hands are steady again.",
                (false, _) => "The worst of it lifts. You are only shaken now.",
            };
            events.push(Event::Message(line.into()));
            self.fear_was = fear;
        }
        self.player_mut().character.set_fear(fear as u8);
        if self.player().dread >= self.nerve()
            && self.panic_left == 0
            && self.over.is_none()
            && !self.player().health.is_down()
        {
            self.break_and_run(events);
        }
    }

    /// Panic: what is in the hands falls, the looter screams and runs.
    fn break_and_run(&mut self, events: &mut Vec<Event>) {
        let nerve = self.nerve();
        let at = self.player().pos;
        self.panics += 1;
        let unbroken = self.player().character.skill(Skill::Guts) >= UNBROKEN_GUTS;
        if unbroken {
            events.push(Event::Message(
                "Your nerve goes, and for one long breath you cannot move. Then you have it back."
                    .into(),
            ));
            self.panic_left = 1;
            self.frozen = true;
        } else {
            events.push(Event::Message(
                "Your nerve breaks. You hear yourself scream, and you run.".into(),
            ));
            for slot in [EquipSlot::MainHand, EquipSlot::OffHand] {
                if let Some(item) = self.player().equipment[slot.index()] {
                    self.drop_in_fright(item, events);
                }
            }
            self.make_noise(at, SCREAM, Sound::Hurt, ActorId::PLAYER, true, events);
            self.panic_left = self.play_rng.range(3, 8) as u32;
            self.frozen = false;
        }
        self.player_mut().dread = nerve * 3 / 4;
        if self.panics == 2 {
            self.nerve_lost += 1;
            events.push(Event::Message(
                "Twice in one venture. Something in you will not mend: your Nerve is 1 lower for good."
                    .into(),
            ));
        }
        self.task = None;
        self.travel = None;
    }

    fn drop_in_fright(&mut self, item: crate::entity::ItemId, events: &mut Vec<Event>) {
        let name = self.item(item).display_name();
        let mut quiet = Vec::new();
        self.player_move_item(item, ItemDest::Ground, &mut quiet);
        // What the drop did, without what it would have said.
        events.extend(
            quiet
                .into_iter()
                .filter(|e| !matches!(e, Event::Message(_))),
        );
        if self.item(item).location == crate::entity::ItemLocation::Ground(self.player().pos) {
            events.push(Event::Message(format!("You drop the {name}.")));
        }
    }

    /// One turn of running, toward the way in if the looter knows it and
    /// otherwise away from whatever is nearest.
    pub(crate) fn panic_step(&mut self, events: &mut Vec<Event>) -> u32 {
        self.panic_left = self.panic_left.saturating_sub(1);
        if self.frozen {
            self.frozen = false;
            return crate::action::cost::WAIT;
        }
        let here = self.player().pos;
        let toward = self
            .last_entrance
            .filter(|e| e.level == here.level && *e != here)
            .and_then(|e| self.route_to(e.x, e.y))
            .and_then(|route| route.last().copied())
            .and_then(|(x, y)| Dir8::toward(here, GridPos::new(here.level, x, y)));
        let threat = self
            .actors()
            .filter(|(id, a)| *id != ActorId::PLAYER && a.alive && a.pos.level == here.level)
            .filter(|(_, a)| self.is_visible(a.pos))
            .map(|(_, a)| a.pos)
            .min_by_key(|p| p.distance(here));
        let free = |w: &World, d: Dir8| {
            let to = here.offset(d.delta().0, d.delta().1);
            w.is_passable(to) && w.actor_at(to).is_none()
        };
        let dir = toward.filter(|d| free(self, *d)).or_else(|| {
            let mut ways: Vec<Dir8> = Dir8::ALL.into_iter().filter(|d| free(self, *d)).collect();
            match threat {
                Some(from) => {
                    ways.sort_by_key(|d| {
                        std::cmp::Reverse(here.offset(d.delta().0, d.delta().1).distance(from))
                    });
                    ways.first().copied()
                }
                None if ways.is_empty() => None,
                None => Some(ways[self.play_rng.below_incl(ways.len() as u32 - 1) as usize]),
            }
        });
        let spent = match dir {
            Some(dir) if self.held_by().is_none() && !self.in_pit() => {
                self.player_step_walking(dir, events)
            }
            _ => crate::action::cost::WAIT,
        };
        if self.panic_left == 0 {
            events.push(Event::Message(
                "You stop, shaking, with your back to a wall. You are yourself again.".into(),
            ));
        }
        spent.max(crate::action::cost::WAIT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::actor::ActorKind;
    use crate::background::Background;
    use crate::entity::ItemKind;

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn hall() -> World {
        let rows: &[&str] = &[
            "#############",
            "#...........#",
            "#@..........#",
            "#...........#",
            "#############",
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

    fn light_up(w: &mut World) {
        let torch = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Torch)
            .expect("a thief carries a torch");
        w.perform(Action::Interact(
            crate::world::InteractionTarget::Item(torch),
            crate::world::Interaction::Light,
        ));
    }

    #[test]
    fn fear_goes_by_halves_and_three_quarters_of_nerve() {
        assert_eq!(Fear::of(5, 12), Fear::Steady);
        assert_eq!(Fear::of(6, 12), Fear::Shaken);
        assert_eq!(Fear::of(8, 12), Fear::Shaken);
        assert_eq!(Fear::of(9, 12), Fear::Haunted);
        assert_eq!(sight_difficulty(1), Difficulty::Easy);
        assert_eq!(sight_difficulty(3), Difficulty::Hard);
        assert_eq!(sight_difficulty(5), Difficulty::Heroic);
    }

    #[test]
    fn the_dark_adds_a_point_every_thirty_turns_and_a_light_stops_it() {
        let mut w = hall();
        for _ in 0..DARK_EVERY {
            w.perform(Action::Wait);
        }
        assert_eq!(w.player().dread, 1);
        light_up(&mut w);
        for _ in 0..DARK_EVERY * 2 {
            w.perform(Action::Wait);
        }
        assert_eq!(w.player().dread, 1);
    }

    #[test]
    fn the_first_sight_of_a_group_is_one_check_against_its_tier() {
        let mut failed = 0;
        for seed in 0..40 {
            let mut w = hall();
            w.play_rng = crate::rng::Rng::new(seed);
            light_up(&mut w);
            let a = w.spawn_actor(ActorKind::Ghoul, at(4, 2)).unwrap();
            let b = w.spawn_actor(ActorKind::Ghoul, at(5, 2)).unwrap();
            w.refresh_sight();
            let mut events = Vec::new();
            w.first_sights(&mut events);
            let checks = events
                .iter()
                .filter(|e| matches!(e, Event::Check(c) if c.skill == Skill::Guts))
                .count();
            assert_eq!(checks, 1, "one check for the pair");
            assert!(w.actor(a).met && w.actor(b).met);
            if w.player().dread > 0 {
                failed += 1;
                assert!(w.player().dread >= 2, "a ghoul is of the second tier");
            }
            // Seen once, they are not checked again.
            let mut events = Vec::new();
            w.first_sights(&mut events);
            assert!(events.is_empty());
        }
        assert!(failed > 5 && failed < 35, "{failed} of 40 lost their nerve");
    }

    #[test]
    fn the_steady_do_not_mind_the_lesser_dead_and_the_living_frighten_no_one() {
        let mut w = hall();
        light_up(&mut w);
        w.player_mut()
            .character
            .set_skill(Skill::Guts, STEADY_GUTS, 1000);
        w.spawn_actor(ActorKind::Ghoul, at(4, 2)).unwrap();
        w.spawn_actor(ActorKind::GraveBeetle, at(4, 3)).unwrap();
        w.refresh_sight();
        let mut events = Vec::new();
        w.first_sights(&mut events);
        assert!(events.is_empty());
    }

    #[test]
    fn shaken_and_haunted_weigh_on_checks() {
        let mut w = hall();
        let nerve = w.nerve();
        w.player_mut().dread = (nerve + 1) / 2;
        let events = w.perform(Action::Wait);
        assert!(said(&events, "shaken"));
        let ch = w.player().character.clone();
        let on = |skill| {
            check::standing_modifiers(&ch, skill)
                .iter()
                .map(|m| m.value)
                .sum::<i32>()
        };
        assert_eq!(on(Skill::Guts), -1);
        assert_eq!(on(Skill::Stealth), 0);
        w.player_mut().dread = (nerve * 3 + 3) / 4;
        let events = w.perform(Action::Wait);
        assert!(said(&events, "haunted"));
        let ch = w.player().character.clone();
        let all = check::standing_modifiers(&ch, Skill::Stealth);
        assert_eq!(all.iter().map(|m| m.value).sum::<i32>(), -1);
        // And it lifts.
        w.player_mut().dread = 0;
        let events = w.perform(Action::Wait);
        assert!(said(&events, "steady again"));
    }

    #[test]
    fn at_nerve_the_looter_drops_what_they_hold_and_runs_for_the_way_in() {
        let mut w = hall();
        light_up(&mut w);
        // Walk in from the west, so the way in is known.
        w.last_entrance = Some(at(1, 2));
        for _ in 0..6 {
            w.perform(Action::Move(Dir8::E));
        }
        let held: Vec<_> = [EquipSlot::MainHand, EquipSlot::OffHand]
            .into_iter()
            .filter_map(|s| w.player().equipment[s.index()])
            .collect();
        assert!(!held.is_empty());
        let nerve = w.nerve();
        w.player_mut().dread = nerve;
        let events = w.perform(Action::Wait);
        assert!(said(&events, "Your nerve breaks"));
        assert!(w.panicking() >= 3 && w.panicking() <= 8);
        assert_eq!(w.player().dread, nerve * 3 / 4);
        for item in &held {
            assert_eq!(
                w.item(*item).location,
                crate::entity::ItemLocation::Ground(at(7, 2))
            );
        }
        // Whatever is asked of them, they run west.
        let x = w.player().pos.x;
        w.perform(Action::Move(Dir8::E));
        assert_eq!(w.player().pos.x, x - 1);
        while w.panicking() > 0 {
            w.perform(Action::Wait);
        }
        assert!(w.player().pos.x < x - 1);
        // A second panic the same venture scars.
        w.player_mut().dread = nerve;
        w.perform(Action::Wait);
        assert_eq!(w.nerve(), nerve - 1);
    }

    #[test]
    fn the_unbroken_only_freeze_for_a_turn() {
        let mut w = hall();
        light_up(&mut w);
        w.player_mut()
            .character
            .set_skill(Skill::Guts, UNBROKEN_GUTS, 1000);
        let nerve = w.nerve();
        w.player_mut().dread = nerve;
        let held = w.player().equipment;
        w.perform(Action::Wait);
        assert_eq!(w.panicking(), 1);
        assert_eq!(w.player().equipment, held);
        let here = w.player().pos;
        w.perform(Action::Move(Dir8::E));
        assert_eq!(w.player().pos, here);
        assert_eq!(w.panicking(), 0);
        w.perform(Action::Move(Dir8::E));
        assert_ne!(w.player().pos, here);
    }
}
