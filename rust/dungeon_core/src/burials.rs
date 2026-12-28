//! The customs and defences of one mound. A decoy moves a burial to
//! a concealed wooden coffin in the same room, before it ever rolls goods.
use crate::data::pick;
use crate::field::{stage_rng, CRYPTS, SURFACE};
use crate::loot::{Lying, Rank};
use crate::rng::Rng;
use crate::{GridPos, OpenState, Room, StructureId, StructureKind, Tile, TrapKind, World};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Warrior,
    Priest,
    Gemstone,
    Kin,
    Merchant,
    Regal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wealth {
    Meagre,
    Modest,
    Rich,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hazards {
    Clear,
    Guarded,
    Thick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decoy {
    pub false_grave: StructureId,
    pub coffin: StructureId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub kind: Kind,
    pub wealth: Wealth,
    pub hazards: Hazards,
    pub decoy: Option<Decoy>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    customs: Vec<(Rank, Vec<(Kind, u32)>)>,
    bias: Vec<Vec<(String, u32)>>,
    wealth: Vec<(Wealth, u32)>,
    gifts: Vec<(u32, u32)>,
    /// The same under a cairn.
    cairn_gifts: Vec<(u32, u32)>,
    /// How often the tomb's fortune is drawn, by its marks.
    draws: Vec<u32>,
    hazards: Vec<(Hazards, u32)>,
    barrow_hazards: Vec<(Hazards, u32)>,
    guarded: usize,
    thick: usize,
    extra_traps: Vec<(TrapKind, u32)>,
    decoy: u32,
    floor: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let r: Rules =
            ron::from_str(include_str!("../../../data/burials.ron")).expect("data/burials.ron");
        assert!(r.customs.iter().map(|(rank, _)| *rank).eq(Rank::ALL));
        assert!(r
            .customs
            .iter()
            .all(|(_, row)| row.iter().any(|(_, n)| *n > 0)));
        assert_eq!(r.bias.len(), Kind::Regal as usize + 1);
        assert!(r.bias.iter().flatten().all(|(name, n)| *n > 0
            && crate::data::data()
                .loot
                .goods
                .iter()
                .any(|(good, _)| good.bias_name() == name)));
        assert_eq!(r.gifts.len(), Wealth::Rich as usize + 1);
        assert_eq!(r.cairn_gifts.len(), r.gifts.len());
        assert!(r
            .gifts
            .iter()
            .chain(&r.cairn_gifts)
            .all(|(keep, more)| *keep <= 100 && *more <= 100));
        assert!(r.wealth.iter().any(|(_, n)| *n > 0) && r.hazards.iter().any(|(_, n)| *n > 0));
        assert!(r.guarded > 0 && r.thick > r.guarded);
        assert!(r.extra_traps.iter().all(|(t, _)| !t.is_attached()));
        assert!(r.extra_traps.iter().any(|(_, n)| *n > 0));
        assert_eq!(r.draws.len(), r.gifts.len());
        assert!(r.draws.iter().all(|n| *n > 0));
        assert!(r.decoy <= 100 && r.floor <= 100);
        r
    })
}

impl Profile {
    pub(crate) fn bias(self) -> &'static [(String, u32)] {
        &rules().bias[self.kind as usize]
    }
    /// The chance of each roll to keep its gift, and of one roll more,
    /// under a cairn or in a greater mound.
    pub(crate) fn gifts(self, cairn: bool) -> (u32, u32) {
        let r = rules();
        let rows = if cairn { &r.cairn_gifts } else { &r.gifts };
        rows[self.wealth as usize]
    }

    /// Of several draws the one that goes with the marks on the stone.
    pub(crate) fn given<T: Ord>(self, mut draw: impl FnMut() -> T) -> T {
        let first = draw();
        (1..rules().draws[self.wealth as usize]).fold(first, |kept, _| {
            let next = draw();
            match self.wealth {
                Wealth::Meagre => kept.min(next),
                Wealth::Modest => kept,
                Wealth::Rich => kept.max(next),
            }
        })
    }
}

/// Before any levers reference trap indices, keep the old population
/// stream intact and change just the traps of the newly filled mound.
pub(crate) fn prepare(
    w: &mut World,
    start: usize,
    traps_armed: bool,
    customs: &mut Rng,
    hazards: &mut Rng,
) {
    let n = w.mounds.len() - 1;
    let (mouth, _) = w.mounds[n];
    let info = &w.mound_info[n];
    let r = rules();
    let kind = pick(customs, &r.customs[info.rank as usize].1);
    let wealth = pick(customs, &r.wealth);
    // Whoever raised more than a cairn had something to keep.
    let odds = if info.size == 0 {
        &r.hazards
    } else {
        &r.barrow_hazards
    };
    let mut density = pick(hazards, odds);
    if !traps_armed {
        density = Hazards::Clear;
    }
    let zone = w.zone_at(mouth);
    let tier = info.tier;
    let mut armed = w.traps[start..].iter().filter(|t| t.is_armed()).count();
    if density == Hazards::Clear {
        // Keep spent machinery and open pits. A lid without a bow must
        // no longer promise the guaranteed prize of a trapped burial.
        for trap in &w.traps[start..] {
            if let Some(id) = trap.on {
                if let Some(b) = w.structures[id.0 as usize].burial.as_mut() {
                    if b.lying == Some(Lying::TrappedLid) {
                        b.lying = Some(Lying::Quiet);
                    }
                }
            }
        }
        let spent = w
            .traps
            .drain(start..)
            .filter(|t| !t.is_armed())
            .collect::<Vec<_>>();
        w.traps.extend(spent);
    } else {
        let minimum = match density {
            Hazards::Thick => r.thick + info.chambers.saturating_sub(1) as usize,
            _ => r.guarded,
        };
        if armed < minimum {
            let mut sites = w
                .rooms()
                .iter()
                .filter(|room| room.level as usize == CRYPTS && room.zone == zone)
                .flat_map(tiles)
                .filter(|&p| floor(w, p) && vacant(w, p, zone))
                .collect::<Vec<_>>();
            while armed < minimum && !sites.is_empty() {
                let p = sites.swap_remove(hazards.below_incl(sites.len() as u32 - 1) as usize);
                w.add_trap(pick(hazards, &r.extra_traps), p, tier);
                armed += 1;
            }
        }
    }
    w.burial_profiles.push(Profile {
        kind,
        wealth,
        hazards: density,
        decoy: None,
    });
}

/// A later vault can add a ward even to a robbed mound. The marks
/// describe what was actually built, including that last defence.
pub(crate) fn count_defences(w: &mut World) {
    let mut counts = vec![0; w.burial_profiles.len()];
    for t in w
        .traps()
        .iter()
        .filter(|t| t.is_armed() && w.is_crypt_level(t.pos.level))
    {
        if w.burial_profile_at(t.pos).is_some() {
            counts[w.zone_at(t.pos) as usize - 1] += 1;
        }
    }
    for ((profile, info), count) in w.burial_profiles.iter_mut().zip(&w.mound_info).zip(counts) {
        profile.hazards = if count == 0 {
            Hazards::Clear
        } else if count >= rules().thick + info.chambers.saturating_sub(1) as usize {
            Hazards::Thick
        } else {
            Hazards::Guarded
        };
    }
}

fn tiles(room: &Room) -> impl Iterator<Item = GridPos> {
    let (x, y, width, height) = room.rect;
    (y..y + height).flat_map(move |j| (x..x + width).map(move |i| GridPos::new(CRYPTS, i, j)))
}

fn floor(w: &World, p: GridPos) -> bool {
    matches!(
        w.levels[CRYPTS].tile(p.x, p.y),
        Tile::EarthFloor | Tile::StoneFloor { .. }
    )
}

fn vacant(w: &World, p: GridPos, zone: u16) -> bool {
    w.zone_at(p) == zone
        && w.levels[CRYPTS]
            .cell(p.x, p.y)
            .is_some_and(|c| !c.has_entities())
        && !w.traps.iter().any(|t| t.pos == p)
        && w.actor_at(p).is_none()
}

/// Use a wall recess like a burial niche, or lay the coffin flush with
/// the floor. Neither changes walkability. Leave a free face to search.
fn hiding_place(w: &World, at: GridPos, rng: &mut Rng) -> Option<GridPos> {
    let zone = w.zone_at(at);
    let room = w.rooms().iter().find(|r| r.zone == zone && r.holds(at))?;
    // Puzzle vaults hold their own prize and may move it when solved.
    if w.puzzles()
        .iter()
        .any(|p| p.level == room.level && p.room == room.rect)
    {
        return None;
    }
    let mut floors = Vec::new();
    let mut walls = Vec::new();
    for p in tiles(room) {
        if !vacant(w, p, zone)
            || !crate::stamp::DIR4.into_iter().any(|(dx, dy)| {
                let q = p.offset(dx, dy);
                room.holds(q) && floor(w, q) && w.is_passable(q) && w.zone_at(q) == zone
            })
        {
            continue;
        }
        if floor(w, p) {
            floors.push(p);
        } else if matches!(w.levels[CRYPTS].tile(p.x, p.y), Tile::Wall(_)) {
            walls.push(p);
        }
    }
    let sites = if walls.is_empty() || (!floors.is_empty() && rng.percent(rules().floor)) {
        floors
    } else {
        walls
    };
    (!sites.is_empty()).then(|| rng.choose(&sites))
}

/// Reserve the coffin's tile before secret passages are cut.
pub(crate) fn conceal(w: &mut World, seed: u64, chiefs: &[Option<StructureId>]) {
    let mut rng = stage_rng(seed, "false graves");
    for (n, &chief) in chiefs.iter().enumerate() {
        let Some(id) = chief else { continue };
        let st = w.structure(id);
        let Some(burial) = st.burial else { continue };
        if st.hidden
            || st.gone
            || st.state == OpenState::Open
            || st.container.is_some_and(|c| !w.container(c).is_empty())
            || matches!(
                burial.lying,
                Some(Lying::Robbed | Lying::TrappedLid | Lying::Odd)
            )
            || !rng.percent(rules().decoy)
        {
            continue;
        }
        let Some(p) = hiding_place(w, st.pos, &mut rng) else {
            continue;
        };
        let coffin = w.spawn_structure(StructureKind::Coffin, p);
        w.structures[id.0 as usize].burial = None;
        // Even a hurried robber can come away with the ferryman's coin.
        w.stock(
            id,
            vec![crate::loot::Find::made(
                crate::ItemKind::Coins,
                crate::Make::Silver,
            )],
        );
        w.structures[coffin.0 as usize].hidden = true;
        w.bury(coffin, burial);
        w.move_dead(id, coffin);
        w.burial_profiles[n].decoy = Some(Decoy {
            false_grave: id,
            coffin,
        });
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    cairn: String,
    tomb: String,
    kinds: Vec<String>,
    signs: Vec<String>,
    wealth: Vec<String>,
    hazards: Vec<String>,
    decoy_floor: String,
    decoy_wall: String,
    empty: String,
    found_floor: String,
    found_wall: String,
    empty_cache: String,
}

pub(crate) fn empty_cache() -> &'static str {
    &words().empty_cache
}

fn words() -> &'static Words {
    static WORDS: OnceLock<Words> = OnceLock::new();
    WORDS.get_or_init(|| {
        let t: Words = ron::from_str(&crate::text::fill(include_str!(
            "../../../data/text/burials.ron"
        )))
        .expect("data/text/burials.ron");
        assert_eq!(t.kinds.len(), rules().bias.len());
        assert_eq!(t.signs.len(), t.kinds.len());
        assert_eq!(t.wealth.len(), rules().gifts.len());
        assert_eq!(t.hazards.len(), Hazards::Thick as usize + 1);
        t
    })
}

pub(crate) fn discovery(w: &World, at: GridPos) -> &'static str {
    if floor(w, at) {
        &words().found_floor
    } else {
        &words().found_wall
    }
}

impl World {
    /// Mound numbers are shared by the surface and its crypt. The maze
    /// uses those numbers again, and authored tombs have their own goods.
    /// Whether a place is under a cairn, the smallest of the mounds.
    pub(crate) fn under_a_cairn(&self, pos: GridPos) -> bool {
        let sizes = &crate::stamp::content().mounds.sizes;
        self.burial_profile_at(pos).is_some()
            && self
                .mound_info(self.zone_at(pos) as usize - 1)
                .is_some_and(|m| sizes[m.size as usize].id == "cairn")
    }

    pub fn burial_profile_at(&self, pos: GridPos) -> Option<Profile> {
        if pos.level != SURFACE && !self.is_crypt_level(pos.level) {
            return None;
        }
        let zone = self.zone_at(pos);
        let n = zone.checked_sub(1)? as usize;
        if pos.level == CRYPTS
            && self.tombs().sockets.iter().any(|s| {
                s.level as usize == CRYPTS && s.zone == zone && s.tomb.is_some() && s.holds(pos)
            })
        {
            return None;
        }
        self.burial_profiles.get(n).copied()
    }

    pub fn burial_label(&self, pos: GridPos) -> Option<String> {
        let profile = self.burial_profile_at(pos)?;
        let info = self.mound_info(self.zone_at(pos) as usize - 1)?;
        let t = words();
        let name = if info.size == 0 { &t.cairn } else { &t.tomb };
        Some(name.replace("{kind}", &t.kinds[profile.kind as usize]))
    }

    pub(crate) fn burial_signs(&self, pos: GridPos) -> Option<String> {
        let profile = self.burial_profile_at(pos)?;
        let t = words();
        let mut signs = format!(
            "{}. {} {} {}",
            self.burial_label(pos)?,
            t.signs[profile.kind as usize],
            t.wealth[profile.wealth as usize],
            t.hazards[profile.hazards as usize]
        );
        if self.is_first_cairn(pos) {
            signs = format!("{signs} {}", crate::remains::words().cairn);
        }
        Some(signs)
    }

    pub(crate) fn is_false_grave(&self, id: StructureId) -> bool {
        self.burial_profile_at(self.structure(id).pos)
            .and_then(|p| p.decoy)
            .is_some_and(|d| d.false_grave == id)
    }

    /// The same bearing is available to the campaign looter and the
    /// player. Neither gets the distance to the true coffin.
    pub(crate) fn decoy_direction(&self, id: StructureId) -> Option<crate::Dir8> {
        let st = self.structure(id);
        let decoy = self.burial_profile_at(st.pos)?.decoy?;
        let real = self.structure(decoy.coffin);
        if decoy.false_grave != id || st.state != OpenState::Open || !real.hidden {
            return None;
        }
        crate::Dir8::toward(st.pos, real.pos)
    }

    pub(crate) fn decoy_clue(&self, id: StructureId) -> Option<String> {
        let st = self.structure(id);
        let decoy = self.burial_profile_at(st.pos)?.decoy?;
        if decoy.false_grave != id || st.state != OpenState::Open {
            return None;
        }
        let real = self.structure(decoy.coffin);
        let t = words();
        if !real.hidden {
            return Some(t.empty.clone());
        }
        let direction = self.decoy_direction(id)?;
        let clue = if floor(self, real.pos) {
            &t.decoy_floor
        } else {
            &t.decoy_wall
        };
        Some(clue.replace("{way}", direction.name()))
    }

    pub(crate) fn burial_note(&self, id: StructureId) -> Option<String> {
        let st = self.structure(id);
        if st.kind.is_burial()
            || matches!(
                st.kind,
                StructureKind::Capstone | StructureKind::BuriedEntrance | StructureKind::Shaft
            )
        {
            self.decoy_clue(id).or_else(|| self.burial_signs(st.pos))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Action, Background, Burial, Event, Interaction, InteractionTarget, MoundInfo, MoundState,
        TombState,
    };

    #[test]
    fn generated_graves_have_independent_wealth_traps_and_hidden_sites() {
        let mut combinations = [[false; 3]; 3];
        let mut kinds = [[false; 3]; 2];
        let mut places = [[false; 2]; 2];
        for seed in 1..=4 {
            let w = crate::field::roll_field_for_test(seed);
            assert_eq!(w.mounds.len(), w.burial_profiles.len());
            for (n, &(mouth, state)) in w.mounds.iter().enumerate() {
                let info = &w.mound_info[n];
                let profile = w.burial_profile_at(mouth).unwrap();
                let size = usize::from(info.size != 0);
                let label = w.burial_label(mouth).unwrap();
                assert!(w.burial_signs(mouth).unwrap().starts_with(&label));
                if matches!(profile.kind, Kind::Warrior | Kind::Priest | Kind::Gemstone) {
                    kinds[size][profile.kind as usize] = true;
                }
                combinations[profile.wealth as usize][profile.hazards as usize] = true;
                if matches!(state, MoundState::Plundered | MoundState::Collapsed)
                    && !w
                        .puzzles()
                        .iter()
                        .any(|p| p.level as usize == CRYPTS && p.zone == w.zone_at(mouth))
                {
                    assert_eq!(profile.hazards, Hazards::Clear);
                }
                let zone = w.zone_at(mouth);
                let armed = w
                    .traps()
                    .iter()
                    .filter(|t| {
                        t.is_armed()
                            && t.pos.level == CRYPTS
                            && w.zone_at(t.pos) == zone
                            && w.burial_profile_at(t.pos).is_some()
                    })
                    .count();
                match profile.hazards {
                    Hazards::Clear => assert_eq!(armed, 0),
                    Hazards::Guarded => assert!(armed >= rules().guarded),
                    Hazards::Thick => {
                        assert!(armed >= rules().thick + info.chambers.saturating_sub(1) as usize)
                    }
                }
                if let Some(decoy) = profile.decoy {
                    let fake = w.structure(decoy.false_grave);
                    let real = w.structure(decoy.coffin);
                    assert!(fake.burial.is_none() && !fake.hidden);
                    let bait = w.container(fake.container.unwrap()).items();
                    assert_eq!(bait.len(), 1);
                    let coin = w.item(bait[0].0);
                    assert_eq!(
                        (coin.kind, coin.make, coin.count),
                        (crate::ItemKind::Coins, Some(crate::Make::Silver), 1)
                    );
                    assert_eq!(real.burial.unwrap().rank, info.rank);
                    assert!(real.hidden && !real.blocks_movement());
                    assert_eq!(w.burial_label(real.pos), Some(label));
                    assert_eq!(w.zone_at(real.pos), zone);
                    assert!(w
                        .rooms()
                        .iter()
                        .any(|r| r.holds(fake.pos) && r.holds(real.pos)));
                    assert!(crate::stamp::DIR4.into_iter().any(|(dx, dy)| {
                        let at = real.pos.offset(dx, dy);
                        w.zone_at(at) == zone && w.is_passable(at)
                    }));
                    places[size][usize::from(floor(&w, real.pos))] = true;
                }
            }
            for s in &w.tombs().sockets {
                if s.tomb.is_some() {
                    assert_eq!(
                        w.burial_profile_at(GridPos::new(s.level as usize, s.at.0, s.at.1)),
                        None
                    );
                }
            }
        }
        assert!(combinations.into_iter().flatten().all(|present| present));
        assert!(kinds.into_iter().flatten().all(|present| present));
        assert!(places.into_iter().flatten().all(|present| present));
    }

    #[test]
    fn the_false_lid_points_to_one_searchable_coffin_even_after_loading() {
        for (x, way, wall) in [(0, "west", true), (4, "east", false)] {
            let mut w = World::from_rows(
                &["#######", "#..@..#", "#..S..#", "#.....#", "#######"],
                Background::Thief,
                43,
            );
            let at = GridPos::new(CRYPTS, x, 2);
            let fake = StructureId(0);
            let real = w.spawn_structure(StructureKind::Coffin, at);
            for p in [w.structure(fake).pos, at] {
                w.levels[CRYPTS].set_zone(p.x, p.y, 1);
            }
            w.mound_info.push(MoundInfo {
                size: 0,
                rect: (0, 0, 7, 5),
                tier: 1,
                rank: Rank::Warrior,
                chambers: 1,
                lair: false,
            });
            w.burial_profiles.push(Profile {
                kind: Kind::Warrior,
                wealth: Wealth::Modest,
                hazards: Hazards::Clear,
                decoy: Some(Decoy {
                    false_grave: fake,
                    coffin: real,
                }),
            });
            w.structures[real.0 as usize].hidden = true;
            w.bury(
                real,
                Burial {
                    lying: Some(Lying::Quiet),
                    ..Burial::new(Rank::Warrior, 1, TombState::SealedDry)
                },
            );
            let target = InteractionTarget::Structure(real);
            assert!(w.decoy_clue(fake).is_none());
            let mut events = w.interact(InteractionTarget::Structure(fake), Interaction::Open);
            for _ in 0..100 {
                if w.task().is_none() {
                    break;
                }
                events.extend(w.perform(Action::Continue));
            }
            let clue = w.decoy_clue(fake).unwrap();
            assert!(
                clue.contains(way) && clue.contains(if wall { "wall" } else { "floor" }),
                "{clue}"
            );
            assert!(events.contains(&Event::Message(clue.clone())));
            assert!(w
                .interact(InteractionTarget::Structure(fake), Interaction::Examine)
                .contains(&Event::Message(clue.clone())));
            assert!(w
                .interact(InteractionTarget::Structure(fake), Interaction::Rummage)
                .contains(&Event::Message(clue)));
            assert!(w.container(w.structure(fake).container.unwrap()).is_empty());
            w.player_mut().pos = at.offset(if wall { 1 } else { 0 }, 0);
            w.refresh_sight();
            let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
            assert!(!w.interactions_at(at).iter().any(|(t, _)| *t == target));
            assert!(w
                .interact(target, Interaction::Open)
                .contains(&Event::Blocked));
            assert_eq!(w.structure(real).state, OpenState::Closed);
            let mut events = Vec::new();
            for _ in 0..50 {
                events.extend(w.perform(Action::Search));
                if !w.structure(real).hidden {
                    break;
                }
            }
            assert!(events.contains(&Event::Message(discovery(&w, at).into())));
            assert!(w.interactions_at(at).contains(&(target, Interaction::Open)));
            assert_eq!(w.decoy_clue(fake), Some(words().empty.clone()));
            w.interact(target, Interaction::Open);
            assert!(w.structure(real).burial.is_none());
            let count = w.items.len();
            w.interact(target, Interaction::Open);
            w.perform(Action::Search);
            assert_eq!(w.items.len(), count);
        }
    }
}
