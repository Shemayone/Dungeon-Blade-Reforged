//! The restless dead of the moor. A field's dead actors keep their IDs
//! and count towards its total, so a kill never calls up a replacement.

use crate::field::{stage_rng, SURFACE};
use crate::road::Weather;
use crate::{ActorId, ActorKind, Dir8, GridPos, Tile, World};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    first: u32,
    maximum: u32,
    unrest_per_walker: u32,
    unrest_per_dig: u32,
    wet_weather: u32,
    outer_percent: u32,
    mouth_radius: i32,
    spacing: u32,
    spawn_distance: u32,
    trail_clearance: u32,
    wake_distance: u32,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let r: Rules =
        ron::from_str(include_str!("../../../data/bogwalkers.ron")).expect("data/bogwalkers.ron");
    assert!(r.first <= r.maximum && r.unrest_per_walker > 0);
    assert!(r.outer_percent <= 100 && r.mouth_radius > 0);
    assert!(
        r.spawn_distance > r.wake_distance && r.wake_distance > crate::light::SIGHT_RADIUS as u32
    );
    r
});

impl World {
    fn bogwalker_limit(&self, weather: Weather) -> u32 {
        let digs = self
            .completed_rival_digs()
            .saturating_mul(RULES.unrest_per_dig);
        let unrest = self
            .cairns
            .zones
            .values()
            .fold(digs, |sum, u| sum.saturating_add(u.level));
        let wet = matches!(weather, Weather::Rain | Weather::Fog);
        RULES
            .first
            .saturating_add(unrest / RULES.unrest_per_walker)
            .saturating_add(if wet { RULES.wet_weather } else { 0 })
            .min(RULES.maximum)
    }

    /// Old fields have mound positions but no saved crown.
    pub(crate) fn bogwalker_ground(&self, at: GridPos) -> bool {
        if at.level != SURFACE {
            return false;
        }
        let level = &self.levels[SURFACE];
        let center = self.crown().map_or_else(
            || GridPos::new(SURFACE, level.width / 2, level.height / 2),
            |(p, _)| p,
        );
        // By the size of the field, whatever lies round it.
        let height = self
            .setting
            .hex
            .map_or(level.height, |_| self.setting.own.3);
        at.distance(center) >= (height as u32 * RULES.outer_percent / 200)
    }

    /// At generation, on the road and after a spent action. Leave the
    /// practice field alone and keep new arrivals outside the light.
    pub(crate) fn bogwalkers_turn(&mut self) {
        if self.mound_info.is_empty() || !self.is_open_sky(self.player().pos.level) {
            return;
        }
        let Some(trail) = self.camp.trailhead else {
            return;
        };
        let limit = self.bogwalker_limit(self.weather()) as usize;
        let walkers = self
            .actors
            .iter()
            .filter(|a| a.kind == ActorKind::Bogwalker)
            .map(|a| a.mind.home);
        if walkers.clone().count() >= limit {
            return;
        }
        let mut homes: Vec<_> = walkers.collect();

        // The same layout always yields the same order of preferred
        // sites, without advancing generation or combat dice. The first
        // corpse roams the arc nearest the trail, clear of the way in.
        let mut rng = stage_rng(self.rng.clone().next_u64(), "bogwalkers");
        let player = self.player().pos;
        let mut sites = Vec::new();
        for &(mouth, _) in &self.mounds {
            let r = RULES.mouth_radius;
            let at = mouth.offset(rng.range(-r, r), rng.range(-r, r));
            if !self.bogwalker_ground(at)
                || at.distance(trail) < RULES.spawn_distance
                || (player.level == SURFACE && player.distance(at) < RULES.spawn_distance)
                || self.is_visible(at)
                || !self.levels[SURFACE]
                    .cell(at.x, at.y)
                    .is_some_and(|c| matches!(c.tile, Tile::Grass { .. }) && !c.has_entities())
            {
                continue;
            }
            sites.push((rng.next_u64(), at));
        }
        sites.sort_unstable_by_key(|&(order, _)| order);
        if homes.is_empty() {
            if let Some((i, _)) = sites
                .iter()
                .enumerate()
                .min_by_key(|(_, (_, at))| at.distance(trail))
            {
                sites.swap(0, i);
            }
        }
        for (_, at) in sites {
            if homes.iter().any(|home| home.distance(at) < RULES.spacing) {
                continue;
            }
            if let Some(id) = self.spawn_actor(ActorKind::Bogwalker, at) {
                self.actor_mut(id).parked = true;
                homes.push(at);
                if homes.len() == limit {
                    break;
                }
            }
        }
    }

    pub(crate) fn bogwalker_nearby(&self, at: GridPos) -> bool {
        let p = self.player().pos;
        p.level == at.level && p.distance(at) <= RULES.wake_distance
    }

    /// Choose a direction from this corpse's own clock. A stone or the
    /// trail in its way makes it pause. Distant walkers take coarse steps.
    pub(crate) fn bogwalker_step(&self, id: ActorId) -> Option<GridPos> {
        let seed = self.rng.clone().next_u64() ^ (u64::from(id.0) << 32) ^ self.time;
        let mut rng = stage_rng(seed, "bogwalker steps");
        let (dx, dy) = rng.choose(&Dir8::ALL).delta();
        let to = self.actor(id).pos.offset(dx, dy);
        (self.bogwalker_ground(to)
            && self
                .camp
                .trailhead
                .is_none_or(|p| p.distance(to) >= RULES.trail_clearance)
            && self.creature_can_enter(to))
        .then_some(to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::State;
    use crate::field::{self, FieldParams, CRYPTS};
    use crate::schedule::TURN;
    use crate::{Action, Background, Event};

    fn game(seed: u64) -> World {
        let params = FieldParams {
            profile: "cairn_scatter".into(),
            ..Default::default()
        };
        let b = Background::Warrior;
        World::new_game_in(seed, "Ansa", b.character(), Some(b), &params, &mut |_| {})
    }

    fn walkers(w: &World) -> Vec<ActorId> {
        w.actors()
            .filter(|(_, a)| a.kind == ActorKind::Bogwalker)
            .map(|(id, _)| id)
            .collect()
    }

    #[test]
    fn the_outer_mounds_have_walkers_but_the_trail_and_practice_game_are_clear() {
        for seed in [2, 7, 23] {
            let w = game(seed);
            let ids = walkers(&w);
            assert_eq!(ids.len(), RULES.first as usize);
            for id in ids {
                let at = w.actor(id).pos;
                assert!(w.bogwalker_ground(at) && !w.is_visible(at));
                assert!(at.distance(w.player().pos) >= RULES.spawn_distance);
                assert!(w.mounds().iter().any(|(p, _)| {
                    (at.x - p.x).abs() <= RULES.mouth_radius
                        && (at.y - p.y).abs() <= RULES.mouth_radius
                }));
                assert!(!w.may_climb_to(id, CRYPTS));
            }
        }
        let mut w = World::new_practice(7, "Ansa", Background::Warrior.character(), None);
        w.perform(Action::Wait);
        assert!(walkers(&w).is_empty());
    }

    #[test]
    fn old_fields_raise_their_walkers_once_off_screen_without_changing_the_dice() {
        for release in ["v0.8", "v0.8.0"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/saves")
                .join(release);
            let mut w = crate::save::load(&path).unwrap();
            assert!(w.crown().is_none() && walkers(&w).is_empty());
            let mut again = w.clone();
            let rng = (w.rng.clone(), w.play_rng.clone());
            w.bogwalkers_turn();
            again.bogwalkers_turn();
            assert_eq!(w, again);
            assert_eq!((&w.rng, &w.play_rng), (&rng.0, &rng.1));
            let ids = walkers(&w);
            assert_eq!(ids.len(), RULES.first as usize);
            w.actor_mut(ids[0]).alive = false;
            w.bogwalkers_turn();
            assert_eq!(walkers(&w), ids);
            assert!(!w.actor(ids[0]).alive);
        }
    }

    #[test]
    fn more_dead_rise_out_of_sight_after_disturbance_rival_digs_and_wet_weather() {
        let mut w = game(7);
        let first = walkers(&w);
        w.player_mut().pos = field::free_beside(&w, w.actor(first[0]).pos).unwrap();
        w.refresh_sight();
        w.cairns.zones.entry(1).or_default().level = RULES.unrest_per_walker / 2;
        w.cairns.zones.entry(2).or_default().level = RULES.unrest_per_walker.div_ceil(2);
        w.bogwalkers_turn();
        assert_eq!(walkers(&w).len(), first.len() + 1);
        let r = w.new_rival().unwrap();
        w.rivals[r].opened = RULES.unrest_per_walker.div_ceil(RULES.unrest_per_dig);
        w.bogwalkers_turn();
        let dry = walkers(&w).len();
        assert_eq!(dry, first.len() + 2);
        for weather in [Weather::Rain, Weather::Fog] {
            let day = (1..200).find(|day| w.weather_on(*day) == weather).unwrap();
            w.time = day * (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS) * TURN;
            w.bogwalkers_turn();
            assert_eq!(walkers(&w).len(), dry + RULES.wet_weather as usize);
        }
        for id in walkers(&w).into_iter().skip(first.len()) {
            let at = w.actor(id).pos;
            assert!(!w.is_visible(at) && w.bogwalker_ground(at));
            assert!(w.player().pos.distance(at) >= RULES.spawn_distance);
        }
        w.rivals[r].opened = 100;
        assert_eq!(w.bogwalker_limit(Weather::Rain), RULES.maximum);
        w.bogwalkers_turn();
        assert!(walkers(&w).len() <= RULES.maximum as usize);
    }

    #[test]
    fn an_idle_walker_strays_then_attacks_at_close_quarters() {
        let mut w = game(2);
        let id = walkers(&w)[0];
        let mut moved = false;
        let mut events = Vec::new();
        for _ in 0..30 {
            let was = w.actor(id).pos;
            w.creature_turn(id, &mut events);
            w.time += TURN;
            let at = w.actor(id).pos;
            assert!(w.bogwalker_ground(at) && was.distance(at) <= 1);
            moved |= at != was;
        }
        assert!(moved);
        assert_eq!(w.actor(id).mind.state, State::Idle);
        let at = w.actor(id).pos;
        w.player_mut().pos = field::free_beside(&w, at).unwrap();
        w.refresh_sight();
        w.refresh_zone();
        assert!(!w.actor(id).parked);
        w.quiet = false;
        w.creature_turn(id, &mut events);
        assert_eq!(w.actor(id).mind.state, State::Hunting);
        w.creature_turn(id, &mut events);
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Strike(s) if s.attacker.id == id)));
        assert!(w
            .step_toward(id, w.crown().unwrap().0, &mut events)
            .is_none());
    }
}
