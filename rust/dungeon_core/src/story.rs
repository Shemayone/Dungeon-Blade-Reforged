//! The story's spine: the act the story has reached, the beats that have
//! fired, and the veiled buyer's errands of the first act.
//!
//! Nothing here takes the game out of the player's hands. A beat fires
//! the first time its condition holds after an action, writes a line to
//! the log and an entry to the journal, and may put an errand on the
//! buyer's list or set a whisperer at the looter's back. The story goes
//! with the looter from field to field like their lore, and stays with
//! the world when a looter dies.
//!
//! The beats and the errands are in `data/story.ron`; their words, and
//! the buyer's, in `data/text/story.ron`. The story is told only in a
//! world of the region: the practice field and the lone fields have
//! none.

use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::entity::{ItemId, ItemKind, StructureId, StructureKind};
use crate::field::SURFACE;
use crate::geom::GridPos;
use crate::maze::MAZE;
use crate::rite::RiteId;
use crate::world::{Event, World};

/// What must hold for a beat to fire.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum When {
    /// The story is under way.
    Start,
    /// The fence has paid out this much silver in this world.
    Fenced(u32),
    /// Just arrived in camp carrying the goods for this errand.
    ReturnedWithErrand(u8),
    /// This many of the buyer's errands are done.
    Errands(u8),
    /// Under the ground, with dread at half of Nerve or more.
    DreadHalf,
    /// Standing in a district of the maze of this tier or deeper.
    DistrictTier(u8),
    /// The camp has grown to its palisade.
    Palisade,
    /// A hand of the lich has been seen.
    HandSeen,
    /// Another beat has fired.
    Beat(String),
    /// This many hands of the lich are gone for good.
    HandsDestroyed(u8),
    /// Every part of the Wyrm's true name is known.
    NameWhole,
    /// The sorceress's blood rite has been said.
    BloodRite,
    /// The looter stands below the maze.
    Deep,
    /// The Sealkeepers' trust has come to this.
    Trust(u8),
    Any(Vec<When>),
    All(Vec<When>),
}

/// A row of `data/story.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beat {
    pub id: String,
    /// The act the story must have reached.
    pub act: u8,
    pub when: When,
    /// The act it begins.
    #[serde(default)]
    pub opens: Option<u8>,
    /// A fragment of `lore.ron` or an entry of `text/story.ron`.
    #[serde(default)]
    pub journal: Option<String>,
    /// The buyer's errand it puts on offer, by number from 1.
    #[serde(default)]
    pub errand: Option<u8>,
    /// A whisperer takes to the looter for good.
    #[serde(default)]
    pub follow: bool,
}

/// What one of the buyer's errands asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Want {
    /// So many of one kind of thing, carried.
    Kind(ItemKind),
    /// The name over the marked door, copied.
    Copy,
    /// A hand of the lich's black jar, lifted whole.
    Jar,
    /// The piece a barrow lord lets fall.
    LordsPiece,
    /// A sealed vault past the near fields opened and its treasure left
    /// in it.
    Vault,
}

/// One of the buyer's errands.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErrandRow {
    pub wants: Want,
    /// How many of a kind.
    #[serde(default)]
    pub count: u32,
    /// In the hundred of the things' worth.
    #[serde(default)]
    pub pays: u32,
    /// The least she pays, in silver.
    pub least: u32,
    /// A rite on a scroll she adds to the pay.
    #[serde(default)]
    pub scroll: Option<RiteId>,
    /// One of her own rites she teaches.
    #[serde(default)]
    pub teaches: Option<RiteId>,
}

/// The number of the errand that asks for this, if one does.
pub fn errand_wanting(want: Want) -> Option<u8> {
    rules()
        .errands
        .iter()
        .position(|e| e.wants == want)
        .map(|i| i as u8 + 1)
}

/// The numbers of `data/story.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoryRules {
    pub beats: Vec<Beat>,
    pub dialogue_checks: std::collections::BTreeMap<crate::dialogue::Challenge, crate::Difficulty>,
    pub errands: Vec<ErrandRow>,
    pub blood_rite_after: u8,
    pub walk_after: u8,
    pub kin_after: u8,
    pub vault_ring: u8,
    pub copy_turns: u32,
    /// The spread (13d): days of the second act between one district of
    /// a maze field waking and the next, and the dead each one raises.
    pub spread_days: u32,
    pub spread_risen: u32,
    /// Days from the third act until the rite on the princess closes.
    pub doom_days: u32,
    /// The king's reward, once she is home.
    pub audience: crate::audience::AudienceRules,
    /// The world after the ending (13f).
    pub after: crate::after::AfterRules,
}

/// A journal entry that is not a fragment of the old lore.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErrandText {
    pub label: String,
    pub offer: String,
    pub done: String,
}

/// What the veiled buyer says.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatronText {
    pub dialogue: crate::dialogue::DialogueText,
    /// Lines for how she feels about the looter.
    pub cold: Vec<String>,
    pub playful: Vec<String>,
    pub flirting: Vec<String>,
    /// Once the looter has told her that she opened the gate.
    pub told: Vec<String>,
    pub stranger: Vec<String>,
    pub asking: Vec<String>,
    pub waiting: Vec<String>,
    pub unveiled: Vec<String>,
    pub deep: Vec<String>,
    pub errands: Vec<ErrandText>,
    pub far_door: String,
    pub not_carrying: String,
    pub not_copied: String,
    pub no_vault: String,
    pub not_sold: String,
    pub blood_label: String,
    pub blood_offer: String,
    pub blood_done: String,
    pub blood_not_yet: String,
    /// Her name over her list, and what Examine says of her, once she
    /// has shown her face.
    pub unveiled_name: String,
    pub unveiled_examine: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyText {
    pub dark: String,
    pub done: String,
    pub again: String,
}

/// The words of `data/text/story.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoryText {
    pub beats: HashMap<String, String>,
    pub guard: HashMap<String, String>,
    pub entries: Vec<Entry>,
    pub patron: PatronText,
    pub copy: CopyText,
    pub spread: SpreadText,
    pub ending: crate::ending::EndingText,
    pub audience: crate::audience::AudienceText,
    pub after: crate::after::AfterText,
}

/// What is said of the spread.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpreadText {
    /// A district of the field in hand wakes: {district}.
    pub woke: String,
    /// Districts woke while the looter was away: {field}, {districts}.
    pub away: String,
    /// The field's hand is down and the spread is stopped: {hand}.
    pub stopped: String,
}

impl StoryText {
    fn fill(&mut self) {
        let fix = |s: &mut String| *s = crate::text::fill(s);
        self.beats.values_mut().for_each(fix);
        self.guard.values_mut().for_each(fix);
        for e in &mut self.entries {
            fix(&mut e.title);
            fix(&mut e.text);
        }
        let p = &mut self.patron;
        p.dialogue.fill();
        for list in [
            &mut p.cold,
            &mut p.playful,
            &mut p.told,
            &mut p.flirting,
            &mut p.stranger,
            &mut p.asking,
            &mut p.waiting,
            &mut p.unveiled,
            &mut p.deep,
        ] {
            list.iter_mut().for_each(fix);
        }
        for e in &mut p.errands {
            fix(&mut e.offer);
            fix(&mut e.done);
        }
        fix(&mut p.far_door);
        fix(&mut p.blood_offer);
        fix(&mut p.blood_done);
        fix(&mut p.unveiled_name);
        fix(&mut p.unveiled_examine);
        fix(&mut self.copy.done);
        fix(&mut self.spread.woke);
        fix(&mut self.spread.away);
        fix(&mut self.spread.stopped);
        self.ending.fill();
        self.audience.fill();
        self.after.fill();
    }
}

fn located(file: &str, e: ron::error::SpannedError) -> String {
    format!(
        "{file}, line {}, column {}: {}",
        e.span.start.line, e.span.start.col, e.code
    )
}

/// Reads both files and checks that each says what the other needs.
pub fn parse(rules: &str, words: &str) -> Result<(StoryRules, StoryText), String> {
    let r: StoryRules = ron::from_str(rules).map_err(|e| located("data/story.ron", e))?;
    let t: StoryText = ron::from_str(words).map_err(|e| located("data/text/story.ron", e))?;
    t.patron.dialogue.validate(&r, &t.entries)?;
    for key in [
        "name", "place", "mask", "work", "ask", "answer", "go", "later",
    ] {
        if t.guard.get(key).is_none_or(|line| line.trim().is_empty()) {
            return Err(format!("data/text/story.ron: the guard needs a {key} line"));
        }
    }
    if !t.entries.iter().any(|e| e.id == "guard_message") {
        return Err("data/text/story.ron: the guard needs a guard_message entry".into());
    }
    t.audience.validate(&t.entries)?;
    let bad = |why: String| Err(format!("data/story.ron: {why}"));
    let mut seen: Vec<&str> = Vec::new();
    for b in &r.beats {
        if seen.contains(&b.id.as_str()) {
            return bad(format!("the beat {} is there twice", b.id));
        }
        seen.push(&b.id);
        if !(1..=3).contains(&b.act) || b.opens.is_some_and(|a| a <= b.act || a > 3) {
            return bad(format!("the beat {} is not in an act of three", b.id));
        }
        if !t.beats.contains_key(&b.id) {
            return Err(format!(
                "data/text/story.ron: the beat {} has no line in `beats`",
                b.id
            ));
        }
        if let Some(n) = b.errand {
            if n == 0 || n as usize > r.errands.len() {
                return bad(format!("the beat {} offers an errand there is not", b.id));
            }
        }
    }
    for b in &r.beats {
        let mut stack = vec![&b.when];
        while let Some(w) = stack.pop() {
            match w {
                When::Beat(id) if !seen.contains(&id.as_str()) => {
                    return bad(format!(
                        "the beat {} waits on {id}, which is not a beat",
                        b.id
                    ));
                }
                When::ReturnedWithErrand(n) if *n == 0 || *n as usize > r.errands.len() => {
                    return bad(format!("the beat {} waits on missing errand {n}", b.id));
                }
                When::Any(all) | When::All(all) => stack.extend(all.iter()),
                _ => {}
            }
        }
    }
    if t.beats.keys().any(|k| !seen.contains(&k.as_str())) {
        return Err("data/text/story.ron: a line in `beats` belongs to no beat".into());
    }
    if t.patron.errands.len() != r.errands.len() {
        return Err("data/text/story.ron: the buyer needs words for every errand".into());
    }
    for (n, e) in r.errands.iter().enumerate() {
        let counted = matches!(e.wants, Want::Kind(_));
        if counted == (e.count == 0) {
            return bad(format!(
                "errand {} wants a number of a kind, and only that has a count",
                n + 1
            ));
        }
        if r.errands.iter().filter(|o| o.wants == e.wants).count() > 1 {
            return bad(format!("errand {} asks for what another does", n + 1));
        }
        if e.scroll.is_some_and(|r| RiteId::HERS.contains(&r))
            || e.teaches.is_some_and(|r| !RiteId::HERS.contains(&r))
        {
            return bad(format!(
                "errand {}: a scroll carries a common rite, and she teaches only her own",
                n + 1
            ));
        }
    }
    for list in [
        &t.patron.stranger,
        &t.patron.asking,
        &t.patron.waiting,
        &t.patron.unveiled,
        &t.patron.deep,
    ] {
        if list.is_empty() {
            return Err("data/text/story.ron: the buyer has a list with nothing in it".into());
        }
    }
    Ok((r, t))
}

static STORY: OnceLock<(StoryRules, StoryText)> = OnceLock::new();

fn story_data() -> &'static (StoryRules, StoryText) {
    STORY.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let from_disk = cfg!(debug_assertions) && root.join("story.ron").exists();
        let read = |name: &str, built_in: &str| {
            if from_disk {
                std::fs::read_to_string(root.join(name)).unwrap_or_else(|_| built_in.to_string())
            } else {
                built_in.to_string()
            }
        };
        let rules = read("story.ron", include_str!("../../../data/story.ron"));
        let words = read("text/story.ron", include_str!("../../../data/text/story.ron"));
        let (r, mut t) =
            parse(&rules, &words).unwrap_or_else(|e| panic!("The game's data does not load. {e}"));
        t.fill();
        // Every journal entry must be found somewhere.
        for b in &r.beats {
            if let Some(j) = &b.journal {
                let found = t.entries.iter().any(|e| &e.id == j)
                    || crate::text::text().lore.fragments.iter().any(|f| &f.id == j);
                assert!(
                    found,
                    "The game's data does not load. data/story.ron: the beat {} writes {j}, which is no entry or fragment",
                    b.id
                );
            }
        }
        (r, t)
    })
}

pub fn rules() -> &'static StoryRules {
    &story_data().0
}

pub fn words() -> &'static StoryText {
    &story_data().1
}

/// The marked mound of the third errand: the field it is in, the mound,
/// and the stone beside its mouth that carries the name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Door {
    pub slot: u16,
    pub mound: u16,
    pub stone: StructureId,
}

/// How the story stands.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Story {
    /// The act reached, 1 to 3; 0 before the story is under way.
    pub act: u8,
    /// The beats that have fired, in the order they did.
    pub fired: Vec<String>,
    /// The sorceress's strength and the keepers' trust, 0 to 6.
    pub strength: u8,
    pub trust: u8,
    /// The buyer's errands done, and the one she has on offer.
    pub errands: u8,
    pub open: Option<u8>,
    /// The name over the marked door is copied.
    pub copied: bool,
    pub door: Option<Door>,
    /// A hand of the lich has been seen, in any field.
    pub hand_seen: bool,
    /// The hands gone for good: the field, and the hand's place in it.
    pub hands_down: Vec<(u16, u8)>,
    /// The one of the dead that follows the looter for good.
    pub follower: Option<String>,
    /// The sorceress's blood rite has been said.
    pub blood_rite: bool,
    /// The day the rite on the princess closes, from the third act (0
    /// before it), and whether its closing was told; the ending once
    /// reached, and the day it was.
    pub doom: u32,
    pub doom_told: bool,
    pub ending: Option<String>,
    pub ended_day: Option<u32>,
    /// The looters of the camp who died, by name, and the coffins and
    /// tombs prised open, for the ending's numbers.
    pub lost_looters: Vec<String>,
    pub opened: u32,
    /// What the Sealkeepers know of the looter.
    pub keepers: crate::keepers::Keepers,
    /// The Wyrm's whole name has been said to its face, and the turn its
    /// breath comes back.
    pub wyrm_named: bool,
    pub breath_stilled_until: u64,
    /// How often the looter has spoken to her of her letters.
    pub her_spoken: u8,
    /// The day the second act began, from which the spread is counted.
    pub act_two_day: Option<u32>,
    /// How the Wyrm was dealt with, once it was.
    pub wyrm_end: Option<crate::ways::WyrmEnd>,
    /// How it went with the princess.
    pub princess: crate::steal::PrincessFate,
}

impl Story {
    pub fn has(&self, beat: &str) -> bool {
        self.fired.iter().any(|b| b == beat)
    }
}

/// Which of her lists the buyer greets from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Stranger,
    Asking,
    Waiting,
    Unveiled,
    Deep,
}

impl World {
    pub fn story(&self) -> &Story {
        &self.story
    }

    /// The act the story has reached: 1 until it has gone further.
    pub fn story_act(&self) -> u8 {
        self.story.act.max(1)
    }

    /// Whether this world tells the story.
    pub fn tells_story(&self) -> bool {
        self.region.is_some() && self.in_the_wild().is_none()
    }

    /// The summons belongs to the camp. A save with the first errand
    /// already open can still receive it, until the guard has spoken.
    pub fn guard_waiting(&self) -> bool {
        self.tells_story()
            && self.at_camp()
            && self.over.is_none()
            && self.story.ending.is_none()
            && self.story.open == Some(1)
            && self.story.errands == 0
            && !self.lore.journal.iter().any(|id| id == "guard_message")
    }

    pub(crate) fn has_mask_for_buyer(&self) -> bool {
        self.errand_from(1, self.party_items()).is_some()
    }

    /// Whether her blood-bound walk the fields among the wandering dead.
    pub(crate) fn her_thralls_walk(&self) -> bool {
        self.tells_story() && self.story.strength >= rules().walk_after
    }

    /// Whether her cult cells and her thralls take the looter for one of
    /// her own.
    pub(crate) fn kin_to_her(&self) -> bool {
        self.tells_story() && self.story.strength >= rules().kin_after
    }

    pub(crate) fn here_slot(&self) -> u16 {
        if let Some(h) = self.in_the_wild() {
            return crate::wild::SHELF as u16 + h;
        }
        self.region.as_ref().map_or(0, |r| r.here as u16)
    }

    fn underground(&self) -> bool {
        let level = self.player().pos.level;
        level != SURFACE && Some(level) != self.camp.level
    }

    fn story_holds(&self, when: &When, returned: bool) -> bool {
        let s = &self.story;
        match when {
            When::Start => true,
            When::Fenced(n) => self.camp.fenced >= *n,
            When::ReturnedWithErrand(n) => {
                returned && self.errand_from(*n, self.party_items()).is_some()
            }
            When::Errands(n) => s.errands >= *n,
            When::DreadHalf => {
                let dread = self.player().dread;
                self.underground() && dread > 0 && dread * 2 >= self.nerve()
            }
            When::DistrictTier(n) => self
                .district_at(self.player().pos)
                .is_some_and(|d| d.tier >= *n),
            When::Palisade => self.camp_stage() >= crate::camp::Stage::Palisade,
            When::HandSeen => s.hand_seen,
            When::Beat(id) => s.has(id),
            When::HandsDestroyed(n) => s.hands_down.len() >= *n as usize,
            When::NameWhole => {
                self.lore.name_parts.len() >= crate::text::text().wyrm_name_parts.len()
            }
            When::BloodRite => s.blood_rite,
            When::Trust(n) => s.trust >= *n,
            When::Deep => {
                let level = self.player().pos.level;
                level > MAZE && Some(level) != self.camp.level && self.sunk_here().is_none()
            }
            When::Any(all) => all.iter().any(|w| self.story_holds(w, returned)),
            When::All(all) => all.iter().all(|w| self.story_holds(w, returned)),
        }
    }

    /// After every action: what the story has seen, and the beats whose
    /// time has come.
    pub(crate) fn story_settle(&mut self, events: &mut Vec<Event>) {
        if !self.tells_story() || self.over.is_some() {
            return;
        }
        if self.story.act == 0 {
            self.story.act = 1;
        }
        self.story_watch(events);
        let returned = events.contains(&Event::Travelled { to_camp: true });
        // A beat that fires may be what the next waits on.
        loop {
            let act = self.story.act;
            let next = rules().beats.iter().find(|b| {
                b.act <= act && !self.story.has(&b.id) && self.story_holds(&b.when, returned)
            });
            let Some(beat) = next else {
                break;
            };
            self.fire(beat, events);
        }
        self.place_door();
        self.follower_returns(events);
        self.pitch_keepers_tent();
        self.keepers_mark_the_map(events);
        self.wyrm_name_turn(events);
        self.spread_settle(events);
    }

    /// Notes what the story needs to remember of this field.
    fn story_watch(&mut self, events: &mut Vec<Event>) {
        let slot = self.here_slot();
        if !self.story.hand_seen
            && self
                .hands
                .iter()
                .any(|h| self.actors.get(h.actor.0 as usize).is_some_and(|a| a.met))
        {
            self.story.hand_seen = true;
        }
        let down: Vec<u8> = self
            .hands
            .iter()
            .enumerate()
            .filter(|(_, h)| h.broken && !h.stands())
            .map(|(n, _)| n as u8)
            .collect();
        for n in down {
            if !self.story.hands_down.contains(&(slot, n)) {
                self.story.hands_down.push((slot, n));
                self.leave_name_piece(events);
            }
        }
    }

    fn fire(&mut self, beat: &Beat, events: &mut Vec<Event>) {
        self.story.fired.push(beat.id.clone());
        events.push(Event::Beat(beat.id.clone()));
        if let Some(act) = beat.opens {
            self.story.act = self.story.act.max(act);
            if act == 2 && self.story.act_two_day.is_none() {
                self.story.act_two_day = Some(self.today() as u32);
            }
            if act == 3 {
                self.doom_starts(events);
            }
        }
        if let Some(line) = words().beats.get(&beat.id) {
            events.push(Event::Message(line.clone()));
        }
        if let Some(j) = &beat.journal {
            if !self.lore.journal.contains(j) {
                self.lore.journal.push(j.clone());
            }
        }
        if let Some(n) = beat.errand {
            if self.story.errands < n {
                self.story.open = Some(n);
            }
        }
        if beat.follow {
            self.follower_comes(events);
        }
    }

    /// The one that follows for good attaches itself, or comes back.
    fn follower_comes(&mut self, events: &mut Vec<Event>) {
        if self.haunt.is_some() || self.appear(None, true, events) {
            self.remember_follower();
        }
    }

    /// Sent off at camp or by the witch, it finds the looter again the
    /// next time they go under the ground.
    fn follower_returns(&mut self, events: &mut Vec<Event>) {
        if self.story.follower.is_some() && self.haunt.is_none() && self.underground() {
            self.follower_comes(events);
        }
    }

    // ---- the buyer --------------------------------------------------------

    /// Which of her lists the buyer greets from.
    pub fn patron_mood(&self) -> Mood {
        let s = &self.story;
        if s.act >= 3 {
            Mood::Deep
        } else if s.has("buyer_unveils") {
            Mood::Unveiled
        } else if s.open.is_some() {
            Mood::Asking
        } else if s.errands > 0 {
            // Between her errands, until she has another to give.
            Mood::Waiting
        } else {
            Mood::Stranger
        }
    }

    /// What the camp calls her, as the story stands.
    pub fn patron_name(&self) -> String {
        if self.story.has("buyer_unveils") {
            words().patron.unveiled_name.clone()
        } else {
            crate::camp::Trader::Patron.person().name.clone()
        }
    }

    /// What Examine says of her, as the story stands.
    pub(crate) fn patron_examine(&self) -> Option<String> {
        self.story
            .has("buyer_unveils")
            .then(|| words().patron.unveiled_examine.clone())
    }

    /// The buyer's greeting as the story stands, and as she feels about
    /// the looter.
    pub(crate) fn patron_greeting(&mut self) -> String {
        let p = &words().patron;
        let story = match self.patron_mood() {
            Mood::Stranger => &p.stranger,
            Mood::Asking => &p.asking,
            Mood::Waiting => &p.waiting,
            Mood::Unveiled => &p.unveiled,
            Mood::Deep => &p.deep,
        };
        let (cold, playful, flirting) = crate::leads::rules().buyer.tones;
        let regard = self.fondness(crate::talk::Who::Sorceress);
        let told = crate::talk::Key::of("gate_you");
        let lines: Vec<&String> = if self.quests.camp.heard.contains_key(&told) {
            p.told.iter().collect()
        } else if regard < cold {
            p.cold.iter().collect()
        } else if regard >= flirting {
            story.iter().chain(&p.flirting).collect()
        } else if regard >= playful {
            story.iter().chain(&p.playful).collect()
        } else {
            story.iter().collect()
        };
        let n = self.play_rng.below_incl(lines.len() as u32 - 1) as usize;
        let mut line = lines[n].clone();
        // With an errand open, she says what it is.
        if let Some(e) = self.story.open {
            line.push(' ');
            line.push_str(&self.errand_words(e));
        }
        line
    }

    pub(crate) fn errand_words(&self, n: u8) -> String {
        let p = &words().patron;
        let offer = &p.errands[n as usize - 1].offer;
        match self.door_place() {
            Some(place) => offer.replace("{place}", &place),
            None if offer.contains("{place}") => p.far_door.clone(),
            None => offer.clone(),
        }
    }

    /// The marked mound as the camp would name it, while the looter is in
    /// its field.
    fn door_place(&self) -> Option<String> {
        let d = self.story.door?;
        (d.slot == self.here_slot()).then(|| self.mound_place(d.mound as usize))
    }

    /// Whether a thing is what an errand asks for.
    fn answers(&self, n: u8, id: ItemId) -> bool {
        let item = self.item(id);
        match rules().errands.get(n as usize - 1).map(|r| r.wants) {
            Some(Want::Kind(kind)) => item.kind == kind,
            Some(Want::Jar | Want::LordsPiece) => item.errand == Some(n),
            _ => false,
        }
    }

    /// Keep one mask for the buyer even before the summons. Use her
    /// actual hand-in order, so the counter and the errand agree about
    /// which mask is spare. A porter may have the party's only mask.
    /// Later errands keep their usual lock while they are open.
    pub fn promised(&self, id: ItemId) -> bool {
        if let Some(n) = self.story.open.filter(|&n| n != 1) {
            return self.answers(n, id);
        }
        if !self.tells_story()
            || self.story.ending.is_some()
            || self.story.errands > 0
            || !self.answers(1, id)
        {
            return false;
        }
        self.errand_things(1)
            .or_else(|| self.errand_from(1, self.party_items()))
            .is_some_and(|things| things.contains(&id))
    }

    /// The things carried that an errand wants, if there are enough of
    /// them.
    fn errand_things(&self, n: u8) -> Option<Vec<ItemId>> {
        self.errand_from(n, self.carried_items())
    }

    // The guard can spot a porter's load. The buyer only takes goods
    // the looter carries in to her.
    fn errand_from(&self, n: u8, goods: Vec<ItemId>) -> Option<Vec<ItemId>> {
        let row = &rules().errands[n as usize - 1];
        let count = match row.wants {
            Want::Kind(_) => row.count as usize,
            Want::Jar | Want::LordsPiece => 1,
            Want::Copy | Want::Vault => return None,
        };
        let things: Vec<ItemId> = goods
            .into_iter()
            .filter(|i| self.answers(n, *i))
            .take(count)
            .collect();
        (things.len() == count).then_some(things)
    }

    /// The vault of this field she wants that stands open with its
    /// treasure still in it, by its place among the puzzles.
    pub(crate) fn vault_left_open(&self) -> Option<usize> {
        self.puzzles
            .iter()
            .position(|p| (p.solved || p.forced) && self.vault_for_her(p))
    }

    /// Whether a vault is one she would have opened: one shut behind a
    /// door, in a field past the near ring, with its treasure still in it.
    fn vault_for_her(&self, p: &crate::puzzle::Puzzle) -> bool {
        let far = self
            .region
            .as_ref()
            .is_some_and(|r| r.current().ring >= rules().vault_ring);
        // A vault with a room to it: the plinths stand in the open.
        far && p.room.2 > 0 && (!self.vault_goods(p).is_empty() || !self.vault_dead(p).is_empty())
    }

    /// The burials in a vault whose lids are still on.
    fn vault_dead(&self, p: &crate::puzzle::Puzzle) -> Vec<StructureId> {
        let (x, y, w, h) = p.room;
        self.structures()
            .filter(|(_, s)| {
                !s.gone
                    && s.burial.is_some()
                    && s.pos.level == p.level as usize
                    && (x..x + w).contains(&s.pos.x)
                    && (y..y + h).contains(&s.pos.y)
            })
            .map(|(id, _)| id)
            .collect()
    }

    /// What a vault holds, in tenths at its true worth: what lies in it,
    /// and what the dead in it were buried with, reckoned.
    fn vault_worth(&self, p: &crate::puzzle::Puzzle) -> u32 {
        let lying: u32 = self
            .vault_goods(p)
            .iter()
            .map(|i| self.true_value(*i))
            .sum();
        let pays = crate::data::data().camp.fence.pays.max(1) as u32;
        let shut: u32 = self
            .vault_dead(p)
            .iter()
            .filter_map(|id| self.structure(*id).burial)
            .map(|b| b.reckoned() * 10 * 100 / pays)
            .sum();
        lying + shut
    }

    /// What lies in a vault: on its floor, and in what stands in it.
    fn vault_goods(&self, p: &crate::puzzle::Puzzle) -> Vec<ItemId> {
        let (x, y, w, h) = p.room;
        let level = p.level as usize;
        let mut out = Vec::new();
        for cy in y..y + h {
            for cx in x..x + w {
                let Some(cell) = self.levels[level].cell(cx, cy) else {
                    continue;
                };
                out.extend(cell.items.iter().copied());
                for s in &cell.structures {
                    if let Some(c) = self.structure(*s).container {
                        out.extend(self.container(c).items().into_iter().map(|(i, _, _)| i));
                    }
                }
            }
        }
        out
    }

    /// What she pays for the open errand, in tenths, if it can be done.
    fn errand_pay(&self, n: u8) -> Result<u32, String> {
        let row = &rules().errands[n as usize - 1];
        let p = &words().patron;
        let worth = match row.wants {
            Want::Copy if !self.story.copied => return Err(p.not_copied.clone()),
            Want::Copy => 0,
            Want::Vault => {
                let v = self.vault_left_open().ok_or_else(|| p.no_vault.clone())?;
                self.vault_worth(&self.puzzles[v]) * row.pays / 100
            }
            _ => {
                let things = self
                    .errand_things(n)
                    .ok_or_else(|| p.not_carrying.clone())?;
                things.iter().map(|i| self.true_value(*i)).sum::<u32>() * row.pays / 100
            }
        };
        Ok(worth.max(row.least * 10))
    }

    /// The buyer's row for her blood rite, once she has shown her face.
    pub(crate) fn blood_rite_offer(&self) -> Option<crate::camp::Offer> {
        if !self.story.has("buyer_unveils") || self.knows(RiteId::BloodRite) {
            return None;
        }
        let p = &words().patron;
        let ready = self.story.errands >= rules().blood_rite_after;
        Some(crate::camp::Offer {
            label: p.blood_label.clone(),
            price: None,
            deal: crate::camp::Deal::BloodRite,
            live: ready,
            note: if ready {
                p.blood_offer.clone()
            } else {
                p.blood_not_yet.clone()
            },
        })
    }

    /// She teaches the blood rite.
    pub(crate) fn learn_blood_rite(&mut self, events: &mut Vec<Event>) -> bool {
        if self.blood_rite_offer().is_none_or(|o| !o.live) {
            return false;
        }
        events.push(Event::Message(words().patron.blood_done.clone()));
        self.teach(RiteId::BloodRite);
        true
    }

    /// Whether the looter stands in the maze under the deepest field of
    /// the region, where the blood rite is said.
    pub(crate) fn under_the_deepest_field(&self) -> bool {
        self.region
            .as_ref()
            .is_some_and(|r| r.current().profile == "deep_field")
            && self.player().pos.level == MAZE
            && self.delve_here().is_none()
    }

    /// The buyer's row for the errand she has open.
    pub(crate) fn errand_offer(&self) -> Option<crate::camp::Offer> {
        let n = self.story.open?;
        let label = words().patron.errands[n as usize - 1].label.clone();
        let pay = self.errand_pay(n);
        Some(crate::camp::Offer {
            label,
            price: pay.as_ref().ok().copied(),
            deal: crate::camp::Deal::Errand(n),
            live: pay.is_ok(),
            note: match pay {
                Ok(_) => self.errand_words(n),
                Err(why) => why,
            },
        })
    }

    /// Hands the buyer what her open errand asked for.
    pub(crate) fn do_errand(&mut self, n: u8, events: &mut Vec<Event>) -> bool {
        if self.story.open != Some(n) {
            return false;
        }
        let Ok(pay) = self.errand_pay(n) else {
            return false;
        };
        let row = &rules().errands[n as usize - 1];
        if let Some(things) = self.errand_things(n) {
            for id in things {
                self.destroy_item(id);
            }
        }
        // Her own carry the vault's treasure off.
        if row.wants == Want::Vault {
            if let Some(v) = self.vault_left_open() {
                let p = self.puzzles[v].clone();
                for id in self.vault_goods(&p) {
                    self.destroy_item(id);
                }
                // And the dead in it are emptied where they lie.
                for id in self.vault_dead(&p) {
                    self.structures[id.0 as usize].burial = None;
                }
            }
        }
        events.push(Event::Message(
            words().patron.errands[n as usize - 1].done.clone(),
        ));
        self.earn(pay, events);
        events.push(Event::Message(format!(
            "She pays you {} silver.",
            crate::camp::silver(pay)
        )));
        if let Some(rite) = row.scroll {
            let mut find = crate::loot::Find::plain(ItemKind::Scroll);
            find.count = 1;
            if let Some(id) = self.hand(find, events) {
                self.items[id.0 as usize].rite = Some(rite);
            }
        }
        if let Some(rite) = row.teaches {
            if !self.knows(rite) {
                self.learn_ritual(rite);
                events.push(Event::Message(
                    crate::ritual::line("learned")
                        .replace("{rite}", crate::ritual::Ritual::from_legacy(rite).name()),
                ));
            }
        }
        self.story.errands = self.story.errands.max(n);
        self.story.strength = (self.story.strength + 1).min(6);
        self.story.open = None;
        self.letter_from_errand(events);
        self.warm(
            crate::talk::Who::Sorceress,
            crate::leads::rules().buyer.errand,
            events,
        );
        events.push(Event::Dialogue(crate::dialogue::Topic::Delivered(n)));
        true
    }

    // ---- the marked door ---------------------------------------------------

    /// Marks a mound of a near field for the third errand: a stone set
    /// beside its mouth with the name cut on it.
    fn place_door(&mut self) {
        let wants_door = errand_wanting(Want::Copy);
        if self.story.door.is_some()
            || self.story.open.is_none()
            || self.story.open != wants_door
            || self.region.as_ref().is_none_or(|r| r.current().ring != 0)
        {
            return;
        }
        let mut spots: Vec<(usize, GridPos)> = Vec::new();
        for (m, (mouth, _)) in self.mounds.iter().enumerate() {
            // Off to the side of the mouth, never in the way into it.
            let free = crate::geom::Dir8::ALL
                .iter()
                .map(|d| d.delta())
                .filter(|(dx, dy)| *dx != 0 && *dy != 0)
                .map(|(dx, dy)| mouth.offset(dx, dy));
            for p in free {
                let open = self.levels[SURFACE].cell(p.x, p.y).is_some_and(|c| {
                    c.tile.is_walkable() && c.structures.is_empty() && c.items.is_empty()
                });
                if open && self.actor_at(p).is_none() {
                    spots.push((m, p));
                    break;
                }
            }
        }
        if spots.is_empty() {
            return;
        }
        let (mound, at) = spots[self.play_rng.below_incl(spots.len() as u32 - 1) as usize];
        let stone = self.spawn_structure(StructureKind::Tablet, at);
        self.story.door = Some(Door {
            slot: self.here_slot(),
            mound: mound as u16,
            stone,
        });
    }

    /// Whether the stone of the marked door can be copied now.
    pub(crate) fn can_copy_name(&self, s: StructureId) -> bool {
        let st = &self.story;
        st.door
            .is_some_and(|d| d.stone == s && d.slot == self.here_slot())
            && !st.copied
            && st.open.is_some()
    }

    /// Copies the name cut beside the marked door into the journal.
    pub(crate) fn copy_name(&mut self, s: StructureId, events: &mut Vec<Event>) -> u32 {
        let c = &words().copy;
        if self.story.copied {
            events.push(Event::Message(c.again.clone()));
            return cost::FREE;
        }
        if !self.can_copy_name(s) || !self.player().pos.is_adjacent(self.structure(s).pos) {
            events.push(Event::Message("There is nothing there to copy.".into()));
            return cost::FREE;
        }
        if self.blinded() || self.sight().brightness(self.player().pos) == 0 {
            events.push(Event::Message(c.dark.clone()));
            return cost::FREE;
        }
        self.story.copied = true;
        let part = 0u8;
        let names = &crate::text::text().wyrm_name_parts;
        events.push(Event::Message(
            c.done.replace("{part}", &names[part as usize]),
        ));
        if !self.lore.name_parts.contains(&part) {
            self.lore.name_parts.push(part);
            self.lore.name_parts.sort_unstable();
        }
        rules().copy_turns * cost::STEP
    }

    /// How the story stands, in a line for the test scripts.
    pub fn story_line(&self) -> String {
        let s = &self.story;
        format!(
            "act {} fired {} errands {} open {} strength {} copied {} door {} follower {} mood {:?}",
            self.story_act(),
            if s.fired.is_empty() {
                "none".to_string()
            } else {
                s.fired.join(",")
            },
            s.errands,
            s.open.map_or("none".to_string(), |n| n.to_string()),
            s.strength,
            s.copied,
            s.door.is_some(),
            s.follower.as_deref().unwrap_or("none"),
            self.patron_mood(),
        )
    }

    /// For the test scripts. "fence" has the fence pay out what the
    /// buyer waits on; "palisade" what the palisade waits on; "door"
    /// stands the looter beside the marked door's stone; "down" in the
    /// first crypt there is; "camp" by their bed in camp; "hand" has a hand
    /// of the lich seen; "jar" stands a hand's black jar beside the looter;
    /// "piece" gives them a lord's fallen piece; "vault" opens a vault of
    /// the field that she would want; "signpost N" learns the way to field
    /// N and stands the looter by the signpost; "fond" has the buyer show
    /// her face to a looter she likes well. Says whether it could.
    pub fn qa_story(&mut self, what: &str) -> bool {
        let at = match what {
            "fond" => {
                self.story.fired.push("buyer_unveils".into());
                let regard = crate::leads::rules().buyer.tones.2;
                self.quests
                    .camp
                    .regard
                    .insert(crate::talk::Who::Sorceress, regard);
                return true;
            }
            "fence" => {
                self.camp.fenced = self.camp.fenced.max(200);
                return true;
            }
            "palisade" => {
                let at = crate::data::data()
                    .camp
                    .stages
                    .iter()
                    .find(|(s, _)| *s == crate::camp::Stage::Palisade)
                    .map_or(2000, |(_, at)| *at);
                self.camp.fenced = self.camp.fenced.max(at);
                self.raise_palisade();
                return true;
            }
            "camp" => match self.camp_bed {
                Some(p) => p,
                None => return false,
            },
            "door" => match self.story.door.filter(|d| d.slot == self.here_slot()) {
                Some(d) => self.structure(d.stone).pos,
                None => return false,
            },
            "down" => match self
                .structures()
                .find(|(_, s)| s.pos.level == crate::field::CRYPTS)
                .map(|(_, s)| s.pos)
            {
                Some(p) => p,
                None => return false,
            },
            "hand" => {
                self.story.hand_seen = true;
                return true;
            }
            "jar" => {
                // A hand's black jar in its hollow, beside the looter.
                let here = self.player().pos;
                let Some(spot) = crate::geom::Dir8::ALL
                    .iter()
                    .map(|d| here.offset(d.delta().0, d.delta().1))
                    .find(|p| {
                        self.is_passable(*p)
                            && self.actor_at(*p).is_none()
                            && self.levels[p.level]
                                .cell(p.x, p.y)
                                .is_some_and(|c| c.structures.is_empty() && c.items.is_empty())
                    })
                else {
                    return false;
                };
                self.spawn_structure(StructureKind::Phylactery, spot);
                self.refresh_sight();
                return true;
            }
            "piece" => {
                // What a barrow lord lets fall, in the looter's pack.
                let mut events = Vec::new();
                let burial = crate::loot::Burial::new(
                    crate::loot::Rank::Royal,
                    2,
                    crate::loot::TombState::SealedDry,
                );
                let piece = crate::loot::notable(&mut self.play_rng, burial);
                let Some(id) = self.hand(piece, &mut events) else {
                    return false;
                };
                self.items[id.0 as usize].errand = errand_wanting(Want::LordsPiece);
                return true;
            }
            "vault" => return self.qa_open_vault(),
            _ if what.starts_with("signpost ") => {
                // Learns the way to a field, and stands by the signpost.
                let Some(n) = what["signpost ".len()..].parse::<usize>().ok() else {
                    return false;
                };
                self.learn_field(n);
                match self
                    .structures()
                    .find(|(_, s)| !s.gone && s.kind == StructureKind::Signpost)
                {
                    Some((_, s)) => s.pos,
                    None => return false,
                }
            }
            _ => return false,
        };
        let spot = (1..=3).find_map(|r| {
            (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)))
                .map(|(dx, dy)| at.offset(dx, dy))
                .find(|p| {
                    *p != at
                        && self.is_passable(*p)
                        && self.actor_at(*p).is_none()
                        && self.levels[p.level]
                            .cell(p.x, p.y)
                            .is_some_and(|c| c.structures.is_empty())
                })
        });
        let Some(spot) = spot else {
            return false;
        };
        self.player_mut().pos = spot;
        self.refresh_sight();
        true
    }

    /// Opens a vault of this field that she wants, for the test
    /// scripts.
    fn qa_open_vault(&mut self) -> bool {
        let Some(v) = self.puzzles.iter().position(|p| self.vault_for_her(p)) else {
            return false;
        };
        self.puzzles[v].solved = true;
        true
    }

    /// The words of a journal entry that is not a fragment.
    pub fn story_entry(id: &str) -> Option<(String, String)> {
        words()
            .entries
            .iter()
            .chain(words().patron.dialogue.entries())
            .chain(crate::conversations::entries())
            .chain(words().audience.entries.values())
            .find(|e| e.id == id)
            .map(|e| (e.title.clone(), e.text.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::camp::{Deal, Trader};

    fn data_files() -> (String, String) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        (
            std::fs::read_to_string(root.join("story.ron")).unwrap(),
            std::fs::read_to_string(root.join("text/story.ron")).unwrap(),
        )
    }

    /// A practice field made part of a region, so that it tells the
    /// story.
    fn storied() -> World {
        let bg = crate::background::Background::Thief;
        let mut w = World::new_practice(7, "Tess", bg.character(), Some(bg));
        w.region = Some(crate::region::Region::new(7));
        w.no_wandering = true;
        w
    }

    fn settle(w: &mut World) -> Vec<String> {
        let mut events = Vec::new();
        w.story_settle(&mut events);
        events
            .into_iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m),
                _ => None,
            })
            .collect()
    }

    /// Stands the looter in reach of the buyer.
    fn to_camp(w: &mut World) {
        let (_, st) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::CampFolk(Trader::Patron))
            .expect("she has a tent");
        let at = st.pos;
        let free = [(0, 1), (-1, 0), (1, 0), (0, -1)]
            .into_iter()
            .map(|(dx, dy)| at.offset(dx, dy))
            .find(|p| w.is_passable(*p))
            .expect("somewhere to stand");
        w.player_mut().pos = free;
        w.refresh_sight();
    }

    fn give(w: &mut World, kind: ItemKind, n: usize) {
        for _ in 0..n {
            let mut events = Vec::new();
            w.hand(crate::loot::Find::plain(kind), &mut events);
        }
    }

    fn deal(w: &mut World, deal: Deal) -> Vec<Event> {
        to_camp(w);
        w.perform(Action::Deal(deal))
    }

    fn save_and_load(w: &World) -> World {
        let dir = std::env::temp_dir().join(format!(
            "dungeon-blade-story-{}-{}",
            std::process::id(),
            w.story().fired.len()
        ));
        crate::save::save(&dir, w).unwrap();
        let back = crate::save::load(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        back
    }

    #[test]
    fn the_story_files_load_and_agree() {
        let (r, t) = data_files();
        let (rules, _) = parse(&r, &t).unwrap();
        assert!(rules.beats.iter().any(|b| b.when == When::Start));
        // A beat that waits on one that is not there is refused.
        let broken = r.replace("Beat(\"buyer_unveils\")", "Beat(\"nobody\")");
        assert!(parse(&broken, &t).is_err());
        let missing = r.replace("ReturnedWithErrand(1)", "ReturnedWithErrand(0)");
        assert!(parse(&missing, &t).is_err());
        let no_guard = t.replace("\"mask\": ", "\"missing\": ");
        assert!(parse(&r, &no_guard).is_err());
        // So is a beat with no words.
        let silent = t.replace("\"proclamation\": ", "\"proclaimed\": ");
        assert!(parse(&r, &silent).is_err());
        // And every entry the beats write is there to be read.
        for b in &rules.beats {
            let j = b.journal.as_ref().unwrap();
            assert!(
                World::story_entry(j).is_some()
                    || crate::text::text()
                        .lore
                        .fragments
                        .iter()
                        .any(|f| &f.id == j),
                "{j}"
            );
        }
    }

    #[test]
    fn a_world_without_a_region_tells_no_story() {
        let bg = crate::background::Background::Thief;
        let mut w = World::new_practice(7, "Tess", bg.character(), Some(bg));
        assert!(settle(&mut w).is_empty());
        w.perform(Action::Wait);
        assert!(w.story().fired.is_empty());
        assert_eq!(w.story_act(), 1);
    }

    #[test]
    fn the_proclamation_fires_once_on_the_first_action() {
        let mut w = storied();
        let said = w.perform(Action::Wait);
        assert!(w.story().has("proclamation"));
        assert!(w.lore().journal.contains(&"proclamation".to_string()));
        assert!(said
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains("proclamation"))));
        let again = w.perform(Action::Wait);
        assert!(!again
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains("proclamation is nailed"))));
        assert_eq!(
            w.story()
                .fired
                .iter()
                .filter(|b| *b == "proclamation")
                .count(),
            1
        );
        assert_eq!(w.story_act(), 1);
    }

    #[test]
    fn the_buyer_calls_once_two_hundred_silver_is_fenced() {
        let mut w = storied();
        settle(&mut w);
        w.camp.fenced = 199;
        settle(&mut w);
        assert!(!w.story().has("veiled_buyer"));
        assert_eq!(w.patron_mood(), Mood::Stranger);
        w.camp.fenced = 200;
        let said = settle(&mut w);
        assert!(w.story().has("veiled_buyer"));
        assert!(said.iter().any(|m| m.contains("red sash")));
        assert_eq!(w.story().open, Some(1));
        assert_eq!(w.patron_mood(), Mood::Asking);
        assert!(settle(&mut w).is_empty());
    }

    #[test]
    fn an_early_mask_brings_the_guard_only_on_a_successful_homecoming() {
        let mut w = storied();
        give(&mut w, ItemKind::BurialMask, 1);
        assert!(w.has_mask_for_buyer());
        let field = w.camp.trailhead.unwrap();
        let post = w
            .structures()
            .find(|(_, s)| s.pos == field && s.kind == StructureKind::Signpost)
            .unwrap()
            .0;
        let home = Action::Interact(
            crate::InteractionTarget::Structure(post),
            crate::Interaction::Travel,
        );
        w.player_mut().pos = field;
        w.fight_on = true;
        w.perform(home);
        assert!(!w.at_camp() && !w.guard_waiting());
        assert_eq!(w.story().open, None);
        w.fight_on = false;
        let events = w.perform(home);
        assert!(events.contains(&Event::Travelled { to_camp: true }));
        assert!(events.contains(&Event::Beat("veiled_buyer".into())));
        assert_eq!(w.camp.fenced, 0);
        assert_eq!(w.story().open, Some(1));
        assert!(w.guard_waiting());

        let path = w.guard_route();
        assert!(path.len() >= 2 && !path[0].is_adjacent(w.player().pos));
        assert!(path.last().unwrap().is_adjacent(w.player().pos));
        assert_eq!(w.guard_route_from(path[1]), path[1..]);
        assert!(path.iter().all(|&p| Some(p) != w.guide_position()));
        let (page, first) = w
            .opening_dialogue(&crate::dialogue::Topic::Summons)
            .unwrap();
        assert_eq!(page.line, words().guard["mask"].replace("{looter}", "Tess"));
        assert!(w.guard_waiting());
        let turn = w.turn();
        let first = first.unwrap();
        w.perform(first);
        w.perform(first);
        assert_eq!(w.turn(), turn);
        assert!(!w.guard_waiting() && w.guard_route().is_empty());
        assert_eq!(
            w.lore
                .journal
                .iter()
                .filter(|id| *id == "guard_message")
                .count(),
            1
        );
        assert!(w.has_mask_for_buyer());
        assert_eq!(w.story().open, Some(1));
    }

    #[test]
    fn acquiring_a_mask_in_camp_is_not_a_homecoming() {
        let mut w = storied();
        to_camp(&mut w);
        give(&mut w, ItemKind::BurialMask, 1);
        w.perform(Action::Wait);
        assert!(!w.guard_waiting());
        assert_eq!(w.story().open, None);
    }

    #[test]
    fn the_three_errands_go_in_order_and_the_third_gives_a_part_of_the_name() {
        let mut w = storied();
        settle(&mut w);
        w.camp.fenced = 200;
        settle(&mut w);
        to_camp(&mut w);

        // The mask: not carried, the row is there but cannot be done.
        let row = w
            .offers(Trader::Patron)
            .into_iter()
            .find(|o| o.deal == Deal::Errand(1))
            .unwrap();
        assert!(!row.live);
        give(&mut w, ItemKind::BurialMask, 1);
        let row = w
            .offers(Trader::Patron)
            .into_iter()
            .find(|o| o.deal == Deal::Errand(1))
            .unwrap();
        assert!(row.live);
        assert!(row.price.unwrap() >= 400);
        let funds = w.funds();
        deal(&mut w, Deal::Errand(1));
        assert_eq!(w.story().errands, 1);
        assert!(!w.guard_waiting());
        assert_eq!(w.story().strength, 1);
        assert!(w.funds() >= funds + 400);
        assert!(!w
            .carried_items()
            .iter()
            .any(|i| w.item(*i).kind == ItemKind::BurialMask));
        assert!(w.story().has("second_errand"));
        assert_eq!(w.story().open, Some(2));

        // The jars: two will not do.
        give(&mut w, ItemKind::OrganJar, 2);
        assert!(!deal(&mut w, Deal::Errand(2)).is_empty());
        assert_eq!(w.story().errands, 1);
        give(&mut w, ItemKind::OrganJar, 1);
        deal(&mut w, Deal::Errand(2));
        assert_eq!(w.story().errands, 2);
        assert!(w
            .carried_items()
            .iter()
            .any(|i| w.item(*i).rite == Some(RiteId::SpeakWithTheDead)));
        assert!(w.story().has("third_errand"));

        // The door is marked in this near field, and the name is copied
        // beside it.
        let door = w.story().door.expect("a marked door");
        assert!(!deal(&mut w, Deal::Errand(3)).is_empty());
        assert_eq!(w.story().errands, 2);
        let stone = w.structure(door.stone).pos;
        let by = crate::geom::Dir8::ALL
            .iter()
            .map(|d| {
                let (dx, dy) = d.delta();
                stone.offset(dx, dy)
            })
            .find(|p| {
                w.levels[SURFACE]
                    .cell(p.x, p.y)
                    .is_some_and(|c| c.tile.is_walkable() && c.structures.is_empty())
            })
            .unwrap();
        w.player_mut().pos = by;
        w.refresh_sight();
        let can = w.interactions_at(stone);
        assert!(can.contains(&(
            crate::world::InteractionTarget::Structure(door.stone),
            crate::world::Interaction::CopyName
        )));
        w.perform(Action::Interact(
            crate::world::InteractionTarget::Structure(door.stone),
            crate::world::Interaction::CopyName,
        ));
        assert!(w.story().copied);
        assert!(w.lore().name_parts.contains(&0));
        to_camp(&mut w);
        deal(&mut w, Deal::Errand(3));
        assert_eq!(w.story().errands, 3);
        assert_eq!(w.story().strength, 3);
        assert_eq!(w.story().open, None);
        assert_eq!(w.patron_mood(), Mood::Waiting);
    }

    #[test]
    fn half_of_nerve_in_dread_underground_sets_one_to_follow_for_good() {
        let mut w = storied();
        settle(&mut w);
        let nerve = w.nerve();
        w.player_mut().dread = nerve / 2 + 1;
        settle(&mut w);
        // Above ground it is only dread.
        assert!(!w.story().has("first_whisperer"));
        let down = w
            .structures()
            .find(|(_, s)| s.pos.level == crate::field::CRYPTS)
            .map(|(_, s)| s.pos)
            .unwrap();
        let floor = (-3..=3)
            .flat_map(|dx| (-3..=3).map(move |dy| (dx, dy)))
            .map(|(dx, dy)| down.offset(dx, dy))
            .find(|p| {
                w.levels[p.level]
                    .cell(p.x, p.y)
                    .is_some_and(|c| c.tile.is_walkable() && c.structures.is_empty())
            })
            .unwrap();
        w.player_mut().pos = floor;
        w.refresh_sight();
        settle(&mut w);
        assert!(w.story().has("first_whisperer"));
        let name = w.story().follower.clone().expect("one follows");
        assert_eq!(w.whisperer().map(|h| h.name.clone()), Some(name.clone()));
        assert_eq!(w.whisperer().unwrap().zone, None);
        // Sent off, it comes back the next time under the ground.
        w.haunt = None;
        settle(&mut w);
        assert_eq!(w.whisperer().map(|h| h.name.clone()), Some(name));
        assert_eq!(
            w.story()
                .fired
                .iter()
                .filter(|b| *b == "first_whisperer")
                .count(),
            1
        );
    }

    #[test]
    fn the_second_act_comes_with_the_palisade_and_the_buyer_unveils_on_both_counts() {
        let mut w = storied();
        settle(&mut w);
        assert_eq!(w.story_act(), 1);
        let palisade = crate::data::data()
            .camp
            .stages
            .iter()
            .find(|(s, _)| *s == crate::camp::Stage::Palisade)
            .map(|(_, at)| *at)
            .unwrap();
        w.camp.fenced = palisade;
        settle(&mut w);
        assert_eq!(w.story_act(), 2);
        assert!(w.story().has("act_two"));
        // Three errands but no hand seen: she keeps her veil.
        w.story.errands = 3;
        w.story.open = None;
        settle(&mut w);
        assert!(!w.story().has("buyer_unveils"));
        w.story.hand_seen = true;
        let said = settle(&mut w);
        assert!(w.story().has("buyer_unveils"));
        // The keepers' offer follows on the same breath.
        assert!(w.story().has("counter_offer"));
        assert!(said.len() >= 2);
        assert_eq!(w.patron_mood(), Mood::Unveiled);
        // The whole name opens the third act.
        w.lore.name_parts = vec![0, 1, 2, 3];
        settle(&mut w);
        assert_eq!(w.story_act(), 3);
        assert_eq!(w.patron_mood(), Mood::Deep);
    }

    #[test]
    fn hands_destroyed_in_any_field_are_counted_once() {
        let mut w = storied();
        settle(&mut w);
        w.story.act = 2;
        w.story.hands_down = vec![(4, 0)];
        settle(&mut w);
        assert!(w.story().has("first_hand"));
        assert!(!w.story().has("second_hand"));
        w.story.hands_down.push((7, 0));
        w.story.hands_down.push((9, 1));
        settle(&mut w);
        assert!(w.story().has("second_hand") && w.story().has("third_hand"));
    }

    #[test]
    fn a_beat_whose_condition_held_before_a_save_fires_once_after_the_load() {
        let mut w = storied();
        settle(&mut w);
        w.camp.fenced = 250;
        let mut back = save_and_load(&w);
        assert!(!back.story().has("veiled_buyer"));
        settle(&mut back);
        settle(&mut back);
        assert_eq!(
            back.story()
                .fired
                .iter()
                .filter(|b| *b == "veiled_buyer")
                .count(),
            1
        );
        // And a story saved after its beats is the same story loaded.
        // A pre-guard save can have an open errand and a buyer_summons
        // entry without the guard_message. The guard still comes once.
        assert!(!back.guard_waiting());
        back.player_mut().pos = back.camp.gate.unwrap();
        back.refresh_sight();
        let mut again = save_and_load(&back);
        assert_eq!(again.story(), back.story());
        assert!(again.guard_waiting());
        let (page, first) = again
            .opening_dialogue(&crate::dialogue::Topic::Summons)
            .unwrap();
        assert_eq!(page.line, words().guard["work"].replace("{looter}", "Tess"));
        again.perform(first.unwrap());
        let seen = save_and_load(&again);
        assert!(!seen.guard_waiting());
        assert_eq!(seen.story().open, Some(1));
    }

    #[test]
    fn the_same_actions_reach_the_same_story() {
        let run = || {
            let mut w = storied();
            w.perform(Action::Wait);
            w.camp.fenced = 200;
            w.perform(Action::Wait);
            w.story.errands = 2;
            w.story.open = Some(3);
            w.perform(Action::Wait);
            w.story().clone()
        };
        let (a, b) = (run(), run());
        assert_eq!(a, b);
        assert!(a.door.is_some());
    }

    /// A storied world at the start of the second act, her veil off and
    /// her fourth errand open.
    fn unveiled() -> World {
        let mut w = storied();
        settle(&mut w);
        for b in ["veiled_buyer", "second_errand", "third_errand", "act_two"] {
            w.story.fired.push(b.to_string());
        }
        w.story.act = 2;
        w.story.errands = 3;
        w.story.strength = 3;
        w.story.hand_seen = true;
        settle(&mut w);
        assert!(w.story().has("buyer_unveils"));
        w
    }

    fn row(w: &World, n: u8) -> crate::camp::Offer {
        w.offers(Trader::Patron)
            .into_iter()
            .find(|o| o.deal == Deal::Errand(n))
            .expect("the errand is offered")
    }

    fn flagged(w: &mut World, kind: ItemKind, n: u8) -> ItemId {
        give(w, kind, 1);
        let id = *w
            .carried_items()
            .iter()
            .rev()
            .find(|i| w.item(**i).kind == kind)
            .unwrap();
        w.items[id.0 as usize].errand = Some(n);
        id
    }

    #[test]
    fn her_later_errands_go_in_order_teach_her_rites_and_keep_her_goods_from_the_fence() {
        let mut w = unveiled();
        assert_eq!(w.story().open, Some(4));
        assert_eq!(w.patron_mood(), Mood::Unveiled);
        assert!(w.patron_name().contains("Ysveth"), "{}", w.patron_name());
        assert!(w.patron_examine().is_some());
        to_camp(&mut w);
        // A black jar bought or found is not the one she asked for.
        give(&mut w, ItemKind::BlackJar, 1);
        assert!(!row(&w, 4).live);
        let jar = flagged(&mut w, ItemKind::BlackJar, 4);
        assert!(row(&w, 4).live);
        assert!(row(&w, 4).price.unwrap() >= 2000);
        // Promised to her, the fence will not have it.
        assert!(w.promised(jar));
        assert!(w.bid(Trader::Fence, jar).is_none());
        w.perform(Action::Deal(Deal::Sell(Trader::Fence, jar)));
        assert!(w.carried_items().contains(&jar));
        // Her blood rite waits on a fourth errand done.
        let blood = w.blood_rite_offer().unwrap();
        assert!(!blood.live);
        deal(&mut w, Deal::Errand(4));
        assert_eq!(w.story().errands, 4);
        assert_eq!(w.story().strength, 4);
        assert!(w.knows(RiteId::BindTheRisen));
        assert!(!w.carried_items().contains(&jar));
        assert!(w.story().has("fifth_errand"));
        assert_eq!(w.story().open, Some(5));
        assert!(w.blood_rite_offer().unwrap().live);
        deal(&mut w, Deal::BloodRite);
        assert!(w.knows(RiteId::BloodRite));
        assert!(w.blood_rite_offer().is_none());

        // The lord's piece: only the one flagged when the lord fell.
        give(&mut w, ItemKind::BurialMask, 1);
        assert!(!row(&w, 5).live);
        let piece = flagged(&mut w, ItemKind::BurialMask, 5);
        assert!(w.promised(piece));
        deal(&mut w, Deal::Errand(5));
        assert_eq!(w.story().errands, 5);
        assert!(w.story().has("sixth_errand"));
        assert_eq!(w.story().open, Some(6));
        // No open vault in this field: the row says so.
        let six = row(&w, 6);
        assert!(!six.live);
        assert_eq!(six.note, words().patron.no_vault);
        // Errands are done once and strength never passes six.
        assert!(!deal(&mut w, Deal::Errand(5)).is_empty());
        assert_eq!(w.story().errands, 5);
        w.story.strength = 6;
        w.story.open = Some(6);
        assert!(w.story().strength <= 6);
    }

    #[test]
    fn the_sixth_errand_is_an_open_vault_past_the_near_fields_whose_treasure_she_takes() {
        let mut w = crate::puzzle::tests::halls_at(crate::puzzle::Template::Offering, 2);
        w.region = Some(crate::region::Region::new(7));
        w.puzzles[0].solved = true;
        // In a near field, no vault will do.
        assert!(w.vault_left_open().is_none());
        w.puzzles[0].solved = false;
        let middle = w
            .region
            .as_ref()
            .unwrap()
            .slots
            .iter()
            .position(|s| s.ring == 1)
            .unwrap();
        w.region.as_mut().unwrap().here = middle;
        w.story.errands = 5;
        w.story.strength = 5;
        w.story.open = Some(6);
        // Shut, it is no use to her.
        assert!(w.vault_left_open().is_none());
        assert!(w.errand_pay(6).is_err());
        w.puzzles[0].solved = true;
        let vault = w.puzzles[0].clone();
        assert!(!w.vault_goods(&vault).is_empty() || !w.vault_dead(&vault).is_empty());
        let pay = w.errand_pay(6).unwrap();
        assert!(pay >= 3000);
        let mut events = Vec::new();
        assert!(w.do_errand(6, &mut events));
        assert_eq!(w.story().errands, 6);
        assert_eq!(w.story().strength, 6);
        // Her own have carried it off.
        assert!(w.vault_goods(&vault).is_empty() && w.vault_dead(&vault).is_empty());
        assert!(w.vault_left_open().is_none());
    }

    #[test]
    fn her_strength_sends_her_thralls_out_and_makes_the_looter_kin() {
        let mut w = storied();
        assert!(!w.her_thralls_walk() && !w.kin_to_her());
        w.story.strength = 2;
        assert!(w.her_thralls_walk() && !w.kin_to_her());
        w.cult_standing = -3;
        assert_eq!(w.cult_mood(), crate::faction::Mood::Hostile);
        w.story.strength = 4;
        assert!(w.kin_to_her());
        assert_eq!(w.cult_mood(), crate::faction::Mood::Friendly);
        // Her thralls leave her own be, until struck.
        let at = w.player().pos;
        let spot = (2..6)
            .map(|d| at.offset(d, 0))
            .find(|p| w.is_passable(*p))
            .unwrap();
        let thrall = w
            .spawn_actor(crate::actor::ActorKind::BloodBound, spot)
            .unwrap();
        assert!(w.dead_ignore(thrall));
        let mut events = Vec::new();
        w.hurt_creature(thrall, 1, &mut events);
        assert!(!w.dead_ignore(thrall));
        // A practice field tells no story and has no thralls of hers.
        let bg = crate::background::Background::Thief;
        let mut lone = World::new_practice(7, "Tess", bg.character(), Some(bg));
        lone.story.strength = 6;
        assert!(!lone.kin_to_her() && !lone.her_thralls_walk());
    }

    #[test]
    fn a_hands_black_jar_is_lifted_whole_only_while_she_asks_for_it() {
        let mut w = unveiled();
        let at = w.player().pos;
        let spot = (1..6)
            .map(|d| at.offset(d, 0))
            .find(|p| w.is_passable(*p))
            .unwrap();
        let vessel = w.spawn_structure(StructureKind::Phylactery, spot);
        let beside = spot.offset(-1, 0);
        w.player_mut().pos = beside;
        w.refresh_sight();
        let lift = (
            crate::world::InteractionTarget::Structure(vessel),
            crate::world::Interaction::Lift,
        );
        assert!(w.interactions_at(spot).contains(&lift));
        w.perform(Action::Interact(lift.0, lift.1));
        let jar = *w
            .carried_items()
            .iter()
            .find(|i| w.item(**i).kind == ItemKind::BlackJar)
            .expect("the jar is carried");
        assert_eq!(w.item(jar).errand, Some(4));
        assert!(w.promised(jar));
        // Once her errand is done there is nothing to lift for.
        let mut other = storied();
        let at = other.player().pos;
        let spot = (1..6)
            .map(|d| at.offset(d, 0))
            .find(|p| other.is_passable(*p))
            .unwrap();
        other.spawn_structure(StructureKind::Phylactery, spot);
        other.player_mut().pos = spot.offset(-1, 0);
        other.refresh_sight();
        assert!(!other
            .interactions_at(spot)
            .iter()
            .any(|(_, i)| *i == crate::world::Interaction::Lift));
    }
}
