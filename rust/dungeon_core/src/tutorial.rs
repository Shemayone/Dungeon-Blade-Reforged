//! A paid guide for one trip. Like a passing burglar he yields the road,
//! so he cannot block the flap, trip a snare or take a turn in combat.
use crate::dialogue::{Dialogue, Next, Portrait, Reply, Topic};
use crate::{Action, Dir8, Event, GridPos, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Choice {
    Accept,
    Refuse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Lesson {
    Basics,
    Camp,
    Moor,
    Entrance,
    Crypt,
    Loot,
    Fight,
    Return,
    Home,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tutorial {
    #[default]
    Off,
    Offer,
    // Preserve the order in which the looter actually met each lesson.
    Paid {
        pages: Vec<Lesson>,
        behind: Option<GridPos>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub title: String,
    speech: String,
    pub controls: [(String, String); 4],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    label: String,
    name: String,
    title: String,
    offer: String,
    accept: String,
    refuse: String,
    short: String,
    leave: String,
    previous: String,
    next: String,
    lessons: BTreeMap<Lesson, Page>,
}

fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(|| {
        let source = crate::text::fill(include_str!("../../../data/text/tutorial.ron")).replace(
            "{fee}",
            &crate::data::data().camp.tutorial_silver.to_string(),
        );
        ron::from_str(&source).expect("data/text/tutorial.ron")
    })
}

pub fn guide_label() -> &'static str {
    &book().label
}

impl Lesson {
    pub fn page(self) -> &'static Page {
        &book().lessons[&self]
    }
}

fn reply(words: &str, next: Next) -> Reply {
    Reply {
        words: words.into(),
        next,
        check: None,
    }
}

fn fee() -> u32 {
    crate::data::data().camp.tutorial_silver * 10
}

impl World {
    /// An unanswered invitation also survives quitting from the opening page.
    pub fn guide_waiting(&self) -> bool {
        self.guests.tutorial == Tutorial::Offer && self.at_camp() && self.over.is_none()
    }

    pub(crate) fn guide_offer(&self) -> Option<Dialogue> {
        if !self.guide_waiting() {
            return None;
        }
        let t = book();
        let pay = if self.funds() >= fee() {
            reply(&t.accept, Next::Act(Action::AnswerGuide(Choice::Accept)))
        } else {
            reply(&t.short, Next::Unavailable)
        };
        Some(Dialogue {
            name: t.name.clone(),
            place: t.title.clone(),
            portrait: Portrait::Guide(None),
            line: t.offer.clone(),
            replies: vec![
                pay,
                reply(&t.refuse, Next::Act(Action::AnswerGuide(Choice::Refuse))),
            ],
            detail: String::new(),
        })
    }

    pub(crate) fn answer_guide(&mut self, choice: Choice, events: &mut Vec<Event>) {
        if !self.guide_waiting() {
            return;
        }
        match choice {
            Choice::Refuse => self.guests.tutorial = Tutorial::Off,
            Choice::Accept if self.pay(fee(), events) => {
                self.guests.tutorial = Tutorial::Paid {
                    pages: vec![Lesson::Basics],
                    behind: None,
                };
                events.push(Event::Paid);
                events.push(Event::Dialogue(Topic::Lesson(Lesson::Basics)));
            }
            Choice::Accept => events.push(Event::Dialogue(Topic::GuideOffer)),
        }
    }

    pub fn latest_lesson(&self) -> Option<Topic> {
        let Tutorial::Paid { pages, .. } = &self.guests.tutorial else {
            return None;
        };
        pages.last().copied().map(Topic::Lesson)
    }

    pub(crate) fn guide_lesson(&self, lesson: Lesson) -> Option<Dialogue> {
        let Tutorial::Paid { pages, .. } = &self.guests.tutorial else {
            return None;
        };
        let index = pages.iter().position(|&p| p == lesson)?;
        let t = book();
        let mut replies = vec![reply(&t.leave, Next::Leave)];
        let mut link = |text: &str, other: Lesson| {
            replies.push(reply(
                &text.replace("{topic}", &other.page().title),
                Next::Page(Topic::Lesson(other)),
            ));
        };
        if index > 0 {
            link(&t.previous, pages[index - 1]);
        }
        if let Some(&next) = pages.get(index + 1) {
            link(&t.next, next);
        }
        Some(Dialogue {
            name: t.name.clone(),
            place: t.title.clone(),
            portrait: Portrait::Guide(Some(lesson)),
            line: lesson.page().speech.clone(),
            replies,
            detail: String::new(),
        })
    }

    /// Prefer the last square vacated. Stay off people, loot and usable
    /// features, and never give away a tile that the player cannot see.
    pub fn guide_position(&self) -> Option<GridPos> {
        let behind = match &self.guests.tutorial {
            Tutorial::Offer if self.at_camp() => None,
            Tutorial::Paid { pages, behind } if pages.last() != Some(&Lesson::Home) => *behind,
            _ => return None,
        };
        if self.over.is_some() {
            return None;
        }
        let here = self.player().pos;
        let walkers = self.camp_walkers();
        let ghost = self.whisperer_in_view();
        let fighter = self.fighter_position();
        let neighbours = [
            Dir8::SE,
            Dir8::SW,
            Dir8::E,
            Dir8::W,
            Dir8::NE,
            Dir8::NW,
            Dir8::N,
            Dir8::S,
        ];
        behind
            .into_iter()
            .chain(neighbours.map(|d| {
                let (x, y) = d.delta();
                here.offset(x, y)
            }))
            .find(|&p| {
                p != here
                    && p.is_adjacent(here)
                    && self.is_passable(p)
                    && self.is_visible(p)
                    && self.camp_edge(here, p)
                    && !self.covered(p)
                    && self.actor_at(p).is_none()
                    && ghost != Some(p)
                    && fighter != Some(p)
                    && !walkers.iter().any(|w| w.pos == p)
                    && self
                        .current_level()
                        .cell(p.x, p.y)
                        .is_some_and(|c| !c.has_entities())
            })
    }

    pub(crate) fn tutorial_settle(
        &mut self,
        before: GridPos,
        action: Action,
        events: &mut Vec<Event>,
    ) {
        use Lesson::*;
        let here = self.player().pos;
        let Tutorial::Paid { pages, behind } = &mut self.guests.tutorial else {
            return;
        };
        if pages.last() == Some(&Home) || self.over.is_some() {
            return;
        }
        if here != before {
            *behind = before.is_adjacent(here).then_some(before);
        }
        if self.panic_left > 0
            || self.task.is_some()
            || events.iter().any(|e| {
                matches!(
                    e,
                    Event::Dialogue(_)
                        | Event::Trade(_)
                        | Event::Parley
                        | Event::Ending
                        | Event::Retiring
                        | Event::ContainerOpened(_)
                )
            })
        {
            return;
        }
        let Tutorial::Paid { pages, .. } = &self.guests.tutorial else {
            return;
        };
        let lesson = if self.at_camp() {
            if pages.contains(&Moor) {
                Home
            } else if self.camp_plot(here).is_none() {
                Camp
            } else {
                return;
            }
        } else if !pages.contains(&Moor) {
            Moor
        } else if !pages.contains(&Fight)
            && (self.fight_on || events.iter().any(|e| matches!(e, Event::Attack(_))))
        {
            Fight
        } else if here.level == 0 {
            if pages.contains(&Crypt) {
                Return
            } else if !pages.contains(&Entrance)
                && self
                    .mounds()
                    .iter()
                    .any(|(p, _)| p.distance(here) <= 2 && self.is_visible(*p))
            {
                Entrance
            } else {
                return;
            }
        } else if !pages.contains(&Crypt) {
            Crypt
        } else if matches!(action, Action::Search | Action::Listen) || here != before {
            Loot
        } else {
            return;
        };
        if !pages.contains(&lesson) {
            if let Tutorial::Paid { pages, .. } = &mut self.guests.tutorial {
                pages.push(lesson);
            }
            self.stop_travel(events);
            events.push(Event::Dialogue(Topic::Lesson(lesson)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{region::Region, Background};
    use Lesson::*;

    fn start(silver: u32) -> World {
        let b = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", b.character(), Some(b));
        w.region = Some(Region::new(7));
        w.start_at_camp(silver);
        w
    }

    #[test]
    fn invitation_is_optional_costs_ten_once_and_replays() {
        let mut w = start(30);
        let page = w.dialogue(&Topic::GuideOffer).unwrap();
        assert_eq!(page.replies.len(), 2);
        let mut replay = crate::save::Replay::new(&w);
        let time = w.turn();
        let pos = w.guide_position().unwrap();
        assert!(pos.is_adjacent(w.player().pos) && w.is_passable(pos));
        let answer = Action::AnswerGuide(Choice::Accept);
        for _ in 0..2 {
            replay.actions.push(answer);
            w.perform(answer);
        }
        assert_eq!(w.turn(), time);
        assert_eq!(w.funds(), 200);
        assert_eq!(w.latest_lesson(), Some(Topic::Lesson(Basics)));
        assert_eq!(w, replay.run());
        let mut refused = start(30);
        refused.perform(Action::AnswerGuide(Choice::Refuse));
        refused.perform(answer);
        assert_eq!(refused.funds(), 300);
        assert!(refused.guide_position().is_none() && refused.latest_lesson().is_none());
        let mut poor = start(9);
        assert_eq!(
            poor.guide_offer().unwrap().replies[0].next,
            Next::Unavailable
        );
        poor.perform(answer);
        assert!(poor.guide_waiting());
        assert_eq!(poor.funds(), 90);
    }

    #[test]
    fn lessons_follow_the_looter_and_end_at_home() {
        let mut w = start(30);
        w.perform(Action::AnswerGuide(Choice::Accept));
        for _ in 0..2 {
            w.perform(Action::Move(Dir8::S));
        }
        assert_eq!(w.latest_lesson(), Some(Topic::Lesson(Camp)));
        assert!(w.guide_lesson(Crypt).is_none());
        w.player_mut().pos = w.camp.gate.unwrap();
        w.perform(Action::TakeWay(0));
        assert_eq!(w.latest_lesson(), Some(Topic::Lesson(Moor)));
        let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        assert!(w.guide_position().is_some());
        w.player_mut().pos = GridPos::new(0, 10, 14);
        w.refresh_sight();
        w.perform(Action::Move(Dir8::N));
        assert_eq!(w.latest_lesson(), Some(Topic::Lesson(Crypt)));
        let listen = w.perform(Action::Listen);
        assert!(listen.contains(&Event::Dialogue(Topic::Lesson(Loot))));
        assert!(!w
            .perform(Action::Listen)
            .contains(&Event::Dialogue(Topic::Lesson(Loot))));
        w.perform(Action::TakeStair);
        assert_eq!(w.latest_lesson(), Some(Topic::Lesson(Return)));
        w.player_mut().pos = w.camp.trailhead.unwrap();
        w.perform(Action::TakeWay(0));
        assert_eq!(w.latest_lesson(), Some(Topic::Lesson(Home)));
        assert!(w.guide_position().is_none());
        assert!(w.guide_lesson(Basics).is_some());
        w.perform(Action::TakeWay(0));
        assert!(w.guide_position().is_none());
        for lesson in [
            Basics, Camp, Moor, Entrance, Crypt, Loot, Fight, Return, Home,
        ] {
            let page = lesson.page();
            assert!(!page.speech.contains('['));
            assert!(page
                .controls
                .iter()
                .all(|(k, s)| !k.is_empty() && !s.is_empty()));
        }
    }
}
