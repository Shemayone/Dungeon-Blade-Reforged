//! The rules the content under `data/` must keep. Each rule that fails adds
//! one line to the report; an empty report means the content is sound.

use std::collections::{BTreeMap, BTreeSet};

use crate::grid::{lookup, Class, Grid, DIR4};
use crate::schema::*;
use crate::Content;

/// The roster of the generator document. District tables may only name
/// these until the bestiary files exist; then this list gives way to them.
pub const CREATURES: &[(&str, u8)] = &[
    ("rat_pack", 1),
    ("grave_beetle", 1),
    ("bone_walker", 1),
    ("shambler", 1),
    ("whisperer", 1),
    ("scavenger", 1),
    ("ghoul", 2),
    ("bog_dead", 2),
    ("crypt_spider", 2),
    ("grave_mold", 2),
    ("niche_lurker", 2),
    ("looter_gang", 2),
    ("wight", 3),
    ("mourning_shade", 3),
    ("stone_warden", 3),
    ("masked_dead", 3),
    ("tomb_cultist", 3),
    ("urn_swarm", 3),
    ("barrow_lord", 4),
    ("wraith", 4),
    ("bone_heap", 4),
    ("blood_bound", 4),
    ("hand_of_the_lich", 5),
];

pub const GOODS: &[&str] = &[
    "coins",
    "pottery",
    "drinking_vessels",
    "jewellery",
    "gems",
    "weapons",
    "armour",
    "tools",
    "figurines",
    "burial_mask",
    "organ_jars",
    "scrolls",
    "sorcerous_item",
];

pub const TRAPS: &[&str] = &["pit", "blade", "missile", "gas", "isolation", "curse"];

pub const GATES: &[&str] = &[
    "archway",
    "door",
    "bricked_wall",
    "rubble",
    "secret_door",
    "flooded_stretch",
    "portcullis",
    "locked_seal",
];

pub const TOOLS: &[&str] = &["pickaxe", "shovel", "rope", "crowbar"];

pub const SKILLS: &[&str] = &[
    "might",
    "melee",
    "toil",
    "stealth",
    "marksmanship",
    "dodge",
    "packing",
    "brawn",
    "stamina",
    "lore",
    "crafting",
    "witchcraft",
    "detection",
    "healing",
    "poisons",
    "bargain",
    "guts",
    "empathy",
];

pub const CONDITIONS: &[&str] = &["rusted", "damaged", "average", "good", "pristine"];

pub const OBSTACLES: &[&str] = &[
    "walk_in",
    "capstone",
    "buried_entrance",
    "collapse_shaft",
    "robbers_tunnel",
    "cairn_stones",
    "roof_dig",
    "roof_drop",
];

/// Largest stamp side. A stamp must fit inside one district cell with room
/// left for a corridor around it.
pub const MAX_STAMP_SIDE: i32 = 44;

/// The last hall is cut at the end of the deep level, in no district, and
/// may be larger.
pub const LAST_HALL: &str = "common_socket_final";
pub const MAX_LAST_HALL_SIDE: i32 = 60;

/// Most of a district cell that stamps may cover, in percent, when a theme
/// carves its largest counts. The rest is corridor and solid rock.
pub const MAX_FILL: u32 = 60;

/// How much likelier a stamp from a theme's first set is than one from a
/// later set.
pub const OWN_SET_FAVOUR: u32 = 3;

/// Tiles a side crypt takes for each tile of its own footprint, since
/// neighbours in a row share their side walls.
const SHARED_WALL: f64 = 0.8;

/// Mean footprint in tiles of the stamps a theme would pick for a role at
/// a tier, by the weights the carver uses.
pub fn mean_footprint(content: &Content, theme: &DistrictTheme, role: Role, tier: u8) -> f64 {
    let mut total = 0.0;
    let mut weight = 0.0;
    for (i, set_id) in theme.stamp_sets.iter().enumerate() {
        let Some((_, set)) = content.stamp_sets.iter().find(|(id, _)| id == set_id) else {
            continue;
        };
        let favour = if i == 0 { OWN_SET_FAVOUR } else { 1 } as f64;
        for stamp in &set.stamps {
            if stamp.role != role || tier < stamp.tiers.0 || tier > stamp.tiers.1 {
                continue;
            }
            let g = Grid::from_rows(&stamp.rows);
            let tiles = g.positions().filter(|&(x, y)| g.class(x, y) != Class::Outside).count();
            let w = stamp.weight as f64 * favour;
            total += tiles as f64 * w;
            weight += w;
        }
    }
    if weight == 0.0 {
        0.0
    } else {
        total / weight
    }
}

/// Tiles the stamps of a district cover when it carves `rooms` rooms and
/// `crypts` side crypts, with its lairs, one way up and one way down.
pub fn district_footprint(content: &Content, theme: &DistrictTheme, rooms: u16, crypts: u16, lairs: u8) -> f64 {
    let tier = theme.tiers.0;
    let mean = |role| mean_footprint(content, theme, role, tier);
    let required: u32 = theme.required.iter().map(|(_, n)| *n as u32).sum();
    let dealt = (rooms as u32).saturating_sub(required) as f64;
    let shares: u32 = theme.role_shares.iter().map(|(_, w)| *w).sum();
    let mut tiles = 0.0;
    for (role, n) in &theme.required {
        tiles += *n as f64 * mean(*role);
    }
    for (role, w) in &theme.role_shares {
        tiles += dealt * *w as f64 / shares.max(1) as f64 * mean(*role);
    }
    tiles += crypts as f64 * mean(Role::Cell) * SHARED_WALL;
    tiles += lairs as f64 * mean(Role::Lair);
    tiles + mean(Role::Entry) + mean(Role::Descent)
}

/// Problems found, one line each, in a stable order.
#[derive(Debug, Default)]
pub struct Report {
    pub problems: Vec<String>,
}

impl Report {
    fn add(&mut self, at: &str, what: impl AsRef<str>) {
        self.problems.push(format!("{at}: {}", what.as_ref()));
    }
    pub fn is_clean(&self) -> bool {
        self.problems.is_empty()
    }
}

fn is_snake(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !id.starts_with('_')
}

fn range_ok<T: PartialOrd + Copy>(r: (T, T)) -> bool {
    r.0 <= r.1
}

pub fn check_all(content: &Content) -> Report {
    let mut report = Report::default();
    check_stamp_sets(content, &mut report);
    for (file, theme) in &content.districts {
        check_district(file, theme, content, &mut report);
    }
    check_district_pool(content, &mut report);
    check_fields(content, &mut report);
    check_mounds(content, &mut report);
    report
}

// ---------------------------------------------------------------- stamps

fn check_stamp_sets(content: &Content, report: &mut Report) {
    let mut ids: BTreeMap<&str, &str> = BTreeMap::new();
    for (file, set) in &content.stamp_sets {
        if &set.id != file {
            report.add(file, format!("set id `{}` does not match the file name", set.id));
        }
        if set.description.trim().is_empty() {
            report.add(file, "missing description");
        }
        if set.stamps.is_empty() {
            report.add(file, "no stamps");
        }
        for stamp in &set.stamps {
            let at = format!("{file}/{}", stamp.id);
            if let Some(other) = ids.insert(&stamp.id, file) {
                report.add(&at, format!("stamp id is already used in `{other}`"));
            }
            for problem in check_stamp(stamp) {
                report.add(&at, problem);
            }
        }
    }
}

/// Everything wrong with one stamp, on its own.
pub fn check_stamp(stamp: &Stamp) -> Vec<String> {
    let mut out = Vec::new();
    let mut bad = |what: String| out.push(what);

    if !is_snake(&stamp.id) {
        bad("id must be snake_case".into());
    }
    if stamp.name.trim().is_empty() {
        bad("missing name".into());
    }
    if stamp.weight == 0 {
        bad("weight must be above zero".into());
    }
    if !(1..=5).contains(&stamp.tiers.0) || !(1..=5).contains(&stamp.tiers.1) || !range_ok(stamp.tiers) {
        bad(format!("tiers {:?} must lie within 1 to 5, lowest first", stamp.tiers));
    }
    for tag in &stamp.tags {
        if !is_snake(tag) {
            bad(format!("tag `{tag}` must be snake_case"));
        }
    }

    let g = Grid::from_rows(&stamp.rows);
    if g.w < 3 || g.h < 3 {
        bad(format!("grid is {} by {}, smaller than 3 by 3", g.w, g.h));
        return out;
    }
    let most = if stamp.id == LAST_HALL { MAX_LAST_HALL_SIDE } else { MAX_STAMP_SIDE };
    if g.w > most || g.h > most {
        bad(format!("grid is {} by {}, larger than {most} on a side", g.w, g.h));
    }
    for row in &stamp.rows {
        if row.ends_with(' ') {
            bad("a row ends in blanks; trim it".into());
            break;
        }
    }
    let mut unknown = BTreeSet::new();
    for (x, y) in g.positions() {
        if lookup(g.at(x, y)).is_none() {
            unknown.insert(g.at(x, y));
        }
    }
    if !unknown.is_empty() {
        bad(format!("glyphs not in the legend: {unknown:?}"));
        return out;
    }
    let first_blank = stamp.rows.first().is_some_and(|r| r.trim().is_empty());
    let last_blank = stamp.rows.last().is_some_and(|r| r.trim().is_empty());
    let left_blank = (0..g.h).all(|y| g.at(0, y) == ' ');
    if first_blank || last_blank || left_blank {
        bad("grid has an empty edge; crop it".into());
    }

    // The stamp must be sealed: nothing walkable touches the outside,
    // even at a corner, except an exit.
    let exits = g.exits();
    let exit_tiles: BTreeSet<(i32, i32)> = exits.iter().flat_map(|e| e.tiles.iter().copied()).collect();
    for (x, y) in g.positions() {
        let class = g.class(x, y);
        if matches!(class, Class::Outside | Class::Solid) || exit_tiles.contains(&(x, y)) {
            continue;
        }
        let leaks = (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
            .any(|(dx, dy)| g.class(x + dx, y + dy) == Class::Outside);
        if leaks {
            bad(format!("`{}` at ({x},{y}) touches the outside of the stamp", g.at(x, y)));
        }
    }
    for exit in &exits {
        let (fx, fy) = exit.facing;
        for &(x, y) in &exit.tiles {
            if !matches!(g.class(x - fx, y - fy), Class::Open | Class::Obstacle) {
                bad(format!("exit at ({x},{y}) has no open ground behind it"));
            }
            // Beside an exit there is wall or more of the same exit.
            for (sx, sy) in [(fy, fx), (-fy, -fx)] {
                let (nx, ny) = (x + sx, y + sy);
                if !(g.class(nx, ny) == Class::Solid || exit.tiles.contains(&(nx, ny))) {
                    bad(format!("exit at ({x},{y}) is not framed by wall"));
                }
            }
        }
        if exit.tiles.len() > 3 {
            bad(format!("exit at {:?} is wider than 3 tiles", exit.tiles[0]));
        }
    }
    // The pure exit marks mean nothing away from the edge.
    for ch in ['e', 'E'] {
        for (x, y) in g.find(ch) {
            if !exit_tiles.contains(&(x, y)) {
                bad(format!("`{ch}` at ({x},{y}) is not on the edge of the stamp"));
            }
        }
    }
    let ways_up = g.find('<');
    if exits.is_empty() && ways_up.is_empty() {
        bad("no exit and no way up".into());
        return out;
    }

    // Reach. `free` is walking with empty hands; `worked` is after every
    // obstacle has been dealt with.
    let mut anchors: Vec<(i32, i32)> = exit_tiles.iter().copied().collect();
    anchors.extend(&ways_up);
    let worked = g.flood(&anchors, |_, c| matches!(c, Class::Open | Class::Obstacle));
    for (x, y) in g.positions() {
        if matches!(g.class(x, y), Class::Open | Class::Obstacle) && !g.reached(&worked, x, y) {
            bad(format!("`{}` at ({x},{y}) cannot be reached from any exit or way up", g.at(x, y)));
        }
    }
    let free_exits: Vec<&crate::grid::Exit> = exits
        .iter()
        .filter(|e| lookup(e.glyph).is_some_and(|gl| gl.class == Class::Open))
        .collect();
    let through = !stamp.tags.iter().any(|t| t == "blocked_route");
    if let Some(first) = free_exits.first() {
        let free = g.flood(&first.tiles, |_, c| c == Class::Open);
        if through {
            for other in &free_exits[1..] {
                let (x, y) = other.tiles[0];
                if !g.reached(&free, x, y) {
                    bad(format!(
                        "exit at ({x},{y}) is cut off from the exit at {:?}; tag the stamp `blocked_route` if that is meant",
                        first.tiles[0]
                    ));
                }
            }
        }
    }
    // What can be reached from the freely passable exits with empty hands.
    let mut free_tiles: Vec<(i32, i32)> = free_exits.iter().flat_map(|e| e.tiles.iter().copied()).collect();
    free_tiles.extend(&ways_up);
    let free_all = g.flood(&free_tiles, |_, c| c == Class::Open);
    let touches = |seen: &[bool], x: i32, y: i32| {
        DIR4.iter().any(|&(dx, dy)| {
            let (nx, ny) = (x + dx, y + dy);
            nx >= 0
                && ny >= 0
                && nx < g.w
                && ny < g.h
                && g.reached(seen, nx, ny)
                && matches!(g.class(nx, ny), Class::Open | Class::Obstacle)
        })
    };

    // Furniture and niches must be within arm's reach of the floor. A
    // fresco is read, not touched, so it may also stand behind furniture.
    for (x, y) in g.positions() {
        let ch = g.at(x, y);
        let needs_reach = g.class(x, y) == Class::Furniture || ch == 'N';
        if needs_reach && !touches(&worked, x, y) {
            bad(format!("`{ch}` at ({x},{y}) has no floor beside it to reach it from"));
        }
        if ch == 'F' {
            let seen_from = DIR4
                .iter()
                .any(|&(dx, dy)| matches!(g.class(x + dx, y + dy), Class::Open | Class::Obstacle | Class::Furniture));
            if !seen_from {
                bad(format!("`F` at ({x},{y}) faces no room to be read from"));
            }
        }
    }

    // A portcullis needs its lever on the near side, unless the district
    // is to supply one.
    if g.count('G') > 0 && !stamp.tags.iter().any(|t| t == "lever_elsewhere") {
        let levers = g.find('L');
        if levers.is_empty() {
            bad("portcullis without a lever; add `L` or tag the stamp `lever_elsewhere`".into());
        } else if !free_tiles.is_empty() && !levers.iter().any(|&(x, y)| touches(&free_all, x, y)) {
            bad("no lever can be reached without passing an obstacle".into());
        }
    }
    if g.count('L') > 0 && g.count('G') == 0 && !stamp.tags.iter().any(|t| t == "lever_for_district") {
        bad("lever without a portcullis; tag the stamp `lever_for_district` if it works something elsewhere".into());
    }

    // What each role promises.
    let exits_n = exits.len();
    let burials = g.count('S') + g.count('N') + g.count('U');
    match stamp.role {
        Role::Entry => {
            if g.count('<') != 1 {
                bad("an Entry needs exactly one `<`".into());
            }
        }
        Role::Hall => {
            if exits_n < 3 {
                bad(format!("a Hall needs three exits or more, has {exits_n}"));
            }
        }
        Role::Passage => {
            if exits_n < 2 {
                bad(format!("a Passage needs two exits or more, has {exits_n}"));
            }
        }
        Role::Chamber => {}
        Role::Cell => {
            if exits_n != 1 {
                bad(format!("a Cell needs exactly one exit, has {exits_n}"));
            }
            if burials == 0 {
                bad("a Cell needs a sarcophagus, a niche wall or an urn".into());
            }
        }
        Role::Tomb => {
            if burials == 0 {
                bad("a Tomb needs a sarcophagus, a niche wall or an urn".into());
            }
        }
        Role::Vault => {
            let sarcophagi = g.find('S');
            if sarcophagi.is_empty() {
                bad("a Vault needs a sarcophagus".into());
            }
            if sarcophagi.iter().all(|&(x, y)| touches(&free_all, x, y)) {
                bad("every sarcophagus of this Vault can be reached without passing an obstacle".into());
            }
        }
        Role::Shrine => {
            if g.count('A') == 0 {
                bad("a Shrine needs an altar".into());
            }
        }
        Role::Descent => {
            if g.count('>') == 0 {
                bad("a Descent needs a `>`".into());
            }
        }
        Role::Lair => {
            if g.count('@') == 0 {
                bad("a Lair needs an `@`".into());
            }
        }
    }
    let holds_burial = matches!(stamp.role, Role::Cell | Role::Tomb | Role::Vault);
    if holds_burial && stamp.ranks.is_empty() {
        bad("a burial chamber must list the ranks it suits".into());
    }
    if burials == 0 && !stamp.ranks.is_empty() {
        bad("ranks are listed but nothing is buried here".into());
    }
    if g.count('<') > 1 {
        bad("more than one `<`".into());
    }
    if g.count('E') > 0 && exits.iter().filter(|e| e.glyph == 'E').count() > 1 {
        bad("more than one front exit".into());
    }
    if stamp.ground == Ground::Earth && g.count('.') > g.count(',') {
        bad("ground is Earth but most of the floor is paved".into());
    }
    out
}

// -------------------------------------------------------------- districts

fn check_shares(at: &str, what: &str, known: &[&str], entries: &[(String, u32)], report: &mut Report) {
    let mut seen = BTreeSet::new();
    for (id, _) in entries {
        if !known.contains(&id.as_str()) {
            report.add(at, format!("{what} names unknown `{id}`"));
        }
        if !seen.insert(id) {
            report.add(at, format!("{what} lists `{id}` twice"));
        }
    }
}

fn stamps_of<'a>(content: &'a Content, sets: &'a [String]) -> impl Iterator<Item = &'a Stamp> {
    content
        .stamp_sets
        .iter()
        .filter(move |(id, _)| sets.contains(id))
        .flat_map(|(_, set)| set.stamps.iter())
}

fn check_district(file: &str, t: &DistrictTheme, content: &Content, report: &mut Report) {
    let at = format!("districts/{file}");
    let at = at.as_str();
    if &t.id != file {
        report.add(at, format!("id `{}` does not match the file name", t.id));
    }
    for (what, text) in [("name", &t.name), ("summary", &t.summary), ("wall_style", &t.wall_style), ("floor_style", &t.floor_style)] {
        if text.trim().is_empty() {
            report.add(at, format!("missing {what}"));
        }
    }
    if !(1..=5).contains(&t.tiers.0) || !(1..=5).contains(&t.tiers.1) || !range_ok(t.tiers) {
        report.add(at, format!("tiers {:?} must lie within 1 to 5, lowest first", t.tiers));
    }
    if t.weight == 0 || t.max_per_field == 0 {
        report.add(at, "weight and max_per_field must be above zero");
    }
    if !range_ok(t.rooms) || t.rooms.0 == 0 {
        report.add(at, format!("rooms {:?} must be a range above zero", t.rooms));
    }

    if !range_ok(t.side_crypts) {
        report.add(at, format!("side_crypts {:?} has its ends the wrong way round", t.side_crypts));
    }

    if !range_ok(t.lairs) {
        report.add(at, format!("lairs {:?} has its ends the wrong way round", t.lairs));
    }
    // Stamp sets and the roles the recipe draws on.
    for set in &t.stamp_sets {
        if !content.stamp_sets.iter().any(|(id, _)| id == set) {
            report.add(at, format!("unknown stamp set `{set}`"));
        }
    }
    let mut wanted: BTreeSet<Role> = t.required.iter().map(|(r, _)| *r).collect();
    wanted.extend(t.role_shares.iter().filter(|(_, w)| *w > 0).map(|(r, _)| *r));
    wanted.insert(Role::Entry);
    wanted.insert(Role::Descent);
    if t.side_crypts.1 > 0 {
        wanted.insert(Role::Cell);
    }
    if t.lairs.1 > 0 {
        wanted.insert(Role::Lair);
    }
    for role in &wanted {
        for tier in t.tiers.0..=t.tiers.1 {
            let any = stamps_of(content, &t.stamp_sets)
                .any(|s| s.role == *role && s.tiers.0 <= tier && tier <= s.tiers.1);
            if !any {
                report.add(at, format!("no {role:?} stamp for tier {tier}"));
            }
        }
    }
    let required_rooms: u32 = t.required.iter().map(|(_, n)| *n as u32).sum();
    if required_rooms > t.rooms.0 as u32 {
        report.add(at, format!("{required_rooms} required rooms do not fit in {} rooms", t.rooms.0));
    }
    if t.role_shares.iter().all(|(_, w)| *w == 0) {
        report.add(at, "role_shares has no weight");
    }
    let mut roles_seen = BTreeSet::new();
    for (role, _) in &t.role_shares {
        if !roles_seen.insert(role) {
            report.add(at, format!("role_shares lists {role:?} twice"));
        }
        if matches!(role, Role::Entry | Role::Descent | Role::Lair | Role::Cell) {
            report.add(at, format!("{role:?} rooms are placed by the field or counted by side_crypts, not dealt by role_shares"));
        }
    }
    // A district of burial ranks must have somewhere to bury each of them.
    for (rank, weight) in &t.ranks {
        if *weight == 0 {
            continue;
        }
        let any = stamps_of(content, &t.stamp_sets).any(|s| s.ranks.contains(rank));
        if !any {
            report.add(at, format!("no stamp suits a {rank:?} burial"));
        }
    }
    if t.ranks.iter().all(|(_, w)| *w == 0) {
        report.add(at, "ranks has no weight");
    }

    // Layout ranges.
    let pairs: Vec<(&str, (u8, u8))> = match &t.layout {
        Layout::Spine { spines, cell_gap, cross_every } => {
            vec![("spines", *spines), ("cell_gap", *cell_gap), ("cross_every", *cross_every)]
        }
        Layout::Galleries { galleries, length, crossings } => {
            vec![("galleries", *galleries), ("length", *length), ("crossings", *crossings)]
        }
        Layout::HallAndRooms { halls, reach } => vec![("halls", *halls), ("reach", *reach)],
        Layout::Ring { rings, radius } => vec![("rings", *rings), ("radius", *radius)],
        Layout::Axial { axis_length, side_pairs } => {
            vec![("axis_length", *axis_length), ("side_pairs", *side_pairs)]
        }
        Layout::Causeways { water, deep } => vec![("water", *water), ("deep", *deep)],
        Layout::Courts { avenue_width, courts } => vec![("avenue_width", *avenue_width), ("courts", *courts)],
        Layout::CaveWalk { dug, dead_ends } => vec![("dug", *dug), ("dead_ends", *dead_ends)],
    };
    for (name, range) in pairs {
        if !range_ok(range) {
            report.add(at, format!("layout {name} {range:?} has its ends the wrong way round"));
        }
    }
    let needs: &[Role] = match &t.layout {
        Layout::Spine { .. } => &[Role::Cell, Role::Hall],
        Layout::Galleries { .. } => &[Role::Passage],
        Layout::HallAndRooms { .. } => &[Role::Hall, Role::Chamber],
        Layout::Ring { .. } => &[Role::Hall],
        Layout::Axial { .. } => &[Role::Hall, Role::Shrine],
        Layout::Causeways { .. } => &[Role::Passage],
        Layout::Courts { .. } => &[Role::Vault],
        Layout::CaveWalk { .. } => &[Role::Passage],
    };
    for role in needs {
        if !wanted.contains(role) {
            report.add(at, format!("the layout builds on {role:?} rooms, but none are required or dealt"));
        }
    }

    let c = &t.corridors;
    if c.width == 0 || c.width > 3 || c.main_width < c.width || c.main_width > 4 {
        report.add(at, "corridor widths must be 1 to 3, and the main way no narrower and at most 4");
    }
    if c.dead_ends > 100 || c.diagonal > 100 {
        report.add(at, "corridor shares are percentages");
    }
    let w = &t.works;
    if w.count.0 == 0 || w.count.0 > w.count.1 {
        report.add(at, "works.count must be at least 1 and run from fewest to most");
    }
    if w.kinds.len() < w.count.1 as usize {
        report.add(at, "works.kinds must name as many kinds as a district may have, so that none comes twice");
    }
    let mut kinds = BTreeSet::new();
    for (kind, weight) in &w.kinds {
        if *weight == 0 {
            report.add(at, format!("works.kinds gives {kind:?} no weight"));
        }
        if !kinds.insert(*kind) {
            report.add(at, format!("works.kinds names {kind:?} twice"));
        }
    }
    if w.woven > 100 {
        report.add(at, "works.woven is a percentage");
    }
    let r = &t.rules;
    for (name, value) in [("noise_carry", r.noise_carry), ("light_burn", r.light_burn), ("dread_gain", r.dread_gain)] {
        if !(25..=400).contains(&value) {
            report.add(at, format!("rules.{name} {value} is outside 25 to 400 percent"));
        }
    }
    if !(1..=20).contains(&r.wander_base) {
        report.add(at, format!("rules.wander_base {} is outside 1 to 20 percent", r.wander_base));
    }
    if r.gutter_chance > 100 || r.collapse_chance > 100 || r.lit_braziers > 100 {
        report.add(at, "rules chances are percentages");
    }

    let s = &t.tomb_states;
    if s.quiet + s.restless + s.plundered != 100 {
        report.add(at, "tomb_states must add up to 100");
    }
    let climb = s.restless_per_tier * (t.tiers.1.saturating_sub(t.tiers.0)) as u32;
    if climb > s.quiet {
        report.add(at, "restless_per_tier takes more than every quiet tomb at the top tier");
    }
    if t.contents.total() != 100 {
        report.add(at, format!("contents add up to {}, not 100", t.contents.total()));
    }
    if t.wandering.total() != 100 {
        report.add(at, format!("wandering adds up to {}, not 100", t.wandering.total()));
    }

    // Creatures: known, not listed twice, and something to meet at every
    // tier the theme appears at.
    let mut seen = BTreeSet::new();
    for entry in &t.creatures {
        let Some((_, roster_tier)) = CREATURES.iter().find(|(id, _)| *id == entry.id) else {
            report.add(at, format!("unknown creature `{}`", entry.id));
            continue;
        };
        if !range_ok((entry.from_tier, entry.to_tier)) || entry.from_tier == 0 || entry.to_tier > 5 {
            report.add(at, format!("creature `{}` has a tier range outside 1 to 5", entry.id));
        }
        if !seen.insert(&entry.id) {
            report.add(at, format!("creature `{}` is listed twice", entry.id));
        }
        if entry.weight == 0 {
            report.add(at, format!("creature `{}` has no weight", entry.id));
        }
        // An entry with no tier of its own starts where the theme starts.
        let first_seen = entry.from_tier.max(t.tiers.0);
        if first_seen + 1 < *roster_tier {
            report.add(
                at,
                format!(
                    "`{}` is a tier {roster_tier} creature, too strong to appear from tier {}",
                    entry.id, first_seen
                ),
            );
        }
    }
    for tier in t.tiers.0..=t.tiers.1 {
        let roster_tier = |id: &str| CREATURES.iter().find(|(c, _)| *c == id).map(|(_, tr)| *tr).unwrap_or(9);
        let here: Vec<&CreatureEntry> = t
            .creatures
            .iter()
            .filter(|e| e.from_tier <= tier && tier <= e.to_tier)
            .collect();
        let up_to = here.iter().filter(|e| roster_tier(&e.id) <= tier).count();
        let exactly = here.iter().filter(|e| roster_tier(&e.id) == tier).count();
        if up_to < 3 || exactly == 0 {
            report.add(at, format!("too few creatures to meet at tier {tier}: {up_to} in all, {exactly} of that tier"));
        }
        if tier < 5 && !here.iter().any(|e| roster_tier(&e.id) == tier + 1) {
            report.add(at, format!("nothing of tier {} to come looking at tier {tier}", tier + 1));
        }
    }

    check_shares(at, "loot_bias", GOODS, &t.loot_bias, report);
    check_shares(at, "traps", TRAPS, &t.traps, report);
    check_shares(at, "gate_bias", GATES, &t.gate_bias, report);
    if t.traps.iter().all(|(_, w)| *w == 0) {
        report.add(at, "traps has no weight");
    }
    for (id, pct) in t.loot_bias.iter().chain(&t.gate_bias) {
        if *pct > 500 {
            report.add(at, format!("bias on `{id}` is above 500 percent"));
        }
    }

    // Words. Enough of each that a long expedition does not repeat itself.
    let mut dressing_ids = BTreeSet::new();
    for d in &t.dressing {
        if !is_snake(&d.id) || !dressing_ids.insert(&d.id) {
            report.add(at, format!("dressing id `{}` is not snake_case or is used twice", d.id));
        }
        if d.text.trim().is_empty() || d.weight == 0 {
            report.add(at, format!("dressing `{}` needs text and weight", d.id));
        }
    }
    for place in [DressingPlace::Floor, DressingPlace::Litter, DressingPlace::Wall] {
        let n = t.dressing.iter().filter(|d| d.place == place).count();
        if n < 3 {
            report.add(at, format!("fewer than three {place:?} dressings"));
        }
    }
    for (what, lines, min) in [("signs", &t.signs, 8), ("arrival", &t.arrival, 3)] {
        if lines.len() < min {
            report.add(at, format!("fewer than {min} {what}"));
        }
        let unique: BTreeSet<&String> = lines.iter().collect();
        if unique.len() != lines.len() {
            report.add(at, format!("{what} repeats a line"));
        }
        if lines.iter().any(|l| l.trim().is_empty()) {
            report.add(at, format!("{what} has an empty line"));
        }
    }
    if t.names.adjectives.len() < 6 || t.names.nouns.len() < 4 {
        report.add(at, "names need six adjectives and four nouns or more");
    }
    if t.rumours.len() < 5 {
        report.add(at, "fewer than five rumours");
    }
    for truth in [Truth::True, Truth::False] {
        if !t.rumours.iter().any(|r| r.truth == truth) {
            report.add(at, format!("no rumour that is {truth:?}"));
        }
    }
    for rumour in &t.rumours {
        let mut rest = rumour.text.as_str();
        while let Some(open) = rest.find('{') {
            let Some(close) = rest[open..].find('}') else {
                report.add(at, format!("rumour has an unclosed brace: {}", rumour.text));
                break;
            };
            let key = &rest[open + 1..open + close];
            if !["district", "way", "mound"].contains(&key) {
                report.add(at, format!("rumour uses unknown placeholder {{{key}}}"));
            }
            rest = &rest[open + close + 1..];
        }
    }
}

/// The themes together must be able to fill any field.
fn check_district_pool(content: &Content, report: &mut Report) {
    let at = "districts";
    if content.districts.is_empty() {
        report.add(at, "no district themes");
        return;
    }
    for tier in 1..=5u8 {
        let n = content
            .districts
            .iter()
            .filter(|(_, t)| t.tiers.0 <= tier && tier <= t.tiers.1)
            .count();
        let min = if tier == 5 { 1 } else { 2 };
        if n < min {
            report.add(at, format!("only {n} themes can be dealt at tier {tier}"));
        }
    }
    // Tools are keys: across the themes, every tool must have something to
    // open, drawn right into the stamps.
    let glyph_tool = [('X', "pickaxe"), ('%', "shovel"), (':', "rope"), ('G', "crowbar")];
    for (glyph, tool) in glyph_tool {
        let any = content
            .stamp_sets
            .iter()
            .flat_map(|(_, s)| &s.stamps)
            .any(|s| s.rows.iter().any(|r| r.contains(glyph)));
        if !any {
            report.add(at, format!("no stamp anywhere holds work for the {tool}"));
        }
    }
}

// ----------------------------------------------------------------- fields

fn check_fields(content: &Content, report: &mut Report) {
    let Some(fields) = &content.fields else {
        report.add("fields/profiles", "file is missing");
        return;
    };
    let mut ring_ids = BTreeSet::new();
    for r in &fields.rings {
        let at = format!("fields/profiles/ring/{}", r.id);
        let at = at.as_str();
        if !is_snake(&r.id) || !ring_ids.insert(r.id.as_str()) {
            report.add(at, "id is not snake_case or is used twice");
        }
        if r.name.trim().is_empty() || r.summary.trim().is_empty() {
            report.add(at, "missing name or summary");
        }
        if !range_ok(r.tiers) || r.tiers.0 == 0 || r.tiers.1 > 5 {
            report.add(at, "tiers must lie within 1 to 5, lowest first");
        }
        if let Some(m) = &content.mounds {
            for size in &m.sizes {
                if size.tiers.1 + r.crypt_tier_bonus > 5 {
                    report.add(at, format!("crypt_tier_bonus lifts `{}` crypts above tier 5", size.id));
                }
            }
        }
    }
    if fields.rings.is_empty() {
        report.add("fields/profiles", "no rings");
    }
    for pair in fields.rings.windows(2) {
        if pair[1].tiers.1 < pair[0].tiers.1 || pair[1].tiers.0 < pair[0].tiers.0 {
            report.add("fields/profiles", format!("ring `{}` is safer than `{}` nearer the camp", pair[1].id, pair[0].id));
        }
    }
    let mut ids = BTreeSet::new();
    for p in &fields.profiles {
        let at = format!("fields/profiles/{}", p.id);
        let at = at.as_str();
        if !is_snake(&p.id) || !ids.insert(&p.id) {
            report.add(at, "id is not snake_case or is used twice");
        }
        if p.name.trim().is_empty() || p.summary.trim().is_empty() {
            report.add(at, "missing name or summary");
        }
        if [p.weight > 0, p.one_per_region, p.open_country].iter().filter(|x| **x).count() != 1 {
            report.add(at, "a field kind has a weight, is one_per_region or is open_country: one of the three");
        }
        let (w, h) = p.size;
        if w < 96 || h < 96 || w > 512 || h > 512 {
            report.add(at, format!("size {w} by {h} is outside 96 to 512"));
        }
        let rings: Vec<&Ring> = p
            .rings
            .iter()
            .filter_map(|id| {
                let ring = fields.rings.iter().find(|r| &r.id == id);
                if ring.is_none() {
                    report.add(at, format!("unknown ring `{id}`"));
                }
                ring
            })
            .collect();
        if rings.is_empty() {
            report.add(at, "lies in no ring");
        }
        if !range_ok(p.mounds) || !range_ok(p.authored_sockets) {
            report.add(at, "mounds or authored_sockets has its ends the wrong way round");
        }

        // Mound sizes: known ids, shares that add up, and room on the
        // surface for the largest count at the spacing.
        let sizes: Vec<(&MoundSize, u32)> = p
            .mound_sizes
            .iter()
            .filter_map(|(id, share)| {
                let size = content.mounds.as_ref().and_then(|m| m.sizes.iter().find(|s| &s.id == id));
                if size.is_none() {
                    report.add(at, format!("unknown mound size `{id}`"));
                }
                size.map(|s| (s, *share))
            })
            .collect();
        if p.mound_sizes.iter().map(|(_, s)| *s).sum::<u32>() != 100 {
            report.add(at, "mound_sizes shares must add up to 100");
        }
        let usable = (w.saturating_sub(2 * p.margin)) as f64 * (h.saturating_sub(2 * p.margin)) as f64;
        let per_mound: f64 = sizes
            .iter()
            .map(|(s, share)| {
                let ((w0, h0), (w1, h1)) = s.footprint;
                let side = |a: u8, b: u8| (a as f64 + b as f64) / 2.0 + p.mound_spacing as f64;
                *share as f64 / 100.0 * side(w0, w1) * side(h0, h1)
            })
            .sum();
        // The placer works from a jittered grid, which packs to about
        // four fifths of a perfect packing. Mounds thrown down at random
        // jam at little over half, so the count must not lean on that.
        if p.mounds.1 as f64 * per_mound > usable * 0.8 {
            report.add(
                at,
                format!(
                    "{} mounds at spacing {} need {:.0} tiles; 80% of the ground inside the margin is {:.0}",
                    p.mounds.1,
                    p.mound_spacing,
                    p.mounds.1 as f64 * per_mound,
                    usable * 0.8
                ),
            );
        }

        // A field without a maze is crypts only: no mound leads down.
        let Some(maze) = &p.maze else {
            continue;
        };
        for (name, ok) in [
            ("entrances", range_ok(maze.entrances)),
            ("districts", range_ok(maze.districts)),
            ("extra_links", range_ok(maze.extra_links)),
            ("secret_links", range_ok(maze.secret_links)),
            ("rooms", range_ok(maze.rooms)),
            ("side_crypts", range_ok(maze.side_crypts)),
        ] {
            if !ok {
                report.add(at, format!("maze {name} has its ends the wrong way round"));
            }
        }
        // The coarse grid must hold the districts.
        let cell = maze.district_cell.max(1);
        let cells = (w / cell) as u32 * (h / cell) as u32;
        if maze.district_cell < MAX_STAMP_SIDE as u16 + 4 {
            report.add(at, format!("district_cell {} cannot hold the largest stamp and a corridor", maze.district_cell));
        }
        if (maze.districts.1 as u32) > cells {
            report.add(at, format!("{} districts do not fit in {cells} cells", maze.districts.1));
        }
        if maze.entrances.1 as u32 > 2 * maze.districts.0 as u32 {
            report.add(at, "more than two entrances for each district");
        }
        // A kept house of the open country has one hill, drawn ground and one
        // way in: these are promises of the fields.
        if !p.open_country {
            if maze.entrances.0 < 2 {
                report.add(at, "a maze needs two entrances or more");
            }
            if (p.mounds.0 as u32) < maze.entrances.1 as u32 * 4 {
                report.add(at, "too few mounds for the entrances to hide among");
            }
            // Enough of the mounds must be able to lead down.
            let may_lead: f64 = sizes
                .iter()
                .map(|(s, share)| p.mounds.0 as f64 * *share as f64 / 100.0 * if s.may_lead_down > 0 { 1.0 } else { 0.0 })
                .sum();
            if may_lead < 2.0 * maze.entrances.1 as f64 {
                report.add(at, format!("only {may_lead:.0} mounds are of a size that can lead down, for up to {} entrances", maze.entrances.1));
            }
            if maze.safe_radius < 30 {
                report.add(at, "safe_radius is under the 30 tiles the validator promises");
            }
        }

        // In every ring the field may lie in, the themes that ring can be
        // dealt must fill the districts and reach the room targets.
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let cell_area = maze.district_cell as f64 * maze.district_cell as f64;
        for ring in &rings {
            let dealable: Vec<&DistrictTheme> = content
                .districts
                .iter()
                .map(|(_, t)| t)
                .filter(|t| t.tiers.0 <= ring.tiers.1 && ring.tiers.0 <= t.tiers.1)
                .collect();
            // In a ring whose themes may come round again, each can fill
            // every district.
            let reps = |t: &DistrictTheme| -> u32 {
                if ring.themes_repeat {
                    (t.max_per_field as u32).max(maze.districts.1 as u32)
                } else {
                    t.max_per_field as u32
                }
            };
            let slots: u32 = dealable.iter().map(|t| reps(t)).sum();
            if slots < maze.districts.1 as u32 {
                report.add(
                    at,
                    format!("in the {} ring themes allow {slots} districts, the field asks for up to {}", ring.id, maze.districts.1),
                );
            } else {
                let span = |pick: &dyn Fn(&DistrictTheme) -> (u16, u16)| -> (u32, u32) {
                    let mut lows = Vec::new();
                    let mut highs = Vec::new();
                    for t in &dealable {
                        for _ in 0..reps(t) {
                            lows.push(pick(t).0 as u32);
                            highs.push(pick(t).1 as u32);
                        }
                    }
                    lows.sort();
                    highs.sort_by(|a, b| b.cmp(a));
                    (
                        lows.iter().take(maze.districts.0 as usize).sum(),
                        highs.iter().take(maze.districts.1 as usize).sum(),
                    )
                };
                for (name, want, (least, most)) in [
                    ("rooms", maze.rooms, span(&|t| t.rooms)),
                    ("side_crypts", maze.side_crypts, span(&|t| t.side_crypts)),
                ] {
                    if (want.1 as u32) < least || (want.0 as u32) > most {
                        report.add(
                            at,
                            format!("in the {} ring maze {name} {want:?} cannot be met: the themes give {least} to {most}", ring.id),
                        );
                    }
                }
            }
            for tier in ring.tiers.0..=ring.tiers.1 {
                if !dealable.iter().any(|t| t.tiers.0 <= tier && tier <= t.tiers.1) {
                    report.add(at, format!("in the {} ring no theme can be dealt at tier {tier}", ring.id));
                }
            }
            // A district must fit its cell with room left for corridors,
            // even when it carves its largest counts.
            for t in &dealable {
                if !seen.insert(t.id.as_str()) {
                    continue;
                }
                let tiles = district_footprint(content, t, t.rooms.1, t.side_crypts.1, t.lairs.1);
                let fill = 100.0 * tiles / cell_area;
                if fill > MAX_FILL as f64 {
                    report.add(
                        at,
                        format!(
                            "a full `{}` district covers {fill:.0}% of a {} tile cell with stamps; the most is {MAX_FILL}%",
                            t.id, maze.district_cell
                        ),
                    );
                }
            }
        }
    }
    if fields.profiles.is_empty() {
        report.add("fields/profiles", "no profiles");
    }
    // Shares are in ten, and a kind the region holds once takes one share.
    let weights: u32 = fields.profiles.iter().map(|p| if p.one_per_region { 1 } else { p.weight }).sum();
    if weights != 10 && !fields.profiles.is_empty() {
        report.add("fields/profiles", format!("weights are shares in ten; they add up to {weights}"));
    }
}

fn check_mounds(content: &Content, report: &mut Report) {
    let at = "fields/mounds";
    let Some(m) = &content.mounds else {
        report.add(at, "file is missing");
        return;
    };
    let Some((_, set)) = content.stamp_sets.iter().find(|(id, _)| id == &m.stamp_set) else {
        report.add(at, format!("unknown stamp set `{}`", m.stamp_set));
        return;
    };
    if m.states.iter().map(|s| s.share).sum::<u32>() != 100 {
        report.add(at, "state shares must add up to 100");
    }
    for size in &m.sizes {
        let at = format!("fields/mounds/{}", size.id);
        let at = at.as_str();
        if !is_snake(&size.id) || size.name.trim().is_empty() || size.examine.trim().is_empty() {
            report.add(at, "needs a snake_case id, a name and examine text");
        }
        let ((w0, h0), (w1, h1)) = size.footprint;
        if w0 > w1 || h0 > h1 || w0 < 3 || h0 < 3 {
            report.add(at, "footprint must run from smallest to largest, 3 by 3 or more");
        }
        if !range_ok(size.chambers) || size.chambers.0 == 0 {
            report.add(at, "chambers must be a range above zero");
        }
        if !range_ok(size.tiers) || size.tiers.0 == 0 || size.tiers.1 > 5 {
            report.add(at, "tiers must lie within 1 to 5, lowest first");
        }
        if size.may_lead_down > 100 || size.lair_chance > 100 {
            report.add(at, "chances are percentages");
        }
        let has = |role: Role| {
            (size.tiers.0..=size.tiers.1)
                .all(|tier| set.stamps.iter().any(|s| s.role == role && s.tiers.0 <= tier && tier <= s.tiers.1))
        };
        if !has(size.entry) {
            report.add(at, format!("no {:?} stamp at every tier in `{}`", size.entry, m.stamp_set));
        }
        if size.chambers.1 > 1 {
            if size.chamber_roles.iter().all(|(_, w)| *w == 0) {
                report.add(at, "chamber_roles has no weight");
            }
            for (role, weight) in &size.chamber_roles {
                if *weight > 0 && !has(*role) {
                    report.add(at, format!("no {role:?} stamp at every tier in `{}`", m.stamp_set));
                }
            }
        }
        if size.may_lead_down > 0 && !has(Role::Descent) {
            report.add(at, "may lead down, but the crypt set has no Descent stamp");
        }
        if size.lair_chance > 0 && !has(Role::Lair) {
            report.add(at, "may hold a lair, but the crypt set has no Lair stamp");
        }
        // A one-chamber mound buries its dead in the entry chamber.
        if size.chambers.0 == 1 {
            let entry_burial = set
                .stamps
                .iter()
                .filter(|s| s.role == size.entry)
                .any(|s| s.rows.iter().any(|r| r.contains('S') || r.contains('N')));
            if !entry_burial {
                report.add(at, "a single chamber must be able to hold the burial");
            }
        }
        if size.ranks.iter().all(|(_, w)| *w == 0) {
            report.add(at, "ranks has no weight");
        }
    }
    if !m.sizes.iter().any(|s| s.may_lead_down > 0) {
        report.add(at, "no mound size can lead down into the maze");
    }
    for state in &m.states {
        let at = format!("fields/mounds/{}", state.id);
        let at = at.as_str();
        if !is_snake(&state.id) || state.name.trim().is_empty() || state.tell.trim().is_empty() {
            report.add(at, "needs a snake_case id, a name and a tell");
        }
        if !state.has_crypt {
            if !state.entry_steps.is_empty() {
                report.add(at, "a mound without a crypt has no way in");
            }
            continue;
        }
        if state.tombs.0 + state.tombs.1 + state.tombs.2 != 100 {
            report.add(at, "tombs must add up to 100");
        }
        if state.entry_steps.is_empty() {
            report.add(at, "needs one entry step or more");
        }
        for step in &state.entry_steps {
            check_step(at, step, report);
        }
        let rank = |c: &str| CONDITIONS.iter().position(|k| *k == c);
        match (rank(&state.condition.0), rank(&state.condition.1)) {
            (Some(a), Some(b)) if a <= b => {}
            _ => report.add(at, format!("condition {:?} is not a range of known conditions", state.condition)),
        }
        if !(10..=300).contains(&state.goods_value) {
            report.add(at, "goods_value is outside 10 to 300 percent");
        }
    }
    for way in &m.other_ways {
        let at = format!("fields/mounds/{}", way.id);
        let at = at.as_str();
        if !is_snake(&way.id) || way.name.trim().is_empty() || way.text.trim().is_empty() {
            report.add(at, "needs a snake_case id, a name and text");
        }
        for size in &way.sizes {
            if !m.sizes.iter().any(|s| &s.id == size) {
                report.add(at, format!("unknown mound size `{size}`"));
            }
        }
        for state in &way.states {
            if !m.states.iter().any(|s| &s.id == state) {
                report.add(at, format!("unknown mound state `{state}`"));
            }
        }
        if way.sizes.is_empty() || way.states.is_empty() || way.steps.is_empty() {
            report.add(at, "needs sizes, states and steps");
        }
        if way.collapse_chance > 100 {
            report.add(at, "collapse_chance is a percentage");
        }
        for step in &way.steps {
            check_step(at, step, report);
        }
    }
    // Between them the ways in must give every tool a mound to open.
    for tool in TOOLS {
        let steps = m
            .states
            .iter()
            .flat_map(|s| &s.entry_steps)
            .chain(m.other_ways.iter().flat_map(|w| &w.steps));
        if !steps.into_iter().any(|e| e.tool.as_deref() == Some(*tool)) {
            report.add(at, format!("no way into a mound asks for the {tool}"));
        }
    }
}


fn check_step(at: &str, step: &EntryStep, report: &mut Report) {
    if !OBSTACLES.contains(&step.obstacle.as_str()) {
        report.add(at, format!("unknown obstacle `{}`", step.obstacle));
    }
    if let Some(tool) = &step.tool {
        if !TOOLS.contains(&tool.as_str()) {
            report.add(at, format!("unknown tool `{tool}`"));
        }
    }
    if let Some(skill) = &step.skill {
        if !SKILLS.contains(&skill.as_str()) {
            report.add(at, format!("unknown skill `{skill}`"));
        }
    }
    if !range_ok(step.turns) {
        report.add(at, "turns has its ends the wrong way round");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stamp(role: Role, rows: &[&str]) -> Stamp {
        Stamp {
            id: "test_stamp".into(),
            name: "test".into(),
            role,
            tiers: (1, 5),
            weight: 10,
            ranks: if matches!(role, Role::Cell | Role::Tomb | Role::Vault) {
                vec![Rank::Commoner]
            } else {
                Vec::new()
            },
            ground: Ground::Paved,
            rotate: true,
            mirror: true,
            tags: Vec::new(),
            rows: rows.iter().map(|r| r.to_string()).collect(),
        }
    }

    fn problems(role: Role, rows: &[&str]) -> String {
        check_stamp(&stamp(role, rows)).join("; ")
    }

    #[test]
    fn a_plain_room_passes() {
        assert_eq!(problems(Role::Chamber, &["#####", "#...#", "#.g.#", "##E##"]), "");
    }

    #[test]
    fn floor_on_the_edge_is_a_leak() {
        assert!(problems(Role::Chamber, &["#####", "#....", "##E##"]).contains("touches the outside"));
        // A missing corner leaks too, since looters step diagonally.
        assert!(problems(Role::Chamber, &["#### ", "#...#", "##E##"]).contains("touches the outside"));
    }

    #[test]
    fn a_room_needs_a_way_in() {
        assert!(problems(Role::Chamber, &["#####", "#...#", "#####"]).contains("no exit"));
        // A way up counts: a cairn is a closed room under its mound.
        assert_eq!(problems(Role::Entry, &["#####", "#.<.#", "#####"]), "");
    }

    #[test]
    fn walled_off_floor_is_found() {
        let found = problems(Role::Chamber, &["#######", "#..#..#", "#..#..#", "##E####"]);
        assert!(found.contains("cannot be reached"), "{found}");
    }

    #[test]
    fn furniture_in_a_doorway_blocks_it() {
        let found = problems(Role::Chamber, &["#####", "#...#", "#.t.#", "##E##"]);
        assert!(found.contains("no open ground behind it"), "{found}");
    }

    #[test]
    fn exits_split_by_an_obstacle_must_be_declared() {
        let rows = ["##e##", "#...#", "##X##", "#...#", "##e##"];
        assert!(problems(Role::Passage, &rows).contains("blocked_route"));
        let mut declared = stamp(Role::Passage, &rows);
        declared.tags.push("blocked_route".into());
        assert!(check_stamp(&declared).is_empty());
    }

    #[test]
    fn a_portcullis_needs_a_lever_on_the_near_side() {
        let no_lever = ["#####", "#S..#", "##G##", "#...#", "##E##"];
        assert!(problems(Role::Vault, &no_lever).contains("portcullis without a lever"));
        let far_lever = ["#####", "#S.L#", "##G##", "#...#", "##E##"];
        assert!(problems(Role::Vault, &far_lever).contains("no lever can be reached"));
        let near_lever = ["#####", "#S..#", "##G##", "#L..#", "##E##"];
        assert_eq!(problems(Role::Vault, &near_lever), "");
    }

    #[test]
    fn a_vault_hides_its_burial() {
        let open = ["#####", "#.S.#", "#...#", "##E##"];
        assert!(problems(Role::Vault, &open).contains("without passing an obstacle"));
        let bricked = ["#####", "#S..#", "##X##"];
        assert_eq!(problems(Role::Vault, &bricked), "");
    }

    #[test]
    fn roles_keep_their_promises() {
        assert!(problems(Role::Hall, &["##e##", "#...#", "##e##"]).contains("three exits"));
        assert!(problems(Role::Cell, &["##e##", "#.S.#", "##E##"]).contains("exactly one exit"));
        assert!(problems(Role::Shrine, &["#####", "#...#", "##E##"]).contains("altar"));
        assert!(problems(Role::Descent, &["#####", "#...#", "##E##"]).contains("`>`"));
        assert!(problems(Role::Lair, &["#####", "#...#", "##E##"]).contains("`@`"));
        assert!(problems(Role::Tomb, &["#####", "#...#", "##E##"]).contains("sarcophagus"));
    }

    #[test]
    fn unknown_glyphs_are_named() {
        assert!(problems(Role::Chamber, &["#####", "#.Z.#", "##E##"]).contains("'Z'"));
    }

    #[test]
    fn the_roster_has_no_gaps_between_tiers() {
        for tier in 1..=5 {
            assert!(CREATURES.iter().any(|(_, t)| *t == tier), "no creature of tier {tier}");
        }
    }
}
