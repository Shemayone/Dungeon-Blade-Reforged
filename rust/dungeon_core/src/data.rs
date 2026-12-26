//! The numbers of the game, read from the RON files under `data/`.
//!
//! Every item, creature, background and table is a row in a file, loaded
//! once into a [`GameData`] and checked as it loads. The kinds themselves
//! stay Rust enums, because the rules match on them; a row is found by
//! its kind. Names and longer text for the screen stay in `data/text`.
//!
//! Release builds carry the files inside them. Debug builds read them
//! from disk when they are there, so a number can be tuned without a
//! rebuild.

use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::actor::ActorKind;
use crate::background::{Background, KitPlace};
use crate::clothes::{Dye, Wear};
use crate::combat::{CreatureStats, WeaponStats};
use crate::entity::{Condition, EquipSlot, GemKind, ItemCategory, ItemKind, Make, Material};
use crate::loot::{Good, Lying, Rank, TombState};
use crate::rules::{Attribute, Skill};
use crate::wound::Location;

/// The files a [`GameData`] is made of, in loading order.
pub const FILES: [&str; 6] = [
    "items.ron",
    "materials.ron",
    "creatures.ron",
    "backgrounds.ron",
    "loot.ron",
    "camp.ron",
];

const EMBEDDED: [&str; 6] = [
    include_str!("../../../data/items.ron"),
    include_str!("../../../data/materials.ron"),
    include_str!("../../../data/creatures.ron"),
    include_str!("../../../data/backgrounds.ron"),
    include_str!("../../../data/loot.ron"),
    include_str!("../../../data/camp.ron"),
];

fn one() -> u32 {
    1
}

/// Static facts about a kind of item.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemDef {
    pub id: ItemKind,
    pub name: String,
    pub category: ItemCategory,
    /// Size in container cells (width, height).
    pub size: (u32, u32),
    /// Equipment slots the item may go into.
    #[serde(default)]
    pub slots: Vec<EquipSlot>,
    /// Weight of one, in tenths of a stone.
    pub weight: u32,
    /// Price in silver: of iron in average condition for gear, of the
    /// plain thing for the rest.
    pub price: u32,
    /// Grid size of the storage it carries.
    #[serde(default)]
    pub storage: Option<(u32, u32)>,
    #[serde(default = "one")]
    pub bundle: u32,
    #[serde(default = "one")]
    pub stack: u32,
    #[serde(default)]
    pub fragile: bool,
    /// Price in copper (or clay), bronze, silver and gold.
    #[serde(default)]
    pub makes: Option<(u32, u32, u32, u32)>,
    #[serde(default)]
    pub wears: bool,
    #[serde(default)]
    pub weapon: Option<WeaponStats>,
    /// What it stops, and where.
    #[serde(default)]
    pub armour: Vec<(Location, i32)>,
    #[serde(default)]
    pub worn: Wear,
    /// The one metal it is ever made of.
    #[serde(default)]
    pub metal: Option<Material>,
    #[serde(default)]
    pub shield: i32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetalDef {
    pub id: Material,
    pub name: String,
    pub modifier: i32,
    pub price_x10: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConditionDef {
    pub id: Condition,
    pub name: String,
    pub modifier: i32,
    pub price_x4: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GemDef {
    pub id: GemKind,
    pub name: String,
    pub price: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Materials {
    pub metals: Vec<MetalDef>,
    pub conditions: Vec<ConditionDef>,
    pub gems: Vec<GemDef>,
    /// Worth of one coin in tenths of a silver piece.
    pub coins: Vec<(Make, u32)>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatureDef {
    pub id: ActorKind,
    pub name: String,
    pub description: String,
    pub stats: CreatureStats,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackgroundDef {
    pub id: Background,
    pub name: String,
    pub description: String,
    pub attributes: Vec<(Attribute, u8)>,
    pub skills: Vec<(Skill, u8)>,
    pub kit: Vec<(ItemKind, KitPlace)>,
    /// Common gear they go without.
    #[serde(default)]
    pub without: Vec<ItemKind>,
    /// The colour of their clothes, and of their cloak and hood.
    #[serde(default)]
    pub cloth: (Dye, Dye),
    /// The purse a new looter reaches camp with.
    pub silver: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Backgrounds {
    pub common_kit: Vec<(ItemKind, KitPlace)>,
    pub backgrounds: Vec<BackgroundDef>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RankDef {
    pub id: Rank,
    pub share: u32,
    pub rolls: (i32, i32),
    pub value: (i32, i32),
    pub notable: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TierDef {
    pub value_x10: i32,
    pub metals: (u32, u32, u32, u32, u32, u32),
}

impl TierDef {
    pub fn metal_shares(&self) -> [u32; 6] {
        let m = self.metals;
        [m.0, m.1, m.2, m.3, m.4, m.5]
    }
}

/// How much of a roll's worth is found as coin.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoinDef {
    /// Percent of its worth that a roll pays when it comes up coin, or
    /// cannot afford its good.
    pub pays: u32,
    /// How many lesser things a roll may buy with what its good leaves
    /// of its worth.
    pub more: u32,
    /// The least and most, in percent, of what is left after those
    /// that lies about as coin.
    pub change: (u32, u32),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LootData {
    pub ranks: Vec<RankDef>,
    pub tiers: Vec<TierDef>,
    pub bronze_masks: Vec<(u8, Rank)>,
    pub coin: CoinDef,
    pub goods: Vec<(Good, u32)>,
    pub lying: Vec<(Lying, u32)>,
    pub wear: Vec<(TombState, Vec<Condition>)>,
    pub kinds: Vec<KindDef>,
}

/// A thing that takes the place of the common ones in some rolls.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindDef {
    pub kind: ItemKind,
    /// The roll it takes.
    pub good: Good,
    /// In how many of a thousand such rolls.
    pub share: u32,
    #[serde(default)]
    pub ranks: Vec<Rank>,
    /// Ids of the maze districts it keeps to.
    #[serde(default)]
    pub places: Vec<String>,
    #[serde(default)]
    pub states: Vec<TombState>,
}

impl KindDef {
    /// Whether it is laid with one of this rank, in such a place.
    pub fn fits(&self, rank: Rank, state: TombState, place: &str) -> bool {
        let anywhere = self.ranks.is_empty() && self.places.is_empty();
        (anywhere || self.ranks.contains(&rank) || self.places.iter().any(|p| p == place))
            && (self.states.is_empty() || self.states.contains(&state))
    }
}

/// Everything read from `data/`.
#[derive(Debug, Clone, PartialEq)]
pub struct GameData {
    pub items: Vec<ItemDef>,
    pub materials: Materials,
    pub creatures: Vec<CreatureDef>,
    pub backgrounds: Backgrounds,
    pub loot: LootData,
    pub camp: crate::camp::CampData,
    /// A fingerprint of the files, kept in every save.
    pub hash: u64,
}

fn parse<T: for<'de> Deserialize<'de>>(file: &str, text: &str) -> Result<T, String> {
    // An optional field is written bare: `metal: Iron`, or left out.
    let ron =
        ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
    ron.from_str(text).map_err(|e| {
        format!(
            "data/{file}, line {}, column {}: {}",
            e.span.start.line, e.span.start.col, e.code
        )
    })
}

/// Rows in the order of `all`, one for each, or a complaint.
fn by_kind<K: Copy + PartialEq + std::fmt::Debug, T>(
    file: &str,
    rows: Vec<T>,
    all: &[K],
    id: impl Fn(&T) -> K,
) -> Result<Vec<T>, String> {
    let mut slots: Vec<Option<T>> = all.iter().map(|_| None).collect();
    for row in rows {
        let kind = id(&row);
        let i = all
            .iter()
            .position(|k| *k == kind)
            .ok_or_else(|| format!("data/{file}: {kind:?} cannot have a row"))?;
        if slots[i].is_some() {
            return Err(format!("data/{file}: {kind:?} has two rows"));
        }
        slots[i] = Some(row);
    }
    all.iter()
        .zip(slots)
        .map(|(k, row)| row.ok_or_else(|| format!("data/{file}: {k:?} has no row")))
        .collect()
}

/// A weighted table: every entry has a weight and nothing is listed twice.
fn check_table<K: PartialEq + std::fmt::Debug>(
    file: &str,
    table: &str,
    rows: &[(K, u32)],
) -> Result<(), String> {
    if rows.is_empty() {
        return Err(format!("data/{file}: {table} is empty"));
    }
    for (i, (k, weight)) in rows.iter().enumerate() {
        if *weight == 0 {
            return Err(format!("data/{file}: {table}: {k:?} has a weight of zero"));
        }
        if rows[..i].iter().any(|(other, _)| other == k) {
            return Err(format!("data/{file}: {table}: {k:?} is listed twice"));
        }
    }
    Ok(())
}

fn fnv(hash: &mut u64, text: &str) {
    for b in text.bytes() {
        *hash ^= b as u64;
        *hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
}

impl GameData {
    /// Reads and checks the files, given in the order of [`FILES`].
    pub fn parse(sources: [&str; 6]) -> Result<GameData, String> {
        let mut hash = 0xCBF2_9CE4_8422_2325;
        for s in sources {
            fnv(&mut hash, s);
        }

        let items: Vec<ItemDef> = parse(FILES[0], sources[0])?;
        let items = by_kind(FILES[0], items, ItemKind::ALL, |d| d.id)?;
        for d in &items {
            let bad = |what: &str| Err(format!("data/{}: {:?}: {what}", FILES[0], d.id));
            if d.name.is_empty() {
                return bad("has no name");
            }
            if d.price < 1 && !d.id.is_artifact() {
                return bad("has a price below 1");
            }
            if d.size.0 == 0 || d.size.1 == 0 || d.size.0 > 4 || d.size.1 > 4 {
                return bad("has a size outside 1 to 4 cells a side");
            }
            if d.weight > 160 {
                return bad("weighs more than sixteen stones");
            }
            if d.bundle == 0 || d.stack == 0 || d.bundle > d.stack.max(d.bundle) {
                return bad("has a bundle or stack of zero");
            }
            if d.stack > 1 && d.bundle > d.stack {
                return bad("comes in bundles larger than its stack");
            }
            if let Some((a, b, c, e)) = d.makes {
                if !(1 <= a && a <= b && b <= c && c <= e) {
                    return bad("has make prices that do not rise from copper to gold");
                }
            }
            if let Some(w) = d.weapon {
                if w.damage < 1 || w.turns_x100 == 0 {
                    return bad("is a weapon without damage or speed");
                }
            }
            if d.armour.iter().any(|(_, stops)| *stops < 1)
                || (!d.armour.is_empty() && d.slots.is_empty())
            {
                return bad("is armour that stops nothing or cannot be worn");
            }
            if d.metal.is_some() && !d.wears {
                return bad("is of a metal that does not wear");
            }
        }

        let mut materials: Materials = parse(FILES[1], sources[1])?;
        materials.metals = by_kind(FILES[1], materials.metals, &Material::ALL, |d| d.id)?;
        materials.conditions = by_kind(FILES[1], materials.conditions, &Condition::ALL, |d| d.id)?;
        materials.gems = by_kind(FILES[1], materials.gems, &GemKind::ALL, |d| d.id)?;
        materials.coins = by_kind(FILES[1], materials.coins, &Make::ALL, |d| d.0)?;
        if materials.metals.iter().any(|m| m.price_x10 == 0)
            || materials.conditions.iter().any(|c| c.price_x4 == 0)
            || materials.gems.iter().any(|g| g.price == 0)
            || materials.coins.iter().any(|c| c.1 == 0)
        {
            return Err(format!("data/{}: a price below 1", FILES[1]));
        }
        if materials.gems.windows(2).any(|w| w[0].price > w[1].price) {
            return Err(format!("data/{}: gems must be cheapest first", FILES[1]));
        }

        let creatures: Vec<CreatureDef> = parse(FILES[2], sources[2])?;
        let creatures = by_kind(FILES[2], creatures, &ActorKind::CREATURES, |d| d.id)?;
        for c in &creatures {
            let s = c.stats;
            if c.name.is_empty()
                || !(1..=5).contains(&s.tier)
                || s.hits == 0
                || s.pace_x100 == 0
                || s.threshold < 1
            {
                return Err(format!(
                    "data/{}: {:?} needs a name, a tier of 1 to 5, hits, a pace and a threshold",
                    FILES[2], c.id
                ));
            }
        }

        let mut backgrounds: Backgrounds = parse(FILES[3], sources[3])?;
        backgrounds.backgrounds =
            by_kind(FILES[3], backgrounds.backgrounds, &Background::ALL, |d| {
                d.id
            })?;
        for b in &backgrounds.backgrounds {
            if b.skills.len() < 3 {
                return Err(format!(
                    "data/{}: {:?} needs three skills it is known for",
                    FILES[3], b.id
                ));
            }
            for (kind, place) in b.kit.iter().chain(&backgrounds.common_kit) {
                if let KitPlace::Worn(slot) = place {
                    if !items[*kind as usize].slots.contains(slot) {
                        return Err(format!(
                            "data/{}: {:?}: {kind:?} does not go on {slot:?}",
                            FILES[3], b.id
                        ));
                    }
                }
            }
        }

        let mut loot: LootData = parse(FILES[4], sources[4])?;
        loot.ranks = by_kind(FILES[4], loot.ranks, &Rank::ALL, |d| d.id)?;
        for r in &loot.ranks {
            if r.share == 0 {
                return Err(format!(
                    "data/{}: ranks: {:?} has a weight of zero",
                    FILES[4], r.id
                ));
            }
            if r.rolls.0 > r.rolls.1 || r.rolls.0 < 0 || r.value.0 > r.value.1 || r.value.0 < 1 {
                return Err(format!(
                    "data/{}: ranks: {:?} has a range that runs backwards",
                    FILES[4], r.id
                ));
            }
        }
        if loot.tiers.len() != 5 {
            return Err(format!("data/{}: there are five tiers", FILES[4]));
        }
        for (i, t) in loot.tiers.iter().enumerate() {
            if t.value_x10 < 1 || t.metal_shares().iter().sum::<u32>() != 100 {
                return Err(format!(
                    "data/{}: tier {}: metals must add up to 100",
                    FILES[4],
                    i + 1
                ));
            }
        }
        if loot.coin.pays > 100
            || loot.coin.change.0 > loot.coin.change.1
            || loot.coin.change.1 > 100
        {
            return Err(format!(
                "data/{}: coin: shares are percents, the least before the most",
                FILES[4]
            ));
        }
        check_table(FILES[4], "goods", &loot.goods)?;
        check_table(FILES[4], "lying", &loot.lying)?;
        for (good, _) in &loot.goods {
            // The fullest any one grave can have it.
            let places = loot.kinds.iter().flat_map(|k| &k.places);
            let places: Vec<&str> = places.map(|p| p.as_str()).chain([""]).collect();
            let mut all = 0;
            for rank in Rank::ALL {
                for state in TombState::ALL {
                    for place in &places {
                        let rows = loot.kinds.iter().filter(|k| k.good == *good);
                        let here = rows.filter(|k| k.fits(rank, state, place));
                        all = all.max(here.map(|k| k.share).sum::<u32>());
                    }
                }
            }
            if all > 1000 {
                return Err(format!(
                    "data/{}: kinds: {good:?} has {all} shares of a thousand",
                    FILES[4]
                ));
            }
        }
        loot.wear = by_kind(FILES[4], loot.wear, &TombState::ALL, |d| d.0)?;
        if loot.wear.iter().any(|w| w.1.is_empty()) {
            return Err(format!(
                "data/{}: wear: a state with no condition",
                FILES[4]
            ));
        }

        let mut camp: crate::camp::CampData = parse(FILES[5], sources[5])?;
        camp.layout()?;
        camp.check(FILES[5], &items)?;

        Ok(GameData {
            items,
            materials,
            creatures,
            backgrounds,
            loot,
            camp,
            hash,
        })
    }

    /// Reads the files from a folder.
    pub fn load_dir(dir: &Path) -> Result<GameData, String> {
        let mut texts = Vec::new();
        for file in FILES {
            let path = dir.join(file);
            texts.push(
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?,
            );
        }
        let refs: [&str; 6] = std::array::from_fn(|i| texts[i].as_str());
        GameData::parse(refs)
    }

    /// The files built into the program.
    pub fn embedded() -> Result<GameData, String> {
        GameData::parse(EMBEDDED)
    }

    pub fn item(&self, kind: ItemKind) -> &ItemDef {
        &self.items[kind as usize]
    }

    pub fn creature(&self, kind: ActorKind) -> Option<&CreatureDef> {
        self.creatures.iter().find(|c| c.id == kind)
    }

    pub fn background(&self, id: Background) -> &BackgroundDef {
        &self.backgrounds.backgrounds[id as usize]
    }

    pub fn rank(&self, rank: Rank) -> &RankDef {
        &self.loot.ranks[rank as usize]
    }
}

/// Picks from a weighted table with one roll.
pub fn pick<K: Copy>(rng: &mut crate::rng::Rng, table: &[(K, u32)]) -> K {
    let total: u32 = table.iter().map(|(_, w)| w).sum();
    let mut roll = rng.range(1, total as i32) as u32;
    for (k, weight) in table {
        if roll <= *weight {
            return *k;
        }
        roll -= weight;
    }
    table[table.len() - 1].0
}

static DATA: OnceLock<GameData> = OnceLock::new();

/// The game's data, loaded on first use. A file that does not load stops
/// the game with the file and line that is wrong.
pub fn data() -> &'static GameData {
    DATA.get_or_init(|| {
        let loaded = if cfg!(debug_assertions) {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
            if dir.join(FILES[0]).exists() {
                GameData::load_dir(&dir)
            } else {
                GameData::embedded()
            }
        } else {
            GameData::embedded()
        };
        match loaded {
            Ok(data) => data,
            Err(e) => panic!("The game's data does not load. {e}"),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_files_load_and_match_the_files_on_disk() {
        let embedded = GameData::embedded().expect("embedded data loads");
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let disk = GameData::load_dir(&dir).expect("data on disk loads");
        assert_eq!(embedded, disk);
        assert_eq!(embedded.items.len(), ItemKind::ALL.len());
    }

    fn with(file: usize, from: &str, to: &str) -> Result<GameData, String> {
        let mut sources = EMBEDDED.map(String::from);
        assert!(sources[file].contains(from), "{from} is not in the file");
        sources[file] = sources[file].replacen(from, to, 1);
        let refs: [&str; 6] = std::array::from_fn(|i| sources[i].as_str());
        GameData::parse(refs)
    }

    #[test]
    fn a_bad_row_is_refused_with_its_file_and_line() {
        let e = with(0, "id: Dagger,", "id: Daggr,").unwrap_err();
        assert!(e.starts_with("data/items.ron, line "), "{e}");
        let line: usize = e
            .split(' ')
            .nth(2)
            .unwrap()
            .trim_end_matches(',')
            .parse()
            .unwrap();
        assert!(
            EMBEDDED[0]
                .lines()
                .nth(line - 1)
                .unwrap()
                .contains("dagger"),
            "{e}"
        );

        let e = with(0, "price: 15, wears", "price: 0, wears").unwrap_err();
        assert!(e.contains("Dagger") && e.contains("price below 1"), "{e}");

        let e = with(0, "id: Dagger,", "id: Sword,").unwrap_err();
        assert!(e.contains("Sword has two rows"), "{e}");

        let e = with(4, "(Coins, 18)", "(Coins, 0)").unwrap_err();
        assert!(e.contains("weight of zero"), "{e}");

        let e = with(3, "(Dagger, Worn(MainHand))", "(Dagger, Worn(Head))").unwrap_err();
        assert!(e.contains("Dagger does not go on Head"), "{e}");

        let e = with(2, "id: Shambler", "id: Looter").unwrap_err();
        assert!(e.contains("Looter cannot have a row"), "{e}");
    }

    #[test]
    fn a_changed_file_changes_the_fingerprint() {
        let a = GameData::embedded().unwrap();
        let b = with(0, "price: 15, wears", "price: 16, wears").unwrap();
        assert_ne!(a.hash, b.hash);
    }

    #[test]
    fn a_table_is_picked_in_its_shares() {
        let mut rng = crate::rng::Rng::new(3);
        let table = [('a', 1), ('b', 3)];
        let n = (0..4000).filter(|_| pick(&mut rng, &table) == 'b').count();
        assert!((2800..3200).contains(&n), "{n}");
    }
}
