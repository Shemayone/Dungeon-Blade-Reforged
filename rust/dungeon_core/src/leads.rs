//! Quests asked for in camp, and the Leads page of the journal.
//!
//! A lead belongs to the camp: the looter who takes the tent after a
//! death goes on with it. What the page shows is read from the state of
//! each quest, so nothing is kept twice. Each quest has a module of its
//! own ([`crate::vergevil`], [`crate::elven`], [`crate::blade`],
//! [`crate::below`], [`crate::gate`]); what is said is in [`crate::talk`].
//!
//! Numbers are in `data/leads.ron`, words in `data/text/leads.ron`.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::talk::{Key, Node, Who};
use crate::vergevil::{Couple, Vergevil, VergevilRules};
use crate::{GridPos, World};

/// Every quest of the Leads page, in the order it lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Quest {
    Vergevil,
}

/// How far the quest of Varashi's lover has come.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum Stage {
    /// Nobody has asked.
    #[default]
    Unasked,
    /// He is in the couple's tomb.
    Search,
    /// Out of the coffin, and on the way home.
    Found,
    /// In camp, on the first day.
    Home,
    /// Walking at night.
    Cursed,
    /// Walked back to the tomb, and Varashi after him.
    Gone,
    /// The looter took the place.
    Yours,
    /// The wife was brought to her husband.
    Cured,
    /// Her coffin was broken.
    Cold,
    /// Bound with the red thread.
    Thread,
    /// And Varashi has seen it.
    Parted,
    /// Both stayed in the tomb.
    Lost,
    /// He died before he came home.
    Died,
    /// He died after he was home and well.
    Fell,
    /// Varashi died before it was finished.
    Widowed,
    /// The looter who took the place died with it.
    Taken,
}

impl Stage {
    pub fn open(self) -> bool {
        matches!(
            self,
            Self::Search | Self::Found | Self::Home | Self::Cursed | Self::Gone | Self::Yours
        )
    }
}

/// What has been learned or done on the way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Known {
    /// The bride's name.
    Name,
    /// Where she lies.
    Grave,
    /// Her bones were taken up.
    Bones,
    /// The witch's salve has been used.
    Salve,
    /// The rite has been used.
    Severed,
    /// The looter has learned the step.
    Step,
}

/// What travels with the camp.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampLeads {
    /// Nodes of talk this looter has heard, and on which visit.
    pub(crate) heard: BTreeMap<Key, u32>,
    pub(crate) regard: BTreeMap<Who, i8>,
    pub(crate) vergevil: Vergevil,
}

/// What stays with the field.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldLeads {
    pub(crate) couple: Option<Couple>,
    /// The bride's own coffin.
    pub(crate) grave: Option<crate::StructureId>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quests {
    pub(crate) camp: CampLeads,
    pub(crate) field: FieldLeads,
}

/// A mound a lead points to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// The field, by its place in the region.
    pub slot: u16,
    pub mound: u16,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub most_open: usize,
    pub regard: BTreeMap<Who, i8>,
    pub buyer: BuyerRules,
    pub vergevil: VergevilRules,
    pub elven: crate::elven::ElvenRules,
    pub blade: crate::blade::BladeRules,
    pub below: crate::below::BelowRules,
    pub gate: crate::gate::GateRules,
    pub deep_talk: crate::deep_talk::DeepTalkRules,
}

/// What moves the veiled buyer's regard besides talk.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuyerRules {
    /// An errand of hers done.
    pub errand: i8,
    /// A checked reply that came off, or did not.
    pub answered: i8,
    pub fumbled: i8,
    /// A letter of hers shown to the keepers.
    pub letter: i8,
    /// Below the first she is cold, from the second playful, and from
    /// the third she flirts.
    pub tones: (i8, i8, i8),
}

pub fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let r: Rules =
            ron::from_str(include_str!("../../../data/leads.ron")).expect("data/leads.ron");
        assert!(r.most_open > 0 && Who::ALL.iter().all(|w| r.regard.contains_key(w)));
        assert!(r.regard.values().all(|n| (0..=10).contains(n)));
        let (cold, playful, flirting) = r.buyer.tones;
        assert!(0 < cold && cold < playful && playful < flirting && flirting <= 10);
        r
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct QuestText {
    title: String,
    giver: String,
    places: (String, String),
    stages: BTreeMap<Stage, String>,
    found: BTreeMap<Known, String>,
}

/// `data/text/leads.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Text {
    heading: String,
    intro: String,
    none: String,
    read: String,
    unread: String,
    guide: String,
    guide_read: String,
    finished: String,
    heard: String,
    lies_in: String,
    days: String,
    pub(crate) full: String,
    pub(crate) back: String,
    pub(crate) leave: String,
    parted: String,
    pub(crate) no_grave: String,
    pub(crate) no_room: String,
    pub(crate) cannot_pay: String,
    pub(crate) skill: String,
    pub(crate) unwritten: String,
    pub(crate) warmer: String,
    pub(crate) cooler: String,
    quests: BTreeMap<Quest, QuestText>,
    pub(crate) lover_title: String,
    pub(crate) greetings: BTreeMap<Who, BTreeMap<Stage, String>>,
    pub(crate) talk: Vec<Node>,
    lines: BTreeMap<String, String>,
}

pub(crate) fn read_text(source: &str) -> Result<Text, String> {
    let t: Text = ron::from_str(&crate::text::fill(source)).map_err(|e| e.to_string())?;
    crate::talk::validate(&t.talk)?;
    Ok(t)
}

pub(crate) fn text() -> &'static Text {
    static TEXT: OnceLock<Text> = OnceLock::new();
    TEXT.get_or_init(|| {
        // A debug game reads the writer's own copy, so that a conversation
        // changed in tools/dialogue is there on the next start. A draft
        // that does not hold together is left alone, and the log says why.
        if cfg!(debug_assertions) {
            let path =
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/text/leads.ron");
            if let Ok(draft) = std::fs::read_to_string(path) {
                match read_text(&draft) {
                    Ok(t) => return t,
                    Err(e) => eprintln!("Using built-in leads. data/text/leads.ron: {e}"),
                }
            }
        }
        read_text(include_str!("../../../data/text/leads.ron"))
            .unwrap_or_else(|e| panic!("data/text/leads.ron: {e}"))
    })
}

pub(crate) fn line(key: &str) -> &'static str {
    text()
        .lines
        .get(key)
        .unwrap_or_else(|| panic!("data/text/leads.ron: no line {key}"))
}

/// Why Varashi will not go out with this looter, once she has found the
/// thread.
pub(crate) fn parted(w: &World) -> Option<String> {
    (w.quests.camp.vergevil.stage == Stage::Parted).then(|| text().parted.clone())
}

/// The words round the page.
#[derive(Debug, Clone, Copy)]
pub struct PageWords {
    pub heading: &'static str,
    pub intro: &'static str,
    /// Said while nobody has asked for anything.
    pub none: &'static str,
    pub finished: &'static str,
    /// The journal's other page.
    pub read: &'static str,
    /// Said there while nothing has been read.
    pub unread: &'static str,
    pub guide: &'static str,
    pub guide_read: &'static str,
}

pub fn page_words() -> PageWords {
    let t = text();
    PageWords {
        heading: &t.heading,
        intro: &t.intro,
        none: &t.none,
        finished: &t.finished,
        read: &t.read,
        unread: &t.unread,
        guide: &t.guide,
        guide_read: &t.guide_read,
    }
}

pub(crate) fn heard_from(giver: &str) -> String {
    text().heard.replace("{giver}", giver)
}

/// A quest as the page shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lead {
    pub title: String,
    pub heard: String,
    /// The last heard of it, and what has been learned on the way.
    pub clues: Vec<String>,
    pub open: bool,
}

/// A place a lead points to in the field in hand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeadPin {
    pub at: GridPos,
    pub text: String,
}

impl World {
    /// The field a place lies in, by name.
    pub(crate) fn field_named(&self, slot: u16) -> String {
        self.region
            .as_ref()
            .and_then(|r| r.slots.get(slot as usize))
            .map_or_else(|| "these mounds".into(), |s| s.name.clone())
    }

    /// The quests of the Leads page: what is open first.
    pub fn leads(&self) -> Vec<Lead> {
        let mut all: Vec<Lead> = self
            .vergevil_lead()
            .into_iter()
            .chain(self.elven_lead())
            .chain(self.blade_lead())
            .chain(self.below_lead())
            .chain(self.gate_lead())
            .chain(self.odrun_lead())
            .chain(self.job_leads())
            .collect();
        all.sort_by_key(|l| !l.open);
        all
    }

    fn vergevil_lead(&self) -> Option<Lead> {
        let v = &self.quests.camp.vergevil;
        if v.stage == Stage::Unasked {
            return None;
        }
        let (t, q) = (text(), &text().quests[&Quest::Vergevil]);
        let mut clues = vec![q.stages[&v.stage].clone()];
        clues.extend(self.vergevil_learned().map(|k| q.found[&k].clone()));
        if let Some(n) = self.vergevil_days() {
            clues.push(t.days.replace("{n}", &n.to_string()));
        }
        for (what, place) in self.vergevil_places() {
            let name = [&q.places.0, &q.places.1][what];
            clues.push(
                t.lies_in
                    .replace("{what}", name)
                    .replace("{field}", &self.field_named(place.slot)),
            );
        }
        Some(Lead {
            title: q.title.clone(),
            heard: heard_from(&q.giver),
            clues,
            open: v.stage.open(),
        })
    }

    /// Where the open leads lie in the field in hand.
    pub fn lead_pins(&self) -> Vec<LeadPin> {
        let here = self.here_slot();
        let q = &text().quests[&Quest::Vergevil];
        self.vergevil_places()
            .into_iter()
            .filter(|(_, p)| p.slot == here)
            .filter_map(|(what, p)| {
                let (at, _) = self.mounds.get(p.mound as usize)?;
                Some(LeadPin {
                    at: *at,
                    text: [&q.places.0, &q.places.1][what].clone(),
                })
            })
            .chain(self.job_pins())
            .chain(self.odrun_pin())
            .collect()
    }

    /// No more promises can be made now.
    pub(crate) fn leads_full(&self) -> bool {
        // Nobody is waiting for an answer about the gate.
        let own = self.gate_lead().is_some_and(|l| l.open) as usize
            // [master] is not waiting either.
            + self.odrun_lead().is_some_and(|l| l.open) as usize;
        // What the village asks for is small, and counts for itself.
        let small = self.job_leads().iter().filter(|l| l.open).count();
        self.leads().iter().filter(|l| l.open).count() - own - small >= rules().most_open
    }

    /// Another looter has the tent: what was learned by heart, and what
    /// people thought of the last one, went with them.
    pub(crate) fn leads_pass_on(&mut self) {
        self.quests.camp.heard.clear();
        self.quests.camp.regard.clear();
        self.vergevil_passes_on();
        self.elven_passes_on();
        self.gate_passes_on();
        self.jobs_pass_on();
        self.odrun_passes_on();
        self.hild_at_her_place();
    }
}
