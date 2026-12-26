//! The last of the builders' traps, and what a trap-smith makes of them.
//!
//! A room that floods shuts its doors on whoever trod the stone and
//! fills over sixty turns; the way out is to force a door, and the
//! water goes with it. A fallen slab has a lever somewhere near that
//! lifts it again, and pulled before the slab has fallen the same lever
//! pins it up for good.
//!
//! With Crafting at 6 a trap that has been made safe can be set again,
//! to go off under the next creature that walks over it. A crossbow cut
//! out of its niche is carried off and set down anywhere, and rope,
//! spikes and loose stone make a deadfall.
//!
//! The numbers are in `data/snares.ron`.

use std::collections::{HashSet, VecDeque};
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::{cost, Action};
use crate::actor::ActorId;
use crate::brew::MakeRow;
use crate::check::{self, Difficulty};
use crate::combat::Family;
use crate::entity::{ItemKind, OpenState, StructureId, StructureKind, Stuck};
use crate::geom::{Dir8, GridPos};
use crate::noise::Sound;
use crate::rules::Skill;
use crate::tile::Tile;
use crate::trap::{tier_difficulty, TrapKind};
use crate::world::{Event, World};

/// The numbers of `data/snares.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnareRules {
    pub flood_turns: u64,
    pub flood_stamina: i32,
    pub room_most: usize,
    pub lever_reach: (u32, u32),
    pub reset_turns: u32,
    pub salvage_turns: u32,
    pub set_turns: u32,
    pub deadfall_turns: u32,
    pub deadfall_spikes: u32,
}

impl SnareRules {
    pub fn parse(source: &str) -> Result<SnareRules, String> {
        let data: SnareRules = ron::from_str(source).map_err(|e| {
            format!(
                "data/snares.ron, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        if data.flood_turns == 0 || data.room_most == 0 {
            return Err("data/snares.ron: a flood takes some turns and some floor".into());
        }
        if data.lever_reach.0 > data.lever_reach.1 {
            return Err("data/snares.ron: a lever's nearest is past its farthest".into());
        }
        Ok(data)
    }
}

static RULES: OnceLock<SnareRules> = OnceLock::new();

/// The numbers, read once: from the file beside the source in a debug
/// build, and from the copy built in otherwise.
pub fn rules() -> &'static SnareRules {
    RULES.get_or_init(|| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/snares.ron");
        let built_in = include_str!("../../../data/snares.ron");
        let loaded = if cfg!(debug_assertions) && file.exists() {
            match std::fs::read_to_string(&file) {
                Ok(source) => SnareRules::parse(&source),
                Err(e) => Err(format!("data/snares.ron: {e}")),
            }
        } else {
            SnareRules::parse(built_in)
        };
        loaded.unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
    })
}

/// The Crafting a trap-smith has.
pub const TRAP_SMITH: u8 = 6;

/// A room filling with water.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flood {
    pub trap: u32,
    pub cells: Vec<GridPos>,
    /// What the floor was, cell for cell, for when it drains.
    pub was: Vec<Tile>,
    pub doors: Vec<StructureId>,
    pub started: u64,
    pub full: bool,
    /// How many of the warnings on the way up have been given.
    pub said: u8,
}

/// What came of shutting a room to flood it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shut {
    /// No room that doors can shut in.
    NoRoom,
    /// Somebody stands in a doorway.
    Held,
    /// The doors shut, this many of them.
    Doors(usize),
}

/// The trap of a flood let in by a lever.
pub const NO_TRAP: u32 = u32::MAX;

/// What the looter can set down as a trap of their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Snare {
    Crossbow,
    Deadfall,
}

/// Floods under way, and the levers that answer to slabs.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Snares {
    pub floods: Vec<Flood>,
    /// A lever, and the number of the slab trap it lifts.
    pub levers: Vec<(StructureId, u32)>,
}

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

/// The Hits a trap takes off a creature, from the damage it does a
/// looter.
pub(crate) fn hits_of(kind: TrapKind) -> u32 {
    let damage = match kind {
        TrapKind::Pit | TrapKind::LiddedPit => 4,
        TrapKind::SpikedPit => 8,
        TrapKind::Blade => 9,
        TrapKind::Spears | TrapKind::Crossbow => 7,
        TrapKind::Block => 12,
        TrapKind::Darts => 3,
        _ => 0,
    };
    if damage == 0 {
        0
    } else {
        ((damage + 2) / 4).max(1)
    }
}

impl World {
    pub fn snares(&self) -> &Snares {
        &self.snares
    }

    fn trap_smith(&self) -> bool {
        self.player().character.skill(Skill::Crafting) >= TRAP_SMITH
    }

    fn door_at(&self, pos: GridPos) -> Option<StructureId> {
        let cell = self.levels.get(pos.level)?.cell(pos.x, pos.y)?;
        cell.structures.iter().copied().find(|s| {
            let st = self.structure(*s);
            st.kind == StructureKind::Door && !st.gone
        })
    }

    // ---- rising water --------------------------------------------------

    /// The room about a cell, if doors can shut all of it in: its floor
    /// and its doors. Nothing with stairs in it, and nothing bigger
    /// than the rules allow.
    pub(crate) fn water_room(&self, from: GridPos) -> Option<(Vec<GridPos>, Vec<StructureId>)> {
        let most = rules().room_most;
        let map = self.levels.get(from.level)?;
        let mut seen: HashSet<(i32, i32)> = HashSet::new();
        let mut cells = Vec::new();
        let mut doors = Vec::new();
        let mut queue = VecDeque::new();
        seen.insert((from.x, from.y));
        queue.push_back(from);
        while let Some(at) = queue.pop_front() {
            let tile = map.tile(at.x, at.y);
            if matches!(tile, Tile::StairsDown | Tile::StairsUp) {
                return None;
            }
            let cell = map.cell(at.x, at.y)?;
            if cell.structures.iter().any(|s| {
                let st = self.structure(*s);
                !st.gone
                    && matches!(
                        st.kind,
                        StructureKind::Shaft | StructureKind::ShaftFoot | StructureKind::SecretDoor
                    )
            }) {
                return None;
            }
            cells.push(at);
            if cells.len() > most {
                return None;
            }
            for dir in Dir8::ALL {
                let (dx, dy) = dir.delta();
                let to = at.offset(dx, dy);
                if seen.contains(&(to.x, to.y)) {
                    continue;
                }
                let Some(next) = map.cell(to.x, to.y) else {
                    continue;
                };
                if !next.tile.is_walkable() {
                    continue;
                }
                if let Some(door) = self.door_at(to) {
                    // Water goes through a doorway square on, not round
                    // its corner.
                    if dx == 0 || dy == 0 {
                        seen.insert((to.x, to.y));
                        doors.push(door);
                    }
                    continue;
                }
                if dx != 0 && dy != 0 {
                    let side = |p: GridPos| {
                        map.cell(p.x, p.y)
                            .is_some_and(|c| c.tile.is_walkable() && self.door_at(p).is_none())
                    };
                    if !side(at.offset(dx, 0)) || !side(at.offset(0, dy)) {
                        continue;
                    }
                }
                // Whatever else stands shut in the way is a wall to the
                // water as well.
                let shut = next.structures.iter().any(|s| {
                    let st = self.structure(*s);
                    !st.gone && st.blocks_movement()
                });
                seen.insert((to.x, to.y));
                if !shut {
                    queue.push_back(to);
                }
            }
        }
        if doors.is_empty() {
            return None;
        }
        Some((cells, doors))
    }

    /// The stone has been trodden: the doors shut and the water starts.
    pub(crate) fn start_flood(&mut self, trap: usize, events: &mut Vec<Event>) {
        let pos = self.traps[trap].pos;
        match self.flood_room(pos, trap as u32, events) {
            Shut::NoRoom => say(
                events,
                "A stone sinks under your foot and something knocks in the wall. Nothing follows. Whatever it was meant to do, the works have rotted.",
            ),
            Shut::Held => say(
                events,
                "A stone sinks under your foot. A door tries to swing shut and cannot, and water runs across the floor and out by it.",
            ),
            Shut::Doors(1) => say(
                events,
                "A stone sinks under your foot. The door slams and a weight drops behind it, and water comes out of the walls at ankle height. The door will have to be forced.",
            ),
            Shut::Doors(_) => say(
                events,
                "A stone sinks under your foot. The doors slam and weights drop behind them, and water comes out of the walls at ankle height. A door will have to be forced.",
            ),
        }
    }

    /// Shuts the doors of the room about a cell and lets the water in.
    /// `trap` is the trap that did it, or `NO_TRAP` for a lever.
    pub(crate) fn flood_room(&mut self, pos: GridPos, trap: u32, events: &mut Vec<Event>) -> Shut {
        let Some((cells, doors)) = self.water_room(pos) else {
            return Shut::NoRoom;
        };
        // A door with someone standing in it cannot shut, and a room
        // with a door open does not fill.
        let held = doors
            .iter()
            .any(|d| self.actor_at(self.structure(*d).pos).is_some());
        if held {
            return Shut::Held;
        }
        for d in &doors {
            let st = &mut self.structures[d.0 as usize];
            st.state = OpenState::Closed;
            st.stuck = Stuck::Known;
        }
        let at = self.structure(doors[0]).pos;
        self.make_noise(at, 6, Sound::DoorClose, ActorId::PLAYER, true, events);
        let was = cells
            .iter()
            .map(|c| self.levels[c.level].tile(c.x, c.y))
            .collect();
        let shut = Shut::Doors(doors.len());
        self.snares.floods.push(Flood {
            trap,
            cells,
            was,
            doors,
            started: self.turn(),
            full: false,
            said: 0,
        });
        shut
    }

    /// Ends a flood at once, as though its door had been forced: the
    /// floor comes back and the doors are free.
    pub(crate) fn drain_flood(&mut self, n: usize) {
        let flood = self.snares.floods.remove(n);
        for (cell, tile) in flood.cells.iter().zip(&flood.was) {
            self.levels[cell.level].set_tile(cell.x, cell.y, *tile);
        }
        for d in flood.doors {
            let st = &mut self.structures[d.0 as usize];
            st.stuck = Stuck::No;
            st.state = OpenState::Open;
        }
    }

    /// Whether the looter stands in a room that is filling or full.
    pub fn in_flood(&self) -> Option<&Flood> {
        let here = self.player().pos;
        self.snares.floods.iter().find(|f| f.cells.contains(&here))
    }

    /// The water rises, drowns, or runs out by a door.
    pub(crate) fn flood_turn(&mut self, turns: u32, events: &mut Vec<Event>) {
        if self.snares.floods.is_empty() {
            return;
        }
        let d = rules();
        let now = self.turn();
        let here = self.player().pos;
        let mut n = 0;
        while n < self.snares.floods.len() {
            let open = self.snares.floods[n].doors.iter().any(|door| {
                let st = self.structure(*door);
                st.gone || st.state == OpenState::Open
            });
            if open {
                let flood = self.snares.floods.remove(n);
                for (cell, tile) in flood.cells.iter().zip(&flood.was) {
                    self.levels[cell.level].set_tile(cell.x, cell.y, *tile);
                }
                if flood.cells.contains(&here) || here.level == flood.cells[0].level {
                    say(
                        events,
                        "The water goes out through the door in one long rush, and leaves the floor black and shining.",
                    );
                }
                continue;
            }
            let inside = self.snares.floods[n].cells.contains(&here);
            let flood = &mut self.snares.floods[n];
            let risen = now.saturating_sub(flood.started);
            if !flood.full {
                let (third, two) = (d.flood_turns / 3, d.flood_turns * 2 / 3);
                if inside && flood.said == 0 && risen >= third {
                    flood.said = 1;
                    say(events, "The water is at your knees.");
                }
                if inside && flood.said == 1 && risen >= two {
                    flood.said = 2;
                    say(events, "The water is at your chest. The door, now.");
                }
                if risen >= d.flood_turns {
                    flood.full = true;
                    let cells = flood.cells.clone();
                    for c in &cells {
                        self.levels[c.level].set_tile(c.x, c.y, Tile::Water { deep: false });
                    }
                    if inside {
                        say(
                            events,
                            "The water closes over your head. There is a hand's breadth of air under the roof and you fight for it.",
                        );
                    }
                }
            }
            if self.snares.floods[n].full && inside && !self.breath_holds(events) {
                for _ in 0..turns.max(1) {
                    if self.over.is_some() {
                        break;
                    }
                    let stamina = self.player().stamina;
                    if stamina > 0 {
                        self.player_mut().stamina = (stamina - d.flood_stamina).max(0);
                    } else {
                        say(
                            events,
                            "There is no strength left in you to keep your mouth above it.",
                        );
                        self.die(
                            "Drowned in a tomb that filled with water".to_string(),
                            events,
                        );
                    }
                }
                if self.over.is_none() {
                    say(
                        events,
                        if self.player().stamina > 0 {
                            format!(
                                "You are under more than you are up ({} stamina a turn).",
                                d.flood_stamina
                            )
                        } else {
                            "You have nothing left. One more breath of this and you are done."
                                .to_string()
                        },
                    );
                }
            }
            n += 1;
        }
    }

    // ---- the slab's lever ----------------------------------------------

    /// The trap a lever answers to: a slab, or oil and a flint.
    pub fn slab_lever(&self, lever: StructureId) -> Option<usize> {
        self.snares
            .levers
            .iter()
            .find(|(l, _)| *l == lever)
            .map(|(_, t)| *t as usize)
    }

    /// Floor a lever could stand on near a trap: against a wall, with
    /// nothing else on it, a walk of the right length away.
    fn lever_spots(&self, trap: usize) -> Vec<GridPos> {
        self.levers_near(self.traps[trap].pos, rules().lever_reach)
    }

    pub(crate) fn levers_near(&self, from: GridPos, (least, most): (u32, u32)) -> Vec<GridPos> {
        let steps = self.fair_steps(from, &[], None, most);
        let map = &self.levels[from.level];
        let mut spots: Vec<GridPos> = steps
            .iter()
            .filter(|(_, n)| **n >= least)
            .map(|(&(x, y), _)| GridPos::new(from.level, x, y))
            .filter(|p| {
                let Some(cell) = map.cell(p.x, p.y) else {
                    return false;
                };
                let walls = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .into_iter()
                    .filter(|(dx, dy)| !map.tile(p.x + dx, p.y + dy).is_walkable())
                    .count();
                cell.tile.is_walkable()
                    && !matches!(cell.tile, Tile::StairsDown | Tile::StairsUp | Tile::Water { .. })
                    && cell.structures.is_empty()
                    && cell.items.is_empty()
                    // Against one wall, and not in a passage.
                    && walls == 1
                    && self.actor_at(*p).is_none()
                    && !self.traps.iter().any(|t| t.pos == *p)
            })
            .collect();
        spots.sort_by_key(|p| (p.y, p.x));
        spots
    }

    /// Whether a slab that still falls hangs over one of these cells.
    fn slab_among(&self, cells: &[GridPos]) -> bool {
        self.traps
            .iter()
            .any(|t| t.kind == TrapKind::Slab && t.is_armed() && cells.contains(&t.pos))
    }

    /// Whether a room can be flooded: doors shut it, and no slab can
    /// come down in it and leave no way to let the water out.
    fn holds_water(&self, at: GridPos) -> bool {
        self.water_room(at)
            .is_some_and(|(cells, _)| !self.slab_among(&cells))
    }

    /// After a field is made: every slab gets its lever, and a flooding
    /// room that could not hold water gets gas instead.
    pub(crate) fn found_snares(&mut self) {
        for n in 0..self.traps.len() {
            match self.traps[n].kind {
                TrapKind::Water if !self.holds_water(self.traps[n].pos) => {
                    self.traps[n].kind = TrapKind::ChokingGas;
                }
                TrapKind::Slab if self.traps[n].is_armed() => {
                    let spots = self.lever_spots(n);
                    if spots.is_empty() {
                        continue;
                    }
                    let spot = spots[self.rng.range(0, spots.len() as i32 - 1) as usize];
                    let lever = self.spawn_structure(StructureKind::Lever, spot);
                    self.snares.levers.push((lever, n as u32));
                }
                _ => {}
            }
        }
    }

    /// What is wrong with the traps that shut the looter in, if
    /// anything: a line for each.
    pub fn snare_problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (n, trap) in self.traps.iter().enumerate() {
            if trap.kind != TrapKind::Water || !trap.is_armed() {
                continue;
            }
            match self.water_room(trap.pos) {
                None => out.push(format!(
                    "trap {n} (rising water, level {}): its room cannot be shut by doors",
                    trap.pos.level
                )),
                Some((cells, _)) => {
                    if self.slab_among(&cells) {
                        out.push(format!(
                            "trap {n} (rising water, level {}): a slab could seal its door",
                            trap.pos.level
                        ));
                    }
                }
            }
        }
        for (lever, trap) in &self.snares.levers {
            let st = self.structure(*lever);
            let Some(t) = self.traps.get(*trap as usize) else {
                out.push(format!("lever {}: it lifts no trap", lever.0));
                continue;
            };
            if !matches!(t.kind, TrapKind::Slab | TrapKind::OilFlint) {
                out.push(format!("lever {}: it answers to no such trap", lever.0));
            }
            if st.pos.level != t.pos.level
                || !self.levels[st.pos.level]
                    .tile(st.pos.x, st.pos.y)
                    .is_walkable()
            {
                out.push(format!(
                    "lever {}: it does not stand on floor by its slab",
                    lever.0
                ));
            }
        }
        out
    }

    /// Pull the lever of a slab: a fallen one comes up, and one still
    /// hanging is pinned where it hangs.
    pub(crate) fn pull_slab_lever(&mut self, lever: StructureId, events: &mut Vec<Event>) -> u32 {
        self.pull_slab_from(lever, self.player().pos, events)
    }

    pub(crate) fn pull_slab_from(
        &mut self,
        lever: StructureId,
        reach: GridPos,
        events: &mut Vec<Event>,
    ) -> u32 {
        let at = self.structure(lever).pos;
        let Some(trap) = self.slab_lever(lever) else {
            return cost::FREE;
        };
        if !reach.is_adjacent(at) {
            say(events, "You can't reach that from here.");
            return cost::FREE;
        }
        if self.oil_lever(lever).is_some() {
            self.make_noise(at, 3, Sound::TrapSpring, ActorId::PLAYER, true, events);
            self.pull_oil_lever(trap, events);
            return cost::OPEN_CLOSE;
        }
        let slab = self.traps[trap].pos;
        self.make_noise(at, 6, Sound::GateLift, ActorId::PLAYER, true, events);
        let fallen = self.levels[slab.level].cell(slab.x, slab.y).and_then(|c| {
            c.structures.iter().copied().find(|s| {
                let st = self.structure(*s);
                st.kind == StructureKind::Portcullis && !st.gone && st.state == OpenState::Closed
            })
        });
        if let Some(gate) = fallen {
            self.structures[gate.0 as usize].state = OpenState::Open;
            say(
                events,
                "The lever comes down hard. Somewhere near, stone grinds upward in its groove and stops.",
            );
        } else if self.traps[trap].is_armed() {
            self.traps[trap].disarmed = true;
            self.traps[trap].found = true;
            say(
                events,
                "The lever comes down hard, and a chain takes up its slack over your head. Whatever hung on it is held now.",
            );
        } else {
            say(
                events,
                "The lever moves loosely. There is nothing on the end of it.",
            );
        }
        cost::OPEN_CLOSE
    }

    // ---- setting traps again -------------------------------------------

    /// Whether a made-safe trap is of a kind that can be set again.
    pub fn can_reset(&self, trap: usize) -> bool {
        let Some(t) = self.traps.get(trap) else {
            return false;
        };
        t.found
            && t.disarmed
            && !t.sprung
            && !t.reset
            && t.on.is_none()
            && hits_of(t.kind) > 0
            && self.trap_smith()
    }

    /// Sets a made-safe trap to go off under the next creature.
    pub(crate) fn reset_trap(&mut self, trap: usize, events: &mut Vec<Event>) -> u32 {
        if !self.can_reset(trap) || !self.near_trap(trap) {
            say(events, "You can't do that from here.");
            return cost::FREE;
        }
        let t = self.traps[trap].clone();
        let character = self.player().character.clone();
        let modifiers = self.disarm_modifiers_for(trap);
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Crafting,
            tier_difficulty(t.tier),
            modifiers,
        );
        let (success, short, fumble) =
            (result.success, result.target - result.total, result.fumble);
        events.push(Event::Check(result));
        let name = t.kind.name();
        if success {
            self.traps[trap].reset = true;
            say(
                events,
                format!("You set the {name} again, lighter than its builders did. The next thing to cross it will not be you."),
            );
        } else if short >= 3 || fumble {
            say(
                events,
                format!("It slips as you set it, and the {name} goes off."),
            );
            self.traps[trap].disarmed = false;
            let here = self.player().pos;
            self.spring(trap, here, false, events);
        } else {
            say(
                events,
                format!("The {name} will not hold its set. It is still safe."),
            );
        }
        self.paced(rules().reset_turns * cost::STEP)
    }

    fn near_trap(&self, trap: usize) -> bool {
        let here = self.player().pos;
        let at = self.traps[trap].pos;
        (here == at || here.is_adjacent(at)) && !self.in_pit()
    }

    /// Whether a crossbow can be taken out of its niche.
    pub fn can_salvage(&self, trap: usize) -> bool {
        self.traps.get(trap).is_some_and(|t| {
            t.kind == TrapKind::Crossbow && t.found && t.disarmed && !t.sprung && t.on.is_some()
        })
    }

    /// Takes a made-safe crossbow out of the lid or frame it is in.
    pub(crate) fn salvage(&mut self, trap: usize, events: &mut Vec<Event>) -> u32 {
        if !self.can_salvage(trap) || !self.near_trap(trap) {
            say(events, "You can't do that from here.");
            return cost::FREE;
        }
        let character = self.player().character.clone();
        let modifiers = self.disarm_modifiers();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Crafting,
            Difficulty::Hard,
            modifiers,
        );
        let (success, fumble) = (result.success, result.fumble);
        events.push(Event::Check(result));
        if success {
            // It is spent where it was: nothing is left in the niche.
            self.traps[trap].sprung = true;
            say(
                events,
                "You work the bow, its stock and its trigger out of the niche in one piece.",
            );
            let find = crate::loot::Find::plain(ItemKind::CrossbowWorks);
            if self.hand(find, events).is_none() {
                say(events, "There is nowhere to put it.");
            }
        } else if fumble {
            self.traps[trap].sprung = true;
            say(
                events,
                "The stock splits along the grain as you lever at it. It is firewood now.",
            );
        } else {
            say(
                events,
                "It is pegged in deeper than it looks. You have not got it out yet.",
            );
        }
        self.paced(rules().salvage_turns * cost::STEP)
    }

    /// Whether loose stone lies within reach for a deadfall.
    fn loose_stone(&self) -> bool {
        let here = self.player().pos;
        self.structures().any(|(_, st)| {
            st.kind == StructureKind::Rubble
                && !st.gone
                && st.pos.level == here.level
                && (st.pos == here || st.pos.is_adjacent(here))
        })
    }

    fn floor_free_for_snare(&self) -> bool {
        let here = self.player().pos;
        self.levels[here.level]
            .cell(here.x, here.y)
            .is_some_and(|c| !matches!(c.tile, Tile::StairsDown | Tile::StairsUp))
            && !self.traps.iter().any(|t| t.pos == here && !t.sprung)
            && !self.in_pit()
    }

    /// The rows of the making list that set a trap of the looter's own.
    pub fn snare_rows(&self) -> Vec<MakeRow> {
        let d = rules();
        let mut rows = Vec::new();
        let free = self.floor_free_for_snare();
        if self.carried_count(ItemKind::CrossbowWorks) > 0 {
            rows.push(MakeRow {
                label: "Set the crossbow at your feet".to_string(),
                price: format!("{} turns", d.set_turns),
                note: if free {
                    "It looses at the next creature to cross this floor, and not at you. One bolt."
                        .to_string()
                } else {
                    "Not on this floor: something is set here already.".to_string()
                },
                live: free,
                act: Action::SetSnare(Snare::Crossbow),
            });
        }
        if self.trap_smith() {
            let rope = self.carried_count(ItemKind::Rope) > 0;
            let spikes = self.carried_count(ItemKind::Spikes) >= d.deadfall_spikes;
            let stone = self.loose_stone();
            let lacking = if !rope {
                "You have no rope."
            } else if !spikes {
                "You have too few spikes."
            } else if !stone {
                "There is no loose stone within reach: it wants a rubble pile beside you."
            } else if !free {
                "Not on this floor: something is set here already."
            } else {
                ""
            };
            rows.push(MakeRow {
                label: "Rig a deadfall at your feet".to_string(),
                price: format!("{} turns", d.deadfall_turns),
                note: if lacking.is_empty() {
                    format!(
                        "Crafting at Hard. A rope, {} spikes and stone from the pile. It comes down on the next creature to cross this floor.",
                        d.deadfall_spikes
                    )
                } else {
                    lacking.to_string()
                },
                live: lacking.is_empty(),
                act: Action::SetSnare(Snare::Deadfall),
            });
        }
        rows
    }

    /// Sets a trap of the looter's own on the floor they stand on.
    pub(crate) fn set_snare(&mut self, snare: Snare, events: &mut Vec<Event>) -> u32 {
        let d = rules();
        let live = self
            .snare_rows()
            .into_iter()
            .any(|r| r.live && r.act == Action::SetSnare(snare));
        if !live {
            say(events, "You have not what that takes, here and now.");
            return cost::FREE;
        }
        let here = self.player().pos;
        let tier = self.tier_here();
        match snare {
            Snare::Crossbow => {
                if let Some(id) = self
                    .carried_items()
                    .into_iter()
                    .find(|i| self.item(*i).kind == ItemKind::CrossbowWorks)
                {
                    self.use_up(id);
                }
                let trap = self.add_trap(TrapKind::Crossbow, here, tier);
                let t = &mut self.traps[trap];
                (t.found, t.disarmed, t.reset) = (true, true, true);
                say(
                    events,
                    "You wedge the stock between two stones, string it, and lay the cord across the floor.",
                );
                self.paced(d.set_turns * cost::STEP)
            }
            Snare::Deadfall => {
                let character = self.player().character.clone();
                let modifiers = self.disarm_modifiers();
                let result = check::check(
                    &mut self.play_rng,
                    &character,
                    Skill::Crafting,
                    Difficulty::Hard,
                    modifiers,
                );
                let (success, fumble) = (result.success, result.fumble);
                events.push(Event::Check(result));
                if success {
                    self.spend(ItemKind::Rope, 1);
                    self.spend(ItemKind::Spikes, d.deadfall_spikes);
                    let trap = self.add_trap(TrapKind::Block, here, tier);
                    let t = &mut self.traps[trap];
                    (t.found, t.disarmed, t.reset) = (true, true, true);
                    say(
                        events,
                        "You hang a slab of the rubble over the way on two spikes and a rope, and lay the trip low. It will hold until something walks into it.",
                    );
                } else if fumble {
                    self.spend(ItemKind::Spikes, d.deadfall_spikes);
                    say(
                        events,
                        "The stone comes down while your hands are still under it (2 stamina), and the spikes go with it.",
                    );
                    let p = self.player_mut();
                    p.stamina = (p.stamina - 2).max(0);
                    self.make_noise(here, 9, Sound::RubbleFall, ActorId::PLAYER, true, events);
                } else {
                    say(
                        events,
                        "The stone will not sit. You take it down again before it takes itself down.",
                    );
                }
                self.paced(d.deadfall_turns * cost::STEP)
            }
        }
    }

    /// A creature has stepped onto a cell: a trap set for it goes off.
    pub(crate) fn creature_treads(&mut self, id: ActorId, to: GridPos, events: &mut Vec<Event>) {
        let Some(trap) = self
            .traps
            .iter()
            .position(|t| t.pos == to && t.reset && !t.sprung)
        else {
            return;
        };
        let Some(stats) = self.actor(id).kind.stats() else {
            return;
        };
        // The looter's own people saw it set; a spirit has no weight and
        // a swarm goes round.
        if self.hand_of(id).is_some() || stats.family == Family::Spirit || stats.swarm {
            return;
        }
        let kind = self.traps[trap].kind;
        // A blade swings back and waits for the next.
        if kind != TrapKind::Blade {
            self.traps[trap].sprung = true;
            self.traps[trap].reset = false;
        }
        let sound = match kind {
            k if k.is_pit() => Sound::PitOpen,
            TrapKind::Blade | TrapKind::Spears => Sound::BladeTrap,
            TrapKind::Darts | TrapKind::Crossbow => Sound::DartTrap,
            _ => Sound::RubbleFall,
        };
        self.make_noise(to, kind.loudness(), sound, id, false, events);
        let name = self.actor(id).kind.name();
        if self.is_visible(to) {
            say(
                events,
                format!(
                    "The trap you set, the {}, goes off under the {name}.",
                    kind.name()
                ),
            );
        } else {
            say(
                events,
                format!(
                    "Somewhere out of sight the trap you set, the {}, goes off.",
                    kind.name()
                ),
            );
        }
        self.hurt_creature(id, hits_of(kind), events);
    }

    /// Sets a piece of a scripted run beside the looter.
    pub fn lay_snare(&mut self, what: &str) -> bool {
        let here = self.player().pos;
        let east = here.offset(1, 0);
        let tier = self.tier_here();
        match what {
            "smith" => self
                .player_mut()
                .character
                .set_skill(Skill::Crafting, TRAP_SMITH, 1000),
            "spears" => {
                let trap = self.add_trap(TrapKind::Spears, east, tier);
                (self.traps[trap].found, self.traps[trap].disarmed) = (true, true);
                self.is_passable(east)
            }
            "bow" => {
                if !self.is_passable(east) {
                    return false;
                }
                let chest = self.spawn_structure(StructureKind::Chest, east);
                let trap = self.attach_trap(TrapKind::Crossbow, chest, tier);
                (self.traps[trap].found, self.traps[trap].disarmed) = (true, true);
                true
            }
            "water" => {
                // The nearest floor that doors can shut in, with the
                // looter set down a step west of it.
                let free = |w: &World, p: GridPos| {
                    w.is_passable(p)
                        && w.actor_at(p).is_none()
                        && w.levels[p.level]
                            .cell(p.x, p.y)
                            .is_some_and(|c| c.structures.is_empty())
                };
                let mut spots: Vec<GridPos> = (-30..=30)
                    .flat_map(|dy| (-30..=30).map(move |dx| here.offset(dx, dy)))
                    .filter(|p| free(self, *p) && free(self, p.offset(-1, 0)))
                    .filter(|p| self.water_room(*p).is_some())
                    .collect();
                spots.sort_by_key(|p| (p.distance(here), p.y, p.x));
                let Some(spot) = spots.first().copied() else {
                    return false;
                };
                self.player_mut().pos = spot.offset(-1, 0);
                self.refresh_sight();
                self.add_trap(TrapKind::Water, spot, 4);
                true
            }
            "drain" => {
                let Some(door) = self.snares.floods.first().map(|f| f.doors[0]) else {
                    return false;
                };
                let st = &mut self.structures[door.0 as usize];
                (st.state, st.stuck) = (OpenState::Open, Stuck::No);
                true
            }
            "walker" => {
                let Some(id) =
                    self.spawn_actor(crate::actor::ActorKind::BoneWalker, here.offset(3, 0))
                else {
                    return false;
                };
                self.start_hunting(id, false, &mut Vec::new());
                true
            }
            _ => false,
        }
    }

    /// The state of the snares, for a test script.
    pub fn snare_line(&self) -> String {
        let set = self.traps.iter().filter(|t| t.reset && !t.sprung).count();
        let flood = match self.snares.floods.first() {
            None => "none".to_string(),
            Some(f) if f.full => "full".to_string(),
            Some(f) => format!("rising {}", self.turn().saturating_sub(f.started)),
        };
        format!(
            "set {set}; flood {flood}; levers {}; crossbows {}; crafting {}",
            self.snares.levers.len(),
            self.carried_count(ItemKind::CrossbowWorks),
            self.player().character.skill(Skill::Crafting)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actor::ActorKind;
    use crate::background::Background;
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
            .join(" ")
    }

    /// The next 2d6 of the play dice.
    fn dice(w: &mut World, want: (u8, u8)) {
        for seed in 0..100_000u64 {
            let mut rng = crate::rng::Rng::new(seed);
            let got = (rng.range(1, 6) as u8, rng.range(1, 6) as u8);
            if got == want {
                w.play_rng = crate::rng::Rng::new(seed);
                return;
            }
        }
        panic!("no seed gives {want:?}");
    }

    /// A room five wide with one door in its west wall, and a passage.
    fn chamber(background: Background) -> World {
        let mut w = World::from_rows(
            &[
                "###########",
                "#...#.....#",
                "#.........#",
                "#...#.....#",
                "###########",
            ],
            background,
            3,
        );
        w.spawn_structure(StructureKind::Door, at(4, 2));
        w.player_mut().pos = at(5, 2);
        w.no_wandering = true;
        w.refresh_sight();
        w
    }

    fn smith(w: &mut World) {
        assert!(w.player_mut().character.set_skill(Skill::Crafting, 6, 1000));
    }

    #[test]
    fn the_numbers_load() {
        let d = rules();
        assert_eq!(d.flood_turns, 60);
        assert_eq!(d.flood_stamina, 2);
        assert!(SnareRules::parse("(flood_turns: 0)").is_err());
    }

    #[test]
    fn a_room_with_a_door_floods_and_a_passage_does_not() {
        let w = chamber(Background::Thief);
        let (cells, doors) = w.water_room(at(7, 2)).expect("a room");
        assert_eq!(cells.len(), 15);
        assert_eq!(doors.len(), 1);
        // With the door gone it is all one place with no door to shut.
        let mut open = chamber(Background::Thief);
        let door = open.door_at(at(4, 2)).unwrap();
        open.structures[door.0 as usize].gone = true;
        assert!(open.water_room(at(7, 2)).is_none());
    }

    #[test]
    fn rising_water_shuts_the_door_fills_in_sixty_turns_and_drains_when_forced() {
        let mut w = chamber(Background::Warrior);
        let trap = w.add_trap(TrapKind::Water, at(6, 2), 4);
        let door = w.door_at(at(4, 2)).unwrap();
        w.structures[door.0 as usize].state = OpenState::Open;
        let said = messages(&w.perform(Action::Move(Dir8::E)));
        assert!(said.contains("water comes out of the walls"), "{said}");
        assert!(w.traps()[trap].sprung);
        let st = w.structure(door);
        assert_eq!((st.state, st.stuck), (OpenState::Closed, Stuck::Known));
        assert!(w.in_flood().is_some());
        let mut all = String::new();
        for _ in 0..58 {
            all += &messages(&w.perform(Action::Wait));
        }
        assert!(
            all.contains("at your knees") && all.contains("at your chest"),
            "{all}"
        );
        assert!(!w.in_flood().unwrap().full);
        let dry = w.levels[1].tile(7, 2);
        assert!(dry.is_walkable() && !matches!(dry, Tile::Water { .. }));
        let before = w.player().stamina;
        let said = messages(&w.perform(Action::Wait));
        assert!(said.contains("closes over your head"), "{said}");
        assert!(w.in_flood().unwrap().full);
        assert_eq!(w.levels[1].tile(7, 2), Tile::Water { deep: false });
        assert_eq!(w.player().stamina, before - 2);
        // Out by the door: it wants forcing, and the water goes with it.
        w.perform(Action::Move(Dir8::W));
        let mut out = false;
        for _ in 0..12 {
            w.player_mut().stamina = 10;
            dice(&mut w, (6, 5));
            let said = messages(&w.perform(Action::Interact(
                InteractionTarget::Structure(door),
                Interaction::Force,
            )));
            if said.contains("goes out through the door") {
                out = true;
                break;
            }
        }
        assert!(out, "a forced door lets the water out");
        assert!(w.snares().floods.is_empty());
        assert_eq!(w.levels[1].tile(7, 2), dry);
    }

    #[test]
    fn a_full_room_drowns_whoever_stays() {
        let mut w = chamber(Background::Thief);
        w.add_trap(TrapKind::Water, at(6, 2), 4);
        w.perform(Action::Move(Dir8::E));
        for _ in 0..400 {
            if w.over.is_some() {
                break;
            }
            w.perform(Action::Wait);
        }
        let report = w.over.clone().expect("nobody waits out a flood");
        assert!(report.cause.contains("Drowned"), "{}", report.cause);
    }

    #[test]
    fn water_with_nowhere_to_hold_it_is_a_dud_and_the_generator_swaps_it() {
        let mut w = World::from_rows(
            &["#########", "#.......#", "#########"],
            Background::Thief,
            3,
        );
        w.player_mut().pos = at(2, 1);
        let trap = w.add_trap(TrapKind::Water, at(3, 1), 4);
        let said = messages(&w.perform(Action::Move(Dir8::E)));
        assert!(said.contains("works have rotted"), "{said}");
        assert!(w.snares().floods.is_empty());
        let mut g = World::from_rows(
            &["#########", "#.......#", "#########"],
            Background::Thief,
            3,
        );
        let t = g.add_trap(TrapKind::Water, at(3, 1), 4);
        g.found_snares();
        assert_eq!(g.traps()[t].kind, TrapKind::ChokingGas);
        let _ = trap;
        let mut ok = chamber(Background::Thief);
        let t = ok.add_trap(TrapKind::Water, at(6, 2), 4);
        ok.found_snares();
        assert_eq!(ok.traps()[t].kind, TrapKind::Water);
        assert!(ok.snare_problems().is_empty());
    }

    /// A long hall with a slab trap in its middle.
    fn hall() -> (World, usize) {
        let mut w = World::from_rows(
            &[
                "####################",
                "#..................#",
                "#..................#",
                "#..................#",
                "####################",
            ],
            Background::Warrior,
            3,
        );
        w.player_mut().pos = at(2, 2);
        w.no_wandering = true;
        w.refresh_sight();
        let trap = w.add_trap(TrapKind::Slab, at(9, 2), 3);
        (w, trap)
    }

    #[test]
    fn a_slab_gets_a_lever_that_pins_it_or_lifts_it() {
        let (mut w, trap) = hall();
        w.found_snares();
        assert_eq!(w.snares().levers.len(), 1);
        assert!(w.snare_problems().is_empty());
        let (lever, _) = w.snares().levers[0];
        let spot = w.structure(lever).pos;
        let far = spot.distance(at(9, 2));
        assert!((1..=14).contains(&far), "{far}");
        // Pulled while the slab hangs: it is pinned.
        w.player_mut().pos = spot;
        w.refresh_sight();
        let target = InteractionTarget::Structure(lever);
        assert!(w
            .interactions_at(spot)
            .contains(&(target, Interaction::Pull)));
        let said = messages(&w.perform(Action::Interact(target, Interaction::Pull)));
        assert!(said.contains("is held now"), "{said}");
        assert!(w.traps()[trap].disarmed);

        // Pulled after it has fallen: it comes up.
        let (mut w, trap) = hall();
        w.found_snares();
        let (lever, _) = w.snares().levers[0];
        w.traps[trap].sprung = true;
        let gate = w.spawn_structure(StructureKind::Portcullis, at(9, 2));
        assert!(!w.is_passable(at(9, 2)));
        w.player_mut().pos = w.structure(lever).pos;
        let said = messages(&w.perform(Action::Interact(
            InteractionTarget::Structure(lever),
            Interaction::Pull,
        )));
        assert!(said.contains("grinds upward"), "{said}");
        assert_eq!(w.structure(gate).state, OpenState::Open);
        assert!(w.is_passable(at(9, 2)));
    }

    #[test]
    fn only_a_trap_smith_sets_a_trap_again_and_it_waits_for_a_creature() {
        let (mut w, _) = hall();
        let trap = w.add_trap(TrapKind::Spears, at(3, 2), 1);
        w.traps[trap].found = true;
        w.traps[trap].disarmed = true;
        let target = InteractionTarget::Trap(trap as u32);
        assert!(!w.can_reset(trap));
        assert!(!w
            .interactions_at(at(3, 2))
            .contains(&(target, Interaction::Reset)));
        smith(&mut w);
        assert!(w
            .interactions_at(at(3, 2))
            .contains(&(target, Interaction::Reset)));
        dice(&mut w, (6, 5));
        let said = messages(&w.perform(Action::Interact(target, Interaction::Reset)));
        assert!(said.contains("set the floor spears again"), "{said}");
        assert!(w.traps()[trap].reset);
        // The looter walks over it and nothing happens.
        w.perform(Action::Move(Dir8::E));
        assert_eq!(w.player().pos, at(3, 2));
        assert!(!w.traps()[trap].sprung);
        w.perform(Action::Move(Dir8::W));
        // A shambler does not.
        let dead = w.spawn_actor(ActorKind::Shambler, at(4, 2)).unwrap();
        let mut events = Vec::new();
        w.actors[dead.0 as usize].pos = at(3, 2);
        w.creature_treads(dead, at(3, 2), &mut events);
        let said = messages(&events);
        assert!(said.contains("goes off"), "{said}");
        assert!(w.traps()[trap].sprung && !w.traps()[trap].reset);
        assert_eq!(w.actor(dead).hits_taken, 2);
    }

    #[test]
    fn a_far_field_has_rooms_that_flood_and_levers_by_its_slabs() {
        let params = crate::field::FieldParams {
            profile: "maze_field".to_string(),
            ring: "far".to_string(),
            tombs_taken: Vec::new(),
            hand: None,
            ..Default::default()
        };
        let (mut water, mut levers) = (0, 0);
        for seed in [3, 7, 11, 15] {
            let w = crate::field::roll(seed, &params);
            assert_eq!(w.snare_problems(), Vec::<String>::new(), "seed {seed}");
            water += w
                .traps()
                .iter()
                .filter(|t| t.kind == TrapKind::Water)
                .count();
            levers += w.snares().levers.len();
            let slabs = w
                .traps()
                .iter()
                .filter(|t| t.kind == TrapKind::Slab)
                .count();
            let of_oil = |l: &&(StructureId, u32)| w.oil_lever(l.0).is_some();
            let oil = w.snares().levers.iter().filter(of_oil).count();
            assert!(w.snares().levers.len() - oil <= slabs);
        }
        println!("four far fields: {water} rooms that flood, {levers} slab levers");
        assert!(water > 0, "the deep districts have rooms that flood");
        assert!(levers > 0, "slabs have levers");
    }

    #[test]
    fn a_blade_set_again_swings_for_every_creature_and_spirits_pass() {
        let (mut w, _) = hall();
        smith(&mut w);
        let trap = w.add_trap(TrapKind::Blade, at(3, 2), 2);
        w.traps[trap].found = true;
        w.traps[trap].disarmed = true;
        w.traps[trap].reset = true;
        let shade = w.spawn_actor(ActorKind::MourningShade, at(3, 2)).unwrap();
        let mut events = Vec::new();
        w.creature_treads(shade, at(3, 2), &mut events);
        assert!(events.is_empty());
        w.actors[shade.0 as usize].pos = at(15, 1);
        for _ in 0..2 {
            let dead = w.spawn_actor(ActorKind::BoneWalker, at(3, 2)).unwrap();
            w.creature_treads(dead, at(3, 2), &mut events);
            assert!(w.actor(dead).hits_taken >= 2 || !w.actor(dead).alive);
            w.actors[dead.0 as usize].pos = at(16, 1);
        }
        assert!(w.traps()[trap].reset && !w.traps()[trap].sprung);
    }

    #[test]
    fn a_crossbow_is_cut_out_carried_and_set_down() {
        let (mut w, _) = hall();
        let chest = w.spawn_structure(StructureKind::Chest, at(3, 2));
        let trap = w.attach_trap(TrapKind::Crossbow, chest, 2);
        w.traps[trap].found = true;
        let target = InteractionTarget::Trap(trap as u32);
        assert!(!w.can_salvage(trap));
        w.traps[trap].disarmed = true;
        assert!(w
            .interactions_at(at(3, 2))
            .contains(&(target, Interaction::Salvage)));
        dice(&mut w, (6, 6));
        let said = messages(&w.perform(Action::Interact(target, Interaction::Salvage)));
        assert!(said.contains("in one piece"), "{said}");
        assert_eq!(w.carried_count(ItemKind::CrossbowWorks), 1);
        assert!(!w.can_salvage(trap));
        // Set down where the looter stands.
        let rows = w.snare_rows();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].live);
        let before = w.turn();
        w.perform(Action::SetSnare(Snare::Crossbow));
        assert_eq!(w.turn() - before, 5);
        assert_eq!(w.carried_count(ItemKind::CrossbowWorks), 0);
        let set = w.traps().len() - 1;
        assert!(w.traps()[set].reset && w.traps()[set].pos == at(2, 2));
        assert!(w.snare_rows().is_empty());
        w.perform(Action::Move(Dir8::S));
        let dead = w.spawn_actor(ActorKind::Shambler, at(2, 2)).unwrap();
        let mut events = Vec::new();
        w.creature_treads(dead, at(2, 2), &mut events);
        assert_eq!(w.actor(dead).hits_taken, 2);
        assert!(w.traps()[set].sprung);
    }

    #[test]
    fn a_deadfall_wants_rope_spikes_loose_stone_and_a_trap_smith() {
        let (mut w, _) = hall();
        assert!(w.snare_rows().is_empty());
        smith(&mut w);
        let row = &w.snare_rows()[0];
        assert!(!row.live && row.note.contains("no rope"), "{}", row.note);
        let mut events = Vec::new();
        w.hand(crate::loot::Find::plain(ItemKind::Rope), &mut events);
        w.hand(crate::loot::Find::plain(ItemKind::Spikes), &mut events);
        let row = &w.snare_rows()[0];
        assert!(row.note.contains("no loose stone"), "{}", row.note);
        w.spawn_structure(StructureKind::Rubble, at(2, 1));
        assert!(w.snare_rows()[0].live);
        let spikes = w.carried_count(ItemKind::Spikes);
        dice(&mut w, (6, 6));
        let said = messages(&w.perform(Action::SetSnare(Snare::Deadfall)));
        assert!(said.contains("hang a slab"), "{said}");
        assert_eq!(w.carried_count(ItemKind::Rope), 0);
        assert_eq!(w.carried_count(ItemKind::Spikes), spikes - 2);
        let set = w.traps().len() - 1;
        assert_eq!(w.traps()[set].kind, TrapKind::Block);
        let dead = w.spawn_actor(ActorKind::Shambler, at(5, 2)).unwrap();
        let mut events = Vec::new();
        w.creature_treads(dead, at(2, 2), &mut events);
        assert_eq!(w.actor(dead).hits_taken, 3);
    }
}
