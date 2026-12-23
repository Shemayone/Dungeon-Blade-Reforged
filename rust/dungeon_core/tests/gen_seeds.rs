//! Many fields from fixed seeds: every one must pass every check of the
//! validator, the first roll must nearly always be the one kept, and no
//! field may take longer to make than a looter will wait on the trail.
//!
//! Two hundred seeds when built for release, as the automated check
//! runs it; twenty in a debug build, where each field takes ten times
//! as long.

use dungeon_core::field::{generate, roll, FieldParams};
use dungeon_core::stamp::content;
use dungeon_core::validate::{validate, CHECKS};
use std::time::{Duration, Instant};

/// How long one field may take in a release build.
const BUDGET: Duration = Duration::from_secs(5);

/// Each seed in turn with another lie of the land, as a region deals them.
fn laid_out(seed: u64, params: FieldParams) -> FieldParams {
    let all = dungeon_core::lie::lies();
    FieldParams {
        lie: all[seed as usize % all.len()].id.clone(),
        ..params
    }
}

#[test]
fn fields_from_many_seeds_pass_every_check_inside_the_time_budget() {
    let release = !cfg!(debug_assertions);
    let seeds: u64 = if release { 200 } else { 20 };
    let params = laid_out(0, FieldParams::default());
    let profile = content()
        .profile(&params.profile)
        .expect("the default profile");

    let mut failed_first: Vec<(u64, Vec<String>)> = Vec::new();
    let mut by_check = vec![0u32; CHECKS.len()];
    let mut slowest = Duration::ZERO;
    let (mut rooms, mut cells, mut ways) = (Vec::new(), Vec::new(), Vec::new());
    for seed in 1000..1000 + seeds {
        let params = laid_out(seed, params.clone());
        let first = roll(seed, &params);
        let mut wrong = Vec::new();
        for (n, check) in CHECKS.iter().enumerate() {
            let lines = (check.run)(&first, profile);
            if !lines.is_empty() {
                by_check[n] += 1;
            }
            wrong.extend(lines);
        }
        if !wrong.is_empty() {
            failed_first.push((seed, wrong));
        }

        let began = Instant::now();
        let world = generate(seed, &params);
        let took = began.elapsed();
        slowest = slowest.max(took);
        assert_eq!(
            validate(&world, &params),
            Vec::<String>::new(),
            "seed {seed} is not sound after every roll"
        );
        if release {
            assert!(took < BUDGET, "seed {seed} took {took:?}");
        }
        let ds = world.districts();
        rooms.push(ds.iter().map(|d| d.rooms as u32).sum::<u32>());
        cells.push(ds.iter().map(|d| d.side_crypts as u32).sum::<u32>());
        ways.push(dungeon_core::validate::ways_down(&world).len());
    }

    rooms.sort_unstable();
    cells.sort_unstable();
    ways.sort_unstable();
    let mid = rooms.len() / 2;
    eprintln!(
        "{seeds} fields: rooms {} to {} (median {}), side crypts {} to {} (median {}), ways down {} to {}, slowest {slowest:?}",
        rooms[0],
        rooms[rooms.len() - 1],
        rooms[mid],
        cells[0],
        cells[cells.len() - 1],
        cells[mid],
        ways[0],
        ways[ways.len() - 1],
    );
    for (n, check) in CHECKS.iter().enumerate() {
        if by_check[n] > 0 {
            eprintln!(
                "  first roll failed \"{}\" {} times",
                check.name, by_check[n]
            );
        }
    }
    for (seed, wrong) in failed_first.iter().take(8) {
        eprintln!("  seed {seed}: {}", wrong[..wrong.len().min(3)].join("; "));
    }
    // A field that only comes right on a later roll is a generator that
    // guesses: one in ten is the most that is put up with.
    assert!(
        failed_first.len() as u64 * 10 <= seeds,
        "{} of {seeds} fields had to be rolled again",
        failed_first.len()
    );
}

#[test]
fn the_same_seed_gives_the_same_field() {
    let params = FieldParams::default();
    assert!(generate(77, &params) == generate(77, &params));
    assert!(generate(77, &params) != generate(78, &params));
}

/// The region has every kind of field in every ring it is allowed in:
/// each must come out sound, the far ones too, where there are fewer
/// themes than districts.
#[test]
fn every_kind_of_field_in_every_ring_is_sound() {
    let release = !cfg!(debug_assertions);
    let seeds: u64 = if release { 6 } else { 1 };
    let mut slowest = Duration::ZERO;
    for (profile, ring) in [
        ("cairn_scatter", "near"),
        ("barrow_field", "near"),
        ("cairn_scatter", "middle"),
        ("barrow_field", "middle"),
        ("maze_field", "middle"),
        ("barrow_field", "far"),
        ("maze_field", "far"),
        ("deep_field", "far"),
    ] {
        let params = FieldParams {
            profile: profile.to_string(),
            ring: ring.to_string(),
            tombs_taken: Vec::new(),
            hand: None,
            ..Default::default()
        };
        for seed in 1..=seeds {
            let params = laid_out(seed, params.clone());
            let began = Instant::now();
            let world = generate(seed, &params);
            let took = began.elapsed();
            slowest = slowest.max(took);
            assert_eq!(
                validate(&world, &params),
                Vec::<String>::new(),
                "{profile} in the {ring} ring, seed {seed}"
            );
            if release {
                assert!(took < BUDGET, "{profile} {ring} seed {seed} took {took:?}");
            }
        }
    }
    println!("every kind of field: slowest {slowest:?}");
}

/// A field the looter has left is a file of its own. The biggest kind,
/// a maze field, has to stay small and quick to put away and take out,
/// for the walk between fields waits on it.
#[test]
fn a_field_put_away_is_small_and_quick_to_take_out_again() {
    use dungeon_core::region::Shelf;
    let dir = std::env::temp_dir().join(format!("dungeon-blade-shelf-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let params = FieldParams {
        profile: "maze_field".to_string(),
        ring: "middle".to_string(),
        tombs_taken: Vec::new(),
        hand: None,
        ..Default::default()
    };
    let world = generate(3, &params);
    let mut shelf = dungeon_core::save::FieldShelf::new(&dir);
    let began = Instant::now();
    shelf.put(8, &world).unwrap();
    let put = began.elapsed();
    let began = Instant::now();
    let back = shelf.take(8).unwrap().expect("the field that was put away");
    let took = began.elapsed();
    let size = shelf.sizes()[0].1;
    println!("maze field put away: {size} bytes, written in {put:?}, read in {took:?}");
    assert!(back == world, "the field comes back as it went");
    assert!(size < 1_000_000, "{size} bytes");
    if !cfg!(debug_assertions) {
        assert!(put < Duration::from_secs(1), "{put:?}");
        assert!(took < Duration::from_secs(1), "{took:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The fields the old diggers sell past the far ring after the ending
/// are made by the same generator, deeper: they must be as sound.
#[test]
fn fields_beyond_the_far_ring_are_sound() {
    let seeds: u64 = if cfg!(debug_assertions) { 2 } else { 10 };
    for ring in ["beyond", "beyond_dark"] {
        for profile in ["cairn_scatter", "barrow_field", "maze_field"] {
            let params = FieldParams {
                profile: profile.to_string(),
                ring: ring.to_string(),
                tombs_taken: Vec::new(),
                hand: None,
                ..Default::default()
            };
            for seed in 3000..3000 + seeds {
                let params = laid_out(seed, params.clone());
                let world = generate(seed, &params);
                assert_eq!(
                    validate(&world, &params),
                    Vec::<String>::new(),
                    "a {profile} in the {ring} ring, seed {seed}"
                );
            }
        }
    }
}
