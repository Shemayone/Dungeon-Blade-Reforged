//! Walking the open country: every hexagon of the map that is no field
//! and no camp has ground of its own (`ground.rs`), and on some of the
//! moor's lies a cairn or two that no crew has a name for.
//!
//! Such a hexagon is a [`World`] of its own, made the first time somebody
//! goes down onto it and kept from then on beside the fields. The field in
//! hand waits on the shelf meanwhile and stays the field in hand: to the
//! region, the story and the quests nobody has gone to another field, and
//! none of them lays anything out here.
//!
//! A step here takes as long as the country map says it should, so that a
//! hexagon costs the same on foot as it does on the map ([`World::wild_pace`]).
//! The looter comes down in the middle, where the map had them; they go back
//! to the map from anywhere, for the walk to the middle ([`to_map`]), or over
//! the edge into the next hexagon ([`cross`]). Whoever holds the world has
//! the shelf, so the moves are functions of this module and not actions:
//! [`Event::Edge`] says that a step would leave the ground.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::country::{map, words, Hex};
use crate::field::{stage_rng, FieldParams, CRYPTS, SURFACE};
use crate::geom::GridPos;
use crate::ground::{self, Place};
use crate::map::Level;
use crate::region::{rules, Shelf};
use crate::world::{Event, World};

/// Where the open country begins on the shelf: past any field.
pub const SHELF: usize = 1000;

/// The hexagon a world is the ground of, and what the looter knows of the
/// open country.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wild {
    /// It stays with the ground; none for a field.
    pub(crate) ground: Option<Hex>,
    pub(crate) roam: Roam,
}

/// What goes with the looter and the camp.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Roam {
    /// The hexagons whose lone cairns have been seen.
    pub(crate) cairns: BTreeSet<Hex>,
    /// The turn they came down off the map.
    pub(crate) since: u64,
    /// Turns on foot since the last chance of meeting somebody.
    pub(crate) trod: u32,
}

/// What a field's generator is to know to raise lone cairns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lone {
    pub hex: Hex,
    /// The seed of the land, the same for every hexagon of a game.
    pub land: u64,
    pub mounds: u8,
}

/// The hexagons of the moor with cairns on them, and how many: other ones
/// in every new game, never on a road or beside each other.
pub fn lone_cairns(seed: u64) -> BTreeMap<Hex, u8> {
    let m = map();
    let mut rng = stage_rng(seed, "lone cairns");
    let mut free: Vec<Hex> = m
        .hexes()
        .filter(|h| m.ground(*h).key == "moor" && !m.on_road(*h) && !m.is_place(*h))
        .collect();
    let want = rng.range(m.lone_cairns.0 as i32, m.lone_cairns.1 as i32) as usize;
    let mut found = BTreeMap::new();
    while found.len() < want && !free.is_empty() {
        let at = free.swap_remove(rng.below_incl(free.len() as u32 - 1) as usize);
        if m.beside(at).iter().any(|h| found.contains_key(h)) {
            continue;
        }
        let mounds = match rng.range(1, 10) {
            1..=5 => 1,
            6..=8 => 2,
            _ => 3,
        };
        found.insert(at, mounds);
    }
    found
}

/// The ground of a hexagon, new.
fn make(seed: u64, h: Hex, mounds: u8, watch: &mut dyn FnMut(&'static str)) -> World {
    let own = seed ^ (h as u64 + 1).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    let mut world = if mounds > 0 {
        let params = FieldParams {
            profile: "lone_cairns".into(),
            ring: ring_near(h),
            lone: Some(Lone {
                hex: h,
                land: seed,
                mounds,
            }),
            ..FieldParams::default()
        };
        crate::field::generate_watched(own, &params, watch)
    } else {
        watch("Laying out the country");
        let mut world = World::empty(own);
        world.levels = vec![
            Level::new(ground::WIDTH, ground::HEIGHT),
            Level::new(ground::WIDTH, ground::HEIGHT),
        ];
        world.alarm_x100 = vec![0; world.levels.len()];
        ground::paint(&mut world, seed, h);
        let middle = ground::open_ways(&mut world, h, &[]);
        world.build_camp_without_post(middle);
        world.player_mut().pos = middle;
        world
    };
    world.wild.ground = Some(h);
    // The lie of it was before them on the way: they know the ground, and
    // only what moves on it is hidden.
    for y in 0..ground::HEIGHT {
        for x in 0..ground::WIDTH {
            world.levels[SURFACE].remember_at(x, y);
        }
    }
    world
}

/// The ground of a hexagon as a new game of this seed has it.
pub fn generate(seed: u64, h: Hex) -> World {
    let mounds = lone_cairns(seed).get(&h).copied().unwrap_or(0);
    make(seed, h, mounds, &mut |_| {})
}

/// What is wrong with the ground of a hexagon, if anything: a side that
/// leads somewhere and cannot be walked to from its middle, or a mound.
pub fn faults(world: &World) -> Vec<String> {
    let (Some(h), Some(from)) = (world.wild.ground, world.camp.trailhead) else {
        return vec!["it is no open country".into()];
    };
    let mouths: Vec<(i32, i32)> = world.mounds().iter().map(|(p, _)| (p.x, p.y + 1)).collect();
    ground::cut_off(world, h, (from.x, from.y), &mouths)
}

/// The ring whose fields lie about as far from the camp.
fn ring_near(h: Hex) -> String {
    let m = map();
    let far = m.from_camp(h).unwrap_or(0);
    let mut slot = 0;
    let mut best = (u64::MAX, 0);
    for (n, ring) in rules().rings.iter().enumerate() {
        for _ in &ring.fields {
            let gap = m.from_camp(m.field(slot)).unwrap_or(0).abs_diff(far);
            best = best.min((gap, n));
            slot += 1;
        }
    }
    rules().rings[best.1].id.clone()
}

impl World {
    /// The hexagon of open country the looter is walking, if they are.
    pub fn in_the_wild(&self) -> Option<Hex> {
        self.wild.ground
    }

    /// The hexagons where lone cairns have been seen, and how many each.
    pub fn cairns_known(&self) -> BTreeMap<Hex, u8> {
        let Some(region) = &self.region else {
            return BTreeMap::new();
        };
        let mut all = lone_cairns(region.seed);
        all.retain(|h, _| self.wild.roam.cairns.contains(h));
        all
    }

    /// Notes the cairns of a hexagon the looter stands on.
    pub(crate) fn look_for_cairns(&mut self, h: Hex, events: &mut Vec<Event>) {
        let Some(region) = &self.region else {
            return;
        };
        let Some(n) = lone_cairns(region.seed).get(&h).copied() else {
            return;
        };
        if self.wild.roam.cairns.insert(h) {
            let lines = &words().cairns;
            events.push(Event::Message(
                lines[(n as usize - 1).min(lines.len() - 1)].clone(),
            ));
        }
    }

    /// What a step on the open country costs, in percent of a step on the
    /// open moor. The whole hexagon goes by what the map says of it.
    pub(crate) fn wild_pace(&self, at: GridPos) -> u32 {
        let Some(h) = self.wild.ground.filter(|_| at.level == SURFACE) else {
            return 100;
        };
        let m = map();
        let road = m.on_road(h) && self.levels[SURFACE].tile(at.x, at.y) == crate::Tile::Path;
        let turns = if road {
            m.road_turns
        } else {
            m.ground(h).turns
        };
        (turns * 100 / ground::APART as u64) as u32
    }

    /// Whether a tile lies past the edge of the ground in hand.
    pub fn past_the_edge(&self, at: GridPos) -> bool {
        self.wild.ground.is_some() && at.level == SURFACE && !ground::inside(at.x, at.y)
    }

    /// What a step past the edge comes to.
    pub(crate) fn edge_step(&self, target: GridPos) -> Event {
        let place = self
            .wild
            .ground
            .map(|h| ground::place_of(h, target.x, target.y));
        match place.and_then(|p| Some((ground::hex_at(p)?, p))) {
            Some((to, place)) if map().turns(to).is_some() => Event::Edge(to, place),
            _ => Event::Message(words().no_crossing.clone()),
        }
    }

    /// After every action on the open country.
    pub(crate) fn wild_settle(&mut self, spent: u32, events: &mut Vec<Event>) {
        let Some(h) = self.wild.ground.filter(|_| self.over.is_none()) else {
            return;
        };
        let level = self.player().pos.level;
        if level == CRYPTS {
            // Whoever has dug has a trip to settle up in camp.
            self.country.from_camp = false;
        }
        if level != SURFACE || self.country.met.is_some() {
            return;
        }
        self.wild.roam.trod += spent / crate::action::cost::STEP;
        let whole = map().turns(h).unwrap_or(ground::APART as u64) as u32;
        if self.wild.roam.trod >= whole && !self.fight_on {
            self.wild.roam.trod = 0;
            self.risk_here(100, events);
            if self.country.met.is_some() {
                self.travel = None;
                self.task = None;
            }
        }
    }

    /// Everyone hired walks beside the looter.
    pub(crate) fn company_closes_up(&mut self) {
        for h in self.hands_out() {
            let (Some(id), Some(at)) = (
                self.hire.hands[h].actor,
                self.free_near(self.player().pos, 5),
            ) else {
                continue;
            };
            let now = self.time;
            let actor = &mut self.actors[id.0 as usize];
            if actor.alive {
                actor.pos = at;
                actor.next_time = now;
            }
        }
    }

    /// The nearest tile of the open country somebody can stand on.
    fn wild_landing(&self, (x, y): (i32, i32)) -> GridPos {
        (0..80)
            .flat_map(|r: i32| (-r..=r).flat_map(move |d| [(d, -r), (d, r), (-r, d), (r, d)]))
            .map(|(dx, dy)| GridPos::new(SURFACE, x + dx, y + dy))
            .find(|p| ground::inside(p.x, p.y) && self.creature_can_enter(*p))
            .or(self.camp.trailhead)
            .unwrap_or(GridPos::new(SURFACE, x, y))
    }

    /// For the test scripts. On the map, "at Q,R" stands the looter on a
    /// hexagon and "cairn" on the nearest with a lone one; on the ground,
    /// "north" stands them on a last tile before the edge, "mound" at the
    /// foot of a cairn and "path" on the nearest road or ford.
    pub fn qa_wild(&mut self, what: &str) {
        let m = map();
        let on_map = if let Some(place) = what.strip_prefix("at ") {
            m.hexes()
                .find(|h| format!("{},{}", m.place(*h).0, m.place(*h).1) == place)
        } else if what == "cairn" {
            let seed = self.region.as_ref().map_or(0, |r| r.seed);
            lone_cairns(seed)
                .into_keys()
                .min_by_key(|h| m.from_camp(*h))
        } else {
            None
        };
        if let (Some(h), None) = (on_map, self.wild.ground) {
            self.country.at = Some(h);
            self.set_on_trail(true);
            self.look_round(h, &mut Vec::new());
        }
        if self.wild.ground.is_none() {
            return;
        }
        let to = match what {
            "north" => (0..ground::WIDTH * 60)
                .map(|n| ((ground::WIDTH / 2 + n / 60) % ground::WIDTH, n % 60))
                .map(|(x, y)| GridPos::new(SURFACE, x, y))
                .find(|p| {
                    ground::inside(p.x, p.y)
                        && !ground::inside(p.x, p.y - 1)
                        && self.creature_can_enter(*p)
                }),
            "mound" => self
                .mounds()
                .first()
                .map(|(p, _)| GridPos::new(SURFACE, p.x, p.y + 2)),
            "path" => {
                let from = self.player().pos;
                (0..ground::WIDTH * ground::HEIGHT)
                    .map(|n| GridPos::new(SURFACE, n % ground::WIDTH, n / ground::WIDTH))
                    .filter(|p| {
                        ground::inside(p.x, p.y)
                            && self.levels[SURFACE].tile(p.x, p.y) == crate::Tile::Path
                    })
                    .min_by_key(|p| p.distance(from))
            }
            _ => None,
        };
        if let Some(to) = to {
            stand(self, to);
        }
    }

    /// The open country for the test scripts.
    pub fn wild_line(&self) -> String {
        let p = self.player().pos;
        format!(
            "ground {} at {},{},{} cairns {} known {} walkers {} beasts {:?}",
            self.wild.ground.map_or(-1, i32::from),
            p.level,
            p.x,
            p.y,
            self.mounds().len(),
            self.wild.roam.cairns.len(),
            self.walkers().len(),
            self.actors()
                .filter(|(id, a)| *id != crate::ActorId::PLAYER
                    && a.alive
                    && a.pos.level == p.level)
                .map(|(_, a)| a.kind)
                .collect::<Vec<_>>(),
        )
    }
}

/// Puts the ground in hand on the shelf and the looter on another: on a
/// hexagon of the open country, or back in the world of the field in hand,
/// where they stand in its camp until they are placed. On an error nothing
/// has changed.
fn change_ground(
    world: &mut World,
    to: Option<Hex>,
    shelf: &mut dyn Shelf,
    watch: &mut dyn FnMut(&'static str),
) -> Result<(), String> {
    let region = world.region.as_ref().ok_or("there is no country here")?;
    let (here, seed) = (region.here, region.seed);
    let key = |ground: Option<Hex>| ground.map_or(here, |h| SHELF + h as usize);
    let mut next = match (shelf.take(key(to))?, to) {
        (Some(kept), _) => kept,
        (None, Some(h)) => {
            let mounds = lone_cairns(seed).get(&h).copied().unwrap_or(0);
            make(seed, h, mounds, watch)
        }
        (None, None) => return Err("the field in hand is not where it was left".into()),
    };
    let mut left = world.clone();
    let lit: Vec<usize> = left
        .player()
        .equipment
        .iter()
        .enumerate()
        .filter(|(_, i)| i.is_some_and(|i| left.item(i).lit))
        .map(|(slot, _)| slot)
        .collect();
    // Whoever is along is lifted with the looter from the camp's level.
    if let (Some(camp), Some(gate)) = (left.camp.level, left.camp.gate) {
        for h in left.hands_out() {
            if let Some(id) = left.hire.hands[h].actor {
                left.actors[id.0 as usize].pos = GridPos::new(camp, gate.x, gate.y);
            }
        }
    }
    let traveller = left.depart();
    shelf.put(key(world.wild.ground), &left)?;
    next.set_down(traveller, here);
    next.no_wandering = world.no_wandering;
    for slot in lit {
        if let Some(i) = next.player().equipment[slot] {
            next.items[i.0 as usize].lit = true;
        }
    }
    *world = next;
    Ok(())
}

/// Why the looter cannot go down onto the hexagon they stand on, if they
/// cannot.
pub fn cannot_enter(world: &World) -> Option<String> {
    let Some(h) = world.abroad() else {
        return Some(words().not_here.clone());
    };
    if world.road_waits() || h == map().camp() || world.field_on(h).is_some() {
        return Some(words().not_here.clone());
    }
    map()
        .turns(h)
        .is_none()
        .then(|| words().no_crossing.clone())
}

/// Goes down from the map onto the hexagon the looter stands on.
pub fn enter(
    world: &mut World,
    shelf: &mut dyn Shelf,
    watch: &mut dyn FnMut(&'static str),
) -> Result<Vec<Event>, String> {
    if let Some(why) = cannot_enter(world) {
        return Err(why);
    }
    let h = world.abroad().expect("asked above");
    change_ground(world, Some(h), shelf, watch)?;
    let mut events = Vec::new();
    world.country.at = None;
    world.set_on_trail(false);
    world.wild.roam.since = world.turn();
    let middle = world.wild_landing((ground::WIDTH / 2, ground::HEIGHT / 2));
    stand(world, middle);
    let ground = &map().ground(h).key;
    if let Some(line) = words().down.get(ground) {
        events.push(Event::Message(line.clone()));
    }
    world.look_for_cairns(h, &mut events);
    Ok(events)
}

fn stand(world: &mut World, at: GridPos) {
    world.player_mut().pos = at;
    world.company_closes_up();
    world.refresh_sight();
}

/// Sets the looter on the country map, out of the world of the open
/// country, at a hexagon.
fn onto_the_map(
    world: &mut World,
    h: Hex,
    shelf: &mut dyn Shelf,
    events: &mut Vec<Event>,
) -> Result<(), String> {
    let walked = world.turn().saturating_sub(world.wild.roam.since);
    change_ground(world, None, shelf, &mut |_| {})?;
    world.put_out_lights();
    if let Some(gate) = world.camp.gate {
        world.player_mut().pos = gate;
    }
    world.country.at = Some(h);
    world.country.walked += walked;
    world.set_on_trail(true);
    world.refresh_sight();
    world.look_round(h, events);
    Ok(())
}

/// Back to the country map from wherever the looter stands on the open
/// country: they are where the map has them once they have walked to the
/// middle of the hexagon.
pub fn to_map(world: &mut World, shelf: &mut dyn Shelf) -> Result<Vec<Event>, String> {
    let h = world
        .wild
        .ground
        .filter(|_| world.player().pos.level == SURFACE && world.over.is_none())
        .ok_or_else(|| words().from_above.clone())?;
    if world.road_waits() {
        return Err(words().not_here.clone());
    }
    if let Some(why) = world.cannot_walk() {
        return Err(why);
    }
    let mut events = Vec::new();
    let at = world.player().pos;
    let steps = at.distance(GridPos::new(SURFACE, ground::WIDTH / 2, ground::HEIGHT / 2));
    let turns = steps as u64 * world.wild_pace(at) as u64 / 100;
    if turns > 0 {
        events.push(Event::Message(
            words()
                .back
                .replace("{duration}", &crate::road::duration(turns)),
        ));
        world.skip(turns, &mut events);
        if world.over.is_some() {
            return Ok(events);
        }
    }
    onto_the_map(world, h, shelf, &mut events)?;
    Ok(events)
}

/// Over the edge, as [`Event::Edge`] had it: onto the ground of the next
/// hexagon just where the last one ended, or to the camp or the field that
/// lies there, for the rest of the way to it.
pub fn cross(
    world: &mut World,
    to: Hex,
    place: Place,
    shelf: &mut dyn Shelf,
    watch: &mut dyn FnMut(&'static str),
) -> Result<Vec<Event>, String> {
    if world.wild.ground.is_none() || world.over.is_some() || ground::hex_at(place) != Some(to) {
        return Err(words().not_beside.clone());
    }
    if let Some(why) = world.cannot_walk() {
        return Err(why);
    }
    let mut events = Vec::new();
    if to == map().camp() || world.field_on(to).is_some() {
        let turns = map().turns(to).unwrap_or(0) / 2;
        world.skip(turns, &mut events);
        if world.over.is_none() {
            onto_the_map(world, to, shelf, &mut events)?;
        }
        return Ok(events);
    }
    let step = (world.wild_pace(world.player().pos) as u64).div_ceil(100);
    change_ground(world, Some(to), shelf, watch)?;
    world.skip(step, &mut events);
    let at = world.wild_landing(ground::tile_of(to, place));
    stand(world, at);
    world
        .country
        .seen
        .extend(map().round(to, map().ground(to).sight));
    world.look_for_cairns(to, &mut events);
    Ok(events)
}

/// Whoever has come to the camp some other way than on foot, by a rite or
/// because the last looter fell out there, is in the camp of the field in
/// hand. Whether the world changed.
pub fn settle_home(world: &mut World, shelf: &mut dyn Shelf) -> Result<bool, String> {
    if world.wild.ground.is_none() || !world.at_camp() || world.over.is_some() {
        return Ok(false);
    }
    let at = world.player().pos;
    change_ground(world, None, shelf, &mut |_| {})?;
    world.player_mut().pos = at;
    world.country.walked = 0;
    world.refresh_sight();
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::region::MemoryShelf;
    use crate::{Dir8, ItemKind, Tile};

    /// A looter out on the map on a hexagon, whatever the way there.
    fn abroad(seed: u64, h: Hex) -> World {
        let b = Background::Thief;
        let mut w = World::new_region_game(seed, "Ansa", b.character(), Some(b), &mut |_| {});
        w.no_wandering = true;
        if !w.at_camp() {
            w.travel(&mut Vec::new());
        }
        w.player_mut().pos = w.camp.gate.unwrap();
        w.country.at = Some(h);
        w.set_on_trail(true);
        w
    }

    fn carried(w: &World) -> Vec<ItemKind> {
        w.carried_items().iter().map(|i| w.item(*i).kind).collect()
    }

    /// A hexagon of bare moor with six more of dry open country round it.
    fn moor() -> Hex {
        let m = map();
        m.hexes()
            .find(|h| {
                let open = |h: &Hex| {
                    m.turns(*h).is_some()
                        && !m.is_place(*h)
                        && *h != m.camp()
                        && !(0..60).any(|n| m.field(n) == *h)
                };
                m.ground(*h).key == "moor"
                    && !m.on_road(*h)
                    && open(h)
                    && m.beside(*h).len() == 6
                    && m.beside(*h).iter().all(open)
            })
            .expect("open moor")
    }

    fn edge(events: &[Event]) -> Option<(Hex, Place)> {
        events.iter().find_map(|e| match e {
            Event::Edge(h, p) => Some((*h, *p)),
            _ => None,
        })
    }

    #[test]
    fn a_looter_goes_down_onto_a_hexagon_and_back_to_the_map() {
        let h = moor();
        let mut w = abroad(7, h);
        let mut shelf = MemoryShelf::default();
        let bag: Vec<ItemKind> = carried(&w);
        let (here, silver) = (w.region().unwrap().here, w.purse());
        let turn = w.turn();
        enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(w.in_the_wild(), Some(h));
        assert!(w.abroad().is_none() && !w.at_camp());
        assert_eq!(w.turn(), turn, "the map had them there already");
        assert_eq!(w.region().unwrap().here, here, "the field in hand stays");
        let now: Vec<ItemKind> = carried(&w);
        assert_eq!((now, w.purse()), (bag, silver));
        // It is kept in a save.
        let kept: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
        assert_eq!(kept.wild, w.wild);
        // From forty paces off they walk back to the middle first.
        let middle = w.player().pos;
        w.player_mut().pos = w.wild_landing((middle.x + 40, middle.y));
        let steps =
            w.player()
                .pos
                .distance(GridPos::new(SURFACE, ground::WIDTH / 2, ground::HEIGHT / 2));
        to_map(&mut w, &mut shelf).unwrap();
        assert_eq!(w.abroad(), Some(h));
        assert!(w.in_the_wild().is_none());
        assert_eq!(w.turn() - turn, steps as u64);
        assert!(to_map(&mut w, &mut shelf).is_err());
    }

    #[test]
    fn a_step_costs_what_the_map_says_of_the_hexagon() {
        let m = map();
        for key in ["moor", "pines", "oaks", "marsh", "hills"] {
            let h = m
                .hexes()
                .find(|h| {
                    m.ground(*h).key == key
                        && !m.on_road(*h)
                        && !m.is_place(*h)
                        && *h != m.camp()
                        && m.turns(*h).is_some()
                })
                .unwrap_or_else(|| panic!("no {key}"));
            let mut w = abroad(7, h);
            enter(&mut w, &mut MemoryShelf::default(), &mut |_| {}).unwrap();
            let (from, turn) = (w.player().pos, w.turn());
            // Up and down between two tiles, a hexagon's worth of steps.
            let dirs = [
                (Dir8::N, Dir8::S),
                (Dir8::E, Dir8::W),
                (Dir8::NE, Dir8::SW),
                (Dir8::NW, Dir8::SE),
            ];
            let (out, back) = dirs
                .into_iter()
                .find(|(d, _)| {
                    let (x, y) = d.delta();
                    let to = GridPos::new(SURFACE, from.x + x, from.y + y);
                    w.creature_can_enter(to)
                })
                .unwrap();
            for n in 0..ground::APART {
                let events = w.perform(Action::Move(if n % 2 == 0 { out } else { back }));
                assert!(!w.road_waits(), "{events:?}");
            }
            let spent = w.turn() - turn;
            let turns = m.turns(h).unwrap();
            // Mud and brush under one tile may cost a little more, and
            // whole energy loses a little.
            assert!(
                spent >= turns * 99 / 100 && spent <= turns * 3 / 2,
                "{key}: {spent} for {turns}"
            );
        }
    }

    #[test]
    fn walking_meets_as_much_as_the_map_does_and_no_more() {
        let h = moor();
        let mut met = 0;
        let hexes = 400;
        let mut w = abroad(7, h);
        enter(&mut w, &mut MemoryShelf::default(), &mut |_| {}).unwrap();
        w.no_wandering = false;
        let turn = w.turn();
        let night = turn + crate::light::DAY_TURNS + 100;
        let crowd = w.actors().count();
        for n in 0..hexes {
            // Half of them by day and half after dark.
            w.time += (if n % 2 == 0 { turn } else { night } * crate::action::cost::STEP as u64)
                .saturating_sub(w.time);
            w.wild_settle(
                ground::APART as u32 * crate::action::cost::STEP,
                &mut Vec::new(),
            );
            if w.road_waits() {
                met += 1;
                w.country.met = None;
            }
        }
        // 6 in 100 by day and 12 by night.
        assert!((16..=60).contains(&met), "{met} of {hexes}");
        assert_eq!(w.actors().count(), crowd);
    }

    #[test]
    fn over_the_edge_lies_the_next_hexagon() {
        let h = moor();
        let mut w = abroad(7, h);
        let mut shelf = MemoryShelf::default();
        enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        // The last open tile above the middle.
        let x = ground::WIDTH / 2;
        let (at, out) = (x - 150..x + 150)
            .flat_map(|x| (0..60).map(move |y| (x, y)))
            .map(|(x, y)| (GridPos::new(SURFACE, x, y), GridPos::new(SURFACE, x, y - 1)))
            .find(|(at, out)| {
                ground::inside(at.x, at.y)
                    && !ground::inside(out.x, out.y)
                    && w.creature_can_enter(*at)
            })
            .unwrap();
        assert!(w.past_the_edge(out) && !w.is_passable(out));
        w.player_mut().pos = at;
        let turn = w.turn();
        let events = w.perform(Action::Move(Dir8::N));
        let (to, place) = edge(&events).expect("the edge");
        assert_eq!((w.player().pos, w.turn()), (at, turn), "not gone yet");
        assert!(map().beside(h).contains(&to));
        cross(&mut w, to, place, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(w.in_the_wild(), Some(to));
        assert_eq!(w.turn(), turn + 1);
        let landed = ground::place_of(to, w.player().pos.x, w.player().pos.y);
        assert!(
            (landed.0 - place.0).abs().max((landed.1 - place.1).abs()) <= 4,
            "{landed:?} {place:?}"
        );
        // And what was dropped on the first lies there still.
        let events = w.perform(Action::Move(Dir8::S));
        let (back, place) = edge(&events).expect("the way back");
        assert_eq!(back, h);
        cross(&mut w, back, place, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(w.in_the_wild(), Some(h));
        // A place that is not there is no crossing.
        assert!(cross(&mut w, h, (0, 0), &mut shelf, &mut |_| {}).is_err());
    }

    #[test]
    fn cairns_lie_elsewhere_in_every_new_game_and_are_noted_when_seen() {
        let m = map();
        let mut all = BTreeSet::new();
        for seed in 0..40 {
            let found = lone_cairns(seed);
            assert_eq!(found, lone_cairns(seed));
            assert!((m.lone_cairns.0 as usize..=m.lone_cairns.1 as usize).contains(&found.len()));
            for (h, n) in &found {
                assert!((1..=3).contains(n));
                assert_eq!(m.ground(*h).key, "moor");
                assert!(!m.on_road(*h) && !m.is_place(*h));
            }
            all.insert(found.into_keys().collect::<Vec<_>>());
        }
        assert_eq!(all.len(), 40);
        let (h, n) = lone_cairns(7).into_iter().next().unwrap();
        let mut w = abroad(7, h);
        assert!(w.cairns_known().is_empty());
        enter(&mut w, &mut MemoryShelf::default(), &mut |_| {}).unwrap();
        assert_eq!(w.mounds().len(), n as usize);
        assert_eq!(w.cairns_known(), BTreeMap::from([(h, n)]));
        assert_eq!(faults(&w), Vec::<String>::new());
        // Nobody else knows of it.
        w.qa_wild("mound");
        assert!((0..200).all(|_| {
            w.perform(Action::Wait);
            w.walkers().is_empty()
        }));
    }

    #[test]
    fn every_kind_of_ground_can_be_walked_from_the_middle_to_every_side() {
        let m = map();
        let mut kinds = BTreeSet::new();
        for h in m.hexes().filter(|h| m.turns(*h).is_some()) {
            if kinds.insert((m.ground(h).key.clone(), m.on_road(h))) {
                let w = generate(11, h);
                assert_eq!(faults(&w), Vec::<String>::new(), "hexagon {h}");
                assert!(matches!(
                    w.levels[SURFACE].tile(w.player().pos.x, w.player().pos.y),
                    Tile::Grass { .. } | Tile::Path | Tile::Bog { .. }
                ));
            }
        }
        assert!(kinds.len() >= 7, "{kinds:?}");
    }

    #[test]
    fn who_gets_home_another_way_is_in_the_camp_of_the_field_in_hand() {
        let mut w = abroad(7, moor());
        let mut shelf = MemoryShelf::default();
        enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert!(!settle_home(&mut w, &mut shelf).unwrap(), "still out there");
        let gate = w.camp.gate.unwrap();
        w.player_mut().pos = gate;
        assert!(settle_home(&mut w, &mut shelf).unwrap());
        assert!(w.at_camp() && w.in_the_wild().is_none());
        assert!(!w.mounds().is_empty(), "the field in hand is back");
    }
}
