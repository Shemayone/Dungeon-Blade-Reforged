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

/// One of the buyer's errands.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErrandRow {
    /// What she takes; `None` for the name over the marked door.
    pub wants: Option<ItemKind>,
    pub count: u32,
    /// In the hundred of the things' worth.
    pub pays: u32,
    /// The least she pays, in silver.
    pub least: u32,
    /// A rite on a scroll she adds to the pay.
    #[serde(default)]
    pub scroll: Option<RiteId>,
}

/// The numbers of `data/story.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoryRules {
    pub beats: Vec<Beat>,
    pub errands: Vec<ErrandRow>,
    pub copy_turns: u32,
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
    pub stranger: Vec<String>,
    pub asking: Vec<String>,
    pub waiting: Vec<String>,
    pub unveiled: Vec<String>,
    pub deep: Vec<String>,
    pub errands: Vec<ErrandText>,
    pub far_door: String,
    pub not_carrying: String,
    pub not_copied: String,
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
    pub entries: Vec<Entry>,
    pub patron: PatronText,
    pub copy: CopyText,
}

impl StoryText {
    fn fill(&mut self) {
        let fix = |s: &mut String| *s = crate::text::fill(s);
        self.beats.values_mut().for_each(fix);
        for e in &mut self.entries {
            fix(&mut e.title);
            fix(&mut e.text);
        }
        let p = &mut self.patron;
        for list in [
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
        fix(&mut self.copy.done);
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
        if e.wants.is_some() == (e.count == 0) {
            return bad(format!(
                "errand {} wants nothing, or no number of it",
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
    /// Days of the doom clock (part 13e), and the ending once reached.
    pub doom: u32,
    pub ending: Option<String>,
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
        self.region.is_some()
    }

    fn here_slot(&self) -> u16 {
        self.region.as_ref().map_or(0, |r| r.here as u16)
    }

    fn underground(&self) -> bool {
        let level = self.player().pos.level;
        level != SURFACE && Some(level) != self.camp.level
    }

    fn story_holds(&self, when: &When) -> bool {
        let s = &self.story;
        match when {
            When::Start => true,
            When::Fenced(n) => self.camp.fenced >= *n,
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
            When::Deep => {
                let level = self.player().pos.level;
                level > MAZE && Some(level) != self.camp.level
            }
            When::Any(all) => all.iter().any(|w| self.story_holds(w)),
            When::All(all) => all.iter().all(|w| self.story_holds(w)),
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
        self.story_watch();
        // A beat that fires may be what the next waits on.
        loop {
            let act = self.story.act;
            let next = rules()
                .beats
                .iter()
                .find(|b| b.act <= act && !self.story.has(&b.id) && self.story_holds(&b.when));
            let Some(beat) = next else {
                break;
            };
            self.fire(beat, events);
        }
        self.place_door();
        self.follower_returns(events);
    }

    /// Notes what the story needs to remember of this field.
    fn story_watch(&mut self) {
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
            }
        }
    }

    fn fire(&mut self, beat: &Beat, events: &mut Vec<Event>) {
        self.story.fired.push(beat.id.clone());
        if let Some(act) = beat.opens {
            self.story.act = self.story.act.max(act);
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
        if self.haunt.is_some() {
            // One already follows: it is the one.
            if let Some(h) = self.haunt.as_mut() {
                h.zone = None;
                self.story.follower = Some(h.name.clone());
            }
            return;
        }
        if self.whisperer_comes(None, events) {
            if let Some(h) = self.haunt.as_mut() {
                // It keeps to no district: it keeps to the looter.
                h.zone = None;
                match &self.story.follower {
                    Some(name) => h.name = name.clone(),
                    None => self.story.follower = Some(h.name.clone()),
                }
            }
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
        } else if s.errands as usize >= rules().errands.len() {
            Mood::Waiting
        } else {
            Mood::Stranger
        }
    }

    /// The buyer's greeting as the story stands.
    pub(crate) fn patron_greeting(&mut self) -> String {
        let p = &words().patron;
        let lines = match self.patron_mood() {
            Mood::Stranger => &p.stranger,
            Mood::Asking => &p.asking,
            Mood::Waiting => &p.waiting,
            Mood::Unveiled => &p.unveiled,
            Mood::Deep => &p.deep,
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

    fn errand_words(&self, n: u8) -> String {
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

    /// The things carried that the open errand wants, if there are
    /// enough of them.
    fn errand_things(&self, row: &ErrandRow) -> Option<Vec<ItemId>> {
        let kind = row.wants?;
        let things: Vec<ItemId> = self
            .carried_items()
            .into_iter()
            .filter(|i| self.item(*i).kind == kind)
            .take(row.count as usize)
            .collect();
        (things.len() == row.count as usize).then_some(things)
    }

    /// What she pays for the open errand, in tenths, if it can be done.
    fn errand_pay(&self, n: u8) -> Result<u32, String> {
        let row = &rules().errands[n as usize - 1];
        let p = &words().patron;
        let worth = match row.wants {
            Some(_) => {
                let things = self
                    .errand_things(row)
                    .ok_or_else(|| p.not_carrying.clone())?;
                things.iter().map(|i| self.true_value(*i)).sum::<u32>() * row.pays / 100
            }
            None if !self.story.copied => return Err(p.not_copied.clone()),
            None => 0,
        };
        Ok(worth.max(row.least * 10))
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
        if let Some(things) = self.errand_things(row) {
            for id in things {
                self.destroy_item(id);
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
        self.story.errands = self.story.errands.max(n);
        self.story.strength = (self.story.strength + 1).min(6);
        self.story.open = None;
        true
    }

    // ---- the marked door ---------------------------------------------------

    /// Marks a mound of a near field for the third errand: a stone set
    /// beside its mouth with the name cut on it.
    fn place_door(&mut self) {
        let wants_door = rules()
            .errands
            .iter()
            .position(|e| e.wants.is_none())
            .map(|i| i as u8 + 1);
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
    /// first crypt there is; "camp" by their bed in camp. Says whether it could.
    pub fn qa_story(&mut self, what: &str) -> bool {
        let at = match what {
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

    /// The words of a journal entry that is not a fragment.
    pub fn story_entry(id: &str) -> Option<(String, String)> {
        words()
            .entries
            .iter()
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
        let again = save_and_load(&back);
        assert_eq!(again.story(), back.story());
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
}
