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
        }
    }

    /// Whether the structure can be opened and closed.
    pub fn is_openable(self) -> bool {
        matches!(self, Self::Chest | Self::Door | Self::Sarcophagus)
    }

    /// Grid size of the storage it carries, if any.
    pub fn container_size(self) -> Option<(u32, u32)> {
        match self {
            Self::Chest => Some((8, 6)),
            Self::Sarcophagus => Some((6, 3)),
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
}

const HANDS: &[EquipSlot] = &[EquipSlot::MainHand, EquipSlot::OffHand];
const MAIN_HAND: &[EquipSlot] = &[EquipSlot::MainHand];
const OFF_HAND: &[EquipSlot] = &[EquipSlot::OffHand];
const NONE: &[EquipSlot] = &[];

macro_rules! items {
    ($( $variant:ident: $name:literal, $cat:ident, $w:literal x $h:literal, $slots:expr; )*) => {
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
    Sword: "sword", Weapon, 1 x 3, HANDS;
    Dagger: "dagger", Weapon, 1 x 2, HANDS;
    Knife: "knife", Weapon, 1 x 1, HANDS;
    Spear: "spear", Weapon, 1 x 4, HANDS;
    Axe: "axe", Weapon, 1 x 2, HANDS;
    TwoHandedSword: "two-handed sword", Weapon, 1 x 4, MAIN_HAND;
    TwoHandedAxe: "two-handed axe", Weapon, 2 x 4, MAIN_HAND;
    Mace: "mace", Weapon, 1 x 3, HANDS;
    TwoHandedMace: "two-handed mace", Weapon, 2 x 4, MAIN_HAND;
    Bow: "bow", Weapon, 1 x 3, MAIN_HAND;
    Shield: "shield", Weapon, 2 x 3, OFF_HAND;
    // Tools
    Torch: "torch", Tool, 1 x 2, HANDS;
    Handaxe: "handaxe", Tool, 1 x 2, HANDS;
    Pickaxe: "pickaxe", Tool, 1 x 3, HANDS;
    Shovel: "shovel", Tool, 1 x 4, HANDS;
    Scroll: "scroll", Tool, 1 x 1, NONE;
    OilLamp: "oil lamp", Tool, 1 x 1, HANDS;
    OilFlask: "oil flask", Tool, 1 x 1, NONE;
    Crowbar: "crowbar", Tool, 1 x 3, HANDS;
    Rope: "rope", Tool, 1 x 2, NONE;
    Bandage: "bandage", Tool, 1 x 1, NONE;
    Arrows: "arrows", Tool, 1 x 2, NONE;
    // Wearables
    ChainmailCoat: "chainmail coat", Wearable, 2 x 3, &[EquipSlot::Body];
    ChainmailCoif: "chainmail coif", Wearable, 2 x 2, &[EquipSlot::Head];
    ChainmailLegs: "chainmail legs", Wearable, 2 x 2, &[EquipSlot::Legs];
    LeatherCap: "leather cap", Wearable, 1 x 1, &[EquipSlot::Head];
    LeatherCoat: "leather coat", Wearable, 2 x 2, &[EquipSlot::Body];
    LeatherLegs: "leather legs", Wearable, 1 x 2, &[EquipSlot::Legs];
    LeatherBoots: "leather boots", Wearable, 1 x 1, &[EquipSlot::Feet];
    LinenBoots: "linen boots", Wearable, 1 x 1, &[EquipSlot::Feet];
    Sandals: "sandals", Wearable, 1 x 1, &[EquipSlot::Feet];
    LinenTunic: "linen tunic", Wearable, 2 x 2, &[EquipSlot::Body];
    // Loot
    Coins: "coins", Loot, 1 x 1, NONE;
    Chalice: "chalice", Loot, 1 x 1, NONE;
    Amphora: "amphora", Loot, 1 x 3, NONE;
    Gem: "gem", Loot, 1 x 1, NONE;
    Plate: "plate", Loot, 1 x 1, NONE;
    Necklace: "necklace", Loot, 1 x 1, &[EquipSlot::Trinket];
    Ring: "ring", Loot, 1 x 1, &[EquipSlot::Trinket];
    GemRing: "ring with a gem", Loot, 1 x 1, &[EquipSlot::Trinket];
    GemNecklace: "necklace with a gem", Loot, 1 x 1, &[EquipSlot::Trinket];
    // Containers
    Bag: "bag", Container, 1 x 1, &[EquipSlot::Bag];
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
            _ => None,
        }
    }

    /// How many come in a fresh bundle; 1 for single things.
    pub fn bundle(self) -> u32 {
        match self {
            Self::Arrows => 20,
            _ => 1,
        }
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
}

impl Item {
    /// Name as shown to the player, e.g. "rusted bronze sword".
    pub fn display_name(&self) -> String {
        if self.kind.bundle() > 1 {
            return format!("{} ({})", self.kind.name(), self.count);
        }
        match self.quality {
            Some(q) if q.condition == Condition::Average => {
                format!("{} {}", q.material.name(), self.kind.name())
            }
            Some(q) => format!(
                "{} {} {}",
                q.condition.name(),
                q.material.name(),
                self.kind.name()
            ),
            None => self.kind.name().to_string(),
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
}
