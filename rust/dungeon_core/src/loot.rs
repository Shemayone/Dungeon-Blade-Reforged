//! What the dead were buried with.
//!
//! Goods are rolled in four steps, as the barrow document has them: the
//! rank of the burial sets how many rolls and what each is worth, the
//! tier of the place scales it, each roll picks a type of grave good,
//! and the state of the tomb sets the wear on anything of metal.
//!
//! A burial is rolled when its lid first comes off, so a tomb nobody
//! opens costs nothing and holds nothing.

use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::craft::{self, Fortune, Grade};
use crate::entity::{
    Condition, GemKind, ItemId, ItemKind, ItemLocation, Make, Material, Quality, StructureId,
    StructureKind,
};
use crate::gen::MoundState;
use crate::rng::Rng;
use crate::world::{Event, World};

/// Who was laid here.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Rank {
    Commoner,
    Freeholder,
    Warrior,
    Priest,
    Noble,
    Royal,
}

impl Rank {
    pub const ALL: [Rank; 6] = [
        Self::Commoner,
        Self::Freeholder,
        Self::Warrior,
        Self::Priest,
        Self::Noble,
        Self::Royal,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Commoner => "commoner",
            Self::Freeholder => "freeholder",
            Self::Warrior => "warrior",
            Self::Priest => "priest",
            Self::Noble => "noble",
            Self::Royal => "royal",
        }
    }

    /// Fewest and most rolls for goods.
    pub fn rolls(self) -> (i32, i32) {
        crate::data::data().rank(self).rolls
    }

    /// What one roll is worth, in silver, before the tier.
    pub fn value(self) -> (i32, i32) {
        crate::data::data().rank(self).value
    }

    /// Chance in a hundred of a notable piece.
    pub fn notable(self) -> u32 {
        crate::data::data().rank(self).notable
    }

    /// Half the tombs are commoners' and one in a hundred a king's.
    pub fn roll(rng: &mut Rng) -> Rank {
        let table: Vec<(Rank, u32)> = crate::data::data()
            .loot
            .ranks
            .iter()
            .map(|r| (r.id, r.share))
            .collect();
        crate::data::pick(rng, &table)
    }
}

/// How the tomb has kept, which is how its metal has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TombState {
    SealedDry,
    Damp,
    Flooded,
    Plundered,
    Collapsed,
}

impl TombState {
    pub const ALL: [TombState; 5] = [
        Self::SealedDry,
        Self::Damp,
        Self::Flooded,
        Self::Plundered,
        Self::Collapsed,
    ];

    /// The best and worst wear found in such a tomb.
    pub fn conditions(self) -> &'static [Condition] {
        &crate::data::data().loot.wear[self as usize].1
    }
}

impl From<MoundState> for TombState {
    fn from(state: MoundState) -> Self {
        match state {
            MoundState::Sealed => Self::SealedDry,
            MoundState::Open | MoundState::Buried => Self::Damp,
            MoundState::Plundered => Self::Plundered,
            MoundState::Collapsed => Self::Collapsed,
        }
    }
}

/// A burial not yet opened: enough to roll its goods when it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Burial {
    pub rank: Rank,
    /// 1 at the surface mounds to 5 in the deep.
    pub tier: u8,
    pub state: TombState,
    /// How a stone coffin's occupant lies, settled when it was shut.
    pub lying: Option<Lying>,
}

impl Burial {
    pub fn new(rank: Rank, tier: u8, state: TombState) -> Self {
        Self {
            rank,
            tier: tier.clamp(1, 5),
            state,
            lying: None,
        }
    }

    /// The tier's multiplier on value, in tenths.
    pub fn multiplier(self) -> i32 {
        crate::data::data().loot.tiers[self.tier as usize - 1].value_x10
    }

    /// What such a burial fetches at the fence, taken one with another,
    /// in silver: the middle of its rolls at the middle of their worth.
    /// For whoever reckons a tomb without lifting its lid.
    pub fn reckoned(self) -> u32 {
        let data = crate::data::data();
        let (lo, hi) = self.rank.rolls();
        let (low, high) = self.rank.value();
        let pays = data.camp.fence.pays;
        // Rolls and worth are each twice their middle here.
        ((lo + hi) * (low + high) * self.multiplier() * pays / 4_000).max(1) as u32
    }
}

/// What lifting a stone lid finds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Lying {
    Quiet,
    Restless,
    Robbed,
    TrappedLid,
    FalseBottom,
    Odd,
}

impl Lying {
    pub fn roll(rng: &mut Rng) -> Lying {
        crate::data::pick(rng, &crate::data::data().loot.lying)
    }
}

/// The types of grave good, in the order of the d100 table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Good {
    Coins,
    Pottery,
    Vessel,
    Jewellery,
    Gems,
    Weapon,
    Armour,
    Supplies,
    Figurine,
    Mask,
    OrganJar,
    Writing,
    Sorcerous,
}

impl Good {
    pub fn roll(rng: &mut Rng) -> Good {
        crate::data::pick(rng, &crate::data::data().loot.goods)
    }

    /// The name a district theme's `loot_bias` knows it by.
    pub fn bias_name(self) -> &'static str {
        match self {
            Self::Coins => "coins",
            Self::Pottery => "pottery",
            Self::Vessel => "drinking_vessels",
            Self::Jewellery => "jewellery",
            Self::Gems => "gems",
            Self::Weapon => "weapons",
            Self::Armour => "armour",
            Self::Supplies => "tools",
            Self::Figurine => "figurines",
            Self::Mask => "burial_mask",
            Self::OrganJar => "organ_jars",
            Self::Writing => "scrolls",
            Self::Sorcerous => "sorcerous_item",
        }
    }

    /// The d100 table as a district has it: each type's share times the
    /// percent its theme gives it, a hundred where it gives none.
    pub fn roll_in(rng: &mut Rng, bias: &[(String, u32)]) -> Good {
        if bias.is_empty() {
            return Self::roll(rng);
        }
        let table: Vec<(Good, u32)> = crate::data::data()
            .loot
            .goods
            .iter()
            .map(|(good, share)| {
                let percent = bias
                    .iter()
                    .find(|(name, _)| name == good.bias_name())
                    .map_or(100, |(_, p)| *p);
                (*good, share * percent)
            })
            .collect();
        crate::data::pick(rng, &table)
    }
}

/// One thing to be put somewhere: an item before it exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Find {
    pub kind: ItemKind,
    pub quality: Option<Quality>,
    pub make: Option<Make>,
    pub gem: Option<GemKind>,
    pub count: u32,
    /// A piece with a history, worth several times its like.
    pub notable: bool,
    /// How well it is made, where that was paid for (`craft.rs`).
    pub work: Option<Grade>,
}

/// Coin of one make laid together lies in as few full stacks as it
/// takes (playtest finding 43), not one heap per roll.
fn gather_coin(finds: Vec<Find>) -> Vec<Find> {
    let mut out: Vec<Find> = Vec::new();
    let mut coin: Vec<(Option<Make>, u32)> = Vec::new();
    for find in finds {
        if find.kind == ItemKind::Coins && !find.notable {
            match coin.iter_mut().find(|(m, _)| *m == find.make) {
                Some((_, n)) => *n += find.count.max(1),
                None => coin.push((find.make, find.count.max(1))),
            }
        } else {
            out.push(find);
        }
    }
    let most = ItemKind::Coins.stack_limit().max(1);
    for (make, mut n) in coin {
        while n > 0 {
            let take = n.min(most);
            out.push(Find {
                make,
                count: take,
                ..Find::plain(ItemKind::Coins)
            });
            n -= take;
        }
    }
    out
}

impl Find {
    pub fn plain(kind: ItemKind) -> Self {
        Self {
            kind,
            quality: kind.has_quality().then(|| kind.cast(Quality::PLAIN)),
            make: kind.has_make().then_some(Make::Copper),
            gem: None,
            count: kind.bundle(),
            notable: false,
            work: None,
        }
    }

    pub(crate) fn made(kind: ItemKind, make: Make) -> Self {
        Self {
            make: Some(make),
            ..Self::plain(kind)
        }
    }

    /// Worth in whole silver, as a fence who knows stones would have it.
    pub fn value(&self) -> i32 {
        let mut item = crate::entity::Item::blank(self.kind);
        item.quality = self.quality;
        item.make = self.make;
        item.gem = self.gem;
        item.count = self.count;
        item.identified = true;
        if let Some(work) = self.work {
            item.set_craft(work, 0);
        }
        (item.value() / 10) as i32
    }
}

/// A share of a worth in silver, as coin: what a roll pays when it has
/// nothing better to show. Under five silver it is counted out in copper
/// bits, so a pauper's fare is not rounded away.
fn share(worth: i32, percent: u32) -> Vec<Find> {
    let tenths = worth * percent as i32 / 10;
    if tenths >= 50 {
        coins(tenths / 10)
    } else if tenths > 0 {
        vec![Find {
            count: tenths as u32,
            ..Find::made(ItemKind::Coins, Make::Copper)
        }]
    } else {
        Vec::new()
    }
}

/// Coin to a value in silver: crowns for a fortune, silver for a purse,
/// copper for a pauper's fare.
pub fn coins(value: i32) -> Vec<Find> {
    let mut out = Vec::new();
    let mut purse = |make: Make, mut count: i32| {
        while count > 0 {
            let n = count.min(100);
            out.push(Find {
                count: n as u32,
                ..Find::made(ItemKind::Coins, make)
            });
            count -= n;
        }
    };
    if value >= 300 {
        purse(Make::Gold, value / 10);
        purse(Make::Silver, value % 10);
    } else if value >= 5 {
        purse(Make::Silver, value);
    } else if value > 0 {
        purse(Make::Copper, value * 10);
    }
    out
}

fn metal(rng: &mut Rng, tier: u8) -> Material {
    let shares = crate::data::data().loot.tiers[tier.clamp(1, 5) as usize - 1].metal_shares();
    let mut roll = rng.range(1, 100) as u32;
    for (material, share) in Material::ALL.into_iter().zip(shares) {
        if roll <= share {
            return material;
        }
        roll -= share;
    }
    Material::Iron
}

/// The dearest make of a kind that a budget buys.
pub(crate) fn best_make(kind: ItemKind, budget: i32) -> Option<Make> {
    Make::ALL
        .into_iter()
        .rev()
        .find(|m| Find::made(kind, *m).value() <= budget)
}

/// The dearest of a kind that a budget buys, as well made as was wished for
/// or as near to it as the budget reaches.
fn best_work(kind: ItemKind, budget: i32, wish: Grade) -> Option<Find> {
    let mut work = wish;
    while work > Grade::Simple && craft::is_crafted(kind) {
        let paid = Make::ALL.into_iter().rev().map(|make| Find {
            work: Some(work),
            ..Find::made(kind, make)
        });
        if let Some(find) = paid.into_iter().find(|f| f.value() <= budget) {
            return Some(find);
        }
        work = work.plainer();
    }
    best_make(kind, budget).map(|make| Find::made(kind, make))
}

/// The dearest stone a budget buys, or one a step or two under it.
fn stone(rng: &mut Rng, budget: i32) -> Option<GemKind> {
    let affordable: Vec<GemKind> = GemKind::ALL
        .into_iter()
        .filter(|g| g.price() as i32 <= budget)
        .collect();
    let top = affordable.len().checked_sub(1)?;
    Some(affordable[top.saturating_sub(rng.below_incl(2) as usize)])
}

/// One roll on the goods table, worth no more than the budget. What the
/// roll cannot afford comes as coin instead: as much as a fence would
/// have paid for the good, since coin is spent at its face. What a good
/// leaves of the roll's worth buys a lesser thing or two beside it, and
/// the last of it lies about as coin, in part.
pub fn good(rng: &mut Rng, good: Good, budget: i32, burial: Burial) -> Vec<Find> {
    good_from(rng, good, budget, budget, burial, (Fortune::Ordinary, ""))
}

/// As [`good`], in a tomb with a budget of its own. `coined` is as much of
/// this one as may lie there in coin: a rich tomb shows it in its goods.
fn good_from(
    rng: &mut Rng,
    good: Good,
    budget: i32,
    coined: i32,
    burial: Burial,
    (fortune, place): (Fortune, &str),
) -> Vec<Find> {
    let coin = &crate::data::data().loot.coin;
    let pieces = |rng: &mut Rng, good, budget| {
        let wish = craft::wish(&mut craft::beside(rng, WISH), burial.rank, fortune);
        // What is laid by for daily use is never where the silver went.
        let share = if good == Good::Supplies {
            budget / DAILY
        } else {
            budget * RARER / 100
        };
        let odd = odd_kind(&mut craft::beside(rng, ODD), good, share, burial, place);
        if let Some(find) = odd.and_then(|kind| best_work(kind, share, wish)) {
            // The same draw is not to say what comes after it as well.
            rng.next_u64();
            return Some(vec![find]);
        }
        pieces(rng, good, budget, burial, wish)
    };
    let Some(mut out) = pieces(rng, good, budget) else {
        return share(budget.min(coined), coin.pays);
    };
    let spent = |finds: &[Find]| finds.iter().map(Find::value).sum::<i32>();
    let mut left = budget - spent(&out);
    for _ in 0..coin.more {
        if left < CHANGE {
            break;
        }
        let kind = Good::roll(rng);
        if let Some(more) = pieces(rng, kind, left) {
            left -= spent(&more);
            out.extend(more);
        }
    }
    if left >= CHANGE {
        let (least, most) = coin.change;
        let percent = rng.range(least as i32, most as i32) as u32;
        out.extend(share(left.min(coined), percent));
    }
    // After the coin is counted: what a roll leaves over is spent, so a
    // swap any earlier would change all that is laid after it.
    let mut spare = budget - spent(&out);
    for find in &mut out {
        let kind = cousin(rng, find.kind);
        let new = Find {
            kind,
            // Some are of bronze whatever the old one was of.
            quality: find
                .quality
                .filter(|_| kind.has_quality())
                .map(|q| kind.cast(q)),
            ..*find
        };
        let dearer = new.value() - find.value();
        if dearer <= spare.max(0) {
            spare -= dearer;
            *find = new;
        }
    }
    out
}

/// The rarer thing that takes the place of the common ones in this roll,
/// if one does and the roll can pay for it (`kinds` in `data/loot.ron`).
fn odd_kind(
    rng: &mut Rng,
    good: Good,
    budget: i32,
    burial: Burial,
    place: &str,
) -> Option<ItemKind> {
    let mut roll = rng.below_incl(999);
    for row in &crate::data::data().loot.kinds {
        if row.good != good || !row.fits(burial.rank, burial.state, place) {
            continue;
        }
        if roll < row.share {
            // Nobody is buried with one comb who could have had a chest of
            // silver: a thing with one price is not laid far under it.
            let price = Find::plain(row.kind).value();
            let worthy = row.kind.has_make() || price * 5 >= budget;
            return (worthy && best_make(row.kind, budget).is_some()).then_some(row.kind);
        }
        roll -= row.share;
    }
    None
}

/// Marks the stream of what goods were wished for, of windfalls and of the
/// rarer things.
const WISH: u64 = 0x00C4_AF7E_D001;
const WINDFALL: u64 = 0x03A1_1F0B_7002;
const ODD: u64 = 0x0B0D_D1CE_9003;

/// The part of a roll that goes into a comb or a bell, one in so many.
const DAILY: i32 = 3;
/// The part of any other roll in a hundred that a rarer thing may cost. A
/// single dear thing leaves less over than the common ones do.
const RARER: i32 = 85;

/// The least a roll must have left, in silver, for it to show.
const CHANGE: i32 = 5;

/// The good itself, if the budget buys one. `None` for coin, and for
/// what the budget does not reach.
fn pieces(
    rng: &mut Rng,
    good: Good,
    budget: i32,
    burial: Burial,
    wish: Grade,
) -> Option<Vec<Find>> {
    let piece = |rng: &mut Rng, kinds: &[ItemKind]| -> Option<Find> {
        // Try the kinds in a random order from a random start.
        let start = rng.below_incl(kinds.len() as u32 - 1) as usize;
        (0..kinds.len())
            .map(|i| kinds[(start + i) % kinds.len()])
            .find_map(|k| best_work(k, budget, wish))
    };
    let geared = |rng: &mut Rng, kinds: &[ItemKind]| -> Option<Find> {
        let material = metal(rng, burial.tier);
        let condition = rng.choose(burial.state.conditions());
        let start = rng.below_incl(kinds.len() as u32 - 1) as usize;
        (0..kinds.len())
            .map(|i| kinds[(start + i) % kinds.len()])
            .map(|kind| Find {
                quality: kind.has_quality().then_some(Quality {
                    material,
                    condition,
                }),
                ..Find::plain(kind)
            })
            .filter(|f| f.value() <= budget)
            // Of the first three that the roll can pay for, the best.
            .take(3)
            .max_by_key(Find::value)
    };
    let found: Option<Vec<Find>> = match good {
        Good::Coins => None,
        Good::Pottery => {
            let kinds = [ItemKind::Amphora, ItemKind::Bowl, ItemKind::Urn];
            let kind = rng.choose(&kinds);
            // All of clay, so only the work on it is better or worse.
            let find = best_work(kind, budget, wish)?;
            Some(vec![find])
        }
        Good::Vessel => piece(
            rng,
            &[
                ItemKind::Chalice,
                ItemKind::Goblet,
                ItemKind::DrinkingHorn,
                ItemKind::Plate,
            ],
        )
        .map(|f| vec![f]),
        Good::Jewellery => {
            let set = rng.percent(25);
            let kind = rng.choose(&[ItemKind::GemRing, ItemKind::GemNecklace]);
            let gem = stone(rng, budget * 2 / 3).filter(|_| set);
            match gem {
                Some(gem) => {
                    // The metal is bought with what the stone leaves.
                    let find = best_work(kind, budget - gem.price() as i32, wish)?;
                    Some(vec![Find {
                        gem: Some(gem),
                        ..find
                    }])
                }
                None => piece(
                    rng,
                    &[
                        ItemKind::Ring,
                        ItemKind::Torc,
                        ItemKind::Brooch,
                        ItemKind::ArmRing,
                        ItemKind::Necklace,
                    ],
                )
                .map(|f| vec![f]),
            }
        }
        Good::Gems => stone(rng, budget).map(|gem| {
            let most = (budget / gem.price() as i32).clamp(1, 5);
            vec![Find {
                gem: Some(gem),
                count: rng.range(1, most) as u32,
                ..Find::plain(ItemKind::Gem)
            }]
        }),
        Good::Weapon => geared(
            rng,
            &[
                ItemKind::Sword,
                ItemKind::Axe,
                ItemKind::Spear,
                ItemKind::Mace,
                ItemKind::Dagger,
                ItemKind::TwoHandedSword,
                ItemKind::TwoHandedAxe,
                ItemKind::Knife,
            ],
        )
        .map(|f| vec![f]),
        Good::Armour => geared(
            rng,
            &[
                ItemKind::ChainmailCoat,
                ItemKind::ChainmailCoif,
                ItemKind::ChainmailLegs,
                ItemKind::Shield,
                ItemKind::LeatherCap,
            ],
        )
        .map(|f| vec![f]),
        Good::Supplies => geared(
            rng,
            &[
                ItemKind::Rope,
                ItemKind::OilFlask,
                ItemKind::Torch,
                ItemKind::Pickaxe,
                ItemKind::Crowbar,
                ItemKind::Spikes,
                ItemKind::Bandage,
            ],
        )
        .map(|f| vec![f]),
        Good::Figurine => best_work(ItemKind::Figurine, budget, wish).map(|one| {
            // Servants for the afterlife come in companies.
            let most = (budget / one.value().max(1)).clamp(1, 4);
            vec![one; rng.range(1, most) as usize]
        }),
        Good::Mask => best_work(ItemKind::BurialMask, budget, wish).map(|f| vec![f]),
        Good::OrganJar => {
            let jar = best_work(ItemKind::OrganJar, budget, wish)?;
            let most = (budget / jar.value().max(1)).clamp(0, 4);
            (most > 0).then(|| vec![jar; rng.range(1, most) as usize])
        }
        // Until rites are in play a sorcerous thing is a sealed
        // testament: lore that can be sold or, later, read.
        Good::Writing | Good::Sorcerous => {
            let kind = if rng.percent(50) || budget < 100 {
                ItemKind::Testament
            } else {
                ItemKind::Scroll
            };
            let find = Find::plain(kind);
            (find.value() <= budget).then(|| vec![find])
        }
    };
    found.filter(|f| !f.is_empty())
}

/// A piece with a history: gold, a great stone, or a blade of the best
/// metal kept as if it were forged last winter.
pub fn notable(rng: &mut Rng, burial: Burial) -> Find {
    let mut find = match rng.range(1, 6) {
        1 | 2 => Find {
            gem: Some(rng.choose(&[GemKind::Amethyst, GemKind::Sapphire, GemKind::Ruby])),
            ..Find::made(
                rng.choose(&[ItemKind::GemRing, ItemKind::GemNecklace]),
                Make::Gold,
            )
        },
        3 => Find::made(
            rng.choose(&[ItemKind::Torc, ItemKind::Goblet, ItemKind::Chalice]),
            Make::Gold,
        ),
        4 => {
            let bronze = crate::data::data()
                .loot
                .bronze_masks
                .contains(&(burial.tier, burial.rank));
            Find::made(
                ItemKind::BurialMask,
                if bronze { Make::Bronze } else { Make::Silver },
            )
        }
        _ => Find {
            quality: Some(Quality {
                material: if burial.tier >= 3 {
                    Material::NordicSteel
                } else {
                    Material::Steel
                },
                condition: Condition::Pristine,
            }),
            ..Find::plain({
                let kinds = &[ItemKind::Sword, ItemKind::Axe, ItemKind::Spear];
                let old = rng.choose(kinds);
                cousin(rng, old)
            })
        },
    };
    find.notable = true;
    find
}

/// The weapon or the armour that lies in the ground in place of an old one now and then:
/// one much like it, and worth about as much on the whole. A dearer one lies
/// there only if the roll can pay for it (`good_from`). It has dice of its
/// own beside `rng`, which is left where it was, and it takes as many cells
/// of the chest as the old one did, so the rest of the field comes out the
/// same.
fn cousin(rng: &Rng, kind: ItemKind) -> ItemKind {
    use ItemKind::*;
    let mut own = Rng::new(rng.clone().next_u64() ^ 0x00C0_0517);
    match kind {
        Sword => own.choose(&[Sword, Sword, Falchion, WarHammer, Flail]),
        TwoHandedSword => own.choose(&[TwoHandedSword, TwoHandedSword, LongSword]),
        TwoHandedAxe if own.percent(10) => GreatSword,
        Mace if own.percent(25) => Javelin,
        Dagger if own.percent(20) => ShortSword,
        ChainmailCoat => own.choose(&[
            ChainmailCoat,
            ScaleCoat,
            ScaleCoat,
            Cuirass,
            Cuirass,
            Cuirass,
            MailHauberk,
        ]),
        ChainmailCoif => own.choose(&[
            ChainmailCoif,
            NasalHelm,
            CrestedHelm,
            CrestedHelm,
            HornedHelm,
        ]),
        ChainmailLegs => own.choose(&[ChainmailLegs, ChainmailLegs, Greaves]),
        LeatherCap => own.choose(&[LeatherCap, LeatherCap, LeatherBracers, WoolHood, FeltHat]),
        other => other,
    }
}

/// Everything a burial holds.
pub fn goods(rng: &mut Rng, burial: Burial) -> Vec<Find> {
    goods_in(rng, burial, &[])
}

/// As [`goods`], in a district whose theme leans the table of types:
/// more figurines among the kin, more weapons among the soldiers.
pub fn goods_in(rng: &mut Rng, burial: Burial, bias: &[(String, u32)]) -> Vec<Find> {
    GoodsTable::ordinary(bias).roll(rng, burial)
}

/// Both the looter and the field's valuation use the same local odds.
pub(crate) struct GoodsTable<'a> {
    bias: &'a [(String, u32)],
    presence: u32,
    extra: u32,
    fortune: Fortune,
    /// Percent of the usual worth of a roll.
    worth: u32,
    /// The id of the maze district, or nothing.
    place: &'a str,
}

impl<'a> GoodsTable<'a> {
    fn ordinary(bias: &'a [(String, u32)]) -> Self {
        Self {
            bias,
            presence: 100,
            extra: 0,
            fortune: Fortune::Ordinary,
            worth: Fortune::Ordinary.percent(),
            place: "",
        }
    }

    pub(crate) fn roll(self, rng: &mut Rng, burial: Burial) -> Vec<Find> {
        let (lo, hi) = burial.rank.rolls();
        let mut rolls = rng.range(lo, hi);
        // Keep the rank's first offering whenever any rolls survive.
        // Ordinary burials consume exactly the same draws as before.
        if self.presence < 100 {
            rolls = (0..rolls).filter(|_| rng.percent(self.presence)).count() as i32;
        }
        if self.extra > 0 && rng.percent(self.extra) {
            rolls += 1;
        }
        let (low, high) = burial.rank.value();
        let mut out = Vec::new();
        for roll in 0..rolls {
            let usual = rng.range(low, high) * burial.multiplier() / 10;
            // The arms of a warrior and the writing of a priest are theirs
            // whatever else is there.
            let due = roll == 0 && matches!(burial.rank, Rank::Warrior | Rank::Priest);
            let times = match due {
                true => 1,
                false => craft::windfall(&mut craft::beside(rng, WINDFALL)),
            };
            let budget = usual * times * self.worth as i32 / 100;
            let kind = match (burial.rank, roll) {
                (Rank::Warrior, 0) => {
                    if rng.percent(70) {
                        Good::Weapon
                    } else {
                        Good::Armour
                    }
                }
                (Rank::Priest, 0) => Good::Writing,
                _ => Good::roll_in(rng, self.bias),
            };
            // One thing that nobody can account for is a treasure, and a
            // well made one, not a hundred feet of rope.
            let (kind, fortune) = if times > 1 {
                let treasures = [Good::Jewellery, Good::Vessel, Good::Figurine, Good::Mask];
                let one = craft::beside(rng, WINDFALL).choose(&treasures);
                (one, Fortune::Ransom)
            } else {
                (kind, self.fortune)
            };
            let coined = usual * craft::coin_most() / 100;
            out.extend(good_from(
                rng,
                kind,
                budget,
                coined,
                burial,
                (fortune, self.place),
            ));
        }
        if rng.percent(burial.rank.notable()) {
            out.push(notable(rng, burial));
        }
        heap(out)
    }
}

/// Coin of one metal lies in one heap, a hundred to a stack, after the
/// goods: several rolls do not leave several small purses.
fn heap(finds: Vec<Find>) -> Vec<Find> {
    let mut counts = [0u32; Make::ALL.len()];
    let mut out = Vec::with_capacity(finds.len());
    for find in finds {
        match find.make {
            Some(make) if find.kind == ItemKind::Coins => counts[make as usize] += find.count,
            _ => out.push(find),
        }
    }
    for make in Make::ALL.into_iter().rev() {
        let mut left = counts[make as usize];
        while left > 0 {
            let count = left.min(ItemKind::Coins.stack_limit());
            out.push(Find {
                count,
                ..Find::made(ItemKind::Coins, make)
            });
            left -= count;
        }
    }
    out
}

/// What robbers leave: a broken pot, a few coppers trodden into the dust.
pub fn scraps(rng: &mut Rng) -> Vec<Find> {
    let mut out = Vec::new();
    if rng.percent(60) {
        out.extend(coins(rng.range(1, 4)));
    }
    if rng.percent(30) {
        out.push(Find::made(ItemKind::Figurine, Make::Copper));
    }
    out
}

impl World {
    /// Mound wealth changes the number of offerings. Both mounds and
    /// districts favour goods of their own kind.
    pub(crate) fn goods_table_at(&self, at: crate::GridPos, tier: u8) -> GoodsTable<'static> {
        let fortune = self.fortune_at(at);
        let worth = self.worth_of_rolls(at, tier);
        if let Some(profile) = self.burial_profile_at(at) {
            let (presence, extra) = profile.gifts(self.under_a_cairn(at));
            return GoodsTable {
                bias: profile.bias(),
                presence,
                extra,
                fortune,
                worth,
                place: "",
            };
        }
        let theme = self.district_at(at).map(|d| d.theme());
        GoodsTable {
            fortune,
            worth,
            place: theme.map_or("", |t| t.id.as_str()),
            ..GoodsTable::ordinary(theme.map_or(&[], |t| t.loot_bias.as_slice()))
        }
    }

    fn grave_goods(&mut self, burial: Burial, id: StructureId) -> Vec<Find> {
        let at = self.structure(id).pos;
        let mut finds = self
            .goods_table_at(at, burial.tier)
            .roll(&mut self.play_rng, burial);
        self.age_of_goods(at, &mut finds);
        finds
    }

    /// Scale a rival's estimate by the expected number of offerings.
    /// The gang never gets to peek at the actual contents.
    pub(crate) fn reckoned_at(&self, burial: Burial, at: crate::GridPos) -> u32 {
        let worth = burial.reckoned();
        let Some(profile) = self.burial_profile_at(at) else {
            return worth;
        };
        let (lo, hi) = burial.rank.rolls();
        let rolls = (lo + hi) as u32;
        let (presence, extra) = profile.gifts(self.under_a_cairn(at));
        (worth * (rolls * presence + 2 * extra) / (100 * rolls)).max(1)
    }

    /// Makes a find real, at a place. `None` if it does not fit there.
    pub fn put(&mut self, find: Find, location: ItemLocation) -> Option<ItemId> {
        let id =
            self.spawn_item_with(find.kind, location, find.quality.unwrap_or(Quality::PLAIN))?;
        let item = &mut self.items[id.0 as usize];
        item.make = find
            .make
            .filter(|_| find.kind.has_make() || find.kind == ItemKind::Coins);
        item.gem = find.gem;
        item.count = find.count.max(1);
        item.notable = find.notable;
        // A stone is a stone until someone who knows them looks.
        if !find.kind.is_vessel() {
            item.identified = find.gem.is_none();
        }
        self.settle_craft(id, find.work);
        if find.kind == ItemKind::GraveLamp {
            // The oil went up with the last prayer.
            self.items[id.0 as usize].fuel = 0;
        }
        Some(id)
    }

    /// Lays finds in a structure's storage; what does not fit lies on
    /// the floor beside it.
    pub fn stock(&mut self, id: StructureId, finds: Vec<Find>) {
        let finds = gather_coin(finds);
        let st = self.structure(id);
        let (storage, pos) = (st.container, st.pos);
        let scorched = self.scorched.contains(&pos);
        let mut laid = Vec::new();
        for mut find in finds {
            // Share the writing budget without advancing the generation stream.
            if find.kind == ItemKind::Scroll && self.items.len().is_multiple_of(3) {
                find.kind = ItemKind::SpellScroll;
            }
            if scorched && crate::roster::burns_away(find.kind) {
                continue;
            }
            let inside = storage.and_then(|c| self.put(find, ItemLocation::Container(c)));
            laid.extend(inside.or_else(|| self.put(find, ItemLocation::Ground(pos))));
        }
        self.scatter_game(&laid, pos);
        // What is laid by a wight's tomb is the wight's.
        self.claim_goods(pos, &laid);
        // And a piece of note may be wanted back where it was laid.
        for item in laid {
            self.note_origin(item, pos);
        }
    }

    /// Marks a structure as a burial still to be rolled.
    pub fn bury(&mut self, id: StructureId, mut burial: Burial) {
        // Only stone coffins have had the centuries to grow strange. A
        // trapped lid is trapped from the day it was shut, so that it
        // can be found before it is lifted.
        if self.structure(id).kind == StructureKind::Sarcophagus && burial.lying.is_none() {
            let lying = Lying::roll(&mut self.rng);
            burial.lying = Some(lying);
            if lying == Lying::TrappedLid {
                self.attach_trap(crate::trap::TrapKind::Crossbow, id, burial.tier.min(3));
            }
        }
        self.structures[id.0 as usize].burial = Some(burial);
    }

    /// The lid is off for the first time: what was in there all along.
    /// `tell` is false when it is carried off or broken unopened.
    pub(crate) fn unseal(&mut self, id: StructureId, events: &mut Vec<Event>, tell: bool) {
        let first_item = self.items.len();
        if tell {
            if let Some(clue) = self.decoy_clue(id) {
                events.push(Event::Message(clue));
            }
        }
        let Some(burial) = self.structures[id.0 as usize].burial.take() else {
            return;
        };
        self.structures[id.0 as usize].burial = Some(burial);
        let dead = self.dead_in(id);
        self.structures[id.0 as usize].burial = None;
        let mut up = false;
        let at = self.structure(id).pos;
        let lying = if let Some(lying) = burial.lying {
            lying
        } else if self.play_rng.percent(10) {
            Lying::Robbed
        } else {
            Lying::Quiet
        };
        let say = |events: &mut Vec<Event>, text: &str| {
            if tell {
                events.push(Event::Message(text.to_string()));
            }
        };
        match lying {
            Lying::Quiet => {
                let finds = self.grave_goods(burial, id);
                if finds.is_empty() {
                    say(events, "Bones, and nothing sent with them.");
                } else {
                    say(events, "The dead lie quiet among their goods.");
                }
                self.stock(id, finds);
            }
            Lying::Restless => {
                let finds = self.grave_goods(burial, id);
                self.stock(id, finds);
                self.add_dread(crate::dread::RESTLESS_TOMB, events);
                let free = crate::geom::Dir8::ALL
                    .into_iter()
                    .map(|d| {
                        let (dx, dy) = d.delta();
                        at.offset(dx, dy)
                    })
                    .find(|p| self.is_passable(*p) && self.actor_at(*p).is_none());
                let riser = free.and_then(|p| self.spawn_actor(ActorKind::BoneWalker, p));
                if let Some(riser) = riser {
                    up = true;
                    let pit = self.structure(id).kind == StructureKind::PitGrave;
                    say(
                        events,
                        if pit {
                            &crate::remains::words().riser
                        } else {
                            "What lay under the lid sits up, and climbs out."
                        },
                    );
                    self.rise(riser, events);
                } else {
                    say(events, "Something shifts among the bones, and is still.");
                }
            }
            Lying::Robbed => {
                let finds = scraps(&mut self.play_rng);
                self.stock(id, finds);
                say(
                    events,
                    "Someone has been here before you. The bones are tumbled and the goods are gone.",
                );
            }
            Lying::TrappedLid => {
                // Nobody sets a bow to guard bare bones: such a coffin
                // always holds something.
                let mut finds = self.grave_goods(burial, id);
                for _ in 0..8 {
                    if !finds.is_empty() {
                        break;
                    }
                    finds = self.grave_goods(burial, id);
                }
                if finds.is_empty() {
                    finds.push(notable(&mut self.play_rng, burial));
                }
                say(
                    events,
                    "What the bow in the lid was set to keep is still here.",
                );
                // The bow in the lid has had its say already, or was
                // made safe.
                self.stock(id, finds);
            }
            Lying::FalseBottom => {
                let finds = self.grave_goods(burial, id);
                let bare = finds.is_empty();
                self.stock(id, finds);
                // The second layer is a rank richer, and waits for a
                // search.
                let richer = Rank::ALL
                    .into_iter()
                    .find(|r| *r > burial.rank && *r != Rank::Royal)
                    .unwrap_or(Rank::Noble);
                self.structures[id.0 as usize].cache = Some(Burial {
                    rank: richer,
                    ..burial
                });
                if bare {
                    say(events, "Bones, and nothing sent with them.");
                } else {
                    say(events, "The dead lie quiet among their goods.");
                }
            }
            Lying::Odd => {
                // No bones at all: one fine thing, laid in a coffin of
                // its own.
                let piece = notable(&mut self.play_rng, burial);
                self.stock(id, vec![piece]);
                say(
                    events,
                    "There is no body. Something was buried here that was not a person.",
                );
            }
        }
        self.dead_unsealed(id, dead, up);
        if tell {
            self.compact_opened(id, first_item, events);
        }
    }

    /// A creature that was not there a moment ago, already after the
    /// looter.
    fn rise(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let actor = &mut self.actors[id.0 as usize];
        actor.revealed = true;
        actor.mind.state = State::Dormant;
        self.start_hunting(id, false, events);
    }

    /// Once spotted, a secret door works just like an ordinary shut door.
    pub(crate) fn uncover_structure(&mut self, id: StructureId) {
        let st = &mut self.structures[id.0 as usize];
        st.hidden = false;
        if st.kind == StructureKind::SecretDoor {
            st.kind = StructureKind::Door;
        }
    }

    /// A successful search reveals nearby hidden structures and the
    /// false bottoms of open coffins. Returns how many were found.
    pub(crate) fn find_caches(&mut self, events: &mut Vec<Event>) -> u32 {
        let here = self.player().pos;
        let mut found = 0;
        for i in 0..self.structures.len() {
            let st = &self.structures[i];
            if st.gone || !st.pos.is_adjacent(here) {
                continue;
            }
            let id = StructureId(i as u32);
            // The parts of a puzzle are found by the puzzle's own rule.
            if st.hidden
                && matches!(
                    st.kind,
                    crate::entity::StructureKind::VaultSeal
                        | crate::entity::StructureKind::Mosaic
                        | crate::entity::StructureKind::RiteAnchor
                )
            {
                continue;
            }
            if st.hidden {
                let kind = st.kind;
                let at = st.pos;
                self.uncover_structure(id);
                events.push(Event::Message(
                    match kind {
                        crate::entity::StructureKind::Coffin => crate::burials::discovery(self, at),
                        StructureKind::SecretDoor => {
                            "A draught moves along the wall. There is a door here, faced with stone to pass for wall."
                        }
                        crate::entity::StructureKind::Phylactery => {
                            "One flagstone is colder than the rest, and it lifts. In the hollow under it sits a jar of black stone, sealed with lead."
                        }
                        StructureKind::Flagstone if self.is_wall_stone(id) => {
                            &crate::text::text().secrets.found_stone
                        }
                        StructureKind::Niche if self.is_wall_cache(id) => {
                            &crate::text::text().secrets.found_niche
                        }
                        StructureKind::Flagstone => {
                            "One flagstone rocks under your hand. There is a hollow beneath it."
                        }
                        _ => "The plaster here rings hollow. Behind it is a niche, walled up with its dead.",
                    }
                    .into(),
                ));
                found += 1;
            } else if let Some(cache) = st.cache.filter(|_| st.burial.is_none()) {
                if st.state != crate::entity::OpenState::Open {
                    continue;
                }
                self.structures[i].cache = None;
                let finds = self.grave_goods(cache, id);
                let description = if finds.is_empty() {
                    crate::burials::empty_cache()
                } else {
                    "The floor of the coffin is a slab laid on ledges. Under it is a second layer, and it is the richer one."
                };
                self.stock(id, finds);
                events.push(Event::Message(description.into()));
                found += 1;
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_weapon_in_a_grave_takes_the_room_of_the_old_one() {
        let mut met = std::collections::BTreeSet::new();
        let old = [
            ItemKind::Sword,
            ItemKind::TwoHandedSword,
            ItemKind::TwoHandedAxe,
            ItemKind::Mace,
            ItemKind::Dagger,
            ItemKind::Spear,
        ];
        let (mut before, mut after) = (0, 0);
        for seed in 0..400 {
            let rng = Rng::new(seed);
            for kind in old {
                let new = cousin(&rng, kind);
                assert_eq!(new.grid_size(), kind.grid_size(), "{new:?} for {kind:?}");
                before += kind.def().price;
                after += new.def().price;
                met.insert(new.def().name.as_str());
            }
        }
        for name in [
            "falchion",
            "war hammer",
            "flail",
            "long sword",
            "great sword",
            "javelin",
            "short sword",
        ] {
            assert!(met.contains(name), "no grave has a {name}");
        }
        assert!(after <= before, "{after} silver where {before} lay");
        assert!(
            after * 10 >= before * 9,
            "{after} silver where {before} lay"
        );
    }

    #[test]
    fn coin_of_one_make_lies_in_as_few_stacks_as_it_takes() {
        let coin = |make, count| Find {
            make: Some(make),
            count,
            ..Find::plain(ItemKind::Coins)
        };
        let laid = gather_coin(vec![
            coin(Make::Silver, 81),
            Find::plain(ItemKind::Chalice),
            coin(Make::Silver, 100),
            coin(Make::Gold, 5),
            coin(Make::Silver, 21),
        ]);
        let silver: Vec<u32> = laid
            .iter()
            .filter(|f| f.kind == ItemKind::Coins && f.make == Some(Make::Silver))
            .map(|f| f.count)
            .collect();
        assert_eq!(silver, vec![100, 100, 2]);
        assert_eq!(laid.len(), 5, "the chalice, three of silver, one of gold");
    }

    fn total(finds: &[Find]) -> i32 {
        finds.iter().filter(|f| !f.notable).map(Find::value).sum()
    }

    #[test]
    fn storied_masks_follow_the_burial_without_changing_the_draw() {
        let seed = (0..100).find(|&s| Rng::new(s).range(1, 6) == 4).unwrap();
        let mut control = Rng::new(seed);
        control.range(1, 6);
        let next = control.next_u64();
        for rank in Rank::ALL {
            for tier in 1..=5 {
                let mut rng = Rng::new(seed);
                let find = notable(&mut rng, Burial::new(rank, tier, TombState::SealedDry));
                assert!(find.notable && find.kind == ItemKind::BurialMask);
                let expected = if tier == 1 && rank <= Rank::Freeholder {
                    Make::Bronze
                } else {
                    Make::Silver
                };
                assert_eq!(find.make, Some(expected));
                assert_eq!(rng.next_u64(), next);
            }
        }
    }

    #[test]
    fn ranks_come_up_in_their_shares() {
        let mut rng = Rng::new(3);
        let mut counts = [0u32; 6];
        for _ in 0..20_000 {
            counts[Rank::roll(&mut rng) as usize] += 1;
        }
        let share = |r: Rank| counts[r as usize] as f32 / 200.0;
        for (rank, want) in Rank::ALL.into_iter().zip([50.0, 25.0, 12.0, 7.0, 5.0, 1.0]) {
            assert!(
                (share(rank) - want).abs() < 1.5,
                "{}: {}% against {want}%",
                rank.name(),
                share(rank)
            );
        }
    }

    #[test]
    fn goods_types_come_up_in_their_shares() {
        let mut rng = Rng::new(5);
        let mut coin = 0;
        let mut weapons = 0;
        for _ in 0..20_000 {
            match Good::roll(&mut rng) {
                Good::Coins => coin += 1,
                Good::Weapon => weapons += 1,
                _ => {}
            }
        }
        assert!((3_300..3_900).contains(&coin), "{coin}");
        assert!((1_750..2_250).contains(&weapons), "{weapons}");
    }

    #[test]
    fn a_burial_is_worth_what_its_rank_and_tier_say() {
        let mut rng = Rng::new(11);
        let mut windfalls = 0;
        for rank in Rank::ALL {
            for tier in 1..=5u8 {
                let burial = Burial::new(rank, tier, TombState::Damp);
                let (lo, hi) = rank.rolls();
                let mut above = 0;
                let (low, high) = rank.value();
                let most = hi * high * burial.multiplier() / 10;
                let mut sum = 0i64;
                let n = 300;
                for _ in 0..n {
                    let finds = goods(&mut rng, burial);
                    let worth = total(&finds);
                    if worth > most {
                        // One roll in some hundreds is worth twenty.
                        assert!(worth <= most * 20, "{worth} from {most}");
                        above += 1;
                        continue;
                    }
                    sum += worth as i64;
                }
                // The mean sits near the mean of rolls times the mean
                // of value: no lower than half of it.
                assert!(
                    above * 20 <= n,
                    "{} tier {tier}: {above} of {n} are above {most}",
                    rank.name()
                );
                windfalls += above;
                let mean = sum as f64 / n as f64;
                let expected = (lo + hi) as f64 / 2.0 * (low + high) as f64 / 2.0
                    * burial.multiplier() as f64
                    / 10.0;
                assert!(
                    mean >= expected * 0.5 && mean <= expected * 1.1,
                    "{} tier {tier}: mean {mean:.0} against {expected:.0}",
                    rank.name()
                );
            }
        }
        assert!(windfalls > 0, "nobody was ever buried above their means");
    }

    #[test]
    fn burial_customs_favour_different_finds_and_wealth_changes_empty_graves() {
        use crate::burials::{Kind, Wealth};
        use crate::entity::ItemCategory;

        let mut world = crate::field::roll_field_for_test(7);
        let id = world
            .structures()
            .find(|(_, s)| {
                s.burial.is_some()
                    && world.burial_profile_at(s.pos).is_some()
                    && !world.under_a_cairn(s.pos)
            })
            .unwrap()
            .0;
        let mound = world.zone_at(world.structure(id).pos) as usize - 1;
        let grave = Burial::new(Rank::Warrior, 2, TombState::SealedDry);
        let estimates = [Wealth::Meagre, Wealth::Modest, Wealth::Rich].map(|wealth| {
            world.burial_profiles[mound].wealth = wealth;
            world.reckoned_at(grave, world.structure(id).pos)
        });
        assert_eq!(estimates[1], grave.reckoned());
        assert!(estimates[0] < estimates[1] && estimates[1] < estimates[2]);
        let mut sample = |kind, wealth, rank| {
            let profile = &mut world.burial_profiles[mound];
            profile.kind = kind;
            profile.wealth = wealth;
            world.play_rng = Rng::new(71);
            let grave = Burial::new(rank, 2, TombState::SealedDry);
            (0..500)
                .map(|_| world.grave_goods(grave, id))
                .collect::<Vec<_>>()
        };
        // Same budget, with neither a warrior's nor a priest's fixed first roll.
        let mut counts = |kind| {
            let mut arms = 0;
            let mut texts = 0;
            let mut gems = 0;
            for find in sample(kind, Wealth::Modest, Rank::Freeholder)
                .into_iter()
                .flatten()
            {
                match find.kind {
                    ItemKind::Gem => gems += 1,
                    ItemKind::Testament | ItemKind::Scroll => texts += 1,
                    k if k.category() == ItemCategory::Weapon => arms += 1,
                    _ => {}
                }
            }
            (arms, texts, gems)
        };
        let arms = counts(Kind::Warrior);
        let texts = counts(Kind::Priest);
        let gems = counts(Kind::Gemstone);
        assert!(arms.0 > texts.0.max(gems.0));
        assert!(texts.1 > arms.1.max(gems.1));
        assert!(gems.2 > arms.2.max(texts.2));

        let mut empty = |wealth| {
            sample(Kind::Kin, wealth, Rank::Commoner)
                .iter()
                .filter(|goods| goods.is_empty())
                .count()
        };
        let modest = empty(Wealth::Modest);
        assert!(empty(Wealth::Meagre) > modest && empty(Wealth::Rich) < modest);

        // An older field has no profiles. Preserve the stream as well as the goods.
        world.burial_profiles.clear();
        let mut rng = world.play_rng.clone();
        let grave = Burial::new(Rank::Noble, 2, TombState::Damp);
        assert_eq!(world.grave_goods(grave, id), goods(&mut rng, grave));
        assert_eq!(world.play_rng, rng);
    }

    #[test]
    fn a_warrior_has_arms_and_a_priest_has_writing() {
        let mut rng = Rng::new(2);
        for _ in 0..200 {
            let finds = goods(
                &mut rng,
                Burial::new(Rank::Warrior, 2, TombState::SealedDry),
            );
            assert!(finds
                .iter()
                .any(|f| f.quality.is_some()
                    || matches!(f.kind, ItemKind::LeatherCap | ItemKind::Coins)));
            let finds = goods(&mut rng, Burial::new(Rank::Priest, 2, TombState::SealedDry));
            assert!(finds
                .iter()
                .any(|f| matches!(f.kind, ItemKind::Testament | ItemKind::Scroll)));
        }
    }

    #[test]
    fn metal_keeps_as_the_tomb_has() {
        let mut rng = Rng::new(9);
        for (state, allowed) in [
            (
                TombState::SealedDry,
                vec![Condition::Good, Condition::Pristine],
            ),
            (
                TombState::Flooded,
                vec![Condition::Rusted, Condition::Damaged],
            ),
            (TombState::Collapsed, vec![Condition::Damaged]),
        ] {
            for _ in 0..300 {
                let burial = Burial::new(Rank::Warrior, 3, state);
                for find in goods(&mut rng, burial) {
                    if let Some(q) = find.quality.filter(|_| !find.notable) {
                        assert!(allowed.contains(&q.condition), "{state:?}: {q:?}");
                    }
                }
            }
        }
        // Deeper tiers give better metal.
        let steel = |tier| {
            let mut rng = Rng::new(4);
            (0..2000)
                .filter(|_| metal(&mut rng, tier) >= Material::Steel)
                .count()
        };
        assert_eq!(steel(1), 0);
        assert!(steel(2) < steel(3) && steel(3) < steel(5));
    }

    #[test]
    fn a_roll_that_comes_up_coin_pays_what_a_fence_would_have() {
        let mut rng = Rng::new(6);
        let burial = Burial::new(Rank::Freeholder, 1, TombState::Damp);
        // Half of forty, in silver.
        let purse = good(&mut rng, Good::Coins, 40, burial);
        assert_eq!(purse.len(), 1);
        assert_eq!((purse[0].make, purse[0].count), (Some(Make::Silver), 20));
        // Half of seven is three and a half: thirty-five copper bits.
        let purse = good(&mut rng, Good::Coins, 7, burial);
        assert_eq!((purse[0].make, purse[0].count), (Some(Make::Copper), 35));
        // A stone no budget of five reaches is paid the same way.
        let purse = good(&mut rng, Good::Gems, 5, burial);
        assert_eq!((purse[0].make, purse[0].count), (Some(Make::Copper), 25));
        // And a roll never lays down more than it is worth.
        for _ in 0..2_000 {
            let budget = rng.range(1, 400);
            let kind = Good::roll(&mut rng);
            let worth: i32 = good(&mut rng, kind, budget, burial)
                .iter()
                .map(|f| match f.kind {
                    // Copper bits are tenths, and `value` is whole silver.
                    ItemKind::Coins if f.make == Some(Make::Copper) => 0,
                    _ => f.value(),
                })
                .sum();
            assert!(worth <= budget, "{kind:?}: {worth} out of {budget}");
        }
    }

    #[test]
    fn what_a_good_leaves_of_a_roll_buys_lesser_things_beside_it() {
        let mut rng = Rng::new(8);
        let burial = Burial::new(Rank::Noble, 1, TombState::SealedDry);
        let (mut one, mut more) = (0, 0);
        for _ in 0..500 {
            let finds = good(&mut rng, Good::Vessel, 200, burial);
            let things = finds.iter().filter(|f| f.kind != ItemKind::Coins).count();
            assert!((1..=7).contains(&things), "{things} things");
            if things == 1 {
                one += 1;
            } else {
                more += 1;
            }
        }
        // A gold cup leaves fifty, which is a silver ring or a jar more
        // often than not.
        assert!(more > one, "{more} against {one}");
    }

    #[test]
    fn a_district_leans_the_table_the_way_its_theme_does() {
        let weapons = |bias: &[(String, u32)]| {
            let mut rng = Rng::new(31);
            (0..2_000)
                .filter(|_| Good::roll_in(&mut rng, bias) == Good::Weapon)
                .count()
        };
        let plain = weapons(&[]);
        let soldiers = weapons(&[("weapons".to_string(), 300)]);
        let kin = weapons(&[("weapons".to_string(), 50)]);
        assert!(
            soldiers > plain * 2 && kin * 3 < plain * 2,
            "{kin} {plain} {soldiers}"
        );
        // Every type has a name the theme files use, and no two share one.
        let names: std::collections::HashSet<&str> = crate::data::data()
            .loot
            .goods
            .iter()
            .map(|(good, _)| good.bias_name())
            .collect();
        assert_eq!(names.len(), crate::data::data().loot.goods.len());
        // Every theme's bias names a type there is.
        for theme in &crate::stamp::content().themes {
            for (name, _) in &theme.loot_bias {
                assert!(names.contains(name.as_str()), "{}: {name}", theme.id);
            }
        }
    }

    #[test]
    fn coin_of_one_metal_lies_in_one_heap() {
        let mut rng = Rng::new(12);
        for rank in [Rank::Freeholder, Rank::Noble, Rank::Royal] {
            for _ in 0..300 {
                let finds = goods(&mut rng, Burial::new(rank, 3, TombState::Damp));
                for make in Make::ALL {
                    let stacks: Vec<u32> = finds
                        .iter()
                        .filter(|f| f.kind == ItemKind::Coins && f.make == Some(make))
                        .map(|f| f.count)
                        .collect();
                    let short = stacks.iter().filter(|c| **c < 100).count();
                    assert!(short <= 1, "{make:?} in stacks of {stacks:?}");
                }
            }
        }
    }

    #[test]
    fn a_tomb_is_reckoned_at_the_middle_of_its_rolls() {
        // Two and a half rolls of forty-five, thirteen tenths of that at
        // the second tier, at the fence's half.
        assert_eq!(
            Burial::new(Rank::Warrior, 2, TombState::Damp).reckoned(),
            73
        );
        assert!(Burial::new(Rank::Commoner, 1, TombState::Damp).reckoned() >= 1);
        let mut last = 0;
        for rank in [
            Rank::Commoner,
            Rank::Freeholder,
            Rank::Warrior,
            Rank::Noble,
            Rank::Royal,
        ] {
            let worth = Burial::new(rank, 1, TombState::Damp).reckoned();
            assert!(worth > last, "{} is reckoned at {worth}", rank.name());
            last = worth;
        }
    }

    #[test]
    fn a_coffin_with_a_bow_in_its_lid_is_never_bare() {
        // A commoner's grave is bare half the time; a guarded one never.
        let rows = ["#####", "#@S.#", "#####"];
        for seed in 0..200 {
            let mut w = World::from_rows(&rows, crate::background::Background::Thief, seed);
            let id = *w.levels[1].cell(2, 1).unwrap().structures.first().unwrap();
            let mut burial = Burial::new(Rank::Commoner, 1, TombState::SealedDry);
            burial.lying = Some(Lying::TrappedLid);
            w.structures[id.0 as usize].burial = Some(burial);
            let mut events = Vec::new();
            let before = w.items.len();
            w.unseal(id, &mut events, true);
            // In the coffin, or on the floor beside it if too long for it.
            assert!(w.items.len() > before, "seed {seed}");
            assert!(events
                .iter()
                .any(|e| matches!(e, Event::Message(m) if m.contains("still here"))));
        }
    }

    #[test]
    fn coin_comes_in_purses_of_a_hundred() {
        let purse = coins(1234);
        let worth: i32 = purse.iter().map(Find::value).sum();
        assert_eq!(worth, 1234);
        assert!(purse.iter().all(|f| f.count <= 100));
        assert_eq!(purse[0].make, Some(Make::Gold));
        assert_eq!(coins(3)[0].make, Some(Make::Copper));
        assert_eq!(coins(3)[0].count, 30);
        assert!(coins(0).is_empty());
    }
}
