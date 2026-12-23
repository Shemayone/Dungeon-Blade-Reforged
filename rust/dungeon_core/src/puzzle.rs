//! Puzzle vaults: a tomb of rank behind a door that opens to an answer,
//! and the parts of that answer scattered through the same district or
//! crypt. Every one has an answer found by looking, a skill that
//! shortens the looking, a price for a wrong guess, and a brute way in
//! that always works and costs time and noise.
//!
//! The numbers are in `data/puzzles.ron`.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::check::{self, Difficulty, Modifier};
use crate::entity::{ItemId, ItemKind, ItemLocation, Make, OpenState, StructureId, StructureKind};
use crate::field::CRYPTS;
use crate::geom::{Dir8, GridPos};
use crate::hire::Order;
use crate::loot::{self, Burial, Find, Rank, TombState};
use crate::maze::MAZE;
use crate::noise::Sound;
use crate::rules::Skill;
use crate::tile::Tile;
use crate::trap::TrapKind;
use crate::world::{Event, World};

/// The numbers of `data/puzzles.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PuzzleRules {
    pub district_percent: u32,
    pub second_rooms: u16,
    pub second_percent: u32,
    pub crypt_rooms: usize,
    pub crypt_percent: u32,
    pub part_rooms: usize,
    pub reach: u32,
    pub seal_turns: u32,
    pub study_turns: u32,
    pub wrong_dread: i32,
    pub wrong_alarm: u32,
    pub wake_on: u8,
    pub shut_after: u64,
    pub goods: Vec<ItemKind>,
    pub dark_turns: u32,
    pub dark_reach: u32,
    pub pit_percent: u32,
    pub lever_path: (u32, u32),
    pub grind_x10: u32,
    pub lever_loudness: i32,
    pub reset_loudness: i32,
    pub wedge_turns: u32,
    pub run_stamina: i32,
    pub run_loudness: i32,
    pub statue_turns: u32,
    pub statue_loudness: i32,
    pub warden_percent: u32,
    pub plinth_slack: u32,
    pub ring_signs: (u32, u32),
    pub curse_on: u8,
    pub signs: Vec<String>,
}

impl PuzzleRules {
    pub fn parse(text: &str) -> Result<PuzzleRules, String> {
        let data: PuzzleRules = ron::from_str(text).map_err(|e| {
            format!(
                "data/puzzles.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        if data.goods.len() < 5 {
            return Err("data/puzzles.ron: an altar may ask for five gifts, so `goods` wants at least five kinds".into());
        }
        if let Some(big) = data.goods.iter().find(|k| k.grid_size().0 != 1) {
            return Err(format!(
                "data/puzzles.ron: {} is more than one cell wide and will not lie in a row on an altar",
                big.name()
            ));
        }
        if data.lever_path.0 > data.lever_path.1 || data.grind_x10 == 0 {
            return Err("data/puzzles.ron: the levers want a path and a time".into());
        }
        let (few, many) = data.ring_signs;
        if few < 2 || few > many || (many as usize) * RINGS > data.signs.len() {
            return Err(format!(
                "data/puzzles.ron: {RINGS} rings of up to {many} signs want {} signs, and there are {}",
                many as usize * RINGS,
                data.signs.len()
            ));
        }
        Ok(data)
    }
}

static RULES: OnceLock<PuzzleRules> = OnceLock::new();

/// The puzzle numbers, read once: from the file beside the source in a
/// debug build, and from the copy built in otherwise.
pub fn rules() -> &'static PuzzleRules {
    RULES.get_or_init(|| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/puzzles.ron");
        let built_in = include_str!("../../../data/puzzles.ron");
        let loaded = if cfg!(debug_assertions) && file.exists() {
            match std::fs::read_to_string(&file) {
                Ok(text) => PuzzleRules::parse(&text),
                Err(e) => Err(format!("data/puzzles.ron: {e}")),
            }
        } else {
            PuzzleRules::parse(built_in)
        };
        loaded.unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
    })
}

/// The kinds of puzzle a vault may be shut with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Template {
    /// Gifts laid on an altar in the order a painting shows.
    Offering,
    /// A door that opens only to the dark.
    Dark,
    /// Two levers too far apart for one pair of hands.
    Levers,
    /// Statues on pivots that must all look at one place in the wall.
    Gaze,
    /// A treasure on a plinth that knows its weight.
    Plinth,
    /// A seal with rings, set to the name of the one behind it.
    Name,
}

impl Template {
    pub const ALL: [Template; 6] = [
        Self::Offering,
        Self::Dark,
        Self::Levers,
        Self::Gaze,
        Self::Plinth,
        Self::Name,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Offering => "offering",
            Self::Dark => "dark",
            Self::Levers => "levers",
            Self::Gaze => "gaze",
            Self::Plinth => "plinth",
            Self::Name => "name",
        }
    }
}

/// What the looter may do at a part of a puzzle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PuzzleAct {
    StudyPainting,
    Offer,
    ReadLintel,
    SpikeOpen,
    Pull,
    Wedge,
    Post,
    TurnLeft,
    TurnRight,
    FollowLine,
    StudyCarving,
    /// Turn one ring of a seal on to its next sign.
    Ring(u8),
    Press,
}

impl PuzzleAct {
    pub fn label(self) -> &'static str {
        match self {
            Self::StudyPainting => "Study the painting",
            Self::Offer => "Make the offering",
            Self::ReadLintel => "Read the lintel",
            Self::SpikeOpen => "Spike the door open",
            Self::Pull => "Pull the lever",
            Self::Wedge => "Wedge the lever down with a spike",
            Self::Post => "Leave a hired hand at the lever",
            Self::TurnLeft => "Turn the statue to the left",
            Self::TurnRight => "Turn the statue to the right",
            Self::FollowLine => "Follow the line in the mosaic",
            Self::StudyCarving => "Study the carving",
            Self::Ring(0) => "Turn the first ring",
            Self::Ring(1) => "Turn the second ring",
            Self::Ring(2) => "Turn the third ring",
            Self::Ring(3) => "Turn the fourth ring",
            Self::Ring(_) => "Turn the fifth ring",
            Self::Press => "Press the seal",
        }
    }
}

/// The parts of one puzzle and how far along it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Parts {
    Offering {
        altar: StructureId,
        painting: StructureId,
        /// The gifts, first to last.
        order: Vec<ItemKind>,
        /// The gifts as they were left about the district.
        goods: Vec<ItemId>,
        /// The turn the door shuts again, once a gift is taken back.
        shut_at: Option<u64>,
    },
    Dark {
        /// Turns without a light near the door.
        dark: u32,
        /// It stands open because of the dark, and light will shut it.
        by_dark: bool,
        /// The clean lintel has been noticed.
        soot: bool,
    },
    Levers {
        levers: [StructureId; 2],
        /// Steps between them by the shortest way.
        path: u32,
        /// The lever pulled and the turn its grinding stops.
        pulled: Option<(u8, u64)>,
        wedged: Option<u8>,
        /// The lever a hired hand has been left at.
        posted: Option<u8>,
    },
    Gaze {
        statues: Vec<Pivot>,
        mosaic: StructureId,
    },
    Plinth {
        treasure: ItemId,
        /// The trap under the plinth, by its number.
        trap: u32,
        /// The treasure is off and the matter is settled, one way or
        /// the other.
        done: bool,
    },
    Name {
        rings: Vec<Ring>,
        carvings: Vec<Carved>,
    },
}

/// A statue on its drum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pivot {
    pub id: StructureId,
    /// Which of eight ways it looks: 0 north, then round by the east.
    pub facing: u8,
    /// The way it must look.
    pub want: u8,
}

/// One ring of a seal: its signs, as places in the list of signs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ring {
    pub signs: Vec<u8>,
    /// The place in `signs` it is turned to.
    pub set: u8,
    /// The place in `signs` of the part of the name.
    pub right: u8,
}

/// A name-sign cut in a wall somewhere near the seal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Carved {
    pub id: StructureId,
    /// The ring whose sign it gives.
    pub ring: u8,
    /// A sign of the same ring it may be taken for by a poor reader.
    pub other: u8,
    /// Cut by a later hand to mislead: its sign is not of the name.
    pub lie: bool,
    /// It has been read, well or badly.
    pub tried: bool,
    /// It has been read well: the sign and its ring are sure.
    pub sure: bool,
}

/// A vault and its puzzle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Puzzle {
    pub template: Template,
    pub level: u8,
    pub zone: u16,
    pub tier: u8,
    /// The door or grate in the vault's one doorway.
    pub seal: StructureId,
    /// The vault: left, top, width, height, walls and all.
    pub room: (i32, i32, i32, i32),
    /// The tile before the door.
    pub outside: GridPos,
    /// Opened by its answer.
    pub solved: bool,
    /// Opened by a pick, a crowbar or a rite.
    pub forced: bool,
    /// Wrong answers given.
    pub wrong: u8,
    /// The reading that gives the answer has been tried.
    pub tried: bool,
    /// The answer is known to the looter.
    pub known: bool,
    pub parts: Parts,
}

impl Puzzle {
    fn holds(&self, pos: GridPos) -> bool {
        let (x, y, w, h) = self.room;
        pos.level == self.level as usize
            && pos.x >= x
            && pos.y >= y
            && pos.x < x + w
            && pos.y < y + h
    }

    /// Every structure that is a part of it, the door first.
    pub fn structures(&self) -> Vec<StructureId> {
        let mut out = vec![self.seal];
        match &self.parts {
            Parts::Offering {
                altar, painting, ..
            } => out.extend([*altar, *painting]),
            Parts::Dark { .. } => {}
            Parts::Levers { levers, .. } => out.extend(*levers),
            Parts::Gaze { statues, mosaic } => {
                out.extend(statues.iter().map(|s| s.id));
                out.push(*mosaic);
            }
            Parts::Plinth { .. } => {}
            Parts::Name { carvings, .. } => out.extend(carvings.iter().map(|c| c.id)),
        }
        out
    }
}

/// The rings of a seal that is set to a name.
pub const RINGS: usize = 3;

/// How many steps an answer has at a tier: three to five.
pub fn steps(tier: u8) -> usize {
    match tier {
        0..=2 => 3,
        3 | 4 => 4,
        _ => 5,
    }
}

/// The names of the eight ways a statue may look.
pub const WAYS: [&str; 8] = [
    "north",
    "north-east",
    "east",
    "south-east",
    "south",
    "south-west",
    "west",
    "north-west",
];

/// Which of the eight ways one tile lies from another.
pub fn way(from: GridPos, to: GridPos) -> u8 {
    let (dx, dy) = ((to.x - from.x) as f64, (to.y - from.y) as f64);
    // North is up the map, and the ways run round by the east.
    let turn = dx.atan2(-dy) / std::f64::consts::FRAC_PI_4;
    (turn.round() as i32).rem_euclid(8) as u8
}

/// "first", "second" and so on, for a ring of a seal.
fn nth(i: usize) -> &'static str {
    ["first", "second", "third", "fourth", "fifth"][i.min(4)]
}

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

/// "a goblet, a bowl and a figurine"
fn row(kinds: &[ItemKind]) -> String {
    let names: Vec<String> = kinds.iter().map(|k| format!("a {}", k.name())).collect();
    match names.len() {
        0 => String::new(),
        1 => names[0].clone(),
        n => format!("{} and {}", names[..n - 1].join(", "), names[n - 1]),
    }
}

/// A free place for a part, how far it is from the vault's door, and
/// the room it is in.
#[derive(Debug, Clone, Copy)]
struct Spot {
    pos: GridPos,
    steps: u32,
    room: usize,
}

impl World {
    pub fn puzzles(&self) -> &[Puzzle] {
        &self.puzzles
    }

    /// The puzzle a structure belongs to, as its door or as a part.
    pub fn puzzle_of(&self, id: StructureId) -> Option<usize> {
        self.puzzles
            .iter()
            .position(|p| p.structures().contains(&id))
    }

    /// Whether a looter gets over a tile with no more than time and
    /// tools: floor that nothing made to keep them out stands on.
    fn fair(&self, pos: GridPos) -> bool {
        let Some(cell) = self
            .levels
            .get(pos.level)
            .and_then(|l| l.cell(pos.x, pos.y))
        else {
            return false;
        };
        cell.tile.is_walkable()
            && !cell.structures.iter().any(|s| {
                let st = self.structure(*s);
                !st.gone
                    && st.state == OpenState::Closed
                    && matches!(
                        st.kind,
                        StructureKind::SecretDoor
                            | StructureKind::Portcullis
                            | StructureKind::Slab
                            | StructureKind::VaultSeal
                            | StructureKind::VaultGate
                            | StructureKind::Shaft
                    )
            })
    }

    /// Steps from a tile to every tile a looter can walk to from it
    /// without luck, within a limit, not through `shut` and, when a
    /// zone is given, not out of that zone.
    pub(crate) fn fair_steps(
        &self,
        from: GridPos,
        shut: &[GridPos],
        zone: Option<u16>,
        limit: u32,
    ) -> HashMap<(i32, i32), u32> {
        let mut steps = HashMap::new();
        let mut queue = VecDeque::new();
        steps.insert((from.x, from.y), 0);
        queue.push_back(from);
        let open = |pos: GridPos| {
            self.fair(pos)
                && !shut.contains(&pos)
                && zone.is_none_or(|z| {
                    let here = self.zone_at(pos);
                    here == z || here == 0
                })
        };
        while let Some(at) = queue.pop_front() {
            let so_far = steps[&(at.x, at.y)];
            if so_far >= limit {
                continue;
            }
            for dir in Dir8::ALL {
                let (dx, dy) = dir.delta();
                let to = at.offset(dx, dy);
                if steps.contains_key(&(to.x, to.y)) || !open(to) {
                    continue;
                }
                // No squeezing between two corners.
                if dx != 0 && dy != 0 && (!open(at.offset(dx, 0)) || !open(at.offset(0, dy))) {
                    continue;
                }
                steps.insert((to.x, to.y), so_far + 1);
                queue.push_back(to);
            }
        }
        steps
    }

    /// The one doorway of a room that would make a vault, and the tile
    /// before it: a room with a single way in, nothing in it that the
    /// rest of the barrow needs, and room for a tomb.
    fn vault_door(&self, room: usize) -> Option<(GridPos, GridPos)> {
        let r = &self.rooms[room];
        if r.lair {
            return None;
        }
        let level = r.level as usize;
        let (x, y, w, h) = r.rect;
        if w < 4 || h < 4 {
            return None;
        }
        let map = &self.levels[level];
        let mut doors = Vec::new();
        for py in y..y + h {
            for px in x..x + w {
                let edge = px == x || py == y || px == x + w - 1 || py == y + h - 1;
                if edge && map.tile(px, py).is_walkable() {
                    doors.push((px, py));
                }
            }
        }
        let [(dx, dy)] = doors[..] else {
            return None;
        };
        let corner = (dx == x || dx == x + w - 1) && (dy == y || dy == y + h - 1);
        if corner {
            return None;
        }
        let out = if dx == x {
            (-1, 0)
        } else if dx == x + w - 1 {
            (1, 0)
        } else if dy == y {
            (0, -1)
        } else {
            (0, 1)
        };
        let door = GridPos::new(level, dx, dy);
        let outside = door.offset(out.0, out.1);
        let inside = door.offset(-out.0, -out.1);
        if !self.fair(outside)
            || !self.fair(inside)
            || self.puzzles.iter().any(|p| p.holds(outside))
        {
            return None;
        }
        if map.cell(dx, dy).is_none_or(|c| c.has_entities()) {
            return None;
        }
        let mut floor = 0;
        for py in y + 1..y + h - 1 {
            for px in x + 1..x + w - 1 {
                let Some(cell) = map.cell(px, py) else {
                    continue;
                };
                if matches!(cell.tile, Tile::StairsDown | Tile::StairsUp) {
                    return None;
                }
                if cell.tile.is_walkable() {
                    floor += 1;
                }
                let keeps = cell.structures.iter().any(|s| {
                    matches!(
                        self.structure(*s).kind,
                        StructureKind::Shaft
                            | StructureKind::ShaftFoot
                            | StructureKind::Phylactery
                            | StructureKind::Throne
                            | StructureKind::Tablet
                            | StructureKind::SecretDoor
                            | StructureKind::Portcullis
                    )
                });
                if keeps {
                    return None;
                }
            }
        }
        if floor < 4 {
            return None;
        }
        // Nothing that walks about on business of its own is shut in.
        let within = |pos: GridPos| {
            pos.level == level && pos.x > x && pos.y > y && pos.x < x + w - 1 && pos.y < y + h - 1
        };
        let busy = self.actors().any(|(id, a)| {
            within(a.pos)
                && (self.gang_of(id).is_some()
                    || matches!(
                        a.kind,
                        ActorKind::BarrowLord
                            | ActorKind::HandOfTheLich
                            | ActorKind::LichDragon
                            | ActorKind::RivalLooter
                            | ActorKind::GangLeader
                            | ActorKind::TombCultist
                            | ActorKind::Scavenger
                    ))
        });
        let lords = self
            .lords
            .iter()
            .any(|l| within(l.home) || l.sword.and_then(|s| self.item_pos(s)).is_some_and(within));
        // Nor what another puzzle needs: it would lie behind this door.
        let owed = self.puzzles.iter().any(|p| {
            let goods: &[ItemId] = match &p.parts {
                Parts::Offering { goods, .. } => goods,
                _ => &[],
            };
            p.structures()
                .iter()
                .any(|s| within(self.structure(*s).pos))
                || goods.iter().any(|i| self.item_pos(*i).is_some_and(within))
        });
        if busy || lords || owed {
            return None;
        }
        Some((door, outside))
    }

    /// Free places for parts near a vault, nearest first, in the rooms
    /// nearest to it.
    fn part_spots(&self, door: GridPos, outside: GridPos, zone: u16, vault: usize) -> Vec<Spot> {
        let d = rules();
        let level = door.level;
        let steps = self.fair_steps(outside, &[door], Some(zone), d.reach);
        let mut spots: Vec<Spot> = steps
            .iter()
            .filter_map(|(&(x, y), &n)| {
                let pos = GridPos::new(level, x, y);
                let cell = self.levels[level].cell(x, y)?;
                if !matches!(cell.tile, Tile::StoneFloor { .. } | Tile::EarthFloor)
                    || cell.has_entities()
                    || self.actor_at(pos).is_some()
                    || self.traps().iter().any(|t| t.pos == pos)
                {
                    return None;
                }
                let room = self.rooms.iter().position(|r| {
                    let (rx, ry, rw, rh) = r.rect;
                    r.level as usize == level
                        && x > rx
                        && y > ry
                        && x < rx + rw - 1
                        && y < ry + rh - 1
                })?;
                // Not on the threshold itself, and not in another vault.
                (n > 0 && room != vault && !self.puzzles.iter().any(|p| p.holds(pos))).then_some(
                    Spot {
                        pos,
                        steps: n,
                        room,
                    },
                )
            })
            .collect();
        spots.sort_by_key(|s| (s.steps, s.pos.y, s.pos.x));
        let mut rooms: Vec<usize> = Vec::new();
        for s in &spots {
            if !rooms.contains(&s.room) && rooms.len() < d.part_rooms {
                rooms.push(s.room);
            }
        }
        spots.retain(|s| rooms.contains(&s.room));
        spots
    }

    /// Takes one spot out of a list at random.
    fn take_spot(&mut self, spots: &mut Vec<Spot>) -> Option<Spot> {
        if spots.is_empty() {
            return None;
        }
        let i = self.rng.range(0, spots.len() as i32 - 1) as usize;
        Some(spots.remove(i))
    }

    /// Whether the tile to the north is wall: where a painting or a
    /// lever belongs.
    fn under_wall(&self, pos: GridPos) -> bool {
        !self.levels[pos.level].tile(pos.x, pos.y - 1).is_walkable()
    }

    /// Takes a spot under a wall out of a list at random, or any spot
    /// when none is.
    fn take_wall_spot(&mut self, spots: &mut Vec<Spot>) -> Option<Spot> {
        let walled: Vec<usize> = (0..spots.len())
            .filter(|i| self.under_wall(spots[*i].pos))
            .collect();
        if walled.is_empty() {
            return self.take_spot(spots);
        }
        let i = walled[self.rng.range(0, walled.len() as i32 - 1) as usize];
        Some(spots.remove(i))
    }

    /// Shuts a room with a puzzle of a given kind and lays its parts
    /// about. False, with nothing changed, when the place does not suit.
    pub(crate) fn lay_puzzle(
        &mut self,
        template: Template,
        vault: usize,
        door: GridPos,
        outside: GridPos,
        tier: u8,
    ) -> bool {
        let d = rules();
        let zone = self.zone_at(door);
        let mut spots = self.part_spots(door, outside, zone, vault);
        let room = self.rooms[vault].rect;
        let (kind, parts) = match template {
            Template::Offering => {
                let n = steps(tier);
                if spots.len() < n + 2 {
                    return false;
                }
                // The altar stands as near the door as may be.
                let altar_at = spots.remove(0).pos;
                let Some(painting_at) = self.take_wall_spot(&mut spots) else {
                    return false;
                };
                let mut kinds = d.goods.clone();
                let mut order = Vec::new();
                let mut goods = Vec::new();
                for _ in 0..n {
                    let k = kinds.remove(self.rng.range(0, kinds.len() as i32 - 1) as usize);
                    let Some(at) = self.take_spot(&mut spots) else {
                        return false;
                    };
                    order.push(k);
                    goods.extend(self.spawn_item(k, ItemLocation::Ground(at.pos)));
                }
                let altar = self.spawn_structure(StructureKind::Altar, altar_at);
                let painting = self.spawn_structure(StructureKind::Fresco, painting_at.pos);
                (
                    StructureKind::VaultSeal,
                    Parts::Offering {
                        altar,
                        painting,
                        order,
                        goods,
                        shut_at: None,
                    },
                )
            }
            Template::Dark => (
                StructureKind::VaultSeal,
                Parts::Dark {
                    dark: 0,
                    by_dark: false,
                    soot: false,
                },
            ),
            Template::Levers => {
                // One lever near the door, on a wall if one is near, the
                // other a run away.
                let near = spots.first().map_or(0, |s| s.steps) + 6;
                let first = spots
                    .iter()
                    .find(|s| s.steps <= near && self.under_wall(s.pos))
                    .or(spots.first())
                    .copied();
                let Some(first) = first else {
                    return false;
                };
                let (lo, hi) = d.lever_path;
                let from_first = self.fair_steps(first.pos, &[door], Some(zone), hi);
                let far: Vec<(Spot, u32)> = spots
                    .iter()
                    .filter_map(|s| {
                        let n = *from_first.get(&(s.pos.x, s.pos.y))?;
                        (lo..=hi).contains(&n).then_some((*s, n))
                    })
                    .collect();
                let walled: Vec<(Spot, u32)> = far
                    .iter()
                    .copied()
                    .filter(|(s, _)| self.under_wall(s.pos))
                    .collect();
                let far = if walled.is_empty() { far } else { walled };
                if far.is_empty() {
                    return false;
                }
                let (second, path) = far[self.rng.range(0, far.len() as i32 - 1) as usize];
                let a = self.spawn_structure(StructureKind::Lever, first.pos);
                let b = self.spawn_structure(StructureKind::Lever, second.pos);
                (
                    StructureKind::VaultGate,
                    Parts::Levers {
                        levers: [a, b],
                        path,
                        pulled: None,
                        wedged: None,
                        posted: None,
                    },
                )
            }
            Template::Gaze => {
                let n = if tier <= 2 { 3 } else { 4 };
                // A statue beside the door would have nowhere to look.
                spots.retain(|s| s.pos.distance(door) >= 2);
                let mut places = Vec::new();
                for _ in 0..n + 1 {
                    let Some(s) = self.take_spot(&mut spots) else {
                        return false;
                    };
                    places.push(s.pos);
                }
                let warden = (tier >= 3 && self.rng.percent(d.warden_percent))
                    .then(|| self.take_spot(&mut spots))
                    .flatten();
                let mosaic = self.spawn_structure(StructureKind::Mosaic, places.remove(0));
                self.structures[mosaic.0 as usize].hidden = true;
                let mut statues = Vec::new();
                for at in places {
                    let want = way(at, door);
                    let facing = (want + 1 + self.rng.range(0, 6) as u8) % 8;
                    let id = self.spawn_structure(StructureKind::PivotStatue, at);
                    statues.push(Pivot { id, facing, want });
                }
                // One more figure may stand among them, and it is not
                // on a drum.
                if let Some(s) = warden {
                    self.spawn_actor(ActorKind::StoneWarden, s.pos);
                }
                (StructureKind::VaultSeal, Parts::Gaze { statues, mosaic })
            }
            Template::Plinth => return self.lay_plinth(vault, door, outside, tier),
            Template::Name => {
                let lie = tier >= 4;
                let mut pool: Vec<u8> = (0..d.signs.len() as u8).collect();
                let mut rings = Vec::new();
                for _ in 0..RINGS {
                    let count = self.rng.range(d.ring_signs.0 as i32, d.ring_signs.1 as i32);
                    let mut signs = Vec::new();
                    for _ in 0..count {
                        signs.push(pool.remove(self.rng.range(0, pool.len() as i32 - 1) as usize));
                    }
                    let right = self.rng.range(0, count - 1);
                    let set = (right + 1 + self.rng.range(0, count - 2)) % count;
                    rings.push(Ring {
                        signs,
                        set: set as u8,
                        right: right as u8,
                    });
                }
                // Each part of the name in a room of its own, where
                // there are rooms enough.
                let mut places: Vec<Spot> = Vec::new();
                for _ in 0..RINGS + lie as usize {
                    let fresh: Vec<Spot> = spots
                        .iter()
                        .copied()
                        .filter(|s| !places.iter().any(|p| p.room == s.room))
                        .collect();
                    let mut from = if fresh.is_empty() {
                        spots.clone()
                    } else {
                        fresh
                    };
                    let Some(s) = self.take_wall_spot(&mut from) else {
                        return false;
                    };
                    spots.retain(|o| o.pos != s.pos);
                    places.push(s);
                }
                let mut carvings = Vec::new();
                for (i, s) in places.iter().enumerate() {
                    let id = self.spawn_structure(StructureKind::Carving, s.pos);
                    let mut carved = Carved {
                        id,
                        ring: i as u8,
                        other: 0,
                        lie: false,
                        tried: false,
                        sure: false,
                    };
                    if i >= RINGS {
                        // The false one names a ring that has its sign
                        // already, and gives another.
                        let ring = self.rng.range(0, RINGS as i32 - 1) as usize;
                        let count = rings[ring].signs.len() as i32;
                        let other =
                            (rings[ring].right as i32 + 1 + self.rng.range(0, count - 2)) % count;
                        carved = Carved {
                            ring: ring as u8,
                            other: other as u8,
                            lie: true,
                            ..carved
                        };
                    }
                    carvings.push(carved);
                }
                (StructureKind::VaultSeal, Parts::Name { rings, carvings })
            }
        };
        let seal = self.spawn_structure(kind, door);
        if kind == StructureKind::VaultSeal {
            self.structures[seal.0 as usize].base_turns = d.seal_turns;
        }
        match template {
            // The door the statues look at is wall until they all do.
            Template::Gaze => self.structures[seal.0 as usize].hidden = true,
            // The seal with the name on it answers a breaker.
            Template::Name => {
                self.attach_trap(TrapKind::Ward, seal, tier.clamp(2, 5));
            }
            _ => {}
        }
        self.puzzles.push(Puzzle {
            template,
            level: door.level as u8,
            zone,
            tier,
            seal,
            room,
            outside,
            solved: false,
            forced: false,
            wrong: 0,
            tried: false,
            known: false,
            parts,
        });
        self.fill_vault(room, door, outside, tier, template);
        true
    }

    /// Stands a plinth in a room with one way in, a treasure on it and
    /// a trap under it. The room is left open: the plinth is the lock.
    fn lay_plinth(&mut self, vault: usize, door: GridPos, outside: GridPos, tier: u8) -> bool {
        let (x, y, w, h) = self.rooms[vault].rect;
        let level = door.level;
        let mut free: Vec<GridPos> = Vec::new();
        for py in y + 1..y + h - 1 {
            for px in x + 1..x + w - 1 {
                let pos = GridPos::new(level, px, py);
                let bare = self.levels[level].cell(px, py).is_some_and(|c| {
                    matches!(c.tile, Tile::StoneFloor { .. } | Tile::EarthFloor)
                        && !c.has_entities()
                });
                if bare && self.actor_at(pos).is_none() && pos.distance(door) > 1 {
                    free.push(pos);
                }
            }
        }
        free.sort_by_key(|p| (std::cmp::Reverse(p.distance(door)), p.y, p.x));
        let Some(at) = free.first().copied() else {
            return false;
        };
        let plinth = self.spawn_structure(StructureKind::Plinth, at);
        let Some(storage) = self.structure(plinth).container else {
            return false;
        };
        let make = if tier >= 3 { Make::Gold } else { Make::Silver };
        let find = Find {
            notable: true,
            ..Find::made(ItemKind::BurialMask, make)
        };
        let Some(treasure) = self.put(find, ItemLocation::Container(storage)) else {
            return false;
        };
        let trap = self.attach_trap(TrapKind::Crossbow, plinth, tier.clamp(1, 5)) as u32;
        self.puzzles.push(Puzzle {
            template: Template::Plinth,
            level: level as u8,
            zone: self.zone_at(door),
            tier,
            seal: plinth,
            room: (0, 0, 0, 0),
            outside,
            solved: false,
            forced: false,
            wrong: 0,
            tried: false,
            known: false,
            parts: Parts::Plinth {
                treasure,
                trap,
                done: false,
            },
        });
        true
    }

    /// What a vault holds: a tomb of rank with one piece of note sure,
    /// and something to mind it.
    fn fill_vault(
        &mut self,
        room: (i32, i32, i32, i32),
        door: GridPos,
        outside: GridPos,
        tier: u8,
        template: Template,
    ) {
        let (x, y, w, h) = room;
        let level = door.level;
        let within = |pos: GridPos| {
            pos.level == level && pos.x > x && pos.y > y && pos.x < x + w - 1 && pos.y < y + h - 1
        };
        let rank = if self.rng.percent(10) {
            Rank::Royal
        } else {
            Rank::Noble
        };
        let burial = Burial::new(rank, tier, TombState::SealedDry);
        // The best tomb already here is the one of rank; if there is
        // none, one is set as far from the door as the room allows.
        let lying: Option<StructureId> = self
            .structures()
            .filter(|(_, s)| {
                !s.gone
                    && within(s.pos)
                    && s.kind == StructureKind::Sarcophagus
                    && s.state == OpenState::Closed
                    && s.burial.is_some()
            })
            .map(|(id, _)| id)
            .next();
        let mut free: Vec<GridPos> = Vec::new();
        for py in y + 1..y + h - 1 {
            for px in x + 1..x + w - 1 {
                let pos = GridPos::new(level, px, py);
                let bare = self.levels[level]
                    .cell(px, py)
                    .is_some_and(|c| c.tile.is_walkable() && !c.has_entities());
                if bare && self.actor_at(pos).is_none() && pos.distance(door) > 1 {
                    free.push(pos);
                }
            }
        }
        free.sort_by_key(|p| (std::cmp::Reverse(p.distance(door)), p.y, p.x));
        let tomb = match lying {
            Some(id) => Some(id),
            None if !free.is_empty() => {
                let at = free.remove(0);
                Some(self.spawn_structure(StructureKind::Sarcophagus, at))
            }
            None => None,
        };
        let mut piece = loot::notable(&mut self.rng, burial);
        match tomb {
            Some(id) => {
                let old = self.structure(id).burial;
                let lying = old.and_then(|b| b.lying);
                self.structures[id.0 as usize].burial = None;
                self.bury(id, Burial { lying, ..burial });
                // A long blade will not lie in a coffin's grid: the piece
                // is rolled again until it is one that does, and failing
                // that it lies on the floor before the tomb.
                let storage = self.structure(id).container;
                let mut laid = None;
                for _ in 0..12 {
                    laid = storage.and_then(|c| self.put(piece, ItemLocation::Container(c)));
                    if laid.is_some() {
                        break;
                    }
                    piece = loot::notable(&mut self.rng, burial);
                }
                if laid.is_none() {
                    let at = self.structure(id).pos;
                    self.put(piece, ItemLocation::Ground(at));
                }
            }
            None => {
                let inside = door.offset(door.x - outside.x, door.y - outside.y);
                self.put(piece, ItemLocation::Ground(inside));
            }
        }
        // Behind the door that opens to the dark, a pit one step in
        // may wait instead of a guard.
        let inside = door.offset(door.x - outside.x, door.y - outside.y);
        if template == Template::Dark
            && self.rng.percent(rules().pit_percent)
            && self.levels[level]
                .cell(inside.x, inside.y)
                .is_some_and(|c| !c.has_entities())
            && self.actor_at(inside).is_none()
        {
            self.add_trap(TrapKind::Pit, inside, tier.clamp(1, 3));
            return;
        }
        let minded = self
            .actors()
            .any(|(id, a)| id != ActorId::PLAYER && a.alive && within(a.pos));
        if !minded {
            let kind = match tier {
                0..=2 => ActorKind::BoneWalker,
                3 => ActorKind::Shambler,
                _ => ActorKind::Wight,
            };
            if let Some(at) = free.pop() {
                self.spawn_actor(kind, at);
            }
        }
    }

    /// Shuts vaults across a new field: in the districts of the maze
    /// and under a few of the mounds. No district has two of a kind,
    /// and the field uses every kind once before any comes again.
    pub(crate) fn found_puzzles(&mut self) {
        let d = rules();
        let mut places: BTreeMap<(u8, u16), Vec<usize>> = BTreeMap::new();
        for (i, room) in self.rooms.iter().enumerate() {
            let level = room.level as usize;
            if (level == CRYPTS || level == MAZE) && room.zone != 0 {
                places.entry((room.level, room.zone)).or_default().push(i);
            }
        }
        let mut deck: Vec<Template> = Vec::new();
        for ((level, zone), rooms) in places {
            let (tier, want) = if level as usize == MAZE {
                let Some(district) = self.districts().get(zone as usize - 1) else {
                    continue;
                };
                let (tier, big) = (district.tier, district.rooms >= d.second_rooms);
                let mut want = self.rng.percent(d.district_percent) as u32;
                if big && self.rng.percent(d.second_percent) {
                    want += 1;
                }
                (tier, want)
            } else {
                let one = rooms.len() >= d.crypt_rooms && self.rng.percent(d.crypt_percent);
                (1, one as u32)
            };
            if want == 0 {
                continue;
            }
            let mut rooms = rooms;
            let mut here: Vec<Template> = Vec::new();
            while want as usize > here.len() && !rooms.is_empty() {
                let room = rooms.remove(self.rng.range(0, rooms.len() as i32 - 1) as usize);
                let Some((door, outside)) = self.vault_door(room) else {
                    continue;
                };
                if deck.is_empty() {
                    let mut all = Template::ALL.to_vec();
                    while !all.is_empty() {
                        deck.push(all.remove(self.rng.range(0, all.len() as i32 - 1) as usize));
                    }
                }
                let fits = (0..deck.len()).find(|&i| {
                    !here.contains(&deck[i]) && self.lay_puzzle(deck[i], room, door, outside, tier)
                });
                if let Some(i) = fits {
                    here.push(deck.remove(i));
                }
            }
        }
    }

    /// What is wrong with the puzzles of a field, if anything: a part
    /// that cannot be walked to without opening a vault, a gift that is
    /// not there, levers too near or too far.
    pub fn puzzle_problems(&self) -> Vec<String> {
        let d = rules();
        let mut out = Vec::new();
        let doors: Vec<GridPos> = self
            .puzzles
            .iter()
            .map(|p| self.structure(p.seal).pos)
            .collect();
        for (n, p) in self.puzzles.iter().enumerate() {
            let what = format!("puzzle {n} ({}, level {})", p.template.id(), p.level);
            let seal = self.structure(p.seal);
            if p.template != Template::Plinth && (seal.gone || !seal.blocks_movement()) {
                out.push(format!("{what}: its door does not shut the vault"));
            }
            let steps = self.fair_steps(p.outside, &doors, None, u32::MAX);
            let near = |pos: GridPos| {
                Dir8::ALL.into_iter().any(|dir| {
                    let (dx, dy) = dir.delta();
                    steps.contains_key(&(pos.x + dx, pos.y + dy))
                }) || steps.contains_key(&(pos.x, pos.y))
            };
            let (x, y, w, h) = p.room;
            let leak = steps
                .keys()
                .any(|&(sx, sy)| sx > x && sy > y && sx < x + w - 1 && sy < y + h - 1);
            if leak {
                out.push(format!(
                    "{what}: the vault can be walked into round its door"
                ));
            }
            for part in p.structures().into_iter().skip(1) {
                let st = self.structure(part);
                if st.gone || p.holds(st.pos) || !near(st.pos) {
                    out.push(format!(
                        "{what}: its {} cannot be reached without opening a vault",
                        st.kind.name()
                    ));
                }
            }
            match &p.parts {
                Parts::Offering {
                    altar,
                    order,
                    goods,
                    ..
                } => {
                    if order.len() != steps_of(p.tier) || goods.len() != order.len() {
                        out.push(format!(
                            "{what}: the altar asks for gifts that were not laid"
                        ));
                    }
                    let room = self.structure(*altar).container.map_or(0, |c| {
                        let c = self.container(c);
                        c.width * c.height
                    });
                    if (room as usize) < order.len() {
                        out.push(format!("{what}: the altar has no room for its gifts"));
                    }
                    for (kind, item) in order.iter().zip(goods) {
                        let lies = self.item_pos(*item);
                        if self.item(*item).kind != *kind || !lies.is_some_and(near) {
                            out.push(format!(
                                "{what}: the {} cannot be reached without opening a vault",
                                kind.name()
                            ));
                        }
                    }
                }
                Parts::Dark { .. } => {}
                Parts::Levers { levers, path, .. } => {
                    let a = self.structure(levers[0]).pos;
                    let b = self.structure(levers[1]).pos;
                    let between = self
                        .fair_steps(a, &doors, None, d.lever_path.1 + 1)
                        .get(&(b.x, b.y))
                        .copied();
                    if between != Some(*path) || !(d.lever_path.0..=d.lever_path.1).contains(path) {
                        out.push(format!(
                            "{what}: the levers are {between:?} steps apart, not {} to {}",
                            d.lever_path.0, d.lever_path.1
                        ));
                    }
                }
                Parts::Gaze { statues, mosaic } => {
                    if !(3..=4).contains(&statues.len()) {
                        out.push(format!("{what}: {} statues", statues.len()));
                    }
                    for s in statues {
                        let from = self.structure(s.id).pos;
                        if s.want != way(from, seal.pos) || s.want >= 8 || s.facing >= 8 {
                            out.push(format!(
                                "{what}: a statue is asked to look away from the door"
                            ));
                        }
                    }
                    if statues.iter().all(|s| s.facing == s.want) && !p.solved {
                        out.push(format!("{what}: the statues look at the door already"));
                    }
                    if self.structure(*mosaic).pos == seal.pos {
                        out.push(format!("{what}: the mosaic lies under the door"));
                    }
                }
                Parts::Plinth {
                    treasure,
                    trap,
                    done,
                } => {
                    let on = seal.container.is_some_and(|c| {
                        self.item(*treasure).location == ItemLocation::Container(c)
                    });
                    if !on && !done {
                        out.push(format!("{what}: the treasure is not on its plinth"));
                    }
                    if !near(seal.pos) {
                        out.push(format!(
                            "{what}: the plinth cannot be reached without opening a vault"
                        ));
                    }
                    if self
                        .traps()
                        .get(*trap as usize)
                        .is_none_or(|t| t.on != Some(p.seal))
                    {
                        out.push(format!("{what}: there is no trap under the plinth"));
                    }
                }
                Parts::Name { rings, carvings } => {
                    let mut seen: Vec<u8> = Vec::new();
                    for r in rings {
                        let n = r.signs.len();
                        if n < 2 || r.right as usize >= n || r.set as usize >= n {
                            out.push(format!("{what}: a ring is set to a sign it has not got"));
                        }
                        for sign in &r.signs {
                            if seen.contains(sign) || *sign as usize >= d.signs.len() {
                                out.push(format!("{what}: two rings share a sign"));
                            }
                            seen.push(*sign);
                        }
                    }
                    if rings.len() != RINGS {
                        out.push(format!("{what}: {} rings", rings.len()));
                    }
                    for i in 0..rings.len() {
                        if !carvings.iter().any(|c| !c.lie && c.ring as usize == i) {
                            out.push(format!(
                                "{what}: no carving gives the {} part of the name",
                                nth(i)
                            ));
                        }
                    }
                    if rings.iter().all(|r| r.set == r.right) && !p.solved {
                        out.push(format!("{what}: the seal is set to the name already"));
                    }
                }
            }
        }
        // No two of a kind in one place.
        for (i, a) in self.puzzles.iter().enumerate() {
            for b in &self.puzzles[i + 1..] {
                if (a.level, a.zone, a.template) == (b.level, b.zone, b.template) {
                    out.push(format!(
                        "two {} puzzles in zone {} of level {}",
                        a.template.id(),
                        a.zone,
                        a.level
                    ));
                }
            }
        }
        out
    }

    /// What can be done at a structure because it is part of a puzzle.
    pub fn puzzle_acts(&self, id: StructureId) -> Vec<PuzzleAct> {
        let Some(n) = self.puzzle_of(id) else {
            return Vec::new();
        };
        let p = &self.puzzles[n];
        let open = self.structure(p.seal).state == OpenState::Open;
        let spikes = self.best_tool(ItemKind::Spikes).is_some();
        let mut out = Vec::new();
        match &p.parts {
            Parts::Offering {
                altar, painting, ..
            } => {
                if id == *painting {
                    out.push(PuzzleAct::StudyPainting);
                }
                if id == *altar && !open {
                    out.push(PuzzleAct::Offer);
                }
            }
            Parts::Dark { by_dark, .. } => {
                if id == p.seal {
                    if !p.known && !p.tried {
                        out.push(PuzzleAct::ReadLintel);
                    }
                    if open && *by_dark && !self.structure(p.seal).spiked && spikes {
                        out.push(PuzzleAct::SpikeOpen);
                    }
                }
            }
            Parts::Levers {
                levers,
                wedged,
                posted,
                ..
            } => {
                if let Some(i) = levers.iter().position(|l| *l == id) {
                    if !open {
                        out.push(PuzzleAct::Pull);
                        if wedged.is_none() && spikes {
                            out.push(PuzzleAct::Wedge);
                        }
                        if posted.is_none() && self.hand_to_post(levers[i]).is_some() {
                            out.push(PuzzleAct::Post);
                        }
                    }
                }
            }
            Parts::Gaze { statues, mosaic } => {
                if statues.iter().any(|s| s.id == id) && !open {
                    out.extend([PuzzleAct::TurnLeft, PuzzleAct::TurnRight]);
                }
                if id == *mosaic && !p.known {
                    out.push(PuzzleAct::FollowLine);
                }
            }
            Parts::Plinth { .. } => {}
            Parts::Name { rings, carvings } => {
                if carvings.iter().any(|c| c.id == id && !c.tried) {
                    out.push(PuzzleAct::StudyCarving);
                }
                if id == p.seal && !open {
                    out.extend((0..rings.len()).map(|i| PuzzleAct::Ring(i as u8)));
                    out.push(PuzzleAct::Press);
                }
            }
        }
        out
    }

    /// The hired hand nearest a lever, within three tiles of it.
    fn hand_to_post(&self, lever: StructureId) -> Option<usize> {
        let at = self.structure(lever).pos;
        self.hands_out()
            .into_iter()
            .filter_map(|h| {
                let pos = self.hand_pos(h)?;
                (pos.level == at.level && pos.distance(at) <= 3).then_some((pos.distance(at), h))
            })
            .min()
            .map(|(_, h)| h)
    }

    /// A check of the looter's at a puzzle, with what bears on it.
    fn puzzle_check(
        &mut self,
        skill: Skill,
        difficulty: Difficulty,
        events: &mut Vec<Event>,
    ) -> check::CheckResult {
        let character = self.player().character.clone();
        let mut modifiers: Vec<Modifier> = self.sight_modifier().into_iter().collect();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        let result = check::check(&mut self.play_rng, &character, skill, difficulty, modifiers);
        events.push(Event::Check(result.clone()));
        result
    }

    /// Opens a vault's door by its answer.
    fn open_vault(&mut self, n: usize, events: &mut Vec<Event>) {
        let seal = self.puzzles[n].seal;
        let at = self.structure(seal).pos;
        self.structures[seal.0 as usize].state = OpenState::Open;
        self.puzzles[n].solved = true;
        self.make_noise(at, 6, Sound::StoneLid, ActorId::PLAYER, false, events);
    }

    /// One spike fewer in the pack. False when there is none.
    fn spend_spike(&mut self) -> bool {
        let Some((spikes, _)) = self.best_tool(ItemKind::Spikes) else {
            return false;
        };
        let left = self.item(spikes).count.saturating_sub(1);
        if left == 0 {
            self.destroy_item(spikes);
        } else {
            self.items[spikes.0 as usize].count = left;
        }
        true
    }

    /// Does something at a part of a puzzle. Returns what it cost.
    pub(crate) fn puzzle_act(
        &mut self,
        id: StructureId,
        act: PuzzleAct,
        events: &mut Vec<Event>,
    ) -> u32 {
        let at = self.structure(id).pos;
        if !self.player().pos.is_adjacent(at) || !self.puzzle_acts(id).contains(&act) {
            say(events, "You can't do that from here.");
            return cost::FREE;
        }
        let Some(n) = self.puzzle_of(id) else {
            return cost::FREE;
        };
        let d = rules();
        match act {
            PuzzleAct::StudyPainting => self.study_painting(n, events),
            PuzzleAct::Offer => self.make_offering(n, events),
            PuzzleAct::ReadLintel => {
                let result = self.puzzle_check(Skill::Lore, Difficulty::Standard, events);
                let p = &mut self.puzzles[n];
                p.tried = true;
                if result.success {
                    p.known = true;
                    say(
                        events,
                        "The lintel reads: \"Who sleeps here wakes for no lamp. Come as the dead come.\" It will open to the dark, and to nothing else.",
                    );
                } else {
                    say(
                        events,
                        "The letters on the lintel are older than any you know. A closed eye is cut under them.",
                    );
                }
                d.study_turns * cost::STEP
            }
            PuzzleAct::SpikeOpen => {
                if !self.spend_spike() {
                    say(events, "You have no spikes.");
                    return cost::FREE;
                }
                let seal = self.puzzles[n].seal;
                self.structures[seal.0 as usize].spiked = true;
                self.make_noise(at, 4, Sound::SpikeDriven, ActorId::PLAYER, true, events);
                say(
                    events,
                    "You drive a spike into the slot the door turns in. It will stand open now, light or no light.",
                );
                cost::OPEN_CLOSE
            }
            PuzzleAct::Pull => self.pull_lever(n, id, events),
            PuzzleAct::Wedge => {
                if !self.spend_spike() {
                    say(events, "You have no spikes.");
                    return cost::FREE;
                }
                let result = self.puzzle_check(Skill::Crafting, Difficulty::Standard, events);
                self.make_noise(
                    at,
                    d.lever_loudness,
                    Sound::SpikeDriven,
                    ActorId::PLAYER,
                    true,
                    events,
                );
                if let Parts::Levers {
                    levers,
                    pulled,
                    wedged,
                    ..
                } = &mut self.puzzles[n].parts
                {
                    if result.success {
                        let i = levers.iter().position(|l| *l == id).unwrap_or(0) as u8;
                        *wedged = Some(i);
                        *pulled = None;
                        say(
                            events,
                            "You haul the lever down and drive a spike into the slot above it. It stays down. In the wall the grinding goes on and does not stop.",
                        );
                    } else {
                        say(
                            events,
                            "The spike skates out of the slot, bent, and the lever comes back up as soon as you let go.",
                        );
                    }
                }
                d.wedge_turns * cost::STEP
            }
            PuzzleAct::Post => {
                let Some(h) = self.hand_to_post(id) else {
                    say(events, "There is nobody to leave here.");
                    return cost::FREE;
                };
                let name = self.hire.hands[h].name.clone();
                self.hire.hands[h].order = Order::Wait;
                self.hire.hands[h].post = self.hand_pos(h);
                if let Parts::Levers { levers, posted, .. } = &mut self.puzzles[n].parts {
                    *posted = levers.iter().position(|l| *l == id).map(|i| i as u8);
                }
                say(
                    events,
                    format!("{name} spits on both hands and takes hold of the lever. \"Pull yours, and I'll pull mine when I hear it go.\""),
                );
                cost::OPEN_CLOSE
            }
            PuzzleAct::TurnLeft | PuzzleAct::TurnRight => {
                self.turn_statue(n, id, act == PuzzleAct::TurnRight, events)
            }
            PuzzleAct::FollowLine => {
                let seal = self.structure(self.puzzles[n].seal).pos;
                self.puzzles[n].known = true;
                self.puzzles[n].tried = true;
                say(
                    events,
                    format!(
                        "Among the knots and waves of the floor one line of darker stones keeps straight. It passes under the feet of every statue and runs out at the wall some {} steps to the {}, where there is nothing to see but wall. They were set up to look at that place, all of them at once.",
                        at.distance(seal),
                        WAYS[way(at, seal) as usize]
                    ),
                );
                d.study_turns * cost::STEP
            }
            PuzzleAct::StudyCarving => self.study_carving(n, id, events),
            PuzzleAct::Ring(i) => {
                let Parts::Name { rings, .. } = &mut self.puzzles[n].parts else {
                    return cost::FREE;
                };
                let Some(ring) = rings.get_mut(i as usize) else {
                    return cost::FREE;
                };
                ring.set = (ring.set + 1) % ring.signs.len() as u8;
                let sign = &d.signs[ring.signs[ring.set as usize] as usize];
                say(
                    events,
                    format!(
                        "The {} ring turns a notch with a click you feel in your wrist, and stops at {sign}.",
                        nth(i as usize)
                    ),
                );
                cost::STEP
            }
            PuzzleAct::Press => self.press_seal(n, events),
        }
    }

    /// Puts a shoulder to a statue on its drum.
    fn turn_statue(
        &mut self,
        n: usize,
        id: StructureId,
        right: bool,
        events: &mut Vec<Event>,
    ) -> u32 {
        let d = rules();
        let at = self.structure(id).pos;
        let result = self.puzzle_check(Skill::Might, Difficulty::Easy, events);
        self.make_noise(
            at,
            d.statue_loudness,
            Sound::StoneLid,
            ActorId::PLAYER,
            true,
            events,
        );
        if !result.success {
            say(
                events,
                "You set your shoulder to the statue and heave. The drum under it grates and does not give.",
            );
            return d.statue_turns * cost::STEP;
        }
        let Parts::Gaze { statues, .. } = &mut self.puzzles[n].parts else {
            return cost::FREE;
        };
        let mut looks = 0;
        for s in statues.iter_mut().filter(|s| s.id == id) {
            s.facing = (s.facing + if right { 1 } else { 7 }) % 8;
            looks = s.facing;
        }
        let all = statues.iter().all(|s| s.facing == s.want);
        say(
            events,
            format!(
                "The statue comes round on its drum, stone on stone, and stops with a knock. It looks to the {} now.",
                WAYS[looks as usize]
            ),
        );
        if all {
            let seal = self.puzzles[n].seal;
            self.structures[seal.0 as usize].hidden = false;
            self.open_vault(n, events);
            say(
                events,
                "Every stone face is turned on the one place. There, a piece of the wall draws back into itself and slides aside, and behind it is a room.",
            );
        }
        d.statue_turns * cost::STEP
    }

    /// Reads a name-sign cut in a wall, and copies it down.
    fn study_carving(&mut self, n: usize, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let d = rules();
        let result = self.puzzle_check(Skill::Lore, Difficulty::Standard, events);
        let Parts::Name { rings, carvings } = &mut self.puzzles[n].parts else {
            return cost::FREE;
        };
        let Some(c) = carvings.iter_mut().find(|c| c.id == id) else {
            return cost::FREE;
        };
        c.tried = true;
        c.sure = result.success;
        let ring = &rings[c.ring as usize];
        let place = if c.lie { c.other } else { ring.right };
        let sign = &d.signs[ring.signs[place as usize] as usize];
        let text = match (result.success, c.lie) {
            (true, false) => {
                let clues = &crate::text::text().lore.name_clues;
                let clue = clues[id.0 as usize % clues.len()]
                    .replace("{part}", sign)
                    .replace("{ordinal}", nth(c.ring as usize));
                format!(
                    "Cut deep in the wall, in the old manner: \"{clue}\" By the border round it, it is the {} part. You copy it down.",
                    nth(c.ring as usize)
                )
            }
            (true, true) => format!(
                "Cut in the wall: {sign}. But the edges are sharp and the border is wrong for its age. A later hand put this here for people like you. You strike it from your notes."
            ),
            (false, _) => format!(
                "Cut in the wall: {sign}. A sign out of a name, you think, though whose and which part you cannot say. You copy it down as it stands."
            ),
        };
        say(events, text);
        d.study_turns * cost::STEP
    }

    /// Sets a palm to the seal as its rings stand.
    fn press_seal(&mut self, n: usize, events: &mut Vec<Event>) -> u32 {
        let d = rules();
        let Parts::Name { rings, .. } = &self.puzzles[n].parts else {
            return cost::FREE;
        };
        let seal = self.puzzles[n].seal;
        if rings.iter().all(|r| r.set == r.right) {
            // Named rightly, the word in the seal has nothing to answer.
            for t in &mut self.traps {
                if t.on == Some(seal) {
                    t.disarmed = true;
                }
            }
            self.open_vault(n, events);
            say(
                events,
                "The rings drop a finger's depth into the stone, one after another. The seal has been called by its name, and it swings in.",
            );
            return cost::OPEN_CLOSE;
        }
        self.puzzles[n].wrong += 1;
        if self.puzzles[n].wrong == d.curse_on {
            say(
                events,
                "The seal does not move. The stone under your palm is hot, and the dark stuff in the letters has begun to run.",
            );
            self.spring_attached(seal, events);
        } else {
            say(
                events,
                "The seal does not move. Under your palm the stone has gone warm, as if something on the far side had laid a hand to it too.",
            );
        }
        cost::OPEN_CLOSE
    }

    /// A stone read in a district whose statues guard a sliding door, and
    /// that carries no piece of the story, is a mourning verse that says
    /// where the statues are meant to look. False when there is no such
    /// puzzle unanswered here.
    pub(crate) fn gaze_told_by_stone(&mut self, stone: GridPos, events: &mut Vec<Event>) -> bool {
        let zone = self.zone_at(stone);
        let Some(n) = (0..self.puzzles.len()).find(|n| {
            let p = &self.puzzles[*n];
            p.level as usize == stone.level
                && p.zone == zone
                && !p.solved
                && !p.forced
                && !p.known
                && matches!(p.parts, Parts::Gaze { .. })
        }) else {
            return false;
        };
        let Parts::Gaze { mosaic, .. } = &self.puzzles[n].parts else {
            return false;
        };
        let (from, to) = (
            self.structure(*mosaic).pos,
            self.structure(self.puzzles[n].seal).pos,
        );
        self.puzzles[n].known = true;
        say(
            events,
            format!(
                "It is a mourning verse, cut small: \"They stand and they watch the {} wall, where the sleeper went in and will not come out.\" The statues of this place are meant to look that way.",
                WAYS[way(from, to) as usize]
            ),
        );
        true
    }

    /// The dead know the names of the dead: every sign of a name near
    /// a body that has been made to speak is made sure.
    pub(crate) fn name_from_the_dead(&mut self, body: GridPos, events: &mut Vec<Event>) {
        let d = rules();
        let zone = self.zone_at(body);
        for n in 0..self.puzzles.len() {
            let p = &mut self.puzzles[n];
            if p.level as usize != body.level || p.zone != zone || p.solved || p.forced || p.known {
                continue;
            }
            let Parts::Name { rings, carvings } = &mut p.parts else {
                continue;
            };
            for c in carvings.iter_mut() {
                c.tried = true;
                c.sure = true;
            }
            let name: Vec<&str> = rings
                .iter()
                .map(|r| d.signs[r.signs[r.right as usize] as usize].as_str())
                .collect();
            p.known = true;
            say(
                events,
                format!(
                    "And then, unasked, in the same voice: \"The one behind the seal. We said the name at the closing, all of us. {}.\"",
                    name.join(", then ")
                ),
            );
        }
    }

    /// Reads the painting that shows the gifts in their order.
    fn study_painting(&mut self, n: usize, events: &mut Vec<Event>) -> u32 {
        let Parts::Offering { order, .. } = &self.puzzles[n].parts else {
            return cost::FREE;
        };
        let order = order.clone();
        let mut spent = cost::FREE;
        if !self.puzzles[n].tried {
            let result = self.puzzle_check(Skill::Lore, Difficulty::Standard, events);
            self.puzzles[n].tried = true;
            self.puzzles[n].known = result.success;
            spent = rules().study_turns * cost::STEP;
        }
        if self.puzzles[n].known {
            say(
                events,
                format!(
                    "Mourners file past an altar, each with a gift. The old people painted the first comer largest: {}, in that order.",
                    row(&order)
                ),
            );
        } else {
            // The row is plain; which end it starts at is not.
            let mut shown = order;
            if self.puzzles[n].seal.0 % 2 == 1 {
                shown.reverse();
            }
            say(
                events,
                format!(
                    "Mourners file past an altar, each with a gift: {}. Which end of the row comes first you cannot tell.",
                    row(&shown)
                ),
            );
        }
        spent
    }

    /// The gifts on an altar, in the order they lie, left to right.
    fn on_altar(&self, altar: StructureId) -> Vec<ItemKind> {
        let Some(storage) = self.structure(altar).container else {
            return Vec::new();
        };
        let mut lying = self.container(storage).items();
        lying.sort_by_key(|(_, x, y)| (*x, *y));
        lying
            .into_iter()
            .map(|(i, _, _)| self.item(i).kind)
            .collect()
    }

    /// Stands back from the altar and waits for the door.
    fn make_offering(&mut self, n: usize, events: &mut Vec<Event>) -> u32 {
        let d = rules();
        let Parts::Offering { altar, order, .. } = &self.puzzles[n].parts else {
            return cost::FREE;
        };
        let (altar, order) = (*altar, order.clone());
        let laid = self.on_altar(altar);
        if laid.len() < order.len() {
            say(
                events,
                format!(
                    "The altar has {} hollows worn in it, in a row. {} of them {} filled.",
                    order.len(),
                    laid.len(),
                    if laid.len() == 1 { "is" } else { "are" }
                ),
            );
            return cost::FREE;
        }
        if laid == order {
            self.open_vault(n, events);
            say(
                events,
                "You step back from the altar. Stone moves behind the wall, and the door of the vault swings in on the dark.",
            );
            return cost::OPEN_CLOSE;
        }
        self.puzzles[n].wrong += 1;
        say(
            events,
            "You step back from the altar. Nothing opens. The air in the room goes cold and thin, and something far off has heard.",
        );
        self.add_dread(d.wrong_dread, events);
        let level = self.player().pos.level;
        self.alarm_x100[level] += d.wrong_alarm * 100;
        if self.puzzles[n].wrong == d.wake_on {
            self.wake_vault(n, events);
        }
        cost::OPEN_CLOSE
    }

    /// What lies in a vault gets up before its door is open.
    fn wake_vault(&mut self, n: usize, events: &mut Vec<Event>) {
        let p = &self.puzzles[n];
        let inside: Vec<ActorId> = self
            .actors()
            .filter(|(id, a)| *id != ActorId::PLAYER && a.alive && p.holds(a.pos))
            .map(|(id, _)| id)
            .collect();
        if inside.is_empty() {
            return;
        }
        for id in inside {
            self.start_hunting(id, false, events);
        }
        say(
            events,
            "Behind the door of the vault something gets to its feet.",
        );
    }

    /// Pulls one of a pair of levers.
    pub(crate) fn pull_lever(&mut self, n: usize, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let d = rules();
        let now = self.turn();
        let at = self.structure(id).pos;
        self.make_noise(
            at,
            d.lever_loudness,
            Sound::GateLift,
            ActorId::PLAYER,
            true,
            events,
        );
        let Parts::Levers {
            levers,
            path,
            pulled,
            wedged,
            posted,
        } = &self.puzzles[n].parts
        else {
            return cost::FREE;
        };
        let i = levers.iter().position(|l| *l == id).unwrap_or(0) as u8;
        let other = 1 - i;
        let held = *wedged == Some(other)
            || matches!(pulled, Some((j, until)) if *j == other && now <= *until);
        let helper = (*posted == Some(other))
            .then(|| self.hand_to_post(levers[other as usize]))
            .flatten();
        if held || helper.is_some() {
            if let Some(h) = helper {
                let name = self.hire.hands[h].name.clone();
                say(
                    events,
                    format!("Your lever comes down, and from far off comes the answering clank: {name} has pulled the other."),
                );
            } else {
                say(
                    events,
                    "Your lever comes down while the other is still held.",
                );
            }
            self.open_vault(n, events);
            say(
                events,
                "Chains run in the roof. The grate of the vault goes up into its slot and stays there.",
            );
            if let Parts::Levers { pulled, .. } = &mut self.puzzles[n].parts {
                *pulled = None;
            }
            return cost::OPEN_CLOSE;
        }
        if *wedged == Some(i) {
            say(events, "The lever is spiked down already.");
            return cost::FREE;
        }
        let lasts = (*path * d.grind_x10).div_ceil(10) as u64;
        if let Parts::Levers { pulled, .. } = &mut self.puzzles[n].parts {
            *pulled = Some((i, now + lasts));
        }
        say(
            events,
            format!(
                "The lever comes down, and in the wall something starts to grind, slow, like a quern. It will run for about {lasts} turns. Its twin must come down before it stops."
            ),
        );
        cost::OPEN_CLOSE
    }

    /// A vault door has been got through without its answer.
    pub(crate) fn vault_forced(&mut self, id: StructureId) {
        if let Some(p) = self.puzzles.iter_mut().find(|p| p.seal == id) {
            p.forced = true;
        }
    }

    /// Whether a light burns within reach of a tile.
    fn light_near(&self, at: GridPos, reach: u32) -> bool {
        let by = |pos: GridPos| pos.level == at.level && pos.distance(at) <= reach;
        self.light_sources().into_iter().any(|(_, pos)| by(pos))
            || ((self.corpse_light() || self.orb_radius().is_some()) && by(self.player().pos))
            || self.gang_lights().into_iter().any(by)
            || self.hired_lights().into_iter().any(by)
            || self
                .fires()
                .iter()
                .chain(self.small_fires())
                .any(|f| by(f.pos))
            || self.structures().any(|(_, s)| {
                s.kind == StructureKind::Brazier && s.state == OpenState::Open && by(s.pos)
            })
    }

    /// What the puzzles do as turns pass: the dark door counts its
    /// dark, the levers stop grinding, the offering door shuts.
    pub(crate) fn puzzle_turn(&mut self, turns: u32, events: &mut Vec<Event>) {
        let d = rules();
        let now = self.turn();
        let here = self.player().pos;
        for n in 0..self.puzzles.len() {
            let p = &self.puzzles[n];
            if p.level as usize != here.level || p.forced {
                continue;
            }
            let seal = p.seal;
            let at = self.structure(seal).pos;
            let open = self.structure(seal).state == OpenState::Open;
            let in_way = self.actor_at(at).is_some();
            let hears = at.distance(here) <= 12;
            match p.parts.clone() {
                Parts::Offering {
                    altar,
                    order,
                    shut_at,
                    ..
                } => {
                    if !open || !p.solved {
                        continue;
                    }
                    let whole = self.on_altar(altar) == order;
                    let mut when = shut_at;
                    if whole {
                        when = None;
                    } else if when.is_none() {
                        when = Some(now + d.shut_after);
                        if self.structure(altar).pos.distance(here) <= 12 {
                            say(
                                events,
                                "Under the altar a weight shifts. Somewhere sand has started to run.",
                            );
                        }
                    }
                    if when.is_some_and(|t| now >= t) && !in_way {
                        self.structures[seal.0 as usize].state = OpenState::Closed;
                        self.puzzles[n].solved = false;
                        when = None;
                        if hears {
                            say(
                                events,
                                "The door of the vault swings to and seats itself in its frame with a sound like a dropped lid.",
                            );
                        }
                    }
                    if let Parts::Offering { shut_at, .. } = &mut self.puzzles[n].parts {
                        *shut_at = when;
                    }
                }
                Parts::Dark { dark, by_dark, .. } => {
                    if at.distance(here) > d.dark_reach * 2 {
                        continue;
                    }
                    let lit = self.light_near(at, d.dark_reach);
                    let spiked = self.structure(seal).spiked;
                    let mut dark = if lit { 0 } else { dark + turns };
                    let mut by_dark = by_dark;
                    if !lit && !open && dark >= d.dark_turns {
                        self.structures[seal.0 as usize].state = OpenState::Open;
                        self.puzzles[n].solved = true;
                        by_dark = true;
                        say(
                            events,
                            "In the dark, close by, stone moves on stone, slowly and with no hurry. Cold air comes out of somewhere that was shut.",
                        );
                    } else if lit && open && by_dark && !spiked && !in_way {
                        self.structures[seal.0 as usize].state = OpenState::Closed;
                        by_dark = false;
                        dark = 0;
                        if hears {
                            say(
                                events,
                                "As the light reaches it, the door with the closed eye swings shut.",
                            );
                        }
                    }
                    if let Parts::Dark {
                        dark: count,
                        by_dark: flag,
                        ..
                    } = &mut self.puzzles[n].parts
                    {
                        *count = dark;
                        *flag = by_dark;
                    }
                }
                Parts::Levers {
                    levers,
                    pulled,
                    wedged,
                    ..
                } => {
                    let Some((i, until)) = pulled else {
                        continue;
                    };
                    if now <= until || wedged == Some(i) || open {
                        continue;
                    }
                    if let Parts::Levers { pulled, .. } = &mut self.puzzles[n].parts {
                        *pulled = None;
                    }
                    let lever = self.structure(levers[i as usize]).pos;
                    self.make_noise(
                        lever,
                        d.reset_loudness,
                        Sound::StoneLid,
                        ActorId::PLAYER,
                        false,
                        events,
                    );
                    say(
                        events,
                        "The grinding stops. Somewhere a weight drops back with a boom, and the lever you pulled is up again.",
                    );
                }
                Parts::Plinth {
                    treasure,
                    trap,
                    done,
                } => {
                    let storage = self.structure(seal).container;
                    let lies = |w: &World, item: ItemId| {
                        storage.is_some_and(|c| w.item(item).location == ItemLocation::Container(c))
                    };
                    if done || lies(self, treasure) {
                        continue;
                    }
                    // The treasure is off, and the plate under it weighs
                    // what was left in its place.
                    let want = self.loaded_weight(treasure);
                    let left: u32 = storage.map_or(0, |c| {
                        self.container(c)
                            .items()
                            .into_iter()
                            .map(|(i, _, _)| self.loaded_weight(i))
                            .sum()
                    });
                    let armed = self
                        .traps()
                        .get(trap as usize)
                        .is_some_and(|t| t.is_armed());
                    if let Parts::Plinth { done, .. } = &mut self.puzzles[n].parts {
                        *done = true;
                    }
                    if !armed {
                        self.puzzles[n].forced = true;
                    } else if left.abs_diff(want) <= d.plinth_slack {
                        self.puzzles[n].solved = true;
                        self.traps[trap as usize].disarmed = true;
                        say(
                            events,
                            "The top of the plinth dips a hair under the new weight, and holds. Nothing else in the room moves.",
                        );
                    } else {
                        self.puzzles[n].wrong += 1;
                        say(
                            events,
                            if left > want {
                                "The top of the plinth sinks under too much weight. Something under it lets go."
                            } else {
                                "The top of the plinth comes up a finger's width, light of what it held. Something under it lets go."
                            },
                        );
                        self.spring_attached(seal, events);
                    }
                }
                Parts::Gaze { .. } | Parts::Name { .. } => {}
            }
        }
    }

    /// What a search turns up about a puzzle close by, given the
    /// Detection total it was made with: the door that opens to the
    /// dark has no lamp soot on it, a line runs through a mosaic, a
    /// piece of wall is a door. Returns how many things it found.
    pub(crate) fn puzzle_search(&mut self, total: i32, events: &mut Vec<Event>) -> u32 {
        let here = self.player().pos;
        let mut found = 0;
        for n in 0..self.puzzles.len() {
            let seal = self.puzzles[n].seal;
            let at = self.structure(seal).pos;
            if at.level != here.level {
                continue;
            }
            let needs = crate::trap::tier_difficulty(self.puzzles[n].tier).target();
            match &mut self.puzzles[n].parts {
                Parts::Dark { soot, .. } => {
                    if !*soot && at.distance(here) <= 2 {
                        *soot = true;
                        found += 1;
                        say(
                            events,
                            "Every other door down here is black along the lintel with the soot of old lamps. This one is clean. Nobody has ever stood before it with a light.",
                        );
                    }
                }
                Parts::Gaze { mosaic, .. } => {
                    let mosaic = *mosaic;
                    let floor = self.structure(mosaic);
                    if floor.hidden && floor.pos.distance(here) <= 1 && total >= needs {
                        self.structures[mosaic.0 as usize].hidden = false;
                        found += 1;
                        say(
                            events,
                            "You sweep the dust off the floor with the side of your boot. Under it is a mosaic, and in the mosaic one line of darker stones that does not belong to the pattern.",
                        );
                    }
                    // The door itself is one step harder to find.
                    if self.structure(seal).hidden && at.is_adjacent(here) && total >= needs + 2 {
                        self.structures[seal.0 as usize].hidden = false;
                        found += 1;
                        say(
                            events,
                            "The mortar in this stretch of wall is too even, and a hair of cold air comes through it. It is a door, made to slide, with no handle on this side and nothing to pick.",
                        );
                    }
                }
                _ => {}
            }
        }
        found
    }

    /// What looking at a part of a puzzle tells, beyond what it is.
    pub(crate) fn puzzle_note(&self, id: StructureId) -> Option<String> {
        let p = &self.puzzles[self.puzzle_of(id)?];
        let open = self.structure(p.seal).state == OpenState::Open;
        Some(match &p.parts {
            Parts::Offering {
                altar,
                painting,
                order,
                ..
            } => {
                if id == p.seal {
                    "An altar is cut into the face of it, with gifts laid on it in a row.".into()
                } else if id == *altar {
                    let laid = self.on_altar(*altar);
                    format!(
                        "There are {} hollows worn in the top, in a row, and the same altar is cut on the door of the vault. {}",
                        order.len(),
                        if laid.is_empty() {
                            "Nothing lies on it.".to_string()
                        } else {
                            format!("On it, in order: {}.", row(&laid))
                        }
                    )
                } else if id == *painting && p.known {
                    format!("The gifts, first to last: {}.", row(order))
                } else if id == *painting && p.tried {
                    "The gifts are plain enough. Which end of the row comes first is not.".into()
                } else {
                    "Mourners with gifts, filing past an altar. It would bear a closer look.".into()
                }
            }
            Parts::Dark { soot, .. } => {
                let mut text =
                    "A closed eye is cut in the middle of it, and a line of old letters runs along the lintel.".to_string();
                if p.known {
                    text += " It opens to the dark: no light within six tiles for ten turns.";
                } else if *soot {
                    text += " There is no lamp soot on it anywhere.";
                }
                if open && self.structure(p.seal).spiked {
                    text += " A spike holds it open.";
                }
                text
            }
            Parts::Levers {
                levers,
                pulled,
                wedged,
                posted,
                path,
            } => {
                if id == p.seal {
                    "There is no winch and no chain to haul on. Whatever lifts it is somewhere else.".into()
                } else {
                    let i = levers.iter().position(|l| *l == id).unwrap_or(0) as u8;
                    if open {
                        "It is down, and whatever it worked has run its course.".into()
                    } else if *wedged == Some(i) {
                        "It is spiked down. In the wall behind it something grinds without stopping.".into()
                    } else if matches!(pulled, Some((j, _)) if *j == i) {
                        "It is down, and the wall behind it is grinding.".into()
                    } else if *posted == Some(i) {
                        "A hired hand stands by it, waiting for the sound of yours.".into()
                    } else {
                        format!(
                            "It is up. A groove in the floor runs from under it off into the dark: there is another like it, some {path} steps away."
                        )
                    }
                }
            }
            Parts::Gaze { statues, mosaic } => {
                if id == p.seal {
                    if open {
                        "It has slid aside into the wall. From here every statue in the place is looking at you.".into()
                    } else {
                        "A slab cut to pass for wall, in a groove. It has no handle, no lock and no hinge.".into()
                    }
                } else if id == *mosaic {
                    if p.known {
                        format!(
                            "The dark line runs out at the wall to the {}, where the statues are meant to look.",
                            WAYS[way(self.structure(id).pos, self.structure(p.seal).pos) as usize]
                        )
                    } else {
                        "Knots and waves in small stones, and one darker line that keeps straight through all of it.".into()
                    }
                } else {
                    let s = statues.iter().find(|s| s.id == id)?;
                    let mut text = format!(
                        "It stands on a drum let into the floor, and the floor round the drum is scored in a ring: it has been turned before. It looks to the {}.",
                        WAYS[s.facing as usize]
                    );
                    if open {
                        text += " It is looking at the open door.";
                    } else if p.known && s.facing == s.want {
                        text += " That is along the line in the floor.";
                    } else if p.known {
                        text += &format!(
                            " The line in the floor would have it look to the {}.",
                            WAYS[s.want as usize]
                        );
                    }
                    text
                }
            }
            Parts::Plinth { treasure, done, .. } => {
                if *done {
                    "The top of it is a plate on a pin, and it has done what it was made to do."
                        .into()
                } else {
                    let w = self.loaded_weight(*treasure);
                    let heft = if self.player().character.skill(Skill::Packing) >= 3 {
                        format!(
                            "{}, to your eye, and you are not often wrong",
                            crate::carry::stones(w)
                        )
                    } else {
                        match w {
                            0..=9 => "something light",
                            10..=29 => "a middling weight",
                            _ => "something heavy",
                        }
                        .to_string()
                    };
                    format!(
                        "The top is a little proud of the block, as if it sat on something. What lies on it weighs {heft}. There is room beside it for something else."
                    )
                }
            }
            Parts::Name { rings, carvings } => {
                let d = rules();
                let sign = |r: &Ring, place: u8| d.signs[r.signs[place as usize] as usize].as_str();
                if id == p.seal {
                    if open {
                        return Some(
                            "Its rings have dropped into the stone. It was called by its name."
                                .into(),
                        );
                    }
                    let mut text = String::from("Three rings of signs are cut round a boss, each ring free to turn, and a word is cut under them.");
                    for (i, r) in rings.iter().enumerate() {
                        let all: Vec<&str> = r
                            .signs
                            .iter()
                            .map(|s| d.signs[*s as usize].as_str())
                            .collect();
                        text += &format!(
                            " The {} ring: {}; it stands at {}.",
                            nth(i),
                            all.join(", "),
                            sign(r, r.set)
                        );
                    }
                    let notes: Vec<String> = carvings
                        .iter()
                        .filter(|c| c.tried && !(c.lie && c.sure))
                        .map(|c| {
                            let r = &rings[c.ring as usize];
                            let s = sign(r, if c.lie { c.other } else { r.right });
                            if c.sure {
                                format!("{s} ({} part, sure)", nth(c.ring as usize))
                            } else {
                                s.to_string()
                            }
                        })
                        .collect();
                    if !notes.is_empty() {
                        text += &format!(" Copied from the walls near here: {}.", notes.join("; "));
                    }
                    text
                } else {
                    let c = carvings.iter().find(|c| c.id == id)?;
                    let r = &rings[c.ring as usize];
                    let s = sign(r, if c.lie { c.other } else { r.right });
                    match (c.tried, c.sure, c.lie) {
                        (false, _, _) => "One sign, cut large, with a border round it. It would bear a closer look.".into(),
                        (true, true, true) => format!("{s}, cut by a later hand to mislead."),
                        (true, true, false) => format!("{s}: the {} part of a name.", nth(c.ring as usize)),
                        (true, false, _) => format!("{s}. Part of a name, perhaps."),
                    }
                }
            }
        })
    }

    /// How a part of a puzzle is drawn: the sheet and the frame on it
    /// (frames come in pairs, plain and lit, and this counts pairs).
    /// None for a part that is drawn as any other thing of its kind.
    pub fn puzzle_sheet(&self, id: StructureId) -> Option<(&'static str, u32)> {
        let p = &self.puzzles[self.puzzle_of(id)?];
        let open = self.structure(p.seal).state == OpenState::Open;
        const SEAL: &str = "structures/vault_seal";
        // The carvings on a seal: an altar, a closed eye, rings, none.
        let seal = |closed: u32| Some((SEAL, if open { 2 } else { closed }));
        match &p.parts {
            Parts::Offering { .. } => (id == p.seal).then(|| seal(0)).flatten(),
            Parts::Dark { .. } => seal(1),
            Parts::Levers {
                levers,
                pulled,
                wedged,
                ..
            } => {
                let i = levers.iter().position(|l| *l == id)? as u8;
                let down = open || *wedged == Some(i) || matches!(pulled, Some((j, _)) if *j == i);
                Some(("structures/lever", down as u32))
            }
            Parts::Gaze { statues, mosaic } => {
                if id == p.seal {
                    seal(4)
                } else if id == *mosaic {
                    Some(("structures/mosaic", p.known as u32))
                } else {
                    // The sheet has four ways: down, right, up, left.
                    let s = statues.iter().find(|s| s.id == id)?;
                    Some((
                        "structures/statue_turned",
                        match s.facing {
                            3..=5 => 0,
                            2 => 1,
                            6 => 3,
                            _ => 2,
                        },
                    ))
                }
            }
            Parts::Plinth { .. } => None,
            Parts::Name { carvings, .. } => {
                if id == p.seal {
                    seal(3)
                } else {
                    let c = carvings.iter().find(|c| c.id == id)?;
                    Some(("structures/inscription", c.tried as u32))
                }
            }
        }
    }

    /// The way a statue of a puzzle looks, of eight, for a mark drawn
    /// on it: the picture has only four.
    pub fn statue_way(&self, id: StructureId) -> Option<u8> {
        let p = &self.puzzles[self.puzzle_of(id)?];
        let Parts::Gaze { statues, .. } = &p.parts else {
            return None;
        };
        statues.iter().find(|s| s.id == id).map(|s| s.facing)
    }

    /// A part of the first puzzle of a kind, for a test script: "door"
    /// (the door itself, or the plinth), "altar", "painting", "lever0",
    /// "lever1", "statue0" and on, "mosaic", "plinth", "carving0" and on.
    pub fn puzzle_part(&self, kind: &str, part: &str) -> Option<StructureId> {
        let p = self.puzzles.iter().find(|p| p.template.id() == kind)?;
        Some(match (&p.parts, part) {
            (_, "door") => p.seal,
            (Parts::Offering { altar, .. }, "altar") => *altar,
            (Parts::Offering { painting, .. }, "painting") => *painting,
            (Parts::Levers { levers, .. }, "lever0") => levers[0],
            (Parts::Levers { levers, .. }, "lever1") => levers[1],
            (Parts::Gaze { mosaic, .. }, "mosaic") => *mosaic,
            (Parts::Gaze { statues, .. }, part) => {
                let i: usize = part.strip_prefix("statue")?.parse().ok()?;
                statues.get(i)?.id
            }
            (Parts::Plinth { .. }, "plinth") => p.seal,
            (Parts::Name { carvings, .. }, part) => {
                let i: usize = part.strip_prefix("carving")?.parse().ok()?;
                carvings.get(i)?.id
            }
            _ => return None,
        })
    }

    /// A free tile beside a part of the first puzzle of a kind, for a
    /// test script. Its "door" is the tile before the door.
    pub fn puzzle_spot(&self, kind: &str, part: &str) -> Option<GridPos> {
        let p = self.puzzles.iter().find(|p| p.template.id() == kind)?;
        if part == "door" && p.template != Template::Plinth {
            return Some(p.outside);
        }
        let at = self.structure(self.puzzle_part(kind, part)?).pos;
        Dir8::ALL
            .into_iter()
            .map(|d| at.offset(d.delta().0, d.delta().1))
            .find(|pos| self.is_passable(*pos) && self.actor_at(*pos).is_none())
    }

    /// Lays a puzzle of every kind the field has none of, in the maze,
    /// so that a test script can try each. False when one finds no room.
    pub fn puzzle_of_each(&mut self) -> bool {
        let mut all = true;
        for template in Template::ALL {
            if self.puzzles.iter().any(|p| p.template == template) {
                continue;
            }
            let rooms: Vec<usize> = (0..self.rooms.len())
                .filter(|i| self.rooms[*i].level as usize == MAZE && self.rooms[*i].zone != 0)
                .collect();
            let laid = rooms.into_iter().any(|room| {
                let zone = self.rooms[room].zone;
                let tier = self
                    .districts()
                    .get(zone as usize - 1)
                    .map_or(1, |d| d.tier);
                let crowded = self
                    .puzzles
                    .iter()
                    .any(|p| p.level as usize == MAZE && p.zone == zone);
                !crowded
                    && self
                        .vault_door(room)
                        .is_some_and(|(door, out)| self.lay_puzzle(template, room, door, out, tier))
            });
            all &= laid;
        }
        all
    }

    /// The treasure on the nearest plinth, with a jar of its weight
    /// set beside it first or with nothing. For a test script, which
    /// then lifts it.
    pub fn plinth_treasure(&mut self, stand_in: bool) -> Option<ItemId> {
        let here = self.player().pos;
        let found = self
            .puzzles
            .iter()
            .filter(|p| p.level as usize == here.level)
            .filter_map(|p| match &p.parts {
                Parts::Plinth { treasure, .. } => Some((p.seal, *treasure)),
                _ => None,
            })
            .min_by_key(|(seal, _)| self.structure(*seal).pos.distance(here));
        let (seal, treasure) = found?;
        if let Some(storage) = self.structure(seal).container.filter(|_| stand_in) {
            self.spawn_item(ItemKind::OrganJar, ItemLocation::Container(storage));
        }
        Some(treasure)
    }

    /// Gathers the gifts of the nearest offering puzzle from wherever
    /// they lie and sets them on its altar, in the painted order or
    /// backwards. For a test script; false when there is none, or a
    /// gift is gone.
    pub fn lay_gifts(&mut self, right: bool) -> bool {
        let here = self.player().pos;
        let found = self
            .puzzles
            .iter()
            .filter(|p| p.level as usize == here.level)
            .filter_map(|p| match &p.parts {
                Parts::Offering { altar, goods, .. } => Some((*altar, goods.clone())),
                _ => None,
            })
            .min_by_key(|(altar, _)| self.structure(*altar).pos.distance(here));
        let Some((altar, mut goods)) = found else {
            return false;
        };
        let Some(storage) = self.structure(altar).container else {
            return false;
        };
        if !right {
            goods.reverse();
        }
        // Off the altar first, so that they go back on in order.
        let kinds: Vec<ItemKind> = goods.iter().map(|g| self.item(*g).kind).collect();
        for item in &goods {
            if self.item(*item).location == ItemLocation::Gone {
                return false;
            }
            self.destroy_item(*item);
        }
        // Along the top of the altar, one to a hollow, left to right.
        let at = self.structure(altar).pos;
        let mut laid = Vec::new();
        for (i, kind) in kinds.into_iter().enumerate() {
            let Some(id) = self.spawn_item(kind, ItemLocation::Ground(at)) else {
                return false;
            };
            if !self.move_to_container(id, storage, Some((i as u32, 0))) {
                return false;
            }
            laid.push(id);
        }
        if !right {
            laid.reverse();
        }
        for p in &mut self.puzzles {
            if let Parts::Offering {
                altar: a, goods, ..
            } = &mut p.parts
            {
                if *a == altar {
                    *goods = laid.clone();
                }
            }
        }
        true
    }

    /// The puzzles in a line, for a test script: how many, and the
    /// nearest to the looter.
    pub fn puzzle_line(&self) -> String {
        let here = self.player().pos;
        let near = self
            .puzzles
            .iter()
            .filter(|p| p.level as usize == here.level)
            .min_by_key(|p| {
                // By the nearest of its parts: a statue of a gaze puzzle
                // may stand nearer another vault's door than its own.
                p.structures()
                    .into_iter()
                    .map(|s| self.structure(s).pos.distance(here))
                    .min()
                    .unwrap_or(u32::MAX)
            });
        let kinds = Template::ALL
            .iter()
            .map(|t| {
                let n = self.puzzles.iter().filter(|p| p.template == *t).count();
                format!("{} {n}", t.id())
            })
            .collect::<Vec<_>>()
            .join(" ");
        let Some(p) = near else {
            return format!(
                "puzzles {} ({kinds}); none on this level",
                self.puzzles.len()
            );
        };
        let more = match &p.parts {
            Parts::Offering { order, shut_at, .. } => format!(
                "gifts {}; shutting {}",
                order.iter().map(|k| k.name()).collect::<Vec<_>>().join(" "),
                shut_at.is_some()
            ),
            Parts::Dark { dark, .. } => format!("dark {dark}"),
            Parts::Levers {
                path,
                pulled,
                wedged,
                posted,
                ..
            } => format!(
                "path {path}; pulled {}; wedged {}; posted {}",
                pulled.is_some(),
                wedged.is_some(),
                posted.is_some()
            ),
            Parts::Gaze { statues, mosaic } => {
                let ways = |f: fn(&Pivot) -> u8| {
                    statues
                        .iter()
                        .map(|s| f(s).to_string())
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                format!(
                    "facing {}; want {}; mosaic found {}; door found {}",
                    ways(|s| s.facing),
                    ways(|s| s.want),
                    !self.structure(*mosaic).hidden,
                    !self.structure(p.seal).hidden
                )
            }
            Parts::Plinth { treasure, done, .. } => {
                format!("weight {}; done {done}", self.loaded_weight(*treasure))
            }
            Parts::Name { rings, carvings } => {
                let places = |f: fn(&Ring) -> u8| {
                    rings
                        .iter()
                        .map(|r| f(r).to_string())
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                format!(
                    "set {}; right {}; of {}; carvings {}; read {}; lies {}",
                    places(|r| r.set),
                    places(|r| r.right),
                    places(|r| r.signs.len() as u8),
                    carvings.len(),
                    carvings.iter().filter(|c| c.tried).count(),
                    carvings.iter().filter(|c| c.lie).count()
                )
            }
        };
        format!(
            "puzzles {} ({kinds}); nearest {}; open {}; solved {}; forced {}; known {}; wrong {}; {more}",
            self.puzzles.len(),
            p.template.id(),
            self.structure(p.seal).state == OpenState::Open,
            p.solved,
            p.forced,
            p.known,
            p.wrong
        )
    }
}

fn steps_of(tier: u8) -> usize {
    steps(tier)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::action::{Action, ItemDest};
    use crate::background::Background;
    use crate::restock::Room;
    use crate::task::Job;
    use crate::world::{Interaction, InteractionTarget};

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn messages(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn dice(w: &mut World, want: (i32, i32)) {
        for seed in 0..100_000 {
            let mut rng = crate::rng::Rng::new(seed);
            if (rng.range(1, 6), rng.range(1, 6)) == want {
                w.play_rng = crate::rng::Rng::new(seed);
                return;
            }
        }
        panic!("no seed rolls {want:?}");
    }

    /// A long room, a middle room, and on the right a room with one
    /// doorway that makes a vault.
    const HALLS: &[&str] = &[
        "#################################",
        "#...............#.......#.......#",
        "#@..............................#",
        "#...............#.......#.......#",
        "#################################",
    ];

    fn halls(template: Template) -> World {
        halls_at(template, 2)
    }

    pub(crate) fn halls_at(template: Template, tier: u8) -> World {
        let mut w = World::from_rows(HALLS, Background::Gravedigger, 5);
        w.no_wandering = true;
        for rect in [(0, 0, 17, 5), (16, 0, 9, 5), (24, 0, 9, 5)] {
            w.rooms.push(Room {
                level: 1,
                rect,
                zone: 0,
                lair: false,
                entered: false,
                news: None,
            });
        }
        let (door, outside) = w
            .vault_door(2)
            .expect("the right-hand room has one doorway");
        assert_eq!((door, outside), (at(24, 2), at(23, 2)));
        assert!(w.lay_puzzle(template, 2, door, outside, tier));
        assert_eq!(w.puzzle_problems(), Vec::<String>::new());
        // Nothing burns until a test lights it, and the dead are known.
        for item in w.items.iter_mut() {
            item.lit = false;
        }
        for a in w.actors.iter_mut().skip(1) {
            a.met = true;
        }
        w
    }

    fn put(w: &mut World, pos: GridPos) {
        w.player_mut().pos = pos;
        w.refresh_sight();
    }

    /// Stands the looter beside a structure and does something at it.
    fn work(w: &mut World, id: StructureId, act: PuzzleAct) -> String {
        let pos = w.structure(id).pos;
        let beside = Dir8::ALL
            .into_iter()
            .map(|d| pos.offset(d.delta().0, d.delta().1))
            .find(|p| w.is_passable(*p) && w.actor_at(*p).is_none())
            .expect("room beside it");
        put(w, beside);
        w.player_mut().dread = 0;
        messages(&w.perform(Action::Interact(
            InteractionTarget::Structure(id),
            Interaction::Puzzle(act),
        )))
    }

    fn wait(w: &mut World, turns: u32) -> String {
        let mut said = String::new();
        for _ in 0..turns {
            w.player_mut().dread = 0;
            said += &messages(&w.perform(Action::Wait));
            said.push('\n');
        }
        said
    }

    fn is_open(w: &World) -> bool {
        w.structure(w.puzzles[0].seal).state == OpenState::Open
    }

    fn lay(w: &mut World, altar: StructureId, kinds: &[ItemKind]) {
        let storage = w.structure(altar).container.expect("an altar holds things");
        let old: Vec<ItemId> = w.container(storage).items().iter().map(|i| i.0).collect();
        for item in old {
            w.destroy_item(item);
        }
        for kind in kinds {
            w.spawn_item(*kind, ItemLocation::Container(storage))
                .expect("room on the altar");
        }
    }

    #[test]
    fn a_vault_is_shut_with_a_tomb_of_rank_and_a_guard_behind_its_door() {
        let w = halls(Template::Offering);
        let p = &w.puzzles[0];
        let seal = w.structure(p.seal);
        assert_eq!(seal.kind, StructureKind::VaultSeal);
        assert!(seal.blocks_movement() && seal.blocks_sight());
        let tomb = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Sarcophagus && p.holds(s.pos))
            .expect("a tomb in the vault");
        let burial = tomb.1.burial.expect("still shut");
        assert!(matches!(burial.rank, Rank::Noble | Rank::Royal));
        let storage = tomb.1.container.unwrap();
        assert!(w
            .container(storage)
            .items()
            .iter()
            .any(|(i, _, _)| w.item(*i).notable));
        assert!(w
            .actors()
            .any(|(id, a)| id != ActorId::PLAYER && p.holds(a.pos)));
        // The brute way in: a bricked wall at double duration.
        assert_eq!(w.jobs_for(p.seal), vec![Job::BreakWall]);
        assert_eq!(w.task_base_turns(Job::BreakWall, p.seal), 360);
    }

    #[test]
    fn gifts_in_the_painted_order_open_the_vault_and_a_wrong_row_is_paid_for() {
        let mut w = halls(Template::Offering);
        let Parts::Offering {
            altar,
            painting,
            order,
            goods,
            ..
        } = w.puzzles[0].parts.clone()
        else {
            panic!("an offering puzzle");
        };
        assert_eq!(order.len(), 3);
        assert_eq!(goods.len(), 3);
        // A failed reading gives the row and not its end; it is not
        // rolled again.
        dice(&mut w, (1, 2));
        let said = work(&mut w, painting, PuzzleAct::StudyPainting);
        assert!(said.contains("Which end of the row"), "{said}");
        assert!(!w.puzzles[0].known);
        let again = work(&mut w, painting, PuzzleAct::StudyPainting);
        assert!(again.contains("Which end of the row"), "{again}");

        // Too few gifts is no answer at all.
        lay(&mut w, altar, &order[..2]);
        let said = work(&mut w, altar, PuzzleAct::Offer);
        assert!(said.contains("2 of them are filled"), "{said}");
        assert_eq!(w.puzzles[0].wrong, 0);

        // The row backwards: dread, alarm, and on the third the guard.
        let mut wrong = order.clone();
        wrong.reverse();
        lay(&mut w, altar, &wrong);
        let alarm = w.alarm(1);
        let said = work(&mut w, altar, PuzzleAct::Offer);
        assert!(said.contains("Nothing opens"), "{said}");
        assert!(said.contains("Dread 1 of"), "{said}");
        assert!(w.alarm(1) >= alarm + 5.0);
        assert!(!is_open(&w));
        work(&mut w, altar, PuzzleAct::Offer);
        let said = work(&mut w, altar, PuzzleAct::Offer);
        assert!(said.contains("gets to its feet"), "{said}");

        // The right row.
        lay(&mut w, altar, &order);
        let said = work(&mut w, altar, PuzzleAct::Offer);
        assert!(said.contains("swings in on the dark"), "{said}");
        assert!(is_open(&w) && w.puzzles[0].solved);
    }

    /// The done line of the milestone: one sealed tomb, opened by
    /// pickaxe, by its puzzle and by a rite, each at a cost of its own.
    #[test]
    fn a_sealed_vault_opens_three_ways_and_each_costs_something_else() {
        use crate::rite::{RiteChoice, RiteId};
        use crate::rules::Attribute;

        // By pickaxe: hours of work, and the barrow hears every blow.
        let mut w = halls(Template::Offering);
        let seal = w.puzzles[0].seal;
        put(&mut w, at(23, 2));
        let (began, quiet) = (w.turn(), w.alarm(1));
        let mut picks = 1;
        for _ in 0..400 {
            // Hours in the dark by a vault are their own trial: the
            // looter's nerve is another test's business.
            w.player_mut().dread = 0;
            put(&mut w, at(23, 2));
            // The wall outlasts a pickaxe.
            if w.jobs_for(seal).is_empty() {
                w.hand(crate::loot::Find::plain(ItemKind::Pickaxe), &mut Vec::new())
                    .expect("room for a pickaxe");
                picks += 1;
            }
            w.perform(Action::Interact(
                InteractionTarget::Structure(seal),
                Interaction::Work(Job::BreakWall),
            ));
            let mut guard = 0;
            while w.task().is_some() {
                w.perform(Action::Continue);
                guard += 1;
                assert!(guard < 10_000, "the work never ends");
            }
            if is_open(&w) {
                break;
            }
            w.perform(Action::Rest);
            while w.task().is_some() {
                w.perform(Action::Continue);
            }
        }
        assert!(is_open(&w), "a pickaxe gets through in the end");
        assert!(picks >= 2, "and it takes more than one");
        let by_pick = w.turn() - began;
        assert!(by_pick >= 200, "{by_pick} turns");
        let din = w.alarm(1) - quiet;
        assert!(din > 0.0, "breaking in is heard");
        assert!(w.puzzles[0].forced && !w.puzzles[0].solved);
        assert_eq!(w.sorcery().years, 0);

        // By its answer: a few turns, no noise, and the gifts stay on
        // the altar.
        let mut w = halls(Template::Offering);
        let Parts::Offering { altar, order, .. } = w.puzzles[0].parts.clone() else {
            panic!("an offering puzzle");
        };
        let (began, quiet) = (w.turn(), w.alarm(1));
        lay(&mut w, altar, &order);
        work(&mut w, altar, PuzzleAct::Offer);
        assert!(is_open(&w));
        let by_answer = w.turn() - began;
        assert!(by_answer * 10 < by_pick, "{by_answer} against {by_pick}");
        assert!(
            w.alarm(1) - quiet < din / 4.0,
            "a door swinging is not a pickaxe"
        );
        assert!(w.puzzles[0].solved && !w.puzzles[0].forced);
        let storage = w.structure(altar).container.unwrap();
        assert_eq!(w.container(storage).items().len(), order.len());

        // By a rite: at once and in silence, for a year of the looter's
        // life that does not come back.
        let mut w = halls(Template::Offering);
        put(&mut w, at(23, 2));
        assert!(w
            .player_mut()
            .character
            .set_skill(Skill::Witchcraft, 5, 1000));
        w.teach(RiteId::Unseal);
        let was = w.player().character.attribute(Attribute::Strength);
        let (began, quiet) = (w.turn(), w.alarm(1));
        dice(&mut w, (6, 5));
        let said = messages(&w.perform(Action::Rite(
            RiteId::Unseal,
            RiteChoice::Give(Attribute::Strength),
        )));
        assert!(is_open(&w), "{said}");
        assert!(w.turn() - began < by_pick / 10);
        assert!(w.alarm(1) <= quiet);
        assert!(w.puzzles[0].forced && !w.puzzles[0].solved);
        assert_eq!(w.sorcery().years, 1);
        assert_eq!(w.player().character.attribute(Attribute::Strength), was - 1);
    }

    #[test]
    fn the_painting_read_with_lore_gives_the_order_outright() {
        let mut w = halls(Template::Offering);
        let Parts::Offering {
            painting, order, ..
        } = w.puzzles[0].parts.clone()
        else {
            panic!("an offering puzzle");
        };
        dice(&mut w, (6, 5));
        let said = work(&mut w, painting, PuzzleAct::StudyPainting);
        assert!(said.contains(&row(&order)), "{said}");
        assert!(w.puzzles[0].known);
        let looked = messages(&w.perform(Action::Interact(
            InteractionTarget::Structure(painting),
            Interaction::Examine,
        )));
        assert!(looked.contains("first to last"), "{looked}");
    }

    #[test]
    fn the_vault_shuts_twenty_turns_after_a_gift_is_taken_back() {
        let mut w = halls(Template::Offering);
        let Parts::Offering { altar, order, .. } = w.puzzles[0].parts.clone() else {
            panic!("an offering puzzle");
        };
        lay(&mut w, altar, &order);
        work(&mut w, altar, PuzzleAct::Offer);
        assert!(is_open(&w));
        wait(&mut w, 30);
        assert!(is_open(&w), "it stays open while the gifts lie");
        lay(&mut w, altar, &order[..2]);
        let said = wait(&mut w, 19);
        assert!(said.contains("sand has started to run"), "{said}");
        assert!(is_open(&w));
        let said = wait(&mut w, 3);
        assert!(said.contains("swings to"), "{said}");
        assert!(!is_open(&w));
        // And the same gifts open it again.
        lay(&mut w, altar, &order);
        work(&mut w, altar, PuzzleAct::Offer);
        assert!(is_open(&w));
    }

    #[test]
    fn the_door_with_the_closed_eye_opens_to_ten_turns_of_dark_and_shuts_to_light() {
        let mut w = halls(Template::Dark);
        let seal = w.puzzles[0].seal;
        put(&mut w, at(21, 2));
        let torch = w
            .spawn_item(ItemKind::Torch, ItemLocation::Ground(at(20, 2)))
            .unwrap();
        w.items[torch.0 as usize].lit = true;
        wait(&mut w, 15);
        assert!(!is_open(&w), "a light within six tiles keeps it shut");
        w.items[torch.0 as usize].lit = false;
        wait(&mut w, 9);
        assert!(!is_open(&w));
        let said = wait(&mut w, 1);
        assert!(said.contains("stone moves on stone"), "{said}");
        assert!(is_open(&w) && w.puzzles[0].solved);
        w.items[torch.0 as usize].lit = true;
        let said = wait(&mut w, 1);
        assert!(said.contains("swings shut"), "{said}");
        assert!(!is_open(&w));

        // A spike holds it.
        w.items[torch.0 as usize].lit = false;
        wait(&mut w, 10);
        assert!(is_open(&w));
        assert!(w.give(ItemKind::Spikes));
        let said = work(&mut w, seal, PuzzleAct::SpikeOpen);
        assert!(said.contains("stand open"), "{said}");
        w.items[torch.0 as usize].lit = true;
        wait(&mut w, 3);
        assert!(is_open(&w));
    }

    #[test]
    fn the_lintel_tells_a_reader_and_a_search_finds_no_soot() {
        let mut w = halls(Template::Dark);
        let seal = w.puzzles[0].seal;
        put(&mut w, at(23, 2));
        let said = messages(&w.perform(Action::Search));
        assert!(said.contains("soot of old lamps"), "{said}");
        dice(&mut w, (6, 5));
        let said = work(&mut w, seal, PuzzleAct::ReadLintel);
        assert!(said.contains("open to the dark"), "{said}");
        assert!(w.puzzles[0].known);
        assert!(!w.puzzle_acts(seal).contains(&PuzzleAct::ReadLintel));
    }

    #[test]
    fn two_levers_want_a_runner_or_a_spike() {
        let mut w = halls(Template::Levers);
        let Parts::Levers { levers, path, .. } = w.puzzles[0].parts.clone() else {
            panic!("a lever puzzle");
        };
        assert!((15..=30).contains(&path));
        assert_eq!(
            w.structure(w.puzzles[0].seal).kind,
            StructureKind::VaultGate
        );
        // One lever alone grinds and stops.
        let said = work(&mut w, levers[0], PuzzleAct::Pull);
        assert!(said.contains("starts to grind"), "{said}");
        let lasts = (path * 7).div_ceil(10);
        let said = wait(&mut w, lasts + 1);
        assert!(said.contains("The grinding stops"), "{said}");
        assert!(!is_open(&w));
        // Pulled in time, the other opens the grate.
        work(&mut w, levers[0], PuzzleAct::Pull);
        let said = work(&mut w, levers[1], PuzzleAct::Pull);
        assert!(said.contains("goes up into its slot"), "{said}");
        assert!(is_open(&w) && w.puzzles[0].solved);

        // With a spike in the slot there is no hurry.
        let mut w = halls(Template::Levers);
        assert!(w.give(ItemKind::Spikes));
        dice(&mut w, (6, 5));
        let said = work(&mut w, levers[0], PuzzleAct::Wedge);
        assert!(said.contains("It stays down"), "{said}");
        wait(&mut w, 60);
        let said = work(&mut w, levers[1], PuzzleAct::Pull);
        assert!(said.contains("goes up into its slot"), "{said}");
        assert!(is_open(&w));
    }

    #[test]
    fn a_verse_on_a_stone_nearby_says_where_the_statues_look() {
        let mut w = halls(Template::Gaze);
        let Parts::Gaze { mosaic, .. } = w.puzzles[0].parts.clone() else {
            panic!("a gaze puzzle");
        };
        assert!(!w.puzzles[0].known);
        let seal = w.puzzles[0].seal;
        let stone = w.structure(seal).pos;
        let mut events = Vec::new();
        assert!(w.gaze_told_by_stone(stone, &mut events));
        let want = WAYS[way(w.structure(mosaic).pos, w.structure(seal).pos) as usize];
        assert!(w.puzzles[0].known);
        assert!(
            events.iter().any(
                |e| matches!(e, Event::Message(m) if m.contains(&format!("watch the {want} wall")))
            ),
            "{events:?}"
        );
        // Once known, a second stone tells nothing more.
        assert!(!w.gaze_told_by_stone(stone, &mut Vec::new()));
    }

    #[test]
    fn running_is_half_the_time_for_a_point_of_stamina() {
        let mut w = halls(Template::Dark);
        let (before, wind) = (w.time, w.player().stamina);
        w.perform(Action::Run(Dir8::E));
        assert_eq!(w.player().pos, at(2, 2));
        assert_eq!(w.time - before, 50);
        assert_eq!(w.player().stamina, wind - 1);
        w.player_mut().stamina = 0;
        let before = w.time;
        let said = messages(&w.perform(Action::Run(Dir8::E)));
        assert!(said.contains("no wind left"), "{said}");
        assert_eq!(w.time - before, 100);
    }

    #[test]
    fn a_forced_vault_is_open_for_good() {
        let mut w = halls(Template::Dark);
        let seal = w.puzzles[0].seal;
        w.structures[seal.0 as usize].state = OpenState::Open;
        w.vault_forced(seal);
        put(&mut w, at(21, 2));
        let torch = w
            .spawn_item(ItemKind::Torch, ItemLocation::Ground(at(20, 2)))
            .unwrap();
        w.items[torch.0 as usize].lit = true;
        wait(&mut w, 5);
        assert!(is_open(&w));
        assert!(w.puzzle_line().contains("forced true"));
    }

    #[test]
    fn statues_turned_to_one_place_open_the_wall_there() {
        let mut w = halls(Template::Gaze);
        let seal = w.puzzles[0].seal;
        let Parts::Gaze { statues, mosaic } = w.puzzles[0].parts.clone() else {
            panic!("a gaze puzzle has statues");
        };
        assert_eq!(statues.len(), 3);
        assert!(w.structure(seal).hidden && w.structure(mosaic).hidden);
        // What passes for wall is wall: nothing to do at it, and
        // walking into it does not set about breaking it.
        put(&mut w, at(23, 2));
        assert!(w.interactions_at(at(24, 2)).is_empty());
        assert_eq!(w.perform(Action::Move(Dir8::E)), vec![Event::Blocked]);
        assert!(w.task().is_none());
        // A search beside the mosaic turns it up, and its line says
        // where the statues are to look.
        let floor = w.structure(mosaic).pos;
        put(&mut w, floor.offset(1, 0));
        dice(&mut w, (6, 6));
        let said = messages(&w.perform(Action::Search));
        assert!(said.contains("one line of darker stones"), "{said}");
        assert!(!w.structure(mosaic).hidden && w.structure(seal).hidden);
        let said = work(&mut w, mosaic, PuzzleAct::FollowLine);
        assert!(said.contains("to the east"), "{said}");
        assert!(w.puzzles[0].known);
        let note = w.puzzle_note(statues[0].id).unwrap();
        assert!(
            note.contains(&format!("look to the {}", WAYS[statues[0].want as usize])),
            "{note}"
        );
        // A statue that will not come round costs the time and the noise.
        dice(&mut w, (1, 1));
        let before = w.turn();
        let said = work(&mut w, statues[0].id, PuzzleAct::TurnRight);
        assert!(said.contains("does not give"), "{said}");
        assert_eq!(w.turn() - before, 2);
        // Each is turned the short way round until it looks down the line.
        for s in &statues {
            let right = (s.want + 8 - s.facing) % 8;
            let (act, n) = if right <= 4 {
                (PuzzleAct::TurnRight, right)
            } else {
                (PuzzleAct::TurnLeft, 8 - right)
            };
            for _ in 0..n {
                assert!(!is_open(&w));
                dice(&mut w, (6, 5));
                work(&mut w, s.id, act);
            }
        }
        assert!(is_open(&w) && w.puzzles[0].solved);
        assert!(!w.structure(seal).hidden);
        assert!(w.puzzle_acts(statues[0].id).is_empty());
        assert_eq!(w.puzzle_sheet(seal), Some(("structures/vault_seal", 2)));
    }

    #[test]
    fn the_door_the_statues_look_at_can_be_found_and_broken() {
        let mut w = halls(Template::Gaze);
        let seal = w.puzzles[0].seal;
        put(&mut w, at(23, 2));
        // An ordinary good search does not find it: it is a step harder.
        let mut found = false;
        for roll in [(2, 3), (6, 6)] {
            dice(&mut w, roll);
            let said = messages(&w.perform(Action::Search));
            found = said.contains("It is a door");
            assert_eq!(found, roll == (6, 6), "{roll:?}: {said}");
        }
        assert!(found && !w.structure(seal).hidden);
        assert_eq!(w.jobs_for(seal), vec![Job::BreakWall]);
        assert_eq!(w.puzzle_sheet(seal), Some(("structures/vault_seal", 4)));
    }

    #[test]
    fn a_stone_warden_may_stand_among_the_statues_of_a_deep_vault() {
        let mut with = 0;
        for seed in 0..12 {
            let mut w = World::from_rows(HALLS, Background::Gravedigger, seed);
            for rect in [(0, 0, 17, 5), (16, 0, 9, 5), (24, 0, 9, 5)] {
                w.rooms.push(Room {
                    level: 1,
                    rect,
                    zone: 0,
                    lair: false,
                    entered: false,
                    news: None,
                });
            }
            let (door, outside) = w.vault_door(2).unwrap();
            assert!(w.lay_puzzle(Template::Gaze, 2, door, outside, 3));
            let Parts::Gaze { statues, .. } = &w.puzzles[0].parts else {
                panic!();
            };
            assert_eq!(statues.len(), 4);
            let wardens = w
                .actors()
                .filter(|(_, a)| a.kind == ActorKind::StoneWarden && !w.puzzles[0].holds(a.pos))
                .count();
            assert!(wardens <= 1);
            with += wardens;
        }
        assert!((2..=10).contains(&with), "{with} of 12 have a warden");
    }

    /// The plinth of the first puzzle, its storage and its treasure.
    fn plinth(w: &World) -> (StructureId, crate::container::ContainerId, ItemId) {
        let Parts::Plinth { treasure, .. } = w.puzzles[0].parts else {
            panic!("a plinth puzzle has a treasure");
        };
        let seal = w.puzzles[0].seal;
        (seal, w.structure(seal).container.unwrap(), treasure)
    }

    fn beside(w: &mut World, id: StructureId) {
        let pos = w.structure(id).pos;
        let free = Dir8::ALL
            .into_iter()
            .map(|d| pos.offset(d.delta().0, d.delta().1))
            .find(|p| w.is_passable(*p) && w.actor_at(*p).is_none())
            .expect("room beside it");
        put(w, free);
    }

    #[test]
    fn a_treasure_lifted_off_its_plinth_looses_what_is_under_it() {
        let mut w = halls(Template::Plinth);
        let (seal, _, treasure) = plinth(&w);
        // The room is open: the plinth is the lock.
        assert!(!w.puzzles[0].holds(at(26, 2)) && w.is_passable(at(24, 2)));
        assert_eq!(w.item(treasure).kind, ItemKind::BurialMask);
        assert!(w.item(treasure).notable);
        assert!(w.player_mut().character.set_skill(Skill::Packing, 1, 1000));
        let note = w.puzzle_note(seal).unwrap();
        assert!(note.contains("a middling weight"), "{note}");
        assert!(w.player_mut().character.set_skill(Skill::Packing, 3, 1000));
        let note = w.puzzle_note(seal).unwrap();
        assert!(note.contains("2 stones"), "{note}");
        beside(&mut w, seal);
        let said = messages(&w.perform(Action::MoveItem(treasure, ItemDest::Ground)));
        assert!(said.contains("Something under it lets go"), "{said}");
        let trap = &w.traps()[0];
        assert!(trap.sprung && trap.found);
        assert_eq!(w.puzzles[0].wrong, 1);
        assert!(w.puzzle_line().contains("done true"));
        // It is spent: nothing more comes of the plinth.
        let said = wait(&mut w, 3);
        assert!(!said.contains("lets go"), "{said}");
    }

    #[test]
    fn a_like_weight_set_down_first_keeps_the_plinth_quiet() {
        // A jar of the same weight holds it; a ring does not.
        for (kind, holds) in [(ItemKind::OrganJar, true), (ItemKind::Ring, false)] {
            let mut w = halls(Template::Plinth);
            let (seal, storage, treasure) = plinth(&w);
            beside(&mut w, seal);
            let stand_in = w
                .spawn_item(kind, ItemLocation::Container(storage))
                .expect("room beside the treasure");
            assert!(
                w.loaded_weight(stand_in)
                    .abs_diff(w.loaded_weight(treasure))
                    <= 10
                    || !holds
            );
            // Nothing happens while the treasure lies where it was put.
            let said = wait(&mut w, 2);
            assert!(!said.contains("plinth"), "{said}");
            let said = messages(&w.perform(Action::MoveItem(treasure, ItemDest::Ground)));
            assert_eq!(said.contains("and holds"), holds, "{said}");
            assert_eq!(w.puzzles[0].solved, holds);
            assert_eq!(w.traps()[0].sprung, !holds);
        }
    }

    #[test]
    fn the_works_under_a_plinth_are_found_and_made_safe_a_step_harder() {
        let mut w = halls(Template::Plinth);
        let (seal, _, treasure) = plinth(&w);
        beside(&mut w, seal);
        dice(&mut w, (6, 6));
        let said = messages(&w.perform(Action::Search));
        assert!(said.contains("A seam a hair wide"), "{said}");
        assert!(w
            .disarm_modifiers_for(0)
            .iter()
            .any(|m| m.label == "under a plinth" && m.value == -2));
        dice(&mut w, (6, 6));
        w.perform(Action::Interact(
            InteractionTarget::Trap(0),
            Interaction::Disarm,
        ));
        assert!(w.traps()[0].disarmed);
        let said = messages(&w.perform(Action::MoveItem(treasure, ItemDest::Ground)));
        assert!(!said.contains("lets go"), "{said}");
        assert!(
            w.puzzles[0].forced && !w.puzzles[0].solved,
            "{said} {}",
            w.puzzle_line()
        );
    }

    fn name_parts(w: &World) -> (Vec<Ring>, Vec<Carved>) {
        let Parts::Name { rings, carvings } = w.puzzles[0].parts.clone() else {
            panic!("a name puzzle has rings");
        };
        (rings, carvings)
    }

    /// Turns every ring of the seal to given places.
    fn set_rings(w: &mut World, to: &[u8]) {
        let seal = w.puzzles[0].seal;
        for (i, want) in to.iter().enumerate() {
            for _ in 0..8 {
                if name_parts(w).0[i].set == *want {
                    break;
                }
                let said = work(w, seal, PuzzleAct::Ring(i as u8));
                assert!(said.contains("turns a notch"), "{said}");
            }
            assert_eq!(name_parts(w).0[i].set, *want);
        }
    }

    #[test]
    fn a_seal_set_to_the_name_on_the_walls_swings_in() {
        let mut w = halls(Template::Name);
        let seal = w.puzzles[0].seal;
        let (rings, carvings) = name_parts(&w);
        assert_eq!((rings.len(), carvings.len()), (RINGS, RINGS));
        assert!(carvings.iter().all(|c| !c.lie));
        // Read well, a carving gives its sign and its ring; read badly,
        // the sign alone, which is still on one ring only.
        for (i, c) in carvings.iter().enumerate() {
            dice(&mut w, if i == 0 { (1, 2) } else { (6, 5) });
            let said = work(&mut w, c.id, PuzzleAct::StudyCarving);
            let r = &rings[c.ring as usize];
            let sign = &rules().signs[r.signs[r.right as usize] as usize];
            assert!(said.contains(sign.as_str()), "{said}");
            assert_eq!(said.contains("part. You copy it down"), i != 0, "{said}");
            assert!(w.puzzle_acts(c.id).is_empty());
        }
        let note = w.puzzle_note(seal).unwrap();
        assert!(
            note.contains("Copied from the walls") && note.contains("sure"),
            "{note}"
        );
        // A turn of one ring is a turn of the clock.
        let before = w.turn();
        work(&mut w, seal, PuzzleAct::Ring(0));
        assert_eq!(w.turn() - before, 1);
        let right: Vec<u8> = rings.iter().map(|r| r.right).collect();
        set_rings(&mut w, &right);
        let said = work(&mut w, seal, PuzzleAct::Press);
        assert!(said.contains("called by its name"), "{said}");
        assert!(is_open(&w) && w.puzzles[0].solved);
        assert!(w.traps().iter().all(|t| t.disarmed));
        assert_eq!(w.puzzle_sheet(seal), Some(("structures/vault_seal", 2)));
    }

    #[test]
    fn the_second_wrong_name_is_answered_and_so_is_a_pickaxe() {
        let mut w = halls(Template::Name);
        let seal = w.puzzles[0].seal;
        assert_eq!(w.puzzle_sheet(seal), Some(("structures/vault_seal", 3)));
        let said = work(&mut w, seal, PuzzleAct::Press);
        assert!(said.contains("gone warm"), "{said}");
        assert!(w.traps()[0].is_armed());
        let said = work(&mut w, seal, PuzzleAct::Press);
        assert!(said.contains("begun to run"), "{said}");
        assert!(w.traps()[0].sprung && !is_open(&w));
        assert_eq!(w.puzzles[0].wrong, 2);

        // Broken, the seal answers the breaker all the same.
        let mut w = halls(Template::Name);
        let seal = w.puzzles[0].seal;
        assert_eq!(w.jobs_for(seal), vec![Job::BreakWall]);
        w.spring_attached(seal, &mut Vec::new());
        assert!(w.traps()[0].sprung);
    }

    #[test]
    fn a_deep_seal_has_a_false_sign_that_a_good_reader_strikes_out() {
        let mut w = halls_at(Template::Name, 4);
        let (rings, carvings) = name_parts(&w);
        assert_eq!(carvings.len(), RINGS + 1);
        let lie = carvings.iter().find(|c| c.lie).expect("one is false");
        let r = &rings[lie.ring as usize];
        assert_ne!(lie.other, r.right);
        let sign = rules().signs[r.signs[lie.other as usize] as usize].clone();
        // Read badly it goes into the notes with the rest.
        dice(&mut w, (1, 2));
        let said = work(&mut w, lie.id, PuzzleAct::StudyCarving);
        assert!(
            said.contains(&sign) && said.contains("as it stands"),
            "{said}"
        );
        let seal = w.puzzles[0].seal;
        assert!(w.puzzle_note(seal).unwrap().contains(&sign));
        // Read well it is struck out.
        let mut w = halls_at(Template::Name, 4);
        dice(&mut w, (6, 6));
        let said = work(&mut w, lie.id, PuzzleAct::StudyCarving);
        assert!(said.contains("A later hand"), "{said}");
        let seal = w.puzzles[0].seal;
        assert!(!w.puzzle_note(seal).unwrap().contains("Copied"));
    }

    #[test]
    fn the_dead_give_the_whole_name() {
        let mut w = halls_at(Template::Name, 4);
        let (rings, _) = name_parts(&w);
        let mut events = Vec::new();
        w.name_from_the_dead(at(3, 2), &mut events);
        let said = messages(&events);
        for r in &rings {
            let sign = &rules().signs[r.signs[r.right as usize] as usize];
            assert!(said.contains(sign.as_str()), "{said}");
        }
        assert!(w.puzzles[0].known);
        let (_, carvings) = name_parts(&w);
        assert!(carvings.iter().all(|c| c.tried && c.sure));
        // Once is enough.
        let mut events = Vec::new();
        w.name_from_the_dead(at(3, 2), &mut events);
        assert!(events.is_empty());
    }

    #[test]
    fn the_ways_run_round_from_the_north_by_the_east() {
        let o = at(10, 10);
        let around = [
            (0, -5),
            (4, -4),
            (6, 0),
            (3, 3),
            (0, 2),
            (-7, 7),
            (-1, 0),
            (-2, -2),
        ];
        for (i, (dx, dy)) in around.into_iter().enumerate() {
            assert_eq!(way(o, o.offset(dx, dy)) as usize, i, "{dx},{dy}");
        }
        // A place a little off a way is on the nearest.
        assert_eq!(way(o, o.offset(9, -1)), 2);
        assert_eq!(way(o, o.offset(2, 9)), 4);
    }

    #[test]
    fn a_new_field_has_vaults_and_every_one_can_be_answered() {
        let w = World::new_game(7, "Ansa", Background::Thief.character(), None);
        assert_eq!(w.puzzle_problems(), Vec::<String>::new());
        assert!(!w.puzzles.is_empty(), "a field has at least one vault");
    }
}
