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
use crate::entity::{ItemId, ItemKind, ItemLocation, OpenState, StructureId, StructureKind};
use crate::field::CRYPTS;
use crate::geom::{Dir8, GridPos};
use crate::hire::Order;
use crate::loot::{self, Burial, Rank, TombState};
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
}

impl Template {
    pub const ALL: [Template; 3] = [Self::Offering, Self::Dark, Self::Levers];

    pub fn id(self) -> &'static str {
        match self {
            Self::Offering => "offering",
            Self::Dark => "dark",
            Self::Levers => "levers",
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
        }
        out
    }
}

/// How many steps an answer has at a tier: three to five.
pub fn steps(tier: u8) -> usize {
    match tier {
        0..=2 => 3,
        3 | 4 => 4,
        _ => 5,
    }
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
        if busy || lords {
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
        };
        let seal = self.spawn_structure(kind, door);
        if kind == StructureKind::VaultSeal {
            self.structures[seal.0 as usize].base_turns = d.seal_turns;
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
            if seal.gone || !seal.blocks_movement() {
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
    fn pull_lever(&mut self, n: usize, id: StructureId, events: &mut Vec<Event>) -> u32 {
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
            || (self.corpse_light() && by(self.player().pos))
            || self.gang_lights().into_iter().any(by)
            || self.hired_lights().into_iter().any(by)
            || self.fires().iter().any(|f| by(f.pos))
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
            }
        }
    }

    /// What a search turns up about a puzzle close by: the door that
    /// opens to the dark has no lamp soot on it.
    pub(crate) fn puzzle_search(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        for n in 0..self.puzzles.len() {
            let at = self.structure(self.puzzles[n].seal).pos;
            if at.level != here.level || at.distance(here) > 2 {
                continue;
            }
            if let Parts::Dark { soot, .. } = &mut self.puzzles[n].parts {
                if !*soot {
                    *soot = true;
                    say(
                        events,
                        "Every other door down here is black along the lintel with the soot of old lamps. This one is clean. Nobody has ever stood before it with a light.",
                    );
                }
            }
        }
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
        })
    }

    /// How a part of a puzzle should be drawn, where it has two looks:
    /// a vault door with an altar cut on it (or else a closed eye), a
    /// lever that is down (or else up).
    pub fn puzzle_look(&self, id: StructureId) -> Option<bool> {
        let p = &self.puzzles[self.puzzle_of(id)?];
        match &p.parts {
            Parts::Offering { .. } => (id == p.seal).then_some(true),
            Parts::Dark { .. } => Some(false),
            Parts::Levers {
                levers,
                pulled,
                wedged,
                ..
            } => {
                let i = levers.iter().position(|l| *l == id)? as u8;
                let open = self.structure(p.seal).state == OpenState::Open;
                Some(open || *wedged == Some(i) || matches!(pulled, Some((j, _)) if *j == i))
            }
        }
    }

    /// A free tile beside a part of the first puzzle of a kind, for a
    /// test script: "door", "altar", "painting", "lever0", "lever1".
    pub fn puzzle_spot(&self, kind: &str, part: &str) -> Option<GridPos> {
        let p = self.puzzles.iter().find(|p| p.template.id() == kind)?;
        let id = match (&p.parts, part) {
            (_, "door") => return Some(p.outside),
            (Parts::Offering { altar, .. }, "altar") => *altar,
            (Parts::Offering { painting, .. }, "painting") => *painting,
            (Parts::Levers { levers, .. }, "lever0") => levers[0],
            (Parts::Levers { levers, .. }, "lever1") => levers[1],
            _ => return None,
        };
        let at = self.structure(id).pos;
        Dir8::ALL
            .into_iter()
            .map(|d| at.offset(d.delta().0, d.delta().1))
            .find(|pos| self.is_passable(*pos) && self.actor_at(*pos).is_none())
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
        let mut laid = Vec::new();
        for kind in kinds {
            match self.spawn_item(kind, ItemLocation::Container(storage)) {
                Some(id) => laid.push(id),
                None => return false,
            }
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
            .min_by_key(|p| self.structure(p.seal).pos.distance(here));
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
mod tests {
    use super::*;
    use crate::action::Action;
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
        assert!(w.lay_puzzle(template, 2, door, outside, 2));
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
    fn a_new_field_has_vaults_and_every_one_can_be_answered() {
        let w = World::new_game(7, "Ansa", Background::Thief.character(), None);
        assert_eq!(w.puzzle_problems(), Vec::<String>::new());
        assert!(!w.puzzles.is_empty(), "a field has at least one vault");
    }
}
