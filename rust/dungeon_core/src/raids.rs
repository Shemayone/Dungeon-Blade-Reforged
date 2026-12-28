//! Expeditions have a destination before their outcome is rolled. The plans,
//! traces and stories belong to one field and stay with it on the shelf.
use crate::entity::{ItemKind, ItemLocation};
use crate::loot::Find;
use crate::maze::MAZE;
use crate::{Event, GridPos, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Outcome {
    Fail,
    Partial,
    Full,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reports {
    /// Rival index to intended room. Both lists are stable within a field.
    pub(crate) plans: BTreeMap<usize, usize>,
    planned: Option<u32>,
    /// Word of a blocked dig survives the crew that first wanted it.
    pub(crate) deferred: std::collections::BTreeSet<usize>,
    // At the next camp return the rumour catches up with the looter.
    afield: Vec<String>,
    pub(crate) stories: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Rules {
    pub dig: u32,
    maze: u32,
    pub minimum_party: u8,
    pub march_turns: u32,
    pub patience: u32,
    lost_below: u32,
    fail: u32,
    partial: u32,
    pub partial_percent: u32,
    maze_silver: (u32, u32),
    stories: usize,
}

impl Rules {
    fn outcome(&self, roll: u32) -> Outcome {
        if roll < 100 - self.fail - self.partial {
            Outcome::Full
        } else if roll < 100 - self.fail {
            Outcome::Partial
        } else {
            Outcome::Fail
        }
    }

    fn parse(source: &str) -> Result<Self, String> {
        let r: Self = ron::from_str(source).map_err(|e| e.to_string())?;
        if [r.dig, r.maze, r.lost_below, r.fail, r.partial]
            .iter()
            .any(|&p| p > 100)
            || r.fail + r.partial > 100
            || !(1..100).contains(&r.partial_percent)
            || r.minimum_party == 0
            || !(1..=100).contains(&r.march_turns)
            || r.patience == 0
            || r.stories == 0
            || r.maze_silver.0 < 2
            || r.maze_silver.0 > r.maze_silver.1
            || r.maze_silver.1 > i32::MAX as u32 / 100
        {
            return Err("Check chances, party size, history and loot in data/raids.ron".into());
        }
        Ok(r)
    }
}

pub(crate) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let built_in = include_str!("../../../data/raids.ron");
        if cfg!(debug_assertions) {
            let path =
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/raids.ron");
            if let Ok(source) = std::fs::read_to_string(path) {
                return Rules::parse(&source).expect("data/raids.ron");
            }
        }
        Rules::parse(built_in).expect("data/raids.ron")
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lines {
    heading: String,
    warning: Vec<String>,
    expedition: crate::expedition::Lines,
    lost: String,
    fail: Vec<String>,
    partial: Vec<String>,
    full: Vec<String>,
    unknown: String,
    mark: String,
    scattered: String,
}

fn lines() -> &'static Lines {
    static LINES: OnceLock<Lines> = OnceLock::new();
    LINES.get_or_init(|| {
        let data: Lines = ron::from_str(&crate::text::fill(include_str!(
            "../../../data/text/raids.ron"
        )))
        .expect("data/text/raids.ron");
        assert!([&data.fail, &data.partial, &data.full, &data.warning]
            .iter()
            .all(|l| !l.is_empty()));
        data
    })
}

pub(crate) fn expedition_lines() -> &'static crate::expedition::Lines {
    &lines().expedition
}

pub(crate) fn tell(line: &str, name: &str, leader: &str, place: &str) -> String {
    crate::camp::sentence(
        &line
            // After somebody's words the gang's name starts a sentence.
            .replace("” {gang}", &format!("” {}", crate::camp::sentence(name)))
            .replace("{gang}", name)
            .replace("{leader}", leader)
            .replace("{place}", place),
    )
}

fn story(outcome: Outcome, name: &str, leader: &str, place: &str, variant: usize) -> String {
    let choices = match outcome {
        Outcome::Fail => &lines().fail,
        Outcome::Partial => &lines().partial,
        Outcome::Full => &lines().full,
    };
    tell(&choices[variant % choices.len()], name, leader, place)
}

fn remember(list: &mut Vec<String>, line: String) {
    list.push(line);
    list.drain(..list.len().saturating_sub(rules().stories));
}

impl World {
    pub(crate) fn raid_outcome(&mut self) -> Outcome {
        rules().outcome(self.play_rng.below_incl(99))
    }

    pub(crate) fn record_joint_raid(&mut self, line: String) {
        self.expeditions.digs += 1;
        remember(&mut self.raids.afield, line);
    }

    pub(crate) fn record_live_raid(&mut self, g: usize, at: GridPos, outcome: Outcome) {
        if outcome != Outcome::Fail {
            self.expeditions.digs += 1;
        }
        let place = self
            .place_said(at)
            .unwrap_or_else(|| lines().unknown.clone());
        let crew = &self.gangs[g];
        let line = story(
            outcome,
            &crew.name,
            &crew.leader_name,
            &place,
            self.restocks as usize + g,
        );
        remember(&mut self.raids.afield, line);
    }

    pub(crate) fn bring_stories_home(&mut self, events: &mut Vec<Event>) {
        for line in std::mem::take(&mut self.raids.afield) {
            self.report_raid(line, events);
        }
    }

    pub(crate) fn report_raid(&mut self, line: String, events: &mut Vec<Event>) {
        events.push(Event::Message(line.clone()));
        remember(&mut self.raids.stories, line);
    }

    pub(crate) fn raid_story(&self, r: usize, place: &str, outcome: Outcome) -> String {
        let crew = &self.rivals[r];
        story(
            outcome,
            &crew.name,
            &crew.leader,
            place,
            self.restocks as usize + r,
        )
    }

    pub(crate) fn destination(&self, n: usize) -> String {
        let room = &self.rooms[n];
        let district = &self.districts[room.zone as usize - 1].name;
        let (x, y, w, h) = room.rect;
        format!("{district} ({}, {})", x + w / 2, y + h / 2)
    }

    fn warnings(&self) -> impl Iterator<Item = String> + '_ {
        self.raids.plans.iter().filter_map(|(&r, &room)| {
            let crew = &self.rivals[r];
            let t = &lines().warning;
            (!crew.lost).then(|| {
                tell(
                    &t[r % t.len()],
                    &crew.name,
                    &crew.leader,
                    &self.destination(room),
                )
            })
        })
    }

    /// The same leads are available from the keeper, crews and travellers.
    pub fn raid_news(&self) -> Vec<String> {
        self.warnings()
            .chain(self.raids.stories.iter().rev().cloned())
            .collect()
    }

    pub(crate) fn raid_pages(&self) -> impl Iterator<Item = (String, String)> + '_ {
        self.raid_news()
            .into_iter()
            .map(|line| (lines().heading.clone(), line))
    }

    /// A target is picked only once for a trip, even if the player saves at
    /// the trail. Never tell the player a gang will try an imaginary maze.
    pub(crate) fn plan_raids(&mut self, events: &mut Vec<Event>) {
        if self.districts.is_empty() || self.rivals.is_empty() {
            return;
        }
        if self.raids.planned != Some(self.restocks) {
            self.raids.planned = Some(self.restocks);
            self.raids.plans.clear();
            let mut candidates = None;
            for (r, crew) in self.rivals.iter().enumerate() {
                if crew.lost
                    || crew.members < rules().minimum_party
                    || self.rival_in_field(crew)
                    || !self.play_rng.percent(rules().maze)
                {
                    continue;
                }
                let rooms = candidates.get_or_insert_with(|| self.reachable_raid_rooms());
                if !rooms.is_empty() {
                    let index = self.play_rng.below_incl(rooms.len() as u32 - 1);
                    self.raids
                        .plans
                        .insert(r, rooms.swap_remove(index as usize));
                }
            }
        }
        events.extend(self.warnings().map(Event::Message));
    }

    pub(crate) fn raid_rooms(&self) -> Vec<usize> {
        self.rooms
            .iter()
            .enumerate()
            .filter(|(n, room)| {
                room.level as usize == MAZE
                    && !room.entered
                    && room.news.is_none()
                    && self.room_tier(*n) >= 2
                    && self.room_floor(*n).len() >= 6
            })
            .map(|(n, _)| n)
            .collect()
    }

    pub(crate) fn raid_trace(&mut self, r: usize, pos: GridPos, result: Outcome) {
        let mark = if result == Outcome::Fail {
            &lines().mark
        } else {
            &lines().scattered
        };
        let sign = mark
            .replace("{gang}", &self.rivals[r].name)
            .chars()
            .take(crate::travel::NOTE_LENGTH)
            .collect();
        self.chalk(pos, sign);
        self.put(Find::plain(ItemKind::Torch), ItemLocation::Ground(pos));
    }

    /// One announced expedition replaces the ordinary dig. Getting there
    /// first denies the crew the room, even if the player has since left it.
    pub(crate) fn resolve_plan(
        &mut self,
        r: usize,
        visited: &[usize],
        events: &mut Vec<Event>,
    ) -> bool {
        let Some(n) = self.raids.plans.remove(&r) else {
            return false;
        };
        let place = self.destination(n);
        let floor = self.room_floor(n);
        let line = if visited.contains(&n)
            || self.rooms[n].news.is_some()
            || floor.len() < 2
            || self.rivals[r].members < rules().minimum_party
        {
            self.raid_story(r, &place, Outcome::Fail)
        } else if self.play_rng.percent(rules().lost_below) {
            self.lose_rival_in(r, n);
            let crew = &self.rivals[r];
            tell(&lines().lost, &crew.name, &crew.leader, &place)
        } else {
            let (outcome, silver) = self.raid_haul(r, &floor);
            self.rivals[r].haul += silver;
            self.raid_story(r, &place, outcome)
        };
        self.report_raid(line, events);
        true
    }

    /// The same single roll and the same recoverable goods whether or
    /// not the looter stayed in the field to see the end of the dig.
    pub(crate) fn raid_haul(&mut self, r: usize, floor: &[GridPos]) -> (Outcome, u32) {
        let outcome = self.raid_outcome();
        let pos = self.play_rng.choose(floor);
        if outcome != Outcome::Full {
            self.raid_trace(r, pos, outcome);
        }
        if outcome == Outcome::Fail {
            return (outcome, 0);
        }
        self.expeditions.digs += 1;
        let (min, max) = rules().maze_silver;
        let gross = self.play_rng.range(min as i32, max as i32) as u32;
        let mut carried = gross;
        if outcome == Outcome::Partial {
            let coins = (gross - gross * rules().partial_percent / 100).clamp(1, gross - 1);
            for find in crate::loot::coins(coins as i32) {
                self.put(find, ItemLocation::Ground(pos));
            }
            carried -= coins;
        }
        (outcome, carried)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    fn planned() -> (World, usize, usize) {
        let mut w = crate::field::roll_field_for_test(7);
        let r = w.new_rival().unwrap();
        let mut events = Vec::new();
        for trip in 1..=200 {
            w.restocks = trip;
            w.plan_raids(&mut events);
            if let Some(&n) = w.raids.plans.get(&r) {
                let name = w.rivals[r].name.to_lowercase();
                let destination = w.destination(n);
                assert!(
                    events.iter().any(|e| matches!(e, Event::Message(s)
                    if s.to_lowercase().contains(&name) && s.contains(&destination))),
                    "expected {name} and {destination} in {events:?}"
                );
                return (w, r, n);
            }
        }
        panic!("no crew headed for the maze");
    }

    #[test]
    fn the_warning_is_stable_and_reaching_the_room_first_spoils_the_raid() {
        let (mut w, r, n) = planned();
        let warning = w.raid_news();
        let before = w.play_rng.clone();
        w.plan_raids(&mut Vec::new());
        assert_eq!(before, w.play_rng);
        assert_eq!(w.raid_news(), warning);
        let saved = postcard::to_allocvec(&w).unwrap();
        let mut loaded: World = postcard::from_bytes(&saved).unwrap();
        assert_eq!(loaded.raid_news(), warning);
        let district = w.destination(n);
        assert!(loaded.resolve_plan(r, &[n], &mut Vec::new()));
        assert!(!loaded.resolve_plan(r, &[n], &mut Vec::new()));
        assert!(!loaded.rivals[r].lost);
        assert_eq!(loaded.rivals[r].haul, 0);
        assert_eq!(loaded.raid_news().len(), 1);
        assert_ne!(loaded.raid_news(), warning);
        assert!(loaded
            .journal()
            .iter()
            .any(|(_, line)| line.contains(&district)
                && line
                    .to_lowercase()
                    .contains(&w.rivals[r].name.to_lowercase())));
    }

    #[test]
    fn a_scattered_haul_can_be_recovered_in_the_announced_room() {
        let (mut w, r, n) = planned();
        let seed = (0..1000)
            .find(|&seed| {
                let mut rng = Rng::new(seed);
                if rng.percent(rules().lost_below) {
                    return false;
                }
                rules().outcome(rng.below_incl(99)) == Outcome::Partial
            })
            .unwrap();
        w.play_rng = Rng::new(seed);
        let before = w.items.len();
        assert!(w.resolve_plan(r, &[], &mut Vec::new()));
        assert!(w.rivals[r].haul > 0 && !w.rivals[r].lost);
        let drop = &w.items[before..];
        for kind in [ItemKind::Torch, ItemKind::Coins] {
            assert!(drop.iter().any(|item| item.kind == kind
                && matches!(item.location,ItemLocation::Ground(p) if w.rooms[n].holds(p))));
        }
        assert!(w.marks().iter().any(|m| m.chalk && w.rooms[n].holds(m.pos)));
    }

    #[test]
    fn camp_hears_about_live_gangs_on_return_and_keeps_only_recent_stories() {
        let mut w = crate::field::roll_field_for_test(7);
        let r = w.new_rival().unwrap();
        let place = w.mound_place(0);
        for n in 0..=rules().stories {
            let line = w.raid_story(r, &place, Outcome::Fail);
            remember(&mut w.raids.afield, format!("{n} {line}"));
        }
        assert!(w.raid_news().is_empty());
        let mut events = Vec::new();
        w.bring_stories_home(&mut events);
        w.bring_stories_home(&mut events);
        assert_eq!(events.len(), rules().stories);
        assert_eq!(w.raid_news().len(), rules().stories);
        assert!(w.raid_news()[0].starts_with(&rules().stories.to_string()));
        assert!(!w.raid_news().iter().any(|s| s.contains('{')));
    }

    #[test]
    fn raid_chances_are_bounded_and_exclusive() {
        let source = include_str!("../../../data/raids.ron");
        assert!(Rules::parse(&source.replace("fail: 15", "fail: 99")).is_err());
        let mut w = World::empty(12);
        let mut rolls = [0; 3];
        for _ in 0..10000 {
            rolls[w.raid_outcome() as usize] += 1;
        }
        assert!((1350..1650).contains(&rolls[0]));
        assert!((2350..2650).contains(&rolls[1]));
        assert!((5750..6250).contains(&rolls[2]));
    }
}
