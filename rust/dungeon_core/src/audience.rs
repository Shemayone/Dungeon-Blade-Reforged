//! The king's reward.
//!
//! When the princess is home before the rite closed on her, her father
//! rides to the camp and pays what the proclamation promised: the silver,
//! a hall in the crown city and a daughter's hand. The first two are
//! always paid, asked for or not. The third is hers to give, and she
//! answers for herself. The camp is paid once, whoever its looter is.
//!
//! What was said is kept as journal entries, so it needs no place of its
//! own in the save. The numbers are `audience` in `data/story.ron`, the
//! words `audience` in `data/text/story.ron`. The front end holds this
//! conversation before it shows the ending.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::dialogue::{Dialogue, Next, Portrait, Preview, Reply, Topic};
use crate::gate::Gate;
use crate::story::{rules, words, Entry};
use crate::{check, Action, Difficulty, Event, Modifier, Skill, World};

/// What the looter says to the king.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ask {
    Silver,
    Hall,
    Hand,
    /// Lets him ride home. He pays whatever he still owes.
    Leave,
    /// Tells him which of his daughters opened his gate.
    Truth,
}

/// `audience` in `data/story.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AudienceRules {
    /// Silver, counted whole.
    pub silver: u32,
    pub hand: Difficulty,
    /// Modifiers on asking for her hand.
    pub wyrm_ended: i32,
    pub blood: i32,
}

/// The journal's record of each answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Record {
    Silver,
    Hall,
    HandYes,
    HandNo,
    Leave,
    /// He was told who opened his gate, or the looter let him go home
    /// without it.
    Told,
    Kept,
}

impl Record {
    const ALL: [Self; 7] = [
        Self::Silver,
        Self::Hall,
        Self::HandYes,
        Self::HandNo,
        Self::Leave,
        Self::Told,
        Self::Kept,
    ];
}

/// `audience` in `data/text/story.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AudienceText {
    name: String,
    place: String,
    /// By "opposed" or "aided", as the endings are; "given" when his
    /// chamberlain has told him who opened the gate.
    greeting: BTreeMap<String, String>,
    again: String,
    ask_silver: String,
    ask_hall: String,
    ask_hand: String,
    ask_leave: String,
    ask_truth: String,
    /// What he says to it, and with her at the same fire.
    truth: String,
    truth_beside: String,
    silver: String,
    hall: String,
    hand_yes: String,
    hand_no: String,
    leave: String,
    wyrm_ended: String,
    blood: String,
    reward: String,
    reward_yes: String,
    reward_no: String,
    pub(crate) entries: BTreeMap<Record, Entry>,
}

impl AudienceText {
    pub(crate) fn validate(&self, others: &[Entry]) -> Result<(), String> {
        for key in ["opposed", "aided", "given"] {
            if !self.greeting.contains_key(key) {
                return Err(format!("text/story.ron: the king has no {key} greeting"));
            }
        }
        for r in Record::ALL {
            let Some(e) = self.entries.get(&r) else {
                return Err(format!("text/story.ron: the king needs a {r:?} entry"));
            };
            if others.iter().any(|o| o.id == e.id) {
                return Err(format!("text/story.ron: the entry {} is there twice", e.id));
            }
        }
        Ok(())
    }

    pub(crate) fn fill(&mut self) {
        let fix = |s: &mut String| *s = crate::text::fill(s);
        self.greeting.values_mut().for_each(fix);
        for s in [
            &mut self.name,
            &mut self.place,
            &mut self.again,
            &mut self.ask_silver,
            &mut self.ask_hall,
            &mut self.ask_hand,
            &mut self.ask_leave,
            &mut self.ask_truth,
            &mut self.truth,
            &mut self.truth_beside,
            &mut self.silver,
            &mut self.hall,
            &mut self.hand_yes,
            &mut self.hand_no,
            &mut self.leave,
            &mut self.reward,
            &mut self.reward_yes,
            &mut self.reward_no,
        ] {
            fix(s);
        }
        for e in self.entries.values_mut() {
            fix(&mut e.title);
            fix(&mut e.text);
        }
    }
}

impl World {
    fn recorded(&self, r: Record) -> bool {
        self.lore.journal.contains(&words().audience.entries[&r].id)
    }

    fn record(&mut self, r: Record) {
        if !self.recorded(r) {
            let id = words().audience.entries[&r].id.clone();
            self.lore.journal.push(id);
        }
    }

    /// The king is at the camp and has not been let go. An ended story
    /// from before he rode out has him come late.
    pub fn audience_waiting(&self) -> bool {
        self.story
            .ending
            .as_deref()
            .is_some_and(|e| e.starts_with("rescued"))
            && self.at_camp()
            && self.death().is_none()
            && !self.recorded(Record::Leave)
    }

    /// The camp holds the hall in the crown city.
    pub fn holds_the_hall(&self) -> bool {
        self.recorded(Record::Hall)
    }

    /// The hand has been asked for, whatever was answered.
    fn hand_asked(&self) -> bool {
        self.recorded(Record::HandYes) || self.recorded(Record::HandNo)
    }

    /// The looter knows which daughter opened the gate, and he does not
    /// know that they do.
    fn could_tell_him(&self) -> bool {
        self.knows_who() && self.gate() != Gate::Given && !self.recorded(Record::Told)
    }

    fn hand_modifiers(&self) -> Vec<Modifier> {
        let (r, t) = (&rules().audience, &words().audience);
        let mut all = self.dialogue_modifiers();
        if self.story.wyrm_end.is_some_and(|e| e.ended()) {
            all.push(Modifier::new(t.wyrm_ended.clone(), r.wyrm_ended));
        }
        if self.aided() {
            all.push(Modifier::new(t.blood.clone(), r.blood));
        }
        if let Some((said, by)) = self.asked_before() {
            all.push(Modifier::new(said, by));
        }
        all
    }

    /// The king's fire: his greeting, or the answer to what was asked.
    pub(crate) fn audience_page(&self, asked: Option<Ask>) -> Option<Dialogue> {
        if !self.audience_waiting() {
            return None;
        }
        let t = &words().audience;
        let begun = [Record::Silver, Record::Hall].map(|r| self.recorded(r));
        let mut portrait = Portrait::King;
        let line = match asked {
            Some(Ask::Silver) => &t.silver,
            Some(Ask::Hall) => &t.hall,
            Some(Ask::Hand) => {
                portrait = Portrait::Maelis;
                if self.recorded(Record::HandYes) {
                    &t.hand_yes
                } else {
                    &t.hand_no
                }
            }
            Some(Ask::Leave) => return None,
            None if begun.contains(&true) || self.hand_asked() => &t.again,
            Some(Ask::Truth) if self.aided() => &t.truth_beside,
            Some(Ask::Truth) => &t.truth,
            None if self.aided() => &t.greeting["aided"],
            None if self.gate() == Gate::Given => &t.greeting["given"],
            None => &t.greeting["opposed"],
        };
        let say = |words: &str, ask| Reply {
            words: words.into(),
            check: None,
            next: Next::Act(Action::Audience(ask)),
        };
        let mut replies = Vec::new();
        if !begun[0] {
            replies.push(say(&t.ask_silver, Ask::Silver));
        }
        if !begun[1] {
            replies.push(say(&t.ask_hall, Ask::Hall));
        }
        if !self.hand_asked() {
            let (character, modifiers) = (&self.player().character, self.hand_modifiers());
            let (skill, difficulty) = (Skill::Empathy, rules().audience.hand);
            replies.push(Reply {
                check: Some(Preview {
                    label: skill.name(),
                    skill,
                    difficulty,
                    chance: check::chance(character, skill, difficulty, &modifiers),
                    modifier: check::standing_modifiers(character, skill)
                        .iter()
                        .chain(&modifiers)
                        .map(|m| m.value)
                        .sum(),
                }),
                ..say(&t.ask_hand, Ask::Hand)
            });
        }
        if self.could_tell_him() {
            replies.push(say(&t.ask_truth, Ask::Truth));
        }
        if self.within_talk(crate::talk::Who::Maelis) {
            replies.push(Reply {
                words: crate::deep_talk::to_her().into(),
                check: None,
                next: Next::Page(Topic::Below(crate::talk::Who::Maelis)),
            });
        }
        replies.push(say(&t.ask_leave, Ask::Leave));
        let name = match portrait {
            Portrait::Maelis => crate::text::fill("[princess]"),
            _ => t.name.clone(),
        };
        Some(Dialogue {
            name,
            place: t.place.clone(),
            portrait,
            line: line.replace("{looter}", &self.player().name),
            replies,
            detail: String::new(),
        })
    }

    pub(crate) fn ask_the_king(&mut self, ask: Ask, events: &mut Vec<Event>) {
        if !self.audience_waiting() {
            events.push(Event::Blocked);
            return;
        }
        match ask {
            Ask::Silver => self.king_pays(events),
            Ask::Hall => self.record(Record::Hall),
            Ask::Truth => {
                if !self.could_tell_him() {
                    events.push(Event::Blocked);
                    return;
                }
                self.record(Record::Told);
            }
            Ask::Hand => {
                if !self.hand_asked() {
                    let character = self.player().character.clone();
                    let modifiers = self.hand_modifiers();
                    let result = check::check(
                        &mut self.play_rng,
                        &character,
                        Skill::Empathy,
                        rules().audience.hand,
                        modifiers,
                    );
                    self.record(if result.success {
                        Record::HandYes
                    } else {
                        Record::HandNo
                    });
                    events.push(Event::Check(result));
                }
            }
            Ask::Leave => {
                if self.could_tell_him() {
                    self.record(Record::Kept);
                }
                self.king_pays(events);
                self.record(Record::Hall);
                self.record(Record::Leave);
                events.push(Event::Message(words().audience.leave.clone()));
                return;
            }
        }
        events.push(Event::Dialogue(Topic::Audience(Some(ask))));
    }

    fn king_pays(&mut self, events: &mut Vec<Event>) {
        if !self.recorded(Record::Silver) {
            self.record(Record::Silver);
            self.earn(rules().audience.silver * 10, events);
            events.push(Event::Paid);
        }
    }

    /// For the test scripts that jump to a world after its ending: the
    /// king has been and gone, and nothing was paid.
    pub(crate) fn audience_over(&mut self) {
        self.record(Record::Leave);
    }

    /// The ending screen's line on the reward, once the king has gone.
    pub(crate) fn reward_line(&self) -> Option<String> {
        if !self.recorded(Record::Leave) || !self.recorded(Record::Silver) {
            return None;
        }
        let t = &words().audience;
        let hand = if self.recorded(Record::HandYes) {
            Some(&t.reward_yes)
        } else if self.recorded(Record::HandNo) {
            Some(&t.reward_no)
        } else {
            None
        };
        Some(match hand {
            Some(h) => format!("{} {h}", t.reward),
            None => t.reward.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::Region;

    /// The third act over, the princess home, the looter in camp.
    fn home() -> World {
        let bg = crate::Background::Thief;
        let mut w = World::new_practice(5, "Tess", bg.character(), Some(bg));
        w.region = Some(Region::new(5));
        w.no_wandering = true;
        w.qa_ending("act3").unwrap();
        w.qa_story("camp");
        w
    }

    fn ended(what: &[&str]) -> World {
        let mut w = home();
        for step in what {
            w.qa_ending(step).unwrap();
        }
        w.perform(Action::Wait);
        assert!(w.story.ending.is_some());
        w
    }

    fn asks(page: &Dialogue) -> Vec<Ask> {
        page.replies
            .iter()
            // The way round the fire to her is not a word to him.
            .filter(|r| r.next != Next::Page(Topic::Below(crate::talk::Who::Maelis)))
            .map(|r| match r.next {
                Next::Act(Action::Audience(a)) => a,
                _ => panic!("not a word to the king"),
            })
            .collect()
    }

    #[test]
    fn the_king_pays_once_for_a_daughter_brought_home() {
        let mut w = ended(&["home"]);
        assert!(w.audience_waiting());
        assert!(w.ending_sheet().unwrap().reward.is_none());
        let page = w.dialogue(&Topic::Audience(None)).unwrap();
        assert!(page.line.contains("Tess"), "{}", page.line);
        assert_eq!(asks(&page), [Ask::Silver, Ask::Hall, Ask::Hand, Ask::Leave]);
        let (turn, before) = (w.turn(), w.funds());
        w.perform(Action::Audience(Ask::Silver));
        assert_eq!(w.funds(), before + 100_000);
        w.perform(Action::Audience(Ask::Silver));
        assert_eq!(w.funds(), before + 100_000, "paid once");
        assert_eq!(w.turn(), turn, "talk is free");
        let page = w.dialogue(&Topic::Audience(None)).unwrap();
        assert_eq!(asks(&page), [Ask::Hall, Ask::Hand, Ask::Leave]);

        // What is left owing is paid as he goes; the hand is not.
        w.perform(Action::Audience(Ask::Leave));
        assert!(!w.audience_waiting() && w.holds_the_hall());
        assert!(!w.hand_asked());
        assert_eq!(w.funds(), before + 100_000);
        assert!(w.dialogue(&Topic::Audience(None)).is_none());
        assert_eq!(w.perform(Action::Audience(Ask::Hand)), vec![Event::Blocked]);
        assert!(w.ending_sheet().unwrap().reward.is_some());
        // Everything he said is in the journal, under its own title.
        for r in [Record::Silver, Record::Hall, Record::Leave] {
            let e = &words().audience.entries[&r];
            assert!(w.journal().contains(&(e.title.clone(), e.text.clone())));
        }
    }

    #[test]
    fn he_can_be_told_who_opened_his_gate_or_ride_home_without_it() {
        let knowing = || {
            let mut w = ended(&["home"]);
            assert!(!asks(&w.dialogue(&Topic::Audience(None)).unwrap()).contains(&Ask::Truth));
            assert_eq!(
                w.perform(Action::Audience(Ask::Truth)),
                vec![Event::Blocked]
            );
            w.qa_gate("known").unwrap();
            w
        };
        let written = |w: &World, r: Record| {
            let e = &words().audience.entries[&r];
            w.journal().contains(&(e.title.clone(), e.text.clone()))
        };
        let mut w = knowing();
        let before = w.funds();
        w.perform(Action::Audience(Ask::Truth));
        let page = w.dialogue(&Topic::Audience(Some(Ask::Truth))).unwrap();
        assert_eq!(page.line, words().audience.truth);
        assert!(!asks(&page).contains(&Ask::Truth), "told once");
        assert_eq!(w.funds(), before, "it is worth nothing");
        w.perform(Action::Audience(Ask::Leave));
        assert!(written(&w, Record::Told) && !written(&w, Record::Kept));

        let mut w = knowing();
        w.perform(Action::Audience(Ask::Leave));
        assert!(written(&w, Record::Kept) && !written(&w, Record::Told));

        // His own man has told him already.
        let mut w = knowing();
        w.qa_gate("given").unwrap();
        assert!(!asks(&w.dialogue(&Topic::Audience(None)).unwrap()).contains(&Ask::Truth));
    }

    #[test]
    fn leaving_at_once_loses_nothing_that_was_promised() {
        let mut w = ended(&["home"]);
        let before = w.funds();
        w.perform(Action::Audience(Ask::Leave));
        assert_eq!(w.funds(), before + 100_000);
        assert!(w.holds_the_hall());
    }

    #[test]
    fn she_answers_for_herself_and_only_once() {
        let mut seen = [false; 2];
        for seed in 0..40 {
            let mut w = ended(&["home"]);
            w.play_rng = crate::rng::Rng::new(seed);
            let events = w.perform(Action::Audience(Ask::Hand));
            let yes = events
                .iter()
                .find_map(|e| match e {
                    Event::Check(c) => Some(c.success),
                    _ => None,
                })
                .unwrap();
            seen[yes as usize] = true;
            let page = w.dialogue(&Topic::Audience(Some(Ask::Hand))).unwrap();
            assert!(matches!(page.portrait, Portrait::Maelis));
            assert!(!asks(&page).contains(&Ask::Hand));
            let t = &words().audience;
            assert_eq!(
                page.line,
                if yes { &t.hand_yes } else { &t.hand_no }.clone()
            );
            let again = w.perform(Action::Audience(Ask::Hand));
            assert!(!again.iter().any(|e| matches!(e, Event::Check(_))));
            w.perform(Action::Audience(Ask::Leave));
            let reward = w.ending_sheet().unwrap().reward.unwrap();
            assert_eq!(reward.contains(&t.reward_yes), yes);
            assert_eq!(reward.contains(&t.reward_no), !yes);
        }
        assert_eq!(seen, [true, true]);
    }

    #[test]
    fn the_wyrm_and_her_sister_weigh_on_her_answer() {
        let odds = |w: &World| {
            let page = w.dialogue(&Topic::Audience(None)).unwrap();
            page.replies[2].check.as_ref().unwrap().modifier
        };
        let mut w = ended(&["home"]);
        let plain = odds(&w);
        w.story.wyrm_end = Some(crate::ways::WyrmEnd::Slain);
        assert_eq!(odds(&w), plain + rules().audience.wyrm_ended);
        w.qa_ending("blood").unwrap();
        assert_eq!(
            odds(&w),
            plain + rules().audience.wyrm_ended + rules().audience.blood
        );
    }

    #[test]
    fn nobody_is_paid_for_a_daughter_lost() {
        for steps in [vec!["lost"], vec!["doom"], vec!["blood", "lost"]] {
            let mut w = ended(&steps);
            let before = w.funds();
            assert!(!w.audience_waiting());
            assert_eq!(
                w.perform(Action::Audience(Ask::Silver)),
                vec![Event::Blocked]
            );
            assert_eq!(w.funds(), before);
        }
    }

    #[test]
    fn the_hall_raises_the_next_looter_and_all_of_it_survives_a_save() {
        let mut w = ended(&["home"]);
        let before = w.heir_points();
        w.perform(Action::Audience(Ask::Hall));
        assert!(w.heir_points() > before);
        let dir = std::env::temp_dir().join(format!("db-audience-{}", std::process::id()));
        crate::save::save(&dir, &w).unwrap();
        let loaded = crate::save::load(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        // Half done, he is still waiting at the fire.
        assert!(loaded.audience_waiting() && loaded.holds_the_hall());
        assert_eq!(loaded.heir_points(), w.heir_points());
        let page = loaded.dialogue(&Topic::Audience(None)).unwrap();
        assert_eq!(asks(&page), [Ask::Silver, Ask::Hand, Ask::Leave]);
    }
}
