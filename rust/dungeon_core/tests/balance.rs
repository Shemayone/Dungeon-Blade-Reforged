//! Who is a fair fight for whom, against "Tiers against characters" in
//! the Bestiary: the first tier is for any starting character one at a
//! time, the second for a starting fighter, and the living are no worse
//! than the dead they dig among.
//!
//! The measure is how many blows a looter needs, on average, to put a
//! creature down: worked out from the dice, not played, so that it does
//! not move with a seed.

use dungeon_core::combat::{Edge, Family};
use dungeon_core::rules::{Attribute, Skill};
use dungeon_core::{ActorKind, Background, ItemKind, KitPlace};

/// Three points over Defence is a degree of success.
const DEGREE: i32 = 3;

/// A background's attack bonus, the damage of a plain hit and whether
/// the weapon is blunt, with the weapon its kit puts in its hand.
fn arm(b: Background) -> (i32, i32, bool) {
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
        strength + c.skill(Skill::Melee) as i32,
        weapon.damage + strength,
        weapon.edge == Edge::Blunt,
    )
}

/// The blows it takes, on average, to put `kind` down.
fn blows(b: Background, kind: ActorKind) -> f64 {
    let (attack, damage, blunt) = arm(b);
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
            let mut dealt = damage + 2 * degrees - (s.armour - blunt as i32).max(0);
            if s.bone && !blunt {
                dealt /= 2;
            }
            if dealt >= 2 * s.threshold {
                all += p;
            } else if dealt > s.threshold {
                two += p;
            } else if dealt > 0 && dealt * 2 > s.threshold {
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
    // The same bones take a thief four times as long: the thief's way
    // past them is another one.
    let (warrior, thief) = (
        blows(Background::Warrior, ActorKind::BoneWalker),
        blows(Background::Thief, ActorKind::BoneWalker),
    );
    eprintln!("a bone-walker: warrior {warrior:.1}, thief {thief:.1}");
    assert!(thief >= 3.0 * warrior, "{thief:.1} against {warrior:.1}");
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
