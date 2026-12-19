//! The content shipped under `data/` must load and keep every rule.

use std::collections::BTreeSet;
use std::fs;

use barrow_data::check::{check_all, check_stamp};
use barrow_data::grid::{Grid, LEGEND};
use barrow_data::schema::{Role, Stamp};
use barrow_data::{repo_data_dir, Content};

fn content() -> Content {
    Content::load(&repo_data_dir()).expect("data/ should parse")
}

#[test]
fn shipped_content_is_sound() {
    let report = check_all(&content());
    assert!(report.is_clean(), "problems:\n{}", report.problems.join("\n"));
}

#[test]
fn every_theme_has_its_own_stamp_set_of_fifteen_or_more() {
    let content = content();
    for (id, theme) in &content.districts {
        let own = theme.stamp_sets.first().expect("a theme names a stamp set");
        let (_, set) = content
            .stamp_sets
            .iter()
            .find(|(set_id, _)| set_id == own)
            .expect("the set exists");
        assert!(set.stamps.len() >= 15, "{id} has only {} stamps of its own", set.stamps.len());
        let roles: BTreeSet<Role> = set.stamps.iter().map(|s| s.role).collect();
        for role in Role::ALL {
            assert!(roles.contains(&role), "{id} has no {role:?} stamp of its own");
        }
    }
}

#[test]
fn stamps_stay_sound_when_turned_and_mirrored() {
    let content = content();
    for (set_id, set) in &content.stamp_sets {
        for stamp in &set.stamps {
            let grid = Grid::from_rows(&stamp.rows);
            for mirror in [false, true] {
                for turns in 0..4 {
                    let turned = Stamp {
                        // Rows come back padded; files keep them trimmed.
                        rows: grid
                            .transformed(turns, mirror)
                            .rows()
                            .iter()
                            .map(|r| r.trim_end().to_string())
                            .collect(),
                        ..stamp.clone()
                    };
                    let problems = check_stamp(&turned);
                    assert!(
                        problems.is_empty(),
                        "{set_id}/{} turned {turns} mirrored {mirror}: {problems:?}",
                        stamp.id
                    );
                    // Turning never adds or loses a tile or a way out.
                    let turned_grid = Grid::from_rows(&turned.rows);
                    assert_eq!(turned_grid.open_area(), grid.open_area());
                    assert_eq!(turned_grid.exits().len(), grid.exits().len());
                }
            }
        }
    }
}

#[test]
fn stamp_sizes_fit_the_scale_of_the_field() {
    // Side crypts are 3 by 3 to 5 by 6 inside, ordinary rooms up to 10 by
    // 10, and halls up to 24 by 16: the generator document's scale table.
    let content = content();
    for (set_id, set) in &content.stamp_sets {
        for stamp in &set.stamps {
            let g = Grid::from_rows(&stamp.rows);
            let (long, short) = (g.w.max(g.h), g.w.min(g.h));
            let authored = stamp.tags.iter().any(|t| t == "authored_socket" || t == "set_piece");
            match stamp.role {
                Role::Cell => assert!(long <= 8 && short <= 7, "{set_id}/{} is too big for a side crypt", stamp.id),
                Role::Hall => assert!(long <= 26 && short <= 18, "{set_id}/{} is too big for a hall", stamp.id),
                _ if authored => {}
                _ => assert!(long <= 26 && short <= 18, "{set_id}/{} is larger than a large hall", stamp.id),
            }
        }
    }
}

#[test]
fn readme_legend_matches_the_code() {
    let readme = fs::read_to_string(repo_data_dir().join("stamps/README.md")).expect("stamps/README.md");
    for glyph in LEGEND {
        let shown = if glyph.ch == ' ' { "(blank)".to_string() } else { format!("`{}`", glyph.ch) };
        let row = format!("| {shown} | {} |", glyph.name);
        assert!(readme.contains(&row), "README is missing the legend row: {row}");
    }
}

#[test]
fn the_first_barrow_recipe_is_kept_as_stamps() {
    // The hall and side room that gen.rs builds today are the first stamps.
    let content = content();
    for id in ["crypt_first_hall", "crypt_side_room"] {
        let stamp = content.stamp(id).expect(id);
        assert!(stamp.tags.iter().any(|t| t == "first_barrow"));
    }
}
