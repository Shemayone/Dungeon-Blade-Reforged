//! Broken paving and groups of stones in the spaces between the mounds.
use crate::field::{self, SURFACE};
use crate::rng::Rng;
use crate::{GridPos, Scenery, StructureKind, Tile, World};
use std::sync::OnceLock;

type Pattern = Vec<(i32, i32)>;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    neighbours: (u32, u32),
    trail_clearance: u32,
    mounds_per_road: usize,
    bend: (i32, i32),
    paving: (i32, i32),
    gap: (i32, i32),
    mounds_per_group: usize,
    group_spacing: u32,
    circle: Pattern,
    arc: Pattern,
    avenue: Pattern,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let file =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/antiquities.ron");
        let source = if cfg!(debug_assertions) && file.exists() {
            std::fs::read_to_string(file).expect("reading data/antiquities.ron")
        } else {
            include_str!("../../../data/antiquities.ron").into()
        };
        let r: Rules = ron::from_str(&source).expect("data/antiquities.ron");
        assert!(r.mounds_per_group > 0 && r.mounds_per_road > 0);
        for (min, max) in [r.bend, r.paving, r.gap] {
            assert!(min > 0 && min <= max);
        }
        for shape in [&r.circle, &r.arc, &r.avenue] {
            assert!(!shape.is_empty());
            for (i, &(x, y)) in shape.iter().enumerate() {
                assert!(shape[..i]
                    .iter()
                    .all(|&(a, b)| (x - a).abs().max((y - b).abs()) >= 3));
            }
        }
        r
    })
}

fn clear(w: &World, occupied: &[GridPos], p: GridPos) -> bool {
    let map = &w.levels[SURFACE];
    map.zone(p.x, p.y) == 0
        && map
            .cell(p.x, p.y)
            .is_some_and(|c| matches!(c.tile, Tile::Grass { .. }) && !c.has_entities())
        && w.camp
            .trailhead
            .is_none_or(|t| t.distance(p) > rules().trail_clearance)
        && !occupied.contains(&p)
}

/// Trace a gentle bow between two centres, filling the steps of the bend
/// so even diagonal stretches have edge-to-edge paving.
fn curve(a: GridPos, b: GridPos, bend: i32) -> Vec<GridPos> {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let steps = dx.abs().max(dy.abs());
    let mut at = a;
    let mut path = vec![a];
    for i in 1..=steps {
        let t = f64::from(i) / f64::from(steps);
        let bow = 4. * f64::from(bend) * t * (1. - t);
        let shift = |d| (f64::from(d) * t + bow).round() as i32;
        let next = if dx.abs() >= dy.abs() {
            a.offset(dx.signum() * i, shift(dy))
        } else {
            a.offset(shift(dx), dy.signum() * i)
        };
        while at != next {
            if at.x != next.x {
                at.x += (next.x - at.x).signum();
            } else {
                at.y += (next.y - at.y).signum();
            }
            path.push(at);
        }
    }
    path
}

fn road(w: &mut World, occupied: &[GridPos], a: GridPos, b: GridPos, rng: &mut Rng) -> bool {
    let r = rules();
    let bend = rng.range(r.bend.0, r.bend.1) * rng.choose(&[-1, 1]);
    let path: Vec<_> = curve(a, b, bend)
        .into_iter()
        .skip_while(|&p| w.zone_at(p) == w.zone_at(a))
        .take_while(|&p| w.zone_at(p) != w.zone_at(b))
        .collect();
    // Keep a grass verge at both mounds. Reject the whole course if
    // anything stands in the way, including in its worn-away stretches.
    let min = r.paving.0 as usize;
    if path.len() < 2 * min + r.gap.0 as usize + 2 {
        return false;
    }
    let mut left = &path[1..path.len() - 1];
    if !left.iter().all(|&p| clear(w, occupied, p)) {
        return false;
    }
    while !left.is_empty() {
        let (run, gap) = if left.len() >= 2 * min + r.gap.0 as usize {
            let gap = (rng.range(r.gap.0, r.gap.1) as usize).min(left.len() - 2 * min);
            let run = (rng.range(r.paving.0, r.paving.1) as usize).min(left.len() - min - gap);
            (run, gap)
        } else {
            (left.len(), 0)
        };
        for p in &left[..run] {
            w.levels[SURFACE].set_tile(p.x, p.y, Tile::Path);
        }
        left = &left[run + gap..];
    }
    true
}

fn stones(w: &mut World, occupied: &[GridPos], mid: GridPos, shape: &[(i32, i32)]) -> bool {
    // Clear grass through the centre and two free tiles beyond every
    // stone. A group can never close a lane between other obstacles.
    let reach = shape
        .iter()
        .map(|(x, y)| x.abs().max(y.abs()))
        .max()
        .unwrap()
        + 2;
    if !(-reach..=reach).all(|y| (-reach..=reach).all(|x| clear(w, occupied, mid.offset(x, y)))) {
        return false;
    }
    for (i, &(x, y)) in shape.iter().enumerate() {
        let kind = if i == 0 {
            Scenery::CarvedStone
        } else {
            Scenery::StandingStone
        };
        w.spawn_structure(StructureKind::Scenery(kind), mid.offset(x, y));
    }
    true
}

pub(crate) fn place(w: &mut World, seed: u64) {
    let r = rules();
    let mut rng = field::stage_rng(seed, "antiquities");
    let occupied: Vec<_> = w
        .actors()
        .map(|(_, a)| a.pos)
        .chain(w.traps().iter().map(|t| t.pos))
        .filter(|p| p.level == SURFACE)
        .chain(
            w.mounds()
                .iter()
                .flat_map(|&(p, _)| (-1..=1).map(move |x| p.offset(x, 1))),
        )
        .collect();
    let centres: Vec<_> = w
        .mound_info
        .iter()
        .map(|m| {
            let (x, y, width, height) = m.rect;
            GridPos::new(SURFACE, x + width / 2, y + height / 2)
        })
        .collect();
    let mut cairns = Vec::new();
    let mut pairs = Vec::new();
    for (i, &a) in centres.iter().enumerate() {
        for (j, &b) in centres[..i].iter().enumerate() {
            if (r.neighbours.0..=r.neighbours.1).contains(&a.distance(b)) {
                if w.mound_info[i].chambers == 1 && w.mound_info[j].chambers == 1 {
                    cairns.push((a, b));
                } else {
                    pairs.push((a, b));
                }
            }
        }
    }
    let shapes = [&r.circle, &r.arc, &r.avenue];
    let mut groups = Vec::new();
    let mut roads = 0;
    let group_limit = centres.len() / r.mounds_per_group;
    let road_limit = centres.len() / r.mounds_per_road;
    // Start among the small cairns, then spread the traces around the hill.
    while (groups.len() < group_limit || roads < road_limit)
        && (!cairns.is_empty() || !pairs.is_empty())
    {
        if roads > 0 && !groups.is_empty() && !cairns.is_empty() {
            pairs.append(&mut cairns);
        }
        let pool = if cairns.is_empty() {
            &mut pairs
        } else {
            &mut cairns
        };
        let index = rng.below_incl(pool.len() as u32 - 1);
        let (a, b) = pool.swap_remove(index as usize);
        let mid = GridPos::new(SURFACE, (a.x + b.x) / 2, (a.y + b.y) / 2);
        if groups.len() < group_limit
            && groups.iter().all(|&p| mid.distance(p) >= r.group_spacing)
            && stones(w, &occupied, mid, shapes[groups.len() % shapes.len()])
        {
            groups.push(mid);
        } else if roads < road_limit && road(w, &occupied, a, b, &mut rng) {
            roads += 1;
        }
    }
}

impl World {
    /// The intact trail runs due south from the signpost. All other
    /// paving on the surface is a remnant of an older road, and so is the
    /// one road of the open country.
    pub fn on_old_road(&self, p: GridPos) -> bool {
        if Some(p.level) == self.camp.level {
            return self.camp_tile(p) == Some(' ')
                && self.levels[p.level].tile(p.x, p.y) == Tile::Path;
        }
        p.level == SURFACE
            && self.levels[SURFACE].tile(p.x, p.y) == Tile::Path
            && (self.in_the_wild().is_some()
                || self.camp.trailhead.is_some_and(|t| p.x != t.x || p.y < t.y))
    }

    fn formation(&self, shape: &[(i32, i32)]) -> Option<GridPos> {
        let (x, y) = shape[0];
        self.structures().find_map(|(_, s)| {
            if s.pos.level != SURFACE
                || s.gone
                || s.kind != StructureKind::Scenery(Scenery::CarvedStone)
            {
                return None;
            }
            let mid = s.pos.offset(-x, -y);
            let matches = shape[1..].iter().all(|&(dx, dy)| {
                self.levels[SURFACE]
                    .cell(mid.x + dx, mid.y + dy)
                    .is_some_and(|c| {
                        c.structures.iter().any(|&i| {
                            self.structure(i).kind == StructureKind::Scenery(Scenery::StandingStone)
                        })
                    })
            });
            (matches && self.is_passable(mid) && self.actor_at(mid).is_none()).then_some(mid)
        })
    }

    /// Scripted runs visit actual surviving patterns without keeping
    /// additional coordinates in the save.
    pub fn qa_antiquities(&mut self, what: &str) -> bool {
        let r = rules();
        let spot = match what {
            "circle" => self.formation(&r.circle),
            "arc" => self.formation(&r.arc),
            "avenue" => self.formation(&r.avenue),
            "road" => {
                let map = &self.levels[SURFACE];
                (0..map.height)
                    .flat_map(|y| (0..map.width).map(move |x| GridPos::new(SURFACE, x, y)))
                    .find(|&p| {
                        self.on_old_road(p)
                            && self.actor_at(p).is_none()
                            && [-1, 1].iter().any(|&d| self.on_old_road(p.offset(d, 0)))
                            && [-1, 1].iter().any(|&d| self.on_old_road(p.offset(0, d)))
                    })
            }
            _ => None,
        };
        let Some(p) = spot else {
            return false;
        };
        self.player_mut().pos = p;
        self.refresh_sight();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_and_paving_leave_the_trail_and_all_mound_approaches_clear() {
        for (seed, profile) in [
            (7, "maze_field"),
            (11, "barrow_field"),
            (23, "cairn_scatter"),
        ] {
            let params = crate::FieldParams {
                profile: profile.into(),
                ..Default::default()
            };
            let mut w = field::generate(seed, &params);
            assert_eq!(crate::validate::validate(&w, &params), Vec::<String>::new());
            let trail = w.camp.trailhead.unwrap();
            assert!(!w.on_old_road(trail.offset(0, 1)));
            for &(mouth, _) in w.mounds() {
                for dx in -1..=1 {
                    let p = mouth.offset(dx, 1);
                    assert!(w.is_passable(p) && !w.on_old_road(p));
                }
            }
            assert!(w.qa_antiquities("circle"), "seed {seed}");
            assert!(w.qa_antiquities("arc"), "seed {seed}");
            if profile != "cairn_scatter" {
                assert!(w.qa_antiquities("avenue"), "seed {seed}");
            }
            assert!(w.qa_antiquities("road"), "seed {seed}");
            let p = w.player().pos;
            assert!(w.on_old_road(p) && w.is_passable(p));
            let map = &w.levels[SURFACE];
            let run = field::flood(map, &[(p.x, p.y)], |x, y| {
                w.on_old_road(GridPos::new(SURFACE, x, y))
            });
            assert!(run.into_iter().filter(|&seen| seen).count() >= rules().paving.0 as usize);
        }
    }

    #[test]
    fn a_road_has_gaps_and_never_cuts_through_existing_scenery() {
        let mut w = World::empty(7);
        let at = |x, y| GridPos::new(SURFACE, x, y);
        for y in 0..21 {
            for x in 0..45 {
                w.levels[SURFACE].set_tile(x, y, Tile::Grass { variant: 0 });
            }
        }
        w.levels[SURFACE].set_zone(2, 10, 1);
        w.levels[SURFACE].set_zone(42, 10, 2);
        let mut rng = field::stage_rng(7, "antiquities");
        let mut blocked = w.clone();
        for y in 0..21 {
            blocked.spawn_structure(StructureKind::Scenery(Scenery::Bush), at(22, y));
        }
        let before = blocked.levels[SURFACE].clone();
        assert!(!road(&mut blocked, &[], at(2, 10), at(42, 10), &mut rng));
        assert!(!stones(&mut blocked, &[], at(22, 10), &rules().circle));
        assert_eq!(blocked.levels[SURFACE], before);
        let streams = (w.rng.clone(), w.play_rng.clone());
        assert!(road(&mut w, &[], at(2, 10), at(42, 10), &mut rng));
        assert_eq!(streams, (w.rng.clone(), w.play_rng.clone()));
        let map = &w.levels[SURFACE];
        assert_eq!(map.tile(4, 10), Tile::Path);
        let paving = field::flood(map, &[(4, 10)], |x, y| map.tile(x, y) == Tile::Path);
        let first = paving.into_iter().filter(|&v| v).count();
        let total = map.cells.iter().filter(|c| c.tile == Tile::Path).count();
        assert!(first >= rules().paving.0 as usize);
        assert!(total >= first + rules().paving.0 as usize);
    }
}
