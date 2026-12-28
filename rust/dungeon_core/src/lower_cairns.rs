//! A few cairns on the first field have another storey. Each one keeps
//! its own mound's zone and one way back up. Neighbouring storeys must
//! never meet, even where an unopened mound lies almost next door.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use serde::Deserialize;

use crate::actor::ActorKind;
use crate::field::{self, FieldParams, Fill, Site, CRYPTS};
use crate::geom::GridPos;
use crate::loot::TombState;
use crate::map::Level;
use crate::stamp::{content, Grid, Stamp, DIR4};
use crate::tile::{Tile, WallPiece};
use crate::world::World;

const LOWER: usize = CRYPTS + 1;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    share: usize,
    count: (usize, usize),
    spacing: (i32, i32),
    quiet: u32,
    goods: u32,
    floor_traps: u32,
    bridge_interval: usize,
    guards: Vec<(ActorKind, u32)>,
    plans: Vec<Vec<String>>,
    bend: Stamp,
    landing: Stamp,
    crossings: Vec<Stamp>,
    halls: Vec<Stamp>,
    wings: Vec<Stamp>,
    vaults: Vec<Stamp>,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/lower_cairns.ron")).expect("data/lower_cairns.ron")
});

pub(crate) fn eligible(params: &FieldParams) -> bool {
    params.lone.is_none()
        && params.profile == "cairn_scatter"
        && params
            .land
            .is_some_and(|s| s.hex == crate::country::map().field(0))
}

/// Leave the camp last. The room and furnishing rolls wait until after
/// the upper crypts have their passages, discoveries, graves and traps.
pub(crate) fn reserve(w: &mut World) {
    debug_assert_eq!(w.levels.len(), LOWER);
    let above = &w.levels[CRYPTS];
    w.levels.push(Level::new(above.width, above.height));
    w.alarm_x100.push(0);
}

/// Stepping onto a stair goes straight down. Keep it off any tile needed
/// to walk through the upper chamber, including the way back to its exit.
fn landing(w: &World, mouth: GridPos) -> Option<GridPos> {
    let level = &w.levels[CRYPTS];
    let zone = level.zone(mouth.x, mouth.y);
    if zone == 0 || level.tile(mouth.x, mouth.y) != Tile::StairsUp {
        return None; // A shaft may need a rope to get out.
    }
    let reachable = |skip| {
        let mut seen = BTreeSet::from([(mouth.x, mouth.y)]);
        let mut stack = vec![(mouth.x, mouth.y)];
        while let Some((x, y)) = stack.pop() {
            for (dx, dy) in DIR4 {
                let next = (x + dx, y + dy);
                if Some(next) != skip
                    && !seen.contains(&next)
                    && level.zone(next.0, next.1) == zone
                    && w.is_passable(GridPos::new(CRYPTS, next.0, next.1))
                {
                    seen.insert(next);
                    stack.push(next);
                }
            }
        }
        seen
    };
    let floor = reachable(None);
    floor
        .iter()
        .copied()
        .map(|(x, y)| GridPos::new(CRYPTS, x, y))
        .filter(|&p| {
            p.distance(mouth) > 1
                && level.cell(p.x, p.y).is_some_and(|c| {
                    matches!(c.tile, Tile::EarthFloor | Tile::StoneFloor { .. })
                        && !c.has_entities()
                })
                && w.actor_at(p).is_none()
                && !w.traps().iter().enumerate().any(|(i, t)| {
                    t.pos == p || (t.pos.level == CRYPTS && w.track_of(i).contains(&p))
                })
                && DIR4
                    .iter()
                    .all(|&(dx, dy)| level.tile(p.x + dx, p.y + dy) != Tile::Doorway)
                && reachable(Some((p.x, p.y))).len() + 1 == floor.len()
        })
        .max_by_key(|p| p.distance(mouth))
}

pub(crate) fn place(w: &mut World, seed: u64) {
    debug_assert!(w.is_lower_cairn_level(LOWER));
    let previous = std::mem::replace(&mut w.rng, field::stage_rng(seed, "lower cairns"));
    let sizes = &content().mounds.sizes;
    let mut candidates: Vec<usize> = (0..w.mounds().len())
        .filter(|&i| {
            let info = &w.mound_info[i];
            // These rooms have urns and iron, unlike Bronze Age burials.
            info.chambers == 1
                && sizes[info.size as usize].id == "cairn"
                && !w.is_first_cairn(w.mounds[i].0)
        })
        .collect();
    let want = ((candidates.len() * RULES.share + 50) / 100).clamp(RULES.count.0, RULES.count.1);
    let mut taken = vec![0; w.levels[LOWER].cells.len()];
    let mut laid = 0usize;
    while !candidates.is_empty() && laid < want {
        let i = candidates.swap_remove(w.rng.below_incl(candidates.len() as u32 - 1) as usize);
        let Some(head) = landing(w, w.mounds[i].0) else {
            continue;
        };
        let plan = &RULES.plans[w.rng.below_incl(RULES.plans.len() as u32 - 1) as usize];
        let crossing = laid.is_multiple_of(RULES.bridge_interval);
        if cut(w, &mut taken, head, &Grid::from_rows(plan), crossing) {
            laid += 1;
        }
    }
    field::dress_walls(w, LOWER);
    w.rng = previous;
}

/// The rectangle kept for a chamber includes its half of every passage.
/// Try the other turns before giving up a site beside an earlier crypt.
fn seats(w: &mut World, head: GridPos, plan: &Grid) -> Option<Vec<(GridPos, char)>> {
    let (lo, hi) = RULES.spacing;
    let (sx, sy) = (w.rng.range(lo, hi), w.rng.range(lo, hi));
    let first = w.rng.range(0, 3) as u8;
    let mirror = w.rng.percent(50);
    let level = &w.levels[LOWER];
    for mirrored in [mirror, !mirror] {
        for turn in first..first + 4 {
            let grid = plan.transformed(turn, mirrored);
            let (ax, ay) = grid.find('L')[0];
            let rooms: Vec<_> = grid
                .positions()
                .filter(|&(x, y)| grid.at(x, y) != ' ')
                .map(|(x, y)| {
                    (
                        GridPos::new(LOWER, head.x + (x - ax) * sx, head.y + (y - ay) * sy),
                        grid.at(x, y),
                    )
                })
                .collect();
            let clear = rooms.iter().all(|(p, _)| {
                (p.y - sy / 2..=p.y + sy / 2).all(|y| {
                    (p.x - sx / 2..=p.x + sx / 2)
                        .all(|x| level.in_bounds(x, y) && level.tile(x, y) == Tile::Void)
                })
            });
            if clear {
                return Some(rooms);
            }
        }
    }
    None
}

fn cut(w: &mut World, taken: &mut [u16], head: GridPos, plan: &Grid, crossing: bool) -> bool {
    let Some(rooms) = seats(w, head, plan) else {
        return false;
    };
    let zone = w.zone_at(head);
    let site = Site { level: LOWER, zone };
    let mut wings: Vec<_> = RULES.wings.iter().collect();
    let halls = if crossing {
        &RULES.crossings
    } else {
        &RULES.halls
    };
    let mut chambers = Vec::new();
    let mut drawn = Vec::new();
    for (p, mark) in rooms {
        let stamp = match mark {
            '+' => &RULES.bend,
            'L' => &RULES.landing,
            'H' => &halls[w.rng.below_incl(halls.len() as u32 - 1) as usize],
            'V' => &RULES.vaults[w.rng.below_incl(RULES.vaults.len() as u32 - 1) as usize],
            '.' | 'w' => wings.swap_remove(w.rng.below_incl(wings.len() as u32 - 1) as usize),
            _ => unreachable!("unknown lower cairn room"),
        };
        // Empty bends are symmetric. They take no room or furnishing rolls.
        let g = if mark == '+' {
            stamp.grid()
        } else {
            stamp
                .grid()
                .transformed(w.rng.range(0, 3) as u8, w.rng.percent(50))
        };
        let (rx, ry) = (g.w / 2, g.h / 2);
        let (room, _) = field::carve(w, taken, site, stamp, &g, p.x - rx, p.y - ry, false);
        if mark == 'H' && crossing {
            // The same deep and shallow outlines that draw a flooded
            // room describe an empty trench and its safe line across.
            for (x, y) in g.positions() {
                let tile = match g.at(x, y) {
                    '=' => Tile::Chasm,
                    '~' => Tile::Span { plank: false },
                    _ => continue,
                };
                w.levels[LOWER].set_tile(p.x - rx + x, p.y - ry + y, tile);
            }
        }
        if mark != '+' {
            chambers.push(room);
        }
        drawn.push((p, rx, ry, mark));
    }
    // Scan order puts each room after its north and west neighbours.
    // Open every common side, including those that close a loop.
    for (i, &(p, rx, ry, a)) in drawn.iter().enumerate() {
        for &(q, qx, qy, b) in &drawn[i + 1..] {
            if p.distance(q) > RULES.spacing.1 as u32 {
                continue;
            }
            if p.x == q.x {
                connect(
                    w,
                    zone,
                    p.offset(0, ry),
                    q.y - qy - p.y - ry,
                    (0, 1),
                    [a, b],
                );
            } else if p.y == q.y {
                connect(
                    w,
                    zone,
                    p.offset(rx, 0),
                    q.x - qx - p.x - rx,
                    (1, 0),
                    [a, b],
                );
            }
        }
    }
    w.levels[CRYPTS].set_tile(head.x, head.y, Tile::StairsDown);
    let info = &w.mound_info[zone as usize - 1];
    let fill = Fill {
        tier: info.tier,
        chief: info.rank,
        ranks: &content().mounds.sizes[info.size as usize].ranks,
        tombs: (RULES.quiet, 100 - RULES.quiet),
        tomb_state: TombState::SealedDry,
        robbed: false,
        traps_armed: true,
        goods: RULES.goods,
        trap: RULES.floor_traps,
        guards: &RULES.guards,
        boss: ActorKind::BoneWalker,
    };
    field::populate(w, &chambers, &fill);
    true
}

fn connect(
    w: &mut World,
    zone: u16,
    start: GridPos,
    length: i32,
    (dx, dy): (i32, i32),
    marks: [char; 2],
) {
    let bend = marks.contains(&'+');
    let track = bend || (marks.contains(&'w') && !marks.contains(&'H') && !marks.contains(&'.'));
    let level = &mut w.levels[LOWER];
    let at = |step| start.offset(dx * step, dy * step);
    for step in 0..=length {
        let p = at(step);
        // Keep the original paving rolls along pre-existing links. New
        // passages lead to a bend and never draw from this stream.
        let floor = if bend {
            Tile::EarthFloor
        } else {
            Tile::StoneFloor {
                variant: w.rng.below_incl(3) as u8,
            }
        };
        level.set_tile(p.x, p.y, if track { Tile::EarthFloor } else { floor });
        level.set_zone(p.x, p.y, zone);
        for side in [-1, 1] {
            let wall = p.offset(dy * side, dx * side);
            if level.tile(wall.x, wall.y) == Tile::Void {
                level.set_tile(wall.x, wall.y, Tile::Wall(WallPiece::Horizontal(0)));
                level.set_zone(wall.x, wall.y, zone);
            }
        }
    }
    // Let the looter see the fork even with only the first step lit.
    if track && marks.contains(&'L') {
        let (door, toward_stair) = if marks[0] == 'L' {
            (0, -1)
        } else {
            (length, 1)
        };
        let mut p = at(door + toward_stair);
        while matches!(level.tile(p.x, p.y), Tile::StoneFloor { .. }) {
            level.set_tile(p.x, p.y, Tile::EarthFloor);
            p = p.offset(dx * toward_stair, dy * toward_stair);
        }
    }
}

/// Each complex has one paired stair. A diagonal step must never let a
/// looter slip into a neighbouring tomb from below.
pub(crate) fn validate(w: &World) -> Vec<String> {
    let stairs = crate::validate::ways_down(w);
    let mut zones = BTreeSet::new();
    let level = &w.levels[LOWER];
    if !(RULES.count.0..=RULES.count.1).contains(&stairs.len()) {
        return vec![format!("{} cairns with lower chambers", stairs.len())];
    }
    for &(x, y) in &stairs {
        let zone = level.zone(x, y);
        if level.tile(x, y) != Tile::StairsUp
            || zone == 0
            || zone != w.levels[CRYPTS].zone(x, y)
            || !zones.insert(zone)
        {
            return vec![format!("broken or duplicate cairn stair at {x},{y}")];
        }
    }
    let seen = field::flood(level, &stairs, |x, y| level.tile(x, y).is_walkable());
    for y in 0..level.height {
        for x in 0..level.width {
            let tile = level.tile(x, y);
            if !tile.is_walkable() {
                continue;
            }
            if !seen[(y * level.width + x) as usize]
                || (tile == Tile::StairsUp && !stairs.contains(&(x, y)))
            {
                return vec![format!("orphaned lower cairn tile at {x},{y}")];
            }
            for (dx, dy) in [(1, 0), (0, 1), (-1, 1), (1, 1)] {
                if level.tile(x + dx, y + dy).is_walkable()
                    && level.zone(x + dx, y + dy) != level.zone(x, y)
                {
                    return vec![format!("lower cairns touch at {x},{y}")];
                }
            }
        }
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::StructureKind;
    use crate::field::MoundInfo;
    use crate::gen::MoundState;
    use crate::loot::Rank;
    use crate::stamp::Class;
    use crate::trap::TrapKind;

    #[test]
    fn every_room_can_open_in_all_four_directions_without_moving_furniture() {
        let r = &*RULES;
        assert!(r.spacing.0 <= r.spacing.1 && r.spacing.1 < 2 * r.spacing.0);
        for stamp in std::iter::once(&r.landing)
            .chain(&r.crossings)
            .chain(&r.halls)
            .chain(&r.wings)
            .chain(&r.vaults)
        {
            let g = stamp.grid();
            let (x, y) = (g.w / 2, g.h / 2);
            assert!(g.w < r.spacing.0 && g.h < r.spacing.0);
            assert!(g.w % 2 == 1 && g.h % 2 == 1);
            assert_eq!(g.count('>'), 0);
            assert_eq!(g.count('<'), usize::from(stamp.id == r.landing.id));
            let seen = g.flood(&[(x, 1)], |c, class| class == Class::Open && c != '<');
            for (dx, dy) in DIR4 {
                let (a, b) = (x + dx * x, y + dy * y);
                assert_eq!(g.at(a, b), '#', "{}", stamp.id);
                assert!(matches!(g.at(a - dx, b - dy), '.' | ','), "{}", stamp.id);
            }
            for (a, b) in g.positions() {
                if g.class(a, b) == Class::Open && g.at(a, b) != '<' {
                    assert!(g.reached(&seen, a, b), "{}, {a} {b}", stamp.id);
                }
            }
        }
        let g = r.landing.grid();
        assert_eq!(g.at(g.w / 2, g.h / 2), '<');
    }

    fn single(seed: u64) -> World {
        let mut w = World::empty(seed);
        w.mounds
            .push((GridPos::new(0, 50, 53), MoundState::Plundered));
        w.mound_info.push(MoundInfo {
            size: 0,
            rect: (48, 48, 6, 6),
            tier: 1,
            rank: Rank::Freeholder,
            chambers: 1,
            lair: false,
        });
        // Give the longest plans room for three full spans and a wall.
        w.levels[CRYPTS] = Level::new(120, 120);
        let l = &mut w.levels[CRYPTS];
        for y in 50..=53 {
            l.set_tile(50, y, Tile::EarthFloor);
            l.set_zone(50, y, 1);
        }
        l.set_tile(50, 53, Tile::StairsUp);
        reserve(&mut w);
        w.setting.hex = Some(crate::country::map().field(0));
        w.build_camp(w.mounds[0].0);
        w
    }

    #[test]
    fn no_stair_on_a_trap_or_in_the_only_way_through_a_room() {
        let mut w = single(7);
        let mouth = w.mounds[0].0;
        let end = GridPos::new(CRYPTS, 50, 50);
        assert_eq!(landing(&w, mouth), Some(end));
        w.add_trap(TrapKind::Pit, end, 1);
        assert_eq!(landing(&w, mouth), None);
        w.traps.clear();
        w.spawn_structure(StructureKind::Urn, end);
        assert_eq!(landing(&w, mouth), None);
    }

    #[test]
    fn every_plan_branches_and_can_be_walked_from_one_clear_landing() {
        let mut looped = false;
        for (i, rows) in RULES.plans.iter().enumerate() {
            let g = Grid::from_rows(rows);
            assert_eq!((g.count('L'), g.count('V'), g.count('H')), (1, 1, 1));
            assert!(g.count('.') + g.count('w') <= RULES.wings.len());
            let degrees: Vec<_> = g
                .positions()
                .filter(|&(x, y)| g.at(x, y) != ' ')
                .map(|(x, y)| {
                    DIR4.iter()
                        .filter(|&&(dx, dy)| g.at(x + dx, y + dy) != ' ')
                        .count()
                })
                .collect();
            let room_count = degrees.len() - g.count('+');
            assert!((4..=7).contains(&room_count));
            assert!(degrees.iter().any(|d| *d >= 3), "plan {i}");
            looped |= degrees.iter().sum::<usize>() >= 2 * degrees.len();
            let mut w = single(i as u64);
            let mut taken = vec![0; w.levels[LOWER].cells.len()];
            let head = GridPos::new(CRYPTS, 50, 50);
            let crossing = i.is_multiple_of(RULES.bridge_interval);
            assert!(cut(&mut w, &mut taken, head, &g, crossing));
            let level = &w.levels[LOWER];
            assert_eq!(
                w.rooms()
                    .iter()
                    .filter(|r| r.level as usize == LOWER)
                    .count(),
                room_count
            );
            assert_eq!(w.levels[CRYPTS].tile(50, 50), Tile::StairsDown);
            assert_eq!(level.tile(50, 50), Tile::StairsUp);
            let foot = GridPos::new(LOWER, 50, 50);
            assert!(w.actors().all(|(_, a)| !a.pos.is_adjacent(foot)));
            assert!(w.traps().iter().all(|t| !t.pos.is_adjacent(foot)));
            assert!(w.traps().iter().any(|t| t.pos.level == LOWER
                && t.on.is_none()
                && t.is_armed()
                && !w.is_span(t.pos)
                && !w.is_chasm(t.pos)));
            let mut has_span = false;
            let open = |x, y| w.is_passable(GridPos::new(LOWER, x, y));
            let seen = field::flood(level, &[(50, 50)], open);
            for y in 0..level.height {
                for x in 0..level.width {
                    if open(x, y) {
                        let at = GridPos::new(LOWER, x, y);
                        if w.is_span(at) {
                            has_span = true;
                            assert_eq!(level.tile(x, y), Tile::Span { plank: false });
                            assert_eq!(
                                DIR4.iter()
                                    .filter(|&&(dx, dy)| w.is_chasm(at.offset(dx, dy)))
                                    .count(),
                                2
                            );
                        }
                        assert_eq!(level.zone(x, y), 1);
                        assert!(seen[field::index(level, x, y)], "plan {i}, {x} {y}");
                    }
                }
            }
            assert_eq!(crossing, has_span);
            assert!(w
                .structures()
                .any(|(_, s)| s.pos.level == LOWER && s.burial.is_some()));
            assert!(
                !cut(&mut w, &mut taken, head, &g, crossing),
                "no second crypt on that site"
            );
        }
        assert!(looped);
    }

    /// Walk the furnished floor, stopping within reach of a coffin. A
    /// route that needs a sprung trap, a kill or moved furniture fails.
    fn walk_to_coffin(
        w: &World,
        foot: GridPos,
        blocked: impl Fn(GridPos) -> bool,
    ) -> Option<usize> {
        let coffins: Vec<_> = w
            .structures()
            .filter(|(_, s)| s.pos.level == LOWER && s.kind == StructureKind::Sarcophagus)
            .map(|(_, s)| s.pos)
            .collect();
        let mut queue = std::collections::VecDeque::from([(foot, 0)]);
        let mut seen = BTreeSet::from([(foot.x, foot.y)]);
        while let Some((at, steps)) = queue.pop_front() {
            if coffins.iter().any(|&p| p.is_adjacent(at)) {
                return Some(steps);
            }
            for (dx, dy) in DIR4 {
                let p = at.offset(dx, dy);
                if seen.insert((p.x, p.y))
                    && !blocked(p)
                    && w.is_passable(p)
                    && w.actor_at(p).is_none()
                    && !w.traps().iter().any(|t| t.pos == p && t.is_armed())
                {
                    queue.push_back((p, steps + 1));
                }
            }
        }
        None
    }

    #[test]
    fn an_earth_track_means_a_longer_walk_around_the_whole_hall() {
        let foot = GridPos::new(LOWER, 50, 50);
        let door = RULES.landing.grid().w / 2;
        for (i, rows) in RULES.plans.iter().enumerate() {
            let plan = i + 1;
            let has_track = matches!(plan, 2 | 6 | 8 | 11);
            for turn in 0..4 {
                for crossing in [false, true] {
                    let mut w = single((8 * plan + 2 * turn + usize::from(crossing)) as u64);
                    let mut taken = vec![0; w.levels[LOWER].cells.len()];
                    let g = Grid::from_rows(rows).transformed(turn as u8, crossing);
                    assert!(cut(
                        &mut w,
                        &mut taken,
                        GridPos {
                            level: CRYPTS,
                            ..foot
                        },
                        &g,
                        crossing
                    ));
                    let level = &w.levels[LOWER];
                    let mut stone = None;
                    let mut earth = None;
                    for (dx, dy) in DIR4 {
                        let edge = foot.offset(dx * door, dy * door);
                        match level.tile(edge.x, edge.y) {
                            Tile::StoneFloor { .. } => assert!(stone.replace((dx, dy)).is_none()),
                            Tile::EarthFloor => {
                                assert!(earth.replace(edge).is_none());
                                assert_eq!(level.tile(foot.x + dx, foot.y + dy), Tile::EarthFloor);
                            }
                            _ => {}
                        }
                    }
                    assert_eq!(earth.is_some(), has_track, "plan {plan}");
                    let (dx, dy) = stone.expect("the paved way from the stair");
                    let (lo, hi) = RULES.spacing;
                    let hall = w
                        .rooms()
                        .iter()
                        .find(|room| (lo..=hi).any(|n| room.holds(foot.offset(n * dx, n * dy))))
                        .expect("the first room along the paving");
                    let direct =
                        walk_to_coffin(&w, foot, |p| earth == Some(p)).unwrap_or_else(|| {
                            panic!(
                                "no direct walk in plan {plan}, turn {turn}, crossing {crossing}"
                            )
                        });
                    let detour = walk_to_coffin(&w, foot, |p| hall.holds(p) || w.is_span(p));
                    assert_eq!(
                        detour.is_some(),
                        has_track,
                        "plan {plan}, turn {turn}, crossing {crossing}"
                    );
                    if let Some(long) = detour {
                        assert!(
                            long > direct,
                            "plan {plan}: {long} via the track, {direct} via the hall"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn cutting_an_earth_track_preserves_the_original_rooms_and_rolls() {
        for rows in &RULES.plans {
            let plan = Grid::from_rows(rows);
            if plan.count('+') == 0 {
                continue;
            }
            let plain: Vec<_> = rows
                .iter()
                .map(|r| r.replace('+', " ").replace('w', "."))
                .collect();
            let mut original = single(7);
            let mut current = original.clone();
            let head = GridPos::new(CRYPTS, 50, 50);
            let mut taken = vec![0; current.levels[LOWER].cells.len()];
            assert!(cut(
                &mut original,
                &mut taken,
                head,
                &Grid::from_rows(&plain),
                true
            ));
            taken.fill(0);
            assert!(cut(&mut current, &mut taken, head, &plan, true));
            assert_eq!(current.rooms(), original.rooms());
            assert_eq!(current.traps(), original.traps());
            assert_eq!(current.rng, original.rng);
            assert_eq!(current.play_rng, original.play_rng);
        }
    }

    #[test]
    fn another_storey_preserves_both_random_streams() {
        let mut w = single(149);
        let before = (w.rng.clone(), w.play_rng.clone());
        place(&mut w, 149);
        assert_eq!(w.levels[LOWER].tile(50, 50), Tile::StairsUp);
        assert_eq!((w.rng, w.play_rng), before);
    }
}
