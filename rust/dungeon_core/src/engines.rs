//! The builders' engines: traps that go on working, or that set something
//! going which takes its time.
//!
//! The **swinging blade** and the **grave fire** work in plain sight, by the
//! clock: one tile, or a row of them, on every third or fourth turn. What
//! will be struck when the looter has made their next move is marked
//! ([`World::struck_next`]), so there is nothing to roll for whoever picks
//! their time. The **rolling stone** is let go by a plate, once, and comes
//! down its passage faster than a looter walks. The **volley** comes down
//! the whole line from a stone face at the end of it, four times over.
//! The **cracked floor** bears one step, over a chasm (`drop.rs`).
//!
//! Each is a [`Trap`](crate::trap::Trap) like any other: found, stepped
//! over, made safe. An [`Engine`] says where it reaches and how far it has
//! got. Whoever stands there is struck, and the dead do not look: they can
//! be led through. A hired hand and the dog mind where they are going.
//!
//! [`place`] sets them in the straight passages of a finished field, on a
//! stream of its own, so that fields are laid out as they always were.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::actor::ActorId;
use crate::combat::Family;
use crate::field::{stage_rng, CRYPTS};
use crate::geom::GridPos;
use crate::maze::MAZE;
use crate::noise::{self, Sound};
use crate::tile::Tile;
use crate::trap::TrapKind;
use crate::world::{Event, World};
use crate::wound::Location;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Rules {
    blade: Beat,
    fire: Beat,
    stone: Stone,
    volley: Volley,
    pub fall: Fall,
    pub span: SpanRules,
    places: Vec<Place>,
}

#[derive(Debug, Deserialize)]
struct Beat {
    every: u64,
    harm: i32,
    hits: u32,
}

#[derive(Debug, Deserialize)]
struct Stone {
    speed: u16,
    harm: i32,
    hits: u32,
    loud: i32,
}

#[derive(Debug, Deserialize)]
struct Volley {
    every: u16,
    flights: u16,
    harm: i32,
    hits: u32,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Fall {
    /// For one floor, two, three, four and more.
    pub harm: [i32; 4],
    pub hits: u32,
    pub dread: i32,
}

#[derive(Debug, Deserialize)]
pub(crate) struct SpanRules {
    pub grip_stamina: i32,
    pub topple: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Place {
    kind: TrapKind,
    tiers: (u8, u8),
    least: usize,
    share: u32,
    most: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Words {
    blade_cuts: String,
    blade_missed: String,
    blade_creature: String,
    fire_burns: String,
    fire_missed: String,
    fire_creature: String,
    stone_loosed: String,
    stone_hits: String,
    stone_missed: String,
    stone_creature: String,
    stone_rests: String,
    stone_falls: String,
    stone_heard: String,
    volley_loosed: String,
    volley_hits: String,
    volley_missed: String,
    volley_shield: String,
    volley_creature: String,
    volley_spent: String,
    pub stepped_over: String,
    pub not_stepped_over: String,
    cracks: String,
    gives: String,
    pub edge: (String, String),
    pub plank_bends: String,
    pub steps_out: String,
    pub wavers: String,
    pub grips: String,
    pub slips: String,
    pub falls: (String, String),
    pub falls_wet: String,
    pub storey: String,
    pub storeys: String,
    pub knocked: String,
    pub creature_falls: String,
    pub creature_shoved: String,
    pub drops: String,
    pub travel_stops: String,
    floor: String,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/engines.ron")).expect("data/engines.ron")
});

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(&crate::text::fill(include_str!(
        "../../../data/text/engines.ron"
    )))
    .expect("data/text/engines.ron")
});

pub(crate) fn rules() -> &'static Rules {
    &RULES
}

pub(crate) fn words() -> &'static Words {
    &WORDS
}

/// Set going in this very move: the looter has one more before it works.
const FRESH: u16 = u16::MAX;
/// A floor of a sunk tomb by name, counted from the first under its crypt.
pub fn floor_name(tomb: &str, floor: usize) -> String {
    WORDS
        .floor
        .replace("{tomb}", tomb)
        .replace("{n}", &floor.to_string())
}

/// How far off the engines are worked, in tiles.
const NEAR: u32 = 40;
/// The most turns gone over at once: nobody stands under a blade longer.
const CATCH_UP: u64 = 40;

impl TrapKind {
    /// Works by the clock and in plain sight: nobody has to find it, and
    /// nobody is kept from walking there.
    pub fn is_open_work(self) -> bool {
        matches!(self, Self::Pendulum | Self::GraveFire)
    }

    /// Set off by a plate that somebody who knows of it can step over.
    pub fn has_plate(self) -> bool {
        matches!(self, Self::RollingStone | Self::Volley)
    }

    pub(crate) fn is_engine(self) -> bool {
        self.is_open_work() || self.has_plate() || self == Self::Cracked
    }

    /// Turns from one stroke to the next, for what works by the clock.
    fn every(self) -> Option<u64> {
        match self {
            Self::Pendulum => Some(RULES.blade.every),
            Self::GraveFire => Some(RULES.fire.every),
            _ => None,
        }
    }
}

/// Where a trap that goes on working reaches, and how far it has got.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Engine {
    /// Its number among the traps.
    pub(crate) trap: u32,
    /// The tiles it strikes, in the order something travels along them.
    pub(crate) track: Vec<GridPos>,
    /// Which turn of its round it strikes on.
    pub(crate) phase: u8,
    /// Set going by a plate or a foot: tiles rolled, or turns gone.
    pub(crate) run: Option<u16>,
}

/// The engines of the ground in hand.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Engines {
    pub(crate) works: Vec<Engine>,
    /// The burials nothing on the surface tells of (`unmarked.rs`).
    pub(crate) unmarked: Vec<crate::unmarked::Unmarked>,
    /// The tomb with a chasm in it that is under this ground (`shafts.rs`).
    pub(crate) sunk: Option<crate::wayside::Tomb>,
    /// Hurt on a narrow way, and not yet steady or gone (`drop.rs`).
    pub(crate) rocked: Vec<ActorId>,
}

fn say(events: &mut Vec<Event>, line: &str) {
    events.push(Event::Message(line.into()));
}

impl World {
    /// Builds an engine. The looter sees what works in the open.
    pub(crate) fn add_engine(
        &mut self,
        kind: TrapKind,
        plate: GridPos,
        track: Vec<GridPos>,
        phase: u8,
        tier: u8,
    ) -> usize {
        let trap = self.add_trap(kind, plate, tier);
        self.traps[trap].found = kind.is_open_work();
        self.engines.works.push(Engine {
            trap: trap as u32,
            track,
            phase,
            run: None,
        });
        trap
    }

    pub(crate) fn engine_of(&self, trap: usize) -> Option<usize> {
        let works = &self.engines.works;
        works.iter().position(|e| e.trap as usize == trap)
    }

    /// Whether an engine strikes on a turn of the world by the clock.
    fn strikes_on(&self, engine: &Engine, turn: u64) -> bool {
        let trap = &self.traps[engine.trap as usize];
        trap.kind
            .every()
            .is_some_and(|n| !trap.disarmed && turn % n == u64::from(engine.phase) % n)
    }

    /// The turns left before a trap that works by the clock strikes again,
    /// from one to all of its round: for its picture.
    pub fn strikes_in(&self, trap: usize) -> Option<u64> {
        let engine = &self.engines.works[self.engine_of(trap)?];
        (1..=self.traps[trap].kind.every()?).find(|n| self.strikes_on(engine, self.turn() + n))
    }

    /// The tiles something will come down on when the looter has made
    /// their next move, as far as they can see it coming.
    pub fn struck_next(&self) -> Vec<GridPos> {
        let here = self.player().pos;
        let mut out = Vec::new();
        for e in &self.engines.works {
            let trap = &self.traps[e.trap as usize];
            if trap.pos.level != here.level || e.track.iter().all(|p| p.distance(here) > NEAR) {
                continue;
            }
            match (trap.kind, e.run) {
                (kind, _) if kind.is_open_work() => {
                    if self.strikes_on(e, self.turn() + 1) {
                        out.extend(&e.track);
                    }
                }
                (TrapKind::RollingStone, Some(at)) => {
                    let ahead = e.track.iter().skip(at as usize);
                    out.extend(ahead.take(RULES.stone.speed as usize + 1));
                }
                (TrapKind::Volley, Some(gone)) if (gone + 1) % RULES.volley.every == 1 => {
                    out.extend(&e.track);
                }
                (TrapKind::Cracked, Some(_)) => out.extend(&e.track),
                _ => {}
            }
        }
        out
    }

    /// The tiles an engine strikes.
    pub fn track_of(&self, trap: usize) -> &[GridPos] {
        self.engine_of(trap)
            .map_or(&[], |n| &self.engines.works[n].track)
    }

    /// Whether arrows have flown in the turn that has just gone by.
    pub fn volley_flies(&self) -> bool {
        self.engines.works.iter().any(|e| {
            self.traps[e.trap as usize].kind == TrapKind::Volley
                && e.run
                    .is_some_and(|gone| gone != FRESH && gone % RULES.volley.every == 1)
        })
    }

    /// The stones that are rolling, by the number of their trap, and where.
    pub fn rolling_stones(&self) -> Vec<(usize, GridPos)> {
        let works = self.engines.works.iter();
        works
            .filter(|e| self.traps[e.trap as usize].kind == TrapKind::RollingStone)
            .filter_map(|e| Some((e.trap as usize, *e.track.get(e.run? as usize)?)))
            .collect()
    }

    /// The stone faces the arrows come from, with the way they look: those
    /// whose plate the looter knows of.
    pub fn stone_faces(&self) -> Vec<(GridPos, (i32, i32), bool)> {
        let works = self.engines.works.iter();
        works
            .filter(|e| {
                let t = &self.traps[e.trap as usize];
                t.kind == TrapKind::Volley && t.found && e.track.len() > 1
            })
            .map(|e| {
                let (a, b) = (e.track[0], e.track[1]);
                let look = (b.x - a.x, b.y - a.y);
                (a.offset(-look.0, -look.1), look, e.run.is_some())
            })
            .collect()
    }

    /// Whether a tile is under something that works by the clock.
    pub(crate) fn under_a_work(&self, at: GridPos) -> bool {
        self.engines.works.iter().any(|e| {
            let t = &self.traps[e.trap as usize];
            t.kind.is_open_work() && !t.disarmed && e.track.contains(&at)
        })
    }

    /// A plate goes down, a cracked stone takes a weight, or a hand slips
    /// in the works.
    pub(crate) fn spring_engine(&mut self, trap: usize, events: &mut Vec<Event>) {
        let Some(n) = self.engine_of(trap) else {
            return;
        };
        let t = words();
        match self.traps[trap].kind {
            TrapKind::RollingStone => say(events, &t.stone_loosed),
            TrapKind::Volley => say(events, &t.volley_loosed),
            TrapKind::Cracked => say(events, &t.cracks),
            // Whoever was at its pin has it come at them.
            kind => {
                let near = self.player().pos.is_adjacent(self.traps[trap].pos);
                if near {
                    self.strike_looter(kind, events);
                }
                return;
            }
        }
        self.engines.works[n].run = Some(FRESH);
    }

    /// Everything the engines do in the turns that have just gone by.
    pub(crate) fn engines_turn(&mut self, turns: u32, events: &mut Vec<Event>) {
        if self.engines.works.is_empty() {
            return;
        }
        let here = self.player().pos;
        let near: Vec<usize> = (0..self.engines.works.len())
            .filter(|n| {
                let e = &self.engines.works[*n];
                let close = |p: &GridPos| p.level == here.level && p.distance(here) <= NEAR;
                let off = self.traps[e.trap as usize].disarmed;
                e.run.is_some()
                    || !off && (e.track.first(), e.track.last()) != (None, None) && {
                        e.track.first().is_some_and(close) || e.track.last().is_some_and(close)
                    }
            })
            .collect();
        let now = self.turn();
        let (fresh, near): (Vec<usize>, Vec<usize>) = near
            .into_iter()
            .partition(|n| self.engines.works[*n].run == Some(FRESH));
        for n in fresh {
            self.engines.works[n].run = Some(0);
        }
        for turn in now + 1 - u64::from(turns).min(CATCH_UP)..=now {
            for n in &near {
                if self.over.is_none() {
                    self.work_engine(*n, turn, events);
                }
            }
        }
    }

    fn work_engine(&mut self, n: usize, turn: u64, events: &mut Vec<Event>) {
        let engine = self.engines.works[n].clone();
        let kind = self.traps[engine.trap as usize].kind;
        if kind.is_open_work() {
            if self.strikes_on(&engine, turn) {
                if turn == self.turn() {
                    let sound = match kind {
                        TrapKind::Pendulum => Sound::Swing,
                        _ => Sound::FlameLit,
                    };
                    if engine.track.iter().any(|p| self.is_visible(*p)) {
                        noise::cue(events, sound, engine.track[0]);
                    }
                }
                for at in &engine.track {
                    self.strike_at(*at, kind, events);
                }
            }
            return;
        }
        let Some(run) = engine.run else {
            return;
        };
        self.engines.works[n].run = match kind {
            TrapKind::RollingStone => self.roll_on(&engine, run, events),
            TrapKind::Volley => {
                let gone = run + 1;
                if gone % RULES.volley.every == 1 {
                    self.fly(&engine, events);
                }
                let spent = gone >= RULES.volley.every * RULES.volley.flights;
                if spent && engine.track.iter().any(|p| self.is_visible(*p)) {
                    say(events, &words().volley_spent);
                }
                (!spent).then_some(gone)
            }
            _ => {
                let at = self.traps[engine.trap as usize].pos;
                self.traps[engine.trap as usize].disarmed = true;
                if self.is_visible(at) {
                    say(events, &words().gives);
                }
                self.open_chasm(at, events);
                None
            }
        };
    }

    /// The stone goes on along its track. Comes back with where it has got
    /// to, or nothing when it has come to its end.
    fn roll_on(&mut self, engine: &Engine, from: u16, events: &mut Vec<Event>) -> Option<u16> {
        let seen = |w: &World| engine.track.iter().any(|p| w.is_visible(*p));
        let mut at = from;
        for _ in 0..RULES.stone.speed {
            let next = engine.track.get(at as usize + 1).copied();
            let shut = next.is_none_or(|p| {
                self.levels[p.level].tile(p.x, p.y) != Tile::Chasm && !self.is_passable(p)
            });
            let Some(pos) = next.filter(|_| !shut) else {
                let end = engine.track[at as usize];
                self.make_noise(
                    end,
                    RULES.stone.loud + 2,
                    Sound::RubbleFall,
                    ActorId::PLAYER,
                    false,
                    events,
                );
                let t = words();
                say(
                    events,
                    if seen(self) {
                        &t.stone_rests
                    } else {
                        &t.stone_heard
                    },
                );
                return None;
            };
            at += 1;
            if self.levels[pos.level].tile(pos.x, pos.y) == Tile::Chasm {
                let foot = self.floor_under(pos).unwrap_or(pos);
                self.make_noise(
                    foot,
                    RULES.stone.loud + 2,
                    Sound::RubbleFall,
                    ActorId::PLAYER,
                    false,
                    events,
                );
                say(events, &words().stone_falls);
                return None;
            }
            self.strike_at(pos, TrapKind::RollingStone, events);
            if self.over.is_some() {
                return None;
            }
        }
        let pos = engine.track[at as usize];
        let loud = RULES.stone.loud;
        self.make_noise(pos, loud, Sound::RubbleFall, ActorId::PLAYER, false, events);
        Some(at)
    }

    /// One flight of arrows: into the first body on the line.
    fn fly(&mut self, engine: &Engine, events: &mut Vec<Event>) {
        noise::cue(events, Sound::DartTrap, engine.track[0]);
        for at in &engine.track {
            let chasm = self.levels[at.level].tile(at.x, at.y) == Tile::Chasm;
            if !chasm && !self.is_passable(*at) {
                return;
            }
            if self.strike_at(*at, TrapKind::Volley, events) {
                return;
            }
        }
    }

    /// Whoever stands on a tile is struck. Comes back with whether anybody
    /// did.
    fn strike_at(&mut self, at: GridPos, kind: TrapKind, events: &mut Vec<Event>) -> bool {
        if self.player().pos == at {
            self.strike_looter(kind, events);
            return true;
        }
        let Some(id) = self.actor_at(at) else {
            return false;
        };
        let Some(stats) = self.actor(id).kind.stats() else {
            return false;
        };
        if self.hand_of(id).is_some() || stats.family == Family::Spirit || stats.swarm {
            return false;
        }
        let t = words();
        let (hits, line) = match kind {
            TrapKind::Pendulum => (RULES.blade.hits, &t.blade_creature),
            TrapKind::GraveFire => (RULES.fire.hits, &t.fire_creature),
            TrapKind::RollingStone => (RULES.stone.hits, &t.stone_creature),
            _ => (RULES.volley.hits, &t.volley_creature),
        };
        if self.is_visible(at) {
            say(events, &line.replace("{name}", self.actor(id).kind.name()));
        }
        self.hurt_by(id, hits, false, events);
        true
    }

    fn strike_looter(&mut self, kind: TrapKind, events: &mut Vec<Event>) {
        let t = words();
        // The rolls and the harm are told after what they are about.
        let (line, missed, harm, armoured) = match kind {
            TrapKind::Pendulum => (&t.blade_cuts, &t.blade_missed, RULES.blade.harm, true),
            TrapKind::GraveFire => (&t.fire_burns, &t.fire_missed, RULES.fire.harm, false),
            TrapKind::RollingStone => (&t.stone_hits, &t.stone_missed, RULES.stone.harm, false),
            _ => (&t.volley_hits, &t.volley_missed, RULES.volley.harm, true),
        };
        if kind == TrapKind::Volley && self.player().guarding && self.shield_held() {
            say(events, &t.volley_shield);
            return;
        }
        if kind == TrapKind::GraveFire && self.fire_is_nothing(events) {
            return;
        }
        let clear = self.avoid_roll(kind, false, events);
        if clear {
            say(events, missed);
            return;
        }
        say(events, line);
        let location = match kind {
            TrapKind::GraveFire => Location::Legs,
            TrapKind::RollingStone => Location::Body,
            _ => Location::from_d6(self.play_rng.range(1, 6) as u32),
        };
        self.trap_harm(kind, harm, location, armoured, events);
    }
}

// ---- in a new field ------------------------------------------------------

/// A straight passage one tile wide: its tiles in order, along x or y.
fn passages(w: &World, level: usize) -> Vec<Vec<GridPos>> {
    let map = &w.levels[level];
    let taken: std::collections::HashSet<GridPos> = w.traps.iter().map(|t| t.pos).collect();
    let floor = |p: GridPos| {
        matches!(
            map.tile(p.x, p.y),
            Tile::StoneFloor { .. } | Tile::EarthFloor
        )
    };
    let solid = |p: GridPos| matches!(map.tile(p.x, p.y), Tile::Wall(_) | Tile::Void);
    let fits = |p: GridPos, (dx, dy): (i32, i32)| {
        floor(p)
            && solid(p.offset(dy, dx))
            && solid(p.offset(-dy, -dx))
            && map.cell(p.x, p.y).is_some_and(|c| !c.has_entities())
            && !taken.contains(&p)
    };
    let mut out = Vec::new();
    for (dx, dy) in [(1, 0), (0, 1)] {
        for y in 1..map.height - 1 {
            for x in 1..map.width - 1 {
                let p = GridPos::new(level, x, y);
                if !fits(p, (dx, dy)) || fits(p.offset(-dx, -dy), (dx, dy)) {
                    continue;
                }
                let mut run = vec![p];
                while run.len() < 24 {
                    let next = run[run.len() - 1].offset(dx, dy);
                    if !fits(next, (dx, dy)) {
                        break;
                    }
                    run.push(next);
                }
                if run.len() >= 5 {
                    out.push(run);
                }
            }
        }
    }
    out
}

/// Sets the engines in the passages of a new field.
pub(crate) fn place(w: &mut World, seed: u64) {
    let mut rng = stage_rng(seed, "engines");
    let mut there: BTreeMap<(usize, u16, usize), u32> = BTreeMap::new();
    let busy: std::collections::HashSet<GridPos> = w
        .actors()
        .filter(|(_, a)| a.alive)
        .map(|(_, a)| a.pos)
        .collect();
    for level in CRYPTS..=MAZE.min(w.levels.len() - 1) {
        if Some(level) == w.camp.level {
            continue;
        }
        for mut run in passages(w, level) {
            let zone = w.zone_at(run[0]);
            if zone == 0
                || run
                    .iter()
                    .any(|p| busy.contains(p) || w.zone_at(*p) != zone)
            {
                continue;
            }
            // What a mound shows for its hazards on the outside holds here.
            if level == CRYPTS
                && w.burial_profile_at(run[0])
                    .is_some_and(|p| p.hazards == crate::burials::Hazards::Clear)
            {
                continue;
            }
            // Nobody sets a blade before the first door.
            if level == CRYPTS
                && w.mounds.get(zone as usize - 1).is_none_or(|m| {
                    m.1 == crate::gen::MoundState::Plundered
                        || m.0.distance(GridPos { level: 0, ..run[0] }) < 6
                })
            {
                continue;
            }
            let tier = if level == CRYPTS {
                w.mound_info(zone as usize - 1).map_or(1, |m| m.tier)
            } else {
                w.district_at(run[0]).map_or(1, |d| d.tier)
            };
            let mut lot = rng.range(0, 99) as u32;
            if rng.percent(50) {
                run.reverse();
            }
            let Some((n, row)) = RULES.places.iter().enumerate().find(|(n, row)| {
                if !(row.tiers.0..=row.tiers.1).contains(&tier)
                    || run.len() < row.least
                    || there
                        .get(&(level, zone, *n))
                        .is_some_and(|k| *k >= row.most)
                {
                    return false;
                }
                let hit = lot < row.share;
                lot = lot.saturating_sub(row.share);
                hit
            }) else {
                continue;
            };
            if w.set_engine(row.kind, &run, tier, &mut rng) {
                *there.entry((level, zone, n)).or_default() += 1;
            }
        }
    }
}

impl World {
    /// Sets one engine in a passage, if it goes in it.
    fn set_engine(
        &mut self,
        kind: TrapKind,
        run: &[GridPos],
        tier: u8,
        rng: &mut crate::rng::Rng,
    ) -> bool {
        let last = run.len() - 1;
        let (dx, dy) = (run[1].x - run[0].x, run[1].y - run[0].y);
        match kind {
            TrapKind::Pendulum => {
                // Two or three with a tile to wait on between them.
                let count = (run.len() / 3).min(3);
                let first = rng.range(1, (run.len() - 2 * count) as i32) as usize;
                for n in 0..count {
                    let at = run[first + 2 * n];
                    let phase = rng.range(0, RULES.blade.every as i32 - 1) as u8;
                    self.add_engine(kind, at, vec![at], phase, tier);
                }
                true
            }
            TrapKind::GraveFire => {
                let first = rng.range(1, last as i32 - 3) as usize;
                let track = run[first..first + 3].to_vec();
                self.add_engine(kind, run[first + 1], track, 0, tier);
                true
            }
            TrapKind::RollingStone => {
                // It stops where the passage ends, and the plate is near
                // enough to that end to get round the corner.
                let beyond = run[last].offset(dx, dy);
                if !self.is_passable(beyond) && self.door_to_open(beyond).is_none() {
                    return false;
                }
                let plate = run[last - rng.range(1, 3) as usize];
                self.add_engine(kind, plate, run.to_vec(), 0, tier);
                true
            }
            TrapKind::Volley => {
                // The face looks out of the wall the passage runs up to,
                // over the corner or the end of the room before it.
                let plate = run[rng.range(last as i32 / 2, last as i32 - 1) as usize];
                let mut track = run.to_vec();
                loop {
                    let back = track[0].offset(-dx, -dy);
                    match self.levels[back.level].tile(back.x, back.y) {
                        Tile::Wall(_) => break,
                        Tile::StoneFloor { .. } | Tile::EarthFloor
                            if track.len() < run.len() + 9 && self.is_passable(back) =>
                        {
                            track.insert(0, back);
                        }
                        _ => return false,
                    }
                }
                self.add_engine(kind, plate, track, 0, tier);
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::actor::ActorKind;
    use crate::background::Background;
    use crate::geom::Dir8;
    use crate::map::Level;

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn told(events: &[Event]) -> String {
        let mut out = String::new();
        for e in events {
            if let Event::Message(m) = e {
                out.push_str(m);
                out.push(' ');
            }
        }
        out
    }

    /// A passage twenty long with a place to step aside at each end, and
    /// two levels under it: a floor, and nothing (the camp's).
    fn passage() -> World {
        let mut w = World::from_rows(
            &[
                "########################",
                "#..####################",
                "#......................#",
                "#..#################...#",
                "########################",
            ],
            Background::Warrior,
            5,
        );
        for _ in 0..2 {
            let mut l = Level::new(24, 5);
            for y in 1..4 {
                for x in 1..23 {
                    l.set_tile(x, y, Tile::EarthFloor);
                }
            }
            w.levels.push(l);
            w.alarm_x100.push(0);
        }
        w.no_wandering = true;
        w.player_mut().pos = at(1, 2);
        w.refresh_sight();
        w
    }

    fn track(from: i32, to: i32) -> Vec<GridPos> {
        if from < to {
            (from..=to).map(|x| at(x, 2)).collect()
        } else {
            (to..=from).rev().map(|x| at(x, 2)).collect()
        }
    }

    #[test]
    fn a_swinging_blade_strikes_on_every_third_turn_and_says_so_before() {
        let mut w = passage();
        w.add_engine(TrapKind::Pendulum, at(6, 2), vec![at(6, 2)], 0, 2);
        w.player_mut().pos = at(4, 2);
        w.player_mut().stamina = 10;
        let rat = w.spawn_actor(ActorKind::Shambler, at(6, 2)).unwrap();
        let mut struck = Vec::new();
        for _ in 0..9 {
            let warned = w.struck_next().contains(&at(6, 2));
            w.actors[rat.0 as usize].pos = at(6, 2);
            w.actors[rat.0 as usize].hits_taken = 0;
            let mut events = Vec::new();
            w.time += crate::schedule::TURN;
            w.engines_turn(1, &mut events);
            let hit = w.actor(rat).hits_taken > 0;
            assert_eq!(hit, warned, "it comes when it is seen to come");
            struck.push(hit);
        }
        assert_eq!(struck.iter().filter(|s| **s).count(), 3);
    }

    #[test]
    fn nobody_is_kept_from_walking_under_a_blade_and_nobody_sets_it_off() {
        let mut w = passage();
        let id = w.add_engine(TrapKind::Pendulum, at(3, 2), vec![at(3, 2)], 0, 2);
        assert!(w.traps()[id].found);
        w.player_mut().pos = at(2, 2);
        while w.struck_next().contains(&at(3, 2)) {
            w.perform(Action::Wait);
        }
        let log = told(&w.perform(Action::Move(Dir8::E)));
        assert_eq!(w.player().pos, at(3, 2), "{log}");
        assert!(!w.traps()[id].sprung);
        assert_eq!(w.player().health.penalty(), 0);
    }

    #[test]
    fn a_blade_that_is_made_safe_hangs_still() {
        let mut w = passage();
        let id = w.add_engine(TrapKind::Pendulum, at(3, 2), vec![at(3, 2)], 0, 2);
        w.traps[id].disarmed = true;
        for _ in 0..4 {
            assert!(w.struck_next().is_empty());
            w.perform(Action::Wait);
        }
        assert_eq!(w.strikes_in(id), None);
    }

    #[test]
    fn the_plate_lets_the_stone_go_once_and_it_runs_the_whole_way() {
        let mut w = passage();
        let id = w.add_engine(TrapKind::RollingStone, at(18, 2), track(4, 22), 0, 2);
        w.player_mut().pos = at(17, 2);
        let log = told(&w.perform(Action::Move(Dir8::E)));
        assert!(log.contains("sinks under your heel"), "{log}");
        assert_eq!(w.rolling_stones(), vec![(id, at(4, 2))]);
        // Whoever goes on gets to the turning, and aside.
        for d in [Dir8::E, Dir8::E, Dir8::SE] {
            w.perform(Action::Move(d));
        }
        assert_eq!(w.player().pos, at(21, 3));
        let mut log = String::new();
        for _ in 0..8 {
            log += &told(&w.perform(Action::Wait));
        }
        assert!(log.contains("breaks there"), "{log}");
        assert!(w.rolling_stones().is_empty());
        assert_eq!(w.player().health.penalty(), 0);
        // It is gone for good.
        w.player_mut().pos = at(17, 2);
        w.perform(Action::Move(Dir8::E));
        assert!(w.rolling_stones().is_empty());
    }

    #[test]
    fn the_stone_goes_over_whatever_is_on_its_way() {
        let mut w = passage();
        let id = w.add_engine(TrapKind::RollingStone, at(18, 2), track(4, 22), 0, 2);
        let dead = w.spawn_actor(ActorKind::BoneWalker, at(9, 2)).unwrap();
        w.player_mut().pos = at(1, 1);
        w.spring(id, at(1, 1), false, &mut Vec::new());
        for _ in 0..4 {
            w.time += crate::schedule::TURN;
            w.engines_turn(1, &mut Vec::new());
        }
        assert!(!w.actor(dead).alive);
    }

    #[test]
    fn a_volley_stops_in_the_first_of_the_line() {
        let mut w = passage();
        let id = w.add_engine(TrapKind::Volley, at(12, 2), track(22, 1), 0, 2);
        let dead = w.spawn_actor(ActorKind::Shambler, at(14, 2)).unwrap();
        w.player_mut().pos = at(8, 2);
        w.spring(id, at(8, 2), false, &mut Vec::new());
        let mut log = Vec::new();
        for _ in 0..2 {
            w.time += crate::schedule::TURN;
            w.engines_turn(1, &mut log);
        }
        assert_eq!(w.actor(dead).hits_taken, 1, "{}", told(&log));
        assert_eq!(w.player().health.penalty(), 0);
        assert_eq!(w.stone_faces().len(), 1);
        for _ in 0..10 {
            w.time += crate::schedule::TURN;
            w.engines_turn(1, &mut log);
        }
        assert!(w.engines.works[0].run.is_none(), "it is empty");
    }

    #[test]
    fn a_known_plate_can_be_stepped_over_by_creeping() {
        let mut over = 0;
        for seed in 0..40 {
            let mut w = passage();
            w.play_rng = crate::rng::Rng::new(seed);
            let id = w.add_engine(TrapKind::Volley, at(12, 2), track(22, 1), 0, 2);
            w.traps[id].found = true;
            w.player_mut().pos = at(11, 2);
            w.perform(Action::Move(Dir8::E));
            assert_eq!(w.player().pos, at(11, 2), "nobody walks onto it");
            w.perform(Action::Sneak(Dir8::E));
            assert_eq!(w.player().pos, at(12, 2));
            over += i32::from(!w.traps[id].sprung);
        }
        assert!((20..40).contains(&over), "{over} of 40");
    }

    #[test]
    fn cracked_floor_bears_one_step_and_then_falls() {
        let mut w = passage();
        for x in 5..8 {
            w.levels[1].set_tile(x, 2, Tile::Span { plank: false });
        }
        let id = w.add_engine(TrapKind::Cracked, at(5, 2), vec![at(5, 2)], 0, 2);
        w.player_mut().pos = at(4, 2);
        w.perform(Action::Sneak(Dir8::E));
        assert_eq!(w.player().pos, at(5, 2));
        assert!(w.struck_next().contains(&at(5, 2)));
        w.perform(Action::Sneak(Dir8::E));
        assert_eq!(w.player().pos, at(6, 2));
        assert!(w.is_chasm(at(5, 2)) && w.traps[id].disarmed);
    }

    #[test]
    fn whoever_stands_on_the_crack_goes_down_with_it() {
        let mut w = passage();
        w.levels[1].set_tile(5, 2, Tile::Span { plank: false });
        w.add_engine(TrapKind::Cracked, at(5, 2), vec![at(5, 2)], 0, 2);
        w.player_mut().pos = at(4, 2);
        w.perform(Action::Sneak(Dir8::E));
        let log = told(&w.perform(Action::Wait));
        assert_eq!(w.player().pos.level, 2, "{log}");
    }

    #[test]
    fn engines_stand_in_the_straight_passages_of_a_field_and_leave_the_map_alone() {
        let near = crate::field::FieldParams::default();
        let far = crate::field::FieldParams {
            profile: "deep_field".to_string(),
            ring: "far".to_string(),
            ..near.clone()
        };
        let (mut kinds, mut plain) = (BTreeMap::new(), 0);
        for (seed, params) in [(3, &near), (11, &near), (21, &far)] {
            let w = crate::field::generate(seed, params);
            for e in &w.engines.works {
                let t = &w.traps[e.trap as usize];
                *kinds.entry(t.kind.name()).or_insert(0) += 1;
                assert!(e.track.iter().all(|p| w.is_passable(*p)), "{t:?}");
                assert!(e.track.contains(&t.pos));
                assert!(t.kind != TrapKind::GraveFire || t.tier > 2);
            }
            plain += w.traps.len() - w.engines.works.len();
            assert_eq!(crate::validate::validate(&w, params), Vec::<String>::new());
        }
        println!("{kinds:?} beside {plain} others");
        assert_eq!(kinds.len(), 4, "{kinds:?}");
    }
}
