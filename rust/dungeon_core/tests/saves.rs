//! Saves that last: a game saved by a released build loads in every
//! later one. Each release keeps a save of its own in `tests/saves/`,
//! written once by `write_the_release_save` on the release's code and
//! never again. When the save version is raised, the migration chain in
//! `save.rs` must bring these files up to it.

use std::path::{Path, PathBuf};

use dungeon_core::{save, validate, Action, Background, Tile, Trader, World};

/// The saves of the released builds: the folder, and the save version
/// it was written at.
// Keep the original 0.8 candidate alongside the save made for publication.
const RELEASES: &[(&str, u32)] = &[
    ("v0.8", 48),
    ("v0.8.0", 57),
    ("v0.81", 66),
    ("v0.82", 89),
    ("v0.83", 93),
    ("v0.84", 94),
    ("v0.85", 94),
    ("v0.86", 95),
];

fn folder(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/saves")
        .join(name)
}

#[test]
fn every_released_save_loads_and_plays_on() {
    for (name, version) in RELEASES {
        let dir = folder(name);
        let header = save::peek(&dir).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            header.version, *version,
            "{name} was written at its own version"
        );
        assert!(header.version <= save::VERSION);
        let mut w = save::load(&dir).unwrap_or_else(|e| panic!("{name} does not load: {e}"));
        assert_eq!(w.player().name, "Keeper of the Old Save", "{name}");
        assert!(w.region().is_some(), "{name} is a region game");
        assert!(w.guide_waiting(), "{name} has no recorded answer in camp");
        let route = w.guide_route();
        assert!(route.len() >= 2, "{name} has room for the guide to walk");
        assert!(route.last().unwrap().is_adjacent(w.player().pos));
        for trader in [Trader::Collector, Trader::Goldsmith] {
            assert_eq!(
                w.camp_folk().filter(|(_, who)| *who == trader).count(),
                1,
                "{name} has exactly one {trader:?}"
            );
        }
        // The camp on its hexagon stands where the old one was, and has
        // a wall of its own to build.
        let camp = w.player().pos.level;
        let (there, all) = w.palisade();
        assert!(there < all, "{name}");
        assert_eq!(w.levels[camp].width, 196, "{name}");
        assert!(w.is_passable(w.player().pos), "{name}");
        let turn = w.turn();
        w.perform(Action::Wait);
        assert!(w.turn() > turn, "{name} plays on");
    }
}

// Both releases used seed 7 and format 94. Only the newer world was
// generated with lower cairns. Loading must preserve both layouts.
#[test]
fn lower_cairns_keep_their_stairs_without_rebuilding_older_fields() {
    let old = save::load(&folder("v0.84")).unwrap();
    assert!(old.at_camp());
    assert_eq!(old.camp().level, Some(2));
    assert!(!old.is_lower_cairn_level(2));
    assert!(validate::ways_down(&old).is_empty());

    let new = save::load(&folder("v0.85")).unwrap();
    assert!(new.at_camp());
    assert_eq!(new.camp().level, Some(3));
    assert!(new.is_lower_cairn_level(2));
    let stairs = validate::ways_down(&new);
    assert!((3..=5).contains(&stairs.len()));
    for (x, y) in stairs {
        assert_eq!(new.levels[2].tile(x, y), Tile::StairsUp);
    }
}

/// Writes the save of the release in hand. Run once, on the release's
/// own code, with RELEASE set to its folder name: never over a save that
/// is already kept.
#[test]
#[ignore]
fn write_the_release_save() {
    let name = std::env::var("RELEASE").expect("RELEASE=v0.8 or the like");
    let dir = folder(&name);
    assert!(
        !dir.join("world.sav").exists(),
        "{name} is kept already: a release save is written once"
    );
    let b = Background::Thief;
    let mut w: World = World::new_region_game(
        7,
        "Keeper of the Old Save",
        b.character(),
        Some(b),
        &mut |_| {},
    );
    w.start_at_camp(b.silver());
    // Out of the camp and a few steps into the first field.
    for _ in 0..5 {
        w.perform(Action::Wait);
    }
    save::save(&dir, &w).expect("written");
}
