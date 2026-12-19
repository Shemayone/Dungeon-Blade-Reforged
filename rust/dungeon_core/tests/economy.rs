//! What a field holds, in silver at the fence, and what guards it,
//! against what the design asks: the far districts richer and deadlier
//! than the near ones, and a district's worth inside its band.
//!
//! What this test holds firmly is the shape: worth and danger rise with
//! the tier. The bands are wide and say why.

use dungeon_core::field::{generate, FieldParams};
use dungeon_core::maze::MAZE;
use dungeon_core::ActorKind;

/// The least and most the median district of each tier may be worth.
///
/// These are set round what the generator makes today, with the dead
/// still in their coffins counted: about 11,000 at tier 1 and 18,000 at
/// tier 2. The design asks for far less (1,500 to 3,000 at tier 2). The
/// difference is in how much the loot tables give a burial, which the
/// balance pass of the last milestone sets; this test is there so that
/// pass has a number to move, and so that nothing moves it unseen.
const BANDS: [(u32, u32); 5] = [
    (4_000, 25_000),
    (6_000, 45_000),
    (10_000, 90_000),
    (15_000, 180_000),
    (25_000, 400_000),
];

/// What a whole field may be worth, set the same way.
const FIELD: (u32, u32) = (150_000, 900_000);

/// What one district came to.
struct Tally {
    tier: u8,
    silver: u32,
    threat: u32,
}

fn tallies(seed: u64) -> (Vec<Tally>, u32) {
    let w = generate(seed, &FieldParams::default());
    let mut out: Vec<Tally> = w
        .districts()
        .iter()
        .map(|d| Tally {
            tier: d.tier,
            silver: 0,
            threat: 0,
        })
        .collect();
    let mut field = 0;
    for (at, tenths) in w.loot_lying() {
        field += tenths;
        if at.level != MAZE {
            continue;
        }
        if let Some(t) = (w.zone_at(at) as usize)
            .checked_sub(1)
            .and_then(|z| out.get_mut(z))
        {
            t.silver += tenths;
        }
    }
    for (_, a) in w.actors() {
        if !a.alive || a.pos.level != MAZE {
            continue;
        }
        if let Some(t) = (w.zone_at(a.pos) as usize)
            .checked_sub(1)
            .and_then(|z| out.get_mut(z))
        {
            t.threat += threat_of(a.kind);
        }
    }
    for l in w.lurks() {
        if let Some(t) = (w.zone_at(l.pos) as usize)
            .checked_sub(1)
            .and_then(|z| out.get_mut(z))
        {
            t.threat += threat_of(l.kind);
        }
    }
    for t in &mut out {
        t.silver /= 10;
    }
    (out, field / 10)
}

/// How much one creature weighs: what it hits with and how long it
/// stands, so that every kind of the roster counts.
fn threat_of(kind: ActorKind) -> u32 {
    kind.stats().map_or(0, |s| {
        ((s.attack + s.damage).max(1) as u32 * s.hits).div_ceil(10)
    })
}

#[test]
fn deeper_districts_are_richer_and_deadlier_and_worth_is_in_band() {
    let seeds = if cfg!(debug_assertions) { 4 } else { 40 };
    let mut all: Vec<Tally> = Vec::new();
    let mut fields = Vec::new();
    for seed in 2000..2000 + seeds {
        let (t, field) = tallies(seed);
        all.extend(t);
        fields.push(field);
    }
    let tiers: Vec<u8> = {
        let mut t: Vec<u8> = all.iter().map(|t| t.tier).collect();
        t.sort_unstable();
        t.dedup();
        t
    };
    assert!(tiers.len() >= 2, "only tiers {tiers:?} were made");
    let mut last: Option<(f64, f64)> = None;
    for tier in &tiers {
        let of: Vec<&Tally> = all.iter().filter(|t| t.tier == *tier).collect();
        let n = of.len() as f64;
        let silver = of.iter().map(|t| t.silver as f64).sum::<f64>() / n;
        let threat = of.iter().map(|t| t.threat as f64).sum::<f64>() / n;
        let mut worth: Vec<u32> = of.iter().map(|t| t.silver).collect();
        worth.sort_unstable();
        let median = worth[worth.len() / 2];
        eprintln!(
            "tier {tier}: {} districts, mean {silver:.0} silver (median {median}), mean threat {threat:.0}",
            of.len()
        );
        let band = BANDS[(*tier as usize).clamp(1, 5) - 1];
        assert!(
            (band.0..=band.1).contains(&median),
            "the median tier {tier} district is worth {median}, outside {band:?}"
        );
        if let Some((s, t)) = last {
            assert!(silver > s, "tier {tier} is poorer than the one before");
            assert!(threat > t, "tier {tier} is safer than the one before");
        }
        last = Some((silver, threat));
    }
    fields.sort_unstable();
    let field = fields[fields.len() / 2];
    eprintln!(
        "a whole field: {} to {} silver (median {field})",
        fields[0],
        fields[fields.len() - 1]
    );
    assert!(
        (FIELD.0..=FIELD.1).contains(&field),
        "a field is worth {field}"
    );
}
