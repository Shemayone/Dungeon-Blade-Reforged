//! A mound remembers how much its dead have been disturbed. Its clock
//! advances only while the looter is in its crypt, including side rooms.
//!
//! Noise, plunder and breakage fill the count. A quarter full the mound
//! mutters, half full it gives warning, from three quarters on it begins
//! to act for itself, and when the count is full somebody gets up.
use crate::burials::Kind as Custom;
use crate::check::{self, Difficulty};
#[cfg(test)]
use crate::field::CRYPTS;
use crate::rules::Skill;
use crate::trap::TrapKind;
use crate::wound::Location;
use crate::{
    ActorId, ActorKind, Dir8, Event, GridPos, ItemId, ItemKind, OpenState, StructureId,
    StructureKind, Tile, World,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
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
    murmur: u32,
    warning: u32,
    omens: u32,
    omen: u32,
    omen_kinds: Vec<(Omen, u32)>,
    stone_damage: i32,
    voice_dread: i32,
    wakes: Vec<u32>,
    relief: u32,
    at_home: u32,
    again: u32,
    answers: Vec<Answer>,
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

/// One of those a full count can bring.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    who: ActorKind,
    tiers: (u8, u8),
    weight: u32,
    /// It comes up beside a grave that has been opened.
    #[serde(default)]
    rises: bool,
    #[serde(default)]
    customs: Vec<Custom>,
}

/// What a mound does before anybody gets up in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
enum Omen {
    /// The stones shift and let go of something they were hiding.
    Reveal,
    /// One falls.
    Stone,
    /// The torch goes out.
    Flame,
    /// A voice that wants an answer.
    Voice,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let r: Rules = ron::from_str(include_str!("../../../data/disturbance.ron"))
            .expect("data/disturbance.ron");
        assert!(r.interval > 0 && r.noise_step > 0 && r.again > 0);
        assert!(r.murmur < r.warning && r.warning < r.omens && r.omens < 100);
        assert!(r.relief > 0 && r.omen <= 100);
        assert_eq!(r.wakes.len(), 5);
        assert!(r.wakes.iter().all(|c| *c <= 100));
        assert!(r.starter_shade <= 100 && r.poltergeist.interval > 0 && r.poltergeist.lifetime > 0);
        assert!(r.answers.iter().all(|a| a.who.stats().is_some()));
        assert!((1..=5).all(|tier| r
            .answers
            .iter()
            .any(|a| a.weight > 0 && (a.tiers.0..=a.tiers.1).contains(&tier))));
        r
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    label: String,
    murmurs: Vec<String>,
    murmur: String,
    warning: String,
    stone: String,
    stone_missed: String,
    stone_hit: String,
    flame: String,
    voice: String,
    voice_held: String,
    reveal: String,
    wakes: HashMap<ActorKind, String>,
    hurled: String,
    pebble: String,
    bone: String,
    faded: String,
}

fn words() -> &'static Words {
    static WORDS: OnceLock<Words> = OnceLock::new();
    WORDS.get_or_init(|| {
        let t: Words = ron::from_str(&crate::text::fill(include_str!(
            "../../../data/text/disturbance.ron"
        )))
        .expect("data/text/disturbance.ron");
        assert_eq!(t.murmurs.len(), Custom::Regal as usize + 1);
        assert!(rules().answers.iter().all(|a| t.wakes.contains_key(&a.who)));
        t
    })
}

impl World {
    fn occupied_cairn(&self) -> Option<u16> {
        let here = self.player().pos;
        if !self.is_crypt_level(here.level) || self.at_camp() {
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

    /// Sets the score of the occupied crypt: for scripted runs.
    pub fn qa_stir(&mut self, level: u32) {
        self.no_wandering = false;
        if let Some(zone) = self.occupied_cairn() {
            self.cairns.zones.entry(zone).or_default().level = level.min(100);
        }
    }

    pub fn cairn_label(&self) -> &'static str {
        &words().label
    }

    fn stir_cairn(&mut self, at: GridPos, amount: u32, events: &mut Vec<Event>) {
        if amount == 0 || !self.is_crypt_level(at.level) {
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
        let (r, now) = (rules(), u.level);
        let passed = |mark: u32| before < mark && now >= mark;
        if passed(r.warning) {
            events.push(Event::Message(words().warning.clone()));
        } else if passed(r.murmur) {
            let line = self
                .burial_profile_at(at)
                .map_or(&words().murmur, |p| &words().murmurs[p.kind as usize]);
            events.push(Event::Message(line.clone()));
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
        zone.checked_sub(1)
            .and_then(|n| self.mound_info(n as usize))
            .map_or(1, |m| m.tier.clamp(1, 5))
    }

    /// Only roll once a ghost is actually due. This also covers a stronger
    /// wandering encounter in a starter crypt, without changing maze tables.
    pub(crate) fn crypt_ghost(&mut self, at: GridPos) -> ActorKind {
        let zone = self.zone_at(at);
        if self.is_crypt_level(at.level)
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
            if level < r.omens || self.over.is_some() {
                break;
            }
            let chance = r.wakes[self.cairn_tier(zone) as usize - 1];
            if level >= 100 || self.play_rng.percent(chance) {
                if self.wake_defender(zone, events) {
                    self.cairns.zones.entry(zone).or_default().level =
                        level.saturating_sub(r.relief);
                    self.village_hears(crate::jobs::News::Cairns, events);
                }
            } else if self.play_rng.percent(r.omen) {
                self.cairn_acts(zone, events);
            }
        }
    }

    /// Something in this mound that the stones could let go of: a hollow,
    /// a niche or a door nobody has found, nearest first.
    fn still_hidden(&self, zone: u16) -> Option<StructureId> {
        let here = self.player().pos;
        self.structures()
            .filter(|(id, s)| {
                s.hidden
                    && !s.gone
                    && s.pos.level == here.level
                    && self.zone_at(s.pos) == zone
                    && matches!(
                        s.kind,
                        StructureKind::Flagstone | StructureKind::Niche | StructureKind::SecretDoor
                    )
                    && !self.is_false_grave(*id)
            })
            .min_by_key(|(id, s)| (s.pos.distance(here), id.0))
            .map(|(id, _)| id)
    }

    /// The mound does something about it.
    fn cairn_acts(&mut self, zone: u16, events: &mut Vec<Event>) {
        let (r, t) = (rules(), words());
        let hidden = self.still_hidden(zone);
        let torch = self
            .carried_light()
            .filter(|i| self.item(*i).kind == ItemKind::Torch);
        let kinds: Vec<(Omen, u32)> = r
            .omen_kinds
            .iter()
            .copied()
            .filter(|(omen, _)| match omen {
                Omen::Reveal => hidden.is_some(),
                Omen::Flame => torch.is_some(),
                Omen::Stone | Omen::Voice => true,
            })
            .collect();
        let say = |events: &mut Vec<Event>, line: &str| {
            events.push(Event::Message(line.to_string()));
        };
        match crate::data::pick(&mut self.play_rng, &kinds) {
            Omen::Reveal => {
                let id = hidden.expect("only drawn when there is one");
                let (kind, at) = (self.structure(id).kind, self.structure(id).pos);
                self.uncover_structure(id);
                self.cairns.noticed.push(id);
                let secrets = &crate::text::text().secrets;
                let line = match kind {
                    StructureKind::SecretDoor => &secrets.glimpse_door,
                    StructureKind::Niche => &secrets.glimpse_niche,
                    _ => &secrets.glimpse_stone,
                };
                let way = Dir8::toward(self.player().pos, at).map_or("side", |d| d.name());
                say(events, &t.reveal);
                say(events, &line.replace("{dir}", way));
                self.refresh_sight();
            }
            Omen::Stone => {
                say(events, &t.stone);
                let clear = self.avoid_roll(TrapKind::Darts, false, events);
                let here = self.player().pos;
                self.make_noise(
                    here,
                    crate::noise::loud::DRAG,
                    crate::Sound::ItemDrop,
                    ActorId::PLAYER,
                    false,
                    events,
                );
                if clear {
                    say(events, &t.stone_missed);
                } else {
                    say(events, &t.stone_hit);
                    self.last_harm = "a falling stone".into();
                    self.hurt_player_with(
                        r.stone_damage,
                        Location::Body,
                        ActorKind::Looter,
                        true,
                        events,
                    );
                }
            }
            Omen::Flame => {
                let id = torch.expect("only drawn when there is one");
                self.items[id.0 as usize].lit = false;
                say(events, &t.flame);
                self.refresh_sight();
            }
            Omen::Voice => {
                say(events, &t.voice);
                let character = self.player().character.clone();
                let result = check::check(
                    &mut self.play_rng,
                    &character,
                    Skill::Guts,
                    Difficulty::Standard,
                    Vec::new(),
                );
                let held = result.success;
                events.push(Event::Check(result));
                if held {
                    say(events, &t.voice_held);
                } else {
                    self.add_dread(r.voice_dread, events);
                }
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
                let cell = self.levels[q.level].cell(q.x, q.y).unwrap();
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

    /// Who gets up in this mound, by weight: its tier, whose grave it is,
    /// and who has been met in the mounds lately.
    fn who_answers(&self, zone: u16) -> Vec<(usize, u32)> {
        let r = rules();
        let tier = self.cairn_tier(zone);
        let custom = self.burial_profile_at(self.player().pos).map(|p| p.kind);
        let lately: Vec<ActorKind> = self
            .actors
            .iter()
            .rev()
            .filter(|a| a.pos.level == self.player().pos.level)
            .take(3)
            .map(|a| a.kind)
            .collect();
        r.answers
            .iter()
            .enumerate()
            .filter(|(_, a)| (a.tiers.0..=a.tiers.1).contains(&tier))
            .map(|(n, a)| {
                let home = custom.is_some_and(|c| a.customs.contains(&c));
                let mut weight = a.weight * 10 * if home { r.at_home } else { 1 };
                if lately.contains(&a.who) {
                    weight = (weight / r.again).max(1);
                }
                (n, weight)
            })
            .collect()
    }

    /// Of the places where one could get up, those beside a grave that
    /// has been opened, or all of them when there is none.
    fn beside_a_grave(&self, places: &[GridPos]) -> Vec<GridPos> {
        let graves: Vec<GridPos> = self
            .structures()
            .filter(|(_, s)| {
                s.kind.is_burial()
                    && !s.gone
                    && s.state == OpenState::Open
                    && s.pos.level == self.player().pos.level
            })
            .map(|(_, s)| s.pos)
            .collect();
        let near: Vec<GridPos> = places
            .iter()
            .copied()
            .filter(|p| graves.iter().any(|g| g.is_adjacent(*p)))
            .collect();
        if near.is_empty() {
            places.to_vec()
        } else {
            near
        }
    }

    fn wake_defender(&mut self, zone: u16, events: &mut Vec<Event>) -> bool {
        let mut places = self.rising_places(zone);
        if places.is_empty() {
            return false;
        }
        let table = self.who_answers(zone);
        let answer = &rules().answers[crate::data::pick(&mut self.play_rng, &table)];
        if answer.rises {
            places = self.beside_a_grave(&places);
        }
        let pos = self.play_rng.choose(&places);
        let kind = match answer.who {
            ActorKind::Poltergeist => self.crypt_ghost(pos),
            who => who,
        };
        let message = &words().wakes[&kind];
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
            let line = words()
                .hurled
                .replace("{item}", &crate::band::as_found(found));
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
    use crate::entity::EquipSlot;
    use crate::rng::Rng;
    use crate::{
        Action, ActorId, Background, Interaction, InteractionTarget, ItemKind, ItemLocation, Sound,
        TrapKind,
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
        assert_eq!(w.cairn_disturbance(), Some(0), "a soft step is not heard");
        let item = w
            .spawn_item(ItemKind::Ring, ItemLocation::Ground(at(4)))
            .unwrap();
        let take = Action::Interact(InteractionTarget::Item(item), Interaction::Take);
        w.perform(take);
        assert!(w.carried_items().contains(&item));
        let after = rules().plunder;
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
        let broken = after + rules().damage + rules().plunder + smash_noise;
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
        for _ in 0..3 {
            w.cairn_noise(at(1), 200, &mut events);
        }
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

    fn mound(tier: u8) -> crate::MoundInfo {
        crate::MoundInfo {
            size: 0,
            rect: (0, 0, 7, 5),
            tier,
            rank: crate::loot::Rank::Warrior,
            chambers: 1,
            lair: false,
        }
    }

    /// Dice that answer a question about what a check would do with them.
    fn dice(w: &mut World, like: impl Fn(&mut World) -> bool) {
        let rng = (0..5000)
            .map(Rng::new)
            .find(|r| {
                let mut w = w.clone();
                w.play_rng = r.clone();
                like(&mut w)
            })
            .unwrap();
        w.play_rng = rng;
    }

    #[test]
    fn a_check_resumes_in_its_own_cairn_and_a_full_score_always_wakes_something() {
        let mut w = crypt("#@...#");
        w.levels[CRYPTS].set_zone(4, 0, 2);
        w.no_wandering = false;
        let mut events = Vec::new();
        let rng = w.play_rng.clone();
        w.cairn_turn(9, &mut events);
        w.player_mut().pos = at(4);
        w.cairn_turn(23, &mut events);
        assert_eq!(w.cairns.zones[&1].turns, 9);
        assert_eq!(w.cairns.zones[&2].turns, 3);
        w.player_mut().pos = at(1);
        // Short of the omens nothing is even rolled for.
        w.stir_cairn(at(1), rules().omens - 1, &mut events);
        w.cairn_turn(10, &mut events);
        assert_eq!((w.actors.len(), &w.play_rng), (1, &rng));
        for seed in 0..40 {
            let mut w = w.clone();
            w.play_rng = Rng::new(seed);
            w.stir_cairn(at(1), 100, &mut events);
            events.clear();
            w.cairn_turn(1, &mut events);
            assert_eq!(w.cairn_disturbance(), Some(100 - rules().relief));
            assert_eq!(w.actors.len(), 2);
            assert_eq!(w.actors[1].mind.state, State::Hunting);
            assert!(w.actors[1].revealed);
            assert!(w.actors[1].next_time >= w.time() + crate::schedule::TURN);
            assert!(events.contains(&Event::Message(words().wakes[&w.actors[1].kind].clone())));
        }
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
        w.cairn_turn(24, &mut events);
        assert_eq!(w.cairns.zones[&1].turns, 4);
        assert_eq!(w.actors.last().unwrap().pos, at(5));
        assert_eq!(w.actors.len(), 3, "one waking takes the score down");
        assert!(w.rising_places(1).is_empty());
        assert!(!w.wake_defender(1, &mut events));
    }

    #[test]
    fn the_mound_mutters_warns_and_then_acts() {
        let mut w = crypt("#@...#");
        w.no_wandering = false;
        let r = rules();
        let lines = |w: &mut World, by: u32| {
            let mut events = Vec::new();
            w.stir_cairn(at(1), by, &mut events);
            events
        };
        assert!(lines(&mut w, r.murmur - 1).is_empty());
        assert_eq!(lines(&mut w, 1), [Event::Message(words().murmur.clone())]);
        assert!(lines(&mut w, 1).is_empty());
        let warned = lines(&mut w, r.warning - r.murmur);
        assert_eq!(warned, [Event::Message(words().warning.clone())]);
        lines(&mut w, r.omens - r.warning);
        // A hollow that nobody has found, and a torch.
        let stone = w.spawn_structure(StructureKind::Flagstone, at(5));
        w.structures[stone.0 as usize].hidden = true;
        let torch = w
            .spawn_item(ItemKind::Torch, ItemLocation::Equipped(EquipSlot::OffHand))
            .unwrap();
        w.items[torch.0 as usize].lit = true;
        assert_eq!(w.carried_light(), Some(torch));
        let mut seen = [false; 4];
        for seed in 0..60 {
            let mut w = w.clone();
            w.play_rng = Rng::new(seed);
            let mut events = Vec::new();
            w.cairn_acts(1, &mut events);
            let says = |line: &String| events.contains(&Event::Message(line.clone()));
            if says(&words().reveal) {
                seen[0] = true;
                assert!(!w.structure(stone).hidden);
                assert_eq!(w.noticed_walls().collect::<Vec<_>>(), [at(5)]);
                let mut again = Vec::new();
                for _ in 0..30 {
                    w.cairn_acts(1, &mut again);
                }
                assert!(!again.contains(&Event::Message(words().reveal.clone())));
            } else if says(&words().stone) {
                seen[1] = true;
                assert_ne!(says(&words().stone_missed), says(&words().stone_hit));
            } else if says(&words().flame) {
                seen[2] = true;
                assert!(!w.item(torch).lit);
            } else {
                seen[3] = true;
                assert!(says(&words().voice));
            }
            assert_eq!(w.actors.len(), 1, "an omen is not a defender");
        }
        assert_eq!(seen, [true; 4]);
    }

    #[test]
    fn every_tier_has_its_own_company_and_the_same_one_seldom_comes_twice() {
        let mut w = crypt("#@.........#");
        w.no_wandering = false;
        w.mound_info.push(mound(1));
        let mut met = std::collections::BTreeSet::new();
        for tier in 1..=5 {
            w.mound_info[0].tier = tier;
            let who: HashSet<ActorKind> = (0..150)
                .map(|seed| {
                    let mut w = w.clone();
                    w.play_rng = Rng::new(seed);
                    assert!(w.wake_defender(1, &mut Vec::new()));
                    w.actors[1].kind
                })
                .collect();
            assert!(who.len() >= 5, "tier {tier}: {who:?}");
            assert_eq!(who.contains(&ActorKind::RatPack), tier <= 2);
            assert_eq!(who.contains(&ActorKind::CairnWalker), tier >= 2);
            met.extend(who.iter().map(|k| k.name()));
        }
        for a in &rules().answers {
            assert!(met.contains(a.who.name()), "{:?} never came", a.who);
        }
        w.mound_info[0].tier = 1;
        let share = |w: &World, who| {
            let table = w.who_answers(1);
            let all: u32 = table.iter().map(|t| t.1).sum();
            let his = table.iter().filter(|t| rules().answers[t.0].who == who);
            his.map(|t| t.1).sum::<u32>() * 100 / all
        };
        let before = share(&w, ActorKind::BoneWalker);
        w.spawn_actor(ActorKind::BoneWalker, at(9)).unwrap();
        assert!(share(&w, ActorKind::BoneWalker) * 2 < before);
    }

    #[test]
    fn the_dead_get_up_beside_the_grave_that_was_opened() {
        let mut w = crypt("#@.........#");
        w.no_wandering = false;
        let grave = w.spawn_structure(StructureKind::Coffin, at(8));
        w.structures[grave.0 as usize].state = OpenState::Open;
        w.stir_cairn(at(1), 100, &mut Vec::new());
        w.cairn_turn(9, &mut Vec::new());
        dice(&mut w, |w| {
            w.cairn_turn(1, &mut Vec::new());
            w.actors.last().unwrap().kind == ActorKind::BoneWalker
        });
        w.perform(Action::Wait);
        assert!(w.actors[1].pos.is_adjacent(at(8)) || w.actors[1].pos == at(8));
    }

    #[test]
    fn exactly_two_rolls_in_a_hundred_keep_the_starter_shade() {
        let mut w = crypt("#@....#");
        w.mound_info.push(mound(1));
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
