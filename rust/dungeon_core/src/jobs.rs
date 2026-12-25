//! What the people of the village ask of the looter, and what the village
//! makes of them.
//!
//! A job is asked for in the village, and somebody in camp knows which
//! mound it leads to: what is looked for is laid in the field in hand
//! then, and nowhere before. The jobs go with the camp, as the leads do
//! (`leads.rs`), and do not count among the promises that may be open at
//! once. What is said is in `talk` of `data/text/leads.ron`.
//!
//! The village also hears what is done in the barrows. Each piece of news
//! moves its opinion, and one of them brings it up on the next visit. The
//! opinion sets prices, who is given a bed, who is asked for help and how
//! they are greeted.
//!
//! Numbers are in `data/jobs.ron`, words in `data/text/jobs.ron`.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::camp::Trader;
use crate::dialogue::Topic;
use crate::entity::{ItemKind, StructureKind};
use crate::field::CRYPTS;
use crate::gen::MoundState;
use crate::leads::{Lead, LeadPin, Place};
use crate::loot::Find;
use crate::rules::Skill;
use crate::talk::{Does, If, Who};
use crate::world::{Event, World};
use crate::StructureId;

// ---- the files -------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Job {
    /// The woman who has the other glove.
    Glove,
    /// The hand they plough round.
    Hand,
    /// Who carries the water.
    Water,
    /// A ham for the man who draws the loop.
    Ham,
    /// The Addys' son, gone up to dig.
    Corm,
    /// The people of the empty croft.
    Hallams,
}

impl Job {
    pub const ALL: [Self; 6] = [
        Self::Glove,
        Self::Hand,
        Self::Water,
        Self::Ham,
        Self::Corm,
        Self::Hallams,
    ];
}

/// How far a job has come.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum Step {
    #[default]
    Unasked,
    /// He has left, and nobody has asked the looter about it yet.
    Gone,
    Asked,
    /// Somebody has said which mound.
    Marked,
    Found,
    /// Ended: as it was asked, some other way, or badly.
    Well,
    Other,
    Ill,
}

impl Step {
    fn open(self) -> bool {
        matches!(self, Self::Asked | Self::Marked | Self::Found)
    }
}

/// What the village thinks of the looter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Regard {
    Shunned,
    Stranger,
    Known,
    Own,
}

/// What is heard of the looter down the road.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum News {
    /// A hand of the lich is down.
    Hand,
    /// The Wyrm troubles nobody any more.
    Wyrm,
    /// Many of the walking dead lie down again.
    Quiet,
    /// Something was given back to the dead.
    Given,
    /// Somebody was killed who had not seen them, or was running away.
    Runner,
    /// The dead got up because of them.
    Cairns,
    /// They came down the road with one of the dead at their heels.
    Raised,
    /// The last looter is dead, and this is another.
    Heir,
}

/// What lies in the barrows for one of the jobs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Sought {
    Digger,
    Carrier,
    Hallam,
    /// Corm Addy, waiting, or too late.
    Boy,
    DeadBoy,
}

impl Sought {
    pub const ALL: [Self; 5] = [
        Self::Digger,
        Self::Carrier,
        Self::Hallam,
        Self::Boy,
        Self::DeadBoy,
    ];

    pub fn job(self) -> Job {
        match self {
            Self::Digger => Job::Glove,
            Self::Carrier => Job::Water,
            Self::Hallam => Job::Hallams,
            Self::Boy | Self::DeadBoy => Job::Corm,
        }
    }

    pub fn name(self) -> &'static str {
        &text().sought[&self].name
    }

    pub fn examine(self) -> &'static str {
        &text().sought[&self].examine
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Ends {
    well: i8,
    other: i8,
    ill: i8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Weight {
    word: i8,
    most: u8,
}

/// `data/jobs.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    bands: (i8, i8, i8),
    prices: BTreeMap<Regard, u32>,
    ends: BTreeMap<Job, Ends>,
    /// The skill each job teaches something of.
    teaches: BTreeMap<Job, Skill>,
    news: BTreeMap<News, Weight>,
    quiet: u32,
    leaves: u32,
    candles: u32,
    grateful: u32,
    barley: u32,
}

pub fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let r: Rules = ron::from_str(include_str!("../../../data/jobs.ron"))
            .unwrap_or_else(|e| panic!("data/jobs.ron: {e}"));
        let (shut, known, own) = r.bands;
        assert!(shut < 0 && 0 < known && known < own && own <= 10);
        assert!(r.prices.len() == 4 && r.ends.len() == Job::ALL.len());
        assert!(r.teaches.len() == Job::ALL.len());
        assert!(r.news.len() == 8 && r.quiet > 0 && r.leaves > 0 && r.candles > 0);
        r
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct SoughtText {
    name: String,
    examine: String,
    /// Said on looking it over.
    #[serde(default)]
    found: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct JobText {
    title: String,
    giver: String,
    /// What is written by the mound on the map.
    #[serde(default)]
    pin: String,
    steps: BTreeMap<Step, String>,
}

/// Who brings something up, and how: one line for each time.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Told {
    who: Who,
    lines: Vec<String>,
}

/// What somebody says first while a job of the village stands so.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Weighed {
    who: Who,
    job: Job,
    steps: Vec<Step>,
    lines: Vec<String>,
}

/// `data/text/jobs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Text {
    jobs: BTreeMap<Job, JobText>,
    lies_in: String,
    candles: String,
    sought: BTreeMap<Sought, SoughtText>,
    news: BTreeMap<News, Told>,
    weighed: Vec<Weighed>,
    /// By the ids of data/village.ron.
    cold: BTreeMap<String, Vec<String>>,
    warm: BTreeMap<String, Vec<String>>,
    /// Coming down into the village by daylight.
    arrive_shunned: String,
    arrive_own: String,
    pub(crate) no_bed: String,
    pub(crate) no_round: String,
    no_loaf: String,
    boy_home: String,
    boy_stays: String,
    pub(crate) croft: String,
    better: String,
    worse: String,
    lines: BTreeMap<String, String>,
}

pub(crate) fn text() -> &'static Text {
    static TEXT: OnceLock<Text> = OnceLock::new();
    TEXT.get_or_init(|| {
        let t: Text = ron::from_str(&crate::text::fill(include_str!(
            "../../../data/text/jobs.ron"
        )))
        .unwrap_or_else(|e| panic!("data/text/jobs.ron: {e}"));
        assert!(t.jobs.len() == Job::ALL.len() && t.sought.len() == Sought::ALL.len());
        assert!(rules().news.keys().all(|n| t.news.contains_key(n)));
        let spoken = t.news.values().map(|n| &n.lines);
        let spoken = spoken.chain(t.weighed.iter().map(|w| &w.lines));
        assert!(spoken
            .chain(t.cold.values())
            .chain(t.warm.values())
            .all(|l| !l.is_empty()));
        t
    })
}

// ---- what is remembered ----------------------------------------------------

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Errand {
    step: Step,
    place: Option<Place>,
    /// The day it came to this step.
    since: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Tiding {
    news: News,
    /// Which time this is.
    nth: u8,
    /// The day it was brought up.
    told: Option<u32>,
}

/// The jobs of the village and what it thinks of the looter. It goes with
/// the camp.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Jobs {
    errands: BTreeMap<Job, Errand>,
    word: i8,
    tidings: Vec<Tiding>,
    /// How often each piece of news has come.
    heard: BTreeMap<News, u8>,
    /// The walking dead put down since the last news of it.
    downed: u32,
}

/// Where a deed takes its job.
fn moves(does: Does) -> Option<(Job, Step)> {
    Some(match does {
        Does::GloveAsk => (Job::Glove, Step::Asked),
        Does::GloveHill => (Job::Glove, Step::Marked),
        Does::GloveTrue => (Job::Glove, Step::Well),
        Does::GloveTam => (Job::Glove, Step::Other),
        Does::GloveLie => (Job::Glove, Step::Ill),
        Does::HandAsk => (Job::Hand, Step::Asked),
        Does::HandGood => (Job::Hand, Step::Well),
        Does::HandLoaf => (Job::Hand, Step::Other),
        Does::WaterAsk => (Job::Water, Step::Asked),
        Does::WaterHill => (Job::Water, Step::Marked),
        Does::WaterTrue => (Job::Water, Step::Well),
        Does::WaterStay => (Job::Water, Step::Other),
        Does::HamTake => (Job::Ham, Step::Asked),
        Does::HamGive => (Job::Ham, Step::Well),
        Does::HamTell => (Job::Ham, Step::Other),
        Does::HamEat => (Job::Ham, Step::Ill),
        Does::CormAsk => (Job::Corm, Step::Asked),
        Does::CormHill => (Job::Corm, Step::Marked),
        Does::CormHome => (Job::Corm, Step::Well),
        Does::CormStay => (Job::Corm, Step::Other),
        Does::CormShirt => (Job::Corm, Step::Ill),
        Does::HallamAsk => (Job::Hallams, Step::Asked),
        Does::HallamRoll => (Job::Hallams, Step::Marked),
        Does::HallamTrue => (Job::Hallams, Step::Well),
        Does::HallamHope => (Job::Hallams, Step::Other),
        _ => return None,
    })
}

/// What is laid out when somebody says which mound.
fn laid(job: Job) -> Option<Sought> {
    match job {
        Job::Glove => Some(Sought::Digger),
        Job::Water => Some(Sought::Carrier),
        Job::Hallams => Some(Sought::Hallam),
        Job::Corm => Some(Sought::Boy),
        Job::Hand | Job::Ham => None,
    }
}

impl World {
    // ---- how it stands -----------------------------------------------------

    pub fn job_step(&self, job: Job) -> Step {
        self.jobs
            .errands
            .get(&job)
            .map_or(Step::Unasked, |e| e.step)
    }

    fn job_to(&mut self, job: Job, step: Step) {
        let since = self.day();
        let e = self.jobs.errands.entry(job).or_default();
        (e.step, e.since) = (step, since);
    }

    /// What the village thinks of the looter.
    pub fn village_regard(&self) -> Regard {
        let (shut, known, own) = rules().bands;
        match self.jobs.word {
            w if w <= shut => Regard::Shunned,
            w if w >= own => Regard::Own,
            w if w >= known => Regard::Known,
            _ => Regard::Stranger,
        }
    }

    #[cfg(test)]
    pub(crate) fn village_word(&self) -> i8 {
        self.jobs.word
    }

    /// Moves the village's opinion, and says so if it is now another one.
    pub(crate) fn village_thinks(&mut self, by: i8, events: &mut Vec<Event>) {
        let was = self.village_regard();
        self.jobs.word = (self.jobs.word + by).clamp(-10, 10);
        let now = self.village_regard();
        if now != was && self.in_village() {
            let t = text();
            let line = if now > was { &t.better } else { &t.worse };
            events.push(Event::Message(line.clone()));
        }
    }

    pub(crate) fn jobs_condition(&self, c: &If) -> bool {
        let at = |job, any: &[Step]| any.contains(&self.job_step(job));
        match c {
            If::Glove(any) => at(Job::Glove, any),
            If::Hand(any) => at(Job::Hand, any),
            If::Water(any) => at(Job::Water, any),
            If::Ham(any) => at(Job::Ham, any),
            If::Corm(any) => at(Job::Corm, any),
            If::Hallams(any) => at(Job::Hallams, any),
            If::Regarded(any) => any.contains(&self.village_regard()),
            _ => false,
        }
    }

    // ---- what is charged ---------------------------------------------------

    /// What the village asks of a price, in the hundred.
    pub(crate) fn village_percent(&self) -> u32 {
        rules().prices[&self.village_regard()]
    }

    /// What the smith asks for mending, in the hundred of that.
    pub(crate) fn mending_percent(&self) -> u32 {
        if self.job_step(Job::Water) == Step::Well {
            rules().grateful
        } else {
            100
        }
    }

    /// Whether the pottage is not chalked up.
    pub(crate) fn fed_for_nothing(&self) -> bool {
        self.job_step(Job::Ham) == Step::Well && self.village_regard() > Regard::Shunned
    }

    /// What they ask of the price of a thing. Goods are never cheaper for
    /// a friend, or they would be carried off to the camp and sold.
    pub(crate) fn trader_list(&self, trader: Trader) -> u32 {
        let list = trader.list();
        if trader.of_village() {
            list * self.village_percent().max(100) / 100
        } else {
            list
        }
    }

    // ---- who is there, and what they say first -----------------------------

    /// Whether somebody of the village is not to be seen in it.
    pub(crate) fn villager_away(&self, who: Option<Who>) -> bool {
        match who {
            Some(Who::Corm) => !matches!(self.job_step(Job::Corm), Step::Unasked | Step::Well),
            // She is kept in when somebody like that is about.
            Some(Who::Nan) => self.village_regard() == Regard::Shunned,
            _ => false,
        }
    }

    /// What one of the village says first, where there is something on
    /// their mind. `turn` picks among lines of the same kind.
    pub(crate) fn village_mind(
        &self,
        id: &str,
        who: Option<Who>,
        met: bool,
        turn: usize,
    ) -> Option<&'static str> {
        let t = text();
        let pick = |lines: &'static [String]| Some(lines[turn % lines.len()].as_str());
        if let Some(who) = who {
            let weighed = t
                .weighed
                .iter()
                .find(|w| w.who == who && w.steps.contains(&self.job_step(w.job)));
            if let Some(w) = weighed {
                return pick(&w.lines);
            }
            if !met {
                return None;
            }
            let today = self.day();
            let tiding = self
                .jobs
                .tidings
                .iter()
                .find(|n| t.news[&n.news].who == who && n.told.is_none_or(|d| d == today));
            if let Some(n) = tiding {
                let lines = &t.news[&n.news].lines;
                return Some(&lines[usize::from(n.nth).min(lines.len() - 1)]);
            }
        }
        match self.village_regard() {
            Regard::Shunned => t.cold.get(id).and_then(|l| pick(l)),
            Regard::Stranger => None,
            // Every other day they have something else to say.
            Regard::Known if turn.is_multiple_of(2) => None,
            Regard::Known | Regard::Own => t.warm.get(id).and_then(|l| pick(l)),
        }
    }

    /// The first word of the smith or the alewife over their trade, where
    /// it is not one of their usual greetings.
    pub(crate) fn village_greets(&self, trader: Trader) -> Option<&'static str> {
        let (id, who) = match trader {
            Trader::Farrier => ("farrier", Who::Farrier),
            Trader::Alewife => ("alewife", Who::Alewife),
            _ => return None,
        };
        self.village_mind(id, Some(who), true, self.day() as usize)
    }

    /// They have brought up what they had heard.
    pub(crate) fn village_told(&mut self, who: Who) {
        let (t, today) = (text(), self.day());
        self.jobs
            .tidings
            .retain(|n| n.told.is_none_or(|d| d == today));
        if let Some(n) = self
            .jobs
            .tidings
            .iter_mut()
            .find(|n| t.news[&n.news].who == who)
        {
            n.told = Some(today);
        }
    }

    // ---- what is heard down the road ---------------------------------------

    /// Something the looter did comes to the village's ears.
    pub(crate) fn village_hears(&mut self, news: News, events: &mut Vec<Event>) {
        let w = rules().news[&news];
        let times = self.jobs.heard.entry(news).or_default();
        if *times >= w.most {
            return;
        }
        let nth = *times;
        *times += 1;
        self.jobs.tidings.push(Tiding {
            news,
            nth,
            told: None,
        });
        self.village_thinks(w.word, events);
    }

    /// Something died at the looter's hands or their people's. `easy` is
    /// one that had not seen them, or that ran.
    pub(crate) fn village_hears_of_a_death(
        &mut self,
        kind: crate::ActorKind,
        easy: bool,
        events: &mut Vec<Event>,
    ) {
        use crate::combat::Family;
        match kind.stats().map(|s| s.family) {
            Some(Family::Risen) => {
                self.jobs.downed += 1;
                if self.jobs.downed >= rules().quiet {
                    self.jobs.downed = 0;
                    self.village_hears(News::Quiet, events);
                }
            }
            Some(Family::Living) if easy => self.village_hears(News::Runner, events),
            _ => {}
        }
    }

    /// The looter comes down into the village: who has left it since, what
    /// they bring with them, and how they are looked at.
    pub(crate) fn come_to_village(&mut self, events: &mut Vec<Event>) {
        let today = self.day();
        if let Some(e) = self.jobs.errands.get_mut(&Job::Corm) {
            if e.step == Step::Unasked && today >= e.since + rules().leaves {
                (e.step, e.since) = (Step::Gone, today);
            }
        }
        if self.companion().is_some() {
            self.village_hears(News::Raised, events);
        }
        let (t, regard) = (text(), self.village_regard());
        let line = match regard {
            Regard::Shunned if !self.dark_here() => &t.arrive_shunned,
            Regard::Own if !self.dark_here() => &t.arrive_own,
            _ => crate::village::arrival(self.turn()),
        };
        events.push(Event::Message(line.to_string()));
    }

    fn dark_here(&self) -> bool {
        crate::light::turn_of_day(self.turn()) >= crate::light::DAY_TURNS - crate::light::DUSK_TURNS
    }

    /// After every action: the boy makes up his mind, and his candles burn
    /// down.
    pub(crate) fn jobs_settle(&mut self) {
        let corm = self.job_step(Job::Corm);
        if corm == Step::Unasked
            && self.in_village()
            && !self.jobs.errands.contains_key(&Job::Corm)
            && (self.heard_node("corm_lie").is_some() || self.heard_node("corm_missed").is_some())
        {
            self.job_to(Job::Corm, Step::Unasked);
        }
        if corm == Step::Marked && self.candles_left() == 0 && self.in_the_wild().is_none() {
            let boy = StructureKind::Sought(Sought::Boy);
            if let Some(s) = self
                .structures
                .iter_mut()
                .find(|s| s.kind == boy && !s.gone)
            {
                s.kind = StructureKind::Sought(Sought::DeadBoy);
            }
        }
    }

    /// Days until the boy sits in the dark.
    fn candles_left(&self) -> u32 {
        let since = self.jobs.errands.get(&Job::Corm).map_or(0, |e| e.since);
        (since + rules().candles).saturating_sub(self.day())
    }

    // ---- what the deeds do -------------------------------------------------

    /// The mounds of this field that something the looter was told of lies
    /// in.
    pub(crate) fn sought_mounds(&self) -> Vec<u16> {
        let slot = self.here_slot();
        self.vergevil_places()
            .into_iter()
            .map(|(_, p)| p)
            .chain(self.jobs.errands.values().filter_map(|e| e.place))
            .chain(self.odrun_place())
            .filter(|p| p.slot == slot)
            .map(|p| p.mound)
            .collect()
    }

    /// A mound that something of a job can lie in: one that has been open
    /// before, if there is one, and nothing else of the looter's is in.
    fn job_mound(&self) -> Option<(usize, usize)> {
        let taken = self.sought_mounds();
        self.mound_for(1, |m| {
            let info = self.mound_info.get(m);
            let tier = info.map_or(1, |i| u32::from(i.tier));
            if taken.contains(&(m as u16)) || info.is_some_and(|i| i.lair) {
                return None;
            }
            match self.mounds[m].1 {
                MoundState::Open | MoundState::Plundered => Some(tier),
                MoundState::Sealed => Some(10 + tier),
                MoundState::Buried | MoundState::Collapsed => None,
            }
        })
    }

    fn lay_sought(&mut self, what: Sought) -> Option<Place> {
        let (m, room) = self.job_mound()?;
        let at = self.coffin_spot(room, 1)?;
        self.spawn_structure(StructureKind::Sought(what), at);
        Some(Place {
            slot: self.here_slot(),
            mound: m as u16,
        })
    }

    /// Why a deed of the jobs cannot be done now.
    pub(crate) fn jobs_refusal(&self, does: Does) -> Option<String> {
        match does {
            Does::HandLoaf => self
                .carried_kind(ItemKind::Rations)
                .is_none()
                .then(|| text().no_loaf.clone()),
            _ => {
                let (job, step) = moves(does)?;
                (step == Step::Marked && laid(job).is_some() && self.job_mound().is_none())
                    .then(|| crate::leads::text().no_grave.clone())
            }
        }
    }

    /// Does what a node of talk promises. True when the speaker is no
    /// longer where they were spoken to.
    pub(crate) fn jobs_deed(&mut self, does: Does, events: &mut Vec<Event>) -> Option<bool> {
        if does == Does::CroftBed {
            self.sleep_in_the_croft(events);
            return Some(true);
        }
        let (job, step) = moves(does)?;
        let place = match (step, laid(job)) {
            (Step::Marked, Some(what)) => match self.lay_sought(what) {
                Some(place) => Some(place),
                None => return Some(false),
            },
            _ => None,
        };
        let since = self.jobs.errands.get(&job).map(|e| e.since);
        self.job_to(job, step);
        let e = self.jobs.errands.get_mut(&job).expect("just written");
        e.place = place.or(e.place);
        if step == Step::Marked && job == Job::Corm {
            // He lit the first of them when he went in, not now.
            e.since = since.unwrap_or(e.since);
        }
        match does {
            Does::HandGood => {
                if let Some(id) = self.grave_good() {
                    self.origins.retain(|o| o.item != id);
                    self.destroy_item(id);
                }
                for _ in 0..rules().barley {
                    self.hand(Find::plain(ItemKind::Rations), events);
                }
            }
            Does::HandLoaf => {
                if let Some(id) = self.carried_kind(ItemKind::Rations) {
                    self.destroy_item(id);
                }
            }
            Does::HamEat => self.enjoy_fine_meal(),
            _ => {}
        }
        if matches!(step, Step::Well | Step::Other | Step::Ill) {
            let ends = rules().ends[&job];
            let by = match step {
                Step::Well => ends.well,
                Step::Other => ends.other,
                _ => ends.ill,
            };
            self.village_thinks(by, events);
            if step != Step::Ill {
                self.learned_in_the_field(rules().teaches[&job], events);
            }
        }
        if matches!(does, Does::CormHome | Does::CormStay) {
            let boy = StructureKind::Sought(Sought::Boy);
            if let Some(s) = self.structures.iter_mut().find(|s| s.kind == boy) {
                s.gone = true;
            }
            let t = text();
            let line = if step == Step::Well {
                &t.boy_home
            } else {
                &t.boy_stays
            };
            events.push(Event::Message(line.clone()));
            return Some(true);
        }
        Some(false)
    }

    /// A night in the Hallams' house.
    fn sleep_in_the_croft(&mut self, events: &mut Vec<Event>) {
        self.enjoy_lodging(crate::camp::Lodging::Bed);
        self.sleep(1, events);
        if self.death().is_none() {
            let p = self.player_mut();
            p.stamina = p.stamina_max();
            if let Some(at) = self.village_croft() {
                self.player_mut().pos = at;
                self.refresh_sight();
            }
            events.push(Event::Message(text().croft.clone()));
        }
    }

    // ---- in the barrows ----------------------------------------------------

    /// Whether there is anything to be found out from one of them.
    pub(crate) fn can_search_sought(&self, s: StructureId) -> bool {
        let st = self.structure(s);
        match st.kind {
            StructureKind::Sought(Sought::Boy) => false,
            StructureKind::Sought(what) => !st.gone && self.job_step(what.job()) == Step::Marked,
            _ => false,
        }
    }

    pub(crate) fn search_sought(&mut self, s: StructureId, events: &mut Vec<Event>) -> u32 {
        let near = self.structure(s).pos.distance(self.player().pos) <= 1;
        let StructureKind::Sought(what) = self.structure(s).kind else {
            return cost::FREE;
        };
        if !near || !self.can_search_sought(s) {
            events.push(Event::Blocked);
            return cost::FREE;
        }
        self.job_to(what.job(), Step::Found);
        events.push(Event::Message(text().sought[&what].found.clone()));
        cost::TAKE * 3
    }

    /// Whether the boy is here to be spoken with.
    pub(crate) fn boy_near(&self) -> bool {
        let here = self.player().pos;
        here.level == CRYPTS
            && self.job_step(Job::Corm) == Step::Marked
            && self
                .structures
                .iter()
                .any(|s| self.is_the_boy(s) && s.pos.is_adjacent(here))
    }

    fn is_the_boy(&self, s: &crate::entity::Structure) -> bool {
        s.kind == StructureKind::Sought(Sought::Boy) && !s.gone
    }

    pub(crate) fn talk_to_boy(&mut self, events: &mut Vec<Event>) -> u32 {
        events.push(if self.boy_near() {
            Event::Dialogue(Topic::Below(Who::Corm))
        } else {
            Event::Blocked
        });
        cost::FREE
    }

    // ---- the Leads page ----------------------------------------------------

    pub(crate) fn job_leads(&self) -> Vec<Lead> {
        let t = text();
        self.jobs
            .errands
            .iter()
            .filter_map(|(job, e)| {
                let j = &t.jobs[job];
                let mut clues = vec![j.steps.get(&e.step)?.clone()];
                if let (Step::Marked, Some(p)) = (e.step, e.place) {
                    clues.push(t.lies_in.replace("{field}", &self.field_named(p.slot)));
                }
                if *job == Job::Corm && matches!(e.step, Step::Asked | Step::Marked) {
                    clues.push(match self.candles_left() {
                        0 => line("dark").into(),
                        n => t.candles.replace("{n}", &n.to_string()),
                    });
                }
                Some(Lead {
                    title: j.title.clone(),
                    heard: crate::leads::heard_from(&j.giver),
                    clues,
                    open: e.step.open(),
                })
            })
            .collect()
    }

    pub(crate) fn job_pins(&self) -> Vec<LeadPin> {
        let here = self.here_slot();
        self.jobs
            .errands
            .iter()
            .filter(|(_, e)| e.step == Step::Marked)
            .filter_map(|(job, e)| {
                let p = e.place.filter(|p| p.slot == here)?;
                let (at, _) = self.mounds.get(p.mound as usize)?;
                Some(LeadPin {
                    at: *at,
                    text: text().jobs[job].pin.clone(),
                })
            })
            .collect()
    }

    /// Another looter has the tent. The village has heard of them only what
    /// it had heard of the last one.
    pub(crate) fn jobs_pass_on(&mut self) {
        self.jobs.word /= 2;
        self.jobs.tidings.clear();
        self.jobs.downed = 0;
        self.village_hears(News::Heir, &mut Vec::new());
    }

    // ---- for the test scripts ----------------------------------------------

    /// "word 5" sets what the village thinks; "news Hand" brings it a piece
    /// of news; "Glove Asked" sets how a job stands; "hill Glove" has its
    /// mound found; "to Glove" stands the looter beside what lies in it.
    #[doc(hidden)]
    pub fn qa_jobs(&mut self, what: &str) -> Option<Vec<Event>> {
        let mut events = Vec::new();
        let (first, second) = what.split_once(' ')?;
        let job = |s: &str| ron::from_str::<Job>(s).ok();
        match first {
            "word" => self.jobs.word = second.parse().ok()?,
            "news" => self.village_hears(ron::from_str(second).ok()?, &mut events),
            "hill" => {
                let job = job(second)?;
                let place = self.lay_sought(laid(job)?)?;
                self.job_to(job, Step::Marked);
                self.jobs.errands.get_mut(&job)?.place = Some(place);
            }
            "to" => {
                let job = job(second)?;
                let at = self
                    .structures
                    .iter()
                    .find(|s| matches!(s.kind, StructureKind::Sought(w) if w.job() == job))?
                    .pos;
                self.player_mut().pos = self.free_near(at, 1)?;
                self.refresh_sight();
            }
            _ => self.job_to(job(first)?, ron::from_str(second).ok()?),
        }
        Some(events)
    }

    /// The jobs for the test scripts.
    pub fn jobs_line(&self) -> String {
        format!(
            "word {} {:?} jobs {} news {}",
            self.jobs.word,
            self.village_regard(),
            Job::ALL
                .iter()
                .map(|j| format!("{j:?}:{:?}", self.job_step(*j)))
                .collect::<Vec<_>>()
                .join(" "),
            self.jobs.tidings.len(),
        )
    }
}

pub(crate) fn line(key: &str) -> &'static str {
    text()
        .lines
        .get(key)
        .unwrap_or_else(|| panic!("data/text/jobs.ron: no line {key}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::country::map;
    use crate::region::MemoryShelf;
    use crate::talk::Key;
    use crate::{ActorKind, Interaction, InteractionTarget};

    /// In camp, on the first day.
    fn camp(seed: u64) -> World {
        let b = Background::Thief;
        let mut w = World::new_region_game(seed, "Ansa", b.character(), Some(b), &mut |_| {});
        w.no_wandering = true;
        w.player_mut().pos = w.camp.gate.unwrap();
        w.refresh_sight();
        w
    }

    /// Down the road into the village.
    fn down(w: &mut World, shelf: &mut MemoryShelf) -> Vec<Event> {
        w.player_mut().pos = w.camp.gate.unwrap();
        w.country.at = Some(map().village());
        w.set_on_trail(true);
        crate::wild::enter(w, shelf, &mut |_| {}).unwrap()
    }

    /// Back up to the camp of the field in hand.
    fn up(w: &mut World, shelf: &mut MemoryShelf) {
        crate::wild::to_map(w, shelf).unwrap();
        w.leave_country();
        w.player_mut().pos = w.camp.gate.unwrap();
        w.refresh_sight();
    }

    fn say(w: &mut World, id: &str) -> Vec<Event> {
        let e = w.perform(Action::Say(Key::of(id)));
        assert!(!e.contains(&Event::Blocked), "{id}: {e:?}");
        e
    }

    fn at_trader(w: &mut World, trader: Trader) {
        // The old hands sit round a table, and it is the table that speaks.
        let at = w.camp.gate.unwrap();
        let spots: Vec<_> = (-60..=60)
            .flat_map(|dy| (-60..=60).map(move |dx| at.offset(dx, dy)))
            .filter(|p| w.is_passable(*p) && w.actor_at(*p).is_none())
            .collect();
        let spot = spots.into_iter().find(|p| {
            w.player_mut().pos = *p;
            w.person_in_reach(trader)
        });
        assert!(spot.is_some(), "nobody can get to {trader:?}");
        assert!(w.person_in_reach(trader), "{trader:?}");
    }

    fn beside(w: &mut World, id: &str) {
        w.qa_village("noon");
        w.qa_village(id);
    }

    fn told(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn first_line(w: &World, who: Who) -> String {
        w.village_page(who).unwrap().line
    }

    #[test]
    fn a_glove_is_asked_for_found_and_brought_home() {
        let (mut w, mut shelf) = (camp(7), MemoryShelf::default());
        down(&mut w, &mut shelf);
        beside(&mut w, "nan");
        say(&mut w, "nan_glove_yes");
        assert_eq!(w.job_step(Job::Glove), Step::Asked);
        assert!(w.job_pins().is_empty());
        up(&mut w, &mut shelf);
        assert!(!w.leads_full());
        at_trader(&mut w, Trader::Diggers);
        say(&mut w, "dig_glove");
        // It is marked on the map, and lies in a chamber under that mound.
        assert_eq!(w.job_pins().len(), 1);
        assert!(w.lead_pins().contains(&w.job_pins()[0]));
        w.qa_jobs("to Glove").unwrap();
        assert_eq!(w.player().pos.level, CRYPTS);
        let (id, st) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Sought(Sought::Digger))
            .map(|(id, s)| (id, s.clone()))
            .unwrap();
        let act = (InteractionTarget::Structure(id), Interaction::SearchFallen);
        assert!(w.interactions_at(st.pos).contains(&act));
        let e = w.perform(Action::Interact(act.0, act.1));
        assert!(told(&e).contains("a crow on it"), "{e:?}");
        assert!(!w.interactions_at(st.pos).contains(&act), "only once");
        assert_eq!(w.job_step(Job::Glove), Step::Found);
        assert!(w.job_pins().is_empty());
        // Back to whoever asked.
        assert!(w.camp.lessons.is_empty());
        down(&mut w, &mut shelf);
        beside(&mut w, "nan");
        say(&mut w, "nan_pair");
        assert_eq!(w.job_step(Job::Glove), Step::Well);
        assert_eq!(w.camp.lessons, [Skill::Detection]);
        assert_eq!(w.jobs.word, 2);
        assert!(w.leads().iter().all(|l| !l.open));
        let e = w.perform(Action::Say(Key::of("nan_liked")));
        assert!(e.contains(&Event::Blocked));
    }

    #[test]
    fn whoever_has_the_key_wakes_in_the_croft() {
        let (mut w, mut shelf) = (camp(7), MemoryShelf::default());
        down(&mut w, &mut shelf);
        w.qa_jobs("Hallams Well").unwrap();
        w.qa_village("evening");
        w.qa_village("sele");
        let day = w.day();
        say(&mut w, "sele_croft");
        assert_eq!(w.day(), day + 1);
        let place = w.village_place().unwrap();
        assert!(place.starts_with("The Hallams' croft"), "{place}");
        assert!(w.is_visible(w.player().pos), "somewhere with a view");
    }

    #[test]
    fn everything_that_is_looked_for_has_a_place_in_every_field() {
        for seed in [3, 7, 11] {
            let mut w = camp(seed);
            for job in Job::ALL {
                if laid(job).is_some() {
                    w.qa_jobs(&format!("hill {job:?}"))
                        .unwrap_or_else(|| panic!("{job:?} in {seed}"));
                }
            }
            let mut mounds: Vec<u16> = w
                .jobs
                .errands
                .values()
                .map(|e| e.place.unwrap().mound)
                .collect();
            mounds.sort_unstable();
            mounds.dedup();
            assert_eq!(mounds.len(), 4, "each has a mound to itself");
            for job in [Job::Glove, Job::Water, Job::Hallams, Job::Corm] {
                w.qa_jobs(&format!("to {job:?}")).unwrap();
            }
        }
    }

    #[test]
    fn a_boy_who_was_lied_to_goes_up_and_can_be_fetched() {
        let (mut w, mut shelf) = (camp(7), MemoryShelf::default());
        down(&mut w, &mut shelf);
        beside(&mut w, "corm");
        say(&mut w, "corm_lie");
        up(&mut w, &mut shelf);
        w.skip(3 * 8640, &mut Vec::new());
        down(&mut w, &mut shelf);
        assert_eq!(w.job_step(Job::Corm), Step::Gone);
        assert!(w.villagers().iter().all(|v| v.id != "corm"));
        beside(&mut w, "sele");
        assert!(first_line(&w, Who::Sele).starts_with("He did the kale."));
        say(&mut w, "sele_gone");
        up(&mut w, &mut shelf);
        at_trader(&mut w, Trader::Hiring);
        say(&mut w, "crake_corm");
        let lead = &w.job_leads()[0];
        assert!(lead
            .clues
            .iter()
            .any(|c| c.contains("candles for about 12")));
        w.qa_jobs("to Corm").unwrap();
        w.perform(Action::Wait);
        let (id, _) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Sought(Sought::Boy))
            .unwrap();
        let e = w.perform(Action::Interact(
            InteractionTarget::Structure(id),
            Interaction::Talk,
        ));
        assert!(
            e.contains(&Event::Dialogue(Topic::Below(Who::Corm))),
            "{e:?}"
        );
        assert!(first_line(&w, Who::Corm).starts_with("I've been counting."));
        let e = say(&mut w, "corm_home");
        assert!(told(&e).contains("It's grass."), "{e:?}");
        assert!(!w.boy_near() && w.structure(id).gone);
        down(&mut w, &mut shelf);
        assert!(w.villagers().iter().any(|v| v.id == "corm"));
        assert_eq!(w.village_regard(), Regard::Known);
        beside(&mut w, "sele");
        assert!(w
            .talk_roots(Who::Sele)
            .iter()
            .any(|r| r.words == "How is he?"));
    }

    #[test]
    fn a_boy_who_is_left_there_runs_out_of_candles() {
        let mut w = camp(7);
        w.qa_jobs("Corm Asked").unwrap();
        at_trader(&mut w, Trader::Hiring);
        w.skip(5 * 8640, &mut Vec::new());
        say(&mut w, "crake_corm");
        w.skip(6 * 8640, &mut Vec::new());
        w.perform(Action::Wait);
        assert_eq!(w.candles_left(), 1);
        w.skip(8640, &mut Vec::new());
        w.perform(Action::Wait);
        assert!(w.job_leads()[0].clues.contains(&line("dark").to_string()));
        w.qa_jobs("to Corm").unwrap();
        assert!(!w.boy_near());
        let id = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Sought(Sought::DeadBoy))
            .unwrap()
            .0;
        let e = w.perform(Action::Interact(
            InteractionTarget::Structure(id),
            Interaction::SearchFallen,
        ));
        assert!(told(&e).ends_with("It is in red.") || told(&e).contains("It is in red."));
        let mut shelf = MemoryShelf::default();
        down(&mut w, &mut shelf);
        beside(&mut w, "sele");
        let lessons = w.camp.lessons.clone();
        say(&mut w, "sele_shirt_back");
        assert_eq!((&w.camp.lessons, w.jobs.word), (&lessons, -1));
        assert!(["Five.", "You'll be wanting the smith. He's along there."]
            .contains(&first_line(&w, Who::Sele).as_str()));
        assert!(w.villagers().iter().all(|v| v.id != "corm"));
    }

    #[test]
    fn the_hand_takes_a_grave_good_or_a_loaf() {
        for (id, step) in [("hob_good", Step::Well), ("hob_loaf", Step::Other)] {
            let (mut w, mut shelf) = (camp(7), MemoryShelf::default());
            down(&mut w, &mut shelf);
            beside(&mut w, "hob");
            for i in w.carried_items() {
                if w.item(i).kind == ItemKind::Rations {
                    w.destroy_item(i);
                }
            }
            say(&mut w, "hob_back");
            // Neither can be done with an empty pack.
            assert!(w
                .perform(Action::Say(Key::of(id)))
                .contains(&Event::Blocked));
            if step == Step::Well {
                let ring = w.hand(Find::plain(ItemKind::Ring), &mut Vec::new());
                w.items[ring.unwrap().0 as usize].notable = true;
                say(&mut w, id);
                assert!(w.grave_good().is_none());
                assert_eq!(w.carried_count(ItemKind::Rations), 3);
            } else {
                w.hand(Find::plain(ItemKind::Rations), &mut Vec::new());
                say(&mut w, id);
                assert_eq!(w.carried_count(ItemKind::Rations), 0);
            }
            assert_eq!(w.job_step(Job::Hand), step);
        }
    }

    #[test]
    fn a_ham_goes_up_to_the_camp_and_pays_for_the_pottage() {
        let (mut w, mut shelf) = (camp(7), MemoryShelf::default());
        w.qa_jobs("Ham Asked").unwrap();
        at_trader(&mut w, Trader::Hiring);
        say(&mut w, "ham_give");
        down(&mut w, &mut shelf);
        w.qa_village("evening");
        w.qa_village("bar");
        let price = |w: &World| {
            w.village_offers(Trader::Alewife)
                .into_iter()
                .find(|o| o.label.contains("pottage"))
                .unwrap()
                .price
        };
        assert_eq!(price(&w), None);
        w.qa_jobs("word -6").unwrap();
        assert!(price(&w).is_some(), "but not for anybody they won't have");
    }

    #[test]
    fn what_the_village_thinks_is_in_its_prices_its_beds_and_its_children() {
        let (mut w, mut shelf) = (camp(7), MemoryShelf::default());
        down(&mut w, &mut shelf);
        w.qa_village("evening");
        w.qa_village("bar");
        let bed = |w: &World| {
            let all = w.village_offers(Trader::Alewife);
            all.into_iter()
                .find(|o| o.label.starts_with("The bed"))
                .unwrap()
        };
        let stock = &crate::data::data().camp.stock;
        let rows: Vec<usize> = (0..stock.len())
            .filter(|i| stock[*i].trader.of_village())
            .collect();
        let mut asked = Vec::new();
        for (word, regard, tenths) in [
            (-4, Regard::Shunned, 21),
            (0, Regard::Stranger, 15),
            (3, Regard::Known, 12),
            (7, Regard::Own, 8),
        ] {
            w.jobs.word = word;
            assert_eq!(w.village_regard(), regard);
            assert_eq!(bed(&w).price, Some(tenths), "{regard:?}");
            assert_eq!(bed(&w).note == text().no_bed, regard == Regard::Shunned);
            let nan = w.villagers().iter().any(|v| v.id == "nan");
            assert_eq!(nan, regard != Regard::Shunned);
            let prices = rows.iter().map(|r| w.buy_price(*r).unwrap());
            asked.push(prices.collect::<Vec<_>>());
        }
        // Goods cost a friend what they cost a stranger.
        assert!(asked[0]
            .iter()
            .zip(&asked[1])
            .all(|(cold, usual)| cold > usual));
        assert!(asked[2] == asked[1] && asked[3] == asked[1]);
    }

    #[test]
    fn each_of_them_has_a_word_for_a_friend_and_for_the_other_kind() {
        let (mut w, mut shelf) = (camp(7), MemoryShelf::default());
        let e = down(&mut w, &mut shelf);
        assert!(!told(&e).contains(&text().arrive_own));
        for (word, lines) in [(-10, &text().cold), (10, &text().warm)] {
            w.jobs.word = word;
            for v in w.villagers() {
                let line = w.village_mind(v.id, v.who, true, 1).unwrap();
                assert!(lines[v.id].iter().any(|l| l == line), "{}", v.id);
            }
            up(&mut w, &mut shelf);
            // By daylight.
            w.qa_jobs(&format!("word {word}")).unwrap();
            let e = told(&down(&mut w, &mut shelf));
            let t = text();
            assert!(e.contains(if word < 0 {
                &t.arrive_shunned
            } else {
                &t.arrive_own
            }));
        }
    }

    #[test]
    fn news_is_brought_up_once_by_the_one_who_minds_it() {
        let (mut w, mut shelf) = (camp(7), MemoryShelf::default());
        down(&mut w, &mut shelf);
        beside(&mut w, "jenet");
        let talk = |w: &mut World| {
            let at = w.villager(Who::Jenet).unwrap().pos;
            w.perform(Action::Interact(
                InteractionTarget::Walker(at),
                Interaction::Talk,
            ));
        };
        talk(&mut w);
        up(&mut w, &mut shelf);
        let mut events = Vec::new();
        for _ in 0..rules().quiet {
            w.village_hears_of_a_death(ActorKind::BoneWalker, false, &mut events);
        }
        w.village_hears_of_a_death(ActorKind::Rabbit, true, &mut events);
        w.village_hears_of_a_death(ActorKind::RivalLooter, false, &mut events);
        assert_eq!((w.jobs.word, w.jobs.tidings.len()), (1, 1));
        assert!(events.is_empty(), "nobody in camp sees it change");
        down(&mut w, &mut shelf);
        beside(&mut w, "jenet");
        let news = &text().news[&News::Quiet].lines[0];
        talk(&mut w);
        assert_eq!(&first_line(&w, Who::Jenet), news);
        talk(&mut w);
        assert_eq!(
            &first_line(&w, Who::Jenet),
            news,
            "for the rest of that day"
        );
        w.skip(8640, &mut Vec::new());
        beside(&mut w, "jenet");
        talk(&mut w);
        assert_ne!(&first_line(&w, Who::Jenet), news);
        // Not without end.
        for _ in 0..5 {
            w.village_hears(News::Quiet, &mut events);
        }
        assert_eq!(w.jobs.word, 3);
        assert_eq!(w.village_regard(), Regard::Known);
    }

    #[test]
    fn a_man_who_ran_is_held_against_them_and_one_who_fought_is_not() {
        let mut w = camp(7);
        let at = w.free_near(w.player().pos, 3).unwrap();
        for (state, word) in [
            (crate::ai::State::Hunting, 0),
            (crate::ai::State::Fleeing, -2),
            (crate::ai::State::Idle, -4),
        ] {
            let id = w.spawn_actor(ActorKind::RivalLooter, at).unwrap();
            w.actors[id.0 as usize].mind.state = state;
            w.hurt_by(id, 99, true, &mut Vec::new());
            assert_eq!(w.jobs.word, word, "{state:?}");
        }
        assert_eq!(w.village_regard(), Regard::Shunned);
    }

    #[test]
    fn the_next_looter_has_half_the_name_and_all_of_the_errands() {
        let mut w = camp(7);
        w.qa_jobs("hill Glove").unwrap();
        w.qa_jobs("word 6").unwrap();
        w.qa_jobs("news Hand").unwrap();
        w.leads_pass_on();
        assert_eq!(w.jobs.word, 4);
        assert_eq!(w.job_step(Job::Glove), Step::Marked);
        let left: Vec<News> = w.jobs.tidings.iter().map(|t| t.news).collect();
        assert_eq!(left, [News::Heir]);
    }

    #[test]
    fn every_ending_can_be_said_and_every_step_has_a_clue() {
        use Step::*;
        let nodes = &crate::leads::text().talk;
        let mut ends: BTreeMap<Job, Vec<Step>> = BTreeMap::new();
        for n in nodes {
            if let Some((job, step)) = n.does.and_then(moves) {
                ends.entry(job).or_default().push(step);
                // A deed is offered only at the step before it.
                assert!(!n.when.is_empty() || n.who == Who::Clerk, "{}", n.id);
            }
        }
        for job in Job::ALL {
            let steps = &ends[&job];
            assert!(steps.contains(&Asked) && steps.contains(&Well) && steps.contains(&Other));
            assert_eq!(steps.contains(&Marked), laid(job).is_some());
            let t = &text().jobs[&job];
            for s in steps {
                assert!(t.steps.contains_key(s), "{job:?} {s:?}");
            }
            assert_eq!(t.steps.contains_key(&Found), laid(job).is_some());
            assert_eq!(!t.pin.is_empty(), laid(job).is_some());
        }
        let raw = include_str!("../../../data/text/jobs.ron");
        assert!(!raw.contains('\u{2014}'));
        let folk = crate::village::ids().collect::<Vec<_>>();
        for id in &folk {
            assert!(text().warm.contains_key(*id), "{id}");
            assert!(*id == "nan" || text().cold.contains_key(*id), "{id}");
        }
        for line in text().news.values().flat_map(|n| &n.lines) {
            assert!(line.chars().count() <= 400 && !line.contains(['[', '{']));
        }
    }
}
