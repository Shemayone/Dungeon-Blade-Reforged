//! Ratings are raised by people, for silver. Each trainer teaches a few
//! things and only so far; past that somebody better has to be found.
//! One skill and one attribute a visit to camp, whoever teaches them, and
//! a school of magic counts as the skill.
//!
//! Who teaches what, to where and for how much is `data/trainers.ron`,
//! what they say `data/text/trainers.ron`.
use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::camp::{Rating, Trader};
use crate::conversations::{Speaker, Subject};
use crate::dialogue::{Dialogue, Next, Portrait, Reply, Topic};
use crate::maze::MAZE;
use crate::rules::MAX_RATING;
use crate::talk::{If, Who};
use crate::{Action, Deal, Event, World};

/// Who gives a lesson: somebody with talk of their own (`talk.rs`), or a
/// trader who only has the common page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Teacher {
    People(Who),
    Stall(Trader),
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
enum Unlock {
    Is(If),
    /// So many times has a looter come into this camp.
    Visits(u32),
    /// The looter has been in the maze below the crypts.
    SeenTheMaze,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lessons {
    teaches: Vec<Rating>,
    #[serde(default)]
    master: bool,
    #[serde(default)]
    when: Option<Unlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Trainer {
    id: String,
    who: Teacher,
    lessons: Vec<Lessons>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Limits {
    skill: u8,
    attribute: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    skill: [u32; 5],
    attribute: [u32; 5],
    ordinary: Limits,
    field_lesson: u32,
    legend: u32,
    trainers: Vec<Trainer>,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/trainers.ron")).expect("data/trainers.ron")
});

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lines {
    offer: String,
    taught: String,
    done: String,
    #[serde(default)]
    not_yet: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    ask: String,
    row: String,
    full: String,
    back: String,
    funds: String,
    limits: String,
    skill_used: String,
    attribute_used: String,
    short: String,
    field_lesson: String,
    legend: String,
    learned: String,
    refused: String,
    field_note: String,
    people: BTreeMap<String, Lines>,
}

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    let source = crate::text::fill(include_str!("../../../data/text/trainers.ron"));
    ron::from_str(&source).expect("data/text/trainers.ron")
});

/// What the looter's lessons depend on besides the camp's own record.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Training {
    /// A legend was made at the alehouse: the next lesson is cheaper.
    pub(crate) legend: bool,
    /// This looter has been in the maze.
    pub(crate) maze: bool,
}

fn trainer(who: Teacher) -> Option<&'static Trainer> {
    RULES.trainers.iter().find(|t| t.who == who)
}

fn limit(rating: Rating, master: bool) -> u8 {
    match rating {
        _ if master => MAX_RATING,
        Rating::Attribute(_) => RULES.ordinary.attribute,
        Rating::Skill(_) | Rating::School(_) => RULES.ordinary.skill,
    }
}

impl Lessons {
    /// What is taught, and the attributes under it.
    fn ratings(&self) -> impl Iterator<Item = Rating> + '_ {
        let under = self.teaches.iter().filter_map(|r| match r {
            Rating::Skill(s) => Some(Rating::Attribute(s.attribute())),
            Rating::School(s) => Some(Rating::Attribute(s.attribute())),
            Rating::Attribute(_) => None,
        });
        self.teaches.iter().copied().chain(under)
    }
}

/// Everybody who ever teaches a thing, with how far, nearest limit first.
pub(crate) fn who_teaches(rating: Rating) -> Vec<(String, u8)> {
    let mut out: Vec<(String, u8)> = RULES
        .trainers
        .iter()
        .flat_map(|t| t.lessons.iter().map(move |l| (t, l)))
        .filter(|(_, l)| l.ratings().any(|r| r == rating))
        .map(|(t, l)| (name(t.who), limit(rating, l.master)))
        .collect();
    out.sort_by_key(|(_, to)| *to);
    out
}

/// Whoever teaches a thing, for somebody who has to walk up to them.
pub(crate) fn teachers(rating: Rating) -> impl Iterator<Item = Teacher> {
    RULES
        .trainers
        .iter()
        .filter(move |t| t.lessons.iter().any(|l| l.ratings().any(|r| r == rating)))
        .map(|t| t.who)
}

/// The name a trainer goes by, for the encyclopedia.
fn name(who: Teacher) -> String {
    let term = |k| crate::text::text().term(k).to_string();
    let trader = match who {
        Teacher::Stall(t) => Some(t),
        Teacher::People(w) => w.trader(),
    };
    match (who, trader) {
        (Teacher::People(Who::Sorceress), _) => term("sorceress"),
        (_, Some(t)) => t.name().to_string(),
        (Teacher::People(w), None) => term(match w {
            Who::Fighter => "fighter",
            Who::Lover => "lover",
            Who::Guide => "guide",
            Who::Elder => "hollow_elder",
            Who::King => "court_king",
            Who::Lighter => "hollow_boy",
            Who::Chamberlain => "chamberlain",
            Who::Hob => "hob",
            Who::Corm => "corm",
            Who::Sele => "sele",
            other => unreachable!("{other:?} teaches nothing"),
        }),
        (Teacher::Stall(_), None) => unreachable!("a stall has a trader"),
    }
}

/// One line of the encyclopedia's table of prices: the step, and what a
/// skill and an attribute cost.
pub fn prices() -> impl Iterator<Item = (u8, u32, u32)> {
    (2..)
        .zip(RULES.skill)
        .zip(RULES.attribute)
        .map(|((to, s), a)| (to, s, a))
}

impl Rating {
    pub fn name(self) -> &'static str {
        match self {
            Self::Attribute(a) => a.name(),
            Self::Skill(s) => s.name(),
            Self::School(s) => s.name(),
        }
    }
}

impl World {
    pub fn rating(&self, rating: Rating) -> u8 {
        let c = &self.player().character;
        match rating {
            Rating::Attribute(a) => c.attribute(a),
            Rating::Skill(s) => c.skill(s),
            Rating::School(s) => self.school_rating(s),
        }
    }

    /// What the next step of a rating costs, in tenths of silver, with
    /// what was learned in the field and a legend counted. `None` at the
    /// top.
    pub fn tuition(&self, rating: Rating) -> Option<u32> {
        let now = self.rating(rating);
        let steps = match rating {
            Rating::Attribute(_) => &RULES.attribute,
            Rating::Skill(_) | Rating::School(_) => &RULES.skill,
        };
        // The first price is for the step from 1 to 2.
        let mut price = *steps.get(usize::from(now.max(1)) - 1)?;
        if self.field_lesson(rating) {
            price -= price * RULES.field_lesson / 100;
        }
        if self.training.legend {
            price -= price * RULES.legend / 100;
        }
        Some(price * 10)
    }

    /// Whether the field has taught the looter something about this.
    fn field_lesson(&self, rating: Rating) -> bool {
        matches!(rating, Rating::Skill(s) if self.camp.lessons.contains(&s))
    }

    /// Under the hill nobody takes the fence's chit.
    fn lesson_funds(&self) -> u32 {
        if self.at_camp() {
            self.funds()
        } else {
            self.purse()
        }
    }

    fn lesson_used(&self, rating: Rating) -> bool {
        match rating {
            Rating::Attribute(_) => self.camp.raised_attribute,
            Rating::Skill(_) | Rating::School(_) => self.camp.raised_skill,
        }
    }

    fn unlocked(&self, who: Teacher, lessons: &Lessons) -> bool {
        match &lessons.when {
            None => true,
            Some(Unlock::Is(c)) => match who {
                Teacher::People(w) => self.condition(w, c),
                Teacher::Stall(_) => false,
            },
            Some(Unlock::Visits(n)) => self.camp.visit >= *n,
            Some(Unlock::SeenTheMaze) => self.training.maze,
        }
    }

    /// What somebody will teach the looter now, and how far: skills and
    /// schools first, then what lies under them.
    fn curriculum(&self, t: &Trainer) -> Vec<(Rating, u8)> {
        let mut out: Vec<(Rating, u8)> = Vec::new();
        for l in t.lessons.iter().filter(|l| self.unlocked(t.who, l)) {
            for r in l.ratings() {
                let to = limit(r, l.master);
                match out.iter_mut().find(|(known, _)| *known == r) {
                    Some((_, most)) => *most = to.max(*most),
                    None => out.push((r, to)),
                }
            }
        }
        out.sort_by_key(|(r, _)| matches!(r, Rating::Attribute(_)));
        out
    }

    fn within_lesson(&self, who: Teacher) -> bool {
        let trader = match who {
            Teacher::People(w) => w.trader(),
            Teacher::Stall(t) => Some(t),
        };
        // Whoever will not deal with the marked will not teach them.
        if trader.is_some_and(|t| self.mark_bar(t, Deal::Speak(0)).is_some()) {
            return false;
        }
        match who {
            Teacher::People(w) => self.within_talk(w),
            Teacher::Stall(t) => {
                self.death().is_none() && self.among_people() && self.person_in_reach(t)
            }
        }
    }

    /// The looter's question on a trainer's first page.
    pub(crate) fn lesson_reply(&self, who: Teacher) -> Option<Reply> {
        let t = trainer(who).filter(|_| self.within_lesson(who))?;
        let speaks = !WORDS.people[&t.id].not_yet.is_empty() || !self.curriculum(t).is_empty();
        speaks.then(|| Reply {
            words: WORDS.ask.clone(),
            check: None,
            next: Next::Page(Topic::Lessons(who, None)),
        })
    }

    /// What a trainer teaches, with its price, or how a lesson went.
    pub(crate) fn lessons_page(&self, who: Teacher, taught: Option<Rating>) -> Option<Dialogue> {
        let t = trainer(who).filter(|_| self.within_lesson(who))?;
        let (w, lines) = (&*WORDS, &WORDS.people[&t.id]);
        let (name, place, portrait) = match who {
            Teacher::People(p) => self.speaker(p),
            Teacher::Stall(s) => {
                let person = s.person();
                (
                    person.name.clone(),
                    person.place.clone(),
                    Portrait::Trader(s),
                )
            }
        };
        let plain = |words: &str, next| Reply {
            words: words.into(),
            check: None,
            next,
        };
        let funds = self.lesson_funds();
        let lessons = self.curriculum(t);
        let mut replies = Vec::new();
        let mut notes = Vec::new();
        let mut short = false;
        for &(rating, to) in &lessons {
            let now = self.rating(rating);
            let Some(price) = self.tuition(rating).filter(|_| now < to) else {
                let words = w
                    .full
                    .replace("{what}", rating.name())
                    .replace("{now}", &now.to_string())
                    .replace("{name}", &name);
                replies.push(plain(&words, Next::Unavailable));
                continue;
            };
            let words = w
                .row
                .replace("{what}", rating.name())
                .replace("{now}", &now.to_string())
                .replace("{next}", &(now + 1).to_string())
                .replace("{price}", &crate::camp::silver(price));
            let used = self.lesson_used(rating);
            short |= !used && price > funds;
            if self.field_lesson(rating) && !used {
                notes.push(w.field_lesson.replace("{what}", rating.name()));
            }
            let next = if used || price > funds {
                Next::Unavailable
            } else {
                Next::Act(Action::Learn(who, rating))
            };
            replies.push(plain(&words, next));
        }
        let finished = lessons
            .iter()
            .filter(|(r, _)| !matches!(r, Rating::Attribute(_)))
            .all(|(r, to)| self.rating(*r) >= *to);
        // There may be more to come from them than there is today.
        let more = !lines.not_yet.is_empty() && t.lessons.iter().any(|l| !self.unlocked(who, l));
        let line = match taught {
            Some(_) => &lines.taught,
            None if lessons.is_empty() || finished && more => &lines.not_yet,
            None if finished => &lines.done,
            None => &lines.offer,
        };
        let mut detail = vec![
            w.funds.replace("{silver}", &crate::camp::silver(funds)),
            w.limits.clone(),
        ];
        if self.camp.raised_skill {
            detail.push(w.skill_used.clone());
        }
        if self.camp.raised_attribute {
            detail.push(w.attribute_used.clone());
        }
        if short {
            detail.push(w.short.clone());
        }
        if self.training.legend {
            detail.push(w.legend.clone());
        }
        detail.extend(notes);
        if lessons.is_empty() {
            detail.clear();
        }
        let (first, leave) = match who {
            Teacher::People(p) => (self.first_page(p), self.parting(p)),
            Teacher::Stall(s) => (
                Topic::Visit(Speaker::Trader(s), Subject::More),
                plain(&crate::leads::text().leave, Next::Leave),
            ),
        };
        replies.push(plain(&w.back, Next::Page(first)));
        replies.push(leave);
        Some(Dialogue {
            name,
            place,
            portrait,
            line: line.clone(),
            replies,
            detail: detail.join(" "),
        })
    }

    /// A lesson paid for and learned.
    pub(crate) fn learn(&mut self, who: Teacher, rating: Rating, events: &mut Vec<Event>) -> u32 {
        let price = trainer(who)
            .filter(|_| self.within_lesson(who) && !self.lesson_used(rating))
            .and_then(|t| {
                let (_, to) = *self.curriculum(t).iter().find(|(r, _)| *r == rating)?;
                self.tuition(rating)
                    .filter(|p| self.rating(rating) < to && *p <= self.lesson_funds())
            });
        let Some(price) = price else {
            events.push(Event::Message(WORDS.refused.clone()));
            return 0;
        };
        self.pay(price, events);
        self.raise(rating);
        if who == Teacher::People(Who::Fighter) {
            self.fighter_knows();
        }
        events.push(Event::Paid);
        events.push(Event::Advanced);
        let name = match who {
            Teacher::People(p) => self.speaker(p).0,
            Teacher::Stall(s) => s.name().to_string(),
        };
        events.push(Event::Message(
            WORDS
                .learned
                .replace("{what}", rating.name())
                .replace("{now}", &self.rating(rating).to_string())
                .replace("{name}", &name)
                .replace("{price}", &crate::camp::silver(price)),
        ));
        events.push(Event::Dialogue(Topic::Lessons(who, Some(rating))));
        (crate::data::data().camp.deal_turns * 100) as u32
    }

    /// One step up, which uses the visit's lesson of its kind and
    /// whatever made it cheaper.
    fn raise(&mut self, rating: Rating) {
        match rating {
            Rating::Attribute(a) => {
                self.player_mut().character.raise_attribute(a);
                self.camp.raised_attribute = true;
            }
            Rating::Skill(s) => {
                self.player_mut().character.raise_skill(s);
                self.camp.raised_skill = true;
                self.camp.lessons.retain(|l| *l != s);
            }
            Rating::School(s) => {
                self.raise_school(s);
                self.camp.raised_skill = true;
            }
        }
        self.training.legend = false;
    }

    /// A critical success in the field leaves a lesson on the skill.
    pub(crate) fn learn_from(&mut self, events: &[Event]) -> Vec<Event> {
        let mut out = Vec::new();
        if self.at_camp() {
            return out;
        }
        if self.player().pos.level == MAZE && !self.districts.is_empty() {
            self.training.maze = true;
        }
        for event in events {
            let Event::Check(result) = event else {
                continue;
            };
            if result.critical {
                self.learned_in_the_field(result.skill, &mut out);
            }
        }
        out
    }

    /// The next step in a skill costs less, once.
    pub(crate) fn learned_in_the_field(&mut self, skill: crate::Skill, events: &mut Vec<Event>) {
        if self.camp.lessons.contains(&skill) {
            return;
        }
        self.camp.lessons.push(skill);
        events.push(Event::Message(
            WORDS
                .field_note
                .replace("{what}", skill.name())
                .replace("{percent}", &RULES.field_lesson.to_string()),
        ));
    }

    /// Before version 82 silver spent at the alehouse bought points, a
    /// hundred for one. What had not been used comes back as silver, held
    /// by the fence.
    pub(crate) fn redeem_points(&mut self) {
        let camp = &mut self.camp;
        let silver = std::mem::take(&mut camp.old_points) * 100 + std::mem::take(&mut camp.old_fun);
        camp.banked += silver * 10;
        self.training.maze = !self.districts.is_empty()
            && self.levels.get(MAZE).is_some_and(|l| {
                (0..l.height).any(|y| (0..l.width).any(|x| l.is_remembered(x, y)))
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{Attribute, Skill};
    use crate::save::Replay;
    use crate::spells::School;
    use crate::{Background, Dir8, GridPos, Interaction, InteractionTarget};

    const MELEE: Rating = Rating::Skill(Skill::Melee);
    const VARASHI: Teacher = Teacher::People(Who::Fighter);
    const KEEPER: Teacher = Teacher::Stall(Trader::Keeper);

    fn camp(silver: u32) -> World {
        let b = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", b.character(), Some(b));
        w.start_at_camp(0);
        w.camp.banked = silver * 10;
        w
    }

    fn by(w: &mut World, p: GridPos) {
        let at = Dir8::ALL
            .map(|d| p.offset(d.delta().0, d.delta().1))
            .into_iter()
            .find(|&at| w.is_passable(at) && w.camp_edge(at, p) && w.actor_at(at).is_none())
            .unwrap();
        w.player_mut().pos = at;
        w.refresh_sight();
    }

    fn by_trader(w: &mut World, t: Trader) {
        let (id, _) = w.camp_folk().find(|(_, who)| *who == t).unwrap();
        by(w, w.structure(id).pos);
    }

    fn by_varashi(w: &mut World) {
        by(w, w.fighter_position().unwrap());
    }

    /// The lessons that can be taken now.
    fn live(w: &World, who: Teacher) -> Vec<Rating> {
        w.lessons_page(who, None)
            .unwrap()
            .replies
            .iter()
            .filter_map(|r| match r.next {
                Next::Act(Action::Learn(_, rating)) => Some(rating),
                _ => None,
            })
            .collect()
    }

    fn next_visit(w: &mut World) {
        w.travel(&mut Vec::new());
        w.travel(&mut Vec::new());
    }

    #[test]
    fn everybody_has_their_lines_and_a_page_that_fits() {
        for t in &RULES.trainers {
            let lines = WORDS
                .people
                .get(&t.id)
                .unwrap_or_else(|| panic!("{}", t.id));
            for s in [&lines.offer, &lines.taught, &lines.done] {
                assert!(!s.is_empty() && s.chars().count() <= 400, "{}: {s}", t.id);
            }
            let locked = t.lessons.iter().any(|l| l.when.is_some());
            assert_eq!(locked, !lines.not_yet.is_empty(), "{}", t.id);
            let mut all: Vec<Rating> = t.lessons.iter().flat_map(|l| l.ratings()).collect();
            all.sort_by_key(|r| r.name());
            all.dedup();
            // Two more lead back and out.
            assert!(all.len() <= 7, "{} teaches too much", t.id);
            assert!(!name(t.who).is_empty());
        }
        assert_eq!(WORDS.people.len(), RULES.trainers.len());
    }

    #[test]
    fn every_rating_has_somebody_to_begin_with_and_somebody_better() {
        let skills = Skill::ALL.into_iter().map(Rating::Skill);
        let schools = School::ALL.into_iter().map(Rating::School);
        for r in skills.chain(schools) {
            let who = who_teaches(r);
            assert_eq!(who[0].1, 3, "{}", r.name());
            // The master of these two is dead.
            let dead = matches!(r, Rating::Skill(Skill::Melee | Skill::Dodge));
            assert_eq!(
                who.last().unwrap().1,
                if dead { 3 } else { 6 },
                "{}",
                r.name()
            );
        }
        for a in Attribute::ALL {
            let who = who_teaches(Rating::Attribute(a));
            assert_eq!((who[0].1, who.last().unwrap().1), (4, 6), "{}", a.name());
        }
    }

    #[test]
    fn varashi_teaches_melee_to_three_for_silver_once_a_visit() {
        let mut w = camp(1000);
        let lesson = Action::Learn(VARASHI, MELEE);
        w.perform(lesson);
        assert_eq!(w.funds(), 10_000, "nobody teaches across the camp");
        let p = w.fighter_position().unwrap();
        by(&mut w, p);
        assert_eq!(
            w.default_interaction(p),
            Some((InteractionTarget::Walker(p), Interaction::Talk))
        );
        let page = w.fighter_page().unwrap();
        assert!(page
            .replies
            .iter()
            .any(|r| r.next == Next::Page(Topic::Lessons(VARASHI, None))));
        w.player_mut().character = crate::rules::Character::default();
        assert_eq!(w.rating(MELEE), 1);
        let events = w.perform(lesson);
        assert!(events.contains(&Event::Advanced));
        assert!(events.contains(&Event::Dialogue(Topic::Lessons(VARASHI, Some(MELEE)))));
        assert_eq!((w.rating(MELEE), w.funds()), (2, 9000));
        // The other skill is the same lesson; an attribute is not.
        assert!(!w.perform(lesson).contains(&Event::Advanced));
        by_varashi(&mut w);
        let agility = Rating::Attribute(Attribute::Agility);
        assert_eq!(
            live(&w, VARASHI),
            [Rating::Attribute(Attribute::Strength), agility]
        );
        w.perform(Action::Learn(VARASHI, agility));
        assert_eq!((w.rating(agility), w.funds()), (3, 7000));
        by_varashi(&mut w);
        assert!(live(&w, VARASHI).is_empty());
        next_visit(&mut w);
        by_varashi(&mut w);
        w.perform(lesson);
        assert_eq!((w.rating(MELEE), w.funds()), (3, 4500));
        // Three is as far as she goes.
        next_visit(&mut w);
        by_varashi(&mut w);
        w.camp.banked = 100_000;
        assert!(!live(&w, VARASHI).contains(&MELEE));
        assert!(!w.perform(lesson).contains(&Event::Advanced));
        assert_eq!(w.rating(MELEE), 3);
    }

    #[test]
    fn a_lesson_needs_the_whole_price_and_a_lesson_of_the_field_takes_a_quarter_off() {
        let mut w = camp(100);
        let guts = Rating::Skill(Skill::Guts);
        w.player_mut().character = crate::rules::Character::default();
        by_trader(&mut w, Trader::Keeper);
        assert_eq!(w.tuition(guts), Some(1000));
        w.camp.banked = 990;
        assert!(live(&w, KEEPER).is_empty());
        assert!(!w
            .perform(Action::Learn(KEEPER, guts))
            .contains(&Event::Paid));
        assert_eq!(w.camp.banked, 990);

        let roll = crate::check::resolve(
            &w.player().character.clone(),
            Skill::Guts,
            crate::Difficulty::Hard,
            Vec::new(),
            (6, 6),
        );
        let critical = [Event::Check(roll)];
        assert!(w.learn_from(&critical).is_empty(), "not in camp");
        w.travel(&mut Vec::new());
        assert_eq!(w.learn_from(&critical).len(), 1);
        assert!(w.learn_from(&critical).is_empty(), "one lesson a skill");
        w.travel(&mut Vec::new());
        by_trader(&mut w, Trader::Keeper);
        assert_eq!(w.tuition(guts), Some(750));
        // A legend halves whatever is learned next, and only that.
        w.training.legend = true;
        assert_eq!(w.tuition(guts), Some(380));
        assert_eq!(
            w.tuition(Rating::Attribute(Attribute::Willpower)),
            Some(1000)
        );
        w.perform(Action::Learn(KEEPER, guts));
        assert_eq!((w.rating(guts), w.funds()), (2, 990 - 380));
        assert!(w.camp.lessons.is_empty() && !w.training.legend);
        assert_eq!(w.tuition(guts), Some(2500));
    }

    #[test]
    fn a_master_waits_for_what_opens_them() {
        let mut w = camp(5000);
        let smith = Teacher::People(Who::Smith);
        by_trader(&mut w, Trader::Smith);
        let page = w.lessons_page(smith, None).unwrap();
        assert_eq!(page.line, WORDS.people["smith"].not_yet);
        assert!(live(&w, smith).is_empty());

        let diggers = Teacher::People(Who::Diggers);
        let toil = Rating::Skill(Skill::Toil);
        by_trader(&mut w, Trader::Diggers);
        assert!(!live(&w, diggers).contains(&toil));
        w.training.maze = true;
        assert!(live(&w, diggers).contains(&toil));

        let clerk = Teacher::People(Who::Clerk);
        by_trader(&mut w, Trader::Hiring);
        assert!(live(&w, clerk).is_empty());
        w.camp.visit = 8;
        assert!(live(&w, clerk).contains(&Rating::Skill(Skill::Packing)));
    }

    #[test]
    fn a_school_of_magic_is_the_visits_skill() {
        let mut w = camp(5000);
        let witch = Teacher::People(Who::Witch);
        by_trader(&mut w, Trader::Witch);
        let blood = Rating::School(School::Blood);
        w.perform(Action::Learn(witch, blood));
        assert_eq!((w.rating(blood), w.funds()), (2, 49_000));
        assert!(w.camp.raised_skill);
        assert!(live(&w, witch)
            .iter()
            .all(|r| matches!(r, Rating::Attribute(_))));
    }

    #[test]
    fn lessons_are_in_the_replay_and_the_next_looter_starts_without_favours() {
        let mut w = camp(5000);
        by_varashi(&mut w);
        let mut replay = Replay::new(&w);
        let act = Action::Learn(VARASHI, Rating::Skill(Skill::Dodge));
        replay.actions.push(act);
        w.perform(act);
        assert_eq!(replay.run(), w);
        w.training = Training {
            legend: true,
            maze: true,
        };
        let b = Background::Knight;
        w.take_the_tent("Bors", b.character(), Some(b));
        assert_eq!(w.training, Training::default());
    }

    #[test]
    fn points_left_in_an_old_save_come_back_as_silver() {
        let mut w = camp(20);
        (w.camp.old_points, w.camp.old_fun) = (3, 70);
        w.redeem_points();
        assert_eq!(w.camp.banked, (20 + 370) * 10);
        w.redeem_points();
        assert_eq!(w.camp.banked, 3900, "once");
    }
}
