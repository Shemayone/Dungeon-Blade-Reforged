//! Draws the surface of generated fields to pictures, for looking over
//! how the mounds lie and what is between them.
//!
//! `cargo run --release -p dungeon_core --example field_map -- <outdir> <profile> <lie|all> <seed>...`
//!
//! One PPM a field: `<profile>-<lie>-<seed>.ppm`. With `-` for the folder
//! nothing is drawn: each seed is rolled once, and what the generator's
//! own checks find wrong with it is printed.

use dungeon_core::field::{generate, roll, FieldParams};
use dungeon_core::lie::lies;
use dungeon_core::tile::{Cover, Tile, MOUND_ENTRANCE};
use dungeon_core::validate::validate;
use dungeon_core::{Scenery, StructureKind, World};

/// Pixels a side of one tile.
const TILE: i32 = 4;

fn draw(world: &World, file: &std::path::Path) {
    let l = &world.levels[0];
    let (w, h) = (l.width * TILE, l.height * TILE);
    let mut px = vec![0u8; (w * h * 3) as usize];
    for y in 0..l.height {
        for x in 0..l.width {
            let tile = l.tile(x, y);
            let mut rgb = match tile {
                Tile::Path => [196, 176, 132],
                Tile::Bog { .. } => [58, 66, 50],
                Tile::Water { deep: false } => [96, 140, 168],
                Tile::Water { deep: true } => [44, 78, 120],
                Tile::Mound(MOUND_ENTRANCE) => [20, 16, 12],
                Tile::Mound(_) => [186, 178, 120],
                _ => match tile.cover() {
                    Some(Cover::Heather) => [128, 92, 118],
                    Some(Cover::Bracken) => [140, 104, 56],
                    Some(Cover::Sedge) => [98, 122, 62],
                    Some(Cover::Scree) => [140, 140, 128],
                    Some(Cover::HighTurf) => [128, 156, 92],
                    Some(Cover::Peat) => [70, 56, 44],
                    Some(Cover::Plough) => [150, 116, 76],
                    None => [92, 124, 70],
                },
            };
            let mut dot = None;
            for id in &l.cell(x, y).unwrap().structures {
                match world.structure(*id).kind {
                    StructureKind::Scenery(Scenery::StandingStone) => dot = Some([225, 225, 220]),
                    StructureKind::Scenery(Scenery::CarvedStone) => dot = Some([255, 240, 170]),
                    StructureKind::Scenery(Scenery::DeadTree) => dot = Some([52, 38, 30]),
                    StructureKind::Scenery(Scenery::Bush) => dot = Some([36, 66, 34]),
                    StructureKind::Scenery(Scenery::Reeds) => dot = Some([150, 160, 80]),
                    StructureKind::MarkerStones => rgb = [240, 90, 60],
                    _ => {}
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir, profile, lie, seeds @ ..] = args.as_slice() else {
        eprintln!("field_map <outdir, or - to only check> <profile> <lie, or all> <seed>...");
        std::process::exit(2);
    };
    for l in lies().iter().filter(|l| lie == "all" || l.id == *lie) {
        let params = FieldParams {
            profile: profile.clone(),
            ring: if profile == "deep_field" {
                "far"
            } else {
                "near"
            }
            .to_string(),
            lie: l.id.clone(),
            ..FieldParams::default()
        };
        for seed in seeds {
            let seed: u64 = seed.parse().expect("a seed is a number");
            if dir == "-" {
                let start = std::time::Instant::now();
                let world = roll(seed, &params);
                let wrong = validate(&world, &params);
                println!("{} {seed} {} in {:?}", l.id, wrong.len(), start.elapsed());
                for line in wrong.iter().take(4) {
                    println!("  {line}");
                }
                continue;
            }
            let dir = std::path::Path::new(dir);
            std::fs::create_dir_all(dir).expect("the folder is made");
            draw(
                &generate(seed, &params),
                &dir.join(format!("{profile}-{}-{seed}.ppm", l.id)),
            );
        }
    }
}
