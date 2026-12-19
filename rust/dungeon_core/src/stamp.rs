//! Chamber stamps and the field files: the hand-drawn rooms the generator
//! builds crypts from, the kinds of field and the mounds on them. The
//! format is described in `data/stamps/README.md` and
//! `data/fields/README.md`, and checked by `tools/barrow_data`.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::loot::Rank;

/// How the checker treats a glyph. The game maps each glyph to a tile or a
/// structure of its own; this is only what matters for walking through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// Not part of the stamp.
    Outside,
    /// Never walked through.
    Solid,
    /// Walked through freely.
    Open,
    /// Walked through at a price: a tool, a search, a climb.
    Obstacle,
    /// A structure standing on the stamp's ground. Counted as in the way.
    Furniture,
}

/// What a glyph is to someone walking through the stamp.
pub fn class_of(ch: char) -> Class {
    match ch {
        ' ' => Class::Outside,
        '#' | 'N' | 'F' | 'o' => Class::Solid,
        '.' | ',' | '~' | '+' | '\'' | 'e' | 'E' | '<' | '>' | 'm' | '^' | 'g' | 'h' | '@' => {
            Class::Open
        }
        '=' | '%' | 'X' | '?' | 'G' | ':' => Class::Obstacle,
        'S' | 'U' | 'C' | 'A' | 'T' | 'P' | 'K' | 'L' | 'H' | 't' | '*' | 'd' => Class::Furniture,
        _ => Class::Solid,
    }
}

/// Glyphs that are a way in or out when they sit on the stamp's edge.
pub const EXIT_GLYPHS: &[char] = &['e', 'E', '+', '\'', 'X', '?', 'G', '%'];

/// A stamp's rows as a rectangle of characters.
#[derive(Debug, Clone)]
pub struct Grid {
    pub w: i32,
    pub h: i32,
    cells: Vec<char>,
}

pub const DIR4: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// A way in or out: one or more exit glyphs side by side on the same edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exit {
    pub tiles: Vec<(i32, i32)>,
    /// Unit step that leaves the stamp.
    pub facing: (i32, i32),
    pub glyph: char,
}

impl Grid {
    pub fn from_rows(rows: &[String]) -> Grid {
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32;
        let h = rows.len() as i32;
        let mut cells = Vec::with_capacity((w * h) as usize);
        for row in rows {
            let before = cells.len();
            cells.extend(row.chars());
            let short = w as usize - (cells.len() - before);
            cells.extend(std::iter::repeat_n(' ', short));
        }
        Grid { w, h, cells }
    }

    pub fn at(&self, x: i32, y: i32) -> char {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            ' '
        } else {
            self.cells[(y * self.w + x) as usize]
        }
    }

    pub fn class(&self, x: i32, y: i32) -> Class {
        class_of(self.at(x, y))
    }

    pub fn positions(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        (0..self.h).flat_map(move |y| (0..self.w).map(move |x| (x, y)))
    }

    pub fn count(&self, ch: char) -> usize {
        self.cells.iter().filter(|&&c| c == ch).count()
    }

    pub fn find(&self, ch: char) -> Vec<(i32, i32)> {
        self.positions()
            .filter(|&(x, y)| self.at(x, y) == ch)
            .collect()
    }

    /// Tiles a looter can stand on once every obstacle is dealt with.
    pub fn open_area(&self) -> usize {
        self.positions()
            .filter(|&(x, y)| matches!(self.class(x, y), Class::Open | Class::Obstacle))
            .count()
    }

    /// The direction in which this tile leaves the stamp, if it is on the
    /// edge with open ground straight behind it.
    pub fn exit_facing(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        if !EXIT_GLYPHS.contains(&self.at(x, y)) {
            return None;
        }
        let out: Vec<(i32, i32)> = DIR4
            .iter()
            .copied()
            .filter(|&(dx, dy)| self.class(x + dx, y + dy) == Class::Outside)
            .collect();
        match out.as_slice() {
            [(dx, dy)] => Some((*dx, *dy)),
            _ => None,
        }
    }

    /// Exits, with neighbours on the same edge merged into one opening.
    pub fn exits(&self) -> Vec<Exit> {
        let mut seen = vec![false; self.cells.len()];
        let mut exits = Vec::new();
        for (x, y) in self.positions() {
            let i = (y * self.w + x) as usize;
            if seen[i] {
                continue;
            }
            let Some(facing) = self.exit_facing(x, y) else {
                continue;
            };
            let glyph = self.at(x, y);
            // Walk along the edge, at right angles to the facing.
            let (sx, sy) = (facing.1.abs(), facing.0.abs());
            let mut tiles = Vec::new();
            let (mut cx, mut cy) = (x, y);
            while self.exit_facing(cx, cy) == Some(facing) && self.at(cx, cy) == glyph {
                seen[(cy * self.w + cx) as usize] = true;
                tiles.push((cx, cy));
                cx += sx;
                cy += sy;
            }
            exits.push(Exit {
                tiles,
                facing,
                glyph,
            });
        }
        exits
    }

    /// Every tile reachable from `start` in four directions over tiles that
    /// `pass` accepts. `start` itself is always included.
    pub fn flood(&self, start: &[(i32, i32)], pass: impl Fn(char, Class) -> bool) -> Vec<bool> {
        let mut seen = vec![false; self.cells.len()];
        let mut queue = VecDeque::new();
        for &(x, y) in start {
            seen[(y * self.w + x) as usize] = true;
            queue.push_back((x, y));
        }
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in DIR4 {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= self.w || ny >= self.h {
                    continue;
                }
                let i = (ny * self.w + nx) as usize;
                if seen[i] {
                    continue;
                }
                if pass(self.at(nx, ny), self.class(nx, ny)) {
                    seen[i] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
        seen
    }

    pub fn reached(&self, seen: &[bool], x: i32, y: i32) -> bool {
        seen[(y * self.w + x) as usize]
    }

    /// The grid turned a quarter turn clockwise `turns` times, and mirrored
    /// left to right first if asked.
    pub fn transformed(&self, turns: u8, mirror: bool) -> Grid {
        let mut g = self.clone();
        if mirror {
            let mut cells = Vec::with_capacity(g.cells.len());
            for y in 0..g.h {
                for x in (0..g.w).rev() {
                    cells.push(g.at(x, y));
                }
            }
            g.cells = cells;
        }
        for _ in 0..turns % 4 {
            let (w, h) = (g.h, g.w);
            let mut cells = Vec::with_capacity(g.cells.len());
            for y in 0..h {
                for x in 0..w {
                    cells.push(g.at(y, g.h - 1 - x));
                }
            }
            g = Grid { w, h, cells };
        }
        g
    }

    pub fn rows(&self) -> Vec<String> {
        (0..self.h)
            .map(|y| (0..self.w).map(|x| self.at(x, y)).collect())
            .collect()
    }
}

// ------------------------------------------------------------------ files

/// One file of stamps.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StampSet {
    pub id: String,
    pub description: String,
    pub stamps: Vec<Stamp>,
}

/// One hand-drawn room.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stamp {
    pub id: String,
    pub name: String,
    pub role: Role,
    #[serde(default = "all_tiers")]
    pub tiers: (u8, u8),
    #[serde(default = "default_weight")]
    pub weight: u32,
    #[serde(default)]
    pub ranks: Vec<Rank>,
    #[serde(default)]
    pub ground: Ground,
    #[serde(default = "yes")]
    pub rotate: bool,
    #[serde(default = "yes")]
    pub mirror: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    pub rows: Vec<String>,
}

fn all_tiers() -> (u8, u8) {
    (1, 5)
}
fn default_weight() -> u32 {
    10
}
fn yes() -> bool {
    true
}

impl Stamp {
    pub fn grid(&self) -> Grid {
        Grid::from_rows(&self.rows)
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
}

/// What a layout uses a stamp for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
pub enum Role {
    Entry,
    Hall,
    Passage,
    Chamber,
    Cell,
    Tomb,
    Vault,
    Shrine,
    Descent,
    Lair,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Ground {
    #[default]
    Paved,
    Earth,
}

/// `data/fields/profiles.ron`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldProfiles {
    pub rings: Vec<Ring>,
    pub profiles: Vec<FieldProfile>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ring {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub tiers: (u8, u8),
    pub crypt_tier_bonus: u8,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldProfile {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub weight: u32,
    #[serde(default)]
    pub one_per_region: bool,
    pub rings: Vec<String>,
    pub size: (u16, u16),
    pub margin: u16,
    pub mounds: (u16, u16),
    pub mound_spacing: u16,
    pub mound_sizes: Vec<(String, u32)>,
    pub authored_sockets: (u8, u8),
    pub maze: Option<Maze>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Maze {
    pub entrances: (u8, u8),
    pub district_cell: u16,
    pub districts: (u8, u8),
    pub extra_links: (u8, u8),
    pub secret_links: (u8, u8),
    pub rooms: (u16, u16),
    pub side_crypts: (u16, u16),
    pub min_loops: u8,
    pub safe_radius: u16,
    pub deep: bool,
}

/// `data/fields/mounds.ron`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mounds {
    pub stamp_set: String,
    pub sizes: Vec<MoundSize>,
    pub states: Vec<MoundState>,
    pub other_ways: Vec<OtherWay>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OtherWay {
    pub id: String,
    pub name: String,
    pub sizes: Vec<String>,
    pub states: Vec<String>,
    pub steps: Vec<EntryStep>,
    pub collapse_chance: u32,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoundSize {
    pub id: String,
    pub name: String,
    /// Smallest and largest footprint on the surface, width by height.
    pub footprint: ((u8, u8), (u8, u8)),
    pub chambers: (u8, u8),
    pub entry: Role,
    pub chamber_roles: Vec<(Role, u32)>,
    pub ranks: Vec<(Rank, u32)>,
    pub tiers: (u8, u8),
    pub may_lead_down: u32,
    pub lair_chance: u32,
    pub examine: String,
}

/// A state a mound is found in, as the file describes it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoundState {
    pub id: String,
    pub name: String,
    pub share: u32,
    #[serde(default = "yes")]
    pub has_crypt: bool,
    pub entry_steps: Vec<EntryStep>,
    /// Shares in percent of quiet, restless and plundered burials.
    pub tombs: (u32, u32, u32),
    pub goods_value: u32,
    pub traps_armed: bool,
    pub condition: (String, String),
    pub tell: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryStep {
    pub obstacle: String,
    pub tool: Option<String>,
    pub skill: Option<String>,
    pub turns: (u32, u32),
    pub noise: Noise,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Noise {
    Silent,
    Quiet,
    Medium,
    Loud,
}

/// Everything the field generator reads.
#[derive(Debug, Clone)]
pub struct Content {
    pub crypts: StampSet,
    pub mounds: Mounds,
    pub fields: FieldProfiles,
}

const FILES: [&str; 3] = [
    "stamps/crypts.ron",
    "fields/mounds.ron",
    "fields/profiles.ron",
];

const EMBEDDED: [&str; 3] = [
    include_str!("../../../data/stamps/crypts.ron"),
    include_str!("../../../data/fields/mounds.ron"),
    include_str!("../../../data/fields/profiles.ron"),
];

fn parse<T: for<'de> Deserialize<'de>>(file: &str, text: &str) -> Result<T, String> {
    ron::from_str(text).map_err(|e| {
        format!(
            "data/{file}, line {}, column {}: {}",
            e.span.start.line, e.span.start.col, e.code
        )
    })
}

impl Content {
    pub fn parse(sources: [&str; 3]) -> Result<Content, String> {
        let content = Content {
            crypts: parse(FILES[0], sources[0])?,
            mounds: parse(FILES[1], sources[1])?,
            fields: parse(FILES[2], sources[2])?,
        };
        content.check()?;
        Ok(content)
    }

    /// What the generator relies on. The drawing rules of a stamp are
    /// the checker's business, in `tools/barrow_data`.
    fn check(&self) -> Result<(), String> {
        let bad = |file: &str, what: String| Err(format!("data/{file}: {what}"));
        for stamp in &self.crypts.stamps {
            let grid = stamp.grid();
            if grid.w < 3 || grid.h < 3 || grid.w > 44 || grid.h > 44 {
                return bad(
                    FILES[0],
                    format!("{}: a stamp is 3 to 44 tiles a side", stamp.id),
                );
            }
            if stamp.weight == 0 {
                return bad(FILES[0], format!("{}: a weight of zero", stamp.id));
            }
            if stamp.role == Role::Entry && grid.count('<') != 1 {
                return bad(FILES[0], format!("{}: an entry has one way up", stamp.id));
            }
        }
        if !self.crypts.stamps.iter().any(|s| s.role == Role::Entry) {
            return bad(FILES[0], "no entry stamp".into());
        }
        if self.mounds.sizes.is_empty() || self.mounds.states.is_empty() {
            return bad(FILES[1], "no sizes or no states".into());
        }
        for size in &self.mounds.sizes {
            let ((w0, h0), (w1, h1)) = size.footprint;
            if w0 > w1 || h0 > h1 || size.chambers.0 > size.chambers.1 || size.chambers.0 == 0 {
                return bad(FILES[1], format!("{}: a range runs backwards", size.id));
            }
            if size.ranks.is_empty() || size.ranks.iter().any(|(_, w)| *w == 0) {
                return bad(FILES[1], format!("{}: ranks need weights", size.id));
            }
        }
        for profile in &self.fields.profiles {
            for (size, _) in &profile.mound_sizes {
                if !self.mounds.sizes.iter().any(|s| s.id == *size) {
                    return bad(
                        FILES[2],
                        format!("{}: no mound size \"{size}\"", profile.id),
                    );
                }
            }
            if profile.mounds.0 > profile.mounds.1 || profile.mound_sizes.is_empty() {
                return bad(FILES[2], format!("{}: mounds", profile.id));
            }
        }
        Ok(())
    }

    pub fn profile(&self, id: &str) -> Option<&FieldProfile> {
        self.fields.profiles.iter().find(|p| p.id == id)
    }

    pub fn ring(&self, id: &str) -> Option<&Ring> {
        self.fields.rings.iter().find(|r| r.id == id)
    }
}

static CONTENT: OnceLock<Content> = OnceLock::new();

/// The stamps and field files, loaded on first use: from disk in a debug
/// build, so they can be changed without a rebuild, and from the program
/// itself otherwise.
pub fn content() -> &'static Content {
    CONTENT.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let loaded = if cfg!(debug_assertions) && dir.join(FILES[0]).exists() {
            let mut texts = Vec::new();
            for file in FILES {
                match std::fs::read_to_string(dir.join(file)) {
                    Ok(text) => texts.push(text),
                    Err(e) => panic!("The game's data does not load. data/{file}: {e}"),
                }
            }
            Content::parse(std::array::from_fn(|i| texts[i].as_str()))
        } else {
            Content::parse(EMBEDDED)
        };
        match loaded {
            Ok(content) => content,
            Err(e) => panic!("The game's data does not load. {e}"),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> Grid {
        Grid::from_rows(&rows.iter().map(|r| r.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn the_files_load_embedded_and_from_disk() {
        let c = Content::parse(EMBEDDED).expect("embedded content loads");
        assert_eq!(c.crypts.stamps.len(), 28);
        assert!(c.profile("maze_field").is_some());
        assert_eq!(c.mounds.sizes.len(), 3);
        assert_eq!(content().crypts.stamps.len(), 28);
    }

    #[test]
    fn a_bad_file_is_refused_with_its_name() {
        let broken = EMBEDDED[1].replace("chambers: (1, 1)", "chambers: (3, 1)");
        let err = Content::parse([EMBEDDED[0], &broken, EMBEDDED[2]]).unwrap_err();
        assert!(
            err.contains("fields/mounds.ron") && err.contains("cairn"),
            "{err}"
        );
        let err = Content::parse([EMBEDDED[0], "Mounds(", EMBEDDED[2]]).unwrap_err();
        assert!(err.contains("line 1"), "{err}");
    }

    #[test]
    fn neighbouring_exits_merge_into_one_opening() {
        let g = grid(&["#ee#", "#..#", "#..e", "####"]);
        let exits = g.exits();
        assert_eq!(exits.len(), 2);
        assert_eq!(exits[0].tiles, vec![(1, 0), (2, 0)]);
        assert_eq!(exits[0].facing, (0, -1));
        assert_eq!(exits[1].facing, (1, 0));
    }

    #[test]
    fn four_quarter_turns_come_back_to_the_start() {
        let g = grid(&["###", "#.e", "#S#", "###"]);
        assert_eq!(g.transformed(4, false).rows(), g.rows());
        assert_eq!(g.transformed(0, true).transformed(0, true).rows(), g.rows());
        let turned = g.transformed(1, false);
        assert_eq!((turned.w, turned.h), (4, 3));
        assert_eq!(turned.exits()[0].facing, (0, 1));
    }
}
