//! A conversation is a page of speech and ordered replies. Looking at a
//! page never rolls dice. Only replies with an effect enter the replay.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::story::{self, Entry};
use crate::{
    check, Action, Deal, Difficulty, Event, Find, ItemKind, Modifier, Skill, Trader, World,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Challenge {
    StandFirm,
    ReadHer,
    Flatter,
    Negotiate,
}

impl Challenge {
    const ALL: [Self; 4] = [
        Self::StandFirm,
        Self::ReadHer,
        Self::Flatter,
        Self::Negotiate,
    ];

    fn skill(self) -> Skill {
        match self {
            Self::StandFirm => Skill::Guts,
            Self::ReadHer | Self::Flatter => Skill::Empathy,
            Self::Negotiate => Skill::Bargain,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::StandFirm => self.skill().attribute().name(),
            _ => self.skill().name(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Exchange {
    reply: String,
    success: Entry,
    failure: Entry,
    follow: String,
    more: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DialogueText {
    work: String,
    stranger: String,
    waiting: String,
    finished: String,
    again: String,
    questions: String,
    trade: String,
    leave: String,
    handover: String,
    exchanges: BTreeMap<Challenge, Exchange>,
}

impl DialogueText {
    pub(crate) fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.exchanges
            .values()
            .flat_map(|x| [&x.success, &x.failure])
    }

    pub(crate) fn validate(
        &self,
        rules: &story::StoryRules,
        entries: &[Entry],
    ) -> Result<(), String> {
        for c in Challenge::ALL {
            if !rules.dialogue_checks.contains_key(&c) || !self.exchanges.contains_key(&c) {
                return Err(format!(
                    "story.ron: missing difficulty or exchange for {c:?}"
                ));
            }
        }
        let mut ids: std::collections::BTreeSet<_> = entries.iter().map(|e| &e.id).collect();
        for e in self.entries() {
            if e.id.is_empty() || !ids.insert(&e.id) {
                return Err(format!("text/story.ron: invalid dialogue entry '{}'", e.id));
            }
        }
        Ok(())
    }

    pub(crate) fn fill(&mut self) {
        let fix = |s: &mut String| *s = crate::text::fill(s);
        for s in [
            &mut self.work,
            &mut self.handover,
            &mut self.stranger,
            &mut self.waiting,
            &mut self.finished,
            &mut self.again,
            &mut self.questions,
            &mut self.trade,
            &mut self.leave,
        ] {
            fix(s);
        }
        for x in self.exchanges.values_mut() {
            for s in [
                &mut x.reply,
                &mut x.success.title,
                &mut x.success.text,
                &mut x.failure.title,
                &mut x.failure.text,
                &mut x.follow,
                &mut x.more,
            ] {
                fix(s);
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Topic {
    Greeting(String),
    Questions,
    Work,
    Answer(Challenge),
    Further(Challenge),
    Delivered(u8),
    Visit(crate::conversations::Speaker, crate::conversations::Subject),
    Crew(usize, String),
    Dealings(crate::burglars::Partner, crate::burglars::Page, String),
    Ghost(u32, crate::voices::Page),
    Silver(usize, Option<String>),
    GuideOffer,
    Lesson(crate::tutorial::Lesson),
    Fighter,
    Goods(usize, Option<String>),
    Appraisal(usize, usize),
    OfferFind(usize, crate::ItemId),
    Bedroll(crate::entity::StructureId),
    Advice(crate::tutorial::Advice),
    Summons,
    /// The king: his greeting, or the answer to what was asked.
    Audience(Option<crate::audience::Ask>),
    /// The answer to a node of the conversation tree.
    Talk(crate::talk::Key),
    /// The first page of Varashi's lover.
    Lover,
    /// Radnar's, from inside the Dungeon Blade.
    Blade,
    /// The first page of one of the people below, and of those who come
    /// about the castle gate.
    Below(crate::talk::Who),
    /// What stands in the way out in the country.
    Road,
    /// What a trainer teaches, and how the last lesson went.
    Lessons(crate::trainer::Teacher, Option<crate::Rating>),
    /// One of the households out in the country.
    Home(crate::homes::HomePage),
    /// The new looter's ride to camp, or a remembered lesson.
    Cart(crate::cart::Beat),
    /// Choices for a particular crew's excavation, rebuilt on each visit.
    DigTerms(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    Page(Topic),
    Act(Action),
    Business(Trader),
    Parley(crate::ParleyOffer),
    Unavailable,
    Leave,
    /// Ask the speaker's introductory question without spending a turn.
    Follow(String),
}

pub struct Preview {
    pub label: &'static str,
    pub skill: Skill,
    pub difficulty: Difficulty,
    pub chance: u32,
    pub modifier: i32,
}

pub struct Reply {
    pub words: String,
    pub check: Option<Preview>,
    pub next: Next,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Portrait {
    VeiledBuyer,
    Sorceress,
    Trader(Trader),
    Looter(Option<crate::Background>),
    Ghost(crate::voices::Era, u8),
    Guide(Option<crate::tutorial::Lesson>),
    Fighter,
    King,
    Maelis,
    Lover,
    /// Radnar in the steel.
    Blade,
    /// She who keeps the lamps, the king of the ghouls, and the boy who
    /// comes up to camp.
    Elder,
    Carver,
    Lighter,
    /// The king's chamberlain.
    Chamberlain,
    /// The Wyrm in the dark of its hall, and the slab it speaks through.
    Wyrm,
    Slab,
    /// Whoever or whatever is met on the way.
    Road(crate::road::Trouble),
    /// One of the village who has nothing to sell.
    Villager(crate::talk::Who),
    /// The master of melee, back from the dead.
    Master,
    /// Whoever keeps one of the households out in the country.
    Home(crate::homes::Home),
}

pub struct Dialogue {
    pub name: String,
    pub place: String,
    pub portrait: Portrait,
    pub line: String,
    pub replies: Vec<Reply>,
    pub detail: String,
}

fn buyer() -> &'static DialogueText {
    &story::words().patron.dialogue
}

impl World {
    /// The outcome is a real journal entry. It travels with the camp and
    /// keeps a fresh visit, a field change or a reload from buying a reroll.
    fn answer(&self, c: Challenge) -> Option<&'static Entry> {
        let x = &buyer().exchanges[&c];
        [&x.success, &x.failure]
            .into_iter()
            .find(|e| self.lore.journal.contains(&e.id))
    }

    pub(crate) fn dialogue_modifiers(&self) -> Vec<Modifier> {
        let health = &self.player().health;
        let hurt = health.penalty();
        if hurt > 0 {
            vec![Modifier::new(health.penalty_label(), -hurt)]
        } else {
            Vec::new()
        }
    }

    fn can_ask(&self, c: Challenge) -> bool {
        self.answer(c).is_none() && self.mark_bar(Trader::Patron, Deal::Speak(0)).is_none()
    }

    /// Validate the speaker on each page, including after a timed action.
    pub fn dialogue(&self, topic: &Topic) -> Option<Dialogue> {
        if self.death().is_some() {
            return None;
        }
        match topic {
            Topic::Visit(who, subject) => return self.visit(*who, subject),
            Topic::Crew(g, line) => return self.crew_page(*g, line),
            Topic::DigTerms(g) => return self.dig_page(*g),
            Topic::Dealings(who, page, line) => return self.burglar_page(*who, *page, line),
            Topic::Ghost(id, page) => return self.ghost_page(*id, *page),
            Topic::Silver(h, response) => {
                return self.division_page(*h, response.as_deref(), crate::silver::Division::Coin)
            }
            Topic::Goods(h, response) => {
                return self.division_page(*h, response.as_deref(), crate::silver::Division::Goods)
            }
            Topic::Appraisal(h, start) => return self.appraisal(*h, *start),
            Topic::OfferFind(h, id) => return self.offer_find(*h, *id),
            Topic::GuideOffer => return self.guide_offer(),
            Topic::Cart(beat) => return self.cart_page(*beat),
            Topic::Lesson(lesson) => return self.guide_lesson(*lesson),
            Topic::Fighter => return self.fighter_page(),
            Topic::Bedroll(s) => return self.bedroll_page(*s),
            Topic::Advice(page) => return self.advice_page(*page),
            Topic::Summons => return self.guard_page(),
            Topic::Audience(asked) => return self.audience_page(*asked),
            Topic::Talk(key) => return self.talk_page(*key),
            Topic::Lover => return self.lover_page(),
            Topic::Blade => return self.blade_page(),
            Topic::Road => return self.road_page(),
            Topic::Home(page) => return self.home_page(page),
            Topic::Lessons(who, taught) => return self.lessons_page(*who, *taught),
            Topic::Below(
                who @ (crate::talk::Who::Chamberlain
                | crate::talk::Who::Claimant
                | crate::talk::Who::Doorkeeper),
            ) => return self.gate_page(*who),
            Topic::Below(crate::talk::Who::Master) => return self.odrun_page(),
            Topic::Below(who @ (crate::talk::Who::Wyrm | crate::talk::Who::Maelis)) => {
                return self.deep_page(*who)
            }
            Topic::Below(who) if who.of_village() => return self.village_page(*who),
            Topic::Below(who) => return self.below_page(*who),
            _ => {}
        }
        if !self.at_camp() || !self.person_in_reach(Trader::Patron) {
            return None;
        }
        let t = buyer();
        let revealed = self.story.has("buyer_unveils");
        let mut replies = Vec::new();
        let plain = |words: &str, next| Reply {
            words: words.into(),
            next,
            check: None,
        };
        let line = match topic {
            Topic::Visit(..)
            | Topic::Crew(..)
            | Topic::DigTerms(..)
            | Topic::Dealings(..)
            | Topic::Ghost(..)
            | Topic::Silver(..)
            | Topic::Goods(..)
            | Topic::Appraisal(..)
            | Topic::OfferFind(..)
            | Topic::GuideOffer
            | Topic::Cart(_)
            | Topic::Bedroll(_)
            | Topic::Advice(_)
            | Topic::Summons
            | Topic::Audience(_)
            | Topic::Talk(_)
            | Topic::Lover
            | Topic::Blade
            | Topic::Road
            | Topic::Home(_)
            | Topic::Lessons(..)
            | Topic::Below(_)
            | Topic::Lesson(_)
            | Topic::Fighter => {
                unreachable!()
            }
            Topic::Greeting(greeting) => greeting.clone(),
            Topic::Questions => t.questions.clone(),
            Topic::Work => {
                if let Some(n) = self.story.open {
                    if let Some(o) = self
                        .errand_offer()
                        .filter(|o| o.live && self.mark_bar(Trader::Patron, o.deal).is_none())
                    {
                        let price = crate::camp::silver(o.price?);
                        replies.push(plain(
                            &t.handover
                                .replace("{offer}", &o.label)
                                .replace("{price}", &price),
                            Next::Act(Action::Deal(o.deal)),
                        ));
                    }
                    self.errand_words(n)
                } else if self.story.errands == 0 {
                    t.stranger.clone()
                } else if self.story.errands as usize == story::rules().errands.len() {
                    t.finished.clone()
                } else {
                    t.waiting.clone()
                }
            }
            Topic::Answer(c) => {
                let x = &t.exchanges[c];
                let answer = self.answer(*c)?;
                if answer.id == x.success.id {
                    replies.push(plain(&x.follow, Next::Page(Topic::Further(*c))));
                }
                answer.text.clone()
            }
            Topic::Further(c) => {
                let x = &t.exchanges[c];
                if self.answer(*c)?.id != x.success.id {
                    return None;
                }
                x.more.clone()
            }
            Topic::Delivered(n) => {
                if *n > self.story.errands {
                    return None;
                }
                story::words()
                    .patron
                    .errands
                    .get(n.checked_sub(1)? as usize)?
                    .done
                    .clone()
            }
        };
        if *topic == Topic::Work {
            let her = crate::trainer::Teacher::People(crate::talk::Who::Sorceress);
            replies.extend(self.lesson_reply(her));
        }
        if matches!(topic, Topic::Greeting(_) | Topic::Questions) {
            replies.push(plain(&t.work, Next::Page(Topic::Work)));
            replies.extend(self.talk_roots(crate::talk::Who::Sorceress));
            let character = &self.player().character;
            let modifiers = self.dialogue_modifiers();
            for c in Challenge::ALL.into_iter().filter(|&c| self.can_ask(c)) {
                let skill = c.skill();
                let difficulty = story::rules().dialogue_checks[&c];
                let chance = check::chance(character, skill, difficulty, &modifiers);
                let modifier = check::standing_modifiers(character, skill)
                    .iter()
                    .chain(&modifiers)
                    .map(|m| m.value)
                    .sum();
                replies.push(Reply {
                    words: t.exchanges[&c].reply.clone(),
                    check: Some(Preview {
                        label: c.label(),
                        skill,
                        difficulty,
                        chance,
                        modifier,
                    }),
                    next: Next::Act(Action::Reply(c)),
                });
            }
        } else {
            replies.push(plain(&t.again, Next::Page(Topic::Questions)));
        }
        replies.push(plain(&t.trade, Next::Business(Trader::Patron)));
        replies.push(plain(&t.leave, Next::Leave));
        Some(Dialogue {
            name: self.patron_name(),
            detail: String::new(),
            place: Trader::Patron.person().place.clone(),
            portrait: if revealed {
                Portrait::Sorceress
            } else {
                Portrait::VeiledBuyer
            },
            line,
            replies,
        })
    }

    pub(crate) fn reply(&mut self, c: Challenge, events: &mut Vec<Event>) -> u32 {
        if !self.at_camp() || !self.person_in_reach(Trader::Patron) || !self.can_ask(c) {
            events.push(Event::Blocked);
            return 0;
        }
        let x = &buyer().exchanges[&c];
        let character = self.player().character.clone();
        let modifiers = self.dialogue_modifiers();
        let result = check::check(
            &mut self.play_rng,
            &character,
            c.skill(),
            story::rules().dialogue_checks[&c],
            modifiers,
        );
        let answer = if result.success {
            &x.success
        } else {
            &x.failure
        };
        let b = &crate::leads::rules().buyer;
        let feels = if result.success {
            b.answered
        } else {
            b.fumbled
        };
        let torch = result.success && c == Challenge::Negotiate;
        self.lore.journal.push(answer.id.clone());
        events.push(Event::Check(result));
        if torch {
            self.hand(Find::plain(ItemKind::Torch), events);
        }
        events.push(Event::Message(format!(
            "{}: \"{}\"",
            crate::camp::sentence(&self.patron_name()),
            answer.text
        )));
        self.warm(crate::talk::Who::Sorceress, feels, events);
        events.push(Event::Dialogue(Topic::Answer(c)));
        0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Background, Interaction, InteractionTarget, StructureKind};

    fn red_tent() -> World {
        let bg = Background::Thief;
        let mut w = World::new_practice(7, "Tess", bg.character(), Some(bg));
        w.region = Some(crate::region::Region::new(7));
        let pos = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::CampFolk(Trader::Patron))
            .unwrap()
            .1
            .pos;
        w.player_mut().pos = pos.offset(0, 1);
        w.no_wandering = true;
        w.refresh_sight();
        w.perform(Action::Wait);
        w
    }

    fn set_dice(w: &mut World, dice: (i32, i32)) {
        w.play_rng = (0..100_000)
            .map(crate::rng::Rng::new)
            .find(|rng| {
                let mut r = rng.clone();
                (r.range(1, 6), r.range(1, 6)) == dice
            })
            .unwrap();
    }

    #[test]
    fn talk_opens_a_page_with_the_same_greeting_and_only_the_known_face() {
        let mut w = red_tent();
        let id = w.camp_folk().find(|(_, t)| *t == Trader::Patron).unwrap().0;
        let events = w.perform(Action::Interact(
            InteractionTarget::Structure(id),
            Interaction::Talk,
        ));
        let topic = events
            .iter()
            .find_map(|e| {
                if let Event::Dialogue(t) = e {
                    Some(t)
                } else {
                    None
                }
            })
            .unwrap();
        let rng = w.play_rng.clone();
        let page = w.dialogue(topic).unwrap();
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(s) if s.contains(&page.line))));
        assert!(matches!(page.portrait, Portrait::VeiledBuyer));
        assert_eq!(page.name, Trader::Patron.name());
        assert_eq!(page.replies.len(), 8);
        assert!(page
            .replies
            .iter()
            .any(|r| r.next == Next::Business(Trader::Patron)));
        assert!(page.replies.iter().any(|r| r.next == Next::Leave));
        let princess = crate::text::text().term("princess_short");
        let said = |w: &World, id| w.dialogue(&Topic::Talk(crate::talk::Key::of(id))).unwrap();
        assert!(!said(&w, "veil").line.contains(princess));
        w.story.fired.push("buyer_unveils".into());
        let shown = said(&w, "blade");
        assert_eq!(shown.name, w.patron_name());
        assert!(matches!(shown.portrait, Portrait::Sorceress));
        assert!(shown.line.contains(princess));
        assert_eq!(rng, w.play_rng);
    }

    #[test]
    fn every_checked_answer_uses_the_shown_odds_and_keeps_its_branch_after_loading() {
        let mut w = red_tent();
        for (c, skill) in Challenge::ALL.into_iter().zip([
            Skill::Guts,
            Skill::Empathy,
            Skill::Empathy,
            Skill::Bargain,
        ]) {
            for win in [false, true] {
                let mut world = w.clone();
                let action = Action::Reply(c);
                set_dice(&mut world, if win { (6, 6) } else { (1, 1) });
                let rng = world.play_rng.clone();
                let page = world.dialogue(&Topic::Questions).unwrap();
                let preview = page
                    .replies
                    .into_iter()
                    .find(|r| r.next == Next::Act(action))
                    .unwrap()
                    .check
                    .unwrap();
                assert_eq!(preview.skill, skill);
                assert_eq!(
                    preview.chance,
                    check::chance(&world.player().character, skill, preview.difficulty, &[])
                );
                assert_eq!(rng, world.play_rng);
                let torches =
                    |w: &World| w.items.iter().filter(|i| i.kind == ItemKind::Torch).count();
                let before = torches(&world);
                let turn = world.turn();
                let events = world.perform(action);
                assert_eq!(world.turn(), turn);
                assert_eq!(
                    torches(&world) - before,
                    usize::from(win && c == Challenge::Negotiate)
                );
                assert!(events.iter().any(|e| matches!(e, Event::Check(r) if r.skill == skill && r.success == win && r.difficulty == Some(preview.difficulty))));
                assert!(events.contains(&Event::Dialogue(Topic::Answer(c))));
                let answer = world.dialogue(&Topic::Answer(c)).unwrap();
                assert_eq!(world.journal().last().unwrap().1, answer.line);
                assert_eq!(world.dialogue(&Topic::Further(c)).is_some(), win);
                let mut loaded: World =
                    postcard::from_bytes(&postcard::to_allocvec(&world).unwrap()).unwrap();
                let rng = loaded.play_rng.clone();
                assert!(!loaded
                    .dialogue(&Topic::Questions)
                    .unwrap()
                    .replies
                    .iter()
                    .any(|r| r.next == Next::Act(action)));
                assert!(loaded.perform(action).contains(&Event::Blocked));
                assert_eq!(rng, loaded.play_rng);
                assert_eq!(torches(&loaded), torches(&world));
            }
            w.perform(Action::Reply(c));
        }
    }

    #[test]
    fn dialogue_replays_and_cannot_reach_the_buyer_from_a_distance() {
        let mut w = red_tent();
        let mut replay = crate::save::Replay::new(&w);
        for c in Challenge::ALL {
            let a = Action::Reply(c);
            replay.actions.push(a);
            w.perform(a);
        }
        let bytes = postcard::to_allocvec(&replay).unwrap();
        let copy: crate::save::Replay = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(copy.run().journal(), w.journal());
        assert_eq!(replay.run(), w);
        let mut away = replay.start;
        away.start_at_camp(0);
        let before = away.play_rng.clone();
        assert!(away.dialogue(&Topic::Questions).is_none());
        assert!(away
            .perform(Action::Reply(Challenge::Negotiate))
            .contains(&Event::Blocked));
        assert_eq!(before, away.play_rng);
    }

    /// The replies on her first page that are not about work.
    fn idle(w: &World) -> Vec<String> {
        let page = w.dialogue(&Topic::Questions).unwrap();
        assert!(page.replies.len() <= 9, "a key for each");
        page.replies
            .iter()
            .filter_map(|r| match r.next {
                Next::Page(Topic::Talk(k)) => Some(crate::talk::node(k)?.id.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn her_tone_follows_how_she_feels_about_the_looter() {
        use crate::talk::Who;
        let mut w = red_tent();
        let p = &story::words().patron;
        let (cold, playful, flirting) = crate::leads::rules().buyer.tones;
        for unveiled in [false, true] {
            if unveiled {
                w.story.fired.push("buyer_unveils".into());
            }
            for regard in 0..=10 {
                w.quests.camp.regard.insert(Who::Sorceress, regard);
                let mut heard: Vec<String> = Vec::new();
                for _ in 0..60 {
                    heard.push(w.patron_greeting());
                }
                let any = |lines: &[String]| {
                    heard
                        .iter()
                        .any(|h| lines.iter().any(|l| h.starts_with(&**l)))
                };
                assert_eq!(any(&p.cold), regard < cold);
                assert_eq!(any(&p.playful), (playful..flirting).contains(&regard));
                assert_eq!(any(&p.flirting), regard >= flirting);
                let tone = match regard {
                    r if r < cold => "tent_cold",
                    r if r < playful => "tent_civil",
                    r if r < flirting => "tent_playful",
                    _ => "tent_fond",
                };
                assert_eq!(idle(&w), [tone]);
            }
        }
    }

    #[test]
    fn errands_and_answers_warm_her_and_a_shown_letter_cools_her() {
        use crate::talk::{Key, Who};
        let mut w = red_tent();
        let b = &crate::leads::rules().buyer;
        let start = w.fondness(Who::Sorceress);
        set_dice(&mut w, (6, 6));
        let events = w.perform(Action::Reply(Challenge::Flatter));
        assert_eq!(w.fondness(Who::Sorceress), start + b.answered);
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains("better of you"))));
        set_dice(&mut w, (1, 1));
        w.perform(Action::Reply(Challenge::Negotiate));
        assert_eq!(w.fondness(Who::Sorceress), start + b.answered + b.fumbled);

        // Pressing her about [princess_short] shuts the subject until the
        // looter has been away.
        w.story.fired.push("buyer_unveils".into());
        w.quests.camp.regard.insert(Who::Sorceress, 8);
        let leads = |w: &World, from, to| {
            w.dialogue(&Topic::Talk(Key::of(from)))
                .unwrap()
                .replies
                .iter()
                .any(|r| match r.next {
                    Next::Act(Action::Say(k)) | Next::Page(Topic::Talk(k)) => k == Key::of(to),
                    _ => false,
                })
        };
        assert!(leads(&w, "tent_fond", "blade"));
        assert!(!leads(&w, "mask_play", "mask_lie"), "she has not said so");
        w.perform(Action::Say(Key::of("blade")));
        assert!(leads(&w, "mask_play", "mask_lie"));
        w.perform(Action::Say(Key::of("mask_blow")));
        assert_eq!(w.fondness(Who::Sorceress), 9);
        assert!(w.lore.journal.contains(&"mask_blow".to_string()));
        w.perform(Action::Say(Key::of("mask_else")));
        assert_eq!(w.fondness(Who::Sorceress), 8);
        assert!(!leads(&w, "tent_fond", "blade"));
        w.camp.visit += 1;
        assert!(leads(&w, "tent_fond", "blade"));
    }
}
