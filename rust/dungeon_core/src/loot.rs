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
use crate::entity::{
    Condition, GemKind, ItemId, ItemKind, ItemLocation, Make, Material, Quality, StructureId,
    StructureKind,
};
use crate::gen::MoundState;
use crate::rng::Rng;
use crate::world::{Event, World};
use crate::wound::Location;

/// Who was laid here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
        match self {
            Self::Commoner => (0, 1),
            Self::Freeholder => (1, 2),
            Self::Warrior | Self::Priest => (2, 3),
            Self::Noble => (3, 5),
            Self::Royal => (6, 8),
        }
    }

    /// What one roll is worth, in silver, before the tier.
    pub fn value(self) -> (i32, i32) {
        match self {
            Self::Commoner => (5, 30),
            Self::Freeholder => (20, 120),
            Self::Warrior => (80, 400),
            Self::Priest => (100, 500),
            Self::Noble => (400, 2000),
            Self::Royal => (3000, 5000),
        }
    }

    /// Chance in a hundred of a notable piece.
    pub fn notable(self) -> u32 {
        match self {
            Self::Commoner => 1,
            Self::Freeholder => 3,
            Self::Warrior => 8,
            Self::Priest => 12,
            Self::Noble => 20,
            Self::Royal => 100,
        }
    }

    /// Half the tombs are commoners' and one in a hundred a king's.
    pub fn roll(rng: &mut Rng) -> Rank {
        match rng.range(1, 100) {
            1..=50 => Self::Commoner,
            51..=75 => Self::Freeholder,
            76..=87 => Self::Warrior,
            88..=94 => Self::Priest,
            95..=99 => Self::Noble,
            _ => Self::Royal,
        }
    }
}

/// How the tomb has kept, which is how its metal has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TombState {
    SealedDry,
    Damp,
    Flooded,
    Plundered,
    Collapsed,
}

impl TombState {
    /// The best and worst wear found in such a tomb.
    pub fn conditions(self) -> &'static [Condition] {
        match self {
            Self::SealedDry => &[Condition::Good, Condition::Pristine],
            Self::Damp => &[Condition::Average, Condition::Good],
            Self::Flooded => &[Condition::Rusted, Condition::Damaged],
            Self::Plundered => &[Condition::Rusted, Condition::Damaged, Condition::Average],
            Self::Collapsed => &[Condition::Damaged],
        }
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Burial {
    pub rank: Rank,
    /// 1 at the surface mounds to 5 in the deep.
    pub tier: u8,
    pub state: TombState,
}

impl Burial {
    pub fn new(rank: Rank, tier: u8, state: TombState) -> Self {
        Self {
            rank,
            tier: tier.clamp(1, 5),
            state,
        }
    }

    /// The tier's multiplier on value, in tenths.
    pub fn multiplier(self) -> i32 {
        [10, 15, 25, 40, 60][self.tier as usize - 1]
    }
}

/// What lifting a stone lid finds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
        match rng.range(1, 100) {
            1..=55 => Self::Quiet,
            56..=75 => Self::Restless,
            76..=85 => Self::Robbed,
            86..=92 => Self::TrappedLid,
            93..=97 => Self::FalseBottom,
            _ => Self::Odd,
        }
    }
}

/// The types of grave good, in the order of the d100 table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
        match rng.range(1, 100) {
            1..=18 => Self::Coins,
            19..=32 => Self::Pottery,
            33..=40 => Self::Vessel,
            41..=54 => Self::Jewellery,
            55..=62 => Self::Gems,
            63..=72 => Self::Weapon,
            73..=77 => Self::Armour,
            78..=83 => Self::Supplies,
            84..=88 => Self::Figurine,
            89..=91 => Self::Mask,
            92..=94 => Self::OrganJar,
            95..=98 => Self::Writing,
            _ => Self::Sorcerous,
        }
    }
}

/// One thing to be put somewhere: an item before it exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Find {
    pub kind: ItemKind,
    pub quality: Option<Quality>,
    pub make: Option<Make>,
    pub gem: Option<GemKind>,
    pub count: u32,
    /// A piece with a history, worth several times its like.
    pub notable: bool,
}

impl Find {
    pub fn plain(kind: ItemKind) -> Self {
        Self {
            kind,
            quality: kind.has_quality().then_some(Quality::PLAIN),
            make: kind.has_make().then_some(Make::Copper),
            gem: None,
            count: kind.bundle(),
            notable: false,
        }
    }

    fn made(kind: ItemKind, make: Make) -> Self {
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
        (item.value() / 10) as i32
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
    // Copper, bronze, iron, steel, nordic steel, magical alloy.
    let shares: [u32; 6] = match tier {
        1 => [35, 40, 25, 0, 0, 0],
        2 => [15, 35, 40, 10, 0, 0],
        3 => [5, 20, 40, 30, 5, 0],
        4 => [0, 10, 30, 40, 17, 3],
        _ => [0, 0, 20, 40, 30, 10],
    };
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
fn best_make(kind: ItemKind, budget: i32) -> Option<Make> {
    Make::ALL
        .into_iter()
        .rev()
        .find(|m| Find::made(kind, *m).value() <= budget)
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
/// roll cannot afford comes as coin instead.
pub fn good(rng: &mut Rng, good: Good, budget: i32, burial: Burial) -> Vec<Find> {
    let piece = |rng: &mut Rng, kinds: &[ItemKind]| -> Option<Find> {
        // Try the kinds in a random order from a random start.
        let start = rng.below_incl(kinds.len() as u32 - 1) as usize;
        (0..kinds.len())
            .map(|i| kinds[(start + i) % kinds.len()])
            .find_map(|k| best_make(k, budget).map(|m| Find::made(k, m)))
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
            let find = Find::plain(kind);
            (find.value() <= budget).then(|| vec![find])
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
                Some(gem) => best_make(kind, budget - gem.price() as i32).map(|make| {
                    vec![Find {
                        gem: Some(gem),
                        ..Find::made(kind, make)
                    }]
                }),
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
        Good::Figurine => best_make(ItemKind::Figurine, budget).map(|make| {
            // Servants for the afterlife come in companies.
            let one = Find::made(ItemKind::Figurine, make);
            let most = (budget / one.value().max(1)).clamp(1, 4);
            vec![one; rng.range(1, most) as usize]
        }),
        Good::Mask => best_make(ItemKind::BurialMask, budget)
            .map(|make| vec![Find::made(ItemKind::BurialMask, make)]),
        Good::OrganJar => {
            let jar = Find::plain(ItemKind::OrganJar);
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
    let mut out = found.unwrap_or_default();
    // What is left of the roll's worth lies about as coin, in part.
    let spent: i32 = out.iter().map(Find::value).sum();
    let left = budget - spent;
    if out.is_empty() {
        out.extend(coins(budget));
    } else if left >= 5 {
        out.extend(coins(rng.range(left / 2, left)));
    }
    out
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
        4 => Find::made(ItemKind::BurialMask, Make::Silver),
        _ => Find {
            quality: Some(Quality {
                material: if burial.tier >= 3 {
                    Material::NordicSteel
                } else {
                    Material::Steel
                },
                condition: Condition::Pristine,
            }),
            ..Find::plain(rng.choose(&[ItemKind::Sword, ItemKind::Axe, ItemKind::Spear]))
        },
    };
    find.notable = true;
    find
}

/// Everything a burial holds.
pub fn goods(rng: &mut Rng, burial: Burial) -> Vec<Find> {
    let (lo, hi) = burial.rank.rolls();
    let rolls = rng.range(lo, hi);
    let (low, high) = burial.rank.value();
    let mut out = Vec::new();
    for roll in 0..rolls {
        let budget = rng.range(low, high) * burial.multiplier() / 10;
        let kind = match (burial.rank, roll) {
            (Rank::Warrior, 0) => {
                if rng.percent(70) {
                    Good::Weapon
                } else {
                    Good::Armour
                }
            }
            (Rank::Priest, 0) => Good::Writing,
            _ => Good::roll(rng),
        };
        out.extend(good(rng, kind, budget, burial));
    }
    if rng.percent(burial.rank.notable()) {
        out.push(notable(rng, burial));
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
        item.identified = find.gem.is_none();
        Some(id)
    }

    /// Lays finds in a structure's storage; what does not fit lies on
    /// the floor beside it.
    pub fn stock(&mut self, id: StructureId, finds: Vec<Find>) {
        let st = self.structure(id);
        let (storage, pos) = (st.container, st.pos);
        for find in finds {
            let inside = storage.and_then(|c| self.put(find, ItemLocation::Container(c)));
            if inside.is_none() {
                self.put(find, ItemLocation::Ground(pos));
            }
        }
    }

    /// Marks a structure as a burial still to be rolled.
    pub fn bury(&mut self, id: StructureId, burial: Burial) {
        self.structures[id.0 as usize].burial = Some(burial);
    }

    /// The lid is off for the first time: what was in there all along.
    /// `tell` is false when it is carried off or broken unopened.
    pub(crate) fn unseal(&mut self, id: StructureId, events: &mut Vec<Event>, tell: bool) {
        let Some(burial) = self.structures[id.0 as usize].burial.take() else {
            return;
        };
        let kind = self.structure(id).kind;
        let at = self.structure(id).pos;
        // Only stone coffins have had the centuries to grow strange.
        let lying = if kind == StructureKind::Sarcophagus {
            Lying::roll(&mut self.play_rng)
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
                let finds = goods(&mut self.play_rng, burial);
                if finds.is_empty() {
                    say(events, "Bones, and nothing sent with them.");
                } else {
                    say(events, "The dead lie quiet among their goods.");
                }
                self.stock(id, finds);
            }
            Lying::Restless => {
                let finds = goods(&mut self.play_rng, burial);
                self.stock(id, finds);
                let free = crate::geom::Dir8::ALL
                    .into_iter()
                    .map(|d| {
                        let (dx, dy) = d.delta();
                        at.offset(dx, dy)
                    })
                    .find(|p| self.is_passable(*p) && self.actor_at(*p).is_none());
                let riser = free.and_then(|p| self.spawn_actor(ActorKind::BoneWalker, p));
                if let Some(riser) = riser {
                    say(
                        events,
                        "The lid grates aside, and what lies under it sits up and climbs out.",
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
                let finds = goods(&mut self.play_rng, burial);
                self.stock(id, finds);
                self.lid_trap(events);
            }
            Lying::FalseBottom => {
                let finds = goods(&mut self.play_rng, burial);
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
                say(events, "The dead lie quiet among their goods.");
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
    }

    /// A creature that was not there a moment ago, already after the
    /// looter.
    fn rise(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let actor = &mut self.actors[id.0 as usize];
        actor.revealed = true;
        actor.mind.state = State::Dormant;
        self.start_hunting(id, false, events);
    }

    /// A crossbow set in the head of the coffin, loosed by the lid:
    /// Dodge at Hard or take a bolt for 7.
    fn lid_trap(&mut self, events: &mut Vec<Event>) {
        use crate::check::{self, Difficulty, Modifier};
        use crate::rules::Skill;
        let here = self.player().pos;
        let character = self.player().character.clone();
        let mut modifiers = Vec::new();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new("wounds", -hurt));
        }
        modifiers.extend(self.burden_modifier());
        events.push(Event::Message(
            "A cord parts under the lid, and something in the head of the coffin lets go.".into(),
        ));
        self.make_noise(
            here,
            4,
            crate::noise::Sound::TrapSpring,
            ActorId::PLAYER,
            true,
            events,
        );
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Dodge,
            Difficulty::Hard,
            modifiers,
        );
        let dodged = result.success;
        events.push(Event::Check(result));
        if dodged {
            events.push(Event::Message(
                "The bolt goes past your ear and breaks on the wall.".into(),
            ));
        } else {
            self.last_harm = "a crossbow bolt from a trapped coffin".into();
            self.hurt_player(7, Location::Body, ActorKind::Looter, events);
        }
    }

    /// A search beside a coffin with a false bottom finds it. Returns
    /// how many were found.
    pub(crate) fn find_caches(&mut self, events: &mut Vec<Event>) -> u32 {
        let here = self.player().pos;
        let mut found = 0;
        for i in 0..self.structures.len() {
            let st = &self.structures[i];
            if st.gone || !st.pos.is_adjacent(here) {
                continue;
            }
            let id = StructureId(i as u32);
            if st.hidden {
                self.structures[i].hidden = false;
                events.push(Event::Message(
                    "The plaster here rings hollow. Behind it is a niche, walled up with its dead."
                        .into(),
                ));
                found += 1;
            } else if let Some(cache) = st.cache.filter(|_| st.burial.is_none()) {
                if st.state != crate::entity::OpenState::Open {
                    continue;
                }
                self.structures[i].cache = None;
                let finds = goods(&mut self.play_rng, cache);
                self.stock(id, finds);
                events.push(Event::Message(
                    "The floor of the coffin is a slab laid on ledges. Under it is a second layer, and it is the richer one."
                        .into(),
                ));
                found += 1;
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(finds: &[Find]) -> i32 {
        finds.iter().filter(|f| !f.notable).map(Find::value).sum()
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
        for rank in Rank::ALL {
            for tier in 1..=5u8 {
                let burial = Burial::new(rank, tier, TombState::Damp);
                let (lo, hi) = rank.rolls();
                let (low, high) = rank.value();
                let most = hi * high * burial.multiplier() / 10;
                let mut sum = 0i64;
                let n = 300;
                for _ in 0..n {
                    let finds = goods(&mut rng, burial);
                    let worth = total(&finds);
                    assert!(
                        worth <= most,
                        "{} tier {tier}: {worth} > {most}",
                        rank.name()
                    );
                    sum += worth as i64;
                }
                // The mean sits near the mean of rolls times the mean
                // of value: no lower than half of it.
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
