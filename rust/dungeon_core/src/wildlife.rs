//! The wild animals: deer, rabbits, foxes and boar in every wood of the
//! country and on the land beside one, elk, grouse and duck where the ground
//! suits them, and here and there a pack of wolves or a bear.
//!
//! A hexagon has the same herds for as long as the game lasts. They are set
//! down out of sight when a looter comes onto it, and once a day after that
//! the gaps are filled: what ran over the edge is back the next morning, what
//! was killed after some days. The numbers are in `data/wildlife.ron`.
//!
//! Most of them only ever run. They are no danger, nobody walking or
//! working is stopped by the sight of one, and whatever would set a creature
//! of the barrows on the looter sends them off instead ([`World::spook`]).
//! A boar and a bear warn, and then they charge. Wolves keep away by day; by
//! night they follow, and come in where there is no fire. The hunt itself is
//! that of any other creature (`ai.rs`). What they leave on the ground is in
//! `tracks.rs`.
//!
//! None of what they do of themselves touches the dice of play: each goes by
//! a stream of its own, as the bogwalkers do.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::{Actor, ActorId, ActorKind};
use crate::ai::{State, UNNOTICED_TURNS};
use crate::check::{self, Difficulty, Modifier};
use crate::country::{map, Hex};
use crate::entity::{ItemId, ItemKind, StructureId, StructureKind};
use crate::field::{stage_rng, SURFACE};
use crate::geom::{Dir8, GridPos};
use crate::ground;
use crate::loot::Find;
use crate::noise::Sound;
use crate::rng::Rng;
use crate::rules::Skill;
use crate::schedule::TURN;
use crate::tile::Tile;
use crate::world::{Event, World};

type Herds = Vec<(ActorKind, u32)>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    woods: Vec<(String, Herds)>,
    beside: Herds,
    further: Herds,
    grounds: Vec<(String, Herds)>,
    rare: Vec<(ActorKind, u32, Vec<String>)>,
    clear: u32,
    startle: i32,
    shine: u32,
    herd: u32,
    bleats: u32,
    sheep: i8,
    settle: u64,
    ways: Vec<Way>,
    stands: Vec<Stand>,
    wolf: Wolf,
    fox: Fox,
    butcher: Difficulty,
    knife: i32,
    keeps: u64,
    sickens: u32,
    trails: Trails,
}

/// The prints a herd has left behind it, in tiles and turns.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Trails {
    pub long: (u32, u32),
    pub ago: (u32, u32),
    pub keep: u64,
}

/// How one kind of animal lives, and what is to be had from it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Way {
    pub kind: ActorKind,
    pub shy: u32,
    pub alert: i32,
    pub run: u32,
    pub stray: u32,
    pub back: u64,
    pub meat: u32,
    pub hide: ItemKind,
    pub turns: u32,
    /// Which of the prints of `surface/tracks.png` it leaves.
    #[serde(default)]
    pub print: Option<u8>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stand {
    kind: ActorKind,
    near: u32,
    patience: u64,
    chase: u32,
    run_up: usize,
    attack: i32,
    damage: i32,
}

/// How a pack goes about it by night.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wolf {
    ring: u32,
    patience: u64,
    chase: u32,
    fire: u32,
    light: u32,
    gives_up: u64,
    rests: u64,
    to_a_sleeper: u32,
    hunts: u32,
    feared: u32,
    wary: u32,
    fed: u64,
    thanks: i8,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fox {
    hunts: u32,
    feared: u32,
    wary: u32,
    fed: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    flight: Vec<(ActorKind, String, String)>,
    unaware: Vec<(ActorKind, String)>,
    stands: Vec<(ActorKind, String, String, String)>,
    charge: String,
    wolves_come: String,
    wolves_wait: String,
    wolves_close: String,
    wolves_go: String,
    wolves_to_a_sleeper: String,
    fox_kills: String,
    wolves_kill: (String, String),
    wolf_dead: String,
    marked: String,
    no_edge: String,
    out_of_reach: String,
    taken: String,
    spoiled: String,
    wasted: String,
    eat_raw: String,
    eat_raw_note: String,
    ate_raw: String,
    sick: String,
    eat_roast: String,
    eat_roast_note: String,
    ate_roast: String,
    dawn_roast: String,
    dawn_raw: String,
    eaten: String,
    turned: String,
    carcass: Vec<(Carcass, String, String)>,
    tracks: TrackWords,
}

/// What prints say: what made them, which way it went, and how long ago.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TrackWords {
    pub line: String,
    pub of: Vec<(ActorKind, String)>,
    pub fresh: String,
    pub hours: String,
    pub half_a_day: String,
    pub old: String,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let r: Rules =
        ron::from_str(include_str!("../../../data/wildlife.ron")).expect("data/wildlife.ron");
    for kind in ActorKind::WILD {
        assert!(
            r.ways.iter().any(|w| w.kind == kind),
            "data/wildlife.ron: no way of life for {kind:?}"
        );
    }
    assert!(r.clear > crate::light::SIGHT_RADIUS as u32);
    r
});

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/wildlife.ron")).expect("data/text/wildlife.ron")
});

pub(crate) fn trails() -> &'static Trails {
    &RULES.trails
}

pub(crate) fn track_words() -> &'static TrackWords {
    &WORDS.tracks
}

/// A dead animal on the ground, until somebody has butchered it or the
/// crows and the foxes have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Carcass {
    Stag,
    Hind,
    Rabbit,
    Fox,
    Boar,
    Wolf,
    Bear,
    Elk,
    Grouse,
    Duck,
    Sheep,
}

impl Carcass {
    pub const ALL: [Carcass; 11] = [
        Self::Stag,
        Self::Hind,
        Self::Rabbit,
        Self::Fox,
        Self::Boar,
        Self::Wolf,
        Self::Bear,
        Self::Elk,
        Self::Grouse,
        Self::Duck,
        Self::Sheep,
    ];

    fn kind(self) -> ActorKind {
        match self {
            Self::Stag | Self::Hind => ActorKind::Deer,
            Self::Rabbit => ActorKind::Rabbit,
            Self::Fox => ActorKind::Fox,
            Self::Boar => ActorKind::Boar,
            Self::Wolf => ActorKind::Wolf,
            Self::Bear => ActorKind::Bear,
            Self::Elk => ActorKind::Elk,
            Self::Grouse => ActorKind::Grouse,
            Self::Duck => ActorKind::Duck,
            Self::Sheep => ActorKind::Sheep,
        }
    }

    fn words(self) -> &'static (Carcass, String, String) {
        WORDS
            .carcass
            .iter()
            .find(|c| c.0 == self)
            .expect("every carcass has its words")
    }

    pub fn name(self) -> &'static str {
        &self.words().1
    }

    pub fn examine(self) -> &'static str {
        &self.words().2
    }
}

/// The herds of the ground in hand: the day they were last made up, and
/// what has been killed of them since, with the day.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wildlife {
    stocked: Option<u64>,
    killed: Vec<(ActorKind, u64)>,
}

impl ActorKind {
    /// The wild animals, which live by the rules of this module, and the
    /// sheep, which belong to somebody and do so all the same.
    pub const WILD: [ActorKind; 10] = [
        Self::Deer,
        Self::Rabbit,
        Self::Fox,
        Self::Boar,
        Self::Wolf,
        Self::Bear,
        Self::Elk,
        Self::Grouse,
        Self::Duck,
        Self::Sheep,
    ];

    /// How an animal of the woods lives. None for anything else.
    pub fn way(self) -> Option<&'static Way> {
        // Asked of every creature every turn.
        if !Self::WILD.contains(&self) {
            return None;
        }
        RULES.ways.iter().find(|w| w.kind == self)
    }

    /// An animal that runs from everyone and hurts nobody.
    pub fn is_shy(self) -> bool {
        !matches!(self, Self::Boar | Self::Wolf | Self::Bear) && Self::WILD.contains(&self)
    }
}

/// Whether a hexagon is woodland.
fn wooded(h: Hex) -> bool {
    let key = &map().ground(h).key;
    RULES.woods.iter().any(|(ground, _)| ground == key)
}

/// How many herds of each kind a hexagon has: those of its wood or of the
/// woods beside it, and those that suit its ground wherever it lies.
pub fn herds(h: Hex) -> Vec<(ActorKind, u32)> {
    fn add(herds: &mut Herds, more: &Herds, times: u32) {
        for (kind, n) in more {
            match herds.iter_mut().find(|(k, _)| k == kind) {
                Some((_, all)) => *all += n * times,
                None => herds.push((*kind, n * times)),
            }
        }
    }
    let key = &map().ground(h).key;
    let mut herds = Vec::new();
    if let Some((_, own)) = RULES.woods.iter().find(|(ground, _)| ground == key) {
        herds.clone_from(own);
    } else {
        let near = map().beside(h).iter().filter(|n| wooded(**n)).count() as u32;
        if near > 0 {
            herds.clone_from(&RULES.beside);
            add(&mut herds, &RULES.further, near - 1);
        }
    }
    for (_, own) in RULES.grounds.iter().filter(|(ground, _)| ground == key) {
        add(&mut herds, own, 1);
    }
    herds
}

/// The wolves and the bear, if this is where they live in this game.
pub fn prowlers(seed: u64, h: Hex) -> Vec<ActorKind> {
    let key = &map().ground(h).key;
    let mut rng = stage_rng(
        seed ^ (h as u64 + 1).wrapping_mul(0xC2B2_AE3D_27D4_EB4F),
        "prowlers",
    );
    RULES
        .rare
        .iter()
        .filter(|(_, share, _)| rng.percent(*share))
        .filter(|(_, _, grounds)| grounds.contains(key))
        .map(|(kind, _, _)| *kind)
        .collect()
}

/// The herds of a hexagon, each with its size: the same for as long as the
/// game lasts.
fn roll_call(seed: u64, h: Hex) -> Vec<(ActorKind, u32)> {
    let mut rng = stage_rng(
        seed ^ (h as u64 + 1).wrapping_mul(0xA24B_AED4_963E_E407),
        "wild herds",
    );
    let mut all = Vec::new();
    let few = prowlers(seed, h).into_iter().map(|kind| (kind, 1));
    for (kind, n) in herds(h).into_iter().chain(few) {
        let (least, most) = kind.stats().map_or((1, 1), |s| s.group);
        for _ in 0..n {
            all.push((kind, rng.range(least as i32, most as i32) as u32));
        }
    }
    all
}

/// How a kind that does not run stands its ground.
fn stand(kind: ActorKind) -> Option<&'static Stand> {
    RULES.stands.iter().find(|s| s.kind == kind)
}

/// Its warning, its leaving off, and its charge.
fn stand_words(kind: ActorKind) -> &'static (ActorKind, String, String, String) {
    WORDS
        .stands
        .iter()
        .find(|s| s.0 == kind)
        .expect("whatever stands its ground has its words")
}

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

impl World {
    fn wild_seed(&self) -> u64 {
        self.region
            .as_ref()
            .map_or_else(|| self.rng.clone().next_u64(), |r| r.seed)
    }

    /// A stream for what one animal does this turn.
    fn whim(&self, id: ActorId) -> Rng {
        stage_rng(
            self.wild_seed() ^ (u64::from(id.0) << 40) ^ self.time,
            "wild whims",
        )
    }

    /// Whether the looter is where the animals of this ground can be met.
    fn among_the_wild(&self) -> bool {
        self.hexagon().is_some()
            && self.over.is_none()
            && self.country.at.is_none()
            && self.player().pos.level == SURFACE
    }

    /// After every action, and on coming onto the ground: the herds are
    /// made up once a day, and what has lain since yesterday is gone.
    pub(crate) fn wildlife_turn(&mut self) {
        let Some(h) = self.hexagon().filter(|_| self.among_the_wild()) else {
            return;
        };
        let today = self.today();
        if self.wildlife.stocked == Some(today) {
            return;
        }
        self.wildlife.stocked = Some(today);
        self.prints_fade();
        self.snares_by_morning(h, today);
        self.wildlife
            .killed
            .retain(|(kind, day)| kind.way().is_some_and(|w| today < day + w.back));
        let old: Vec<StructureId> = self
            .structures()
            .filter(|(_, s)| {
                matches!(s.kind, StructureKind::Carcass(_))
                    && !s.gone
                    && u64::from(s.base_turns) < today
                    && !self.is_visible(s.pos)
            })
            .map(|(id, _)| id)
            .collect();
        for id in old {
            self.remove_structure(id);
        }
        let seed = self.wild_seed();
        let mut rng = stage_rng(
            seed ^ (h as u64 + 1).wrapping_mul(0x9FB2_1C65_1E98_DF25) ^ (today << 48),
            "wild places",
        );
        let all = roll_call(seed, h);
        for kind in ActorKind::WILD {
            let whole: u32 = all.iter().filter(|(k, _)| *k == kind).map(|(_, n)| n).sum();
            let here = self
                .actors
                .iter()
                .filter(|a| a.alive && a.kind == kind)
                .count();
            let killed = self.wildlife.killed.iter().filter(|(k, _)| *k == kind);
            let mut short = whole.saturating_sub((here + killed.count()) as u32);
            for (_, n) in all.iter().filter(|(k, _)| *k == kind) {
                let n = short.min(*n);
                if n == 0 {
                    break;
                }
                short -= n;
                if let Some(at) = self.wild_site(h, kind, &mut rng) {
                    self.set_down_herd(kind, n, at, &mut rng);
                }
            }
        }
    }

    /// Whether an animal would go onto a tile: none comes in among the
    /// houses and the fields of the village.
    fn wild_can_enter(&self, at: GridPos) -> bool {
        self.creature_can_enter(at) && self.village_tile(at).is_none()
    }

    /// Whether an animal could be set down on a tile.
    fn wild_spot(&self, at: GridPos) -> bool {
        ground::inside(at.x, at.y)
            && self.on_open_land(at)
            && self.levels[SURFACE]
                .cell(at.x, at.y)
                .is_some_and(|c| matches!(c.tile, Tile::Grass { .. }) && !c.has_entities())
            && self.wild_can_enter(at)
            && !self.is_visible(at)
            && self.player().pos.distance(at) >= RULES.clear
    }

    /// A place for a herd: deer and boar keep by the trees, rabbits out of
    /// them, and beside a wood all of them keep to the side it is on.
    fn wild_site(&self, h: Hex, kind: ActorKind, rng: &mut Rng) -> Option<GridPos> {
        let woods: Vec<ground::Place> = if wooded(h) {
            Vec::new()
        } else {
            map()
                .beside(h)
                .into_iter()
                .filter(|n| wooded(*n))
                .map(ground::middle)
                .collect()
        };
        let level = &self.levels[SURFACE];
        // Water is a small part of most ground, and has to be looked for.
        let tries = if kind == ActorKind::Duck { 60 } else { 5 };
        (0..60)
            .map(|_| {
                GridPos::new(
                    SURFACE,
                    rng.range(ground::RIM, ground::WIDTH - ground::RIM - 1),
                    rng.range(ground::RIM, ground::HEIGHT - ground::RIM - 1),
                )
            })
            .filter(|at| self.wild_spot(*at))
            .take(tries)
            .map(|at| {
                let trees = (-5..=5)
                    .flat_map(|dy| (-5..=5).map(move |dx| (at.x + dx, at.y + dy)))
                    .filter(|&(x, y)| level.tile(x, y).growth().is_some())
                    .count() as i32;
                let cover = match kind {
                    ActorKind::Rabbit | ActorKind::Grouse | ActorKind::Sheep => -trees,
                    ActorKind::Duck => self.water_about(at) * 2,
                    ActorKind::Fox => 0,
                    _ => trees.min(20),
                };
                let (x, y) = ground::place_of(h, at.x, at.y);
                let far = woods
                    .iter()
                    .map(|w| (w.0 - x).abs().max((w.1 - y).abs()))
                    .min()
                    .unwrap_or(0);
                (cover * 2 - far / 4, at)
            })
            .max_by_key(|(score, _)| *score)
            .map(|(_, at)| at)
    }

    fn set_down_herd(&mut self, kind: ActorKind, n: u32, at: GridPos, rng: &mut Rng) {
        let mut free: Vec<(u64, GridPos)> = (-3..=3)
            .flat_map(|dy| (-3..=3).map(move |dx| at.offset(dx, dy)))
            .filter(|p| self.wild_spot(*p))
            .map(|p| (rng.next_u64(), p))
            .collect();
        free.sort_unstable_by_key(|(order, _)| *order);
        for (order, at) in free.into_iter().take(n as usize) {
            let mut animal = Actor::new(kind, at, self.time);
            animal.facing_right = order & 1 == 0;
            animal.parked = true;
            // The places of the dead ones are used again, so that a hexagon
            // walked for years holds no more than its herds.
            match (1..self.actors.len())
                .find(|n| !self.actors[*n].alive && self.actors[*n].kind.way().is_some())
            {
                Some(old) => self.actors[old] = animal,
                None => self.actors.push(animal),
            }
        }
        self.lay_trail(kind, at, rng);
    }

    /// How much water there is within a few tiles.
    fn water_about(&self, at: GridPos) -> i32 {
        let level = &self.levels[SURFACE];
        (-6..=6)
            .flat_map(|dy| (-6..=6).map(move |dx| (at.x + dx, at.y + dy)))
            .filter(|&(x, y)| matches!(level.tile(x, y), Tile::Water { .. }))
            .count() as i32
    }

    /// Whether a deer is a stag. The rest are hinds.
    pub fn is_stag(&self, id: ActorId) -> bool {
        self.actor(id).kind == ActorKind::Deer && id.0.is_multiple_of(3)
    }

    /// Whether an animal has its nose in the grass just now, for whoever
    /// draws it. The same picture shows a wolf with its teeth bared and a
    /// bear on its hind legs.
    pub fn is_feeding(&self, id: ActorId) -> bool {
        let a = self.actor(id);
        if matches!(a.kind, ActorKind::Wolf | ActorKind::Bear) {
            return a.mind.state == State::Investigating;
        }
        a.kind.way().is_some()
            && a.mind.state == State::Idle
            && !(self.turn() / 7 + u64::from(id.0) * 5).is_multiple_of(3)
    }

    /// Whether an animal can go about without a sound for the log: one that
    /// is not running, and one too small to hear.
    pub(crate) fn treads_softly(&self, id: ActorId) -> bool {
        let a = self.actor(id);
        match a.kind {
            ActorKind::Rabbit
            | ActorKind::Fox
            | ActorKind::Wolf
            | ActorKind::Grouse
            | ActorKind::Duck => true,
            ActorKind::Deer | ActorKind::Boar | ActorKind::Bear | ActorKind::Elk => {
                !matches!(a.mind.state, State::Fleeing | State::Hunting)
                    || !self.is_visible(a.pos) && a.mind.state == State::Fleeing
            }
            _ => false,
        }
    }

    /// Nobody walking somewhere or at work is told of what runs by.
    fn wild_news(&self, id: ActorId) -> bool {
        self.is_visible(self.actor(id).pos) && self.travel.is_none() && self.task.is_none()
    }

    fn herd_of(&self, id: ActorId) -> Vec<ActorId> {
        let (kind, at) = (self.actor(id).kind, self.actor(id).pos);
        self.actors()
            .filter(|(_, a)| {
                a.alive
                    && a.kind == kind
                    && a.pos.level == at.level
                    && a.pos.distance(at) <= RULES.herd
                    && !matches!(a.mind.state, State::Fleeing | State::Hunting)
            })
            .map(|(id, _)| id)
            .collect()
    }

    /// An animal and those with it take flight from a place.
    fn take_flight(&mut self, id: ActorId, from: GridPos, events: &mut Vec<Event>) {
        let kind = self.actor(id).kind;
        let herd = self.herd_of(id);
        if herd.is_empty() {
            return;
        }
        let shown = herd.iter().copied().find(|n| self.wild_news(*n));
        let seen = herd
            .iter()
            .find(|n| self.is_visible(self.actor(**n).pos))
            .map(|n| self.actor(*n).pos);
        for n in &herd {
            let now = self.time;
            let mind = &mut self.actors[n.0 as usize].mind;
            mind.state = State::Fleeing;
            mind.seen_at = now;
            mind.last_known = Some(from);
            mind.arrived_at = None;
            mind.leg = 0;
            mind.route.clear();
        }
        if let Some(at) = seen {
            events.push(Event::Sound {
                sound: kind.call_sound(),
                at,
            });
        }
        if shown.is_some() {
            if let Some((_, one, several)) = WORDS.flight.iter().find(|w| w.0 == kind) {
                say(events, if herd.len() > 1 { several } else { one });
            }
        }
    }

    /// Whatever turns a creature of the barrows on the looter only drives a
    /// shy animal off. False for all others.
    pub(crate) fn spook(&mut self, id: ActorId, events: &mut Vec<Event>) -> bool {
        if !self.actor(id).kind.is_shy() {
            return false;
        }
        let from = self.player().pos;
        self.take_flight(id, from, events);
        true
    }

    /// A noise reaches an animal. Any that is loud enough sends it off, and
    /// a boar with it unless it is charging already.
    pub(crate) fn beast_hears(
        &mut self,
        id: ActorId,
        source: GridPos,
        left: i32,
        events: &mut Vec<Event>,
    ) {
        let state = self.actor(id).mind.state;
        // By night a noise is something for wolves to look into.
        if self.actor(id).kind == ActorKind::Wolf && self.country_night() {
            return;
        }
        if left >= RULES.startle && !matches!(state, State::Fleeing | State::Hunting) {
            self.take_flight(id, source, events);
        }
    }

    /// Whether an animal that could see the looter has noticed them. One
    /// roll of a quiet looter's Stealth holds for the whole herd.
    fn beast_notices(&mut self, id: ActorId, way: &Way, events: &mut Vec<Event>) -> bool {
        let far = self.actor(id).pos.distance(self.player().pos);
        if far > way.shy || !self.creature_sees_player(id) {
            return false;
        }
        if !self.quiet {
            return true;
        }
        if self.time < self.actor(id).mind.unnoticed_until {
            return false;
        }
        let character = self.player().character.clone();
        let mut modifiers = self.stealth_modifiers(id);
        modifiers.extend(self.favour_modifier());
        let result = check::check_against(
            &mut self.play_rng,
            &character,
            Skill::Stealth,
            way.alert,
            modifiers,
        );
        let success = result.success;
        events.push(Event::Check(result));
        let until = self.time + UNNOTICED_TURNS * TURN;
        for n in self.herd_of(id) {
            self.actors[n.0 as usize].mind.unnoticed_until = until;
        }
        if success && self.wild_news(id) {
            if let Some((_, line)) = WORDS.unaware.iter().find(|w| w.0 == way.kind) {
                say(events, line);
            }
        }
        !success
    }

    /// One turn of an animal of the woods. None for all others, and for a
    /// boar that is after the looter.
    pub(crate) fn beast_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let way = self.actor(id).kind.way()?;
        let player = self.player().pos;
        let here = self.actor(id).pos;
        match self.actor(id).mind.state {
            State::Fleeing => return Some(self.beast_runs(id, way, events)),
            State::Hunting => {
                let safe = self.village_tile(player).is_some();
                let chase = stand(way.kind).map_or(RULES.wolf.chase, |s| s.chase);
                if safe || here.distance(self.actor(id).mind.home) > chase {
                    self.settle_down(id);
                    events.push(Event::Lost(id));
                    if self.wild_news(id) {
                        say(events, Self::calms(way.kind));
                    }
                    return Some(cost::WAIT);
                }
                if way.kind == ActorKind::Wolf && self.by_a_fire() {
                    self.wolves_hold_off(id, events);
                    return Some(cost::WAIT);
                }
                if !here.is_adjacent(player) {
                    self.actors[id.0 as usize].mind.leg += 1;
                }
                return None;
            }
            State::Investigating => {}
            State::Idle => {}
            // Whatever else it was at, it is at home where it stands.
            _ => self.settle_down(id),
        }
        let in_village = self.village_tile(player).is_some();
        if let Some(stand) = stand(way.kind) {
            if !in_village {
                if let Some(spent) = self.warns_and_charges(id, way, stand, events) {
                    return Some(spent);
                }
            }
        } else if way.kind == ActorKind::Wolf && self.wolves_are_bold() && !in_village {
            if let Some(spent) = self.wolf_stalks(id, way, events) {
                return Some(spent);
            }
        } else if self.beast_notices(id, way, events) {
            self.take_flight(id, player, events);
            return Some(1);
        }
        let spent = match way.kind {
            ActorKind::Rabbit => {
                let r = &RULES.fox;
                self.fears(id, ActorKind::Fox, r.feared, r.wary, events)
            }
            ActorKind::Sheep | ActorKind::Deer => {
                let r = &RULES.wolf;
                self.fears(id, ActorKind::Wolf, r.feared, r.wary, events)
            }
            ActorKind::Fox => self.fox_hunts(id, events),
            ActorKind::Wolf => self.wolves_hunt(id, events),
            _ => None,
        };
        Some(spent.unwrap_or_else(|| self.beast_grazes(id, way, events)))
    }

    /// It is at home where it stands, with nothing on its mind.
    fn settle_down(&mut self, id: ActorId) {
        let animal = &mut self.actors[id.0 as usize];
        animal.grabbing = false;
        let mind = &mut animal.mind;
        mind.state = State::Idle;
        mind.home = animal.pos;
        mind.last_known = None;
        mind.arrived_at = None;
        mind.leg = 0;
        mind.route.clear();
    }

    /// A few steps about, and most of the time none.
    fn beast_grazes(&mut self, id: ActorId, way: &Way, events: &mut Vec<Event>) -> u32 {
        let mut rng = self.whim(id);
        if way.kind == ActorKind::Sheep && rng.percent(1) {
            let at = self.actor(id).pos;
            if at.distance(self.player().pos) <= RULES.bleats {
                events.push(Event::Sound {
                    sound: Sound::Bleat,
                    at,
                });
            }
        }
        if rng.percent(18) {
            let (dx, dy) = rng.choose(&Dir8::ALL).delta();
            let to = self.actor(id).pos.offset(dx, dy);
            if to.distance(self.actor(id).mind.home) <= way.stray
                && ground::inside(to.x, to.y)
                && self.wild_can_enter(to)
            {
                self.move_creature(id, to, events);
            }
        }
        // It does not hurry over it, however fast it can run.
        cost::STEP * 100 / way.kind.stats().map_or(100, |s| s.pace_x100)
    }

    /// A step of the flight: straight away from what it fears, round what
    /// stands in the way, and over the edge of the ground if it comes to
    /// that.
    fn beast_runs(&mut self, id: ActorId, way: &Way, events: &mut Vec<Event>) -> u32 {
        let (now, player) = (self.time, self.player().pos);
        let here = self.actor(id).pos;
        let mind = &mut self.actors[id.0 as usize].mind;
        let threat = mind.last_known.unwrap_or(player);
        let far = here.distance(threat);
        if far > way.run || now.saturating_sub(mind.seen_at) > RULES.settle * TURN {
            self.settle_down(id);
            return cost::WAIT;
        }
        if self.creature_sees_player(id) {
            let mind = &mut self.actors[id.0 as usize].mind;
            mind.seen_at = now;
            mind.last_known = Some(player);
        }
        let gap = |p: GridPos| (p.x - threat.x).pow(2) + (p.y - threat.y).pow(2);
        let steps = Dir8::ALL.map(|d| {
            let (dx, dy) = d.delta();
            here.offset(dx, dy)
        });
        if steps
            .iter()
            .any(|p| !ground::inside(p.x, p.y) && gap(*p) > gap(here))
        {
            // Into the next hexagon. Another is here in the morning.
            self.actors[id.0 as usize].alive = false;
            return cost::WAIT;
        }
        let behind = self.actor(id).mind.route.clone();
        let to = steps
            .into_iter()
            .filter(|p| self.wild_can_enter(*p) && !behind.contains(p))
            .max_by_key(|p| gap(*p));
        let Some(to) = to else {
            self.actors[id.0 as usize].mind.route.clear();
            return cost::WAIT;
        };
        let mind = &mut self.actors[id.0 as usize].mind;
        mind.route.push(here);
        if mind.route.len() > 8 {
            mind.route.remove(0);
        }
        self.leave_print(way.kind, here, to);
        self.move_creature(id, to, events);
        // One that is hurt goes at half the pace.
        cost::STEP * (1 + u32::from(self.actor(id).hits_taken > 0))
    }

    /// A boar or a bear turns to face whoever comes near, and charges if they
    /// do not take the hint.
    fn warns_and_charges(
        &mut self,
        id: ActorId,
        way: &Way,
        stand: &Stand,
        events: &mut Vec<Event>,
    ) -> Option<u32> {
        let (here, player, now) = (self.actor(id).pos, self.player().pos, self.time);
        let far = here.distance(player);
        if self.actor(id).mind.state != State::Investigating {
            if !self.beast_notices(id, way, events) {
                return None;
            }
            let animal = &mut self.actors[id.0 as usize];
            animal.mind.state = State::Investigating;
            animal.mind.arrived_at = Some(now);
            animal.mind.last_known = Some(player);
            animal.facing_right = player.x >= here.x;
            if self.is_visible(here) {
                events.push(Event::Sound {
                    sound: match way.kind {
                        ActorKind::Bear => Sound::BearRoar,
                        _ => Sound::BoarGrunt,
                    },
                    at: here,
                });
                // Said whatever they are at: this one is a danger.
                say(events, &stand_words(way.kind).1);
            }
            return Some(cost::STEP * 2);
        }
        if far > way.shy + 1 || !self.creature_sees_player(id) {
            self.settle_down(id);
            if self.wild_news(id) {
                say(events, Self::calms(way.kind));
            }
            return None;
        }
        let since = self.actor(id).mind.arrived_at.unwrap_or(now);
        if far <= stand.near || now.saturating_sub(since) > stand.patience * TURN {
            self.actors[id.0 as usize].mind.home = here;
            self.actors[id.0 as usize].mind.leg = 0;
            self.start_hunting(id, true, events);
            return Some(1);
        }
        self.actors[id.0 as usize].facing_right = player.x >= here.x;
        Some(cost::WAIT)
    }

    /// What is said when one of them comes for the looter.
    pub(crate) fn beast_comes(kind: ActorKind) -> &'static str {
        match kind {
            ActorKind::Wolf => &WORDS.wolves_close,
            _ => &stand_words(kind).3,
        }
    }

    fn calms(kind: ActorKind) -> &'static str {
        match kind {
            ActorKind::Wolf => &WORDS.wolves_go,
            _ => &stand_words(kind).2,
        }
    }

    /// Wolves run from people by day, and from nobody who is bleeding.
    fn wolves_are_bold(&self) -> bool {
        self.country_night() || self.player().health.penalty() > 0
    }

    /// Whether a fire on the ground keeps wolves off the looter.
    fn by_a_fire(&self) -> bool {
        self.camp_fire_within(RULES.wolf.fire)
    }

    /// The pack stops short of a fire.
    fn wolves_hold_off(&mut self, id: ActorId, events: &mut Vec<Event>) {
        self.settle_down(id);
        let now = self.time;
        let mind = &mut self.actors[id.0 as usize].mind;
        mind.state = State::Investigating;
        mind.arrived_at = Some(now);
        events.push(Event::Lost(id));
        if self.wild_news(id) {
            say(events, &WORDS.wolves_wait);
        }
    }

    /// By night a pack follows whoever it has noticed, a little way off,
    /// and comes in when it has seen enough. It does not come to a fire,
    /// and it thinks twice about a light in the hand.
    fn wolf_stalks(&mut self, id: ActorId, way: &Way, events: &mut Vec<Event>) -> Option<u32> {
        let r = &RULES.wolf;
        let (here, player, now) = (self.actor(id).pos, self.player().pos, self.time);
        let far = here.distance(player);
        if self.actor(id).mind.state != State::Investigating {
            if now < self.actor(id).mind.unnoticed_until || !self.beast_notices(id, way, events) {
                return None;
            }
            for n in self.herd_of(id) {
                let mind = &mut self.actors[n.0 as usize].mind;
                mind.state = State::Investigating;
                mind.arrived_at = Some(now);
                mind.last_known = Some(player);
            }
            events.push(Event::Sound {
                sound: Sound::WolfHowl,
                at: here,
            });
            say(events, &WORDS.wolves_come);
            return Some(cost::STEP);
        }
        let since = now.saturating_sub(self.actor(id).mind.arrived_at.unwrap_or(now));
        let fire = self.by_a_fire();
        if far > way.shy * 2 || since > r.gives_up * TURN {
            for n in self.herd_of(id) {
                self.settle_down(n);
                self.actors[n.0 as usize].mind.unnoticed_until = now + r.rests * TURN;
            }
            if self.wild_news(id) {
                say(events, &WORDS.wolves_go);
            }
            return Some(cost::WAIT);
        }
        let light = self.carried_light().is_some();
        let dares = !light || self.whim(id).percent(r.light);
        if !fire && dares && since > r.patience * TURN && far <= r.ring + 2 {
            // In the dark they are heard and not seen.
            if !self.is_visible(here) {
                say(events, &WORDS.wolves_close);
            }
            for n in self.herd_of(id) {
                self.actors[n.0 as usize].mind.home = self.actor(n).pos;
                self.start_hunting(n, n == id, events);
            }
            return Some(1);
        }
        let ring = r.ring + if fire { r.fire } else { 0 };
        self.actors[id.0 as usize].facing_right = player.x >= here.x;
        if far > ring + 1 {
            return self.step_toward(id, player, events).or(Some(cost::WAIT));
        }
        if far < ring {
            let back = Dir8::ALL
                .map(|d| here.offset(d.delta().0, d.delta().1))
                .into_iter()
                .filter(|p| self.wild_can_enter(*p) && ground::inside(p.x, p.y))
                .max_by_key(|p| p.distance(player));
            if let Some(to) = back.filter(|p| p.distance(player) > far) {
                self.move_creature(id, to, events);
                return Some(cost::STEP);
            }
        }
        Some(cost::WAIT)
    }

    /// Whoever lies down without a fire where a pack lives may be found by
    /// it. True if they are.
    pub(crate) fn wolves_find_a_sleeper(&mut self, events: &mut Vec<Event>) -> bool {
        let pack: Vec<ActorId> = self
            .actors()
            .filter(|(_, a)| a.alive && a.kind == ActorKind::Wolf)
            .map(|(id, _)| id)
            .collect();
        if pack.is_empty() || !self.play_rng.percent(RULES.wolf.to_a_sleeper) {
            return false;
        }
        if self.dog_wakes(events) {
            return false;
        }
        let from = self.player().pos;
        for (n, id) in pack.into_iter().enumerate() {
            let (dx, dy) = Dir8::ALL[(n * 3) % 8].delta();
            let far = RULES.wolf.ring as i32 + 2;
            let Some(at) = self.free_near(from.offset(dx * far, dy * far), 4) else {
                continue;
            };
            let now = self.time;
            let wolf = &mut self.actors[id.0 as usize];
            wolf.pos = at;
            wolf.next_time = now;
            wolf.mind.state = State::Investigating;
            wolf.mind.arrived_at = Some(now);
            wolf.mind.last_known = Some(from);
        }
        self.refresh_sight();
        say(events, &WORDS.wolves_to_a_sleeper);
        true
    }

    /// What a boar's run gives its blow: to hit, and damage. Spent by the
    /// asking.
    pub(crate) fn spend_charge(&mut self, id: ActorId) -> Option<(Modifier, i32)> {
        let animal = &mut self.actors[id.0 as usize];
        let r = stand(animal.kind)?;
        let run = std::mem::take(&mut animal.mind.leg);
        (run >= r.run_up).then(|| (Modifier::new(WORDS.charge.as_str(), r.attack), r.damage))
    }

    fn nearest(&self, kind: ActorKind, to: GridPos, reach: u32) -> Option<ActorId> {
        self.actors()
            .filter(|(_, a)| a.alive && a.kind == kind && a.pos.level == to.level)
            .map(|(id, a)| (a.pos.distance(to), id))
            .filter(|(far, _)| *far <= reach)
            .min()
            .map(|(_, id)| id)
    }

    /// Whether one that is hunted has smelt its hunter in time.
    fn fears(
        &mut self,
        id: ActorId,
        hunter: ActorKind,
        near: u32,
        wary: u32,
        events: &mut Vec<Event>,
    ) -> Option<u32> {
        let here = self.actor(id).pos;
        let hunter = self.nearest(hunter, here, near)?;
        let from = self.actor(hunter).pos;
        self.whim(id)
            .percent(wary)
            .then(|| self.take_flight(id, from, events))
            .map(|()| 1)
    }

    /// Whether a hunter has eaten so lately that nothing tempts it.
    fn is_fed(&self, id: ActorId, turns: u64) -> bool {
        let fed = self.actor(id).mind.arrived_at;
        fed.is_some_and(|at| self.time < at + turns * TURN)
    }

    /// It is upon its prey, and has eaten.
    fn brings_down(&mut self, id: ActorId, prey: ActorId) -> u32 {
        self.actors[prey.0 as usize].alive = false;
        self.settle_down(id);
        self.actors[id.0 as usize].mind.arrived_at = Some(self.time);
        cost::STEP * 2
    }

    fn fox_hunts(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let r = &RULES.fox;
        if self.is_fed(id, r.fed) {
            return None;
        }
        let here = self.actor(id).pos;
        let rabbit = self.nearest(ActorKind::Rabbit, here, r.hunts)?;
        let at = self.actor(rabbit).pos;
        if !here.is_adjacent(at) {
            return self.step_toward(id, at, events);
        }
        if self.wild_news(id) && self.is_visible(at) {
            say(events, &WORDS.fox_kills);
        }
        Some(self.brings_down(id, rabbit))
    }

    /// Wolves with no looter on their mind go for sheep, and for deer. One
    /// kill feeds the pack, and is left lying when they have done with it.
    fn wolves_hunt(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let r = &RULES.wolf;
        if self.is_fed(id, r.fed) {
            return None;
        }
        let here = self.actor(id).pos;
        let prey = [ActorKind::Sheep, ActorKind::Deer]
            .into_iter()
            .find_map(|kind| self.nearest(kind, here, r.hunts))?;
        let (kind, at) = (self.actor(prey).kind, self.actor(prey).pos);
        if !here.is_adjacent(at) {
            return self.step_toward(id, at, events);
        }
        if self.wild_news(id) && self.is_visible(at) {
            let line = if kind == ActorKind::Sheep {
                &WORDS.wolves_kill.0
            } else {
                &WORDS.wolves_kill.1
            };
            say(events, line);
        }
        let pack = self.herd_of(id);
        let lying = StructureKind::Carcass(self.carcass_of(prey));
        let spent = self.brings_down(id, prey);
        for one in pack {
            self.actors[one.0 as usize].mind.arrived_at = Some(self.time);
        }
        let today = self.today() as u32;
        let dead = self.spawn_structure(lying, at);
        self.structures[dead.0 as usize].base_turns = today;
        Some(spent)
    }

    /// One that hangs in a snare is one fewer on the ground.
    pub(crate) fn taken_from_the_herds(&mut self, what: Carcass, today: u64) {
        self.wildlife.killed.push((what.kind(), today));
        let one = self
            .actors()
            .find(|(_, a)| a.alive && a.kind == what.kind())
            .map(|(id, _)| id);
        if let Some(id) = one {
            self.actors[id.0 as usize].alive = false;
        }
    }

    // ---- what is to be had of them -----------------------------------------

    /// Every sheep out here is somebody's, and the village knows whose.
    pub(crate) fn a_sheep_is_killed(&mut self, events: &mut Vec<Event>) {
        say(events, &WORDS.marked);
        self.village_thinks(-RULES.sheep, events);
    }

    /// A wolf fewer among the flocks, which is worth something to the
    /// village once a day.
    pub(crate) fn a_wolf_is_killed(&mut self, events: &mut Vec<Event>) {
        let today = self.today();
        let wolves = self.wildlife.killed.iter();
        if wolves.filter(|k| **k == (ActorKind::Wolf, today)).count() == 1 {
            say(events, &WORDS.wolf_dead);
            self.village_thinks(RULES.wolf.thanks, events);
        }
    }

    /// What an animal leaves on the ground.
    fn carcass_of(&self, id: ActorId) -> Carcass {
        match self.actor(id).kind {
            ActorKind::Deer if self.is_stag(id) => Carcass::Stag,
            ActorKind::Deer => Carcass::Hind,
            ActorKind::Rabbit => Carcass::Rabbit,
            ActorKind::Fox => Carcass::Fox,
            ActorKind::Wolf => Carcass::Wolf,
            ActorKind::Bear => Carcass::Bear,
            ActorKind::Elk => Carcass::Elk,
            ActorKind::Grouse => Carcass::Grouse,
            ActorKind::Duck => Carcass::Duck,
            ActorKind::Sheep => Carcass::Sheep,
            _ => Carcass::Boar,
        }
    }

    /// An animal has been brought down, by whoever or whatever.
    pub(crate) fn beast_falls(&mut self, id: ActorId, at: GridPos) {
        let (kind, carcass) = (self.actor(id).kind, self.carcass_of(id));
        let today = self.today();
        self.wildlife.killed.push((kind, today));
        let at = self.dog_fetches(carcass, at);
        let lying = self.spawn_structure(StructureKind::Carcass(carcass), at);
        // The day it fell: it is gone the day after.
        self.structures[lying.0 as usize].base_turns = today as u32;
    }

    pub(crate) fn can_butcher(&self, s: StructureId) -> bool {
        let st = self.structure(s);
        matches!(st.kind, StructureKind::Carcass(_))
            && !st.gone
            && st.pos.level == self.player().pos.level
            && st.pos.distance(self.player().pos) <= 1
    }

    /// Takes a dead animal apart: the meat, and the hide whole if the hand
    /// is good.
    pub(crate) fn butcher(&mut self, s: StructureId, events: &mut Vec<Event>) -> u32 {
        let StructureKind::Carcass(carcass) = self.structure(s).kind else {
            return cost::FREE;
        };
        if !self.can_butcher(s) {
            say(events, &WORDS.out_of_reach);
            return cost::FREE;
        }
        if let Some(near) = self.hunter_in_view() {
            say(
                events,
                format!("Not with the {} coming for you.", self.actor_name(near)),
            );
            return cost::FREE;
        }
        let has = |w: &World, kinds: &[ItemKind]| kinds.iter().any(|k| w.carried_count(*k) > 0);
        let fine = has(self, &[ItemKind::Knife, ItemKind::Dagger]);
        if !fine
            && !has(
                self,
                &[
                    ItemKind::Handaxe,
                    ItemKind::Axe,
                    ItemKind::Sword,
                    ItemKind::TwoHandedSword,
                    ItemKind::ShortSword,
                    ItemKind::LongSword,
                    ItemKind::Falchion,
                    ItemKind::GreatSword,
                    ItemKind::Halberd,
                    ItemKind::TwoHandedAxe,
                    ItemKind::DungeonBlade,
                    ItemKind::HungryBlade,
                    ItemKind::SpeakingBlade,
                ],
            )
        {
            say(events, &WORDS.no_edge);
            return cost::FREE;
        }
        let way = carcass.kind().way().expect("it was an animal");
        let character = self.player().character.clone();
        let mut modifiers: Vec<Modifier> = self.sight_modifier().into_iter().collect();
        if fine {
            modifiers.push(Modifier::new("a knife for it", RULES.knife));
        }
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Crafting,
            RULES.butcher,
            modifiers,
        );
        events.push(Event::Check(result.clone()));
        self.remove_structure(s);
        let meat = if result.success {
            way.meat + u32::from(result.critical && way.meat > 0)
        } else {
            way.meat / 2
        };
        let mut what = Vec::new();
        if result.success {
            what.push(match way.hide {
                ItemKind::Feathers => way.hide.counted(1),
                ItemKind::ElkHide => format!("an {}", way.hide.name()),
                hide => format!("a {}", hide.name()),
            });
        }
        if meat > 0 {
            what.push(ItemKind::RawMeat.counted(meat));
        }
        say(
            events,
            match (result.success, what.is_empty()) {
                (true, _) => WORDS.taken.replace("{what}", &what.join(", ")),
                (false, false) => WORDS.spoiled.replace("{what}", &what.join(", ")),
                (false, true) => WORDS.wasted.clone(),
            },
        );
        if result.success {
            self.hand(Find::plain(way.hide), events);
        }
        let today = self.today() as u32;
        for _ in 0..meat {
            if let Some(cut) = self.hand(Find::plain(ItemKind::RawMeat), events) {
                self.items[cut.0 as usize].fuel = today;
            }
        }
        way.turns * cost::STEP
    }

    /// What eating a piece of meat would do now.
    pub(crate) fn meat_label(&self, id: ItemId) -> (String, String, bool) {
        let kind = self.item(id).kind;
        let raw = matches!(kind, ItemKind::RawMeat | ItemKind::RawFish);
        let label = match kind {
            ItemKind::RawMeat => &WORDS.eat_raw,
            ItemKind::RoastMeat => &WORDS.eat_roast,
            _ => Self::fish_words(raw),
        }
        .to_string();
        if self.has_eaten() {
            return (label, WORDS.eaten.clone(), false);
        }
        let note = if raw {
            WORDS.eat_raw_note.clone()
        } else {
            let n = crate::provisions::rules().ration_stamina;
            WORDS.eat_roast_note.replace("{n}", &n.to_string())
        };
        (label, note, true)
    }

    pub(crate) fn eat_meat(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let kind = self.item(id).kind;
        let raw = matches!(kind, ItemKind::RawMeat | ItemKind::RawFish);
        self.use_up(id);
        let gained = self.meal_of_meat(raw);
        if raw {
            say(events, &WORDS.ate_raw);
            self.raw_meat_tells(events);
        } else {
            let line = if kind == ItemKind::RoastFish {
                Self::ate_fish_words()
            } else {
                &WORDS.ate_roast
            };
            say(events, line.replace("{n}", &gained.to_string()));
        }
        crate::provisions::rules().eat_turns * cost::STEP
    }

    fn raw_meat_tells(&mut self, events: &mut Vec<Event>) {
        if self.play_rng.percent(RULES.sickens) {
            say(events, &WORDS.sick);
            self.last_harm = "raw food".into();
            self.poison(false, events);
        }
    }

    /// The day turns on a looter who has not eaten: roast meat goes before
    /// bread, and raw meat only when there is no bread. What was eaten, by
    /// its kind.
    pub(crate) fn meat_at_dawn(&mut self, kind: ItemKind, events: &mut Vec<Event>) -> bool {
        let Some(cut) = self
            .carried_items()
            .into_iter()
            .find(|i| self.item(*i).kind == kind)
        else {
            return false;
        };
        self.use_up(cut);
        let raw = matches!(kind, ItemKind::RawMeat | ItemKind::RawFish);
        say(
            events,
            if raw {
                &WORDS.dawn_raw
            } else {
                &WORDS.dawn_roast
            },
        );
        if raw {
            self.raw_meat_tells(events);
        }
        true
    }

    /// Raw meat does not keep.
    pub(crate) fn meat_turns(&mut self, events: &mut Vec<Event>) {
        let today = self.today();
        let old: Vec<ItemId> = self
            .carried_items()
            .into_iter()
            .filter(|i| {
                let item = self.item(*i);
                item.kind == ItemKind::RawMeat && u64::from(item.fuel) + RULES.keeps < today
            })
            .collect();
        if old.is_empty() {
            return;
        }
        for id in old {
            self.destroy_item(id);
        }
        say(events, &WORDS.turned);
    }

    // ---- for the test scripts -------------------------------------------------

    /// The tiles the looter would see within so far if all of them were lit.
    fn seen_if_lit(&self, far: i32) -> BTreeSet<(i32, i32)> {
        let from = self.player().pos;
        let opaque = |x, y| self.blocks_sight(GridPos::new(from.level, x, y));
        let mut seen = BTreeSet::new();
        crate::fov::field_of_view((from.x, from.y), far, opaque, |x, y| {
            seen.insert((x, y));
        });
        seen
    }

    /// The animals beyond the light whose eyes give it back: by night, on
    /// open ground, to a looter with a flame in the hand or beside a fire.
    pub fn eyes_in_the_dark(&self) -> Vec<(GridPos, ActorKind)> {
        let from = self.player().pos;
        if self.daylight()
            || !self.on_open_land(from)
            || self.carried_light().is_none() && !self.camp_fire_within(2)
        {
            return Vec::new();
        }
        let mut out: Vec<(GridPos, ActorKind)> = self
            .actors()
            .map(|(_, a)| a)
            .filter(|a| {
                a.alive
                    && a.kind.way().is_some()
                    && a.pos.level == from.level
                    && a.pos.distance(from) <= RULES.shine
                    && !self.is_visible(a.pos)
            })
            .map(|a| (a.pos, a.kind))
            .collect();
        if !out.is_empty() {
            let seen = self.seen_if_lit(RULES.shine as i32);
            out.retain(|(p, _)| seen.contains(&(p.x, p.y)));
        }
        out
    }

    /// "KIND N" sets N of a kind down so many tiles east of the looter in
    /// plain view, "KIND N FAR" at that distance, "fell KIND" leaves a dead
    /// one beside them, "watch KIND" sets one beyond the light, where
    /// nothing stands between.
    pub fn qa_wildlife(&mut self, what: &str) -> bool {
        let mut words = what.split(' ');
        let first = words.next().unwrap_or("");
        if first == "fell" {
            let Some(kind) = words.next().and_then(ActorKind::from_id) else {
                return false;
            };
            // Side by side, where all of them can be seen.
            let bare = |p| {
                !self.structures().any(|(_, s)| {
                    s.pos == p && !s.gone && matches!(s.kind, StructureKind::Carcass(_))
                })
            };
            let Some(at) = self.free_near_where(self.player().pos, 2, bare) else {
                return false;
            };
            let Some(id) = self.spawn_actor(kind, at) else {
                return false;
            };
            let mut events = Vec::new();
            self.hurt_creature(id, 9, &mut events);
            self.refresh_sight();
            return true;
        }
        if first == "watch" {
            let Some(kind) = words.next().and_then(ActorKind::from_id) else {
                return false;
            };
            let from = self.player().pos;
            let at = self
                .seen_if_lit(RULES.shine as i32)
                .into_iter()
                .map(|(x, y)| GridPos::new(from.level, x, y))
                .filter(|p| !self.is_visible(*p) && p.distance(from) <= RULES.shine)
                .filter(|p| self.creature_can_enter(*p))
                .min_by_key(|p| (p.distance(from), p.x, p.y));
            let set = at.and_then(|at| self.spawn_actor(kind, at));
            self.refresh_sight();
            return set.is_some();
        }
        if first == "print" {
            let kind = words.next().and_then(ActorKind::from_id);
            let from = self.player().pos;
            let near = self
                .bush
                .patch
                .prints
                .iter()
                .filter(|(_, p)| kind.is_none_or(|k| p.kind == k))
                .map(|(&(x, y), _)| GridPos::new(SURFACE, x, y))
                .min_by_key(|p| p.distance(from))
                .and_then(|p| self.free_near(p, 2));
            if let Some(at) = near {
                self.player_mut().pos = at;
                self.refresh_sight();
            }
            return near.is_some();
        }
        let Some(kind) = ActorKind::from_id(first).filter(|k| k.way().is_some()) else {
            return false;
        };
        let n: usize = words.next().and_then(|w| w.parse().ok()).unwrap_or(1);
        let far: i32 = words.next().and_then(|w| w.parse().ok()).unwrap_or(8);
        let from = self.player().pos;
        let Some(at) = self.free_near(from.offset(far, 0), 4) else {
            return false;
        };
        let mut set = 0;
        for _ in 0..n {
            if let Some(p) = self.free_near(at, 4) {
                set += usize::from(self.spawn_actor(kind, p).is_some());
            }
        }
        self.refresh_sight();
        set == n
    }

    /// How many of each kind are about, how many of them run, and how many
    /// lie dead.
    pub fn wildlife_line(&self) -> String {
        let mut out = Vec::new();
        for kind in ActorKind::WILD {
            let all: Vec<&Actor> = self
                .actors
                .iter()
                .filter(|a| a.alive && a.kind == kind)
                .collect();
            let run = all
                .iter()
                .filter(|a| a.mind.state == State::Fleeing)
                .count();
            out.push(format!("{} {} run {run}", kind.name(), all.len()));
        }
        let dead = self
            .structures()
            .filter(|(_, s)| matches!(s.kind, StructureKind::Carcass(_)) && !s.gone)
            .count();
        out.push(format!("dead {dead}"));
        out.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::region::MemoryShelf;
    use crate::wild::{self, tests::abroad};
    use crate::world::{Interaction, InteractionTarget};

    const DAY: u64 = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;

    /// The four that go with the woods.
    const OF_THE_WOODS: [ActorKind; 4] = [
        ActorKind::Deer,
        ActorKind::Rabbit,
        ActorKind::Fox,
        ActorKind::Boar,
    ];

    fn open(h: Hex) -> bool {
        let m = map();
        m.turns(h).is_some() && !m.is_place(h) && h != m.camp() && !(0..60).any(|n| m.field(n) == h)
    }

    fn hexagon(key: &str) -> Hex {
        let m = map();
        m.hexes()
            .find(|h| m.ground(*h).key == key && open(*h))
            .unwrap()
    }

    /// A looter who has just come down onto a hexagon.
    fn walker(seed: u64, h: Hex) -> (World, MemoryShelf) {
        let mut w = abroad(seed, h);
        let mut shelf = MemoryShelf::default();
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        (w, shelf)
    }

    /// Something out there looks at the fire, and the looter sees that it
    /// does, and no more.
    #[test]
    fn eyes_give_back_a_light_by_night() {
        let scene = |night: bool, fire: bool| {
            let mut w = if night { by_night(7) } else { alone(7) };
            put_out_the_light(&mut w);
            if fire {
                w.qa_bushcraft("fire");
            }
            w.refresh_sight();
            let from = w.player().pos;
            let seen = w.seen_if_lit(16);
            let at = (-14..=14)
                .flat_map(|dy| (-14..=14).map(move |dx| from.offset(dx, dy)))
                .find(|p| {
                    (10..=16).contains(&p.distance(from))
                        && w.creature_can_enter(*p)
                        && seen.contains(&(p.x, p.y))
                })
                .expect("open ground");
            w.spawn_actor(ActorKind::Fox, at).unwrap();
            w.refresh_sight();
            (w.eyes_in_the_dark(), at)
        };
        let (seen, at) = scene(true, true);
        assert_eq!(seen, [(at, ActorKind::Fox)]);
        assert!(scene(true, false).0.is_empty(), "nothing to give back");
        assert!(scene(false, true).0.is_empty(), "by day it is seen whole");
    }

    /// The same with nothing alive on it, in the morning.
    fn alone(seed: u64) -> World {
        let (mut w, _) = walker(seed, hexagon("pines"));
        for a in &mut w.actors[1..] {
            a.alive = false;
        }
        assert!(w.daylight());
        w
    }

    /// Sets one down so far off, in plain view both ways.
    fn put(w: &mut World, kind: ActorKind, far: i32) -> ActorId {
        let from = w.player().pos;
        let ring: Vec<GridPos> = (-far..=far)
            .flat_map(|dy| (-far..=far).map(move |dx| from.offset(dx, dy)))
            .filter(|p| p.distance(from) == far as u32)
            .collect();
        for at in ring {
            if !w.is_visible(at) || !w.creature_can_enter(at) {
                continue;
            }
            let id = w.spawn_actor(kind, at).unwrap();
            if far as u32 > kind.way().unwrap().shy || w.creature_sees_player(id) {
                return id;
            }
            w.actors.pop();
        }
        panic!("no open ground");
    }

    fn count(w: &World, kind: ActorKind) -> usize {
        w.actors()
            .filter(|(_, a)| a.alive && a.kind == kind)
            .count()
    }

    fn said(events: &[Event], line: &str) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m == line))
    }

    fn dice(w: &mut World, want: (i32, i32)) {
        for seed in 0..100_000 {
            let mut rng = Rng::new(seed);
            if (rng.range(1, 6), rng.range(1, 6)) == want {
                w.play_rng = Rng::new(seed);
                return;
            }
        }
        panic!("no seed rolls {want:?}");
    }

    #[test]
    fn they_live_in_the_woods_and_beside_them_and_nowhere_else() {
        let m = map();
        let mut kinds = [0; 3];
        for h in m.hexes() {
            let near = m.beside(h).iter().any(|n| wooded(*n));
            let here = herds(h);
            if wooded(h) || near {
                for kind in OF_THE_WOODS {
                    assert!(
                        here.iter().any(|(k, n)| *k == kind && *n > 0),
                        "{h} {kind:?}"
                    );
                }
                kinds[usize::from(!wooded(h))] += 1;
            } else {
                // Only what the ground has of its own.
                let key = &m.ground(h).key;
                let own = RULES.grounds.iter().find(|(ground, _)| ground == key);
                assert_eq!(here, own.map(|(_, o)| o.clone()).unwrap_or_default());
                assert!(here
                    .iter()
                    .all(|(k, _)| !matches!(k, ActorKind::Deer | ActorKind::Boar)));
                kinds[2] += 1;
            }
        }
        assert!(kinds.iter().all(|n| *n > 5), "{kinds:?}");
        let total = |key| herds(hexagon(key)).iter().map(|(_, n)| n).sum::<u32>();
        assert!(total("pines") >= 20 && total("oaks") >= 20);
    }

    #[test]
    fn a_wood_is_stocked_out_of_sight_on_open_ground_and_costs_no_dice() {
        for key in ["pines", "oaks"] {
            let h = hexagon(key);
            let mut before = abroad(7, h);
            let dice = before.play_rng.clone();
            let mut shelf = MemoryShelf::default();
            wild::enter(&mut before, &mut shelf, &mut |_| {}).unwrap();
            let w = before;
            assert_eq!(w.play_rng, dice);
            let call = roll_call(7, h);
            for kind in ActorKind::WILD {
                let whole: u32 = call.iter().filter(|c| c.0 == kind).map(|c| c.1).sum();
                assert!(whole > 0 || !OF_THE_WOODS.contains(&kind));
                assert_eq!(count(&w, kind), whole as usize, "{key} {kind:?}");
            }
            let mut taken = std::collections::HashSet::new();
            for (_, a) in w.actors().filter(|(_, a)| a.kind.way().is_some()) {
                assert!(ground::inside(a.pos.x, a.pos.y) && !w.is_visible(a.pos));
                assert!(w.player().pos.distance(a.pos) >= RULES.clear);
                assert!(taken.insert(a.pos));
            }
        }
    }

    #[test]
    fn the_land_beside_a_wood_has_some_and_a_bare_moor_its_own() {
        let m = map();
        let beside = m
            .hexes()
            .find(|h| {
                open(*h) && !wooded(*h) && herds(*h).iter().any(|(k, _)| *k == ActorKind::Deer)
            })
            .unwrap();
        let (w, _) = walker(3, beside);
        assert!(OF_THE_WOODS.iter().all(|k| count(&w, *k) > 0));
        let bare = m
            .hexes()
            .find(|h| {
                open(*h)
                    && m.ground(*h).key == "moor"
                    && herds(*h).iter().all(|(k, _)| *k != ActorKind::Deer)
            })
            .unwrap();
        let (w, _) = walker(3, bare);
        assert_eq!(count(&w, ActorKind::Deer) + count(&w, ActorKind::Boar), 0);
        assert!(count(&w, ActorKind::Grouse) > 0);
    }

    #[test]
    fn sheep_belong_to_somebody() {
        let (w, _) = walker(7, hexagon("meadow"));
        assert!(count(&w, ActorKind::Sheep) >= 12);
        let mut w = alone(7);
        let ewe = put(&mut w, ActorKind::Sheep, 2);
        let thought = w.village_word();
        let mut events = Vec::new();
        w.hurt_creature(ewe, 9, &mut events);
        assert!(!w.actor(ewe).alive);
        assert!(said(&events, &WORDS.marked));
        assert_eq!(w.village_word(), thought - RULES.sheep);
        let mut dead = w.structures().map(|(_, s)| s.kind);
        assert!(dead.any(|k| k == StructureKind::Carcass(Carcass::Sheep)));
    }

    #[test]
    fn ducks_keep_to_the_water_and_a_few_hexagons_have_a_pack_or_a_bear() {
        let (w, _) = walker(7, hexagon("marsh"));
        let ducks: Vec<GridPos> = w
            .actors()
            .filter(|(_, a)| a.kind == ActorKind::Duck)
            .map(|(_, a)| a.pos)
            .collect();
        assert!(!ducks.is_empty());
        let wet = ducks.iter().filter(|p| w.water_about(**p) > 0).count();
        assert!(wet * 4 >= ducks.len() * 3, "{wet} of {}", ducks.len());
        for seed in [1, 7, 30] {
            let all: Vec<ActorKind> = map().hexes().flat_map(|h| prowlers(seed, h)).collect();
            for kind in [ActorKind::Wolf, ActorKind::Bear] {
                let n = all.iter().filter(|k| **k == kind).count();
                assert!(n > 1 && n < 60, "{n} {kind:?}");
            }
            assert_eq!(
                all,
                map()
                    .hexes()
                    .flat_map(|h| prowlers(seed, h))
                    .collect::<Vec<_>>()
            );
        }
    }

    /// After dark, with a looter nobody has hurt.
    fn by_night(seed: u64) -> World {
        let mut w = alone(seed);
        w.time += (crate::light::DAY_TURNS + 200) * TURN - w.time % TURN;
        assert!(w.country_night());
        w.quiet = false;
        w.refresh_sight();
        w
    }

    fn wolves(w: &mut World, n: usize) -> Vec<ActorId> {
        let from = w.player().pos;
        (0..n)
            .map(|k| {
                let far = from.offset(6, k as i32 * 2 - 2);
                let at = w.free_near(far, 3).unwrap();
                w.spawn_actor(ActorKind::Wolf, at).unwrap()
            })
            .collect()
    }

    fn put_out_the_light(w: &mut World) {
        while let Some(id) = w.carried_light() {
            w.destroy_item(id);
        }
    }

    #[test]
    fn wolves_run_by_day_and_come_in_by_night() {
        let mut w = alone(7);
        w.quiet = false;
        let wolf = put(&mut w, ActorKind::Wolf, 8);
        let mut events = Vec::new();
        w.creature_turn(wolf, &mut events);
        assert_eq!(w.actor(wolf).mind.state, State::Fleeing);

        let mut w = by_night(7);
        put_out_the_light(&mut w);
        let pack = wolves(&mut w, 3);
        for id in &pack {
            w.actors[id.0 as usize].mind.state = State::Investigating;
            w.actors[id.0 as usize].mind.arrived_at = Some(w.time);
        }
        let mut events = Vec::new();
        let hunts = |w: &World| {
            pack.iter()
                .any(|id| w.actor(*id).mind.state == State::Hunting)
        };
        for turn in 0..RULES.wolf.patience + 10 {
            for id in &pack {
                w.creature_turn(*id, &mut events);
            }
            assert!(!hunts(&w) || turn >= RULES.wolf.patience, "{turn}");
            w.time += TURN;
        }
        assert!(hunts(&w));
        assert!(said(&events, &WORDS.wolves_close));
    }

    #[test]
    fn wolves_do_not_come_to_a_fire() {
        let mut w = by_night(7);
        put_out_the_light(&mut w);
        w.qa_bushcraft("fire");
        let pack = wolves(&mut w, 2);
        let mut events = Vec::new();
        w.start_hunting(pack[0], false, &mut events);
        for _ in 0..RULES.wolf.gives_up + 20 {
            for id in &pack {
                w.creature_turn(*id, &mut events);
                assert_ne!(w.actor(*id).mind.state, State::Hunting);
            }
            w.time += TURN;
        }
        assert!(events.iter().all(|e| !matches!(e, Event::Attack(_))));
        assert_eq!(w.actor(pack[0]).mind.state, State::Idle, "they have gone");
    }

    #[test]
    fn a_bear_stands_up_first() {
        let mut w = alone(7);
        let bear = put(&mut w, ActorKind::Bear, 7);
        w.quiet = false;
        let mut events = Vec::new();
        w.creature_turn(bear, &mut events);
        assert!(w.is_feeding(bear), "the picture of it on its hind legs");
        assert!(said(&events, &WORDS.stands[1].1));
        for _ in 0..40 {
            w.time += TURN;
            w.creature_turn(bear, &mut events);
        }
        assert!(said(&events, &WORDS.stands[1].3));
    }

    #[test]
    fn what_ran_off_is_back_in_the_morning_and_what_was_killed_days_later() {
        let (mut w, _) = walker(7, hexagon("pines"));
        let (deer, all) = (count(&w, ActorKind::Deer), w.actors.len());
        let ids: Vec<ActorId> = w
            .actors()
            .filter(|(_, a)| a.kind == ActorKind::Deer)
            .map(|(id, _)| id)
            .take(3)
            .collect();
        w.actor_mut(ids[0]).alive = false;
        let mut events = Vec::new();
        w.hurt_creature(ids[1], 9, &mut events);
        w.wildlife_turn();
        assert_eq!(count(&w, ActorKind::Deer), deer - 2, "not the same day");
        w.time += DAY * TURN;
        w.wildlife_turn();
        assert_eq!(count(&w, ActorKind::Deer), deer - 1);
        w.time += ActorKind::Deer.way().unwrap().back * DAY * TURN;
        w.wildlife_turn();
        assert_eq!(count(&w, ActorKind::Deer), deer);
        assert_eq!(w.actors.len(), all, "the places of the dead are used again");
        // The carcass did not wait for anyone.
        assert!(w
            .structures()
            .all(|(_, s)| s.gone || !matches!(s.kind, StructureKind::Carcass(_))));
    }

    #[test]
    fn deer_run_from_a_looter_on_their_feet_and_nothing_stops_for_it() {
        let mut w = alone(7);
        let a = put(&mut w, ActorKind::Deer, 10);
        let at = w.actor(a).pos;
        let b = w
            .free_near(at, 2)
            .and_then(|p| w.spawn_actor(ActorKind::Deer, p))
            .unwrap();
        w.quiet = false;
        let mut events = Vec::new();
        w.creature_turn(a, &mut events);
        let state = |w: &World, id| w.actor(id).mind.state;
        assert_eq!(
            (state(&w, a), state(&w, b)),
            (State::Fleeing, State::Fleeing)
        );
        assert!(said(&events, &WORDS.flight[0].2), "{events:?}");
        assert!(!events.iter().any(|e| matches!(e, Event::Spotted(_))));
        let from = w.player().pos;
        for _ in 0..60 {
            w.creature_turn(a, &mut events);
        }
        assert!(!w.actor(a).alive || w.actor(a).pos.distance(from) > 30);
        assert_ne!(state(&w, a), State::Hunting);
        assert!(w.hunter_in_view().is_none());
    }

    #[test]
    fn a_quiet_looter_can_come_close() {
        let mut w = alone(7);
        let deer = put(&mut w, ActorKind::Deer, 8);
        w.quiet = true;
        dice(&mut w, (6, 6));
        let mut events = Vec::new();
        w.creature_turn(deer, &mut events);
        assert_eq!(w.actor(deer).mind.state, State::Idle);
        assert!(events.iter().any(|e| matches!(e, Event::Check(_))));
        // It holds for a while, and then it is rolled again.
        events.clear();
        w.creature_turn(deer, &mut events);
        assert!(!events.iter().any(|e| matches!(e, Event::Check(_))));
        w.time += (UNNOTICED_TURNS + 1) * TURN;
        dice(&mut w, (1, 1));
        w.creature_turn(deer, &mut events);
        assert_eq!(w.actor(deer).mind.state, State::Fleeing);
    }

    #[test]
    fn a_loud_noise_sends_them_all_off_and_a_step_none() {
        let mut w = alone(7);
        let boar = put(&mut w, ActorKind::Boar, 9);
        let here = w.player().pos;
        let mut events = Vec::new();
        w.beast_hears(boar, here, RULES.startle - 1, &mut events);
        assert_eq!(w.actor(boar).mind.state, State::Idle);
        w.beast_hears(boar, here, RULES.startle, &mut events);
        assert_eq!(w.actor(boar).mind.state, State::Fleeing);
    }

    #[test]
    fn a_boar_warns_and_lets_go_or_charges() {
        let mut w = alone(7);
        let boar = put(&mut w, ActorKind::Boar, 6);
        w.quiet = false;
        let mut events = Vec::new();
        w.creature_turn(boar, &mut events);
        assert_eq!(w.actor(boar).mind.state, State::Investigating);
        assert!(said(&events, &WORDS.stands[0].1));
        // Whoever backs off is left alone.
        let was = w.player().pos;
        let away = w.free_near(was.offset(14, 0), 4).unwrap();
        w.player_mut().pos = away;
        if w.actor(boar).pos.distance(away) > 8 {
            w.creature_turn(boar, &mut events);
            assert_eq!(w.actor(boar).mind.state, State::Idle);
        }
        // Whoever stays is not.
        w.player_mut().pos = was;
        w.actor_mut(boar).mind.home = w.actor(boar).pos;
        for _ in 0..40 {
            w.time += TURN;
            w.creature_turn(boar, &mut events);
            if events.iter().any(|e| matches!(e, Event::Attack(_))) {
                break;
            }
        }
        assert!(said(&events, &WORDS.stands[0].3));
        let charged = events.iter().any(
            |e| matches!(e, Event::Attack(a) if a.parts.iter().any(|p| p.label == WORDS.charge)),
        );
        assert!(charged, "it came at a run: {events:?}");
    }

    #[test]
    fn a_boar_gives_up_a_long_chase() {
        let mut w = alone(7);
        let boar = put(&mut w, ActorKind::Boar, 6);
        let mut events = Vec::new();
        w.start_hunting(boar, false, &mut events);
        assert_eq!(w.actor(boar).mind.state, State::Hunting);
        let at = w.actor(boar).pos;
        w.actor_mut(boar).mind.home =
            at.offset(stand(ActorKind::Boar).unwrap().chase as i32 + 2, 0);
        w.creature_turn(boar, &mut events);
        assert_eq!(w.actor(boar).mind.state, State::Idle);
        assert_eq!(w.actor(boar).mind.home, at);
    }

    #[test]
    fn a_fox_takes_a_rabbit_and_is_fed() {
        let mut w = alone(7);
        w.player_mut().health.hungry = false;
        let rabbit = put(&mut w, ActorKind::Rabbit, 20);
        let at = w.free_near(w.actor(rabbit).pos, 1).unwrap();
        let fox = w.spawn_actor(ActorKind::Fox, at).unwrap();
        let mut events = Vec::new();
        w.creature_turn(fox, &mut events);
        assert!(!w.actor(rabbit).alive);
        assert!(
            w.wildlife.killed.is_empty(),
            "nature makes that good itself"
        );
        assert!(w.fox_hunts(fox, &mut events).is_none());
    }

    #[test]
    fn wolves_take_a_sheep_and_the_village_likes_them_dead() {
        let mut w = alone(7);
        let ewe = put(&mut w, ActorKind::Sheep, 20);
        let at = w.free_near(w.actor(ewe).pos, 1).unwrap();
        let wolf = w.spawn_actor(ActorKind::Wolf, at).unwrap();
        let mut events = Vec::new();
        assert!(w.wolves_hunt(wolf, &mut events).is_some());
        assert!(!w.actor(ewe).alive);
        let sheep = StructureKind::Carcass(Carcass::Sheep);
        assert!(w.structures().any(|(_, s)| s.kind == sheep));
        assert!(w.wildlife.killed.is_empty() && !said(&events, &WORDS.marked));
        let other = put(&mut w, ActorKind::Sheep, 20);
        assert!(w.wolves_hunt(wolf, &mut events).is_none(), "fed");
        assert!(w.actor(other).alive);
        // One wolf a day gets about, and no more.
        let thought = w.village_word();
        w.hurt_creature(wolf, 9, &mut events);
        assert!(said(&events, &WORDS.wolf_dead));
        let second = w.spawn_actor(ActorKind::Wolf, at).unwrap();
        w.hurt_creature(second, 9, &mut events);
        assert_eq!(w.village_word(), thought + RULES.wolf.thanks);
    }

    #[test]
    fn a_carcass_is_butchered_for_meat_and_a_hide() {
        let mut w = alone(7);
        let deer = put(&mut w, ActorKind::Deer, 1);
        let at = w.actor(deer).pos;
        let mut events = Vec::new();
        w.hurt_creature(deer, 9, &mut events);
        assert_eq!(w.wildlife.killed.len(), 1);
        w.refresh_sight();
        let (target, act) = w
            .interactions_at(at)
            .into_iter()
            .find(|(_, a)| *a == Interaction::Butcher)
            .expect("it can be butchered");
        let InteractionTarget::Structure(s) = target else {
            panic!("a carcass is a structure");
        };
        for kind in ItemKind::ALL {
            while let Some(i) = w.carried_items().into_iter().find(|i| {
                w.item(*i).kind == *kind && kind.category() == crate::entity::ItemCategory::Weapon
            }) {
                w.destroy_item(i);
            }
        }
        events = w.perform(Action::Interact(target, act));
        assert!(said(&events, &WORDS.no_edge), "{events:?}");
        assert!(w.give(ItemKind::Knife));
        dice(&mut w, (5, 5));
        let turn = w.turn();
        events = w.perform(Action::Interact(target, act));
        assert!(w.structure(s).gone, "{events:?}");
        let near = |w: &World, kind| {
            w.items
                .iter()
                .filter(|i| i.kind == kind && i.location != crate::entity::ItemLocation::Gone)
                .count() as u32
        };
        let way = ActorKind::Deer.way().unwrap();
        assert_eq!(near(&w, ItemKind::RawMeat), way.meat);
        assert_eq!(near(&w, ItemKind::DeerHide), 1);
        assert!(w.turn() >= turn + u64::from(way.turns));
        assert!(w.interactions_at(at).iter().all(|(t, _)| *t != target));
    }

    #[test]
    fn meat_feeds_a_looter_and_raw_meat_turns() {
        let mut w = alone(7);
        w.qa_provisions("empty");
        // The first day was begun on a meal at camp.
        while w.larder().hunger == 0 {
            w.time += DAY * TURN;
            w.player_mut().next_time = w.time;
            w.provisions_turn(&mut Vec::new());
        }
        assert!(w.give(ItemKind::RoastMeat));
        let roast = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::RoastMeat)
            .unwrap();
        let mood = w.mood();
        w.perform(Action::UseItem(roast));
        assert_eq!(w.larder().hunger, 0);
        assert!(w.mood() > mood);
        assert_eq!(w.carried_count(ItemKind::RoastMeat), 0);
        // Raw meat is eaten at dawn if there is nothing better, and what
        // is left of it does not keep.
        for _ in 0..4 {
            assert!(w.give(ItemKind::RawMeat));
        }
        let today = w.today() as u32;
        for i in w.carried_items() {
            if w.item(i).kind == ItemKind::RawMeat {
                w.items[i.0 as usize].fuel = today;
            }
        }
        for left in [4, 3] {
            w.time += DAY * TURN;
            w.provisions_turn(&mut Vec::new());
            assert_eq!(w.larder().hunger, 0);
            assert_eq!(w.carried_count(ItemKind::RawMeat), left);
        }
        w.time += DAY * TURN;
        let mut events = Vec::new();
        w.provisions_turn(&mut events);
        assert!(said(&events, &WORDS.turned));
        assert_eq!(w.carried_count(ItemKind::RawMeat), 0);
    }
}
