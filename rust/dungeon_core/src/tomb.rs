//! Tombs made by hand, set into sockets the generator keeps for them.
//!
//! Each tomb is one file in `data/tombs`, drawn on the footprint of one of
//! the three reserved stamps of `data/stamps/common.ron`; its words are in
//! `data/text/tombs.ron`. A field keeps a few sockets by its profile, in
//! great barrows and in the richest districts of its maze, and fills each
//! from the library by fit. No tomb is laid twice in one region.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::entity::{ItemId, ItemKind, ItemLocation, Make, OpenState, StructureId, StructureKind};
use crate::field::Site;
use crate::geom::GridPos;
use crate::loot::{Burial, Find, Rank, TombState};
use crate::noise::Sound;
use crate::rng::Rng;
use crate::stamp::{self, content, Grid, Role, Stamp};
use crate::world::{Event, World};

// ---- the library ---------------------------------------------------------

/// The size of a socket, by the reserved stamp it was cut from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SocketSize {
    Small,
    Large,
    Final,
}

impl SocketSize {
    pub fn stamp_id(self) -> &'static str {
        match self {
            Self::Small => "common_socket_small",
            Self::Large => "common_socket_large",
            Self::Final => "common_socket_final",
        }
    }

    /// The reserved stamp itself, as drawn.
    pub fn stamp(self) -> &'static Stamp {
        content()
            .set("common")
            .and_then(|set| set.stamps.iter().find(|s| s.id == self.stamp_id()))
            .unwrap_or_else(|| panic!("data/stamps/common.ron has no {}", self.stamp_id()))
    }
}

/// Where a tomb may be cut: under a mound, in the maze, or either.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Under {
    #[default]
    Any,
    Crypt,
    Maze,
}

/// What stands on a numbered glyph of a tomb's map.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Thing {
    /// A bronze ear in the wall, with a bowl under it.
    Ear,
    /// A box that opens to the answer, holding a named piece.
    Reliquary(String),
    /// Where one of the things that may answer a riddle lies.
    Answer,
    /// A scale whose pan must be brought level.
    Scale,
    /// A grave good to be weighed.
    Goods,
    /// A grate the tomb's answer lifts.
    Gate,
    /// A stone coffin of a rank with a named piece in it.
    Coffin(Rank, String),
    /// A statue that steps down after wrong answers.
    Waker,
    /// Plain furniture.
    Structure(StructureKind),
    /// One of the dead, standing where it is drawn.
    Creature(ActorKind),
}

impl Thing {
    /// Whether it stands in the wall rather than on the floor.
    fn in_wall(&self) -> bool {
        matches!(self, Self::Ear)
    }
}

/// A named piece a tomb holds.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PieceDef {
    pub id: String,
    pub kind: ItemKind,
    pub make: Make,
}

/// What the tomb asks of the looter.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Asks {
    /// A voice asks a riddle; the answer is laid in a bowl.
    Riddle,
    /// Scales to be brought level with goods from `goods`.
    Scales { goods: Vec<ItemKind> },
}

/// One tomb of the library, as its file has it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename = "Tomb")]
pub struct TombDef {
    pub id: String,
    pub socket: SocketSize,
    /// Field profiles it may be laid in; empty for any.
    #[serde(default)]
    pub profiles: Vec<String>,
    /// Rings it may be laid in; empty for any.
    #[serde(default)]
    pub rings: Vec<String>,
    pub tiers: (u8, u8),
    /// District themes it may be laid in, in the maze; empty for any.
    #[serde(default)]
    pub themes: Vec<String>,
    #[serde(default)]
    pub under: Under,
    /// A story flag that must be set; none yet are.
    #[serde(default)]
    pub story: Option<String>,
    pub rows: Vec<String>,
    pub places: Vec<(char, Thing)>,
    #[serde(default)]
    pub pieces: Vec<PieceDef>,
    #[serde(default)]
    pub puzzle: Option<Asks>,
}

impl TombDef {
    /// The map with every numbered glyph made plain: wall where a thing
    /// stands in the wall, an archway for a gate, floor for the rest.
    pub fn grid(&self) -> Grid {
        let rows: Vec<String> = self
            .rows
            .iter()
            .map(|row| {
                row.chars()
                    .map(|ch| match self.thing(ch) {
                        Some(t) if t.in_wall() => '#',
                        Some(Thing::Gate) => '\'',
                        Some(_) => '.',
                        None => ch,
                    })
                    .collect()
            })
            .collect();
        Grid::from_rows(&rows)
    }

    /// The map as drawn, numbers and all.
    pub fn drawn(&self) -> Grid {
        Grid::from_rows(&self.rows)
    }

    pub fn thing(&self, glyph: char) -> Option<&Thing> {
        self.places
            .iter()
            .find(|(g, _)| *g == glyph)
            .map(|(_, t)| t)
    }

    pub fn piece(&self, id: &str) -> Option<&PieceDef> {
        self.pieces.iter().find(|p| p.id == id)
    }

    /// The tomb as a stamp the carver can cut: a chamber on the socket's
    /// footprint, turned as the socket may be turned.
    pub fn stamp(&self) -> Stamp {
        let socket = self.socket.stamp();
        Stamp {
            id: format!("tomb_{}", self.id),
            name: self.text().name.clone(),
            role: Role::Chamber,
            tiers: (self.tiers.0.max(1), self.tiers.1),
            weight: 1,
            ranks: Vec::new(),
            ground: stamp::Ground::Paved,
            rotate: socket.rotate,
            mirror: socket.mirror,
            tags: vec![
                "authored_socket".into(),
                "authored_tomb".into(),
                KEPT.into(),
            ],
            rows: self.grid().rows(),
        }
    }

    pub fn text(&self) -> &'static TombText {
        &texts()[&self.id]
    }

    /// Whether it may be laid in a socket of a size, in a field of a
    /// profile and ring, at a tier, under a mound or in a district.
    pub fn fits(&self, at: &Fit) -> bool {
        self.socket == at.size
            && (self.profiles.is_empty() || self.profiles.contains(&at.profile))
            && (self.rings.is_empty() || self.rings.contains(&at.ring))
            && (self.tiers.0..=self.tiers.1).contains(&at.tier)
            && match (self.under, &at.theme) {
                (Under::Any, _) => true,
                (Under::Crypt, theme) => theme.is_none(),
                (Under::Maze, theme) => theme.is_some(),
            }
            && (self.themes.is_empty()
                || at
                    .theme
                    .as_ref()
                    .is_some_and(|t| self.themes.iter().any(|x| x == t)))
            && self.story.is_none()
    }
}

/// A place a tomb might be laid.
#[derive(Debug, Clone)]
pub struct Fit {
    pub size: SocketSize,
    pub profile: String,
    pub ring: String,
    pub tier: u8,
    /// The district theme, in the maze; none under a mound.
    pub theme: Option<String>,
}

/// The words of one tomb.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TombText {
    pub name: String,
    pub enter: String,
    pub lines: BTreeMap<String, String>,
    #[serde(default)]
    pub riddles: Vec<Riddle>,
    #[serde(default)]
    pub pieces: BTreeMap<String, PieceText>,
}

impl TombText {
    pub fn line(&self, key: &str) -> &str {
        self.lines.get(key).map_or("", |s| s.as_str())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Riddle {
    pub says: String,
    pub answer: ItemKind,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PieceText {
    pub name: String,
    pub history: String,
}

/// The tomb files, by name, as they are built in.
const FILES: &[(&str, &str)] = &[
    (
        "mothers_ear",
        include_str!("../../../data/tombs/mothers_ear.ron"),
    ),
    (
        "weighing_hall",
        include_str!("../../../data/tombs/weighing_hall.ron"),
    ),
];

/// The lines a tomb must have for what it asks.
fn lines_needed(asks: Option<&Asks>) -> &'static [&'static str] {
    match asks {
        Some(Asks::Riddle) => &[
            "ear",
            "listen",
            "listen_again",
            "listen_done",
            "empty",
            "handful",
            "deaf",
            "right",
            "wrong",
            "done",
            "reliquary",
            "reliquary_open",
            "shut",
        ],
        Some(Asks::Scales { .. }) => &[
            "scale",
            "level",
            "loose_right",
            "loose_wrong",
            "sinks",
            "rises",
            "holds",
            "wake",
            "done",
            "waker",
        ],
        None => &[],
    }
}

/// Reads the library and its words, and says what is wrong with them.
pub fn parse(
    files: &[(String, String)],
    words: &str,
) -> Result<(Vec<TombDef>, HashMap<String, TombText>), String> {
    let texts: HashMap<String, TombText> = ron::from_str(words).map_err(|e| {
        format!(
            "data/text/tombs.ron, line {}, column {}: {}",
            e.span.start.line, e.span.start.col, e.code
        )
    })?;
    let mut tombs = Vec::new();
    for (name, source) in files {
        let file = format!("data/tombs/{name}.ron");
        let tomb: TombDef = ron::from_str(source).map_err(|e| {
            format!(
                "{file}, line {}, column {}: {}",
                e.span.start.line, e.span.start.col, e.code
            )
        })?;
        if tomb.id != *name {
            return Err(format!("{file}: its id is \"{}\"", tomb.id));
        }
        let Some(words) = texts.get(&tomb.id) else {
            return Err(format!(
                "data/text/tombs.ron has no words for \"{}\"",
                tomb.id
            ));
        };
        check_map(&tomb).map_err(|e| format!("{file}: {e}"))?;
        for key in lines_needed(tomb.puzzle.as_ref()) {
            if !words.lines.contains_key(*key) {
                return Err(format!(
                    "data/text/tombs.ron, \"{}\": no line \"{key}\"",
                    tomb.id
                ));
            }
        }
        if tomb.puzzle == Some(Asks::Riddle) {
            let answers: Vec<ItemKind> = words.riddles.iter().map(|r| r.answer).collect();
            let spots = tomb
                .places
                .iter()
                .filter(|(_, t)| *t == Thing::Answer)
                .map(|(g, _)| {
                    tomb.rows
                        .iter()
                        .flat_map(|r| r.chars())
                        .filter(|c| c == g)
                        .count()
                })
                .sum::<usize>();
            if answers.len() < spots || spots < 2 {
                return Err(format!(
                    "{file}: {spots} places for answers and {} riddles",
                    answers.len()
                ));
            }
            for (i, a) in answers.iter().enumerate() {
                if answers[..i].contains(a) {
                    return Err(format!("{file}: two riddles are answered by {a:?}"));
                }
            }
        }
        for (_, thing) in &tomb.places {
            let id = match thing {
                Thing::Reliquary(id) | Thing::Coffin(_, id) => id,
                _ => continue,
            };
            if tomb.piece(id).is_none() {
                return Err(format!("{file}: no piece \"{id}\""));
            }
            if !words.pieces.contains_key(id) {
                return Err(format!(
                    "data/text/tombs.ron: no name for the piece \"{id}\""
                ));
            }
        }
        if tombs.iter().any(|t: &TombDef| t.id == tomb.id) {
            return Err(format!("{file}: a second tomb \"{}\"", tomb.id));
        }
        tombs.push(tomb);
    }
    Ok((tombs, texts))
}

/// A tomb's map is on its socket's footprint with its way in where the
/// socket's is, every number stands for a thing, and every thing can be
/// walked to from the way in.
fn check_map(tomb: &TombDef) -> Result<(), String> {
    let socket = tomb.socket.stamp().grid();
    let grid = tomb.grid();
    if (grid.w, grid.h) != (socket.w, socket.h) {
        return Err(format!(
            "the map is {} by {}, and its socket {} by {}",
            grid.w, grid.h, socket.w, socket.h
        ));
    }
    if grid
        .positions()
        .any(|(x, y)| (grid.at(x, y) == ' ') != (socket.at(x, y) == ' '))
    {
        return Err("its edge is not its socket's".into());
    }
    if grid.exits() != socket.exits() {
        return Err("its way in is not where its socket's is".into());
    }
    let drawn = tomb.drawn();
    for (x, y) in drawn.positions() {
        let ch = drawn.at(x, y);
        if ch.is_ascii_digit() && tomb.thing(ch).is_none() {
            return Err(format!("nothing stands for '{ch}'"));
        }
        if !ch.is_ascii_digit() && !matches!(ch, '#' | '.' | ',' | '~' | '=' | 'o' | 'X' | ' ') {
            return Err(format!(
                "'{ch}' is not used in a tomb: furniture is a numbered thing"
            ));
        }
    }
    for (glyph, _) in &tomb.places {
        if !drawn.positions().any(|(x, y)| drawn.at(x, y) == *glyph) {
            return Err(format!("'{glyph}' is not on the map"));
        }
    }
    // Every floor tile and every thing can be walked to, or reached from
    // floor beside it, with the gates up.
    let open = |x: i32, y: i32| {
        let ch = drawn.at(x, y);
        ch.is_ascii_digit() && !tomb.thing(ch).is_some_and(|t| t.in_wall())
            || matches!(ch, '.' | ',' | '~' | 'X')
    };
    let Some(start) = drawn.exits().first().map(|e| e.tiles[0]) else {
        return Err("it has no way in".into());
    };
    let mut seen = vec![start];
    let mut queue = vec![start];
    while let Some((x, y)) = queue.pop() {
        for (dx, dy) in stamp::DIR4 {
            let to = (x + dx, y + dy);
            if open(to.0, to.1) && !seen.contains(&to) {
                seen.push(to);
                queue.push(to);
            }
        }
    }
    for (x, y) in drawn.positions() {
        let ch = drawn.at(x, y);
        let reached = seen.contains(&(x, y))
            || stamp::DIR4
                .iter()
                .any(|(dx, dy)| seen.contains(&(x + dx, y + dy)));
        if (ch.is_ascii_digit() || matches!(ch, '.' | ',' | '~')) && !reached {
            return Err(format!("({x}, {y}) cannot be reached from the way in"));
        }
    }
    Ok(())
}

static LIBRARY: OnceLock<(Vec<TombDef>, HashMap<String, TombText>)> = OnceLock::new();

fn library() -> &'static (Vec<TombDef>, HashMap<String, TombText>) {
    LIBRARY.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let from_disk = cfg!(debug_assertions) && root.join("tombs").exists();
        let files: Vec<(String, String)> = FILES
            .iter()
            .map(|(name, built_in)| {
                let path = root.join(format!("tombs/{name}.ron"));
                let source = if from_disk {
                    std::fs::read_to_string(path).unwrap_or_else(|_| built_in.to_string())
                } else {
                    built_in.to_string()
                };
                (name.to_string(), source)
            })
            .collect();
        let built_in = include_str!("../../../data/text/tombs.ron");
        let words = if from_disk {
            std::fs::read_to_string(root.join("text/tombs.ron"))
                .unwrap_or_else(|_| built_in.to_string())
        } else {
            built_in.to_string()
        };
        parse(&files, &words).unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
    })
}

/// Every tomb of the library.
pub fn tombs() -> &'static [TombDef] {
    &library().0
}

pub fn tomb(id: &str) -> Option<&'static TombDef> {
    tombs().iter().find(|t| t.id == id)
}

fn texts() -> &'static HashMap<String, TombText> {
    &library().1
}

/// The name of a named piece, wherever it was laid.
pub fn piece_text(id: &str) -> Option<&'static PieceText> {
    texts().values().find_map(|t| t.pieces.get(id))
}

// ---- sockets in a field --------------------------------------------------

/// Which sockets a field keeps and where, worked out before anything is
/// cut, on a stream of its own.
#[derive(Debug, Clone)]
pub(crate) struct SocketPlan {
    pub profile: String,
    pub ring: String,
    /// Tombs laid already in the region, and in this field so far.
    pub taken: Vec<String>,
    /// Sockets still to be cut under great barrows.
    pub in_crypts: u8,
    /// The maze's sockets: the district, its size and the tomb for it.
    pub in_maze: Vec<(usize, SocketSize, Option<String>)>,
    pub rng: Rng,
}

impl SocketPlan {
    pub fn new(
        seed: u64,
        params: &crate::field::FieldParams,
        profile: &stamp::FieldProfile,
        maze: Option<&crate::maze::MazePlan>,
    ) -> Self {
        let mut rng = crate::field::stage_rng(seed, "sockets");
        let (lo, hi) = profile.authored_sockets;
        let total = rng.range(lo as i32, hi as i32) as u8;
        let mut plan = SocketPlan {
            profile: params.profile.clone(),
            ring: params.ring.clone(),
            taken: params.tombs_taken.clone(),
            in_crypts: total,
            in_maze: Vec::new(),
            rng,
        };
        let Some(maze) = maze else {
            return plan;
        };
        // Two in the maze where there is one, in its richest districts:
        // the highest tier, and of those the largest.
        let c = content();
        let mut order: Vec<usize> = (0..maze.cells.len()).collect();
        order.sort_by_key(|&n| {
            let cell = &maze.cells[n];
            (
                std::cmp::Reverse(cell.tier),
                std::cmp::Reverse(cell.rect.2 * cell.rect.3),
                n,
            )
        });
        let wanted = total.min(2);
        for k in 0..wanted {
            let free: Vec<usize> = order
                .iter()
                .copied()
                .filter(|n| plan.in_maze.iter().all(|(d, _, _)| d != n))
                .collect();
            // The first district a tomb fits, or else the richest left.
            let mut chosen = None;
            for &n in &free {
                let cell = &maze.cells[n];
                let theme = c.themes[cell.theme].id.clone();
                for size in [SocketSize::Large, SocketSize::Small] {
                    let fit = Fit {
                        size,
                        profile: plan.profile.clone(),
                        ring: plan.ring.clone(),
                        tier: cell.tier,
                        theme: Some(theme.clone()),
                    };
                    if let Some(id) = plan.choose(&fit) {
                        chosen = Some((n, size, Some(id)));
                        break;
                    }
                }
                if chosen.is_some() {
                    break;
                }
            }
            let chosen = chosen.or_else(|| {
                free.first().map(|&n| {
                    let big = k == 0 && maze.cells[n].tier >= 2;
                    let size = if big {
                        SocketSize::Large
                    } else {
                        SocketSize::Small
                    };
                    (n, size, None)
                })
            });
            if let Some((n, size, id)) = chosen {
                if let Some(id) = &id {
                    plan.taken.push(id.clone());
                }
                plan.in_maze.push((n, size, id));
                plan.in_crypts -= 1;
            }
        }
        plan
    }

    /// A tomb of the library that fits and is not laid yet, by chance.
    pub fn choose(&mut self, fit: &Fit) -> Option<String> {
        let free: Vec<&TombDef> = tombs()
            .iter()
            .filter(|t| t.fits(fit) && !self.taken.contains(&t.id))
            .collect();
        if free.is_empty() {
            return None;
        }
        let n = self.rng.below_incl(free.len() as u32 - 1) as usize;
        Some(free[n].id.clone())
    }

    /// The stamp to cut for a socket: the tomb's own, or the reserved
    /// stamp as drawn where no tomb was found for it.
    pub fn stamp_for(size: SocketSize, tomb: Option<&str>) -> Stamp {
        match tomb.and_then(self::tomb) {
            Some(t) => t.stamp(),
            None => kept(size.stamp().clone()),
        }
    }
}

/// A reserved stamp cut as a kept socket. The same stamps drawn by
/// chance for a district's lair are only rooms, and are not noted.
fn kept(mut stamp: Stamp) -> Stamp {
    stamp.tags.push(KEPT.into());
    stamp
}

/// The tag of a stamp cut for a socket the field keeps.
pub const KEPT: &str = "kept_socket";

/// An empty socket under a mound: the small reserved hall with nothing
/// kept in it, an ordinary chamber of the crypt.
pub(crate) fn plain_small_socket() -> Stamp {
    let mut stamp = kept(SocketSize::Small.stamp().clone());
    stamp.role = Role::Chamber;
    for row in &mut stamp.rows {
        *row = row.replace('@', ".");
    }
    stamp
}

// ---- what a field holds --------------------------------------------------

/// A socket as it was cut: where, and turned how.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Socket {
    pub size: SocketSize,
    pub level: u8,
    pub zone: u16,
    /// Left and top of the stamp as cut.
    pub at: (i32, i32),
    /// Quarter turns and mirror that took the stamp as drawn to the
    /// stamp as cut.
    pub turns: u8,
    pub mirror: bool,
    pub tier: u8,
    /// The tomb cut into it, by its id.
    pub tomb: Option<String>,
}

impl Socket {
    /// The socket's footprint: left, top, width, height.
    pub fn rect(&self) -> (i32, i32, i32, i32) {
        let grid = self
            .size
            .stamp()
            .grid()
            .transformed(self.turns, self.mirror);
        (self.at.0, self.at.1, grid.w, grid.h)
    }

    pub fn holds(&self, pos: GridPos) -> bool {
        let (x, y, w, h) = self.rect();
        pos.level == self.level as usize
            && pos.x >= x
            && pos.y >= y
            && pos.x < x + w
            && pos.y < y + h
    }

    /// Where each glyph of the tomb's map fell, turned as it was cut.
    fn spots(&self, def: &TombDef) -> Vec<(char, GridPos)> {
        let drawn = def.drawn().transformed(self.turns, self.mirror);
        drawn
            .positions()
            .map(|(x, y)| {
                (
                    drawn.at(x, y),
                    GridPos::new(self.level as usize, self.at.0 + x, self.at.1 + y),
                )
            })
            .collect()
    }
}

/// How far along a laid tomb is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Laid {
    Riddle {
        ear: StructureId,
        reliquary: StructureId,
        /// The riddle asked, by its place in the tomb's words.
        riddle: u8,
        heard: bool,
    },
    Scales {
        /// Each scale and the weight its pan wants, in tenths of a stone.
        scales: Vec<(StructureId, u32)>,
        gate: StructureId,
        wakers: Vec<StructureId>,
    },
    Plain,
}

/// A tomb as it lies in this field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placed {
    pub id: String,
    pub socket: usize,
    pub entered: bool,
    pub solved: bool,
    pub wrong: u8,
    pub laid: Laid,
}

/// The sockets of a field and the tombs set into them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tombs {
    pub sockets: Vec<Socket>,
    pub placed: Vec<Placed>,
}

/// Wrong answers before a tomb's keepers get up.
pub const WAKE_ON: u8 = 3;
/// Dread for a wrong answer.
pub const WRONG_DREAD: i32 = 1;
/// How loud the chains of a scale are.
pub const CHAINS: i32 = 8;

/// What the looter may do at a part of a tomb.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TombAct {
    Listen,
    Answer,
    Loose,
}

impl TombAct {
    pub fn label(self) -> &'static str {
        match self {
            Self::Listen => "Listen at the ear",
            Self::Answer => "Ask the ear",
            Self::Loose => "Knock the pins out of the chains",
        }
    }
}

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

fn nth(i: usize) -> &'static str {
    ["first", "second", "third", "fourth", "fifth", "sixth"][i.min(5)]
}

impl World {
    pub fn tombs(&self) -> &Tombs {
        &self.tombs
    }

    /// Notes a socket as it is cut.
    pub(crate) fn note_socket(&mut self, site: Site, stamp: &Stamp, grid: &Grid, ox: i32, oy: i32) {
        let (size, tomb) = match stamp.id.strip_prefix("tomb_").and_then(tomb) {
            Some(def) => (def.socket, Some(def.id.clone())),
            None => match [SocketSize::Small, SocketSize::Large, SocketSize::Final]
                .into_iter()
                .find(|s| s.stamp_id() == stamp.id)
            {
                Some(size) => (size, None),
                None => return,
            },
        };
        let drawn = stamp.grid();
        let Some((turns, mirror)) = (0..4u8)
            .flat_map(|t| [(t, false), (t, true)])
            .find(|(t, m)| drawn.transformed(*t, *m).rows() == grid.rows())
        else {
            return;
        };
        self.tombs.sockets.push(Socket {
            size,
            level: site.level as u8,
            zone: site.zone,
            at: (ox, oy),
            turns,
            mirror,
            // Set by whoever cut it, who knows the tier.
            tier: 0,
            tomb,
        });
    }

    /// Lays what each tomb cut in this field holds. Run on a stream of
    /// its own once the field is cut.
    pub(crate) fn found_tombs(&mut self) {
        for n in 0..self.tombs.sockets.len() {
            let Some(def) = self.tombs.sockets[n].tomb.as_deref().and_then(tomb) else {
                continue;
            };
            let laid = self.lay_tomb(n, def);
            self.tombs.placed.push(Placed {
                id: def.id.clone(),
                socket: n,
                entered: false,
                solved: false,
                wrong: 0,
                laid,
            });
        }
    }

    fn lay_tomb(&mut self, n: usize, def: &'static TombDef) -> Laid {
        let socket = self.tombs.sockets[n].clone();
        let tier = socket.tier.max(1);
        let spots = socket.spots(def);
        let mut ear = None;
        let mut reliquary = None;
        let mut answers = Vec::new();
        let mut scales = Vec::new();
        let mut goods_at = Vec::new();
        let mut gate = None;
        let mut wakers = Vec::new();
        for (glyph, pos) in spots {
            let Some(thing) = def.thing(glyph) else {
                continue;
            };
            match thing {
                Thing::Ear => ear = Some(self.spawn_structure(StructureKind::BronzeEar, pos)),
                Thing::Reliquary(piece) => {
                    let id = self.spawn_structure(StructureKind::Reliquary, pos);
                    self.lay_piece(def, piece, id);
                    reliquary = Some(id);
                }
                Thing::Answer => answers.push(pos),
                Thing::Scale => scales.push(self.spawn_structure(StructureKind::Scales, pos)),
                Thing::Goods => goods_at.push(pos),
                Thing::Gate => gate = Some(self.spawn_structure(StructureKind::Portcullis, pos)),
                Thing::Coffin(rank, piece) => {
                    let id = self.spawn_structure(StructureKind::Sarcophagus, pos);
                    self.bury(id, Burial::new(*rank, tier, TombState::SealedDry));
                    self.lay_piece(def, piece, id);
                }
                Thing::Waker => wakers.push(self.spawn_structure(StructureKind::Statue, pos)),
                Thing::Structure(kind) => {
                    self.spawn_structure(*kind, pos);
                }
                Thing::Creature(kind) => {
                    self.spawn_actor(*kind, pos);
                }
            }
        }
        match &def.puzzle {
            Some(Asks::Riddle) => {
                let (Some(ear), Some(reliquary)) = (ear, reliquary) else {
                    return Laid::Plain;
                };
                let riddles = &def.text().riddles;
                let riddle = self.rng.below_incl(riddles.len() as u32 - 1) as usize;
                // The answer, and as many of the other answers as there
                // are places left, in an order of chance.
                let mut things: Vec<ItemKind> = riddles
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != riddle)
                    .map(|(_, r)| r.answer)
                    .collect();
                for i in (1..things.len()).rev() {
                    let j = self.rng.below_incl(i as u32) as usize;
                    things.swap(i, j);
                }
                things.truncate(answers.len().saturating_sub(1));
                let at = self.rng.below_incl(things.len() as u32) as usize;
                things.insert(at, riddles[riddle].answer);
                for (kind, pos) in things.into_iter().zip(answers) {
                    let find = Find {
                        count: 1,
                        ..Find::plain(kind)
                    };
                    self.put(find, ItemLocation::Ground(pos));
                }
                Laid::Riddle {
                    ear,
                    reliquary,
                    riddle: riddle as u8,
                    heard: false,
                }
            }
            Some(Asks::Scales { goods }) => {
                let Some(gate) = gate else {
                    return Laid::Plain;
                };
                // Goods enough for two to a pan, by chance from the list;
                // what each pan wants is what its two weigh.
                let mut pool = goods.clone();
                for i in (1..pool.len()).rev() {
                    let j = self.rng.below_incl(i as u32) as usize;
                    pool.swap(i, j);
                }
                pool.truncate((scales.len() * 2).min(goods_at.len()));
                let mut wants = Vec::new();
                for (k, &scale) in scales.iter().enumerate() {
                    let pair = pool.iter().skip(k * 2).take(2);
                    wants.push((scale, pair.map(|kind| kind.weight()).sum::<u32>()));
                }
                // Laid out of the order they answer in.
                for i in (1..pool.len()).rev() {
                    let j = self.rng.below_incl(i as u32) as usize;
                    pool.swap(i, j);
                }
                for (kind, pos) in pool.into_iter().zip(goods_at) {
                    let find = Find {
                        count: 1,
                        ..Find::plain(kind)
                    };
                    self.put(find, ItemLocation::Ground(pos));
                }
                Laid::Scales {
                    scales: wants,
                    gate,
                    wakers,
                }
            }
            None => Laid::Plain,
        }
    }

    /// Lays a named piece in a structure's storage.
    fn lay_piece(&mut self, def: &TombDef, piece: &str, into: StructureId) {
        let Some(p) = def.piece(piece) else {
            return;
        };
        let Some(storage) = self.structure(into).container else {
            return;
        };
        let find = Find {
            notable: true,
            count: 1,
            ..Find::made(p.kind, p.make)
        };
        let at = self.structure(into).pos;
        let laid = self
            .put(find, ItemLocation::Container(storage))
            .or_else(|| self.put(find, ItemLocation::Ground(at)));
        if let Some(item) = laid {
            self.items[item.0 as usize].piece = Some(p.id.clone());
        }
    }

    /// The tomb a structure is part of, by its place in the list.
    fn tomb_of(&self, id: StructureId) -> Option<usize> {
        self.tombs.placed.iter().position(|p| match &p.laid {
            Laid::Riddle { ear, .. } => *ear == id,
            Laid::Scales { scales, .. } => scales.iter().any(|(s, _)| *s == id),
            Laid::Plain => false,
        })
    }

    /// What may be done at a part of a tomb.
    pub fn tomb_acts(&self, id: StructureId) -> Vec<TombAct> {
        let Some(n) = self.tomb_of(id) else {
            return Vec::new();
        };
        let p = &self.tombs.placed[n];
        match &p.laid {
            Laid::Riddle { .. } => vec![TombAct::Listen, TombAct::Answer],
            Laid::Scales { .. } if !p.solved => vec![TombAct::Loose],
            _ => Vec::new(),
        }
    }

    /// Works a part of a tomb.
    pub(crate) fn tomb_act(
        &mut self,
        id: StructureId,
        act: TombAct,
        events: &mut Vec<Event>,
    ) -> u32 {
        let at = self.structure(id).pos;
        let Some(n) = self.tomb_of(id) else {
            return cost::FREE;
        };
        if !self.player().pos.is_adjacent(at) || !self.tomb_acts(id).contains(&act) {
            say(events, "You can't reach that from here.");
            return cost::FREE;
        }
        match act {
            TombAct::Listen => self.listen_at_ear(n, events),
            TombAct::Answer => self.answer_ear(n, events),
            TombAct::Loose => self.loose_beams(n, events),
        }
    }

    fn listen_at_ear(&mut self, n: usize, events: &mut Vec<Event>) -> u32 {
        let p = &self.tombs.placed[n];
        let Laid::Riddle { riddle, heard, .. } = p.laid else {
            return cost::FREE;
        };
        let Some(def) = tomb(&p.id) else {
            return cost::FREE;
        };
        let line = if p.solved {
            def.text().line("listen_done").to_string()
        } else {
            let says = &def.text().riddles[riddle as usize].says;
            let key = if heard { "listen_again" } else { "listen" };
            def.text().line(key).replace("{riddle}", says)
        };
        if let Laid::Riddle { heard, .. } = &mut self.tombs.placed[n].laid {
            *heard = true;
        }
        events.push(Event::Whisper(line));
        cost::LISTEN
    }

    fn answer_ear(&mut self, n: usize, events: &mut Vec<Event>) -> u32 {
        let p = &self.tombs.placed[n];
        let Laid::Riddle {
            ear,
            reliquary,
            riddle,
            heard,
        } = p.laid
        else {
            return cost::FREE;
        };
        let Some(def) = tomb(&p.id) else {
            return cost::FREE;
        };
        if p.solved {
            say(events, def.text().line("done"));
            return cost::FREE;
        }
        if !heard {
            say(events, def.text().line("deaf"));
            return cost::FREE;
        }
        let laid: Vec<ItemId> = self
            .structure(ear)
            .container
            .map(|c| {
                self.container(c)
                    .items()
                    .into_iter()
                    .map(|(i, _, _)| i)
                    .collect()
            })
            .unwrap_or_default();
        match laid.as_slice() {
            [] => {
                say(events, def.text().line("empty"));
                cost::FREE
            }
            [one] => {
                let kind = self.item(*one).kind;
                let thing = kind.name();
                if kind == def.text().riddles[riddle as usize].answer {
                    self.tombs.placed[n].solved = true;
                    let r = &mut self.structures[reliquary.0 as usize];
                    r.state = OpenState::Open;
                    events.push(Event::Whisper(
                        def.text().line("right").replace("{thing}", thing),
                    ));
                    let at = self.structure(reliquary).pos;
                    self.make_noise(at, 2, Sound::LidOpen, ActorId::PLAYER, true, events);
                } else {
                    self.tombs.placed[n].wrong += 1;
                    events.push(Event::Whisper(
                        def.text().line("wrong").replace("{thing}", thing),
                    ));
                    self.add_dread(WRONG_DREAD, events);
                    self.whisperer_comes(None, events);
                }
                cost::OPEN_CLOSE
            }
            _ => {
                events.push(Event::Whisper(def.text().line("handful").to_string()));
                cost::FREE
            }
        }
    }

    /// What lies in a pan, in tenths of a stone.
    pub fn in_pan(&self, scale: StructureId) -> u32 {
        self.structure(scale).container.map_or(0, |c| {
            self.container(c)
                .items()
                .into_iter()
                .map(|(i, _, _)| self.item(i).weight())
                .sum()
        })
    }

    fn loose_beams(&mut self, n: usize, events: &mut Vec<Event>) -> u32 {
        let p = &self.tombs.placed[n];
        let Laid::Scales {
            scales,
            gate,
            wakers,
        } = p.laid.clone()
        else {
            return cost::FREE;
        };
        let Some(def) = tomb(&p.id) else {
            return cost::FREE;
        };
        let words = def.text();
        let here = self.player().pos;
        self.make_noise(here, CHAINS, Sound::GateLift, ActorId::PLAYER, true, events);
        let mut report = Vec::new();
        for (k, (scale, want)) in scales.iter().enumerate() {
            let has = self.in_pan(*scale);
            let key = match has.cmp(want) {
                std::cmp::Ordering::Greater => "sinks",
                std::cmp::Ordering::Less => "rises",
                std::cmp::Ordering::Equal => "holds",
            };
            report.push(words.line(key).replace("{nth}", nth(k)));
        }
        if scales.iter().all(|(s, want)| self.in_pan(*s) == *want) {
            self.tombs.placed[n].solved = true;
            self.structures[gate.0 as usize].state = OpenState::Open;
            for (scale, _) in &scales {
                self.structures[scale.0 as usize].state = OpenState::Open;
            }
            say(events, words.line("loose_right"));
            return cost::OPEN_CLOSE;
        }
        let mut text = report.join(", ");
        if let Some(first) = text.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        say(events, words.line("loose_wrong").replace("{report}", &text));
        self.tombs.placed[n].wrong += 1;
        self.add_dread(WRONG_DREAD, events);
        if self.tombs.placed[n].wrong == WAKE_ON {
            let tier = self.tombs.sockets[self.tombs.placed[n].socket].tier;
            self.wake_weighers(&wakers, tier, events);
            say(events, words.line("wake"));
        }
        cost::OPEN_CLOSE
    }

    /// The stone keepers of a tomb step down and become its dead.
    fn wake_weighers(&mut self, wakers: &[StructureId], tier: u8, events: &mut Vec<Event>) {
        let kind = if tier >= 3 {
            ActorKind::Shambler
        } else {
            ActorKind::BoneWalker
        };
        for &w in wakers {
            let at = self.structure(w).pos;
            self.structures[w.0 as usize].gone = true;
            if let Some(a) = self.spawn_actor(kind, at) {
                events.push(Event::Spotted(a));
            }
        }
    }

    /// Words for a part of a tomb that the plain words of its kind do
    /// not have: the weight a scale wants, the ear, the reliquary.
    pub(crate) fn tomb_note(&self, id: StructureId) -> Option<String> {
        for p in &self.tombs.placed {
            let def = tomb(&p.id)?;
            let words = def.text();
            match &p.laid {
                Laid::Riddle { ear, reliquary, .. } => {
                    if *ear == id {
                        return Some(words.line("ear").to_string());
                    }
                    if *reliquary == id {
                        let key = if self.structure(id).state == OpenState::Open {
                            "reliquary_open"
                        } else {
                            "reliquary"
                        };
                        return Some(words.line(key).to_string());
                    }
                }
                Laid::Scales { scales, wakers, .. } => {
                    if let Some((_, want)) = scales.iter().find(|(s, _)| *s == id) {
                        let mut line = words
                            .line("scale")
                            .replace("{weight}", &weight_marks(*want));
                        if p.solved {
                            line.push(' ');
                            line.push_str(words.line("level"));
                        }
                        return Some(line);
                    }
                    if wakers.contains(&id) {
                        return Some(words.line("waker").to_string());
                    }
                }
                Laid::Plain => {}
            }
        }
        None
    }

    /// The first time the looter stands in a tomb, it says what it is.
    pub(crate) fn tomb_turn(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        for n in 0..self.tombs.placed.len() {
            let p = &self.tombs.placed[n];
            if p.entered || !self.tombs.sockets[p.socket].holds(here) {
                continue;
            }
            let Some(def) = tomb(&p.id) else {
                continue;
            };
            self.tombs.placed[n].entered = true;
            say(events, def.text().enter.clone());
        }
    }

    /// A reliquary opens only to its answer.
    pub(crate) fn reliquary_shut(&self, id: StructureId) -> Option<String> {
        self.tombs.placed.iter().find_map(|p| match &p.laid {
            Laid::Riddle { reliquary, .. } if *reliquary == id => {
                Some(tomb(&p.id)?.text().line("shut").to_string())
            }
            _ => None,
        })
    }

    /// The tile just inside a laid tomb's way in: for the test scripts.
    pub fn tomb_door(&self, id: &str) -> Option<GridPos> {
        let p = self.tombs.placed.iter().find(|p| p.id == id)?;
        let socket = &self.tombs.sockets[p.socket];
        let def = tomb(id)?;
        let (x, y, w, h) = socket.rect();
        socket
            .spots(def)
            .into_iter()
            .filter(|(g, _)| *g == 'X')
            .flat_map(|(_, door)| {
                crate::stamp::DIR4
                    .into_iter()
                    .map(move |(dx, dy)| door.offset(dx, dy))
            })
            .find(|pos| {
                pos.x > x
                    && pos.y > y
                    && pos.x < x + w - 1
                    && pos.y < y + h - 1
                    && self.is_passable(*pos)
            })
    }

    /// A free tile beside a part of a laid tomb: "ear", "reliquary",
    /// "scale" (the first), "gate". For the test scripts.
    pub fn tomb_part_spot(&self, id: &str, part: &str) -> Option<GridPos> {
        let p = self.tombs.placed.iter().find(|p| p.id == id)?;
        let thing = match (&p.laid, part) {
            (Laid::Riddle { ear, .. }, "ear") => *ear,
            (Laid::Riddle { reliquary, .. }, "reliquary") => *reliquary,
            (Laid::Scales { scales, .. }, "scale") => scales.first()?.0,
            (Laid::Scales { gate, .. }, "gate") => *gate,
            _ => return None,
        };
        let at = self.structure(thing).pos;
        let socket = &self.tombs.sockets[p.socket];
        crate::geom::Dir8::ALL
            .into_iter()
            .map(|d| at.offset(d.delta().0, d.delta().1))
            .find(|pos| {
                socket.holds(*pos) && self.is_passable(*pos) && self.actor_at(*pos).is_none()
            })
    }

    /// How the tombs of the field stand, one per line part: for the test
    /// scripts.
    pub fn tomb_line(&self) -> String {
        let parts: Vec<String> = self
            .tombs
            .placed
            .iter()
            .map(|p| {
                format!(
                    "{} entered {} solved {} wrong {}",
                    p.id, p.entered, p.solved, p.wrong
                )
            })
            .collect();
        format!("sockets {}; {}", self.tombs.sockets.len(), parts.join("; "))
    }

    /// The tombs laid in this field, by id.
    pub fn tombs_laid(&self) -> Vec<String> {
        self.tombs.placed.iter().map(|p| p.id.clone()).collect()
    }

    /// What is wrong with the tombs of a field: each placed tomb sits
    /// in a socket its size, every part of it was laid, its way in can
    /// be reached from the rest of its level, and its answer lies inside
    /// it.
    pub fn tomb_problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (k, p) in self.tombs.placed.iter().enumerate() {
            let what = format!("tomb {k} ({})", p.id);
            let Some(def) = tomb(&p.id) else {
                out.push(format!("{what}: not in the library"));
                continue;
            };
            let Some(socket) = self.tombs.sockets.get(p.socket) else {
                out.push(format!("{what}: no socket"));
                continue;
            };
            if socket.size != def.socket || socket.tomb.as_deref() != Some(def.id.as_str()) {
                out.push(format!("{what}: it does not fit its socket"));
            }
            if p.laid == Laid::Plain && def.puzzle.is_some() {
                out.push(format!("{what}: its puzzle was not laid"));
            }
            // From the tile outside its way in, every part can be walked
            // to with the tomb's own gate up and nothing but tools.
            let (x, y, w, h) = socket.rect();
            let level = socket.level as usize;
            let inside =
                |pos: GridPos| pos.x > x && pos.y > y && pos.x < x + w - 1 && pos.y < y + h - 1;
            // The tile of its way in that was opened: a bricked doorway.
            let door = socket
                .spots(def)
                .into_iter()
                .filter(|(g, _)| *g == 'X')
                .map(|(_, pos)| pos)
                .find(|pos| {
                    self.levels[level]
                        .cell(pos.x, pos.y)
                        .is_some_and(|c| c.tile.is_walkable())
                });
            let Some(door) = door else {
                out.push(format!("{what}: no way in"));
                continue;
            };
            let outside = crate::geom::Dir8::ALL
                .into_iter()
                .map(|d| {
                    let (dx, dy) = d.delta();
                    door.offset(dx, dy)
                })
                .find(|pos| {
                    !socket.holds(*pos)
                        && self.levels[level]
                            .cell(pos.x, pos.y)
                            .is_some_and(|c| c.tile.is_walkable())
                });
            let Some(outside) = outside else {
                out.push(format!("{what}: its way in opens on rock"));
                continue;
            };
            let steps = self.fair_steps(outside, &[], None, u32::MAX);
            let reached = |pos: GridPos| {
                steps.contains_key(&(pos.x, pos.y))
                    || crate::geom::Dir8::ALL.into_iter().any(|d| {
                        let (dx, dy) = d.delta();
                        steps.contains_key(&(pos.x + dx, pos.y + dy))
                    })
            };
            let parts: Vec<StructureId> = match &p.laid {
                Laid::Riddle { ear, reliquary, .. } => vec![*ear, *reliquary],
                Laid::Scales { scales, gate, .. } => {
                    let mut v: Vec<StructureId> = scales.iter().map(|(s, _)| *s).collect();
                    v.push(*gate);
                    v
                }
                Laid::Plain => Vec::new(),
            };
            for part in parts {
                let st = self.structure(part);
                if st.gone || !socket.holds(st.pos) || !reached(st.pos) {
                    out.push(format!(
                        "{what}: its {} cannot be reached from the way in",
                        st.kind.name()
                    ));
                }
            }
            // The answer is laid inside the tomb.
            match &p.laid {
                Laid::Riddle { riddle, .. } => {
                    let answer = def.text().riddles[*riddle as usize].answer;
                    let lies = self.items.iter().any(|item| {
                        item.kind == answer
                            && matches!(item.location, ItemLocation::Ground(pos)
                                if pos.level == level && inside(pos) && reached(pos))
                    });
                    if !lies {
                        out.push(format!("{what}: the answer does not lie in the tomb"));
                    }
                }
                Laid::Scales { scales, .. } => {
                    let mut weights: Vec<u32> = self
                        .items
                        .iter()
                        .filter(|item| {
                            matches!(item.location, ItemLocation::Ground(pos)
                                if pos.level == level && inside(pos))
                        })
                        .map(|item| item.weight())
                        .collect();
                    weights.sort_unstable();
                    let wanted: u32 = scales.iter().map(|(_, w)| w).sum();
                    if weights.iter().sum::<u32>() < wanted || wanted == 0 {
                        out.push(format!("{what}: its goods do not weigh what its pans want"));
                    }
                }
                Laid::Plain => {}
            }
        }
        out
    }
}

const NUMBERS: [&str; 13] = [
    "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven",
    "twelve",
];

/// A weight in the marks cut on a bronze weight: a stroke a stone and a
/// notch a half.
pub fn weight_marks(tenths: u32) -> String {
    let stones = tenths / 10;
    let half = tenths % 10 >= 5;
    let strokes = match stones {
        0 => String::new(),
        1 => "one stroke".to_string(),
        n => format!("{} strokes", NUMBERS.get(n as usize).unwrap_or(&"many")),
    };
    match (strokes.is_empty(), half) {
        (true, true) => "a single notch".to_string(),
        (true, false) => "nothing at all".to_string(),
        (false, true) => format!("{strokes} and a notch"),
        (false, false) => strokes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::FieldParams;

    #[test]
    fn the_library_loads_and_every_map_is_sound() {
        assert!(tombs().len() >= 2);
        for t in tombs() {
            assert_eq!(t.stamp().grid().w, t.socket.stamp().grid().w, "{}", t.id);
            assert!(!t.text().name.is_empty());
        }
    }

    #[test]
    fn a_map_off_its_footprint_or_with_a_stray_glyph_is_refused() {
        let words = include_str!("../../../data/text/tombs.ron");
        let good = include_str!("../../../data/tombs/mothers_ear.ron").to_string();
        let files = |s: String| vec![("mothers_ear".to_string(), s)];
        assert!(parse(&files(good.clone()), words).is_ok());
        let narrow = good.replace("\"#4.........4#\"", "\"#4........4#\"");
        assert!(parse(&files(narrow), words).unwrap_err().contains("edge"));
        let tall = good.replace(
            "\"######X######\",",
            "\"#...........#\",\n\"######X######\",",
        );
        assert!(parse(&files(tall), words)
            .unwrap_err()
            .contains("is 13 by 10"));
        let stray = good.replace(
            "\"#...........#\",\n        \"#.3...2",
            "\"#....S......#\",\n        \"#.3...2",
        );
        assert!(parse(&files(stray), words).unwrap_err().contains("'S'"));
    }

    #[test]
    fn weights_are_cut_as_strokes_and_notches() {
        assert_eq!(weight_marks(65), "six strokes and a notch");
        assert_eq!(weight_marks(10), "one stroke");
        assert_eq!(weight_marks(5), "a single notch");
    }

    use crate::action::{Action, ItemDest};
    use crate::geom::Dir8;
    use crate::world::{Interaction, InteractionTarget};

    fn barrows(seed: u64, taken: &[&str]) -> World {
        let b = crate::background::Background::Warrior;
        let mut w = World::new_game_in(
            seed,
            "Ansa",
            b.character(),
            Some(b),
            &FieldParams {
                profile: "barrow_field".into(),
                ring: "near".into(),
                tombs_taken: taken.iter().map(|t| t.to_string()).collect(),
            },
            &mut |_| {},
        );
        w.no_wandering = true;
        w
    }

    fn placed(w: &World, id: &str) -> usize {
        w.tombs
            .placed
            .iter()
            .position(|p| p.id == id)
            .unwrap_or_else(|| panic!("no {id} in {:?}", w.tombs_laid()))
    }

    fn said(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) | Event::Whisper(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Stands the looter on open floor beside a thing.
    fn beside(w: &mut World, pos: GridPos) {
        let at = Dir8::ALL
            .into_iter()
            .map(|d| pos.offset(d.delta().0, d.delta().1))
            .find(|p| w.is_passable(*p) && w.actor_at(*p).is_none())
            .expect("room beside it");
        w.player_mut().pos = at;
        w.player_mut().dread = 0;
        w.refresh_sight();
    }

    fn act(w: &mut World, id: StructureId, act: TombAct) -> String {
        let at = w.structure(id).pos;
        beside(w, at);
        said(&w.perform(Action::Interact(
            InteractionTarget::Structure(id),
            Interaction::Tomb(act),
        )))
    }

    /// Picks a thing up off the floor and lays it in a storage.
    fn carry(w: &mut World, item: ItemId, into: StructureId) {
        let lies = w.item_pos(item).expect("lying somewhere");
        beside(w, lies);
        let pack = w.carried_storages()[0];
        let out = said(&w.perform(Action::MoveItem(item, ItemDest::Container(pack, None))));
        assert!(
            matches!(w.item(item).location, ItemLocation::Container(c) if c == pack),
            "{out}"
        );
        let at = w.structure(into).pos;
        beside(w, at);
        let storage = w.structure(into).container.expect("it holds things");
        w.perform(Action::MoveItem(item, ItemDest::Container(storage, None)));
        assert!(
            matches!(w.item(item).location, ItemLocation::Container(c) if c == storage),
            "{:?} did not go in",
            w.item(item).kind
        );
    }

    fn lying_in(w: &World, n: usize) -> Vec<ItemId> {
        let socket = &w.tombs.sockets[w.tombs.placed[n].socket];
        w.items
            .iter()
            .enumerate()
            .filter(|(_, i)| matches!(i.location, ItemLocation::Ground(p) if socket.holds(p)))
            .map(|(k, _)| ItemId(k as u32))
            .collect()
    }

    #[test]
    fn the_ear_asks_a_riddle_and_the_right_thing_in_its_bowl_opens_the_reliquary() {
        let mut w = barrows(0, &[]);
        assert!(w.tomb_problems().is_empty(), "{:?}", w.tomb_problems());
        let n = placed(&w, "mothers_ear");
        let Laid::Riddle {
            ear,
            reliquary,
            riddle,
            ..
        } = w.tombs.placed[n].laid.clone()
        else {
            panic!("not a riddle");
        };
        let words = tomb("mothers_ear").unwrap().text();
        let answer = words.riddles[riddle as usize].answer;
        // Five things lie about the room, and one of them answers.
        let things = lying_in(&w, n);
        assert_eq!(things.len(), 5);
        assert!(things.iter().any(|i| w.item(*i).kind == answer));
        // The reliquary will not open, and the ear will not hear an
        // answer before it has been listened to.
        let at = w.structure(reliquary).pos;
        beside(&mut w, at);
        let shut = said(&w.perform(Action::Interact(
            InteractionTarget::Structure(reliquary),
            Interaction::Rummage,
        )));
        assert!(shut.contains("no lock to pick"), "{shut}");
        assert!(act(&mut w, ear, TombAct::Answer).contains("listened to first"));
        let heard = act(&mut w, ear, TombAct::Listen);
        assert!(
            heard.contains(&words.riddles[riddle as usize].says),
            "{heard}"
        );
        assert!(act(&mut w, ear, TombAct::Answer).contains("empty"));

        let mut wrong = w.clone();
        let other = things
            .iter()
            .copied()
            .find(|i| wrong.item(*i).kind != answer)
            .unwrap();
        carry(&mut wrong, other, ear);
        let hiss = act(&mut wrong, ear, TombAct::Answer);
        assert!(hiss.contains("hiss"), "{hiss}");
        assert!(wrong.whisperer().is_some());
        assert_eq!(wrong.structure(reliquary).state, OpenState::Closed);

        let right = things
            .iter()
            .copied()
            .find(|i| w.item(*i).kind == answer)
            .unwrap();
        carry(&mut w, right, ear);
        let yes = act(&mut w, ear, TombAct::Answer);
        assert!(yes.contains("Yes"), "{yes}");
        assert!(w.whisperer().is_none());
        assert_eq!(w.structure(reliquary).state, OpenState::Open);
        let storage = w.structure(reliquary).container.unwrap();
        let (torc, _, _) = w.container(storage).items()[0];
        assert_eq!(w.item(torc).display_name(), "the Listener's Torc");
        assert!(w.item(torc).notable);
        assert!(act(&mut w, ear, TombAct::Answer).contains("said all"));
    }

    #[test]
    fn the_scales_level_with_the_goods_of_the_hall_lift_the_grate_and_wrong_ones_wake_its_weighers()
    {
        let mut w = barrows(0, &[]);
        let n = placed(&w, "weighing_hall");
        let Laid::Scales {
            scales,
            gate,
            wakers,
        } = w.tombs.placed[n].laid.clone()
        else {
            panic!("not scales");
        };
        assert_eq!(scales.len(), 3);
        assert!(w.structure(gate).blocks_movement());
        let note = {
            let at = w.structure(scales[0].0).pos;
            beside(&mut w, at);
            said(&w.perform(Action::Interact(
                InteractionTarget::Structure(scales[0].0),
                Interaction::Examine,
            )))
        };
        assert!(note.contains(&weight_marks(scales[0].1)), "{note}");

        // The goods of the hall answer: some way of sharing them out
        // brings every pan level.
        let goods = lying_in(&w, n);
        assert_eq!(goods.len(), 6);
        let weights: Vec<u32> = goods.iter().map(|i| w.item(*i).weight()).collect();
        let mut share = None;
        for code in 0..3u32.pow(6) {
            let pan = |k: usize| (code / 3u32.pow(k as u32) % 3) as usize;
            let level = (0..3).all(|p| {
                (0..6)
                    .filter(|&k| pan(k) == p)
                    .map(|k| weights[k])
                    .sum::<u32>()
                    == scales[p].1
            });
            if level {
                share = Some((0..6).map(pan).collect::<Vec<_>>());
                break;
            }
        }
        let share = share.expect("the goods of the hall can level its scales");

        // Three wrong loosings wake the weighers.
        let mut wrong = w.clone();
        for k in 0..3 {
            let out = act(&mut wrong, scales[0].0, TombAct::Loose);
            assert!(out.contains("pan kicks up"), "{out}");
            assert_eq!(wrong.tombs.placed[n].wrong, k + 1);
        }
        assert!(wakers.iter().all(|s| wrong.structure(*s).gone));
        let risen = wrong
            .actors()
            .filter(|(_, a)| {
                a.alive && a.kind == ActorKind::BoneWalker || a.kind == ActorKind::Shambler
            })
            .count();
        assert!(risen >= 2);

        for (k, item) in goods.iter().enumerate() {
            carry(&mut w, *item, scales[share[k]].0);
        }
        let out = act(&mut w, scales[1].0, TombAct::Loose);
        assert!(out.contains("level, every one"), "{out}");
        assert_eq!(w.structure(gate).state, OpenState::Open);
        assert!(!w.structure(gate).blocks_movement());
        assert!(w.tomb_acts(scales[0].0).is_empty());
        // Behind the grate the assayer lies with the chain.
        let socket = w.tombs.sockets[w.tombs.placed[n].socket].clone();
        let coffin = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Sarcophagus && socket.holds(s.pos))
            .map(|(id, _)| id)
            .expect("a coffin in the inner room");
        let storage = w.structure(coffin).container.unwrap();
        let chain = w
            .container(storage)
            .items()
            .into_iter()
            .map(|(i, _, _)| i)
            .find(|i| w.item(*i).piece.is_some())
            .expect("the chain");
        assert_eq!(w.item(chain).display_name(), "the Assayer's Chain");
    }

    #[test]
    fn a_tomb_is_laid_once_and_a_field_told_of_it_lays_another_or_none() {
        let w = barrows(0, &[]);
        let laid = w.tombs_laid();
        assert!(laid.contains(&"mothers_ear".to_string()));
        assert_eq!(
            laid.len(),
            laid.iter().collect::<std::collections::HashSet<_>>().len()
        );
        let again = barrows(0, &["mothers_ear", "weighing_hall"]);
        assert!(again.tombs_laid().is_empty());
        // Its sockets are still cut, as plain rooms.
        assert!(!again.tombs.sockets.is_empty());
        assert!(again.tombs.sockets.iter().all(|s| s.tomb.is_none()));
    }

    #[test]
    fn fields_keep_sockets_by_their_kind() {
        for (profile, ring, most) in [("barrow_field", "near", 3), ("maze_field", "middle", 6)] {
            for seed in 0..2 {
                let w = crate::field::generate(
                    seed,
                    &FieldParams {
                        profile: profile.into(),
                        ring: ring.into(),
                        ..Default::default()
                    },
                );
                let n = w.tombs.sockets.len();
                assert!((1..=most).contains(&n), "{profile} {seed}: {n} sockets");
                let in_maze = w
                    .tombs
                    .sockets
                    .iter()
                    .filter(|s| s.level as usize == crate::maze::MAZE)
                    .count();
                if profile == "maze_field" {
                    assert!(
                        (1..=2).contains(&in_maze),
                        "{profile} {seed}: {in_maze} in the maze"
                    );
                } else {
                    assert_eq!(in_maze, 0);
                }
                assert!(w.tomb_problems().is_empty(), "{:?}", w.tomb_problems());
            }
        }
    }

    #[test]
    fn a_region_lays_each_tomb_in_one_field_at_most() {
        let mut region = crate::region::Region::new(5);
        let mut all: Vec<String> = Vec::new();
        for slot in 0..4 {
            let params = region.params(slot);
            let w = crate::field::generate(region.slots[slot].seed, &params);
            let laid = w.tombs_laid();
            for id in &laid {
                assert!(!all.contains(id), "{id} again in field {slot}");
                all.push(id.clone());
            }
            region.note_tombs(slot, laid);
        }
        assert!(!all.is_empty());
        assert_eq!(region.tombs.len(), all.len());
    }

    #[test]
    #[ignore]
    fn count_sockets() {
        for profile in ["barrow_field", "maze_field", "deep_field"] {
            for seed in 0..6 {
                let ring = if profile == "deep_field" {
                    "far"
                } else {
                    "near"
                };
                let w = crate::field::generate(
                    seed,
                    &FieldParams {
                        profile: profile.into(),
                        ring: ring.into(),
                        ..Default::default()
                    },
                );
                let small = w
                    .tombs
                    .sockets
                    .iter()
                    .filter(|s| s.size == SocketSize::Small)
                    .count();
                let large = w
                    .tombs
                    .sockets
                    .iter()
                    .filter(|s| s.size == SocketSize::Large)
                    .count();
                let lvl: Vec<(u8, Option<String>)> = w
                    .tombs
                    .sockets
                    .iter()
                    .map(|s| (s.level, s.tomb.clone()))
                    .collect();
                println!("{profile} {seed}: small {small} large {large} {lvl:?}");
            }
        }
    }
}
