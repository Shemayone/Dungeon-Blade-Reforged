//! `barrow_data check` proves the content under `data/` is sound.
//! `barrow_data summary` counts what there is.
//! `barrow_data show <stamp id>` prints one stamp in all its turns.
//! `barrow_data dump` prints every stamp, for drawing a contact sheet.
//! `barrow_data legend` prints the stamp legend as a Markdown table.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use barrow_data::check::{check_all, district_footprint};
use barrow_data::grid::{Class, Grid, LEGEND};
use barrow_data::schema::Role;
use barrow_data::{repo_data_dir, Content};

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut data_dir = repo_data_dir();
    if let Some(i) = args.iter().position(|a| a == "--data") {
        if i + 1 >= args.len() {
            eprintln!("--data needs a directory");
            return ExitCode::from(2);
        }
        data_dir = PathBuf::from(args.remove(i + 1));
        args.remove(i);
    }
    let command = args.first().map(String::as_str).unwrap_or("check");
    if command == "legend" {
        legend();
        return ExitCode::SUCCESS;
    }
    let content = match Content::load(&data_dir) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    match command {
        "check" => {
            let report = check_all(&content);
            for problem in &report.problems {
                println!("{problem}");
            }
            let stamps: usize = content.stamp_sets.iter().map(|(_, s)| s.stamps.len()).sum();
            println!(
                "{} stamps in {} sets, {} district themes: {} problems",
                stamps,
                content.stamp_sets.len(),
                content.districts.len(),
                report.problems.len()
            );
            if report.is_clean() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "summary" => {
            summary(&content);
            ExitCode::SUCCESS
        }
        "show" => {
            let Some(id) = args.get(1) else {
                eprintln!("show needs a stamp id");
                return ExitCode::from(2);
            };
            let Some(stamp) = content.stamp(id) else {
                eprintln!("no stamp `{id}`");
                return ExitCode::FAILURE;
            };
            let grid = Grid::from_rows(&stamp.rows);
            println!("{} ({}), {:?}, tiers {:?}", stamp.id, stamp.name, stamp.role, stamp.tiers);
            let turns = if stamp.rotate { 4 } else { 1 };
            let mirrors: &[bool] = if stamp.mirror { &[false, true] } else { &[false] };
            for &mirror in mirrors {
                for turn in 0..turns {
                    println!("\nturn {turn}{}", if mirror { ", mirrored" } else { "" });
                    for row in grid.transformed(turn, mirror).rows() {
                        println!("  {row}");
                    }
                }
            }
            ExitCode::SUCCESS
        }
        "dump" => {
            for (set_id, set) in &content.stamp_sets {
                for stamp in &set.stamps {
                    println!("@ {set_id} {} {:?} {} {}", stamp.id, stamp.role, stamp.tiers.0, stamp.tiers.1);
                    for row in &stamp.rows {
                        println!("|{row}");
                    }
                }
            }
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown command `{other}`; try check, summary, show, dump or legend");
            ExitCode::from(2)
        }
    }
}

fn legend() {
    println!("| Glyph | Name | Walks as | Meaning |");
    println!("| --- | --- | --- | --- |");
    for g in LEGEND {
        let ch = if g.ch == ' ' { "(blank)".to_string() } else { format!("`{}`", g.ch) };
        let class = match g.class {
            Class::Outside => "outside",
            Class::Solid => "solid",
            Class::Open => "open",
            Class::Obstacle => "obstacle",
            Class::Furniture => "furniture",
        };
        println!("| {ch} | {} | {class} | {} |", g.name, g.meaning);
    }
}

fn summary(content: &Content) {
    println!("Stamp sets");
    for (id, set) in &content.stamp_sets {
        let mut by_role: BTreeMap<Role, usize> = BTreeMap::new();
        let mut area = 0;
        let mut largest = (0, 0);
        for stamp in &set.stamps {
            *by_role.entry(stamp.role).or_default() += 1;
            let g = Grid::from_rows(&stamp.rows);
            area += g.open_area();
            if g.w * g.h > largest.0 * largest.1 {
                largest = (g.w, g.h);
            }
        }
        let roles: Vec<String> = by_role.iter().map(|(r, n)| format!("{r:?} {n}")).collect();
        println!(
            "  {id}: {} stamps, mean open area {}, largest {} by {}\n    {}",
            set.stamps.len(),
            area / set.stamps.len().max(1),
            largest.0,
            largest.1,
            roles.join(", ")
        );
    }
    println!("District themes");
    for (id, t) in &content.districts {
        let least = district_footprint(content, t, t.rooms.0, t.side_crypts.0, t.lairs.0);
        let most = district_footprint(content, t, t.rooms.1, t.side_crypts.1, t.lairs.1);
        println!(
            "  {id}: tiers {} to {}, {} to {} rooms, {} to {} side crypts, stamps cover {:.0} to {:.0} tiles, fights in {}% of rooms, pays in {}%",
            t.tiers.0,
            t.tiers.1,
            t.rooms.0,
            t.rooms.1,
            t.side_crypts.0,
            t.side_crypts.1,
            least,
            most,
            t.contents.fights(),
            t.contents.pays()
        );
    }
    if let Some(fields) = &content.fields {
        println!("Field profiles");
        for p in &fields.profiles {
            print!("  {}: {} by {} tiles, {} to {} mounds", p.id, p.size.0, p.size.1, p.mounds.0, p.mounds.1);
            match &p.maze {
                Some(m) => println!(
                    ", {} to {} districts of {} tiles, {} to {} maze rooms, {} to {} side crypts",
                    m.districts.0, m.districts.1, m.district_cell, m.rooms.0, m.rooms.1, m.side_crypts.0, m.side_crypts.1
                ),
                None => println!(", no maze"),
            }
        }
    }
}
