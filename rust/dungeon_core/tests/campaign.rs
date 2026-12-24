//! A greedy looter plays whole campaigns, and what the first tier pays is
//! held to the table of part 14f ("An expedition, by danger tier").
//!
//! The looter of `dungeon_core::campaign` opens the nearest mound it can,
//! goes through the burials, comes home when its light, its health or the
//! day runs out, sells, drinks half of what it made and moves to a new
//! field when the old one stops paying. It does not go into the maze, so
//! the tiers past the first are held by the district bands of
//! `tests/economy.rs`, not here.

use dungeon_core::campaign::{play, Campaign, Trip};
use dungeon_core::Background;

/// What the median near-ring expedition may bring home, and what it may
/// cost to mount: the first row of the table.
const HAUL: (u32, u32) = (150, 400);
const RUNNING_COSTS: u32 = 60;
/// The most of all expeditions a greedy looter may die on, in hundredths.
/// It fights everything and never runs: a careful looter dies less.
const MOST_DEATHS: usize = 25;

fn env(name: &str, or: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(or)
}

fn median(mut of: Vec<u32>) -> u32 {
    if of.is_empty() {
        return 0;
    }
    of.sort_unstable();
    of[of.len() / 2]
}

/// A warrior and a knight on each seed: the two who fight their way in.
fn run(seeds: u64, trips: usize) -> Vec<(u64, Background, Campaign)> {
    let mut all = Vec::new();
    for seed in 1..=seeds {
        for b in [Background::Warrior, Background::Knight] {
            all.push((seed, b, play(seed, b, trips)));
        }
    }
    all
}

fn trips(all: &[(u64, Background, Campaign)]) -> impl Iterator<Item = &Trip> {
    all.iter().flat_map(|(_, _, c)| c.trips.iter())
}

/// Trips that came home with a mound opened, in a ring.
fn home_in(all: &[(u64, Background, Campaign)], ring: u8) -> Vec<&Trip> {
    trips(all)
        .filter(|t| t.home && t.mounds > 0 && t.ring == ring)
        .collect()
}

fn report(all: &[(u64, Background, Campaign)]) {
    for (seed, b, c) in all {
        eprintln!(
            "seed {seed} {b:?}: {} trips, {} deaths, stalled {:?}",
            c.trips.len(),
            c.deaths.len(),
            c.stalled
        );
    }
    for ring in 0..3u8 {
        let home = home_in(all, ring);
        eprintln!(
            "ring {ring}: {} trips home with a mound, median haul {}, median costs {}, {:.1} mounds a trip",
            home.len(),
            median(home.iter().map(|t| t.haul).collect()),
            median(home.iter().map(|t| t.costs).collect()),
            home.iter().map(|t| t.mounds).sum::<u32>() as f64 / home.len().max(1) as f64
        );
    }
    let mut whys: std::collections::BTreeMap<&str, usize> = Default::default();
    for t in trips(all) {
        *whys.entry(t.why).or_default() += 1;
    }
    eprintln!("why each expedition ended: {whys:?}");
    let lessons: u32 = trips(all).map(|t| t.lessons).sum();
    let without = trips(all).filter(|t| t.lessons == 0).count();
    eprintln!(
        "{lessons} lessons in {} expeditions, {without} without one",
        trips(all).count()
    );
    let mut causes: std::collections::BTreeMap<&str, usize> = Default::default();
    for (_, _, c) in all {
        for (_, why) in &c.deaths {
            *causes.entry(why.as_str()).or_default() += 1;
        }
    }
    eprintln!("deaths: {causes:?}");
}

#[test]
fn a_greedy_looter_goes_out_and_comes_back() {
    let c = play(1, Background::Warrior, 2);
    assert_eq!(c.trips.len(), 2, "{:?}", c.log);
    assert!(c.stalled.is_none(), "{:?}", c.stalled);
    assert!(
        c.trips.iter().any(|t| t.mounds > 0),
        "nothing opened: {:?}",
        c.log
    );
    assert!(
        c.trips.iter().any(|t| t.home || !c.deaths.is_empty()),
        "never home: {:?}",
        c.log
    );
}

/// Six seeds, two backgrounds, twenty-five expeditions each: about a
/// minute in release. Too slow for a debug build.
#[test]
#[cfg_attr(debug_assertions, ignore)]
fn campaigns_hold_to_the_first_row_of_the_table() {
    let all = run(6, 25);
    report(&all);
    let mut wrong = Vec::new();
    for (seed, b, c) in &all {
        if let Some(why) = &c.stalled {
            wrong.push(format!("seed {seed} {b:?} stalled: {why}"));
        }
        if !c.trips.iter().any(|t| t.slot != 0) {
            wrong.push(format!("seed {seed} {b:?} never left the first field"));
        }
    }
    let near = home_in(&all, 0);
    let haul = median(near.iter().map(|t| t.haul).collect());
    if !(HAUL.0..=HAUL.1).contains(&haul) {
        wrong.push(format!(
            "the median near-ring haul is {haul}, outside {HAUL:?}"
        ));
    }
    let costs = median(near.iter().map(|t| t.costs).collect());
    if costs > RUNNING_COSTS {
        wrong.push(format!(
            "near-ring running costs are {costs}, over {RUNNING_COSTS}"
        ));
    }
    let out = trips(&all).count();
    let dead: usize = all.iter().map(|(_, _, c)| c.deaths.len()).sum();
    if dead * 100 > out * MOST_DEATHS {
        wrong.push(format!("{dead} deaths in {out} expeditions"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("; "));
}

/// The whole measure, for tuning: SEEDS seeds of TRIPS expeditions.
#[test]
#[ignore]
fn many_campaigns_told() {
    let all = run(env("SEEDS", 8), env("TRIPS", 40) as usize);
    report(&all);
}

/// One campaign, told step by step with CAMPAIGN_TRACE=1 (or 2 for every
/// line of the game): SEED, TRIPS, BACKGROUND=warrior|knight|thief.
#[test]
#[ignore]
fn one_campaign_told() {
    let background = match std::env::var("BACKGROUND").as_deref() {
        Ok("knight") => Background::Knight,
        Ok("thief") => Background::Thief,
        _ => Background::Warrior,
    };
    let c = play(env("SEED", 1), background, env("TRIPS", 3) as usize);
    for line in &c.log {
        eprintln!("{line}");
    }
    eprintln!("deaths: {:?}", c.deaths);
    eprintln!("stalled: {:?}", c.stalled);
}
