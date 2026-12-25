//! The four threads of lore (part 13c): the barrow builders, the death
//! goddess and her rites, the Wyrm and its true name, and the sorceress's
//! letters. Every fragment of `data/text/lore.ron` may belong to one; a
//! thread pays out once at three pieces read and once at six.
//!
//! Numbers are in `data/threads.ron`, words in `data/text/threads.ron`.
//! What has been paid goes with the looter's lore (`Lore.paid`), which the
//! next looter inherits with the journal.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::actor::{ActorId, ActorKind};
use crate::camp::{Deal, Offer};
use crate::check::Difficulty;
use crate::geom::GridPos;
use crate::loot::{Rank, TombState};
use crate::maze::MAZE;
use crate::rite::RiteId;
use crate::text::{text, Fragment};
use crate::world::{Event, World};

/// A thread of the story's lore.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Thread {
    Builders,
    Goddess,
    Wyrm,
    Letters,
}

impl Thread {
    pub const ALL: [Thread; 4] = [Self::Builders, Self::Goddess, Self::Wyrm, Self::Letters];

    /// Its key in the words file.
    pub fn key(self) -> &'static str {
        match self {
            Self::Builders => "Builders",
            Self::Goddess => "Goddess",
            Self::Wyrm => "Wyrm",
            Self::Letters => "Letters",
        }
    }

    /// What the thread is about, for the journal.
    pub fn name(self) -> &'static str {
        &words().names[self.key()]
    }
}

/// A district theme whose stones give one thread first.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub theme: String,
    pub thread: Thread,
}

/// The numbers of `data/threads.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThreadRules {
    pub first: u8,
    pub whole: u8,
    pub old_tongue: i32,
    pub cleansing_share: u32,
    pub places: Vec<Place>,
    pub builders_tier: u8,
    pub wyrm_tier: u8,
    pub priest_reach: u32,
    pub letter_errand: u8,
    pub letter_gang_act: u8,
    pub letter_keepers_trust: u8,
    pub name_difficulty: Difficulty,
    pub name_defence: i32,
    pub name_breath_turns: u64,
    pub name_fail_dread: i32,
    pub name_reach: u32,
}

/// A journal entry a thread writes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub text: String,
}

/// The words of `data/text/threads.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThreadText {
    pub names: BTreeMap<String, String>,
    pub first: BTreeMap<String, String>,
    pub whole: BTreeMap<String, String>,
    pub rite_learned: String,
    pub weakness: Entry,
    pub false_tomb: String,
    pub false_marked: String,
    pub letter_errand: String,
    pub letter_gang: String,
    pub letter_keepers: String,
    pub letter_item: String,
    pub letter_spent: String,
    pub hand_piece: String,
    pub her_label: String,
    pub her_offer: String,
    pub her_lines: Vec<String>,
    pub keepers_label: String,
    pub keepers_offer: String,
    pub keepers_lines: Vec<String>,
    pub name_said: String,
    pub name_failed: String,
    pub name_breath_back: String,
}

impl ThreadText {
    fn fill(&mut self) {
        let fix = |s: &mut String| *s = crate::text::fill(s);
        self.names.values_mut().for_each(fix);
        self.first.values_mut().for_each(fix);
        self.whole.values_mut().for_each(fix);
        self.her_lines.iter_mut().for_each(fix);
        self.keepers_lines.iter_mut().for_each(fix);
        fix(&mut self.weakness.text);
    }
}

pub fn parse(rules: &str, words: &str) -> Result<(ThreadRules, ThreadText), String> {
    let at = |file: &str, e: ron::error::SpannedError| {
        format!(
            "{file}, line {}, column {}: {}",
            e.span.start.line, e.span.start.col, e.code
        )
    };
    let r: ThreadRules = ron::from_str(rules).map_err(|e| at("data/threads.ron", e))?;
    let t: ThreadText = ron::from_str(words).map_err(|e| at("data/text/threads.ron", e))?;
    if r.first == 0 || r.whole <= r.first {
        return Err(
            "data/threads.ron: a thread pays first at some pieces and again at more".into(),
        );
    }
    if r.cleansing_share > 100 {
        return Err("data/threads.ron: the cleansing share is out of a hundred".into());
    }
    for thread in Thread::ALL {
        for (what, map) in [
            ("names", &t.names),
            ("first", &t.first),
            ("whole", &t.whole),
        ] {
            if !map.contains_key(thread.key()) {
                return Err(format!(
                    "data/text/threads.ron: `{what}` has nothing for {}",
                    thread.key()
                ));
            }
        }
    }
    if t.her_lines.is_empty() || t.keepers_lines.is_empty() {
        return Err("data/text/threads.ron: she and the keepers must have something to say".into());
    }
    Ok((r, t))
}

static THREADS: OnceLock<(ThreadRules, ThreadText)> = OnceLock::new();

fn threads_data() -> &'static (ThreadRules, ThreadText) {
    THREADS.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let from_disk = cfg!(debug_assertions) && root.join("threads.ron").exists();
        let read = |name: &str, built_in: &str| {
            if from_disk {
                std::fs::read_to_string(root.join(name)).unwrap_or_else(|_| built_in.to_string())
            } else {
                built_in.to_string()
            }
        };
        let rules = read("threads.ron", include_str!("../../../data/threads.ron"));
        let words = read(
            "text/threads.ron",
            include_str!("../../../data/text/threads.ron"),
        );
        let (r, mut t) =
            parse(&rules, &words).unwrap_or_else(|e| panic!("The game's data does not load. {e}"));
        t.fill();
        (r, t)
    })
}

pub fn rules() -> &'static ThreadRules {
    &threads_data().0
}

pub fn words() -> &'static ThreadText {
    &threads_data().1
}

/// The fragments of one thread, in the file's order.
pub fn fragments_of(thread: Thread) -> impl Iterator<Item = &'static Fragment> {
    text()
        .lore
        .fragments
        .iter()
        .filter(move |f| f.thread == Some(thread))
}

/// The journal entry a thread wrote, by id.
pub fn entry(id: &str) -> Option<(String, String)> {
    let w = &words().weakness;
    (w.id == id).then(|| (w.title.clone(), w.text.clone()))
}

fn say(events: &mut Vec<Event>, line: impl Into<String>) {
    events.push(Event::Message(line.into()));
}

impl World {
    /// How many pieces of a thread are in the journal.
    pub fn thread_count(&self, thread: Thread) -> usize {
        fragments_of(thread)
            .filter(|f| self.lore.journal.contains(&f.id))
            .count()
    }

    /// Whether a thread has paid out at a count (three or six).
    pub fn thread_paid(&self, thread: Thread, at: u8) -> bool {
        self.lore.paid.contains(&(thread, at))
    }

    /// What reading the old tongue adds to Lore.
    pub(crate) fn old_tongue(&self) -> i32 {
        if self.thread_paid(Thread::Builders, rules().first) {
            rules().old_tongue
        } else {
            0
        }
    }

    /// A witch's price for cleansing or lifting a curse, after what the
    /// goddess's thread takes off it.
    pub(crate) fn cleansing_price(&self, price: u32) -> u32 {
        if self.thread_paid(Thread::Goddess, rules().first) {
            price * rules().cleansing_share / 100
        } else {
            price
        }
    }

    /// Whether the looter holds the Wyrm's whole true name.
    pub fn knows_whole_name(&self) -> bool {
        self.lore.name_parts.len() >= text().wyrm_name_parts.len()
    }

    /// Whether the letters have shown the looter the choice at the end.
    pub fn letters_whole(&self) -> bool {
        self.thread_paid(Thread::Letters, rules().whole)
    }

    /// Puts a piece of the story in the journal, with what it brings: a
    /// part of the name, and a thread's payout. False if it was there.
    pub(crate) fn add_fragment(&mut self, f: &'static Fragment, events: &mut Vec<Event>) -> bool {
        if self.lore.journal.contains(&f.id) {
            return false;
        }
        self.lore.journal.push(f.id.clone());
        say(events, format!("{}. {}", f.title, f.text));
        if let Some(part) = f.name_part {
            self.learn_name_part(part, events);
        }
        self.thread_payouts(events);
        true
    }

    fn learn_name_part(&mut self, part: u8, events: &mut Vec<Event>) {
        if self.lore.name_parts.contains(&part) {
            return;
        }
        self.lore.name_parts.push(part);
        self.lore.name_parts.sort_unstable();
        let name = &text().wyrm_name_parts;
        say(
            events,
            format!(
                "The {} part of the Wyrm's true name is in it: {}. You have {} of {} now.",
                crate::testament::ordinal(part as usize),
                name[part as usize],
                self.lore.name_parts.len(),
                name.len()
            ),
        );
    }

    /// Pays every thread what its count has earned and it has not had.
    pub(crate) fn thread_payouts(&mut self, events: &mut Vec<Event>) {
        let r = rules();
        for thread in Thread::ALL {
            let count = self.thread_count(thread);
            for at in [r.first, r.whole] {
                if count >= at as usize && !self.thread_paid(thread, at) {
                    self.lore.paid.push((thread, at));
                    self.pay_thread(thread, at == r.whole, events);
                }
            }
        }
    }

    fn pay_thread(&mut self, thread: Thread, whole: bool, events: &mut Vec<Event>) {
        let w = words();
        let said = if whole { &w.whole } else { &w.first };
        say(events, said[thread.key()].clone());
        match (thread, whole) {
            (Thread::Wyrm, false) => {
                if !self.lore.journal.contains(&w.weakness.id) {
                    self.lore.journal.push(w.weakness.id.clone());
                }
            }
            (Thread::Wyrm, true) => {
                for part in 0..text().wyrm_name_parts.len() as u8 {
                    self.learn_name_part(part, events);
                }
            }
            (Thread::Goddess, true) => {
                // The first rite of the book not yet known; a looter who
                // knows them all has nothing to learn.
                if let Some(rite) = RiteId::ALL
                    .into_iter()
                    .find(|r| !self.knows_ritual(crate::ritual::Ritual::from_legacy(*r)))
                {
                    self.learn_ritual(rite);
                    say(
                        events,
                        w.rite_learned
                            .replace("{rite}", crate::ritual::Ritual::from_legacy(rite).name()),
                    );
                }
            }
            // The rest work where they are asked about: the old tongue in
            // a Lore check, the witch's price, the district's false
            // tombs, her list and the last tomb.
            _ => {}
        }
    }

    /// The thread whose pieces a stone or seal read here gives first.
    pub(crate) fn thread_of_place(&self) -> Option<Thread> {
        let r = rules();
        let here = self.player().pos;
        if let Some(d) = self.district_at(here) {
            let theme = &d.theme().id;
            if let Some(p) = r.places.iter().find(|p| &p.theme == theme) {
                return Some(p.thread);
            }
        }
        let priest = self.structures().any(|(_, s)| {
            s.pos.level == here.level
                && s.pos.distance(here) <= r.priest_reach
                && s.burial.is_some_and(|b| b.rank == Rank::Priest)
        });
        if priest {
            return Some(Thread::Goddess);
        }
        let tier = self.district_at(here).map_or(1, |d| d.tier);
        if tier <= r.builders_tier {
            Some(Thread::Builders)
        } else if tier >= r.wyrm_tier {
            Some(Thread::Wyrm)
        } else {
            None
        }
    }

    /// The next of her letters not yet read, the earliest first.
    pub(crate) fn next_letter(&self) -> Option<&'static Fragment> {
        let mut open: Vec<&'static Fragment> = fragments_of(Thread::Letters)
            .filter(|f| !self.lore.journal.contains(&f.id))
            .collect();
        open.sort_by_key(|f| f.act);
        open.first().copied()
    }

    /// One of her letters comes into the looter's hands, by `line`. False
    /// when every letter is read.
    pub(crate) fn give_letter(&mut self, line: &str, events: &mut Vec<Event>) -> bool {
        let Some(f) = self.next_letter() else {
            return false;
        };
        say(events, line.to_string());
        self.add_fragment(f, events)
    }

    /// An errand done: from the `letter_errand`th on, a letter comes with
    /// her pay.
    pub(crate) fn letter_from_errand(&mut self, events: &mut Vec<Event>) {
        if self.story.errands >= rules().letter_errand {
            self.give_letter(&words().letter_errand, events);
        }
    }

    /// Whether the last of a gang of looters, fallen, carries a letter.
    pub(crate) fn gang_carries_letter(&self) -> bool {
        self.tells_story()
            && self.story.act >= rules().letter_gang_act
            && self.next_letter().is_some()
    }

    /// A folded letter read: the next of hers, or one already known.
    pub(crate) fn read_letter(&mut self, events: &mut Vec<Event>) {
        if !self.give_letter(&words().letter_item, events) {
            say(events, words().letter_spent.clone());
        }
    }

    /// The keepers' letter for this visit, once their trust allows.
    pub(crate) fn letter_from_keepers(&mut self, events: &mut Vec<Event>) {
        if self.story.trust < rules().letter_keepers_trust {
            return;
        }
        let visit = self.camp.visit;
        if self.story.keepers.letter_visit == Some(visit) {
            return;
        }
        let Some(f) = self.next_letter() else {
            return;
        };
        self.story.keepers.letter_visit = Some(visit);
        self.story.keepers.handed.push(f.id.clone());
        say(events, words().letter_keepers.clone());
        self.add_fragment(f, events);
    }

    /// A hand of the lich destroyed leaves a piece of the name not yet
    /// known: the fragment that carries it.
    pub(crate) fn leave_name_piece(&mut self, events: &mut Vec<Event>) {
        let unread = text().lore.fragments.iter().find(|f| {
            f.name_part
                .is_some_and(|p| !self.lore.name_parts.contains(&p))
                && !self.lore.journal.contains(&f.id)
        });
        if let Some(f) = unread {
            say(events, words().hand_piece.clone());
            self.add_fragment(f, events);
        }
    }

    /// The builders' whole plan: on first coming into a district, its
    /// robbers' tombs (rooms whose every burial was emptied long ago) are
    /// marked on the map.
    pub(crate) fn mark_false_tombs(&mut self, district: usize, events: &mut Vec<Event>) {
        if !self.thread_paid(Thread::Builders, rules().whole) {
            return;
        }
        let zone = district as u16 + 1;
        let note = words().false_tomb.clone();
        let mut found = Vec::new();
        for room in self
            .rooms
            .iter()
            .filter(|r| r.level as usize == MAZE && r.zone == zone)
        {
            let burials: Vec<TombState> = self
                .structures()
                .filter(|(_, s)| room.holds(s.pos))
                .filter_map(|(_, s)| s.burial.map(|b| b.state))
                .collect();
            if !burials.is_empty() && burials.iter().all(|s| *s == TombState::Plundered) {
                let (x, y, w, h) = room.rect;
                found.push(GridPos::new(MAZE, x + w / 2, y + h / 2));
            }
        }
        for pos in &found {
            self.marks.retain(|m| m.chalk || m.pos != *pos);
            self.marks.push(crate::travel::Mark {
                pos: *pos,
                chalk: false,
                text: note.clone(),
            });
        }
        if !found.is_empty() {
            say(
                events,
                words()
                    .false_marked
                    .replace("{n}", &found.len().to_string()),
            );
        }
    }

    /// Her list's row once three of her letters are read.
    pub(crate) fn her_talk_offer(&self) -> Option<Offer> {
        self.thread_paid(Thread::Letters, rules().first)
            .then(|| Offer {
                label: words().her_label.clone(),
                price: None,
                deal: Deal::Speak(0),
                live: true,
                note: words().her_offer.clone(),
            })
    }

    /// The keepers' row once three of her letters are read.
    pub(crate) fn keepers_talk_offer(&self) -> Option<Offer> {
        self.thread_paid(Thread::Letters, rules().first)
            .then(|| Offer {
                label: words().keepers_label.clone(),
                price: None,
                deal: Deal::Speak(1),
                live: true,
                note: words().keepers_offer.clone(),
            })
    }

    /// What she, or the keepers, say of her: the next line each time.
    pub(crate) fn speak_of_her(&mut self, to_keepers: bool, events: &mut Vec<Event>) {
        let w = words();
        let (lines, said) = if to_keepers {
            (&w.keepers_lines, &mut self.story.keepers.spoken)
        } else {
            (&w.her_lines, &mut self.story.her_spoken)
        };
        let line = lines[*said as usize % lines.len()].clone();
        *said = said.saturating_add(1);
        say(events, line);
    }

    /// Whether the looter can say the Wyrm's whole name to it from here.
    pub fn can_speak_wyrm_name(&self, actor: ActorId) -> bool {
        let a = self.actor(actor);
        a.kind == ActorKind::LichDragon
            && a.alive
            && !self.story.wyrm_named
            && self.knows_whole_name()
            && a.pos.level == self.player().pos.level
            && a.pos.distance(self.player().pos) <= rules().name_reach
    }

    /// Says the Wyrm's whole true name to its face: Lore at Severe.
    pub(crate) fn speak_wyrm_name(&mut self, actor: ActorId, events: &mut Vec<Event>) -> u32 {
        use crate::action::cost;
        if !self.can_speak_wyrm_name(actor) {
            say(events, "You have no name to say that it would know.");
            return cost::FREE;
        }
        let r = rules();
        let mut parts = Vec::new();
        let tongue = self.old_tongue();
        if tongue != 0 {
            parts.push(crate::check::Modifier::new("the old tongue", tongue));
        }
        let character = self.player().character.clone();
        let result = crate::check::check(
            &mut self.play_rng,
            &character,
            crate::rules::Skill::Lore,
            r.name_difficulty,
            parts,
        );
        let said = result.success;
        events.push(Event::Check(result));
        let here = self.player().pos;
        self.make_noise(
            here,
            6,
            crate::noise::Sound::Step,
            ActorId::PLAYER,
            true,
            events,
        );
        if said {
            self.story.wyrm_named = true;
            self.story.breath_stilled_until = self.turn() + r.name_breath_turns;
            say(events, words().name_said.clone());
        } else {
            self.player_mut().dread += r.name_fail_dread;
            say(events, words().name_failed.clone());
        }
        cost::WAIT
    }

    /// What its name spoken takes off the Wyrm's Defence.
    pub(crate) fn wyrm_name_eases(&self, target: ActorId) -> i32 {
        if self.story.wyrm_named && self.actor(target).kind == ActorKind::LichDragon {
            rules().name_defence
        } else {
            0
        }
    }

    /// The Wyrm's breath comes back when its time is out.
    pub(crate) fn wyrm_name_turn(&mut self, events: &mut Vec<Event>) {
        let until = self.story.breath_stilled_until;
        if until != 0 && self.turn() >= until {
            self.story.breath_stilled_until = 0;
            say(events, words().name_breath_back.clone());
        }
    }

    /// Whether the Wyrm's breath is stopped by its name.
    pub fn wyrm_breath_stilled(&self) -> bool {
        self.turn() < self.story.breath_stilled_until
    }

    /// The threads in a few words, for the journal's heading: pieces read
    /// of each, out of six.
    pub fn threads_summary(&self) -> String {
        let whole = rules().whole;
        let parts: Vec<String> = Thread::ALL
            .iter()
            .map(|t| {
                let short = match t {
                    Thread::Builders => "The builders",
                    Thread::Goddess => "The goddess",
                    Thread::Wyrm => "The Wyrm",
                    Thread::Letters => "Letters",
                };
                format!("{short} {} of {whole}", self.thread_count(*t))
            })
            .collect();
        parts.join("     ")
    }

    /// Where the threads stand, for the test scripts.
    pub fn threads_line(&self) -> String {
        let parts: Vec<String> = Thread::ALL
            .iter()
            .map(|t| {
                let paid = [rules().first, rules().whole]
                    .iter()
                    .filter(|at| self.thread_paid(*t, **at))
                    .count();
                format!("{} {} paid {paid}", t.key(), self.thread_count(*t))
            })
            .collect();
        format!(
            "{}; name {}; named {}",
            parts.join(", "),
            self.wyrm_name(),
            self.story.wyrm_named
        )
    }

    /// For the test scripts: stands the Wyrm a few paces from the looter,
    /// where its name can be said to it.
    pub fn qa_wyrm(&mut self) -> Option<ActorId> {
        let here = self.player().pos;
        let at = (3..=6)
            .flat_map(|d| [(d, 0), (-d, 0), (0, d), (0, -d)])
            .map(|(dx, dy)| here.offset(dx, dy))
            .find(|p| self.is_passable(*p) && self.actor_at(*p).is_none())?;
        let wyrm = self.spawn_actor(ActorKind::LichDragon, at)?;
        self.refresh_sight();
        Some(wyrm)
    }

    /// For the test scripts: puts one of her letters in the pack.
    pub fn qa_letter(&mut self) -> Option<crate::entity::ItemId> {
        self.hand(
            crate::loot::Find::plain(crate::entity::ItemKind::Letter),
            &mut Vec::new(),
        )
    }

    /// For the test scripts: reads the next unread piece of a thread
    /// ("Builders", "Goddess", "Wyrm", "Letters"). Says whether it could.
    pub fn qa_thread(&mut self, which: &str) -> bool {
        self.qa_thread_said(which).is_some()
    }

    /// As `qa_thread`, with what reading it said.
    pub fn qa_thread_said(&mut self, which: &str) -> Option<Vec<Event>> {
        let thread = Thread::ALL.into_iter().find(|t| t.key() == which)?;
        let f = fragments_of(thread).find(|f| !self.lore.journal.contains(&f.id))?;
        let mut events = Vec::new();
        self.add_fragment(f, &mut events);
        Some(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::camp::Trader;
    use crate::entity::{ItemKind, ItemLocation, StructureKind};
    use crate::world::{Interaction, InteractionTarget};

    fn data_files() -> (String, String) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        (
            std::fs::read_to_string(root.join("threads.ron")).unwrap(),
            std::fs::read_to_string(root.join("text/threads.ron")).unwrap(),
        )
    }

    fn storied() -> World {
        let bg = Background::Thief;
        let mut w = World::new_practice(7, "Tess", bg.character(), Some(bg));
        w.region = Some(crate::region::Region::new(7));
        w.no_wandering = true;
        w.perform(Action::Wait);
        w
    }

    fn said(events: &[Event], line: &str) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(line)))
    }

    /// Forces the next 2d6 to come up so.
    fn dice(w: &mut World, want: (i32, i32)) {
        for seed in 0..100_000 {
            let mut rng = crate::rng::Rng::new(seed);
            if (rng.range(1, 6), rng.range(1, 6)) == want {
                w.play_rng = crate::rng::Rng::new(seed);
                return;
            }
        }
        panic!("no seed rolls {want:?}");
    }

    #[test]
    fn the_files_load_and_every_thread_has_six_pieces() {
        let (r, t) = data_files();
        let (rules, _) = parse(&r, &t).unwrap();
        assert!(parse(&r.replace("whole: 6", "whole: 3"), &t).is_err());
        assert!(parse(&r, &t.replace("\"Letters\": \"the", "\"Others\": \"the")).is_err());
        for thread in Thread::ALL {
            assert_eq!(
                fragments_of(thread).count(),
                rules.whole as usize,
                "{thread:?} has the wrong number of pieces"
            );
        }
        // Every part of the name is in a piece of the Wyrm's thread.
        for part in 0..text().wyrm_name_parts.len() as u8 {
            assert!(fragments_of(Thread::Wyrm).any(|f| f.name_part == Some(part)));
        }
        // Words for every payout, and the journal entry reads.
        assert!(entry(&words().weakness.id).is_some());
        assert!(!words().names["Goddess"].contains('['));
    }

    #[test]
    fn each_thread_pays_exactly_at_three_and_at_six() {
        let mut w = storied();
        // Before: the old tongue adds nothing, the witch asks full price,
        // the Wyrm's fears are unknown, she has nothing more to hear.
        assert_eq!(w.old_tongue(), 0);
        assert_eq!(w.cleansing_price(100), 100);
        assert!(w.her_talk_offer().is_none());
        for _ in 0..2 {
            for t in Thread::ALL {
                assert!(w.qa_thread(t.key()));
            }
        }
        assert!(w.lore.paid.is_empty());
        for t in Thread::ALL {
            assert!(w.qa_thread(t.key()));
            assert!(w.thread_paid(t, 3) && !w.thread_paid(t, 6), "{t:?}");
        }
        assert_eq!(w.old_tongue(), 1);
        assert_eq!(w.cleansing_price(100), 50);
        assert!(w.lore.journal.contains(&words().weakness.id));
        assert!(w
            .journal()
            .iter()
            .any(|(t, _)| *t == words().weakness.title));
        assert!(w.her_talk_offer().is_some() && w.keepers_talk_offer().is_some());
        assert!(!w.letters_whole());
        // Two of the name parts (the first and second pieces) are known
        // from reading; the whole name waits for six.
        assert!(!w.knows_whole_name());
        let rites = w.sorcery.known.len();
        for _ in 0..2 {
            for t in Thread::ALL {
                assert!(w.qa_thread(t.key()));
                assert!(!w.thread_paid(t, 6));
            }
        }
        for t in Thread::ALL {
            assert!(w.qa_thread(t.key()));
            assert!(w.thread_paid(t, 6), "{t:?}");
            assert!(!w.qa_thread(t.key()), "{t:?} has a seventh piece");
        }
        assert!(w.knows_whole_name());
        assert!(w.letters_whole());
        assert_eq!(w.sorcery.known.len(), rites + 1);
        // Each paid once, whatever comes after.
        let mut events = Vec::new();
        w.thread_payouts(&mut events);
        assert!(events.is_empty());
        assert_eq!(w.lore.paid.len(), 8);
    }

    #[test]
    fn the_whole_name_comes_at_six_even_with_parts_never_found() {
        let mut w = storied();
        // Six pieces of the Wyrm with the name parts torn off.
        for f in fragments_of(Thread::Wyrm).filter(|f| f.name_part.is_none()) {
            w.lore.journal.push(f.id.clone());
        }
        let mut n = w.thread_count(Thread::Wyrm);
        while n < 6 {
            let f = fragments_of(Thread::Wyrm)
                .find(|f| !w.lore.journal.contains(&f.id))
                .unwrap();
            w.lore.journal.push(f.id.clone());
            n += 1;
        }
        assert!(w.lore.name_parts.is_empty());
        let mut events = Vec::new();
        w.thread_payouts(&mut events);
        assert!(w.knows_whole_name());
        assert!(said(&events, &words().whole["Wyrm"]));
    }

    #[test]
    fn the_name_and_the_threads_outlive_the_looter() {
        let mut w = storied();
        for _ in 0..3 {
            w.qa_thread("Builders");
            w.qa_thread("Wyrm");
        }
        let parts = w.lore.name_parts.clone();
        assert!(!parts.is_empty());
        w.die("Killed by a test".into(), &mut Vec::new());
        w.next_looter(
            "Bera",
            Background::Thief.character(),
            Some(Background::Thief),
        );
        assert_eq!(w.lore.name_parts, parts);
        assert!(w.thread_paid(Thread::Builders, 3));
        assert_eq!(w.old_tongue(), 1);
    }

    #[test]
    fn a_hand_destroyed_leaves_a_part_of_the_name_not_yet_known() {
        let mut w = storied();
        w.lore.name_parts = vec![0, 1];
        w.lore.journal.push("wyrm_learns".into());
        let mut events = Vec::new();
        w.leave_name_piece(&mut events);
        assert!(said(&events, &words().hand_piece));
        assert_eq!(w.lore.name_parts.len(), 3);
        w.leave_name_piece(&mut events);
        assert!(w.knows_whole_name());
        // Nothing left to leave.
        let mut events = Vec::new();
        w.leave_name_piece(&mut events);
        assert!(events.is_empty());
    }

    #[test]
    fn her_letters_come_from_her_errands_the_gangs_and_the_keepers() {
        let mut w = storied();
        // The first errand leaves none; the second on leaves one each.
        w.story.errands = 1;
        let mut events = Vec::new();
        w.letter_from_errand(&mut events);
        assert_eq!(w.thread_count(Thread::Letters), 0);
        w.story.errands = 2;
        w.letter_from_errand(&mut events);
        assert_eq!(w.thread_count(Thread::Letters), 1);
        assert!(said(&events, &words().letter_errand));

        // The last of a gang of looters carries one, from the second act.
        let at = w.player().pos.offset(3, 0);
        let g = w.spawn_gang(at, 1).expect("a gang");
        let one = w.gang_alive(g)[0];
        w.actors[one.0 as usize].alive = false;
        w.story.act = 1;
        w.gang_drops(one, at);
        assert_eq!(count(&w, ItemKind::Letter), 0);
        let g = w.spawn_gang(at.offset(0, 2), 1).expect("a gang");
        let two = w.gang_alive(g)[0];
        w.actors[two.0 as usize].alive = false;
        w.story.act = 2;
        w.gang_drops(two, at.offset(0, 2));
        assert_eq!(count(&w, ItemKind::Letter), 1);
        let letter = w
            .items
            .iter()
            .position(|i| i.kind == ItemKind::Letter && i.location != ItemLocation::Gone)
            .unwrap();
        w.items[letter].location = ItemLocation::Gone;
        let id = w
            .hand(crate::loot::Find::plain(ItemKind::Letter), &mut Vec::new())
            .expect("room in the pack");
        let events = w.perform(Action::UseItem(id));
        assert!(said(&events, &words().letter_item));
        assert_eq!(w.thread_count(Thread::Letters), 2);
        assert_eq!(count(&w, ItemKind::Letter), 0);

        // The keepers give one a visit once they trust the looter.
        for b in ["buyer_unveils", "counter_offer"] {
            w.story.fired.push(b.to_string());
        }
        w.perform(Action::Wait);
        let mut events = Vec::new();
        w.letter_from_keepers(&mut events);
        assert_eq!(w.thread_count(Thread::Letters), 2, "no trust yet");
        w.story.trust = 2;
        w.letter_from_keepers(&mut events);
        w.letter_from_keepers(&mut events);
        assert_eq!(w.thread_count(Thread::Letters), 3, "one a visit");
        assert_eq!(w.story.keepers.handed.len(), 1);
        // A letter they gave is not one to show them.
        assert_eq!(
            w.offers(Trader::Keepers)
                .iter()
                .filter(|o| o.deal == Deal::Letter && o.live)
                .count(),
            1
        );
        w.camp.visit += 1;
        w.letter_from_keepers(&mut events);
        assert_eq!(w.thread_count(Thread::Letters), 4);
    }

    fn count(w: &World, kind: ItemKind) -> usize {
        w.items
            .iter()
            .filter(|i| i.kind == kind && i.location != ItemLocation::Gone)
            .count()
    }

    #[test]
    fn a_priest_nearby_gives_the_goddess_first() {
        let mut w = storied();
        let here = w.player().pos;
        assert_eq!(w.thread_of_place(), Some(Thread::Builders));
        let coffin = w.spawn_structure(StructureKind::Coffin, here.offset(2, 0));
        w.structures[coffin.0 as usize].burial = Some(crate::loot::Burial::new(
            Rank::Priest,
            1,
            TombState::SealedDry,
        ));
        assert_eq!(w.thread_of_place(), Some(Thread::Goddess));
        let mut events = Vec::new();
        assert!(w.find_fragment(true, &mut events));
        let read = w.lore.journal.last().unwrap();
        let f = text()
            .lore
            .fragments
            .iter()
            .find(|f| &f.id == read)
            .unwrap();
        assert_eq!(f.thread, Some(Thread::Goddess));
    }

    #[test]
    fn the_whole_name_said_to_its_face_shrinks_the_wyrm() {
        let mut w = storied();
        let at = w.player().pos.offset(4, 0);
        let wyrm = w
            .spawn_actor(ActorKind::LichDragon, at)
            .expect("room for it");
        w.refresh_sight();
        // Not without the whole name.
        assert!(!w.can_speak_wyrm_name(wyrm));
        w.lore.name_parts = vec![0, 1, 2, 3];
        assert!(w.can_speak_wyrm_name(wyrm));
        assert!(w
            .interactions_at(at)
            .contains(&(InteractionTarget::Actor(wyrm), Interaction::SpeakName)));
        // A failure costs dread and may be tried again.
        let dread = w.player().dread;
        dice(&mut w, (1, 1));
        let events = w.perform(Action::Interact(
            InteractionTarget::Actor(wyrm),
            Interaction::SpeakName,
        ));
        assert!(said(&events, &words().name_failed));
        assert!(w.player().dread >= dread + rules().name_fail_dread);
        assert!(w.can_speak_wyrm_name(wyrm));
        assert_eq!(w.wyrm_name_eases(wyrm), 0);
        w.player_mut().dread = 0;
        dice(&mut w, (6, 6));
        let events = w.perform(Action::Interact(
            InteractionTarget::Actor(wyrm),
            Interaction::SpeakName,
        ));
        assert!(said(&events, &words().name_said));
        assert!(w.story.wyrm_named && w.wyrm_breath_stilled());
        assert_eq!(w.wyrm_name_eases(wyrm), rules().name_defence);
        assert!(!w.can_speak_wyrm_name(wyrm));
        // Its breath comes back after its turns.
        w.story.breath_stilled_until = w.turn();
        let mut events = Vec::new();
        w.wyrm_name_turn(&mut events);
        assert!(!w.wyrm_breath_stilled());
        assert!(said(&events, &words().name_breath_back));
    }

    #[test]
    fn the_builders_plan_marks_the_robbers_tombs_of_a_district() {
        let thief = Background::Thief;
        let mut w = World::new_game(7, "Ansa", thief.character(), Some(thief));
        // A room of the maze with burials in it, all robbed long ago.
        let (n, rect) = w
            .rooms
            .iter()
            .filter(|r| r.level as usize == MAZE && r.zone > 0)
            .find_map(|r| {
                let n = r.zone as usize - 1;
                let has = w
                    .structures()
                    .any(|(_, s)| r.holds(s.pos) && s.burial.is_some());
                (has && !w.districts[n].visited).then_some((n, r.rect))
            })
            .expect("a maze room with burials");
        let (x, y, rw, rh) = rect;
        let inside: Vec<usize> = (0..w.structures.len())
            .filter(|i| {
                let p = w.structures[*i].pos;
                p.level == MAZE && p.x >= x && p.y >= y && p.x < x + rw && p.y < y + rh
            })
            .collect();
        for i in &inside {
            if let Some(b) = w.structures[*i].burial.as_mut() {
                b.state = TombState::Plundered;
            }
        }
        let note = words().false_tomb.clone();
        let mut events = Vec::new();
        // Without the builders' whole plan, nothing is marked.
        w.mark_false_tombs(n, &mut events);
        assert!(!w.marks.iter().any(|m| m.text == note));
        for _ in 0..6 {
            w.qa_thread("Builders");
        }
        w.mark_false_tombs(n, &mut events);
        let centre = GridPos::new(MAZE, x + rw / 2, y + rh / 2);
        assert!(w.marks.iter().any(|m| m.text == note && m.pos == centre));
    }
}
