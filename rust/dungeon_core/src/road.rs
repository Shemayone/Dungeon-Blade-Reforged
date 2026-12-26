//! The road and the day (Design tab): the weather rolled at dawn, the
//! one encounter the trail can roll each way, and the harder table the
//! surface uses after dark.
//!
//! The weather of a day is drawn from the region's seed and the day
//! alone, so it is the same whichever field the looter is in and needs
//! no saving. The first day of a game is clear. It is felt on the open
//! sky only: sight in fog, sound in rain and wind, a torch in the wind,
//! digging earth in the rain. Rain also fills the crypts' shallows.
//!
//! The numbers are in `data/road.ron`, the words in
//! `data/text/road.ron`.

use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::actor::ActorKind;
use crate::check::{self, Difficulty, Modifier};
use crate::entity::{ItemCategory, ItemKind};
use crate::geom::GridPos;
use crate::light::{self, DayPhase};
use crate::loot::Find;
use crate::rng::Rng;
use crate::rules::Skill;
use crate::tile::Tile;
use crate::world::{Event, World};
use crate::wound::{Location, Severity};

/// The weather of a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Weather {
    Clear,
    Rain,
    Fog,
    Wind,
}

impl Weather {
    pub const ALL: [Weather; 4] = [Self::Clear, Self::Rain, Self::Fog, Self::Wind];

    /// Its word on the status line.
    pub fn name(self) -> &'static str {
        let n = &words().names;
        match self {
            Self::Clear => &n.clear,
            Self::Rain => &n.rain,
            Self::Fog => &n.fog,
            Self::Wind => &n.wind,
        }
    }
}

/// The chances of each weather, in parts of their sum.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Odds {
    pub clear: u32,
    pub rain: u32,
    pub fog: u32,
    pub wind: u32,
}

/// The numbers of `data/road.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoadRules {
    pub period_starts: [u64; 12],
    pub weather: Odds,
    pub fog_sight: i32,
    pub rain_noise: i32,
    pub wind_noise: i32,
    pub rain_dig_percent: u32,
    pub rain_wade_percent: u32,
    pub wind_torch_percent: u32,
    pub fog_close: u32,
    pub fog_trail: i32,
    pub trail_day: u32,
    pub trail_night: u32,
    pub lost_day: u32,
    pub lost_night: u32,
    pub toll: u32,
    pub dropped_coins: u32,
    pub dead_dread: i32,
    pub light_dread: i32,
    pub night_base: u32,
    pub drover: u32,
    /// Turns lost over a ewe that is not found, and in waiting for stags.
    pub ewe: u64,
    pub stags: u64,
    /// The king's share of what a pack is worth, in percent.
    pub kings_share: u32,
    /// Turns under the corner of a bier.
    pub bier: u64,
    /// Silver in the pack of a digger who cannot follow, a d6 times this.
    pub robbed: u32,
    /// Silver for two torches, and for two bandages.
    pub torches: u32,
    pub bandages: u32,
    /// Turns behind the dead, and by somebody's fire.
    pub behind: u64,
    pub fireside: u64,
}

impl RoadRules {
    pub fn parse(source: &str) -> Result<RoadRules, String> {
        let r: RoadRules = ron::from_str(source).map_err(|e| {
            format!(
                "data/road.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        let starts = &r.period_starts;
        if starts[0] != 0
            || starts.windows(2).any(|s| s[0] >= s[1])
            || starts[6] != light::DAY_TURNS - light::DUSK_TURNS
            || starts[7] != light::DAY_TURNS
            || starts[11] >= light::DAY_TURNS + light::NIGHT_TURNS
        {
            return Err("data/road.ron: check period order, dawn, dusk and nightfall".into());
        }
        let o = &r.weather;
        if o.clear + o.rain + o.fog + o.wind == 0 || r.trail_day > 6 || r.trail_night > 6 {
            return Err("data/road.ron: the weather needs a chance, and a d6 has six sides".into());
        }
        Ok(r)
    }
}

/// The lines of one dawn: some for each weather.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dawn {
    pub clear: Vec<String>,
    pub rain: Vec<String>,
    pub fog: Vec<String>,
    pub wind: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Names {
    pub clear: String,
    pub rain: String,
    pub fog: String,
    pub wind: String,
}

/// What is said of one trail encounter: how it starts, and how it goes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Meeting {
    pub meet: String,
    #[serde(default)]
    pub pass: String,
    #[serde(default)]
    pub fail: String,
    #[serde(default)]
    pub toll: String,
    #[serde(default)]
    pub beaten: String,
    #[serde(default)]
    pub fled: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrailWords {
    pub footpads: Meeting,
    pub lost: Meeting,
    pub fellow: Meeting,
    pub dogs: Meeting,
    pub dropped: Meeting,
    pub dead: Meeting,
    pub light: Meeting,
    pub burners: Meeting,
    pub drover: Meeting,
    pub fisher: Meeting,
    pub pack: Meeting,
    pub shepherd: Meeting,
    pub stags: Meeting,
    pub gatherer: Meeting,
    pub chain: Meeting,
    pub bearers: Meeting,
    pub hurt: Meeting,
    pub peddler: Meeting,
    pub procession: Meeting,
    pub fire: Meeting,
}

/// The words of `data/text/road.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoadText {
    pub periods: [String; 12],
    pub clock: String,
    pub hour: String,
    pub minute: String,
    pub recovery: String,
    pub improving: String,
    pub dawn: Dawn,
    pub names: Names,
    pub trail: TrailWords,
    pub night_signs: Vec<String>,
}

impl RoadText {
    pub fn parse(source: &str) -> Result<RoadText, String> {
        let t: RoadText = ron::from_str(source).map_err(|e| {
            format!(
                "data/text/road.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        if t.periods.iter().any(|s| s.trim().is_empty())
            || !t.clock.contains("{day}")
            || !t.clock.contains("{period}")
        {
            return Err("data/text/road.ron: incomplete clock labels".into());
        }
        let d = &t.dawn;
        if [&d.clear, &d.rain, &d.fog, &d.wind, &t.night_signs]
            .iter()
            .any(|l| l.is_empty())
        {
            return Err("data/text/road.ron: every list needs a line".into());
        }
        let m = &t.trail;
        let fails = [
            &m.lost,
            &m.fellow,
            &m.dogs,
            &m.dead,
            &m.light,
            &m.burners,
            &m.drover,
            &m.fisher,
            &m.shepherd,
            &m.stags,
            &m.gatherer,
            &m.pack,
            &m.chain,
            &m.bearers,
            &m.hurt,
            &m.peddler,
            &m.procession,
            &m.fire,
        ];
        if fails.iter().any(|m| m.pass.is_empty() || m.fail.is_empty())
            || m.footpads.toll.is_empty()
            || m.footpads.beaten.is_empty()
            || m.dead.fled.is_empty()
        {
            return Err("data/text/road.ron: a trail meeting lacks how it goes".into());
        }
        Ok(t)
    }
}

fn load<T>(name: &str, built_in: &str, parse: fn(&str) -> Result<T, String>) -> T {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../")
        .join(name);
    let loaded = if cfg!(debug_assertions) && file.exists() {
        match std::fs::read_to_string(&file) {
            Ok(source) => parse(&source),
            Err(e) => Err(format!("{name}: {e}")),
        }
    } else {
        parse(built_in)
    };
    loaded.unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
}

static RULES: OnceLock<RoadRules> = OnceLock::new();
static WORDS: OnceLock<RoadText> = OnceLock::new();

pub fn rules() -> &'static RoadRules {
    RULES.get_or_init(|| {
        load(
            "data/road.ron",
            include_str!("../../../data/road.ron"),
            RoadRules::parse,
        )
    })
}

pub fn words() -> &'static RoadText {
    WORDS.get_or_init(|| {
        load(
            "data/text/road.ron",
            include_str!("../../../data/text/road.ron"),
            RoadText::parse,
        )
    })
}

/// The clock is more descriptive than the five phases used by the
/// simulation. In particular, evening is already dark on the moor.
pub fn time_of_day(turn: u64) -> &'static str {
    let within = light::turn_of_day(turn);
    let period = rules()
        .period_starts
        .partition_point(|&start| start <= within)
        - 1;
    &words().periods[period]
}

/// Calendar days start with the sun, even when the looter is underground.
pub fn clock(turn: u64) -> String {
    let day = turn / (light::DAY_TURNS + light::NIGHT_TURNS) + 1;
    words()
        .clock
        .replace("{day}", &day.to_string())
        .replace("{period}", time_of_day(turn))
}

/// A trail or an evening at the table, rounded to the nearest minute.
/// Combat, fuel and other tactical timers retain their exact turn counts.
pub fn duration(turns: u64) -> String {
    const PER_MINUTE: u64 = (light::DAY_TURNS + light::NIGHT_TURNS) / (24 * 60);
    let minutes = turns.saturating_add(PER_MINUTE / 2) / PER_MINUTE;
    let t = words();
    match (minutes / 60, minutes % 60) {
        (0, 0) if turns > 0 => format!("<1 {}", t.minute),
        (0, m) => format!("{m} {}", t.minute),
        (h, 0) => format!("{h} {}", t.hour),
        (h, m) => format!("{h} {} {m} {}", t.hour, t.minute),
    }
}

/// The seed weather is drawn from where there is no region.
const LONE_SEED: u64 = 0x5EA5_0115;

/// One of the trail's encounters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Trouble {
    Footpads,
    Lost,
    Fellow,
    Dogs,
    Dropped,
    Dead,
    CorpseLight,
    /// These keep to their own ground (`meets` in data/country.ron).
    Burners,
    Drover,
    Fisher,
    Pack,
    Shepherd,
    Stags,
    Gatherer,
    /// The king's men with a rope across the road.
    Chain,
    /// Four people carrying a fifth.
    Bearers,
    /// A digger who will not walk home alone.
    Hurt,
    Peddler,
    /// The dead, in a line, with lights.
    Procession,
    /// Somebody else's fire by night.
    Fire,
}

impl Trouble {
    /// By a d6: the day's table, and the night's harder one.
    pub fn from_d6(roll: i32, night: bool) -> Self {
        match (night, roll) {
            (false, 1 | 2) => Self::Footpads,
            (false, 3) => Self::Lost,
            (false, 4) => Self::Fellow,
            (false, 5) => Self::Dogs,
            (false, _) => Self::Dropped,
            (true, 1 | 2) => Self::Dead,
            (true, 3) => Self::Footpads,
            (true, 4) => Self::Lost,
            (true, 5) => Self::Dogs,
            (true, _) => Self::CorpseLight,
        }
    }

    /// The line it starts with.
    pub(crate) fn meeting(self) -> &'static str {
        let t = &words().trail;
        match self {
            Self::Footpads => &t.footpads.meet,
            Self::Lost => &t.lost.meet,
            Self::Fellow => &t.fellow.meet,
            Self::Dogs => &t.dogs.meet,
            Self::Dropped => &t.dropped.meet,
            Self::Dead => &t.dead.meet,
            Self::CorpseLight => &t.light.meet,
            Self::Burners => &t.burners.meet,
            Self::Drover => &t.drover.meet,
            Self::Fisher => &t.fisher.meet,
            Self::Pack => &t.pack.meet,
            Self::Shepherd => &t.shepherd.meet,
            Self::Stags => &t.stags.meet,
            Self::Gatherer => &t.gatherer.meet,
            Self::Chain => &t.chain.meet,
            Self::Bearers => &t.bearers.meet,
            Self::Hurt => &t.hurt.meet,
            Self::Peddler => &t.peddler.meet,
            Self::Procession => &t.procession.meet,
            Self::Fire => &t.fire.meet,
        }
    }
}

impl World {
    /// The weather of a day, counted from the first dawn of the game.
    pub fn weather_on(&self, day: u64) -> Weather {
        if day == 0 {
            return Weather::Clear;
        }
        let seed = self.region.as_ref().map_or(LONE_SEED, |r| r.seed);
        let mut rng = Rng::new(seed ^ day.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x0057_EA7E);
        let o = &rules().weather;
        let roll = rng.below_incl(o.clear + o.rain + o.fog + o.wind - 1);
        if roll < o.clear {
            Weather::Clear
        } else if roll < o.clear + o.rain {
            Weather::Rain
        } else if roll < o.clear + o.rain + o.fog {
            Weather::Fog
        } else {
            Weather::Wind
        }
    }

    /// Today's weather.
    pub fn weather(&self) -> Weather {
        self.weather_on(self.today())
    }

    /// The weather where the looter stands: none under the earth.
    pub fn weather_here(&self) -> Option<Weather> {
        self.is_open_sky(self.player().pos.level)
            .then(|| self.weather())
    }

    /// Whether a place is under today's weather of this kind.
    pub(crate) fn weather_at(&self, at: GridPos, weather: Weather) -> bool {
        self.is_open_sky(at.level) && self.weather() == weather
    }

    /// What the weather does to a sound made on the open sky.
    pub(crate) fn weather_noise(&self, at: GridPos) -> i32 {
        if !self.is_open_sky(at.level) {
            return 0;
        }
        match self.weather() {
            Weather::Rain => rules().rain_noise,
            Weather::Wind => rules().wind_noise,
            _ => 0,
        }
    }

    /// Whether a cell is crypt shallows on a day of rain, waded slowly.
    pub(crate) fn rain_in_the_shallows(&self, at: GridPos) -> bool {
        !self.is_open_sky(at.level)
            && self.weather() == Weather::Rain
            && self.levels[at.level].tile(at.x, at.y) == Tile::Water { deep: false }
    }

    /// How far the looter sees on a level: fog shuts the open sky in.
    pub fn sight_reach(&self, level: usize) -> i32 {
        if self.is_open_sky(level) && self.weather() == Weather::Fog {
            rules().fog_sight
        } else {
            crate::light::SIGHT_RADIUS
        }
    }

    /// The dawn's line, once a day has turned.
    pub(crate) fn dawn_weather(&mut self, events: &mut Vec<Event>) {
        let lines = &words().dawn;
        let lines = match self.weather() {
            Weather::Clear => &lines.clear,
            Weather::Rain => &lines.rain,
            Weather::Fog => &lines.fog,
            Weather::Wind => &lines.wind,
        };
        let day = self.today() as usize;
        events.push(Event::Message(lines[day % lines.len()].clone()));
    }

    /// The trail's one roll for an encounter, on the way out or home.
    /// `turns` is the walk, made longer if the looter goes astray.
    pub(crate) fn trail_trouble(&mut self, turns: &mut u64, events: &mut Vec<Event>) {
        if self.no_wandering {
            return;
        }
        let r = rules();
        let half = self.turn() + *turns / 2;
        let night = light::day_phase(half) == DayPhase::Night;
        let chance = if night { r.trail_night } else { r.trail_day };
        if self.play_rng.range(1, 6) as u32 > chance {
            return;
        }
        let roll = self.play_rng.range(1, 6);
        self.meet_on_trail(Trouble::from_d6(roll, night), night, turns, events);
    }

    /// One encounter on a walk taken whole, told and settled by the first
    /// of its answers.
    pub(crate) fn meet_on_trail(
        &mut self,
        trouble: Trouble,
        night: bool,
        turns: &mut u64,
        events: &mut Vec<Event>,
    ) {
        if trouble == Trouble::Dropped {
            let silver = self.play_rng.range(1, 6) as u32 * rules().dropped_coins / 10;
            events.push(Event::Message(
                trouble.meeting().replace("{silver}", &silver.to_string()),
            ));
            self.earn(silver * 10, events);
            return;
        }
        events.push(Event::Message(trouble.meeting().into()));
        self.settle_trouble(trouble, "", night, turns, events);
    }

    /// What footpads would take now, in tenths of silver.
    pub(crate) fn road_toll(&self) -> u32 {
        self.purse() * rules().toll / 100
    }

    /// What the king's men would have of what is in the pack, in tenths
    /// of silver, and no more than the purse can pay.
    pub(crate) fn kings_share(&self) -> u32 {
        let worth: u32 = self
            .carried_items()
            .into_iter()
            .map(|i| self.item(i))
            .filter(|i| i.kind.category() == ItemCategory::Loot && i.kind != ItemKind::Coins)
            .map(|i| i.value())
            .sum();
        (worth * rules().kings_share / 100).min(self.purse())
    }

    fn buy_by_the_way(&mut self, kind: ItemKind, silver: u32, events: &mut Vec<Event>) {
        if self.pay(silver * 10, events) {
            events.push(Event::Message(
                crate::country::words().ends["bought"].clone(),
            ));
            self.hand_some(kind, 2, events);
        }
    }

    fn pay_toll(&mut self, events: &mut Vec<Event>) -> bool {
        let toll = self.road_toll();
        if toll == 0 || !self.pay(toll, events) {
            return false;
        }
        events.push(Event::Message(
            words()
                .trail
                .footpads
                .toll
                .replace("{silver}", &crate::camp::silver(toll)),
        ));
        true
    }

    /// How an encounter goes by the answer given to it. `turns` is the
    /// walk, made longer by what holds the looter up. An answer that is
    /// not named is the first one.
    pub(crate) fn settle_trouble(
        &mut self,
        trouble: Trouble,
        answer: &str,
        night: bool,
        turns: &mut u64,
        events: &mut Vec<Event>,
    ) {
        let r = rules();
        let t = &words().trail;
        let ends = &crate::country::words().ends;
        let hard = trouble.difficulty(answer, night);
        let say = |events: &mut Vec<Event>, line: &str| events.push(Event::Message(line.into()));
        match (trouble, answer) {
            (Trouble::Dropped, _) => {}
            (Trouble::Footpads | Trouble::Pack | Trouble::Dead, "fight") => {
                self.stand_ground(trouble, events);
            }
            (Trouble::Footpads, "pay") => {
                self.pay_toll(events);
            }
            (Trouble::Footpads, "run") => {
                if self.trail_check(Skill::Dodge, hard, events) {
                    say(events, &ends["ran"]);
                } else {
                    say(events, &ends["caught"]);
                    self.last_harm = "footpads on the trail".into();
                    self.add_wound(Location::Body, Severity::Light, events);
                }
            }
            (Trouble::Footpads, _) => {
                if self.trail_check(Skill::Guts, hard, events) {
                    say(events, &t.footpads.pass);
                } else if !self.pay_toll(events) {
                    say(events, &t.footpads.beaten);
                    self.last_harm = "footpads on the trail".into();
                    self.add_wound(Location::Body, Severity::Light, events);
                }
            }
            (Trouble::Lost, back) => {
                let share = if night { r.lost_night } else { r.lost_day };
                let mut more = (*turns * share as u64 / 100).max(1);
                let line = if back == "back" {
                    more = (more / 2).max(1);
                    &ends["back"]
                } else if self.trail_check(Skill::Lore, hard, events) {
                    say(events, &t.lost.pass);
                    return;
                } else {
                    &t.lost.fail
                };
                *turns += more;
                say(events, &line.replace("{duration}", &duration(more)));
            }
            (
                Trouble::Fellow
                | Trouble::Burners
                | Trouble::Drover
                | Trouble::Fisher
                | Trouble::Shepherd
                | Trouble::Gatherer
                | Trouble::Bearers
                | Trouble::Hurt
                | Trouble::Peddler
                | Trouble::Fire,
                "pass",
            ) => say(events, &ends["pass"]),
            (Trouble::Chain, "open") => {
                let share = self.kings_share();
                if share == 0 {
                    say(events, &ends["nothing"]);
                } else if self.pay(share, events) {
                    say(
                        events,
                        &ends["share"].replace("{silver}", &crate::camp::silver(share)),
                    );
                }
            }
            (Trouble::Chain, "skirt") => {
                *turns += r.bier;
                if self.trail_check(Skill::Stealth, hard, events) {
                    say(
                        events,
                        &ends["unseen"].replace("{duration}", &duration(r.bier)),
                    );
                } else {
                    say(events, &ends["seen"]);
                    self.last_harm = "the king's men".into();
                    self.add_wound(Location::Body, Severity::Light, events);
                }
            }
            (Trouble::Chain, _) => {
                if self.trail_check(Skill::Bargain, hard, events) {
                    say(events, &t.chain.pass);
                } else {
                    // Talk that fails is dearer than an open pack.
                    let share = (self.kings_share() * 2)
                        .max(self.road_toll())
                        .min(self.purse());
                    if share > 0 && self.pay(share, events) {
                        say(
                            events,
                            &t.chain
                                .fail
                                .replace("{silver}", &crate::camp::silver(share)),
                        );
                    } else {
                        say(events, &ends["nothing"]);
                    }
                }
            }
            (Trouble::Bearers, "who") => {
                if self.trail_check(Skill::Empathy, hard, events) {
                    say(events, &ends["told"]);
                    self.told_on_the_way(events);
                } else {
                    say(events, &ends["untold"]);
                }
            }
            (Trouble::Bearers, _) => {
                *turns += r.bier;
                let took = duration(r.bier);
                if self.trail_check(Skill::Might, hard, events) {
                    say(events, &t.bearers.pass.replace("{duration}", &took));
                    let p = self.player_mut();
                    p.dread = (p.dread - 2).max(0);
                    self.village_thinks(1, events);
                } else {
                    say(events, &t.bearers.fail.replace("{duration}", &took));
                    let p = self.player_mut();
                    p.stamina = (p.stamina - 3).max(0);
                }
            }
            (Trouble::Hurt, "rob") => {
                let silver = self.play_rng.range(1, 6) as u32 * r.robbed;
                say(
                    events,
                    &ends["robbed"].replace("{silver}", &silver.to_string()),
                );
                self.earn(silver * 10, events);
                self.change_mood(-1);
                self.add_dread(1, events);
                self.village_thinks(-1, events);
            }
            (Trouble::Hurt, _) => {
                if self.trail_check(Skill::Healing, hard, events) {
                    say(events, &t.hurt.pass);
                    self.hand_some(ItemKind::Torch, 1, events);
                    self.change_mood(1);
                    self.told_on_the_way(events);
                } else {
                    say(events, &t.hurt.fail);
                }
            }
            (Trouble::Peddler, "torches") => {
                self.buy_by_the_way(ItemKind::Torch, r.torches, events);
            }
            (Trouble::Peddler, "bandages") => {
                self.buy_by_the_way(ItemKind::Bandage, r.bandages, events);
            }
            (Trouble::Peddler, _) => {
                if self.trail_check(Skill::Bargain, hard, events) {
                    say(events, &t.peddler.pass);
                    match self.hear_of_place() {
                        Some(line) => say(events, line),
                        None => {
                            self.hand_some(ItemKind::Rations, 1, events);
                        }
                    }
                } else {
                    say(events, &t.peddler.fail);
                }
            }
            (Trouble::Procession, "kneel") => {
                if self.trail_check(Skill::Lore, hard, events) {
                    say(events, &ends["knelt"]);
                    let p = self.player_mut();
                    p.dread = (p.dread - 2).max(0);
                } else {
                    say(events, &ends["unknelt"]);
                    self.add_dread(1, events);
                }
            }
            (Trouble::Procession, "behind") => {
                *turns += r.behind;
                if self.trail_check(Skill::Stealth, hard, events) {
                    say(events, &t.procession.pass);
                    match self.hear_of_place() {
                        Some(line) => say(events, line),
                        None => {
                            let silver =
                                self.play_rng.range(1, 6) as u32 * crate::country::map().drowned;
                            say(
                                events,
                                &ends["left"].replace("{silver}", &silver.to_string()),
                            );
                            self.earn(silver * 10, events);
                        }
                    }
                } else {
                    say(events, &t.procession.fail);
                    self.add_dread(r.dead_dread + 1, events);
                }
            }
            (Trouble::Procession, _) => {
                if self.trail_check(Skill::Guts, hard, events) {
                    say(events, &ends["gone_by"]);
                } else {
                    say(events, &ends["counted"]);
                    self.add_dread(r.dead_dread, events);
                }
            }
            (Trouble::Fire, "spy") => {
                if self.trail_check(Skill::Stealth, hard, events) {
                    say(events, &ends["buried"]);
                    let silver = self.play_rng.range(2, 6) as u32 * r.robbed;
                    say(
                        events,
                        &ends["dug_up"].replace("{silver}", &silver.to_string()),
                    );
                    self.earn(silver * 10, events);
                } else {
                    say(events, &ends["slung"]);
                    self.last_harm = "a stone out of the dark".into();
                    self.add_wound(Location::Head, Severity::Light, events);
                }
            }
            (Trouble::Fire, _) => {
                *turns += r.fireside;
                let warm = self.trail_check(Skill::Empathy, hard, events);
                let most = self.player().stamina_max();
                self.player_mut().stamina = most;
                if warm {
                    say(events, &t.fire.pass);
                    let p = self.player_mut();
                    p.dread = (p.dread - 2).max(0);
                    self.told_on_the_way(events);
                } else {
                    say(events, &t.fire.fail);
                }
            }
            (Trouble::Shepherd, _) => {
                if self.trail_check(Skill::Detection, hard, events) {
                    say(events, &t.shepherd.pass);
                    self.hand_some(ItemKind::Fleece, 1, events);
                    self.village_thinks(1, events);
                } else {
                    *turns += r.ewe;
                    say(
                        events,
                        &t.shepherd.fail.replace("{duration}", &duration(r.ewe)),
                    );
                }
            }
            (Trouble::Stags, "wait") => {
                *turns += r.stags;
                say(
                    events,
                    &ends["waited"].replace("{duration}", &duration(r.stags)),
                );
            }
            (Trouble::Stags, _) => {
                if self.trail_check(Skill::Stealth, hard, events) {
                    say(events, &t.stags.pass);
                    self.change_mood(1);
                } else {
                    say(events, &t.stags.fail);
                    self.last_harm = "a stag".into();
                    self.add_wound(Location::Body, Severity::Light, events);
                }
            }
            (Trouble::Gatherer, _) => {
                if self.trail_check(Skill::Healing, hard, events) {
                    say(events, &t.gatherer.pass);
                    self.hand_some(ItemKind::Bandage, 1, events);
                    self.hand_some(ItemKind::BogHerbs, 1, events);
                    self.told_on_the_way(events);
                } else {
                    say(events, &t.gatherer.fail);
                }
            }
            (Trouble::Burners, _) => {
                if self.trail_check(Skill::Empathy, hard, events) {
                    say(events, &t.burners.pass);
                    self.hand_some(ItemKind::Firewood, 2, events);
                    let p = self.player_mut();
                    p.dread = (p.dread - 1).max(0);
                    self.told_on_the_way(events);
                } else {
                    say(events, &t.burners.fail);
                }
            }
            (Trouble::Drover, _) => {
                if self.trail_check(Skill::Might, hard, events) {
                    let silver = r.drover;
                    say(
                        events,
                        &t.drover.pass.replace("{silver}", &silver.to_string()),
                    );
                    self.earn(silver * 10, events);
                    self.told_on_the_way(events);
                } else {
                    say(events, &t.drover.fail);
                    self.last_harm = "a drover's ox".into();
                    self.add_wound(Location::Body, Severity::Light, events);
                }
            }
            (Trouble::Fisher, _) => {
                if self.trail_check(Skill::Lore, hard, events) {
                    say(events, &t.fisher.pass);
                    self.hand_some(ItemKind::RawFish, 2, events);
                } else {
                    say(events, &t.fisher.fail);
                }
            }
            (Trouble::Pack, "meat") => {
                self.drop_meat_for_wolves();
                say(events, &ends["meat"]);
            }
            (Trouble::Pack, how) => {
                // Wolves think twice about a flame.
                let torch = how == "torch";
                let (skill, hard) = if torch {
                    (Skill::Guts, Difficulty::Easy)
                } else {
                    (Skill::Guts, hard)
                };
                if self.trail_check(skill, hard, events) {
                    say(events, if torch { &ends["torch"] } else { &t.pack.pass });
                } else {
                    say(events, &t.pack.fail);
                    self.last_harm = "wolves on the trail".into();
                    self.add_wound(Location::Legs, Severity::Light, events);
                }
            }
            (Trouble::Fellow, _) => {
                if self.trail_check(Skill::Empathy, hard, events) {
                    say(events, &t.fellow.pass);
                    self.hand(Find::plain(ItemKind::Rations), events);
                    self.told_on_the_way(events);
                } else {
                    say(events, &t.fellow.fail);
                }
            }
            (Trouble::Dogs, "ration") => {
                let ration = self
                    .carried_items()
                    .into_iter()
                    .find(|i| self.item(*i).kind == ItemKind::Rations);
                if let Some(ration) = ration {
                    self.use_up(ration);
                    say(events, &ends["ration"]);
                }
            }
            (Trouble::Dogs, _) => {
                if self.trail_check(Skill::Dodge, hard, events) {
                    say(events, &t.dogs.pass);
                } else {
                    say(events, &t.dogs.fail);
                    self.last_harm = "dogs on the trail".into();
                    self.add_wound(Location::Legs, Severity::Light, events);
                }
            }
            (Trouble::Dead, how) => {
                let (skill, line) = if how == "round" {
                    (Skill::Stealth, &ends["round"])
                } else {
                    (Skill::Guts, &t.dead.pass)
                };
                if self.trail_check(skill, hard, events) {
                    say(events, line);
                    return;
                }
                self.add_dread(r.dead_dread, events);
                if self.trail_check(Skill::Dodge, hard, events) {
                    say(events, &t.dead.fled);
                } else {
                    say(events, &t.dead.fail);
                    self.last_harm = format!("a {} on the trail", ActorKind::BoneWalker.name());
                    self.add_wound(Location::Body, Severity::Light, events);
                }
            }
            (Trouble::CorpseLight, "follow") => {
                let m = crate::country::map();
                *turns += m.followed;
                if self.trail_check(Skill::Detection, hard, events) {
                    let silver = self.play_rng.range(1, 6) as u32 * m.drowned;
                    say(
                        events,
                        &ends["drowned"].replace("{silver}", &silver.to_string()),
                    );
                    self.earn(silver * 10, events);
                } else {
                    say(events, &ends["sunk"]);
                    self.add_dread(r.light_dread + 1, events);
                }
            }
            (Trouble::CorpseLight, _) => {
                if self.trail_check(Skill::Guts, hard, events) {
                    say(events, &t.light.pass);
                } else {
                    say(events, &t.light.fail);
                    self.add_dread(r.light_dread, events);
                }
            }
        }
    }

    /// What weighs on a check on the way: wounds, and fog.
    pub(crate) fn trail_modifiers(&self) -> Vec<Modifier> {
        let mut modifiers = Vec::new();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new("wounds", -hurt));
        }
        if self.weather() == Weather::Fog {
            modifiers.push(Modifier::new("fog", rules().fog_trail));
        }
        modifiers.extend(self.seat_modifier());
        modifiers
    }

    /// A check on the trail: the looter's wounds count, and so does fog.
    fn trail_check(
        &mut self,
        skill: Skill,
        difficulty: Difficulty,
        events: &mut Vec<Event>,
    ) -> bool {
        let character = self.player().character.clone();
        let modifiers = self.trail_modifiers();
        let result = check::check(&mut self.play_rng, &character, skill, difficulty, modifiers);
        let ok = result.success;
        events.push(Event::Check(result));
        ok
    }

    /// Whether it is night on the field's surface where the looter is.
    pub(crate) fn surface_night(&self) -> bool {
        let here = self.player().pos;
        here.level == crate::field::SURFACE
            && !self.at_camp()
            && light::day_phase(self.turn()) == DayPhase::Night
    }

    /// The surface's check after dark: rarer than below, and harder.
    pub(crate) fn night_check(&mut self, events: &mut Vec<Event>) {
        if self.no_wandering {
            return;
        }
        let level = self.player().pos.level;
        let chance =
            (rules().night_base + self.alarm_x100[level] / 200).min(crate::wander::CHANCE_CEILING);
        let chance = if self.after_is(crate::after::After::QuietMoor) {
            (chance * crate::story::rules().after.quiet_wander / 100).max(1)
        } else {
            chance
        };
        if self.play_rng.range(1, 100) as u32 > chance {
            return;
        }
        self.alarm_x100[level] /= 2;
        let roll = self.play_rng.range(1, 100);
        let (kind, count) = match roll {
            1..=30 => {
                let kind = if self.play_rng.range(1, 6) <= 4 {
                    ActorKind::BoneWalker
                } else {
                    ActorKind::Shambler
                };
                (Some(kind), self.play_rng.range(1, 2) as u32)
            }
            31..=45 => (Some(ActorKind::Ghoul), 2),
            46..=60 => {
                self.night_gang(events);
                return;
            }
            61..=75 => {
                if !self.whisperer_comes(None, events) {
                    self.night_sign(events);
                }
                return;
            }
            _ => (None, 0),
        };
        let mut came = None;
        if let Some(kind) = kind {
            for _ in 0..count {
                if let Some(id) = self.arrive(kind) {
                    came = came.or(Some(self.actor(id).pos));
                }
            }
        }
        match came {
            Some(at) => self.forewarned(at, events),
            None => self.night_sign(events),
        }
    }

    /// A gang about the barrows by night, if there is not one already.
    fn night_gang(&mut self, events: &mut Vec<Event>) {
        let level = self.player().pos.level;
        let busy = self
            .gangs
            .iter()
            .enumerate()
            .any(|(g, gang)| gang.home.level == level && !self.gang_alive(g).is_empty());
        let leader = if busy {
            None
        } else {
            self.arrive(ActorKind::RivalLooter)
        };
        let Some(leader) = leader else {
            self.night_sign(events);
            return;
        };
        let (few, many) = ActorKind::RivalLooter.stats().map_or((2, 4), |s| s.group);
        let size = self.play_rng.range(few as i32, many as i32) as u32;
        let at = self.actor(leader).pos;
        self.actors[leader.0 as usize].alive = false;
        if self.spawn_gang(at, size).is_none() {
            self.night_sign(events);
        } else {
            self.forewarned(at, events);
        }
    }

    fn night_sign(&mut self, events: &mut Vec<Event>) {
        // The moor's own signs, or one of what only the night has.
        if self.play_rng.percent(50) {
            return self.sign(events);
        }
        let signs = &words().night_signs;
        let line = &signs[self.play_rng.below_incl(signs.len() as u32 - 1) as usize];
        events.push(Event::Message(line.clone()));
    }

    /// How many steps off something that wanders in may start, nearest
    /// and farthest: in fog it comes out of the murk close by.
    pub(crate) fn arrive_band(&self) -> (u32, u32) {
        if self.weather_at(self.player().pos, Weather::Fog) {
            let r = rules();
            (r.fog_close, r.fog_sight as u32 + 2)
        } else {
            (crate::wander::ARRIVE_MIN, crate::wander::ARRIVE_MAX)
        }
    }
}

impl World {
    /// Moves the clock, for the test scripts: to mid-morning of the next
    /// day of a weather, or on to the night of the day. The larder is
    /// told the days were eaten.
    pub(crate) fn qa_clock_to(&mut self, turn: u64) {
        self.time = self.time.max(turn * crate::schedule::TURN);
        let now = self.time;
        for actor in self.actors.iter_mut() {
            actor.next_time = actor.next_time.max(now);
        }
        let today = self.today();
        self.larder.reckoned = Some(today);
        self.larder.ate = Some(today);
        self.larder.drank = Some(today);
    }

    /// The road and the weather, for the test scripts. "clear", "rain",
    /// "fog" or "wind": the next such morning; "night": that night, and
    /// forty of the surface's night checks; "trail N": the Nth trouble of
    /// the trail met by day; "out": from the camp to the trailhead.
    pub fn qa_road(&mut self, what: &str) -> Vec<Event> {
        let mut events = Vec::new();
        let whole = light::DAY_TURNS + light::NIGHT_TURNS;
        let weather = [Weather::Clear, Weather::Rain, Weather::Fog, Weather::Wind]
            .into_iter()
            .find(|w| w.name() == what);
        if let Some(weather) = weather {
            let day = (self.today() + 1..)
                .find(|d| self.weather_on(*d) == weather)
                .expect("such a day");
            self.qa_clock_to(day * whole + 200);
            self.dawn_weather(&mut events);
            return events;
        }
        if what == "night" {
            self.qa_clock_to(self.today() * whole + light::DAY_TURNS + 100);
            let quiet = std::mem::replace(&mut self.no_wandering, false);
            for _ in 0..40 {
                self.night_check(&mut events);
            }
            self.no_wandering = quiet;
            return events;
        }
        if what == "out" {
            if let Some(trailhead) = self.camp.trailhead.filter(|_| self.at_camp()) {
                self.player_mut().pos = trailhead;
            }
            return events;
        }
        if let Some(n) = what
            .strip_prefix("trail ")
            .and_then(|n| n.parse::<i32>().ok())
        {
            let mut turns = 300;
            self.meet_on_trail(
                Trouble::from_d6(n.clamp(1, 6), false),
                false,
                &mut turns,
                &mut events,
            );
        }
        events
    }

    /// How the road and the sky stand, for the test scripts.
    pub fn road_line(&self) -> String {
        let here = self.player().pos;
        format!(
            "weather {} here {} sight {} day {} night {} living {}",
            self.weather().name(),
            self.weather_here().map_or("none", |w| w.name()),
            self.sight_reach(here.level),
            self.today(),
            self.surface_night(),
            self.actors()
                .filter(|(id, a)| *id != crate::actor::ActorId::PLAYER
                    && a.alive
                    && a.pos.level == here.level)
                .count(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background::Background;
    use crate::region::Region;

    fn world(seed: u64) -> World {
        let mut w = World::new_practice(seed, "Tester", Background::Thief.character(), None);
        w.region = Some(Region::new(seed));
        w
    }

    #[test]
    fn the_words_and_numbers_load() {
        assert_eq!(rules().fog_sight, 6);
        assert!(!words().night_signs.is_empty());
        assert_eq!(Weather::Fog.name(), "fog");
    }

    #[test]
    fn the_clock_turns_over_at_dawn_and_names_both_sides_of_every_change() {
        let day = light::DAY_TURNS + light::NIGHT_TURNS;
        let names = [
            "Early morning",
            "Morning",
            "Late morning",
            "Midday",
            "Afternoon",
            "Late afternoon",
            "Dusk",
            "Evening",
            "Night",
            "Midnight",
            "Late night",
            "Before dawn",
        ];
        let mut previous = "Before dawn";
        for (start, name) in rules().period_starts.into_iter().zip(names) {
            assert_eq!(time_of_day(day + start - 1), previous);
            assert_eq!(time_of_day(day + start), name);
            previous = name;
        }
        assert_eq!(clock(0), "Day 1 · Early morning");
        assert_eq!(clock(light::DAY_TURNS / 2), "Day 1 · Midday");
        assert_eq!(clock(light::DAY_TURNS), "Day 1 · Evening");
        assert_eq!(clock(day - 1), "Day 1 · Before dawn");
        assert_eq!(clock(day), "Day 2 · Early morning");
        assert_eq!(duration(300), "50 min");
        assert_eq!(duration(360), "1 hr");
        assert_eq!(duration(3000), "8 hr 20 min");
        assert_eq!(duration(75), "13 min");
    }

    #[test]
    fn the_weather_is_clear_half_the_days_and_the_first_day_always() {
        let w = world(3);
        assert_eq!(w.weather_on(0), Weather::Clear);
        let days = 3000;
        let mut seen = [0u32; 4];
        for day in 1..=days {
            seen[w.weather_on(day) as usize] += 1;
        }
        // Clear 3 in 6, the rest 1 in 6 each, within a few percent.
        let share = |n: u32| n * 600 / days as u32;
        assert!((280..=320).contains(&share(seen[0])), "{seen:?}");
        for n in &seen[1..] {
            assert!((85..=115).contains(&share(*n)), "{seen:?}");
        }
        // The same day is the same weather, whatever field is in hand.
        assert_eq!(world(3).weather_on(17), w.weather_on(17));
    }

    #[test]
    fn every_trail_trouble_settles() {
        for (n, trouble) in [
            Trouble::Footpads,
            Trouble::Lost,
            Trouble::Fellow,
            Trouble::Dogs,
            Trouble::Dropped,
            Trouble::Dead,
            Trouble::CorpseLight,
        ]
        .into_iter()
        .enumerate()
        {
            for seed in 0..12 {
                let mut w = world(seed + 100 * n as u64);
                w.start_at_camp(30);
                let (purse, mut turns) = (w.purse(), 300);
                let mut events = Vec::new();
                w.meet_on_trail(trouble, seed % 2 == 0, &mut turns, &mut events);
                assert!(!events.is_empty(), "{trouble:?}");
                for e in &events {
                    if let Event::Message(m) = e {
                        assert!(!m.contains('{'), "{m}");
                    }
                }
                match trouble {
                    Trouble::Dropped => assert!(w.purse() > purse),
                    Trouble::Lost => assert!(turns >= 300),
                    Trouble::Footpads => assert!(
                        w.purse() <= purse
                            && (w.purse() < purse
                                || events
                                    .iter()
                                    .any(|e| matches!(e, Event::Check(c) if c.success))
                                || !w.player().health.wounds.is_empty())
                    ),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn the_trail_meets_more_by_night_than_by_day() {
        let count = |start: u64| {
            (0..600)
                .filter(|seed| {
                    let mut w = world(*seed);
                    w.no_wandering = false;
                    w.time = start * crate::schedule::TURN;
                    let mut turns = 300;
                    let mut events = Vec::new();
                    w.trail_trouble(&mut turns, &mut events);
                    !events.is_empty()
                })
                .count()
        };
        let (day, night) = (count(10), count(light::DAY_TURNS + 100));
        // One in six by day, two in six by night.
        assert!((70..=130).contains(&day), "{day} by day");
        assert!((160..=240).contains(&night), "{night} by night");
    }

    /// A field with its surface, the looter on it.
    fn field(seed: u64) -> World {
        let w = crate::field::generate(seed, &crate::field::FieldParams::default());
        assert_eq!(w.player().pos.level, crate::field::SURFACE);
        w
    }

    fn day_of(w: &World, weather: Weather) -> u64 {
        (1..)
            .find(|d| w.weather_on(*d) == weather)
            .expect("such a day")
    }

    fn on_weather(w: &mut World, weather: Weather) {
        let day = day_of(w, weather);
        on_day(w, day);
    }

    /// Mid-morning of a day.
    fn on_day(w: &mut World, day: u64) {
        let whole = light::DAY_TURNS + light::NIGHT_TURNS;
        w.time = (day * whole + 200) * crate::schedule::TURN;
        let now = w.time;
        for actor in w.actors.iter_mut() {
            actor.next_time = now;
        }
    }

    #[test]
    fn fog_shuts_the_open_sky_in_and_hides_the_hills() {
        let mut w = field(3);
        let here = w.player().pos;
        on_weather(&mut w, Weather::Clear);
        w.refresh_sight();
        let far = |w: &World| {
            let level = &w.levels[here.level];
            (0..level.width)
                .flat_map(|x| (0..level.height).map(move |y| GridPos::new(here.level, x, y)))
                .filter(|p| w.is_visible(*p))
                .map(|p| p.distance(here))
                .max()
                .unwrap_or(0)
        };
        assert!(far(&w) > 10, "a clear morning sees far: {}", far(&w));
        on_weather(&mut w, Weather::Fog);
        w.refresh_sight();
        assert_eq!(w.weather_here(), Some(Weather::Fog));
        assert!(far(&w) <= rules().fog_sight as u32 + 1, "{}", far(&w));
        assert_eq!(w.sight_reach(crate::field::CRYPTS), light::SIGHT_RADIUS);
    }

    #[test]
    fn rain_muffles_wind_carries_and_neither_reaches_under_the_earth() {
        let mut w = field(4);
        let top = w.player().pos;
        let under = GridPos::new(crate::field::CRYPTS, top.x, top.y);
        on_weather(&mut w, Weather::Rain);
        assert_eq!(w.weather_noise(top), -1);
        assert_eq!(w.weather_noise(under), 0);
        on_weather(&mut w, Weather::Wind);
        assert_eq!(w.weather_noise(top), 1);
        assert_eq!(w.weather_noise(under), 0);
        on_weather(&mut w, Weather::Clear);
        assert_eq!(w.weather_noise(top), 0);
    }

    #[test]
    fn rain_makes_mud_of_digging_and_wind_eats_a_torch() {
        let mut w = field(5);
        let at = w.player().pos.offset(1, 0);
        let rubble = w.spawn_structure(crate::entity::StructureKind::Rubble, at);
        let clear = day_of(&w, Weather::Clear);
        on_day(&mut w, clear);
        let dry = w.task_base_turns(crate::task::Job::ClearRubble, rubble);
        on_weather(&mut w, Weather::Rain);
        let wet = w.task_base_turns(crate::task::Job::ClearRubble, rubble);
        assert_eq!(wet, dry * 3 / 2);

        let here = w.player().pos;
        let torch = w
            .spawn_item(ItemKind::Torch, crate::entity::ItemLocation::Ground(here))
            .expect("a torch");
        let burn = |w: &mut World, day: u64| {
            on_day(w, day);
            w.items[torch.0 as usize].lit = true;
            w.items[torch.0 as usize].fuel = 1000;
            w.burn_carry = 0;
            w.burn(w.time, w.time + 100 * crate::schedule::TURN);
            1000 - w.item(torch).fuel
        };
        assert_eq!(burn(&mut w, clear), 100);
        let windy = day_of(&w, Weather::Wind);
        assert_eq!(burn(&mut w, windy), 200);
    }

    #[test]
    fn the_shallows_drag_on_a_day_of_rain() {
        let step = |weather: Weather| {
            let mut w = field(2);
            let crypts = crate::field::CRYPTS;
            let (here, to) = {
                let level = &w.levels[crypts];
                (1..level.height - 1)
                    .flat_map(|y| (1..level.width - 2).map(move |x| (x, y)))
                    .map(|(x, y)| (GridPos::new(crypts, x, y), GridPos::new(crypts, x + 1, y)))
                    .find(|(a, b)| w.is_passable(*a) && w.is_passable(*b))
                    .expect("two floors side by side")
            };
            w.player_mut().pos = here;
            for actor in w.actors.iter_mut().skip(1) {
                actor.alive = false;
            }
            w.levels[here.level].set_tile(to.x, to.y, Tile::Water { deep: false });
            let day = day_of(&w, weather);
            on_day(&mut w, day);
            let before = w.time;
            let events = w.perform(crate::action::Action::Move(crate::geom::Dir8::E));
            assert_eq!(w.player().pos, to, "{events:?}");
            w.time - before
        };
        let (dry, wet) = (step(Weather::Clear), step(Weather::Rain));
        assert!(wet > dry * 3 / 2, "{dry} then {wet}");
    }

    #[test]
    fn the_barrows_by_night_send_something_and_by_day_nothing() {
        let run = |night: bool| {
            let mut w = field(6);
            w.no_wandering = false;
            let whole = light::DAY_TURNS + light::NIGHT_TURNS;
            let at = if night { light::DAY_TURNS + 500 } else { 200 };
            w.time = (whole + at) * crate::schedule::TURN;
            let actors = w.actors().filter(|(_, a)| a.alive).count();
            let mut events = Vec::new();
            for _ in 0..100 {
                w.raise_alarm(crate::wander::CHECK_EVERY, &mut events);
            }
            let came = w.actors().filter(|(_, a)| a.alive).count() > actors;
            let told = events.iter().any(|e| matches!(e, Event::Message(_)));
            (came, told)
        };
        assert!(run(true).0, "a hundred checks by night and nothing");
        let (came, told) = run(false);
        assert!(!came, "nothing comes over the barrows by day");
        assert!(told, "but the field gives a sign now and then");
    }

    #[test]
    fn the_dawn_tells_the_day_s_weather() {
        let mut w = field(7);
        let mut events = Vec::new();
        w.provisions_turn(&mut events);
        let whole = light::DAY_TURNS + light::NIGHT_TURNS;
        w.time += whole * crate::schedule::TURN;
        let mut events = Vec::new();
        w.provisions_turn(&mut events);
        let lines = &words().dawn;
        let lines = match w.weather() {
            Weather::Clear => &lines.clear,
            Weather::Rain => &lines.rain,
            Weather::Fog => &lines.fog,
            Weather::Wind => &lines.wind,
        };
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if lines.contains(m))));
    }
}
