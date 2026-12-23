//! The wild animals: deer, rabbits, foxes and boar, in every wood of the
//! country and on the land beside one.
//!
//! A hexagon has the same herds for as long as the game lasts. They are set
//! down out of sight when a looter comes onto it, and once a day after that
//! the gaps are filled: what ran over the edge is back the next morning, what
//! was killed after some days. The numbers are in `data/wildlife.ron`.
//!
//! Three of the four only ever run. They are no danger, nobody walking or
//! working is stopped by the sight of one, and whatever would set a creature
//! of the barrows on the looter sends them off instead ([`World::spook`]).
//! A boar warns, and then it charges; the hunt itself is that of any other
//! creature (`ai.rs`).
//!
//! None of what they do of themselves touches the dice of play: each goes by
//! a stream of its own, as the bogwalkers do.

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
    clear: u32,
    startle: i32,
    herd: u32,
    settle: u64,
    ways: Vec<Way>,
    boar: Boar,
    fox: Fox,
    butcher: Difficulty,
    knife: i32,
    keeps: u64,
    sickens: u32,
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
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Boar {
    near: u32,
    patience: u64,
    chase: u32,
    run_up: usize,
    attack: i32,
    damage: i32,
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
    warns: String,
    calms: String,
    charges: String,
    charge: String,
    fox_kills: String,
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

/// A dead animal on the ground, until somebody has butchered it or the
/// crows and the foxes have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Carcass {
    Stag,
    Hind,
    Rabbit,
    Fox,
    Boar,
}

impl Carcass {
    pub const ALL: [Carcass; 5] = [Self::Stag, Self::Hind, Self::Rabbit, Self::Fox, Self::Boar];

    fn kind(self) -> ActorKind {
        match self {
            Self::Stag | Self::Hind => ActorKind::Deer,
            Self::Rabbit => ActorKind::Rabbit,
            Self::Fox => ActorKind::Fox,
            Self::Boar => ActorKind::Boar,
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
    /// The wild animals, which live by the rules of this module.
    pub const WILD: [ActorKind; 4] = [Self::Deer, Self::Rabbit, Self::Fox, Self::Boar];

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
        self != Self::Boar && Self::WILD.contains(&self)
    }
}

/// Whether a hexagon is woodland.
fn wooded(h: Hex) -> bool {
    let key = &map().ground(h).key;
    RULES.woods.iter().any(|(ground, _)| ground == key)
}

/// How many herds of each kind a hexagon has.
pub fn herds(h: Hex) -> Vec<(ActorKind, u32)> {
    let key = &map().ground(h).key;
    if let Some((_, herds)) = RULES.woods.iter().find(|(ground, _)| ground == key) {
        return herds.clone();
    }
    let near = map().beside(h).iter().filter(|n| wooded(**n)).count() as u32;
    if near == 0 {
        return Vec::new();
    }
    let mut herds = RULES.beside.clone();
    for (kind, more) in &RULES.further {
        match herds.iter_mut().find(|(k, _)| k == kind) {
            Some((_, n)) => *n += more * (near - 1),
            None => herds.push((*kind, more * (near - 1))),
        }
    }
    herds
}

/// The herds of a hexagon, each with its size: the same for as long as the
/// game lasts.
fn roll_call(seed: u64, h: Hex) -> Vec<(ActorKind, u32)> {
    let mut rng = stage_rng(
        seed ^ (h as u64 + 1).wrapping_mul(0xA24B_AED4_963E_E407),
        "wild herds",
    );
    let mut all = Vec::new();
    for (kind, n) in herds(h) {
        let (least, most) = kind.stats().map_or((1, 1), |s| s.group);
        for _ in 0..n {
            all.push((kind, rng.range(least as i32, most as i32) as u32));
        }
    }
    all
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
        (0..60)
            .map(|_| {
                GridPos::new(
                    SURFACE,
                    rng.range(ground::RIM, ground::WIDTH - ground::RIM - 1),
                    rng.range(ground::RIM, ground::HEIGHT - ground::RIM - 1),
                )
            })
            .filter(|at| self.wild_spot(*at))
            .take(5)
            .map(|at| {
                let trees = (-5..=5)
                    .flat_map(|dy| (-5..=5).map(move |dx| (at.x + dx, at.y + dy)))
                    .filter(|&(x, y)| level.tile(x, y).growth().is_some())
                    .count() as i32;
                let cover = match kind {
                    ActorKind::Rabbit => -trees,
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
    }

    /// Whether a deer is a stag. The rest are hinds.
    pub fn is_stag(&self, id: ActorId) -> bool {
        self.actor(id).kind == ActorKind::Deer && id.0.is_multiple_of(3)
    }

    /// Whether an animal has its nose in the grass just now, for whoever
    /// draws it.
    pub fn is_feeding(&self, id: ActorId) -> bool {
        let a = self.actor(id);
        a.kind.way().is_some()
            && a.mind.state == State::Idle
            && !(self.turn() / 7 + u64::from(id.0) * 5).is_multiple_of(3)
    }

    /// Whether an animal can go about without a sound for the log: one that
    /// is not running, and one too small to hear.
    pub(crate) fn treads_softly(&self, id: ActorId) -> bool {
        let a = self.actor(id);
        match a.kind {
            ActorKind::Rabbit | ActorKind::Fox => true,
            ActorKind::Deer | ActorKind::Boar => {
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
        let modifiers = self.stealth_modifiers(id);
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
                if safe || here.distance(self.actor(id).mind.home) > RULES.boar.chase {
                    self.settle_down(id);
                    events.push(Event::Lost(id));
                    if self.wild_news(id) {
                        say(events, &WORDS.calms);
                    }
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
        if way.kind == ActorKind::Boar && self.village_tile(player).is_none() {
            if let Some(spent) = self.boar_warns(id, way, events) {
                return Some(spent);
            }
        } else if way.kind != ActorKind::Boar && self.beast_notices(id, way, events) {
            self.take_flight(id, player, events);
            return Some(1);
        }
        let spent = match way.kind {
            ActorKind::Rabbit => self.fears_the_fox(id, events),
            ActorKind::Fox => self.fox_hunts(id, events),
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
        self.move_creature(id, to, events);
        // One that is hurt goes at half the pace.
        cost::STEP * (1 + u32::from(self.actor(id).hits_taken > 0))
    }

    /// A boar turns to face whoever comes near, and charges if they do not
    /// take the hint.
    fn boar_warns(&mut self, id: ActorId, way: &Way, events: &mut Vec<Event>) -> Option<u32> {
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
                    sound: Sound::BoarGrunt,
                    at: here,
                });
                // Said whatever they are at: this one is a danger.
                say(events, &WORDS.warns);
            }
            return Some(cost::STEP * 2);
        }
        if far > way.shy + 1 || !self.creature_sees_player(id) {
            self.settle_down(id);
            if self.wild_news(id) {
                say(events, &WORDS.calms);
            }
            return None;
        }
        let since = self.actor(id).mind.arrived_at.unwrap_or(now);
        if far <= RULES.boar.near || now.saturating_sub(since) > RULES.boar.patience * TURN {
            self.actors[id.0 as usize].mind.home = here;
            self.actors[id.0 as usize].mind.leg = 0;
            self.start_hunting(id, true, events);
            return Some(1);
        }
        self.actors[id.0 as usize].facing_right = player.x >= here.x;
        Some(cost::WAIT)
    }

    pub(crate) fn boar_line() -> &'static str {
        &WORDS.charges
    }

    /// What a boar's run gives its blow: to hit, and damage. Spent by the
    /// asking.
    pub(crate) fn spend_charge(&mut self, id: ActorId) -> Option<(Modifier, i32)> {
        let animal = &mut self.actors[id.0 as usize];
        if animal.kind != ActorKind::Boar {
            return None;
        }
        let run = std::mem::take(&mut animal.mind.leg);
        let r = &RULES.boar;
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

    fn fears_the_fox(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let here = self.actor(id).pos;
        let fox = self.nearest(ActorKind::Fox, here, RULES.fox.feared)?;
        let from = self.actor(fox).pos;
        self.whim(id)
            .percent(RULES.fox.wary)
            .then(|| self.take_flight(id, from, events))
            .map(|()| 1)
    }

    fn fox_hunts(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        let r = &RULES.fox;
        let fed = self.actor(id).mind.arrived_at;
        if fed.is_some_and(|at| self.time < at + r.fed * TURN) {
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
        self.actors[rabbit.0 as usize].alive = false;
        self.settle_down(id);
        self.actors[id.0 as usize].mind.arrived_at = Some(self.time);
        Some(cost::STEP * 2)
    }

    // ---- what is to be had of them -----------------------------------------

    /// An animal has been brought down, by whoever or whatever.
    pub(crate) fn beast_falls(&mut self, id: ActorId, at: GridPos) {
        let kind = self.actor(id).kind;
        let carcass = match kind {
            ActorKind::Deer if self.is_stag(id) => Carcass::Stag,
            ActorKind::Deer => Carcass::Hind,
            ActorKind::Rabbit => Carcass::Rabbit,
            ActorKind::Fox => Carcass::Fox,
            _ => Carcass::Boar,
        };
        let today = self.today();
        self.wildlife.killed.push((kind, today));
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
            what.push(format!("a {}", way.hide.name()));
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
        let raw = self.item(id).kind == ItemKind::RawMeat;
        let label = if raw {
            &WORDS.eat_raw
        } else {
            &WORDS.eat_roast
        };
        if self.has_eaten() {
            return (label.clone(), WORDS.eaten.clone(), false);
        }
        let note = if raw {
            WORDS.eat_raw_note.clone()
        } else {
            let n = crate::provisions::rules().ration_stamina;
            WORDS.eat_roast_note.replace("{n}", &n.to_string())
        };
        (label.clone(), note, true)
    }

    pub(crate) fn eat_meat(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let raw = self.item(id).kind == ItemKind::RawMeat;
        self.use_up(id);
        let gained = self.meal_of_meat(raw);
        if raw {
            say(events, &WORDS.ate_raw);
            self.raw_meat_tells(events);
        } else {
            say(events, WORDS.ate_roast.replace("{n}", &gained.to_string()));
        }
        crate::provisions::rules().eat_turns * cost::STEP
    }

    fn raw_meat_tells(&mut self, events: &mut Vec<Event>) {
        if self.play_rng.percent(RULES.sickens) {
            say(events, &WORDS.sick);
            self.last_harm = "raw meat".into();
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
        let raw = kind == ItemKind::RawMeat;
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

    /// "KIND N" sets N of a kind down so many tiles east of the looter in
    /// plain view, "KIND N FAR" at that distance, "fell KIND" leaves a dead
    /// one beside them.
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
            let Some(at) = self.free_near_where(self.player().pos, 1, bare) else {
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
                for kind in ActorKind::WILD {
                    assert!(
                        here.iter().any(|(k, n)| *k == kind && *n > 0),
                        "{h} {kind:?}"
                    );
                }
                kinds[usize::from(!wooded(h))] += 1;
            } else {
                assert!(here.is_empty());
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
                assert!(whole > 0);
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
    fn the_land_beside_a_wood_has_some_and_a_bare_moor_none() {
        let m = map();
        let beside = m
            .hexes()
            .find(|h| open(*h) && !wooded(*h) && !herds(*h).is_empty())
            .unwrap();
        let (w, _) = walker(3, beside);
        assert!(ActorKind::WILD.iter().all(|k| count(&w, *k) > 0));
        let bare = m
            .hexes()
            .find(|h| open(*h) && herds(*h).is_empty())
            .unwrap();
        let (w, _) = walker(3, bare);
        assert!(ActorKind::WILD.iter().all(|k| count(&w, *k) == 0));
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
        assert!(said(&events, &WORDS.warns));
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
        assert!(said(&events, &WORDS.charges));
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
        w.actor_mut(boar).mind.home = at.offset(RULES.boar.chase as i32 + 2, 0);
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
