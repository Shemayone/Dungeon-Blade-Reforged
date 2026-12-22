//! The game's prose, read from `data/text`.
//!
//! Text files never spell out the names of the setting: they write a
//! key in square brackets, such as `[camp]`, and [`fill`] puts the name
//! from `names.ron` in its place.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
struct Names {
    terms: BTreeMap<String, String>,
    #[serde(default)]
    dead_given: Vec<String>,
    #[serde(default)]
    dead_epithets: Vec<String>,
    #[serde(default)]
    living_given: Vec<String>,
    #[serde(default)]
    living_bynames: Vec<String>,
    #[serde(default)]
    gang_names: Vec<String>,
    #[serde(default)]
    wyrm_name_parts: Vec<String>,
    #[serde(default)]
    field_names: Vec<String>,
    #[serde(default)]
    beyond_names: Vec<String>,
}

/// A gang's first words, by its mood.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Openings {
    pub wary: Vec<String>,
    pub greedy: Vec<String>,
    pub friendly: Vec<String>,
    pub hostile: Vec<String>,
    pub desperate: Vec<String>,
}

/// What a room that changed says for itself.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoomNews {
    pub occupied: Vec<String>,
    pub carried: Vec<String>,
    pub rivals: Vec<String>,
    pub body: Vec<String>,
    pub fallen: Vec<String>,
    pub flooded: Vec<String>,
    pub broken: Vec<String>,
    pub grave: Vec<String>,
}

/// What the camp says of the days the looter was away.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CampNews {
    pub robbed: Vec<String>,
    pub lost_one: Vec<String>,
    pub went_under: Vec<String>,
    pub lost: Vec<String>,
    pub broke_up: Vec<String>,
    pub new_gang: Vec<String>,
    pub dead_spread: Vec<String>,
    pub district_rises: Vec<String>,
}

/// What tomb cultists do and say beyond their parley.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CultText {
    pub cells: Vec<String>,
    pub titles: Vec<String>,
    pub about: Vec<String>,
    pub raise_begin: Vec<String>,
    pub raise_done: Vec<String>,
    pub raise_broken: Vec<String>,
    pub black_fire: Vec<String>,
    pub bought: Vec<String>,
    pub sold: Vec<String>,
    pub no_coin: Vec<String>,
    /// How the cult holds the looter, worst to best: five of them.
    pub standing: Vec<String>,
}

/// Everything about the scavenger.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScavengerText {
    pub names: Vec<String>,
    pub tell: Vec<String>,
    pub theft: Vec<String>,
    pub nothing_to_take: Vec<String>,
    pub caught: Vec<String>,
    pub yields: Vec<String>,
    pub yields_with: Vec<String>,
    pub gives_back: Vec<String>,
    pub rumour: Vec<String>,
    pub nothing_known: Vec<String>,
    pub no_coin: Vec<String>,
    pub let_go: Vec<String>,
    pub flees: Vec<String>,
    pub about: Vec<String>,
}

/// `data/text/bands.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bands {
    pub cult: CultText,
    pub scavenger: ScavengerText,
}

/// The text of restocking, from `data/text/restock.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Restock {
    pub news: RoomNews,
    pub marks: Vec<String>,
    pub camp: CampNews,
}

/// Everything looter gangs say, from `data/text/parley.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parley {
    pub open: Openings,
    pub calmed: Vec<String>,
    pub soured: Vec<String>,
    pub paid: Vec<String>,
    pub cannot_pay: Vec<String>,
    pub haggled: Vec<String>,
    pub haggle_failed: Vec<String>,
    pub refused: Vec<String>,
    pub threatened_off: Vec<String>,
    pub threat_failed: Vec<String>,
    pub betrayed: Vec<String>,
    pub struck: Vec<String>,
    pub helped: Vec<String>,
    pub help_failed: Vec<String>,
    pub no_help: Vec<String>,
    pub news_goal: Vec<String>,
    pub news_done: Vec<String>,
    pub news_danger: Vec<String>,
    pub news_quiet: Vec<String>,
    pub farewell: Vec<String>,
    /// A gang at peace lets the looter by in a narrow way.
    pub stand_aside: Vec<String>,
    pub walked_off: Vec<String>,
    pub routed: Vec<String>,
    pub leader_falls: Vec<String>,
    pub at_work: Vec<String>,
    pub work_done: Vec<String>,
    #[serde(default)]
    pub work_failed: Vec<String>,
    #[serde(default)]
    pub work_partial: Vec<String>,
    pub gone: Vec<String>,
    /// The looter gives up everything, and is let go.
    pub yielded: Vec<String>,
    /// A surrender that is not taken.
    pub no_quarter: Vec<String>,
    /// Over a looter who is down.
    pub stripped: Vec<String>,
}

/// What a whisperer's hint is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum WhisperFact {
    Trap,
    Cache,
    SecretDoor,
    NextRoom,
    WayOut,
    Restless,
}

/// One thing a whisperer may say about the place, with slots to fill.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Hint {
    pub fact: WhisperFact,
    pub text: String,
}

/// Everything whisperers say, from `data/text/whispers.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Whispers {
    pub attach: Vec<String>,
    pub hints: Vec<Hint>,
    pub owner: Vec<String>,
    pub past_death: Vec<String>,
    pub stolen: Vec<String>,
    pub murmur: Vec<String>,
    pub high_dread: Vec<String>,
    pub leave: Vec<String>,
    pub follows_to_camp: Vec<String>,
    pub false_sounds: Vec<String>,
}

/// One of the camp's people: where they are found and what they say.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Person {
    pub id: String,
    pub place: String,
    pub name: String,
    pub examine: String,
    #[serde(default)]
    pub specialty: String,
    #[serde(default)]
    pub refusal: String,
    #[serde(default)]
    pub appraisal: String,
    pub greetings: Vec<String>,
    pub marked: Vec<String>,
    pub idle: Vec<String>,
    pub farewells: Vec<String>,
}

/// What the looter remembers of a round at the alehouse.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Carousing {
    pub duration: String,
    pub wager: String,
    pub stolen: String,
    pub stolen_coin: String,
    pub legend: String,
    pub modest: Vec<String>,
    pub generous: Vec<String>,
    pub ruinous: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FareText {
    pub label: String,
    pub note: String,
    pub served: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TrailText {
    pub walk: String,
    pub outward: String,
    pub homeward: String,
    pub arrival: String,
    pub daylight: String,
    pub dark: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CampText {
    pub bedroll: [String; 5],
    pub mood: String,
    pub passer_by: String,
    pub market: [String; 3],
    pub specialist_rate: String,
    pub unknown_stone: String,
    pub fittings: [String; 6],
    pub work_news: [String; 7],
    pub bench: [String; 3],
    pub trail: TrailText,
    pub arrival: Vec<String>,
    pub people: Vec<Person>,
    pub carousing: Carousing,
    pub fare: std::collections::HashMap<crate::camp::Fare, FareText>,
    pub need_mug: String,
    pub need_skin: String,
    pub need_water: String,
    pub well: [String; 2],
    pub epitaphs: Vec<String>,
    pub hireling: Hireling,
    pub old_hand: OldHand,
}

/// What is said of and by a looter who gave the barrows up.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OldHand {
    pub greetings: Vec<String>,
    pub leaving: Vec<String>,
}

/// What a hired hand says underground.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hireling {
    pub hired: Vec<String>,
    pub afraid: Vec<String>,
    pub hurt: Vec<String>,
    pub flees: Vec<String>,
    pub content: Vec<String>,
}

/// What is said of hired hands, from `data/text/hired.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HiredText {
    pub follow: Vec<String>,
    pub wait: Vec<String>,
    pub hold: Vec<String>,
    pub dig: Vec<String>,
    pub dig_nothing: Vec<String>,
    pub dug: Vec<String>,
    pub carry: Vec<String>,
    pub full: Vec<String>,
    pub go_home: Vec<String>,
    pub wont_go: Vec<String>,
    pub below: Vec<String>,
    pub steady: Vec<String>,
    pub falls: Vec<String>,
    pub light_falls: Vec<String>,
    pub kin: Vec<String>,
    pub comes_home: Vec<String>,
    pub came_back: Vec<String>,
    pub never_seen: Vec<String>,
    pub overnight: Vec<String>,
    pub share: Vec<String>,
    pub proven: Vec<String>,
    pub saves: Vec<String>,
    pub fails_to_save: Vec<String>,
    pub helps: Vec<String>,
    pub warns: Vec<String>,
    pub reads: Vec<String>,
    pub hired: Vec<String>,
    pub refuse_count: Vec<String>,
    pub refuse_debt: Vec<String>,
    pub refuse_shunned: Vec<String>,
    pub refuse_stage: Vec<String>,
    pub settled: Vec<String>,
    pub unpaid: Vec<String>,
    pub swap: Vec<String>,
    pub scavenger_hired: Vec<String>,
    pub scavenger_refuses: Vec<String>,
    pub scavenger_gone: Vec<String>,
    pub trapped: Vec<String>,
    pub ducks: Vec<String>,
    pub chokes: Vec<String>,
    pub sleeps: Vec<String>,
}

impl HiredText {
    fn lists(&mut self) -> Vec<&mut Vec<String>> {
        vec![
            &mut self.follow,
            &mut self.wait,
            &mut self.hold,
            &mut self.dig,
            &mut self.dig_nothing,
            &mut self.dug,
            &mut self.carry,
            &mut self.full,
            &mut self.go_home,
            &mut self.wont_go,
            &mut self.below,
            &mut self.steady,
            &mut self.falls,
            &mut self.light_falls,
            &mut self.kin,
            &mut self.comes_home,
            &mut self.came_back,
            &mut self.never_seen,
            &mut self.overnight,
            &mut self.share,
            &mut self.proven,
            &mut self.saves,
            &mut self.fails_to_save,
            &mut self.helps,
            &mut self.warns,
            &mut self.reads,
            &mut self.hired,
            &mut self.refuse_count,
            &mut self.refuse_debt,
            &mut self.refuse_shunned,
            &mut self.refuse_stage,
            &mut self.settled,
            &mut self.unpaid,
            &mut self.swap,
            &mut self.scavenger_hired,
            &mut self.scavenger_refuses,
            &mut self.scavenger_gone,
            &mut self.trapped,
            &mut self.ducks,
            &mut self.chokes,
            &mut self.sleeps,
        ]
    }
}

/// What a rumour is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum FactKind {
    MoundState,
    MoundEntrance,
    MoundRich,
    Restless,
    DistrictTheme,
    CreatureTell,
    BossName,
    BossWeakness,
    GangWhereabouts,
    LooterBody,
    Cache,
    Trap,
    SecretDoor,
    Danger,
    Piece,
    Answer,
}

#[derive(Debug, Clone, Deserialize)]
struct Fact {
    fact: FactKind,
    text: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Rumours {
    facts: Vec<Fact>,
    idle: Vec<String>,
    story: Vec<StoryTalk>,
}

/// Talk that belongs to an act of the story.
#[derive(Debug, Clone, Deserialize)]
struct StoryTalk {
    act: u8,
    text: String,
}

/// What a piece of lore is found written on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Medium {
    Letter,
    Graffito,
    Inscription,
    Scroll,
    Journal,
    Tablet,
    Fresco,
}

impl Medium {
    /// Cut or painted on a wall or a standing stone, and so read where
    /// it stands; the rest is carried, and comes out of a testament.
    pub fn is_stone(self) -> bool {
        matches!(self, Self::Inscription | Self::Tablet | Self::Fresco)
    }
}

/// One piece of the story.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fragment {
    pub id: String,
    /// The act of the story from which it may turn up.
    pub act: u8,
    pub medium: Medium,
    pub title: String,
    pub text: String,
    /// The piece of the Wyrm's true name it carries, if it carries one.
    #[serde(default)]
    pub name_part: Option<u8>,
    /// The thread of lore it belongs to, if any.
    #[serde(default)]
    pub thread: Option<crate::threads::Thread>,
}

/// What a testament says, by the band of its table.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestamentText {
    pub omen_good: Vec<String>,
    pub omen_bad: Vec<String>,
    pub curse: Vec<String>,
    pub affliction: Vec<String>,
    pub stir: Vec<String>,
    pub dust: Vec<String>,
    pub fragment: Vec<String>,
    pub map: Vec<String>,
    pub boss_secret: Vec<String>,
    pub blessing: Vec<String>,
    pub skill_point: Vec<String>,
}

/// One way the story ends.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ending {
    pub id: String,
    pub title: String,
    pub text: String,
}

/// `data/text/lore.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoreText {
    pub fragments: Vec<Fragment>,
    pub inscriptions: Vec<String>,
    pub name_clues: Vec<String>,
    pub testaments: TestamentText,
    pub endings: Vec<Ending>,
}

/// Wall caches, from `data/text/secrets.ron`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SecretText {
    pub wall: String,
    pub stone: String,
    pub hollow: String,
    pub found_stone: String,
    pub found_niche: String,
    pub glimpse_stone: String,
    pub glimpse_niche: String,
    pub glimpse_door: String,
    pub examine_stone: String,
    pub examine_hollow: String,
    pub remove: String,
    pub look: String,
    pub removed: String,
    pub empty: String,
}

/// All the text the rules use.
#[derive(Debug, Clone)]
pub struct Text {
    terms: BTreeMap<String, String>,
    pub(crate) secrets: SecretText,
    pub camp: CampText,
    /// What the diggers say about the state of a mound, with `{mound}`
    /// and `{state}` to fill.
    pub mound_rumours: Vec<String>,
    /// What they say of a barrow lord, with `{mound}`, `{boss}` and
    /// `{weakness}` to fill.
    pub lord_names: Vec<String>,
    pub lord_weaknesses: Vec<String>,
    /// Every line the camp has about the field, by what it is about.
    pub rumour_facts: Vec<(FactKind, String)>,
    /// Talk that says nothing about the field, and talk of the story
    /// with the act it belongs to.
    pub rumour_idle: Vec<String>,
    pub rumour_story: Vec<(u8, String)>,
    pub whispers: Whispers,
    /// Given names and epithets of the buried.
    pub dead_given: Vec<String>,
    pub dead_epithets: Vec<String>,
    pub parley: Parley,
    /// Names of the living and of their gangs.
    pub living_given: Vec<String>,
    pub living_bynames: Vec<String>,
    pub gang_names: Vec<String>,
    pub restock: Restock,
    /// The cult's parley, and the rest of what bands say.
    pub cult: Parley,
    pub bands: Bands,
    pub hired: HiredText,
    pub lore: LoreText,
    /// The pieces of the Wyrm's true name, in order.
    pub wyrm_name_parts: Vec<String>,
    /// The fields of the region, nearest first.
    pub field_names: Vec<String>,
    /// Names for the fields beyond the far ring, given in order.
    pub beyond_names: Vec<String>,
}

/// Puts the setting's names in place of `[keys]`. An unknown key stays
/// as it is, brackets and all, so that it is seen and fixed.
fn fill_with(terms: &BTreeMap<String, String>, text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find(']') {
            Some(close) if terms.contains_key(&after[..close]) => {
                out.push_str(&terms[&after[..close]]);
                rest = &after[close + 1..];
            }
            _ => {
                out.push('[');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Reads a file of parley lines and puts the setting's names in.
fn load_parley(source: &str, file: &str, fix: &dyn Fn(&mut String)) -> Result<Parley, String> {
    let mut parley: Parley = ron::from_str(source).map_err(|e| format!("data/text/{file}: {e}"))?;
    let mut replies = vec![
        &mut parley.open.wary,
        &mut parley.open.greedy,
        &mut parley.open.friendly,
        &mut parley.open.hostile,
        &mut parley.open.desperate,
        &mut parley.calmed,
        &mut parley.soured,
        &mut parley.paid,
        &mut parley.cannot_pay,
        &mut parley.haggled,
        &mut parley.haggle_failed,
        &mut parley.refused,
        &mut parley.threatened_off,
        &mut parley.threat_failed,
        &mut parley.betrayed,
        &mut parley.struck,
        &mut parley.helped,
        &mut parley.help_failed,
        &mut parley.no_help,
        &mut parley.news_goal,
        &mut parley.news_done,
        &mut parley.news_danger,
        &mut parley.news_quiet,
        &mut parley.farewell,
        &mut parley.stand_aside,
        &mut parley.walked_off,
        &mut parley.routed,
        &mut parley.leader_falls,
        &mut parley.at_work,
        &mut parley.work_done,
        &mut parley.gone,
    ];
    // The cult shares the parley form but never robs a burial.
    if file == "parley.ron" {
        replies.extend([&mut parley.work_failed, &mut parley.work_partial]);
    }
    for lines in replies {
        if lines.is_empty() {
            return Err(format!("data/text/{file}: a list with nothing in it"));
        }
        lines.iter_mut().for_each(fix);
    }
    Ok(parley)
}

fn load() -> Result<Text, String> {
    let spot = |file: &str, e: ron::error::SpannedError| {
        format!(
            "data/text/{file}, line {}, column {}: {}",
            e.span.start.line, e.span.start.col, e.code
        )
    };
    let names: Names = ron::from_str(include_str!("../../../data/text/names.ron"))
        .map_err(|e| spot("names.ron", e))?;
    let mut camp: CampText = ron::from_str(include_str!("../../../data/text/camp.ron"))
        .map_err(|e| spot("camp.ron", e))?;
    let rumours: Rumours = ron::from_str(include_str!("../../../data/text/rumours.ron"))
        .map_err(|e| spot("rumours.ron", e))?;

    let mut whispers: Whispers = ron::from_str(include_str!("../../../data/text/whispers.ron"))
        .map_err(|e| spot("whispers.ron", e))?;

    let terms = names.terms;
    let secrets = ron::from_str(&fill_with(
        &terms,
        include_str!("../../../data/text/secrets.ron"),
    ))
    .map_err(|e| spot("secrets.ron", e))?;
    let fix = |s: &mut String| *s = fill_with(&terms, s);
    for lines in [
        &mut whispers.attach,
        &mut whispers.owner,
        &mut whispers.past_death,
        &mut whispers.stolen,
        &mut whispers.murmur,
        &mut whispers.high_dread,
        &mut whispers.leave,
        &mut whispers.follows_to_camp,
        &mut whispers.false_sounds,
    ] {
        lines.iter_mut().for_each(fix);
    }
    for hint in &mut whispers.hints {
        fix(&mut hint.text);
    }
    let parley = load_parley(
        include_str!("../../../data/text/parley.ron"),
        "parley.ron",
        &fix,
    )?;
    let cult = load_parley(
        include_str!("../../../data/text/cult.ron"),
        "cult.ron",
        &fix,
    )?;
    let mut bands: Bands = ron::from_str(include_str!("../../../data/text/bands.ron"))
        .map_err(|e| format!("data/text/bands.ron: {e}"))?;
    {
        let c = &mut bands.cult;
        let s = &mut bands.scavenger;
        for lines in [
            &mut c.cells,
            &mut c.titles,
            &mut c.about,
            &mut c.raise_begin,
            &mut c.raise_done,
            &mut c.raise_broken,
            &mut c.black_fire,
            &mut c.bought,
            &mut c.sold,
            &mut c.no_coin,
            &mut c.standing,
            &mut s.names,
            &mut s.tell,
            &mut s.theft,
            &mut s.nothing_to_take,
            &mut s.caught,
            &mut s.yields,
            &mut s.yields_with,
            &mut s.gives_back,
            &mut s.rumour,
            &mut s.nothing_known,
            &mut s.no_coin,
            &mut s.let_go,
            &mut s.flees,
            &mut s.about,
        ] {
            if lines.is_empty() {
                return Err("data/text/bands.ron: a list with nothing in it".into());
            }
            lines.iter_mut().for_each(&fix);
        }
        if c.standing.len() != 5 {
            return Err("data/text/bands.ron: five standings, worst to best".into());
        }
    }
    let mut hired: HiredText = ron::from_str(include_str!("../../../data/text/hired.ron"))
        .map_err(|e| spot("hired.ron", e))?;
    for lines in hired.lists() {
        if lines.is_empty() {
            return Err("data/text/hired.ron: a list with nothing in it".into());
        }
        lines.iter_mut().for_each(&fix);
    }
    {
        let h = &mut camp.hireling;
        for lines in [
            &mut h.hired,
            &mut h.afraid,
            &mut h.hurt,
            &mut h.flees,
            &mut h.content,
        ] {
            if lines.is_empty() {
                return Err("data/text/camp.ron: hireling: a list with nothing in it".into());
            }
        }
    }
    let mut restock: Restock = ron::from_str(include_str!("../../../data/text/restock.ron"))
        .map_err(|e| format!("data/text/restock.ron: {e}"))?;
    for lines in [
        &mut restock.news.occupied,
        &mut restock.news.carried,
        &mut restock.news.rivals,
        &mut restock.news.body,
        &mut restock.news.fallen,
        &mut restock.news.flooded,
        &mut restock.news.broken,
        &mut restock.news.grave,
        &mut restock.marks,
        &mut restock.camp.robbed,
        &mut restock.camp.lost_one,
        &mut restock.camp.went_under,
        &mut restock.camp.lost,
        &mut restock.camp.broke_up,
        &mut restock.camp.new_gang,
        &mut restock.camp.dead_spread,
        &mut restock.camp.district_rises,
    ] {
        if lines.is_empty() {
            return Err("data/text/restock.ron: a list with nothing in it".into());
        }
        lines.iter_mut().for_each(fix);
    }
    fix(&mut camp.passer_by);
    camp.market.iter_mut().for_each(fix);
    fix(&mut camp.specialist_rate);
    fix(&mut camp.unknown_stone);
    for line in [
        &mut camp.trail.walk,
        &mut camp.trail.outward,
        &mut camp.trail.homeward,
        &mut camp.trail.arrival,
        &mut camp.trail.daylight,
        &mut camp.trail.dark,
    ] {
        fix(line);
    }
    camp.arrival.iter_mut().for_each(fix);
    if camp.old_hand.greetings.is_empty() || camp.old_hand.leaving.is_empty() {
        return Err("data/text/camp.ron: the old hand has nothing to say".into());
    }
    camp.old_hand.greetings.iter_mut().for_each(fix);
    camp.old_hand.leaving.iter_mut().for_each(fix);
    camp.epitaphs.iter_mut().for_each(fix);
    for row in camp.fare.values_mut() {
        fix(&mut row.label);
        fix(&mut row.note);
        fix(&mut row.served);
    }
    for lines in [
        &mut camp.carousing.modest,
        &mut camp.carousing.generous,
        &mut camp.carousing.ruinous,
    ] {
        lines.iter_mut().for_each(fix);
    }
    for p in &mut camp.people {
        fix(&mut p.place);
        fix(&mut p.name);
        fix(&mut p.examine);
        fix(&mut p.specialty);
        fix(&mut p.refusal);
        fix(&mut p.appraisal);
        for lines in [
            &mut p.greetings,
            &mut p.marked,
            &mut p.idle,
            &mut p.farewells,
        ] {
            lines.iter_mut().for_each(fix);
        }
    }
    let about = |kind: FactKind| -> Vec<String> {
        rumours
            .facts
            .iter()
            .filter(|f| f.fact == kind)
            .map(|f| fill_with(&terms, &f.text))
            .collect()
    };
    let mound_rumours = about(FactKind::MoundState);
    let lord_names = about(FactKind::BossName);
    let lord_weaknesses = about(FactKind::BossWeakness);
    if lord_names.is_empty() || lord_weaknesses.is_empty() {
        return Err("data/text/rumours.ron: no rumour about a barrow lord".into());
    }
    if mound_rumours.is_empty() {
        return Err("data/text/rumours.ron: no rumour about the state of a mound".into());
    }
    let rumour_facts: Vec<(FactKind, String)> = rumours
        .facts
        .iter()
        .map(|f| (f.fact, fill_with(&terms, &f.text)))
        .collect();
    let rumour_idle: Vec<String> = rumours.idle.iter().map(|t| fill_with(&terms, t)).collect();
    let rumour_story: Vec<(u8, String)> = rumours
        .story
        .iter()
        .map(|t| (t.act, fill_with(&terms, &t.text)))
        .collect();
    if rumour_idle.is_empty() {
        return Err("data/text/rumours.ron: no idle talk".into());
    }
    let mut lore: LoreText = ron::from_str(include_str!("../../../data/text/lore.ron"))
        .map_err(|e| spot("lore.ron", e))?;
    for f in &mut lore.fragments {
        fix(&mut f.title);
        fix(&mut f.text);
    }
    {
        let t = &mut lore.testaments;
        for lines in [
            &mut t.omen_good,
            &mut t.omen_bad,
            &mut t.curse,
            &mut t.affliction,
            &mut t.stir,
            &mut t.dust,
            &mut t.fragment,
            &mut t.map,
            &mut t.boss_secret,
            &mut t.blessing,
            &mut t.skill_point,
        ] {
            if lines.is_empty() {
                return Err("data/text/lore.ron: a band of the testaments has no line".into());
            }
            lines.iter_mut().for_each(fix);
        }
    }
    lore.inscriptions.iter_mut().for_each(fix);
    lore.name_clues.iter_mut().for_each(fix);
    for e in &mut lore.endings {
        fix(&mut e.title);
        fix(&mut e.text);
    }
    for f in &lore.fragments {
        if f.name_part
            .is_some_and(|n| n as usize >= names.wyrm_name_parts.len())
        {
            return Err(format!(
                "data/text/lore.ron: {} carries a piece of the name that names.ron has not got",
                f.id
            ));
        }
    }
    Ok(Text {
        terms,
        secrets,
        camp,
        mound_rumours,
        lord_names,
        lord_weaknesses,
        rumour_facts,
        rumour_idle,
        rumour_story,
        whispers,
        dead_given: names.dead_given,
        dead_epithets: names.dead_epithets,
        parley,
        living_given: names.living_given,
        living_bynames: names.living_bynames,
        gang_names: names.gang_names,
        restock,
        cult,
        bands,
        hired,
        lore,
        wyrm_name_parts: names.wyrm_name_parts,
        field_names: names.field_names,
        beyond_names: names.beyond_names,
    })
}

static TEXT: OnceLock<Text> = OnceLock::new();

/// The game's text, loaded on first use.
pub fn text() -> &'static Text {
    TEXT.get_or_init(|| match load() {
        Ok(text) => text,
        Err(e) => panic!("The game's text does not load. {e}"),
    })
}

/// Puts the setting's names in place of `[keys]`.
pub fn fill(s: &str) -> String {
    fill_with(&text().terms, s)
}

impl Text {
    /// A name of the setting by its key.
    pub fn term(&self, key: &str) -> &str {
        self.terms.get(key).map_or("", |s| s.as_str())
    }

    pub fn person(&self, id: &str) -> Option<&Person> {
        self.camp.people.iter().find(|p| p.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_the_setting_are_filled_in() {
        let camp = text().term("camp").to_string();
        assert!(!camp.is_empty());
        assert_eq!(fill("Back to [camp]."), format!("Back to {camp}."));
        assert_eq!(
            fill("An [unknown] key and a lone [ stay."),
            "An [unknown] key and a lone [ stay."
        );
    }

    #[test]
    fn the_camp_text_has_all_its_people_and_no_brackets_left() {
        let t = text();
        assert_eq!(t.camp.people.len(), crate::camp::Trader::ALL.len());
        for p in &t.camp.people {
            assert!(
                !p.greetings.is_empty() && !p.farewells.is_empty(),
                "{}",
                p.id
            );
            for line in p
                .greetings
                .iter()
                .chain(&p.idle)
                .chain(&p.farewells)
                .chain([&p.name, &p.examine, &p.specialty, &p.refusal, &p.appraisal])
            {
                assert!(!line.contains('['), "{line}");
            }
        }
        assert!(t.camp.arrival.iter().all(|l| !l.contains('[')));
        assert!(t
            .mound_rumours
            .iter()
            .all(|l| l.contains("{mound}") && l.contains("{state}")));
    }
}
