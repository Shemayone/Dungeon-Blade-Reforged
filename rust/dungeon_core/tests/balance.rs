//! Who is a fair fight for whom, against "Tiers against characters" in
//! the Bestiary: the first tier is for any starting character one at a
//! time, the second for a starting fighter, and the living are no worse
//! than the dead they dig among.
//!
//! The measure is how many blows a looter needs, on average, to put a
//! creature down: worked out from the dice, not played, so that it does
//! not move with a seed.

use dungeon_core::combat::{against_bone, Family, WeaponStats};
use dungeon_core::melee::past_armour;
use dungeon_core::rules::{Attribute, Skill};
use dungeon_core::wound::{classify, Hurt, Location};
use dungeon_core::{ActorKind, Background, ItemKind, KitPlace};

/// Three points over Defence is a degree of success.
const DEGREE: i32 = 3;

/// A background's attack bonus, the damage of a plain hit and the weapon
/// its kit puts in its hand.
fn arm(b: Background) -> (i32, i32, WeaponStats) {
    let c = b.character();
    let weapon = b
        .kit()
        .iter()
        .filter(|(_, place)| !matches!(place, KitPlace::Pack))
        .find_map(|(kind, _)| kind.weapon())
        .or_else(|| ItemKind::Knife.weapon())
        .expect("a knife is a weapon");
    let strength = c.attribute(Attribute::Strength) as i32;
    (
        c.attribute(c.weapon_attribute(&weapon)) as i32 + c.skill(Skill::Melee) as i32,
        weapon.damage + strength,
        weapon,
    )
}

/// The blows it takes, on average, to put `kind` down.
fn blows(b: Background, kind: ActorKind) -> f64 {
    let (attack, damage, weapon) = arm(b);
    let s = kind.stats().expect("a creature");
    // The chance that one blow takes no hits, one, two, or all of them.
    let (mut none, mut one, mut two, mut all) = (0.0, 0.0, 0.0, 0.0);
    for a in 1..=6 {
        for d in 1..=6 {
            let p = 1.0 / 36.0;
            let total = a + d + attack;
            let critical = (a, d) == (6, 6);
            if (a, d) == (1, 1) || !(critical || total >= s.defence) {
                none += p;
                continue;
            }
            let degrees = (total - s.defence).max(0) / DEGREE + critical as i32;
            let past = past_armour(&weapon, &s, degrees);
            let mut dealt = damage + 2 * degrees - (s.armour - past).max(0);
            if s.bone {
                dealt = against_bone(dealt, weapon.edge);
            }
            if dealt >= 2 * s.threshold {
                all += p;
            } else if dealt > s.threshold {
                two += p;
            } else if dealt > 0 {
                // Whatever gets through takes a Hit: a creature has no
                // stamina to graze away.
                one += p;
            } else {
                none += p;
            }
        }
    }
    if none >= 1.0 {
        return f64::INFINITY;
    }
    // expect[h] blows for a creature with h hits left.
    let mut expect = vec![0.0; s.hits as usize + 1];
    for h in 1..=s.hits as usize {
        let after_one = expect[h - 1];
        let after_two = expect[h.saturating_sub(2)];
        expect[h] = (1.0 + one * after_one + two * after_two + all * 0.0) / (1.0 - none);
    }
    expect[s.hits as usize]
}

/// The wound points a looter takes, on average, in the time it takes them
/// to put `kind` down blow for blow, in the armour of their kit.
fn price(b: Background, kind: ActorKind) -> f64 {
    let c = b.character();
    let s = kind.stats().expect("a creature");
    let (attack, _, weapon) = arm(b);
    let worn = |f: &dyn Fn(ItemKind) -> i32| -> i32 {
        b.kit()
            .iter()
            .filter(|(_, place)| !matches!(place, KitPlace::Pack))
            .map(|(kind, _)| f(*kind))
            .sum()
    };
    let dodge = c.attribute(Attribute::Agility) as i32 + c.skill(Skill::Dodge) as i32;
    let defence = 6 + dodge.max(attack + weapon.parry) + worn(&|k| k.shield_bonus());
    let mail = |at: Location| {
        worn(&|k| {
            k.armour()
                .iter()
                .filter(|(p, _)| *p == at)
                .map(|(_, n)| n)
                .sum()
        })
    };
    let mut hurt = 0.0;
    for a in 1..=6 {
        for d in 1..=6 {
            let total = a + d + s.attack;
            let critical = (a, d) == (6, 6);
            if (a, d) == (1, 1) || !(critical || total >= defence) {
                continue;
            }
            let degrees = (total - defence).max(0) / DEGREE + critical as i32;
            for at in 1..=6 {
                let dealt = s.damage + 2 * degrees - mail(Location::from_d6(at));
                hurt += match classify(dealt, c.wound_threshold()) {
                    Hurt::None | Hurt::Graze(_) => 0.0,
                    Hurt::Light => 1.0,
                    Hurt::Serious => 2.0,
                    Hurt::Mortal => 6.0,
                } / 216.0;
            }
        }
    }
    blows(b, kind) * weapon.turns_x100 as f64 / 100.0 * hurt
}

fn creatures(tier: u32, living: bool) -> Vec<ActorKind> {
    ActorKind::CREATURES
        .into_iter()
        .filter(|k| {
            k.stats().is_some_and(|s| {
                s.tier == tier && (s.family == Family::Living) == living && !s.traits.spirit
            })
        })
        .collect()
}

#[test]
fn the_first_tier_is_a_fair_fight_and_the_second_is_a_fighters() {
    for kind in creatures(1, false) {
        let n = blows(Background::Warrior, kind);
        eprintln!("a warrior and a {}: {n:.1} blows", kind.name());
        // Not a formality, and not a siege.
        assert!((1.0..=4.0).contains(&n), "{}: {n:.1}", kind.name());
    }
    for kind in creatures(2, false) {
        let n = blows(Background::Warrior, kind);
        eprintln!("a warrior and a {}: {n:.1} blows", kind.name());
        assert!((1.5..=5.0).contains(&n), "{}: {n:.1}", kind.name());
    }
}

#[test]
fn fighting_is_a_trade_like_any_other() {
    // The same bones cost a thief at least three times the blood: the
    // thief's way past them is another one.
    let (warrior, thief) = (
        price(Background::Warrior, ActorKind::BoneWalker),
        price(Background::Thief, ActorKind::BoneWalker),
    );
    eprintln!("a bone-walker: warrior {warrior:.2}, thief {thief:.2}");
    assert!(thief >= 3.0 * warrior, "{thief:.2} against {warrior:.2}");
}

#[test]
fn the_living_are_no_harder_than_the_dead_they_dig_among() {
    let hardest = |tier: u32| {
        creatures(tier, false)
            .into_iter()
            .map(|k| blows(Background::Warrior, k))
            .fold(0.0, f64::max)
    };
    for kind in creatures(1, true).into_iter().chain(creatures(2, true)) {
        let s = kind.stats().expect("a creature");
        let n = blows(Background::Warrior, kind);
        eprintln!("a warrior and a {}: {n:.1} blows", kind.name());
        // A leader may stand a blow longer than the worst of the dead.
        assert!(n <= hardest(s.tier) + 1.0, "{}: {n:.1}", kind.name());
    }
}
