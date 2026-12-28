//! What the field does while the looter is in camp.
//!
//! Every return to camp is a restock. Each room the looter has been
//! through and left empty rolls once on a table of a hundred: most stay
//! as they were left, some are taken by something new, some by
//! something new that brought goods with it, some are found by rival
//! looters, and now and then the room itself changes. The dead spread a
//! little from below. And the other gangs of the camp have their own
//! expedition. A crew may try one mound, come back empty-handed, hurry
//! away with part of the goods, or announce a descent into the maze.

use serde::{Deserialize, Serialize};

use crate::actor::ActorKind;
use crate::camp::{Rumour, RumourTier};
use crate::data::pick;
use crate::entity::{ItemId, ItemKind, ItemLocation, Make, OpenState, StructureId, StructureKind};
use crate::field::{CRYPTS, SURFACE};
use crate::gen::MoundState;
use crate::geom::GridPos;
use crate::loot::{self, Burial, Find, Rank, TombState};
use crate::maze::MAZE;
use crate::raids::{self, Outcome as Raid};
use crate::text::text;
use crate::tile::Tile;
use crate::travel::Mark;
use crate::world::{Event, World};

/// Added to the roll of a room near a lair or the standing dead.
pub const NEAR_TROUBLE: i32 = 15;
/// Taken from the roll of a room the looter spiked shut.
pub const SHUT_UP: i32 = 15;
/// How near a lair counts as near, in tiles.
const LAIR_NEAR: i32 = 20;
/// How near the standing dead count as near.
const DEAD_NEAR: i32 = 12;
/// The fewest and the most gangs a field keeps.
pub const GANGS: (u32, u32) = (2, 4);

/// A chamber as it was cut, kept so that it can change behind the
/// looter's back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Room {
    pub level: u8,
    /// Left, top, width, height, walls and all.
    pub rect: (i32, i32, i32, i32),
    pub zone: u16,
    pub lair: bool,
    /// The looter has been in it since the last restock.
    pub entered: bool,
    /// How it changed while they were away, until they see it.
    pub news: Option<Change>,
}

impl Room {
    pub fn holds(&self, pos: GridPos) -> bool {
        let (x, y, w, h) = self.rect;
        pos.level == self.level as usize
            && pos.x >= x
            && pos.y >= y
            && pos.x < x + w
            && pos.y < y + h
    }

    fn gap(&self, pos: GridPos) -> i32 {
        let (x, y, w, h) = self.rect;
        let dx = (x - pos.x).max(pos.x - (x + w - 1)).max(0);
        let dy = (y - pos.y).max(pos.y - (y + h - 1)).max(0);
        dx.max(dy)
    }
}

/// What a restock did to a room.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Change {
    Occupied,
    Carried,
    Rivals,
    /// Rivals, and one of them still there.
    Body,
    Fallen,
    Flooded,
    Broken,
    /// Where a gang that went too deep ended.
    Grave(String),
}

/// The rows of the restock table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outcome {
    Stays,
    Occupant,
    Carrier,
    Rivals,
    Changes,
}

/// Reads a roll of 1 to 100, with whatever was added to it or taken
/// from it, off the restock table.
pub fn restock_table(roll: i32) -> Outcome {
    match roll {
        ..=60 => Outcome::Stays,
        61..=75 => Outcome::Occupant,
        76..=85 => Outcome::Carrier,
        86..=95 => Outcome::Rivals,
        _ => Outcome::Changes,
    }
}

/// One of the other gangs that work this field out of the same camp.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rival {
    pub name: String,
    pub leader: String,
    pub members: u8,
    /// The mound its digging began at, by its place in the list.
    pub home: usize,
    /// Silver it has taken out of the field, all told.
    pub haul: u32,
    /// Mounds it has opened.
    pub opened: u32,
    /// Dead under the field, or too few to go on.
    pub lost: bool,
}

/// What one restock did, for the camp's talk and for tests.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tally {
    pub rolled: u32,
    pub stayed: u32,
    pub occupied: u32,
    pub carried: u32,
    pub rivals: u32,
    pub changed: u32,
    pub risen: u32,
    pub mounds_robbed: u32,
}

impl World {
    /// The chambers of the field, as they were cut.
    pub fn rooms(&self) -> &[Room] {
        &self.rooms
    }

    /// The other gangs of the camp.
    pub fn rivals(&self) -> &[Rival] {
        &self.rivals
    }

    /// Times the field has been restocked.
    pub fn restocks(&self) -> u32 {
        self.restocks
    }

    /// Keeps a chamber on record as it is cut.
    pub(crate) fn record_room(
        &mut self,
        level: usize,
        rect: (i32, i32, i32, i32),
        zone: u16,
        lair: bool,
    ) {
        self.rooms.push(Room {
            level: level as u8,
            rect,
            zone,
            lair,
            entered: false,
            news: None,
        });
    }

    /// The room the looter stands in is one they have been through; if
    /// it changed while they were away, they see it now.
    pub(crate) fn note_room(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let Some(n) = self.rooms.iter().position(|r| r.holds(here)) else {
            return;
        };
        self.rooms[n].entered = true;
        let Some(change) = self.rooms[n].news.take() else {
            return;
        };
        let t = &text().restock.news;
        let (lines, gang) = match &change {
            Change::Occupied => (&t.occupied, None),
            Change::Carried => (&t.carried, None),
            Change::Rivals => (&t.rivals, None),
            Change::Body => (&t.body, None),
            Change::Fallen => (&t.fallen, None),
            Change::Flooded => (&t.flooded, None),
            Change::Broken => (&t.broken, None),
            Change::Grave(gang) => (&t.grave, Some(gang.clone())),
        };
        let line = pick_line(&mut self.play_rng, lines);
        events.push(Event::Message(
            line.replace("{gang}", gang.as_deref().unwrap_or("")),
        ));
    }

    /// The tier a room's occupants and goods are rolled on.
    pub(crate) fn room_tier(&self, n: usize) -> u8 {
        let room = &self.rooms[n];
        let tier = if room.level as usize == MAZE && !self.districts.is_empty() {
            (room.zone as usize)
                .checked_sub(1)
                .and_then(|d| self.districts.get(d))
                .map(|d| d.tier)
        } else {
            self.mounds
                .iter()
                .position(|(mouth, _)| self.zone_at(*mouth) == room.zone)
                .and_then(|m| self.mound_info.get(m))
                .map(|m| m.tier)
        };
        tier.unwrap_or(1).clamp(1, 5)
    }

    /// Whether something that is no friend stands in a room, or within
    /// `reach` tiles of it.
    fn dead_near(&self, n: usize, reach: i32) -> bool {
        let room = &self.rooms[n];
        self.actors().any(|(id, a)| {
            a.alive
                && id != crate::actor::ActorId::PLAYER
                && self.gang_of(id).is_none()
                && a.pos.level == room.level as usize
                && room.gap(a.pos) <= reach
        })
    }

    /// What is added to a room's roll and taken from it.
    pub fn restock_modifier(&self, n: usize) -> i32 {
        let room = &self.rooms[n];
        let (x, y, w, h) = room.rect;
        let centre = GridPos::new(room.level as usize, x + w / 2, y + h / 2);
        let lair = self.rooms.iter().any(|r| {
            r.lair && r.level == room.level && r.zone == room.zone && r.gap(centre) <= LAIR_NEAR
        });
        let mut by = 0;
        if lair || self.dead_near(n, DEAD_NEAR) {
            by += NEAR_TROUBLE;
        }
        let spiked = self
            .room_structures(n)
            .into_iter()
            .any(|s| self.structure(s).spiked);
        if spiked {
            by -= SHUT_UP;
        }
        by
    }

    fn room_cells(&self, n: usize) -> Vec<GridPos> {
        let room = &self.rooms[n];
        let (x, y, w, h) = room.rect;
        let level = room.level as usize;
        (y..y + h)
            .flat_map(|cy| (x..x + w).map(move |cx| GridPos::new(level, cx, cy)))
            .collect()
    }

    fn room_structures(&self, n: usize) -> Vec<StructureId> {
        let mut out = Vec::new();
        for pos in self.room_cells(n) {
            if let Some(cell) = self.levels[pos.level].cell(pos.x, pos.y) {
                out.extend(cell.structures.iter().copied());
            }
        }
        out
    }

    /// Bare floor of a room with nobody on it.
    pub(crate) fn room_floor(&self, n: usize) -> Vec<GridPos> {
        self.room_cells(n)
            .into_iter()
            .filter(|pos| {
                self.levels[pos.level].cell(pos.x, pos.y).is_some_and(|c| {
                    matches!(c.tile, Tile::StoneFloor { .. } | Tile::EarthFloor)
                        && c.structures.is_empty()
                }) && self.actor_at(*pos).is_none()
            })
            .collect()
    }

    /// What moves into an empty room of a tier.
    fn newcomers(&self, n: usize) -> Vec<(ActorKind, u32)> {
        let tier = self.room_tier(n);
        let room = &self.rooms[n];
        let mut table: Vec<(ActorKind, u32)> = Vec::new();
        if room.level as usize == MAZE {
            if let Some(d) = (room.zone as usize)
                .checked_sub(1)
                .and_then(|d| self.districts.get(d))
            {
                for entry in &d.theme().creatures {
                    if entry.from_tier > tier || tier > entry.to_tier {
                        continue;
                    }
                    let Some(kind) = crate::maze::kind_of(&entry.id) else {
                        continue;
                    };
                    // The living come in bands of their own making.
                    if matches!(
                        kind,
                        ActorKind::RivalLooter | ActorKind::TombCultist | ActorKind::Scavenger
                    ) {
                        continue;
                    }
                    match table.iter_mut().find(|(k, _)| *k == kind) {
                        Some(row) => row.1 += entry.weight,
                        None => table.push((kind, entry.weight)),
                    }
                }
            }
        }
        if table.is_empty() {
            table = match tier {
                1 => vec![
                    (ActorKind::RatPack, 30),
                    (ActorKind::GraveBeetle, 20),
                    (ActorKind::BoneWalker, 50),
                ],
                2 => vec![
                    (ActorKind::BoneWalker, 50),
                    (ActorKind::Shambler, 35),
                    (ActorKind::Ghoul, 15),
                ],
                _ => vec![
                    (ActorKind::BoneWalker, 30),
                    (ActorKind::Shambler, 40),
                    (ActorKind::Ghoul, 30),
                ],
            };
        }
        table
    }

    /// Stands a new group in a room. False where there was no floor.
    fn move_in(&mut self, n: usize) -> bool {
        let table = self.newcomers(n);
        let kind = pick(&mut self.play_rng, &table);
        let group = kind.stats().map_or((1, 1), |s| s.group);
        let count = self.play_rng.range(group.0 as i32, group.1 as i32);
        let mut any = false;
        for _ in 0..count {
            let floor = self.room_floor(n);
            if floor.is_empty() {
                break;
            }
            let at = floor[self.play_rng.below_incl(floor.len() as u32 - 1) as usize];
            if let Some(id) = self.spawn_actor(kind, at) {
                self.another_of_the_dead(id);
                any = true;
            }
        }
        any
    }

    /// Applies a row of the table to a room. Returns what came of it:
    /// a room with no floor left stays as it is.
    pub(crate) fn restock_room(&mut self, n: usize, outcome: Outcome) -> Option<Change> {
        let change = match outcome {
            Outcome::Stays => None,
            Outcome::Occupant => self.move_in(n).then_some(Change::Occupied),
            Outcome::Carrier => {
                if self.move_in(n) {
                    let tier = self.room_tier(n);
                    let rank = Rank::roll(&mut self.play_rng);
                    let finds =
                        loot::goods(&mut self.play_rng, Burial::new(rank, tier, TombState::Damp));
                    let floor = self.room_floor(n);
                    if !floor.is_empty() {
                        let at = floor[self.play_rng.below_incl(floor.len() as u32 - 1) as usize];
                        for find in finds.into_iter().take(2) {
                            self.put(find, ItemLocation::Ground(at));
                        }
                    }
                    Some(Change::Carried)
                } else {
                    None
                }
            }
            Outcome::Rivals => Some(self.rivals_were_here(n)),
            Outcome::Changes => Some(self.room_changes(n)),
        };
        self.rooms[n].entered = false;
        self.rooms[n].news = change.clone();
        change
    }

    /// Empties whatever holds something, and counts what it was worth
    /// in silver and what kinds went.
    fn strip(&mut self, structures: &[StructureId], cells: &[GridPos]) -> (u32, Vec<ItemKind>) {
        let mut gone: Vec<ItemId> = Vec::new();
        let mut silver = 0;
        for &s in structures {
            let st = self.structure(s);
            if st.gone || st.hidden {
                continue;
            }
            let kind = st.kind;
            if let Some(burial) = st.burial {
                // Nobody has had the lid off: what lay there is reckoned,
                // not rolled.
                let worth = self.reckoned_at(burial, st.pos);
                silver += self.play_rng.range(50, 150) as u32 * worth / 100;
                let st = &mut self.structures[s.0 as usize];
                st.burial = None;
                st.cache = None;
            }
            if let Some(c) = self.structure(s).container {
                gone.extend(self.container(c).items().iter().map(|(id, _, _)| *id));
            }
            if (kind.is_openable() || kind == StructureKind::PitGrave)
                && kind != StructureKind::Door
            {
                let st = &mut self.structures[s.0 as usize];
                st.state = OpenState::Open;
                st.locked = false;
            }
        }
        for pos in cells {
            if let Some(cell) = self.levels[pos.level].cell(pos.x, pos.y) {
                gone.extend(cell.items.iter().copied());
            }
        }
        let mut kinds = Vec::new();
        for id in gone {
            let kind = self.item(id).kind;
            silver += self.true_value(id) / 10;
            if kind != ItemKind::Coins {
                kinds.push(kind);
            }
            self.destroy_item(id);
        }
        (silver, kinds)
    }

    /// A gang's sign for the wall.
    fn gang_sign(&mut self, name: &str, leader: &str) -> String {
        let line = pick_line(&mut self.play_rng, &text().restock.marks);
        line.replace("{gang}", name)
            .replace("{leader}", leader)
            .chars()
            .take(crate::travel::NOTE_LENGTH)
            .collect()
    }

    pub(crate) fn chalk(&mut self, pos: GridPos, text: String) {
        self.marks.retain(|m| !(m.chalk && m.pos == pos));
        self.marks.push(Mark {
            pos,
            chalk: true,
            text,
        });
    }

    /// Rival looters have been through a room: what was left is gone,
    /// their mark is on the stone, and sometimes one of them is too.
    fn rivals_were_here(&mut self, n: usize) -> Change {
        let structures = self.room_structures(n);
        let cells = self.room_cells(n);
        let (silver, kinds) = self.strip(&structures, &cells);
        let who = self.some_rival();
        if let Some(r) = who {
            self.rivals[r].haul += silver;
            self.fence_has(&kinds);
        }
        let (name, leader) = match who {
            Some(r) => (self.rivals[r].name.clone(), self.rivals[r].leader.clone()),
            None => ("Someone".to_string(), "Someone".to_string()),
        };
        let floor = self.room_floor(n);
        if floor.is_empty() {
            return Change::Rivals;
        }
        let at = floor[self.play_rng.below_incl(floor.len() as u32 - 1) as usize];
        let sign = self.gang_sign(&name, &leader);
        self.chalk(at, sign);
        // A gang down to its last pair does not go where it would lose
        // another.
        let can_lose = who.is_none_or(|r| self.rivals[r].members >= 3);
        if !can_lose || !self.play_rng.percent(25) {
            return Change::Rivals;
        }
        let floor: Vec<GridPos> = floor.into_iter().filter(|p| *p != at).collect();
        if floor.is_empty() {
            return Change::Rivals;
        }
        let at = floor[self.play_rng.below_incl(floor.len() as u32 - 1) as usize];
        self.dead_looter(at);
        if let Some(r) = who {
            self.rival_loses_one(r);
        }
        Change::Body
    }

    /// A looter who did not get out, with what they carried.
    fn dead_looter(&mut self, at: GridPos) {
        let body = self.spawn_structure(StructureKind::DeadLooter, at);
        let mut finds = vec![
            Find::plain(ItemKind::Dagger),
            Find {
                count: self.play_rng.range(5, 30) as u32,
                make: Some(Make::Silver),
                ..Find::plain(ItemKind::Coins)
            },
        ];
        if self.play_rng.percent(60) {
            finds.push(Find::plain(ItemKind::Torch));
        }
        if self.play_rng.percent(40) {
            finds.push(Find::plain(ItemKind::LeatherCoat));
        }
        self.stock(body, finds);
    }

    /// The room is not the room it was: fallen in, under water, or
    /// broken into from beyond.
    fn room_changes(&mut self, n: usize) -> Change {
        let level = self.rooms[n].level as usize;
        match self.play_rng.range(1, 3) {
            1 => {
                if let Some((wall, through)) = self.thin_wall(n) {
                    for pos in [Some(wall), through].into_iter().flatten() {
                        self.levels[level].set_tile(pos.x, pos.y, Tile::EarthFloor);
                    }
                    return Change::Broken;
                }
                self.cave_in(n);
                Change::Fallen
            }
            2 => {
                let floor = self.room_floor(n);
                for pos in floor {
                    self.levels[level].set_tile(pos.x, pos.y, Tile::Water { deep: false });
                }
                Change::Flooded
            }
            _ => {
                self.cave_in(n);
                Change::Fallen
            }
        }
    }

    /// Rubble on about a quarter of a room's bare floor.
    fn cave_in(&mut self, n: usize) {
        let mut floor = self.room_floor(n);
        let heaps = (floor.len() / 4).max(1).min(floor.len());
        for _ in 0..heaps {
            let i = self.play_rng.below_incl(floor.len() as u32 - 1) as usize;
            let at = floor.swap_remove(i);
            if self.item_ids_at(at).is_empty() {
                self.spawn_structure(StructureKind::Rubble, at);
            }
        }
    }

    fn item_ids_at(&self, pos: GridPos) -> Vec<ItemId> {
        self.levels[pos.level]
            .cell(pos.x, pos.y)
            .map_or(Vec::new(), |c| c.items.clone())
    }

    /// A wall of the room with floor one or two tiles beyond it that is
    /// not the room's own: the wall tile, and the one behind it where
    /// the wall is two thick.
    fn thin_wall(&mut self, n: usize) -> Option<(GridPos, Option<GridPos>)> {
        let (x, y, w, h) = self.rooms[n].rect;
        let level = self.rooms[n].level as usize;
        let floor = |world: &World, px: i32, py: i32| {
            matches!(
                world.levels[level].tile(px, py),
                Tile::StoneFloor { .. } | Tile::EarthFloor
            )
        };
        let wall = |world: &World, px: i32, py: i32| {
            matches!(world.levels[level].tile(px, py), Tile::Wall(_) | Tile::Void)
                && world.levels[level]
                    .cell(px, py)
                    .is_some_and(|c| c.structures.is_empty())
        };
        let inside = |px: i32, py: i32| px >= x && py >= y && px < x + w && py < y + h;
        let mut found = Vec::new();
        for cy in y..y + h {
            for cx in x..x + w {
                if !matches!(self.levels[level].tile(cx, cy), Tile::Wall(_)) || !wall(self, cx, cy)
                {
                    continue;
                }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if !floor(self, cx - dx, cy - dy) || !inside(cx - dx, cy - dy) {
                        continue;
                    }
                    let (ax, ay) = (cx + dx, cy + dy);
                    let (bx, by) = (cx + 2 * dx, cy + 2 * dy);
                    if !inside(ax, ay) && floor(self, ax, ay) {
                        found.push((GridPos::new(level, cx, cy), None));
                    } else if wall(self, ax, ay) && !inside(bx, by) && floor(self, bx, by) {
                        found.push((
                            GridPos::new(level, cx, cy),
                            Some(GridPos::new(level, ax, ay)),
                        ));
                    }
                }
            }
        }
        if found.is_empty() {
            return None;
        }
        Some(found[self.play_rng.below_incl(found.len() as u32 - 1) as usize])
    }

    // ---- the dead spread -----------------------------------------------

    /// A few tombs that lay quiet, deepest first, do not any more. Now
    /// and then a district rises a tier. Returns how many rose.
    pub(crate) fn dead_spread(&mut self, events: &mut Vec<Event>) -> u32 {
        let mut quiet: Vec<(u8, u32, StructureId)> = self
            .structures()
            .filter(|(_, s)| {
                !s.gone
                    && !s.hidden
                    && (CRYPTS..=MAZE).contains(&s.pos.level)
                    && s.state == OpenState::Closed
            })
            // Until the side chamber has been seen, its seal keeps the
            // dead inside quiet. A camp visit must not add another guard.
            .filter(|(_, s)| {
                s.kind != StructureKind::Sarcophagus
                    || self.levels[s.pos.level].is_remembered(s.pos.x, s.pos.y)
                    || self.in_recorded_room(self.zone_at(s.pos), s.pos)
            })
            .filter_map(|(id, s)| s.burial.map(|b| (b.tier, id)))
            // The dead under a keepers' seal stay down.
            .filter(|(_, id)| !self.in_sealed_mound(self.structure(*id).pos))
            .filter(|(_, id)| {
                let at = self.structure(*id).pos;
                !self.actors().any(|(a, actor)| {
                    actor.alive
                        && a != crate::actor::ActorId::PLAYER
                        && actor.pos.level == at.level
                        && actor.pos.distance(at) <= 3
                })
            })
            .map(|(tier, id)| (tier, 0, id))
            .collect();
        for row in &mut quiet {
            row.1 = self.play_rng.below_incl(9999);
        }
        quiet.sort_by_key(|(tier, order, _)| (std::cmp::Reverse(*tier), *order));
        let wake = self.play_rng.range(1, 3) as usize;
        let mut risen = 0;
        for (tier, _, tomb) in quiet.into_iter().take(wake) {
            let table: &[(ActorKind, u32)] = if tier >= 2 {
                &[(ActorKind::BoneWalker, 60), (ActorKind::Shambler, 40)]
            } else {
                &[(ActorKind::BoneWalker, 100)]
            };
            let kind = pick(&mut self.play_rng, table);
            let at = self.structure(tomb).pos;
            if let Some(post) = crate::field::free_beside(self, at) {
                if let Some(id) = self.spawn_actor(kind, post) {
                    self.another_of_the_dead(id);
                    risen += 1;
                }
            }
        }
        let camp = &text().restock.camp;
        if risen > 0 && self.play_rng.percent(50) {
            events.push(Event::Message(pick_line(
                &mut self.play_rng,
                &camp.dead_spread,
            )));
        }
        if !self.districts.is_empty() && self.play_rng.percent(16) {
            let low: Vec<usize> = (0..self.districts.len())
                .filter(|d| self.districts[*d].tier < 5)
                .collect();
            if !low.is_empty() {
                let d = low[self.play_rng.below_incl(low.len() as u32 - 1) as usize];
                self.districts[d].tier += 1;
                events.push(Event::Message(pick_line(
                    &mut self.play_rng,
                    &camp.district_rises,
                )));
            }
        }
        risen
    }

    // ---- the other gangs -----------------------------------------------

    /// A gang still working, by chance.
    pub(crate) fn some_rival(&mut self) -> Option<usize> {
        let live: Vec<usize> = (0..self.rivals.len())
            .filter(|&r| {
                !self.rivals[r].lost
                    && !self.rival_in_field(&self.rivals[r])
                    && !self.regulars_at_work(r)
                    && !self.expedition_committed(r)
                    && !self.raids.plans.contains_key(&r)
            })
            .collect();
        if live.is_empty() {
            return None;
        }
        Some(live[self.play_rng.below_incl(live.len() as u32 - 1) as usize])
    }

    /// A new gang comes to the camp and picks a part of the field.
    pub(crate) fn new_rival(&mut self) -> Option<usize> {
        let t = text();
        let given = pick_line(&mut self.play_rng, &t.living_given);
        let leader = if self.play_rng.percent(60) && !t.living_bynames.is_empty() {
            let by = pick_line(&mut self.play_rng, &t.living_bynames);
            if by.starts_with("the ") || by.contains('-') || !by.contains(' ') {
                format!("{given} {by}")
            } else {
                by
            }
        } else {
            given
        };
        let taken: Vec<&str> = self.rivals.iter().map(|r| r.name.as_str()).collect();
        let mut name = String::new();
        for _ in 0..12 {
            name = pick_line(&mut self.play_rng, &t.gang_names).replace("{leader}", &leader);
            if !taken.contains(&name.as_str()) {
                break;
            }
        }
        let home = match self.mounds.len() as u32 {
            0 => 0,
            n => self.play_rng.below_incl(n - 1) as usize,
        };
        let members = self.play_rng.range(3, 5) as u8;
        self.rivals.push(Rival {
            name,
            leader,
            members,
            home,
            haul: 0,
            opened: 0,
            lost: false,
        });
        let r = self.rivals.len() - 1;
        self.enrol_rival(r, true);
        Some(r)
    }

    /// Completed expeditions leave an empty roster so the indices of
    /// other crews and their existing trading accounts stay valid.
    fn rival_party(&self, rival: &Rival) -> Option<usize> {
        // Unrelated field crews can draw the same name from the short
        // list. A camp rival is represented by its own leader.
        self.gangs.iter().position(|g| {
            !g.members.is_empty() && g.name == rival.name && g.leader_name == rival.leader
        })
    }

    pub(crate) fn rival_in_field(&self, rival: &Rival) -> bool {
        self.rival_party(rival).is_some()
    }

    /// An announced crew has its own party and must not also turn up
    /// in an unrelated wandering encounter.
    pub(crate) fn rival_afield(&self, party_size: usize) -> Option<usize> {
        self.rivals
            .iter()
            .enumerate()
            .find(|(i, r)| {
                !r.lost
                    && usize::from(r.members) >= party_size
                    && !self.raids.plans.contains_key(i)
                    && !self.rival_in_field(r)
                    && !self.expedition_committed(*i)
                    && !self.crew_leaving(*i)
                    && !self.regulars_at_work(*i)
            })
            .map(|(i, _)| i)
    }

    /// A gang of the camp that was met in the field and did not live
    /// through it does not dig again.
    fn count_the_fallen(&mut self) {
        for r in 0..self.rivals.len() {
            if let Some(g) = self.rival_party(&self.rivals[r]) {
                if self.gang_alive(g).is_empty() {
                    self.rivals[r].lost = true;
                }
            }
        }
    }

    /// The fence has bought these from someone else already.
    fn fence_has(&mut self, kinds: &[ItemKind]) {
        for kind in kinds {
            match self.camp.sold.iter_mut().find(|(k, _)| k == kind) {
                Some(row) => row.1 += 1,
                None => self.camp.sold.push((*kind, 1)),
            }
        }
    }

    fn rival_loses_one(&mut self, r: usize) {
        let rival = &mut self.rivals[r];
        rival.members = rival.members.saturating_sub(1);
    }

    /// Whether a mound's mouth has been opened by somebody.
    fn mouth_open(&self, m: usize) -> bool {
        let mouth = self.mounds[m].0;
        !self.levels[mouth.level]
            .cell(mouth.x, mouth.y)
            .is_some_and(|c| {
                c.structures.iter().any(|s| {
                    matches!(
                        self.structure(*s).kind,
                        StructureKind::Capstone | StructureKind::BuriedEntrance
                    ) && !self.structure(*s).gone
                })
            })
    }

    /// The mounds a gang would go for next, best first: not yet robbed
    /// by anyone, near its own digging, and above all one that somebody
    /// else has already opened for it.
    pub(crate) fn rival_targets(&self, r: usize) -> Vec<usize> {
        let home = self.mounds[self.rivals[r].home].0;
        let mut out: Vec<(bool, u32, usize)> = (0..self.mounds.len())
            .filter(|m| self.mounds[*m].1 != MoundState::Plundered)
            .filter(|m| self.zone_at(self.mounds[*m].0) != 0)
            // A mound the keepers' stone shuts is left alone.
            .filter(|m| !self.keeper_sealed(*m))
            .map(|m| {
                let (mouth, state) = self.mounds[m];
                let far = mouth.distance(home);
                let fresh =
                    matches!(state, MoundState::Sealed | MoundState::Buried) && self.mouth_open(m);
                (
                    !self.raids.deferred.contains(&m),
                    if fresh { far / 4 } else { far },
                    m,
                )
            })
            .collect();
        out.sort();
        out.into_iter().map(|(_, _, m)| m).collect()
    }

    fn open_mouth(&mut self, m: usize) {
        let mouth = self.mounds[m].0;
        // The way in.
        let seals: Vec<StructureId> = self.levels[mouth.level]
            .cell(mouth.x, mouth.y)
            .map_or(Vec::new(), |c| c.structures.clone())
            .into_iter()
            .filter(|s| {
                matches!(
                    self.structure(*s).kind,
                    StructureKind::Capstone | StructureKind::BuriedEntrance
                )
            })
            .collect();
        for seal in seals {
            self.remove_structure(seal);
        }
    }

    // The expedition follows the same rooms that rob_mound strips.
    // A coffin or guard in an annex behind a false wall is outside them.
    // Unzoned practice levels have no room records or generated annexes.
    fn in_recorded_room(&self, zone: u16, pos: GridPos) -> bool {
        zone == 0
            || self
                .rooms
                .iter()
                .any(|room| room.zone == zone && room.holds(pos))
    }

    /// They got no further than the first accessible cache.
    fn partial_dig(&mut self, r: usize, m: usize) -> Raid {
        self.open_mouth(m);
        let mouth = self.mounds[m].0;
        let Some(take) = self.skim_burial(m) else {
            self.raid_trace(r, mouth, Raid::Fail);
            return Raid::Fail;
        };
        self.rivals[r].haul += take;
        self.expeditions.digs += 1;
        self.raid_trace(r, mouth, Raid::Partial);
        Raid::Partial
    }

    /// Somebody has been into the first burial of a mound and gone off with
    /// part of it. A closed burial is reckoned once and the abandoned share
    /// stays in it. Returns the whole silver taken.
    pub(crate) fn skim_burial(&mut self, m: usize) -> Option<u32> {
        let mouth = self.mounds[m].0;
        let zone = self.zone_at(mouth);
        let id = self
            .structures()
            .filter(|(_, s)| {
                !s.gone
                    && !s.hidden
                    && s.pos.level == CRYPTS
                    && self.zone_at(s.pos) == zone
                    && s.burial.is_some()
                    && self.in_recorded_room(zone, s.pos)
            })
            .min_by_key(|(_, s)| (s.pos.x - mouth.x).abs() + (s.pos.y - mouth.y).abs())
            .map(|(id, _)| id)?;
        let burial = self.structures[id.0 as usize].burial.take()?;
        let worth = self.reckoned_at(burial, self.structure(id).pos).max(2);
        let st = &mut self.structures[id.0 as usize];
        st.cache = None;
        st.state = OpenState::Open;
        st.locked = false;
        let take = (worth * raids::rules().partial_percent / 100).clamp(1, worth - 1);
        self.stock(id, loot::coins((worth - take) as i32));
        Some(take)
    }

    /// A gang opens a mound and strips its crypt. Returns the silver it
    /// came away with.
    pub(crate) fn rob_mound(&mut self, r: usize, m: usize) -> u32 {
        let mouth = self.mounds[m].0;
        let zone = self.zone_at(mouth);
        self.open_mouth(m);
        // What stood guard below. The gang may leave one of its own.
        let tier = self.mound_info.get(m).map_or(1, |i| i.tier) as u32;
        let guards: Vec<crate::actor::ActorId> = self
            .actors()
            .filter(|(id, a)| {
                a.alive
                    && *id != crate::actor::ActorId::PLAYER
                    && a.pos.level == CRYPTS
                    && self.zone_at(a.pos) == zone
                    && self.gang_of(*id).is_none()
                    && self.in_recorded_room(zone, a.pos)
            })
            .map(|(id, _)| id)
            .collect();
        let mut fell_at = None;
        if !guards.is_empty() {
            // They fight their way in: about half of what stood there
            // is put down.
            for (i, id) in guards.iter().enumerate() {
                if i % 2 == 0 {
                    self.actors[id.0 as usize].alive = false;
                }
            }
            if self.play_rng.percent(5 + 5 * tier) {
                fell_at = Some(self.actor(guards[0]).pos);
            }
        }
        // The crypt itself.
        let rooms: Vec<usize> = (0..self.rooms.len())
            .filter(|n| self.rooms[*n].level as usize == CRYPTS && self.rooms[*n].zone == zone)
            .collect();
        let mut silver = 0;
        let mut kinds = Vec::new();
        for &n in &rooms {
            let structures = self.room_structures(n);
            let cells = self.room_cells(n);
            let (s, k) = self.strip(&structures, &cells);
            silver += s;
            kinds.extend(k);
            for s in structures {
                let st = &mut self.structures[s.0 as usize];
                if st.kind == StructureKind::Door && !st.gone {
                    st.state = OpenState::Open;
                    st.locked = false;
                    st.stuck = crate::entity::Stuck::No;
                }
            }
        }
        if let Some(at) = fell_at {
            let bare = self.levels[at.level]
                .cell(at.x, at.y)
                .is_some_and(|c| c.structures.is_empty());
            let at = if bare {
                Some(at)
            } else {
                crate::field::free_beside(self, at)
            };
            if let Some(at) = at {
                self.dead_looter(at);
            }
            self.rival_loses_one(r);
        }
        self.mounds[m].1 = MoundState::Plundered;
        let (name, leader) = (self.rivals[r].name.clone(), self.rivals[r].leader.clone());
        let sign = self.gang_sign(&name, &leader);
        self.chalk(mouth, sign);
        self.fence_has(&kinds);
        let rival = &mut self.rivals[r];
        rival.haul += silver;
        rival.opened += 1;
        silver
    }

    /// Where a mound lies, as the camp would say it.
    pub(crate) fn mound_place(&self, m: usize) -> String {
        let pos = self.mounds[m].0;
        let from = self.camp.trailhead.unwrap_or(GridPos::new(SURFACE, 0, 0));
        let (dx, dy) = (pos.x - from.x, pos.y - from.y);
        crate::country::words()
            .mound
            .replace("{steps}", &dx.abs().max(dy.abs()).to_string())
            .replace("{direction}", crate::camp::compass(dx, dy))
    }

    /// A gang went below the crypts and did not come back: its gear
    /// lies in a room of the maze, and its people stand there still.
    pub(crate) fn lose_rival_in(&mut self, r: usize, n: usize) {
        self.rivals[r].lost = true;
        let members = self.rivals[r].members;
        for i in 0..members {
            let floor = self.room_floor(n);
            if floor.len() < 2 {
                break;
            }
            let at = floor[self.play_rng.below_incl(floor.len() as u32 - 1) as usize];
            // The leader's share of the gear is the best of it.
            let mut finds = vec![
                Find::plain(if i == 0 {
                    // Every captain has a taste of their own.
                    [ItemKind::Sword, ItemKind::Falchion, ItemKind::Flail][r % 3]
                } else {
                    ItemKind::Dagger
                }),
                Find::plain(ItemKind::Torch),
                Find {
                    count: self.play_rng.range(5, 30) as u32,
                    make: Some(Make::Silver),
                    ..Find::plain(ItemKind::Coins)
                },
            ];
            if i == 0 {
                finds.push(Find::plain(ItemKind::LeatherCoat));
            }
            for find in finds {
                self.put(find, ItemLocation::Ground(at));
            }
            let floor = self.room_floor(n);
            let post = floor[self.play_rng.below_incl(floor.len() as u32 - 1) as usize];
            self.spawn_actor(ActorKind::Shambler, post);
        }
        let name = self.rivals[r].name.clone();
        let leader = self.rivals[r].leader.clone();
        if let Some(at) = self.room_floor(n).first().copied() {
            let sign = self.gang_sign(&name, &leader);
            self.chalk(at, sign);
        }
        self.rooms[n].news = Some(Change::Grave(name));
    }

    /// The other gangs' own expedition, while the looter was out on
    /// theirs. Returns how many mounds were opened.
    ///
    /// `worked` are the mounds the looter was under this time. No gang
    /// goes into a dig whose digger is still about: what was left there
    /// is safe for one walk to camp and back, and after that it is
    /// anyone's.
    pub(crate) fn rivals_turn(
        &mut self,
        worked: &[usize],
        visited: &[usize],
        events: &mut Vec<Event>,
    ) -> u32 {
        self.bring_stories_home(events);
        let mut already_out = self.finish_expeditions(visited, events);
        already_out.extend(self.finish_procession(events));
        already_out.extend(self.finish_roaming_crews(events));
        already_out.extend(self.finish_regulars());
        self.reconcile_crews(events);
        if self.mounds.is_empty() {
            return 0;
        }
        let camp = &text().restock.camp;
        let say = |world: &mut World, events: &mut Vec<Event>, lines: &[String], r: usize| {
            let line = pick_line(&mut world.play_rng, lines)
                .replace("{gang}", &world.rivals[r].name)
                .replace("{leader}", &world.rivals[r].leader);
            events.push(Event::Message(crate::camp::sentence(&line)));
        };
        self.count_the_fallen();
        let first = self.rivals.is_empty();
        let live = self.rivals.iter().filter(|r| !r.lost).count() as u32;
        // After the last of the line, twice the gangs come to the town.
        let times = if self.after_is(crate::after::After::LastOfTheLine) {
            crate::story::rules().after.gangs.max(1)
        } else {
            1
        };
        let gangs = (GANGS.0 * times, GANGS.1 * times);
        // Those who came to the camp this time dig from the next.
        let settled = if first { usize::MAX } else { self.rivals.len() };
        if first {
            for _ in 0..self.play_rng.range(gangs.0 as i32, gangs.1 as i32) {
                self.new_rival();
            }
        } else {
            let wanted = if live < gangs.0 {
                gangs.0 - live
            } else {
                u32::from(live < gangs.1 && self.play_rng.percent(15))
            };
            for _ in 0..wanted {
                if let Some(r) = self.new_rival() {
                    say(self, events, &camp.new_gang, r);
                }
            }
        }
        let mut opened = 0;
        let mut attempted = worked.to_vec();
        for r in 0..self.rivals.len() {
            if self.rivals[r].lost || r >= settled || already_out.contains(&r) {
                continue;
            }
            // A gang that is short takes on a new hand when it can.
            if self.rivals[r].members < 5 && self.play_rng.percent(30) {
                self.rivals[r].members += 1;
            }
            let members = self.rivals[r].members;
            if self.resolve_plan(r, visited, events) {
                continue;
            }
            // A secret sold to the looter was sold to somebody else
            // as well: a gang goes straight for that mound.
            let sold = self.mounds_sold().into_iter().find(|m| {
                !attempted.contains(m)
                    && !self.keeper_sealed(*m)
                    && self.zone_at(self.mounds[*m].0) != 0
            });
            if sold.is_none() && !self.play_rng.percent(raids::rules().dig) {
                continue;
            }
            let Some(shown) = sold.or_else(|| {
                let targets = self.rival_targets(r);
                // A crew turns aside while the looter is there. If it
                // never comes back, the next crew can follow its lead.
                if let Some(&first) = targets.first().filter(|m| worked.contains(m)) {
                    self.raids.deferred.insert(first);
                }
                targets.into_iter().find(|m| !attempted.contains(m))
            }) else {
                continue;
            };
            attempted.push(shown);
            let mut result = if sold.is_some() {
                Raid::Full
            } else {
                self.raid_outcome()
            };
            match result {
                Raid::Fail => self.raid_trace(r, self.mounds[shown].0, result),
                Raid::Partial => result = self.partial_dig(r, shown),
                Raid::Full => {
                    self.rob_mound(r, shown);
                    self.raids.deferred.remove(&shown);
                    opened += 1;
                }
            }
            let line = self.raid_story(r, &self.mound_place(shown), result);
            self.report_raid(line.clone(), events);
            // What the camp knows, the journal knows.
            let day =
                (self.turn() / (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS)) as u32 + 1;
            self.camp.rumours.retain(|rumour| rumour.mound != shown);
            self.camp
                .rumours
                .push(Rumour::known(line, shown, RumourTier::DiggersWord, day));
            if self.rivals[r].members < members {
                say(self, events, &camp.lost_one, r);
            }
            if self.rivals[r].members < 2 {
                self.rivals[r].lost = true;
                say(self, events, &camp.broke_up, r);
            }
        }
        self.reconcile_crews(events);
        self.plan_raids(events);
        self.muster_at_camp(events);
        opened
    }

    // ---- the restock itself --------------------------------------------

    /// The looter is back in camp: the field has had its own days.
    pub(crate) fn restock(&mut self, events: &mut Vec<Event>) -> Tally {
        let mut tally = Tally::default();
        self.restocks += 1;
        let visited: Vec<usize> = self
            .rooms
            .iter()
            .enumerate()
            .filter_map(|(n, room)| (room.entered && room.level as usize == MAZE).then_some(n))
            .collect();
        // Where the looter has been digging, before the rooms forget.
        let worked: Vec<usize> = (0..self.mounds.len())
            .filter(|m| {
                let zone = self.zone_at(self.mounds[*m].0);
                zone != 0
                    && self.rooms.iter().any(|room| {
                        room.entered && room.level as usize == CRYPTS && room.zone == zone
                    })
            })
            .collect();
        for n in 0..self.rooms.len() {
            if !self.rooms[n].entered {
                continue;
            }
            // Under a keepers' seal, nothing comes back to fill it.
            let room = &self.rooms[n];
            if self.is_crypt_level(room.level as usize) && self.zone_sealed(room.zone) {
                self.rooms[n].entered = false;
                continue;
            }
            // The deep is the Wyrm's: no gang, digger or wandering dead
            // from above goes down to fill it again.
            if room.level as usize > MAZE {
                self.rooms[n].entered = false;
                continue;
            }
            if self.dead_near(n, 0) {
                // Not cleared: it keeps what it has.
                self.rooms[n].entered = false;
                continue;
            }
            let roll = self.play_rng.range(1, 100) + self.restock_modifier(n);
            let outcome = restock_table(roll);
            tally.rolled += 1;
            match self.restock_room(n, outcome) {
                None => tally.stayed += 1,
                Some(Change::Occupied) => tally.occupied += 1,
                Some(Change::Carried) => tally.carried += 1,
                Some(Change::Rivals | Change::Body) => tally.rivals += 1,
                Some(_) => tally.changed += 1,
            }
        }
        tally.risen = self.dead_spread(events);
        tally.risen += self.hands_restock(events);
        tally.risen += self.fallen_restock(events);
        tally.mounds_robbed = self.rivals_turn(&worked, &visited, events);
        tally
    }

    /// For tests and the scripted run: marks every room as one the
    /// looter has been through.
    pub fn walk_every_room(&mut self) {
        for room in &mut self.rooms {
            room.entered = true;
        }
    }

    /// For the scripted run: a restock as if the looter had just come
    /// into camp, and what it did in one line.
    pub fn restock_now(&mut self) -> (Vec<Event>, String) {
        let mut events = Vec::new();
        let t = self.restock(&mut events);
        let line =
            format!(
            "rolled {} stayed {} occupied {} carried {} rivals {} changed {} risen {} mounds {}",
            t.rolled, t.stayed, t.occupied, t.carried, t.rivals, t.changed, t.risen, t.mounds_robbed
        );
        (events, line)
    }
}

fn pick_line(rng: &mut crate::rng::Rng, lines: &[String]) -> String {
    lines[rng.below_incl(lines.len() as u32 - 1) as usize].clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::geom::Dir8;

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    /// Two rooms side by side with a wall between, and a passage along
    /// the top that the looter starts in.
    fn rooms() -> World {
        let rows: &[&str] = &[
            "####################",
            "#@.................#",
            "####.#########.#####",
            "#........##........#",
            "#........##........#",
            "#........##........#",
            "#........##........#",
            "####################",
        ];
        let mut w = World::from_rows(rows, Background::Thief, 5);
        w.no_wandering = true;
        w.record_room(1, (0, 2, 10, 6), 0, false);
        w.record_room(1, (10, 2, 10, 6), 0, false);
        w
    }

    fn messages(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" | ")
    }

    fn creatures(w: &World) -> usize {
        w.actors()
            .filter(|(id, a)| a.alive && *id != crate::actor::ActorId::PLAYER)
            .count()
    }

    #[test]
    fn restock_odds_over_many_rolls() {
        let mut rng = crate::rng::Rng::new(11);
        let rolls = 100_000;
        let count = |by: i32, rng: &mut crate::rng::Rng| {
            let mut seen = std::collections::HashMap::new();
            for _ in 0..rolls {
                *seen
                    .entry(restock_table(rng.range(1, 100) + by))
                    .or_insert(0u32) += 1;
            }
            move |o: Outcome| seen.get(&o).copied().unwrap_or(0) as f64 * 100.0 / rolls as f64
        };
        let near = |got: f64, want: f64| (got - want).abs() < 0.6;

        let plain = count(0, &mut rng);
        assert!(
            near(plain(Outcome::Stays), 60.0),
            "{}",
            plain(Outcome::Stays)
        );
        assert!(near(plain(Outcome::Occupant), 15.0));
        assert!(near(plain(Outcome::Carrier), 10.0));
        assert!(near(plain(Outcome::Rivals), 10.0));
        assert!(near(plain(Outcome::Changes), 5.0));

        // By a lair, fifteen more: less stays and far more changes.
        let lair = count(NEAR_TROUBLE, &mut rng);
        assert!(near(lair(Outcome::Stays), 45.0));
        assert!(near(lair(Outcome::Occupant), 15.0));
        assert!(near(lair(Outcome::Changes), 20.0));

        // Spiked shut, fifteen fewer: the room nearly always keeps.
        let shut = count(-SHUT_UP, &mut rng);
        assert!(near(shut(Outcome::Stays), 75.0));
        assert!(near(shut(Outcome::Carrier), 10.0));
        assert!(near(shut(Outcome::Rivals), 0.0));
        assert!(near(shut(Outcome::Changes), 0.0));
    }

    #[test]
    fn only_rooms_the_looter_cleared_are_rolled() {
        let mut w = rooms();
        // Nothing entered, nothing rolled.
        assert_eq!(w.restock(&mut Vec::new()).rolled, 0);

        // Walk down into the left room.
        w.player_mut().pos = at(4, 1);
        w.perform(Action::Move(Dir8::S));
        w.perform(Action::Move(Dir8::S));
        assert!(w.rooms[0].entered && !w.rooms[1].entered);
        w.player_mut().pos = at(1, 1);
        let tally = w.restock(&mut Vec::new());
        assert_eq!(tally.rolled, 1);
        assert!(
            !w.rooms[0].entered,
            "it is not cleared again until walked again"
        );

        // A room with something still standing in it keeps what it has.
        w.rooms[1].entered = true;
        w.spawn_actor(ActorKind::BoneWalker, at(15, 5)).unwrap();
        assert_eq!(w.restock(&mut Vec::new()).rolled, 0);
        assert_eq!(w.restocks(), 3);
    }

    #[test]
    fn what_stands_near_and_what_is_spiked_shift_the_roll() {
        let mut w = rooms();
        assert_eq!(w.restock_modifier(0), 0);
        // The dead within a dozen tiles.
        w.spawn_actor(ActorKind::BoneWalker, at(12, 4)).unwrap();
        assert_eq!(w.restock_modifier(0), NEAR_TROUBLE);
        // A spiked door takes it back off.
        let door = w.spawn_structure(StructureKind::Door, at(4, 2));
        w.structures[door.0 as usize].spiked = true;
        assert_eq!(w.restock_modifier(0), 0);
        // A lair in the same place counts like the dead do.
        let mut w = rooms();
        w.rooms[1].lair = true;
        assert_eq!(w.restock_modifier(0), NEAR_TROUBLE);
    }

    #[test]
    fn a_new_occupant_moves_in_and_is_news_once() {
        let mut w = rooms();
        w.rooms[0].entered = true;
        assert_eq!(w.restock_room(0, Outcome::Occupant), Some(Change::Occupied));
        assert!(creatures(&w) >= 1);
        assert!(w
            .actors()
            .filter(|(id, _)| *id != crate::actor::ActorId::PLAYER)
            .all(|(_, a)| w.rooms[0].holds(a.pos)));

        // Coming back into it says so, once.
        w.player_mut().pos = at(4, 2);
        let events = w.perform(Action::Move(Dir8::S));
        let said = messages(&events);
        assert!(
            text()
                .restock
                .news
                .occupied
                .iter()
                .any(|l| said.contains(l)),
            "{said}"
        );
        assert!(w.rooms[0].news.is_none() && w.rooms[0].entered);
    }

    #[test]
    fn a_carrier_brings_goods_from_elsewhere() {
        let mut w = rooms();
        let before = w.items.len();
        assert_eq!(w.restock_room(1, Outcome::Carrier), Some(Change::Carried));
        assert!(creatures(&w) >= 1);
        let brought: Vec<_> = (before..w.items.len())
            .filter_map(|i| match w.items[i].location {
                ItemLocation::Ground(pos) => Some(pos),
                _ => None,
            })
            .collect();
        assert!(!brought.is_empty() && brought.len() <= 2);
        assert!(brought.iter().all(|p| w.rooms[1].holds(*p)));
    }

    #[test]
    fn rivals_take_what_was_left_and_chalk_the_wall() {
        let mut w = rooms();
        w.new_rival();
        let chest = w.spawn_structure(StructureKind::Chest, at(3, 4));
        w.stock(chest, vec![Find::plain(ItemKind::Dagger)]);
        let tomb = w.spawn_structure(StructureKind::Sarcophagus, at(6, 5));
        w.bury(tomb, Burial::new(Rank::Warrior, 2, TombState::SealedDry));
        w.put(Find::plain(ItemKind::Torch), ItemLocation::Ground(at(5, 5)));
        let outside = w
            .put(
                Find::plain(ItemKind::Torch),
                ItemLocation::Ground(at(15, 5)),
            )
            .unwrap();

        let change = w.restock_room(0, Outcome::Rivals);
        assert!(matches!(change, Some(Change::Rivals | Change::Body)));
        let c = w.structure(chest).container.unwrap();
        assert!(w.container(c).is_empty());
        assert_eq!(w.structure(chest).state, OpenState::Open);
        assert!(w.structure(tomb).burial.is_none());
        assert!(w.item_ids_at(at(5, 5)).is_empty());
        assert_eq!(w.item(outside).location, ItemLocation::Ground(at(15, 5)));
        let mark = w.marks().iter().find(|m| m.chalk).expect("a mark");
        assert!(w.rooms[0].holds(mark.pos) && !mark.text.is_empty());
        assert!(mark.text.chars().count() <= crate::travel::NOTE_LENGTH);
        // The gang has the worth of it, and the fence a dagger already.
        assert!(w.rivals[0].haul >= 40);
        assert!(w.camp.sold.contains(&(ItemKind::Dagger, 1)));
        if change == Some(Change::Body) {
            assert!(w
                .structures()
                .any(|(_, s)| s.kind == StructureKind::DeadLooter));
        }
    }

    #[test]
    fn one_rival_in_four_does_not_leave() {
        let mut bodies = 0;
        for seed in 0..200 {
            let mut w = rooms();
            w.play_rng = crate::rng::Rng::new(seed);
            w.new_rival();
            let members = w.rivals[0].members;
            if w.restock_room(0, Outcome::Rivals) == Some(Change::Body) {
                bodies += 1;
                assert_eq!(w.rivals[0].members, members - 1);
                let body = w
                    .structures()
                    .find(|(_, s)| s.kind == StructureKind::DeadLooter)
                    .map(|(_, s)| s.container.unwrap())
                    .unwrap();
                assert!(w.container(body).items().len() >= 2);
            }
        }
        assert!((30..=70).contains(&bodies), "{bodies}");
    }

    #[test]
    fn a_room_falls_in_floods_or_is_broken_into() {
        let (mut fallen, mut flooded, mut broken) = (0, 0, 0);
        for seed in 0..60 {
            let mut w = rooms();
            w.play_rng = crate::rng::Rng::new(seed);
            match w.restock_room(0, Outcome::Changes) {
                Some(Change::Fallen) => {
                    fallen += 1;
                    let heaps = w
                        .structures()
                        .filter(|(_, s)| s.kind == StructureKind::Rubble)
                        .count();
                    assert!((1..=10).contains(&heaps), "{heaps}");
                }
                Some(Change::Flooded) => {
                    flooded += 1;
                    assert_eq!(w.levels[1].tile(4, 4), Tile::Water { deep: false });
                    assert_eq!(w.levels[1].tile(14, 4), Tile::StoneFloor { variant: 0 });
                    // The way in is not under water.
                    assert_ne!(w.levels[1].tile(4, 1), Tile::Water { deep: false });
                }
                Some(Change::Broken) => {
                    broken += 1;
                    // The wall between the rooms is two thick and is
                    // through, or the one to the passage is.
                    let through = (3..7)
                        .any(|y| w.is_passable(at(9, y)) && w.is_passable(at(10, y)))
                        || (1..9).any(|x| x != 4 && w.is_passable(at(x, 2)));
                    assert!(through);
                }
                other => panic!("{other:?}"),
            }
        }
        assert!(
            fallen > 5 && flooded > 5 && broken > 5,
            "{fallen} {flooded} {broken}"
        );
    }

    #[test]
    fn quiet_tombs_wake_deepest_first() {
        let mut w = rooms();
        let shallow = w.spawn_structure(StructureKind::Sarcophagus, at(3, 4));
        w.bury(shallow, Burial::new(Rank::Warrior, 1, TombState::SealedDry));
        let deep = w.spawn_structure(StructureKind::Sarcophagus, at(15, 4));
        w.bury(deep, Burial::new(Rank::Warrior, 4, TombState::SealedDry));
        // One of the two wakes at the least, and the deep one before
        // the shallow.
        let mut risen = w.dead_spread(&mut Vec::new());
        assert!(risen >= 1);
        let by = |w: &World, tomb: StructureId| {
            let pos = w.structure(tomb).pos;
            w.actors()
                .any(|(id, a)| id != crate::actor::ActorId::PLAYER && a.pos.distance(pos) <= 1)
        };
        assert!(by(&w, deep));
        // What is guarded already is not woken twice.
        for _ in 0..5 {
            risen += w.dead_spread(&mut Vec::new());
        }
        assert_eq!(risen, 2);
        assert!(by(&w, shallow));
        assert_eq!(creatures(&w), 2);
    }

    fn field() -> World {
        let mut w = crate::field::roll_field_for_test(7);
        w.no_wandering = true;
        w
    }

    #[test]
    fn a_field_keeps_its_rooms_on_record() {
        let w = field();
        let crypt = w
            .rooms()
            .iter()
            .filter(|r| r.level as usize == CRYPTS)
            .count();
        let maze = w
            .rooms()
            .iter()
            .filter(|r| r.level as usize == MAZE)
            .count();
        assert!(crypt >= w.mounds().len() / 2, "{crypt}");
        assert!(maze >= 300, "{maze}");
        assert!(w.rooms().iter().any(|r| r.lair));
        // Every room lies in the place its zone says.
        for room in w.rooms() {
            let (x, y, wd, h) = room.rect;
            assert!(wd > 0 && h > 0);
            let inside = (y..y + h)
                .flat_map(|cy| (x..x + wd).map(move |cx| (cx, cy)))
                .any(|(cx, cy)| w.levels[room.level as usize].zone(cx, cy) == room.zone);
            assert!(inside);
        }
    }

    #[test]
    fn a_gang_leaves_an_opened_mound_behind() {
        let mut w = field();
        let r = w.new_rival().unwrap();
        let target = w.rival_targets(r)[0];
        let (mouth, was) = w.mounds()[target];
        assert_ne!(was, MoundState::Plundered);
        let zone = w.zone_at(mouth);
        let holds = |w: &World| -> usize {
            w.structures()
                .filter(|(_, s)| !s.gone && s.pos.level == CRYPTS && w.zone_at(s.pos) == zone)
                .filter(|(_, s)| {
                    s.burial.is_some() || s.container.is_some_and(|c| !w.container(c).is_empty())
                })
                .filter(|(_, s)| s.kind != StructureKind::DeadLooter && !s.hidden)
                .count()
        };
        assert!(holds(&w) > 0, "the crypt had something in it");

        let silver = w.rob_mound(r, target);
        assert_eq!(w.mounds()[target].1, MoundState::Plundered);
        assert!(w.mouth_open(target));
        assert_eq!(holds(&w), 0, "nothing is left that was worth carrying");
        assert!(silver > 0 && w.rivals()[r].haul == silver && w.rivals()[r].opened == 1);
        let mark = w
            .marks()
            .iter()
            .find(|m| m.pos == mouth)
            .expect("their mark");
        assert!(mark.chalk && !mark.text.is_empty());
        // It is not gone to twice.
        assert!(!w.rival_targets(r).contains(&target));
    }

    #[test]
    fn an_unseen_side_burial_stays_quiet_on_a_camp_visit() {
        let mut w = rooms();
        let pos = at(17, 1);
        w.levels[CRYPTS].set_zone(pos.x, pos.y, 1);
        assert!(!w.levels[CRYPTS].is_remembered(pos.x, pos.y));
        let id = w.spawn_structure(StructureKind::Sarcophagus, pos);
        w.bury(id, Burial::new(Rank::Freeholder, 1, TombState::SealedDry));
        assert_eq!(w.dead_spread(&mut Vec::new()), 0);
        w.levels[CRYPTS].remember_at(pos.x, pos.y);
        assert_eq!(w.dead_spread(&mut Vec::new()), 1);
    }

    #[test]
    fn a_crew_cannot_strip_a_sealed_chamber_or_its_wall_caches() {
        let mut w = field();
        let r = w.new_rival().unwrap();
        let (id, st) = w
            .structures()
            .find(|(_, s)| {
                s.pos.level == CRYPTS
                    && s.kind == StructureKind::Sarcophagus
                    && s.burial.is_some()
                    && !w.rooms().iter().any(|room| room.holds(s.pos))
            })
            .expect("a sealed chamber");
        let zone = w.zone_at(st.pos);
        let m = w
            .mounds()
            .iter()
            .position(|(p, _)| w.zone_at(*p) == zone)
            .unwrap();
        let original = st.burial;
        // Even when every accessible grave is empty, the gang must not
        // reach through the false wall for the last coffin in this zone.
        let others: Vec<_> = w
            .structures()
            .filter(|(other, s)| *other != id && s.pos.level == CRYPTS && w.zone_at(s.pos) == zone)
            .map(|(id, _)| id)
            .collect();
        for other in others {
            w.structures[other.0 as usize].burial = None;
        }
        assert_eq!(w.partial_dig(r, m), Raid::Fail);
        w.rob_mound(r, m);
        assert_eq!(w.structure(id).burial, original);

        let (cache, st) = w
            .structures()
            .find(|(id, s)| s.pos.level == CRYPTS && s.hidden && w.is_wall_cache(*id))
            .expect("a hidden wall cache");
        let stash = st.container.unwrap();
        let finds = w.container(stash).items();
        assert!(!finds.is_empty());
        let (silver, _) = w.strip(&[cache], &[]);
        assert_eq!(silver, 0);
        assert_eq!(w.container(stash).items(), finds);
    }

    #[test]
    fn a_partial_dig_takes_one_share_and_leaves_the_other_in_the_crypt() {
        let mut w = field();
        let r = w.new_rival().unwrap();
        let target = w
            .rival_targets(r)
            .into_iter()
            .find(|m| {
                let zone = w.zone_at(w.mounds[*m].0);
                w.structures().any(|(_, s)| {
                    !s.gone
                        && !s.hidden
                        && s.pos.level == CRYPTS
                        && w.zone_at(s.pos) == zone
                        && s.burial.is_some()
                })
            })
            .unwrap();
        let mouth = w.mounds[target].0;
        let zone = w.zone_at(mouth);
        let count = |w: &World| {
            w.structures()
                .filter(|(_, s)| {
                    s.pos.level == CRYPTS && w.zone_at(s.pos) == zone && s.burial.is_some()
                })
                .count()
        };
        let before = count(&w);
        let start = w.items.len();
        assert_eq!(w.partial_dig(r, target), Raid::Partial);
        assert_eq!(count(&w), before - 1);
        assert!(w.mouth_open(target));
        assert_ne!(w.mounds[target].1, MoundState::Plundered);
        assert!(w.rivals[r].haul > 0);
        let finds = &w.items[start..];
        assert!(finds.iter().any(|i| i.kind == ItemKind::Coins));
        assert!(finds
            .iter()
            .any(|i| i.kind == ItemKind::Torch && i.location == ItemLocation::Ground(mouth)));
    }

    #[test]
    fn a_gang_goes_first_to_a_mound_someone_else_opened() {
        let mut w = field();
        let r = w.new_rival().unwrap();
        let home = w.mounds()[w.rivals()[r].home].0;
        // A sealed mound a fair way from the gang's own digging.
        let far = (0..w.mounds().len())
            .filter(|m| w.mounds()[*m].1 == MoundState::Sealed && w.zone_at(w.mounds()[*m].0) != 0)
            .filter(|m| (40..120).contains(&w.mounds()[*m].0.distance(home)))
            .min_by_key(|m| w.mounds()[*m].0.distance(home))
            .expect("a sealed mound");
        let place = |w: &World| w.rival_targets(r).iter().position(|m| *m == far).unwrap();
        let before = place(&w);
        assert!(before > 0);
        // The looter breaks its capstone and goes home for the night.
        let mouth = w.mounds()[far].0;
        let seal = w
            .structures()
            .find(|(_, s)| s.pos == mouth && s.kind == StructureKind::Capstone)
            .map(|(id, _)| id)
            .unwrap();
        w.remove_structure(seal);
        assert!(place(&w) < before, "{} {before}", place(&w));
    }

    #[test]
    fn the_gangs_dig_while_the_looter_is_away() {
        let plundered = |w: &World| {
            w.mounds()
                .iter()
                .filter(|(_, s)| *s == MoundState::Plundered)
                .count()
        };
        // One run of twenty trips says little: by its dice it comes to
        // anything from two mounds to fourteen. So eight of them.
        const RUNS: u32 = 8;
        let mut all = 0;
        let mut told = None;
        for dice in 0..RUNS {
            let mut w = field();
            w.play_rng = crate::rng::Rng::new(dice as u64);
            let before = plundered(&w);
            let mut events = Vec::new();
            let mut robbed = w.restock(&mut events).mounds_robbed;
            let gangs = w.rivals().len() as u32;
            assert!((GANGS.0..=GANGS.1).contains(&gangs));
            // No gang opens more than one mound while the looter is away,
            // and not every gang digs every time: about one mound for every
            // two of the looter's expeditions.
            assert!(robbed <= gangs);
            for _ in 1..20 {
                let tally = w.restock(&mut events);
                let live = w.rivals().iter().filter(|r| !r.lost).count() as u32;
                assert!(
                    tally.mounds_robbed <= live.max(GANGS.1),
                    "{}",
                    tally.mounds_robbed
                );
                robbed += tally.mounds_robbed;
            }
            assert_eq!(plundered(&w), before + robbed as usize);
            all += robbed;
            told = Some((w, events));
        }
        assert!(
            (6 * RUNS..=35 * RUNS).contains(&all),
            "{all} mounds in {RUNS} runs of twenty trips"
        );
        let (mut w, events) = told.unwrap();
        let said = messages(&events);
        assert!(w.rivals().iter().any(|r| said.contains(&r.name)), "{said}");
        // The journal has it, and it is so.
        assert!(w
            .camp
            .rumours
            .iter()
            .any(|r| r.truth && w.mounds()[r.mound].1 == MoundState::Plundered));
        // Ten more restocks: the field never has fewer gangs than two
        // for long, nor more than four.
        let mut enough = 0;
        for _ in 0..10 {
            w.restock(&mut Vec::new());
            let live = w.rivals().iter().filter(|r| !r.lost).count() as u32;
            assert!(live <= GANGS.1, "{live}");
            enough += u32::from(live >= GANGS.0);
        }
        assert!(enough >= 8, "{enough}");
        assert!(w.rivals().iter().all(|r| r.lost || r.members >= 2));
    }

    #[test]
    fn no_gang_goes_into_a_dig_whose_digger_is_still_about() {
        let mut w = field();
        let r = w.new_rival().unwrap();
        // The mound the gang would go for first: the looter is under it.
        let target = w.rival_targets(r)[0];
        let zone = w.zone_at(w.mounds()[target].0);
        let room = (0..w.rooms.len())
            .find(|n| w.rooms[*n].level as usize == CRYPTS && w.rooms[*n].zone == zone)
            .expect("a crypt under the mound");
        for _ in 0..30 {
            w.rooms[room].entered = true;
            w.restock(&mut Vec::new());
            assert_ne!(w.mounds()[target].1, MoundState::Plundered);
        }
        // Left alone, it goes the way of the rest.
        let mut trips = 0;
        while w.mounds()[target].1 != MoundState::Plundered && trips < 60 {
            w.restock(&mut Vec::new());
            trips += 1;
        }
        assert_eq!(w.mounds()[target].1, MoundState::Plundered, "{trips}");
    }

    #[test]
    fn a_gang_that_goes_too_deep_leaves_its_gear_and_stands_again() {
        let mut w = field();
        let r = w.new_rival().unwrap();
        let members = w.rivals()[r].members as usize;
        let before = creatures(&w);
        let n = *w.raid_rooms().first().expect("a room in the maze");
        w.lose_rival_in(r, n);
        assert!(w.rivals()[r].lost);
        assert_eq!(creatures(&w), before + members);
        let room = w.rooms()[n].clone();
        assert_eq!(room.level as usize, MAZE);
        assert_eq!(room.news, Some(Change::Grave(w.rivals()[r].name.clone())));
        let gear: Vec<ItemKind> = w
            .items
            .iter()
            .filter(|i| matches!(i.location, ItemLocation::Ground(p) if room.holds(p)))
            .map(|i| i.kind)
            .collect();
        assert!(gear.contains(&ItemKind::Sword));
        assert!(gear.iter().filter(|k| **k == ItemKind::Torch).count() >= members);
        assert!(gear.contains(&ItemKind::Coins));
    }

    #[test]
    fn a_gang_of_the_camp_is_met_in_the_field_by_name_and_can_be_ended_there() {
        let mut w = rooms();
        let r = w.new_rival().unwrap();
        let g = w.spawn_gang(at(14, 4), 3).expect("room for a gang");
        assert_eq!(w.gangs()[g].name, w.rivals()[r].name);
        assert_eq!(w.gangs()[g].leader_name, w.rivals()[r].leader);
        // A second gang is somebody else.
        let other = w.spawn_gang(at(4, 4), 3).expect("room for another");
        assert_ne!(w.gangs()[other].name, w.rivals()[r].name);
        // The first is cut down to the last of them.
        for m in w.gangs()[g].members.clone() {
            w.actors[m.0 as usize].alive = false;
        }
        w.count_the_fallen();
        assert!(w.rivals()[r].lost);
    }

    #[test]
    fn what_the_gangs_sold_the_fence_pays_less_for() {
        let mut w = rooms();
        w.fence_has(&[ItemKind::Dagger, ItemKind::Dagger, ItemKind::Torch]);
        assert!(w.camp.sold.contains(&(ItemKind::Dagger, 2)));
        assert!(w.camp.sold.contains(&(ItemKind::Torch, 1)));
    }
}
