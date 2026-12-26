//! What a digger meets on the small mounds and on the road, counted.
//! Nothing here holds the game to a number: the ignored tests print what
//! many cairns and many days of walking come to, for whoever balances
//! them (`cargo test --release -p dungeon_core --lib survey -- --ignored
//! --nocapture`).

use std::collections::BTreeMap;

use crate::entity::{Item, ItemKind, StructureKind};
use crate::field::{generate, FieldParams, CRYPTS};
use crate::{MoundState, World};

fn env(name: &str, or: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(or)
}

fn count<K: Ord>(of: impl IntoIterator<Item = K>) -> BTreeMap<K, usize> {
    let mut out = BTreeMap::new();
    for k in of {
        *out.entry(k).or_insert(0) += 1;
    }
    out
}

fn line<K: std::fmt::Debug>(name: &str, of: BTreeMap<K, usize>, all: usize) {
    let mut rows: Vec<_> = of.into_iter().collect();
    rows.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let rows: Vec<String> = rows
        .iter()
        .map(|(k, n)| format!("{k:?} {:.1}%", *n as f64 * 100.0 / all.max(1) as f64))
        .collect();
    println!("{name}: {}", rows.join(", "));
}

fn spread(name: &str, mut of: Vec<u32>) {
    of.sort_unstable();
    if of.is_empty() {
        return;
    }
    let at = |p: usize| of[(of.len() - 1) * p / 100];
    println!(
        "{name}: n {} mean {:.1}, tenth {} quarter {} half {} three quarters {} nine tenths {} most {}",
        of.len(),
        of.iter().sum::<u32>() as f64 / of.len() as f64,
        at(10), at(25), at(50), at(75), at(90), at(100)
    );
}

/// One thing that comes out of a mound: what, what it sells for in silver
/// at the fence, and the cells it takes.
struct Got {
    kind: ItemKind,
    paid: u32,
    from: String,
    tag: String,
}

/// Everything under one mound, the graves rolled as they would be when
/// the lids come off.
fn under(w: &World, zone: u16, pays: u32) -> Vec<Got> {
    let mut out = Vec::new();
    let got = |item: &Item, from: String| {
        let value = item.value();
        let coin = item.kind == ItemKind::Coins;
        Got {
            kind: item.kind,
            paid: if coin { value } else { value * pays / 100 },
            from,
            tag: format!("{:?} {:?} {:?}", item.kind, item.make, item.gem),
        }
    };
    let stands: BTreeMap<_, _> = w
        .structures
        .iter()
        .filter_map(|s| s.container.map(|c| (c.0, s)))
        .collect();
    for item in &w.items {
        let (pos, from) = match item.location {
            crate::ItemLocation::Ground(p) => (p, "floor".to_string()),
            crate::ItemLocation::Container(c) => match stands.get(&c.0) {
                Some(s) => (s.pos, format!("{:?}", s.kind)),
                None => continue,
            },
            _ => continue,
        };
        if pos.level == CRYPTS && w.zone_at(pos) == zone {
            let mut item = item.clone();
            item.identified = true;
            out.push(got(&item, from));
        }
    }
    for (n, s) in w.structures.iter().enumerate() {
        let Some(burial) = s.burial else { continue };
        if s.pos.level != CRYPTS || w.zone_at(s.pos) != zone {
            continue;
        }
        let mut rng = crate::rng::Rng::new(w.rng.clone().next_u64() ^ (n as u64) << 20);
        for find in w.goods_table_at(s.pos, burial.tier).roll(&mut rng, burial) {
            let mut item = Item::blank(find.kind);
            item.quality = find.quality;
            item.make = find.make;
            item.gem = find.gem;
            item.count = find.count;
            item.notable = find.notable;
            item.identified = true;
            if let Some(work) = find.work {
                item.set_craft(work, 0);
            }
            out.push(got(&item, format!("grave {:?}", s.kind)));
        }
    }
    out
}

fn tell(name: &str, worlds: &[World], size: u8) {
    let pays = crate::data::data().camp.fence.pays as u32;
    println!("==== {name}");
    let mut states = Vec::new();
    let (mut worth, mut things, mut graves, mut opened) = (vec![], vec![], vec![], 0usize);
    let mut kinds = Vec::new();
    let mut from = Vec::new();
    let mut guards = Vec::new();
    let mut guarded = 0;
    let mut traps = Vec::new();
    let (mut trapped, mut great) = (0, 0);
    let mut stands = Vec::new();
    let mut best: Vec<(u32, String)> = Vec::new();
    let mut by_wealth: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    let mut by_rank: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    let mut by_state: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    let mut rooms = Vec::new();
    let mut bare = 0;
    let (mut decoys, mut secrets) = (0, 0);
    for w in worlds {
        for (m, (mouth, state)) in w.mounds().iter().enumerate() {
            let Some(info) = w.mound_info(m).filter(|i| i.size == size) else {
                continue;
            };
            states.push(format!("{state:?}"));
            let zone = m as u16 + 1;
            let got = under(w, zone, pays);
            let sum = got.iter().map(|g| g.paid).sum::<u32>() / 10;
            by_state.entry(format!("{state:?}")).or_default().push(sum);
            if *state == MoundState::Plundered {
                continue;
            }
            opened += 1;
            worth.push(sum);
            things.push(got.len() as u32);
            if got.is_empty() {
                bare += 1;
            }
            let p = w.burial_profile_at(*mouth);
            if let Some(p) = p {
                by_wealth
                    .entry(format!("{:?}", p.wealth))
                    .or_default()
                    .push(sum);
                decoys += usize::from(p.decoy.is_some());
            }
            by_rank
                .entry(format!("{:?}", info.rank))
                .or_default()
                .push(sum);
            graves.push(
                w.structures
                    .iter()
                    .filter(|s| {
                        s.burial.is_some() && s.pos.level == CRYPTS && w.zone_at(s.pos) == zone
                    })
                    .count() as u32,
            );
            for s in w
                .structures
                .iter()
                .filter(|s| s.pos.level == CRYPTS && w.zone_at(s.pos) == zone)
            {
                stands.push(format!("{:?}", s.kind));
                secrets += usize::from(s.hidden && s.kind == StructureKind::Flagstone);
            }
            let here: Vec<_> = w
                .actors()
                .filter(|(_, a)| a.alive && a.pos.level == CRYPTS && w.zone_at(a.pos) == zone)
                .map(|(_, a)| format!("{:?}", a.kind))
                .collect();
            guarded += usize::from(!here.is_empty());
            guards.extend(here);
            let armed: Vec<_> = w
                .traps()
                .iter()
                .filter(|t| t.is_armed() && t.pos.level == CRYPTS && w.zone_at(t.pos) == zone)
                .map(|t| format!("{:?}", t.kind))
                .collect();
            trapped += usize::from(!armed.is_empty());
            great += usize::from(w.traps().iter().any(|t| {
                let here = t.pos.level == CRYPTS && w.zone_at(t.pos) == zone;
                here && t.is_armed() && t.kind.is_set_piece()
            }));
            traps.extend(armed);
            rooms.extend(
                w.rooms()
                    .iter()
                    .filter(|r| r.level as usize == CRYPTS && r.zone == zone)
                    .map(|r| format!("{}x{}", r.rect.2, r.rect.3)),
            );
            for g in &got {
                best.push((g.paid / 10, g.tag.clone()));
                kinds.push(format!("{:?}", g.kind));
                from.push(g.from.clone());
            }
        }
    }
    line("states", count(states.iter().cloned()), states.len());
    println!("mounds not robbed {opened}; with nothing at all {bare}; false graves {decoys}; hidden flagstones {secrets}; guarded {guarded}; trapped {trapped}, {great} of them by a great trap");
    spread("silver at the fence", worth);
    spread("things", things);
    spread("graves", graves);
    for (k, v) in by_state.into_iter().chain(by_rank).chain(by_wealth) {
        spread(&format!("  {k}"), v);
    }
    let n = kinds.len();
    let glass = kinds.iter().filter(|k| *k == "Vial" || *k == "PotionFlask");
    line("draughts per 100 mounds", count(glass.cloned()), opened);
    line("kinds", count(kinds), n);
    line("from", count(from), n);
    line("guards per 100 mounds", count(guards), opened);
    line("traps per 100 mounds", count(traps), opened);
    line("standing per 100 mounds", count(stands), opened);
    line("rooms", count(rooms), opened);
    best.sort_by_key(|b| std::cmp::Reverse(b.0));
    println!("best: {:?}", &best[..best.len().min(25)]);
    let small = best.iter().filter(|b| b.0 == 0).count();
    println!("things worth under a silver: {small} of {}", best.len());
}

/// What lies under cairns and barrows of the first ring, and in the lone
/// cairns of the moor.
#[test]
#[ignore = "prints a survey"]
fn what_cairns_hold() {
    let n = env("SEEDS", 24);
    let ring = std::env::var("RING").unwrap_or("near".into());
    let lies = crate::lie::lies();
    let fields: Vec<World> = (0..n)
        .map(|seed| {
            generate(
                7000 + seed,
                &FieldParams {
                    ring: ring.clone(),
                    lie: lies[seed as usize % lies.len()].id.clone(),
                    ..FieldParams::default()
                },
            )
        })
        .collect();
    tell("cairns", &fields, 0);
    tell("barrows", &fields, 1);
}

thread_local! {
    static TALLY: std::cell::RefCell<BTreeMap<String, Vec<u32>>> = const { std::cell::RefCell::new(BTreeMap::new()) };
}

/// Marks that something happened, and how much of it.
fn note(what: impl Into<String>, n: u32) {
    TALLY.with(|t| t.borrow_mut().entry(what.into()).or_default().push(n));
}

fn tallied() {
    TALLY.with(|t| {
        for (k, v) in std::mem::take(&mut *t.borrow_mut()) {
            spread(&k, v);
        }
    });
}

/// What is met on the way to a near, a middle and a far field, and back.
#[test]
#[ignore = "prints a survey"]
fn what_the_road_brings() {
    use crate::action::Action;
    use crate::country::map;
    use crate::Background as B;
    let n = env("SEEDS", 60);
    for (ring, slots) in [("near", 0..4usize), ("middle", 4..8), ("far", 8..12)] {
        let mut legs = 0;
        for seed in 0..n {
            let b = [B::Warrior, B::Thief, B::Knight, B::Ranger][seed as usize % 4];
            let mut w = World::new_region_game(7, "Ansa", b.character(), Some(b), &mut |_| {});
            if !w.at_camp() {
                w.travel(&mut Vec::new());
            }
            w.play_rng = crate::rng::Rng::new(900 + seed);
            w.earn(1000, &mut Vec::new());
            let slot = slots.start + seed as usize % slots.len();
            let mut met = 0;
            let mut last = None;
            for to in [map().field(slot), map().camp()] {
                w.player_mut().pos = w.camp.gate.unwrap();
                let Some((way, _)) = map().route(w.country_here(), to) else {
                    continue;
                };
                legs += 1;
                let mut leg = 0;
                let from = w.turn();
                for h in way {
                    let before = w.funds();
                    let events = w.perform(Action::Cross(h));
                    if w.funds() > before {
                        note(format!("{ring} met Dropped"), 1);
                        leg += 1;
                    }
                    drop(events);
                    while let Some(m) = w.country.met {
                        note(
                            format!(
                                "{ring} met {:?}{}",
                                m.trouble,
                                if m.night { " night" } else { "" }
                            ),
                            1,
                        );
                        if last == Some(m.trouble) {
                            note(format!("{ring} same as the last one"), 1);
                        }
                        last = Some(m.trouble);
                        leg += 1;
                        let (wounds, funds, dread) =
                            (w.player().health.wounds.len(), w.funds(), w.player().dread);
                        w.perform(Action::AnswerRoad(0));
                        note(
                            format!("after {:?}: wounds", m.trouble),
                            (w.player().health.wounds.len()
                                - wounds.min(w.player().health.wounds.len()))
                                as u32,
                        );
                        note(
                            format!("after {:?}: silver lost", m.trouble),
                            funds.saturating_sub(w.funds()) / 10,
                        );
                        note(
                            format!("after {:?}: dread", m.trouble),
                            (w.player().dread - dread).max(0) as u32,
                        );
                    }
                }
                note(format!("{ring} leg turns"), (w.turn() - from) as u32);
                note(format!("{ring} met on a leg"), leg);
                met += leg;
            }
            note(format!("{ring} met there and back"), met);
        }
        println!("{ring}: {legs} legs");
    }
    tallied();
}
