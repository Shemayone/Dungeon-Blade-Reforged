//! The old burial ground grew outwards from a single hill. Lay out
//! footprints here, before the crypts and the roads between them are cut.
use crate::field::{stage_rng, SURFACE};
use crate::stamp::{content, FieldProfile};
use crate::{GridPos, World};

impl World {
    /// Circular high ground on the surface, in tiles. Old fields and
    /// practice maps without the hill have no crown.
    pub fn crown(&self) -> Option<(GridPos, u32)> {
        self.crown
    }
}

/// A mound before it is built.
pub(crate) struct Plan {
    pub size: usize,
    pub state: usize,
    pub rect: (i32, i32, i32, i32),
    pub rank: crate::loot::Rank,
    /// The lone tomb or the kept house it is, if it is one.
    pub tomb: Option<crate::wayside::Hill>,
}

pub(crate) fn gap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> i32 {
    (a.0 - b.0 - b.2)
        .max(b.0 - a.0 - a.2)
        .max(a.1 - b.1 - b.3)
        .max(b.1 - a.1 - a.3)
}

/// Project a ray through one of the 8r points of a square onto a circle.
/// Opposite points come in pairs so even the last, partial ring spreads
/// out on both sides of the hill.
fn ray(r: i32, step: i32) -> (f64, f64) {
    let offset = step % (2 * r) - r;
    let (x, y) = match step / (2 * r) {
        0 => (r, offset),
        1 => (-offset, r),
        2 => (-r, -offset),
        _ => (offset, -r),
    };
    let length = f64::from(x * x + y * y).sqrt();
    (f64::from(x) / length, f64::from(y) / length)
}

pub(crate) fn layout(
    world: &mut World,
    seed: u64,
    profile: &FieldProfile,
    mut wanted: Vec<Plan>,
) -> Vec<Plan> {
    let mut rng = stage_rng(seed, "mound rings");
    let c = &content().mounds;
    let (w, h) = (i32::from(profile.size.0), i32::from(profile.size.1));
    let margin = i32::from(profile.margin);
    let spacing = i32::from(profile.mound_spacing);
    let center = GridPos::new(SURFACE, w / 2, h / 2);
    let trail = (center.x - 5, h - margin - 8, 11, margin + 8);

    // Work out the pitch from the largest footprint this profile allows.
    // A diagonal neighbour needs more room than one due north or east.
    let width = |size: usize| i32::from(c.sizes[size].footprint.1 .0);
    let largest = profile
        .mound_sizes
        .iter()
        .filter_map(|(id, _)| c.sizes.iter().position(|s| s.id == *id))
        .max_by_key(|&i| width(i))
        .expect("a field has mound sizes");
    let (mw, mh) = c.sizes[largest].footprint.1;
    let mut pitch = (i32::from(mw) + i32::from(mh) + 2 * spacing) * 7 / 12;
    let rim_pitch = c
        .sizes
        .iter()
        .map(|s| i32::from(s.footprint.1 .0))
        .min()
        .unwrap()
        + spacing
        + 1;
    let hill = pitch + (width(largest) + spacing) / 2;
    world.crown = Some((center, hill as u32));

    // The highest intact burials of the largest class get the summit.
    // Keep the rolled sizes, states and ranks, including the marker stones.
    let real = |p: &Plan| c.states[p.state].has_crypt;
    wanted.sort_by_key(|p| {
        let prestige = (p.size == largest).then_some((
            c.states[p.state].traps_armed,
            p.rank as u8,
            c.states[p.state].goods_value,
        ));
        (real(p), width(p.size), prestige, p.rect.2 * p.rect.3)
    });
    let mut plans = Vec::with_capacity(wanted.len());
    // The complete outer circle meets the marsh on the north and south.
    // Leave small cairns there, with an already robbed one by the trail.
    let side = rng.choose(&[-1, 1]);
    for (dx, dy) in [(side, 1), (-side, 1), (side, -1), (-side, -1)] {
        let Some(i) = wanted.iter().position(real) else {
            break;
        };
        if plans.is_empty() {
            if let Some(open) = wanted
                .iter()
                .position(|p| c.states[p.state].id == "plundered")
            {
                let state = wanted[open].state;
                wanted[open].state = wanted[i].state;
                wanted[i].state = state;
            }
        }
        let mut p = wanted.remove(i);
        p.rect.0 = center.x + dx * rng.range(spacing, spacing + spacing / 4) - p.rect.2 / 2;
        p.rect.1 = center.y + dy * (h / 2 - margin - spacing / 2) - p.rect.3 / 2;
        plans.push(p);
    }

    // The rectangular moor clips circles into arcs at its long ends.
    // Try the exact radius before moving the footprint a few tiles either
    // side. Keep the moor dry at every mouth and the path in from camp free.
    let place = |plans: &[Plan], p: &mut Plan, x: i32, y: i32, space: i32| {
        let (mw, mh) = (p.rect.2, p.rect.3);
        let rect = (x - mw / 2, y - mh / 2, mw, mh);
        if rect.0 < margin
            || rect.1 < margin
            || rect.0 + mw > w - margin
            || rect.1 + mh >= h - margin
            || gap(rect, trail) < 1
            || plans.iter().any(|other| gap(rect, other.rect) < space)
        {
            return false;
        }
        p.rect = rect;
        true
    };
    if let Some(mut summit) = wanted.pop() {
        summit.rect.0 = center.x - summit.rect.2 / 2;
        summit.rect.1 = center.y - summit.rect.3 / 2;
        plans.push(summit);
    }
    let mut radius = pitch;
    while radius <= (w + h) / 2 && !wanted.is_empty() {
        let start = rng.range(0, 8 * radius - 1);
        for i in 0..8 * radius {
            let Some(p) = wanted.last_mut() else { break };
            let step = (start + i / 2 + i % 2 * 4 * radius) % (8 * radius);
            let (dx, dy) = ray(radius, step);
            for drift in 0..spacing {
                let r = f64::from(
                    radius
                        + if drift % 2 == 0 {
                            -drift / 2
                        } else {
                            (drift + 1) / 2
                        },
                );
                let x = center.x + (dx * r).round() as i32;
                let y = center.y + (dy * r).round() as i32;
                if place(&plans, p, x, y, spacing) {
                    plans.push(wanted.pop().unwrap());
                    break;
                }
            }
        }
        pitch = (pitch - spacing / 4).max(rim_pitch);
        radius += pitch;
    }
    // A crowded roll can leave a few cairns or markers between bands.
    // Use the full spacing first, then the existing two-thirds minimum.
    'fill: for space in (spacing * 2 / 3..=spacing).rev() {
        for y in margin..h - margin {
            for x in margin..w - margin {
                let Some(p) = wanted.last_mut() else {
                    break 'fill;
                };
                if place(&plans, p, x, y, space) {
                    plans.push(wanted.pop().unwrap());
                }
            }
        }
    }
    plans
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{field, FieldParams, MoundState, StructureKind};

    #[test]
    fn every_profile_has_a_round_hill_and_an_outer_cairn_open_by_the_trail() {
        let c = content();
        // Lone cairns lie on the open country, round no hill.
        for profile in c.fields.profiles.iter().filter(|p| !p.open_country) {
            let params = FieldParams {
                profile: profile.id.clone(),
                ring: profile.rings[0].clone(),
                ..Default::default()
            };
            let w = field::roll(7, &params);
            let (center, radius) = w.crown().unwrap();
            let count = stage_rng(7, "mounds")
                .range(i32::from(profile.mounds.0), i32::from(profile.mounds.1));
            let markers = w
                .structures()
                .filter(|(_, s)| s.kind == StructureKind::MarkerStones)
                .count();
            assert_eq!(w.mounds.len() + markers, count as usize, "{}", profile.id);
            let distance = |m: &field::MoundInfo| {
                let (x, y, mw, mh) = m.rect;
                let dx = x + mw / 2 - center.x;
                let dy = y + mh / 2 - center.y;
                f64::from(dx * dx + dy * dy).sqrt()
            };
            let summit = w.mound_info.iter().position(|m| distance(m) == 0.).unwrap();
            let seat = &w.mound_info[summit];
            assert!(matches!(
                w.mounds[summit].1,
                MoundState::Sealed | MoundState::Buried
            ));
            let mut first_ring = Vec::new();
            for (i, m) in w.mound_info.iter().enumerate() {
                assert!(m.size <= seat.size);
                if m.size == seat.size
                    && matches!(w.mounds[i].1, MoundState::Sealed | MoundState::Buried)
                {
                    assert!(m.rank <= seat.rank);
                }
                let d = distance(m);
                if i != summit && d <= f64::from(radius) {
                    first_ring.push(d);
                }
            }
            first_ring.sort_by(f64::total_cmp);
            assert!(first_ring.len() >= 5, "{}", profile.id);
            assert!(
                first_ring.last().unwrap() - first_ring[0] <= f64::from(profile.mound_spacing) + 1.
            );
            let trail = w.camp.trailhead.unwrap();
            assert!(w
                .mounds
                .iter()
                .enumerate()
                .any(|(i, (p, state))| p.distance(trail) <= 20
                    && *state == MoundState::Plundered
                    && c.mounds.sizes[w.mound_info[i].size as usize].id == "cairn"));
        }
    }
}
