//! The doom clock and the ending (13e, last piece).
//!
//! From the day the third act opens, the rite the Wyrm holds the princess
//! by closes after `doom_days` days; after that she does not wake, though
//! she can still be carried out. The ending comes the first time the
//! looter is in camp once her fate is settled: brought home, lost, or the
//! clock run out before she left the deep. Two questions choose it:
//! aided (the looter stood beside [sorceress] while she took the Wyrm's
//! place, `gate.rs`) or opposed, and rescued (she left the deep before the clock ran out and
//! came home alive) or lost. The four rows are `endings` in
//! `data/text/lore.ron`; each is closed by a paragraph for the way the
//! Wyrm was dealt with, in `data/text/story.ron`. The game goes on after.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::story::{rules, words};
use crate::ways::WyrmEnd;
use crate::world::{Event, World};

/// What is said of the doom clock and the ending, in
/// `data/text/story.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EndingText {
    /// The clock starts, with the third act.
    pub doom_starts: String,
    /// The clock runs out with the princess still in the deep.
    pub doom_ends: String,
    /// A closing paragraph for each way the Wyrm was dealt with, by
    /// `WyrmEnd::key`; "alive" also when nothing was done to it.
    pub closings: BTreeMap<String, String>,
    /// The campaign's numbers: {days}, {lost} and {opened} counted with
    /// their nouns ("1 day"), {silver} bare.
    pub numbers: String,
    /// The fallen: {names}; or none.
    pub fallen: String,
    pub no_fallen: String,
    pub go_on: String,
}

impl EndingText {
    pub(crate) fn fill(&mut self) {
        use crate::wyrm::sentence;
        for s in [&mut self.doom_starts, &mut self.doom_ends] {
            *s = sentence(s);
        }
        for s in self.closings.values_mut() {
            *s = sentence(s);
        }
    }
}

/// The ending as the screen shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndingSheet {
    pub id: String,
    pub title: String,
    pub text: String,
    pub closing: String,
    pub rescued: bool,
    pub aided: bool,
    /// How the Wyrm was dealt with, by its key.
    pub wyrm: String,
    /// What became of [sorceress], if she has not taken its place.
    pub her: Option<String>,
    pub numbers: String,
    pub fallen: String,
    /// What the barrow country is like from now on.
    pub after: String,
    /// What came of the king's reward, if he paid it.
    pub reward: Option<String>,
    pub go_on: String,
}

impl World {
    /// The day the rite on the princess closes, once the clock runs.
    pub fn doom_day(&self) -> Option<u32> {
        (self.story.doom > 0).then_some(self.story.doom)
    }

    /// Days left on the doom clock, while it runs.
    pub fn doom_left(&self) -> Option<u32> {
        self.doom_day()
            .map(|d| d.saturating_sub(self.today() as u32))
    }

    /// The clock has run out.
    pub fn doom_passed(&self) -> bool {
        self.doom_day().is_some_and(|d| self.today() as u32 >= d)
    }

    /// The third act opens: the clock starts.
    pub(crate) fn doom_starts(&mut self, events: &mut Vec<Event>) {
        if self.story.doom == 0 {
            self.story.doom = self.today() as u32 + rules().doom_days;
            events.push(Event::Message(words().ending.doom_starts.clone()));
        }
    }

    /// Aided: she has taken the Wyrm's place, with the looter beside her.
    pub fn aided(&self) -> bool {
        self.she_took_it()
    }

    /// Rescued: she left the deep before the clock ran out, and came home
    /// alive.
    pub fn rescued(&self) -> bool {
        let f = &self.story.princess;
        let before = |day: u64| self.doom_day().is_none_or(|d| day < d as u64);
        !f.lost && f.home_day.is_some() && f.out_day.is_some_and(before)
    }

    /// Whether her fate is settled, one way or the other.
    fn fate_settled(&self) -> bool {
        let f = &self.story.princess;
        f.home_day.is_some() || f.lost || (self.doom_passed() && f.out_day.is_none())
    }

    /// The ending's row id.
    fn ending_id(&self) -> String {
        format!(
            "{}_{}",
            if self.rescued() { "rescued" } else { "lost" },
            if self.aided() { "aided" } else { "opposed" }
        )
    }

    /// After every action: the clock runs out, and the ending comes once
    /// the looter is in camp with her fate settled.
    pub(crate) fn ending_settle(&mut self, events: &mut Vec<Event>) {
        if self.region.is_none() || self.story.act < 3 {
            return;
        }
        if self.doom_passed() && !self.story.doom_told && self.story.princess.out_day.is_none() {
            self.story.doom_told = true;
            events.push(Event::Message(words().ending.doom_ends.clone()));
        }
        if self.story.ending.is_some() || !self.at_camp() || !self.fate_settled() {
            return;
        }
        self.story.ending = Some(self.ending_id());
        self.story.ended_day = Some(self.today() as u32);
        events.push(Event::Ending);
        self.after_begins(events);
    }

    /// The ending reached, as the screen shows it.
    pub fn ending_sheet(&self) -> Option<EndingSheet> {
        let id = self.story.ending.clone()?;
        let row = crate::text::text()
            .lore
            .endings
            .iter()
            .find(|e| e.id == id)?;
        let w = &words().ending;
        let wyrm = self.story.wyrm_end.map_or("alive", |e| e.key()).to_string();
        // Bound to her, it waits for one who will not come.
        let key = match self.story.wyrm_end {
            Some(WyrmEnd::Bound) if !self.aided() => "masterless",
            Some(WyrmEnd::Held) if self.aided() => "bound",
            _ => &wyrm,
        };
        let closing = w.closings.get(key).cloned().unwrap_or_default();
        let lost = &self.story.lost_looters;
        let counted =
            |n: u32, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        let days = self.story.ended_day.unwrap_or(self.today() as u32) + 1;
        let numbers = w
            .numbers
            .replace("{days}", &counted(days, "day", "days"))
            .replace("{lost}", &counted(lost.len() as u32, "looter", "looters"))
            .replace("{silver}", &(self.camp().fenced / 10).to_string())
            .replace(
                "{opened}",
                &counted(self.story.opened, "coffin or tomb", "coffins and tombs"),
            );
        let fallen = if lost.is_empty() {
            w.no_fallen.clone()
        } else {
            w.fallen.replace("{names}", &lost.join(", "))
        };
        let after = words().after.world.get(&id).cloned().unwrap_or_default();
        Some(EndingSheet {
            id,
            title: row.title.clone(),
            text: row.text.clone(),
            closing,
            rescued: self.rescued(),
            aided: self.aided(),
            wyrm,
            her: self.her_end().map(str::to_string),
            numbers,
            fallen,
            after,
            reward: self.reward_line(),
            go_on: w.go_on.clone(),
        })
    }

    /// For the test scripts: "act3" opens the third act and starts the
    /// clock; "doom" runs it out; "lost" loses her; "home" brings her
    /// home, out of the deep on the day; "blood" says the blood rite's
    /// part in the story.
    pub fn qa_ending(&mut self, what: &str) -> Option<Vec<Event>> {
        let mut events = Vec::new();
        match what {
            "act3" => {
                self.story.act = 3;
                self.doom_starts(&mut events);
            }
            "doom" => {
                let doom = self.doom_day()?;
                let day = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;
                let now = self.today() as u32;
                if now < doom {
                    // The days go by as on the trail, and nobody starves.
                    let ticks = (doom - now) as u64 * day * crate::schedule::TURN;
                    self.player_mut().next_time += ticks;
                    self.time = self.player().next_time;
                    let now = self.time;
                    for actor in self.actors.iter_mut().skip(1) {
                        actor.next_time = actor.next_time.max(now);
                    }
                }
            }
            "lost" => self.story.princess.lost = true,
            "home" => {
                let today = self.today();
                let f = &mut self.story.princess;
                f.out_day.get_or_insert(today);
                f.home_day.get_or_insert(today);
            }
            "blood" => {
                self.story.blood_rite = true;
                self.she_is_crowned();
            }
            _ => return None,
        }
        Some(events)
    }

    /// The clock and the ending, for the test scripts.
    pub fn ending_line(&self) -> String {
        format!(
            "act {} doom {} left {} rescued {} aided {} ending {}",
            self.story.act,
            self.story.doom,
            self.doom_left().map_or("-".to_string(), |d| d.to_string()),
            self.rescued(),
            self.aided(),
            self.story.ending.as_deref().unwrap_or("none"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::region::Region;

    fn said(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// A practice field made part of a region, so that it tells the
    /// story.
    fn storied() -> World {
        let bg = crate::background::Background::Thief;
        let mut w = World::new_practice(5, "Tess", bg.character(), Some(bg));
        w.region = Some(Region::new(5));
        w.no_wandering = true;
        w
    }

    /// A storied practice field in its third act, the looter in camp.
    fn act_three() -> World {
        let mut w = storied();
        w.qa_ending("act3").unwrap();
        w.qa_story("camp");
        w
    }

    #[test]
    fn the_words_load() {
        let w = &words().ending;
        for key in ["slain", "buried", "unbound", "alive", "bound", "held"] {
            assert!(w.closings.contains_key(key), "{key}");
            assert!(!w.closings[key].contains('['), "{key}");
        }
        assert_eq!(rules().doom_days, 10);
        let ids: Vec<&str> = crate::text::text()
            .lore
            .endings
            .iter()
            .map(|e| e.id.as_str())
            .collect();
        for id in [
            "rescued_opposed",
            "lost_opposed",
            "rescued_aided",
            "lost_aided",
        ] {
            assert!(ids.contains(&id), "{id}");
        }
    }

    #[test]
    fn the_clock_runs_ten_days_from_the_third_act() {
        let mut w = storied();
        assert!(w.doom_day().is_none());
        let log = said(&w.qa_ending("act3").unwrap());
        assert!(log.contains("ten"), "{log}");
        assert_eq!(w.doom_left(), Some(10));
        assert!(!w.princess_past_waking());
        w.qa_ending("doom").unwrap();
        assert!(w.doom_passed());
        assert!(w.princess_past_waking());
        let log = said(&w.perform(Action::Wait));
        assert!(log.contains("will not wake"), "{log}");
        // Said once.
        assert!(!said(&w.perform(Action::Wait)).contains("will not wake"));
    }

    #[test]
    fn the_ending_table() {
        // Rescued, opposed: home before the clock ran out.
        let mut w = act_three();
        w.qa_ending("home").unwrap();
        let events = w.perform(Action::Wait);
        assert!(events.contains(&Event::Ending));
        assert_eq!(w.story.ending.as_deref(), Some("rescued_opposed"));
        let sheet = w.ending_sheet().unwrap();
        assert_eq!(sheet.title, "The quiet moor");
        assert_eq!(sheet.wyrm, "alive");
        assert!(!sheet.closing.is_empty());
        // Comes once.
        assert!(!w.perform(Action::Wait).contains(&Event::Ending));

        // Lost, opposed: the clock ran out with her still below.
        let mut w = act_three();
        w.qa_ending("doom").unwrap();
        w.perform(Action::Wait);
        assert_eq!(w.story.ending.as_deref(), Some("lost_opposed"));

        // Rescued, aided: her sister has its place, and she came home.
        let mut w = act_three();
        w.story.wyrm_end = Some(WyrmEnd::Bound);
        w.she_is_crowned();
        w.qa_ending("home").unwrap();
        w.perform(Action::Wait);
        assert_eq!(w.story.ending.as_deref(), Some("rescued_aided"));
        assert_eq!(w.ending_sheet().unwrap().wyrm, "bound");

        // Lost, aided: the blood rite said, and she died.
        let mut w = act_three();
        w.qa_ending("blood").unwrap();
        w.story.wyrm_end = Some(WyrmEnd::Slain);
        w.qa_ending("lost").unwrap();
        w.perform(Action::Wait);
        assert_eq!(w.story.ending.as_deref(), Some("lost_aided"));
        assert!(w.ending_sheet().unwrap().closing.contains("bone"));

        // Carried out after the clock ran out, she is lost all the same.
        let mut w = act_three();
        w.qa_ending("doom").unwrap();
        let today = w.today();
        w.story.princess.out_day = Some(today);
        w.story.princess.home_day = Some(today);
        assert!(!w.rescued());
    }

    #[test]
    fn nothing_ends_away_from_camp_or_before_her_fate_is_settled() {
        let mut w = act_three();
        w.perform(Action::Wait);
        assert!(w.story.ending.is_none());
        w.qa_story("down");
        w.qa_ending("lost").unwrap();
        w.perform(Action::Wait);
        assert!(w.story.ending.is_none(), "not in camp");
        w.qa_story("camp");
        w.perform(Action::Wait);
        assert_eq!(w.story.ending.as_deref(), Some("lost_opposed"));
    }

    #[test]
    fn the_sheet_counts_the_campaign() {
        let mut w = act_three();
        w.story.lost_looters = vec!["Arn".into(), "Bel".into()];
        w.story.opened = 7;
        w.camp.fenced = 12_340;
        w.qa_ending("home").unwrap();
        w.perform(Action::Wait);
        let sheet = w.ending_sheet().unwrap();
        assert!(sheet.numbers.contains("2 looters"), "{}", sheet.numbers);
        assert!(sheet.numbers.contains("1234 silver"), "{}", sheet.numbers);
        assert!(sheet.numbers.contains("7 "), "{}", sheet.numbers);
        assert!(sheet.fallen.contains("Arn, Bel"), "{}", sheet.fallen);
    }

    /// The done line of the milestone: one save at the door of the deep,
    /// in the third act, played four ways to the four endings.
    #[test]
    fn one_save_at_the_door_of_the_deep_ends_four_ways() {
        let mut w = crate::depths::tests::deep_field(7);
        w.qa_gathering("region").unwrap();
        w.qa_ending("act3").unwrap();
        w.qa_depths("open").unwrap();
        w.qa_depths("stair").unwrap();
        let dir = std::env::temp_dir().join(format!("db-endings-{}", std::process::id()));
        crate::save::save(&dir, &w).unwrap();
        let at_the_door = || crate::save::load(&dir).unwrap();

        // Down, her chains struck while the Wyrm is away, carried up and
        // home: rescued, and nobody's blood in it.
        let mut w = at_the_door();
        w.qa_depths("down").unwrap();
        w.qa_the_wyrm("her").unwrap();
        w.qa_steal("away").unwrap();
        w.qa_steal("chains").unwrap();
        w.qa_steal("carry").unwrap();
        w.qa_steal("out").unwrap();
        w.perform(Action::TakeStair);
        assert!(w.story.princess.out_day.is_some());
        w.qa_story("camp");
        assert!(w.perform(Action::Wait).contains(&Event::Ending));
        assert_eq!(w.story.ending.as_deref(), Some("rescued_opposed"));
        assert_eq!(w.ending_sheet().unwrap().wyrm, "alive");

        // Waited out in camp: the clock runs out with her below.
        let mut w = at_the_door();
        w.qa_ending("doom").unwrap();
        w.qa_story("camp");
        w.perform(Action::Wait);
        assert_eq!(w.story.ending.as_deref(), Some("lost_opposed"));

        // The sorceress binds the Wyrm, and the looter carries her out
        // past it: rescued, aided.
        let mut w = at_the_door();
        w.qa_depths("down").unwrap();
        w.qa_the_wyrm("hall 12").unwrap();
        w.qa_gathering("come").unwrap();
        w.qa_gathering("begin").unwrap();
        w.qa_gathering("bargain").unwrap();
        assert_eq!(w.story.wyrm_end, Some(WyrmEnd::Bound));
        assert!(!w.aided(), "she has not asked yet");
        w.qa_gate("come").unwrap();
        w.qa_gate("answer").unwrap();
        w.perform(Action::Say(crate::talk::Key::of("claim_yes")));
        assert!(w.aided());
        w.qa_the_wyrm("her").unwrap();
        w.qa_steal("chains").unwrap();
        w.qa_steal("carry").unwrap();
        w.qa_steal("out").unwrap();
        w.perform(Action::TakeStair);
        w.qa_story("camp");
        w.perform(Action::Wait);
        assert_eq!(w.story.ending.as_deref(), Some("rescued_aided"));
        assert_eq!(w.ending_sheet().unwrap().wyrm, "bound");

        // The blood rite said, the Wyrm slain, and she lost: lost, aided.
        let mut w = at_the_door();
        w.qa_depths("down").unwrap();
        w.qa_ending("blood").unwrap();
        w.qa_the_wyrm("hall 12").unwrap();
        let wyrm = w.the_wyrm().unwrap();
        w.hurt_creature(wyrm, 999, &mut Vec::new());
        w.perform(Action::Wait);
        assert_eq!(w.story.wyrm_end, Some(WyrmEnd::Slain));
        w.qa_ending("lost").unwrap();
        w.qa_story("camp");
        w.perform(Action::Wait);
        assert_eq!(w.story.ending.as_deref(), Some("lost_aided"));
        assert!(w.ending_sheet().unwrap().closing.contains("bone"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
