//! The two who can be spoken with at the end: the Wyrm and the princess.
//!
//! The Wyrm has had nobody to talk to for a thousand years. While the slab
//! over the stair down is shut it speaks through that. A looter who comes
//! into its hall and has not hurt it is asked to play: it waits, and its
//! riddles are nodes in `data/text/leads.ron` like any other talk. A right
//! answer earns one true thing, a wrong one costs dread. Enough of games,
//! too long a silence or a blow, and it gets up; a looter who said that it
//! was enough gets a count first, longer for every right answer given in
//! its hall.
//!
//! The princess talks once her chains are off, on the way home and at the
//! king's fire (`audience.rs`).
//!
//! Numbers are `deep_talk` in `data/leads.ron`, words in
//! `data/text/deep_talk.ron`.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::actor::{ActorId, ActorKind};
use crate::check::Modifier;
use crate::dialogue::{Dialogue, Next, Portrait, Reply, Topic};
use crate::entity::{StructureId, StructureKind};
use crate::gate::Crown;
use crate::leads::rules;
use crate::talk::{node, Does, If, Key, Node, Who};
use crate::ways::WyrmEnd;
use crate::world::{Event, World};

/// `deep_talk` in `data/leads.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeepTalkRules {
    /// Turns the Wyrm sits still for a looter who has gone quiet.
    pub waits: u64,
    /// Turns it counts, for nothing, for each right answer given in its
    /// hall, and at most.
    pub count: (u64, u64, u64),
    /// Dread for a wrong answer, through the slab and in the hall.
    pub wrong: (i32, i32),
    /// Turns it has no breath after the riddle it cannot answer.
    pub stumped: u64,
    /// What knowing that it breathes in first adds to the Dodge.
    pub breath_in: i32,
    /// What knowing which cuff is the bad one adds to the blow.
    pub cuff: i32,
    /// Dread the princess's needlework takes away.
    pub steadies: i32,
    /// What was said on the way home, when her hand is asked for: that it
    /// would wait, and that it never would or that it was owed.
    pub waited: i32,
    pub pressed: i32,
}

/// Where the two of them can be spoken with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Place {
    /// Through the slab over the stair down.
    Slab,
    /// The last hall.
    Hall,
    /// Anywhere else under the ground.
    Dark,
    /// The open field.
    Sky,
    /// The king's fire.
    Fire,
}

/// What has passed between the Wyrm and the looters of this camp. It
/// stays with the field.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeepTalk {
    /// It has knocked on the slab.
    knocked: bool,
    /// Somebody has answered it there.
    sat: bool,
    /// The turn its patience, or its counting, is at an end.
    until: Option<u64>,
    counting: bool,
    /// Somebody has answered it in its hall.
    greeted: bool,
}

/// `data/text/deep_talk.ron`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    speakers: BTreeMap<String, (String, String)>,
    greetings: BTreeMap<String, String>,
    to_her: String,
    to_him: String,
    lines: BTreeMap<String, String>,
}

fn text() -> &'static Text {
    static TEXT: OnceLock<Text> = OnceLock::new();
    TEXT.get_or_init(|| {
        let source = crate::text::fill(include_str!("../../../data/text/deep_talk.ron"));
        ron::from_str(&source).expect("data/text/deep_talk.ron")
    })
}

pub(crate) fn line(key: &str) -> &'static str {
    text()
        .lines
        .get(key)
        .unwrap_or_else(|| panic!("data/text/deep_talk.ron: no line {key}"))
}

fn say(events: &mut Vec<Event>, key: &str) {
    events.push(Event::Message(line(key).into()));
}

/// The way round the king's fire to her.
pub(crate) fn to_her() -> &'static str {
    &text().to_her
}

impl World {
    pub(crate) fn has_heard(&self, id: &str) -> bool {
        self.quests.camp.heard.contains_key(&Key::of(id))
    }

    fn wyrm_lives(&self) -> bool {
        matches!(self.story.wyrm_end, None | Some(WyrmEnd::Alive))
    }

    // ---- where they are ------------------------------------------------------

    /// The looter stands at the slab, and it is shut.
    pub(crate) fn at_the_slab(&self) -> bool {
        self.depths.as_ref().is_some_and(|d| {
            self.deep_sealed() && self.structure(d.seal).pos.is_adjacent(self.player().pos)
        })
    }

    /// The slab can be spoken through.
    pub(crate) fn slab_talks(&self, s: StructureId) -> bool {
        self.structure(s).kind == StructureKind::DeepSeal
            && self.depths.as_ref().is_some_and(|d| d.seal == s)
            && self.within_deep(Who::Wyrm)
    }

    fn place_of(&self, who: Who) -> Option<Place> {
        if who == Who::Wyrm {
            return if self.at_the_slab() {
                Some(Place::Slab)
            } else {
                Some(Place::Hall)
            };
        }
        let here = self.player().pos;
        Some(if self.audience_waiting() {
            Place::Fire
        } else if self.in_the_hall(here) {
            Place::Hall
        } else if self.is_open_sky(here.level) {
            Place::Sky
        } else {
            Place::Dark
        })
    }

    pub(crate) fn within_deep(&self, who: Who) -> bool {
        let here = self.player().pos;
        match who {
            Who::Wyrm => {
                self.at_the_slab()
                    || self.deep_talk.until.is_some()
                        && !self.deep_talk.counting
                        && self.the_wyrm().is_some_and(|w| {
                            self.actor(w).alive && self.actor(w).pos.level == here.level
                        })
            }
            Who::Maelis => {
                self.audience_waiting() && !self.story.princess.lost
                    || self.princess_awake()
                        && !self.carrying_princess()
                        && self
                            .princess_at()
                            .is_some_and(|p| p.level == here.level && p.distance(here) <= 2)
            }
            _ => false,
        }
    }

    // ---- the page ------------------------------------------------------------

    pub(crate) fn deep_speaker(&self, who: Who) -> (String, String, Portrait) {
        let place = self.place_of(who).unwrap_or(Place::Dark);
        let key = match (who, place) {
            (Who::Wyrm, Place::Slab) => "Slab",
            (Who::Wyrm, _) => "Hall",
            (_, Place::Sky) => "Sky",
            (_, Place::Fire) => "Fire",
            _ => "Maelis",
        };
        let (name, title) = text().speakers[key].clone();
        let face = match (who, place) {
            (Who::Wyrm, Place::Slab) => Portrait::Slab,
            (Who::Wyrm, _) => Portrait::Wyrm,
            _ => Portrait::Maelis,
        };
        (name, title, face)
    }

    fn deep_greeting(&self, who: Who) -> &'static str {
        let t = &self.deep_talk;
        let place = self.place_of(who).unwrap_or(Place::Dark);
        let known = self.riddle_answered("wy_s1") || self.has_heard("wy_open");
        let key = match (who, place) {
            (Who::Wyrm, Place::Slab) => match () {
                _ if self.riddle_answered("wy_s3") => "slab_done",
                _ if known => "slab_again",
                _ if t.sat => "slab_heir",
                _ => "slab_first",
            },
            (Who::Wyrm, _) => match () {
                _ if self.fondness(who) < 4 => "hall_dull",
                _ if self.riddle_answered("wy_h2") && self.fondness(who) >= 8 => "hall_fond",
                _ if t.greeted => "hall_again",
                _ if known => "hall_met",
                _ => "hall_first",
            },
            (_, Place::Hall) if self.wyrm_lives() => "hall_free",
            (_, Place::Hall) => "hall_over",
            (_, Place::Sky) if self.riddle_answered("mae_what") => "sky_again",
            (_, Place::Sky) => "sky",
            (_, Place::Fire) => "fire",
            _ => "dark",
        };
        &text().greetings[key]
    }

    pub(crate) fn deep_page(&self, who: Who) -> Option<Dialogue> {
        if !self.within_talk(who) {
            return None;
        }
        let (name, place, portrait) = self.deep_speaker(who);
        let mut replies = self.talk_roots(who);
        replies.push(self.parting(who));
        Some(Dialogue {
            name,
            place,
            portrait,
            line: self.deep_greeting(who).into(),
            replies,
            detail: self.talk_refusals(who, None),
        })
    }

    /// The last reply of a page. At the king's fire it leads back to him.
    pub(crate) fn parting(&self, who: Who) -> Reply {
        let (words, next) = if who == Who::Maelis && self.audience_waiting() {
            (&text().to_him, Next::Page(Topic::Audience(None)))
        } else {
            (&crate::leads::text().leave, Next::Leave)
        };
        Reply {
            words: words.clone(),
            check: None,
            next,
        }
    }

    // ---- riddles -------------------------------------------------------------

    /// One of the answers to a riddle has been given.
    pub(crate) fn riddle_answered(&self, id: &str) -> bool {
        node(Key::of(id)).is_some_and(|n| n.then.iter().any(|a| self.has_heard(a)))
    }

    /// An answer to a riddle that has had another answer.
    pub(crate) fn riddle_over(&self, n: &Node) -> bool {
        matches!(n.does, Some(Does::Right | Does::Wrong))
            && crate::leads::text().talk.iter().any(|r| {
                r.then.contains(&n.id) && r.then.iter().any(|a| *a != n.id && self.has_heard(a))
            })
    }

    /// Nodes heard that do one of these, in the hall or anywhere.
    fn said_that(&self, does: &[Does], hall: bool) -> u64 {
        self.quests
            .camp
            .heard
            .keys()
            .filter_map(|k| node(*k))
            .filter(|n| n.does.is_some_and(|d| does.contains(&d)))
            .filter(|n| !hall || n.id.starts_with("wy_h"))
            .count() as u64
    }

    /// The Wyrm owes a true answer, and has one left to give.
    fn wyrm_owes(&self) -> bool {
        let tells = [Does::Tell, Does::TellNails];
        self.said_that(&[Does::Right], false) > self.said_that(&tells, false)
            && node(Key::of("wy_owe")).is_some_and(|n| {
                n.then.iter().any(|id| {
                    !self.has_heard(id)
                        && (id != "wy_t_hands" || !self.hands_for_the_end().is_empty())
                })
            })
    }

    pub(crate) fn deep_condition(&self, who: Who, c: &If) -> bool {
        match c {
            If::At(any) => self.place_of(who).is_some_and(|p| any.contains(&p)),
            If::Answered(id) => self.riddle_answered(id),
            If::Unanswered(id) => !self.riddle_answered(id),
            If::Owed => self.wyrm_owes(),
            If::HandsLeft => !self.hands_for_the_end().is_empty(),
            If::TrueName => self.knows_whole_name(),
            If::WyrmLives => self.wyrm_lives(),
            If::WyrmGone => self.story.wyrm_end.is_some_and(|e| e.ended()),
            If::KnowsNotWho => !self.knows_who(),
            If::SisterLoose => self.her_crown().is_none(),
            If::SisterDead => self.her_crown() == Some(Crown::Beaten),
            If::SisterCrowned => self.her_crown() == Some(Crown::Taken),
            _ => false,
        }
    }

    /// {hand} and {field} in what the Wyrm says of its hands.
    pub(crate) fn deep_words(&self, words: String) -> String {
        if !words.contains("{hand}") {
            return words;
        }
        let left = self.hands_for_the_end();
        let (hand, field) = left.first().map_or_else(
            || ("nobody".to_string(), "these mounds".to_string()),
            |(slot, kind)| (kind.title().to_string(), self.field_named(*slot)),
        );
        words.replace("{hand}", &hand).replace("{field}", &field)
    }

    /// Does what a node promises. True when the speaker has got up.
    pub(crate) fn deep_deed(&mut self, does: Does, events: &mut Vec<Event>) -> bool {
        let r = &rules().deep_talk;
        match does {
            Does::Wrong => {
                let dread = if self.at_the_slab() {
                    r.wrong.0
                } else {
                    r.wrong.1
                };
                self.add_dread(dread, events);
            }
            Does::TellNails if self.in_the_hall(self.player().pos) => self.anchors_marked(events),
            Does::Steady => {
                let p = self.player_mut();
                p.dread = (p.dread - r.steadies).max(0);
            }
            Does::Stump => self.story.breath_stilled_until = self.turn() + r.stumped,
            Does::Begin => {
                let (least, each, most) = r.count;
                let count = least + each * self.said_that(&[Does::Right], true);
                self.deep_talk.until = Some(self.turn() + count.min(most));
                self.deep_talk.counting = true;
                return true;
            }
            _ => {}
        }
        false
    }

    /// Anything said to the Wyrm keeps it sitting.
    pub(crate) fn spoken_to(&mut self, who: Who) {
        if who != Who::Wyrm {
            return;
        }
        let patience = self.turn() + rules().deep_talk.waits;
        if self.at_the_slab() {
            self.deep_talk.sat = true;
        } else if let Some(until) = self.deep_talk.until.as_mut() {
            if !self.deep_talk.counting {
                *until = (*until).max(patience);
                self.deep_talk.greeted = true;
            }
        }
    }

    // ---- in its hall ---------------------------------------------------------

    /// It has woken to somebody who only walked in: it asks them to play.
    pub(crate) fn wyrm_invites(&mut self, events: &mut Vec<Event>) {
        self.deep_talk.until = Some(self.turn() + rules().deep_talk.waits);
        self.deep_talk.counting = false;
        self.stop_travel(events);
        events.push(Event::Dialogue(Topic::Below(Who::Wyrm)));
    }

    /// The hall is as it was, and nobody has raised a hand to it.
    pub(crate) fn wyrm_unprovoked(&self, id: ActorId) -> bool {
        self.actor(id).hits_taken == 0
            && !self.princess_free()
            && self.pillars_standing() == 4
            && self.anchors_holding() == 3
    }

    /// Whether it sits still this turn.
    pub(crate) fn wyrm_sits(&mut self, id: ActorId, events: &mut Vec<Event>) -> bool {
        let Some(until) = self.deep_talk.until else {
            return false;
        };
        if !self.wyrm_unprovoked(id) {
            self.wyrm_gets_up("broken", events);
            return false;
        }
        if self.turn() >= until {
            let why = if self.deep_talk.counting {
                "counted"
            } else {
                "quiet"
            };
            self.wyrm_gets_up(why, events);
            return false;
        }
        true
    }

    fn wyrm_gets_up(&mut self, why: &str, events: &mut Vec<Event>) {
        self.deep_talk.until = None;
        self.deep_talk.counting = false;
        let level = self.depths.as_ref().map(|d| d.level as usize);
        if level == Some(self.player().pos.level) {
            say(events, why);
        }
    }

    /// A blow at it in the middle of a game, whatever came of it.
    pub(crate) fn wyrm_struck(&mut self, id: ActorId, events: &mut Vec<Event>) {
        if self.actor(id).kind == ActorKind::LichDragon && self.deep_talk.until.is_some() {
            self.wyrm_gets_up("broken", events);
        }
    }

    /// After every action: it knocks on the slab, once.
    pub(crate) fn deep_talk_settle(&mut self, events: &mut Vec<Event>) {
        if self.deep_talk.knocked || self.region.is_none() || !self.deep_sealed() {
            return;
        }
        let Some(seal) = self.depths.as_ref().map(|d| self.structure(d.seal).pos) else {
            return;
        };
        let here = self.player().pos;
        if seal.level == here.level && seal.distance(here) <= 3 && self.is_visible(seal) {
            self.deep_talk.knocked = true;
            self.stop_travel(events);
            say(events, "knock");
        }
    }

    // ---- what was learned is worth something ---------------------------------

    /// It breathes in first.
    pub(crate) fn breath_warning(&self) -> Option<Modifier> {
        self.has_heard("wy_t_breath")
            .then(|| Modifier::new("it breathes in first", rules().deep_talk.breath_in))
    }

    /// The man who made the left-hand cuff was drunk.
    pub(crate) fn cuff_modifier(&self) -> Option<Modifier> {
        self.has_heard("wy_t_her")
            .then(|| Modifier::new("the left-hand cuff", rules().deep_talk.cuff))
    }

    /// What was said to her about it on the way home.
    pub(crate) fn asked_before(&self) -> Option<(&'static str, i32)> {
        let r = &rules().deep_talk;
        if self.has_heard("mae_never") {
            Some(("you said that you would not", r.pressed))
        } else if self.has_heard("mae_written") {
            Some(("\"what's written down\"", r.pressed))
        } else if self.has_heard("mae_slept") {
            Some(("you said that you would wait", r.waited))
        } else {
            None
        }
    }

    // ---- the test scripts ----------------------------------------------------

    /// "slab" stands the looter at the slab; "sky" and "dark" stand them
    /// with the freed princess where the moor starts and at the stair to
    /// the deep; "enough" has the Wyrm lose its patience.
    pub fn qa_deep_talk(&mut self, what: &str) -> Option<Vec<Event>> {
        let mut events = Vec::new();
        match what {
            "slab" => {
                let seal = self.structure(self.depths.as_ref()?.seal).pos;
                let at = crate::field::free_beside(self, seal)?;
                self.player_mut().pos = at;
            }
            "sky" | "dark" => {
                let her = self.the_princess()?;
                let from = match what {
                    "sky" => self.camp.trailhead?,
                    _ => self.depths.as_ref()?.stair,
                };
                self.player_mut().pos = crate::field::free_beside(self, from)?;
                let at = self.free_near(self.player().pos, 2)?;
                self.actors[her.0 as usize].pos = at;
                let d = self.depths.as_mut()?;
                (d.wyrm.chains_off, d.wyrm.awake, d.wyrm.carried) = (true, true, false);
                d.wyrm.bound = false;
            }
            "enough" => self.deep_talk.until = Some(self.turn()),
            _ => return None,
        }
        self.refresh_sight();
        self.deep_talk_settle(&mut events);
        Some(events)
    }

    pub fn deep_talk_line(&self) -> String {
        let t = &self.deep_talk;
        format!(
            "knocked {} sat {} waiting {} counting {} right {} owed {}",
            t.knocked,
            t.sat,
            t.until.map_or(0, |u| u.saturating_sub(self.turn())),
            t.counting,
            self.said_that(&[Does::Right], false),
            self.wyrm_owes()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::depths::tests::deep_field;
    use crate::entity::OpenState;
    use crate::region::Region;
    use crate::task::Job;
    use crate::world::{Interaction, InteractionTarget};

    fn field() -> World {
        let mut w = deep_field(7);
        w.region = Some(Region::new(7));
        w.no_wandering = true;
        w.story.act = 3;
        w
    }

    fn told(events: &[Event], key: &str) -> bool {
        events.contains(&Event::Message(line(key).into()))
    }

    fn page(w: &World, who: Who) -> Dialogue {
        w.dialogue(&Topic::Below(who)).expect("a page")
    }

    fn asks(events: &[Event], who: Who) -> bool {
        events.contains(&Event::Dialogue(Topic::Below(who)))
    }

    fn offered(page: &Dialogue, id: &str) -> bool {
        page.replies.iter().any(|r| {
            matches!(r.next, Next::Act(Action::Say(k)) | Next::Page(Topic::Talk(k)) if k == Key::of(id))
        })
    }

    fn says(w: &mut World, id: &str) -> Vec<Event> {
        let events = w.perform(Action::Say(Key::of(id)));
        assert!(!events.contains(&Event::Blocked), "{id}: {events:?}");
        assert!(w.has_heard(id), "{id}: {events:?}");
        events
    }

    fn slab() -> World {
        let mut w = field();
        w.qa_deep_talk("slab").unwrap();
        w
    }

    /// The looter has walked into the hall and been asked to play.
    fn asked_to_play() -> World {
        let mut w = field();
        w.qa_the_wyrm("hall 9").unwrap();
        let events = w.perform(Action::Wait);
        assert!(asks(&events, Who::Wyrm), "{events:?}");
        assert!(w.deep_talk.until.is_some());
        w
    }

    /// Lets turns pass until it gets up, or says that it did not.
    fn until_it_gets_up(w: &mut World, why: &str) -> Option<u64> {
        let from = w.turn();
        for _ in 0..30 {
            let events = w.perform(Action::Wait);
            if told(&events, why) {
                return Some(w.turn() - from);
            }
            assert!(w.deep_talk.until.is_some(), "it got up for another reason");
        }
        None
    }

    #[test]
    fn the_words_are_all_there() {
        let t = text();
        for key in ["Slab", "Hall", "Maelis", "Sky", "Fire"] {
            assert!(t.speakers.contains_key(key), "{key}");
        }
        for key in ["knock", "quiet", "counted", "broken", "nails", "breath_in"] {
            assert!(!line(key).contains(['[', '\u{2014}']), "{key}");
        }
        for (key, said) in &t.greetings {
            assert!(!said.contains(['[', '{', '\u{2014}']), "{key}: {said}");
            assert!(said.chars().count() <= 760, "{key}");
        }
    }

    #[test]
    fn every_riddle_has_one_right_answer_and_a_wrong_one() {
        let nodes = &crate::leads::text().talk;
        for id in [
            "wy_s1", "wy_s2", "wy_s3", "wy_h1", "wy_h2", "wy_h3", "wy_h4",
        ] {
            let n = nodes.iter().find(|n| n.id == id).expect(id);
            let does: Vec<Does> = n
                .then
                .iter()
                .map(|a| node(Key::of(a)).unwrap().does.expect("it is judged"))
                .collect();
            let right = does.iter().filter(|d| **d == Does::Right).count();
            assert_eq!(right, 1, "{id}");
            assert_eq!(
                does.len() - right,
                does.iter().filter(|d| **d == Does::Wrong).count()
            );
        }
    }

    #[test]
    fn it_knocks_once_and_plays_through_the_slab() {
        let mut w = field();
        let events = w.qa_deep_talk("slab").unwrap();
        assert!(told(&events, "knock"), "{events:?}");
        assert!(!told(&w.perform(Action::Wait), "knock"), "once");
        let seal = w.depths.as_ref().unwrap().seal;
        let at = w.structure(seal).pos;
        let talk = (InteractionTarget::Structure(seal), Interaction::Talk);
        assert!(w.interactions_at(at).contains(&talk));
        let events = w.perform(Action::Interact(talk.0, talk.1));
        assert!(asks(&events, Who::Wyrm), "{events:?}");
        let first = page(&w, Who::Wyrm);
        assert_eq!(first.name, "A voice");
        assert!(first.portrait == Portrait::Slab);
        assert_eq!(first.line, text().greetings["slab_first"]);
        assert!(offered(&first, "wy_s1") && !offered(&first, "wy_s2"));
        assert!(!offered(&first, "wy_h1") && !offered(&first, "wy_enough"));
        assert!(!offered(&first, "wy_owe"), "it owes nothing yet");

        // A wrong answer is a little dread, and the riddle is gone.
        let dread = w.player().dread;
        says(&mut w, "wy_s1_bucket");
        assert!(w.player().dread > dread);
        let next = page(&w, Who::Wyrm);
        assert!(!offered(&next, "wy_s1") && offered(&next, "wy_s2"));
        assert!(!offered(&next, "wy_owe"));
        assert_eq!(next.line, text().greetings["slab_again"]);
        // It is asked once: the other answers are not to be had any more.
        assert_eq!(
            w.perform(Action::Say(Key::of("wy_s1_me"))),
            [Event::Blocked]
        );

        // A right one earns one true thing, and only one.
        says(&mut w, "wy_s2_holes");
        assert!(offered(&page(&w, Who::Wyrm), "wy_owe"));
        says(&mut w, "wy_t_castle");
        assert!(!offered(&page(&w, Who::Wyrm), "wy_owe"));
        assert_eq!(
            w.perform(Action::Say(Key::of("wy_t_fear"))),
            [Event::Blocked]
        );
        says(&mut w, "wy_s3_asleep");
        assert!(w.lore.journal.contains(&"wy_s3_asleep".to_string()));
        assert_eq!(page(&w, Who::Wyrm).line, text().greetings["slab_done"]);

        // Nothing is said through a slab that is open, or from afar.
        w.structures[seal.0 as usize].state = OpenState::Open;
        assert!(w.dialogue(&Topic::Below(Who::Wyrm)).is_none());
        assert_eq!(
            w.perform(Action::Say(Key::of("wy_t_fear"))),
            [Event::Blocked]
        );
    }

    #[test]
    fn the_next_looter_finds_it_sorry_for_the_last() {
        let mut w = slab();
        says(&mut w, "wy_s1_me");
        w.quests.camp.heard.clear();
        let first = page(&w, Who::Wyrm);
        assert_eq!(first.line, text().greetings["slab_heir"]);
        assert!(offered(&first, "wy_s1"));
        let bytes = postcard::to_allocvec(&w).unwrap();
        assert_eq!(postcard::from_bytes::<World>(&bytes).unwrap(), w);
    }

    #[test]
    fn it_sits_still_for_a_guest_and_not_for_ever() {
        let mut w = asked_to_play();
        let wyrm = w.the_wyrm().unwrap();
        let at = w.actor(wyrm).pos;
        assert_eq!(page(&w, Who::Wyrm).line, text().greetings["hall_first"]);
        // It is too dark to see it, and it can be answered all the same.
        assert!(w
            .interactions_at(w.player().pos)
            .contains(&(InteractionTarget::Actor(wyrm), Interaction::Talk)));
        for _ in 0..4 {
            w.perform(Action::Wait);
            assert_eq!(w.actor(wyrm).pos, at);
        }
        // What is said to it starts the waiting over.
        says(&mut w, "wy_eat");
        assert_eq!(page(&w, Who::Wyrm).line, text().greetings["hall_again"]);
        let waited = until_it_gets_up(&mut w, "quiet").expect("it does not wait for ever");
        assert!(waited >= rules().deep_talk.waits, "{waited}");
        assert!(w.dialogue(&Topic::Below(Who::Wyrm)).is_none());
        w.perform(Action::Wait);
        assert!(w.dialogue(&Topic::Below(Who::Wyrm)).is_none(), "nor again");
    }

    #[test]
    fn it_counts_for_longer_for_everything_that_was_answered() {
        let mut w = asked_to_play();
        says(&mut w, "wy_enough");
        assert!(w.dialogue(&Topic::Below(Who::Wyrm)).is_none());
        let short = until_it_gets_up(&mut w, "counted").unwrap();

        let mut w = asked_to_play();
        for id in [
            "wy_h1_shadow",
            "wy_h2_breath",
            "wy_h3_daughters",
            "wy_h4_yes",
        ] {
            says(&mut w, id);
        }
        says(&mut w, "wy_enough");
        let long = until_it_gets_up(&mut w, "counted").unwrap();
        let (_, each, _) = rules().deep_talk.count;
        assert_eq!(long, short + 4 * each);
    }

    #[test]
    fn a_blow_or_a_broken_chain_ends_the_game_at_once() {
        let mut w = asked_to_play();
        let wyrm = w.the_wyrm().unwrap();
        let mut events = Vec::new();
        w.gate_struck(wyrm, &mut events);
        assert!(told(&events, "broken"), "{events:?}");
        assert!(w.dialogue(&Topic::Below(Who::Wyrm)).is_none());

        let mut w = asked_to_play();
        w.qa_steal("chains").unwrap();
        assert!(told(&w.perform(Action::Wait), "broken"));

        // Hurt from outside, it never asks.
        let mut w = field();
        w.qa_the_wyrm("hurt 1").unwrap();
        w.qa_the_wyrm("hall 9").unwrap();
        assert!(!asks(&w.perform(Action::Wait), Who::Wyrm));
        assert!(w.deep_talk.until.is_none());
    }

    #[test]
    fn it_tells_where_the_spikes_are() {
        // Told in the hall, they are seen at once.
        let mut w = asked_to_play();
        says(&mut w, "wy_h1_shadow");
        assert!(told(&says(&mut w, "wy_t_holds"), "nails"));
        assert!(!told(&w.perform(Action::Wait), "nails"));

        // Told through the slab, on coming in.
        let mut w = slab();
        says(&mut w, "wy_s1_me");
        assert!(!told(&says(&mut w, "wy_t_holds"), "nails"));
        let events = w.qa_the_wyrm("hall 9").unwrap();
        assert!(told(&events, "nails"), "{events:?}");
        assert_eq!(page_after_waking(&mut w), text().greetings["hall_met"]);
    }

    fn page_after_waking(w: &mut World) -> String {
        w.perform(Action::Wait);
        page(w, Who::Wyrm).line
    }

    #[test]
    fn what_it_told_is_worth_something() {
        let mut w = asked_to_play();
        assert!(w.breath_warning().is_none() && w.cuff_modifier().is_none());
        let before = w.task_chance(Job::StrikeChains);
        says(&mut w, "wy_h1_shadow");
        says(&mut w, "wy_t_breath");
        says(&mut w, "wy_h2_breath");
        says(&mut w, "wy_t_her");
        assert!(w.breath_warning().is_some_and(|m| m.value > 0));
        assert!(w.task_chance(Job::StrikeChains) > before);
        assert!(w
            .task_modifiers(Job::BreakAnchor)
            .iter()
            .all(|m| !m.label.contains("cuff")));
    }

    #[test]
    fn it_names_a_hand_that_still_stands_and_where() {
        let mut w = asked_to_play();
        says(&mut w, "wy_h1_shadow");
        let hands = w.hands_for_the_end();
        let owe = w.dialogue(&Topic::Talk(Key::of("wy_owe"))).unwrap();
        assert_eq!(offered(&owe, "wy_t_hands"), !hands.is_empty());
        w.qa_gathering("region").unwrap();
        if let Some((slot, kind)) = w.hands_for_the_end().first() {
            let said = w.deep_words("{hand} under {field}".into());
            assert_eq!(
                said,
                format!("{} under {}", kind.title(), w.field_named(*slot))
            );
        }
        assert!(!w.deep_words("{hand} under {field}".into()).contains('{'));
    }

    #[test]
    fn the_riddle_it_cannot_answer_costs_its_breath() {
        let mut w = asked_to_play();
        says(&mut w, "wy_h1_shadow");
        let mine = w.dialogue(&Topic::Talk(Key::of("wy_mine"))).unwrap();
        assert!(!offered(&mine, "wy_m_yours"), "its name is not known");
        w.qa_thread("Wyrm");
        while w.qa_thread("Wyrm") {}
        assert!(w.knows_whole_name());
        assert!(!w.wyrm_breath_stilled());
        says(&mut w, "wy_m_yours");
        assert!(w.wyrm_breath_stilled());
        assert!(w.deep_talk.until.is_some(), "it goes on sitting there");
    }

    #[test]
    fn she_talks_once_she_is_on_her_feet() {
        let mut w = field();
        assert!(w.dialogue(&Topic::Below(Who::Maelis)).is_none());
        w.qa_the_wyrm("her").unwrap();
        assert!(w.dialogue(&Topic::Below(Who::Maelis)).is_none(), "asleep");
        w.qa_deep_talk("sky").unwrap();
        let her = w.the_princess().unwrap();
        let at = w.actor(her).pos;
        w.player_mut().dread = 5;
        let p = page(&w, Who::Maelis);
        assert!(p.portrait == Portrait::Maelis);
        assert_eq!(p.line, text().greetings["sky"]);
        assert!(p.replies.len() <= 9, "{}", p.replies.len());
        assert!(offered(&p, "mae_what") && !offered(&p, "mae_father"));
        if at.is_adjacent(w.player().pos) {
            assert!(w
                .interactions_at(at)
                .contains(&(InteractionTarget::Actor(her), Interaction::Talk)));
        }
        says(&mut w, "mae_sleeve");
        assert_eq!(w.player().dread, 5 - rules().deep_talk.steadies);
        assert!(!offered(&page(&w, Who::Maelis), "mae_hurt"), "one bandage");
        says(&mut w, "mae_grouse");
        let p = page(&w, Who::Maelis);
        assert_eq!(p.line, text().greetings["sky_again"]);
        assert!(offered(&p, "mae_list") && !offered(&p, "mae_what"));
    }

    #[test]
    fn she_makes_way_when_walked_into() {
        let mut w = field();
        w.qa_deep_talk("sky").unwrap();
        let her = w.the_princess().unwrap();
        let mine = w.player().pos;
        let (dir, theirs) = crate::geom::Dir8::ALL
            .into_iter()
            .map(|d| (d, mine.offset(d.delta().0, d.delta().1)))
            .find(|(_, p)| w.is_passable(*p) && w.actor_at(*p).is_none_or(|a| a == her))
            .unwrap();
        w.actors[her.0 as usize].pos = theirs;
        w.perform(Action::Move(dir));
        assert_eq!(w.player().pos, theirs);
        assert!(w.actor(her).pos.distance(mine) <= 1);
    }

    #[test]
    fn what_was_said_on_the_way_home_is_remembered_at_the_fire() {
        for (id, better) in [
            ("mae_slept", true),
            ("mae_never", false),
            ("mae_written", false),
        ] {
            let mut w = field();
            w.qa_deep_talk("sky").unwrap();
            assert!(w.asked_before().is_none());
            says(&mut w, "mae_hand");
            assert!(w.asked_before().is_none());
            says(&mut w, id);
            let (_, by) = w.asked_before().unwrap();
            assert_eq!(by > 0, better, "{id}");
            // She asks once.
            assert!(!offered(&page(&w, Who::Maelis), "mae_reward"), "{id}");
        }
    }

    #[test]
    fn she_sits_at_the_kings_fire_and_the_way_back_is_to_him() {
        let bg = crate::Background::Thief;
        let mut w = World::new_practice(5, "Tess", bg.character(), Some(bg));
        w.region = Some(Region::new(5));
        w.no_wandering = true;
        w.qa_ending("act3").unwrap();
        w.qa_story("camp");
        w.qa_ending("home").unwrap();
        w.perform(Action::Wait);
        assert!(w.audience_waiting());
        let king = w.dialogue(&Topic::Audience(None)).unwrap();
        let round = king.replies.iter().find(|r| r.words == to_her()).unwrap();
        assert_eq!(round.next, Next::Page(Topic::Below(Who::Maelis)));
        let p = page(&w, Who::Maelis);
        assert_eq!(p.line, text().greetings["fire"]);
        assert!(offered(&p, "mae_father") && !offered(&p, "mae_what"));
        assert!(p.replies.len() <= 9);
        let back = p.replies.last().unwrap();
        assert_eq!(back.next, Next::Page(Topic::Audience(None)));
        let said = w.dialogue(&Topic::Talk(Key::of("mae_owe"))).unwrap();
        assert_eq!(said.replies.last().unwrap().next, back.next);
    }
}
