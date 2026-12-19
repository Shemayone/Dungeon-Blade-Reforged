//! Loads and checks Dungeon Blade's barrow content: the chamber stamps,
//! district themes and field profiles kept as RON files under `data/`.
//!
//! The game crates do not depend on this tool. It exists so that content
//! can be drawn and tuned without a build of the game, and so that the
//! generator has a tested schema to lift when it starts reading the files.

pub mod check;
pub mod grid;
pub mod schema;

use std::fs;
use std::path::{Path, PathBuf};

use schema::{DistrictTheme, FieldProfiles, Mounds, StampSet};

/// Everything under `data/` that this tool knows, each with the name of
/// the file it came from, without the extension.
#[derive(Debug, Default)]
pub struct Content {
    pub stamp_sets: Vec<(String, StampSet)>,
    pub districts: Vec<(String, DistrictTheme)>,
    pub fields: Option<FieldProfiles>,
    pub mounds: Option<Mounds>,
}

fn ron_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "ron"))
        .collect();
    files.sort();
    Ok(files)
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    ron::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn stem(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

impl Content {
    /// Reads every file. A file that does not parse is an error; rules a
    /// file breaks are found afterwards by [`check::check_all`].
    pub fn load(data_dir: &Path) -> Result<Content, String> {
        let mut content = Content::default();
        for path in ron_files(&data_dir.join("stamps"))? {
            content.stamp_sets.push((stem(&path), read(&path)?));
        }
        for path in ron_files(&data_dir.join("districts"))? {
            content.districts.push((stem(&path), read(&path)?));
        }
        let profiles = data_dir.join("fields/profiles.ron");
        if profiles.exists() {
            content.fields = Some(read(&profiles)?);
        }
        let mounds = data_dir.join("fields/mounds.ron");
        if mounds.exists() {
            content.mounds = Some(read(&mounds)?);
        }
        Ok(content)
    }

    pub fn stamp(&self, id: &str) -> Option<&schema::Stamp> {
        self.stamp_sets
            .iter()
            .flat_map(|(_, set)| &set.stamps)
            .find(|s| s.id == id)
    }
}

/// The repository's own `data/` directory, found from this crate.
pub fn repo_data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}
