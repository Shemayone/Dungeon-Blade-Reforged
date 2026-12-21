//! A paid guide for one trip. Like a passing burglar he yields the road,
//! so he cannot block the flap, trip a snare or take a turn in combat.
use crate::dialogue::{Dialogue, Next, Portrait, Reply, Topic};
use crate::{Action, Dir8, Event, GridPos, World};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Choice {
    Accept,
    Refuse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Advice {
    Welcome,
    Magic,
    People,
    Spells,
    Risks,
    Supplies,
    Healing,
    Buyers,
    Companions,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AdviceText {
    welcome: String,
    magic: String,
    people: String,
    spells: String,
    supplies: String,
    healing: String,
    buyers: String,
    companions: String,
    more_magic: String,
    ask_magic: String,
    ask_people: String,
    ask_spells: String,
    ask_supplies: String,
    ask_healing: String,
    ask_buyers: String,
    ask_companions: String,
    ask_more_magic: String,
    review: String,
    back: String,
    goodbye: String,
    settled: String,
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
    in_tent: String,
    elsewhere: String,
    accept: String,
    refuse: String,
    short: String,
    leave: String,
    previous: String,
    next: String,
    lessons: BTreeMap<Lesson, Page>,
    advice: AdviceText,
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
            Choice::Refuse => {
                self.guests.tutorial = Tutorial::Off;
                events.push(Event::Message(book().advice.settled.clone()));
            }
            Choice::Accept if self.pay(fee(), events) => {
                self.guests.tutorial = Tutorial::Paid {
                    pages: vec![Lesson::Basics],
                    behind: self.guide_position(),
                };
                events.push(Event::Paid);
                events.push(Event::Dialogue(Topic::Lesson(Lesson::Basics)));
            }
            Choice::Accept => events.push(Event::Dialogue(Topic::GuideOffer)),
        }
    }

    /// There is no charge for a chat. While guiding he stays at the
    /// looter's side, otherwise the alehouse is his usual haunt.
    pub(crate) fn advice_page(&self, page: Advice) -> Option<Dialogue> {
        use Advice::*;
        if !self.at_camp()
            || self.guide_waiting()
            || !self
                .guide_position()
                .or_else(|| self.radnar_at_alehouse())
                .is_some_and(|p| self.beside(p))
        {
            return None;
        }
        let t = book();
        let a = &t.advice;
        let ask = |words: &str, topic| reply(words, Next::Page(Topic::Advice(topic)));
        let mut replies = Vec::new();
        let line = match page {
            Welcome => {
                replies.push(ask(&a.ask_magic, Magic));
                replies.push(ask(&a.ask_people, People));
                if let Some(lesson) = self.latest_lesson() {
                    replies.push(reply(&a.review, Next::Page(lesson)));
                }
                &a.welcome
            }
            Magic => {
                replies.push(ask(&a.ask_spells, Spells));
                replies.push(ask(&a.ask_more_magic, Risks));
                &a.magic
            }
            People => {
                replies.push(ask(&a.ask_supplies, Supplies));
                replies.push(ask(&a.ask_healing, Healing));
                replies.push(ask(&a.ask_buyers, Buyers));
                replies.push(ask(&a.ask_companions, Companions));
                &a.people
            }
            Spells => &a.spells,
            Risks => &a.more_magic,
            Supplies => &a.supplies,
            Healing => &a.healing,
            Buyers => &a.buyers,
            Companions => &a.companions,
        };
        let back = match page {
            Welcome => None,
            Magic | People => Some(Welcome),
            Spells | Risks => Some(Magic),
            _ => Some(People),
        };
        if let Some(parent) = back {
            replies.push(ask(&a.back, parent));
        }
        replies.push(reply(&a.goodbye, Next::Leave));
        Some(Dialogue {
            name: t.name.clone(),
            place: t.title.clone(),
            portrait: Portrait::Guide(None),
            line: line.clone(),
            replies,
            detail: String::new(),
        })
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
            line: lesson.page().speech.replace(
                "{way}",
                if self.camp_bed == Some(self.player().pos) {
                    &t.in_tent
                } else {
                    &t.elsewhere
                },
            ),
            replies,
            detail: String::new(),
        })
    }

    /// The walk and the travelling companion yield to the same people,
    /// loose goods and usable features.
    fn guide_clear(&self) -> impl Fn(GridPos) -> bool + '_ {
        let walkers = self.walkers();
        let ghost = self.whisperer_in_view();
        let fighter = self.fighter_position();
        move |p| {
            self.is_passable(p)
                && self.is_visible(p)
                && !self.covered(p)
                && self.actor_at(p).is_none()
                && ghost != Some(p)
                && fighter != Some(p)
                && !walkers.iter().any(|w| w.pos == p)
                && self
                    .current_level()
                    .cell(p.x, p.y)
                    .is_some_and(|c| !c.has_entities())
        }
    }

    /// A short walk from a visible lane to speaking distance. Search
    /// outwards so the reverse path naturally stops at the tent flap.
    /// Keep to the central nine by five cells even at the closest zoom.
    pub fn guide_route(&self) -> Vec<GridPos> {
        if !self.guide_waiting() {
            return Vec::new();
        }
        self.guide_path(self.player().pos, None)
    }

    /// Retarget a walk in progress without changing the square where the
    /// guide will stand after payment. Restart only if he cannot rejoin.
    pub fn guide_route_from(&self, from: GridPos) -> Vec<GridPos> {
        let route = self.guide_route();
        let Some(&landing) = route.last() else {
            return route;
        };
        if let Some(i) = route.iter().position(|&p| p == from) {
            return route[i..].to_vec();
        }
        let resumed = self.guide_path(landing, Some(from));
        if resumed.is_empty() {
            route
        } else {
            resumed
        }
    }

    /// The initial search ends one step short of the player. A later
    /// search reaches the landing directly, allowing an extra cell around
    /// the edges for a player who has just moved and a detour around them.
    fn guide_path(&self, destination: GridPos, from: Option<GridPos>) -> Vec<GridPos> {
        let here = self.player().pos;
        let clear = self.guide_clear();
        let mut queue = VecDeque::from([(destination, 0)]);
        let mut toward = HashMap::from([(destination, destination)]);
        let mut start = from.unwrap_or(destination);
        let margin = i32::from(from.is_some());
        let score = |p: GridPos| (p.distance(here), self.camp_tile(p) == Some(','));
        while let Some((at, steps)) = queue.pop_front() {
            if from == Some(at) {
                break;
            }
            if from.is_none() && score(at) > score(start) {
                start = at;
            }
            if steps == 6 + 2 * margin {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let p = at.offset(dx, dy);
                if (p.x - here.x).abs() <= 4 + margin
                    && (p.y - here.y).abs() <= 2 + margin
                    && !toward.contains_key(&p)
                    && self.camp_edge(at, p)
                    && clear(p)
                {
                    toward.insert(p, at);
                    queue.push_back((p, steps + 1));
                }
            }
        }
        let mut route = Vec::new();
        while start != destination {
            let Some(&next) = toward.get(&start) else {
                return Vec::new();
            };
            route.push(start);
            start = next;
        }
        if from.is_some() {
            route.push(destination);
        }
        route
    }

    /// Stop where the approach ends. After hiring, prefer the last
    /// square vacated by the looter.
    pub fn guide_position(&self) -> Option<GridPos> {
        let behind = match &self.guests.tutorial {
            Tutorial::Offer => return self.guide_route().last().copied(),
            Tutorial::Paid { pages, behind } if pages.last() != Some(&Lesson::Home) => *behind,
            _ => return None,
        };
        if self.over.is_some() {
            return None;
        }
        let here = self.player().pos;
        let clear = self.guide_clear();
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
            .find(|&p| p != here && p.is_adjacent(here) && self.camp_edge(here, p) && clear(p))
    }

    /// Once the invitation is settled and the guide is off duty, find him
    /// on the market road just east of the alehouse doors.
    pub fn radnar_at_alehouse(&self) -> Option<GridPos> {
        if !self.at_camp() || self.over.is_some() {
            return None;
        }
        match &self.guests.tutorial {
            Tutorial::Off => {}
            Tutorial::Paid { pages, .. } if pages.last() == Some(&Lesson::Home) => {}
            _ => return None,
        }
        let inn = crate::data::data()
            .camp
            .plots
            .iter()
            .find(|p| p.site == crate::settlement::Site::Inn)?;
        let (x, y) = inn.outside();
        let road = GridPos::new(self.player().pos.level, x + inn.plan().span, y + 1);
        let clear = self.guide_clear();
        [(0, 0), (0, -1), (0, 1), (1, 0), (1, -1), (1, 1)]
            .into_iter()
            .map(|(dx, dy)| road.offset(dx, dy))
            .find(|&p| !self.reserved_entrance(p) && clear(p))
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
            if lesson == Home {
                events.push(Event::Message(book().advice.settled.clone()));
            }
            events.push(Event::Dialogue(Topic::Lesson(lesson)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{region::Region, Background, ItemKind, ItemLocation};
    use Lesson::*;

    fn start(silver: u32) -> World {
        let b = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", b.character(), Some(b));
        w.region = Some(Region::new(7));
        w.start_at_camp(silver);
        w
    }

    fn check_approach(w: &World) -> Vec<GridPos> {
        let route = w.guide_route();
        let here = w.player().pos;
        assert!(route.len() >= 2 && !route[0].is_adjacent(here));
        assert_eq!(route.last().copied(), w.guide_position());
        let mut next = here;
        for &p in route.iter().rev() {
            assert_eq!((next.x - p.x).abs() + (next.y - p.y).abs(), 1);
            assert!(w.camp_edge(p, next) && w.is_passable(p));
            assert!(w.is_visible(p) && !w.covered(p));
            assert!(w.actor_at(p).is_none() && w.fighter_position() != Some(p));
            assert!(!w.camp_walkers().iter().any(|walker| walker.pos == p));
            assert!(!w.current_level().cell(p.x, p.y).unwrap().has_entities());
            next = p;
        }
        route
    }

    #[test]
    fn guide_walks_in_from_the_road_and_stays_put_for_the_first_lesson() {
        let mut w = start(30);
        let before = w.clone();
        let route = check_approach(&w);
        let (x, y) = w.camp_plot(w.player().pos).unwrap().outside();
        let outside = GridPos::new(w.player().pos.level, x, y);
        let flap = outside.offset(0, -1);
        assert!(route.len() >= 4);
        assert!(route.ends_with(&[outside, flap]));
        assert_eq!(route, w.guide_route());
        assert_eq!(w.guide_route_from(outside), [outside, flap]);
        assert_eq!(w.guide_route_from(flap), [flap]);
        assert_eq!(w.guide_route_from(w.player().pos), route);
        let nearby = flap.offset(-1, 0);
        assert_eq!(w.guide_route_from(nearby), [nearby, flap]);
        assert_eq!(w, before);
        w.perform(Action::Wait);
        assert_eq!(w.guide_route_from(outside), [outside, flap]);
        let mut moved = w.clone();
        moved.perform(Action::Move(Dir8::S));
        assert_eq!(moved.player().pos, flap);
        let last = outside.offset(1, 0);
        let resumed = moved.guide_route_from(last);
        assert_eq!(resumed.first(), Some(&last));
        assert_eq!(resumed.last().copied(), moved.guide_position());
        w.perform(Action::AnswerGuide(Choice::Accept));
        assert_eq!(w.guide_position(), route.last().copied());
        assert!(w.guide_route().is_empty());
        assert!(w.guide_route_from(outside).is_empty());
    }

    #[test]
    fn a_blocked_flap_defers_the_walk_and_the_guide_can_meet_us_at_the_post() {
        let mut w = start(30);
        let flap = w.guide_position().unwrap();
        w.spawn_item(ItemKind::Dagger, ItemLocation::Ground(flap.offset(0, 1)))
            .unwrap();
        assert_eq!(w.guide_route(), [flap]);
        w.spawn_item(ItemKind::Dagger, ItemLocation::Ground(flap))
            .unwrap();
        assert!(w.guide_waiting() && w.guide_route().is_empty());
        assert!(w.guide_position().is_none());
        w.player_mut().pos = w.camp.gate.unwrap();
        w.refresh_sight();
        let path = check_approach(&w);
        w.spawn_item(ItemKind::Dagger, ItemLocation::Ground(path[0]))
            .unwrap();
        assert!(!check_approach(&w).contains(&path[0]));
        w.perform(Action::AnswerGuide(Choice::Refuse));
        assert!(w.guide_route().is_empty());
    }

    #[test]
    fn camp_advice_is_nearby_free_and_separate_from_the_offer() {
        use Advice::*;
        let mut w = start(0);
        assert!(w.advice_page(Welcome).is_none());
        w.perform(Action::AnswerGuide(Choice::Refuse));
        assert!(w.advice_page(Welcome).is_none());
        let p = w.radnar_at_alehouse().unwrap();
        w.player_mut().pos = p.offset(-1, 0);
        w.refresh_sight();
        let (target, action) = w.default_interaction(p).unwrap();
        let before = w.turn();
        assert!(w
            .interact(target, action)
            .contains(&Event::Dialogue(Topic::Advice(Welcome))));
        for page in [
            Welcome, Magic, People, Spells, Risks, Supplies, Healing, Buyers, Companions,
        ] {
            let d = w.dialogue(&Topic::Advice(page)).unwrap();
            assert!(!d.line.is_empty() && !d.line.contains(['[', '{']));
            assert!(d
                .replies
                .iter()
                .all(|r| matches!(r.next, Next::Leave | Next::Page(Topic::Advice(_)))));
        }
        assert_eq!((w.turn(), w.funds(), w.guide_waiting()), (before, 0, false));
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
    fn the_off_duty_guide_yields_the_road_by_the_alehouse() {
        let mut w = start(30);
        assert!(w.radnar_at_alehouse().is_none());
        let mut paid = w.clone();
        paid.perform(Action::AnswerGuide(Choice::Accept));
        assert!(paid.guide_position().is_some() && paid.radnar_at_alehouse().is_none());
        paid.player_mut().pos = paid.camp.gate.unwrap();
        paid.perform(Action::TakeWay(0));
        assert!(!paid.at_camp() && paid.radnar_at_alehouse().is_none());
        paid.perform(Action::TakeWay(0));
        assert_eq!(paid.latest_lesson(), Some(Topic::Lesson(Home)));

        w.perform(Action::AnswerGuide(Choice::Refuse));
        let road = w.radnar_at_alehouse().unwrap();
        assert_eq!(paid.radnar_at_alehouse(), Some(road));
        assert!(paid.guide_position().is_none() && w.guide_position().is_none());
        assert_eq!(w.camp_tile(road), Some(','));
        assert!(!w.reserved_entrance(road) && !w.covered(road));
        assert!(w.route_to(road.x, road.y).is_some());
        w.player_mut().pos = road;
        w.refresh_sight();
        let beside = w.radnar_at_alehouse().unwrap();
        assert_ne!(beside, road);
        assert!(w.beside(beside));
        w.spawn_item(ItemKind::Dagger, ItemLocation::Ground(beside))
            .unwrap();
        let clear = w.radnar_at_alehouse().unwrap();
        assert!(clear != road && clear != beside && w.beside(clear));
        assert!(!w.camp_walkers().iter().any(|walker| walker.pos == clear));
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
