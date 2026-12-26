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
/// The chance in percent of a sign on a burial field by day, at each check.
pub const DAY_SIGN: u32 = 12;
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

/// Which of the living a Looters result brings, by a d10: a gang of
/// looters on 1-5, a cell of the cult on 6-8 where the place is of the
/// third tier or deeper (a gang otherwise), a lone scavenger on 9-10.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Living {
    Gang,
    Cult,
    Scavenger,
}

impl Living {
    pub fn from_d10(roll: i32, tier: u8) -> Self {
        match roll {
            6..=8 if tier >= CULT_TIER => Self::Cult,
            9.. => Self::Scavenger,
            _ => Self::Gang,
        }
    }
}

/// The least tier of place that gives the signs of the deep.
pub const DEEP_TIER: u8 = 4;
/// The least tier of place a cult cell walks in.
pub const CULT_TIER: u8 = 3;

/// Kinds that walk about. The rest keep a place of their own: lurkers,
/// guardians, lords and the hands, and the living come in bands.
pub fn wanders(kind: ActorKind) -> bool {
    matches!(
        kind,
        ActorKind::RatPack
            | ActorKind::GraveBeetle
            | ActorKind::BoneWalker
            | ActorKind::Shambler
            | ActorKind::Ghoul
            | ActorKind::MourningShade
            | ActorKind::Poltergeist
            | ActorKind::Wraith
    )
}

/// What walks in a place of a tier with no theme of its own, by weight.
fn wanderers_of_tier(tier: u8) -> Vec<(ActorKind, u32)> {
    match tier {
        0 | 1 => vec![
            (ActorKind::RatPack, 30),
            (ActorKind::GraveBeetle, 20),
            (ActorKind::BoneWalker, 50),
        ],
        2 => vec![
            (ActorKind::BoneWalker, 40),
            (ActorKind::Shambler, 35),
            (ActorKind::Ghoul, 25),
        ],
        3 => vec![
            (ActorKind::Shambler, 30),
            (ActorKind::Ghoul, 50),
            (ActorKind::MourningShade, 20),
        ],
        _ => vec![
            (ActorKind::Ghoul, 40),
            (ActorKind::MourningShade, 30),
            (ActorKind::Wraith, 30),
        ],
    }
}

/// Where a sign belongs. One with no place can come anywhere underground.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
pub enum Haunt {
    /// The burial fields by day, and the same after dark.
    Surface,
    Night,
    Ossuary,
    KinVaults,
    KeepersQuarters,
    DrownedHalls,
    Shrine,
    WarriorsRest,
    KingsRow,
    OldDiggings,
    /// The fourth tier and below, whatever was built there.
    Deep,
}

impl Haunt {
    fn of_theme(id: &str) -> Option<Self> {
        Some(match id {
            "ossuary_galleries" => Self::Ossuary,
            "kin_vaults" => Self::KinVaults,
            "keepers_quarters" => Self::KeepersQuarters,
            "drowned_halls" => Self::DrownedHalls,
            "shrine" => Self::Shrine,
            "warriors_rest" => Self::WarriorsRest,
            "kings_row" => Self::KingsRow,
            "old_diggings" => Self::OldDiggings,
            _ => return None,
        })
    }
}

/// A sign: a line of text, where it belongs, and whether it tries the
/// nerve.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sign {
    pub text: String,
    pub places: Vec<Haunt>,
    pub dread: bool,
}

/// All the signs there are, from `data/text/signs.ron`.
pub fn signs() -> &'static [Sign] {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct File {
        signs: Vec<Sign>,
    }
    static SIGNS: std::sync::OnceLock<Vec<Sign>> = std::sync::OnceLock::new();
    SIGNS.get_or_init(|| {
        let source = include_str!("../../../data/text/signs.ron");
        let file: File = ron::from_str(&crate::text::fill(source)).expect("data/text/signs.ron");
        file.signs
    })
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
            // The barrows by night have their own, harder table. The open
            // country has the meetings of the map (`wild_settle`). By day
            // they only give signs.
            if self.on_a_field() {
                self.under_turns += turns;
                while self.under_turns >= CHECK_EVERY && self.over.is_none() {
                    self.under_turns -= CHECK_EVERY;
                    if self.surface_night() {
                        self.night_check(events);
                    } else if !self.no_wandering && self.play_rng.percent(DAY_SIGN) {
                        self.sign(events);
                    }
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
        #[cfg(test)]
        crate::survey::note(format!("wandering chance on level {level}"), self.wandering_chance(level));
        if roll > self.wandering_chance(level) {
            return;
        }
        // Whatever comes, the place settles a little after.
        self.alarm_x100[level] /= 2;
        let what = Wandering::from_roll(self.play_rng.range(1, 100) as u32);
        #[cfg(test)]
        crate::survey::note(format!("wandering {what:?}"), 1);
        let count = match what {
            Wandering::Creature => 1,
            Wandering::Stronger => 1,
            Wandering::Sign => 0,
            Wandering::Looters => {
                let tier = self.tier_here();
                match Living::from_d10(self.play_rng.range(1, 10), tier) {
                    Living::Gang => {}
                    living => {
                        self.living_band(living, events);
                        return;
                    }
                }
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
            let up = u8::from(what == Wandering::Stronger);
            let table = self.wanderers(up);
            let kind = if what == Wandering::Creature
                && self.her_thralls_walk()
                && self.play_rng.range(1, 6) == 6
            {
                // One of her thralls, on her business, once she is
                // strong enough to send them.
                ActorKind::BloodBound
            } else {
                crate::data::pick(&mut self.play_rng, &table)
            };

            let mut first = None;
            for _ in 0..count {
                if let Some(id) = self.arrive(kind) {
                    self.another_of_the_dead(id);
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

    /// What answers a wandering check where the looter stands, by
    /// weight: the district's own walkers in the maze, else those of the
    /// place's tier. `up` tiers deeper for the stronger result.
    pub(crate) fn wanderers(&self, up: u8) -> Vec<(ActorKind, u32)> {
        let here = self.player().pos;
        let tier = (self.tier_here() + up).min(5);
        let mut table: Vec<(ActorKind, u32)> = Vec::new();
        if let Some(d) = self.district_at(here) {
            for entry in &d.theme().creatures {
                if entry.from_tier > tier || tier > entry.to_tier {
                    continue;
                }
                let Some(kind) = crate::maze::kind_of(&entry.id).filter(|k| wanders(*k)) else {
                    continue;
                };
                match table.iter_mut().find(|(k, _)| *k == kind) {
                    Some(row) => row.1 += entry.weight,
                    None => table.push((kind, entry.weight)),
                }
            }
        }
        if table.is_empty() {
            table = wanderers_of_tier(tier);
        }
        table
    }

    /// A band of the living walks in: a cell of the cult, or a lone
    /// scavenger. One band at a time on a level; more is the sign of one.
    fn living_band(&mut self, living: Living, events: &mut Vec<Event>) {
        let level = self.player().pos.level;
        let busy = self
            .gangs
            .iter()
            .enumerate()
            .any(|(g, gang)| gang.home.level == level && !self.gang_alive(g).is_empty());
        let kind = match living {
            Living::Cult => ActorKind::TombCultist,
            _ => ActorKind::Scavenger,
        };
        let first = if busy { None } else { self.arrive(kind) };
        let Some(first) = first else {
            self.sign(events);
            return;
        };
        let at = self.actor(first).pos;
        let made = match living {
            Living::Cult => {
                self.actors[first.0 as usize].alive = false;
                let (few, many) = kind.stats().map_or((3, 6), |s| s.group);
                let size = self.play_rng.range(few as i32, many as i32) as u32;
                self.spawn_cult(at, size).is_some()
            }
            _ => self
                .form_band(&[first], crate::faction::Band::Scavenger)
                .is_some(),
        };
        if made {
            self.forewarned(at, events);
        } else {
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
        let kind = if kind == ActorKind::MourningShade {
            self.crypt_ghost(at)
        } else {
            kind
        };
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

    /// Among the mounds of a burial field, under the sky.
    fn on_a_field(&self) -> bool {
        let here = self.player().pos;
        here.level == crate::field::SURFACE && !self.at_camp() && !self.on_open_land(here)
    }

    /// The signs that can come where the looter stands, by weight: a place
    /// that has its own gives those more often than the ones any dark
    /// hole has.
    fn signs_here(&self) -> Vec<(usize, u32)> {
        let here = self.player().pos;
        let mut places = Vec::new();
        if self.is_open_sky(here.level) {
            places.push(if self.surface_night() {
                Haunt::Night
            } else {
                Haunt::Surface
            });
        } else {
            let theme = self.district_at(here).map(|d| d.theme().id.as_str());
            places.extend(theme.and_then(Haunt::of_theme));
            if self.tier_here() >= DEEP_TIER {
                places.push(Haunt::Deep);
            }
        }
        let under = !self.is_open_sky(here.level);
        signs()
            .iter()
            .enumerate()
            .filter_map(|(n, sign)| {
                if sign.places.is_empty() {
                    under.then_some((n, 1))
                } else {
                    let own = sign.places.iter().any(|p| places.contains(p));
                    own.then_some((n, 4))
                }
            })
            .collect()
    }

    /// A sign: something heard, smelled or found that is not a creature.
    /// The ones that try the nerve call for Guts at Easy, or dread rises.
    pub(crate) fn sign(&mut self, events: &mut Vec<Event>) {
        let table = self.signs_here();
        if table.is_empty() {
            return;
        }
        let sign = &signs()[crate::data::pick(&mut self.play_rng, &table)];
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
    fn the_living_on_the_table_are_gangs_cults_deep_and_scavengers() {
        for roll in 1..=10 {
            let shallow = Living::from_d10(roll, 1);
            let deep = Living::from_d10(roll, CULT_TIER);
            match roll {
                1..=5 => assert!(shallow == Living::Gang && deep == Living::Gang),
                6..=8 => assert!(shallow == Living::Gang && deep == Living::Cult),
                _ => assert!(shallow == Living::Scavenger && deep == Living::Scavenger),
            }
        }
    }

    #[test]
    fn what_walks_is_of_the_place_and_never_deeper_than_its_tier() {
        for tier in 1..=5 {
            let table = wanderers_of_tier(tier);
            assert!(!table.is_empty());
            for (kind, weight) in table {
                assert!(wanders(kind) && weight > 0, "{kind:?}");
                let own = kind.stats().expect("stats").tier;
                assert!(
                    own <= tier as u32,
                    "{kind:?} is tier {own} in a tier {tier} place"
                );
            }
        }
        // In the maze a district sends its own walkers, of its tier.
        let thief = Background::Thief;
        let mut w = World::new_game(5, "Ansa", thief.character(), Some(thief));
        let mut seen = 0;
        for n in 0..w.districts().len() {
            let level = &w.levels[crate::maze::MAZE];
            let Some(at) = (0..level.height)
                .flat_map(|y| (0..level.width).map(move |x| (x, y)))
                .map(|(x, y)| GridPos::new(crate::maze::MAZE, x, y))
                .find(|p| level.zone(p.x, p.y) as usize == n + 1 && w.creature_can_enter(*p))
            else {
                continue;
            };
            w.player_mut().pos = at;
            let tier = w.tier_here();
            let theme = w.districts()[n].theme();
            let table = w.wanderers(0);
            assert!(!table.is_empty());
            let own = table.iter().all(|(k, _)| {
                theme.creatures.iter().any(|e| {
                    crate::maze::kind_of(&e.id) == Some(*k)
                        && (e.from_tier..=e.to_tier).contains(&tier)
                })
            });
            if own {
                seen += 1;
            } else {
                assert_eq!(table, wanderers_of_tier(tier), "district {n}");
            }
            assert!(table.iter().all(|(k, _)| wanders(*k)));
            // Something stronger comes from a tier deeper.
            let deeper = w.wanderers(1);
            assert!(deeper.iter().all(|(k, _)| wanders(*k)));
        }
        assert!(seen > 0, "no district sent its own walkers");
    }

    #[test]
    fn a_cult_cell_or_a_scavenger_walks_in_as_a_band() {
        let mut w = World::from_rows(HALL, Background::Thief, 3);
        let before = w.gangs.len();
        w.living_band(Living::Scavenger, &mut Vec::new());
        assert_eq!(w.gangs.len(), before + 1);
        let members = w.gang_alive(before);
        assert!(!members.is_empty());
        assert!(members
            .iter()
            .all(|m| w.actor(*m).kind == ActorKind::Scavenger));
        // One band on a level at a time: the next is only a sign.
        let mut events = Vec::new();
        w.living_band(Living::Cult, &mut events);
        assert_eq!(w.gangs.len(), before + 1);
        assert!(events.iter().any(|e| matches!(e, Event::Message(_))));

        let mut w = World::from_rows(HALL, Background::Thief, 4);
        w.living_band(Living::Cult, &mut Vec::new());
        let cultists = w
            .actors()
            .filter(|(_, a)| a.alive && a.kind == ActorKind::TombCultist)
            .count();
        let (few, _) = ActorKind::TombCultist.stats().unwrap().group;
        assert!(cultists as u32 >= few.max(1) as u32, "{cultists} cultists");
    }

    #[test]
    fn the_signs_come_from_the_text_files() {
        assert!(signs().iter().any(|s| s.dread) && signs().iter().any(|s| !s.dread));
        for sign in signs() {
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
    fn every_place_gives_its_own_signs_and_none_is_never_seen() {
        let mut given = vec![false; signs().len()];
        let mut look = |w: &World| {
            for (n, _) in w.signs_here() {
                given[n] = true;
            }
        };
        let mut w = crate::field::roll_field_for_test(7);
        // Among the mounds, by day and by night.
        let mouth = w.mounds()[0].0;
        w.player_mut().pos = mouth;
        look(&w);
        let day = w.time;
        w.time = (crate::light::DAY_TURNS + 100) * crate::schedule::TURN;
        look(&w);
        w.time = day;
        // Under every kind of district, as deep as it goes.
        let at = w
            .rooms()
            .iter()
            .map(|r| GridPos::new(r.level as usize, r.rect.0 + 1, r.rect.1 + 1))
            .find(|p| w.district_at(*p).is_some())
            .unwrap();
        w.player_mut().pos = at;
        let name = w.district_at(at).unwrap().name.clone();
        let n = w.districts.iter().position(|d| d.name == name).unwrap();
        for (theme, of) in crate::stamp::content().themes.iter().enumerate() {
            assert!(Haunt::of_theme(&of.id).is_some(), "{}", of.id);
            w.districts[n].theme = theme as u8;
            w.districts[n].tier = of.tiers.1;
            look(&w);
        }
        for (sign, given) in signs().iter().zip(given) {
            assert!(given, "nobody ever gets this sign: {}", sign.text);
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
