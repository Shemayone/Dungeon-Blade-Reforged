//! The spread (part 13d): from the day the second act begins, the dead
//! of every maze field wake a district at a time.
//!
//! - Every `spread_days` days of the second act, one quiet district of a
//!   field wakes while that field's hand of the lich stands: first one
//!   joined to the hand's own or to one already awake, else any. Its shut
//!   tombs turn restless, and a few of its dead get up at once.
//! - A field nobody is in catches up on what it missed when the looter
//!   comes back to it. Which district wakes on which round is settled by
//!   the field's seed and the round alone, so the same days give the same
//!   field whether the looter was there or not.
//! - A hand that is down stops it in its field: the rounds go by and
//!   nothing wakes. Destroyed for good, it stays stopped.
//! - The hands still standing in the region are the ones that come to
//!   the last fight (13e).

use serde::{Deserialize, Serialize};

use crate::actor::ActorKind;
use crate::entity::{OpenState, StructureId};
use crate::geom::GridPos;
use crate::hand::HandKind;
use crate::loot::Lying;
use crate::maze::MAZE;
use crate::rng::Rng;
use crate::story::{rules, words};
use crate::world::{Event, World};

/// How near the looter the waking dead will not get up.
const NOT_BESIDE: u32 = 8;

/// How far the spread has come in one field.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Spread {
    /// The rounds of the spread this field has had, woken or not.
    pub rounds: u32,
    /// The districts that have woken, in the order they did.
    pub restless: Vec<u8>,
}

impl World {
    pub fn spread(&self) -> &Spread {
        &self.spread
    }

    /// The rounds of the spread due by today: none before the second act.
    pub(crate) fn spread_due(&self) -> u32 {
        if !self.tells_story() {
            return 0;
        }
        let Some(from) = self.story.act_two_day else {
            return 0;
        };
        (self.today() as u32).saturating_sub(from) / rules().spread_days.max(1)
    }

    /// The seed the field's rounds are drawn from.
    fn spread_seed(&self) -> u64 {
        self.region.as_ref().map_or(0, |r| r.slots[r.here].seed) ^ 0x005E_ED0F_DEAD
    }

    /// After every action: the rounds whose day has come.
    pub(crate) fn spread_settle(&mut self, events: &mut Vec<Event>) {
        if self.spread.rounds >= self.spread_due() {
            return;
        }
        for (name, mound) in self.advance_spread_told() {
            let line = if mound {
                &words().after.mound_woke
            } else {
                &words().spread.woke
            };
            events.push(Event::Message(
                line.replace("{district}", &name).replace("{mound}", &name),
            ));
        }
    }

    /// Brings the field up to the rounds due by today, and gives the
    /// names of the districts that woke.
    pub(crate) fn advance_spread(&mut self) -> Vec<String> {
        self.advance_spread_told()
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    }

    /// Whether a round of the spread falls after the new serpent's
    /// ending, when it goes on in every field, hand or none.
    fn serpent_round(&self, round: u32) -> bool {
        if !self.after_is(crate::after::After::NewSerpent) {
            return false;
        }
        let (Some(from), Some(ended)) = (self.story.act_two_day, self.story.ended_day) else {
            return false;
        };
        from + round * rules().spread_days.max(1) >= ended
    }

    /// The rounds due, and what woke: by name, and whether a mound's
    /// crypt rather than a district of the maze.
    fn advance_spread_told(&mut self) -> Vec<(String, bool)> {
        let due = self.spread_due();
        let mut woke = Vec::new();
        while self.spread.rounds < due {
            self.spread.rounds += 1;
            let round = self.spread.rounds;
            let serpent = self.serpent_round(round);
            let stands = self.hands.first().is_some_and(|h| h.stands());
            if !stands && !serpent {
                continue;
            }
            if !self.districts.is_empty() {
                if let Some(d) = self.wake_district(round) {
                    woke.push((self.districts[d as usize].name.clone(), false));
                }
            } else if serpent {
                if let Some(m) = self.wake_mound(round) {
                    woke.push((self.mound_place(m), true));
                }
            }
        }
        woke
    }

    /// One round of the new serpent's spread in a field with no maze: the
    /// crypt of a mound whose dead still lie quiet wakes.
    fn wake_mound(&mut self, round: u32) -> Option<usize> {
        let mut rng =
            Rng::new(self.spread_seed() ^ (round as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93));
        let quiet = |w: &World, m: usize| -> Vec<StructureId> {
            let zone = w.zone_at(w.mounds[m].0);
            w.structures()
                .filter(|(_, s)| {
                    !s.gone
                        && s.pos.level == crate::field::CRYPTS
                        && s.state == OpenState::Closed
                        && s.burial
                            .is_some_and(|b| matches!(b.lying, None | Some(Lying::Quiet)))
                        && zone != 0
                        && w.zone_at(s.pos) == zone
                })
                .map(|(id, _)| id)
                .collect()
        };
        let mounds: Vec<usize> = (0..self.mounds.len())
            .filter(|m| !self.in_sealed_mound(self.mounds[*m].0))
            .filter(|m| !quiet(self, *m).is_empty())
            .collect();
        if mounds.is_empty() {
            return None;
        }
        let m = mounds[rng.range(0, mounds.len() as i32 - 1) as usize];
        let tombs = quiet(self, m);
        for id in &tombs {
            if let Some(b) = self.structures[id.0 as usize].burial.as_mut() {
                b.lying = Some(Lying::Restless);
            }
        }
        self.raise_from(&tombs, &mut rng);
        Some(m)
    }

    /// One round of the spread: a quiet district wakes.
    fn wake_district(&mut self, round: u32) -> Option<u8> {
        let mut rng =
            Rng::new(self.spread_seed() ^ (round as u64).wrapping_mul(0xA24B_AED4_963E_E407));
        let hand = self.hands.first()?.district;
        let quiet: Vec<u8> = (0..self.districts.len() as u8)
            .filter(|d| *d != hand && !self.spread.restless.contains(d))
            .collect();
        let awake: Vec<u8> = std::iter::once(hand)
            .chain(self.spread.restless.iter().copied())
            .collect();
        let joined: Vec<u8> = quiet
            .iter()
            .copied()
            .filter(|d| {
                awake.iter().any(|a| {
                    self.districts[*a as usize].links.contains(d)
                        || self.districts[*d as usize].links.contains(a)
                })
            })
            .collect();
        let pool = if joined.is_empty() { &quiet } else { &joined };
        if pool.is_empty() {
            return None;
        }
        let d = pool[rng.range(0, pool.len() as i32 - 1) as usize];
        self.spread.restless.push(d);

        // Its shut tombs turn restless.
        let tombs: Vec<StructureId> = self
            .structures()
            .filter(|(_, s)| {
                !s.gone
                    && s.pos.level == MAZE
                    && s.state == OpenState::Closed
                    && s.burial.is_some()
                    && self.district_of(s.pos) == Some(d)
            })
            .map(|(id, _)| id)
            .collect();
        for id in &tombs {
            if let Some(b) = self.structures[id.0 as usize].burial.as_mut() {
                if matches!(b.lying, None | Some(Lying::Quiet)) {
                    b.lying = Some(Lying::Restless);
                }
            }
        }

        // And some of its dead get up at once, away from the looter.
        self.raise_from(&tombs, &mut rng);
        Some(d)
    }

    /// Some of the dead of the tombs that woke get up at once, away from
    /// the looter.
    fn raise_from(&mut self, tombs: &[StructureId], rng: &mut Rng) {
        let player = self.player().pos;
        let mut beside: Vec<GridPos> = tombs
            .iter()
            .map(|id| self.structure(*id).pos)
            .filter(|p| p.level != player.level || p.distance(player) > NOT_BESIDE)
            .collect();
        let mut risen = 0;
        while risen < rules().spread_risen && !beside.is_empty() {
            let at = beside.remove(rng.range(0, beside.len() as i32 - 1) as usize);
            let kind = if rng.percent(60) {
                ActorKind::BoneWalker
            } else {
                ActorKind::Shambler
            };
            if let Some(post) = crate::field::free_beside(self, at) {
                if let Some(id) = self.spawn_actor(kind, post) {
                    self.another_of_the_dead(id);
                    risen += 1;
                }
            }
        }
    }

    /// The district of the maze a tile lies in.
    fn district_of(&self, pos: GridPos) -> Option<u8> {
        if pos.level != MAZE {
            return None;
        }
        (self.zone_at(pos) as usize)
            .checked_sub(1)
            .filter(|d| *d < self.districts.len())
            .map(|d| d as u8)
    }

    /// Whether a district of this field has woken in the spread.
    pub fn district_restless(&self, d: u8) -> bool {
        self.spread.restless.contains(&d)
    }

    /// What the signpost has to say of a field the looter comes back to.
    pub(crate) fn spread_heard_away(&self, woke: &[String]) -> Option<String> {
        if woke.is_empty() {
            return None;
        }
        let field = self
            .region
            .as_ref()
            .map_or_else(|| "the field".to_string(), |r| r.current().name.clone());
        let districts = match woke {
            [one] => one.clone(),
            [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
            [] => unreachable!(),
        };
        Some(
            words()
                .spread
                .away
                .replace("{field}", &field)
                .replace("{districts}", &districts),
        )
    }

    /// A hand falls in the second act: the spread stops while it lies.
    pub(crate) fn spread_stops(&self, hand: HandKind, events: &mut Vec<Event>) {
        if self.tells_story() && self.story.act_two_day.is_some() {
            events.push(Event::Message(
                words().spread.stopped.replace("{hand}", hand.title()),
            ));
        }
    }

    /// The hands of the lich that will come to the last fight: those of
    /// every field of the region that has one, or that is not yet made and
    /// may, which are not destroyed for good. By field, with which hand.
    pub fn hands_for_the_end(&self) -> Vec<(u16, HandKind)> {
        let Some(region) = self.region.as_ref() else {
            return Vec::new();
        };
        region
            .maze_slots()
            .into_iter()
            .filter(|s| region.slots[*s].made_hand != Some(false))
            .filter(|s| !self.story.hands_down.iter().any(|(f, _)| *f as usize == *s))
            .filter_map(|s| region.hand_kind(s).map(|k| (s as u16, k)))
            .collect()
    }

    /// The spread in words, for the test scripts.
    pub fn spread_line(&self) -> String {
        let names: Vec<&str> = self
            .spread
            .restless
            .iter()
            .filter_map(|d| self.districts.get(*d as usize).map(|d| d.name.as_str()))
            .collect();
        let end: Vec<String> = self
            .hands_for_the_end()
            .iter()
            .map(|(s, k)| format!("{s}:{}", k.title().trim_start_matches("the ")))
            .collect();
        format!(
            "due {} rounds {} restless {} [{}] end [{}]",
            self.spread_due(),
            self.spread.rounds,
            self.spread.restless.len(),
            names.join(", "),
            end.join(" ")
        )
    }

    /// Moves the clock on to a day of the second act, for the test
    /// scripts: the act begins today if it has not yet.
    pub fn qa_spread_days(&mut self, days: u32) -> Vec<Event> {
        let mut events = Vec::new();
        if self.story.act_two_day.is_none() {
            self.story.act = self.story.act.max(2);
            self.story.act_two_day = Some(self.today() as u32);
        }
        let day = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;
        self.time += days as u64 * day * crate::schedule::TURN;
        let now = self.time;
        for a in self.actors.iter_mut() {
            a.next_time = a.next_time.max(now);
        }
        self.spread_settle(&mut events);
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::FieldParams;
    use crate::region::Region;

    /// A far field of a region, in the second act from day 0.
    fn far(seed: u64) -> World {
        let params = FieldParams {
            profile: "maze_field".to_string(),
            ring: "far".to_string(),
            tombs_taken: vec!["tithe_gate".to_string()],
            hand: None,
            ..Default::default()
        };
        let mut w = crate::field::roll(seed, &params);
        w.no_wandering = true;
        w.region = Some(Region::new(seed));
        w.story.act = 2;
        w.story.act_two_day = Some(0);
        w
    }

    fn practice() -> World {
        let bg = crate::background::Background::Thief;
        World::new_practice(4, "Tess", bg.character(), Some(bg))
    }

    fn set_day(w: &mut World, day: u32) {
        w.time = day as u64
            * (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS)
            * crate::schedule::TURN;
    }

    fn restless_tombs(w: &World) -> Vec<StructureId> {
        w.structures()
            .filter(|(_, s)| s.burial.is_some_and(|b| b.lying == Some(Lying::Restless)))
            .map(|(id, _)| id)
            .collect()
    }

    #[test]
    fn the_spread_goes_the_same_way_with_the_looter_there_or_away() {
        let start = far(3);
        assert!(!start.hands.is_empty(), "a far field has its hand");
        // There: the days pass one by one, and each round is taken in turn.
        let mut there = start.clone();
        let mut told = Vec::new();
        for day in 0..=16 {
            set_day(&mut there, day);
            there.spread_settle(&mut told);
        }
        // Away: sixteen days pass at once.
        let mut away = start.clone();
        set_day(&mut away, 16);
        let woke = away.advance_spread();
        assert_eq!(
            there.spread.rounds,
            3,
            "five days a round: {}",
            there.spread_line()
        );
        assert_eq!(there.spread, away.spread);
        assert_eq!(woke.len(), 3);
        assert_eq!(told.len(), 3, "each district woken is told");
        assert_eq!(restless_tombs(&there), restless_tombs(&away));
        let kinds = |w: &World| -> Vec<(ActorKind, GridPos)> {
            w.actors().map(|(_, a)| (a.kind, a.pos)).collect()
        };
        assert_eq!(kinds(&there), kinds(&away), "the same dead get up");
        assert!(there.actors().count() > start.actors().count());
        // The first to wake is joined to the hand's own district.
        let hand = start.hands[0].district;
        let first = there.spread.restless[0];
        assert!(
            start.districts[hand as usize].links.contains(&first)
                || start.districts[first as usize].links.contains(&hand)
        );
        // Its shut tombs are restless now.
        assert!(!restless_tombs(&there).is_empty());
        // And there is nothing to say of a field with nothing new.
        assert!(there.spread_heard_away(&[]).is_none());
        let said = there.spread_heard_away(&woke).unwrap();
        assert!(said.contains(&woke[0]), "{said}");
    }

    #[test]
    fn nothing_spreads_before_the_second_act_or_while_the_hand_is_down() {
        let mut w = far(3);
        w.story.act_two_day = None;
        set_day(&mut w, 30);
        assert!(w.advance_spread().is_empty());
        assert_eq!(w.spread.rounds, 0);

        let mut w = far(3);
        let hand = w.hands[0].actor;
        set_day(&mut w, 5);
        assert_eq!(w.advance_spread().len(), 1);
        let mut events = Vec::new();
        w.hand_falls(hand, &mut events);
        w.actors[hand.0 as usize].alive = false;
        let said = events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" ");
        assert!(said.contains("goes still"), "{said}");
        set_day(&mut w, 25);
        assert!(
            w.advance_spread().is_empty(),
            "a hand that is down stops it"
        );
        assert_eq!(w.spread.rounds, 5, "the rounds go by all the same");
        assert_eq!(w.spread.restless.len(), 1);
    }

    #[test]
    fn after_the_new_serpent_it_spreads_with_the_hand_down() {
        let mut w = far(3);
        let hand = w.hands[0].actor;
        let mut events = Vec::new();
        w.hand_falls(hand, &mut events);
        w.actors[hand.0 as usize].alive = false;
        set_day(&mut w, 10);
        assert!(w.advance_spread().is_empty(), "the hand is down");
        // The ending comes on day 10: from then on the hand does not matter.
        w.story.ending = Some("lost_aided".into());
        w.story.ended_day = Some(10);
        set_day(&mut w, 20);
        assert_eq!(w.advance_spread().len(), 2, "rounds of days 15 and 20");
        // Only the new serpent's ending does it.
        let mut w = far(3);
        let hand = w.hands[0].actor;
        w.hand_falls(hand, &mut events);
        w.actors[hand.0 as usize].alive = false;
        w.story.ending = Some("lost_opposed".into());
        w.story.ended_day = Some(0);
        set_day(&mut w, 20);
        assert!(w.advance_spread().is_empty());
    }

    #[test]
    fn after_the_new_serpent_the_mound_crypts_wake_too() {
        let params = FieldParams {
            profile: "barrow_field".to_string(),
            ring: "near".to_string(),
            tombs_taken: Vec::new(),
            hand: None,
            ..Default::default()
        };
        let start = {
            let mut w = crate::field::roll(6, &params);
            w.no_wandering = true;
            w.region = Some(Region::new(6));
            w.story.act = 3;
            w.story.act_two_day = Some(0);
            w
        };
        // No maze and no hand: nothing, until the new serpent.
        let mut w = start.clone();
        set_day(&mut w, 10);
        assert!(w.advance_spread().is_empty());
        let mut w = start.clone();
        w.story.ending = Some("lost_aided".into());
        w.story.ended_day = Some(0);
        let before = restless_tombs(&w).len();
        let mut told = Vec::new();
        for day in 0..=10 {
            set_day(&mut w, day);
            w.spread_settle(&mut told);
        }
        assert_eq!(told.len(), 2, "two rounds, a mound each");
        let said = format!("{told:?}");
        assert!(said.contains("stopped sleeping"), "{said}");
        assert!(restless_tombs(&w).len() > before);
        // Away, the same days give the same field.
        let mut away = start.clone();
        away.story.ending = Some("lost_aided".into());
        away.story.ended_day = Some(0);
        set_day(&mut away, 10);
        assert_eq!(away.advance_spread().len(), 2);
        assert_eq!(restless_tombs(&w), restless_tombs(&away));
    }

    #[test]
    fn a_field_without_a_story_or_a_maze_has_no_spread() {
        let mut w = practice();
        w.story.act_two_day = Some(0);
        set_day(&mut w, 20);
        assert_eq!(w.spread_due(), 0, "the practice field tells no story");
        assert!(w.advance_spread().is_empty());
    }

    #[test]
    fn each_maze_field_of_the_region_has_another_hand() {
        let r = Region::new(9);
        let slots = r.maze_slots();
        assert_eq!(slots.len(), 3, "{slots:?}");
        let mut kinds: Vec<HandKind> = slots.iter().filter_map(|s| r.hand_kind(*s)).collect();
        assert_eq!(kinds.len(), 3);
        kinds.sort_by_key(|k| *k as u8);
        kinds.dedup();
        assert_eq!(kinds.len(), 3, "the three are each met once");
        assert_eq!(r.hand_kind(0), None, "a cairn field has no hand");
        assert_eq!(r.params(slots[0]).hand, r.hand_kind(slots[0]));
        // The kind settled for a field is the one made in it.
        for kind in HandKind::ALL {
            let params = FieldParams {
                profile: "maze_field".to_string(),
                ring: "far".to_string(),
                tombs_taken: vec!["tithe_gate".to_string()],
                hand: Some(kind),
                ..Default::default()
            };
            let w = crate::field::roll(3, &params);
            assert_eq!(w.hands[0].kind, kind);
        }
    }

    #[test]
    fn the_hands_still_standing_are_the_ones_that_come_to_the_end() {
        let mut w = practice();
        w.region = Some(Region::new(9));
        let slots = w.region.as_ref().unwrap().maze_slots();
        assert_eq!(w.hands_for_the_end().len(), 3, "none destroyed yet");
        // One is destroyed for good, and one field turned out to have none.
        w.story.hands_down.push((slots[0] as u16, 0));
        w.region.as_mut().unwrap().slots[slots[1]].made_hand = Some(false);
        let end = w.hands_for_the_end();
        assert_eq!(end.len(), 1, "{end:?}");
        assert_eq!(end[0].0 as usize, slots[2]);
        assert_eq!(
            Some(end[0].1),
            w.region.as_ref().unwrap().hand_kind(slots[2])
        );
        assert!(w.spread_line().contains("end ["), "{}", w.spread_line());
    }
}
