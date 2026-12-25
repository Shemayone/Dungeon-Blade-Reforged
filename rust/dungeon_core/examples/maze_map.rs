//! Draws the underground of generated fields to pictures, for looking
//! over what the generator makes.
//!
//! `cargo run --release -p dungeon_core --example maze_map -- <outdir> <ring> <seed>...`
//!
//! One PPM a level and a seed: `maze-<ring>-<seed>.ppm` for the maze and
//! `crypts-<ring>-<seed>.ppm` for the crypts under the mounds. The names
//! and the shapes of the districts are printed as it goes. With `-` for the
//! folder nothing is drawn: each seed is rolled once, and what the
//! generator's own checks find wrong with it is printed.
//!
//! With `house` for the ring it is the twelve kept houses of each game that
//! are drawn, as `house-<name>-<seed>.ppm`, or only checked. With `sunk` it
//! is the sunk tombs, `sunk-<name>-<seed>-<level>.ppm`.

use dungeon_core::entity::StructureKind;
use dungeon_core::field::{generate, roll, FieldParams};
use dungeon_core::tile::Tile;
use dungeon_core::validate::{shape, validate};
use dungeon_core::World;

/// Pixels a side of one tile.
const TILE: i32 = 4;

fn draw(world: &World, level: usize, file: &std::path::Path) {
    let l = &world.levels[level];
    let (w, h) = (l.width * TILE, l.height * TILE);
    let mut px = vec![0u8; (w * h * 3) as usize];
    for y in 0..l.height {
        for x in 0..l.width {
            let mut rgb = match l.tile(x, y) {
                Tile::Void => [24, 22, 26],
                Tile::Wall(_) => [62, 58, 66],
                Tile::Pillar => [20, 20, 20],
                Tile::Water { deep: false } => [120, 160, 200],
                Tile::Water { deep: true } => [50, 90, 160],
                Tile::EarthFloor => [205, 180, 140],
                Tile::Chasm => [90, 30, 30],
                Tile::Span { plank: true } => [220, 150, 60],
                Tile::Span { plank: false } => [250, 220, 120],
                Tile::Doorway => [190, 140, 80],
                Tile::StairsUp | Tile::StairsDown => [60, 200, 80],
                _ => [232, 228, 220],
            };
            let mut dot = None;
            for id in &l.cell(x, y).unwrap().structures {
                let s = world.structure(*id);
                match s.kind {
                    StructureKind::Door => rgb = [170, 110, 50],
                    StructureKind::SecretDoor => rgb = [200, 60, 200],
                    StructureKind::BrickedWall => rgb = [190, 60, 40],
                    StructureKind::Portcullis => rgb = [90, 90, 120],
                    StructureKind::Rubble => rgb = [120, 110, 90],
                    StructureKind::Sarcophagus | StructureKind::Coffin => dot = Some([90, 60, 160]),
                    StructureKind::Niche => dot = Some([150, 120, 180]),
                    _ => dot = Some([110, 110, 110]),
                }
            }
            for py in 0..TILE {
                for qx in 0..TILE {
                    let inner = (1..TILE - 1).contains(&py) && (1..TILE - 1).contains(&qx);
                    let c = dot.filter(|_| inner).unwrap_or(rgb);
                    let i = (((y * TILE + py) * w + x * TILE + qx) * 3) as usize;
                    px[i..i + 3].copy_from_slice(&c);
                }
            }
        }
    }
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    out.extend(px);
    std::fs::write(file, out).expect("the picture is written");
}

/// The sunk tombs of one game, floor by floor.
fn sunk(dir: &str, seed: u64) {
    for (h, tomb) in dungeon_core::wayside::all_tombs(seed) {
        if !tomb.is_sunk() {
            continue;
        }
        let start = std::time::Instant::now();
        let (world, wrong) = dungeon_core::wild::first_roll(seed, h).expect("a tomb");
        let up = world.actors().count() - 1;
        println!(
            "{seed} {tomb:?} at {h} in {:?}, {} levels, {} traps, {up} creatures",
            start.elapsed(),
            world.levels.len(),
            world.traps().len(),
        );
        for line in wrong {
            println!("  WRONG {line}");
        }
        if dir != "-" {
            let dir = std::path::Path::new(dir);
            std::fs::create_dir_all(dir).expect("the folder is made");
            for level in 1..world.levels.len() - 1 {
                draw(
                    &world,
                    level,
                    &dir.join(format!("sunk-{tomb:?}-{seed}-{level}.ppm")),
                );
            }
        }
    }
}

/// The kept houses of one game.
fn houses(dir: &str, seed: u64) {
    for (h, delve) in dungeon_core::delves::kept_houses(seed) {
        let start = std::time::Instant::now();
        let (world, wrong) = dungeon_core::wild::first_roll(seed, h).expect("a house");
        let up = world.actors().count() - 1;
        println!(
            "{seed} {delve:?} at {h} in {:?}, {up} creatures",
            start.elapsed()
        );
        for d in world.districts() {
            let s = shape(&world.levels[2], d.rect);
            println!(
                "    {} tier {} rooms {} cells {} loops {} ends {} open {}%",
                d.theme().id,
                d.tier,
                d.rooms,
                d.side_crypts,
                s.loops,
                s.dead_ends,
                s.open * 100 / (d.rect.2 * d.rect.3) as u32
            );
        }
        for line in wrong {
            println!("  WRONG {line}");
        }
        if dir != "-" {
            let dir = std::path::Path::new(dir);
            std::fs::create_dir_all(dir).expect("the folder is made");
            draw(&world, 2, &dir.join(format!("house-{delve:?}-{seed}.ppm")));
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir, ring, seeds @ ..] = args.as_slice() else {
        eprintln!("maze_map <outdir, or - to only check> <ring> <seed>...");
        std::process::exit(2);
    };
    if ring == "sunk" {
        for seed in seeds {
            sunk(dir, seed.parse().expect("a seed is a number"));
        }
        return;
    }
    if ring == "house" {
        for seed in seeds {
            houses(dir, seed.parse().expect("a seed is a number"));
        }
        return;
    }
    let params = FieldParams {
        ring: ring.clone(),
        ..FieldParams::default()
    };
    for seed in seeds {
        let seed: u64 = seed.parse().expect("a seed is a number");
        if dir == "-" {
            // The first roll of the field, and what is wrong with it.
            let start = std::time::Instant::now();
            let world = roll(seed, &params);
            let took = start.elapsed();
            let (rooms, cells) = world.districts().iter().fold((0, 0), |a, d| {
                (a.0 + d.rooms as u32, a.1 + d.side_crypts as u32)
            });
            println!("{seed} rooms {rooms} cells {cells} in {took:?}");
            for wrong in validate(&world, &params) {
                println!("  {wrong}");
            }
            continue;
        }
        let dir = std::path::Path::new(dir);
        std::fs::create_dir_all(dir).expect("the folder is made");
        let world = generate(seed, &params);
        draw(&world, 1, &dir.join(format!("crypts-{ring}-{seed}.ppm")));
        draw(&world, 2, &dir.join(format!("maze-{ring}-{seed}.ppm")));
        for d in world.districts() {
            let s = shape(&world.levels[2], d.rect);
            println!(
                "{seed} {:?} {} {} tier {} rooms {} cells {} loops {} ends {} open {}%",
                d.rect,
                d.theme().id,
                d.name,
                d.tier,
                d.rooms,
                d.side_crypts,
                s.loops,
                s.dead_ends,
                s.open * 100 / (d.rect.2 * d.rect.3) as u32
            );
        }
    }
}
