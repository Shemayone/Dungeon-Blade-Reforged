//! The looters' camp: a small map of people who turn silver into gear,
//! healing, rest, rumours and a better looter.
//!
//! The camp is one more level of the world, reached by the trail. Each
//! service is a person standing at their place; talking to one opens
//! their list of [`Offer`]s, and taking one is a [`Deal`]. Every price
//! and rule here is a row in `data/camp.ron`.

use serde::{Deserialize, Serialize};

use crate::check::{self, Modifier};
use crate::data::data;
use crate::entity::{
    Condition, ItemCategory, ItemId, ItemKind, ItemLocation, Make, Material, Quality, StructureId,
    StructureKind,
};
use crate::gen::MoundState;
use crate::geom::GridPos;
use crate::light;
use crate::loot::Find;
use crate::map::Level;
use crate::rules::{Attribute, Skill};
use crate::schedule;
use crate::text::text;
use crate::tile::Tile;
use crate::world::{Event, World};
use crate::wound::Severity;

/// The people worth visiting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Trader {
    Fence,
    Smith,
    Outfitter,
    Keeper,
    Diggers,
    Bonesetter,
    Witch,
    Hiring,
    Patron,
    /// The Sealkeepers, who come in the second act.
    Keepers,
    Collector,
    Goldsmith,
    /// The smith and the alewife of the village (`village.rs`).
    Farrier,
    Alewife,
}

impl Trader {
    pub const ALL: [Trader; 14] = [
        Self::Fence,
        Self::Smith,
        Self::Outfitter,
        Self::Keeper,
        Self::Diggers,
        Self::Bonesetter,
        Self::Witch,
        Self::Hiring,
        Self::Patron,
        Self::Keepers,
        Self::Collector,
        Self::Goldsmith,
        Self::Farrier,
        Self::Alewife,
    ];

    fn row(self) -> &'static TraderRow {
        &data().camp.traders[self as usize]
    }

    /// Their name and lines, from `data/text/camp.ron`.
    pub fn person(self) -> &'static crate::text::Person {
        text()
            .person(&self.row().person)
            .expect("checked when the data was loaded")
    }

    pub fn name(self) -> &'static str {
        &self.person().name
    }

    fn specialist(self) -> bool {
        matches!(self, Self::Collector | Self::Goldsmith)
    }

    pub(crate) fn splits_proceeds(self) -> bool {
        self == Trader::Fence || self.specialist()
    }

    /// What a roadside buyer wants, and what they fear.
    pub fn specialty(self) -> Option<&'static str> {
        self.specialist().then(|| self.person().specialty.as_str())
    }

    /// Whether prices with them are haggled over.
    pub fn haggles(self) -> bool {
        self.specialist()
            || matches!(
                self,
                Self::Fence | Self::Smith | Self::Outfitter | Self::Witch | Self::Farrier
            )
    }
}

/// The places of the camp, two tiles by two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Building {
    Alehouse,
    RumourTable,
    Smithy,
    OutfitterStall,
    HealerTent,
    FenceWagon,
    WitchHut,
    HiringPost,
    RedTent,
    PlayerTent,
    /// The Sealkeepers' tent.
    GreyTent,
}

impl Building {
    pub fn name(self) -> &'static str {
        match self {
            Self::Alehouse => "alehouse",
            Self::RumourTable => "rumour table",
            Self::Smithy => "smithy",
            Self::OutfitterStall => "outfitter's stall",
            Self::HealerTent => "healer's tent",
            Self::FenceWagon => "fence's wagon",
            Self::WitchHut => "witch's hut",
            Self::HiringPost => "hiring post",
            Self::RedTent => "red tent",
            Self::PlayerTent => "your tent",
            Self::GreyTent => "grey tent",
        }
    }
}

/// Things that stand about the camp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Prop {
    PalisadeH,
    PalisadeV,
    PalisadeCorner,
    Anvil,
    Barrel,
    Crates,
    Sacks,
    Lantern,
    Bench,
    Well,
    HitchingPost,
    Campfire,
}

impl Prop {
    pub fn name(self) -> &'static str {
        match self {
            Self::PalisadeH | Self::PalisadeV | Self::PalisadeCorner => "palisade",
            Self::Anvil => "anvil",
            Self::Barrel => "barrel",
            Self::Crates => "crates",
            Self::Sacks => "sacks",
            Self::Lantern => "lantern post",
            Self::Bench => "bench",
            Self::Well => "well",
            Self::HitchingPost => "hitching post",
            Self::Campfire => "campfire",
        }
    }
}

/// How far the camp has grown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Stage {
    Camp,
    Palisade,
    Town,
}

impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Self::Camp => "camp",
            Self::Palisade => "palisade",
            Self::Town => "town",
        }
    }
}

/// What the bonesetter treats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Treatment {
    Light,
    Serious,
    Mortal,
    Disease,
}

/// Where the night is spent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lodging {
    Fire,
    Bed,
    Room,
}

impl Lodging {
    pub fn name(self) -> &'static str {
        match self {
            Self::Fire => "a place by the fire",
            Self::Bed => "a bed",
            Self::Room => "a private room",
        }
    }
}

/// Entertainment: the only spending that makes a better looter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Revel {
    DrinkAndDice,
    SongAndStory,
    BathHouse,
    Feast,
}

impl Revel {
    pub fn name(self) -> &'static str {
        match self {
            Self::DrinkAndDice => "drink and dice",
            Self::SongAndStory => "a song and a story from the old diggers",
            Self::BathHouse => "the bath-house and the barber",
            Self::Feast => "a feast for the camp",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RumourTier {
    TavernTalk,
    DiggersWord,
    /// Always so, and priced like it.
    SoldSecret,
    /// From a looter of this camp who gave the barrows up.
    OldHand,
}

impl RumourTier {
    pub fn name(self) -> &'static str {
        match self {
            Self::TavernTalk => "tavern talk",
            Self::DiggersWord => "a digger's word",
            Self::SoldSecret => "a sold secret",
            Self::OldHand => "an old hand's word",
        }
    }
}

/// A rating that silver spent at the alehouse can raise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rating {
    Attribute(Attribute),
    Skill(Skill),
}

/// The keeper's counter, in menu order. Hot meals keep their original replay ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Fare {
    Broth,
    HotMeal,
    Roast,
    Mug,
    RefillMug,
    Beer,
    Water,
    EmptySkin,
}

/// Something done with one of the camp's people.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Deal {
    /// Buy a row of the trader's stock, by its place in `data/camp.ron`.
    Buy(u16),
    Sell(Trader, ItemId),
    /// Take back something sold this visit, for what was paid.
    BuyBack(Trader, ItemId),
    /// Have the fence name a stone.
    Identify(ItemId),
    /// Have the smith take a step of wear off.
    Repair(ItemId),
    /// Leave all carried coin with the fence, for his fee.
    Deposit,
    /// Take this much silver out.
    Withdraw(u32),
    /// Have everything the bonesetter can treat seen to.
    Heal,
    Lodge(Lodging),
    Meal,
    /// Spend this much silver on entertainment.
    Revel(Revel, u32),
    Raise(Rating),
    Rumour(RumourTier),
    /// Have the witch lift a curse.
    LiftCurse,
    /// Have the witch take the dread off.
    Cleanse,
    /// Take on a hand at the hiring post, for the day.
    Hire(crate::hire::Trade),
    /// Pay what is owed at the hiring post.
    Settle,
    /// Pay the old diggers for the way to a field nobody here knows.
    FieldWord,
    /// Ask one who gave the barrows up, by their place among the
    /// retired, what they know.
    AskOldHand(u8),
    /// Ask where one of the camp's own went down, by their place among
    /// the fallen of this field.
    AskAfter(u8),
    /// Give the barrows up for good and stay in camp. The deal itself
    /// changes nothing: whoever comes next is made first.
    Retire,
    /// Hand the veiled buyer what one of her errands asked for, by its
    /// number from 1.
    Errand(u8),
    /// Ask the sorceress for her blood rite.
    BloodRite,
    /// Take the seal-stones the Sealkeepers spare this visit.
    SealStones,
    /// Hand the Sealkeepers one of her letters.
    Letter,
    /// Speak of her letters: to her (0) or to the keepers about her (1).
    Speak(u8),
    /// Have the smith beat a rusted iron piece into a bundle of spikes.
    Spikes(ItemId),
    /// Have the witch teach one of the book's eight rites.
    Lesson(crate::rite::RiteId),
    Order(Fare),
    /// Something of the village's smith or its alewife.
    Village(crate::village::Service),
}

impl Deal {
    /// Who the deal is made with.
    pub fn trader(self) -> Trader {
        match self {
            Self::Buy(row) => data()
                .camp
                .stock
                .get(row as usize)
                .map_or(Trader::Outfitter, |r| r.trader),
            Self::Sell(trader, _) | Self::BuyBack(trader, _) => trader,
            Self::Identify(_) | Self::Deposit | Self::Withdraw(_) => Trader::Fence,
            Self::Repair(_) => Trader::Smith,
            Self::Heal => Trader::Bonesetter,
            Self::Lodge(_) | Self::Meal | Self::Order(_) | Self::Revel(..) | Self::Raise(_) => {
                Trader::Keeper
            }
            Self::Rumour(_) | Self::FieldWord | Self::AskOldHand(_) | Self::AskAfter(_) => {
                Trader::Diggers
            }
            Self::Retire => Trader::Keeper,
            Self::Cleanse | Self::LiftCurse | Self::Lesson(_) => Trader::Witch,
            Self::Hire(_) | Self::Settle => Trader::Hiring,
            Self::Errand(_) | Self::BloodRite => Trader::Patron,
            Self::SealStones | Self::Letter | Self::Speak(1) => Trader::Keepers,
            Self::Speak(_) => Trader::Patron,
            Self::Spikes(_) => Trader::Smith,
            Self::Village(service) => service.trader(),
        }
    }
}

// ---- the rows of data/camp.ron ------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TraderRow {
    pub id: Trader,
    /// Their id in `data/text/camp.ron`.
    pub person: String,
    /// What a looter's Bargain is rolled against.
    pub bargain: i32,
    /// Roadside buyers pay a premium for these goods.
    #[serde(default)]
    pub buys: Vec<ItemKind>,
    /// Goods turned away with a warning instead of a plain refusal.
    #[serde(default)]
    pub avoids: Vec<ItemKind>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Buying {
    pub step: i32,
    pub most: i32,
    pub fumble: i32,
}

/// What Fence's friend adds to the fence's rate, in the hundred: 60
/// where others start at 50.
pub const FENCE_FRIEND: i32 = 10;
/// What the smith asks, in tenths, to beat rusted iron into spikes: the coal.
pub const SPIKE_FEE: u32 = 10;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FenceRow {
    pub pays: i32,
    pub step: i32,
    pub least: i32,
    pub most: i32,
    pub unidentified: u32,
    pub flood_step: u32,
    pub flood_most: u32,
    pub identify: u32,
    pub bank_fee: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SmithRow {
    pub pays: u32,
    pub repair: u32,
    pub pristine: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StockRow {
    pub trader: Trader,
    pub item: ItemKind,
    #[serde(default)]
    pub metal: Option<Material>,
    pub stage: Stage,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HealRow {
    pub id: Treatment,
    pub price: u32,
    pub nights: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LodgingRow {
    pub id: Lodging,
    pub price: u32,
    pub stamina: u32,
    pub dread: i32,
    pub theft: u32,
    pub stage: Stage,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FareRow {
    pub id: Fare,
    pub tenths: u32,
    #[serde(default)]
    pub dread: i32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevelRow {
    pub id: Revel,
    pub least: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RumourRow {
    pub id: RumourTier,
    pub price: u32,
    /// Chance in twenty that it is so.
    pub truth: u32,
}

/// Everything in `data/camp.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CampData {
    pub map: Vec<String>,
    pub works: crate::settlement::Schedule,
    pub plans: std::collections::HashMap<crate::settlement::Site, crate::settlement::Plan>,
    pub plots: Vec<crate::settlement::Plot>,
    #[serde(skip)]
    pub(crate) plot_index: Vec<Option<usize>>,
    pub trail_turns: u64,
    pub deal_turns: u64,
    pub hail_interval: u64,
    pub tutorial_silver: u32,
    pub varashi_defence: i32,
    pub burglars: crate::burglars::Terms,
    pub confidence: crate::Difficulty,
    pub stages: Vec<(Stage, u32)>,
    pub traders: Vec<TraderRow>,
    pub buying: Buying,
    pub specialist_pays: i32,
    pub fence: FenceRow,
    pub smith: SmithRow,
    pub witch_buys: Vec<ItemKind>,
    /// Who pays full value for what a hunter brings in.
    pub game_buys: Vec<(Trader, Vec<ItemKind>)>,
    pub stock: Vec<StockRow>,
    pub healing: Vec<HealRow>,
    pub heal_discount: u32,
    pub heal_discount_most: u32,
    pub lodging: Vec<LodgingRow>,
    pub fare: Vec<FareRow>,
    pub drinking_turns: u64,
    pub silver_per_point: u32,
    pub revels: Vec<RevelRow>,
    pub bath_dread: i32,
    pub carouse_from: u32,
    pub sore_head: u32,
    pub sore_head_turns: u64,
    pub debt: u32,
    pub wager_most: u32,
    pub lesson: i32,
    pub rumours: Vec<RumourRow>,
    pub cleansing: u32,
    pub hired: crate::hire::HireData,
}

const PEOPLE: &str = "arsohfwpvgdj";
const BUILDINGS: &str = "ARSOHFWPVTG";
const PROPS: &str = "nbckleui*";

fn person_of(ch: char) -> Option<Trader> {
    Some(match ch {
        'a' => Trader::Keeper,
        'r' => Trader::Diggers,
        's' => Trader::Smith,
        'o' => Trader::Outfitter,
        'h' => Trader::Bonesetter,
        'f' => Trader::Fence,
        'w' => Trader::Witch,
        'p' => Trader::Hiring,
        'v' => Trader::Patron,
        'g' => Trader::Keepers,
        'd' => Trader::Collector,
        'j' => Trader::Goldsmith,
        _ => return None,
    })
}

fn building_of(ch: char) -> Option<Building> {
    Some(match ch {
        'A' => Building::Alehouse,
        'R' => Building::RumourTable,
        'S' => Building::Smithy,
        'O' => Building::OutfitterStall,
        'H' => Building::HealerTent,
        'F' => Building::FenceWagon,
        'W' => Building::WitchHut,
        'P' => Building::HiringPost,
        'V' => Building::RedTent,
        'T' => Building::PlayerTent,
        'G' => Building::GreyTent,
        _ => return None,
    })
}

fn prop_of(ch: char) -> Option<Prop> {
    Some(match ch {
        'n' => Prop::Anvil,
        'b' => Prop::Barrel,
        'c' => Prop::Crates,
        'k' => Prop::Sacks,
        'l' => Prop::Lantern,
        'e' => Prop::Bench,
        'u' => Prop::Well,
        'i' => Prop::HitchingPost,
        '*' => Prop::Campfire,
        _ => return None,
    })
}

/// The story reserves this plot at generation, but the tent and its
/// furniture appear together only after the Sealkeepers arrive.
pub(crate) fn keepers_tile(x: i32, y: i32) -> bool {
    data()
        .camp
        .plot(x, y)
        .is_some_and(|p| p.site == crate::settlement::Site::Keepers)
}

impl CampData {
    /// Checks the file against itself and against the text.
    pub fn check(&self, file: &str, items: &[crate::data::ItemDef]) -> Result<(), String> {
        // The item rows are passed in: the game's data is still loading.
        let wears = |kind: ItemKind| items[kind as usize].wears;
        let bad = |what: String| Err(format!("data/{file}: {what}"));
        self.hired.check(file)?;
        let width = self.map.first().map_or(0, |r| r.chars().count());
        if width < 8 || self.map.len() < 8 {
            return bad("the map is too small".into());
        }
        let count = |ch: char| {
            self.map
                .iter()
                .map(|r| r.chars().filter(|c| *c == ch).count())
                .sum::<usize>()
        };
        for (y, row) in self.map.iter().enumerate() {
            if row.chars().count() != width {
                return bad(format!("map row {} is not {width} wide", y + 1));
            }
            for ch in row.chars() {
                let known = ".,#>@x+12345=?!~%".contains(ch)
                    || PEOPLE.contains(ch)
                    || BUILDINGS.contains(ch)
                    || PROPS.contains(ch);
                if !known {
                    return bad(format!("map row {}: '{ch}' is not in the legend", y + 1));
                }
            }
        }
        for ch in PEOPLE.chars().chain(BUILDINGS.chars()).chain(">@x".chars()) {
            if count(ch) != 1 {
                return bad(format!("the map needs exactly one '{ch}'"));
            }
        }
        if self.tutorial_silver == 0 || self.tutorial_silver > u32::MAX / 10 {
            return bad("invalid tutorial fee".into());
        }
        if self.varashi_defence < 1 {
            return bad("invalid fighter defence".into());
        }
        if self.hail_interval < 2 {
            return bad("hail_interval needs at least two turns".into());
        }
        if !self.burglars.valid(&self.hired) {
            return bad("invalid burglar prices or stock".into());
        }
        if self.traders.len() != Trader::ALL.len()
            || self
                .traders
                .iter()
                .zip(Trader::ALL)
                .any(|(row, id)| row.id != id)
        {
            return bad("traders must list everyone in order".into());
        }
        for row in &self.traders {
            let Some(person) = text().person(&row.person) else {
                return bad(format!(
                    "{:?}: nobody called \"{}\" in data/text/camp.ron",
                    row.id, row.person
                ));
            };
            if row.id != Trader::Patron && !crate::conversations::has_visit(&person.id) {
                return bad(format!("{} has no conversation", person.id));
            }
            if row.id.specialist() {
                if row.buys.is_empty()
                    || row.avoids.is_empty()
                    || person.specialty.is_empty()
                    || person.refusal.is_empty()
                    || !person.appraisal.contains("{percent}")
                {
                    return bad(format!("{:?}: missing tastes or lines", row.id));
                }
                for kind in &row.avoids {
                    if row.buys.contains(kind)
                        || !self
                            .traders
                            .iter()
                            .any(|other| other.id.specialist() && other.buys.contains(kind))
                    {
                        return bad(format!("{:?}: another buyer must take {kind:?}", row.id));
                    }
                }
                if self.stock.iter().any(|s| row.buys.contains(&s.item)) {
                    return bad(format!("{:?}: cannot buy shop stock at a premium", row.id));
                }
            }
        }
        if self.specialist_pays - self.buying.fumble <= self.fence.most
            || self.specialist_pays + self.buying.most > 100
        {
            return bad("specialist rates must beat the fence without exceeding full value".into());
        }
        if self.stages.iter().map(|s| s.0).collect::<Vec<_>>()
            != [Stage::Camp, Stage::Palisade, Stage::Town]
            || self.stages[0].1 != 0
            || self.stages.windows(2).any(|w| w[0].1 >= w[1].1)
        {
            return bad("stages must be camp, palisade and town, each dearer than the last".into());
        }
        for (i, row) in self.stock.iter().enumerate() {
            // The keepers sell at the list price and do not haggle.
            let sells =
                row.trader.haggles() || matches!(row.trader, Trader::Keepers | Trader::Alewife);
            if !sells || row.trader == Trader::Fence || row.trader.specialist() {
                return bad(format!(
                    "stock row {}: {:?} sells nothing",
                    i + 1,
                    row.trader
                ));
            }
            if row.metal.is_some() != wears(row.item) {
                return bad(format!(
                    "stock row {}: {:?} {} a metal",
                    i + 1,
                    row.item,
                    if wears(row.item) {
                        "needs"
                    } else {
                        "cannot have"
                    }
                ));
            }
        }
        let ids = |have: Vec<u8>, n: usize, what: &str| {
            if have == (0..n as u8).collect::<Vec<_>>() {
                Ok(())
            } else {
                bad(format!("{what} must have each row once, in order"))
            }
        };
        ids(
            self.healing.iter().map(|r| r.id as u8).collect(),
            4,
            "healing",
        )?;
        ids(
            self.lodging.iter().map(|r| r.id as u8).collect(),
            3,
            "lodging",
        )?;
        ids(
            self.fare.iter().map(|r| r.id as u8).collect(),
            Fare::EmptySkin as usize + 1,
            "fare",
        )?;
        if self.fare.iter().any(|r| {
            r.dread < 0 || (r.tenths == 0) != matches!(r.id, Fare::Water | Fare::EmptySkin)
        }) || !(1..light::DAY_TURNS).contains(&self.drinking_turns)
        {
            return bad("check the keeper's prices and time at the dice table".into());
        }
        ids(
            self.revels.iter().map(|r| r.id as u8).collect(),
            4,
            "revels",
        )?;
        ids(
            self.rumours.iter().map(|r| r.id as u8).collect(),
            4,
            "rumours",
        )?;
        if self.healing.iter().any(|r| r.price < 1 || r.nights < 1)
            || self.revels.iter().any(|r| r.least < 1)
            || self.rumours.iter().any(|r| r.price < 1 || r.truth > 20)
            || self.cleansing < 1
            || self.silver_per_point < 1
            || self.trail_turns < 1
        {
            return bad("a price below 1, or odds above twenty in twenty".into());
        }
        if self.fence.least > self.fence.pays || self.fence.pays > self.fence.most {
            return bad("the fence's least, usual and most must rise".into());
        }
        Ok(())
    }
}

// ---- what the world remembers of the camp -------------------------------

/// Something the old diggers said about a mound.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rumour {
    pub text: String,
    /// The mound it is about, by its place in the world's list.
    pub mound: usize,
    pub tier: RumourTier,
    /// The day it was bought.
    pub day: u32,
    /// Whether it is so. The journal never says.
    pub(crate) truth: bool,
    /// What it is about.
    pub topic: crate::rumour::Topic,
    /// Whether whoever told it believed it, where the looter could
    /// tell.
    pub believed: Option<bool>,
}

impl Rumour {
    /// Something the whole camp saw, and so is true.
    pub(crate) fn known(text: String, mound: usize, tier: RumourTier, day: u32) -> Self {
        Self {
            text,
            mound,
            tier,
            day,
            truth: true,
            topic: crate::rumour::Topic::Mound,
            believed: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampState {
    /// The level the camp is on, once it is built.
    pub level: Option<usize>,
    /// Where the trail comes into camp, and where it meets the field.
    pub(crate) gate: Option<GridPos>,
    pub(crate) trailhead: Option<GridPos>,
    /// Silver left with the fence, in tenths.
    pub banked: u32,
    /// Silver the fence and the roadside buyers have paid to all looters.
    pub fenced: u32,
    /// Development points not yet spent.
    pub points: u32,
    /// Silver spent on entertainment toward the next point.
    pub fun: u32,
    /// Times the looter has come into camp.
    pub visit: u32,
    /// How the haggling went with each trader this visit, in percent.
    pub(crate) haggled: Vec<(Trader, i32)>,
    /// How many of each kind the fence has taken this visit.
    pub(crate) sold: Vec<(ItemKind, u32)>,
    pub(crate) raised_skill: bool,
    pub(crate) raised_attribute: bool,
    /// Skills with a lesson learned in the field.
    pub lessons: Vec<Skill>,
    /// Owed to the keeper, in silver, and for how many visits.
    pub debt: u32,
    pub(crate) debt_visits: u32,
    pub rumours: Vec<Rumour>,
    /// The diggers owe a word for nothing.
    pub free_word: bool,
    /// The camp was feasted since the last visit: hired help is cheaper.
    pub feast: bool,
    /// The camp tells this looter's story.
    pub legend: bool,
    /// The turn until which last night's drink is still felt.
    pub sore_until: u64,
    /// Rumours the old diggers have told this visit.
    pub told: u32,
    /// Looters of this camp who gave the barrows up and stayed.
    pub retired: Vec<crate::legacy::Retired>,
    /// What each trader makes of the camp's looters: steps, and the
    /// business done toward the next, in tenths of silver.
    pub(crate) standing: Vec<(Trader, i32, u32)>,
    /// How many of each row of stock were bought this visit.
    pub(crate) bought: Vec<(u16, u32)>,
    /// The rows of stock that are dear and cheap this visit.
    pub dear: Option<u16>,
    pub cheap: Option<u16>,
}

/// What the traders took this visit and still have out: who, what, and
/// what was paid. It is not part of the saved world, and two worlds are
/// the same world whatever lies on it.
#[derive(Debug, Clone, Default)]
pub struct Table(pub(crate) Vec<(Trader, ItemId, u32)>);

impl PartialEq for Table {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Table {}

/// A line of a trader's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub label: String,
    /// In tenths of silver; `None` where there is nothing to pay.
    pub price: Option<u32>,
    pub deal: Deal,
    /// Whether it can be taken now.
    pub live: bool,
    /// Why not, or what it does.
    pub note: String,
}

/// Silver from tenths, as text: "12" or "12.5".
pub fn silver(tenths: u32) -> String {
    if tenths.is_multiple_of(10) {
        format!("{}", tenths / 10)
    } else {
        format!("{}.{}", tenths / 10, tenths % 10)
    }
}

/// Rounds tenths to whole silver, never less than one.
pub(crate) fn whole(tenths: u32) -> u32 {
    (((tenths + 5) / 10).max(1)) * 10
}

/// One thing of worth lying in the field, as [`World::loot_pieces`]
/// counts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LootPiece {
    pub at: GridPos,
    /// What the fence would usually pay, in tenths of a silver piece.
    /// Coin counts at its face.
    pub paid: u32,
    /// The cells of a pack it takes.
    pub cells: u32,
    /// In tenths of a stone.
    pub weight: u32,
    pub coin: bool,
}

impl World {
    // ---- the place -------------------------------------------------------

    /// The camp's own level, if the world has a camp.
    pub fn camp(&self) -> &CampState {
        &self.camp
    }

    pub fn at_camp(&self) -> bool {
        // Out in the country the looter is only set down by the gate.
        self.camp.level == Some(self.player().pos.level) && self.abroad().is_none()
    }

    /// Whether a level lies under the sky: the field, and the camp.
    pub fn is_open_sky(&self, level: usize) -> bool {
        level == 0 || self.camp.level == Some(level)
    }

    pub fn camp_stage(&self) -> Stage {
        // After the last of the line, the camp is a town.
        if self.after_is(crate::after::After::LastOfTheLine) {
            return Stage::Town;
        }
        data()
            .camp
            .stages
            .iter()
            .rev()
            .find(|(_, at)| self.camp.fenced >= *at)
            .map_or(Stage::Camp, |(s, _)| *s)
    }

    /// Stands the palisade round the camp once the camp has grown to
    /// one. Safe to call again: a stake already standing is left.
    pub(crate) fn raise_palisade(&mut self) {
        let Some(level) = self.camp.level else {
            return;
        };
        if self.camp_stage() < Stage::Palisade
            && self.settlement.palisade.is_none()
            && self.settlement.inherited == 0
        {
            return;
        }
        let rows = &data().camp.map;
        let cell = |x: i32, y: i32| -> char {
            if x < 0 || y < 0 {
                return ' ';
            }
            rows.get(y as usize)
                .and_then(|r| r.chars().nth(x as usize))
                .unwrap_or(' ')
        };
        let (w, h) = (rows[0].chars().count() as i32, rows.len() as i32);
        for y in 0..h {
            for x in 0..w {
                if cell(x, y) != '#' {
                    continue;
                }
                let pos = GridPos::new(level, x, y);
                let stands = self.levels[level].cell(x, y).is_some_and(|c| {
                    c.structures.iter().any(|s| {
                        matches!(
                            self.structure(*s).kind,
                            StructureKind::Prop(
                                Prop::PalisadeH | Prop::PalisadeV | Prop::PalisadeCorner
                            )
                        )
                    })
                });
                if stands {
                    continue;
                }
                let across = cell(x - 1, y) == '#' || cell(x + 1, y) == '#';
                let down = cell(x, y - 1) == '#' || cell(x, y + 1) == '#';
                self.spawn_structure(
                    StructureKind::Prop(match (across, down) {
                        (true, true) => Prop::PalisadeCorner,
                        (false, true) => Prop::PalisadeV,
                        _ => Prop::PalisadeH,
                    }),
                    pos,
                );
            }
        }
    }

    /// Lays the camp out as one more level, and plants the signpost on
    /// the field where the trail meets it.
    pub fn build_camp(&mut self, trailhead: GridPos) {
        if self.camp.level.is_none() {
            self.build_camp_without_post(trailhead);
            self.spawn_structure(StructureKind::Signpost, trailhead);
        }
    }

    /// The camp of a hexagon of the open country, where no trail leads.
    pub(crate) fn build_camp_without_post(&mut self, trailhead: GridPos) {
        let rows = &data().camp.map;
        let (w, h) = (rows[0].chars().count() as i32, rows.len() as i32);
        let level = self.levels.len();
        self.levels.push(Level::new(w, h));
        self.alarm_x100.push(0);
        self.camp.level = Some(level);
        self.populate_camp(level);
        self.camp.trailhead = Some(trailhead);
    }

    fn populate_camp(&mut self, level: usize) {
        let rows = &data().camp.map;
        let (w, h) = (rows[0].len() as i32, rows.len() as i32);
        let cell = |x: i32, y: i32| -> char {
            if x < 0 || y < 0 {
                return ' ';
            }
            rows.get(y as usize)
                .and_then(|r| r.chars().nth(x as usize))
                .unwrap_or(' ')
        };
        for y in 0..h {
            for x in 0..w {
                let ch = cell(x, y);
                let pos = GridPos::new(level, x, y);
                let tile = if ch == ',' {
                    Tile::Path
                } else {
                    Tile::Grass {
                        variant: ((x * 7 + y * 13) % 4) as u8,
                    }
                };
                self.levels[level].set_tile(x, y, tile);
                let kind = if ch == '#' || keepers_tile(x, y) {
                    // The fence comes when the camp has earned it, the
                    // keepers' tent when they come.
                    None
                } else if "+12345=?!~%".contains(ch) {
                    Some(StructureKind::BuildingPart)
                } else if ch == '>' {
                    Some(StructureKind::Signpost)
                } else if ch == 'x' {
                    Some(StructureKind::Chest)
                } else {
                    person_of(ch)
                        .map(StructureKind::CampFolk)
                        .or(building_of(ch).map(StructureKind::Building))
                        .or(prop_of(ch).map(StructureKind::Prop))
                };
                if let Some(kind) = kind {
                    self.spawn_structure(kind, pos);
                }
                if ch == '>' {
                    // The looter arrives on the path beside the post.
                    self.camp.gate = Some(GridPos::new(level, x - 1, y));
                }
                if ch == '@' {
                    self.camp.gate.get_or_insert(pos);
                    self.camp_bed = Some(pos);
                }
            }
        }
        // A camp the looters before this one built up keeps its fence.
        self.raise_palisade();
    }

    /// Upgrade one active world or one shelved field. Keep IDs outside
    /// the camp unchanged, including any graves belonging to earlier lives.
    pub(crate) fn expand_camp(&mut self) -> Result<(), String> {
        let Some(level) = self.camp.level else {
            return Ok(());
        };
        let old_gate = self.camp.gate;
        let old_bed = self.camp_bed;
        let rows = &data().camp.map;
        let (w, h) = (rows[0].len() as i32, rows.len() as i32);
        *self.levels.get_mut(level).ok_or("missing camp")? = Level::new(w, h);
        let mut chest = None;
        let mut extras = Vec::new();
        for (i, s) in self.structures.iter_mut().enumerate() {
            if s.pos.level != level {
                continue;
            }
            match s.kind {
                StructureKind::Chest => chest = Some((i, s.clone())),
                StructureKind::CampFolk(_)
                | StructureKind::Building(_)
                | StructureKind::BuildingPart
                | StructureKind::Prop(_)
                | StructureKind::OldHand(_)
                | StructureKind::Signpost => {}
                _ => {
                    if !s.gone {
                        extras.push(i)
                    }
                    continue;
                }
            }
            s.gone = true;
            s.kind = StructureKind::BuildingPart;
        }
        let start = self.structures.len();
        self.populate_camp(level);
        if let Some((old, mut stash)) = chest {
            let i = (start..self.structures.len())
                .find(|&i| self.structures[i].kind == StructureKind::Chest)
                .ok_or("missing tent chest")?;
            stash.pos = self.structures[i].pos;
            let tile = self.levels[level]
                .cell_mut(stash.pos.x, stash.pos.y)
                .ok_or("missing tent floor")?;
            tile.structures.retain(|id| id.0 as usize != i);
            tile.structures.push(StructureId(old as u32));
            self.structures[old] = stash;
            self.structures[i].gone = true;
            self.structures[i].kind = StructureKind::BuildingPart;
        }
        self.settlement.inherited = self.camp_stage() as u8;
        self.settlement.reported = self.work_status();
        let bed = self.camp_bed.ok_or("missing bed")?;
        let gate = self.camp.gate.ok_or("missing gate")?;
        let remap = |p: GridPos| {
            if Some(p) == old_gate {
                return gate;
            }
            if Some(p) == old_bed {
                return bed;
            }
            let base = old_bed.unwrap_or(p);
            bed.offset(p.x - base.x, p.y - base.y)
        };
        let clear = |world: &World, at: GridPos, person: bool| {
            (0..w.max(h))
                .flat_map(|r| {
                    (-r..=r).flat_map(move |dy| {
                        (-r..=r)
                            .filter(move |dx| dx.abs().max(dy.abs()) == r)
                            .map(move |dx| at.offset(dx, dy))
                    })
                })
                .find(|&p| {
                    world.is_passable(p)
                        && !world.reserved_entrance(p)
                        && (!person || world.actor_at(p).is_none())
                })
                .unwrap_or(gate)
        };
        for i in extras {
            let p = clear(self, remap(self.structures[i].pos), true);
            self.structures[i].pos = p;
            self.levels[level]
                .cell_mut(p.x, p.y)
                .unwrap()
                .structures
                .push(StructureId(i as u32));
        }
        self.seat_old_hands();
        for i in 0..self.actors.len() {
            let at = self.actors[i].pos;
            if at.level != level {
                continue;
            }
            let target = remap(at);
            self.actors[i].pos = if i == 0 && (target == bed || target == gate) {
                target
            } else {
                clear(self, target, true)
            };
        }
        for i in 0..self.items.len() {
            if let ItemLocation::Ground(p) = self.items[i].location {
                if p.level == level {
                    let at = if Some(p) == old_bed {
                        bed
                    } else {
                        clear(self, remap(p), false)
                    };
                    self.reattach(ItemId(i as u32), ItemLocation::Ground(at), None);
                }
            }
        }
        for m in &mut self.marks {
            if m.pos.level == level {
                m.pos = remap(m.pos)
            }
        }
        if self.at_camp() {
            self.travel = None;
            self.task = None;
            self.pending = None
        }
        self.pitch_keepers_tent();
        self.refresh_sight();
        Ok(())
    }

    /// Puts a new looter in camp at dawn with their purse.
    pub fn start_at_camp(&mut self, silver: u32) {
        let Some(bed) = self.camp_bed else {
            return;
        };
        self.player_mut().pos = bed;
        self.earn(silver * 10, &mut Vec::new());
        self.camp.visit = 1;
        if self.region.is_some() {
            self.guests.tutorial = crate::tutorial::Tutorial::Offer;
        }
        self.refresh_sight();
    }

    pub fn person_in_reach(&self, trader: Trader) -> bool {
        if trader.of_village() {
            return self.village_trader(trader);
        }
        let here = self.player().pos;
        if (-1..=1).any(|dy| {
            (-1..=1).any(|dx| {
                let p = here.offset(dx, dy);
                self.table_service(p) == Some(trader) && self.camp_edge(here, p)
            })
        }) {
            return true;
        }
        self.structures().any(|(_, s)| {
            // One who sits with the old diggers speaks at their table.
            let theirs = s.kind == StructureKind::CampFolk(trader)
                || (trader == Trader::Diggers && matches!(s.kind, StructureKind::OldHand(_)));
            theirs && s.pos.is_adjacent(here) && self.camp_edge(here, s.pos) && !s.gone
        })
    }

    // ---- silver ----------------------------------------------------------

    pub(crate) fn carried_coins(&self) -> Vec<ItemId> {
        self.carried_items()
            .into_iter()
            .filter(|i| self.item(*i).kind == ItemKind::Coins)
            .collect()
    }

    /// Coin carried, in tenths of silver.
    pub fn purse(&self) -> u32 {
        self.carried_coins()
            .into_iter()
            .map(|i| self.item(i).value())
            .sum()
    }

    /// Coin carried and silver with the fence, in tenths. His chit is no
    /// money in the village.
    pub fn funds(&self) -> u32 {
        if self.in_village() {
            return self.purse();
        }
        self.purse() + self.camp.banked
    }

    /// Hands the looter something: into what they carry if it fits, at
    /// their feet if not.
    pub(crate) fn hand(&mut self, find: Find, events: &mut Vec<Event>) -> Option<ItemId> {
        let here = self.player().pos;
        let id = self.put(find, ItemLocation::Ground(here))?;
        // Trade proceeds and change are already ours, even if the pack is full.
        if !self.at_camp() && self.item(id).kind == ItemKind::Coins {
            self.silver.counted.insert(id.0, self.item(id).count);
        }
        let name = self.item(id).display_name();
        let fits = self
            .carried_storages()
            .into_iter()
            .any(|c| self.move_to_container(id, c, None));
        if !fits {
            events.push(Event::Message(format!(
                "The {name} does not fit in what you carry. It lies at your feet."
            )));
        }
        Some(id)
    }

    /// Pays the looter in coin: crowns for the hundreds, silver, and
    /// copper for the tenths.
    pub(crate) fn earn(&mut self, tenths: u32, events: &mut Vec<Event>) {
        let coin = |make: Make| data().materials.coins[make as usize].1;
        let mut left = tenths;
        let mut purses = Vec::new();
        if left >= 100 * coin(Make::Silver) {
            purses.push((Make::Gold, left / coin(Make::Gold)));
            left %= coin(Make::Gold);
        }
        purses.push((Make::Silver, left / coin(Make::Silver)));
        left %= coin(Make::Silver);
        purses.push((Make::Copper, left / coin(Make::Copper)));
        for (make, mut count) in purses {
            while count > 0 {
                let n = count.min(ItemKind::Coins.stack_limit());
                count -= n;
                let find = Find {
                    make: Some(make),
                    count: n,
                    ..Find::plain(ItemKind::Coins)
                };
                self.hand(find, events);
            }
        }
    }

    /// Takes payment: from the purse first, smallest coin first, then
    /// from what the fence holds. Change comes back in coin. False, and
    /// nothing taken, if there is not enough.
    pub(crate) fn pay(&mut self, tenths: u32, events: &mut Vec<Event>) -> bool {
        if tenths > self.funds() {
            return false;
        }
        let mut coins = self.carried_coins();
        coins.sort_by_key(|i| self.item(*i).value() / self.item(*i).count.max(1));
        let mut owed = tenths;
        for id in coins {
            if owed == 0 {
                break;
            }
            let (count, total) = (self.item(id).count.max(1), self.item(id).value());
            let each = total / count;
            let take = owed.div_ceil(each).min(count);
            if take == count {
                self.destroy_item(id);
            } else {
                self.items[id.0 as usize].count -= take;
                if let Some(n) = self.silver.counted.get_mut(&id.0) {
                    *n = n.saturating_sub(take);
                }
            }
            let paid = take * each;
            if paid >= owed {
                let change = paid - owed;
                owed = 0;
                if change > 0 {
                    self.earn(change, events);
                }
            } else {
                owed -= paid;
            }
        }
        self.camp.banked -= owed;
        true
    }

    // ---- the trail -------------------------------------------------------

    /// Lets a stretch of time go by with the looter out of the field:
    /// nothing there takes its turns, and takes them all at once later.
    pub(crate) fn skip(&mut self, turns: u64, events: &mut Vec<Event>) {
        // The day the skip begins on is the one the larder counts from.
        self.provisions_turn(events);
        self.start_recovery();
        let before = self.turn();
        self.player_mut().next_time += turns * schedule::TURN;
        self.time = self.player().next_time;
        self.recover_wounds(events);
        let now = self.time;
        for actor in self.actors.iter_mut().skip(1) {
            actor.next_time = actor.next_time.max(now);
        }
        // The field forgets the noise.
        let settled = (turns / 100) as u32 * 100;
        for alarm in &mut self.alarm_x100 {
            *alarm = alarm.saturating_sub(settled);
        }
        let whole = light::DAY_TURNS + light::NIGHT_TURNS;
        let dawns = ((before + turns) / whole - before / whole) as u32;
        let elapsed = turns.min(u32::MAX as u64) as u32;
        self.suffer(elapsed, dawns, events);
        // Thick Blood may have dressed a wound early in the journey.
        self.recover_wounds(events);
        self.sorcery_turn(events);
        self.arcane_turn(events);
        self.necro_turn(events);
        self.blood_turn(elapsed, events);
        self.liquid_turn(events);
        self.provisions_turn(events);
        self.finish_work((before / whole) as u32);
    }

    /// Turns until the next dawn.
    fn until_dawn(&self) -> u64 {
        let whole = light::DAY_TURNS + light::NIGHT_TURNS;
        whole - light::turn_of_day(self.turn())
    }

    /// Sleeps through to a dawn, `nights` dawns from now.
    pub(crate) fn sleep(&mut self, nights: u32, events: &mut Vec<Event>) {
        for light in self.lit_carried() {
            self.items[light.0 as usize].lit = false;
        }
        let whole = light::DAY_TURNS + light::NIGHT_TURNS;
        let turns = self.until_dawn() + whole * (nights.max(1) as u64 - 1);
        self.skip(turns, events);
        self.asleep_until = 0;
        self.later_slept(events);
        // What a wight took comes back with a night's sleep.
        self.player_mut().health.drained = 0;
        self.player_mut().health.chilled = 0;
    }

    pub(crate) fn is_home_bed(&self, id: crate::entity::StructureId) -> bool {
        let bed = self.structure(id);
        self.at_camp()
            && !bed.gone
            && bed.kind == StructureKind::Building(Building::PlayerTent)
            && self.camp_tile(bed.pos) == Some('T')
            && self.beside(bed.pos)
    }

    pub(crate) fn bedroll_page(
        &self,
        id: crate::entity::StructureId,
    ) -> Option<crate::dialogue::Dialogue> {
        use crate::dialogue::{Dialogue, Next, Portrait, Reply};
        if !self.is_home_bed(id) {
            return None;
        }
        let t = &text().camp.bedroll;
        let bleeding = self.player().health.is_bleeding();
        let sleep = crate::Action::Interact(
            crate::InteractionTarget::Structure(id),
            crate::Interaction::SleepHome,
        );
        Some(Dialogue {
            name: self.player().name.clone(),
            place: Building::PlayerTent.name().to_string(),
            portrait: Portrait::Looter(self.background()),
            line: t[if bleeding { 2 } else { 1 }].clone(),
            replies: vec![
                Reply {
                    words: t[0].clone(),
                    next: if bleeding {
                        Next::Unavailable
                    } else {
                        Next::Act(sleep)
                    },
                    check: None,
                },
                Reply {
                    words: t[3].clone(),
                    next: Next::Leave,
                    check: None,
                },
            ],
            detail: String::new(),
        })
    }

    pub(crate) fn sleep_home(
        &mut self,
        id: crate::entity::StructureId,
        events: &mut Vec<Event>,
    ) -> u32 {
        let t = &text().camp.bedroll;
        if !self.is_home_bed(id) || self.player().health.is_down() {
            events.push(Event::Blocked);
        } else if self.player().health.is_bleeding() {
            events.push(Event::Message(t[2].clone()));
        } else {
            self.enjoy_lodging(Lodging::Bed);
            self.sleep(1, events);
            if self.death().is_none() {
                self.player_mut().stamina = self.player().stamina_max();
                events.push(Event::Message(t[4].clone()));
            }
        }
        // sleep advances the clock all the way to dawn itself.
        0
    }

    pub(crate) fn lit_carried(&self) -> Vec<ItemId> {
        self.carried_items()
            .into_iter()
            .filter(|i| self.item(*i).lit)
            .collect()
    }

    pub(crate) fn put_out_lights(&mut self) {
        self.task = None;
        for light in self.lit_carried() {
            self.items[light.0 as usize].lit = false;
        }
    }

    /// Why the looter cannot take to the road, if they cannot.
    pub fn cannot_walk(&self) -> Option<String> {
        if self.fight_on {
            Some("Not with something at your heels.".into())
        } else if self.burden() >= crate::carry::Burden::Pinned {
            Some("You cannot move under this load, let alone walk the trail.".into())
        } else {
            None
        }
    }

    /// Walks the whole trail between the field and the camp at once. The
    /// player goes by the map, a hexagon at a time (`country.rs`).
    pub(crate) fn travel(&mut self, events: &mut Vec<Event>) -> u32 {
        let (Some(gate), Some(trailhead)) = (self.camp.gate, self.camp.trailhead) else {
            return 0;
        };
        if let Some(why) = self.cannot_walk() {
            events.push(Event::Message(why));
            return 0;
        }
        if let Some(topic) = self.goods_question() {
            events.push(Event::Dialogue(topic));
            return 0;
        }
        let to_camp = !self.at_camp();
        let mut turns = self.trail_turns();
        self.put_out_lights();
        self.player_mut().pos = if to_camp { gate } else { trailhead };
        self.set_on_trail(true);
        self.trail_trouble(&mut turns, events);
        self.skip(turns, events);
        self.set_on_trail(false);
        if self.over.is_some() {
            return 0;
        }
        if to_camp {
            self.arrive_at_camp(turns, events);
        } else {
            self.arrive_in_field(turns, events);
        }
        0
    }

    fn arrival(&self, turns: u64, scene: &str) -> String {
        text()
            .camp
            .trail
            .arrival
            .replace("{period}", crate::road::time_of_day(self.turn()))
            .replace("{duration}", &crate::road::duration(turns))
            .replace("{scene}", scene)
    }

    /// Home from a field: what was brought, what was owed, and what went
    /// on meanwhile.
    pub(crate) fn arrive_at_camp(&mut self, turns: u64, events: &mut Vec<Event>) {
        self.end_pact_in_camp(events);
        self.magic.arcane.shield = 0;
        let voices = self.company_voices();
        self.camp.visit += 1;
        self.dealings.street.clear();
        self.camp.haggled.clear();
        self.camp.sold.clear();
        self.camp.told = 0;
        self.camp.bought.clear();
        self.kept.0.clear();
        self.lore_home();
        self.camp.raised_skill = false;
        self.camp.raised_attribute = false;
        if self.camp.debt > 0 {
            self.camp.debt_visits += 1;
        }
        let lines = &text().camp.arrival;
        let line = &lines[self.play_rng.below_incl(lines.len() as u32 - 1) as usize];
        events.push(Event::Message(self.arrival(turns, line)));
        self.hired_travel(true, &voices, events);
        self.restock(events);
        self.camp_stirs(events);
        events.push(Event::Travelled { to_camp: true });
        self.refresh_sight();
    }

    /// The line on coming among the mounds.
    pub(crate) fn field_arrival(&self, turns: u64) -> String {
        let trail = &text().camp.trail;
        let scene = if light::daylight_left(self.turn()) > 0 {
            &trail.daylight
        } else {
            &trail.dark
        };
        self.arrival(turns, scene)
    }

    /// Out from the camp to the field in hand.
    pub(crate) fn arrive_in_field(&mut self, turns: u64, events: &mut Vec<Event>) {
        self.camp.feast = false;
        events.push(Event::Message(self.field_arrival(turns)));
        self.hired_travel(false, &[], events);
        self.plan_raids(events);
        self.start_expeditions(events);
        self.bogwalkers_turn();
        events.push(Event::Travelled { to_camp: false });
        self.refresh_sight();
    }

    // ---- haggling --------------------------------------------------------

    /// Greets a trader: their line, and the one roll of Bargain that
    /// sets their prices for this visit.
    pub(crate) fn talk(&mut self, trader: Trader, events: &mut Vec<Event>) -> u32 {
        if trader.of_village() {
            self.village_morning();
        }
        let person = trader.person();
        // They have a different word for one who carries the marks.
        let lines = if self.sorcerer_marks() >= 1 && !person.marked.is_empty() {
            &person.marked
        } else {
            &person.greetings
        };
        // The buyer speaks as the story stands.
        let line = if trader == Trader::Patron && self.tells_story() {
            self.patron_greeting()
        } else if trader == Trader::Keepers {
            self.keepers_greeting()
        } else if let Some(line) = self.village_greets(trader) {
            line.to_string()
        } else {
            lines[self.play_rng.below_incl(lines.len() as u32 - 1) as usize].clone()
        };
        let name = if trader == Trader::Patron {
            self.patron_name()
        } else {
            person.name.clone()
        };
        events.push(Event::Message(format!("{name}: \"{line}\"")));
        let standing = self.esteem(trader);
        if standing >= 2 {
            events.push(Event::Message(format!(
                "{} makes room for you ahead of the others. You are known here.",
                capital(trader.name())
            )));
        } else if standing < 0 {
            events.push(Event::Message(format!(
                "{} looks past you for a while before looking at you.",
                capital(trader.name())
            )));
        }
        if trader.haggles() && !self.camp.haggled.iter().any(|(t, _)| *t == trader) {
            let character = self.player().character.clone();
            let mut modifiers = Vec::new();
            let hurt = self.player().health.penalty();
            if hurt > 0 {
                modifiers.push(Modifier::new(self.player().health.penalty_label(), -hurt));
            }
            let standing = self.esteem(trader);
            if standing != 0 {
                modifiers.push(Modifier::new(
                    if standing > 0 {
                        "a good customer"
                    } else {
                        "ill thought of here"
                    },
                    standing,
                ));
            }
            let result = check::check_against(
                &mut self.play_rng,
                &character,
                Skill::Bargain,
                trader.row().bargain,
                modifiers,
            );
            let d = &data().camp;
            let friend = self.fence_friend();
            let percent = if trader == Trader::Fence {
                if result.fumble {
                    d.fence.least + friend
                } else if !result.success {
                    d.fence.pays + friend - d.fence.step
                } else {
                    (d.fence.pays + friend + d.fence.step * result.degrees as i32)
                        .min(d.fence.most + friend)
                }
            } else {
                let discount = if result.fumble {
                    -d.buying.fumble
                } else if result.success {
                    (d.buying.step * result.degrees as i32).min(d.buying.most)
                } else {
                    0
                };
                if trader.specialist() {
                    d.specialist_pays + discount
                } else {
                    -discount
                }
            };
            self.camp.haggled.push((trader, percent));
            let held = result.success;
            events.push(Event::Check(result));
            events.push(Event::Message(if trader == Trader::Fence {
                format!("He will pay {percent} in the hundred this visit.")
            } else if trader.specialist() {
                text()
                    .camp
                    .specialist_rate
                    .replace("{name}", trader.name())
                    .replace("{percent}", &percent.to_string())
            } else if percent < 0 {
                format!("You talk the prices down by {} in the hundred.", -percent)
            } else if percent > 0 {
                format!("You talk yourself into paying {percent} in the hundred more.")
            } else if held {
                // A bare success: no ground lost, none won.
                "You hold your own, and no more: the prices stay where they are.".to_string()
            } else {
                "You get nowhere. The prices stay where they are.".to_string()
            }));
        }
        if trader == Trader::Patron {
            events.push(Event::Dialogue(crate::dialogue::Topic::Greeting(line)));
        } else {
            events.push(Event::Trade(trader));
            self.welcome(crate::conversations::Speaker::Trader(trader), line, events);
        }
        0
    }

    /// What Fence's friend adds to every rate the fence pays, in the
    /// hundred.
    pub fn fence_friend(&self) -> i32 {
        if self.perk(crate::perk::Perk::FencesFriend) {
            FENCE_FRIEND
        } else {
            0
        }
    }

    pub(crate) fn haggle(&self, trader: Trader) -> i32 {
        self.camp.haggled.iter().find(|(t, _)| *t == trader).map_or(
            if trader == Trader::Fence {
                data().camp.fence.pays + self.fence_friend()
            } else if trader.specialist() {
                data().camp.specialist_pays
            } else {
                0
            },
            |(_, p)| *p,
        )
    }

    // ---- prices ----------------------------------------------------------

    pub(crate) fn stock_find(row: &StockRow) -> Find {
        let mut find = Find::plain(row.item);
        if let Some(material) = row.metal {
            find.quality = Some(Quality {
                material,
                condition: Condition::Average,
            });
        }
        find
    }

    /// What a row of stock costs this looter today, in tenths.
    pub fn buy_price(&self, row: usize) -> Option<u32> {
        let stock = data().camp.stock.get(row)?;
        let list =
            Self::stock_find(stock).value() as u32 * 10 * self.trader_list(stock.trader) / 100;
        let percent = (100 + self.haggle(stock.trader)) as u32;
        // The marked pay more for the same thing.
        // After the quiet moor, everything is a little cheaper.
        let calm = if self.after_is(crate::after::After::QuietMoor) {
            crate::story::rules().after.quiet_prices
        } else {
            100
        };
        let price = list * percent / 100 * (100 + self.mark_surcharge()) / 100
            * (100 + self.scarcity(row)) as u32
            / 100
            * calm
            / 100;
        // Nobody there finds change for a looter the village shuns.
        let grudging =
            stock.trader.of_village() && self.village_regard() == crate::jobs::Regard::Shunned;
        Some(whole(if grudging {
            price.div_ceil(10) * 10
        } else {
            price
        }))
    }

    /// The item's worth with its stone named, in tenths.
    pub(crate) fn true_value(&self, id: ItemId) -> u32 {
        let mut item = self.item(id).clone();
        item.identified = true;
        item.value()
    }

    /// Everything of worth lying in the field, shut in something that
    /// stands there or still buried with the dead, with what the fence
    /// would usually pay for it, in tenths of a silver piece. Coin
    /// counts at its face. What the looter carries is left out.
    pub fn loot_lying(&self) -> Vec<(GridPos, u32)> {
        self.loot_pieces().iter().map(|p| (p.at, p.paid)).collect()
    }

    /// As [`World::loot_lying`], with what a pack would have to say
    /// about each piece: the cells it takes and what it weighs.
    pub fn loot_pieces(&self) -> Vec<LootPiece> {
        let pays = data().camp.fence.pays as u32;
        let piece = |at: GridPos, item: &crate::entity::Item| {
            let coin = item.kind == ItemKind::Coins;
            let value = item.value();
            let (w, h) = item.kind.grid_size();
            LootPiece {
                at,
                paid: if coin { value } else { value * pays / 100 },
                cells: w * h,
                weight: item.weight(),
                coin,
            }
        };
        let mut out = Vec::new();
        // Where each thing that holds something stands.
        let stands: std::collections::HashMap<crate::container::ContainerId, GridPos> = self
            .structures
            .iter()
            .filter_map(|s| s.container.map(|c| (c, s.pos)))
            .collect();
        for n in 0..self.items.len() {
            let id = ItemId(n as u32);
            let item = self.item(id);
            let at = match item.location {
                ItemLocation::Ground(pos) => Some(pos),
                ItemLocation::Container(c) => stands.get(&c).copied(),
                _ => None,
            };
            let Some(at) = at else {
                continue;
            };
            let mut named = item.clone();
            named.identified = true;
            out.push(piece(at, &named));
        }
        // What is still shut in with the dead is not made until a lid
        // comes off. It is rolled here on a stream of its own, as it
        // would be then: a fair measure, not a foretelling.
        for (n, s) in self.structures.iter().enumerate() {
            let Some(burial) = s.burial else {
                continue;
            };
            let mut rng = crate::rng::Rng::new(self.rng.clone().next_u64() ^ (n as u64) << 20);
            for find in self.goods_table_at(s.pos).roll(&mut rng, burial) {
                let mut item = crate::entity::Item::blank(find.kind);
                item.quality = find.quality;
                item.make = find.make;
                item.gem = find.gem;
                item.count = find.count;
                item.identified = true;
                if let Some(work) = find.work {
                    item.set_craft(work, 0);
                }
                out.push(piece(s.pos, &item));
            }
        }
        out.retain(|p| p.paid > 0);
        out
    }

    /// What makes this buyer turn away an otherwise saleable kind of loot.
    pub fn bid_refusal(&self, trader: Trader, id: ItemId) -> Option<&'static str> {
        if self.promised(id) && self.carried_items().contains(&id) {
            return Some(&crate::story::words().patron.not_sold);
        }
        if let Some(why) = self.blade_not_sold(id) {
            return Some(why);
        }
        if trader == Trader::Farrier && self.not_iron(id) {
            return Some(&crate::village::words().iron_only);
        }
        (trader.specialist()
            && trader.row().avoids.contains(&self.item(id).kind)
            && self.carried_items().contains(&id))
        .then(|| trader.person().refusal.as_str())
    }

    /// What a trader would pay for a carried item, in tenths, and why
    /// that much. `None` if they do not buy such things.
    pub fn bid(&self, trader: Trader, id: ItemId) -> Option<(u32, String)> {
        self.bid_after(trader, id, 0)
    }

    /// Include earlier lots of the same kind in a pending basket.
    pub(crate) fn bid_after(
        &self,
        trader: Trader,
        id: ItemId,
        earlier: u32,
    ) -> Option<(u32, String)> {
        let item = self.item(id);
        if item.kind == ItemKind::Coins || !self.carried_items().contains(&id) {
            return None;
        }
        // Nobody buys a pack with things still in it.
        if item
            .container
            .is_some_and(|c| !self.container(c).items().is_empty())
        {
            return None;
        }
        // The buyer's reserve, the keepers' stone and the Dungeon Blade are
        // never for sale.
        if self.promised(id)
            || self.blade_not_sold(id).is_some()
            || self.item(id).kind == ItemKind::SealStone
        {
            return None;
        }
        if trader.specialist() {
            if !trader.row().buys.contains(&item.kind) {
                return None;
            }
            let rate = self.haggle(trader) as u32;
            let mut why = trader
                .person()
                .appraisal
                .replace("{percent}", &rate.to_string());
            if !item.identified {
                why.push(' ');
                why.push_str(&text().camp.unknown_stone);
            }
            // Use only visible value. Round up to a whole silver so even a
            // copper ring or figurine earns a premium over the fence.
            return Some(((item.value() * rate).div_ceil(1000) * 10, why));
        }
        let d = &data().camp;
        let value = self.true_value(id);
        if d.game_buys
            .iter()
            .any(|(t, kinds)| *t == trader && kinds.contains(&item.kind))
        {
            return Some((whole(value), "full value".to_string()));
        }
        match trader {
            Trader::Fence => {
                let mut percent = self.haggle(Trader::Fence) as u32;
                let mut why = format!("{percent} in the hundred");
                if !item.identified {
                    percent = percent * d.fence.unidentified / 100;
                    why.push_str(", halved for a stone nobody has named");
                }
                let before = self
                    .camp
                    .sold
                    .iter()
                    .find(|(k, _)| *k == item.kind)
                    .map_or(0, |(_, n)| *n)
                    + earlier;
                let flood = (before * d.fence.flood_step).min(d.fence.flood_most);
                if flood > 0 {
                    why.push_str(&format!(", {flood} less for the {before} he already has"));
                }
                // Name your price: a piece worth a name is sold as one.
                let value = if item.notable && self.perk(crate::perk::Perk::NameYourPrice) {
                    why.push_str(", and half as much again for a piece with a name");
                    value * 3 / 2
                } else {
                    value
                };
                Some((whole(value * percent / 100 * (100 - flood) / 100), why))
            }
            Trader::Smith => {
                let gear = matches!(item.kind.category(), ItemCategory::Weapon)
                    || item.kind.armour().is_some();
                let sound = item
                    .quality
                    .is_none_or(|q| q.condition >= Condition::Average);
                (gear && sound).then(|| {
                    (
                        whole(value * d.smith.pays / 100),
                        format!("{} in the hundred for sound arms", d.smith.pays),
                    )
                })
            }
            Trader::Witch => d
                .witch_buys
                .contains(&item.kind)
                .then(|| (whole(value), "full value".to_string())),
            Trader::Farrier => self.iron_bid(id),
            // The veiled buyer wants what has not been read by anyone.
            Trader::Patron => (item.kind == ItemKind::Testament && !item.read).then(|| {
                (
                    whole(value),
                    "full value for a seal nobody has broken".to_string(),
                )
            }),
            _ => None,
        }
    }

    /// Why one of the camp's people will not deal with the looter as
    /// marked as they are, if they will not.
    pub fn mark_bar(&self, trader: Trader, deal: Deal) -> Option<String> {
        use crate::rite::Refuse;
        let name = trader.name();
        match self.mark_refusal() {
            Refuse::Nobody => None,
            Refuse::Hired => matches!(deal, Deal::Hire(_)).then(|| {
                "Nobody at the post will meet your eye. They have seen your breath not fog, and will not go under the earth with you.".to_string()
            }),
            Refuse::Most => (!matches!(trader, Trader::Fence | Trader::Witch)).then(|| {
                format!("The {name} looks for your shadow, does not find it, and will not deal with you. Only the fence and the witch still will.")
            }),
            Refuse::All if trader.of_village() => Some(crate::village::words().marked.clone()),
            Refuse::All => Some(format!(
                "The {name} will not look at you. The camp is closed to what you have become."
            )),
        }
    }

    /// What the smith asks to take a step of wear off, in tenths.
    /// Iron gone to rust that the smith would rather beat into spikes
    /// than mend: a rusted iron weapon, tool or piece of mail.
    pub fn fit_for_spikes(&self, id: ItemId) -> bool {
        let item = self.item(id);
        item.quality
            .is_some_and(|q| q.material == Material::Iron && q.condition == Condition::Rusted)
            && item.kind.category() != ItemCategory::Loot
    }

    pub fn repair_price(&self, id: ItemId) -> Option<u32> {
        let item = self.item(id);
        let q = item.quality?;
        let d = &data().camp.smith;
        let share = match q.condition {
            Condition::Pristine => return None,
            Condition::Good if self.camp_stage() < Stage::Town => return None,
            Condition::Good => d.pristine,
            _ => d.repair,
        };
        Some(whole(item.kind.def().price * 10 * share / 100))
    }

    /// What the bonesetter would treat, what it costs in tenths and how
    /// many nights it takes.
    pub fn healing_bill(&self) -> Option<(u32, u32, Vec<Treatment>)> {
        let d = &data().camp;
        let health = &self.player().health;
        let mut parts = Vec::new();
        if health.stabilised {
            parts.push(Treatment::Mortal);
        } else {
            for w in &health.wounds {
                parts.push(match w.severity {
                    Severity::Light => Treatment::Light,
                    Severity::Serious => Treatment::Serious,
                });
            }
        }
        if health.diseased || health.pool_lost > 0 {
            parts.push(Treatment::Disease);
        }
        if parts.is_empty() {
            return None;
        }
        let price: u32 = parts.iter().map(|t| d.healing[*t as usize].price).sum();
        let nights = parts
            .iter()
            .map(|t| d.healing[*t as usize].nights)
            .max()
            .unwrap_or(1);
        let healing = self.player().character.skill(Skill::Healing) as u32;
        let off = ((healing - 1) * d.heal_discount).min(d.heal_discount_most);
        Some((whole(price * 10 * (100 - off) / 100), nights, parts))
    }

    /// Points a step of a rating costs now, with any lesson counted.
    pub fn raise_cost(&self, rating: Rating) -> Option<u32> {
        let c = &self.player().character;
        match rating {
            Rating::Attribute(a) => c.attribute_raise_cost(a).map(|p| p as u32),
            Rating::Skill(s) => c.skill_raise_cost(s).map(|p| {
                let lesson = if self.camp.lessons.contains(&s) {
                    data().camp.lesson
                } else {
                    0
                };
                (p - lesson).max(1) as u32
            }),
        }
    }

    /// Both trainers spend the same points and use the same visit limit.
    pub(crate) fn advance_rating(&mut self, rating: Rating) -> (&'static str, u8) {
        let cost = self.raise_cost(rating).unwrap_or(0);
        self.camp.points -= cost;
        let c = &mut self.player_mut().character;
        let (what, now) = match rating {
            Rating::Skill(s) => {
                let r = c.skill(s) + 1;
                c.raise_skill(s);
                (s.name(), r)
            }
            Rating::Attribute(a) => {
                let r = c.attribute(a) + 1;
                c.raise_attribute(a);
                (a.name(), r)
            }
        };
        match rating {
            Rating::Skill(s) => {
                self.camp.raised_skill = true;
                self.camp.lessons.retain(|l| *l != s);
            }
            Rating::Attribute(_) => self.camp.raised_attribute = true,
        }
        (what, now)
    }

    // ---- the lists -------------------------------------------------------

    /// Only carried, empty vessels can take a refill. A player with several
    /// skins can save their fullest one for the road.
    pub(crate) fn vessel(&self, fare: Fare) -> Result<Option<ItemId>, &'static str> {
        let t = &text().camp;
        let (kind, empty, why) = match fare {
            Fare::RefillMug => (ItemKind::WoodenMug, true, &t.need_mug),
            Fare::Beer | Fare::Water => (ItemKind::Waterskin, true, &t.need_skin),
            Fare::EmptySkin => (ItemKind::Waterskin, false, &t.need_water),
            _ => return Ok(None),
        };
        self.carried_items()
            .into_iter()
            .filter(|&id| self.item(id).kind == kind && (self.item(id).fuel == 0) == empty)
            .min_by_key(|&id| self.item(id).fuel)
            .map(Some)
            .ok_or(why.as_str())
    }

    fn menu_offer(&self, row: &FareRow, barred: bool, funds: u32) -> Offer {
        let t = &text().camp.fare[&row.id];
        let reason = if let Err(why) = self.vessel(row.id) {
            Some(why)
        } else if barred && row.tenths > 0 {
            Some("Not until the debt is paid.")
        } else if row.tenths > funds {
            Some("You cannot pay for it.")
        } else {
            None
        };
        Offer {
            label: t.label.clone(),
            price: (row.tenths > 0).then_some(row.tenths),
            deal: match row.id {
                Fare::HotMeal => Deal::Meal,
                id => Deal::Order(id),
            },
            live: reason.is_none(),
            note: if let Some(why) = reason {
                why.to_owned()
            } else {
                t.note
                    .replace("{meal}", &self.meal_note(row.id, row.dread))
                    .replace(
                        "{drinks}",
                        &crate::provisions::rules().skin_drinks.to_string(),
                    )
            },
        }
    }

    fn serve(&mut self, fare: Fare, events: &mut Vec<Event>) {
        let tenths = data().camp.fare[fare as usize].tenths;
        self.serve_at(fare, tenths, &text().camp.fare[&fare].served, events);
    }

    /// The same order at another counter's price.
    pub(crate) fn serve_at(
        &mut self,
        fare: Fare,
        tenths: u32,
        served: &str,
        events: &mut Vec<Event>,
    ) {
        // The offer has just been found live, including its vessel.
        let vessel = self.vessel(fare).expect("live menu row");
        match fare {
            Fare::Broth => self.enjoy_poor_meal(),
            Fare::HotMeal => self.enjoy_meal(),
            Fare::Roast => self.enjoy_fine_meal(),
            Fare::Mug => {
                if self
                    .hand(Find::plain(ItemKind::WoodenMug), events)
                    .is_none()
                {
                    events.push(Event::Blocked);
                    return;
                }
            }
            Fare::RefillMug => self.items[vessel.unwrap().0 as usize].fuel = 1,
            Fare::Beer | Fare::Water => {
                let skin = &mut self.items[vessel.unwrap().0 as usize];
                if fare == Fare::Beer {
                    skin.kind = ItemKind::BeerSkin;
                }
                skin.fuel = crate::provisions::rules().skin_drinks;
            }
            Fare::EmptySkin => self.items[vessel.unwrap().0 as usize].fuel = 0,
        }
        if tenths > 0 {
            if self.at_camp() {
                self.settle(tenths, events);
            } else {
                self.pay(tenths, events);
            }
            events.push(Event::Paid);
        }
        let dread = data().camp.fare[fare as usize].dread;
        let p = self.player_mut();
        p.dread = (p.dread - dread).max(0);
        events.push(Event::Message(served.to_string()));
    }

    /// Everything a trader offers this looter now.
    pub fn offers(&self, trader: Trader) -> Vec<Offer> {
        let d = &data().camp;
        let stage = self.camp_stage();
        let funds = self.funds();
        let mut out = Vec::new();
        let afford = |price: u32| {
            if price <= funds {
                String::new()
            } else {
                "You cannot pay for it.".to_string()
            }
        };
        for (i, row) in d.stock.iter().enumerate() {
            if row.trader != trader || row.stage > stage {
                continue;
            }
            // The keepers sell only once they stay on after the quiet moor.
            if trader == Trader::Keepers && !self.after_is(crate::after::After::QuietMoor) {
                continue;
            }
            let find = Self::stock_find(row);
            let mut item = crate::entity::Item::blank(row.item);
            item.quality = find.quality;
            item.make = find.make;
            item.count = find.count;
            let price = self.buy_price(i).unwrap_or(0);
            out.push(Offer {
                label: item.display_name(),
                price: Some(price),
                deal: Deal::Buy(i as u16),
                live: price <= funds,
                note: afford(price),
            });
        }
        // What was sold here this visit is still on the table, at the
        // price that was paid for it.
        for (who, id, price) in &self.kept.0 {
            if *who != trader {
                continue;
            }
            out.push(Offer {
                label: format!("Buy back the {}", self.item(*id).display_name()),
                price: Some(*price),
                deal: Deal::BuyBack(trader, *id),
                live: *price <= funds,
                note: if *price <= funds {
                    "It has not left the table yet.".to_string()
                } else {
                    afford(*price)
                },
            });
        }
        match trader {
            Trader::Fence => {
                for id in self.carried_items() {
                    let item = self.item(id);
                    if !item.identified {
                        let price = whole(self.true_value(id) * d.fence.identify / 100);
                        out.push(Offer {
                            label: format!("Name the {}", item.display_name()),
                            price: Some(price),
                            deal: Deal::Identify(id),
                            live: price <= funds,
                            note: afford(price),
                        });
                    }
                }
                let purse = self.purse();
                out.push(Offer {
                    label: format!("Leave your coin with him ({} silver)", silver(purse)),
                    price: Some(purse * d.fence.bank_fee / 100),
                    deal: Deal::Deposit,
                    live: purse >= 10,
                    note: format!(
                        "He keeps {} in the hundred. Everyone in camp takes his chit.",
                        d.fence.bank_fee
                    ),
                });
                for amount in [10, 50, 200] {
                    if self.camp.banked >= amount * 10 {
                        out.push(Offer {
                            label: format!("Take out {amount} silver"),
                            price: None,
                            deal: Deal::Withdraw(amount),
                            live: true,
                            note: format!("He holds {} for you.", silver(self.camp.banked)),
                        });
                    }
                }
            }
            Trader::Smith => {
                for id in self.carried_items() {
                    if let Some(price) = self.repair_price(id) {
                        let item = self.item(id);
                        // Sound goods are honed or worked over, not mended.
                        let sound = item
                            .quality
                            .is_some_and(|q| q.condition >= Condition::Average);
                        let verb = match (sound, item.kind.category()) {
                            (false, _) => "Mend",
                            (true, ItemCategory::Weapon) => "Hone",
                            (true, _) => "Work over",
                        };
                        out.push(Offer {
                            label: format!("{verb} the {}", item.display_name()),
                            price: Some(price),
                            deal: Deal::Repair(id),
                            live: price <= funds,
                            note: afford(price),
                        });
                    }
                }
                for id in self.carried_items() {
                    if self.fit_for_spikes(id) {
                        out.push(Offer {
                            label: format!("Beat the {} into spikes", self.item(id).display_name()),
                            price: Some(SPIKE_FEE),
                            deal: Deal::Spikes(id),
                            live: SPIKE_FEE <= funds,
                            note: afford(SPIKE_FEE),
                        });
                    }
                }
            }
            Trader::Bonesetter => {
                if let Some((price, nights, parts)) = self.healing_bill() {
                    out.push(Offer {
                        label: format!(
                            "Be treated: {} {}",
                            parts.len(),
                            if parts.len() == 1 { "hurt" } else { "hurts" }
                        ),
                        price: Some(price),
                        deal: Deal::Heal,
                        live: price <= funds,
                        note: if price <= funds {
                            format!(
                            "{nights} {} lying up. The barrows have those nights to themselves.",
                            if nights == 1 { "night" } else { "nights" }
                        )
                        } else {
                            afford(price)
                        },
                    });
                }
            }
            Trader::Keeper => {
                let barred = self.camp.debt > 0 && self.camp.debt_visits >= 3;
                out.extend(d.fare.iter().map(|row| self.menu_offer(row, barred, funds)));
                let bleeding = self.player().health.is_bleeding();
                for row in &d.lodging {
                    if row.stage > stage {
                        continue;
                    }
                    let price = row.price * 10;
                    let note = if barred && row.price > 0 {
                        "Not until the debt is paid.".to_string()
                    } else if bleeding {
                        "You are bleeding. See to it first.".to_string()
                    } else if price > funds {
                        afford(price)
                    } else {
                        let mut note = format!(
                            "Sleep till dawn. {} of your stamina back",
                            if row.stamina >= 100 { "All" } else { "Half" }
                        );
                        if row.dread > 0 {
                            note.push_str(&format!(", {} dread gone", row.dread));
                        }
                        if row.theft > 0 {
                            note.push_str(". Things go missing by the fire");
                        }
                        note.push('.');
                        note
                    };
                    out.push(Offer {
                        label: format!("Sleep: {}", row.id.name()),
                        price: (row.price > 0).then_some(price),
                        deal: Deal::Lodge(row.id),
                        live: !bleeding && price <= funds && !(barred && row.price > 0),
                        note,
                    });
                }
                for row in &d.revels {
                    let amounts: &[u32] = match row.id {
                        Revel::DrinkAndDice => &[10, 50, 100, 200],
                        _ => &[row.least],
                    };
                    for &amount in amounts {
                        let price = amount.max(row.least) * 10;
                        let note = if barred {
                            "Not until the debt is paid.".to_string()
                        } else if price > funds {
                            afford(price)
                        } else {
                            match row.id {
                                Revel::DrinkAndDice if bleeding => {
                                    "You are bleeding. See to it first.".to_string()
                                }
                                Revel::DrinkAndDice => {
                                    let t = &text().camp.carousing;
                                    let mut note = t.duration.replace(
                                        "{duration}",
                                        &crate::road::duration(d.drinking_turns),
                                    );
                                    if amount >= d.carouse_from {
                                        note.push_str(&t.wager);
                                    }
                                    note
                                }
                                Revel::SongAndStory => {
                                    "A piece of tavern talk comes with it.".into()
                                }
                                Revel::BathHouse => format!("{} dread gone.", d.bath_dread),
                                Revel::Feast => "The camp remembers who paid.".into(),
                            }
                        };
                        out.push(Offer {
                            label: format!("{}: {amount} silver", capital(row.id.name())),
                            price: Some(price),
                            deal: Deal::Revel(row.id, amount.max(row.least)),
                            live: price <= funds
                                && !barred
                                && !(row.id == Revel::DrinkAndDice && bleeding),
                            note,
                        });
                    }
                }
                let why_not = self.cannot_retire();
                out.push(Offer {
                    label: "Give up the barrows".into(),
                    price: None,
                    deal: Deal::Retire,
                    live: why_not.is_none(),
                    note: why_not.unwrap_or_else(|| {
                        "You stay in camp for good, and another looter takes the tent and what is in it. There is no coming back from it.".into()
                    }),
                });
                if self.camp.debt > 0 {
                    out.push(Offer {
                        label: format!("You owe her {} silver", self.camp.debt),
                        price: None,
                        deal: Deal::Meal,
                        live: false,
                        note: "It is taken from the next thing you pay her for.".into(),
                    });
                }
                let c = &self.player().character;
                let ratings = Skill::ALL
                    .into_iter()
                    .map(Rating::Skill)
                    .chain(Attribute::ALL.into_iter().map(Rating::Attribute));
                for rating in ratings {
                    let Some(cost) = self.raise_cost(rating) else {
                        continue;
                    };
                    let (name, now, used) = match rating {
                        Rating::Skill(s) => (s.name(), c.skill(s), self.camp.raised_skill),
                        Rating::Attribute(a) => {
                            (a.name(), c.attribute(a), self.camp.raised_attribute)
                        }
                    };
                    if cost > self.camp.points
                        && !matches!(rating, Rating::Skill(s) if self.camp.lessons.contains(&s))
                    {
                        // Only what is within reach, or has a lesson on
                        // it, is listed.
                        continue;
                    }
                    let lesson =
                        matches!(rating, Rating::Skill(s) if self.camp.lessons.contains(&s));
                    out.push(Offer {
                        label: format!(
                            "Raise {name} from {now} to {}: {cost} {}",
                            now + 1,
                            if cost == 1 { "point" } else { "points" }
                        ),
                        price: None,
                        deal: Deal::Raise(rating),
                        live: cost <= self.camp.points && !used,
                        note: if used {
                            "One step of each kind a visit.".into()
                        } else if cost > self.camp.points {
                            format!("You have {} points. A lesson learned in the field counts toward this.", self.camp.points)
                        } else if lesson {
                            "A lesson learned in the field counts toward this.".into()
                        } else {
                            String::new()
                        },
                    });
                }
            }
            Trader::Diggers => {
                let spent = self.camp.told >= crate::rumour::rules().held_at(self.camp_stage());
                for row in &d.rumours {
                    if row.id == RumourTier::OldHand {
                        continue;
                    }
                    let secret = row.id == RumourTier::SoldSecret;
                    let free = row.id == RumourTier::DiggersWord && self.camp.free_word;
                    let price = if free { 0 } else { row.price * 10 };
                    let any = !self.mounds.is_empty() && (!secret || self.has_secret());
                    out.push(Offer {
                        label: capital(row.id.name()),
                        price: (!free).then_some(price),
                        deal: Deal::Rumour(row.id),
                        live: any && (free || !spent) && price <= funds,
                        note: if !any && secret {
                            "They have nothing left that they would call a secret.".into()
                        } else if !any {
                            "They have nothing new.".into()
                        } else if free {
                            "They owe you this one.".into()
                        } else if spent {
                            "They have told you all they will this visit.".into()
                        } else if price > funds {
                            afford(price)
                        } else {
                            match row.id {
                                RumourTier::TavernTalk => {
                                    "A mound and how it stands, what walks, who digs. Seven times in ten it is so.".into()
                                }
                                RumourTier::DiggersWord => {
                                    "A named mound, a way down, a trap's tell, a hidden door. From someone who was there.".into()
                                }
                                _ => {
                                    "A way into the maze, where a piece of note lies, or the answer to a sealed vault. Always so.".into()
                                }
                            }
                        },
                    });
                }
                let word = d.rumours[RumourTier::OldHand as usize].price * 10;
                for (n, r) in self.camp.retired.iter().enumerate() {
                    let said = r.told == self.camp.visit;
                    out.push(Offer {
                        label: format!("Ask {}, who dug here once", r.name),
                        price: Some(word),
                        deal: Deal::AskOldHand(n as u8),
                        live: !said && !self.mounds.is_empty() && word <= funds,
                        note: if said {
                            format!("{} has said their piece for this visit.", r.name)
                        } else if word > funds {
                            afford(word)
                        } else {
                            "What one who went down and came up again knows of this field. Seldom wrong.".into()
                        },
                    });
                }
                for (n, f) in self.legacy.fallen.iter().enumerate() {
                    out.push(Offer {
                        label: format!("Ask after {}", f.name),
                        price: None,
                        deal: Deal::AskAfter(n as u8),
                        live: true,
                        note: "Where they went down. Nobody charges for that.".into(),
                    });
                }
                if let Some((_, price)) = self.field_word() {
                    let note = self.field_word_note().unwrap_or_default();
                    out.push(Offer {
                        label: "The way to another field".into(),
                        price: Some(price),
                        deal: Deal::FieldWord,
                        live: price <= funds,
                        note: if price > funds { afford(price) } else { note },
                    });
                }
            }
            Trader::Witch => {
                let price = self.cleansing_price(d.cleansing * 10);
                let dread = self.player().dread;
                let followed = self.whisperer().is_some();
                out.push(Offer {
                    label: "Cleansing".into(),
                    price: Some(price),
                    deal: Deal::Cleanse,
                    live: (dread > 0 || followed) && price <= funds,
                    note: if dread == 0 && !followed {
                        "You carry no dread.".into()
                    } else if price > funds {
                        afford(price)
                    } else if followed {
                        format!("All {dread} of your dread gone, and what followed you sent away.")
                    } else {
                        format!("All {dread} of your dread gone.")
                    },
                });
                out.extend(self.lesson_offers(funds));
            }
            Trader::Hiring => out.extend(self.hire_offers()),
            Trader::Patron => {
                out.extend(self.errand_offer());
                out.extend(self.blood_rite_offer());
                out.extend(self.her_talk_offer());
            }
            Trader::Keepers => {
                out.extend(self.keeper_offers());
                if self.keepers_here() {
                    out.extend(self.keepers_talk_offer());
                }
            }
            Trader::Farrier | Trader::Alewife => out.extend(self.village_offers(trader)),
            Trader::Outfitter | Trader::Collector | Trader::Goldsmith => {}
        }
        if trader == Trader::Witch && !self.lore().cursed.is_empty() {
            let price = self.cleansing_price(crate::testament::rules().lift_curse * 10);
            let skill = self.lore().cursed[0];
            out.push(Offer {
                label: "Lift a curse".into(),
                price: Some(price),
                deal: Deal::LiftCurse,
                live: price <= funds,
                note: if price > funds {
                    afford(price)
                } else {
                    format!("Your {} comes back to what it was.", skill.name())
                },
            });
        }
        out
    }

    /// What a trader would pay for each thing carried.
    pub fn bids(&self, trader: Trader) -> Vec<(ItemId, u32, String)> {
        self.carried_items()
            .into_iter()
            .filter_map(|id| self.bid(trader, id).map(|(price, why)| (id, price, why)))
            .collect()
    }

    /// What a trader says when there is nothing to buy or sell: one of
    /// their idle lines, the same all day, so nothing is rolled for it.
    pub fn idle_line(&self, trader: Trader) -> String {
        let person = trader.person();
        let lines = if person.idle.is_empty() {
            &person.greetings
        } else {
            &person.idle
        };
        let day = self.turn() / crate::light::DAY_TURNS;
        lines[(day as usize + trader as usize) % lines.len()].clone()
    }

    // ---- how the camp takes to a looter ----------------------------------

    /// What a trader makes of the camp's looters, in steps.
    pub fn esteem(&self, trader: Trader) -> i32 {
        self.camp
            .standing
            .iter()
            .find(|(t, _, _)| *t == trader)
            .map_or(0, |(_, steps, _)| *steps)
    }

    fn esteem_mut(&mut self, trader: Trader) -> &mut (Trader, i32, u32) {
        if !self.camp.standing.iter().any(|(t, _, _)| *t == trader) {
            self.camp.standing.push((trader, 0, 0));
        }
        self.camp
            .standing
            .iter_mut()
            .find(|(t, _, _)| *t == trader)
            .expect("just added")
    }

    /// Silver changed hands with a trader: enough of it is a step up.
    fn business(&mut self, deal: Deal, tenths: u32, events: &mut Vec<Event>) {
        let trader = deal.trader();
        let d = crate::rumour::rules();
        let step = d.standing_silver * 10;
        let row = self.esteem_mut(trader);
        // The roadside buyers do no other business. A repurchase cancels
        // the original sale, including any standing it earned.
        if trader.specialist() && matches!(deal, Deal::BuyBack(..)) {
            while row.2 < tenths && row.1 > 0 {
                row.1 -= 1;
                row.2 += step;
            }
            row.2 = row.2.saturating_sub(tenths);
            return;
        }
        row.2 = row.2.saturating_add(tenths);
        let mut rose = false;
        while row.2 >= step {
            // Keep the excess while a large sale can still be undone.
            if trader.specialist() && row.1 == d.standing_most {
                break;
            }
            row.2 -= step;
            if row.1 < d.standing_most {
                row.1 += 1;
                rose = true;
            }
        }
        if rose {
            events.push(Event::Message(format!(
                "{} has done well out of you, and knows it. You will find the haggling easier.",
                capital(trader.name())
            )));
        }
    }

    /// What a row of stock costs over its price this visit, in the
    /// hundred: more for a stall bought out and for what is dear, less
    /// for what is cheap.
    pub fn scarcity(&self, row: usize) -> i32 {
        let d = crate::rumour::rules();
        let had = self
            .camp
            .bought
            .iter()
            .find(|(r, _)| *r as usize == row)
            .map_or(0, |(_, n)| *n);
        // This one is the next after those already had.
        let mut out =
            ((had + 1).saturating_sub(d.scarce_free) * d.scarce_step).min(d.scarce_most) as i32;
        if self.camp.dear == Some(row as u16) {
            out += d.dear as i32;
        }
        if self.camp.cheap == Some(row as u16) {
            out -= d.cheap as i32;
        }
        out
    }

    /// What has changed in camp since the looter was last in it: what
    /// is dear and what is cheap, who is owed, who has come to stay.
    pub(crate) fn camp_stirs(&mut self, events: &mut Vec<Event>) {
        let stage = self.camp_stage();
        let rows: Vec<u16> = data()
            .camp
            .stock
            .iter()
            .enumerate()
            // The witch's lesson texts are always listed at their usual rate.
            // Adding a page must not reshuffle the supply market on old seeds.
            .filter(|(_, r)| r.stage <= stage && !r.item.spell_text() && !r.trader.of_village())
            .map(|(n, _)| n as u16)
            .collect();
        self.camp.dear = None;
        self.camp.cheap = None;
        if rows.len() >= 2 {
            let dear = self.play_rng.choose(&rows);
            let others: Vec<u16> = rows.into_iter().filter(|r| *r != dear).collect();
            let cheap = self.play_rng.choose(&others);
            self.camp.dear = Some(dear);
            self.camp.cheap = Some(cheap);
            let name = |row: u16| {
                Self::stock_find(&data().camp.stock[row as usize])
                    .kind
                    .name()
            };
            let gangs = self.rivals.iter().filter(|r| !r.lost).count();
            events.push(Event::Message(format!(
                "Word at the gate: the price of {} is up, {}. There's {} going cheap.",
                name(dear),
                if gangs > 0 {
                    "since the other gangs bought the stall out"
                } else {
                    "since the carter is late"
                },
                name(cheap),
            )));
        }
        // The keeper remembers who owes her.
        if self.camp.debt > 0 && self.camp.debt_visits > crate::rumour::rules().debt_visits {
            let most = crate::rumour::rules().standing_most;
            let row = self.esteem_mut(Trader::Keeper);
            if row.1 > -most {
                row.1 -= 1;
            }
        }
        self.seat_old_hands();
    }

    // ---- deals -----------------------------------------------------------

    /// Makes a deal. Returns the turns it took, in hundredths.
    pub(crate) fn deal(&mut self, deal: Deal, events: &mut Vec<Event>) -> u32 {
        let before = self.funds();
        let turns = self.strike(deal, events);
        // Silver that changed hands is what a trader remembers.
        let moved = before.abs_diff(self.funds());
        if moved > 0
            && !matches!(deal, Deal::Deposit | Deal::Withdraw(_))
            && !deal.trader().specialist()
        {
            self.business(deal, moved, events);
        }
        turns
    }

    fn strike(&mut self, deal: Deal, events: &mut Vec<Event>) -> u32 {
        let say = |events: &mut Vec<Event>, text: String| events.push(Event::Message(text));
        let trader = deal.trader();
        if !self.among_people() || !self.person_in_reach(trader) {
            say(events, "There is nobody here to deal with.".into());
            return 0;
        }
        // The marked are dealt with less and less.
        if let Some(why) = self.mark_bar(trader, deal) {
            say(events, why);
            return 0;
        }
        // The lists say what can be had; anything else is refused.
        if !matches!(deal, Deal::Sell(..)) {
            match self.offers(trader).into_iter().find(|o| o.deal == deal) {
                Some(offer) if offer.live => {}
                Some(offer) => {
                    say(events, offer.note);
                    return 0;
                }
                None => {
                    say(events, "That is not on offer.".into());
                    return 0;
                }
            }
        }
        let d = &data().camp;
        let name = trader.name();
        let turns = (d.deal_turns * 100) as u32;
        match deal {
            Deal::Buy(row) => {
                let stock = &d.stock[row as usize];
                let price = self.buy_price(row as usize).unwrap_or(0);
                self.pay(price, events);
                match self.camp.bought.iter_mut().find(|(r, _)| *r == row) {
                    Some((_, n)) => *n += 1,
                    None => self.camp.bought.push((row, 1)),
                }
                let id = self.hand(Self::stock_find(stock), events);
                let what = id.map_or(String::new(), |i| self.item(i).display_name());
                say(
                    events,
                    format!("You buy the {what} for {} silver.", silver(price)),
                );
                events.push(Event::Paid);
            }
            Deal::Sell(_, id) => {
                if self.promised(id) {
                    say(events, crate::story::words().patron.not_sold.clone());
                    return 0;
                }
                let Some((price, _)) = self.bid(trader, id) else {
                    if let Some(reason) = self.bid_refusal(trader, id) {
                        say(events, format!("{name}: \"{reason}\""));
                    } else {
                        say(events, format!("{} does not buy that.", capital(name)));
                    }
                    return 0;
                };
                let (kind, what) = (self.item(id).kind, self.item(id).display_name());
                self.destroy_item(id);
                self.kept.0.push((trader, id, price));
                // Camp growth and esteem use the gross price.
                if trader.specialist() {
                    self.business(deal, price, events);
                }
                if trader.splits_proceeds() {
                    self.earn_sale(price, Some(id), events);
                    let before = self.camp_stage();
                    self.camp.fenced += price / 10;
                    if before < Stage::Palisade && self.camp_stage() >= Stage::Palisade {
                        self.raise_palisade();
                        say(
                            events,
                            "Stakes are going up round the camp. There is enough coming out of the ground now to be worth a fence.".to_string(),
                        );
                    }
                } else {
                    self.earn(price, events);
                }
                self.goods.sold(id);
                if trader == Trader::Fence {
                    match self.camp.sold.iter_mut().find(|(k, _)| *k == kind) {
                        Some((_, n)) => *n += 1,
                        None => self.camp.sold.push((kind, 1)),
                    }
                }
                say(
                    events,
                    format!("You sell the {what} for {} silver.", silver(price)),
                );
                events.push(Event::Paid);
            }
            Deal::BuyBack(_, id) => {
                let Some(i) = self
                    .kept
                    .0
                    .iter()
                    .position(|(t, k, _)| *t == trader && *k == id)
                else {
                    say(events, "That is not on offer.".into());
                    return 0;
                };
                let (_, _, price) = self.kept.0.remove(i);
                self.pay(price, events);
                if trader.specialist() {
                    self.business(deal, price, events);
                }
                let here = self.player().pos;
                self.reattach(id, ItemLocation::Ground(here), None);
                let what = self.item(id).display_name();
                let fits = self
                    .carried_storages()
                    .into_iter()
                    .any(|c| self.move_to_container(id, c, None));
                if trader == Trader::Fence || trader.specialist() {
                    // The camp is no richer for a sale undone.
                    self.camp.fenced = self.camp.fenced.saturating_sub(price / 10);
                }
                if trader == Trader::Fence {
                    let kind = self.item(id).kind;
                    if let Some((_, n)) = self.camp.sold.iter_mut().find(|(k, _)| *k == kind) {
                        *n = n.saturating_sub(1);
                    }
                }
                say(
                    events,
                    format!("You take the {what} back for {} silver.", silver(price)),
                );
                if !fits {
                    say(
                        events,
                        format!("The {what} does not fit in what you carry. It lies at your feet."),
                    );
                }
                events.push(Event::Paid);
            }
            Deal::Identify(id) => {
                let price = whole(self.true_value(id) * d.fence.identify / 100);
                self.pay(price, events);
                self.items[id.0 as usize].identified = true;
                let what = self.item(id).display_name();
                say(
                    events,
                    format!(
                        "He turns it under his glass. \"{}.\" That is {} silver for the telling.",
                        capital(&what),
                        silver(price)
                    ),
                );
                events.push(Event::Paid);
            }
            Deal::Spikes(id) => {
                self.pay(SPIKE_FEE, events);
                let what = self.item(id).display_name();
                self.destroy_item(id);
                self.hand(Find::plain(ItemKind::Spikes), events);
                say(
                    events,
                    format!(
                        "She heats the {what} through, cuts it on the hardy and draws out six spikes. {} silver for the coal.",
                        silver(SPIKE_FEE)
                    ),
                );
                events.push(Event::Paid);
            }
            Deal::Repair(id) => {
                let price = self.repair_price(id).unwrap_or(0);
                self.pay(price, events);
                let item = &mut self.items[id.0 as usize];
                if let Some(q) = &mut item.quality {
                    q.condition = Condition::ALL[(q.condition as usize + 1).min(4)];
                }
                let what = self.item(id).display_name();
                say(
                    events,
                    format!("She hands it back: a {what}. {} silver.", silver(price)),
                );
                events.push(Event::Paid);
            }
            Deal::Deposit => {
                let purse = self.purse();
                let fee = purse * d.fence.bank_fee / 100;
                for id in self.carried_coins() {
                    self.destroy_item(id);
                }
                self.camp.banked += purse - fee;
                say(
                    events,
                    format!(
                        "He counts it twice and writes it down: {} silver, less {} for his trouble.",
                        silver(purse),
                        silver(fee)
                    ),
                );
                events.push(Event::Paid);
            }
            Deal::Withdraw(amount) => {
                self.camp.banked -= amount * 10;
                self.earn(amount * 10, events);
                say(
                    events,
                    format!("He counts {amount} silver out onto the cloth."),
                );
                events.push(Event::Paid);
            }
            Deal::Heal => {
                let Some((price, nights, parts)) = self.healing_bill() else {
                    return 0;
                };
                self.pay(price, events);
                let scar = parts.contains(&Treatment::Mortal);
                self.recovery.clear();
                let health = &mut self.player_mut().health;
                health.wounds.clear();
                health.dying = None;
                health.stabilised = false;
                health.bleed_clock = 0;
                health.diseased = false;
                health.pool_lost = 0;
                health.spore_lung = false;
                health.poison = None;
                if scar {
                    health.scars += 1;
                }
                self.sleep(nights, events);
                let p = self.player_mut();
                p.stamina = p.stamina_max();
                say(
                    events,
                    format!(
                        "{} sets to work. {nights} {} later you walk out of the tent whole{}. {} silver.",
                        capital(name),
                        if nights == 1 { "night" } else { "nights" },
                        if scar { ", with a scar that will always be the weak place" } else { "" },
                        silver(price)
                    ),
                );
                events.push(Event::Paid);
            }
            Deal::Lodge(kind) => {
                let row = &d.lodging[kind as usize];
                self.settle(row.price * 10, events);
                self.enjoy_lodging(kind);
                self.sleep(1, events);
                let p = self.player_mut();
                let pool = p.stamina_max();
                p.stamina = (p.stamina + pool * row.stamina as i32 / 100).min(pool);
                // What followed to camp stands by the bed all night.
                let watched = self.whisperer().is_some();
                let p = self.player_mut();
                if !watched {
                    p.dread = (p.dread - row.dread).max(0);
                }
                say(
                    events,
                    format!("You sleep: {}. The sun comes up.", row.id.name()),
                );
                if watched {
                    say(
                        events,
                        "It stood at the edge of the firelight all night. You wake no lighter."
                            .into(),
                    );
                }
                if row.theft > 0 && self.play_rng.range(1, 6) as u32 <= row.theft {
                    self.pilfer(events);
                }
            }
            Deal::Meal => self.serve(Fare::HotMeal, events),
            Deal::Order(fare) => self.serve(fare, events),
            Deal::Revel(kind, amount) => {
                self.settle(amount * 10, events);
                self.enjoy_revel(kind, amount);
                events.push(Event::Paid);
                // From the third mark nobody drinks easy beside the
                // looter: the same evening costs double.
                let counted = if self.sorcerer_marks() >= 3 {
                    amount / 2
                } else {
                    amount
                };
                self.camp.fun += counted;
                let gained = self.camp.fun / d.silver_per_point;
                self.camp.fun %= d.silver_per_point;
                self.camp.points += gained;
                let stories = &text().camp.carousing;
                let story = |w: &mut World, lines: &[String]| {
                    lines[w.play_rng.below_incl(lines.len() as u32 - 1) as usize].clone()
                };
                match kind {
                    Revel::DrinkAndDice => {
                        let lines = if amount > d.sore_head {
                            &stories.ruinous
                        } else if amount >= d.carouse_from {
                            &stories.generous
                        } else {
                            &stories.modest
                        };
                        let line = story(self, lines);
                        say(events, line);
                        // Lamps burn and dawn can pass. Resolve the last throw
                        // *after* this time so a brawl cannot bleed us for an hour.
                        let day = self.day();
                        self.pass_time(d.drinking_turns as u32 * crate::action::cost::STEP, events);
                        self.finish_work(day);
                        if self.over.is_some() {
                            return 0;
                        }
                        if amount >= d.carouse_from {
                            self.carouse(amount, events);
                        }
                        if amount > d.sore_head {
                            self.camp.sore_until = self.turn() + d.sore_head_turns;
                            self.player_mut().health.sore_head = true;
                            say(
                                events,
                                format!(
                                    "Your head is sore: -1 to every check for {} turns.",
                                    d.sore_head_turns
                                ),
                            );
                        }
                    }
                    Revel::SongAndStory => {
                        say(
                            events,
                            "The old diggers sing the long one, and tell the short one after."
                                .into(),
                        );
                        self.rumour(RumourTier::TavernTalk, events);
                    }
                    Revel::BathHouse => {
                        let p = self.player_mut();
                        p.dread = (p.dread - d.bath_dread).max(0);
                        say(events, "Hot water, a sharp razor, and the smell of the barrows gone for a day.".into());
                    }
                    Revel::Feast => {
                        self.camp.feast = true;
                        say(
                            events,
                            "The whole camp eats on your silver, and says so.".into(),
                        );
                    }
                }
                if gained > 0 {
                    say(
                        events,
                        format!(
                            "You have {gained} more development {}: {} in all.",
                            if gained == 1 { "point" } else { "points" },
                            self.camp.points
                        ),
                    );
                }
                if kind == Revel::DrinkAndDice {
                    return 0; // pass_time already charged the entire round.
                }
            }
            Deal::Raise(rating) => {
                let (what, now) = self.advance_rating(rating);
                say(
                    events,
                    format!("Talk, practice and a clear head: your {what} is now {now}."),
                );
                events.push(Event::Advanced);
            }
            Deal::Rumour(tier) => {
                let free = tier == RumourTier::DiggersWord && self.camp.free_word;
                if free {
                    self.camp.free_word = false;
                } else {
                    self.pay(d.rumours[tier as usize].price * 10, events);
                    self.camp.told += 1;
                    events.push(Event::Paid);
                }
                let known = self.camp.rumours.len();
                self.rumour(tier, events);
                if self.camp.rumours.len() > known {
                    self.read_the_teller(events);
                }
            }
            Deal::AskOldHand(n) => {
                self.pay(d.rumours[RumourTier::OldHand as usize].price * 10, events);
                events.push(Event::Paid);
                let visit = self.camp.visit;
                let teller = self.camp.retired[n as usize].name.clone();
                self.camp.retired[n as usize].told = visit;
                let known = self.camp.rumours.len();
                self.rumour_from(&teller, RumourTier::OldHand, events);
                if self.camp.rumours.len() > known {
                    self.read_the_teller(events);
                }
            }
            Deal::AskAfter(n) => {
                self.ask_after(n as usize, events);
                return 0;
            }
            Deal::Errand(n) => {
                if !self.do_errand(n, events) {
                    return 0;
                }
                events.push(Event::Paid);
            }
            Deal::BloodRite => {
                if !self.learn_blood_rite(events) {
                    return 0;
                }
            }
            Deal::SealStones => {
                self.letter_from_keepers(events);
                if !self.take_seal_stones(events) {
                    return 0;
                }
            }
            Deal::Speak(who) => self.speak_of_her(who == 1, events),
            Deal::Letter => {
                if !self.hand_over_letter(events) {
                    return 0;
                }
            }
            Deal::Retire => {
                events.push(Event::Retiring);
                return 0;
            }
            Deal::Cleanse => {
                self.pay(self.cleansing_price(d.cleansing * 10), events);
                self.player_mut().dread = 0;
                say(
                    events,
                    "Smoke, salt and a word you do not catch. The weight goes off you.".into(),
                );
                self.lay_whisperer(events);
                events.push(Event::Paid);
            }
            Deal::Lesson(rite) => {
                if !self.take_lesson(rite, events) {
                    return 0;
                }
            }
            Deal::LiftCurse => {
                let price = self.cleansing_price(crate::testament::rules().lift_curse * 10);
                if self.lift_curse(events) {
                    self.pay(price, events);
                    events.push(Event::Paid);
                }
            }
            Deal::Hire(trade) => {
                if !self.hire_hand(trade, events) {
                    return 0;
                }
            }
            Deal::Settle => self.settle_hire(events),
            Deal::Village(service) => self.village_deal(service, events),
            Deal::FieldWord => {
                if !self.buy_field_word(events) {
                    return 0;
                }
                events.push(Event::Paid);
            }
        }
        turns
    }

    /// Pays the keeper in tenths of silver, and with it anything owed her.
    fn settle(&mut self, tenths: u32, events: &mut Vec<Event>) {
        self.pay(tenths, events);
        if self.camp.debt > 0 && self.funds() >= self.camp.debt * 10 {
            let debt = self.camp.debt;
            self.pay(debt * 10, events);
            self.camp.debt = 0;
            self.camp.debt_visits = 0;
            events.push(Event::Message(format!(
                "She takes the {debt} silver you owe her off the top."
            )));
        }
    }

    /// The smallest thing of worth goes missing from the pack.
    fn pilfer(&mut self, events: &mut Vec<Event>) {
        let small: Vec<ItemId> = self
            .carried_items()
            .into_iter()
            .filter(|i| {
                let item = self.item(*i);
                matches!(item.location, ItemLocation::Container(_))
                    && item.kind.grid_size() == (1, 1)
                    && item.container.is_none()
            })
            .collect();
        let Some(&id) = small.iter().min_by_key(|i| self.item(**i).value()) else {
            return;
        };
        let what = self.item(id).display_name();
        self.destroy_item(id);
        events.push(Event::Message(format!(
            "Somebody went through your things in the night. Your {what} is gone."
        )));
    }

    /// Doubles make a round of drink and dice memorable.
    fn carouse(&mut self, amount: u32, events: &mut Vec<Event>) {
        let d = &data().camp;
        let tales = &text().camp.carousing;
        let dice = (self.play_rng.range(1, 6), self.play_rng.range(1, 6));
        if dice.0 != dice.1 {
            return;
        }
        let say = |events: &mut Vec<Event>, text: String| events.push(Event::Message(text));
        match dice.0 {
            1 => {
                let coins = self.carried_coins();
                if coins.is_empty() {
                    let dearest = self
                        .carried_items()
                        .into_iter()
                        .filter(|i| {
                            let item = self.item(*i);
                            matches!(item.location, ItemLocation::Container(_))
                                && item.kind.grid_size() == (1, 1)
                        })
                        .max_by_key(|i| self.item(*i).value());
                    if let Some(id) = dearest {
                        let what = self.item(id).display_name();
                        self.destroy_item(id);
                        say(events, tales.stolen.replace("{item}", &what));
                    }
                } else {
                    let lost = self.purse();
                    for id in coins {
                        self.destroy_item(id);
                    }
                    say(events, tales.stolen_coin.replace("{amount}", &silver(lost)));
                }
            }
            2 => {
                say(events, "A brawl. Nobody remembers who started it.".into());
                let location = crate::wound::Location::from_d6(self.play_rng.range(1, 6) as u32);
                self.add_wound(location, Severity::Light, events);
            }
            3 => {
                self.camp.debt += d.debt;
                self.camp.debt_visits = 0;
                say(
                    events,
                    format!(
                        "You put it on the slate. You owe the keeper {} silver.",
                        self.camp.debt
                    ),
                );
            }
            4 => {
                self.camp.free_word = true;
                say(
                    events,
                    "You made a friend among the old diggers. They owe you a digger's word.".into(),
                );
            }
            5 => {
                let won = (amount * 2).min(d.wager_most);
                self.earn(won * 10, events);
                say(
                    events,
                    format!("A wager won. {won} silver comes back across the table."),
                );
            }
            _ => {
                self.camp.legend = true;
                self.camp.points += 1;
                say(
                    events,
                    tales
                        .legend
                        .replace("{points}", &self.camp.points.to_string()),
                );
            }
        }
    }

    /// A critical success in the field leaves a lesson on the skill.
    pub(crate) fn learn_from(&mut self, events: &[Event]) -> Vec<Event> {
        let mut out = Vec::new();
        if self.at_camp() {
            return out;
        }
        for event in events {
            let Event::Check(result) = event else {
                continue;
            };
            if result.critical && !self.camp.lessons.contains(&result.skill) {
                self.camp.lessons.push(result.skill);
                out.push(Event::Message(format!(
                    "A lesson in {}: the next step in it will cost {} points less.",
                    result.skill.name(),
                    data().camp.lesson
                )));
            }
        }
        out
    }

    /// The camp's people and the looter's tent need no actor.
    pub fn camp_folk(&self) -> impl Iterator<Item = (StructureId, Trader)> + '_ {
        self.structures().filter_map(|(id, s)| match s.kind {
            StructureKind::CampFolk(t) => Some((id, t)),
            _ => None,
        })
    }
}

/// How a mound is said to stand.
pub(crate) fn rumoured(state: MoundState) -> &'static str {
    match state {
        MoundState::Sealed => "still sealed",
        MoundState::Open => "standing open",
        MoundState::Buried => "buried under its own turf",
        MoundState::Plundered => "dug out already",
        MoundState::Collapsed => "fallen in",
    }
}

pub(crate) fn compass(dx: i32, dy: i32) -> &'static str {
    let (ax, ay) = (dx.abs(), dy.abs());
    if ax > 2 * ay {
        if dx > 0 {
            "east"
        } else {
            "west"
        }
    } else if ay > 2 * ax {
        if dy > 0 {
            "south"
        } else {
            "north"
        }
    } else {
        match (dx > 0, dy > 0) {
            (true, true) => "south-east",
            (true, false) => "north-east",
            (false, true) => "south-west",
            (false, false) => "north-west",
        }
    }
}

fn capital(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Capitals after a full stop, for a line with a slot at its start.
pub(crate) fn sentence(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut start = true;
    for ch in s.chars() {
        if start && ch.is_alphabetic() {
            out.extend(ch.to_uppercase());
            start = false;
        } else {
            out.push(ch);
            if matches!(ch, '.' | '?' | '!') {
                start = true;
            } else if !ch.is_whitespace() && ch != '"' {
                start = false;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::entity::GemKind;
    use crate::world::{Interaction, InteractionTarget};
    use crate::wound::{Location, Wound};

    fn camp(seed: u64, background: Background) -> World {
        let mut w = World::new_practice(seed, "Ansa", background.character(), Some(background));
        w.start_at_camp(background.silver());
        w
    }

    #[test]
    fn the_blue_tent_has_a_free_bed_only_in_reach() {
        let mut w = camp(7, Background::Thief);
        let bed = w.player().pos.offset(-1, 0);
        let (target, action) = w.default_interaction(bed).unwrap();
        assert_eq!(action, Interaction::SleepHome);
        let purse = w.funds();
        w.player_mut().stamina = 1;
        let visit = w.camp.visit;
        let dawn = w.turn() + w.until_dawn();
        w.interact(target, action);
        assert_eq!((w.turn(), w.funds(), w.camp.visit), (dawn, purse, visit));
        assert_eq!(w.player().stamina, w.player().stamina_max());
        assert!(w.mood() > 0);
        w.add_wound(
            crate::wound::Location::Body,
            crate::wound::Severity::Serious,
            &mut Vec::new(),
        );
        assert!(w.player().health.is_bleeding());
        w.interact(target, action);
        assert_eq!(w.turn(), dawn, "an open wound must be treated first");
        w.player_mut().pos = w.camp.gate.unwrap();
        w.refresh_sight();
        assert!(w.interact(target, action).contains(&Event::Blocked));
        assert_eq!(w.turn(), dawn);
    }

    /// Stands the looter next to one of the camp's people.
    fn beside(w: &mut World, trader: Trader) {
        let (_, st) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::CampFolk(trader))
            .expect("everyone is on the map");
        let at = st.pos;
        let free = [(0, 1), (-1, 0), (1, 0), (0, -1)]
            .into_iter()
            .map(|(dx, dy)| at.offset(dx, dy))
            .find(|p| w.is_passable(*p))
            .expect("somewhere to stand");
        w.player_mut().pos = free;
        w.refresh_sight();
    }

    /// Sets how the haggling went, so that prices are known.
    fn haggled(w: &mut World, trader: Trader, percent: i32) {
        w.camp.haggled.retain(|(t, _)| *t != trader);
        w.camp.haggled.push((trader, percent));
    }

    fn stock_row(trader: Trader, item: ItemKind, metal: Option<Material>) -> u16 {
        data()
            .camp
            .stock
            .iter()
            .position(|r| r.trader == trader && r.item == item && r.metal == metal)
            .expect("in stock") as u16
    }

    fn give(w: &mut World, find: Find) -> ItemId {
        w.hand(find, &mut Vec::new()).expect("it exists")
    }

    fn messages(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" | ")
    }

    fn carries(w: &World, kind: ItemKind) -> usize {
        w.carried_items()
            .into_iter()
            .filter(|i| w.item(*i).kind == kind)
            .count()
    }

    #[test]
    fn the_camp_is_laid_out_with_its_people_and_a_new_looter_wakes_there_with_silver() {
        let w = camp(7, Background::Thief);
        assert!(w.at_camp());
        assert_eq!(w.purse(), 300, "thirty silver");
        // The Sealkeepers come later, with the story's second act.
        assert_eq!(w.camp_folk().count(), 11);
        for trader in Trader::ALL.into_iter().filter(|t| *t != Trader::Keepers) {
            let here = usize::from(!trader.of_village());
            assert_eq!(w.camp_folk().filter(|(_, t)| *t == trader).count(), here);
            assert!(!trader.name().is_empty());
        }
        let level = w.camp().level.unwrap();
        let buildings = w
            .structures()
            .filter(|(_, s)| matches!(s.kind, StructureKind::Building(_)))
            .count();
        assert_eq!(buildings, 10);
        let posts: Vec<usize> = w
            .structures()
            .filter(|(_, s)| s.kind == StructureKind::Signpost)
            .map(|(_, s)| s.pos.level)
            .collect();
        assert_eq!(posts.len(), 2);
        assert!(posts.contains(&0) && posts.contains(&level));
        // It is morning, and the camp lies under the sky.
        assert!(w.is_open_sky(level) && !w.is_open_sky(1));
        assert!(w.ambient_light(level) > 0);
        // A new camp has no fence: that comes with the palisade.
        assert_eq!(w.camp_stage(), Stage::Camp);
        assert!(w.is_passable(GridPos::new(level, 0, 5)));
        let mut w = w;
        w.camp.fenced = 2000;
        w.raise_palisade();
        assert!(!w.is_passable(GridPos::new(level, 0, 5)));
    }

    #[test]
    fn walking_into_someone_greets_them_and_rolls_bargain_once_a_visit() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Smith);
        let smith = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::CampFolk(Trader::Smith))
            .map(|(id, _)| id)
            .unwrap();
        assert!(w
            .interactions_at(w.structure(smith).pos)
            .contains(&(InteractionTarget::Structure(smith), Interaction::Talk)));
        let events = w.interact(InteractionTarget::Structure(smith), Interaction::Talk);
        assert!(events.contains(&Event::Trade(Trader::Smith)));
        let rolls = |e: &[Event]| e.iter().filter(|e| matches!(e, Event::Check(_))).count();
        assert_eq!(rolls(&events), 1);
        assert_eq!(w.camp.haggled.len(), 1);
        let again = w.interact(InteractionTarget::Structure(smith), Interaction::Talk);
        assert_eq!(rolls(&again), 0, "the price is settled for this visit");
        assert!(again.contains(&Event::Trade(Trader::Smith)));

        // The keeper does not haggle.
        beside(&mut w, Trader::Keeper);
        let keeper = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::CampFolk(Trader::Keeper))
            .map(|(id, _)| id)
            .unwrap();
        let events = w.interact(InteractionTarget::Structure(keeper), Interaction::Talk);
        assert_eq!(rolls(&events), 0);
    }

    #[test]
    fn bargain_moves_prices_within_their_bounds() {
        for seed in 0..60 {
            let mut w = camp(seed, Background::Thief);
            w.talk(Trader::Fence, &mut Vec::new());
            w.talk(Trader::Outfitter, &mut Vec::new());
            let fence = w.haggle(Trader::Fence);
            let buy = w.haggle(Trader::Outfitter);
            assert!((40..=65).contains(&fence) && fence % 5 == 0, "{fence}");
            assert!((-15..=5).contains(&buy) && buy % 5 == 0, "{buy}");
        }
    }

    #[test]
    fn buying_takes_silver_and_hands_over_the_goods() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Smith);
        haggled(&mut w, Trader::Smith, 0);
        let pick = stock_row(Trader::Smith, ItemKind::Pickaxe, Some(Material::Iron));
        assert_eq!(w.buy_price(pick as usize), Some(250));
        let events = w.perform(Action::Deal(Deal::Buy(pick)));
        assert!(
            messages(&events).contains("You buy the iron pickaxe for 25 silver"),
            "{}",
            messages(&events)
        );
        assert_eq!(carries(&w, ItemKind::Pickaxe), 1);
        assert_eq!(w.purse(), 50);
        assert!(events.contains(&Event::Paid));

        // A sword is out of reach now, and the smith says so.
        let sword = stock_row(Trader::Smith, ItemKind::Sword, Some(Material::Iron));
        let events = w.perform(Action::Deal(Deal::Buy(sword)));
        assert_eq!(carries(&w, ItemKind::Sword), 0);
        assert!(messages(&events).contains("cannot pay"));
        assert_eq!(w.purse(), 50);

        // Talked down by fifteen in the hundred, a 15 silver crowbar is 13.
        haggled(&mut w, Trader::Smith, -15);
        let crowbar = stock_row(Trader::Smith, ItemKind::Crowbar, Some(Material::Iron));
        assert_eq!(w.buy_price(crowbar as usize), Some(130));
        // Steel waits for the palisade.
        let steel = stock_row(Trader::Smith, ItemKind::Sword, Some(Material::Steel));
        assert!(!w
            .offers(Trader::Smith)
            .iter()
            .any(|o| o.deal == Deal::Buy(steel)));
        // A camp has no fence until it has grown to one.
        let stakes = |w: &World| {
            w.structures
                .iter()
                .filter(|s| {
                    matches!(
                        s.kind,
                        StructureKind::Prop(
                            Prop::PalisadeH | Prop::PalisadeV | Prop::PalisadeCorner
                        )
                    )
                })
                .count()
        };
        assert_eq!(stakes(&w), 0);
        w.camp.fenced = 2000;
        assert_eq!(w.camp_stage(), Stage::Palisade);
        w.raise_palisade();
        let up = stakes(&w);
        assert!(up > 20, "{up} stakes");
        w.raise_palisade();
        assert_eq!(stakes(&w), up);
        assert!(w
            .offers(Trader::Smith)
            .iter()
            .any(|o| o.deal == Deal::Buy(steel)));
    }

    #[test]
    fn nobody_deals_from_across_the_camp_or_out_in_the_field() {
        let mut w = camp(7, Background::Thief);
        let torch = stock_row(Trader::Outfitter, ItemKind::Torch, None);
        let before = carries(&w, ItemKind::Torch);
        let events = w.perform(Action::Deal(Deal::Buy(torch)));
        assert!(messages(&events).contains("nobody here"));
        assert_eq!(carries(&w, ItemKind::Torch), before);
        assert_eq!(w.purse(), 300);
    }

    #[test]
    fn payment_makes_change_and_draws_on_the_fence_last() {
        let mut w = camp(7, Background::Thief);
        // Thirty silver in the purse. Pay 12.5.
        assert!(w.pay(125, &mut Vec::new()));
        assert_eq!(w.purse(), 175);
        assert!(!w.pay(176, &mut Vec::new()), "not enough");
        assert_eq!(w.purse(), 175);
        w.camp.banked = 400;
        assert_eq!(w.funds(), 575);
        assert!(w.pay(300, &mut Vec::new()));
        assert_eq!((w.purse(), w.camp.banked), (0, 275));
        // A fortune comes in crowns.
        w.earn(2505, &mut Vec::new());
        assert_eq!(w.purse(), 2505);
        let gold: u32 = w
            .carried_items()
            .into_iter()
            .map(|i| w.item(i))
            .filter(|i| i.kind == ItemKind::Coins && i.make == Some(Make::Gold))
            .map(|i| i.count)
            .sum();
        assert_eq!(gold, 25);
    }

    #[test]
    fn what_was_sold_this_visit_can_be_bought_back_for_what_was_paid() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Fence);
        haggled(&mut w, Trader::Fence, 50);
        let cup = give(
            &mut w,
            Find {
                make: Some(Make::Silver),
                ..Find::plain(ItemKind::Chalice)
            },
        );
        let before = w.purse();
        w.perform(Action::Deal(Deal::Sell(Trader::Fence, cup)));
        assert_eq!(w.purse(), before + 200);
        let back = Deal::BuyBack(Trader::Fence, cup);
        let row = w
            .offers(Trader::Fence)
            .into_iter()
            .find(|o| o.deal == back)
            .expect("the cup is still on the table");
        assert!(row.live && row.price == Some(200), "{row:?}");
        // The smith did not buy it, and does not have it.
        assert!(!w.offers(Trader::Smith).iter().any(|o| o.deal == back));

        let events = w.perform(Action::Deal(back));
        assert!(messages(&events).contains("back for 20 silver"));
        assert_eq!(w.purse(), before);
        assert_eq!(carries(&w, ItemKind::Chalice), 1);
        assert_eq!(w.camp.fenced, 0);
        // The next cup is not paid less for one he no longer has.
        assert_eq!(w.bid(Trader::Fence, cup).unwrap().0, 200);
        // Once is once.
        assert!(!w.offers(Trader::Fence).iter().any(|o| o.deal == back));
        let events = w.perform(Action::Deal(back));
        assert!(messages(&events).contains("not on offer"));
        assert_eq!(w.purse(), before);

        // The table is cleared when the looter leaves camp.
        w.perform(Action::Deal(Deal::Sell(Trader::Fence, cup)));
        assert_eq!(w.kept.0.len(), 1);
        let mut events = Vec::new();
        w.travel(&mut events);
        assert!(w.over.is_none(), "{}", messages(&events));
        w.travel(&mut events);
        assert_eq!(w.camp.visit, 2);
        assert!(w.kept.0.is_empty());
    }

    #[test]
    fn a_fences_friend_starts_at_sixty_and_a_named_piece_fetches_half_again() {
        let looter = |bargain: u8| {
            let mut w = camp(7, Background::Thief);
            while w.player().character.skill(Skill::Bargain) < bargain {
                w.player_mut().character.raise_skill(Skill::Bargain);
            }
            beside(&mut w, Trader::Fence);
            let cup = give(
                &mut w,
                Find {
                    make: Some(Make::Silver),
                    ..Find::plain(ItemKind::Chalice)
                },
            );
            (w, cup)
        };
        let (plain, cup) = looter(3);
        assert_eq!(plain.bid(Trader::Fence, cup).unwrap().0, 200, "half of 40");
        let (mut friend, cup) = looter(4);
        assert_eq!(
            friend.bid(Trader::Fence, cup).unwrap().0,
            240,
            "sixty in the hundred"
        );
        friend.items[cup.0 as usize].notable = true;
        let (named, _) = friend.bid(Trader::Fence, cup).unwrap();
        let (mut priced, cup) = looter(6);
        priced.items[cup.0 as usize].notable = true;
        let (dear, why) = priced.bid(Trader::Fence, cup).unwrap();
        assert!(why.contains("half as much again"), "{why}");
        assert!(dear.abs_diff(named * 3 / 2) <= 10, "{dear} against {named}");
    }

    #[test]
    fn the_fence_pays_half_less_for_unnamed_stones_and_less_again_for_a_glut() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Fence);
        haggled(&mut w, Trader::Fence, 50);
        let chalice = |w: &mut World| {
            give(
                w,
                Find {
                    make: Some(Make::Silver),
                    ..Find::plain(ItemKind::Chalice)
                },
            )
        };
        let first = chalice(&mut w);
        assert_eq!(w.bid(Trader::Fence, first).unwrap().0, 200, "half of 40");
        let before = w.purse();
        let events = w.perform(Action::Deal(Deal::Sell(Trader::Fence, first)));
        assert!(messages(&events).contains("for 20 silver"));
        assert_eq!(w.purse(), before + 200);
        assert_eq!(w.camp.fenced, 20);
        assert_eq!(carries(&w, ItemKind::Chalice), 0);

        // The second cup of the visit pays 5 in the hundred less, and so
        // on down to 30 less.
        let second = chalice(&mut w);
        assert_eq!(w.bid(Trader::Fence, second).unwrap().0, 190);
        w.camp.sold = vec![(ItemKind::Chalice, 9)];
        assert_eq!(w.bid(Trader::Fence, second).unwrap().0, 140);

        // A ruby nobody has named sells for half of what he would pay.
        let ruby = give(
            &mut w,
            Find {
                gem: Some(GemKind::Ruby),
                ..Find::plain(ItemKind::Gem)
            },
        );
        assert!(!w.item(ruby).identified);
        assert_eq!(w.bid(Trader::Fence, ruby).unwrap().0, 750);
        let price = w
            .offers(Trader::Fence)
            .into_iter()
            .find(|o| o.deal == Deal::Identify(ruby))
            .unwrap()
            .price;
        assert_eq!(price, Some(300), "a tenth of its worth");
        // Named, it is worth the telling.
        w.camp.banked = 300;
        w.perform(Action::Deal(Deal::Identify(ruby)));
        assert!(w.item(ruby).identified);
        assert_eq!(w.bid(Trader::Fence, ruby).unwrap().0, 1500);
        // Coins are money, not goods.
        let coin = w.carried_coins()[0];
        assert_eq!(w.bid(Trader::Fence, coin), None);
        // The market has forgotten by the next visit.
        w.travel(&mut Vec::new());
        w.travel(&mut Vec::new());
        assert!(w.camp.sold.is_empty() && w.camp.haggled.is_empty());
    }

    fn share_trip() -> (World, usize) {
        use crate::burglars::{Offer, Partner};
        let mut w = camp(7, Background::Thief);
        w.no_wandering = true;
        w.repute = 1;
        w.player_mut().pos = w.camp_walkers()[0].pos.offset(0, 1);
        w.refresh_sight();
        let p = Partner::Walker(w.camp.visit, 0);
        w.perform(Action::BargainWith(p, Offer::JoinForShare(15)));
        let h = w.hands_out()[0];
        w.travel(&mut vec![]);
        assert!(!w.at_camp());
        (w, h)
    }

    fn pick_up(w: &mut World, find: Find) -> ItemId {
        let id = w.put(find, ItemLocation::Ground(w.player().pos)).unwrap();
        w.perform(Action::Interact(
            InteractionTarget::Item(id),
            Interaction::Take,
        ));
        assert_ne!(w.item(id).location, ItemLocation::Ground(w.player().pos));
        id
    }

    fn signpost(w: &mut World) -> crate::StructureId {
        let (id, post) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Signpost && s.pos.level == w.player().pos.level)
            .unwrap();
        w.player_mut().pos = w.free_near(post.pos, 1).unwrap();
        w.refresh_sight();
        assert!(w.by_signpost());
        id
    }

    #[test]
    fn the_counter_and_the_buyer_agree_on_exactly_one_reserved_mask() {
        let mut w = camp(7, Background::Thief);
        w.region = Some(crate::region::Region::new(7));
        beside(&mut w, Trader::Collector);
        let first = give(&mut w, Find::made(ItemKind::BurialMask, Make::Copper));
        let spare = give(&mut w, Find::made(ItemKind::BurialMask, Make::Silver));
        assert_eq!(w.story().open, None);
        for trader in [Trader::Fence, Trader::Collector] {
            assert!(w.bid(trader, first).is_none());
            assert_eq!(
                w.bid_refusal(trader, first),
                Some(crate::story::words().patron.not_sold.as_str())
            );
            let price = w.bid(trader, spare).unwrap().0;
            assert_eq!(w.reckon(trader, &[], &[spare, first]).selling, price);
        }
        let before = w.funds();
        let events = w.perform(Action::Deal(Deal::Sell(Trader::Collector, first)));
        assert!(messages(&events).contains(&crate::story::words().patron.not_sold));
        assert_eq!(w.funds(), before);
        w.camp.fenced = 200;
        w.story_settle(&mut vec![]);
        assert_eq!(w.story().open, Some(1));
        assert!(w.promised(first) && !w.promised(spare));
        let mut delivered = w.clone();
        beside(&mut delivered, Trader::Patron);
        delivered.perform(Action::Deal(Deal::Errand(1)));
        assert_eq!(delivered.item(first).location, ItemLocation::Gone);
        assert!(delivered.bid(Trader::Collector, spare).is_some());
        let jar = give(&mut delivered, Find::plain(ItemKind::OrganJar));
        assert!(delivered.promised(jar));

        w.strike_basket(Trader::Collector, &[], &[spare, first]);
        assert!(w.carried_items().contains(&first));
        assert_eq!(w.item(spare).location, ItemLocation::Gone);
    }

    #[test]
    fn a_reserved_mask_is_excluded_even_from_an_old_partners_claim() {
        use crate::silver::Answer;
        // Simulate a save that already counted the mask before the summons.
        let (mut w, h) = share_trip();
        let mask = pick_up(&mut w, Find::made(ItemKind::BurialMask, Make::Copper));
        let ring = pick_up(&mut w, Find::made(ItemKind::Ring, Make::Silver));
        w.travel(&mut vec![]);
        signpost(&mut w);
        assert!(w.offer_find(h, mask).is_some());
        let value = w.kept_lots(h).into_iter().find(|r| r.0 == mask).unwrap().2;
        w.region = Some(crate::region::Region::new(7));
        assert!(w.offer_find(h, mask).is_none());
        assert!(w.offer_find(h, ring).is_some());
        let due = w.goods_due(h);
        w.perform(Action::KeepFinds(h, due, Answer::Give(mask, value)));
        assert!(w.carried_items().contains(&mask));
        assert!(w.offer_find(h, ring).is_some());
    }

    #[test]
    fn unsold_finds_stop_departure_until_paid_and_are_not_charged_again_at_sale() {
        use crate::dialogue::Topic;
        use crate::silver::Answer;
        let (mut w, h) = share_trip();
        let ring = pick_up(&mut w, Find::made(ItemKind::Ring, Make::Silver));
        let cup = pick_up(&mut w, Find::made(ItemKind::Goblet, Make::Silver));
        w.perform(Action::MoveItem(
            ring,
            crate::ItemDest::Equip(crate::EquipSlot::Trinket),
        ));
        w.travel(&mut vec![]);
        beside(&mut w, Trader::Fence);
        let before = w.funds();
        let bill = w.reckon(Trader::Fence, &[], &[cup]);
        assert!(bill.shares > 0);
        w.perform(Action::Deal(Deal::Sell(Trader::Fence, cup)));
        assert_eq!(w.funds(), before + bill.selling - bill.shares);
        assert_eq!(w.kept_value(h), 100);
        let post = signpost(&mut w);
        let go = Action::Interact(InteractionTarget::Structure(post), Interaction::Travel);
        let now = w.turn();
        let question = Topic::Goods(h, None);
        assert!(w.perform(go).contains(&Event::Dialogue(question.clone())));
        assert_eq!(w.turn(), now);
        assert!(w.at_camp() && w.cannot_retire().is_some());
        assert!(w.dialogue(&question).unwrap().line.contains("silver ring"));
        assert!(w.dialogue(&Topic::Appraisal(h, 0)).unwrap().replies[0]
            .words
            .contains("silver ring"));
        assert!(w.perform(Action::KeepFinds(h, 1, Answer::Pay)).is_empty());
        let before = w.funds();
        let pay = Action::KeepFinds(h, 15, Answer::Pay);
        assert!(w.perform(pay).contains(&Event::Paid));
        assert!(w.perform(pay).is_empty());
        assert_eq!(w.funds(), before - 15);
        assert!(w.goods_question().is_none());
        let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        beside(&mut w, Trader::Goldsmith);
        let before = w.funds();
        let bill = w.reckon(Trader::Goldsmith, &[], &[ring]);
        assert!(bill.selling > 0 && bill.shares == 0);
        w.perform(Action::Deal(Deal::Sell(Trader::Goldsmith, ring)));
        assert_eq!(w.funds(), before + bill.selling);
        signpost(&mut w);
        w.perform(go);
        assert!(!w.at_camp());
    }

    #[test]
    fn only_a_bag_brought_home_counts_and_stashing_it_in_camp_keeps_the_claim() {
        let (mut w, h) = share_trip();
        let bag = w.player().equipment[crate::EquipSlot::Bag.index()].unwrap();
        let ring = pick_up(&mut w, Find::made(ItemKind::Ring, Make::Gold));
        let pack = w.player_bag().unwrap();
        let drop = Action::MoveItem(bag, crate::ItemDest::Ground);
        w.perform(drop);
        assert_eq!(w.item(ring).location, ItemLocation::Container(pack));
        let mut left = w.clone();
        left.travel(&mut vec![]);
        assert!(left.goods_question().is_none());
        w.perform(Action::MoveItem(
            bag,
            crate::ItemDest::Equip(crate::EquipSlot::Bag),
        ));
        w.travel(&mut vec![]);
        assert_eq!(w.goods_due(h), 45);
        w.perform(drop);
        assert_eq!(w.goods_due(h), 45);
        assert_eq!(w.item(ring).location, ItemLocation::Container(pack));
        signpost(&mut w);
        w.perform(Action::KeepFinds(h, 45, crate::silver::Answer::Credit));
        assert_eq!(w.hire.owed, 45);
        assert_eq!(w.hire.shunned, 0);
    }

    #[test]
    fn payment_in_kind_is_confirmed_and_does_not_short_another_burglar() {
        use crate::dialogue::Topic;
        use crate::silver::Answer;
        let (mut w, h) = share_trip();
        let at = w.free_near(w.player().pos, 1).unwrap();
        let actor = w.spawn_actor(crate::Trade::Porter.kind(), at).unwrap();
        let other = w.sign_burglar(actor, "Porter".into(), crate::Trade::Porter, 0, &mut vec![]);
        w.loot_shares.insert(other, 20);
        let ring = pick_up(&mut w, Find::made(ItemKind::Ring, Make::Silver));
        let cup = pick_up(&mut w, Find::made(ItemKind::Chalice, Make::Silver));
        let ordinary = pick_up(&mut w, Find::plain(ItemKind::Bandage));
        w.travel(&mut vec![]);
        signpost(&mut w);
        assert_eq!(w.kept_value(h), 300);
        let before = w.funds();
        assert!(w.dialogue(&Topic::OfferFind(h, ordinary)).is_none());
        assert!(w
            .dialogue(&Topic::OfferFind(h, ring))
            .unwrap()
            .line
            .contains("change"));
        assert!(w
            .perform(Action::KeepFinds(h, 45, Answer::Give(ring, 1)))
            .is_empty());
        assert!(w
            .perform(Action::KeepFinds(h, 45, Answer::Give(ordinary, 100)))
            .is_empty());
        assert!(w.carried_items().contains(&ring));
        let give = Action::KeepFinds(h, 45, Answer::Give(ring, 100));
        assert!(w
            .perform(give)
            .iter()
            .any(|e| matches!(e, Event::Dialogue(Topic::Goods(_, Some(_))))));
        assert!(w.perform(give).is_empty());
        assert_eq!(w.item(ring).location, ItemLocation::Gone);
        assert!(w.carried_items().contains(&cup));
        assert_eq!(w.funds(), before);
        assert_eq!(w.goods_question(), Some(Topic::Goods(other, None)));
        assert_eq!(w.goods_due(other), 60);
        assert!(w.dialogue(&Topic::OfferFind(other, ring)).is_none());
        w.perform(Action::KeepFinds(other, 60, Answer::Pay));
        assert_eq!(w.funds(), before - 60);
        assert!(w.goods_question().is_none());
    }

    #[test]
    fn split_gems_only_the_new_units_owe_a_cut_even_after_merging() {
        let (mut w, h) = share_trip();
        let gem = Find::plain(ItemKind::Gem);
        let old = give(&mut w, gem);
        pick_up(&mut w, Find { count: 3, ..gem });
        assert_eq!(w.item(old).count, 4);
        w.perform(Action::Split(old));
        assert_eq!(w.item(old).count, 2);
        w.travel(&mut vec![]);
        assert_eq!(w.kept_value(h), 300);
        let before = w.funds();
        signpost(&mut w);
        w.perform(Action::KeepFinds(h, 45, crate::silver::Answer::Pay));
        assert_eq!(w.funds(), before - 45);
        assert_eq!(w.unpaid_price(h, old, 200), 100);
    }

    #[test]
    fn a_failed_goods_bluff_persists_and_a_refusal_is_a_single_debt() {
        use crate::silver::Answer;
        let (mut base, h) = share_trip();
        pick_up(&mut base, Find::made(ItemKind::Chalice, Make::Silver));
        base.travel(&mut vec![]);
        signpost(&mut base);
        let (funds, rep) = (base.funds(), base.repute());
        let action = Action::KeepFinds(h, 30, Answer::Bluff);
        let mut seen = [false; 2];
        for seed in 0..100 {
            let mut w = base.clone();
            w.play_rng = crate::rng::Rng::new(seed);
            let e = w.perform(action);
            let won = e
                .iter()
                .find_map(|e| {
                    if let Event::Check(c) = e {
                        Some(c.success)
                    } else {
                        None
                    }
                })
                .unwrap();
            seen[won as usize] = true;
            let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
            assert!(w.perform(action).is_empty());
            if won {
                assert_eq!(w.funds(), funds - 15);
                assert!(w.goods_question().is_none());
            } else {
                assert_eq!((w.funds(), w.repute()), (funds, rep - 1));
                let refuse = Action::KeepFinds(h, 30, Answer::Refuse);
                w.perform(refuse);
                assert!(w.perform(refuse).is_empty());
                assert_eq!((w.hire.owed, w.hire.shunned, w.repute()), (30, 3, rep - 1));
            }
            if seen == [true, true] {
                break;
            }
        }
        assert_eq!(seen, [true, true]);
    }

    #[test]
    fn a_burglars_share_survives_the_night_and_only_splits_return_sales() {
        use crate::burglars::{Offer, Partner};
        let mut w = camp(7, Background::Thief);
        w.no_wandering = true;
        w.repute = 1;
        let pos = w.camp_walkers()[0].pos;
        w.player_mut().pos = pos.offset(0, 1);
        w.refresh_sight();
        let p = Partner::Walker(w.camp.visit, 0);
        let purse = w.purse();
        w.perform(Action::BargainWith(p, Offer::JoinForShare(15)));
        assert_eq!(w.purse(), purse);
        let h = w.hands_out()[0];
        assert!(w.sale_shares(1000, None).next().is_none());
        w.travel(&mut Vec::new());
        assert!(!w.at_camp());
        let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        w.skip(
            crate::light::DAY_TURNS + crate::light::NIGHT_TURNS,
            &mut Vec::new(),
        );
        let mut events = Vec::new();
        w.travel(&mut events);
        assert!(w.at_camp());
        assert_eq!(w.hire.owed, 0);
        assert_eq!(w.hire.hands[h].lot, crate::Lot::Gone);
        assert!(messages(&events).contains("15%"));
        let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        for (buyer, kind) in [
            (Trader::Fence, ItemKind::Goblet),
            (Trader::Goldsmith, ItemKind::Ring),
            (Trader::Collector, ItemKind::Figurine),
        ] {
            beside(&mut w, buyer);
            let id = give(&mut w, Find::plain(kind));
            let gross = w.bid(buyer, id).unwrap().0;
            let cut = gross * 15 / 100;
            let bill = w.reckon(buyer, &[], &[id]);
            assert_eq!(
                (bill.selling, bill.shares, bill.net()),
                (gross, cut, i64::from(cut) - i64::from(gross))
            );
            let before = w.funds();
            let e = w.perform(Action::Deal(Deal::Sell(buyer, id)));
            assert_eq!(w.funds(), before + gross - cut);
            assert!(messages(&e).contains("15%"));
        }
        beside(&mut w, Trader::Fence);
        let lots = [
            give(&mut w, Find::plain(ItemKind::Bowl)),
            give(&mut w, Find::plain(ItemKind::Bowl)),
        ];
        let bill = w.reckon(Trader::Fence, &[], &lots);
        let before = w.funds();
        w.strike_basket(Trader::Fence, &[], &lots);
        assert_eq!(i64::from(before) - i64::from(w.funds()), bill.net());
        w.travel(&mut Vec::new());
        assert!(w.loot_shares.is_empty());
        assert!(w.sale_shares(1000, None).next().is_none());
    }

    #[test]
    fn roadside_buyers_have_opposite_superstitions_and_pay_for_cheap_finds() {
        let mut w = camp(7, Background::Thief);
        let figure = give(&mut w, Find::plain(ItemKind::Figurine));
        let ring = give(&mut w, Find::plain(ItemKind::Ring));
        for (buyer, wanted, feared, price) in [
            (Trader::Collector, figure, ring, 30),
            (Trader::Goldsmith, ring, figure, 20),
        ] {
            beside(&mut w, buyer);
            assert!(w.trades_goods(buyer) && w.wares(buyer).is_empty());
            let lines = buyer.specialty().unwrap();
            assert_eq!(lines.lines().count(), 2);
            assert!(lines.lines().all(|l| l.chars().count() <= 44));
            assert_eq!(w.bid(buyer, wanted).unwrap().0, price);
            assert!(price > w.bid(Trader::Fence, wanted).unwrap().0);
            assert!(w.bid_refusal(buyer, wanted).is_none());
            assert!(w.bid(buyer, feared).is_none());
            let why = w.bid_refusal(buyer, feared).unwrap();
            let before = w.funds();
            let events = w.perform(Action::Deal(Deal::Sell(buyer, feared)));
            assert!(messages(&events).contains(why));
            assert_eq!(w.funds(), before);
            assert!(w.carried_items().contains(&feared));
            assert_eq!(w.bargain_struck(buyer), None);
            w.talk(buyer, &mut Vec::new());
            let rate = w.bargain_struck(buyer).unwrap();
            assert!((70..=90).contains(&rate));
            let mut again = Vec::new();
            w.talk(buyer, &mut again);
            assert!(!again.iter().any(|e| matches!(e, Event::Check(_))));
            assert_eq!(w.bargain_struck(buyer), Some(rate));
        }
        assert!(w.bid_refusal(Trader::Fence, figure).is_none());
        assert!(Trader::Fence.specialty().is_none());
    }

    #[test]
    fn the_goldsmith_cannot_name_an_unidentified_stone_by_its_price() {
        let mut w = camp(7, Background::Thief);
        let goldsmith = Trader::Goldsmith;
        beside(&mut w, goldsmith);
        for kind in [ItemKind::Gem, ItemKind::GemRing, ItemKind::GemNecklace] {
            let id = give(
                &mut w,
                Find {
                    gem: Some(GemKind::Amber),
                    ..Find::plain(kind)
                },
            );
            let unseen = w.bid(goldsmith, id).unwrap();
            assert!(unseen.1.contains(&text().camp.unknown_stone));
            w.items[id.0 as usize].gem = Some(GemKind::Ruby);
            assert_eq!(w.bid(goldsmith, id).unwrap(), unseen);
            w.items[id.0 as usize].identified = true;
            let named = w.bid(goldsmith, id).unwrap();
            assert!(named.0 > unseen.0 && named.0 > w.bid(Trader::Fence, id).unwrap().0);
            assert!(!named.1.contains(&text().camp.unknown_stone));
            haggled(&mut w, goldsmith, 90);
            assert!(w.bid(goldsmith, id).unwrap().0 > named.0);
            w.camp.haggled.clear();
        }
    }

    #[test]
    fn specialist_buybacks_reverse_silver_growth_and_standing_without_flooding_the_fence() {
        let mut w = camp(7, Background::Thief);
        let buyer = Trader::Collector;
        beside(&mut w, buyer);
        let mask = give(
            &mut w,
            Find {
                make: Some(Make::Gold),
                ..Find::plain(ItemKind::BurialMask)
            },
        );
        let before = w.funds();
        let price = w.bid(buyer, mask).unwrap().0;
        assert_eq!(w.reckon(buyer, &[], &[mask]).selling, price);
        w.strike_basket(buyer, &[], &[mask]);
        assert_eq!(w.funds(), before + price);
        assert_eq!(w.camp.fenced, price / 10);
        assert!(w.camp.sold.is_empty());
        assert_eq!(w.esteem(buyer), crate::rumour::rules().standing_most);
        assert_eq!(w.esteem(Trader::Fence), 0);
        let buy_back = Deal::BuyBack(buyer, mask);
        assert_eq!(w.reckon(buyer, &[buy_back], &[]).buying, price);
        assert!(w.wares(Trader::Goldsmith).is_empty());
        w.strike_basket(buyer, &[buy_back], &[]);
        assert_eq!(w.funds(), before);
        assert_eq!(w.camp.fenced, 0);
        assert_eq!(w.esteem(buyer), 0);
        assert_eq!(w.esteem_mut(buyer).2, 0);
        assert_eq!(w.bid(buyer, mask).unwrap().0, price);
    }

    #[test]
    fn the_smith_buys_sound_arms_and_the_witch_buys_jars() {
        let mut w = camp(7, Background::Thief);
        let sword = |w: &mut World, condition| {
            give(
                w,
                Find {
                    quality: Some(Quality {
                        material: Material::Iron,
                        condition,
                    }),
                    ..Find::plain(ItemKind::Sword)
                },
            )
        };
        let good = sword(&mut w, Condition::Average);
        let rusted = sword(&mut w, Condition::Rusted);
        assert_eq!(
            w.bid(Trader::Smith, good).unwrap().0,
            480,
            "60 in the hundred of 80"
        );
        assert_eq!(w.bid(Trader::Smith, rusted), None);
        assert!(
            w.bid(Trader::Fence, rusted).is_some(),
            "the fence takes anything"
        );
        let jar = give(&mut w, Find::plain(ItemKind::OrganJar));
        assert_eq!(w.bid(Trader::Witch, jar).unwrap().0, 250);
        assert_eq!(w.bid(Trader::Smith, jar), None);
        assert_eq!(w.bid(Trader::Keeper, jar), None);

        // Mending: a quarter of the iron price a step, as far as good.
        beside(&mut w, Trader::Smith);
        w.camp.banked = 1000;
        assert_eq!(w.repair_price(rusted), Some(200));
        w.perform(Action::Deal(Deal::Repair(rusted)));
        assert_eq!(
            w.item(rusted).quality.unwrap().condition,
            Condition::Damaged
        );
        assert_eq!(w.camp.banked + w.purse(), 1000 + 300 - 200);
        w.items[rusted.0 as usize]
            .quality
            .as_mut()
            .unwrap()
            .condition = Condition::Good;
        assert_eq!(w.repair_price(rusted), None, "pristine waits for the town");
        w.camp.fenced = 10_000;
        assert_eq!(w.repair_price(rusted), Some(400));
    }

    #[test]
    fn coin_left_with_the_fence_costs_his_fee_and_comes_back_on_demand() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Fence);
        w.earn(1700, &mut Vec::new());
        assert_eq!(w.purse(), 2000);
        w.perform(Action::Deal(Deal::Deposit));
        assert_eq!((w.purse(), w.camp.banked), (0, 1900));
        w.perform(Action::Deal(Deal::Withdraw(50)));
        assert_eq!((w.purse(), w.camp.banked), (500, 1400));
        // More than he holds is not on offer.
        w.camp.banked = 90;
        let events = w.perform(Action::Deal(Deal::Withdraw(10)));
        assert!(messages(&events).contains("not on offer"));
        assert_eq!(w.camp.banked, 90);
    }

    #[test]
    fn the_bonesetter_heals_for_silver_and_nights() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Bonesetter);
        assert!(w.offers(Trader::Bonesetter).is_empty(), "nothing to treat");
        let wound = |severity| Wound {
            location: Location::Body,
            severity,
            treated: true,
        };
        w.player_mut().health.wounds = vec![wound(Severity::Light), wound(Severity::Serious)];
        w.start_recovery();
        assert!(w.light_wound_due(0).is_some());
        w.player_mut().stamina = 2;
        w.camp.banked = 1000;
        let (price, nights, parts) = w.healing_bill().unwrap();
        assert_eq!((price, nights), (600, 3));
        assert_eq!(parts, [Treatment::Light, Treatment::Serious]);
        let day = |w: &World| w.turn() / (light::DAY_TURNS + light::NIGHT_TURNS);
        let before = day(&w);
        let events = w.perform(Action::Deal(Deal::Heal));
        assert!(
            messages(&events).contains("3 nights later"),
            "{}",
            messages(&events)
        );
        assert!(w.player().health.wounds.is_empty());
        assert!(w.recovery.is_empty());
        assert_eq!(w.player().stamina, w.player().stamina_max());
        assert_eq!(day(&w), before + 3);
        assert!(light::turn_of_day(w.turn()) < 5, "it is dawn");
        assert_eq!(w.funds(), 1000 + 300 - 600);

        // One brought in at death's door walks out with a scar.
        w.player_mut().health.stabilised = true;
        w.player_mut().health.wounds = vec![wound(Severity::Serious); 2];
        let (price, nights, parts) = w.healing_bill().unwrap();
        assert_eq!((price, nights, parts), (1500, 7, vec![Treatment::Mortal]));
        w.camp.banked += 2000;
        w.perform(Action::Deal(Deal::Heal));
        assert_eq!(w.player().health.scars, 1);
        assert!(!w.player().health.stabilised);

        // A healer's own hands take a quarter off at most.
        let mut mage = camp(7, Background::Ranger);
        mage.player_mut().health.wounds = vec![wound(Severity::Light)];
        let healing = mage.player().character.skill(Skill::Healing) as u32;
        assert!(healing > 1);
        assert_eq!(
            mage.healing_bill().unwrap().0,
            whole(100 * (100 - (healing - 1) * 5) / 100)
        );
    }

    #[test]
    fn a_bed_gives_back_stamina_and_takes_off_dread_and_a_night_passes() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Keeper);
        w.perform(Action::Wait);
        w.player_mut().stamina = 1;
        w.player_mut().dread = 5;
        assert!(light::turn_of_day(w.turn()) > 0);
        let events = w.perform(Action::Deal(Deal::Lodge(Lodging::Bed)));
        assert!(
            messages(&events).contains("You sleep"),
            "{}",
            messages(&events)
        );
        assert_eq!(w.player().stamina, w.player().stamina_max());
        assert_eq!(w.player().dread, 3);
        assert_eq!(w.purse(), 280);
        assert!(
            light::turn_of_day(w.turn()) < 5,
            "it is dawn: {}",
            light::turn_of_day(w.turn())
        );
        // The private room waits for the palisade.
        assert!(!w
            .offers(Trader::Keeper)
            .iter()
            .any(|o| o.deal == Deal::Lodge(Lodging::Room)));
        // The fire is free, gives half, and now and then costs a small thing.
        let mut lost = 0;
        for seed in 0..60 {
            let mut w = camp(seed, Background::Thief);
            beside(&mut w, Trader::Keeper);
            w.player_mut().stamina = 0;
            let things = w.carried_items().len();
            w.perform(Action::Deal(Deal::Lodge(Lodging::Fire)));
            assert_eq!(w.player().stamina, w.player().stamina_max() / 2);
            assert_eq!(w.purse() / 10 * 10, w.purse());
            lost += (w.carried_items().len() < things) as u32;
        }
        assert!((3..=20).contains(&lost), "{lost} of 60");
        // Nobody sleeps while they bleed.
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Keeper);
        w.player_mut().health.wounds = vec![Wound {
            location: Location::Body,
            severity: Severity::Serious,
            treated: false,
        }];
        let turn = w.turn();
        let events = w.perform(Action::Deal(Deal::Lodge(Lodging::Bed)));
        assert!(messages(&events).contains("bleeding"));
        assert_eq!(w.turn(), turn);
    }

    #[test]
    fn silver_spent_on_entertainment_becomes_points_and_points_become_ratings() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Keeper);
        w.camp.banked = 5000;
        assert_eq!(w.camp.points, 0);
        w.perform(Action::Deal(Deal::Revel(Revel::BathHouse, 20)));
        assert_eq!((w.camp.points, w.camp.fun), (0, 20));
        w.perform(Action::Deal(Deal::Revel(Revel::Feast, 150)));
        assert_eq!((w.camp.points, w.camp.fun), (1, 70));
        assert!(w.camp.feast);
        w.camp.points = 6;

        // Detection 3 to 4 costs 6 points; one skill step a visit.
        let detection = Rating::Skill(Skill::Detection);
        assert_eq!(w.player().character.skill(Skill::Detection), 3);
        assert_eq!(w.raise_cost(detection), Some(6));
        let events = w.perform(Action::Deal(Deal::Raise(detection)));
        assert!(events.contains(&Event::Advanced));
        assert_eq!(w.player().character.skill(Skill::Detection), 4);
        assert_eq!(w.camp.points, 0);
        w.camp.points = 20;
        let events = w.perform(Action::Deal(Deal::Raise(Rating::Skill(Skill::Lore))));
        assert!(
            messages(&events).contains("One step of each kind"),
            "{}",
            messages(&events)
        );
        // An attribute step is its own allowance.
        let strength = w.player().character.attribute(Attribute::Strength);
        w.perform(Action::Deal(Deal::Raise(Rating::Attribute(
            Attribute::Strength,
        ))));
        assert_eq!(
            w.player().character.attribute(Attribute::Strength),
            strength + 1
        );
        // The next visit allows another.
        w.travel(&mut Vec::new());
        w.travel(&mut Vec::new());
        beside(&mut w, Trader::Keeper);
        let lore = w.player().character.skill(Skill::Lore);
        w.perform(Action::Deal(Deal::Raise(Rating::Skill(Skill::Lore))));
        assert_eq!(w.player().character.skill(Skill::Lore), lore + 1);
    }

    #[test]
    fn a_critical_success_in_the_field_is_a_lesson_worth_two_points() {
        let mut w = camp(7, Background::Thief);
        let result = check::resolve(
            &w.player().character.clone(),
            Skill::Might,
            check::Difficulty::Hard,
            Vec::new(),
            (6, 6),
        );
        // At camp nothing is learned.
        assert!(w.learn_from(&[Event::Check(result.clone())]).is_empty());
        w.travel(&mut Vec::new());
        let told = w.learn_from(&[Event::Check(result.clone())]);
        assert_eq!(told.len(), 1);
        assert_eq!(w.camp.lessons, [Skill::Might]);
        assert!(
            w.learn_from(&[Event::Check(result)]).is_empty(),
            "one lesson a skill"
        );
        w.travel(&mut Vec::new());
        let might = Rating::Skill(Skill::Might);
        // Might 1 to 2 costs 2: with the lesson, the least a step can cost.
        assert_eq!(w.raise_cost(might), Some(1));
        w.camp.points = 1;
        beside(&mut w, Trader::Keeper);
        w.perform(Action::Deal(Deal::Raise(might)));
        assert_eq!(w.player().character.skill(Skill::Might), 2);
        assert!(w.camp.lessons.is_empty(), "the lesson is spent");
        assert_eq!(w.raise_cost(might), Some(4));
    }

    #[test]
    fn the_keeper_charges_only_for_an_order_that_can_be_served() {
        let mut w = camp(7, Background::Thief);
        let order = |w: &mut World, fare| w.perform(Action::Deal(Deal::Order(fare)));
        let item = |w: &World, kind| {
            w.carried_items()
                .into_iter()
                .find(|&id| w.item(id).kind == kind)
                .unwrap()
        };
        let skin = item(&w, ItemKind::Waterskin);
        let start = (w.funds(), w.turn());
        order(&mut w, Fare::Mug);
        assert_eq!((w.funds(), w.turn()), start, "not at the counter");
        beside(&mut w, Trader::Keeper);
        for choice in [Fare::RefillMug, Fare::Beer, Fare::Water] {
            assert!(!order(&mut w, choice).contains(&Event::Paid));
            assert_eq!((w.funds(), w.turn()), start, "{choice:?} refused");
        }
        assert!(order(&mut w, Fare::Mug).contains(&Event::Paid));
        let mug = item(&w, ItemKind::WoodenMug);
        assert_eq!(
            (w.item(mug).fuel, w.mood()),
            (1, 0),
            "buying is not drinking"
        );
        assert!(!order(&mut w, Fare::RefillMug).contains(&Event::Paid));
        w.perform(Action::UseItem(mug));
        assert_eq!((w.item(mug).fuel, w.mood()), (0, 1));
        assert!(order(&mut w, Fare::RefillMug).contains(&Event::Paid));
        assert_eq!((w.item(mug).fuel, carries(&w, ItemKind::WoodenMug)), (1, 1));
        assert_eq!(w.funds(), start.0 - 30);
        w.items[skin.0 as usize].fuel = 1;
        assert!(!order(&mut w, Fare::Beer).contains(&Event::Paid));
        order(&mut w, Fare::EmptySkin);
        w.perform(Action::Wait);
        assert_eq!(w.item(skin).fuel, 0);
        assert!(order(&mut w, Fare::Beer).contains(&Event::Paid));
        let drinks = crate::provisions::rules().skin_drinks;
        assert_eq!(
            (w.item(skin).kind, w.item(skin).fuel),
            (ItemKind::BeerSkin, drinks)
        );
        assert!(!order(&mut w, Fare::Beer).contains(&Event::Paid));
        for _ in 0..drinks {
            w.perform(Action::UseItem(skin));
        }
        assert_eq!(
            (w.item(skin).kind, w.item(skin).fuel),
            (ItemKind::Waterskin, 0)
        );
        assert_eq!((w.funds(), w.mood()), (start.0 - 70, 1));
        w.camp.debt = 5;
        w.camp.debt_visits = 3;
        assert!(!order(&mut w, Fare::Beer).contains(&Event::Paid));
        order(&mut w, Fare::Water);
        assert_eq!(
            (w.item(skin).fuel, w.funds(), w.camp.debt),
            (drinks, start.0 - 70, 5)
        );
        assert_eq!(w.camp.fun, 0);
    }

    #[test]
    fn the_three_plates_show_the_real_gain_and_only_upgrades_lift_mood() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Keeper);
        w.player_mut().dread = 6;
        for (fare, cost, mood, dread) in [
            (Fare::Broth, 5, -1, 1),
            (Fare::HotMeal, 10, 1, 1),
            (Fare::Roast, 40, 2, 3),
            (Fare::HotMeal, 10, 2, 1),
        ] {
            let deal = if fare == Fare::HotMeal {
                Deal::Meal
            } else {
                Deal::Order(fare)
            };
            let before = w.funds();
            let offered = w
                .offers(Trader::Keeper)
                .into_iter()
                .find(|r| r.deal == deal)
                .unwrap();
            assert!(offered.live && offered.note.contains(&w.meal_note(fare, dread)));
            assert!(w.perform(Action::Deal(deal)).contains(&Event::Paid));
            assert_eq!((before - w.funds(), w.mood()), (cost, mood));
            assert_eq!(w.player().character.mood_check(), mood.signum());
        }
        assert_eq!(w.player().dread, 0);
        assert!(w.pay(w.funds(), &mut Vec::new()));
        let before = w.turn();
        assert!(!w
            .perform(Action::Deal(Deal::Order(Fare::Roast)))
            .contains(&Event::Paid));
        assert_eq!(w.turn(), before);
    }

    #[test]
    fn a_late_cut_survives_a_short_sleep_and_heals_on_the_road() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Keeper);
        let day = light::DAY_TURNS + light::NIGHT_TURNS;
        let mut events = Vec::new();
        w.skip(day - 10, &mut events);
        w.add_wound(Location::Legs, Severity::Light, &mut events);
        w.add_wound(Location::Head, Severity::Serious, &mut events);
        let deadline = w.turn() + day;
        assert_eq!(w.light_wound_due(0), Some(deadline));
        w.perform(Action::Deal(Deal::Lodge(Lodging::Bed)));
        assert_eq!(w.today(), 1);
        assert_eq!(w.player().health.wound_points(), 3);
        w.skip(deadline - w.turn() - 1, &mut events);
        assert_eq!(w.player().health.wound_points(), 3);
        w.skip(1, &mut events);
        assert_eq!(w.player().health.wound_points(), 2);
        assert_eq!(w.player().health.wounds[0].severity, Severity::Serious);
        assert!(messages(&events).contains("legs has healed"));
    }

    #[test]
    fn drinking_can_end_after_dark_or_cross_dawn_without_sleeping() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Keeper);
        let duration = data().camp.drinking_turns;
        let deal = Deal::Revel(Revel::DrinkAndDice, 10);
        let offer = w
            .offers(Trader::Keeper)
            .into_iter()
            .find(|o| o.deal == deal)
            .unwrap();
        assert_eq!(offer.note, "1 hr at the dice table. You stay awake.");
        let round = Action::Deal(deal);
        w.skip(light::DAY_TURNS, &mut Vec::new());
        let lamp = give(&mut w, Find::plain(ItemKind::OilLamp));
        w.items[lamp.0 as usize].fuel = duration as u32 + 10;
        w.items[lamp.0 as usize].lit = true;
        w.player_mut().health.drained = 1;
        w.player_mut().stamina = 1;
        w.perform(round);
        assert_eq!(w.turn(), light::DAY_TURNS + duration);
        assert!(w.item(lamp).lit);
        assert_eq!(w.item(lamp).fuel, 10);
        assert_eq!(w.player().health.drained, 1);
        assert_eq!(w.player().stamina, 1);
        w.skip(w.until_dawn() - duration / 2, &mut Vec::new());
        let before = w.turn();
        w.perform(round);
        assert_eq!((w.turn(), w.today()), (before + duration, 1));
        assert_eq!(w.player().health.drained, 1);
        w.perform(Action::Deal(Deal::Lodge(Lodging::Bed)));
        assert_eq!((w.today(), w.player().health.drained), (2, 0));
    }

    #[test]
    fn a_round_of_drink_and_dice_is_sometimes_remembered() {
        let (mut robbed, mut brawl, mut debt, mut friend, mut won, mut legend, mut quiet) =
            (0, 0, 0, 0, 0, 0, 0);
        for seed in 0..400 {
            let mut w = camp(seed, Background::Thief);
            beside(&mut w, Trader::Keeper);
            w.camp.banked = 3000;
            let before = w.turn();
            let events = w.perform(Action::Deal(Deal::Revel(Revel::DrinkAndDice, 200)));
            let said = messages(&events);
            assert_eq!(w.camp.points - w.camp.legend as u32, 2, "{said}");
            assert!(w.player().health.sore_head, "200 silver is a sore head");
            assert_eq!(
                w.player().health.penalty(),
                1 + w.player().health.wounds.len() as i32
            );
            assert_eq!(w.turn() - before, data().camp.drinking_turns);
            assert_eq!(w.today(), 0, "the table is not a bed");
            if said.contains("Robbed.") {
                robbed += 1;
                assert_eq!(w.purse(), 0);
            } else if said.contains("A brawl.") {
                brawl += 1;
                assert_eq!(w.player().health.wounds.len(), 1);
            } else if said.contains("on the slate") {
                debt += 1;
                assert_eq!(w.camp.debt, 50);
            } else if said.contains("made a friend") {
                friend += 1;
                assert!(w.camp.free_word);
            } else if said.contains("A wager won") {
                won += 1;
                assert_eq!(w.funds(), 3000 + 300 - 2000 + 2000);
            } else if said.contains("A legend.") {
                legend += 1;
                assert_eq!(w.camp.points, 3);
            } else {
                quiet += 1;
            }
        }
        // Doubles come up one round in six, each pair as often as another.
        assert!((300..=360).contains(&quiet), "{quiet}");
        for n in [robbed, brawl, debt, friend, won, legend] {
            assert!((3..=25).contains(&n), "{n}");
        }
        // A sore head clears in time.
        let mut w = camp(1, Background::Thief);
        beside(&mut w, Trader::Keeper);
        w.camp.banked = 3000;
        w.perform(Action::Deal(Deal::Revel(Revel::DrinkAndDice, 200)));
        w.player_mut().health.wounds.clear();
        for _ in 0..data().camp.sore_head_turns {
            w.perform(Action::Wait);
        }
        assert!(!w.player().health.sore_head);
        // A small round has no wager.
        let mut w = camp(1, Background::Thief);
        beside(&mut w, Trader::Keeper);
        let events = w.perform(Action::Deal(Deal::Revel(Revel::DrinkAndDice, 10)));
        assert!(!w.player().health.sore_head);
        assert_eq!((w.camp.points, w.camp.fun, w.purse()), (0, 10, 200));
        assert!(!messages(&events).contains("Robbed"));
    }

    #[test]
    fn a_debt_is_paid_off_the_top_and_bars_the_door_after_three_visits() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Keeper);
        w.camp.debt = 50;
        // Too poor to clear it: the meal is served and the debt stands.
        w.perform(Action::Deal(Deal::Meal));
        assert_eq!((w.camp.debt, w.purse()), (50, 290));
        for _ in 0..3 {
            w.travel(&mut Vec::new());
            w.travel(&mut Vec::new());
        }
        beside(&mut w, Trader::Keeper);
        let events = w.perform(Action::Deal(Deal::Meal));
        assert!(messages(&events).contains("debt"), "{}", messages(&events));
        assert_eq!(w.purse(), 290);
        // The fire is still free.
        assert!(w
            .offers(Trader::Keeper)
            .iter()
            .any(|o| o.deal == Deal::Lodge(Lodging::Fire) && o.live));
        // With silver in hand the next thing bought clears it.
        w.camp.debt_visits = 0;
        w.camp.banked = 1000;
        w.perform(Action::Deal(Deal::Meal));
        assert_eq!(w.camp.debt, 0);
        assert_eq!(w.funds(), 1000 + 290 - 10 - 500);
    }

    #[test]
    fn rumours_name_a_mound_and_are_true_about_as_often_as_they_cost() {
        use crate::rumour::Topic;
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Diggers);
        w.camp.banked = 100_000;
        assert!(!w.mounds.is_empty());
        let events = w.perform(Action::Deal(Deal::Rumour(RumourTier::TavernTalk)));
        let said = messages(&events);
        assert!(said.contains("The old diggers: \""), "{said}");
        assert!(!said.contains('{'), "{said}");
        assert_eq!(w.camp.rumours.len(), 1);
        assert_eq!(w.funds(), 100_000 + 300 - 100);

        // Of what can be true or false, what share is true.
        let share = |tier: RumourTier| {
            let mut w = camp(11, Background::Thief);
            beside(&mut w, Trader::Diggers);
            w.camp.banked = 1_000_000;
            for _ in 0..400 {
                w.camp.told = 0;
                w.perform(Action::Deal(Deal::Rumour(tier)));
            }
            assert_eq!(w.camp.rumours.len(), 400);
            // What was said of a mound is so exactly when the rumour is
            // marked true.
            let mut mounds = 0;
            for r in w.camp.rumours.iter().filter(|r| r.topic == Topic::Mound) {
                mounds += 1;
                let state = w.mounds[r.mound].1;
                assert_eq!(
                    r.text.to_lowercase().contains(rumoured(state)),
                    r.truth,
                    "{}",
                    r.text
                );
                assert_eq!(
                    r.text.contains("paces"),
                    tier == RumourTier::DiggersWord,
                    "{}",
                    r.text
                );
            }
            assert!(mounds > 50, "{mounds} about mounds");
            let judged: Vec<&Rumour> = w
                .camp
                .rumours
                .iter()
                .filter(|r| !matches!(r.topic, Topic::Talk | Topic::Story))
                .collect();
            judged.iter().filter(|r| r.truth).count() * 100 / judged.len()
        };
        let talk = share(RumourTier::TavernTalk);
        let word = share(RumourTier::DiggersWord);
        assert!(
            (62..=78).contains(&talk),
            "{talk} in the hundred at 14 in 20"
        );
        assert!(
            (79..=91).contains(&word),
            "{word} in the hundred at 17 in 20"
        );

        // A word owed is a word free, and is not one of the three.
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Diggers);
        w.camp.free_word = true;
        w.perform(Action::Deal(Deal::Rumour(RumourTier::DiggersWord)));
        assert_eq!(w.purse(), 300);
        assert!(!w.camp.free_word);
        assert_eq!((w.camp.rumours.len(), w.camp.told), (1, 0));
    }

    #[test]
    fn a_stall_bought_out_costs_more_and_some_things_are_dear_or_cheap() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Smith);
        haggled(&mut w, Trader::Smith, 0);
        w.camp.banked = 1_000_000;
        let row = stock_row(Trader::Smith, ItemKind::Sword, Some(Material::Iron));
        let list = w.buy_price(row as usize).unwrap();
        // Three at the price, and each one after 5 in the hundred more,
        // to 30 more.
        let mut paid = Vec::new();
        for _ in 0..11 {
            paid.push(w.buy_price(row as usize).unwrap());
            w.perform(Action::Deal(Deal::Buy(row)));
        }
        let over: Vec<u32> = paid
            .iter()
            .map(|p| (p * 100 + list / 2) / list - 100)
            .collect();
        assert_eq!(over, vec![0, 0, 0, 5, 10, 15, 20, 25, 30, 30, 30]);
        // Another thing on the same stall is not dearer for it.
        let other = stock_row(Trader::Smith, ItemKind::Dagger, Some(Material::Iron));
        assert_eq!(w.scarcity(other as usize), 0);
        // The stall is full again on the next visit.
        w.camp.bought.clear();
        assert_eq!(w.buy_price(row as usize), Some(list));

        // What is dear this visit and what is cheap.
        w.camp.dear = Some(row);
        assert_eq!(w.buy_price(row as usize), Some(whole(list * 120 / 100)));
        w.camp.dear = None;
        w.camp.cheap = Some(row);
        let cheap = w.buy_price(row as usize).unwrap();
        assert_eq!(cheap, whole(list * 85 / 100));
        // Even cheap and talked down, it is not worth carrying across
        // the camp to sell.
        haggled(&mut w, Trader::Smith, -data().camp.buying.most);
        let least = w.buy_price(row as usize).unwrap();
        w.camp.bought.clear();
        w.perform(Action::Deal(Deal::Buy(row)));
        let sword = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Sword)
            .unwrap();
        haggled(&mut w, Trader::Fence, data().camp.fence.most);
        assert!(w.bid(Trader::Smith, sword).unwrap().0 < least);
        beside(&mut w, Trader::Fence);
        assert!(w.bid(Trader::Fence, sword).is_none_or(|(p, _)| p < least));

        // Coming into camp sets the two, and says so at the gate.
        let mut events = Vec::new();
        w.camp_stirs(&mut events);
        let said = messages(&events);
        assert!(
            said.contains("Word at the gate") && said.contains("going cheap"),
            "{said}"
        );
        assert!(w.camp.dear.is_some() && w.camp.cheap.is_some() && w.camp.dear != w.camp.cheap);
    }

    #[test]
    fn teaching_stock_is_available_but_never_displaces_the_supply_bargains() {
        let mut w = camp(7, Background::Mage);
        let stock = &data().camp.stock;
        let texts = stock
            .iter()
            .enumerate()
            .filter(|(_, row)| row.item.spell_text())
            .collect::<Vec<_>>();
        assert_eq!(texts.len(), 4);
        for (i, row) in texts {
            assert_eq!(row.trader, Trader::Witch);
            assert!(w.buy_price(i).is_some());
        }
        for _ in 0..64 {
            w.camp_stirs(&mut vec![]);
            for index in [w.camp.dear.unwrap(), w.camp.cheap.unwrap()] {
                assert!(!stock[index as usize].item.spell_text());
            }
        }
    }

    #[test]
    fn the_camp_remembers_good_custom_bad_debts_and_the_marks() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Smith);
        haggled(&mut w, Trader::Smith, 0);
        w.camp.banked = 1_000_000;
        assert_eq!(w.esteem(Trader::Smith), 0);
        // Two hundred silver of business is a step, and three steps is
        // as far as it goes.
        let row = stock_row(Trader::Smith, ItemKind::Sword, Some(Material::Iron));
        let mut said = String::new();
        let mut spent = 0;
        while w.esteem(Trader::Smith) == 0 {
            let before = w.funds();
            said = messages(&w.perform(Action::Deal(Deal::Buy(row))));
            spent += before - w.funds();
            w.camp.bought.clear();
        }
        assert!(said.contains("haggling easier"), "{said}");
        assert!((2000..2000 + 1000).contains(&spent), "{spent}");
        for _ in 0..200 {
            w.perform(Action::Deal(Deal::Buy(row)));
            w.camp.bought.clear();
        }
        assert_eq!(w.esteem(Trader::Smith), 3);
        assert_eq!(w.esteem(Trader::Outfitter), 0);
        // It is on the Bargain roll, and it outlives the looter.
        w.camp.haggled.clear();
        let mut events = Vec::new();
        w.talk(Trader::Smith, &mut events);
        let roll = events
            .iter()
            .find_map(|e| match e {
                Event::Check(r) => Some(r.clone()),
                _ => None,
            })
            .expect("a Bargain roll");
        assert!(roll
            .modifiers
            .iter()
            .any(|m| m.label == "a good customer" && m.value == 3));
        assert!(messages(&events).contains("You are known here"));
        // Banking is not business.
        beside(&mut w, Trader::Fence);
        w.perform(Action::Deal(Deal::Deposit));
        assert_eq!(w.esteem(Trader::Fence), 0);

        // A debt left standing costs with the keeper, a visit at a time.
        w.camp.debt = 5;
        w.camp.debt_visits = 2;
        w.camp_stirs(&mut Vec::new());
        assert_eq!(w.esteem(Trader::Keeper), 0);
        w.camp.debt_visits = 3;
        w.camp_stirs(&mut Vec::new());
        w.camp_stirs(&mut Vec::new());
        assert_eq!(w.esteem(Trader::Keeper), -2);
        w.camp.haggled.clear();
        let mut events = Vec::new();
        w.talk(Trader::Keeper, &mut events);
        assert!(messages(&events).contains("looks past you"));

        // The marked are greeted as the marked.
        w.sorcery.marks = 1;
        let mut events = Vec::new();
        w.talk(Trader::Smith, &mut events);
        let said = messages(&events);
        let smith = Trader::Smith.person();
        assert!(
            smith.marked.iter().any(|l| said.contains(l.as_str())),
            "{said}"
        );
    }

    #[test]
    fn the_witch_takes_the_dread_off() {
        let mut w = camp(7, Background::Thief);
        beside(&mut w, Trader::Witch);
        let events = w.perform(Action::Deal(Deal::Cleanse));
        assert!(messages(&events).contains("no dread"));
        w.player_mut().dread = 7;
        w.perform(Action::Deal(Deal::Cleanse));
        assert_eq!((w.player().dread, w.purse()), (0, 0));
    }

    #[test]
    fn the_trail_takes_its_turns_and_nothing_in_the_field_moves_meanwhile() {
        let mut w = camp(7, Background::Thief);
        let creatures =
            |w: &World| -> Vec<GridPos> { w.actors().skip(1).map(|(_, a)| a.pos).collect() };
        let before = creatures(&w);
        let post = |w: &World, level: usize| {
            w.structures()
                .find(|(_, s)| s.kind == StructureKind::Signpost && s.pos.level == level)
                .map(|(id, s)| (id, s.pos))
                .unwrap()
        };
        let camp_level = w.camp().level.unwrap();
        let (sign, at) = post(&w, camp_level);
        // Not from across the camp.
        let events = w.interact(InteractionTarget::Structure(sign), Interaction::Travel);
        assert!(w.at_camp(), "{}", messages(&events));
        w.player_mut().pos = at.offset(-1, 0);
        let turn = w.turn();
        let events = w.interact(InteractionTarget::Structure(sign), Interaction::Travel);
        assert!(events.contains(&Event::Travelled { to_camp: false }));
        assert!(!w.at_camp());
        assert_eq!(w.player().pos, GridPos::new(0, 3, 4));
        assert_eq!(w.turn(), turn + 300);
        let outward = messages(&events);
        assert!(outward.contains("Early morning · 50 min on "));
        assert!(outward.contains("The barrows lie before you."));
        assert!(!outward.contains("turns of daylight"));
        assert_eq!(
            creatures(&w),
            before,
            "nothing took three hundred turns at once"
        );
        // The first step in the field is one turn for everything.
        w.perform(Action::Wait);
        assert_eq!(w.turn(), turn + 301);

        // And home again.
        let (sign, _) = post(&w, 0);
        let events = w.interact(InteractionTarget::Structure(sign), Interaction::Travel);
        assert!(events.contains(&Event::Travelled { to_camp: true }));
        assert!(w.at_camp());
        assert_eq!(w.camp.visit, 2);
        assert_eq!(w.turn(), turn + 601);
        let home = messages(&events);
        assert!(home.contains("Early morning · 50 min on foot."));
        assert!(text().camp.arrival.iter().any(|scene| home.contains(scene)));

        // Not with something at your heels.
        w.fight_on = true;
        let (sign, at) = post(&w, camp_level);
        w.player_mut().pos = at.offset(-1, 0);
        let events = w.interact(InteractionTarget::Structure(sign), Interaction::Travel);
        assert!(messages(&events).contains("at your heels"));
        assert!(w.at_camp());
    }

    #[test]
    fn a_walk_through_dusk_reports_darkness_and_the_arrival_period() {
        let mut w = camp(7, Background::Thief);
        w.skip(light::DAY_TURNS - w.trail_turns() / 2, &mut Vec::new());
        let departure = w.turn();
        assert!(light::daylight_left(departure) > 0);
        let mut events = Vec::new();
        w.travel(&mut events);
        let arrival = messages(&events);
        let elapsed = crate::road::duration(w.turn() - departure);
        assert!(arrival.contains(&format!("Evening · {elapsed} on ")));
        assert!(arrival.contains("You come among the barrows in the dark."));
    }

    #[test]
    fn the_loop_closes_buy_haul_sell_raise_quit_and_continue() {
        use crate::save::{self, Replay};
        let mut w = camp(7, Background::Gravedigger);
        let mut replay = Replay::new(&w);
        fn act(replay: &mut Replay, w: &mut World, action: Action) -> Vec<Event> {
            replay.actions.push(action);
            w.perform(action)
        }
        let folk = |w: &World, trader: Trader| {
            w.structures()
                .find(|(_, s)| s.kind == StructureKind::CampFolk(trader))
                .map(|(id, _)| id)
                .unwrap()
        };
        let post = |w: &World| {
            let level = w.player().pos.level;
            w.structures()
                .find(|(_, s)| s.kind == StructureKind::Signpost && s.pos.level == level)
                .map(|(id, s)| (id, s.pos))
                .unwrap()
        };

        // Buy a crowbar from the smith.
        beside(&mut w, Trader::Smith);
        replay.start = w.clone();
        let smith = folk(&w, Trader::Smith);
        act(
            &mut replay,
            &mut w,
            Action::Interact(InteractionTarget::Structure(smith), Interaction::Talk),
        );
        let crowbar = stock_row(Trader::Smith, ItemKind::Crowbar, Some(Material::Iron));
        act(&mut replay, &mut w, Action::Deal(Deal::Buy(crowbar)));
        assert_eq!(carries(&w, ItemKind::Crowbar), 1);

        // Out to the barrows, and rob what lies about: the field has
        // loot on the ground near the first mound.
        // Breaking into a mound has its own tests: here a goblet has
        // been thrown out of one, a few steps from the trail.
        w.spawn_item(
            ItemKind::Goblet,
            ItemLocation::Ground(GridPos::new(0, 6, 4)),
        )
        .unwrap();
        let (sign, at) = post(&w);
        w.player_mut().pos = at.offset(-1, 0);
        replay.start = w.clone();
        replay.actions.clear();
        act(
            &mut replay,
            &mut w,
            Action::Interact(InteractionTarget::Structure(sign), Interaction::Travel),
        );
        assert!(!w.at_camp());
        let prize = (0..w.items.len() as u32)
            .map(ItemId)
            .find(|i| {
                let item = w.item(*i);
                matches!(item.location, ItemLocation::Ground(p) if p.level == 0)
                    && item.kind == ItemKind::Goblet
            })
            .expect("the goblet lies where it was left");
        let ItemLocation::Ground(there) = w.item(prize).location else {
            unreachable!()
        };
        // Walk to it.
        for _ in 0..200 {
            let here = w.player().pos;
            if here.is_adjacent(there) {
                break;
            }
            let dir = crate::geom::Dir8::ALL
                .into_iter()
                .min_by_key(|d| {
                    let (dx, dy) = d.delta();
                    let p = here.offset(dx, dy);
                    if w.is_passable(p) {
                        (p.x - there.x).abs().max((p.y - there.y).abs())
                    } else {
                        i32::MAX
                    }
                })
                .unwrap();
            act(&mut replay, &mut w, Action::Move(dir));
        }
        act(
            &mut replay,
            &mut w,
            Action::Interact(InteractionTarget::Item(prize), Interaction::Take),
        );
        assert!(
            w.carried_items().contains(&prize),
            "the haul is in the pack"
        );

        // Home, sell it, drink the takings and learn something.
        let (sign, at) = post(&w);
        w.player_mut().pos = at.offset(1, 0);
        replay.start = w.clone();
        replay.actions.clear();
        act(
            &mut replay,
            &mut w,
            Action::Interact(InteractionTarget::Structure(sign), Interaction::Travel),
        );
        assert!(w.at_camp());
        beside(&mut w, Trader::Fence);
        replay.start = w.clone();
        replay.actions.clear();
        let fence = folk(&w, Trader::Fence);
        act(
            &mut replay,
            &mut w,
            Action::Interact(InteractionTarget::Structure(fence), Interaction::Talk),
        );
        let purse = w.purse();
        act(
            &mut replay,
            &mut w,
            Action::Deal(Deal::Sell(Trader::Fence, prize)),
        );
        assert!(w.purse() > purse, "the fence paid");
        assert!(w.camp.fenced > 0);

        beside(&mut w, Trader::Keeper);
        w.camp.banked = 2000;
        replay.start = w.clone();
        replay.actions.clear();
        for _ in 0..2 {
            let day = w.today();
            act(
                &mut replay,
                &mut w,
                Action::Deal(Deal::Revel(Revel::DrinkAndDice, 100)),
            );
            assert_eq!(w.today(), day);
            act(&mut replay, &mut w, Action::Deal(Deal::Lodge(Lodging::Bed)));
            assert_eq!(w.today(), day + 1);
        }
        assert!(w.camp.points >= 2);
        let toil = w.player().character.skill(Skill::Toil);
        let packing = w.player().character.skill(Skill::Packing);
        act(
            &mut replay,
            &mut w,
            Action::Deal(Deal::Raise(Rating::Skill(Skill::Lore))),
        );
        assert_eq!(w.player().character.skill(Skill::Lore), 2);
        assert_eq!((toil, packing), (4, 3));

        // The session replays to the same world.
        assert_eq!(replay.run(), w);

        // Quit, and continue the next day.
        let dir = std::env::temp_dir().join(format!("dungeon-blade-loop-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        save::save(&dir, &w).unwrap();
        let mut back = save::load(&dir).unwrap();
        assert_eq!(back, w);
        assert!(save::peek(&dir).unwrap().day >= 3);
        assert!(back.at_camp());
        assert_eq!(back.player().character.skill(Skill::Lore), 2);
        // The next day's first deal goes the same way in both.
        let a = w.perform(Action::Deal(Deal::Meal));
        let b = back.perform(Action::Deal(Deal::Meal));
        assert_eq!(a, b);
        assert_eq!(back, w);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_stock_row_has_a_price_of_at_least_a_silver() {
        let w = camp(7, Background::Thief);
        for (i, row) in data().camp.stock.iter().enumerate() {
            let price = w.buy_price(i).unwrap();
            assert!(
                price >= 10 && price.is_multiple_of(10),
                "{:?}: {price}",
                row.item
            );
            let list = World::stock_find(row).value() as u32 * 10;
            let list = list * row.trader.list() / 100;
            assert_eq!(price, whole(list), "{:?}", row.item);
        }
        // The price formula: iron price, times the metal, times the wear.
        let sword = |material, condition| {
            let mut item = crate::entity::Item::blank(ItemKind::Sword);
            item.quality = Some(Quality {
                material,
                condition,
            });
            item.value()
        };
        assert_eq!(sword(Material::Bronze, Condition::Damaged), 320);
        assert_eq!(sword(Material::Iron, Condition::Average), 800);
        assert_eq!(sword(Material::Steel, Condition::Good), 3600);
    }

    #[test]
    fn a_bad_camp_file_is_refused() {
        let d = &data().camp;
        let mut bad = d.clone();
        for row in &mut bad.map {
            *row = row.replace('a', ".");
        }
        assert!(bad
            .check("camp.ron", &data().items)
            .unwrap_err()
            .contains("exactly one 'a'"));
        let mut bad = d.clone();
        bad.stock[0].metal = None;
        assert!(bad
            .check("camp.ron", &data().items)
            .unwrap_err()
            .contains("needs a metal"));
        let mut bad = d.clone();
        bad.traders[0].person = "nobody".into();
        assert!(bad
            .check("camp.ron", &data().items)
            .unwrap_err()
            .contains("nobody called"));
        let mut bad = d.clone();
        bad.map[2].push('.');
        assert!(bad
            .check("camp.ron", &data().items)
            .unwrap_err()
            .contains("wide"));
        assert_eq!(d.check("camp.ron", &data().items), Ok(()));
    }
}
