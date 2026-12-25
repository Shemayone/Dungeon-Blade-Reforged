//! The numbers of a fight: what weapons and armour do, what creatures
//! are made of, and the attack roll itself.

use crate::actor::ActorKind;
use crate::check::{Modifier, DEGREE_STEP};
use crate::entity::ItemKind;
use crate::rng::Rng;
use crate::wound::Location;

/// How a weapon bites. Bone shrugs off edges and points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Edge {
    Edged,
    Pointed,
    Blunt,
}

impl Edge {
    pub fn name(self) -> &'static str {
        match self {
            Edge::Edged => "edged",
            Edge::Pointed => "pointed",
            Edge::Blunt => "blunt",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct WeaponStats {
    pub damage: i32,
    pub edge: Edge,
    /// Time of one strike, in hundredths of a turn.
    #[serde(default = "a_turn")]
    pub turns_x100: u32,
    #[serde(default)]
    pub two_handed: bool,
    /// Added to Defence when parrying with it.
    #[serde(default)]
    pub parry: i32,
    /// Added to the attack: -1 for tools pressed into service.
    #[serde(default)]
    pub to_hit: i32,
    /// Strikes two tiles away, and at whatever steps up to its wielder.
    #[serde(default)]
    pub reach: bool,
    /// Strikes three tiles away, and at whatever comes within two.
    #[serde(default)]
    pub long: bool,
    /// Taken off a blow at something right beside its wielder, which is
    /// inside the point.
    #[serde(default)]
    pub close: i32,
    /// Damage it adds with both hands on it, for one that can be swung
    /// with either one or two.
    #[serde(default)]
    pub both: i32,
    /// Strength it asks for: each point short is 1 off the attack.
    #[serde(default)]
    pub strong: u8,
    /// Goes round a shield.
    #[serde(default)]
    pub round: bool,
    /// Shoots: uses Marksmanship and needs something to shoot.
    #[serde(default)]
    pub ranged: bool,
    /// What it shoots, where that is not arrows.
    #[serde(default)]
    pub shoots: Option<ItemKind>,
    /// Tiles it shoots without a penalty, and tiles for each point off
    /// beyond that.
    #[serde(default = "a_bowshot")]
    pub range: (i32, i32),
    /// Time to make it ready again after a shot, in hundredths of a turn.
    /// A weapon that has any shoots with its own strength and not with
    /// that of whoever holds it.
    #[serde(default)]
    pub load: u32,
    /// Quick in the hand: Agility serves as well as Strength, to hit and
    /// to parry.
    #[serde(default)]
    pub light: bool,
    /// Added to an aimed blow.
    #[serde(default)]
    pub aim: i32,
    /// Armour it goes past, beside what its edge does.
    #[serde(default)]
    pub pierce: i32,
    /// Does more to an arm or a leg.
    #[serde(default)]
    pub hews: bool,
    /// Damage it adds against what is unaware, wide open or has hold.
    #[serde(default)]
    pub gap: i32,
}

fn a_turn() -> u32 {
    100
}

fn a_bowshot() -> (i32, i32) {
    (5, 3)
}

impl WeaponStats {
    /// How many tiles off it strikes.
    pub fn tiles(&self) -> i32 {
        match (self.long, self.reach) {
            (true, _) => 3,
            (_, true) => 2,
            _ => 1,
        }
    }

    /// What it shoots, if it shoots.
    pub fn ammunition(&self) -> Option<ItemKind> {
        self.ranged.then(|| self.shoots.unwrap_or(ItemKind::Arrows))
    }

    /// What the distance takes off a shot.
    pub fn too_far(&self, tiles: i32) -> i32 {
        let (free, step) = self.range;
        ((tiles - free).max(0) + step - 1) / step
    }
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
        long: false,
        close: 0,
        both: 0,
        strong: 0,
        round: false,
        ranged: false,
        shoots: None,
        range: (5, 3),
        load: 0,
        light: false,
        aim: 0,
        pierce: 0,
        hews: false,
        gap: 0,
    }
}

/// Bare hands: Might in place of Melee.
pub const UNARMED: WeaponStats = weapon(1, Edge::Blunt);

impl ItemKind {
    /// What the item does when swung, if it can be.
    pub fn weapon(self) -> Option<WeaponStats> {
        self.def().weapon
    }

    /// The body part the item protects and how much damage it stops.
    pub fn armour(self) -> Option<(Location, i32)> {
        self.def().armour
    }

    /// Added to Defence when held.
    pub fn shield_bonus(self) -> i32 {
        self.def().shield
    }
}

/// What a creature is, which sets how it behaves where its entry does
/// not say otherwise.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum Family {
    Vermin,
    #[default]
    Risen,
    Spirit,
    Construct,
    Living,
    /// An animal of the woods.
    Beast,
}

impl Family {
    /// Whether it breathes and bleeds.
    pub fn is_flesh(self) -> bool {
        matches!(self, Self::Living | Self::Vermin | Self::Beast)
    }
}

/// The special rules of a creature, each one small rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Traits {
    /// Its wounds take stamina and a point of the pool besides.
    pub drains: bool,
    /// Walks to any light it can see and ignores a looter in the dark.
    pub drawn_to_light: bool,
    /// A shell: blunt weapons ignore one point of its armour.
    pub shell: bool,
    /// Gnaws through a tied rope it stands beside, one time in six.
    pub chews: bool,
    /// Each wound it deals numbs: 2 off Agility for 60 turns.
    pub numbing: bool,
    /// Comes at the looter from a side no other of its kind is on.
    pub flanks: bool,
    /// Its wounds carry poison: weak, and strong from the third tier.
    pub venom: bool,
    /// Lies hidden until the looter is beside it, then strikes first.
    pub lurks: bool,
    /// Goes no further than this many tiles from water. 0: anywhere.
    pub water_bound: u8,
    /// Fire does it double damage.
    pub burns: bool,
    /// Edges and points lose 3 more damage against it.
    pub stone: bool,
    /// Mundane weapons do nothing to it.
    pub spirit: bool,
    /// Its blows are not turned by armour.
    pub ignores_armour: bool,
    /// Follows a looter it hunts up and down stairs. The dead among
    /// them come out under the sky only at night.
    pub stairs: bool,
}

/// A creature's stat block, as the bestiary gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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
    #[serde(default)]
    pub morale: Option<i32>,
    pub initiative: i32,
    /// Strength plus Might, for grabbing and being shoved.
    pub might: i32,
    /// Bone: edges and points do half damage.
    #[serde(default)]
    pub bone: bool,
    /// Many small bodies: shields and parries do not count against it.
    #[serde(default)]
    pub swarm: bool,
    /// Its first hit takes hold instead of wounding.
    #[serde(default)]
    pub grabs: bool,
    /// How far it sees in the dark, and how far it sees a carried light.
    pub sight: i32,
    pub sight_of_light: i32,
    #[serde(default)]
    pub family: Family,
    /// Dread on first sight, where it is not the tier.
    #[serde(default)]
    pub dread: Option<u32>,
    /// How many are placed together: least and most.
    #[serde(default = "alone")]
    pub group: (u8, u8),
    #[serde(default)]
    pub traits: Traits,
}

fn alone() -> (u8, u8) {
    (1, 1)
}

impl ActorKind {
    /// The creature's row in `data/creatures.ron`. A looter has none.
    pub fn stats(self) -> Option<CreatureStats> {
        crate::data::data()
            .creature(self)
            .map(|c| c.stats)
            .or_else(|| self.trade().map(|t| t.def().stats))
            .or_else(|| crate::gathering::stats_of(self))
    }
}

impl crate::World {
    /// Named companions can differ from other hands of the same trade.
    pub(crate) fn combat_stats(&self, id: crate::ActorId) -> Option<CreatureStats> {
        let mut stats = if self.is_varashi(id) {
            crate::varashi::stats()
        } else {
            self.actor(id).kind.stats()?
        };
        stats.defence -= self.necro_defence_penalty(id) + self.blood_defence_penalty(id);
        stats.attack -= self.blood_attack_penalty(id);
        self.necro_gear(id, &mut stats);
        self.her_guard(id, &mut stats);
        self.barrow_dead_stats(id, &mut stats);
        self.maimed_stats(id, &mut stats);
        Some(stats)
    }
}

/// An attack as rolled, with everything that went into it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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
