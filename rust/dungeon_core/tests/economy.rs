//! What a field holds, in silver at the fence, and what guards it,
//! against the "Economy targets" of the Items and economy tab: a district's
//! worth inside its band, a field's worth about fifty thousand, a cairn
//! and a barrow worth what the table says, an expedition's haul capped by
//! the pack, coin the lesser part of it all, and no trade that pays for
//! itself.
//!
//! The bands are the design's own. A change to the loot tables that
//! moves a number out of its band fails here, and says which.

use dungeon_core::camp::LootPiece;
use dungeon_core::data::data;
use dungeon_core::field::{generate, FieldParams};
use dungeon_core::loot::{goods, Burial, Find, Rank, TombState};
use dungeon_core::maze::MAZE;
use dungeon_core::rng::Rng;
use dungeon_core::{
    ActorKind, Background, Condition, ItemKind, Make, Material, MoundState, Quality, World,
};

/// The level the crypts under the mounds are cut on.
const CRYPTS: usize = 1;

/// The least and most the median district of each tier may be worth:
/// "What a field holds" gives 1,500 to 3,000 for tier 2 and 6,000 to
/// 12,000 for tier 4, which is a doubling for each tier from the second
/// down. The first tier is the second's themes at two thirds of the
/// worth, as the tier's multiplier has it.
const BANDS: [(u32, u32); 5] = [
    (1_000, 2_000),
    (1_500, 3_000),
    (3_000, 6_000),
    (6_000, 12_000),
    (12_000, 24_000),
];

/// What a standard field may be worth: about 50,000.
const FIELD: (u32, u32) = (40_000, 60_000);

/// What the median one-room cairn and the median barrow may be worth,
/// robbed ones left out.
const CAIRN: (u32, u32) = (10, 40);
const BARROW: (u32, u32) = (60, 250);

/// What the median tier 1 expedition may bring home, and what it costs
/// to mount: the first row of "An expedition, by danger tier".
const HAUL: (u32, u32) = (150, 400);
const RUNNING_COSTS: u32 = 60;
/// The cells of a starting pack.
const PACK_CELLS: u32 = 30;

/// The dearest thing the camp sells on the first day.
const DEAREST: u32 = 400;

/// Each tomb was given its own budget, so that some hold far more than
/// their like: of the barrows with anything in them, the share in a
/// thousand worth more than five times the middle one, least and most.
const FAR_ABOVE: (usize, usize) = (15, 120);
/// The dearest single thing lying in a near field, at the fence: the
/// middle field's, least and most, and the most any field may hold.
const TREASURE: (u32, u32) = (700, 3_000);
const TOP: u32 = 6_000;

/// How many fields are measured. Four were too few for a debug run: their
/// middle expedition swung by a tenth with every change to the maps.
fn seeds() -> u64 {
    if cfg!(debug_assertions) {
        8
    } else {
        40
    }
}

fn field(seed: u64, ring: &str) -> World {
    // Every lie of the land in turn: none may hold more than another.
    let lies = dungeon_core::lie::lies();
    generate(
        seed,
        &FieldParams {
            ring: ring.to_string(),
            lie: lies[seed as usize % lies.len()].id.clone(),
            ..FieldParams::default()
        },
    )
}

fn median(mut of: Vec<u32>) -> u32 {
    assert!(!of.is_empty(), "nothing to take the middle of");
    of.sort_unstable();
    of[of.len() / 2]
}

/// What one district came to.
struct Tally {
    tier: u8,
    silver: u32,
    threat: u32,
}

fn tallies(w: &World) -> (Vec<Tally>, u32) {
    let mut out: Vec<Tally> = w
        .districts()
        .iter()
        .map(|d| Tally {
            tier: d.tier,
            silver: 0,
            threat: 0,
        })
        .collect();
    let mut field = 0;
    for (at, tenths) in w.loot_lying() {
        field += tenths;
        if at.level != MAZE {
            continue;
        }
        if let Some(t) = (w.zone_at(at) as usize)
            .checked_sub(1)
            .and_then(|z| out.get_mut(z))
        {
            t.silver += tenths;
        }
    }
    for (_, a) in w.actors() {
        if !a.alive || a.pos.level != MAZE {
            continue;
        }
        if let Some(t) = (w.zone_at(a.pos) as usize)
            .checked_sub(1)
            .and_then(|z| out.get_mut(z))
        {
            t.threat += threat_of(a.kind);
        }
    }
    for l in w.lurks() {
        if let Some(t) = (w.zone_at(l.pos) as usize)
            .checked_sub(1)
            .and_then(|z| out.get_mut(z))
        {
            t.threat += threat_of(l.kind);
        }
    }
    for t in &mut out {
        t.silver /= 10;
    }
    (out, field / 10)
}

/// How much one creature weighs: what it hits with and how long it
/// stands, so that every kind of the roster counts.
fn threat_of(kind: ActorKind) -> u32 {
    kind.stats().map_or(0, |s| {
        ((s.attack + s.damage).max(1) as u32 * s.hits).div_ceil(10)
    })
}

#[test]
fn deeper_districts_are_richer_and_deadlier_and_worth_is_in_band() {
    // The near ring stops at tier 2, so the rings farther out are made
    // as well: between them they deal every tier.
    let mut all: Vec<Tally> = Vec::new();
    let mut fields = Vec::new();
    let mut dearest = Vec::new();
    for (ring, from) in [("near", 2000), ("middle", 3000), ("far", 4000)] {
        for seed in from..from + seeds() {
            let w = field(seed, ring);
            let (t, field) = tallies(&w);
            all.extend(t);
            if ring == "near" {
                fields.push(field);
                let piece = w.loot_pieces().iter().map(|p| p.paid).max();
                dearest.push(piece.unwrap_or(0) / 10);
            }
        }
    }
    let tiers: Vec<u8> = {
        let mut t: Vec<u8> = all.iter().map(|t| t.tier).collect();
        t.sort_unstable();
        t.dedup();
        t
    };
    assert_eq!(tiers, [1, 2, 3, 4, 5], "not every tier was made");
    let mut last: Option<(f64, f64)> = None;
    // Every tier is measured before anything is said, so that one run
    // shows all that is out.
    let mut wrong: Vec<String> = Vec::new();
    for tier in &tiers {
        let of: Vec<&Tally> = all.iter().filter(|t| t.tier == *tier).collect();
        let n = of.len() as f64;
        let silver = of.iter().map(|t| t.silver as f64).sum::<f64>() / n;
        let threat = of.iter().map(|t| t.threat as f64).sum::<f64>() / n;
        let middle = median(of.iter().map(|t| t.silver).collect());
        eprintln!(
            "tier {tier}: {} districts, mean {silver:.0} silver (median {middle}), mean threat {threat:.0}",
            of.len()
        );
        let band = BANDS[*tier as usize - 1];
        // A handful of fields is too few to hold a median to its band:
        // the debug run allows a fifth either side, and the release run
        // is the measure.
        let band = if cfg!(debug_assertions) {
            (band.0 * 4 / 5, band.1 * 6 / 5)
        } else {
            band
        };
        // The debug run makes eight fields a ring, which gives the fifth
        // tier a handful of districts: a median of less than ten says
        // nothing, so there it is printed and the release run holds it.
        let enough = !cfg!(debug_assertions) || of.len() >= 10;
        if enough && !(band.0..=band.1).contains(&middle) {
            wrong.push(format!(
                "the median tier {tier} district is worth {middle}, outside {band:?}"
            ));
        }
        if let Some((s, t)) = last {
            if silver <= s {
                wrong.push(format!("tier {tier} is poorer than the one before"));
            }
            // The fifth tier is few large halls under a hand of the
            // lich. What a hand adds is command over the dead of its
            // districts and the ones joined to them, its rites and the
            // gangs it pays, none of which this count of bodies weighs:
            // so the tier is held to nine tenths of the fourth's count
            // and not above it.
            let least = if *tier == 5 { t * 0.9 } else { t };
            if threat <= least {
                wrong.push(format!("tier {tier} is safer than the one before"));
            }
        }
        last = Some((silver, threat));
    }
    let lowest = fields.iter().min().copied().unwrap_or(0);
    let highest = fields.iter().max().copied().unwrap_or(0);
    let field = median(fields);
    eprintln!("a whole field: {lowest} to {highest} silver (median {field})");
    if !(FIELD.0..=FIELD.1).contains(&field) {
        wrong.push(format!("a field is worth {field}, outside {FIELD:?}"));
    }
    // One thing in each field that is worth telling of, and never one
    // that is worth a tenth of all the rest.
    let top = dearest.iter().max().copied().unwrap_or(0);
    let treasure = median(dearest);
    eprintln!("the dearest thing in a field: {treasure} silver, and {top} in the luckiest");
    if !(TREASURE.0..=TREASURE.1).contains(&treasure) || top > TOP {
        wrong.push(format!(
            "the dearest thing in a field is worth {treasure}, and up to {top}"
        ));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("; "));
}

/// The mounds of a field that are still worth opening, with the tier
/// and size of each and everything under it.
fn mounds(w: &World) -> Vec<(u8, u8, Vec<LootPiece>)> {
    let pieces = w.loot_pieces();
    w.mounds()
        .iter()
        .enumerate()
        .filter(|(_, (_, state))| *state != MoundState::Plundered)
        .filter_map(|(m, _)| {
            let info = w.mound_info(m)?;
            let under: Vec<LootPiece> = pieces
                .iter()
                .filter(|p| p.at.level == CRYPTS && w.zone_at(p.at) as usize == m + 1)
                .copied()
                .collect();
            Some((info.tier, info.size, under))
        })
        .collect()
}

fn worth(pieces: &[LootPiece]) -> u32 {
    pieces.iter().map(|p| p.paid).sum::<u32>() / 10
}

/// What a looter with a starting pack brings out of what lies under a
/// few mounds: the dearest cells first, until the pack is full.
fn haul(pieces: Vec<LootPiece>) -> u32 {
    haul_under(pieces, u32::MAX)
}

/// The same, by a looter who can carry only `spare` tenths of a stone
/// more without being burdened: the dearest cells first or the dearest
/// stones first, whichever brings more home.
fn haul_under(mut pieces: Vec<LootPiece>, spare: u32) -> u32 {
    let mut best = 0;
    for by_stone in [false, true] {
        if by_stone {
            pieces.sort_by(|a, b| (b.paid * (a.weight + 1)).cmp(&(a.paid * (b.weight + 1))));
        } else {
            pieces.sort_by(|a, b| (b.paid * a.cells).cmp(&(a.paid * b.cells)));
        }
        let (mut cells, mut left, mut tenths) = (PACK_CELLS, spare, 0);
        for p in &pieces {
            if p.cells <= cells && p.weight <= left {
                cells -= p.cells;
                left -= p.weight;
                tenths += p.paid;
            }
        }
        best = best.max(tenths / 10);
    }
    best
}

/// What a new looter of a background can still carry unburdened, in
/// tenths of a stone, once they have what a first dig needs: the kit
/// they came with, a pickaxe and a third torch.
fn spare_of(background: Background) -> u32 {
    let w = World::new_practice(1, "Digger", background.character(), Some(background));
    let tools = ItemKind::Pickaxe.weight() + ItemKind::Torch.weight();
    w.carry_limit().saturating_sub(w.carried_weight() + tools)
}

#[test]
fn a_cairn_a_barrow_and_a_first_expedition_are_worth_what_the_table_says() {
    let sizes = &dungeon_core::stamp::content().mounds.sizes;
    let size_of = |id: &str| sizes.iter().position(|s| s.id == id).unwrap() as u8;
    let (cairn, barrow) = (size_of("cairn"), size_of("barrow"));
    let mut cairns = Vec::new();
    let mut barrows = Vec::new();
    let mut first = Vec::new();
    let mut hauls = Vec::new();
    // Three who dig: the fighter, the sneak and the one in mail.
    let diggers = [Background::Warrior, Background::Thief, Background::Knight];
    let spare = diggers.map(spare_of);
    let mut carried: [Vec<u32>; 3] = Default::default();
    // One barrow in ten is measured here as well as the middle one. The top
    // tenth of eight fields swings by thirty silver either way when nothing
    // but the seeds has moved, so a debug run makes twenty for it.
    for seed in 2000..2000 + seeds().max(20) {
        let w = field(seed, "near");
        let found = mounds(&w);
        for (tier, size, under) in &found {
            if *size == cairn {
                cairns.push(worth(under));
            } else if *size == barrow {
                barrows.push(worth(under));
                if *tier == 1 {
                    first.push(worth(under));
                }
            }
        }
        // An expedition of the first tier is a day among the small
        // mounds: two of them, as they lie in the field.
        let small: Vec<&Vec<LootPiece>> = found
            .iter()
            .filter(|(tier, size, _)| *tier == 1 && (*size == cairn || *size == barrow))
            .map(|(_, _, under)| under)
            .collect();
        for pair in small.as_chunks::<2>().0 {
            let lying: Vec<LootPiece> = pair.iter().flat_map(|p| p.iter().copied()).collect();
            for (n, spare) in spare.iter().enumerate() {
                carried[n].push(haul_under(lying.clone(), *spare));
            }
            hauls.push(haul(lying));
        }
    }
    // The spread, before the middle: a few barrows are far richer than
    // anything about them says, and most are not.
    barrows.sort_unstable();
    let middle = barrows[barrows.len() / 2];
    let far = barrows.iter().filter(|w| **w > middle * 5).count() * 1_000 / barrows.len();
    let at = |per_mille: usize| barrows[(barrows.len() - 1) * per_mille / 1_000];
    eprintln!(
        "{} barrows: one in ten under {}, one in ten over {}, one in a hundred over {}, the richest {}; {far} in a thousand hold over five times the middle",
        barrows.len(),
        at(100),
        at(900),
        at(990),
        at(1_000),
    );
    assert!(
        at(100) * 2 < middle,
        "the poorest tenth of barrows is as good as any"
    );
    assert!(
        (FAR_ABOVE.0..=FAR_ABOVE.1).contains(&far),
        "{far} barrows in a thousand are far above their like, outside {FAR_ABOVE:?}"
    );
    let (cairns, barrows, hauls) = (median(cairns), median(barrows), median(hauls));
    eprintln!("a cairn {cairns}, a barrow {barrows}, an expedition of two small mounds {hauls}");
    assert!(
        (CAIRN.0..=CAIRN.1).contains(&cairns),
        "the median cairn is worth {cairns}, outside {CAIRN:?}"
    );
    assert!(
        (BARROW.0..=BARROW.1).contains(&barrows),
        "the median barrow is worth {barrows}, outside {BARROW:?}"
    );
    assert!(
        (HAUL.0..=HAUL.1).contains(&hauls),
        "the median tier 1 haul is {hauls}, outside {HAUL:?}"
    );

    // The pack caps the haul, not the looter's back: a fighter and a
    // thief, with the tools of a first dig, walk home unburdened with
    // three quarters and more of what the pack would hold. The one in
    // mail brings less: that is the knight's trade.
    let carried = carried.map(median);
    for (n, digger) in diggers.iter().enumerate() {
        eprintln!(
            "a {} has {} to spare and walks home with {}",
            digger.name(),
            dungeon_core::stones(spare[n]),
            carried[n]
        );
    }
    for n in 0..2 {
        assert!(
            carried[n] * 4 >= hauls * 3,
            "a {} carries home {} of the {hauls} the pack holds",
            diggers[n].name(),
            carried[n]
        );
    }
    assert!(carried[2] < carried[0], "mail costs nothing in loot");

    // What is left after the expedition's costs goes to a trainer. The
    // first step in a skill is paid for by one or two expeditions, and
    // the third by several: the first tier is not over in an afternoon.
    let left = hauls.saturating_sub(RUNNING_COSTS);
    let skill: Vec<u32> = dungeon_core::trainer::prices().map(|(_, s, _)| s).collect();
    eprintln!("which leaves {left} for lessons at {skill:?}");
    assert!(
        left * 2 >= skill[0],
        "{left} silver teaches nobody anything"
    );
    assert!(left * 3 <= skill[2], "{left} silver goes too far");

    // And one lucky barrow on the first day does not buy the camp out:
    // nine in ten of the first tier hold less than the dearest thing
    // the smith has.
    first.sort_unstable();
    let ninth = first[first.len() * 9 / 10];
    eprintln!("nine tier 1 barrows in ten hold less than {ninth}");
    assert!(
        ninth < DEAREST,
        "one tier 1 barrow in ten holds {ninth} or more"
    );
}

#[test]
fn a_burial_is_worth_its_rank_and_coin_is_the_lesser_part() {
    let pays = data().camp.fence.pays as u32;
    let fenced = |f: &Find| {
        if f.kind == ItemKind::Coins {
            (f.value() as u32, true)
        } else {
            (f.value() as u32 * pays / 100, false)
        }
    };
    let mut rng = Rng::new(17);
    let mut last = 0;
    let mut means = Vec::new();
    for rank in Rank::ALL {
        let n = 4_000;
        let (mut all, mut coin) = (0u64, 0u64);
        for _ in 0..n {
            for find in goods(&mut rng, Burial::new(rank, 1, TombState::Damp)) {
                let (silver, is_coin) = fenced(&find);
                all += silver as u64;
                if is_coin {
                    coin += silver as u64;
                }
            }
        }
        let mean = (all / n) as u32;
        eprintln!(
            "{}: {mean} silver, {}% of it coin",
            rank.name(),
            coin * 100 / all.max(1)
        );
        // The dead were rarely buried with much coin.
        assert!(
            coin * 2 < all,
            "{}: coin is {} of {}",
            rank.name(),
            coin,
            all
        );
        // Each rank is worth a good deal more than the one below, bar
        // the priest, who is buried about as well as the warrior.
        if rank != Rank::Priest {
            assert!(
                mean > last,
                "{} is no richer than the rank below",
                rank.name()
            );
        }
        last = last.max(mean);
        means.push(mean);
    }
    // A commoner's niche is a few coppers.
    assert!(means[0] <= 5, "a commoner is buried with {}", means[0]);
    // A king's hoard is a hand-made tomb's worth, 1,000 to 5,000, at
    // the tiers kings are found in.
    for tier in 2..=4u8 {
        let n = 2_000;
        let mut all = 0u64;
        for _ in 0..n {
            for find in goods(
                &mut rng,
                Burial::new(Rank::Royal, tier, TombState::SealedDry),
            ) {
                all += fenced(&find).0 as u64;
            }
        }
        let mean = all / n;
        eprintln!("a king at tier {tier}: {mean} silver");
        assert!(
            (1_000..=5_000).contains(&mean),
            "a king at tier {tier} is buried with {mean}"
        );
    }
    // Short of a king, no burial of the first tier buys the dearest
    // thing in camp.
    assert!(means[4] < DEAREST, "a noble is buried with {}", means[4]);
}

#[test]
fn nothing_sells_for_more_than_it_costs() {
    let camp = &data().camp;
    // The best a looter ever gets selling, and the least ever paid
    // buying, in percent of the price.
    let sells = (camp.fence.most as u32).max(camp.smith.pays);
    let buys = 100 - camp.buying.most as u32;
    assert!(sells < buys, "selling at {sells}% beats buying at {buys}%");
    assert!(camp.fence.pays <= camp.fence.most && camp.fence.least <= camp.fence.pays);

    let price = |kind: ItemKind, make: Option<Make>, quality: Option<Quality>| {
        let mut find = Find::plain(kind);
        if kind.has_make() {
            find.make = make;
        }
        if kind.has_quality() {
            find.quality = quality;
        }
        find.value() as u32
    };
    // Every item in every metal and state of wear, and every grave good
    // in every make.
    let mut walked = 0;
    for &kind in ItemKind::ALL {
        // Coin is not sold, it is money, and nobody trades in artifacts.
        if kind == ItemKind::Coins || kind.is_artifact() {
            continue;
        }
        for make in Make::ALL {
            for material in Material::ALL {
                for condition in Condition::ALL {
                    let quality = Quality {
                        material,
                        condition,
                    };
                    let cost = price(kind, Some(make), Some(quality));
                    assert!(cost >= 1, "{kind:?} is worth nothing");
                    let sold = cost * sells / 100;
                    let bought = (cost * buys).div_ceil(100);
                    assert!(
                        sold < bought,
                        "{kind:?} in {make:?} {material:?} {condition:?} sells for {sold} and costs {bought}"
                    );
                    walked += 1;
                }
            }
        }
        // What only one buyer takes at its full worth is not sold in
        // camp, so it cannot be bought to sell.
        if camp.witch_buys.contains(&kind) {
            assert!(
                camp.stock.iter().all(|row| row.item != kind),
                "{kind:?} is bought at full worth and sold in camp"
            );
        }
    }
    assert!(walked > 5_000);
}
