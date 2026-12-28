//! Numbered replies for people in camp, passers-by and looter crews.
use crate::camp_walkers::Activity;
use crate::dialogue::{Dialogue, Next, Portrait, Preview, Reply, Topic};
use crate::story::Entry;
use crate::talk::Who;
use crate::{
    check, Action, ActorId, Approach, Background, Band, Deal, Event, GridPos, Skill, Standing,
    StructureKind, Trader, World,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Speaker {
    Trader(Trader),
    Retired(u8),
    Bench(GridPos),
    Walker(GridPos),
    Sentry(bool), // true for the bodyguard inside the red pavilion
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Subject {
    Welcome(String),
    Personal,
    Confidence,
    Advice,
    More,
    Raids(usize),
    /// What somebody out on a field is at.
    Work,
    /// A passer-by's offer, tied to the person as well as the square.
    Proposal(usize),
    /// A named worker's directions on the first moor. Dialogue only.
    DeeperCairn(usize),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Visit {
    business: String,
    question: String,
    answer: String,
    skill: Skill,
    reply: String,
    success: Entry,
    failure: Entry,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sentry {
    name: String,
    greeting: String,
    question: String,
    answer: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    visits: BTreeMap<String, Visit>,
    outer_guard: Sentry,
    inner_guard: Sentry,
    back: String,
    leave: String,
    street: String,
    customers: HashMap<Activity, (String, String)>,
    sleeper: String,
    neutral: String,
    friendly: String,
    warning: String,
    raids: String,
    quiet: String,
    another: String,
    again: String,
    retired: String,
    bench: (String, String),
    rival: String,
    news: String,
    aside: String,
}

fn sentry(inside: bool) -> &'static Sentry {
    if inside {
        &book().inner_guard
    } else {
        &book().outer_guard
    }
}

fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(|| {
        let source = crate::text::fill(include_str!("../../../data/text/conversations.ron"));
        let b: Book = ron::from_str(&source).expect("data/text/conversations.ron");
        b
    })
}

pub(crate) fn raid_question() -> &'static str {
    &book().raids
}

pub(crate) fn has_visit(id: &str) -> bool {
    book().visits.contains_key(id)
}

pub(crate) fn entries() -> impl Iterator<Item = &'static Entry> {
    book()
        .visits
        .values()
        .flat_map(|v| [&v.success, &v.failure])
}

fn plain(words: &str, next: Next) -> Reply {
    Reply {
        words: words.into(),
        next,
        check: None,
    }
}

impl World {
    /// One report per page. Listening spends neither a crew's news nor
    /// a burglar's rumour exchange, and the same story can be heard again.
    pub(crate) fn raid_answer(
        &self,
        n: usize,
        replies: &mut Vec<Reply>,
        page: impl Fn(usize) -> Next,
    ) -> Option<String> {
        let news = self.raid_news();
        let b = book();
        if news.is_empty() && n == 0 {
            return Some(b.quiet.clone());
        }
        let line = news.get(n)?;
        if n + 1 < news.len() {
            replies.push(plain(&b.another, page(n + 1)));
        } else if n > 0 {
            replies.push(plain(&b.again, page(0)));
        }
        Some(line.clone())
    }

    pub(crate) fn welcome(&self, who: Speaker, line: String, events: &mut Vec<Event>) {
        events.push(Event::Dialogue(Topic::Visit(who, Subject::Welcome(line))));
    }

    pub(crate) fn beside(&self, p: GridPos) -> bool {
        let here = self.player().pos;
        here.level == p.level
            && here.is_adjacent(p)
            && self.camp_edge(here, p)
            && !self.covered(p)
            && self.is_visible(p)
    }

    fn nearby_walker(&self, p: GridPos) -> Option<crate::CampWalker> {
        if !self.beside(p) || (self.at_camp() && !matches!(self.camp_tile(p), Some(',' | '.'))) {
            return None;
        }
        self.walkers().into_iter().find(|w| w.pos == p)
    }

    pub fn walker_at(&self, p: GridPos) -> Option<Background> {
        self.nearby_walker(p).map(|w| w.background)
    }

    pub fn walker_description(&self, w: crate::CampWalker) -> String {
        let member = self.crew_walker_line(w.route);
        let line = match w.activity {
            Activity::Walking => {
                let caption = crate::text::text()
                    .camp
                    .passer_by
                    .replace("{trade}", w.background.name());
                return if let Some(line) = member {
                    format!("{line} · {caption}")
                } else if let Some(name) = self.cairn_regular(w.route) {
                    format!("{name} · {caption}")
                } else {
                    caption
                };
            }
            Activity::Sleep => &book().sleeper,
            other => match self.work_words(&w) {
                Some((caption, _)) => caption,
                None => &book().customers[&other].0,
            },
        };
        line.replace("{trade}", w.background.name()).replace(
            "{name}",
            &member.unwrap_or_else(|| self.walker_name(w.route)),
        )
    }

    pub(crate) fn walker_manner(
        &self,
        w: &crate::CampWalker,
    ) -> &'static crate::temperament::Stranger {
        self.stranger(&self.walker_name(w.route), w.background)
    }

    fn walker_greeting(&self, w: crate::CampWalker) -> String {
        if let Some((_, line)) = self.work_words(&w) {
            return line.into();
        }
        let b = book();
        b.customers
            .get(&w.activity)
            .map_or(&self.walker_manner(&w).greet, |pair| &pair.1)
            .clone()
    }

    pub fn pavilion_guard_name(inside: bool) -> &'static str {
        &sentry(inside).name
    }

    pub(crate) fn speak_on_road(&self, p: GridPos, events: &mut Vec<Event>) -> u32 {
        if self.fighter_position() == Some(p) && self.beside(p) {
            events.push(Event::Dialogue(Topic::Fighter));
        } else if self.vergevil_position() == Some(p) && self.beside(p) {
            events.push(Event::Dialogue(Topic::Lover));
        } else if self.lighter_position() == Some(p) && self.beside(p) {
            events.push(Event::Dialogue(Topic::Below(crate::talk::Who::Lighter)));
        } else if self.odrun_position() == Some(p) && self.beside(p) {
            events.push(Event::Dialogue(Topic::Below(crate::talk::Who::Master)));
        } else if (self.chamberlain_position() == Some(p) || self.riders_in_camp().contains(&p))
            && self.beside(p)
        {
            let near = self.chamberlain_position().is_some_and(|c| self.beside(c));
            if near {
                events.push(Event::Dialogue(Topic::Below(crate::talk::Who::Chamberlain)));
            } else {
                events.push(Event::Message(crate::gate::text().rider.examine.clone()));
            }
        } else if self.radnar_at_alehouse() == Some(p) && self.beside(p) {
            events.push(Event::Dialogue(Topic::Advice(
                crate::tutorial::Advice::Welcome,
            )));
        } else if let Some(inside) = self.pavilion_guard_at(p).filter(|_| self.beside(p)) {
            self.welcome(
                Speaker::Sentry(inside),
                sentry(inside).greeting.clone(),
                events,
            );
        } else if let Some(walker) = self.nearby_walker(p) {
            self.welcome(Speaker::Walker(p), self.walker_greeting(walker), events);
        } else {
            events.push(Event::Blocked);
        }
        0
    }

    // One possible meeting per interval, in its first half. The intervening
    // quiet turns prevent back-to-back interruptions. The timetable is part
    // of the route, independent of the number of times a menu is opened.
    pub(crate) fn street_seed(&self) -> u64 {
        self.region().map_or(0, |r| r.seed) ^ (u64::from(self.camp.visit) << 32)
    }

    pub(crate) fn visitor(&self, bg: Background) -> (bool, crate::rng::Rng) {
        let mut rng = crate::rng::Rng::new(self.street_seed() ^ bg as u64);
        (self.repute() > 0 || rng.percent(50), rng)
    }

    pub(crate) fn street_hail(&mut self, events: &mut Vec<Event>) {
        if self.over.is_some()
            || self.player().health.is_down()
            || self.panic_left > 0
            || self.task.is_some()
            || events
                .iter()
                .any(|e| matches!(e, Event::Dialogue(_) | Event::Parley | Event::Ending))
        {
            return;
        }
        let interval = crate::data::data().camp.hail_interval;
        let turn = self.turn();
        let mut schedule = crate::rng::Rng::new(self.street_seed() ^ (turn / interval));
        if turn % interval != schedule.next_u64() % (interval / 2) {
            return;
        }
        if let Some(w) = self.camp_walkers().into_iter().find(|w| {
            w.activity == Activity::Walking && self.camp_plot(w.pos).is_none() && self.beside(w.pos)
        }) {
            self.stop_travel(events);
            self.speak_on_road(w.pos, events);
        }
    }

    fn remembered(&self, v: &'static Visit) -> Option<&'static Entry> {
        [&v.success, &v.failure]
            .into_iter()
            .find(|e| self.lore.journal.contains(&e.id))
    }

    fn confidence(&self, t: Trader) -> Option<&'static Visit> {
        if !self.among_people()
            || !self.person_in_reach(t)
            || self.mark_bar(t, Deal::Speak(0)).is_some()
        {
            return None;
        }
        let v = book().visits.get(&t.person().id)?;
        self.remembered(v).is_none().then_some(v)
    }

    pub(crate) fn confide(&mut self, t: Trader, events: &mut Vec<Event>) -> u32 {
        let Some(v) = self.confidence(t) else {
            events.push(Event::Blocked);
            return 0;
        };
        let modifiers = self.dialogue_modifiers();
        let character = self.player().character.clone();
        let roll = check::check(
            &mut self.play_rng,
            &character,
            v.skill,
            crate::data::data().camp.confidence,
            modifiers,
        );
        let entry = if roll.success { &v.success } else { &v.failure };
        self.lore.journal.push(entry.id.clone());
        events.push(Event::Check(roll));
        events.push(Event::Message(format!("{}: \"{}\"", t.name(), entry.text)));
        events.push(Event::Dialogue(Topic::Visit(
            Speaker::Trader(t),
            Subject::Confidence,
        )));
        0
    }

    pub(crate) fn visit(&self, who: Speaker, subject: &Subject) -> Option<Dialogue> {
        if matches!(subject, Subject::DeeperCairn(_)) && !matches!(who, Speaker::Walker(_)) {
            return None;
        }
        if let Subject::Proposal(route) = subject {
            let Speaker::Walker(p) = who else { return None };
            let walker = self.nearby_walker(p).filter(|w| w.route == *route)?;
            return self.proposal_page(walker);
        }
        if !self.among_people() && !matches!(who, Speaker::Walker(_)) {
            return None;
        }
        if matches!(subject, Subject::Raids(_)) && who != Speaker::Trader(Trader::Keeper) {
            return None;
        }
        let b = book();
        let mut replies = Vec::new();
        let more = matches!(subject, Subject::Welcome(_) | Subject::More);
        let page = |s| Next::Page(Topic::Visit(who, s));
        let personal = |s: &str| plain(s, page(Subject::Personal));
        let inn = Trader::Keeper.person();
        let (name, place, portrait, answer) = match who {
            Speaker::Trader(t) => {
                if !self.person_in_reach(t) {
                    return None;
                }
                let person = t.person();
                let v = b.visits.get(&person.id)?;
                replies.push(plain(&v.business, Next::Business(t)));
                if more {
                    replies.push(personal(&v.question));
                    if self.confidence(t).is_some() {
                        let skill = v.skill;
                        let difficulty = crate::data::data().camp.confidence;
                        let c = &self.player().character;
                        let mods = self.dialogue_modifiers();
                        let label = if skill == Skill::Guts {
                            skill.attribute().name()
                        } else {
                            skill.name()
                        };
                        replies.push(Reply {
                            words: v.reply.clone(),
                            next: Next::Act(Action::Confide(t)),
                            check: Some(Preview {
                                label,
                                skill,
                                difficulty,
                                chance: check::chance(c, skill, difficulty, &mods),
                                modifier: check::standing_modifiers(c, skill)
                                    .iter()
                                    .chain(&mods)
                                    .map(|m| m.value)
                                    .sum(),
                            }),
                        });
                    }
                }
                if more && t == Trader::Hiring && self.fighter_available() {
                    replies.push(plain(
                        crate::varashi::introduction(),
                        Next::Page(Topic::Fighter),
                    ));
                }
                if let Some(who) = Who::of(t).filter(|_| more) {
                    replies.extend(self.talk_roots(who));
                }
                if more {
                    replies.extend(self.lesson_reply(crate::trainer::Teacher::Stall(t)));
                }
                if more && t == Trader::Keeper {
                    replies.push(plain(raid_question(), page(Subject::Raids(0))));
                }
                let line = match subject {
                    Subject::Raids(n) => {
                        self.raid_answer(*n, &mut replies, |i| page(Subject::Raids(i)))?
                    }
                    Subject::Confidence => self.remembered(v)?.text.clone(),
                    Subject::More => person.idle.first()?.clone(),
                    _ => v.answer.clone(),
                };
                (
                    person.name.clone(),
                    person.place.clone(),
                    Portrait::Trader(t),
                    line,
                )
            }
            Speaker::Sentry(inside) => {
                if !self
                    .pavilion_guards()
                    .into_iter()
                    .any(|(at, post)| post == inside && self.beside(at))
                {
                    return None;
                }
                let guard = sentry(inside);
                let line = if more {
                    replies.push(personal(&guard.question));
                    &guard.greeting
                } else {
                    &guard.answer
                };
                (
                    guard.name.clone(),
                    Trader::Patron.person().place.clone(),
                    Portrait::Looter(Some(Background::Knight)),
                    line.clone(),
                )
            }
            Speaker::Retired(n) => {
                if !self.structures().any(|(_, s)| {
                    s.kind == StructureKind::OldHand(n) && !s.gone && self.beside(s.pos)
                }) {
                    return None;
                }
                let r = self.old_hand(n)?;
                let t = Trader::Diggers;
                replies.push(plain(&b.visits[&t.person().id].business, Next::Business(t)));
                if more {
                    replies.push(personal(&b.retired));
                }
                (
                    r.name.clone(),
                    t.person().place.clone(),
                    Portrait::Looter(r.background),
                    self.basic_temper(&r.name)
                        .retired
                        .replace("{day}", &r.day.to_string()),
                )
            }
            Speaker::Bench(p) => {
                if !self.beside(p) {
                    return None;
                }
                match self.camp_tile(p)? {
                    '%' => {
                        if more {
                            replies.push(personal(&b.bench.1));
                        }
                        (
                            b.bench.0.clone(),
                            inn.place.clone(),
                            Portrait::Looter(None),
                            self.bench_temper().bench.clone(),
                        )
                    }
                    '~' => {
                        let rival = self.seated_rival()?;
                        if more {
                            replies.push(personal(&b.rival));
                        }
                        (
                            rival.name.clone(),
                            inn.place.clone(),
                            Portrait::Looter(Some(Background::Thief)),
                            self.basic_temper(&rival.leader)
                                .rival
                                .replace("{haul}", &rival.haul.to_string()),
                        )
                    }
                    _ => return None,
                }
            }
            Speaker::Walker(p) => {
                let walker = self.nearby_walker(p)?;
                let bg = walker.background;
                let route = walker.route;
                let own = self.walker_manner(&walker);
                let (friendly, _) = self.visitor(bg);
                let partner = crate::burglars::Partner::Walker(self.camp.visit, route);
                let work = self.work_question(&walker);
                if *subject == Subject::Work {
                    replies.extend(partner.claim(self.claim_question(route)));
                    replies.push(personal(&own.ask));
                }
                if more || matches!(subject, Subject::Personal) {
                    if more {
                        // First things first: whoever has a shovel in hand
                        // is asked about the hole.
                        replies.push(match work {
                            Some(ask) => plain(ask, page(Subject::Work)),
                            None => personal(&own.ask),
                        });
                    }
                    if friendly {
                        replies.push(plain(&b.warning, page(Subject::Advice)));
                    }
                    if more {
                        if let Some(ask) = self.proposal_question(walker) {
                            replies.push(plain(ask, page(Subject::Proposal(route))));
                        }
                        replies.extend(partner.invitations());
                        if let Some(ask) = self.deeper_question(&walker) {
                            replies.push(plain(ask, page(Subject::DeeperCairn(route))));
                        }
                    }
                }
                let line = match subject {
                    Subject::Advice if friendly => own.ahead.clone(),
                    Subject::More => self.walker_greeting(walker),
                    Subject::Work => self.work_answer(&walker, friendly)?,
                    Subject::DeeperCairn(id) => {
                        if *id != route {
                            return None;
                        }
                        self.deeper_answer(&walker)?
                    }
                    _ => own.answer.clone(),
                };
                let mood = if friendly { &b.friendly } else { &b.neutral };
                let place = self.work_place(&walker).unwrap_or(&b.street);
                (
                    self.walker_name(route),
                    format!("{} · {place} · {mood}", bg.name()),
                    Portrait::Looter(Some(bg)),
                    line,
                )
            }
        };
        if !more && !matches!(who, Speaker::Bench(_)) {
            replies.push(plain(&b.back, page(Subject::More)));
        }
        replies.push(plain(&b.leave, Next::Leave));
        let line = match subject {
            Subject::Welcome(s) => s.clone(),
            _ => answer,
        };
        Some(Dialogue {
            name,
            place,
            portrait,
            line,
            replies,
            detail: String::new(),
        })
    }

    /// The same hailing rules apply to clicks, Use and walking up to them.
    pub fn can_hail(&self, a: ActorId) -> bool {
        let Some(g) = self.gang_of(a) else {
            return false;
        };
        let gang = &self.gangs[g];
        gang.band == Band::Looters
            && self.actor(a).alive
            && self.beside(self.actor(a).pos)
            && !matches!(gang.standing, Standing::Foes | Standing::Routed)
    }

    /// Keep the words already rolled for the log. Reading a page must
    /// neither draw another line nor make a second check.
    pub(crate) fn crew_says(&self, g: usize, events: &mut Vec<Event>, greeting: bool) {
        if self.gangs[g].band != Band::Looters || self.talking != Some(g) {
            return;
        }
        let words = events
            .iter()
            .rev()
            .filter_map(|e| match e {
                Event::Message(s) => Some(s.as_str()),
                _ => None,
            })
            .take(if greeting { 1 } else { 2 })
            .collect::<Vec<_>>();
        let line = if words.is_empty() {
            self.basic_temper(&self.gangs[g].leader_name).hail.clone()
        } else {
            words.into_iter().rev().collect::<Vec<_>>().join(" ")
        };
        events.push(Event::Dialogue(Topic::Crew(g, line)));
    }

    pub(crate) fn dig_page(&self, g: usize) -> Option<Dialogue> {
        self.crew_dialogue(g, &crate::crews::WORDS.dig, true)
    }

    pub(crate) fn crew_page(&self, g: usize, line: &str) -> Option<Dialogue> {
        self.crew_dialogue(g, line, false)
    }

    fn crew_dialogue(&self, g: usize, line: &str, dig: bool) -> Option<Dialogue> {
        let gang = self.gangs.get(g)?;
        if self.talking_dead.is_some() || self.talking != Some(g) || gang.band != Band::Looters {
            return None;
        }
        let view = self.parley()?;
        let offers = self.parley_offers();
        let excavation = |o: &crate::ParleyOffer| {
            matches!(
                o.approach,
                Approach::BuyClaim(..)
                    | Approach::ContestClaim(..)
                    | Approach::Compact(..)
                    | Approach::BargainCompact(..)
            )
        };
        let has_terms = offers.iter().any(excavation);
        if dig && !has_terms {
            return None;
        }
        let mut replies: Vec<_> = offers
            .into_iter()
            .filter(|o| excavation(o) == dig)
            .map(|offer| {
                let words = match offer.approach {
                    Approach::News => book().news.clone(),
                    Approach::Leave
                        if !offer.note.is_empty()
                            && matches!(gang.standing, Standing::Friends | Standing::Truce) =>
                    {
                        book().aside.clone()
                    }
                    _ => offer.label.clone(),
                };
                Reply {
                    words,
                    check: None,
                    next: Next::Parley(offer),
                }
            })
            .collect();
        if dig {
            replies.push(plain(
                &crate::crews::WORDS.leave_work,
                Next::Page(Topic::Crew(
                    g,
                    self.basic_temper(&gang.leader_name).hail.clone(),
                )),
            ));
        } else if matches!(gang.standing, Standing::Friends | Standing::Truce) {
            // Keep News first and the existing step-aside action last.
            replies.splice(1..1, crate::burglars::Partner::Crew(g).invitations());
            if has_terms {
                replies.insert(
                    replies.len() - 1,
                    plain(
                        &crate::crews::WORDS.work_menu,
                        Next::Page(Topic::DigTerms(g)),
                    ),
                );
            }
        }
        Some(Dialogue {
            name: gang.leader_name.clone(),
            place: gang.name.clone(),
            portrait: Portrait::Looter(Some(self.crew_face(g))),
            line: self.crew_greeting(g, line),
            replies,
            detail: format!("{}\n{}", view.about, view.means),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Dir8, Interaction, InteractionTarget};

    fn camp() -> World {
        let bg = Background::Thief;
        let mut w = World::new_practice(7, "Ansa", bg.character(), Some(bg));
        w.start_at_camp(30);
        w.no_wandering = true;
        w
    }

    fn page(w: &World, events: &[Event]) -> Option<Dialogue> {
        events.iter().find_map(|e| {
            if let Event::Dialogue(t) = e {
                w.dialogue(t)
            } else {
                None
            }
        })
    }

    #[test]
    fn every_counter_opens_the_right_business_and_remembers_its_own_answer() {
        let mut w = camp();
        let mut ids = std::collections::BTreeSet::new();
        for e in entries() {
            assert!(ids.insert(&e.id));
            assert_eq!(World::story_entry(&e.id).unwrap().1, e.text);
        }
        assert_eq!(ids.len(), (Trader::ALL.len() - 1) * 2);
        for t in Trader::ALL.into_iter().filter(|&t| t != Trader::Patron) {
            let v = &book().visits[&t.person().id];
            assert!(matches!(
                v.skill,
                Skill::Bargain | Skill::Guts | Skill::Empathy
            ));
            let Some((id, _)) = w.camp_folk().find(|(_, trader)| *trader == t) else {
                // The village has its own test.
                assert!(t == Trader::Keepers || t.of_village());
                continue;
            };
            let pos = w.structure(id).pos;
            let at = Dir8::ALL
                .into_iter()
                .map(|d| pos.offset(d.delta().0, d.delta().1))
                .find(|&p| w.is_passable(p) && w.camp_edge(p, pos))
                .unwrap();
            w.player_mut().pos = at;
            w.refresh_sight();
            let talk = Action::Interact(InteractionTarget::Structure(id), Interaction::Talk);
            let e = w.perform(talk);
            let d = page(&w, &e).unwrap_or_else(|| panic!("no dialogue with {t:?}"));
            assert_eq!(d.name, t.name());
            assert_eq!(d.replies[0].next, Next::Business(t));
            assert_eq!(d.replies[2].check.as_ref().unwrap().skill, v.skill);
            let before = w.turn();
            let e = w.perform(Action::Confide(t));
            assert_eq!(w.turn(), before);
            assert_eq!(page(&w, &e).unwrap().line, w.journal().last().unwrap().1);
            let e = w.perform(talk);
            assert!(!e.iter().any(|e| matches!(e, Event::Check(_))));
            let mut replies = page(&w, &e).unwrap().replies;
            // Everybody but the two buyers at the market also teaches.
            let lessons = replies.len();
            replies.retain(|r| !matches!(r.next, Next::Page(Topic::Lessons(..))));
            assert_eq!(
                lessons - replies.len(),
                usize::from(!matches!(t, Trader::Collector | Trader::Goldsmith)),
                "{t:?}"
            );
            if t == Trader::Hiring {
                assert_eq!(replies.len(), 4);
                assert_eq!(replies[2].next, Next::Page(Topic::Fighter));
            } else if t == Trader::Keeper {
                assert_eq!(replies.len(), 4);
                assert_eq!(replies[2].words, raid_question());
                let Next::Page(question) = &replies[2].next else {
                    panic!()
                };
                let answer = w.dialogue(question).unwrap();
                assert_eq!(answer.line, book().quiet);
                assert_eq!(answer.replies[0].next, Next::Business(t));
                assert_eq!(
                    answer.replies[1].next,
                    Next::Page(Topic::Visit(Speaker::Trader(t), Subject::More))
                );
                assert_eq!(answer.replies[2].next, Next::Leave);
            } else if t == Trader::Diggers {
                // They have a story about a sword.
                assert_eq!(replies.len(), 4);
                let sword = crate::talk::Key::of("dig_sword");
                assert_eq!(replies[2].next, Next::Page(Topic::Talk(sword)));
            } else {
                assert_eq!(replies.len(), 3);
            }
            assert!(w.perform(Action::Confide(t)).contains(&Event::Blocked));
        }
    }

    #[test]
    fn a_keeper_tells_the_latest_story_first_and_checks_reach_again() {
        let mut w = camp();
        let t = Trader::Keeper;
        let (id, _) = w.camp_folk().find(|(_, trader)| *trader == t).unwrap();
        let p = w.structure(id).pos;
        let bed = w.player().pos;
        w.player_mut().pos = Dir8::ALL
            .into_iter()
            .map(|d| p.offset(d.delta().0, d.delta().1))
            .find(|&at| w.is_passable(at) && w.camp_edge(at, p))
            .unwrap();
        w.refresh_sight();
        w.raids
            .stories
            .extend(["Yesterday.".into(), "Today.".into()]);
        let who = Speaker::Trader(t);
        let first = Topic::Visit(who, Subject::Raids(0));
        let latest = w.dialogue(&first).unwrap();
        assert_eq!(latest.line, "Today.");
        let Next::Page(next) = &latest.replies[1].next else {
            panic!()
        };
        let older = w.dialogue(next).unwrap();
        assert_eq!(older.line, "Yesterday.");
        assert_eq!(older.replies[1].next, Next::Page(first.clone()));
        assert!(w.visit(who, &Subject::Raids(2)).is_none());
        w.player_mut().pos = bed;
        w.refresh_sight();
        assert!(w.dialogue(&first).is_none());
    }

    #[test]
    fn a_passer_can_be_asked_or_call_out_and_cannot_be_held_at_a_distance() {
        let mut w = camp();
        let mut last = None;
        let start = w.player().pos;
        for _ in 0..100 {
            let p = w.camp_walkers()[0].pos;
            w.player_mut().pos = p.offset(0, -1);
            w.refresh_sight();
            if w.walker_at(p).is_some() {
                let talk = (InteractionTarget::Walker(p), Interaction::Talk);
                assert!(w.interactions_at(p).contains(&talk));
                let turn = w.turn();
                let events = w.interact(talk.0, talk.1);
                assert_eq!(w.turn(), turn);
                assert!(page(&w, &events).is_some());
                w.player_mut().pos = start;
                assert!(page(&w, &events).is_none());
                assert!(w.interact(talk.0, talk.1).contains(&Event::Blocked));
            }
            w.player_mut().pos = p;
            w.refresh_sight();
            let mut twin = w.clone();
            let events = w.perform(Action::Wait);
            assert_eq!(twin.perform(Action::Wait), events);
            if let Some(d) = page(&w, &events) {
                assert!(matches!(d.replies.last().unwrap().next, Next::Leave));
                if let Some(turn) = last {
                    assert!(w.turn() - turn >= crate::data::data().camp.hail_interval / 2);
                }
                last = Some(w.turn());
            }
        }
        assert!(last.is_some());
    }
}
