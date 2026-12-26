//! The world after the ending (13f).
//!
//! The game goes on after the ending screen, and each ending leaves the
//! barrow country changed (`data/story.ron` `after` has the numbers):
//!
//! - The quiet moor (rescued, opposed): half the wandering chance under
//!   the ground, prices at the camp a tenth lower, and the keepers stay,
//!   selling from their tent.
//! - The last of the line (lost, opposed): the camp is a town, with the
//!   town's traders, and twice the rival gangs come to it.
//! - Two queens (rescued, aided): the marks bring no surcharge, and her
//!   blood-bound walk the near fields and leave the looter be.
//! - The new serpent (lost, aided): the spread goes on in every field,
//!   hand or none, mazes and mound crypts alike, and the fields beyond the
//!   far ring lie one tier deeper.
//!
//! In every ending the keepers who do not stay strike their tent, and the
//! old diggers sell the way to fields beyond the far ring, made as the
//! others are, one after another for as long as the looter buys them.

use serde::Deserialize;

use crate::actor::{ActorId, ActorKind};
use crate::ai::{Mind, State};
use crate::camp::Trader;
use crate::entity::StructureKind;
use crate::geom::GridPos;
use crate::story::{rules, words};
use crate::world::{Event, World};

/// Which world comes after.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum After {
    QuietMoor,
    LastOfTheLine,
    TwoQueens,
    NewSerpent,
}

impl After {
    pub const ALL: [After; 4] = [
        After::QuietMoor,
        After::LastOfTheLine,
        After::TwoQueens,
        After::NewSerpent,
    ];

    /// The ending's row id in `data/text/lore.ron`.
    pub fn id(self) -> &'static str {
        match self {
            After::QuietMoor => "rescued_opposed",
            After::LastOfTheLine => "lost_opposed",
            After::TwoQueens => "rescued_aided",
            After::NewSerpent => "lost_aided",
        }
    }

    pub fn of(id: &str) -> Option<After> {
        After::ALL.into_iter().find(|a| a.id() == id)
    }

    /// A short key, for the test scripts and the pictures.
    pub fn key(self) -> &'static str {
        match self {
            After::QuietMoor => "quiet_moor",
            After::LastOfTheLine => "last_of_the_line",
            After::TwoQueens => "two_queens",
            After::NewSerpent => "new_serpent",
        }
    }
}

/// The numbers of the world after, in `data/story.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AfterRules {
    /// The quiet moor: the wandering chance, in percent of what it was.
    pub quiet_wander: u32,
    /// The quiet moor: prices at the camp, in percent of what they were.
    pub quiet_prices: u32,
    /// The last of the line: how many times the rival gangs.
    pub gangs: u32,
    /// Two queens: how many of her blood-bound walk a near field.
    pub patrol: u32,
    /// How far from the looter a walker of the patrol comes in.
    pub patrol_away: u32,
}

/// What is said of the world after, in `data/text/story.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AfterText {
    /// The ending screen's last paragraph, by ending id.
    pub world: std::collections::BTreeMap<String, String>,
    /// The keepers go, in the endings they do not stay for.
    pub keepers_go: String,
    /// A mound's crypt wakes in the spread of the new serpent: {mound}.
    pub mound_woke: String,
    /// What the old diggers say of the way beyond the far ring.
    pub beyond_note: String,
    /// They sell it: {silver}, {name}, {kind}.
    pub beyond_sold: String,
}

impl AfterText {
    pub(crate) fn fill(&mut self) {
        let fix = |s: &mut String| *s = crate::wyrm::sentence(&crate::text::fill(s));
        self.world.values_mut().for_each(fix);
        fix(&mut self.keepers_go);
        fix(&mut self.mound_woke);
        fix(&mut self.beyond_note);
        fix(&mut self.beyond_sold);
    }
}

impl World {
    /// The world after the ending, once there has been one.
    pub fn after(&self) -> Option<After> {
        self.story.ending.as_deref().and_then(After::of)
    }

    pub(crate) fn after_is(&self, a: After) -> bool {
        self.after() == Some(a)
    }

    /// The ending has come: the camp changes at once.
    pub(crate) fn after_begins(&mut self, events: &mut Vec<Event>) {
        if self.after().is_none() {
            return;
        }
        if self.strike_keepers_tent() {
            events.push(Event::Message(words().after.keepers_go.clone()));
        }
        // A town stands its palisade.
        self.raise_palisade();
        self.walk_her_patrol();
    }

    /// The looter comes into a field after the ending.
    pub(crate) fn after_arrives(&mut self) {
        if self.after().is_none() {
            return;
        }
        self.strike_keepers_tent();
        self.walk_her_patrol();
    }

    /// The keepers stay only for the quiet moor, and for nobody who
    /// fought two of them.
    pub(crate) fn keepers_stay(&self) -> bool {
        !self.keepers_fought() && self.after().is_none_or(|a| a == After::QuietMoor)
    }

    /// Takes the grey tent down, if it stands and the keepers do not
    /// stay. Whether it came down.
    pub(crate) fn strike_keepers_tent(&mut self) -> bool {
        if self.keepers_stay() {
            return false;
        }
        let Some(level) = self.camp.level else {
            return false;
        };
        let tent = self.structures().find_map(|(id, s)| {
            (s.kind == StructureKind::Building(crate::camp::Building::GreyTent)
                && !s.gone
                && s.pos.level == level)
                .then_some(id)
        });
        let Some(tent) = tent else {
            return false;
        };
        let mut gone = vec![tent];
        for (id, s) in self.structures() {
            if s.gone || s.pos.level != level {
                continue;
            }
            let part = s.kind == StructureKind::BuildingPart
                && crate::camp::keepers_tile(s.pos.x, s.pos.y);
            if part || s.kind == StructureKind::CampFolk(Trader::Keepers) {
                gone.push(id);
            }
        }
        for id in gone {
            self.structures[id.0 as usize].gone = true;
        }
        true
    }

    /// Two queens: her blood-bound walk a near field's moor, as many as
    /// the rules say, and leave the looter be.
    fn walk_her_patrol(&mut self) {
        if !self.after_is(After::TwoQueens) {
            return;
        }
        let near = self.region.as_ref().is_some_and(|r| r.current().ring == 0);
        if !near {
            return;
        }
        let d = &rules().after;
        let walking = self
            .actors()
            .filter(|(_, a)| {
                a.alive && a.kind == ActorKind::BloodBound && a.pos.level == crate::field::SURFACE
            })
            .count() as u32;
        let player = self.player().pos;
        let (w, h) = {
            let l = &self.levels[crate::field::SURFACE];
            (l.width, l.height)
        };
        let mut wanted = d.patrol.saturating_sub(walking);
        let mut tries = 0;
        while wanted > 0 && tries < 400 {
            tries += 1;
            let at = GridPos::new(
                crate::field::SURFACE,
                self.play_rng.range(1, w - 2),
                self.play_rng.range(1, h - 2),
            );
            let clear = self.is_passable(at)
                && self.creature_can_enter(at)
                && (player.level != at.level || player.distance(at) > d.patrol_away)
                && self.camp.level != Some(at.level);
            if !clear {
                continue;
            }
            if let Some(id) = self.spawn_actor(ActorKind::BloodBound, at) {
                self.actors[id.0 as usize].mind = Mind::new(State::Patrolling, at);
                wanted -= 1;
            }
        }
    }

    /// Two queens: one of her blood-bound leaves the looter be, until it
    /// is struck.
    pub(crate) fn her_patrol_ignores(&self, id: ActorId) -> bool {
        let a = self.actor(id);
        self.after_is(After::TwoQueens)
            && a.kind == ActorKind::BloodBound
            && a.hits_taken == 0
            && a.mind.state != State::Hunting
    }

    /// For the test scripts: the world after one of the endings, as if it
    /// had just been reached ("quiet_moor", "last_of_the_line",
    /// "two_queens", "new_serpent"); "learn" learns the way to every field
    /// of the region; "keepers" brings the keepers to camp; "rich" puts a
    /// thousand silver in the purse; "meet" stands the looter a few paces
    /// from one of her patrol.
    pub fn qa_after(&mut self, key: &str) -> Option<Vec<Event>> {
        match key {
            "keepers" => {
                if !self.story.has("counter_offer") {
                    self.story.fired.push("counter_offer".into());
                }
                self.pitch_keepers_tent();
                return Some(Vec::new());
            }
            "rich" => {
                let mut events = Vec::new();
                self.earn(10_000, &mut events);
                return Some(events);
            }
            "learn" => {
                while self.learn_next_field().is_some() {}
                return Some(Vec::new());
            }
            "meet" => {
                let walker = self
                    .actors()
                    .find(|(id, a)| {
                        a.alive
                            && a.pos.level == crate::field::SURFACE
                            && self.her_patrol_ignores(*id)
                    })
                    .map(|(_, a)| a.pos)?;
                let spot = (3..7)
                    .flat_map(|d| [(d, 0), (-d, 0), (0, d), (0, -d)])
                    .find_map(|(dx, dy)| {
                        let p = walker.offset(dx, dy);
                        (self.is_passable(p) && self.actor_at(p).is_none()).then_some(p)
                    })?;
                self.player_mut().pos = spot;
                self.refresh_sight();
                return Some(Vec::new());
            }
            _ => {}
        }
        let a = After::ALL.into_iter().find(|a| a.key() == key)?;
        let mut events = Vec::new();
        self.story.act = 3;
        if self.story.act_two_day.is_none() {
            self.story.act_two_day = Some(self.today() as u32);
        }
        self.story.ending = Some(a.id().to_string());
        self.story.ended_day = Some(self.today() as u32);
        self.audience_over();
        self.after_begins(&mut events);
        Some(events)
    }

    /// The world after, for the test scripts.
    pub fn after_line(&self) -> String {
        let sword = crate::data::data()
            .camp
            .stock
            .iter()
            .position(|r| r.item == crate::entity::ItemKind::Sword)
            .and_then(|r| self.buy_price(r))
            .unwrap_or(0);
        let patrol = self
            .actors()
            .filter(|(id, a)| {
                a.alive && a.kind == ActorKind::BloodBound && self.her_patrol_ignores(*id)
            })
            .count();
        let tent = self
            .structures()
            .any(|(_, s)| !s.gone && s.kind == StructureKind::CampFolk(Trader::Keepers));
        let word = self
            .field_word()
            .map_or("-".to_string(), |(n, p)| format!("{n}:{}", p / 10));
        let fields = self.region.as_ref().map_or(0, |r| r.slots.len());
        format!(
            "after {} wander {} sword {} stage {} surcharge {} keepers {} patrol {} spread {} word {} fields {}",
            self.after().map_or("none", |a| a.key()),
            self.wandering_chance(1),
            sword / 10,
            self.camp_stage().name(),
            self.mark_surcharge(),
            tent,
            patrol,
            self.spread_due(),
            word,
            fields,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::Region;

    fn storied() -> World {
        let bg = crate::background::Background::Thief;
        let mut w = World::new_practice(5, "Tess", bg.character(), Some(bg));
        w.region = Some(Region::new(5));
        w.no_wandering = true;
        w
    }

    #[test]
    fn the_words_and_numbers_load() {
        let t = &words().after;
        for a in After::ALL {
            let line = t.world.get(a.id()).unwrap_or_else(|| panic!("{}", a.id()));
            assert!(!line.contains('['), "{line}");
            assert_eq!(After::of(a.id()), Some(a));
        }
        let d = &rules().after;
        assert_eq!((d.quiet_wander, d.quiet_prices, d.gangs), (50, 90, 2));
        assert!(d.patrol > 0);
    }

    #[test]
    fn the_quiet_moor_is_quieter_and_cheaper_and_keeps_its_keepers() {
        let mut w = storied();
        w.qa_story("camp");
        let sword = crate::data::data()
            .camp
            .stock
            .iter()
            .position(|r| r.item == crate::entity::ItemKind::Sword)
            .unwrap();
        let (chance, price) = (w.wandering_chance(1), w.buy_price(sword).unwrap());
        w.story.fired.push("counter_offer".into());
        w.pitch_keepers_tent();
        w.qa_after("quiet_moor").unwrap();
        assert!(w.wandering_chance(1) <= chance.div_ceil(2));
        assert!(w.buy_price(sword).unwrap() < price);
        assert!(w.keepers_here());
        // And they sell from their tent now.
        let sells = w
            .offers(Trader::Keepers)
            .iter()
            .any(|o| matches!(o.deal, crate::camp::Deal::Buy(_)));
        assert!(sells);
    }

    #[test]
    fn the_other_endings_strike_the_keepers_tent() {
        let mut w = storied();
        w.qa_story("camp");
        w.story.fired.push("counter_offer".into());
        w.pitch_keepers_tent();
        assert!(w.keepers_here());
        assert!(w
            .offers(Trader::Keepers)
            .iter()
            .all(|o| !matches!(o.deal, crate::camp::Deal::Buy(_))));
        let said: Vec<String> = w
            .qa_after("last_of_the_line")
            .unwrap()
            .into_iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m),
                _ => None,
            })
            .collect();
        assert!(!said.is_empty());
        assert!(!w.keepers_here());
        let pitch = crate::data::data()
            .camp
            .plots
            .iter()
            .find(|p| p.site == crate::settlement::Site::Keepers)
            .unwrap();
        assert!(!w.plot_present(pitch));
        assert!(!w.structures().any(|(_, s)| !s.gone
            && Some(s.pos.level) == w.camp.level
            && crate::camp::keepers_tile(s.pos.x, s.pos.y)
            && s.kind == StructureKind::BuildingPart));
        assert!(!w
            .structures()
            .any(|(_, s)| !s.gone && s.kind == StructureKind::CampFolk(Trader::Keepers)));
        // Pitching again does nothing.
        w.pitch_keepers_tent();
        assert!(!w
            .structures()
            .any(|(_, s)| !s.gone && s.kind == StructureKind::CampFolk(Trader::Keepers)));
    }

    #[test]
    fn the_last_of_the_line_makes_a_town() {
        let mut w = storied();
        assert_eq!(w.camp_stage(), crate::camp::Stage::Camp);
        w.qa_after("last_of_the_line").unwrap();
        assert_eq!(w.camp_stage(), crate::camp::Stage::Town);
        assert!(w.work_status().into_iter().all(|built| built));
        // And the gangs double.
        let mut events = Vec::new();
        w.rivals_turn(&[], &[], &mut events);
        let live = w.rivals().iter().filter(|r| !r.lost).count() as u32;
        let (least, _) = crate::restock::GANGS;
        assert!(live >= least * 2, "{live}");
    }

    #[test]
    fn two_queens_lifts_the_surcharge_and_walks_her_patrol() {
        let mut w = storied();
        w.qa_story("camp");
        w.sorcery.marks = 6;
        assert!(w.mark_surcharge() > 0);
        w.qa_after("two_queens").unwrap();
        assert_eq!(w.mark_surcharge(), 0);
        let walkers: Vec<ActorId> = w
            .actors()
            .filter(|(_, a)| a.alive && a.kind == ActorKind::BloodBound)
            .map(|(id, _)| id)
            .collect();
        assert_eq!(walkers.len() as u32, rules().after.patrol);
        for id in &walkers {
            assert!(w.dead_ignore(*id));
            let (at, looter) = (w.actor(*id).pos, w.player().pos);
            assert!(at.level != looter.level || at.distance(looter) > rules().after.patrol_away);
        }
        // Struck, one of them does not.
        let mut events = Vec::new();
        w.hurt_creature(walkers[0], 1, &mut events);
        assert!(!w.dead_ignore(walkers[0]));
        // Coming in again does not add to them.
        w.after_arrives();
        let count = w
            .actors()
            .filter(|(_, a)| a.alive && a.kind == ActorKind::BloodBound)
            .count() as u32;
        assert_eq!(count, rules().after.patrol);
    }
}
