//! Backgrounds: ready-made ways to spend the creation points, each with a
//! starting kit. A background sets where a looter begins and never limits
//! what they may buy later.

use crate::entity::{EquipSlot, ItemKind};
use crate::rules::{Attribute, Character, Skill, CREATION_POINTS};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Background {
    Thief,
    Ranger,
    Warrior,
    Knight,
    Barbarian,
    Mage,
    Sorcerer,
    Gravedigger,
}

/// Where a kit item starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KitPlace {
    Worn(EquipSlot),
    Pack,
}

use Attribute as A;
use ItemKind as I;
use KitPlace::{Pack, Worn};
use Skill as S;

/// What every looter leaves camp with, whatever their background.
pub const COMMON_KIT: &[(ItemKind, KitPlace)] = &[
    (I::Bag, Worn(EquipSlot::Bag)),
    (I::LinenTunic, Worn(EquipSlot::Body)),
    (I::Sandals, Worn(EquipSlot::Feet)),
    (I::Torch, Pack),
    (I::Torch, Pack),
    (I::Bandage, Pack),
    (I::Bandage, Pack),
    (I::Bandage, Pack),
];

impl Background {
    pub const ALL: [Background; 8] = [
        Self::Thief,
        Self::Ranger,
        Self::Warrior,
        Self::Knight,
        Self::Barbarian,
        Self::Mage,
        Self::Sorcerer,
        Self::Gravedigger,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Thief => "Thief",
            Self::Ranger => "Ranger",
            Self::Warrior => "Warrior",
            Self::Knight => "Knight",
            Self::Barbarian => "Barbarian",
            Self::Mage => "Mage",
            Self::Sorcerer => "Sorcerer",
            Self::Gravedigger => "Gravedigger",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Thief => "Quiet feet and sharp eyes. Gets past what others must break, and carries the crowbar for what will not be passed.",
            Self::Ranger => "A hunter turned robber. Sees trouble early and answers it from a distance.",
            Self::Warrior => "A hired spear who knows how to hold a doorway and how to last a long fight.",
            Self::Knight => "Trained, armoured and unafraid. The mail leaves little room for anything else.",
            Self::Barbarian => "Raw strength and a hide like oak. Doors and lids give way, and so do most things that stand in front.",
            Self::Mage => "Learned in the old writing. Reads what the dead left and pays for sorcery with offerings.",
            Self::Sorcerer => "Has made a bargain with something in the dark, and has the nerve to keep it.",
            Self::Gravedigger => "Has dug more graves than they have robbed, so far. Tireless with pick and shovel, and packs a load well.",
        }
    }

    /// Ratings raised above the starting values.
    pub fn attributes(self) -> &'static [(Attribute, u8)] {
        match self {
            Self::Thief => &[(A::Agility, 4), (A::Wits, 3)],
            Self::Ranger => &[(A::Agility, 4), (A::Wits, 3)],
            Self::Warrior => &[(A::Strength, 3), (A::Agility, 3), (A::Endurance, 3)],
            Self::Knight => &[(A::Strength, 4), (A::Willpower, 3)],
            Self::Barbarian => &[(A::Strength, 4), (A::Endurance, 4)],
            Self::Mage => &[(A::Wisdom, 4), (A::Wits, 3)],
            Self::Sorcerer => &[(A::Willpower, 4), (A::Wisdom, 3)],
            Self::Gravedigger => &[(A::Strength, 3), (A::Endurance, 4)],
        }
    }

    pub fn skills(self) -> &'static [(Skill, u8)] {
        match self {
            Self::Thief => &[
                (S::Stealth, 4),
                (S::Detection, 3),
                (S::Dodge, 3),
                (S::Bargain, 2),
                (S::Crafting, 2),
                (S::Lore, 2),
                (S::Empathy, 2),
            ],
            Self::Ranger => &[
                (S::Marksmanship, 4),
                (S::Detection, 3),
                (S::Stealth, 3),
                (S::Healing, 2),
                (S::Stamina, 2),
                (S::Dodge, 2),
                (S::Brawn, 2),
            ],
            Self::Warrior => &[
                (S::Melee, 4),
                (S::Dodge, 3),
                (S::Stamina, 3),
                (S::Might, 2),
                (S::Brawn, 2),
                (S::Guts, 2),
                (S::Toil, 2),
                (S::Healing, 2),
            ],
            Self::Knight => &[
                (S::Melee, 4),
                (S::Guts, 3),
                (S::Brawn, 3),
                (S::Might, 2),
                (S::Stamina, 2),
                (S::Empathy, 2),
                (S::Bargain, 2),
            ],
            Self::Barbarian => &[
                (S::Might, 4),
                (S::Brawn, 3),
                (S::Stamina, 3),
                (S::Melee, 2),
                (S::Guts, 2),
            ],
            Self::Mage => &[
                (S::Lore, 4),
                (S::Witchcraft, 4),
                (S::Crafting, 2),
                (S::Detection, 2),
                (S::Healing, 2),
                (S::Poisons, 2),
            ],
            Self::Sorcerer => &[
                (S::Witchcraft, 4),
                (S::Guts, 3),
                (S::Poisons, 3),
                (S::Lore, 2),
                (S::Empathy, 2),
                (S::Brawn, 2),
                (S::Stealth, 2),
            ],
            Self::Gravedigger => &[
                (S::Toil, 4),
                (S::Packing, 3),
                (S::Stamina, 3),
                (S::Might, 2),
                (S::Brawn, 2),
                (S::Crafting, 2),
                (S::Bargain, 2),
            ],
        }
    }

    /// The three skills the background is known for.
    pub fn strong_skills(self) -> [Skill; 3] {
        let s = self.skills();
        [s[0].0, s[1].0, s[2].0]
    }

    /// Gear on top of [`COMMON_KIT`].
    pub fn kit(self) -> &'static [(ItemKind, KitPlace)] {
        const MAIN: KitPlace = Worn(EquipSlot::MainHand);
        const OFF: KitPlace = Worn(EquipSlot::OffHand);
        match self {
            Self::Thief => &[
                (I::Dagger, MAIN),
                (I::LeatherCap, Worn(EquipSlot::Head)),
                (I::Crowbar, Pack),
                (I::Rope, Pack),
            ],
            Self::Ranger => &[
                (I::Bow, MAIN),
                (I::LeatherCoat, Worn(EquipSlot::Body)),
                (I::Arrows, Pack),
                (I::Handaxe, Pack),
            ],
            Self::Warrior => &[
                (I::Spear, MAIN),
                (I::Shield, OFF),
                (I::LeatherCoat, Worn(EquipSlot::Body)),
            ],
            Self::Knight => &[
                (I::Sword, MAIN),
                (I::Shield, OFF),
                (I::ChainmailCoat, Worn(EquipSlot::Body)),
            ],
            Self::Barbarian => &[(I::TwoHandedAxe, MAIN)],
            Self::Mage => &[
                (I::Knife, MAIN),
                (I::OilLamp, Pack),
                (I::OilFlask, Pack),
                (I::Scroll, Pack),
                (I::Scroll, Pack),
            ],
            Self::Sorcerer => &[(I::Knife, MAIN), (I::Scroll, Pack)],
            Self::Gravedigger => &[
                (I::Pickaxe, MAIN),
                (I::Shovel, Pack),
                (I::Torch, Pack),
                (I::Torch, Pack),
                (I::Torch, Pack),
            ],
        }
    }

    /// A character with this background's ratings bought.
    pub fn character(self) -> Character {
        let mut c = Character::default();
        for (a, r) in self.attributes() {
            let ok = c.set_attribute(*a, *r, CREATION_POINTS);
            debug_assert!(ok, "{} cannot afford {}", self.name(), a.name());
        }
        for (s, r) in self.skills() {
            let ok = c.set_skill(*s, *r, CREATION_POINTS);
            debug_assert!(ok, "{} cannot afford {}", self.name(), s.name());
        }
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::CREATION_MAX_RATING;

    #[test]
    fn every_background_spends_exactly_the_creation_points() {
        for b in Background::ALL {
            let c = b.character();
            assert_eq!(c.points_spent(), CREATION_POINTS, "{}", b.name());
            for a in Attribute::ALL {
                assert!(c.attribute(a) <= CREATION_MAX_RATING);
            }
            for s in Skill::ALL {
                assert!(c.skill(s) <= CREATION_MAX_RATING);
            }
            // The ratings listed are the ones bought.
            for (a, r) in b.attributes() {
                assert_eq!(c.attribute(*a), *r);
            }
            for (s, r) in b.skills() {
                assert_eq!(c.skill(*s), *r);
            }
        }
    }

    #[test]
    fn kits_fit_the_body() {
        for b in Background::ALL {
            let mut taken = Vec::new();
            // The background's own gear goes on first and replaces
            // common gear in the same slot.
            for (kind, place) in b.kit() {
                if let Worn(slot) = place {
                    assert!(
                        kind.equip_slots().contains(slot),
                        "{}: {} does not go there",
                        b.name(),
                        kind.name()
                    );
                    assert!(!taken.contains(slot), "{}: slot used twice", b.name());
                    taken.push(*slot);
                }
            }
        }
    }

    #[test]
    fn a_barbarian_and_a_thief_are_different_people() {
        let barbarian = Background::Barbarian.character();
        let thief = Background::Thief.character();
        assert_eq!(barbarian.skill(Skill::Might), 4);
        assert_eq!(thief.skill(Skill::Might), 1);
        assert!(barbarian.stamina_pool() > thief.stamina_pool());
        assert!(thief.initiative() > barbarian.initiative());
        assert_eq!(
            Background::Thief.strong_skills(),
            [Skill::Stealth, Skill::Detection, Skill::Dodge]
        );
    }
}
