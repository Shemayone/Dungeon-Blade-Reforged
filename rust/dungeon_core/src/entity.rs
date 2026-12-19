//! Structures (fixed furniture: statues, chests, coffins, doors) and items.

use crate::container::ContainerId;
use crate::geom::GridPos;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StructureId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureKind {
    Statue,
    Chest,
    Sarcophagus,
    Door,
    /// The slab that seals the way into a mound.
    Capstone,
    /// Earth and turf slumped over an entrance.
    BuriedEntrance,
    /// A doorway bricked shut on purpose.
    BrickedWall,
    /// Fallen stone choking a passage.
    Rubble,
    /// An iron grate dropped across a doorway.
    Portcullis,
    /// A hole straight down to the level below.
    Shaft,
    /// The floor under a shaft.
    ShaftFoot,
    /// A burial urn, lidded: ashes, and what was sent with them.
    Urn,
    /// A wooden coffin with its lid nailed down.
    Coffin,
    /// A recess in the wall where the dead or their goods were set.
    Niche,
    Altar,
    OfferingTable,
    Plinth,
    /// What is left of something that walked and has stopped.
    Remains,
    /// One who came for the same reason you did.
    DeadLooter,
}

impl StructureKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Statue => "statue",
            Self::Chest => "chest",
            Self::Sarcophagus => "sarcophagus",
            Self::Door => "door",
            Self::Capstone => "capstone",
            Self::BuriedEntrance => "buried entrance",
            Self::BrickedWall => "bricked wall",
            Self::Rubble => "rubble",
            Self::Portcullis => "portcullis",
            Self::Shaft => "shaft",
            Self::ShaftFoot => "foot of the shaft",
            Self::Urn => "urn",
            Self::Coffin => "coffin",
            Self::Niche => "niche",
            Self::Altar => "altar",
            Self::OfferingTable => "offering table",
            Self::Plinth => "plinth",
            Self::Remains => "remains",
            Self::DeadLooter => "dead looter",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Statue => "A marble statue, depicting a king from the past.",
            Self::Chest => "A wooden treasure chest. Who knows what it holds?",
            Self::Sarcophagus => "An old stone coffin.",
            Self::Door => "A wooden door.",
            Self::Capstone => "A slab the width of the passage, set in clay by those who meant it to stay.",
            Self::BuriedEntrance => "The mound has slumped over its own door. There is a way in under the earth, for whoever digs.",
            Self::BrickedWall => "A doorway bricked shut. The mortar is newer than the wall around it.",
            Self::Rubble => "Fallen stone and earth, floor to roof.",
            Self::Portcullis => "An iron grate, dropped long ago. You can see through it.",
            Self::Shaft => "A hole, straight down into the dark.",
            Self::ShaftFoot => "The shaft opens overhead.",
            Self::Urn => "A lidded urn of fired clay, heavy with ash. It could be opened here, carried out whole, or broken.",
            Self::Coffin => "A wooden coffin gone grey with age. The lid is pegged down and will have to be pried.",
            Self::Niche => "A recess cut into the wall, shoulder high, for the dead and their goods.",
            Self::Altar => "A block of dressed stone, stained dark on top.",
            Self::OfferingTable => "A low stone table where the living left food and gifts for the dead.",
            Self::Plinth => "A waist-high block made to hold one thing up to be seen.",
            Self::Remains => "Bones and rags, lying where they fell.",
            Self::DeadLooter => "A looter, some seasons dead, still wearing a pack.",
        }
    }

    /// Whether the structure can be opened and closed.
    pub fn is_openable(self) -> bool {
        matches!(
            self,
            Self::Chest | Self::Door | Self::Sarcophagus | Self::Coffin | Self::Urn
        )
    }

    /// A thing with goods lying on it or in it in plain view: they can
    /// be taken without opening anything.
    pub fn is_surface(self) -> bool {
        matches!(
            self,
            Self::Statue
                | Self::Niche
                | Self::Altar
                | Self::OfferingTable
                | Self::Plinth
                | Self::Remains
                | Self::DeadLooter
        )
    }

    /// Where the dead themselves lie: opening or emptying one is what
    /// wakes its owner.
    pub fn is_burial(self) -> bool {
        matches!(
            self,
            Self::Sarcophagus | Self::Coffin | Self::Urn | Self::Niche
        )
    }

    /// Grid size of the storage it carries, if any.
    pub fn container_size(self) -> Option<(u32, u32)> {
        match self {
            Self::Chest => Some((8, 6)),
            Self::Sarcophagus => Some((6, 3)),
            Self::Coffin => Some((4, 2)),
            Self::Urn | Self::Niche => Some((2, 2)),
            Self::Altar | Self::OfferingTable => Some((3, 2)),
            // A statue wears one thing; a plinth shows one.
            Self::Statue => Some((1, 1)),
            Self::Plinth => Some((2, 2)),
            Self::Remains => Some((3, 2)),
            Self::DeadLooter => Some((6, 5)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OpenState {
    #[default]
    Closed,
    Open,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Structure {
    pub kind: StructureKind,
    pub state: OpenState,
    pub damage: u32,
    pub pos: GridPos,
    pub container: Option<ContainerId>,
    pub stuck: Stuck,
    /// Smashed open: it will not shut again.
    pub broken: bool,
    /// Turns of work put into it so far. Work done stays done.
    pub work_done: u32,
    /// Turns of work it takes in all, set by the check that began the
    /// work. Zero until someone begins.
    pub work_total: u32,
    /// For what varies from one to the next (how deep an entrance is
    /// buried): the base turns of work. Zero means the usual.
    pub base_turns: u32,
    /// The rope tied off at a shaft.
    pub rope: Option<ItemId>,
    /// Not yet found: a niche plastered over. It is not drawn and
    /// nothing can be done with it until a search turns it up.
    pub hidden: bool,
    /// Carried off or smashed: it no longer stands anywhere.
    pub gone: bool,
    /// Who lies here, until the lid first comes off and the goods are
    /// rolled.
    pub burial: Option<crate::loot::Burial>,
    /// A false bottom nobody has found yet.
    pub cache: Option<crate::loot::Burial>,
    /// Locked: it wants its key, picks, or breaking.
    pub locked: bool,
    /// A door with a spike driven under it.
    pub spiked: bool,
}

/// Whether a door is swollen or rusted shut and must be forced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Stuck {
    #[default]
    No,
    /// Stuck, but the looter has not tried it yet.
    Unknown,
    /// Stuck, and known to be.
    Known,
}

impl Structure {
    /// Whether this structure stops actors from entering its cell. Only a
    /// closed door does; chests and statues are drawn on walkable floor in
    /// the original and never blocked movement.
    pub fn blocks_movement(&self) -> bool {
        match self.kind {
            StructureKind::Door
            | StructureKind::Capstone
            | StructureKind::BuriedEntrance
            | StructureKind::BrickedWall
            | StructureKind::Rubble
            | StructureKind::Portcullis => self.state == OpenState::Closed,
            // Nobody walks onto a hole.
            StructureKind::Shaft => true,
            _ => false,
        }
    }

    /// Whether it hides what is behind it. A grate and a hole do not.
    pub fn blocks_sight(&self) -> bool {
        self.blocks_movement()
            && !matches!(self.kind, StructureKind::Portcullis | StructureKind::Shaft)
    }

    /// An obstacle: something in the way that work or a tool gets past.
    pub fn is_obstacle(&self) -> bool {
        matches!(
            self.kind,
            StructureKind::Capstone
                | StructureKind::BuriedEntrance
                | StructureKind::BrickedWall
                | StructureKind::Rubble
                | StructureKind::Portcullis
        )
    }

    /// How far along the work on it is, from 0 to 1, once begun.
    pub fn progress(&self) -> Option<f32> {
        (self.work_total > 0 && self.state == OpenState::Closed)
            .then(|| self.work_done as f32 / self.work_total as f32)
    }
}

/// Equipment slots of a humanoid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EquipSlot {
    MainHand = 0,
    Head = 1,
    Body = 2,
    Bag = 3,
    OffHand = 4,
    Trinket = 5,
    Legs = 6,
    Feet = 7,
}

impl EquipSlot {
    pub const ALL: [EquipSlot; 8] = [
        Self::MainHand,
        Self::Head,
        Self::Body,
        Self::Bag,
        Self::OffHand,
        Self::Trinket,
        Self::Legs,
        Self::Feet,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::MainHand => "Main hand",
            Self::Head => "Head",
            Self::Body => "Body",
            Self::Bag => "Bag",
            Self::OffHand => "Off hand",
            Self::Trinket => "Trinket",
            Self::Legs => "Legs",
            Self::Feet => "Feet",
        }
    }
}

/// Broad group of an item, from the design sheet's columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemCategory {
    Weapon,
    Tool,
    Wearable,
    Loot,
    Container,
}

/// Static facts about a kind of item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemDef {
    pub name: &'static str,
    pub category: ItemCategory,
    /// Size in container cells (width, height).
    pub size: (u32, u32),
    /// Equipment slots the item may go into.
    pub slots: &'static [EquipSlot],
    /// Weight of one, in tenths of a stone.
    pub weight: u32,
    /// Price in silver: of iron in average condition for gear, of the
    /// plain thing for the rest. Goods made of copper, bronze, silver or
    /// gold are priced by what they are made of instead.
    pub price: u32,
}

const HANDS: &[EquipSlot] = &[EquipSlot::MainHand, EquipSlot::OffHand];
const MAIN_HAND: &[EquipSlot] = &[EquipSlot::MainHand];
const OFF_HAND: &[EquipSlot] = &[EquipSlot::OffHand];
const NONE: &[EquipSlot] = &[];

macro_rules! items {
    ($( $variant:ident: $name:literal, $cat:ident, $w:literal x $h:literal, $slots:expr,
        $weight:literal, $price:literal; )*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum ItemKind { $( $variant, )* }

        impl ItemKind {
            pub const ALL: &'static [ItemKind] = &[ $( ItemKind::$variant, )* ];

            pub fn def(self) -> ItemDef {
                match self {
                    $( ItemKind::$variant => ItemDef {
                        name: $name,
                        category: ItemCategory::$cat,
                        size: ($w, $h),
                        slots: $slots,
                        weight: $weight,
                        price: $price,
                    }, )*
                }
            }
        }
    };
}

// Names and sizes follow the design sheet. Where it lists several sizes
// (spear, two-handers, bow, shield) the first is used; loot without a
// listed size takes one cell.
items! {
    // Weapons
    Sword: "sword", Weapon, 1 x 3, HANDS, 30, 80;
    Dagger: "dagger", Weapon, 1 x 2, HANDS, 10, 15;
    Knife: "knife", Weapon, 1 x 1, HANDS, 5, 5;
    Spear: "spear", Weapon, 1 x 4, HANDS, 40, 20;
    Axe: "axe", Weapon, 1 x 2, HANDS, 30, 30;
    TwoHandedSword: "two-handed sword", Weapon, 1 x 4, MAIN_HAND, 60, 160;
    TwoHandedAxe: "two-handed axe", Weapon, 2 x 4, MAIN_HAND, 70, 100;
    Mace: "mace", Weapon, 1 x 3, HANDS, 40, 40;
    TwoHandedMace: "two-handed mace", Weapon, 2 x 4, MAIN_HAND, 80, 90;
    Bow: "bow", Weapon, 1 x 3, MAIN_HAND, 20, 50;
    Shield: "shield", Weapon, 2 x 3, OFF_HAND, 40, 20;
    // Tools
    Torch: "torch", Tool, 1 x 2, HANDS, 10, 1;
    Handaxe: "handaxe", Tool, 1 x 2, HANDS, 20, 15;
    Pickaxe: "pickaxe", Tool, 1 x 3, HANDS, 50, 25;
    Shovel: "shovel", Tool, 1 x 4, HANDS, 40, 15;
    Scroll: "scroll", Tool, 1 x 1, NONE, 0, 100;
    OilLamp: "oil lamp", Tool, 1 x 1, HANDS, 10, 15;
    OilFlask: "oil flask", Tool, 1 x 1, NONE, 10, 3;
    Crowbar: "crowbar", Tool, 1 x 3, HANDS, 30, 15;
    Rope: "rope", Tool, 1 x 2, NONE, 30, 10;
    Bandage: "bandage", Tool, 1 x 1, NONE, 0, 1;
    Arrows: "arrows", Tool, 1 x 2, NONE, 10, 10;
    Chalk: "chalk", Tool, 1 x 1, NONE, 0, 1;
    Spikes: "spikes", Tool, 1 x 1, NONE, 10, 3;
    Lockpicks: "lockpicks", Tool, 1 x 1, NONE, 0, 15;
    Key: "key", Tool, 2 x 1, NONE, 0, 0;
    AlarmLine: "alarm line", Tool, 1 x 1, NONE, 5, 8;
    Rations: "rations", Tool, 1 x 1, NONE, 5, 1;
    Waterskin: "waterskin", Tool, 1 x 1, NONE, 10, 2;
    HealingDraught: "healing draught", Tool, 1 x 1, NONE, 5, 40;
    Antidote: "antidote", Tool, 1 x 1, NONE, 5, 25;
    FirePot: "fire pot", Tool, 1 x 1, NONE, 10, 20;
    // Wearables
    ChainmailCoat: "chainmail coat", Wearable, 2 x 3, &[EquipSlot::Body], 120, 400;
    ChainmailCoif: "chainmail coif", Wearable, 2 x 2, &[EquipSlot::Head], 30, 120;
    ChainmailLegs: "chainmail legs", Wearable, 2 x 2, &[EquipSlot::Legs], 60, 200;
    LeatherCap: "leather cap", Wearable, 1 x 1, &[EquipSlot::Head], 10, 10;
    LeatherCoat: "leather coat", Wearable, 2 x 2, &[EquipSlot::Body], 40, 40;
    LeatherLegs: "leather legs", Wearable, 1 x 2, &[EquipSlot::Legs], 20, 20;
    LeatherBoots: "leather boots", Wearable, 1 x 1, &[EquipSlot::Feet], 10, 10;
    LinenBoots: "linen boots", Wearable, 1 x 1, &[EquipSlot::Feet], 5, 3;
    Sandals: "sandals", Wearable, 1 x 1, &[EquipSlot::Feet], 5, 2;
    LinenTunic: "linen tunic", Wearable, 2 x 2, &[EquipSlot::Body], 10, 5;
    // Loot
    Coins: "coins", Loot, 1 x 1, NONE, 0, 1;
    Chalice: "chalice", Loot, 1 x 1, NONE, 5, 5;
    Amphora: "amphora", Loot, 1 x 3, NONE, 60, 15;
    Gem: "gem", Loot, 1 x 1, NONE, 0, 20;
    Plate: "plate", Loot, 1 x 1, NONE, 5, 4;
    Necklace: "necklace", Loot, 1 x 1, &[EquipSlot::Trinket], 0, 4;
    Ring: "ring", Loot, 1 x 1, &[EquipSlot::Trinket], 0, 2;
    GemRing: "ring with a gem", Loot, 1 x 1, &[EquipSlot::Trinket], 0, 2;
    GemNecklace: "necklace with a gem", Loot, 1 x 1, &[EquipSlot::Trinket], 0, 4;
    Torc: "torc", Loot, 1 x 1, &[EquipSlot::Trinket], 5, 8;
    Brooch: "brooch", Loot, 1 x 1, &[EquipSlot::Trinket], 0, 2;
    ArmRing: "arm ring", Loot, 1 x 1, &[EquipSlot::Trinket], 0, 4;
    Goblet: "goblet", Loot, 1 x 2, NONE, 5, 5;
    DrinkingHorn: "drinking horn", Loot, 1 x 2, NONE, 5, 4;
    Bowl: "bowl", Loot, 2 x 2, NONE, 10, 4;
    Figurine: "grave figurine", Loot, 1 x 1, NONE, 5, 3;
    BurialMask: "burial mask", Loot, 2 x 2, NONE, 20, 150;
    OrganJar: "organ jar", Loot, 1 x 2, NONE, 20, 25;
    Testament: "sealed testament", Loot, 1 x 1, NONE, 20, 30;
    // Containers
    Bag: "bag", Container, 1 x 1, &[EquipSlot::Bag], 10, 10;
    Sack: "sack", Container, 1 x 2, OFF_HAND, 5, 3;
    Pack: "pack", Container, 2 x 2, &[EquipSlot::Bag], 20, 40;
    Urn: "urn", Container, 2 x 2, HANDS, 50, 3;
}

impl ItemKind {
    pub fn name(self) -> &'static str {
        self.def().name
    }

    pub fn category(self) -> ItemCategory {
        self.def().category
    }

    /// Size in container cells (width, height).
    pub fn grid_size(self) -> (u32, u32) {
        self.def().size
    }

    /// Equipment slots the item may go into.
    pub fn equip_slots(self) -> &'static [EquipSlot] {
        self.def().slots
    }

    /// Grid size of the storage it carries, if any.
    pub fn container_size(self) -> Option<(u32, u32)> {
        match self {
            Self::Bag => Some((6, 5)),
            Self::Sack => Some((4, 4)),
            Self::Pack => Some((7, 6)),
            Self::Urn => Some((2, 2)),
            _ => None,
        }
    }

    /// How many come in a fresh bundle; 1 for single things.
    pub fn bundle(self) -> u32 {
        match self {
            Self::Arrows => 20,
            Self::Spikes => 6,
            _ => 1,
        }
    }

    /// How many share one cell. Coins go a hundred to the cell, gems of
    /// a kind ten, arrows a quiver's worth.
    pub fn stack_limit(self) -> u32 {
        match self {
            Self::Coins => 100,
            Self::Gem => 10,
            Self::Arrows => 20,
            Self::Spikes => 6,
            _ => 1,
        }
    }

    /// Weight of one, in tenths of a stone.
    pub fn weight(self) -> u32 {
        self.def().weight
    }

    /// Pottery and the like: it breaks when dropped.
    pub fn is_fragile(self) -> bool {
        matches!(
            self,
            Self::Amphora | Self::Urn | Self::OrganJar | Self::Bowl
        )
    }

    /// Whether it is made of copper, bronze, silver or gold, and priced
    /// by which.
    pub fn has_make(self) -> bool {
        self.make_prices().is_some()
    }

    /// Price in silver in copper (or clay), bronze, silver and gold.
    fn make_prices(self) -> Option<[u32; 4]> {
        Some(match self {
            Self::Chalice | Self::Goblet => [5, 10, 40, 150],
            Self::Plate | Self::DrinkingHorn => [4, 8, 30, 120],
            Self::Ring | Self::GemRing | Self::Brooch => [2, 5, 20, 60],
            Self::Necklace | Self::GemNecklace | Self::ArmRing => [4, 10, 40, 120],
            Self::Torc => [8, 20, 80, 250],
            Self::Figurine => [3, 15, 50, 150],
            Self::BurialMask => [60, 150, 400, 1200],
            _ => return None,
        })
    }

    /// Whether items of this kind are made of a metal and wear down, so
    /// they carry a [`Quality`].
    pub fn has_quality(self) -> bool {
        match self.category() {
            ItemCategory::Weapon => self != Self::Bow,
            ItemCategory::Tool => matches!(
                self,
                Self::Handaxe | Self::Pickaxe | Self::Shovel | Self::Crowbar
            ),
            ItemCategory::Wearable => matches!(
                self,
                Self::ChainmailCoat | Self::ChainmailCoif | Self::ChainmailLegs
            ),
            ItemCategory::Loot | ItemCategory::Container => false,
        }
    }
}

/// What a metal item is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Material {
    Copper,
    Bronze,
    Iron,
    Steel,
    NordicSteel,
    MagicalAlloy,
}

impl Material {
    pub const ALL: [Material; 6] = [
        Self::Copper,
        Self::Bronze,
        Self::Iron,
        Self::Steel,
        Self::NordicSteel,
        Self::MagicalAlloy,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Copper => "copper",
            Self::Bronze => "bronze",
            Self::Iron => "iron",
            Self::Steel => "steel",
            Self::NordicSteel => "nordic steel",
            Self::MagicalAlloy => "magical alloy",
        }
    }

    /// What the metal adds, as the metal table has it.
    pub fn modifier(self) -> i32 {
        match self {
            Self::Copper => -1,
            Self::Bronze | Self::Iron => 0,
            Self::Steel => 1,
            Self::NordicSteel => 2,
            Self::MagicalAlloy => 3,
        }
    }
}

impl Material {
    /// What the metal does to the iron price, in tenths.
    pub fn price_tenths(self) -> u32 {
        match self {
            Self::Copper => 5,
            Self::Bronze => 8,
            Self::Iron => 10,
            Self::Steel => 30,
            Self::NordicSteel => 100,
            Self::MagicalAlloy => 400,
        }
    }
}

/// What a grave good is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Make {
    /// Copper, or fired clay for vessels.
    Copper,
    Bronze,
    Silver,
    Gold,
}

impl Make {
    pub const ALL: [Make; 4] = [Self::Copper, Self::Bronze, Self::Silver, Self::Gold];

    pub fn name(self) -> &'static str {
        match self {
            Self::Copper => "copper",
            Self::Bronze => "bronze",
            Self::Silver => "silver",
            Self::Gold => "gold",
        }
    }
}

/// The stones the dead were buried with, cheapest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GemKind {
    Amber,
    Jet,
    Garnet,
    Pearl,
    Amethyst,
    Sapphire,
    Ruby,
}

impl GemKind {
    pub const ALL: [GemKind; 7] = [
        Self::Amber,
        Self::Jet,
        Self::Garnet,
        Self::Pearl,
        Self::Amethyst,
        Self::Sapphire,
        Self::Ruby,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Amber => "amber",
            Self::Jet => "jet",
            Self::Garnet => "garnet",
            Self::Pearl => "pearl",
            Self::Amethyst => "amethyst",
            Self::Sapphire => "sapphire",
            Self::Ruby => "ruby",
        }
    }

    /// Worth in silver.
    pub fn price(self) -> u32 {
        match self {
            Self::Amber => 20,
            Self::Jet => 30,
            Self::Garnet => 50,
            Self::Pearl => 80,
            Self::Amethyst => 120,
            Self::Sapphire => 200,
            Self::Ruby => 300,
        }
    }
}

/// How worn an item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Condition {
    Rusted,
    Damaged,
    Average,
    Good,
    Pristine,
}

impl Condition {
    pub const ALL: [Condition; 5] = [
        Self::Rusted,
        Self::Damaged,
        Self::Average,
        Self::Good,
        Self::Pristine,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Rusted => "rusted",
            Self::Damaged => "damaged",
            Self::Average => "average",
            Self::Good => "good",
            Self::Pristine => "pristine",
        }
    }

    pub fn modifier(self) -> i32 {
        self as i32 - 2
    }

    /// What wear does to the price, in quarters.
    pub fn price_quarters(self) -> u32 {
        match self {
            Self::Rusted => 1,
            Self::Damaged => 2,
            Self::Average => 4,
            Self::Good => 6,
            Self::Pristine => 8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Quality {
    pub material: Material,
    pub condition: Condition,
}

impl Quality {
    pub const PLAIN: Quality = Quality {
        material: Material::Iron,
        condition: Condition::Average,
    };

    /// Combined bonus or penalty from metal and wear, never better than
    /// +4 or worse than -3.
    pub fn modifier(self) -> i32 {
        (self.material.modifier() + self.condition.modifier()).clamp(-3, 4)
    }

    /// What quality adds to the damage a piece of armour stops: half.
    pub fn armour_modifier(self) -> i32 {
        self.modifier() / 2
    }
}

/// Where an item currently is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemLocation {
    Ground(GridPos),
    Container(ContainerId),
    Equipped(EquipSlot),
    /// Used up or destroyed: a torch burnt to the stub, oil poured out.
    Gone,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub kind: ItemKind,
    pub location: ItemLocation,
    /// Storage carried by this item (bags).
    pub container: Option<ContainerId>,
    /// Metal and wear, for kinds that have them.
    pub quality: Option<Quality>,
    /// Burning right now (light sources only).
    pub lit: bool,
    /// Turns of burning left (light sources only).
    pub fuel: u32,
    /// How many there are, for things carried in bundles.
    pub count: u32,
    /// Copper, bronze, silver or gold, for grave goods and coins.
    pub make: Option<Make>,
    /// The stone, for gems and for pieces set with one.
    pub gem: Option<GemKind>,
    /// Known for what it is. A gem is a "stone" until someone names it.
    pub identified: bool,
    /// The looter has had their one look at it with Lore.
    pub studied: bool,
    /// A piece with a history: worth three times its like.
    pub notable: bool,
    /// The lock a key turns.
    pub opens: Option<StructureId>,
    /// Turned on its side in the grid.
    pub rotated: bool,
}

impl Item {
    /// One of a kind, nowhere yet: plain iron where that applies,
    /// bronze where it is a grave good.
    pub fn blank(kind: ItemKind) -> Self {
        Self {
            kind,
            location: ItemLocation::Gone,
            container: None,
            quality: kind.has_quality().then_some(Quality::PLAIN),
            lit: false,
            fuel: kind.burn_turns(),
            count: kind.bundle(),
            make: kind.has_make().then_some(Make::Bronze),
            gem: None,
            identified: true,
            studied: false,
            notable: false,
            opens: None,
            rotated: false,
        }
    }

    /// Name as shown to the player, with "storied" before a piece of
    /// note.
    pub fn display_name(&self) -> String {
        if self.notable {
            format!("storied {}", self.plain_name())
        } else {
            self.plain_name()
        }
    }

    /// Name as shown to the player, e.g. "rusted bronze sword", "gold
    /// chalice", "silver pieces (40)".
    fn plain_name(&self) -> String {
        let kind = self.kind;
        let counted = |name: String| {
            if self.count > 1 || kind.bundle() > 1 {
                format!("{name} ({})", self.count)
            } else {
                name
            }
        };
        match kind {
            ItemKind::Coins => {
                return counted(
                    match self.make {
                        Some(Make::Gold) => "gold crowns",
                        Some(Make::Silver) => "silver pieces",
                        _ => "copper bits",
                    }
                    .to_string(),
                )
            }
            ItemKind::Gem => {
                return counted(match self.gem.filter(|_| self.identified) {
                    Some(gem) => gem.name().to_string(),
                    None => "uncut stone".to_string(),
                })
            }
            ItemKind::GemRing | ItemKind::GemNecklace => {
                let piece = if kind == ItemKind::GemRing {
                    "ring"
                } else {
                    "necklace"
                };
                let metal = self
                    .make
                    .map_or(String::new(), |m| format!("{} ", m.name()));
                return match self.gem.filter(|_| self.identified) {
                    Some(gem) => format!("{metal}{piece} set with {}", gem.name()),
                    None => format!("{metal}{piece} set with a stone"),
                };
            }
            _ => {}
        }
        if let Some(make) = self.make {
            // Pottery is clay where metal would be copper.
            let stuff = match (make, kind) {
                (Make::Copper, ItemKind::Bowl | ItemKind::Figurine) => "clay",
                (make, _) => make.name(),
            };
            return format!("{stuff} {}", kind.name());
        }
        counted(match self.quality {
            Some(q) if q.condition == Condition::Average => {
                format!("{} {}", q.material.name(), kind.name())
            }
            Some(q) => format!(
                "{} {} {}",
                q.condition.name(),
                q.material.name(),
                kind.name()
            ),
            None => kind.name().to_string(),
        })
    }

    /// Weight in tenths of a stone, not counting what is inside it.
    /// Coins weigh a stone a hundred.
    pub fn weight(&self) -> u32 {
        match self.kind {
            ItemKind::Coins => self.count.div_ceil(10),
            ItemKind::Arrows | ItemKind::Spikes => self.kind.weight(),
            kind => kind.weight() * self.count.max(1),
        }
    }

    /// What it is worth, in tenths of a silver piece: the price in the
    /// tables, by metal and wear for gear and by make for grave goods. A
    /// stone nobody has named is valued as the cheapest it could be.
    pub fn value(&self) -> u32 {
        let kind = self.kind;
        let each = match kind {
            ItemKind::Coins => match self.make {
                Some(Make::Gold) => 100,
                Some(Make::Silver) => 10,
                _ => 1,
            },
            ItemKind::Gem => 10 * self.gem_price(),
            _ => {
                let base = match (kind.make_prices(), self.make) {
                    (Some(prices), make) => prices[make.unwrap_or(Make::Copper) as usize],
                    (None, _) => kind.def().price,
                };
                let gem = if matches!(kind, ItemKind::GemRing | ItemKind::GemNecklace) {
                    self.gem_price()
                } else {
                    0
                };
                let tenths = match self.quality {
                    // Iron price, times the metal, times the wear, never
                    // under one silver.
                    Some(q) => (base * q.material.price_tenths() * q.condition.price_quarters()
                        / 4)
                    .max(10),
                    None => base * 10,
                };
                tenths + gem * 10
            }
        };
        let all = match kind {
            ItemKind::Arrows | ItemKind::Spikes => each * self.count / kind.bundle().max(1),
            _ => each * self.count.max(1),
        };
        if self.notable {
            all * 3
        } else {
            all
        }
    }

    fn gem_price(&self) -> u32 {
        match self.gem {
            Some(gem) if self.identified => gem.price(),
            _ => GemKind::Amber.price(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_from_the_sheet() {
        assert_eq!(ItemKind::Sword.grid_size(), (1, 3));
        assert_eq!(ItemKind::Shovel.grid_size(), (1, 4));
        assert_eq!(ItemKind::ChainmailCoat.grid_size(), (2, 3));
        assert_eq!(ItemKind::Amphora.grid_size(), (1, 3));
        // Everything fits in a bag.
        for kind in ItemKind::ALL {
            let (w, h) = kind.grid_size();
            assert!(w <= 6 && h <= 5, "{kind:?}");
        }
    }

    #[test]
    fn quality_modifiers() {
        assert_eq!(Condition::Pristine.modifier(), 2);
        assert_eq!(Condition::Rusted.modifier(), -2);
        let q = Quality {
            material: Material::NordicSteel,
            condition: Condition::Damaged,
        };
        assert_eq!(q.modifier(), 1);
        assert!(ItemKind::Sword.has_quality());
        assert!(!ItemKind::Gem.has_quality());
    }

    fn item(kind: ItemKind) -> Item {
        Item {
            make: None,
            ..Item::blank(kind)
        }
    }

    #[test]
    fn prices_follow_the_formula() {
        // The worked examples of the price table.
        let sword = |material, condition| Item {
            quality: Some(Quality {
                material,
                condition,
            }),
            ..item(ItemKind::Sword)
        };
        assert_eq!(sword(Material::Bronze, Condition::Damaged).value(), 320);
        assert_eq!(sword(Material::Iron, Condition::Average).value(), 800);
        assert_eq!(sword(Material::Steel, Condition::Good).value(), 3600);
        let coat = Item {
            quality: Some(Quality {
                material: Material::Iron,
                condition: Condition::Rusted,
            }),
            ..item(ItemKind::ChainmailCoat)
        };
        assert_eq!(coat.value(), 1000);
        // Grave goods by what they are made of.
        let chalice = |make| Item {
            make: Some(make),
            ..item(ItemKind::Chalice)
        };
        assert_eq!(chalice(Make::Bronze).value(), 100);
        assert_eq!(chalice(Make::Gold).value(), 1500);
        assert_eq!(chalice(Make::Gold).display_name(), "gold chalice");
        // Coins are money, and a hundred weigh a stone.
        let crowns = Item {
            make: Some(Make::Gold),
            count: 100,
            ..item(ItemKind::Coins)
        };
        assert_eq!((crowns.value(), crowns.weight()), (10_000, 10));
        assert_eq!(crowns.display_name(), "gold crowns (100)");
        // A stone is worth little until it has a name.
        let mut ruby = Item {
            gem: Some(GemKind::Ruby),
            identified: false,
            ..item(ItemKind::Gem)
        };
        assert_eq!(
            (ruby.display_name().as_str(), ruby.value()),
            ("uncut stone", 200)
        );
        ruby.identified = true;
        assert_eq!((ruby.display_name().as_str(), ruby.value()), ("ruby", 3000));
    }

    #[test]
    fn every_kind_is_a_row_with_a_weight_and_a_price() {
        for kind in ItemKind::ALL {
            let def = kind.def();
            assert!(!def.name.is_empty());
            assert!(def.weight <= 120, "{kind:?}");
            assert!(def.price > 0 || *kind == ItemKind::Key, "{kind:?}");
        }
        assert_eq!(ItemKind::ChainmailCoat.weight(), 120);
        assert!(ItemKind::Urn.is_fragile() && !ItemKind::Sword.is_fragile());
    }
}
