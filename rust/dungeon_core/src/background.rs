//! Backgrounds: ready-made ways to spend the creation points, each with a
//! starting kit. A background sets where a looter begins and never limits
//! what they may buy later.

use crate::entity::{EquipSlot, ItemKind};
use crate::rules::{Attribute, Character, Skill, CREATION_POINTS};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Background {
    Thief,
    Ranger,
    Warrior,
    Knight,
    Barbarian,
    Mage,
    Sorcerer,
    Gravedigger,
    Necromancer,
}

/// Where a kit item starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum KitPlace {
    Worn(EquipSlot),
    Pack,
}

#[cfg(test)]
use KitPlace::Worn;

/// What every looter leaves camp with, whatever their background.
pub fn common_kit() -> &'static [(ItemKind, KitPlace)] {
    &crate::data::data().backgrounds.common_kit
}

/// All that a looter of this background sets out with, the bag first. The
/// background's own gear takes a slot before common gear does.
pub fn whole_kit(background: Option<Background>) -> Vec<(ItemKind, KitPlace)> {
    let own = background.map(|b| b.kit()).unwrap_or_default();
    let without = background.map_or(&[][..], |b| &b.def().without);
    let (bags, rest): (Vec<_>, Vec<_>) = common_kit()
        .iter()
        .partition(|(kind, _)| *kind == ItemKind::Bag);
    let mut kit: Vec<(ItemKind, KitPlace)> = Vec::new();
    for &(kind, place) in bags.into_iter().chain(own).chain(rest) {
        let taken = |k: &(ItemKind, KitPlace)| k.1 == place && place != KitPlace::Pack;
        if !without.contains(&kind) && !kit.iter().any(taken) {
            kit.push((kind, place));
        }
    }
    kit
}

impl Background {
    pub const ALL: [Background; 9] = [
        Self::Thief,
        Self::Ranger,
        Self::Warrior,
        Self::Knight,
        Self::Barbarian,
        Self::Mage,
        Self::Sorcerer,
        Self::Gravedigger,
        Self::Necromancer,
    ];

    pub(crate) fn def(self) -> &'static crate::data::BackgroundDef {
        crate::data::data().background(self)
    }

    pub fn name(self) -> &'static str {
        &self.def().name
    }

    pub fn description(self) -> &'static str {
        &self.def().description
    }

    /// Ratings raised above the starting values.
    pub fn attributes(self) -> &'static [(Attribute, u8)] {
        &self.def().attributes
    }

    pub fn skills(self) -> &'static [(Skill, u8)] {
        &self.def().skills
    }

    /// The three skills the background is known for.
    pub fn strong_skills(self) -> [Skill; 3] {
        let s = self.skills();
        [s[0].0, s[1].0, s[2].0]
    }

    /// Gear on top of the common kit.
    pub fn kit(self) -> &'static [(ItemKind, KitPlace)] {
        &self.def().kit
    }

    /// The purse a new looter reaches camp with.
    pub fn silver(self) -> u32 {
        self.def().silver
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
