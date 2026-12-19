//! The numbers of a fight: what weapons and armour do, what creatures
//! are made of, and the attack roll itself.

use crate::actor::ActorKind;
use crate::check::{Modifier, DEGREE_STEP};
use crate::entity::ItemKind;
use crate::rng::Rng;
use crate::wound::Location;

/// How a weapon bites. Bone shrugs off edges and points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Edge {
    Edged,
    Pointed,
    Blunt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeaponStats {
    pub damage: i32,
    pub edge: Edge,
    /// Time of one strike, in hundredths of a turn.
    pub turns_x100: u32,
    pub two_handed: bool,
    /// Added to Defence when parrying with it.
    pub parry: i32,
    /// Added to the attack: -1 for tools pressed into service.
    pub to_hit: i32,
    /// Strikes two tiles away, and at whatever steps up to its wielder.
    pub reach: bool,
    /// Shoots: uses Marksmanship and needs arrows.
    pub ranged: bool,
}

const fn weapon(damage: i32, edge: Edge) -> WeaponStats {
    WeaponStats {
        damage,
        edge,
        turns_x100: 100,
        two_handed: false,
        parry: 0,
        to_hit: 0,
        reach: false,
        ranged: false,
    }
}

/// Bare hands: Might in place of Melee.
pub const UNARMED: WeaponStats = weapon(1, Edge::Blunt);

impl ItemKind {
    /// What the item does when swung, if it can be.
    pub fn weapon(self) -> Option<WeaponStats> {
        use Edge::*;
        let two = |w: WeaponStats| WeaponStats {
            two_handed: true,
            turns_x100: 150,
            ..w
        };
        let tool = |w: WeaponStats| WeaponStats { to_hit: -1, ..w };
        Some(match self {
            Self::Knife => WeaponStats {
                turns_x100: 50,
                ..weapon(1, Edged)
            },
            Self::Dagger => WeaponStats {
                turns_x100: 50,
                ..weapon(2, Pointed)
            },
            Self::Handaxe | Self::Axe => weapon(3, Edged),
            Self::Sword => WeaponStats {
                parry: 1,
                ..weapon(3, Edged)
            },
            Self::Mace => weapon(3, Blunt),
            Self::Spear => WeaponStats {
                reach: true,
                ..weapon(3, Pointed)
            },
            Self::TwoHandedSword => two(weapon(5, Edged)),
            Self::TwoHandedAxe => two(weapon(6, Edged)),
            Self::TwoHandedMace => two(weapon(5, Blunt)),
            Self::Bow => WeaponStats {
                ranged: true,
                two_handed: true,
                ..weapon(3, Pointed)
            },
            Self::Pickaxe => tool(weapon(3, Blunt)),
            Self::Shovel => tool(weapon(2, Blunt)),
            Self::Crowbar => tool(weapon(2, Blunt)),
            Self::Torch => tool(weapon(1, Blunt)),
            _ => return None,
        })
    }

    /// The body part the item protects and how much damage it stops.
    pub fn armour(self) -> Option<(Location, i32)> {
        Some(match self {
            Self::LeatherCap => (Location::Head, 1),
            Self::LeatherCoat => (Location::Body, 1),
            Self::LeatherLegs => (Location::Legs, 1),
            Self::ChainmailCoif => (Location::Head, 3),
            Self::ChainmailCoat => (Location::Body, 3),
            Self::ChainmailLegs => (Location::Legs, 3),
            _ => return None,
        })
    }

    /// Added to Defence when held.
    pub fn shield_bonus(self) -> i32 {
        if self == Self::Shield {
            2
        } else {
            0
        }
    }
}

/// A creature's stat block, as the bestiary gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreatureStats {
    pub tier: u32,
    pub attack: i32,
    pub defence: i32,
    pub damage: i32,
    pub armour: i32,
    pub threshold: i32,
    pub hits: u32,
    /// Turns per step, in hundredths: 100 is a looter's walk.
    pub pace_x100: u32,
    /// Rolled on 2d6 when things go badly; a roll above it breaks the
    /// creature. `None` never checks.
    pub morale: Option<i32>,
    pub initiative: i32,
    /// Strength plus Might, for grabbing and being shoved.
    pub might: i32,
    /// Bone: edges and points do half damage.
    pub bone: bool,
    /// Many small bodies: shields and parries do not count against it.
    pub swarm: bool,
    /// Its first hit takes hold instead of wounding.
    pub grabs: bool,
    /// How far it sees in the dark, and how far it sees a carried light.
    pub sight: i32,
    pub sight_of_light: i32,
}

impl ActorKind {
    pub fn stats(self) -> Option<CreatureStats> {
        Some(match self {
            Self::Looter => return None,
            Self::RatPack => CreatureStats {
                tier: 1,
                attack: 3,
                defence: 10,
                damage: 2,
                armour: 0,
                threshold: 3,
                hits: 3,
                pace_x100: 80,
                morale: Some(6),
                initiative: 8,
                might: 2,
                bone: false,
                swarm: true,
                grabs: false,
                sight: 3,
                sight_of_light: 12,
            },
            Self::BoneWalker => CreatureStats {
                tier: 1,
                attack: 4,
                defence: 9,
                damage: 4,
                armour: 0,
                threshold: 5,
                hits: 3,
                pace_x100: 100,
                morale: None,
                initiative: 5,
                might: 4,
                bone: true,
                swarm: false,
                grabs: false,
                sight: 8,
                sight_of_light: 20,
            },
            Self::Shambler => CreatureStats {
                tier: 1,
                attack: 3,
                defence: 7,
                damage: 5,
                armour: 0,
                threshold: 6,
                hits: 5,
                pace_x100: 150,
                morale: None,
                initiative: 3,
                might: 7,
                bone: false,
                swarm: false,
                grabs: true,
                sight: 8,
                sight_of_light: 20,
            },
        })
    }
}

/// An attack as rolled, with everything that went into it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttackRoll {
    /// Who does what to whom, e.g. "You strike at the bone-walker".
    pub label: String,
    pub dice: (u8, u8),
    /// Everything added to the dice, in the order the log gives it.
    pub parts: Vec<Modifier>,
    pub total: i32,
    pub defence: i32,
    pub hit: bool,
    pub critical: bool,
    pub fumble: bool,
    /// One for each full three points over the Defence, and one more on a
    /// critical.
    pub degrees: u32,
}

/// An attack with the dice given.
pub fn resolve_attack(
    label: String,
    parts: Vec<Modifier>,
    defence: i32,
    dice: (u8, u8),
) -> AttackRoll {
    let total = dice.0 as i32 + dice.1 as i32 + parts.iter().map(|m| m.value).sum::<i32>();
    let critical = dice == (6, 6);
    let fumble = dice == (1, 1);
    let hit = !fumble && (critical || total >= defence);
    let degrees = if hit {
        ((total - defence).max(0) / DEGREE_STEP) as u32 + critical as u32
    } else {
        0
    };
    AttackRoll {
        label,
        dice,
        parts,
        total,
        defence,
        hit,
        critical,
        fumble,
        degrees,
    }
}

pub fn roll_attack(rng: &mut Rng, label: String, parts: Vec<Modifier>, defence: i32) -> AttackRoll {
    let dice = (rng.range(1, 6) as u8, rng.range(1, 6) as u8);
    resolve_attack(label, parts, defence, dice)
}

/// Chance in percent that an attack with this bonus hits this Defence.
pub fn hit_chance(bonus: i32, defence: i32) -> u32 {
    let mut hits = 0;
    for a in 1..=6u8 {
        for b in 1..=6u8 {
            if resolve_attack(
                String::new(),
                vec![Modifier::new("", bonus)],
                defence,
                (a, b),
            )
            .hit
            {
                hits += 1;
            }
        }
    }
    (hits * 100 + 18) / 36
}

impl AttackRoll {
    /// The line for the log, for example: `You strike at the bone-walker:
    /// 2d6 (5+2) + Strength 3 + Melee 1 + tool as a weapon -1 = 10 against
    /// Defence 9. A hit.`
    pub fn describe(&self) -> String {
        let mut line = format!("{}: 2d6 ({}+{})", self.label, self.dice.0, self.dice.1);
        for (i, m) in self.parts.iter().enumerate() {
            // Ratings read as "Strength 3"; adjustments as "darkness -3".
            if i < 2 && m.value >= 0 {
                line += &format!(" + {} {}", m.label, m.value);
            } else {
                line += &format!(" + {} {:+}", m.label, m.value);
            }
        }
        line += &format!(" = {} against Defence {}. ", self.total, self.defence);
        line += match (self.critical, self.fumble, self.hit) {
            (true, _, _) => "Double sixes: a critical hit.",
            (_, true, _) => "Double ones: a fumble.",
            (_, _, true) => "A hit.",
            _ => "A miss.",
        };
        line
    }
}

/// Damage a creature of bone takes from a blow that got through armour.
pub fn against_bone(damage: i32, edge: Edge) -> i32 {
    if damage > 0 && edge != Edge::Blunt {
        (damage / 2).max(1)
    } else {
        damage
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapons_follow_the_table() {
        let dmg = |k: ItemKind| k.weapon().unwrap().damage;
        assert_eq!(dmg(ItemKind::Knife), 1);
        assert_eq!(dmg(ItemKind::Dagger), 2);
        assert_eq!(dmg(ItemKind::Sword), 3);
        assert_eq!(dmg(ItemKind::TwoHandedAxe), 6);
        assert_eq!(dmg(ItemKind::Pickaxe), 3);
        assert_eq!(ItemKind::Dagger.weapon().unwrap().turns_x100, 50);
        assert_eq!(ItemKind::TwoHandedSword.weapon().unwrap().turns_x100, 150);
        assert_eq!(ItemKind::Sword.weapon().unwrap().parry, 1);
        assert_eq!(ItemKind::Pickaxe.weapon().unwrap().to_hit, -1);
        assert_eq!(ItemKind::Mace.weapon().unwrap().edge, Edge::Blunt);
        assert!(ItemKind::Spear.weapon().unwrap().reach);
        assert!(ItemKind::Bow.weapon().unwrap().ranged);
        assert_eq!(ItemKind::Coins.weapon(), None);
        assert_eq!(ItemKind::ChainmailCoat.armour(), Some((Location::Body, 3)));
        assert_eq!(ItemKind::LeatherCap.armour(), Some((Location::Head, 1)));
        assert_eq!(ItemKind::LinenTunic.armour(), None);
        assert_eq!(ItemKind::Shield.shield_bonus(), 2);
    }

    #[test]
    fn stat_blocks_match_the_bestiary() {
        let rat = ActorKind::RatPack.stats().unwrap();
        assert_eq!(
            (rat.attack, rat.defence, rat.damage, rat.threshold, rat.hits),
            (3, 10, 2, 3, 3)
        );
        assert_eq!(rat.morale, Some(6));
        let bones = ActorKind::BoneWalker.stats().unwrap();
        assert_eq!(
            (
                bones.attack,
                bones.defence,
                bones.damage,
                bones.threshold,
                bones.hits
            ),
            (4, 9, 4, 5, 3)
        );
        assert!(bones.bone && bones.morale.is_none());
        let shambler = ActorKind::Shambler.stats().unwrap();
        assert_eq!(
            (
                shambler.attack,
                shambler.defence,
                shambler.damage,
                shambler.threshold,
                shambler.hits
            ),
            (3, 7, 5, 6, 5)
        );
        assert!(shambler.grabs);
        assert_eq!(ActorKind::RatPack.speed(), 125);
        assert_eq!(ActorKind::BoneWalker.speed(), 100);
        assert_eq!(ActorKind::Shambler.speed(), 66);
        assert!(ActorKind::Looter.stats().is_none());
    }

    #[test]
    fn the_worked_fight_from_the_rules() {
        // Hob the gravedigger strikes a bone-walker with a pickaxe.
        let parts = vec![
            Modifier::new("Strength", 3),
            Modifier::new("Melee", 1),
            Modifier::new("tool as a weapon", -1),
        ];
        let roll = resolve_attack(
            "You strike at the bone-walker".into(),
            parts.clone(),
            9,
            (5, 2),
        );
        assert!(roll.hit);
        assert_eq!((roll.total, roll.degrees), (10, 0));
        assert_eq!(
            roll.describe(),
            "You strike at the bone-walker: 2d6 (5+2) + Strength 3 + Melee 1 + tool as a weapon -1 = 10 against Defence 9. A hit."
        );
        // The bone-walker strikes back at Defence 10: 13, one degree.
        let roll = resolve_attack(
            "The bone-walker strikes at you".into(),
            vec![Modifier::new("Attack", 4)],
            10,
            (4, 5),
        );
        assert!(roll.hit);
        assert_eq!((roll.total, roll.degrees), (13, 1));
        // A miss, a fumble and a critical.
        assert!(!resolve_attack(String::new(), parts.clone(), 9, (2, 3)).hit);
        let fumble = resolve_attack(String::new(), parts.clone(), 2, (1, 1));
        assert!(fumble.fumble && !fumble.hit);
        let critical = resolve_attack(String::new(), parts, 30, (6, 6));
        assert!(critical.critical && critical.hit);
        assert_eq!(critical.degrees, 1);
    }

    #[test]
    fn bone_halves_edges_and_points_but_not_blunt() {
        assert_eq!(against_bone(6, Edge::Edged), 3);
        assert_eq!(against_bone(5, Edge::Pointed), 2);
        assert_eq!(against_bone(1, Edge::Edged), 1);
        assert_eq!(against_bone(0, Edge::Edged), 0);
        assert_eq!(against_bone(6, Edge::Blunt), 6);
    }

    #[test]
    fn hit_chances() {
        // Needs 7 or more on 2d6: 21 in 36.
        assert_eq!(hit_chance(3, 10), 58);
        // Only the fumble misses.
        assert_eq!(hit_chance(10, 5), 97);
        // Only the critical hits.
        assert_eq!(hit_chance(0, 20), 3);
    }
}
