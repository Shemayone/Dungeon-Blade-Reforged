//! The generated field: a moor of about a hundred mounds, each with a
//! crypt under it built from the chamber stamps in `data/stamps`.
//!
//! The surface is level 0 and the crypts are level 1, on one grid, so the
//! foot of a mound's stair lies under its mouth. Stamps, not noise: every
//! room is one somebody drew, turned and mirrored, joined to the next by
//! a short passage.

use crate::actor::ActorKind;
use crate::barrows::{self, PlanKind};
use crate::data::pick;
use crate::entity::{Dressing, ItemKind, ItemLocation, Make, OpenState, StructureKind, Stuck};
use crate::gen::{self, MoundState};
use crate::geom::GridPos;
use crate::loot::{self, Burial, Find, Rank, TombState};
use crate::map::Level;
use crate::maze;
use crate::picture::ChamberArt;
use crate::rings::Plan;
use crate::stamp::{self, content, Class, Exit, Grid, Role, Stamp};
use crate::tile::{Tile, WallPiece, MOUND_ENTRANCE};
use crate::trap::TrapKind;
use crate::validate::validate;
use crate::works::Work;
use crate::world::World;

pub(crate) const SURFACE: usize = 0;
pub(crate) const CRYPTS: usize = 1;

impl World {
    /// Older versions of the first field have the camp at index 2. On
    /// other hexes this index may hold a maze, kept house or sunk tomb.
    pub fn is_lower_cairn_level(&self, level: usize) -> bool {
        level == CRYPTS + 1
            && self.camp.level == Some(level + 1)
            && self.districts.is_empty()
            && self.setting.hex == Some(crate::country::map().field(0))
    }

    /// Both floors of a cairn use the same mound numbers and burial customs.
    pub fn is_crypt_level(&self, level: usize) -> bool {
        level == CRYPTS || self.is_lower_cairn_level(level)
    }
}

/// Which field to make.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldParams {
    /// A profile of `data/fields/profiles.ron`.
    pub profile: String,
    /// A ring of the same file.
    pub ring: String,
    /// Hand-made tombs laid already elsewhere in the region, which this
    /// field must not lay again.
    pub tombs_taken: Vec<String>,
    /// Which of the three hands of the lich this field's is, where the
    /// region has settled it; otherwise the field's own roll.
    pub hand: Option<crate::hand::HandKind>,
    /// The lie of the land, of `data/fields/lies.ron`.
    pub lie: String,
    /// Not a field at all, but a few cairns on a hexagon of the open
    /// country (`wild.rs`).
    pub lone: Option<crate::wild::Lone>,
    /// The hexagon the field lies on, where it is one of a country: its
    /// ground is laid round the field. A field made alone has none.
    pub land: Option<crate::wild::Site>,
}

impl Default for FieldParams {
    fn default() -> Self {
        Self {
            profile: "maze_field".to_string(),
            ring: "near".to_string(),
            tombs_taken: Vec::new(),
            hand: None,
            lie: crate::lie::CROWN.to_string(),
            lone: None,
            land: None,
        }
    }
}

/// What is known of a mound beyond its mouth and its state.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MoundInfo {
    /// Its size, as a place in the sizes of `data/fields/mounds.ron`.
    pub size: u8,
    /// Its footprint on the surface: left, top, width, height.
    pub rect: (i32, i32, i32, i32),
    /// The tier its crypt rolls on.
    pub tier: u8,
    /// The rank of whoever it was raised for.
    pub rank: Rank,
    /// How many chambers lie under it.
    pub chambers: u8,
    /// One of them is a lair.
    pub lair: bool,
}

/// How many times a field is rolled again before the last roll is kept
/// as it is.
const ROLLS: u64 = 8;

/// A field for a seed. The same seed and data give the same field.
pub fn generate(seed: u64, params: &FieldParams) -> World {
    generate_watched(seed, params, &mut |_| {})
}

/// As [`generate`], telling `watch` what it is doing as it goes, for
/// whoever is waiting on it.
pub fn generate_watched(
    seed: u64,
    params: &FieldParams,
    watch: &mut dyn FnMut(&'static str),
) -> World {
    let mut last = None;
    for n in 0..ROLLS {
        let world = roll_watched(reroll_seed(seed, n), params, watch);
        watch("Walking it over");
        if validate(&world, params).is_empty() {
            return world;
        }
        last = Some(world);
    }
    last.expect("at least one roll was made")
}

/// The seed of the `n`th roll of a field.
fn reroll_seed(seed: u64, n: u64) -> u64 {
    seed.wrapping_add(n.wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

/// One roll of a field, sound or not: what [`generate`] makes before
/// it checks and rolls again.
pub fn roll(seed: u64, params: &FieldParams) -> World {
    roll_watched(seed, params, &mut |_| {})
}

/// The stream of one stage of the generator: its own, so that a change
/// to what one stage draws leaves the others as they were.
pub(crate) fn stage_rng(seed: u64, stage: &str) -> crate::rng::Rng {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for b in stage.bytes() {
        hash = (hash ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut rng = crate::rng::Rng::new(seed ^ hash);
    // One draw, so that near seeds do not give near streams.
    rng.next_u64();
    rng
}

/// Cells reached from `start` in four directions over cells `open` allows.
pub(crate) fn flood(
    level: &Level,
    start: &[(i32, i32)],
    open: impl Fn(i32, i32) -> bool,
) -> Vec<bool> {
    let mut seen = vec![false; (level.width * level.height) as usize];
    let mut queue = std::collections::VecDeque::new();
    for &(x, y) in start {
        if level.in_bounds(x, y) {
            seen[(y * level.width + x) as usize] = true;
            queue.push_back((x, y));
        }
    }
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in stamp::DIR4 {
            let (nx, ny) = (x + dx, y + dy);
            if !level.in_bounds(nx, ny) {
                continue;
            }
            let i = (ny * level.width + nx) as usize;
            if !seen[i] && open(nx, ny) {
                seen[i] = true;
                queue.push_back((nx, ny));
            }
        }
    }
    seen
}

#[cfg(test)]
pub(crate) fn roll_field_for_test(seed: u64) -> World {
    roll(seed, &FieldParams::default())
}

fn roll_watched(seed: u64, params: &FieldParams, watch: &mut dyn FnMut(&'static str)) -> World {
    let mut world = before_secrets(seed, params, watch);
    crate::secrets::place(&mut world, seed);
    crate::burials::count_defences(&mut world);
    world.bogwalkers_turn();
    crate::barrow_dead::place(&mut world, seed);
    crate::unmarked::place(&mut world, seed, params);
    crate::engines::place(&mut world, seed);
    // Fit the stairs only after hidden rooms, burials and traps are settled.
    if world.is_lower_cairn_level(CRYPTS + 1) {
        crate::lower_cairns::place(&mut world, seed);
        crate::burials::count_defences(&mut world);
    }
    // Keep the original trailhead free of scenery and all subsequent
    // structure IDs stable by removing this post after generation.
    world.clear_first_cairn_signs();
    world
}

pub(super) fn before_secrets(
    seed: u64,
    params: &FieldParams,
    watch: &mut dyn FnMut(&'static str),
) -> World {
    let c = content();
    let profile = c.profile(&params.profile).unwrap_or(&c.fields.profiles[0]);
    let ring_bonus = c.ring(&params.ring).map_or(0, |r| r.crypt_tier_bonus);
    // The field's own ground, and what it is a part of.
    let (iw, ih) = (profile.size.0 as i32, profile.size.1 as i32);
    let margin = profile.margin as i32;
    let around = params.land.map(|site| crate::lie::Around {
        land: crate::ground::Land::new(site.seed, site.hex),
        shift: (
            (crate::ground::WIDTH - iw) / 2,
            (crate::ground::HEIGHT - ih) / 2,
        ),
    });
    let (dx, dy) = around.as_ref().map_or((0, 0), |a| a.shift);
    let (w, h) = (iw + 2 * dx, ih + 2 * dy);

    watch("Laying out the moor");
    let mut world = World::empty(seed);
    world.rng = stage_rng(seed, "surface");
    world.levels = vec![Level::new(w, h), Level::new(w, h)];
    if profile.maze.is_some() {
        world.levels.push(Level::new(w, h));
    }
    world.alarm_x100 = vec![0; world.levels.len()];

    // The trail comes in over the bog from the south.
    let trail_x = w / 2;
    let trail_top = if params.lone.is_some() {
        h / 2
    } else {
        dy + ih - margin - 2
    };
    let on_trail = |x: i32, y: i32| (x - trail_x).abs() <= 2 && y >= trail_top - 2;

    // Grass, going to bog toward the edges.
    for y in 0..h {
        for x in 0..w {
            let edge = if around.is_some() {
                margin
            } else {
                x.min(y).min(w - 1 - x).min(h - 1 - y)
            };
            let wet = edge < 3
                || (edge < margin - 2 && world.rng.percent((60 * (margin - edge) / margin) as u32));
            let tile = if wet && !on_trail(x, y) {
                Tile::Bog {
                    variant: world.rng.below_incl(1) as u8,
                }
            } else {
                Tile::Grass {
                    variant: world.rng.below_incl(20) as u8,
                }
            };
            world.levels[SURFACE].set_tile(x, y, tile);
        }
    }
    if let Some(lone) = params.lone {
        crate::ground::paint(&mut world, lone.land, lone.hex);
    } else {
        // On the way to camp it is trodden less and less.
        let far = |y: i32| ((y - trail_top - 14) * 2).clamp(0, 100) as u32;
        for y in trail_top..h {
            if around.is_some() && world.rng.percent(far(y)) {
                continue;
            }
            world.levels[SURFACE].set_tile(trail_x, y, Tile::Path);
        }
    }
    let mut trailhead = GridPos::new(SURFACE, trail_x, trail_top - 1);

    // The maze is planned before the mounds, so that those over it can
    // be given their stairs.
    world.rng = stage_rng(seed, "districts");
    let ring_tiers = c.ring(&params.ring).map_or((1, 3), |r| r.tiers);
    // A kept house's is laid out later, under its hill.
    let delve = params.lone.and_then(|l| l.delve);
    let mut maze_plan = profile
        .maze
        .as_ref()
        .filter(|_| delve.is_none())
        .map(|m| maze::plan(&mut world.rng, m, (iw, ih), ring_tiers, iw / 2))
        .map(|mut plan| {
            if around.is_some() {
                plan.embed((dx, dy), (w, h));
            }
            plan
        });

    // The sockets kept for tombs made by hand, before anything is cut.
    let mut sockets = crate::tomb::SocketPlan::new(seed, params, profile, maze_plan.as_ref());

    // What mounds there are to be, largest first.
    watch("Raising the mounds");
    world.rng = stage_rng(seed, "mounds");
    let count = world
        .rng
        .range(profile.mounds.0 as i32, profile.mounds.1 as i32);
    let count = params.lone.map_or(count, |l| l.mounds as i32);
    let size_table: Vec<(usize, u32)> = profile
        .mound_sizes
        .iter()
        .filter_map(|(id, share)| {
            c.mounds
                .sizes
                .iter()
                .position(|s| s.id == *id)
                .map(|i| (i, *share))
        })
        .collect();
    let state_table: Vec<(usize, u32)> = c
        .mounds
        .states
        .iter()
        .enumerate()
        .map(|(i, s)| (i, s.share))
        .collect();
    let mut wanted = Vec::new();
    let mut ranks = stage_rng(seed, "mound ranks");
    for _ in 0..count {
        let state = pick(&mut world.rng, &state_table);
        let size = pick(&mut world.rng, &size_table);
        let (mw, mh) = if c.mounds.states[state].has_crypt {
            let ((w0, h0), (w1, h1)) = c.mounds.sizes[size].footprint;
            // The mound's turf is drawn from pieces that need six tiles.
            (
                world.rng.range((w0 as i32).max(6), (w1 as i32).max(6)),
                world.rng.range((h0 as i32).max(6), (h1 as i32).max(6)),
            )
        } else {
            (1, 1)
        };
        wanted.push(Plan {
            size,
            state,
            rect: (0, 0, mw, mh),
            rank: pick(&mut ranks, &c.mounds.sizes[size].ranks),
            tomb: None,
        });
    }
    let tomb = params.lone.and_then(|l| l.tomb);
    let hill = tomb.map(|t| t.def().hill()).or(delve.map(|d| d.hill()));
    if let Some(def) = hill {
        let sizes = &c.mounds.sizes;
        let states = &c.mounds.states;
        wanted = vec![Plan {
            size: sizes
                .iter()
                .position(|s| s.id == "great_barrow")
                .unwrap_or(0),
            state: states.iter().position(|s| s.id == def.state).unwrap_or(0),
            rect: (0, 0, def.footprint.0, def.footprint.1),
            rank: def.rank,
            tomb: Some(def),
        }];
    }
    let (mut plans, lay) = if params.lone.is_some() {
        let sizes: Vec<(i32, i32)> = wanted.iter().map(|p| (p.rect.2, p.rect.3)).collect();
        let mut rng = stage_rng(seed, "seats");
        let room = |x: i32, y: i32| {
            // The maze has to lie under the hill, one way round or another,
            // wherever under it the stair comes down.
            let (_, _, mw, mh) = wanted[0].rect;
            delve.is_none_or(|d| d.lies_under((x + mw / 2, y + mh / 2), (w, h)))
        };
        let seats = crate::ground::seat(&mut world, &mut rng, &sizes, hill.is_some(), room);
        for (plan, (x, y)) in wanted.iter_mut().zip(seats) {
            (plan.rect.0, plan.rect.1) = (x, y);
        }
        world.delves.ground.stands = delve;
        (wanted, None)
    } else {
        let (mut plans, mut lay) = crate::lie::layout(
            &mut world,
            seed,
            profile,
            &params.lie,
            around.as_ref(),
            wanted,
        );
        if around.is_some() {
            for plan in &mut plans {
                plan.rect.0 += dx;
                plan.rect.1 += dy;
            }
            if let Some((at, _)) = &mut world.crown {
                *at = at.offset(dx, dy);
            }
            lay.embed((dx, dy), (w, h));
        }
        (plans, Some(lay))
    };
    // In the order a looter walking in from the trail would number them.
    plans.sort_by_key(|p| {
        let (dx, dy) = (
            p.rect.0 + p.rect.2 / 2 - trail_x,
            p.rect.1 + p.rect.3 / 2 - trail_top,
        );
        dx * dx + dy * dy
    });

    // The ground under each mound is kept for its own crypt, and the
    // largest crypts are cut first, while there is room to spread.
    let mut taken = vec![0u16; (w * h) as usize];
    // A mound's zone is its number among the mounds with crypts.
    let mut zones = Vec::new();
    let mut crypts = 0u16;
    for plan in &plans {
        if c.mounds.states[plan.state].has_crypt {
            crypts += 1;
            zones.push(crypts);
        } else {
            zones.push(0);
        }
    }
    for (i, plan) in plans.iter().enumerate() {
        if zones[i] == 0 {
            continue;
        }
        let (x0, y0, mw, mh) = plan.rect;
        for y in (y0 - 2).max(0)..(y0 + mh + 2).min(h) {
            for x in (x0 - 2).max(0)..(x0 + mw + 2).min(w) {
                taken[(y * w + x) as usize] = zones[i];
            }
        }
    }
    // Which mounds lead down: the nearest fit one over the first
    // district, then others by their size's chance, two to a district at
    // most.
    // In the order they are tried, with more than are wanted: not every
    // crypt has room for a stair, nor every stair a landing below.
    let mut leads: Vec<usize> = Vec::new();
    let mut ways_wanted = 0;
    if let (Some(plan), Some(maze)) = (&maze_plan, &profile.maze) {
        let mouth = |p: &Plan| (p.rect.0 + p.rect.2 / 2 - 1, p.rect.1 + p.rect.3 - 1);
        let fit: Vec<(usize, usize, u32)> = plans
            .iter()
            .enumerate()
            .filter(|(i, p)| zones[*i] != 0 && c.mounds.sizes[p.size].may_lead_down > 0)
            .filter_map(|(i, p)| {
                let (x, y) = mouth(p);
                plan.cell_at(x, y, 11)
                    .map(|cell| (i, cell, c.mounds.sizes[p.size].may_lead_down))
            })
            .collect();
        ways_wanted = world
            .rng
            .range(maze.entrances.0 as i32, maze.entrances.1 as i32) as usize;
        // One of the ways in is the pit where the roof fell in.
        ways_wanted = ways_wanted.saturating_sub(1);
        // `plans` is sorted by distance from the trail.
        let first = fit
            .iter()
            .find(|(_, cell, _)| *cell == plan.start)
            .or(fit.first())
            .copied();
        if let Some((i, _, _)) = first {
            leads.push(i);
        }
        let mut pool: Vec<(usize, usize, u32)> = fit
            .into_iter()
            .filter(|(i, _, _)| !leads.contains(i))
            .collect();
        // The next few over shallow districts, where there are any: a new
        // looter is owed more than one way in to what they can face.
        let lowest = plan.cells.iter().map(|c| c.tier).min().unwrap_or(1);
        let shallow = |cell: usize| plan.cells[cell].tier <= lowest + 1;
        while !pool.is_empty() {
            let early = leads.len() < 6 && pool.iter().any(|f| shallow(f.1));
            let table: Vec<(usize, u32)> = pool
                .iter()
                .enumerate()
                .filter(|(_, f)| !early || shallow(f.1))
                .map(|(n, f)| (n, f.2))
                .collect();
            let (i, _, _) = pool.swap_remove(pick(&mut world.rng, &table));
            leads.push(i);
        }
    }
    watch("Cutting the crypts");
    world.rng = stage_rng(seed, "crypts");
    let mut order: Vec<usize> = (0..plans.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(plans[i].rect.2 * plans[i].rect.3));
    let mut raised = Vec::new();
    for i in order {
        let plan = &plans[i];
        if !c.mounds.states[plan.state].has_crypt {
            let at = GridPos::new(SURFACE, plan.rect.0, plan.rect.1);
            world.spawn_structure(StructureKind::MarkerStones, at);
            continue;
        }
        raised.push((
            i,
            raise_mound(&mut world, &mut taken, plan, zones[i], ring_bonus),
        ));
    }
    // Reserve room for the hand-made tombs before ordinary chambers can
    // fill the space between mounds. Try every eligible barrow for a large
    // socket before the small ones. Keep a way out for the rest of the crypt.
    use crate::tomb::SocketSize;
    for size in [SocketSize::Large, SocketSize::Small] {
        for (_, mound) in &mut raised {
            if sockets.in_crypts == 0 {
                break;
            }
            let crypt = &mut mound.crypt;
            if crypt.great
                && !crypt.full()
                && crypt.tombs == 0
                && crypt.open.len() >= 2
                && cut_crypt_socket(&mut world, &mut taken, crypt, &mut sockets, Some(size))
            {
                sockets.in_crypts -= 1;
                crypt.least = crypt.least.saturating_sub(1);
                crypt.wants = crypt.wants.saturating_sub(1);
            }
        }
    }
    // Every crypt gets the least its size promises before any spreads.
    for (i, mound) in raised.iter_mut() {
        fill_crypt(&mut world, &mut taken, &mut mound.crypt, &plans[*i]);
    }
    // The stairs to the maze, where the landing below has room.
    let mut stairs: Vec<(usize, GridPos)> = Vec::new();
    if let (Some(delve), Some((_, mound))) = (delve, raised.first_mut()) {
        // A kept house is laid out about the foot of its one stair.
        add_descent(&mut world, &mut taken, &mut mound.crypt);
        if let Some(at) = mound.crypt.descent {
            let mut rng = stage_rng(seed, "districts");
            let plan = delve.lay_out(&mut rng, (at.x, at.y), (w, h));
            stairs.push((plan.start, GridPos::new(maze::MAZE, at.x, at.y)));
            sockets.in_maze = vec![delve.heart()];
            maze_plan = Some(plan);
        }
    }
    if let Some(plan) = maze_plan.as_ref().filter(|_| delve.is_none()) {
        let mut over = vec![0u8; plan.cells.len()];
        for lead in &leads {
            if stairs.len() >= ways_wanted {
                break;
            }
            let Some((_, mound)) = raised.iter_mut().find(|(i, _)| i == lead) else {
                continue;
            };
            if mound.crypt.full() {
                continue;
            }
            add_descent(&mut world, &mut taken, &mut mound.crypt);
            let Some(at) = mound.crypt.descent else {
                continue;
            };
            match plan.cell_at(at.x, at.y, 8) {
                Some(cell) if over[cell] < 2 && stairs.iter().all(|(_, s)| s.distance(at) > 12) => {
                    over[cell] += 1;
                    stairs.push((cell, GridPos::new(maze::MAZE, at.x, at.y)));
                }
                _ => {
                    // No room under it: the stair was never cut.
                    world.levels[CRYPTS].set_tile(at.x, at.y, Tile::StoneFloor { variant: 0 });
                    mound.crypt.descent = None;
                }
            }
        }
    }
    for (i, mound) in raised.iter_mut() {
        let wants = mound.crypt.wants;
        if !mound.crypt.chambers.is_empty() {
            grow_crypt(&mut world, &mut taken, &mut mound.crypt, &plans[*i], wants);
        }
    }
    // Sockets under great barrows, each with the tomb that fits it, on
    // what exits the grown crypts have left.
    if sockets.in_crypts > 0 {
        let mut great: Vec<usize> = (0..raised.len())
            .filter(|&k| {
                let crypt = &raised[k].1.crypt;
                crypt.great && !crypt.full() && crypt.tombs == 0 && !crypt.chambers.is_empty()
            })
            .collect();
        for i in (1..great.len()).rev() {
            let j = sockets.rng.below_incl(i as u32) as usize;
            great.swap(i, j);
        }
        // A great barrow that could not grow to the chambers its size
        // promises takes a socket first: the socket is one of them.
        great.sort_by_key(|&k| {
            let crypt = &raised[k].1.crypt;
            crypt.chambers.len() >= crypt.least
        });
        for k in great {
            if sockets.in_crypts == 0 {
                break;
            }
            if cut_crypt_socket(
                &mut world,
                &mut taken,
                &mut raised[k].1.crypt,
                &mut sockets,
                None,
            ) {
                sockets.in_crypts -= 1;
            }
        }
    }
    raised.sort_by_key(|(i, _)| *i);
    let mut customs = stage_rng(seed, "burial customs");
    let mut hazards = stage_rng(seed, "burial traps");
    let mut chiefs = Vec::new();
    for (i, mound) in raised {
        let start = world.traps.len();
        let (mound, info, chief) = finish_mound(&mut world, &plans[i], mound);
        chiefs.push(chief);
        world.mounds.push(mound);
        world.mound_info.push(info);
        let armed = c.mounds.states[plans[i].state].traps_armed;
        crate::burials::prepare(&mut world, start, armed, &mut customs, &mut hazards);
    }
    dress_walls(&mut world, CRYPTS);
    if let Some(lay) = &lay {
        let lie = crate::lie::lie(&params.lie);
        crate::moorland::paint(&mut world, seed, lie, lay, &plans, margin, around.as_ref());
    }
    if let Some(site) = params.land {
        world.setting = crate::wild::Setting {
            hex: Some(site.hex),
            own: (dx, dy, iw, ih),
        };
        let mouths: Vec<(i32, i32)> = world.mounds.iter().map(|(p, _)| (p.x, p.y + 1)).collect();
        crate::ground::open_ways_from(&mut world, site.hex, (trailhead.x, trailhead.y), &mouths);
    }
    if let Some(hill) = hill {
        crate::wayside::set_stones(&mut world, hill.stones, plans[0].rect);
    }
    if let Some(tomb) = tomb {
        let chief = chiefs.first().copied().flatten();
        // A sunk tomb's lies at the bottom of it.
        if tomb.def().sunk.is_none() {
            crate::wayside::lay_prize(&mut world, tomb, chief);
        }
        crate::remains::name_the_chief(&mut world, tomb, chief);
    }
    if let Some(lone) = params.lone {
        let mouths: Vec<(i32, i32)> = world.mounds.iter().map(|(p, _)| (p.x, p.y + 1)).collect();
        trailhead = crate::ground::open_ways(&mut world, lone.hex, &mouths);
    }
    if let Some(plan) = &maze_plan {
        maze::build(&mut world, plan, &stairs, &sockets.in_maze, seed, watch);
    }
    world.rng = stage_rng(seed, "lords");
    world.found_lords();
    world.rng = stage_rng(seed, "hands");
    if delve.is_none() {
        world.found_hands(params.hand);
    }
    // The puzzles roll on a stream of their own and hand the old one
    // back, so that what is made after them is as it was before them.
    let after = std::mem::replace(&mut world.rng, stage_rng(seed, "puzzles"));
    world.found_puzzles();
    world.rng = stage_rng(seed, "snares");
    world.found_snares();
    // The deep under a deep field, before the tombs: the last of them is
    // cut in it.
    if profile.maze.as_ref().is_some_and(|m| m.deep) {
        world.rng = stage_rng(seed, "depths");
        world.found_depths();
    }
    world.rng = stage_rng(seed, "tombs");
    world.found_tombs();
    // The princess is laid by the last tomb's map: the Wyrm holds her.
    world.chain_the_princess();
    world.rng = after;

    if let Some(tomb) = params.lone.and_then(|l| l.tomb) {
        crate::shafts::dig(&mut world, seed, tomb);
    }
    if crate::lower_cairns::eligible(params) {
        crate::lower_cairns::reserve(&mut world);
    }
    if params.lone.is_some() {
        world.build_camp_without_post(trailhead);
    } else {
        world.build_camp(trailhead);
    }
    world.player_mut().pos = trailhead;
    if params.lone.is_none() {
        crate::antiquities::place(&mut world, seed);
    }
    crate::burials::conceal(&mut world, seed, &chiefs);
    if tomb.is_none() {
        crate::remains::choose_first_cairns(&mut world, seed, &chiefs);
    }
    world
}

/// The state of the game's own list that a state of the file stands for.
fn state_of(id: &str) -> MoundState {
    match id {
        "sealed" => MoundState::Sealed,
        "buried" => MoundState::Buried,
        "plundered" => MoundState::Plundered,
        "collapsed" => MoundState::Collapsed,
        _ => MoundState::Open,
    }
}

/// The turf, the mouth and what shuts it, and the crypt beneath.
fn raise_mound(
    world: &mut World,
    taken: &mut [u16],
    plan: &Plan,
    zone: u16,
    ring_bonus: u8,
) -> Raised {
    let c = content();
    let size = &c.mounds.sizes[plan.size];
    let (x0, y0, mw, mh) = plan.rect;
    let (x1, y1) = (x0 + mw - 1, y0 + mh - 1);
    let door = x0 + mw / 2 - 1;

    for y in y0..=y1 {
        for x in x0..=x1 {
            if let Some(piece) = gen::mound_piece(x, y, x0, y0, x1, y1, door) {
                world.levels[SURFACE].set_tile(x, y, Tile::Mound(piece));
            }
            world.levels[SURFACE].set_zone(x, y, zone);
        }
    }
    let mouth = GridPos::new(SURFACE, door, y1);
    world.levels[SURFACE].set_tile(door, y1, Tile::Mound(MOUND_ENTRANCE));
    // Nothing grows wet right in front of a door.
    for x in door - 1..=door + 1 {
        let variant = world.rng.below_incl(20) as u8;
        world.levels[SURFACE].set_tile(x, y1 + 1, Tile::Grass { variant });
    }

    let tier =
        (world.rng.range(size.tiers.0 as i32, size.tiers.1 as i32) as u8 + ring_bonus).min(5);
    let rank = plan.rank;
    let lair = world.rng.percent(size.lair_chance);
    let (tier, lair) = match plan.tomb {
        Some(def) => (def.tier, def.lord),
        None => (tier, lair),
    };
    let crypt = begin_crypt(world, taken, zone, mouth, plan, tier, lair);
    Raised {
        mouth,
        tier,
        rank,
        crypt,
    }
}

/// A mound between the raising of its turf and the filling of its crypt.
struct Raised {
    mouth: GridPos,
    tier: u8,
    rank: Rank,
    crypt: Crypt,
}

/// What shuts the mound, what lies in its crypt, and the record of it.
fn finish_mound(
    world: &mut World,
    plan: &Plan,
    raised: Raised,
) -> ((GridPos, MoundState), MoundInfo, Option<crate::StructureId>) {
    let def = &content().mounds.states[plan.state];
    let state = state_of(&def.id);
    let Raised {
        mouth,
        tier,
        rank,
        crypt,
    } = raised;
    let tombs = crypt.tombs;
    let crypt = crypt.chambers;

    match state {
        MoundState::Sealed => {
            world.spawn_structure(StructureKind::Capstone, mouth);
        }
        MoundState::Buried => {
            let buried = world.spawn_structure(StructureKind::BuriedEntrance, mouth);
            let (least, most) = def
                .entry_steps
                .first()
                .map_or((300, 600), |step| step.turns);
            world.structures[buried.0 as usize].base_turns =
                world.rng.range(least as i32, most as i32) as u32;
        }
        MoundState::Collapsed => {
            world.spawn_structure(StructureKind::Shaft, mouth);
        }
        MoundState::Open | MoundState::Plundered => {}
    }

    let chambers = (crypt.len() + tombs) as u8;
    let chief = populate(world, &crypt, &crypt_fill(plan, tier, rank));
    let info = MoundInfo {
        size: plan.size as u8,
        rect: plan.rect,
        tier,
        rank,
        chambers,
        lair: crypt.iter().any(|ch| ch.role == Role::Lair),
    };
    ((mouth, state), info, chief)
}

/// Where a stamp is being cut: the level and the zone it belongs to.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Site {
    pub level: usize,
    pub zone: u16,
}

/// A chamber as it was carved: what it is for and where its furniture
/// and sockets fell.
pub(crate) struct Chamber {
    pub role: Role,
    pub marks: Vec<(char, GridPos)>,
}

/// An opening of a carved stamp that nothing is joined to yet.
pub(crate) struct Opening {
    pub tiles: Vec<(i32, i32)>,
    pub facing: (i32, i32),
    pub glyph: char,
}

impl Opening {
    /// The tile before it, outside what it opens.
    pub fn beyond(&self) -> (i32, i32) {
        let (x, y) = self.tiles[0];
        (x + self.facing.0, y + self.facing.1)
    }
}

pub(crate) fn index(level: &Level, x: i32, y: i32) -> usize {
    (y * level.width + x) as usize
}

/// Ground that is carved already, whoever carved it.
pub(crate) const CARVED: u16 = u16::MAX;

/// Whether ground is uncut and not kept for another mound's crypt.
pub(crate) fn free(owner: u16, zone: u16) -> bool {
    owner == 0 || owner == zone
}

/// Whether a stamp can be set down with its corner at `(ox, oy)`.
pub(crate) fn stamp_fits(
    level: &Level,
    taken: &[u16],
    zone: u16,
    grid: &Grid,
    ox: i32,
    oy: i32,
) -> bool {
    grid.positions().all(|(x, y)| {
        if grid.at(x, y) == ' ' {
            return true;
        }
        let (wx, wy) = (ox + x, oy + y);
        wx >= 1
            && wy >= 1
            && wx < level.width - 1
            && wy < level.height - 1
            && free(taken[index(level, wx, wy)], zone)
    })
}

/// Cuts a stamp into the crypt level. Openings on its edge stay wall
/// until something is joined to them; they are returned.
#[allow(clippy::too_many_arguments)]
pub(crate) fn carve(
    world: &mut World,
    taken: &mut [u16],
    site: Site,
    stamp: &Stamp,
    grid: &Grid,
    ox: i32,
    oy: i32,
    shaft: bool,
) -> (Chamber, Vec<Opening>) {
    // A tomb made by hand is left out of the rooms that are restocked,
    // shut as vaults or given lords: it is furnished as it was drawn.
    if stamp.role != Role::Passage && !stamp.has_tag("authored_tomb") {
        world.record_room(
            site.level,
            (ox, oy, grid.w, grid.h),
            site.zone,
            stamp.role == Role::Lair,
        );
    }
    // A socket kept for a tomb made by hand: where it lies, and how it
    // was turned to lie there.
    if stamp.has_tag(crate::tomb::KEPT) {
        world.note_socket(site, stamp, grid, ox, oy);
    }
    // A chamber drawn from one picture, where it lies as the picture does.
    if let Some(art) = stamp.tags.iter().find_map(|t| ChamberArt::of_tag(t)) {
        if (grid.w, grid.h) == art.size() {
            world.record_picture(site.level, ox, oy, art.as_cut(ox, oy));
        }
    }
    let (marks, openings) = cut_grid(world, taken, site, stamp.ground, grid, (ox, oy), shaft);
    (
        Chamber {
            role: stamp.role,
            marks,
        },
        openings,
    )
}

/// Cuts a great work with its corner at `(ox, oy)`: every room of it a
/// chamber of its own, and what lies in none of them a passage.
pub(crate) fn carve_work(
    world: &mut World,
    taken: &mut [u16],
    site: Site,
    ground: stamp::Ground,
    work: &Work,
    (ox, oy): (i32, i32),
) -> (Vec<Chamber>, Vec<Opening>) {
    // The smallest first: whoever asks which room a tile is in is told
    // the first that holds it, and one may lie within another.
    let mut order: Vec<usize> = (0..work.rooms.len()).collect();
    order.sort_by_key(|&n| (work.rooms[n].1 .2 * work.rooms[n].1 .3, n));
    for &n in &order {
        let (role, (x, y, w, h)) = work.rooms[n];
        if role != Role::Passage {
            let rect = (ox + x, oy + y, w, h);
            world.record_room(site.level, rect, site.zone, role == Role::Lair);
        }
    }
    let (marks, openings) = cut_grid(world, taken, site, ground, &work.grid, (ox, oy), false);
    let mut chambers: Vec<Chamber> = work
        .rooms
        .iter()
        .map(|(role, _)| Chamber {
            role: *role,
            marks: Vec::new(),
        })
        .collect();
    let mut between = Vec::new();
    for (ch, pos) in marks {
        match work.room_at(pos.x - ox, pos.y - oy) {
            Some(n) => chambers[n].marks.push((ch, pos)),
            None => between.push((ch, pos)),
        }
    }
    if !between.is_empty() {
        chambers.push(Chamber {
            role: Role::Passage,
            marks: between,
        });
    }
    (chambers, openings)
}

/// Cuts a drawing tile by tile. Comes back with the furniture and sockets
/// in it, by their glyphs, and the openings on its edge.
fn cut_grid(
    world: &mut World,
    taken: &mut [u16],
    site: Site,
    ground: stamp::Ground,
    grid: &Grid,
    (ox, oy): (i32, i32),
    shaft: bool,
) -> (Vec<(char, GridPos)>, Vec<Opening>) {
    let exits: Vec<Exit> = grid.exits();
    let is_exit = |x: i32, y: i32| exits.iter().any(|e| e.tiles.contains(&(x, y)));
    let mut marks = Vec::new();
    for (x, y) in grid.positions() {
        let ch = grid.at(x, y);
        if ch == ' ' {
            continue;
        }
        let pos = GridPos::new(site.level, ox + x, oy + y);
        let i = index(&world.levels[site.level], pos.x, pos.y);
        taken[i] = CARVED;
        world.levels[site.level].set_zone(pos.x, pos.y, site.zone);
        let ground = match ground {
            stamp::Ground::Earth => Tile::EarthFloor,
            stamp::Ground::Paved => Tile::StoneFloor {
                variant: world.rng.below_incl(3) as u8,
            },
        };
        let wall = Tile::Wall(WallPiece::Horizontal(0));
        let tile = if is_exit(x, y) {
            wall
        } else {
            match ch {
                '#' => wall,
                'N' | 'F' => {
                    marks.push((ch, pos));
                    wall
                }
                'o' => Tile::Pillar,
                '~' => Tile::Water { deep: false },
                '.' => Tile::StoneFloor {
                    variant: world.rng.below_incl(3) as u8,
                },
                ',' => Tile::EarthFloor,
                '=' => Tile::Water { deep: true },
                '<' if shaft => {
                    marks.push((ch, pos));
                    ground
                }
                '<' => Tile::StairsUp,
                '+' | '\'' | 'X' | '?' | 'G' => {
                    marks.push((ch, pos));
                    Tile::Doorway
                }
                _ => match stamp::class_of(ch) {
                    Class::Solid => wall,
                    _ => {
                        if ch != '>' {
                            marks.push((ch, pos));
                            ground
                        } else if site.level == CRYPTS {
                            // The way on down, to the maze.
                            marks.push((ch, pos));
                            Tile::StairsDown
                        } else {
                            ground
                        }
                    }
                },
            }
        };
        world.levels[site.level].set_tile(pos.x, pos.y, tile);
    }
    // What stands in a fixed way through, inside the stamp.
    for (ch, pos) in marks.clone() {
        stand_in_opening(world, ch, pos);
    }
    marks.retain(|(ch, _)| !matches!(ch, '+' | '\'' | 'X' | '?' | 'G'));
    let openings = exits
        .into_iter()
        .map(|e| Opening {
            tiles: e.tiles.iter().map(|(x, y)| (ox + x, oy + y)).collect(),
            facing: e.facing,
            glyph: e.glyph,
        })
        .collect();
    (marks, openings)
}

/// The door, grate, brickwork or false wall of a way through.
fn stand_in_opening(world: &mut World, glyph: char, pos: GridPos) {
    match glyph {
        '+' => {
            let door = world.spawn_structure(StructureKind::Door, pos);
            if world.rng.percent(20) {
                world.structures[door.0 as usize].stuck = Stuck::Unknown;
            }
        }
        'X' => {
            world.spawn_structure(StructureKind::BrickedWall, pos);
        }
        '?' => {
            let door = world.spawn_structure(StructureKind::SecretDoor, pos);
            world.structures[door.0 as usize].hidden = true;
        }
        'G' => {
            world.spawn_structure(StructureKind::Portcullis, pos);
        }
        '%' => {
            let rubble = world.spawn_structure(StructureKind::Rubble, pos);
            world.structures[rubble.0 as usize].base_turns = 120;
        }
        _ => {}
    }
}

/// Opens the first `width` tiles of an opening and leaves the rest wall.
pub(crate) fn open_up(
    world: &mut World,
    level: usize,
    opening: &Opening,
    width: usize,
    door: bool,
) {
    for (n, &(x, y)) in opening.tiles.iter().enumerate() {
        if n >= width {
            break;
        }
        let pos = GridPos::new(level, x, y);
        let floor = Tile::StoneFloor {
            variant: world.rng.below_incl(3) as u8,
        };
        match opening.glyph {
            'e' | 'E' if width == 1 && door => {
                world.levels[level].set_tile(x, y, Tile::Doorway);
                stand_in_opening(world, '+', pos);
            }
            'e' | 'E' => world.levels[level].set_tile(x, y, floor),
            '%' => {
                world.levels[level].set_tile(x, y, floor);
                stand_in_opening(world, '%', pos);
            }
            glyph => {
                world.levels[level].set_tile(x, y, Tile::Doorway);
                stand_in_opening(world, glyph, pos);
            }
        }
    }
}
/// A crypt while it is being cut: what it has, what it still wants and
/// where more may be hung.
struct Crypt {
    site: Site,
    tier: u8,
    great: bool,
    wants: usize,
    /// The fewest and the most chambers its mound's size promises.
    least: usize,
    most: usize,
    lair_owed: bool,
    crossings: u32,
    chambers: Vec<Chamber>,
    /// Hand-made tombs cut on it: chambers of the crypt that are not
    /// filled as the others are.
    tombs: usize,
    open: Vec<Opening>,
    /// Where its stair to the maze stands, if it has one.
    descent: Option<GridPos>,
}

impl Crypt {
    /// Whether it has all the chambers a mound of its size may have.
    fn full(&self) -> bool {
        self.chambers.len() + self.tombs >= self.most
    }

    fn suits(&self, s: &Stamp) -> bool {
        s.tiers.0 <= self.tier.max(1) && (self.great || !s.has_tag("great_barrow"))
    }
}

/// Three ways on from a passage's end, for where exits run out.
pub(crate) fn crossing() -> Stamp {
    Stamp {
        id: "crossing".into(),
        name: "a crossing of passages".into(),
        role: Role::Passage,
        tiers: (1, 5),
        weight: 1,
        ranks: Vec::new(),
        ground: stamp::Ground::Paved,
        rotate: true,
        mirror: false,
        tags: Vec::new(),
        rows: vec!["#e#".into(), "E.e".into(), "#e#".into()],
    }
}

/// The entry of a mound's crypt, under its mouth.
fn begin_crypt(
    world: &mut World,
    taken: &mut [u16],
    zone: u16,
    mouth: GridPos,
    plan: &Plan,
    tier: u8,
    lair: bool,
) -> Crypt {
    let c = content();
    let site = Site {
        level: CRYPTS,
        zone,
    };
    let size = &c.mounds.sizes[plan.size];
    let state = state_of(&c.mounds.states[plan.state].id);
    let stamps = &c.crypts.stamps;
    let great = size.id == "great_barrow";
    let alone = size.chambers.1 <= 1;
    let wants = world
        .rng
        .range(size.chambers.0 as i32, size.chambers.1 as i32) as usize;
    let suits = |s: &Stamp| s.tiers.0 <= tier.max(1) && (great || !s.has_tag("great_barrow"));

    // The entry: a single grave for a cairn, a hall with ways on for
    // anything larger, a fallen roof under a collapsed mound.
    let entries = |fallen: bool, any_tier: bool| -> Vec<(usize, u32)> {
        stamps
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                let grid = s.grid();
                let exits = grid.exits().len();
                s.role == Role::Entry
                    && (any_tier || suits(s))
                    && s.has_tag("collapsed_mound") == fallen
                    && if alone {
                        exits <= 1 && grid.w <= 9 && grid.h <= 9
                    } else {
                        exits >= 1
                    }
            })
            .map(|(i, s)| (i, s.weight))
            .collect()
    };
    let fallen = state == MoundState::Collapsed && !alone;
    let mut table = entries(fallen, false);
    if table.is_empty() {
        table = entries(false, false);
    }
    if table.is_empty() {
        table = entries(false, true);
    }
    let centre = (plan.rect.0 + plan.rect.2 / 2, plan.rect.1 + plan.rect.3 / 2);
    let mut chambers = Vec::new();
    let mut open: Vec<Opening> = Vec::new();
    let mut lair_owed = lair && !alone;
    let mut wants = wants;
    // Most great barrows were laid out as one thing before the hill was
    // raised over them. Where the roof has come down nobody can tell.
    if great && !fallen && (world.rng.percent(LAID_OUT) || plan.tomb.is_some()) {
        let laid = lay_out(world, taken, site, mouth, lair_owed, plan.tomb);
        if let Some((laid, ways)) = laid {
            chambers = laid;
            open = ways;
            lair_owed = false;
            // It is as large as whoever drew it meant it to be.
            wants = chambers.len();
        }
    }
    for _ in 0..12 {
        if !chambers.is_empty() {
            break;
        }
        let stamp = &stamps[pick(&mut world.rng, &table)];
        // Turned so that as much of it as can be lies under the mound.
        let mut turns: Vec<(i32, Grid, i32, i32)> = Vec::new();
        for mirror in [false, true] {
            for quarter in 0..4u8 {
                if (quarter > 0 && !stamp.rotate) || (mirror && !stamp.mirror) {
                    continue;
                }
                let grid = stamp.grid().transformed(quarter, mirror);
                let Some(&(fx, fy)) = grid.find('<').first() else {
                    continue;
                };
                let (ox, oy) = (mouth.x - fx, mouth.y - fy);
                let (cx, cy) = (ox + grid.w / 2, oy + grid.h / 2);
                let off = (cx - centre.0).abs() + (cy - centre.1).abs();
                // What sticks out south of the mouth lies under open
                // ground, toward the next mound: that counts most.
                let out = (oy + grid.h - 1 - mouth.y - 2).max(0);
                turns.push((out * 100 + off * 4 + world.rng.range(0, 3), grid, ox, oy));
            }
        }
        turns.sort_by_key(|t| t.0);
        let fit = turns.into_iter().find(|(_, grid, ox, oy)| {
            stamp_fits(&world.levels[CRYPTS], taken, zone, grid, *ox, *oy)
        });
        if let Some((_, grid, ox, oy)) = fit {
            let shaft = state == MoundState::Collapsed;
            let (chamber, openings) = carve(world, taken, site, stamp, &grid, ox, oy, shaft);
            if shaft {
                world.spawn_structure(
                    StructureKind::ShaftFoot,
                    GridPos::new(CRYPTS, mouth.x, mouth.y),
                );
            }
            chambers.push(chamber);
            open.extend(openings);
        }
    }

    Crypt {
        site,
        tier,
        great,
        wants,
        least: size.chambers.0 as usize,
        most: size.chambers.1 as usize,
        lair_owed,
        crossings: 0,
        chambers,
        tombs: 0,
        open,
        descent: None,
    }
}

/// Share of the great barrows whose crypt has a floor plan of its own, in
/// percent, where there is ground for one.
const LAID_OUT: u32 = 85;

/// Cuts a great barrow's crypt to one of the floor plans, the stair at
/// its foot under the mound's mouth. Nothing is cut when none fits.
fn lay_out(
    world: &mut World,
    taken: &mut [u16],
    site: Site,
    mouth: GridPos,
    lord: bool,
    tomb: Option<crate::wayside::Hill>,
) -> Option<(Vec<Chamber>, Vec<Opening>)> {
    let style = crate::works::Style {
        cells: Vec::new(),
        wet: tomb.is_some_and(|t| t.wet),
        living: false,
        house: true,
    };
    // Every kind has its turn before any comes round again.
    let mut kinds: Vec<PlanKind> = Vec::new();
    for _ in 0..PlanKind::ALL.len() * 3 {
        if kinds.is_empty() {
            kinds = tomb.map_or(PlanKind::ALL.to_vec(), |t| vec![t.plan]);
        }
        let i = world.rng.below_incl(kinds.len() as u32 - 1) as usize;
        let work = barrows::draw(&mut world.rng, kinds.swap_remove(i), lord, &style);
        let work = work.transformed(0, world.rng.percent(50));
        let &(fx, fy) = work.grid.find('<').first()?;
        let (ox, oy) = (mouth.x - fx, mouth.y - fy);
        let level = &world.levels[CRYPTS];
        if !stamp_fits(level, taken, site.zone, &work.grid, ox, oy) {
            continue;
        }
        let ground = stamp::Ground::Paved;
        let (mut laid, open) = carve_work(world, taken, site, ground, &work, (ox, oy));
        // What lies along the passages counts with the entry hall: the
        // crypt's chambers are its rooms.
        let (rooms, passages): (Vec<Chamber>, Vec<Chamber>) =
            laid.drain(..).partition(|ch| ch.role != Role::Passage);
        let mut rooms = rooms;
        let first = rooms.first_mut()?;
        first
            .marks
            .extend(passages.into_iter().flat_map(|p| p.marks));
        return Some((rooms, open));
    }
    None
}

/// Hangs chambers on the crypt's free exits, by chance, until it has
/// `upto` of them or the tries run out. Where the exits would run out
/// first, a passage is led off to a crossing.
fn grow_crypt(world: &mut World, taken: &mut [u16], crypt: &mut Crypt, plan: &Plan, upto: usize) {
    let c = content();
    let size = &c.mounds.sizes[plan.size];
    let stamps = &c.crypts.stamps;
    let crossing = crossing();
    let mut tries = 0;
    while crypt.chambers.len() < upto && !crypt.open.is_empty() && tries < 150 {
        tries += 1;
        // Also where what is open leads nowhere: a turn may find room.
        let short = crypt.open.len() < upto - crypt.chambers.len()
            || (tries > 30 && tries % 4 == 0 && crypt.crossings < 5);
        let role = if short {
            Role::Passage
        } else if crypt.lair_owed {
            Role::Lair
        } else if tries > 90 {
            Role::Cell
        } else if size.chamber_roles.is_empty() {
            Role::Chamber
        } else {
            pick(&mut world.rng, &size.chamber_roles)
        };
        let table: Vec<(usize, u32)> = stamps
            .iter()
            .enumerate()
            .filter(|(_, s)| s.role == role && crypt.suits(s) && !s.has_tag("collapsed_mound"))
            .map(|(i, s)| (i, s.weight))
            .collect();
        if (table.is_empty() && !short) || (crypt.lair_owed && tries > 40) {
            crypt.lair_owed = false;
            continue;
        }
        let stamp = if short {
            &crossing
        } else {
            &stamps[pick(&mut world.rng, &table)]
        };
        let from = world.rng.below_incl(crypt.open.len() as u32 - 1) as usize;
        let mut lengths = vec![1, 2, 3, 0, 4];
        if world.rng.percent(50) {
            lengths.swap(0, 1);
        }
        let Some(chamber) = hang(
            world,
            taken,
            crypt.site,
            &mut crypt.open,
            from,
            stamp,
            &lengths,
        ) else {
            continue;
        };
        if chamber.role == Role::Lair {
            crypt.lair_owed = false;
        }
        if chamber.role == Role::Passage {
            crypt.crossings += 1;
        } else {
            crypt.chambers.push(chamber);
        }
    }
}

/// With chance set aside: every exit is tried with every stamp given at
/// every reach, and then with a crossing that may turn the way toward
/// open ground. True when one was hung.
fn force_chamber(
    world: &mut World,
    taken: &mut [u16],
    crypt: &mut Crypt,
    stamps: &[&Stamp],
) -> bool {
    let reach: Vec<i32> = (0..=8).collect();
    let crossing = crossing();
    for _ in 0..7 {
        for from in 0..crypt.open.len() {
            for stamp in stamps {
                if let Some(chamber) = hang(
                    world,
                    taken,
                    crypt.site,
                    &mut crypt.open,
                    from,
                    stamp,
                    &reach,
                ) {
                    crypt.chambers.push(chamber);
                    return true;
                }
            }
        }
        let turned = (0..crypt.open.len()).any(|from| {
            hang(
                world,
                taken,
                crypt.site,
                &mut crypt.open,
                from,
                &crossing,
                &reach,
            )
            .is_some()
        });
        if !turned {
            break;
        }
    }
    false
}

/// Cuts a socket into a great barrow's crypt, on any of its free exits:
/// a tomb made by hand where one fits, a large one first, and otherwise
/// the small reserved hall as an ordinary chamber. The early pass only
/// takes an authored tomb of the requested size. True when one was cut.
fn cut_crypt_socket(
    world: &mut World,
    taken: &mut [u16],
    crypt: &mut Crypt,
    plan: &mut crate::tomb::SocketPlan,
    only: Option<crate::tomb::SocketSize>,
) -> bool {
    use crate::tomb::{Fit, SocketSize};
    let mut tries: Vec<(SocketSize, Option<String>)> = Vec::new();
    for size in [SocketSize::Large, SocketSize::Small] {
        if only.is_some_and(|s| s != size) {
            continue;
        }
        let fit = Fit {
            size,
            profile: plan.profile.clone(),
            ring: plan.ring.clone(),
            tier: crypt.tier,
            theme: None,
        };
        if let Some(id) = plan.choose(&fit) {
            tries.push((size, Some(id)));
        }
    }
    if only.is_none() {
        tries.push((SocketSize::Small, None));
    }
    // The socket is cut on the sockets' own stream, so that the field
    // after it rolls as it would have without it.
    std::mem::swap(&mut world.rng, &mut plan.rng);
    let cut = hang_socket(world, taken, crypt, plan, tries);
    std::mem::swap(&mut world.rng, &mut plan.rng);
    cut
}

fn hang_socket(
    world: &mut World,
    taken: &mut [u16],
    crypt: &mut Crypt,
    plan: &mut crate::tomb::SocketPlan,
    tries: Vec<(crate::tomb::SocketSize, Option<String>)>,
) -> bool {
    let reach: Vec<i32> = (0..=6).collect();
    for (_, id) in tries {
        let stamp = match id.as_deref().and_then(crate::tomb::tomb) {
            Some(def) => def.stamp(),
            None => crate::tomb::plain_small_socket(),
        };
        let before = world.tombs.sockets.len();
        let hung = (0..crypt.open.len()).find_map(|from| {
            hang(
                world,
                taken,
                crypt.site,
                &mut crypt.open,
                from,
                &stamp,
                &reach,
            )
        });
        let Some(chamber) = hung else {
            continue;
        };
        if let Some(socket) = world.tombs.sockets.get_mut(before) {
            socket.tier = crypt.tier;
        }
        match id {
            Some(id) => {
                plan.taken.push(id);
                crypt.tombs += 1;
            }
            None => crypt.chambers.push(chamber),
        }
        return true;
    }
    false
}

/// Brings a crypt up to the fewest chambers its mound's size promises.
fn fill_crypt(world: &mut World, taken: &mut [u16], crypt: &mut Crypt, plan: &Plan) {
    if crypt.chambers.is_empty() {
        return;
    }
    grow_crypt(world, taken, crypt, plan, crypt.least);
    let small: Vec<&Stamp> = content()
        .crypts
        .stamps
        .iter()
        .filter(|s| matches!(s.role, Role::Cell | Role::Chamber | Role::Tomb) && crypt.suits(s))
        .collect();
    while crypt.chambers.len() < crypt.least {
        if !force_chamber(world, taken, crypt, &small) && !side_cell(world, taken, crypt, &small) {
            break;
        }
    }
}

/// When the last passage runs into another burial, try a side cell
/// through a bare outer wall of an ordinary chamber. Leave picture
/// walls, furniture and the hand-made tombs themselves alone.
fn side_cell(world: &mut World, taken: &mut [u16], crypt: &mut Crypt, stamps: &[&Stamp]) -> bool {
    let marked = |at| {
        crypt
            .chambers
            .iter()
            .any(|ch| ch.marks.iter().any(|(_, p)| *p == at))
    };
    for n in 0..world.rooms.len() {
        let room = &world.rooms[n];
        if room.level as usize != CRYPTS || room.zone != crypt.site.zone {
            continue;
        }
        for at in world.room_floor(n) {
            if marked(at) {
                continue;
            }
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let wall = at.offset(dx, dy);
                let level = &world.levels[CRYPTS];
                if world.rooms[n].holds(wall.offset(dx, dy))
                    || level.zone(wall.x, wall.y) != crypt.site.zone
                    || !matches!(level.tile(wall.x, wall.y), Tile::Wall(_))
                    || marked(wall)
                    || world.picture_at(wall).is_some()
                {
                    continue;
                }
                let mut open = vec![Opening {
                    tiles: vec![(wall.x, wall.y)],
                    facing: (dx, dy),
                    glyph: 'e',
                }];
                for stamp in stamps.iter().filter(|s| s.role == Role::Cell) {
                    if let Some(chamber) =
                        hang(world, taken, crypt.site, &mut open, 0, stamp, &[0, 1, 2])
                    {
                        crypt.chambers.push(chamber);
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Adds the chamber whose stair goes on down to the maze. The stair's
/// place is kept in the crypt.
fn add_descent(world: &mut World, taken: &mut [u16], crypt: &mut Crypt) {
    if crypt.chambers.is_empty() {
        return;
    }
    let stairs: Vec<&Stamp> = content()
        .crypts
        .stamps
        .iter()
        .filter(|s| s.role == Role::Descent && crypt.suits(s) && !s.has_tag("collapsed_mound"))
        .collect();
    if force_chamber(world, taken, crypt, &stairs) {
        crypt.descent = crypt
            .chambers
            .last()
            .and_then(|ch| ch.marks.iter().find(|(g, _)| *g == '>'))
            .map(|(_, pos)| *pos);
    }
}

/// Hangs a stamp on one of the open exits, with a passage of one of
/// the given lengths between, if it can be done without cutting into
/// anything. The exit is used up and the stamp's own exits are added.
pub(crate) fn hang(
    world: &mut World,
    taken: &mut [u16],
    site: Site,
    open: &mut Vec<Opening>,
    from: usize,
    stamp: &Stamp,
    lengths: &[i32],
) -> Option<Chamber> {
    let want = (-open[from].facing.0, -open[from].facing.1);
    let mirror = stamp.mirror && world.rng.percent(50);
    // The turn that brings its front, or failing that any way in,
    // to face the exit it hangs on.
    let mut hung = None;
    for quarter in 0..4u8 {
        if quarter > 0 && !stamp.rotate {
            break;
        }
        let grid = stamp.grid().transformed(quarter, mirror);
        let exits = grid.exits();
        let front = exits
            .iter()
            .position(|e| e.glyph == 'E' && e.facing == want)
            .or_else(|| {
                (!exits.iter().any(|e| e.glyph == 'E'))
                    .then(|| exits.iter().position(|e| e.facing == want))
                    .flatten()
            });
        if let Some(front) = front {
            hung = Some((grid, exits[front].clone()));
            break;
        }
    }
    let (grid, front) = hung?;
    let width = open[from].tiles.len().min(front.tiles.len());
    let (ax, ay) = open[from].tiles[0];
    let (fx, fy) = open[from].facing;
    let side = (fy.abs(), fx.abs());
    let placed = lengths.iter().copied().find_map(|length| {
        let ox = ax + fx * (length + 1) - front.tiles[0].0;
        let oy = ay + fy * (length + 1) - front.tiles[0].1;
        let level = &world.levels[site.level];
        if !stamp_fits(level, taken, site.zone, &grid, ox, oy) {
            return None;
        }
        for k in 1..=length {
            for j in -1..=width as i32 {
                let (x, y) = (ax + side.0 * j + fx * k, ay + side.1 * j + fy * k);
                if !level.in_bounds(x, y) {
                    return None;
                }
                let used = !free(taken[index(level, x, y)], site.zone);
                let flank = j < 0 || j == width as i32;
                if used && !(flank && matches!(level.tile(x, y), Tile::Wall(_))) {
                    return None;
                }
            }
        }
        Some((length, ox, oy))
    });
    let (length, ox, oy) = placed?;
    let (chamber, mut openings) = carve(world, taken, site, stamp, &grid, ox, oy, false);
    for k in 1..=length {
        for j in -1..=width as i32 {
            let (x, y) = (ax + side.0 * j + fx * k, ay + side.1 * j + fy * k);
            let i = index(&world.levels[site.level], x, y);
            if taken[i] == CARVED {
                continue;
            }
            taken[i] = CARVED;
            world.levels[site.level].set_zone(x, y, site.zone);
            let tile = if j < 0 || j == width as i32 {
                Tile::Wall(WallPiece::Horizontal(0))
            } else {
                Tile::StoneFloor {
                    variant: world.rng.below_incl(3) as u8,
                }
            };
            world.levels[site.level].set_tile(x, y, tile);
        }
    }
    // A door on the near side as often as not; the far side stands
    // open unless the stamp says what shuts it.
    let near = open.swap_remove(from);
    let door = world.rng.percent(50);
    open_up(world, site.level, &near, width, door);
    let far = openings
        .iter()
        .position(|o| o.tiles[0] == (ox + front.tiles[0].0, oy + front.tiles[0].1))
        .map(|i| openings.swap_remove(i));
    if let Some(far) = far {
        open_up(world, site.level, &far, width, false);
    }
    open.extend(openings);
    Some(chamber)
}

/// Face a stone toward its neighbours. The renderer can use the same
/// rule for the false face of a still-undiscovered door.
pub fn wall_piece(x: i32, y: i32, open: impl Fn(i32, i32) -> bool) -> WallPiece {
    if open(x, y + 1) || open(x, y - 1) {
        WallPiece::Horizontal(((x * 7 + y * 3) % 3) as u8)
    } else if open(x + 1, y) {
        WallPiece::Left
    } else if open(x - 1, y) {
        WallPiece::Right
    } else if open(x + 1, y + 1) {
        WallPiece::Left
    } else if open(x - 1, y + 1) {
        WallPiece::Right
    } else if open(x + 1, y - 1) {
        WallPiece::BottomLeft
    } else if open(x - 1, y - 1) {
        WallPiece::BottomRight
    } else {
        WallPiece::Horizontal(0)
    }
}

/// Gives every wall of the crypt level the piece that faces its floor.
pub(crate) fn dress_walls(world: &mut World, on: usize) {
    let (w, h) = (world.levels[on].width, world.levels[on].height);
    let mut pieces = Vec::new();
    {
        let level = &world.levels[on];
        let open = |x: i32, y: i32| {
            level.cell(x, y).is_some_and(|cell| {
                cell.tile.is_walkable()
                    && !(cell.tile == Tile::Doorway
                        && cell.structures.iter().any(|id| {
                            let st = world.structure(*id);
                            st.hidden && st.kind == StructureKind::SecretDoor
                        }))
            })
        };
        for y in 0..h {
            for x in 0..w {
                if !matches!(level.tile(x, y), Tile::Wall(_)) {
                    continue;
                }
                let piece = wall_piece(x, y, open);
                pieces.push((x, y, piece));
            }
        }
    }
    for (x, y, piece) in pieces {
        world.levels[on].set_tile(x, y, Tile::Wall(piece));
    }
}

/// The dead, what was left with them, what guards them and what was set
/// for whoever came after.
/// What a set of chambers is filled by: how deep, who lies there, how
/// much of it has been gone through and what still keeps it.
pub(crate) struct Fill<'a> {
    pub tier: u8,
    /// Who lies in the best place.
    pub chief: Rank,
    pub ranks: &'a [(Rank, u32)],
    /// Percent of burials that lie quiet, and that do not.
    pub tombs: (u32, u32),
    pub tomb_state: TombState,
    pub robbed: bool,
    pub traps_armed: bool,
    /// Percent of `g` sockets that hold something.
    pub goods: u32,
    /// Percent of `^` sockets that hold a trap, where traps are armed.
    pub trap: u32,
    /// What stands by a restless burial, and what a lair is kept for.
    pub guards: &'a [(ActorKind, u32)],
    pub boss: ActorKind,
}

/// The fill of a mound's crypt.
fn crypt_fill<'a>(plan: &Plan, tier: u8, rank: Rank) -> Fill<'a> {
    let c = content();
    let size = &c.mounds.sizes[plan.size];
    let def = &c.mounds.states[plan.state];
    let state = state_of(&def.id);
    let robbed = state == MoundState::Plundered;
    Fill {
        tier,
        chief: rank,
        ranks: &size.ranks,
        tombs: (def.tombs.0, def.tombs.1),
        tomb_state: match state {
            MoundState::Sealed => TombState::SealedDry,
            MoundState::Plundered => TombState::Plundered,
            MoundState::Collapsed => TombState::Collapsed,
            MoundState::Buried | MoundState::Open => TombState::Damp,
        },
        robbed,
        traps_armed: def.traps_armed,
        goods: if robbed { 20 } else { 45 },
        trap: 30 + 10 * tier as u32,
        guards: if tier >= 2 {
            &[(ActorKind::BoneWalker, 60), (ActorKind::Shambler, 40)]
        } else {
            &[(ActorKind::BoneWalker, 100)]
        },
        // A great barrow of the second tier and below has its lord.
        boss: if tier >= 2 {
            ActorKind::BarrowLord
        } else {
            ActorKind::Shambler
        },
    }
}

pub(crate) fn populate(
    world: &mut World,
    crypt: &[Chamber],
    fill: &Fill,
) -> Option<crate::StructureId> {
    let (tier, rank, robbed, tomb_state) = (fill.tier, fill.chief, fill.robbed, fill.tomb_state);

    // Whoever the mound was raised for lies in the best place it has.
    let weight = |role: Role| match role {
        Role::Lair => 0,
        Role::Vault => 1,
        Role::Tomb => 2,
        Role::Entry => 3,
        _ => 4,
    };
    let chief = crypt
        .iter()
        .flat_map(|ch| ch.marks.iter().map(move |m| (weight(ch.role), m)))
        .filter(|(_, (glyph, _))| *glyph == 'S')
        .min_by_key(|(w, _)| *w)
        .map(|(_, (_, pos))| *pos);

    let mut principal = None;
    for chamber in crypt {
        let mut posts: Vec<GridPos> = chamber
            .marks
            .iter()
            .filter(|(g, _)| *g == 'm')
            .map(|(_, p)| *p)
            .collect();
        let mut guards = 0usize;
        for &(glyph, pos) in &chamber.marks {
            match glyph {
                'S' | 'U' | 'N' => {
                    let kind = match glyph {
                        'S' => StructureKind::Sarcophagus,
                        'U' => StructureKind::Urn,
                        _ => StructureKind::Niche,
                    };
                    let grave = world.spawn_structure(kind, pos);
                    let who = if Some(pos) == chief {
                        principal = Some(grave);
                        rank
                    } else if glyph == 'S' {
                        pick(&mut world.rng, fill.ranks).min(rank)
                    } else {
                        Rank::roll(&mut world.rng).min(rank)
                    };
                    let (quiet, restless) = fill.tombs;
                    let fate = world.rng.range(1, 100) as u32;
                    if fate > quiet + restless {
                        // Gone through long ago.
                        if kind.is_openable() {
                            world.structures[grave.0 as usize].state = OpenState::Open;
                        }
                        let scraps = loot::scraps(&mut world.rng);
                        world.stock(grave, scraps);
                        continue;
                    }
                    world.bury(grave, Burial::new(who, tier, tomb_state));
                    if fate > quiet {
                        // It does not lie easy. Something waits by it: no
                        // more of them in one chamber than the tier, so
                        // that a cairn is not a nest.
                        let kind = pick(&mut world.rng, fill.guards);
                        if guards < tier as usize {
                            let post = posts.pop().or_else(|| free_beside(world, pos));
                            if let Some(post) = post {
                                world.spawn_actor(kind, post);
                                guards += 1;
                            }
                        }
                    }
                }
                'C' => {
                    let chest = world.spawn_structure(StructureKind::Chest, pos);
                    if robbed {
                        let st = &mut world.structures[chest.0 as usize];
                        st.state = OpenState::Open;
                        st.broken = true;
                        if world.rng.percent(40) {
                            gen::fill_storage(world, chest, tier, 1, 2);
                        }
                    } else {
                        gen::fill_storage(world, chest, tier, 2, 4 + tier as i32);
                        if world.rng.percent(30) {
                            world.structures[chest.0 as usize].locked = true;
                        }
                    }
                }
                'A' | 't' | 'P' => {
                    let (kind, chance) = match glyph {
                        'A' => (StructureKind::Altar, 40),
                        't' => (StructureKind::OfferingTable, 55),
                        _ => (StructureKind::Plinth, 70),
                    };
                    let stand = world.spawn_structure(kind, pos);
                    let chance = if robbed { chance / 5 } else { chance };
                    if world.rng.percent(chance) {
                        if let Some(find) = gen::random_find(world, tier) {
                            let find = match kind {
                                StructureKind::Altar => world.god_for(find),
                                _ => find,
                            };
                            world.stock(stand, vec![find]);
                        }
                    }
                }
                'T' => {
                    let statue = world.spawn_structure(StructureKind::Statue, pos);
                    if !robbed && world.rng.percent(12) {
                        let necklace = Find {
                            make: Some(Make::Silver),
                            ..Find::plain(ItemKind::Necklace)
                        };
                        world.stock(statue, vec![necklace]);
                    }
                }
                'K' => {
                    world.spawn_structure(StructureKind::Tablet, pos);
                }
                '*' => {
                    world.spawn_structure(StructureKind::Brazier, pos);
                }
                'H' => {
                    world.spawn_structure(StructureKind::Throne, pos);
                }
                'F' => {
                    world.spawn_structure(StructureKind::Fresco, pos);
                }
                'd' => {
                    let kind = pick(
                        &mut world.rng,
                        &[
                            (Dressing::Bones, 40),
                            (Dressing::Candles, 25),
                            (Dressing::Web, 25),
                            (Dressing::OrganJars, 10),
                        ],
                    );
                    let thing = world.spawn_structure(StructureKind::Dressing(kind), pos);
                    if kind == Dressing::OrganJars && !robbed {
                        let jars = (0..world.rng.range(1, 2))
                            .map(|_| Find::plain(ItemKind::OrganJar))
                            .collect();
                        world.stock(thing, jars);
                    }
                }
                'g' => {
                    let roll = world.rng.range(1, 100);
                    if roll <= 5 {
                        // Someone got this far and no farther.
                        let body = world.spawn_structure(StructureKind::DeadLooter, pos);
                        gen::fill_storage(world, body, tier, 1, 3);
                    } else if roll <= fill.goods as i32 {
                        if let Some(find) = gen::random_find(world, tier) {
                            world.put(find, ItemLocation::Ground(pos));
                        }
                    }
                }
                'h' => {
                    if world.rng.percent(if robbed { 20 } else { 35 }) {
                        let stone = world.spawn_structure(StructureKind::Flagstone, pos);
                        world.structures[stone.0 as usize].hidden = true;
                        gen::fill_storage(world, stone, tier, 1, 2);
                    }
                }
                '^' => {
                    if fill.traps_armed && world.rng.percent(fill.trap) {
                        let kind = pick(&mut world.rng, &trap_table(tier));
                        world.add_trap(kind, pos, tier);
                    } else if !fill.traps_armed && world.rng.percent(30) {
                        // It went off for someone else, long ago.
                        let kind = pick(
                            &mut world.rng,
                            &[
                                (TrapKind::Pit, 2),
                                (TrapKind::Spears, 1),
                                (TrapKind::Darts, 1),
                            ],
                        );
                        let id = world.add_trap(kind, pos, tier);
                        world.traps[id].sprung = true;
                        world.traps[id].found = true;
                    }
                }
                ':' => {
                    let id = world.add_trap(TrapKind::Pit, pos, tier);
                    world.traps[id].sprung = true;
                    world.traps[id].found = true;
                }
                '@' => {
                    // What the place was kept for. Until the roster of
                    // milestone 10, the strongest of the restless dead.
                    if fill.boss == ActorKind::BarrowLord {
                        world.seat_lord(pos, &mut posts);
                        continue;
                    }
                    world.spawn_actor(fill.boss, pos);
                    while let Some(post) = posts.pop() {
                        let kind = pick(&mut world.rng, fill.guards);
                        world.spawn_actor(kind, post);
                    }
                }
                _ => {}
            }
        }
        // Vermin find their way into what stands open.
        if robbed && world.rng.percent(25) {
            if let Some(post) = posts.pop() {
                world.spawn_actor(ActorKind::RatPack, post);
            }
        }
    }
    principal
}

/// A free floor cell next to something.
pub(crate) fn free_beside(world: &World, pos: GridPos) -> Option<GridPos> {
    crate::geom::Dir8::ALL
        .into_iter()
        .map(|d| {
            let (dx, dy) = d.delta();
            pos.offset(dx, dy)
        })
        .find(|p| world.is_passable(*p) && world.actor_at(*p).is_none())
}

/// What a tomb's builders set in a floor, by how grand the tomb is.
pub(crate) fn trap_table(tier: u8) -> Vec<(TrapKind, u32)> {
    let deep = tier as u32;
    let mut table = vec![
        (TrapKind::Pit, 22),
        (TrapKind::LiddedPit, 6),
        (TrapKind::SpikedPit, 4 + 4 * deep),
        (TrapKind::Darts, 16),
        (TrapKind::Spears, 12),
        (TrapKind::Blade, 10),
        (TrapKind::ChokingGas, 6),
        (TrapKind::SleepingGas, 5),
        (TrapKind::PanicGas, 5),
        (TrapKind::Slab, 2 * deep),
    ];
    // Only the deepest builders had the water to spend.
    if tier >= 4 {
        table.push((TrapKind::Water, 6));
    }
    table
}

impl World {
    /// More about a mound of a generated field, by its place in the list.
    pub fn mound_info(&self, mound: usize) -> Option<&MoundInfo> {
        self.mound_info.get(mound)
    }

    /// The mouths of the mounds and how each stands.
    pub fn mounds(&self) -> &[(GridPos, MoundState)] {
        &self.mounds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_near_field_keeps_its_named_sockets_reachable_among_the_rings() {
        // The field visited by the unique tomb walkthrough needs a large
        // hall and a small shrine below the mounds, and a choir in the maze.
        let w = generate(6, &FieldParams::default());
        let laid = w.tombs_laid();
        for id in ["weighing_hall", "mothers_ear", "drowned_choir"] {
            assert!(laid.iter().any(|t| t == id), "missing {id} among {laid:?}");
        }
        assert_eq!(w.tomb_problems(), Vec::<String>::new());
    }

    #[test]
    fn a_field_is_big_and_has_about_a_hundred_mounds() {
        let params = FieldParams::default();
        let w = generate(7, &params);
        assert_eq!(validate(&w, &params), Vec::<String>::new());
        assert_eq!((w.levels[0].width, w.levels[0].height), (360, 240));
        assert_eq!((w.levels[1].width, w.levels[1].height), (360, 240));
        let markers = w
            .structures()
            .filter(|(_, s)| s.kind == StructureKind::MarkerStones)
            .count();
        assert!(
            (90..=110).contains(&(w.mounds.len() + markers)),
            "{}",
            w.mounds.len()
        );
        assert_eq!(w.mounds.len(), w.mound_info.len());
        // Every state the file gives a share to is on the field.
        for state in [
            MoundState::Sealed,
            MoundState::Buried,
            MoundState::Plundered,
            MoundState::Collapsed,
        ] {
            assert!(w.mounds.iter().any(|(_, s)| *s == state), "{state:?}");
        }
        eprintln!(
            "mounds {} markers {markers} structures {} items {} actors {} traps {}",
            w.mounds.len(),
            w.structures.len(),
            w.items.len(),
            w.actors.len(),
            w.traps.len()
        );
    }

    #[test]
    fn the_same_seed_gives_the_same_field_and_another_seed_another() {
        let params = FieldParams::default();
        let a = generate(11, &params);
        assert_eq!(a, generate(11, &params));
        assert_ne!(a.mounds, generate(12, &params).mounds);
    }

    #[test]
    fn fields_from_many_seeds_are_sound() {
        let params = FieldParams::default();
        let mut rerolled = 0;
        for seed in 0..40 {
            // The first roll is the one that counts: a field that only
            // comes right on a later roll is a generator that guesses.
            let first = roll(seed, &params);
            let wrong = validate(&first, &params);
            if !wrong.is_empty() {
                rerolled += 1;
                eprintln!("seed {seed}: {}", wrong[..wrong.len().min(4)].join("; "));
            }
            let w = generate(seed, &params);
            assert_eq!(validate(&w, &params), Vec::<String>::new(), "seed {seed}");
        }
        assert!(
            rerolled <= 4,
            "{rerolled} of 40 fields had to be rolled again"
        );
    }

    #[test]
    fn great_barrows_have_floor_plans_and_no_two_are_alike() {
        // The crypt of a mound, as seen from its stair.
        let of = |w: &World, n: usize| -> Vec<(i32, i32)> {
            let level = &w.levels[CRYPTS];
            let zone = n as u16 + 1;
            let mouth = w.mounds[n].0;
            (0..level.height)
                .flat_map(|y| (0..level.width).map(move |x| (x, y)))
                .filter(|(x, y)| w.zone_at(GridPos::new(CRYPTS, *x, *y)) == zone)
                .filter(|(x, y)| level.tile(*x, *y).is_walkable())
                .map(|(x, y)| (x - mouth.x, y - mouth.y))
                .collect()
        };
        let great = content()
            .mounds
            .sizes
            .iter()
            .position(|s| s.id == "great_barrow")
            .unwrap();
        let mut seen = std::collections::HashSet::new();
        let mut floor = 0;
        for seed in 0..6 {
            let w = generate(seed, &FieldParams::default());
            for (n, info) in w.mound_info.iter().enumerate() {
                if info.size as usize != great {
                    continue;
                }
                let least = content().mounds.sizes[great].chambers.0;
                assert!(info.chambers >= least, "seed {seed}: mound {n}");
                let plan = of(&w, n);
                floor += plan.len();
                assert!(seen.insert(plan), "seed {seed}: mound {n}");
            }
        }
        assert!(seen.len() >= 12, "{} great barrows", seen.len());
        // Large enough to be worth the digging.
        assert!(
            floor / seen.len() >= 150,
            "{} tiles each",
            floor / seen.len()
        );
    }

    #[test]
    fn mounds_keep_their_distance_and_every_size_is_there() {
        let params = FieldParams::default();
        let w = generate(3, &params);
        let c = content();
        let spacing = c.profile(&params.profile).unwrap().mound_spacing as i32;
        let mut close = 0;
        for (i, a) in w.mound_info.iter().enumerate() {
            for b in &w.mound_info[i + 1..] {
                let g = crate::rings::gap(a.rect, b.rect);
                assert!(g >= spacing * 2 / 3, "{:?} and {:?}", a.rect, b.rect);
                close += (g < spacing) as usize;
            }
        }
        assert!(close <= 10, "{close} pairs closer than the spacing");
        for size in 0..c.mounds.sizes.len() as u8 {
            assert!(w.mound_info.iter().any(|m| m.size == size), "size {size}");
        }
        // A cairn is one grave; a great barrow is many rooms.
        for info in &w.mound_info {
            let size = &c.mounds.sizes[info.size as usize];
            assert!(
                (size.chambers.0..=size.chambers.1).contains(&info.chambers),
                "{} with {} chambers",
                size.name,
                info.chambers
            );
        }
    }

    #[test]
    fn the_stair_under_a_mouth_comes_up_at_the_mouth() {
        let params = FieldParams::default();
        let w = generate(5, &params);
        for (mouth, state) in &w.mounds {
            assert_eq!(
                w.levels[0].tile(mouth.x, mouth.y),
                Tile::Mound(MOUND_ENTRANCE)
            );
            let foot = w.levels[1].tile(mouth.x, mouth.y);
            if *state == MoundState::Collapsed {
                assert!(foot.is_walkable() && foot != Tile::StairsUp);
                let cell = w.levels[1].cell(mouth.x, mouth.y).unwrap();
                assert!(cell
                    .structures
                    .iter()
                    .any(|s| w.structure(*s).kind == StructureKind::ShaftFoot));
            } else {
                assert_eq!(foot, Tile::StairsUp, "{state:?} at {mouth:?}");
            }
            assert_ne!(w.zone_at(*mouth), 0);
            assert_eq!(
                w.zone_at(*mouth),
                w.zone_at(GridPos::new(1, mouth.x, mouth.y))
            );
        }
    }

    #[test]
    fn a_field_is_made_quickly_and_saves_small() {
        let params = FieldParams::default();
        let started = std::time::Instant::now();
        let w = generate(21, &params);
        let made = started.elapsed();
        let dir = std::env::temp_dir().join(format!("dungeon-blade-field-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let started = std::time::Instant::now();
        crate::save::save(&dir, &w).unwrap();
        let saved = started.elapsed();
        let bytes = std::fs::metadata(dir.join("world.sav")).unwrap().len();
        let started = std::time::Instant::now();
        let back = crate::save::load(&dir).unwrap();
        let loaded = started.elapsed();
        assert_eq!(back, w);
        let _ = std::fs::remove_dir_all(&dir);
        eprintln!("made in {made:?}, saved {bytes} bytes in {saved:?}, loaded in {loaded:?}");
        assert!(made.as_secs_f32() < 5.0, "{made:?}");
        assert!(bytes < 1_500_000, "{bytes} bytes");
    }

    /// Walks the looter to a cell of their level, or as near as can be.
    fn walk(w: &mut World, to: (i32, i32)) {
        for _ in 0..600 {
            let here = w.player().pos;
            let goal = GridPos::new(here.level, to.0, to.1);
            if here == goal {
                return;
            }
            let step = if here.is_adjacent(goal) && w.is_passable(goal) {
                Some(to)
            } else {
                crate::path::first_step((here.x, here.y), to, 60_000, |x, y| {
                    w.is_passable(GridPos::new(here.level, x, y))
                })
            };
            let Some((x, y)) = step else {
                return;
            };
            let dir = crate::geom::Dir8::ALL
                .into_iter()
                .find(|d| d.delta() == (x - here.x, y - here.y))
                .unwrap();
            w.perform(crate::action::Action::Move(dir));
            if w.player().pos.level != here.level || w.death().is_some() {
                return;
            }
        }
    }

    #[test]
    fn a_looter_leaves_camp_goes_down_an_open_barrow_and_comes_home() {
        use crate::background::Background;
        use crate::world::{Event, Interaction, InteractionTarget};
        let thief = Background::Thief;
        let mut w = World::new_game(7, "Ansa", thief.character(), Some(thief));
        w.start_at_camp(thief.silver());
        assert!(w.at_camp());
        let post = |w: &World, level: usize| {
            w.structures()
                .find(|(_, s)| s.kind == StructureKind::Signpost && s.pos.level == level)
                .map(|(id, s)| (id, s.pos))
                .unwrap()
        };
        let (sign, at) = post(&w, w.camp().level.unwrap());
        w.player_mut().pos = at.offset(-1, 0);
        let events = w.interact(InteractionTarget::Structure(sign), Interaction::Travel);
        assert!(events.contains(&Event::Travelled { to_camp: false }));
        let trailhead = w.player().pos;
        assert_eq!(trailhead.level, SURFACE);

        // The nearest barrow that stands open.
        let (index, mouth) = w
            .mounds()
            .iter()
            .enumerate()
            .filter(|(_, (_, state))| *state == MoundState::Plundered)
            .map(|(i, (at, _))| (i, *at))
            .min_by_key(|(_, at)| at.distance(trailhead))
            .unwrap();
        walk(&mut w, (mouth.x, mouth.y));
        let below = w.player().pos;
        assert_eq!((below.level, below.x, below.y), (CRYPTS, mouth.x, mouth.y));
        assert_eq!(w.zone_at(below), index as u16 + 1, "its own crypt");
        // It is dark down there, and the looter's sight is their own.
        assert!(!w.is_visible(below.offset(0, -6)));

        // This is about the way there and back: what lies in wait in
        // this crypt has other tests.
        for actor in w.actors.iter_mut().skip(1) {
            if actor.pos.level == CRYPTS && actor.pos.distance(below) < 30 {
                actor.alive = false;
            }
        }
        // Up, and home by the post at the trailhead.
        let aside = free_beside(&w, below).expect("room to step off the stair");
        walk(&mut w, (aside.x, aside.y));
        // Whatever comes at the looter on the way is fought where it stands.
        for _ in 0..8 {
            if w.player().pos.level == SURFACE || w.death().is_some() {
                break;
            }
            // A stair is taken by stepping onto it.
            if w.player().pos == below {
                walk(&mut w, (aside.x, aside.y));
            }
            walk(&mut w, (mouth.x, mouth.y));
        }
        if w.death().is_some() {
            return;
        }
        assert_eq!(w.player().pos.level, SURFACE, "up by the same stair");
        walk(&mut w, (trailhead.x, trailhead.y));
        let (sign, _) = post(&w, SURFACE);
        let events = w.interact(InteractionTarget::Structure(sign), Interaction::Travel);
        assert!(events.contains(&Event::Travelled { to_camp: true }));
        assert_eq!(w.camp().visit, 2);
    }
}
