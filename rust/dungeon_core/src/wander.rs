//! Alarm and wandering checks: loud work stirs a place up, and every
//! fifty turns underground something may come of it. Fewer than half
//! of the results are creatures; the rest are signs.

use std::collections::VecDeque;

use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::check::{self, Difficulty};
use crate::geom::{Dir8, GridPos};
use crate::rules::Skill;
use crate::world::{Event, World};

/// Turns underground between wandering checks.
pub const CHECK_EVERY: u32 = 50;
/// The chance in percent with no alarm in a tier 1 crypt, and the
/// ceiling. Maze districts bring their own base with milestone 9.
pub const BASE_CHANCE: u32 = 3;
pub const CHANCE_CEILING: u32 = 25;
/// How far from the looter something that wanders in appears, by the
/// way it would walk.
pub const ARRIVE_MIN: u32 = 8;
pub const ARRIVE_MAX: u32 = 24;

/// What a wandering result brings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Wandering {
    Creature,
    /// One tier higher than the place: until deeper tiers have their
    /// creatures, two of this one.
    Stronger,
    Sign,
    /// A ghost that follows and whispers.
    Whisperer,
    /// Living looters with a mood of their own.
    Looters,
}

impl Wandering {
    /// The result table, by a roll of d100.
    pub fn from_roll(roll: u32) -> Self {
        match roll {
            1..=35 => Self::Creature,
            36..=65 => Self::Sign,
            66..=75 => Self::Stronger,
            76..=85 => Self::Looters,
            86..=95 => Self::Whisperer,
            _ => Self::Creature,
        }
    }
}

/// A sign: a line of text, and whether it tries the nerve.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sign {
    pub text: String,
    pub dread: bool,
}

/// The signs that can occur anywhere underground, from `data/text`.
pub fn underground_signs() -> Vec<Sign> {
    include_str!("../../../data/text/signs.ron")
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("(text: \"")?;
            let (text, tail) = rest.split_once("\", places: ")?;
            // Signs tied to a place, or naming something of the setting,
            // wait for the content loader.
            (tail.starts_with("[]") && !text.contains('[')).then(|| Sign {
                text: text.replace("\\\"", "\""),
                dread: tail.contains("dread: true"),
            })
        })
        .collect()
}

impl World {
    /// The chance in percent of a wandering result on a level right now.
    pub fn wandering_chance(&self, level: usize) -> u32 {
        let tier = level.max(1) as u32;
        // A district sets its own base; elsewhere it is the common one.
        let base = self
            .theme_rules_at(self.player().pos)
            .filter(|_| self.player().pos.level == level)
            .map_or(BASE_CHANCE, |r| r.wander_base);
        let chance = (base + (tier - 1) + self.alarm_x100[level] / 200).min(CHANCE_CEILING);
        // After the quiet moor, less walks under it.
        if self.after_is(crate::after::After::QuietMoor) {
            (chance * crate::story::rules().after.quiet_wander / 100).max(1)
        } else {
            chance
        }
    }

    /// The turn hooks for noise: alarm rises with loud turns and falls
    /// with quiet ones, a fight that ends adds 2, and every fifty turns
    /// underground the wandering check is made.
    pub(crate) fn raise_alarm(&mut self, turns: u32, events: &mut Vec<Event>) {
        if self.over.is_some() {
            return;
        }
        self.follow_alarm();
        self.note_district(events);
        self.note_room(events);
        let level = self.player().pos.level;
        let rise = match self.loudest {
            5..=7 => 3,
            8..=10 => 10,
            11.. => 20,
            _ => 0,
        };
        self.alarm_x100[level] += rise * turns;
        if self.loudest > 3 {
            self.quiet_turns = 0;
        } else {
            self.quiet_turns += turns;
            while self.quiet_turns >= 100 {
                self.quiet_turns -= 100;
                self.alarm_x100[level] = self.alarm_x100[level].saturating_sub(100);
            }
        }
        let hunted = self
            .actors()
            .any(|(_, a)| a.alive && a.pos.level == level && a.mind.state == State::Hunting);
        if self.fight_on && !hunted {
            self.fight_on = false;
            self.alarm_x100[level] += 200;
        }
        if self.is_open_sky(level) {
            // The barrows by night have their own, harder table.
            if self.surface_night() {
                self.under_turns += turns;
                while self.under_turns >= CHECK_EVERY && self.over.is_none() {
                    self.under_turns -= CHECK_EVERY;
                    self.night_check(events);
                }
            }
            return;
        }
        self.under_turns += turns;
        self.gutter_turns += turns;
        while self.gutter_turns >= 10 {
            self.gutter_turns -= 10;
            self.gutter(events);
        }
        while self.under_turns >= CHECK_EVERY {
            self.under_turns -= CHECK_EVERY;
            self.wandering_check(events);
        }
    }

    /// One wandering check for the level the looter is on.
    pub(crate) fn wandering_check(&mut self, events: &mut Vec<Event>) {
        let level = self.player().pos.level;
        if self.no_wandering {
            return;
        }
        let roll = self.play_rng.range(1, 100) as u32;
        if roll > self.wandering_chance(level) {
            return;
        }
        // Whatever comes, the place settles a little after.
        self.alarm_x100[level] /= 2;
        let what = Wandering::from_roll(self.play_rng.range(1, 100) as u32);
        let count = match what {
            Wandering::Creature => 1,
            Wandering::Stronger => 2,
            Wandering::Sign => 0,
            Wandering::Looters => {
                // One gang at a time on a level: more is the sign of one.
                let busy =
                    self.gangs.iter().enumerate().any(|(g, gang)| {
                        gang.home.level == level && !self.gang_alive(g).is_empty()
                    });
                let leader = if busy {
                    None
                } else {
                    self.arrive(ActorKind::RivalLooter)
                };
                match leader {
                    Some(leader) => {
                        // As many as a gang is in the bestiary, the leader
                        // among them.
                        let (few, many) =
                            ActorKind::RivalLooter.stats().map_or((2, 4), |s| s.group);
                        let size = self.play_rng.range(few as i32, many as i32) as u32;
                        let at = self.actor(leader).pos;
                        self.actors[leader.0 as usize].alive = false;
                        if self.spawn_gang(at, size).is_none() {
                            self.sign(events);
                        } else {
                            self.forewarned(at, events);
                        }
                    }
                    None => self.sign(events),
                }
                return;
            }
            Wandering::Whisperer => {
                // One at a time: a second is only the sign of one.
                if !self.whisperer_comes(None, events) {
                    self.sign(events);
                }
                return;
            }
        };
        let mut came = 0;
        if count > 0 {
            let kind = match self.play_rng.range(1, 6) {
                // One of her thralls, on her business, once she is
                // strong enough to send them.
                6 if count == 1 && self.her_thralls_walk() => ActorKind::BloodBound,
                1 | 2 => ActorKind::RatPack,
                6 => ActorKind::Shambler,
                _ => ActorKind::BoneWalker,
            };
            let mut first = None;
            for _ in 0..count {
                if let Some(id) = self.arrive(kind) {
                    came += 1;
                    first = first.or(Some(self.actor(id).pos));
                    if self.perk(crate::perk::Perk::SixthSense) {
                        // The turn of warning is a turn it is later.
                        self.actors[id.0 as usize].next_time += crate::schedule::TURN;
                    }
                }
            }
            if let Some(at) = first {
                self.forewarned(at, events);
            }
        }
        // Nowhere for it to come from: the looter gets the sign of it.
        if came == 0 {
            self.sign(events);
        }
    }

    /// Sixth sense: the hair on the neck says something is coming, and
    /// from where.
    pub(crate) fn forewarned(&mut self, at: GridPos, events: &mut Vec<Event>) {
        if !self.perk(crate::perk::Perk::SixthSense) {
            return;
        }
        let here = self.player().pos;
        let side = Dir8::toward(here, at).map_or("dark", |d| d.name());
        events.push(Event::Message(
            crate::perk::words().say("sixth_sense", &[("side", side)]),
        ));
    }

    /// Brings a wandering creature in out of sight, on its way to the
    /// last loud sound the looter made, or to where the looter is now.
    pub(crate) fn arrive(&mut self, kind: ActorKind) -> Option<ActorId> {
        let here = self.player().pos;
        let goal = self
            .last_loud
            .filter(|p| p.level == here.level)
            .unwrap_or(here);
        let spots = self.reachable_from(here, ARRIVE_MAX);
        let fit = |near: u32, far: u32| {
            spots
                .iter()
                .filter(|(pos, steps)| {
                    (near..=far).contains(steps)
                        && !self.is_visible(*pos)
                        && self.creature_can_enter(*pos)
                })
                .map(|(pos, _)| *pos)
                .collect::<Vec<GridPos>>()
        };
        let (near, far) = self.arrive_band();
        let mut options = fit(near, far);
        if options.is_empty() {
            options = fit(ARRIVE_MIN, ARRIVE_MAX);
        }
        if options.is_empty() {
            // A small tomb: anywhere the looter cannot see.
            options = fit(3, ARRIVE_MAX);
        }
        if options.is_empty() {
            return None;
        }
        let at = options[self.play_rng.below_incl(options.len() as u32 - 1) as usize];
        let id = self.spawn_actor(kind, at)?;
        let actor = &mut self.actors[id.0 as usize];
        actor.revealed = true;
        actor.mind.state = State::Investigating;
        actor.mind.last_known = Some(goal);
        actor.mind.heard = 1;
        Some(id)
    }

    /// Cells that can be walked to from a cell, with the number of
    /// steps, through doors that are not stuck.
    fn reachable_from(&self, from: GridPos, limit: u32) -> Vec<(GridPos, u32)> {
        let level = &self.levels[from.level];
        let mut steps = vec![u32::MAX; (level.width * level.height) as usize];
        let index = |x: i32, y: i32| (y * level.width + x) as usize;
        let mut queue = VecDeque::new();
        let mut out = Vec::new();
        steps[index(from.x, from.y)] = 0;
        queue.push_back((from.x, from.y));
        while let Some((x, y)) = queue.pop_front() {
            let d = steps[index(x, y)];
            out.push((GridPos::new(from.level, x, y), d));
            if d >= limit {
                continue;
            }
            for dir in Dir8::ALL {
                let (dx, dy) = dir.delta();
                let (nx, ny) = (x + dx, y + dy);
                let Some(cell) = level.cell(nx, ny) else {
                    continue;
                };
                let stuck = cell
                    .structures
                    .iter()
                    .any(|s| self.structure(*s).stuck != crate::entity::Stuck::No);
                if !cell.tile.is_walkable() || stuck || steps[index(nx, ny)] != u32::MAX {
                    continue;
                }
                steps[index(nx, ny)] = d + 1;
                queue.push_back((nx, ny));
            }
        }
        out
    }

    /// A sign: something heard, smelled or found that is not a creature.
    /// The ones that try the nerve call for Guts at Easy, or dread rises.
    pub(crate) fn sign(&mut self, events: &mut Vec<Event>) {
        let signs = underground_signs();
        if signs.is_empty() {
            return;
        }
        let sign = &signs[self.play_rng.below_incl(signs.len() as u32 - 1) as usize];
        let dir = Dir8::ALL[self.play_rng.below_incl(7) as usize];
        events.push(Event::Message(
            sign.text
                .replace("{dir}", &format!("to the {}", dir.name())),
        ));
        if !sign.dread {
            return;
        }
        let character = self.player().character.clone();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Guts,
            Difficulty::Easy,
            Vec::new(),
        );
        let (success, fumble) = (result.success, result.fumble);
        events.push(Event::Check(result));
        if success {
            events.push(Event::Message("You hold your nerve.".into()));
        } else {
            let rise = self.dread_rise(if fumble { 2 } else { 1 });
            let player = self.player_mut();
            player.dread += rise;
            events.push(Event::Message(format!(
                "It gets under your skin. Dread {} of {}.",
                player.dread,
                player.character.nerve()
            )));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::noise::Sound;

    const HALL: &[&str] = &[
        "####################",
        "#@.....#...........#",
        "#......#...........#",
        "#..................#",
        "#......#...........#",
        "####################",
    ];

    #[test]
    fn the_table_is_mostly_not_fights() {
        let count = |what| {
            (1..=100)
                .filter(|r| Wandering::from_roll(*r) == what)
                .count()
        };
        // 35 for a creature and 5 for a patrol, until patrols have
        // factions; 10 for something stronger; the rest are signs.
        assert_eq!(count(Wandering::Creature), 40);
        assert_eq!(count(Wandering::Stronger), 10);
        assert_eq!(count(Wandering::Sign), 30);
        assert_eq!(count(Wandering::Looters), 10);
        assert_eq!(count(Wandering::Whisperer), 10);
    }

    #[test]
    fn the_signs_come_from_the_text_files() {
        let signs = underground_signs();
        assert!(signs.len() >= 10, "{} signs", signs.len());
        assert!(signs.iter().any(|s| s.dread) && signs.iter().any(|s| !s.dread));
        for sign in &signs {
            assert!(
                sign.text.ends_with('.') || sign.text.ends_with('"'),
                "{}",
                sign.text
            );
            assert!(!sign.text.contains('['));
        }
        // A sign is a line in the log, and its direction is filled in.
        let mut w = World::from_rows(HALL, Background::Thief, 1);
        for _ in 0..40 {
            let mut events = Vec::new();
            w.sign(&mut events);
            let Some(Event::Message(text)) = events.first() else {
                panic!()
            };
            assert!(!text.contains('{'), "{text}");
        }
    }

    #[test]
    fn a_sign_that_tries_the_nerve_raises_dread_on_a_failed_guts_check() {
        let mut w = World::from_rows(HALL, Background::Thief, 2);
        let (mut passed, mut failed) = (0, 0);
        for _ in 0..300 {
            let before = w.player().dread;
            let mut events = Vec::new();
            w.sign(&mut events);
            let check = events.iter().find_map(|e| match e {
                Event::Check(c) => Some(c.clone()),
                _ => None,
            });
            match check {
                Some(c) if c.success => {
                    assert_eq!(c.skill, Skill::Guts);
                    assert_eq!(w.player().dread, before);
                    passed += 1;
                }
                Some(c) => {
                    assert_eq!(w.player().dread, before + 1 + c.fumble as i32);
                    failed += 1;
                }
                None => assert_eq!(w.player().dread, before),
            }
        }
        assert!(passed > 0 && failed > 0, "{passed} passed, {failed} failed");
    }

    #[test]
    fn alarm_rises_with_noise_and_settles_with_quiet() {
        let mut w = World::from_rows(HALL, Background::Thief, 1);
        // Walking and waiting raise nothing.
        for _ in 0..5 {
            w.perform(Action::Move(crate::geom::Dir8::E));
        }
        assert_eq!(w.alarm(1), 0.0);
        // A turn whose loudest sound is 5 to 7 adds 0.03, 8 to 10 adds
        // 0.1, and 11 or more adds 0.2.
        for (loudness, rise) in [(4, 0), (5, 3), (7, 3), (8, 10), (10, 10), (12, 20)] {
            let before = w.alarm_x100[1];
            w.loudest = loudness;
            w.raise_alarm(1, &mut Vec::new());
            assert_eq!(w.alarm_x100[1] - before, rise, "loudness {loudness}");
        }
        // A hundred turns with nothing above 3 takes 1 off.
        w.alarm_x100[1] = 250;
        w.loudest = 0;
        w.quiet_turns = 0;
        w.raise_alarm(99, &mut Vec::new());
        assert_eq!(w.alarm_x100[1], 250);
        w.raise_alarm(1, &mut Vec::new());
        assert_eq!(w.alarm_x100[1], 150);
        // A fight, once it ends, adds 2.
        w.fight_on = true;
        w.raise_alarm(1, &mut Vec::new());
        assert_eq!(w.alarm_x100[1], 350);
        assert!(!w.fight_on);
        // The chance: 3 in a tier 1 crypt, plus half the alarm, to 25.
        assert_eq!(w.wandering_chance(1), 3 + 1);
        w.alarm_x100[1] = 1800;
        assert_eq!(w.wandering_chance(1), 12);
        w.alarm_x100[1] = 9000;
        assert_eq!(w.wandering_chance(1), 25);
    }

    #[test]
    fn a_result_halves_the_alarm_and_checks_come_every_fifty_turns() {
        let mut w = World::from_rows(HALL, Background::Thief, 7);
        w.no_wandering = false;
        w.alarm_x100[1] = 20_000;
        let mut results = 0;
        let mut last = w.alarm_x100[1];
        for _ in 0..40 {
            w.under_turns = 49;
            w.loudest = 0;
            w.raise_alarm(1, &mut Vec::new());
            assert_eq!(w.under_turns, 0);
            if w.alarm_x100[1] == last / 2 {
                results += 1;
            } else {
                assert_eq!(w.alarm_x100[1], last);
            }
            last = w.alarm_x100[1];
        }
        // A quarter of the checks at the ceiling, give or take.
        assert!(
            (3..=20).contains(&results),
            "{results} results in 40 checks"
        );
        // Nothing wanders on the surface.
        let mut w = World::new_demo(1);
        w.under_turns = 49;
        w.raise_alarm(1, &mut Vec::new());
        assert_eq!(w.under_turns, 49);
    }

    #[test]
    fn what_wanders_in_comes_out_of_sight_toward_the_last_loud_sound() {
        let mut w = World::from_rows(HALL, Background::Thief, 3);
        let mut events = Vec::new();
        let source = GridPos::new(1, 3, 3);
        w.make_noise(
            source,
            7,
            Sound::WoodBreak,
            ActorId::PLAYER,
            true,
            &mut events,
        );
        let before = w.actors().count();
        let id = w
            .arrive(ActorKind::BoneWalker)
            .expect("the east room is out of sight");
        assert_eq!(w.actors().count(), before + 1);
        let actor = w.actor(id);
        assert!(!w.is_visible(actor.pos));
        assert_eq!(actor.mind.state, State::Investigating);
        assert_eq!(actor.mind.last_known, Some(source));
        // It walks in.
        let start = actor.pos;
        w.quiet = true;
        for _ in 0..25 {
            w.perform(Action::Wait);
        }
        let now = w.actor(id).pos;
        assert!(
            now.distance(source) < start.distance(source)
                || w.actor(id).mind.state == State::Hunting
        );
        // In a room with nowhere to come from, nothing comes.
        let cell: &[&str] = &["####", "#@.#", "####"];
        let mut w = World::from_rows(cell, Background::Thief, 3);
        assert!(w.arrive(ActorKind::BoneWalker).is_none());
    }
}
