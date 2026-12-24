//! A mound remembers how much its dead have been disturbed. Its clock
//! advances only while the looter is in its crypt, including side rooms.
use crate::field::CRYPTS;
use crate::{ActorId, ActorKind, Dir8, Event, GridPos, ItemId, ItemKind, StructureId, Tile, World};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::sync::OnceLock;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cairns {
    pub(crate) glanced: Vec<StructureId>,
    pub(crate) noticed: Vec<StructureId>,
    pub(crate) zones: BTreeMap<u16, Unrest>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Unrest {
    pub(crate) level: u32,
    pub(crate) turns: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    interval: u32,
    quiet: u32,
    noise_step: u32,
    plunder: u32,
    damage: u32,
    warning: u32,
    tiers: Vec<Threat>,
    relief: u32,
    starter_shade: u32,
    poltergeist: Poltergeist,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Poltergeist {
    range: u32,
    max_weight: u32,
    interval: u32,
    lifetime: u64,
    dread: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Threat {
    chance_at_full: u32,
    ghost: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let r: Rules = ron::from_str(include_str!("../../../data/disturbance.ron"))
            .expect("data/disturbance.ron");
        assert!(r.interval > 0 && r.noise_step > 0 && r.warning <= 100);
        assert_eq!(r.tiers.len(), 5);
        assert!(r.starter_shade <= 100 && r.poltergeist.interval > 0 && r.poltergeist.lifetime > 0);
        assert!(r
            .tiers
            .iter()
            .all(|t| t.chance_at_full <= 100 && t.ghost <= 100));
        r
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    label: String,
    warning: String,
    bones: String,
    shade: String,
    poltergeist: String,
    hurled: String,
    pebble: String,
    bone: String,
    faded: String,
}

fn words() -> &'static Words {
    static WORDS: OnceLock<Words> = OnceLock::new();
    WORDS.get_or_init(|| {
        ron::from_str(&crate::text::fill(include_str!(
            "../../../data/text/disturbance.ron"
        )))
        .expect("data/text/disturbance.ron")
    })
}

impl World {
    fn occupied_cairn(&self) -> Option<u16> {
        let here = self.player().pos;
        if here.level != CRYPTS || self.at_camp() {
            return None;
        }
        let zone = self.zone_at(here);
        (zone != 0).then_some(zone)
    }

    /// A score out of 100, local to the occupied crypt.
    pub fn cairn_disturbance(&self) -> Option<u32> {
        let zone = self.occupied_cairn()?;
        Some(self.cairns.zones.get(&zone).map_or(0, |u| u.level))
    }

    pub fn cairn_label(&self) -> &'static str {
        &words().label
    }

    fn stir_cairn(&mut self, at: GridPos, amount: u32, events: &mut Vec<Event>) {
        if amount == 0 || at.level != CRYPTS {
            return;
        }
        let Some(zone) = self.occupied_cairn() else {
            return;
        };
        if self.zone_at(at) != zone {
            return;
        }
        let u = self.cairns.zones.entry(zone).or_default();
        let before = u.level;
        u.level = before.saturating_add(amount).min(100);
        if before < rules().warning && u.level >= rules().warning {
            events.push(Event::Message(words().warning.clone()));
        }
    }

    pub(crate) fn cairn_noise(&mut self, at: GridPos, carried: i32, events: &mut Vec<Event>) {
        let amount = (carried.max(0) as u32).saturating_sub(rules().quiet);
        self.stir_cairn(at, amount.div_ceil(rules().noise_step), events);
    }

    pub(crate) fn cairn_plunder(&mut self, at: GridPos, events: &mut Vec<Event>) {
        self.stir_cairn(at, rules().plunder, events);
    }

    pub(crate) fn cairn_damage(&mut self, at: GridPos, events: &mut Vec<Event>) {
        self.stir_cairn(at, rules().damage, events);
    }

    pub(crate) fn cairn_tier(&self, zone: u16) -> u8 {
        self.mound_info(zone as usize - 1)
            .map_or(1, |m| m.tier.clamp(1, 5))
    }

    fn cairn_threat(&self, zone: u16) -> &'static Threat {
        &rules().tiers[self.cairn_tier(zone) as usize - 1]
    }

    /// Only roll once a ghost is actually due. This also covers a stronger
    /// wandering encounter in a starter crypt, without changing maze tables.
    pub(crate) fn crypt_ghost(&mut self, at: GridPos) -> ActorKind {
        let zone = self.zone_at(at);
        if at.level == CRYPTS
            && zone != 0
            && u32::from(self.cairn_tier(zone)) < ActorKind::MourningShade.stats().unwrap().tier
            && !self.play_rng.percent(rules().starter_shade)
        {
            ActorKind::Poltergeist
        } else {
            ActorKind::MourningShade
        }
    }

    pub(crate) fn cairn_turn(&mut self, turns: u32, events: &mut Vec<Event>) {
        if turns == 0 || self.over.is_some() || self.no_wandering {
            return;
        }
        let Some(zone) = self.occupied_cairn() else {
            return;
        };
        let r = rules();
        let u = self.cairns.zones.entry(zone).or_default();
        let elapsed = u.turns + turns;
        u.turns = elapsed % r.interval;
        for _ in 0..elapsed / r.interval {
            let level = self.cairns.zones[&zone].level;
            if level == 0 {
                break;
            }
            // Hundredths of a percent, so even small increases count.
            if self.play_rng.below_incl(9_999) < level * self.cairn_threat(zone).chance_at_full
                && self.wake_defender(zone, events)
            {
                self.cairns.zones.entry(zone).or_default().level = level.saturating_sub(r.relief);
                self.village_hears(crate::jobs::News::Cairns, events);
            }
        }
    }

    /// Flood only floor the player could reach. A closed secret door
    /// protects the chamber beyond it, even when it shares this zone.
    fn rising_places(&self, zone: u16) -> Vec<GridPos> {
        let here = self.player().pos;
        let mut visited = HashSet::from([here]);
        let mut frontier = vec![here];
        let mut places = Vec::new();
        while let Some(p) = frontier.pop() {
            for dir in Dir8::ALL {
                let (dx, dy) = dir.delta();
                let q = p.offset(dx, dy);
                if !visited.insert(q) || self.zone_at(q) != zone || !self.is_passable(q) {
                    continue;
                }
                frontier.push(q);
                let cell = self.levels[CRYPTS].cell(q.x, q.y).unwrap();
                if matches!(cell.tile, Tile::EarthFloor | Tile::StoneFloor { .. })
                    && cell.structures.is_empty()
                    && self.actor_at(q).is_none()
                    && !self
                        .traps()
                        .iter()
                        .any(|t| t.pos == q && (t.is_armed() || t.is_open_pit()))
                {
                    places.push(q);
                }
            }
        }
        places
    }

    fn wake_defender(&mut self, zone: u16, events: &mut Vec<Event>) -> bool {
        let places = self.rising_places(zone);
        if places.is_empty() {
            return false;
        }
        let pos = self.play_rng.choose(&places);
        let threat = self.cairn_threat(zone);
        let (kind, message) = if self.play_rng.percent(threat.ghost) {
            match self.crypt_ghost(pos) {
                ActorKind::Poltergeist => (ActorKind::Poltergeist, &words().poltergeist),
                _ => (ActorKind::MourningShade, &words().shade),
            }
        } else {
            (ActorKind::BoneWalker, &words().bones)
        };
        let (kind, message) = match self.comes_with_its_cairn(kind, zone) {
            Some(with) => with,
            None => (kind, message),
        };
        let Some(id) = self.spawn_actor(kind, pos) else {
            return false;
        };
        // The player gets a turn to react even in the smallest cairns.
        self.actors[id.0 as usize].next_time += crate::schedule::TURN;
        self.start_hunting(id, false, events);
        events.push(Event::Message(message.clone()));
        true
    }

    fn clear_throw(&self, from: GridPos, to: GridPos) -> bool {
        from.level == to.level
            && from.distance(to) <= rules().poltergeist.range
            && !self.barrier_between(from, to)
            && crate::path::line_clear((from.x, from.y), (to.x, to.y), |x, y| {
                self.blocks_sight(GridPos::new(from.level, x, y))
            })
    }

    /// Only loose, portable objects from this room can be hurled. Keep
    /// keys, quest pieces, lights and containers where the player left them.
    fn loose_ammunition(&self, ghost: GridPos, target: GridPos) -> Vec<(ItemId, GridPos)> {
        if self.covered(target) {
            return Vec::new();
        }
        let r = &rules().poltergeist;
        let zone = self.zone_at(ghost);
        let mut choices = Vec::new();
        let range = r.range as i32;
        for dy in -range..=range {
            for dx in -range..=range {
                let p = ghost.offset(dx, dy);
                let Some(cell) = self.levels[p.level].cell(p.x, p.y) else {
                    continue;
                };
                if cell.items.is_empty()
                    || p == target
                    || self.zone_at(p) != zone
                    || !cell.structures.is_empty()
                    || !self.is_passable(p)
                    || !self.clear_throw(ghost, p)
                    || !self.clear_throw(p, target)
                {
                    continue;
                }
                for &id in &cell.items {
                    let item = self.item(id);
                    if !item.lit
                        && item.container.is_none()
                        && item.opens.is_none()
                        && item.piece.is_none()
                        && item.errand.is_none()
                        && item.kind != ItemKind::BurialMask
                        && item.weight() <= r.max_weight
                    {
                        choices.push((id, p));
                    }
                }
            }
        }
        choices
    }

    /// A short haunting. Plain weapons cannot hurt it, but a looter can
    /// break the line of sight or wait it out without losing their torch.
    pub(crate) fn poltergeist_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        use crate::action::cost;
        use crate::schedule::TURN;
        use crate::Sound;
        let r = &rules().poltergeist;
        let here = self.actor(id).pos;
        let to = self.player().pos;
        let until = self.actors[id.0 as usize]
            .expires
            .get_or_insert(self.time + r.lifetime * TURN);
        if self.time >= *until || here.level != to.level || self.zone_at(here) != self.zone_at(to) {
            self.actors[id.0 as usize].alive = false;
            if self.is_visible(here) {
                events.push(Event::Message(words().faded.clone()));
            }
            events.push(Event::ActorDied(id));
            return cost::WAIT;
        }
        if !self.clear_throw(here, to) {
            return self.walk_creature_toward(id, to, events);
        }
        if self.warded(id, to) || self.salted(to) {
            return cost::WAIT;
        }
        let ammunition = self.loose_ammunition(here, to);
        let (from, item, bone, line) = if ammunition.is_empty() {
            let bone = self.play_rng.choose(&[true, false]);
            let text = if bone { &words().bone } else { &words().pebble };
            (here, None, bone, text.clone())
        } else {
            let (item, from) = self.play_rng.choose(&ammunition);
            // Move the existing ID, including any ownership and stack data.
            self.drop_item(item);
            let found = self.item(item);
            let line = words().hurled.replace("{item}", &found.display_name());
            (from, Some(item), false, line)
        };
        self.actors[id.0 as usize].facing_right = to.x > here.x;
        events.push(Event::Hurled {
            actor: id,
            from,
            to,
            item,
            bone,
        });
        let sound = if bone {
            Sound::BoneRattle
        } else {
            Sound::ItemDrop
        };
        self.make_noise(to, crate::noise::loud::DRAG, sound, id, true, events);
        events.push(Event::Message(line));
        self.add_dread(r.dread, events);
        cost::WAIT * r.interval
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::State;
    use crate::noise::loud;
    use crate::rng::Rng;
    use crate::{
        Action, ActorId, Background, Interaction, InteractionTarget, ItemKind, ItemLocation, Sound,
        StructureKind, TrapKind,
    };

    fn crypt(row: &str) -> World {
        let mut w = World::from_rows(&[row], Background::Thief, 42);
        for x in 0..row.len() as i32 {
            w.levels[CRYPTS].set_zone(x, 0, 1);
        }
        w
    }

    fn at(x: i32) -> GridPos {
        GridPos::new(CRYPTS, x, 0)
    }

    #[test]
    fn real_steps_looting_and_destruction_charge_the_occupied_cairn() {
        let mut w = crypt("#@...U#");
        w.perform(Action::Sneak(Dir8::E));
        assert_eq!(w.cairn_disturbance(), Some(0));
        w.perform(Action::Move(Dir8::E));
        let walking = loud::WALK as u32 - rules().quiet;
        assert_eq!(w.cairn_disturbance(), Some(walking));
        let item = w
            .spawn_item(ItemKind::Ring, ItemLocation::Ground(at(4)))
            .unwrap();
        let take = Action::Interact(InteractionTarget::Item(item), Interaction::Take);
        w.perform(take);
        assert!(w.carried_items().contains(&item));
        let after = walking + rules().plunder;
        assert_eq!(w.cairn_disturbance(), Some(after));
        w.perform(Action::Move(Dir8::E));
        let urn = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Urn)
            .unwrap()
            .0;
        let smash = Action::Interact(InteractionTarget::Structure(urn), Interaction::Smash);
        w.perform(smash);
        assert!(w.structure(urn).gone);
        let smash_noise = (crate::carry::SMASH as u32 - rules().quiet).div_ceil(rules().noise_step);
        let broken = after + walking + rules().damage + rules().plunder + smash_noise;
        assert_eq!(w.cairn_disturbance(), Some(broken));
        w.perform(smash);
        assert_eq!(w.cairn_disturbance(), Some(broken));
    }

    #[test]
    fn the_dead_cannot_summon_more_dead_and_noise_does_not_cross_mounds() {
        let mut w = crypt("#@.b..#");
        let mut events = Vec::new();
        let dead = w.find(ActorKind::BoneWalker);
        w.levels[CRYPTS].set_zone(5, 0, 2);
        for (at, who, alerts) in [
            (at(3), dead, true),
            (at(1), ActorId::PLAYER, false),
            (at(5), ActorId::PLAYER, true),
        ] {
            w.make_noise(at, 9, Sound::BoneRattle, who, alerts, &mut events);
        }
        assert_eq!(w.cairn_disturbance(), Some(0));
        w.cairn_noise(at(1), 200, &mut events);
        w.cairn_noise(at(1), 200, &mut events);
        assert_eq!(w.cairn_disturbance(), Some(100));
        assert_eq!(
            events
                .iter()
                .filter(|e| **e == Event::Message(words().warning.clone()))
                .count(),
            1
        );
        w.player_mut().pos = at(5);
        assert_eq!(w.cairn_disturbance(), Some(0));
        w.player_mut().pos.level = 0;
        assert_eq!(w.cairn_disturbance(), None);
        w.player_mut().pos = at(1);
        assert_eq!(w.cairn_disturbance(), Some(100));
    }

    #[test]
    fn a_ten_turn_check_resumes_in_its_own_cairn_and_uses_the_score() {
        let mut w = crypt("#@...#");
        w.levels[CRYPTS].set_zone(4, 0, 2);
        w.no_wandering = false;
        let mut events = Vec::new();
        let rng = w.play_rng.clone();
        w.cairn_turn(10, &mut events);
        assert_eq!(w.play_rng, rng);
        w.cairn_turn(9, &mut events);
        w.player_mut().pos = at(4);
        w.cairn_turn(23, &mut events);
        assert_eq!(w.cairns.zones[&1].turns, 9);
        assert_eq!(w.cairns.zones[&2].turns, 3);
        w.player_mut().pos = at(1);
        // Same roll misses a quiet crypt, but wakes the loud one.
        w.play_rng = (0..1000)
            .map(Rng::new)
            .find(|r| (100..300).contains(&r.clone().below_incl(9_999)))
            .unwrap();
        let mut quiet = w.clone();
        quiet.stir_cairn(at(1), 20, &mut events);
        quiet.cairn_turn(1, &mut events);
        assert_eq!(quiet.actors.len(), 1);
        w.stir_cairn(at(1), 100, &mut events);
        w.cairn_turn(1, &mut events);
        assert_eq!(w.cairns.zones[&1].turns, 0);
        assert_eq!(w.cairn_disturbance(), Some(100 - rules().relief));
        assert_eq!(w.actors.len(), 2);
        assert_eq!(w.actors[1].mind.state, State::Hunting);
        assert!(events.iter().any(|e| matches!(e, Event::Spotted(_))));
    }

    #[test]
    fn long_actions_check_every_interval_and_only_free_reachable_floor_can_rise() {
        let mut w = crypt("#@....+..#");
        w.no_wandering = false;
        w.levels[CRYPTS].set_tile(2, 0, Tile::StairsUp);
        w.add_trap(TrapKind::Darts, at(3), 1);
        w.spawn_actor(ActorKind::Shambler, at(4)).unwrap();
        w.levels[CRYPTS].set_tile(5, 0, Tile::EarthFloor);
        assert_eq!(w.rising_places(1), vec![at(5)]);
        let mut events = Vec::new();
        w.stir_cairn(at(1), 100, &mut events);
        w.play_rng = (0..1000)
            .map(Rng::new)
            .find(|r| {
                let mut rng = r.clone();
                let full = 100 * w.cairn_threat(1).chance_at_full;
                rng.below_incl(9_999) >= full && rng.below_incl(9_999) < full
            })
            .unwrap();
        w.cairn_turn(24, &mut events);
        assert_eq!(w.cairns.zones[&1].turns, 4);
        assert_eq!(w.actors.last().unwrap().pos, at(5));
        assert!(w.rising_places(1).is_empty());
        assert!(!w.wake_defender(1, &mut events));
    }

    #[test]
    fn a_wait_can_raise_all_three_defenders_and_the_looter_can_react() {
        for (kind, message) in [
            (ActorKind::BoneWalker, &words().bones),
            (ActorKind::Poltergeist, &words().poltergeist),
            (ActorKind::MourningShade, &words().shade),
        ] {
            let mut w = crypt("#@.#");
            w.no_wandering = false;
            // Arrange the check, the one available tile, and the two
            // independent choices of spirit and kind of spirit.
            w.play_rng = (0..100_000)
                .map(Rng::new)
                .find(|rng| {
                    let mut next = rng.clone();
                    if next.below_incl(9_999) >= 100 * w.cairn_threat(1).chance_at_full {
                        return false;
                    }
                    next.choose(&[at(2)]);
                    let ghost = next.percent(w.cairn_threat(1).ghost);
                    if !ghost {
                        return kind == ActorKind::BoneWalker;
                    }
                    if next.percent(2) {
                        kind == ActorKind::MourningShade
                    } else {
                        kind == ActorKind::Poltergeist
                    }
                })
                .unwrap();
            w.stir_cairn(at(1), 100, &mut Vec::new());
            w.cairn_turn(9, &mut Vec::new());
            let events = w.perform(Action::Wait);
            let actor = &w.actors[1];
            assert!(actor.revealed && actor.next_time >= w.time() + crate::schedule::TURN);
            assert_eq!(actor.kind, kind);
            assert!(events.contains(&Event::Message(message.clone())));
        }
    }

    #[test]
    fn exactly_two_rolls_in_a_hundred_keep_the_starter_shade() {
        let mut w = crypt("#@....#");
        w.mound_info.push(crate::MoundInfo {
            size: 0,
            rect: (0, 0, 7, 5),
            tier: 1,
            rank: crate::loot::Rank::Warrior,
            chambers: 1,
            lair: false,
        });
        for tier in 1..=3 {
            w.mound_info[0].tier = tier;
            for roll in 0..100 {
                w.play_rng = (0..5000)
                    .map(Rng::new)
                    .find(|r| r.clone().below_incl(99) == roll)
                    .unwrap();
                let expected = if tier >= 3 || roll < 2 {
                    ActorKind::MourningShade
                } else {
                    ActorKind::Poltergeist
                };
                assert_eq!(w.crypt_ghost(at(1)), expected);
            }
        }
        assert_eq!(
            w.crypt_ghost(GridPos::new(0, 1, 0)),
            ActorKind::MourningShade
        );
    }

    #[test]
    fn a_poltergeist_throws_loose_goods_intact_and_spares_the_pack() {
        let mut w = crypt("#@.....#");
        let ghost = w.spawn_actor(ActorKind::Poltergeist, at(2)).unwrap();
        let ring = w
            .spawn_item(ItemKind::Ring, ItemLocation::Ground(at(4)))
            .unwrap();
        let mask = w
            .spawn_item(ItemKind::BurialMask, ItemLocation::Ground(at(5)))
            .unwrap();
        let before = w.carried_items();
        let mut events = Vec::new();
        w.creature_attack(ghost, true, &mut events);
        assert!(events.is_empty());
        let dread = w.player().dread;
        w.creature_turn(ghost, &mut events);
        assert!(events.contains(&Event::Hurled {
            actor: ghost,
            from: at(4),
            to: at(1),
            item: Some(ring),
            bone: false,
        }));
        assert!(w.player().dread > dread);
        assert_eq!(w.item(mask).location, ItemLocation::Ground(at(5)));
        assert_eq!(w.item(ring).location, ItemLocation::Ground(at(1)));
        assert!(w.levels[CRYPTS].cell(4, 0).unwrap().items.is_empty());
        assert_eq!(w.carried_items(), before);
        w.perform(Action::Interact(
            InteractionTarget::Item(ring),
            Interaction::Take,
        ));
        assert!(w.carried_items().contains(&ring));
    }

    #[test]
    fn a_short_haunting_throws_stones_and_bones_but_never_through_walls() {
        let mut w = crypt("#@...+...#");
        let ghost = w.spawn_actor(ActorKind::Poltergeist, at(3)).unwrap();
        let loot = w
            .spawn_item(ItemKind::Ring, ItemLocation::Ground(at(6)))
            .unwrap();
        let mut events = Vec::new();
        let before = w.items.len();
        for bone in [false, true] {
            w.play_rng = (0..100)
                .map(Rng::new)
                .find(|r| r.clone().choose(&[true, false]) == bone)
                .unwrap();
            w.poltergeist_turn(ghost, &mut events);
            assert!(events.contains(&Event::Hurled {
                actor: ghost,
                from: at(3),
                to: at(1),
                item: None,
                bone,
            }));
        }
        assert_eq!(w.items.len(), before);
        assert_eq!(w.item(loot).location, ItemLocation::Ground(at(6)));
        w.player_mut().pos = at(7);
        events.clear();
        w.poltergeist_turn(ghost, &mut events);
        assert!(!events.iter().any(|e| matches!(e, Event::Hurled { .. })));
        w.time = w.actor(ghost).expires.unwrap();
        w.poltergeist_turn(ghost, &mut events);
        assert!(!w.actor(ghost).alive);
        assert!(events.contains(&Event::ActorDied(ghost)));
    }
}
