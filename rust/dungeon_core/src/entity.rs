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
}

impl StructureKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Statue => "statue",
            Self::Chest => "chest",
            Self::Sarcophagus => "sarcophagus",
            Self::Door => "door",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Statue => "A marble statue, depicting a king from the past.",
            Self::Chest => "A wooden treasure chest. Who knows what it holds?",
            Self::Sarcophagus => "An old stone coffin.",
            Self::Door => "A wooden door.",
        }
    }

    /// Whether the structure can be opened and closed.
    pub fn is_openable(self) -> bool {
        matches!(self, Self::Chest | Self::Door)
    }

    /// Grid size of the storage it carries, if any.
    pub fn container_size(self) -> Option<(u32, u32)> {
        match self {
            Self::Chest => Some((8, 6)),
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
}

impl Structure {
    /// Whether this structure stops actors from entering its cell. Only a
    /// closed door does; chests and statues are drawn on walkable floor in
    /// the original and never blocked movement.
    pub fn blocks_movement(&self) -> bool {
        self.kind == StructureKind::Door && self.state == OpenState::Closed
    }
}

/// Equipment slots of a humanoid, numbered like the original's `char_slot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EquipSlot {
    MainHand = 0,
    Head = 1,
    Body = 2,
    Bag = 3,
    OffHand = 4,
    Trinket = 5,
    Belt = 6,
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
        Self::Belt,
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
            Self::Belt => "Belt",
            Self::Feet => "Feet",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemKind {
    Chainmail,
    Sword,
    Torch,
    Bag,
}

impl ItemKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Chainmail => "chainmail coat",
            Self::Sword => "sword",
            Self::Torch => "torch",
            Self::Bag => "bag",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Chainmail => "A chainmail coat.",
            Self::Sword => "A sword.",
            Self::Torch => "A torch.",
            Self::Bag => "A bag.",
        }
    }

    /// Size in container cells (width, height).
    pub fn grid_size(self) -> (u32, u32) {
        match self {
            Self::Chainmail => (2, 3),
            Self::Sword => (1, 3),
            Self::Torch => (1, 2),
            Self::Bag => (1, 1),
        }
    }

    /// Equipment slots the item may go into.
    pub fn equip_slots(self) -> &'static [EquipSlot] {
        match self {
            Self::Sword | Self::Torch => &[EquipSlot::MainHand, EquipSlot::OffHand],
            Self::Chainmail => &[EquipSlot::Body],
            Self::Bag => &[EquipSlot::Bag],
        }
    }

    /// Grid size of the storage it carries, if any.
    pub fn container_size(self) -> Option<(u32, u32)> {
        match self {
            Self::Bag => Some((6, 5)),
            _ => None,
        }
    }
}

/// Where an item currently is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemLocation {
    Ground(GridPos),
    Container(ContainerId),
    Equipped(EquipSlot),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub kind: ItemKind,
    pub location: ItemLocation,
    /// Storage carried by this item (bags).
    pub container: Option<ContainerId>,
}
