//! Draws the ground of hexagons of the open country to pictures.
//!
//! `cargo run --release -p dungeon_core --example country_ground -- <outdir> <seed> <hex>...`
//!
//! One PPM a hexagon, a pixel a tile, named by its column and row: put side
//! by side with the edges over each other they are the drawn map again.
//! `all` for the hexagons draws every one that can be walked, and `cairns`
//! those with lone cairns, and `fields` the first twelve burial fields with
//! the country round them. With `-` for the folder nothing is drawn: each is
//! made and what the generator's checks find is printed.

use dungeon_core::country::map;
use dungeon_core::region::Region;
use dungeon_core::tile::{Cover, Growth, Tile, MOUND_ENTRANCE};
use dungeon_core::{field, ground, validate, wild, GridPos, World};

fn colour(world: &World, x: i32, y: i32) -> [u8; 3] {
    let level = &world.levels[0];
    let tile = level.tile(x, y);
    if level.cell(x, y).is_some_and(|c| !c.structures.is_empty()) {
        return [235, 230, 210];
    }
    match tile {
        Tile::Path => [196, 176, 132],
        Tile::Bog { .. } => [58, 66, 50],
        Tile::Water { deep: false } => [96, 140, 168],
        Tile::Water { deep: true } => [44, 78, 120],
        Tile::Mound(MOUND_ENTRANCE) => [20, 16, 12],
        Tile::Mound(_) => [236, 208, 90],
        Tile::Boards { .. } => [240, 170, 90],
        Tile::Crag { .. } => [84, 82, 84],
        Tile::Tree { .. } => match tile.growth() {
            Some(Growth::Pine) => [22, 48, 36],
            Some(Growth::Oak) => [38, 62, 24],
            Some(Growth::Hedge) => [40, 70, 34],
            Some(Growth::Birch) => [170, 190, 90],
            Some(Growth::Fir) => [30, 74, 66],
            Some(Growth::Willow) => [96, 150, 110],
            Some(Growth::Rowan) => [190, 70, 50],
            Some(Growth::Boulder) => [170, 170, 170],
            Some(Growth::Young) => [30, 66, 40],
            _ => [70, 62, 40],
        },
        _ if world.on_game_trail(GridPos::new(0, x, y)) => [176, 150, 104],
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
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir, seed, hexes @ ..] = args.as_slice() else {
        eprintln!("country_ground <outdir, or - to only check> <seed> <hex, all or cairns>...");
        std::process::exit(2);
    };
    let seed: u64 = seed.parse().expect("a seed");
    let m = map();
    let region = Region::new(seed);
    let cairns = wild::lone_cairns(seed);
    let all: Vec<u16> = match hexes.first().map(String::as_str) {
        Some("all") => m.hexes().filter(|h| m.turns(*h).is_some()).collect(),
        Some("cairns") => cairns.keys().copied().collect(),
        Some("fields") => (0..12).map(|n| m.field(n)).collect(),
        _ => hexes.iter().map(|h| h.parse().expect("a number")).collect(),
    };
    for h in all {
        let (q, r) = m.place(h);
        let began = std::time::Instant::now();
        let field = (0..12).find(|n| m.field(*n) == h);
        let world = match field {
            Some(n) => field::generate(region.slots[n].seed, &region.params(n)),
            None => wild::generate(seed, h),
        };
        let place = field.map_or(String::new(), |n| {
            let wrong = validate::validate(&world, &region.params(n));
            format!(
                " {} {} {wrong:?}",
                region.slots[n].profile,
                region.lie(n).id
            )
        });
        println!(
            "{h} ({q}, {r}) {}{place} mounds {} in {:?} {}",
            m.ground(h).key,
            world.mounds().len(),
            began.elapsed(),
            wild::faults(&world).join("; ")
        );
        if dir == "-" {
            continue;
        }
        let mut out = format!("P6\n{} {}\n255\n", ground::WIDTH, ground::HEIGHT).into_bytes();
        for y in 0..ground::HEIGHT {
            for x in 0..ground::WIDTH {
                let mut rgb = colour(&world, x, y);
                if !ground::inside(x, y) {
                    rgb = rgb.map(|v| v / 2);
                }
                out.extend(rgb);
            }
        }
        std::fs::write(format!("{dir}/{q:02}-{r:02}.ppm"), out).expect("the picture is written");
    }
}
