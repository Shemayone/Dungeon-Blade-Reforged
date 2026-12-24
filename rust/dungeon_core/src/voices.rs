//! Conversations with the dead. A voice outlives its visible apparition.
//! Only committed answers are actions. A question can wait through a fight.
use crate::dialogue::{Dialogue, Next, Portrait, Reply, Topic};
use crate::{Action, Background, Deal, Event, GridPos, ItemId, StructureKind, Tile, Trader, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    past_looter_percent: u32,
    question_interval: u64,
    scout_interval: u64,
    familiar: u8,
    trusted: u8,
    devoted: u8,
    bitter: u8,
    grudge_lie_percent: u32,
    friend_lie_percent: u32,
    release_relief: i32,
    memory_range: u32,
    watch_radius: u32,
    reactions: BTreeMap<Choice, (i16, i16, i16)>,
    bronze_kind: (i16, i16, i16),
    bronze_frank: (i16, i16, i16),
    salt_anger: u8,
    binding_anger: u8,
    return_trust: u8,
    startled_turns: u64,
    gift_relief: i32,
}
fn rules() -> &'static Rules {
    static DATA: OnceLock<Rules> = OnceLock::new();
    DATA.get_or_init(|| {
        ron::from_str(include_str!("../../../data/voices.ron")).expect("voices.ron")
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub enum Era {
    Hesk,
    Bronze,
    Lost,
}
impl Era {
    pub fn sheet(self) -> &'static str {
        match self {
            Self::Hesk => "whisperer",
            Self::Bronze => "whisperer_bronze",
            Self::Lost => "whisperer_lost",
        }
    }
}

#[derive(Deserialize)]
struct Life {
    job: String,
    death: String,
    memory: String,
}
#[derive(Deserialize)]
struct Script {
    lives: Vec<Life>,
    lines: BTreeMap<String, String>,
    whispers: Vec<String>,
}
#[derive(Deserialize)]
struct Book {
    common: BTreeMap<String, String>,
    people: BTreeMap<Era, Script>,
}
fn book() -> &'static Book {
    static DATA: OnceLock<Book> = OnceLock::new();
    DATA.get_or_init(|| {
        ron::from_str(&crate::text::fill(include_str!(
            "../../../data/text/voices.ron"
        )))
        .expect("text/voices.ron")
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Choice {
    Name,
    Listen,
    Promise,
    Renounce,
    Confess,
    Apologise,
    Mock,
    Silence,
    Stay,
    Release,
    Kind,
    Frank,
    Cruel,
    Challenge,
    Unbind,
    Offer,
    Remember,
    Explain,
    Speak,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Page {
    Welcome,
    Past,
    Place,
    Us,
    Task,
    Question,
    Life,
    Death,
    Loved,
    Memory,
    Knowledge,
    Fear,
    Others,
    Object,
    Watch,
    Opinion,
    History,
    Truth,
    Confirm,
    Answer(Choice),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Question {
    Hurt,
    Meal,
    Body,
    Dark,
    Camp,
    Alone,
    Promise,
}
impl Question {
    fn key(self) -> &'static str {
        match self {
            Self::Hurt => "hurt",
            Self::Meal => "meal",
            Self::Dark => "dark",
            Self::Body => "body",
            Self::Camp => "camp",
            Self::Alone => "alone",
            Self::Promise => "kept",
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
enum Pledge {
    #[default]
    None,
    Given,
    Found,
    Kept,
    Broken,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Former {
    field: u16,
    pos: GridPos,
    day: u32,
    background: Option<Background>,
    gear: Option<crate::ItemKind>,
    cause: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Voice {
    id: u32,
    name: String,
    era: Era,
    life: usize,
    former: Option<Former>,
    claim: Option<(u16, ItemId)>,
    met: u32,
    trust: u8,
    attachment: u8,
    resentment: u8,
    acts: Vec<Choice>,
    pledge: Pledge,
    question: Option<Question>,
    announced: Option<Question>,
    heard: Vec<Question>,
    next_question: u64,
    scout_after: u64,
    flash_until: u64,
    injured: u32,
    deaths: u32,
    opened: u32,
    journeys: u32,
    alarms: u32,
    followed: bool,
    lied: bool,
    bound: bool,
    unbindable: bool,
    muted: bool,
    returned: bool,
    salted: bool,
    forgiven: bool,
    last_warning: Option<GridPos>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Voices {
    serial: u32,
    current: Option<Voice>,
    // Records for the named follower and owners left with their goods.
    waiting: Vec<Voice>,
    companion: Option<u32>,
    // Only pieces taken to a different field need their birthplace recorded.
    away: BTreeMap<(u16, ItemId), u16>,
    released: Vec<(u16, GridPos, u32)>,
    pub(crate) blessing: bool,
}
impl Voices {
    pub(crate) fn move_claim(&mut self, from: (u16, ItemId), to: (u16, ItemId)) {
        let home = self.away.remove(&from).unwrap_or(from.0);
        if home != to.0 {
            self.away.insert(to, home);
        }
        for v in self.current.iter_mut().chain(self.waiting.iter_mut()) {
            if v.claim == Some(from) {
                v.claim = Some(to);
            }
        }
    }

    pub(crate) fn in_home_field(&self, field: u16, item: ItemId) -> bool {
        !self.away.contains_key(&(field, item))
    }
}
impl Voice {
    fn script(&self) -> &'static Script {
        &book().people[&self.era]
    }
    fn bitter(&self) -> bool {
        self.resentment >= rules().bitter
    }
    fn friend(&self) -> bool {
        !self.bound && !self.bitter() && self.trust >= rules().trusted
    }
    fn possessive(&self) -> bool {
        self.attachment >= rules().devoted && self.resentment > 0
    }
    fn stage(&self) -> u8 {
        if self.friend() && self.pledge == Pledge::Kept {
            2
        } else if self.acts.contains(&Choice::Name) && self.trust >= rules().familiar {
            1
        } else {
            0
        }
    }
    fn mood(&self) -> &'static str {
        if self.bound {
            "bound"
        } else if self.possessive() {
            "cling"
        } else if self.bitter() {
            "bitter"
        } else if self.friend() && self.attachment >= rules().devoted {
            "devoted"
        } else if self.friend() {
            "friend"
        } else if self.trust >= rules().familiar {
            "familiar"
        } else {
            "stranger"
        }
    }
    fn line(&self, key: &str) -> String {
        let s = self.script();
        let line = s.lines.get(key).unwrap_or_else(|| &book().common[key]);
        let job = &s.lives[self.life].job;
        line.replace("{name}", &self.name).replace(
            "{job}",
            self.former
                .as_ref()
                .map(|f| {
                    f.background
                        .map_or(&book().common["looter"][..], |b| b.name())
                })
                .unwrap_or(job),
        )
    }
    fn prompt(&mut self, q: Question) {
        if !self.heard.contains(&q)
            && (self.question.is_none() || matches!(q, Question::Body | Question::Promise))
        {
            self.question = Some(q);
        }
    }
    fn here(&self, w: &World) -> bool {
        self.former.as_ref().is_some_and(|f| {
            f.field == w.here_slot()
                && f.pos.level == w.player().pos.level
                && f.pos.distance(w.player().pos) <= rules().memory_range
        })
    }
}

impl World {
    fn ghost_voice(&self) -> Option<&Voice> {
        self.haunt.as_ref()?;
        self.voices.current.as_ref()
    }
    pub fn whisperer_era(&self) -> Option<Era> {
        self.ghost_voice().map(|v| v.era)
    }
    pub fn ghost_topic(&self) -> Option<Topic> {
        self.ghost_voice()
            .map(|v| Topic::Ghost(v.id, Page::Welcome))
    }
    fn new_voice(
        &mut self,
        name: String,
        era: Era,
        life: usize,
        former: Option<Former>,
        claim: Option<(u16, ItemId)>,
    ) -> Voice {
        self.voices.serial += 1;
        Voice {
            id: self.voices.serial,
            name,
            era,
            life,
            former,
            claim,
            met: self.day(),
            trust: 0,
            attachment: 0,
            resentment: 0,
            acts: vec![],
            pledge: Pledge::None,
            question: None,
            announced: None,
            heard: vec![],
            next_question: self.turn() + rules().question_interval,
            scout_after: self.turn(),
            flash_until: 0,
            injured: self.player().health.wound_points(),
            deaths: 0,
            opened: 0,
            journeys: 0,
            alarms: 0,
            followed: false,
            lied: false,
            bound: false,
            unbindable: false,
            muted: false,
            returned: false,
            salted: false,
            forgiven: false,
            last_warning: None,
        }
    }

    /// Keep a predecessor's existing name, including in an old replay.
    pub(crate) fn restore_voice(&mut self) {
        let old = self.story.follower.clone();
        let active = self.haunt.as_ref().map(|h| h.name.clone());
        if let Some(name) = old.clone().filter(|n| Some(n) != active.as_ref()) {
            let v = self.new_voice(name, Era::Hesk, 0, None, None);
            self.voices.companion = Some(v.id);
            self.voices.waiting.push(v);
        }
        if let Some(name) = active {
            let claim = self
                .haunt
                .as_ref()
                .and_then(|h| h.piece)
                .map(|p| (self.here_slot(), p.0));
            let mut v = self.new_voice(name, Era::Hesk, 0, None, claim);
            v.bound = self.sorcery.bound;
            v.unbindable = self.sorcery.unbindable;
            if old.is_some() {
                self.voices.companion = Some(v.id);
            }
            self.voices.current = Some(v);
        }
    }

    pub(crate) fn next_listener(&mut self) {
        self.story.follower = None;
        self.voices.current = None;
        self.voices.waiting.clear();
        self.voices.companion = None;
        self.voices.blessing = false;
    }

    fn fallen_voice(&self) -> Option<(String, Former)> {
        self.legacy
            .fallen
            .iter()
            .rev()
            .find(|f| {
                !matches!(
                    f.rest,
                    crate::legacy::Rest::Buried | crate::legacy::Rest::Spared
                ) && !self
                    .voices
                    .released
                    .contains(&(self.here_slot(), f.pos, f.day))
            })
            .map(|f| {
                (
                    f.name.clone(),
                    Former {
                        field: self.here_slot(),
                        pos: f.pos,
                        day: f.day,
                        background: f.background,
                        gear: f
                            .wielded
                            .and_then(|id| self.items.get(id.0 as usize))
                            .map(|i| i.kind),
                        cause: f.cause.clone(),
                    },
                )
            })
    }

    pub(crate) fn meet_voice(&mut self, returning: bool, forced: Option<Era>) {
        if self.voices.current.is_some() {
            self.pause_voice();
        }
        let h = self.haunt.as_ref().unwrap();
        let claim = h.piece.map(|p| (self.here_slot(), p.0));
        let old = self.voices.waiting.iter().position(|v| {
            if returning {
                Some(v.id) == self.voices.companion
            } else {
                claim.is_some() && claim == v.claim
            }
        });
        let v = if let Some(n) = old {
            self.voices.waiting.remove(n)
        } else {
            let mut name = h.name.clone();
            // The same encounter always gives the same life. Expanding
            // the cast must not reroll later combat, travel or loot.
            let mut story = crate::rng::Rng::new(
                self.play_rng.clone().next_u64() ^ u64::from_le_bytes(*b"whispers"),
            );
            let era = forced.unwrap_or_else(|| story.choose(&[Era::Hesk, Era::Bronze, Era::Lost]));
            let life = story.below_incl(book().people[&era].lives.len() as u32 - 1) as usize;
            let mut former = None;
            if era == Era::Lost {
                if let Some((dead, record)) = self
                    .fallen_voice()
                    .filter(|_| forced.is_some() || story.percent(rules().past_looter_percent))
                {
                    name = dead;
                    former = Some(record);
                } else {
                    name = crate::names::looter_name(&mut story);
                }
            } else if era == Era::Bronze {
                name = book().people[&era].lines[&format!("name_{life}")].clone();
            }
            self.new_voice(name, era, life, former, claim)
        };
        self.haunt.as_mut().unwrap().name = v.name.clone();
        self.sorcery.bound = v.bound;
        self.sorcery.unbindable = v.unbindable;
        self.voices.current = Some(v);
    }

    pub(crate) fn remember_follower(&mut self) {
        if let Some(v) = &self.voices.current {
            self.voices.companion = Some(v.id);
            self.story.follower = Some(v.name.clone());
            if let Some(h) = &mut self.haunt {
                h.zone = None;
            }
        }
    }
    pub(crate) fn pause_voice(&mut self) {
        if let Some(mut v) = self.voices.current.take() {
            v.bound = self.sorcery.bound;
            v.unbindable = self.sorcery.unbindable;
            if Some(v.id) == self.voices.companion || v.claim.is_some() {
                self.voices.waiting.push(v);
            }
        }
        self.sorcery.bound = false;
        self.sorcery.unbindable = false;
    }
    pub(crate) fn haunt_home(&self) -> bool {
        self.ghost_voice().is_some_and(|v| {
            v.possessive() || matches!(v.pledge, Pledge::Given | Pledge::Found | Pledge::Kept)
        })
    }
    pub(crate) fn salt_voice(&mut self) {
        if let Some(v) = self.voices.current.as_mut() {
            v.salted = true;
            v.resentment = v.resentment.saturating_add(rules().salt_anger);
        }
    }
    pub(crate) fn returned_goods(&mut self) {
        if let Some(v) = self.voices.current.as_mut() {
            v.returned = true;
            v.claim = None;
            v.trust = v.trust.saturating_add(rules().return_trust);
            v.resentment = v.resentment.saturating_sub(1);
        }
    }
    pub(crate) fn voice_binding(&mut self, bound: bool) {
        if let Some(v) = self.voices.current.as_mut() {
            v.bound = bound;
            v.resentment = v.resentment.saturating_add(rules().binding_anger);
        }
    }
    pub(crate) fn voice_friend(&self) -> bool {
        self.ghost_voice().is_some_and(Voice::friend)
    }
    pub(crate) fn voice_truth(&mut self, truth: bool) -> bool {
        if self.ghost_voice().is_some_and(Voice::bitter) {
            !self.play_rng.percent(rules().grudge_lie_percent)
        } else if self.voice_friend() {
            !self.play_rng.percent(rules().friend_lie_percent)
        } else {
            truth
        }
    }
    pub(crate) fn voice_murmur(&mut self, shared: &[String]) -> String {
        // One choice, just as for the original pool of murmurs.
        let personal = self
            .ghost_voice()
            .map_or(&[][..], |v| v.script().whispers.as_slice());
        let n = self
            .play_rng
            .below_incl((shared.len() + personal.len() - 1) as u32) as usize;
        shared
            .get(n)
            .unwrap_or_else(|| &personal[n - shared.len()])
            .clone()
    }
    pub(crate) fn voice_spoke(&mut self, lie: bool, known: bool) {
        let now = self.turn();
        if let Some(v) = &mut self.voices.current {
            v.flash_until = now + rules().startled_turns;
            if known && lie {
                v.lied = true;
            }
        }
    }
    pub(crate) fn muted(&self) -> bool {
        self.ghost_voice().is_some_and(|v| v.muted)
    }
}

impl World {
    fn near_grave(&self) -> Option<GridPos> {
        let here = self.player().pos;
        self.structures()
            .filter(|(_, s)| {
                s.pos.level == here.level
                    && !s.hidden
                    && !s.gone
                    && s.pos.distance(here) <= rules().memory_range
                    && self.is_visible(s.pos)
                    && (s.burial.is_some()
                        || matches!(
                            s.kind,
                            StructureKind::Sarcophagus
                                | StructureKind::Coffin
                                | StructureKind::PitGrave
                                | StructureKind::Remains
                                | StructureKind::DeadLooter
                        ))
            })
            .min_by_key(|(_, s)| s.pos.distance(here))
            .map(|(_, s)| s.pos)
    }
    fn earth(&self) -> bool {
        let p = self.player().pos;
        matches!(
            self.current_level().tile(p.x, p.y),
            Tile::EarthFloor | Tile::Water { .. } | Tile::Grass { .. }
        )
    }
    fn can_witness(&self, v: &Voice) -> bool {
        if self.at_camp() {
            return false;
        }
        match v.era {
            Era::Hesk => self.near_grave().is_some(),
            Era::Bronze => self.earth(),
            Era::Lost => {
                if v.former.is_some() {
                    v.here(self)
                } else {
                    self.player().pos.level > 0 && self.near_grave().is_some()
                }
            }
        }
    }
    fn can_finish(&self, v: &Voice) -> bool {
        let here = self.player().pos;
        match v.era {
            Era::Hesk => here.level == 0 && crate::light::daylight(self.turn()) > 0,
            Era::Bronze => {
                !self.at_camp()
                    && here.level > 0
                    && self.carried_light().is_none()
                    && self.sight().brightness(here) == 0
            }
            Era::Lost => self.at_camp() && self.person_in_reach(Trader::Keeper),
        }
    }
    fn can_talk(&self) -> bool {
        self.over.is_none()
            && !self.player().health.is_down()
            && self.panic_left == 0
            && self.player().health.paralysed == 0
    }
    fn allowed(&self, v: &Voice, c: Choice) -> bool {
        use Choice::*;
        if !self.can_talk() {
            return false;
        }
        let done = |a| v.acts.contains(&a);
        match c {
            Name => !done(Name),
            Listen => done(Name) && !done(Listen),
            Promise => {
                done(Listen)
                    && matches!(v.pledge, Pledge::None | Pledge::Broken)
                    && self.voices.companion.is_none_or(|id| id == v.id)
            }
            Renounce => matches!(v.pledge, Pledge::Given | Pledge::Found),
            Remember => v.pledge == Pledge::Given && self.can_witness(v),
            Speak => v.pledge == Pledge::Found && self.can_finish(v),
            Apologise => v.resentment > 0 && !v.forgiven,
            Mock => !done(Mock),
            Silence => !v.muted,
            Stay => v.muted || (v.pledge == Pledge::Kept && !done(Stay)),
            Kind | Frank | Cruel => v.question.is_some(),
            Unbind => v.bound,
            Challenge => v.lied,
            Explain => done(Listen) && !done(Explain),
            Confess => v.trust >= rules().familiar && !done(Confess),
            Release => v.pledge == Pledge::Kept && !v.bound,
            Offer => v.resentment > 0 && self.offering().is_some(),
        }
    }
    fn offering(&self) -> Option<ItemId> {
        self.carried_items().into_iter().find(|i| {
            self.item(*i).notable
                && self
                    .haunt
                    .as_ref()
                    .and_then(|h| h.piece)
                    .is_none_or(|(a, _)| a != *i)
        })
    }
    fn voice_object(&self) -> Option<ItemId> {
        self.haunt
            .as_ref()?
            .piece
            .map(|p| p.0)
            .or_else(|| self.offering())
            .or_else(|| self.carried_light())
    }
    pub(crate) fn ghost_page(&self, id: u32, page: Page) -> Option<Dialogue> {
        use Choice::*;
        use Page::*;
        let v = self
            .ghost_voice()
            .filter(|v| v.id == id && self.can_talk())?;
        let mut replies = vec![];
        let mut add = |words: String, next: Next| {
            replies.push(Reply {
                words,
                check: None,
                next,
            })
        };
        macro_rules! go {
            ($key:expr,$to:expr) => {
                add(v.line($key), Next::Page(Topic::Ghost(id, $to)))
            };
        }
        macro_rules! act {
            ($key:expr,$a:expr) => {
                if self.allowed(v, $a) {
                    add(v.line($key), Next::Act(Action::AnswerGhost(id, $a)));
                }
            };
        }
        let life = &v.script().lives[v.life];
        let known = v.acts.contains(&Name);
        let mut back = Welcome;
        let mut detail = String::new();
        let line = match page {
            Welcome => {
                if v.question.is_some() {
                    go!("answer", Question);
                }
                go!("past", Past);
                go!("place", Place);
                go!("us", Us);
                if v.acts.contains(&Listen) {
                    go!("task", Task);
                }
                if v.muted {
                    act!("resume", Stay);
                }
                v.line(if v.muted { "quiet" } else { v.mood() })
            }
            Past => {
                if !known {
                    act!("ask_name", Name);
                } else {
                    go!("ask_name", Life);
                }
                go!("ask_death", Death);
                go!("ask_loved", Loved);
                if v.acts.contains(&Listen) {
                    go!("listen", Memory);
                } else {
                    act!("listen", Listen);
                }
                if v.acts.contains(&Confess) {
                    go!("confess", Truth);
                } else {
                    act!("confess", Confess);
                }
                v.line("past_intro")
            }
            Life | Answer(Name) => {
                back = Past;
                if !v.acts.contains(&Listen) {
                    act!("listen", Listen);
                }
                go!("ask_death", Death);
                v.line(if v.former.is_some() {
                    "former_name"
                } else {
                    "identity"
                })
            }
            Death => {
                back = Past;
                if let Some(f) = &v.former {
                    let gear = f.gear.map_or(&book().common["hands"][..], |k| k.name());
                    v.line("former_death")
                        .replace("{cause}", &f.cause)
                        .replace("{gear}", gear)
                } else {
                    life.death.clone()
                }
            }
            Loved => {
                back = Past;
                v.line("loved")
            }
            Memory | Answer(Listen) => {
                back = Past;
                go!("task", Task);
                if v.former.is_some() {
                    v.line("former_memory")
                } else {
                    life.memory.clone()
                }
            }
            Truth | Answer(Confess) => {
                back = Past;
                v.line(if v.former.is_some() {
                    "former_truth"
                } else {
                    "truth"
                })
            }
            Place => {
                go!("ask_knowledge", Knowledge);
                if self.voice_object().is_some() {
                    go!("ask_object", Object);
                }
                go!("ask_watch", Watch);
                go!("ask_others", Others);
                if v.lied {
                    act!("challenge", Challenge);
                }
                v.line(if v.here(self) {
                    "body"
                } else if self.at_camp() {
                    "at_camp"
                } else if self.near_grave().is_some() {
                    "grave"
                } else if self.earth() {
                    "ground"
                } else {
                    "stone"
                })
            }
            Knowledge => {
                back = Place;
                act!("explain", Explain);
                v.line("knowledge")
            }
            Object => {
                back = Place;
                let item = self.voice_object()?;
                v.line(if self.haunt.as_ref()?.piece.is_some() {
                    "claim"
                } else {
                    "object"
                })
                .replace("{item}", &self.item(item).plain_name())
            }
            Watch => {
                back = Place;
                if v.bitter() || v.muted {
                    v.line("refuse")
                } else if self.actors().any(|(id, a)| {
                    id != crate::ActorId::PLAYER
                        && a.alive
                        && a.pos.level == self.player().pos.level
                        && a.pos.distance(self.player().pos) <= rules().watch_radius
                        && !self.is_visible(a.pos)
                }) {
                    v.line("watching")
                } else {
                    v.line("still")
                }
            }
            Others => {
                back = Place;
                v.line("others")
            }
            Us => {
                go!("opinion", Opinion);
                go!("ask_fear", Fear);
                go!("history", History);
                go!("terms", Confirm);
                v.line("why")
            }
            Opinion => {
                back = Us;
                v.line(v.mood())
            }
            Fear => {
                back = Us;
                v.line("fear")
            }
            History => {
                back = Us;
                detail = v
                    .line("record")
                    .replace(
                        "{days}",
                        &(self.day().saturating_sub(v.met) + 1).to_string(),
                    )
                    .replace("{journeys}", &v.journeys.to_string())
                    .replace("{deaths}", &v.deaths.to_string())
                    .replace("{opened}", &v.opened.to_string());
                v.line(if v.salted {
                    "salted"
                } else if v.returned {
                    "returned"
                } else if v.alarms > 0 {
                    "danger"
                } else if v.followed {
                    "believed"
                } else if v.pledge == Pledge::Broken {
                    "broken"
                } else {
                    "together"
                })
            }
            Confirm => {
                back = Us;
                act!("unbind", Unbind);
                act!("apologise", Apologise);
                if let Some(i) = self.offering().filter(|_| self.allowed(v, Offer)) {
                    add(
                        v.line("offer")
                            .replace("{item}", &self.item(i).display_name()),
                        Next::Act(Action::AnswerGhost(id, Offer)),
                    );
                }
                act!("mock", Mock);
                if v.muted {
                    act!("resume", Stay);
                } else {
                    act!("silence", Silence);
                }
                v.line("terms_intro")
            }
            Task => match v.pledge {
                Pledge::None | Pledge::Broken => {
                    if !self.allowed(v, Promise) {
                        v.line("other_oath")
                    } else {
                        act!("promise", Promise);
                        v.line(if v.former.is_some() {
                            "former_request"
                        } else {
                            "request"
                        })
                    }
                }
                Pledge::Given | Pledge::Found => {
                    act!("remember", Remember);
                    act!("speak", Speak);
                    act!("renounce", Renounce);
                    if v.pledge == Pledge::Found {
                        v.line("second")
                    } else if let Some(f) = &v.former {
                        v.line("former_first")
                            .replace("{field}", &(f.field + 1).to_string())
                            .replace("{depth}", &f.pos.level.to_string())
                            .replace("{x}", &f.pos.x.to_string())
                            .replace("{y}", &f.pos.y.to_string())
                    } else {
                        v.line("first")
                    }
                }
                Pledge::Kept => {
                    act!("unbind", Unbind);
                    act!("stay", Stay);
                    act!("release", Release);
                    v.line(if v.bound { "chains" } else { "farewell" })
                }
            },
            Question => {
                let q = v.question?;
                let key = q.key();
                for (suffix, choice) in [("kind", Kind), ("frank", Frank), ("cruel", Cruel)] {
                    act!(&format!("{key}_{suffix}"), choice);
                }
                v.line(key)
            }
            Answer(c) => {
                match c {
                    Remember | Promise | Speak | Unbind | Renounce => {
                        go!("task", Task);
                    }
                    Kind | Frank | Cruel => {
                        go!("opinion", Opinion);
                    }
                    _ => {}
                }
                if matches!(c, Kind | Frank | Cruel) {
                    let key = v.heard.last()?.key();
                    let suffix = match c {
                        Kind => "warm",
                        Frank => "plain",
                        _ => "cold",
                    };
                    v.line(&format!("{key}_{suffix}"))
                } else {
                    v.line(match c {
                        Promise => "accepted",
                        Renounce => "broken",
                        Remember => "found",
                        Speak => "fulfilled",
                        Stay => "staying",
                        Apologise => "forgiven",
                        Mock => "mocked",
                        Unbind => "freed",
                        Challenge => "caught",
                        Explain => "explained",
                        Silence => "quiet",
                        Offer => "given",
                        _ => return None,
                    })
                }
            }
        };
        if page != Welcome {
            go!("back", back);
        }
        add(
            v.line(if page == Question { "later" } else { "leave" }),
            Next::Leave,
        );
        let name = if known {
            v.name.clone()
        } else {
            v.line("unknown")
        };
        Some(Dialogue {
            name,
            place: v.line("title"),
            portrait: Portrait::Ghost(v.era, v.stage()),
            line,
            replies,
            detail,
        })
    }

    pub(crate) fn answer_ghost(&mut self, id: u32, c: Choice, events: &mut Vec<Event>) {
        use Choice::*;
        if self
            .ghost_voice()
            .is_none_or(|v| v.id != id || !self.allowed(v, c))
        {
            return;
        }
        if c == Promise {
            self.remember_follower();
        }
        if c == Offer {
            let item = self.offering().unwrap();
            self.origins.retain(|o| o.item != item);
            self.destroy_item(item);
            self.player_mut().dread = (self.player().dread - rules().gift_relief).max(0);
        }
        let v = self.voices.current.as_mut().unwrap();
        if !v.acts.contains(&c) {
            v.acts.push(c);
        }
        let gain = match (v.era, c) {
            (Era::Bronze, Kind) => rules().bronze_kind,
            (Era::Bronze, Frank) => rules().bronze_frank,
            _ => rules().reactions.get(&c).copied().unwrap_or_default(),
        };
        match c {
            Name | Listen | Mock | Offer | Confess | Explain => {}
            Promise => v.pledge = Pledge::Given,
            Renounce => v.pledge = Pledge::Broken,
            Remember => v.pledge = Pledge::Found,
            Speak => {
                v.pledge = Pledge::Kept;
                v.prompt(Question::Promise);
            }
            Kind | Frank | Cruel => v.heard.push(v.question.take().unwrap()),
            Apologise => v.forgiven = true,
            Silence => v.muted = true,
            Stay => v.muted = false,
            Challenge => v.lied = false,
            Unbind => {
                v.bound = false;
                self.sorcery.bound = false;
            }
            Release => {
                let line = v.line("released");
                if let Some(f) = &v.former {
                    self.voices.released.push((f.field, f.pos, f.day));
                }
                if self.voices.companion == Some(id) {
                    self.voices.companion = None;
                    self.story.follower = None;
                }
                self.voices.blessing = true;
                self.blade_minds(1, "minds_freed", events);
                self.voices.current = None;
                events.push(Event::Whisper(line));
                self.lay_whisperer(events);
                events.push(Event::Message(book().common["blessing"].clone()));
                self.player_mut().dread = (self.player().dread - rules().release_relief).max(0);
                return;
            }
        }
        let adjust = |a: u8, b: i16| (i16::from(a) + b).clamp(0, 255) as u8;
        v.trust = adjust(v.trust, gain.0);
        v.attachment = adjust(v.attachment, gain.1);
        v.resentment = adjust(v.resentment, gain.2);
        events.push(Event::Dialogue(Topic::Ghost(id, Page::Answer(c))));
    }
}

// Presentation is read-only. Poses 0..3 are still, turned, stooping and watching.
#[derive(Clone, Copy)]
pub struct Apparition {
    pub era: Era,
    pub pos: GridPos,
    pub pose: u32,
    pub opacity: f32,
    pub background: Option<Background>,
    pub weapon: Option<crate::ItemKind>,
}

impl Apparition {
    pub const SPEAKING: f32 = 0.46;
}

impl World {
    pub fn apparition(&self) -> Option<Apparition> {
        let v = self.ghost_voice()?;
        let pos = self.whisperer_in_view()?;
        let close = pos.is_adjacent(self.player().pos);
        let speaking = self.turn() < v.flash_until;
        let kneel = self.at_camp()
            || v.here(self)
            || (self.turn() / 8).is_multiple_of(5) && self.near_grave().is_some();
        let pose = if speaking {
            1
        } else if kneel {
            2
        } else if v.bitter() || v.possessive() {
            3
        } else {
            0
        };
        let opacity = if speaking {
            Apparition::SPEAKING
        } else if close {
            0.28
        } else if v.friend() {
            0.25
        } else {
            0.20
        };
        Some(Apparition {
            era: v.era,
            pos,
            pose,
            opacity,
            background: v.former.as_ref().and_then(|f| f.background),
            weapon: v.former.as_ref().and_then(|f| f.gear),
        })
    }
    pub(crate) fn warn_about(&mut self, p: GridPos) {
        if let Some(v) = &mut self.voices.current {
            v.last_warning = Some(p);
        }
    }
    pub(crate) fn voice_settle(&mut self, action: Action, before: u64, events: &mut Vec<Event>) {
        let Some(v) = self.ghost_voice() else {
            return;
        };
        let now = self.turn();
        if !self.can_talk() {
            return;
        }
        let here = self.player().pos;
        let near = v.here(self);
        let wounds = self.player().health.wound_points();
        let camp = self.at_camp();
        let dark = !camp
            && here.level != 0
            && self.carried_light().is_none()
            && self.sight().brightness(here) == 0;
        let v = self.voices.current.as_mut().unwrap();
        for e in events.iter() {
            match e {
                Event::ActorDied(_) => v.deaths += 1,
                Event::ContainerOpened(_) => v.opened += 1,
                Event::Travelled { to_camp: true } => {
                    v.journeys += 1;
                    v.prompt(Question::Camp);
                }
                _ => {}
            }
        }
        if near {
            v.prompt(Question::Body);
        }
        if wounds > v.injured {
            v.alarms += 1;
            v.prompt(Question::Hurt);
        }
        v.injured = wounds;
        if matches!(
            action,
            Action::Deal(
                Deal::Meal | Deal::Order(crate::camp::Fare::Broth | crate::camp::Fare::Roast)
            )
        ) && events.contains(&Event::Paid)
        {
            v.prompt(Question::Meal);
        }
        if dark && now >= v.next_question {
            v.prompt(Question::Dark);
        }
        if let Some(p) = v.last_warning {
            if here.level != p.level || here.distance(p) > crate::haunt::KNOWS {
                v.last_warning = None;
            } else if here.distance(p) <= 1 && action == Action::Search {
                v.followed = true;
                v.last_warning = None;
            }
        }
        if now >= v.next_question && !camp {
            v.prompt(Question::Alone);
        }
        if now == before
            || (!camp && self.haunt.as_ref().is_none_or(|h| h.quiet != 0))
            || v.muted
            || now < v.next_question
            || events.iter().any(|e| {
                matches!(
                    e,
                    Event::Attack(_)
                        | Event::Dialogue(_)
                        | Event::Spotted(_)
                        | Event::Parley
                        | Event::Ending
                        | Event::Trade(_)
                )
            })
        {
            return;
        }
        if self.actors.iter().any(|a| {
            a.alive
                && a.pos.level == here.level
                && a.pos.distance(here) <= rules().watch_radius
                && a.mind.state == crate::State::Hunting
        }) {
            return;
        }
        if let Some(q) = v.question.filter(|q| Some(*q) != v.announced) {
            // Use an idle line or a silence for the invitation. Never
            // talk over a hint, its check, or a voluntary scouting report.
            if let Some(n) = events.iter().rposition(|e| matches!(e, Event::Whisper(_))) {
                if n + 1 != events.len() || v.scout_after == now + rules().scout_interval {
                    return;
                }
                events.pop();
            }
            v.announced = Some(q);
            events.push(Event::Whisper(v.line(q.key())));
            events.push(Event::Message(v.line("invitation")));
            v.flash_until = now + rules().startled_turns;
            v.next_question = now + rules().question_interval;
        }
    }

    pub(crate) fn shelter(&mut self, events: &mut Vec<Event>) -> i32 {
        if std::mem::take(&mut self.voices.blessing) {
            events.push(Event::Message(book().common["sheltered"].clone()));
            rules().gift_relief
        } else {
            0
        }
    }

    pub(crate) fn volunteer(&mut self, events: &mut Vec<Event>) -> bool {
        let now = self.turn();
        if !self
            .ghost_voice()
            .is_some_and(|v| v.friend() && now >= v.scout_after)
        {
            return false;
        }
        self.voices.current.as_mut().unwrap().scout_after = now + rules().scout_interval;
        self.scout_room(true, events) > 0
    }

    /// The smoke driver uses a fresh ghost of each era without advancing time.
    pub fn practice_voice(&mut self, era: Era) {
        self.haunt = None;
        self.voices = Default::default();
        self.story.follower = None;
        self.brew.salted_until = 0;
        if self.whisperer_comes(None, &mut vec![]) {
            self.meet_voice(false, Some(era));
            self.remember_follower();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Choice::*;
    fn hall(era: Era) -> World {
        let mut w = World::from_rows(
            &["#########", "#.@S....#", "#.......#", "#########"],
            Background::Thief,
            7,
        );
        w.practice_voice(era);
        assert_eq!(w.whisperer_era(), Some(era));
        w
    }
    fn reply(w: &mut World, c: Choice) {
        let id = w.ghost_voice().unwrap().id;
        let t = w.time();
        let events = w.perform(Action::AnswerGhost(id, c));
        assert_eq!(t, w.time());
        if c == Release {
            assert!(w.whisperer().is_none());
            return;
        }
        let Event::Dialogue(topic) = &events[0] else {
            panic!("{events:?}")
        };
        let d = w.dialogue(topic).unwrap();
        assert!(!d.line.contains(['{', '[']), "{c:?} {}", d.line);
    }
    #[test]
    fn three_lives_have_distinct_voices_and_a_finite_conversation() {
        for era in [Era::Hesk, Era::Bronze, Era::Lost] {
            let mut w = hall(era);
            let start = w.clone();
            for c in [Name, Listen, Confess, Explain, Promise] {
                reply(&mut w, c);
            }
            let v = w.ghost_voice().unwrap();
            let id = v.id;
            assert!(v.friend());
            for p in [
                Page::Welcome,
                Page::Past,
                Page::Place,
                Page::Us,
                Page::Task,
                Page::Life,
                Page::Death,
                Page::Loved,
                Page::Memory,
                Page::Knowledge,
                Page::Fear,
                Page::Others,
                Page::Watch,
                Page::Opinion,
                Page::History,
                Page::Truth,
                Page::Confirm,
            ] {
                let d = w.ghost_page(id, p).unwrap();
                assert!(!d.line.contains(['{', '[']), "{p:?} {}", d.line);
                assert!(d.replies.len() <= 8);
                for r in d.replies {
                    assert!(!r.words.contains(['{', '[']), "{}", r.words);
                }
            }
            assert_eq!(w.play_rng, start.play_rng);
            let same = w.clone();
            for (who, c) in [
                (id, Name),
                (id, Listen),
                (id, Speak),
                (id, Release),
                (id + 1, Renounce),
            ] {
                assert!(w.perform(Action::AnswerGhost(who, c)).is_empty());
                assert_eq!(w, same);
            }
            assert_eq!(
                postcard::from_bytes::<World>(&postcard::to_allocvec(&w).unwrap()).unwrap(),
                w
            );
        }
    }
    #[test]
    fn each_promise_needs_two_real_places_and_goodbye_is_final() {
        for era in [Era::Hesk, Era::Bronze, Era::Lost] {
            let mut w = hall(era);
            for c in [Name, Listen, Promise] {
                reply(&mut w, c);
            }
            if era == Era::Bronze {
                w.levels[1].set_tile(2, 1, Tile::EarthFloor);
            }
            reply(&mut w, Remember);
            match era {
                Era::Bronze => {}
                Era::Hesk => w.player_mut().pos = GridPos::new(0, 1, 1),
                Era::Lost => {
                    w.camp.level = Some(1);
                    w.spawn_structure(
                        StructureKind::CampFolk(Trader::Keeper),
                        GridPos::new(1, 1, 1),
                    );
                }
            }
            reply(&mut w, Speak);
            assert_eq!(w.ghost_voice().unwrap().stage(), 2);
            let id = w.ghost_voice().unwrap().id;
            let question = w.ghost_page(id, Page::Question).unwrap();
            assert!(question.line.ends_with('?'));
            reply(&mut w, Frank);
            reply(&mut w, Stay);
            w.player_mut().dread = 5;
            reply(&mut w, Release);
            assert_eq!(w.player().dread, 5 - rules().release_relief);
            let dread = w.player().dread;
            w.add_dread(1, &mut vec![]);
            assert_eq!(w.player().dread, dread);
            w.add_dread(1, &mut vec![]);
            assert_eq!(w.player().dread, dread + 1);
            assert!(w.story.follower.is_none());
        }
    }
    #[test]
    fn an_answer_can_wait_and_magic_is_not_friendship() {
        let mut w = hall(Era::Hesk);
        let v = w.voices.current.as_mut().unwrap();
        v.next_question = 0;
        v.prompt(Question::Hurt);
        let mut e = vec![Event::Spotted(crate::ActorId::PLAYER)];
        w.time = 100;
        w.voice_settle(Action::Wait, 0, &mut e);
        assert_eq!(e.len(), 1);
        w.voice_settle(Action::Wait, 0, &mut vec![]);
        let id = w.ghost_voice().unwrap().id;
        assert!(w.ghost_page(id, Page::Question).is_some());
        reply(&mut w, Kind);
        assert!(w.ghost_page(id, Page::Question).is_none());
        for c in [Name, Listen, Promise, Renounce] {
            reply(&mut w, c);
        }
        assert!(w.ghost_voice().unwrap().bitter());
        reply(&mut w, Apologise);
        w.sorcery.bound = true;
        w.voice_binding(true);
        assert!(!w.voice_friend());
        w.whisperer_goes(&mut vec![]);
        assert!(!w.sorcery.bound);
        assert!(w.appear(None, true, &mut vec![]));
        assert_eq!(w.ghost_voice().unwrap().id, id);
        assert!(w.sorcery.bound);
        reply(&mut w, Unbind);
        assert!(!w.sorcery.bound);
    }

    #[test]
    fn a_friend_scouts_once_without_spending_dread_and_a_grudge_can_be_mended() {
        let mut w = hall(Era::Bronze);
        for c in [Name, Listen, Confess, Explain] {
            reply(&mut w, c);
        }
        w.rooms.push(crate::restock::Room {
            level: 1,
            rect: (5, 0, 4, 4),
            zone: 0,
            lair: false,
            entered: false,
            news: None,
        });
        let mut log = vec![];
        let d = w.player().dread;
        assert!(w.volunteer(&mut log));
        assert!(log.iter().any(|e| matches!(e, Event::Whisper(_))));
        assert!(!w.volunteer(&mut log));
        assert_eq!(w.player().dread, d);
        reply(&mut w, Mock);
        assert!(w.ghost_voice().unwrap().bitter());
        let mut friend = w.clone();
        reply(&mut friend, Apologise);
        assert!(!friend.ghost_voice().unwrap().bitter());
        let lies = (0..100).filter(|_| !w.voice_truth(true)).count();
        assert!(lies > 50);
    }

    #[test]
    fn an_old_looter_knows_the_place_and_the_weapon() {
        let mut w = hall(Era::Lost);
        let pos = w.player().pos;
        let body = w.spawn_structure(StructureKind::DeadLooter, pos);
        let gear = w.carried_items()[0];
        w.legacy.fallen.push(crate::legacy::Fallen {
            name: "The old thief".into(),
            cause: "Lost to a ghoul".into(),
            background: Some(Background::Thief),
            pos,
            day: 1,
            body,
            pack: None,
            wielded: Some(gear),
            marks: 0,
            rest: crate::legacy::Rest::Spared,
            passes: 0,
            risen: None,
        });
        assert!(w.fallen_voice().is_none());
        w.legacy.fallen[0].rest = crate::legacy::Rest::Lying;
        w.practice_voice(Era::Lost);
        let v = w.ghost_voice().unwrap();
        assert!(v.here(&w));
        let d = w.ghost_page(v.id, Page::Death).unwrap();
        assert!(d.line.contains("ghoul") && d.line.contains(w.item(gear).kind.name()));
        assert_eq!(w.whisperer().unwrap().name, "The old thief");
    }
}
