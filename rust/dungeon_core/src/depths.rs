//! The deep (part 13e): a fourth level under the farthest districts of
//! the deep field's maze, where the last tomb is.
//!
//! - It is cut on the maze's own grid, so its stair up stands on the same
//!   tile as the stair down in the maze. From the stair it runs away in a
//!   block 120 tiles by 80: a cave at the foot of the stair, three
//!   districts of the fifth tier one after another, and at the far end
//!   the final socket with the last tomb (`data/tombs/last_tomb.ron`).
//! - The stair down is under a black slab until "the way down" opens the
//!   third act; then the slab splits and the deep can be walked into.
//! - Numbers in `data/depths.ron`, words in `data/text/depths.ron`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::actor::ActorKind;
use crate::entity::{Dressing, OpenState, StructureId, StructureKind};
use crate::field::{self, Site};
use crate::geom::GridPos;
use crate::loot::{Burial, Rank, TombState};
use crate::maze::MAZE;
use crate::rng::Rng;
use crate::tile::{Tile, WallPiece};
use crate::tomb::{SocketPlan, SocketSize};
use crate::world::{Event, World};

/// The zone of the cave at the foot of the stair; the districts follow
/// it, and the hall comes last.
pub const ARRIVAL_ZONE: u16 = 1;

/// One district of the deep, as `data/depths.ron` has it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DistrictRow {
    pub key: String,
    pub rooms: (u32, u32),
    /// Kinds of the dead and how many of each, at the least and most.
    pub roster: Vec<(ActorKind, u32, u32)>,
    pub coffins: (u32, u32),
    /// Standing water in its rooms.
    pub pools: bool,
}

/// The numbers of `data/depths.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DepthsRules {
    pub size: (i32, i32),
    pub tier: u8,
    pub room_size: ((i32, i32), (i32, i32)),
    pub districts: Vec<DistrictRow>,
    pub coffin_ranks: Vec<Rank>,
    pub mailed: Vec<ActorKind>,
    pub wyrm: crate::wyrm::WyrmRules,
    pub princess_hits: u32,
    pub ways: crate::ways::WaysRules,
    pub steal: crate::steal::StealRules,
    pub end: crate::gathering::EndRules,
}

/// A place of the deep in words.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub name: String,
    pub line: String,
}

/// The words of `data/text/depths.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DepthsText {
    pub arrival: Place,
    pub districts: HashMap<String, Place>,
    /// What the Wyrm lies on, and the old shaft over it, fallen in.
    pub hoard_examine: String,
    pub shaft_examine: String,
    /// A rope tied to the shaft of a deep cut before it was filled.
    pub shaft_blind: String,
    pub seal_name: String,
    pub seal_examine: String,
    pub seal_open_examine: String,
    pub seal_shut: String,
    pub seal_breaks: String,
    pub wyrm: crate::wyrm::WyrmText,
    pub princess: crate::wyrm::PrincessText,
    pub ways: crate::ways::WaysText,
    pub steal: crate::steal::StealText,
    pub end: crate::gathering::EndText,
}

impl DepthsText {
    fn fill(&mut self) {
        let fix = |s: &mut String| *s = crate::text::fill(s);
        for p in self
            .districts
            .values_mut()
            .chain(std::iter::once(&mut self.arrival))
        {
            fix(&mut p.name);
            fix(&mut p.line);
        }
        fix(&mut self.hoard_examine);
        fix(&mut self.shaft_examine);
        fix(&mut self.shaft_blind);
        fix(&mut self.seal_examine);
        fix(&mut self.seal_open_examine);
        fix(&mut self.seal_shut);
        fix(&mut self.seal_breaks);
        self.wyrm.fill();
        self.princess.fill();
        self.ways.fill();
        self.steal.fill();
        self.end.fill();
    }
}

pub fn parse(rules: &str, words: &str) -> Result<(DepthsRules, DepthsText), String> {
    let at = |file: &str, e: ron::error::SpannedError| {
        format!(
            "{file}, line {}, column {}: {}",
            e.span.start.line, e.span.start.col, e.code
        )
    };
    let r: DepthsRules = ron::from_str(rules).map_err(|e| at("data/depths.ron", e))?;
    let t: DepthsText = ron::from_str(words).map_err(|e| at("data/text/depths.ron", e))?;
    if r.size.0 < 100 || r.size.1 < 50 {
        return Err("data/depths.ron: the deep is at least 100 by 50 tiles".into());
    }
    if r.districts.len() != 3 {
        return Err("data/depths.ron: the deep has three districts".into());
    }
    if r.coffin_ranks.is_empty() {
        return Err("data/depths.ron: the deep's burials need a rank".into());
    }
    for d in &r.districts {
        if d.rooms.0 == 0 || d.rooms.1 < d.rooms.0 {
            return Err(format!("data/depths.ron: {} has no rooms", d.key));
        }
        if !t.districts.contains_key(&d.key) {
            return Err(format!("data/text/depths.ron: no words for {}", d.key));
        }
    }
    Ok((r, t))
}

static DEPTHS: OnceLock<(DepthsRules, DepthsText)> = OnceLock::new();

fn depths_data() -> &'static (DepthsRules, DepthsText) {
    DEPTHS.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let from_disk = cfg!(debug_assertions) && root.join("depths.ron").exists();
        let read = |name: &str, built_in: &str| {
            if from_disk {
                std::fs::read_to_string(root.join(name)).unwrap_or_else(|_| built_in.to_string())
            } else {
                built_in.to_string()
            }
        };
        let rules = read("depths.ron", include_str!("../../../data/depths.ron"));
        let words = read(
            "text/depths.ron",
            include_str!("../../../data/text/depths.ron"),
        );
        let (r, mut t) =
            parse(&rules, &words).unwrap_or_else(|e| panic!("The game's data does not load. {e}"));
        t.fill();
        (r, t)
    })
}

pub fn rules() -> &'static DepthsRules {
    &depths_data().0
}

pub fn words() -> &'static DepthsText {
    &depths_data().1
}

/// What the looter was told once, kept in `Depths.visited` above any
/// zone: what the last marked pillar means, and each line of the Wyrm
/// heard asleep.
pub(crate) const ROOF_TOLD: u16 = 0x100;
pub(crate) const HEARD_TOLD: u16 = 0x101;

/// The deep of a field, as it was cut.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Depths {
    pub level: u8,
    /// The stair down in the maze, and the slab over it.
    pub stair: GridPos,
    pub seal: StructureId,
    /// The block it is cut in: left, top, width, height.
    pub area: (i32, i32, i32, i32),
    /// Its districts by key, in order from the stair.
    pub districts: Vec<String>,
    /// The final socket: left, top, width, height.
    pub hall: (i32, i32, i32, i32),
    /// The zones the looter has set foot in, and above any zone the
    /// other things of the deep that are said once (`ROOF_TOLD`,
    /// `HEARD_TOLD`).
    pub visited: Vec<u16>,
    /// The Wyrm in its hall and the one it holds.
    pub wyrm: crate::wyrm::WyrmState,
    /// Who came to the end.
    pub end: crate::gathering::Gathering,
}

impl Depths {
    pub fn hall_zone(&self) -> u16 {
        ARRIVAL_ZONE + self.districts.len() as u16 + 1
    }
}

/// The deep's grid, along the way from the stair: `u` across the block
/// away from the stair, `v` down it.
struct Frame {
    level: usize,
    stair: (i32, i32),
    dir: i32,
    top: i32,
}

impl Frame {
    /// The stair stands this far into the block.
    const STAIR_U: i32 = 6;

    fn at(&self, u: i32, v: i32) -> GridPos {
        GridPos::new(
            self.level,
            self.stair.0 + self.dir * (u - Self::STAIR_U),
            self.top + v,
        )
    }

    /// A rectangle given in the block's grid, on the level.
    fn rect(&self, u: i32, v: i32, w: i32, h: i32) -> (i32, i32, i32, i32) {
        let a = self.at(u, v);
        let b = self.at(u + w - 1, v + h - 1);
        (a.x.min(b.x), a.y, w, h)
    }
}

impl World {
    pub fn depths(&self) -> Option<&Depths> {
        self.depths.as_ref()
    }

    /// Marks something of the deep as told. True the first time.
    pub(crate) fn tell_once(&mut self, what: u16) -> bool {
        self.depths.as_mut().is_some_and(|d| {
            let first = !d.visited.contains(&what);
            if first {
                d.visited.push(what);
            }
            first
        })
    }

    /// The level of the deep, where the field has one.
    pub fn deep_level(&self) -> Option<usize> {
        self.depths.as_ref().map(|d| d.level as usize)
    }

    /// Cuts the deep under a deep field, on a stream of its own, before
    /// the tombs are laid (the last tomb is one of them) and before the
    /// camp is pitched.
    pub(crate) fn found_depths(&mut self) {
        if self.depths.is_some() || self.levels.len() <= MAZE || self.districts.is_empty() {
            return;
        }
        let r = rules();
        let Some(stair) = self.choose_deep_stair() else {
            return;
        };
        let (w, h) = (self.levels[MAZE].width, self.levels[MAZE].height);
        let (bw, bh) = r.size;
        if w < bw + 4 || h < bh + 4 {
            return;
        }
        let east = stair.x - Frame::STAIR_U >= 1 && stair.x - Frame::STAIR_U + bw < w - 1;
        let frame = Frame {
            level: self.levels.len(),
            stair: (stair.x, stair.y),
            dir: if east { 1 } else { -1 },
            top: (stair.y - bh / 2).clamp(1, h - bh - 1),
        };
        self.levels.push(crate::map::Level::new(w, h));
        self.alarm_x100.push(0);
        let level = frame.level;
        let mut rng = self.rng.clone();
        let sv = stair.y - frame.top;

        // The cave at the foot of the stair.
        let cave = (1, (sv - 4).max(1), 11, 9);
        let cave_v = cave.1.min(bh - 1 - cave.3);
        self.dig_room(
            &frame,
            (cave.0, cave_v, cave.2, cave.3),
            ARRIVAL_ZONE,
            &mut rng,
        );
        let up = frame.at(Frame::STAIR_U, sv);
        self.dig(&frame, Frame::STAIR_U, sv, ARRIVAL_ZONE);
        self.levels[level].set_tile(up.x, up.y, Tile::StairsUp);

        // Three districts, one after another away from the stair.
        let band = 22;
        let mut keys = Vec::new();
        let mut last = (Frame::STAIR_U, sv);
        let mut district_rooms = Vec::new();
        for (k, row) in r.districts.iter().enumerate() {
            let zone = ARRIVAL_ZONE + 1 + k as u16;
            let u0 = 14 + band * k as i32;
            let mut rooms: Vec<(i32, i32, i32, i32)> = Vec::new();
            let want = rng.range(row.rooms.0 as i32, row.rooms.1 as i32) as usize;
            for _ in 0..200 {
                if rooms.len() >= want {
                    break;
                }
                let rw = rng.range(r.room_size.0 .0, r.room_size.0 .1);
                let rh = rng.range(r.room_size.1 .0, r.room_size.1 .1);
                let u = rng.range(u0, u0 + band - 2 - rw);
                let v = rng.range(2, bh - 2 - rh);
                let clear = rooms.iter().all(|o| {
                    u + rw + 2 <= o.0
                        || o.0 + o.2 + 2 <= u
                        || v + rh + 2 <= o.1
                        || o.1 + o.3 + 2 <= v
                });
                if clear {
                    rooms.push((u, v, rw, rh));
                }
            }
            rooms.sort_by_key(|o| (o.1, o.0));
            for room in &rooms {
                self.dig_room(&frame, *room, zone, &mut rng);
                let (x, y, rw, rh) = frame.rect(room.0, room.1, room.2, room.3);
                self.record_room(level, (x - 1, y - 1, rw + 2, rh + 2), zone, false);
            }
            // Its rooms joined one to the next, and the nearest of them to
            // what came before.
            let centre = |o: &(i32, i32, i32, i32)| (o.0 + o.2 / 2, o.1 + o.3 / 2);
            for pair in rooms.windows(2) {
                self.dig_path(&frame, centre(&pair[0]), centre(&pair[1]), zone);
            }
            if let Some(near) = rooms
                .iter()
                .min_by_key(|o| (centre(o).0 - last.0).abs() + (centre(o).1 - last.1).abs())
            {
                self.dig_path(&frame, last, centre(near), zone);
            }
            if let Some(far) = rooms.iter().max_by_key(|o| (o.0 + o.2, o.1)) {
                last = centre(far);
            }
            keys.push(row.key.clone());
            district_rooms.push(rooms);
        }

        // The last hall at the far end, its way in turned toward the
        // stair.
        let stamp = SocketPlan::stamp_for(SocketSize::Final, Some("last_tomb"));
        let want = (-frame.dir, 0);
        let Some(grid) = (0..4u8)
            .map(|t| stamp.grid().transformed(t, false))
            .find(|g| g.exits().first().is_some_and(|e| e.facing == want))
        else {
            return;
        };
        let hall_zone = ARRIVAL_ZONE + keys.len() as u16 + 1;
        let hall_u = band * 3 + 16;
        let hall_v = ((bh - grid.h) / 2).max(1);
        let hall = frame.rect(hall_u, hall_v, grid.w, grid.h);
        let mut taken = vec![0u16; (w * h) as usize];
        let (_, openings) = field::carve(
            self,
            &mut taken,
            Site {
                level,
                zone: hall_zone,
            },
            &stamp,
            &grid,
            hall.0,
            hall.1,
            false,
        );
        if let Some(socket) = self.tombs.sockets.last_mut() {
            socket.tier = r.tier;
        }
        // Its way in opened, and the way to it from the last district.
        if let Some(door) = openings.first() {
            for (x, y) in &door.tiles {
                self.levels[level].set_tile(*x, *y, Tile::StoneFloor { variant: 0 });
            }
            let (x, y) = door.tiles[door.tiles.len() / 2];
            let outside = (x + door.facing.0 * 2, y + door.facing.1 * 2);
            let u = (outside.0 - frame.stair.0) * frame.dir + Frame::STAIR_U;
            let v = outside.1 - frame.top;
            self.dig_path(&frame, last, (u, v), hall_zone - 1);
            let (ox, oy) = (x + door.facing.0, y + door.facing.1);
            self.levels[level].set_tile(ox, oy, Tile::EarthFloor);
            self.levels[level].set_zone(ox, oy, hall_zone - 1);
        }

        // What the districts hold.
        for (k, row) in r.districts.iter().enumerate() {
            let zone = ARRIVAL_ZONE + 1 + k as u16;
            let floor: Vec<GridPos> = district_rooms[k]
                .iter()
                .flat_map(|o| {
                    let (x, y, rw, rh) = frame.rect(o.0, o.1, o.2, o.3);
                    (y + 1..y + rh - 1)
                        .flat_map(move |py| (x + 1..x + rw - 1).map(move |px| (px, py)))
                })
                .map(|(x, y)| GridPos::new(level, x, y))
                .filter(|p| self.levels[level].tile(p.x, p.y).is_walkable())
                .collect();
            if floor.is_empty() {
                continue;
            }
            if row.pools {
                for _ in 0..floor.len() / 6 {
                    let p = floor[rng.below_incl(floor.len() as u32 - 1) as usize];
                    self.levels[level].set_tile(p.x, p.y, Tile::Water { deep: false });
                }
            }
            let free = |w: &World, p: GridPos| {
                w.levels[level].tile(p.x, p.y).is_walkable()
                    && w.levels[level]
                        .cell(p.x, p.y)
                        .is_some_and(|c| c.structures.is_empty())
                    && w.actor_at(p).is_none()
            };
            let coffins = rng.range(row.coffins.0 as i32, row.coffins.1 as i32);
            for _ in 0..coffins {
                let p = floor[rng.below_incl(floor.len() as u32 - 1) as usize];
                if !free(self, p) {
                    continue;
                }
                let rank = r.coffin_ranks[rng.below_incl(r.coffin_ranks.len() as u32 - 1) as usize];
                let id = self.spawn_structure(StructureKind::Sarcophagus, p);
                self.bury(id, Burial::new(rank, r.tier, TombState::SealedDry));
            }
            for _ in 0..floor.len() / 12 {
                let p = floor[rng.below_incl(floor.len() as u32 - 1) as usize];
                if free(self, p) {
                    self.spawn_structure(StructureKind::Dressing(Dressing::Bones), p);
                }
            }
            for (kind, lo, hi) in &row.roster {
                let n = rng.range(*lo as i32, *hi as i32);
                for _ in 0..n {
                    for _ in 0..8 {
                        let p = floor[rng.below_incl(floor.len() as u32 - 1) as usize];
                        if !self.is_passable(p) || self.actor_at(p).is_some() {
                            continue;
                        }
                        if let Some(id) = self.spawn_actor(*kind, p) {
                            if r.mailed.contains(kind) {
                                self.actors[id.0 as usize].extra_hits = crate::lord::MAIL_HITS;
                            }
                        }
                        break;
                    }
                }
            }
            let _ = zone;
        }

        // Rock round every way that was cut, and the walls dressed.
        let mut walls = Vec::new();
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                if self.levels[level].tile(x, y) != Tile::Void {
                    continue;
                }
                let by_open = crate::geom::Dir8::ALL.into_iter().any(|d| {
                    let (dx, dy) = d.delta();
                    let t = self.levels[level].tile(x + dx, y + dy);
                    t.is_walkable() || matches!(t, Tile::Water { .. })
                });
                if by_open {
                    walls.push((x, y));
                }
            }
        }
        for (x, y) in walls {
            self.levels[level].set_tile(x, y, Tile::Wall(WallPiece::Horizontal(0)));
        }
        field::dress_walls(self, level);

        // The stair down in the maze, under its slab.
        self.levels[MAZE].set_tile(stair.x, stair.y, Tile::StairsDown);
        let seal = self.spawn_structure(StructureKind::DeepSeal, stair);
        let (bx, by) = (frame.at(0, 0).x.min(frame.at(bw - 1, 0).x), frame.top);
        self.depths = Some(Depths {
            level: level as u8,
            stair,
            seal,
            area: (bx, by, bw, bh),
            districts: keys,
            hall,
            visited: Vec::new(),
            wyrm: crate::wyrm::WyrmState::default(),
            end: crate::gathering::Gathering::default(),
        });
        self.rng = rng;
    }

    /// The tile of the maze the stair down is cut in: in the farthest of
    /// its deepest districts, on the floor of a room with floor all round.
    fn choose_deep_stair(&mut self) -> Option<GridPos> {
        let d = (0..self.districts.len())
            .max_by_key(|d| (self.districts[*d].tier, self.districts[*d].steps, *d))?;
        let zone = d as u16 + 1;
        let level = &self.levels[MAZE];
        let mut spots: Vec<GridPos> = Vec::new();
        for room in self
            .rooms
            .iter()
            .filter(|r| r.level as usize == MAZE && r.zone == zone)
        {
            let (x, y, w, h) = room.rect;
            for py in y + 2..y + h - 2 {
                for px in x + 2..x + w - 2 {
                    let open = (-1..=1).all(|dy| {
                        (-1..=1).all(|dx| {
                            let t = level.tile(px + dx, py + dy);
                            matches!(t, Tile::StoneFloor { .. } | Tile::EarthFloor)
                                && level
                                    .cell(px + dx, py + dy)
                                    .is_some_and(|c| !c.has_entities())
                        })
                    });
                    if open {
                        spots.push(GridPos::new(MAZE, px, py));
                    }
                }
            }
        }
        spots.retain(|p| self.actor_at(*p).is_none());
        if spots.is_empty() {
            return None;
        }
        Some(spots[self.rng.below_incl(spots.len() as u32 - 1) as usize])
    }

    /// Opens one tile of the deep.
    fn dig(&mut self, frame: &Frame, u: i32, v: i32, zone: u16) {
        let p = frame.at(u, v);
        let level = &mut self.levels[frame.level];
        if p.x < 1 || p.y < 1 || p.x >= level.width - 1 || p.y >= level.height - 1 {
            return;
        }
        if level.tile(p.x, p.y) == Tile::Void {
            level.set_tile(p.x, p.y, Tile::EarthFloor);
            level.set_zone(p.x, p.y, zone);
        }
    }

    /// A room of the deep: a rough cave, its corners eaten away.
    fn dig_room(&mut self, frame: &Frame, room: (i32, i32, i32, i32), zone: u16, rng: &mut Rng) {
        let (u, v, w, h) = room;
        for dv in 0..h {
            for du in 0..w {
                let corner = (du == 0 || du == w - 1) && (dv == 0 || dv == h - 1);
                if corner && rng.percent(70) {
                    continue;
                }
                self.dig(frame, u + du, v + dv, zone);
            }
        }
    }

    /// A passage two tiles wide from one point to another: across, then
    /// down.
    fn dig_path(&mut self, frame: &Frame, from: (i32, i32), to: (i32, i32), zone: u16) {
        let (mut u, mut v) = from;
        while u != to.0 {
            self.dig(frame, u, v, zone);
            self.dig(frame, u, v + 1, zone);
            u += (to.0 - u).signum();
        }
        while v != to.1 {
            self.dig(frame, u, v, zone);
            self.dig(frame, u + 1, v, zone);
            v += (to.1 - v).signum();
        }
        self.dig(frame, u, v, zone);
    }

    // ---- in play --------------------------------------------------------

    /// Whether the slab over the stair down still holds.
    pub fn deep_sealed(&self) -> bool {
        self.depths
            .as_ref()
            .is_some_and(|d| self.structure(d.seal).state == OpenState::Closed)
    }

    /// After every action: the slab splits once the way down is open, and
    /// the looter is told where in the deep they have come to.
    pub(crate) fn depths_settle(&mut self, events: &mut Vec<Event>) {
        if self.depths.is_none() {
            return;
        }
        self.slain_settle(events);
        self.roof_settle(events);
        self.steal_settle(events);
        self.gathering_settle(events);
        let Some(d) = self.depths.as_ref() else {
            return;
        };
        let seal = d.seal;
        if self.structure(seal).state == OpenState::Closed && self.story.has("way_down") {
            self.structures[seal.0 as usize].state = OpenState::Open;
            if self.player().pos.level == MAZE {
                events.push(Event::Message(words().seal_breaks.clone()));
            }
        }
        let here = self.player().pos;
        let Some(d) = self.depths.as_ref() else {
            return;
        };
        if here.level != d.level as usize {
            return;
        }
        let zone = self.zone_at(here);
        if zone == d.hall_zone() {
            self.anchors_marked(events);
            self.wyrm_heard(events);
        }
        let Some(d) = self.depths.as_ref() else {
            return;
        };
        if zone == 0 || zone >= d.hall_zone() || d.visited.contains(&zone) {
            return;
        }
        let place = if zone == ARRIVAL_ZONE {
            Some(&words().arrival)
        } else {
            d.districts
                .get((zone - ARRIVAL_ZONE - 1) as usize)
                .and_then(|k| words().districts.get(k))
        };
        if let Some(place) = place {
            let mut name = place.name.clone();
            if let Some(first) = name.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            events.push(Event::Message(format!("{name}. {}", place.line)));
        }
        if let Some(d) = self.depths.as_mut() {
            d.visited.push(zone);
        }
    }

    /// The name of the place of the deep a tile lies in.
    pub fn deep_place(&self, pos: GridPos) -> Option<String> {
        let d = self.depths.as_ref()?;
        if pos.level != d.level as usize {
            return None;
        }
        let zone = self.zone_at(pos);
        if zone == ARRIVAL_ZONE {
            return Some(words().arrival.name.clone());
        }
        if zone == d.hall_zone() {
            return crate::tomb::tomb("last_tomb").map(|t| t.text().name.clone());
        }
        let key = d
            .districts
            .get(zone.checked_sub(ARRIVAL_ZONE + 1)? as usize)?;
        words().districts.get(key).map(|p| p.name.clone())
    }

    /// For the test scripts: "open" splits the slab as the way down
    /// would; "stair" stands the looter beside the stair down; "down"
    /// takes it; "hall" stands the looter outside the last tomb's way in.
    pub fn qa_depths(&mut self, what: &str) -> Option<Vec<Event>> {
        let d = self.depths.clone()?;
        let mut events = Vec::new();
        match what {
            "open" => {
                self.structures[d.seal.0 as usize].state = OpenState::Open;
                events.push(Event::Message(words().seal_breaks.clone()));
            }
            "stair" => {
                let at = field::free_beside(self, d.stair)?;
                self.player_mut().pos = at;
            }
            "down" => {
                if self.deep_sealed() {
                    return None;
                }
                self.player_mut().pos = d.stair;
                events.extend(self.perform(crate::action::Action::TakeStair));
                if self.player().pos.level != d.level as usize {
                    return None;
                }
            }
            "hall" => {
                let level = d.level as usize;
                let (x, y, w, h) = d.hall;
                let zone = d.hall_zone() - 1;
                let lv = &self.levels[level];
                let mut best: Option<(i32, GridPos)> = None;
                for py in y - 4..y + h + 4 {
                    for px in x - 4..x + w + 4 {
                        let p = GridPos::new(level, px, py);
                        if lv.zone(px, py) != zone
                            || !self.is_passable(p)
                            || self.actor_at(p).is_some()
                        {
                            continue;
                        }
                        let (cx, cy) = (x + w / 2, y + h / 2);
                        let far = (px - cx).pow(2) + (py - cy).pow(2);
                        if best.is_none_or(|(b, _)| far < b) {
                            best = Some((far, p));
                        }
                    }
                }
                self.player_mut().pos = best?.1;
            }
            _ => return None,
        }
        self.refresh_sight();
        self.depths_settle(&mut events);
        Some(events)
    }

    /// How the deep stands, for the test scripts.
    pub fn depths_line(&self) -> String {
        let Some(d) = self.depths.as_ref() else {
            return "no deep".to_string();
        };
        let level = d.level as usize;
        let dead = self
            .actors()
            .filter(|(_, a)| a.alive && a.pos.level == level)
            .count();
        let wyrm = self
            .actors()
            .any(|(_, a)| a.alive && a.kind == ActorKind::LichDragon && a.pos.level == level);
        format!(
            "level {} sealed {} districts {} dead {} wyrm {} visited {}",
            level,
            self.deep_sealed(),
            d.districts.len(),
            dead,
            wyrm,
            d.visited.iter().filter(|z| **z < ROOF_TOLD).count()
        )
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::field::FieldParams;

    pub(crate) fn deep_field(seed: u64) -> World {
        let params = FieldParams {
            profile: "deep_field".to_string(),
            ring: "far".to_string(),
            tombs_taken: Vec::new(),
            hand: None,
            ..Default::default()
        };
        let mut w = crate::field::roll(seed, &params);
        w.no_wandering = true;
        w
    }

    #[test]
    fn the_data_loads() {
        let r = rules();
        assert_eq!(r.districts.len(), 3);
        assert!(words().districts.contains_key("black_cistern"));
        assert!(parse("(size: (10, 10))", "()").is_err());
    }

    #[test]
    fn a_deep_field_has_the_deep_under_its_farthest_district_and_nothing_else_has() {
        let w = deep_field(5);
        let d = w.depths().expect("a deep field has its deep");
        let level = d.level as usize;
        assert_eq!(level, 3, "the deep is the fourth level");
        assert_eq!(w.camp.level, Some(4), "the camp comes after it");
        assert_eq!(w.levels[level].width, w.levels[MAZE].width);
        // The two stairs stand on the same tile.
        assert_eq!(w.levels[MAZE].tile(d.stair.x, d.stair.y), Tile::StairsDown);
        assert_eq!(w.levels[level].tile(d.stair.x, d.stair.y), Tile::StairsUp);
        assert!(w.deep_sealed());
        assert!(
            w.depths_line()
                .starts_with("level 3 sealed true districts 3"),
            "{}",
            w.depths_line()
        );
        // From the stair, every floor tile of the deep can be walked to.
        let lv = &w.levels[level];
        let reached = crate::field::flood(lv, &[(d.stair.x, d.stair.y)], |x, y| {
            lv.tile(x, y).is_walkable() || matches!(lv.tile(x, y), Tile::Water { .. })
        });
        let mut lost = 0;
        for y in 0..lv.height {
            for x in 0..lv.width {
                if lv.tile(x, y).is_walkable() && !reached[(y * lv.width + x) as usize] {
                    lost += 1;
                }
            }
        }
        assert_eq!(lost, 0, "no floor of the deep is cut off");
        // The last tomb is laid in it, with the Wyrm.
        assert!(w.tombs().placed.iter().any(|p| p.id == "last_tomb"));
        assert!(w.depths_line().contains("wyrm true"));
        assert!(w.tomb_problems().is_empty(), "{:?}", w.tomb_problems());
        // Each district is named where it lies.
        let names: Vec<String> = (2..5)
            .filter_map(|z| {
                (0..lv.height)
                    .flat_map(|y| (0..lv.width).map(move |x| (x, y)))
                    .find(|(x, y)| lv.zone(*x, *y) == z && lv.tile(*x, *y).is_walkable())
                    .and_then(|(x, y)| w.deep_place(GridPos::new(level, x, y)))
            })
            .collect();
        assert_eq!(names.len(), 3, "{names:?}");

        let far = crate::field::roll(
            5,
            &FieldParams {
                profile: "maze_field".to_string(),
                ring: "far".to_string(),
                tombs_taken: Vec::new(),
                hand: None,
                ..Default::default()
            },
        );
        assert!(far.depths().is_none(), "a maze field has no deep");
    }

    #[test]
    fn the_slab_holds_until_the_way_down_opens() {
        let mut w = deep_field(5);
        w.region = Some(crate::region::Region::new(5));
        let d = w.depths().unwrap().clone();
        let beside = crate::field::free_beside(&w, d.stair).unwrap();
        w.player_mut().pos = beside;
        w.refresh_sight();
        let mut events = Vec::new();
        w.depths_settle(&mut events);
        assert!(w.deep_sealed());
        assert!(w.structure(d.seal).blocks_movement());
        w.story.fired.push("way_down".to_string());
        w.depths_settle(&mut events);
        assert!(!w.deep_sealed());
        assert!(!w.structure(d.seal).blocks_movement());
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains("way down is open"))));
        // Down the stair, and the cave at its foot is named.
        w.player_mut().pos = d.stair;
        w.perform(crate::action::Action::TakeStair);
        assert_eq!(w.player().pos.level, d.level as usize);
        let mut events = Vec::new();
        w.depths_settle(&mut events);
        let said: Vec<&String> = events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m),
                _ => None,
            })
            .collect();
        assert!(
            w.depths().unwrap().visited.contains(&ARRIVAL_ZONE),
            "{said:?}"
        );
    }
}
