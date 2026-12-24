//! Conversations as a tree of nodes, written in data.
//!
//! A node is one thing the looter can say or do and what comes back. The
//! speaker's first page offers the nodes marked `root`, and each answer
//! leads to the nodes in its `then`. A node is offered only while all of
//! its `when` holds. Talk that changes nothing is a page and costs
//! nothing; a node that is remembered, rolls dice or does something goes
//! through [`Action::Say`], so that it is in the replay.
//!
//! The nodes are `talk` in `data/text/leads.ron`, where the fields are
//! explained. What a node `does` is in the quest's own module.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::below::People;
use crate::blade::Steel;
use crate::camp::Trader;
use crate::deep_talk::Place;
use crate::dialogue::{Dialogue, Next, Portrait, Preview, Reply, Topic};
use crate::elven::{Blood, Elven};
use crate::entity::ItemKind;
use crate::gate::{Clue, Gate};
use crate::jobs::{Regard, Step};
use crate::leads::{text, Known, Stage};
use crate::odrun::Master;
use crate::{check, Action, Background, Difficulty, Event, Skill, World};

/// Who is spoken with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Who {
    Fighter,
    Lover,
    Diggers,
    Witch,
    /// The veiled buyer, under whichever name she goes by.
    Sorceress,
    Guide,
    Smith,
    /// Radnar, once he is in the Dungeon Blade.
    Blade,
    /// The people below: she who keeps the lamps, the king of the ghouls,
    /// and the lamplighter who comes up to camp.
    Elder,
    King,
    Lighter,
    /// He who keeps the roll at the hiring post.
    Clerk,
    /// The three in the grey tent.
    Keepers,
    /// The king's man, who wants one name (`gate.rs`).
    Chamberlain,
    /// [sorceress] when the Wyrm's place is empty, and the two at the
    /// mouth of its hall.
    Claimant,
    Doorkeeper,
    /// The Wyrm, through the slab and in its hall, and the princess once
    /// she is out of her chains (`deep_talk.rs`).
    Wyrm,
    Maelis,
    /// The people of the village (`village.rs`).
    Farrier,
    Alewife,
    Hob,
    Jenet,
    Corm,
    Sele,
    Tam,
    Nan,
    /// The dead master of melee, once she is not (`odrun.rs`).
    Master,
}

impl Who {
    pub const ALL: [Self; 27] = [
        Self::Fighter,
        Self::Lover,
        Self::Diggers,
        Self::Witch,
        Self::Sorceress,
        Self::Guide,
        Self::Smith,
        Self::Blade,
        Self::Elder,
        Self::King,
        Self::Lighter,
        Self::Clerk,
        Self::Keepers,
        Self::Chamberlain,
        Self::Claimant,
        Self::Doorkeeper,
        Self::Wyrm,
        Self::Maelis,
        Self::Farrier,
        Self::Alewife,
        Self::Hob,
        Self::Jenet,
        Self::Corm,
        Self::Sele,
        Self::Tam,
        Self::Nan,
        Self::Master,
    ];

    /// Who of these has the stall.
    pub(crate) fn of(trader: Trader) -> Option<Self> {
        Self::ALL.into_iter().find(|w| w.trader() == Some(trader))
    }

    pub(crate) fn trader(self) -> Option<Trader> {
        match self {
            Self::Fighter
            | Self::Lover
            | Self::Guide
            | Self::Blade
            | Self::Elder
            | Self::King
            | Self::Lighter
            | Self::Chamberlain
            | Self::Claimant
            | Self::Doorkeeper
            | Self::Wyrm
            | Self::Maelis
            | Self::Hob
            | Self::Jenet
            | Self::Corm
            | Self::Sele
            | Self::Tam
            | Self::Nan
            | Self::Master => None,
            Self::Farrier => Some(Trader::Farrier),
            Self::Alewife => Some(Trader::Alewife),
            Self::Keepers => Some(Trader::Keepers),
            Self::Clerk => Some(Trader::Hiring),
            Self::Smith => Some(Trader::Smith),
            Self::Diggers => Some(Trader::Diggers),
            Self::Witch => Some(Trader::Witch),
            Self::Sorceress => Some(Trader::Patron),
        }
    }
}

/// The name of a node as the save and the replay hold it: a hash of its
/// id, so that nodes can be added and moved without touching either.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Key(pub u32);

impl Key {
    pub fn of(id: &str) -> Self {
        Self(id.bytes().fold(0x811c_9dc5, |h, b| {
            (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
        }))
    }
}

/// Something that must be true for a node to be offered.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum If {
    /// The quest of Varashi's lover has come to one of these.
    Stage(Vec<Stage>),
    Knows(Known),
    Lacks(Known),
    Heard(String),
    Unheard(String),
    /// Heard, and the looter has been out and come back since.
    Away(String),
    /// The speaker's regard for the looter.
    AtLeast(i8),
    Below(i8),
    Class(Vec<Background>),
    /// A beat of the story that has not happened yet, or has.
    Before(String),
    After(String),
    /// One of these is enough.
    Any(Vec<If>),
    /// Radnar's quest has come to one of these.
    Elven(Vec<Elven>),
    /// How many skins he has had.
    Skins(u8),
    /// A skin of this blood in the pack, or of any that is not elven.
    Carries(Blood),
    CarriesOther,
    Without(Blood),
    /// Whether every skin he had was what it was said to be.
    Honest,
    Cheated,
    /// His two spells are still to be learned.
    Untaught,
    /// The Dungeon Blade has come to one of these.
    Blade(Vec<Steel>),
    /// So many of its pieces in the pack, or fewer than that.
    Pieces(u8),
    PiecesUnder(u8),
    /// The Smith-King's own hammer.
    Hammer,
    Holds(ItemKind),
    /// How things stand with the people below.
    People(Vec<People>),
    /// The elder has not filled a flask today.
    OilDue,
    /// The passages have not been drawn yet: by her here, by him in camp.
    WaysUnknown,
    WaysUnsold,
    /// Something in the pack was buried with somebody.
    GraveGood,
    /// The king has had what he asked for, or has not.
    TableFull,
    TableHungry,
    /// The share for the lit room lies ready.
    ShareDue,
    /// What is settled with [sorceress] about the castle gate.
    Gate(Vec<Gate>),
    Clue(Clue),
    /// All three things that say who opened it, or enough of them to
    /// convince the king's man.
    KnowsWho,
    Proof,
    /// [sorceress] has shown her face.
    Unveiled,
    /// How far the Sealkeepers trust the looter.
    Trusted(u8),
    /// Whether [princess_short] can still be brought home awake.
    PrincessLives,
    PrincessGone,
    /// Where the two at the end are spoken with.
    At(Vec<Place>),
    /// Whether any of the answers a riddle leads to has been given.
    Answered(String),
    Unanswered(String),
    /// The Wyrm owes a true answer; one of its hands still stands; its
    /// whole name is known; how it stands.
    Owed,
    HandsLeft,
    TrueName,
    WyrmLives,
    WyrmGone,
    KnowsNotWho,
    /// What has become of [sorceress].
    SisterLoose,
    SisterDead,
    SisterCrowned,
    /// How far each job of the village has come (`jobs.rs`).
    Glove(Vec<Step>),
    Hand(Vec<Step>),
    Water(Vec<Step>),
    Ham(Vec<Step>),
    Corm(Vec<Step>),
    Hallams(Vec<Step>),
    /// What the village thinks of the looter.
    Regarded(Vec<Regard>),
    /// How far it has come with the dead master of melee (`odrun.rs`), what
    /// of hers the looter carries, and whose breath she has.
    Master(Vec<Master>),
    HerBones,
    HerSword,
    NoHerSword,
    HerBreath,
    /// Whether [fighter] is dead or gone for good.
    FighterLost,
    FighterLives,
}

impl If {
    /// This, or what it offers a choice of.
    fn parts(&self) -> Vec<&If> {
        match self {
            Self::Any(of) => of.iter().flat_map(If::parts).collect(),
            c => vec![c],
        }
    }
}

/// The one thing in the rules that a node changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Does {
    Take,
    SetOut,
    HearName,
    HearGrave,
    Salve,
    Thread,
    Lesson,
    Pair,
    TeachPour,
    GiveElf,
    GiveFalse,
    FalseCaught,
    SellHer,
    Search,
    SearchFails,
    LearnSpells,
    ReadPiece,
    TakeHild,
    ImbueBlood,
    ImbueElf,
    ListenThrough,
    FreeHim,
    SitDown,
    HearCourt,
    ShowWays,
    OilGift,
    GiveBack,
    KingAgrees,
    KingPleased,
    Duel,
    TheirLamp,
    SellThem,
    TakeShare,
    BuyOil,
    BuyWays,
    SellPaper,
    Face,
    TakeSilver,
    GiveHer,
    StandWithHer,
    Refuse,
    LetBy,
    BarTheWay,
    /// A riddle answered, rightly or not; a true thing told for it, and
    /// the one about the spikes; a riddle it cannot answer; the count.
    Right,
    Wrong,
    Tell,
    TellNails,
    Stump,
    Begin,
    /// [princess_short] sees to the looter.
    Steady,
    /// Tam Reddle's door weight, for what he thinks it is worth or for
    /// what it is.
    WeightCheap,
    WeightFair,
    /// The jobs of the village: asked for, a mound found for them, and how
    /// they end.
    GloveAsk,
    GloveHill,
    GloveTrue,
    GloveTam,
    GloveLie,
    HandAsk,
    HandGood,
    HandLoaf,
    WaterAsk,
    WaterHill,
    WaterTrue,
    WaterStay,
    HamTake,
    HamGive,
    HamTell,
    HamEat,
    CormAsk,
    CormHill,
    CormHome,
    CormStay,
    CormShirt,
    HallamAsk,
    HallamRoll,
    HallamTrue,
    HallamHope,
    CroftBed,
    /// The dead master of melee: spoken of, her hill told by [lover] or
    /// sold by the diggers, and brought back.
    OdrunAsk,
    OdrunHill,
    OdrunHillPaid,
    OdrunRaise,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Test {
    pub skill: Skill,
    pub difficulty: Difficulty,
    /// The node that answers a failure.
    pub fail: String,
}

/// A page the journal gains when the node is heard.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub title: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    pub who: Who,
    pub ask: String,
    pub answer: String,
    #[serde(default)]
    pub root: bool,
    #[serde(default)]
    pub when: Vec<If>,
    #[serde(default)]
    pub needs: Option<(Skill, u8)>,
    #[serde(default)]
    pub check: Option<Test>,
    #[serde(default)]
    pub marks: bool,
    #[serde(default)]
    pub feels: i8,
    #[serde(default)]
    pub page: Option<Note>,
    #[serde(default)]
    pub does: Option<Does>,
    #[serde(default)]
    pub then: Vec<String>,
}

impl Node {
    /// Whether saying it changes anything.
    fn acts(&self) -> bool {
        self.marks
            || self.feels != 0
            || self.page.is_some()
            || self.does.is_some()
            || self.check.is_some()
    }
}

fn index() -> &'static BTreeMap<Key, &'static Node> {
    static INDEX: OnceLock<BTreeMap<Key, &'static Node>> = OnceLock::new();
    INDEX.get_or_init(|| text().talk.iter().map(|n| (Key::of(&n.id), n)).collect())
}

pub(crate) fn node(key: Key) -> Option<&'static Node> {
    index().get(&key).copied()
}

/// A journal page left by a node.
pub(crate) fn entry(id: &str) -> Option<(String, String)> {
    let page = node(Key::of(id))?.page.as_ref()?;
    Some((page.title.clone(), page.text.clone()))
}

/// Every id is its own, and every road leads somewhere.
pub(crate) fn validate(nodes: &[Node]) -> Result<(), String> {
    let mut keys = BTreeMap::new();
    for n in nodes {
        if let Some(other) = keys.insert(Key::of(&n.id), n) {
            return Err(format!("talk: {} and {} share a key", other.id, n.id));
        }
    }
    let find = |id: &str| keys.get(&Key::of(id)).filter(|n| n.id == id);
    let mut reached: std::collections::BTreeSet<&str> =
        nodes.iter().filter(|n| n.root).map(|n| &*n.id).collect();
    for n in nodes {
        let fail = n.check.iter().map(|c| &c.fail);
        for id in n.then.iter().chain(fail) {
            let Some(to) = find(id) else {
                return Err(format!("talk: {} leads to {id}, which is not there", n.id));
            };
            if to.who != n.who {
                return Err(format!("talk: {} and {id} have two speakers", n.id));
            }
            reached.insert(id);
        }
        for c in n.when.iter().flat_map(If::parts) {
            match c {
                If::Heard(id) | If::Unheard(id) | If::Away(id)
                    if !find(id).is_some_and(|n| n.acts()) =>
                {
                    return Err(format!("talk: {} waits for {id}, never recorded", n.id));
                }
                If::Answered(id) | If::Unanswered(id)
                    if !find(id).is_some_and(|r| {
                        !r.then.is_empty()
                            && r.then
                                .iter()
                                .all(|a| find(a).is_some_and(|a| a.does.is_some() || a.marks))
                    }) =>
                {
                    return Err(format!("talk: {} waits for {id}, no such riddle", n.id));
                }
                If::Before(beat) | If::After(beat)
                    if !crate::story::words().beats.contains_key(beat) =>
                {
                    return Err(format!("talk: {} waits for {beat}, no such beat", n.id));
                }
                _ => {}
            }
        }
    }
    match nodes.iter().find(|n| !reached.contains(&*n.id)) {
        Some(n) => Err(format!("talk: nothing leads to {}", n.id)),
        None => Ok(()),
    }
}

impl World {
    /// How a speaker feels about the looter, 0 to 10.
    pub fn fondness(&self, who: Who) -> i8 {
        self.quests
            .camp
            .regard
            .get(&who)
            .copied()
            .unwrap_or_else(|| crate::leads::rules().regard[&who])
    }

    /// Moves a speaker's regard for the looter, and says so in the log.
    pub(crate) fn warm(&mut self, who: Who, by: i8, events: &mut Vec<Event>) {
        let was = self.fondness(who);
        let now = (was + by).clamp(0, 10);
        if now == was {
            return;
        }
        self.quests.camp.regard.insert(who, now);
        let t = text();
        let line = if now > was { &t.warmer } else { &t.cooler };
        let (name, ..) = self.speaker(who);
        events.push(Event::Message(line.replace("{name}", &name)));
    }

    pub(crate) fn heard_node(&self, id: &str) -> Option<u32> {
        self.quests.camp.heard.get(&Key::of(id)).copied()
    }

    pub(crate) fn condition(&self, who: Who, c: &If) -> bool {
        let q = &self.quests.camp;
        match c {
            If::Stage(any) => self.vergevil_stage().is_some_and(|s| any.contains(&s)),
            If::Knows(k) => q.vergevil.known.contains(k),
            If::Lacks(k) => !q.vergevil.known.contains(k),
            If::Heard(id) => self.heard_node(id).is_some(),
            If::Unheard(id) => self.heard_node(id).is_none(),
            If::Away(id) => self.heard_node(id).is_some_and(|v| v < self.camp.visit),
            If::AtLeast(n) => self.fondness(who) >= *n,
            If::Below(n) => self.fondness(who) < *n,
            If::Class(any) => self.background.is_some_and(|b| any.contains(&b)),
            If::Elven(any) => any.contains(&self.elven_stage()),
            If::Skins(n) => self.elven_given() == *n,
            If::Carries(b) => self.blood_skin(Some(*b)).is_some(),
            If::Without(b) => self.blood_skin(Some(*b)).is_none(),
            If::CarriesOther => self.blood_skin(None).is_some(),
            If::Honest => !self.elven_cheated(),
            If::Cheated => self.elven_cheated(),
            If::Untaught => !self.knows_elven_spells(),
            If::Blade(any) => any.contains(&self.steel()),
            If::Pieces(n) => self.pieces_carried() >= *n,
            If::PiecesUnder(n) => self.pieces_carried() < *n,
            If::Hammer => self.has_kings_hammer(),
            If::Holds(kind) => self.carried_kind(*kind).is_some(),
            If::Before(beat) => !self.story.has(beat),
            If::After(beat) => self.story.has(beat),
            If::Any(of) => of.iter().any(|c| self.condition(who, c)),
            If::Gate(_)
            | If::Clue(_)
            | If::KnowsWho
            | If::Proof
            | If::Unveiled
            | If::Trusted(_)
            | If::PrincessLives
            | If::PrincessGone => self.gate_condition(c),
            If::At(_)
            | If::Answered(_)
            | If::Unanswered(_)
            | If::Owed
            | If::HandsLeft
            | If::TrueName
            | If::WyrmLives
            | If::WyrmGone
            | If::KnowsNotWho
            | If::SisterLoose
            | If::SisterDead
            | If::SisterCrowned => self.deep_condition(who, c),
            If::Glove(_)
            | If::Hand(_)
            | If::Water(_)
            | If::Ham(_)
            | If::Corm(_)
            | If::Hallams(_)
            | If::Regarded(_) => self.jobs_condition(c),
            If::Master(_)
            | If::HerBones
            | If::HerSword
            | If::NoHerSword
            | If::HerBreath
            | If::FighterLost
            | If::FighterLives => self.odrun_condition(c),
            _ => self.below_condition(c),
        }
    }

    /// Whether a node can be reached now, leaving aside whether what it
    /// does can be done.
    fn open_node(&self, n: &Node) -> bool {
        n.when.iter().all(|c| self.condition(n.who, c))
            && n.needs
                .is_none_or(|(s, least)| self.player().character.skill(s) >= least)
            && (n.check.is_none() || self.heard_node(&n.id).is_none())
            && !self.riddle_over(n)
    }

    fn talk_reply(&self, n: &'static Node) -> Reply {
        let mut words = self.below_words(&n.ask);
        if let Some(price) = n
            .does
            .and_then(|d| self.deed_price(d).or_else(|| self.deed_pays(d)))
        {
            words = words.replace("{price}", &crate::camp::silver(price));
        }
        if let Some((skill, _)) = n.needs {
            words = text()
                .skill
                .replace("{skill}", skill.name())
                .replace("{ask}", &words);
        }
        let next = if n.does.is_some_and(|d| self.deed_refusal(d).is_some()) {
            Next::Unavailable
        } else if n.acts() {
            Next::Act(Action::Say(Key::of(&n.id)))
        } else {
            Next::Page(Topic::Talk(Key::of(&n.id)))
        };
        let check = n.check.as_ref().map(|t| {
            let (c, mods) = (&self.player().character, self.dialogue_modifiers());
            Preview {
                label: t.skill.name(),
                skill: t.skill,
                difficulty: t.difficulty,
                chance: check::chance(c, t.skill, t.difficulty, &mods),
                modifier: check::standing_modifiers(c, t.skill)
                    .iter()
                    .chain(&mods)
                    .map(|m| m.value)
                    .sum(),
            }
        });
        Reply { words, check, next }
    }

    /// What there is to say on a speaker's first page.
    pub(crate) fn talk_roots(&self, who: Who) -> Vec<Reply> {
        text()
            .talk
            .iter()
            .filter(|n| n.root && n.who == who && self.open_node(n))
            .map(|n| self.talk_reply(n))
            .chain(
                // The buyer teaches as a piece of business (`dialogue.rs`).
                self.lesson_reply(crate::trainer::Teacher::People(who))
                    .filter(|_| who != Who::Sorceress),
            )
            .collect()
    }

    /// Why the replies that cannot be chosen are shut.
    pub(crate) fn talk_refusals(&self, who: Who, ids: Option<&[String]>) -> String {
        let mut out: Vec<String> = text()
            .talk
            .iter()
            .filter(|n| n.who == who && ids.map_or(n.root, |ids| ids.contains(&n.id)))
            .filter(|n| self.open_node(n))
            .filter_map(|n| self.deed_refusal(n.does?))
            .collect();
        out.dedup();
        out.join(" ")
    }

    /// The speaker's line for how things stand, if they have one.
    pub(crate) fn talk_greeting(&self, who: Who) -> Option<&'static str> {
        text()
            .greetings
            .get(&who)?
            .get(&self.vergevil_stage()?)
            .map(|s| s.as_str())
    }

    pub(crate) fn within_talk(&self, who: Who) -> bool {
        if self.death().is_some() {
            return false;
        }
        let speaks = self.carried_kind(ItemKind::SpeakingBlade).is_some();
        // He is still speaking when he goes into the steel.
        if speaks && matches!(who, Who::Blade | Who::Guide) {
            return true;
        }
        if matches!(who, Who::Elder | Who::King | Who::Lighter) {
            return self.within_below(who);
        }
        if matches!(who, Who::Chamberlain | Who::Claimant | Who::Doorkeeper) {
            return self.within_gate(who);
        }
        if matches!(who, Who::Wyrm | Who::Maelis) {
            return self.within_deep(who);
        }
        if who.of_village() {
            return self.within_village(who);
        }
        self.at_camp()
            && match who {
                Who::Fighter => self.fighter_near(),
                Who::Lover => self.vergevil_position().is_some_and(|p| self.beside(p)),
                Who::Guide => self.guide_near(),
                Who::Master => self.odrun_position().is_some_and(|p| self.beside(p)),
                _ => who.trader().is_some_and(|t| self.person_in_reach(t)),
            }
    }

    pub(crate) fn speaker(&self, who: Who) -> (String, String, Portrait) {
        let term = |k| crate::text::text().term(k).to_string();
        match who {
            Who::Fighter => (
                term("fighter"),
                crate::varashi::title().into(),
                Portrait::Fighter,
            ),
            Who::Lover => (term("lover"), text().lover_title.clone(), Portrait::Lover),
            Who::Guide => {
                let (name, place) = crate::tutorial::title();
                (name.into(), place.into(), Portrait::Guide(None))
            }
            Who::Sorceress => (
                self.patron_name(),
                Trader::Patron.person().place.clone(),
                if self.story.has("buyer_unveils") {
                    Portrait::Sorceress
                } else {
                    Portrait::VeiledBuyer
                },
            ),
            Who::Blade => (
                crate::tutorial::title().0.into(),
                crate::blade::text().inside.clone(),
                Portrait::Blade,
            ),
            Who::Elder | Who::King | Who::Lighter => self.below_speaker(who),
            Who::Chamberlain | Who::Claimant | Who::Doorkeeper => self.gate_speaker(who),
            Who::Wyrm | Who::Maelis => self.deep_speaker(who),
            Who::Master => self.odrun_speaker(),
            who if who.of_village() => self.village_speaker(who),
            _ => {
                let t = who.trader().expect("a trader");
                let person = t.person();
                (
                    person.name.clone(),
                    person.place.clone(),
                    Portrait::Trader(t),
                )
            }
        }
    }

    /// The speaker's first page, to come back to.
    pub(crate) fn first_page(&self, who: Who) -> Topic {
        use crate::conversations::{Speaker, Subject};
        match who {
            Who::Fighter => Topic::Fighter,
            Who::Lover => Topic::Lover,
            Who::Blade => Topic::Blade,
            Who::Guide if self.guide_gone() => Topic::Blade,
            Who::Guide => Topic::Advice(crate::tutorial::Advice::Welcome),
            Who::Sorceress => Topic::Questions,
            Who::Elder
            | Who::King
            | Who::Lighter
            | Who::Chamberlain
            | Who::Claimant
            | Who::Doorkeeper
            | Who::Wyrm
            | Who::Maelis
            | Who::Master => Topic::Below(who),
            who if who.of_village() && !who.trader().is_some_and(|t| self.person_in_reach(t)) => {
                Topic::Below(who)
            }
            _ => Topic::Visit(
                Speaker::Trader(who.trader().expect("a trader")),
                Subject::More,
            ),
        }
    }

    /// [lover]'s first page. The others' are their own.
    pub(crate) fn lover_page(&self) -> Option<Dialogue> {
        if !self.within_talk(Who::Lover) {
            return None;
        }
        let (name, place, portrait) = self.speaker(Who::Lover);
        let mut replies = self.talk_roots(Who::Lover);
        replies.push(Reply {
            words: text().leave.clone(),
            check: None,
            next: Next::Leave,
        });
        Some(Dialogue {
            name,
            place,
            portrait,
            line: self.talk_greeting(Who::Lover)?.to_string(),
            replies,
            detail: String::new(),
        })
    }

    /// The answer to a node, and where it leads.
    pub(crate) fn talk_page(&self, key: Key) -> Option<Dialogue> {
        let n = node(key)?;
        if !self.within_talk(n.who) {
            return None;
        }
        let (name, place, portrait) = self.speaker(n.who);
        let mut replies: Vec<Reply> = n
            .then
            .iter()
            .filter_map(|id| node(Key::of(id)))
            .filter(|n| self.open_node(n))
            .map(|n| self.talk_reply(n))
            .collect();
        let plain = |words: &str, next| Reply {
            words: words.into(),
            check: None,
            next,
        };
        replies.push(plain(&text().back, Next::Page(self.first_page(n.who))));
        replies.push(self.parting(n.who));
        Some(Dialogue {
            name,
            place,
            portrait,
            line: self.deep_words(self.below_words(&n.answer)),
            replies,
            detail: [self.talk_refusals(n.who, Some(&n.then)), self.kept(n)]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" "),
        })
    }

    /// Whether the journal has what was just said, for the foot of the
    /// page. Said of a failed check too, as the page shows its dice.
    fn kept(&self, n: &Node) -> String {
        if self.lore.journal.contains(&n.id) {
            crate::hints::words().dialogue_recorded.clone()
        } else if text()
            .talk
            .iter()
            .any(|t| t.check.as_ref().is_some_and(|c| c.fail == n.id))
        {
            text().unwritten.clone()
        } else {
            String::new()
        }
    }

    /// Says a node that does something. Nothing rolls or changes twice
    /// for a node that is remembered.
    pub(crate) fn say_node(&mut self, key: Key, events: &mut Vec<Event>) {
        let Some(n) = node(key).filter(|n| {
            self.within_talk(n.who)
                && self.open_node(n)
                && n.does.is_none_or(|d| self.deed_refusal(d).is_none())
        }) else {
            events.push(Event::Blocked);
            return;
        };
        let first = self
            .quests
            .camp
            .heard
            .insert(key, self.camp.visit)
            .is_none();
        if let Some(t) = &n.check {
            let character = self.player().character.clone();
            let modifiers = self.dialogue_modifiers();
            let roll = check::check(
                &mut self.play_rng,
                &character,
                t.skill,
                t.difficulty,
                modifiers,
            );
            let success = roll.success;
            events.push(Event::Check(roll));
            if !success {
                let fail = Key::of(&t.fail);
                let n = node(fail).expect("checked when the file was read");
                let first = self
                    .quests
                    .camp
                    .heard
                    .insert(fail, self.camp.visit)
                    .is_none();
                self.node_said(n, first, events);
                return;
            }
        }
        self.spoken_to(n.who);
        self.node_said(n, first, events);
    }

    /// What follows from a node: how the speaker feels about it, the page
    /// in the journal, the deed, and the answer.
    fn node_said(&mut self, n: &'static Node, first: bool, events: &mut Vec<Event>) {
        if first {
            self.warm(n.who, n.feels, events);
            if n.page.is_some() && !self.lore.journal.contains(&n.id) {
                self.lore.journal.push(n.id.clone());
            }
        }
        // The page is shown even where the speaker has just walked off to
        // stand beside the looter.
        let (name, ..) = self.speaker(n.who);
        let away = match n.does {
            Some(does) => self.do_deed(does, events),
            None => false,
        };
        if away {
            // An answer with a gesture in it brings its own quotation
            // marks, and mostly says who is speaking.
            let named = n.answer.to_lowercase().contains(&name.to_lowercase());
            let line = if n.answer.contains('"') && named {
                n.answer.clone()
            } else if n.answer.contains('"') {
                format!("{name}: {}", n.answer)
            } else {
                format!("{name}: \"{}\"", n.answer)
            };
            events.push(Event::Message(line));
        } else {
            events.push(Event::Dialogue(Topic::Talk(Key::of(&n.id))));
        }
        self.refresh_sight();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_that_does_not_hold_together_is_refused_with_the_reason() {
        let source = include_str!("../../../data/text/leads.ron");
        assert!(crate::leads::read_text(source).is_ok());
        let broken = source.replace("then: [\"fire_pray\"", "then: [\"fire_gone\"");
        let why = crate::leads::read_text(&broken).map(|_| ()).unwrap_err();
        assert!(why.contains("fire leads to fire_gone"), "{why}");
        assert!(crate::leads::read_text(&source[..source.len() / 2]).is_err());
    }

    #[test]
    fn every_page_fits_and_every_reply_has_a_key() {
        for n in &text().talk {
            // Two more lead back and out.
            assert!(n.then.len() <= 7, "{} has too many replies", n.id);
            assert!(n.ask.chars().count() <= 84, "{}: {}", n.id, n.ask);
            assert!(n.answer.chars().count() <= 760, "{} is too long", n.id);
            for s in [&n.ask, &n.answer] {
                assert!(!s.contains(['[', '\u{2014}']), "{}: {s}", n.id);
            }
        }
    }
}
