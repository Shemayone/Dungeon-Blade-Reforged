//! The performance budgets of the technical specification, measured on
//! a standard field. Each budget may be overrun by half before the test
//! fails, to allow for a slower machine than the one the budgets were
//! set on; a larger overrun is a change that made the game slower.
//!
//! Measured in a release build only, as the automated check runs it. A
//! debug build prints a note and passes.
//!
//! The specification also budgets a shared distance map of radius 40.
//! The game never needed one: each creature finds its own way with an
//! A* search held to `ai::PATH_LIMIT` cells, which is measured here.
//! The frame time at 1080p is measured by hand in a release build of
//! the game, not here.

use dungeon_core::actor::ActorKind;
use dungeon_core::ai::{State, PATH_LIMIT};
use dungeon_core::background::Background;
use dungeon_core::geom::GridPos;
use dungeon_core::maze::MAZE;
use dungeon_core::{fov, path, save, Action, InteractionTarget, World};
use std::time::{Duration, Instant};

/// How far over a budget a measure may run before the test fails.
const SLACK: f64 = 1.5;

/// The seed of the standard field the measures are taken on.
const SEED: u64 = 7;

struct Budget {
    what: &'static str,
    budget: Duration,
    took: Duration,
}

/// The middle of `n` runs of `f`, after one run to warm up.
fn median(n: usize, mut f: impl FnMut()) -> Duration {
    f();
    let mut times: Vec<Duration> = (0..n)
        .map(|_| {
            let start = Instant::now();
            f();
            start.elapsed()
        })
        .collect();
    times.sort();
    times[n / 2]
}

fn once<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let out = f();
    (out, start.elapsed())
}

fn new_field() -> World {
    let background = Background::ALL[0];
    World::new_game(SEED, "Measure", background.character(), Some(background))
}

/// A walkable cell of the maze with the most open floor around it, so
/// that what is measured there has room to spread.
fn open_maze_cell(w: &World) -> GridPos {
    let level = &w.levels[MAZE];
    let mut best = (0, GridPos::new(MAZE, 0, 0));
    for y in (8..level.height - 8).step_by(4) {
        for x in (8..level.width - 8).step_by(4) {
            if !level.tile(x, y).is_walkable() {
                continue;
            }
            let open = (-6..=6)
                .flat_map(|dy| (-6..=6).map(move |dx| (dx, dy)))
                .filter(|(dx, dy)| level.tile(x + dx, y + dy).is_walkable())
                .count();
            if open > best.0 && w.is_passable(GridPos::new(MAZE, x, y)) {
                best = (open, GridPos::new(MAZE, x, y));
            }
        }
    }
    best.1
}

/// Lights the first flame the looter carries.
fn light_up(w: &mut World) {
    if let Some((item, what)) = w.light_command() {
        w.perform(Action::Interact(InteractionTarget::Item(item), what));
    }
    assert!(w.carried_light().is_some(), "the looter carries a flame");
}

#[inline(never)]
fn wait_a_turn(w: &mut World) {
    w.perform(Action::Wait);
}

/// Kilobytes the process holds in memory, where the system says.
fn resident_kb() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmRSS:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

#[test]
fn every_budget_holds_on_a_standard_field() {
    if cfg!(debug_assertions) {
        eprintln!("The budgets are measured in a release build only.");
        return;
    }
    let mut budgets: Vec<Budget> = Vec::new();
    let mut note = |what, ms: f64, took| {
        budgets.push(Budget {
            what,
            budget: Duration::from_secs_f64(ms / 1000.0),
            took,
        })
    };

    // Generate a standard field.
    let (mut w, took) = once(new_field);
    note("Generate a standard field", 5000.0, took);

    // Save and load it.
    let dir = std::env::temp_dir().join(format!("budgets_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder for the save");
    let took = median(5, || save::save(&dir, &w).expect("the field saves"));
    note("Save a field", 200.0, took);
    let took = median(5, || {
        save::load(&dir).expect("the field loads");
    });
    note("Load a field", 500.0, took);
    let _ = std::fs::remove_dir_all(&dir);

    // A rest of 500 turns on the surface, the field as it was made.
    light_up(&mut w);
    let (_, took) = once(|| {
        for _ in 0..500 {
            w.perform(Action::Wait);
        }
    });
    note("A rest or travel order of 500 turns", 300.0, took);

    // Down in the maze, with a flame.
    let here = open_maze_cell(&w);
    w.player_mut().pos = here;
    if w.carried_light().is_none() {
        light_up(&mut w);
    }
    w.refresh_sight();

    let took = median(200, || {
        let opaque = |x: i32, y: i32| w.blocks_sight(GridPos::new(MAZE, x, y));
        let mut seen = 0usize;
        fov::field_of_view((here.x, here.y), 24, opaque, |_, _| seen += 1);
        assert!(seen > 1);
    });
    note("Field of view, radius 24", 0.2, took);

    let took = median(200, || w.refresh_sight());
    note("Light map around the player", 0.5, took);

    let took = median(200, || {
        assert!(!w.noise_maps(here, 12).is_empty());
    });
    note("One noise flood at loudness 12", 0.1, took);

    // A way to a cell off the map is never found: the search runs to
    // its limit.
    let took = median(200, || {
        let level = &w.levels[MAZE];
        let open = |x: i32, y: i32| level.tile(x, y).is_walkable();
        assert!(path::first_step((here.x, here.y), (-500, -500), PATH_LIMIT, open).is_none());
    });
    note("One A* search at its node limit", 0.3, took);

    // 150 awake creatures, each walking to a sound somewhere else, so
    // that every one of them looks for a way. None of them notices the
    // looter, who would not live through the measure otherwise.
    let mut awake = w
        .actors()
        .skip(1)
        .filter(|(_, a)| !a.parked && a.pos.level == MAZE && a.alive)
        .count();
    let mut ring: i32 = 2;
    let mut spawned = Vec::new();
    // Two to spare: one may walk into a trap on the first turn.
    while awake < 152 && ring < 40 {
        for dy in -ring..=ring {
            for dx in -ring..=ring {
                if awake >= 152 || dx.abs().max(dy.abs()) != ring {
                    continue;
                }
                let at = GridPos::new(MAZE, here.x + dx, here.y + dy);
                if let Some(id) = w.spawn_actor(ActorKind::BoneWalker, at) {
                    spawned.push(id);
                    awake += 1;
                }
            }
        }
        ring += 2;
    }
    for (n, id) in spawned.iter().enumerate() {
        let far = GridPos::new(MAZE, here.x - 30 + (n as i32 % 60), here.y + 30);
        let mind = &mut w.actor_mut(*id).mind;
        mind.state = State::Investigating;
        mind.last_known = Some(far);
    }
    let everyone: Vec<_> = w.actors().skip(1).map(|(id, _)| id).collect();
    for id in everyone {
        w.actor_mut(id).mind.unnoticed_until = u64::MAX;
    }
    w.perform(Action::Wait);
    let counted = w
        .actors()
        .skip(1)
        .filter(|(_, a)| !a.parked && a.alive)
        .count();
    assert!(counted >= 150, "150 creatures are awake, not {counted}");
    let turn = w.turn();
    let took = median(30, || wait_a_turn(&mut w));
    assert!(w.player().alive && w.turn() > turn, "the turns passed");
    note("One perform with 150 awake actors", 2.0, took);

    let memory = resident_kb();

    println!("{:<40} {:>12} {:>12}", "Operation", "Budget", "Measured");
    let mut over = Vec::new();
    for b in &budgets {
        println!(
            "{:<40} {:>9.3} ms {:>9.3} ms",
            b.what,
            b.budget.as_secs_f64() * 1000.0,
            b.took.as_secs_f64() * 1000.0
        );
        if b.took.as_secs_f64() > b.budget.as_secs_f64() * SLACK {
            over.push(b.what);
        }
    }
    if let Some(kb) = memory {
        println!(
            "{:<40} {:>9} MB {:>9} MB",
            "Memory with one field loaded",
            300,
            kb / 1024
        );
        if kb as f64 / 1024.0 > 300.0 * SLACK {
            over.push("Memory with one field loaded");
        }
    }
    assert!(over.is_empty(), "over budget by more than half: {over:?}");
}
