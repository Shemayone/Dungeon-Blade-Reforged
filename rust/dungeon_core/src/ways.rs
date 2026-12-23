//! The ways to be done with the Wyrm that are worked in its hall.
//!
//! Slain: it falls in the fight like any creature. Buried: the four
//! marked pillars of the hall are broken with a pickaxe, and some turns
//! after the last of them the roof comes down on everything left in the
//! hall. Unbound: the three anchors of its rite, hidden about the hall,
//! are found (a search, Lore at Hard) and broken (Witchcraft at Severe),
//! and the years it held off all come at once. However it ends, the end
//! is kept with the story (`Story.wyrm_end`) for the ending.
//!
//! Stealing the princess and the sorceress's bargain are their own
//! paths (part three of 13e, second half).
//!
//! Numbers are in `data/depths.ron` under `ways`, words in
//! `data/text/depths.ron`.

use serde::{Deserialize, Serialize};

use crate::actor::{ActorId, ActorKind};
use crate::check::{self, Difficulty, Modifier};
use crate::depths::{rules, words};
use crate::entity::{OpenState, StructureId, StructureKind};
use crate::geom::GridPos;
use crate::noise::Sound;
use crate::rules::Skill;
use crate::tile::{Tile, WallPiece};
use crate::world::{Event, World};

/// How the Wyrm was dealt with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WyrmEnd {
    /// Killed in the fight.
    Slain,
    /// Under the roof of its hall.
    Buried,
    /// Its rite broken at the three anchors: it fell to dust.
    Unbound,
    /// Alive: the princess was taken from it.
    Alive,
    /// Bound by the sorceress's blood, who took its place.
    Bound,
    /// Bound by her rite, taken from her: held by the looter's blood.
    Held,
}

impl WyrmEnd {
    /// The word the ending's closing paragraph is filed under.
    pub fn key(self) -> &'static str {
        match self {
            Self::Slain => "slain",
            Self::Buried => "buried",
            Self::Unbound => "unbound",
            Self::Alive => "alive",
            Self::Bound => "bound",
            Self::Held => "held",
        }
    }

    /// Nothing lies coiled in the hall any more.
    pub fn ended(self) -> bool {
        matches!(self, Self::Slain | Self::Buried | Self::Unbound)
    }
}

/// The numbers of the ways, in `data/depths.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaysRules {
    pub pillar_turns: u32,
    pub pillar_stamina: u32,
    pub roof_turns: u64,
    pub anchor_reach: u32,
    pub anchor_turns: u32,
}

/// The words of the ways, in `data/text/depths.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaysText {
    pub pillar_examine: String,
    pub pillar_breaks: String,
    pub pillars_left: Vec<String>,
    pub roof_groans: String,
    pub roof_creaks: String,
    pub roof_falls: String,
    pub roof_buries: String,
    pub crushed: String,
    pub anchor_examine: String,
    pub anchor_found: String,
    pub anchor_breaks: String,
    pub anchors_left: Vec<String>,
    pub anchors_marked: String,
    pub unbound: String,
    pub slain: String,
}

impl WaysText {
    pub(crate) fn fill(&mut self) {
        let fix = |s: &mut String| *s = crate::wyrm::sentence(s);
        for s in [
            &mut self.pillar_examine,
            &mut self.pillar_breaks,
            &mut self.roof_groans,
            &mut self.roof_creaks,
            &mut self.roof_falls,
            &mut self.roof_buries,
            &mut self.anchor_examine,
            &mut self.anchor_found,
            &mut self.anchor_breaks,
            &mut self.anchors_marked,
            &mut self.unbound,
            &mut self.slain,
        ] {
            fix(s);
        }
        for s in self.pillars_left.iter_mut().chain(&mut self.anchors_left) {
            fix(s);
        }
    }
}

impl World {
    /// The structures of one kind in the Wyrm's hall.
    fn in_hall_of_kind(&self, kind: StructureKind) -> Vec<StructureId> {
        let Some(d) = self.depths.as_ref() else {
            return Vec::new();
        };
        let (level, zone) = (d.level as usize, d.hall_zone());
        self.structures()
            .filter(|(_, s)| {
                s.kind == kind && !s.gone && s.pos.level == level && self.zone_at(s.pos) == zone
            })
            .map(|(id, _)| id)
            .collect()
    }

    /// Marked pillars still standing, and anchors of the rite still
    /// holding.
    pub fn pillars_standing(&self) -> usize {
        self.in_hall_of_kind(StructureKind::MarkedPillar)
            .into_iter()
            .filter(|s| self.structure(*s).state == OpenState::Closed)
            .count()
    }

    pub fn anchors_holding(&self) -> usize {
        self.in_hall_of_kind(StructureKind::RiteAnchor)
            .into_iter()
            .filter(|s| self.structure(*s).state == OpenState::Closed)
            .count()
    }

    /// The Wyrm of the deep, alive or not, on whatever level it has come
    /// up to.
    pub(crate) fn the_wyrm(&self) -> Option<ActorId> {
        self.depths.as_ref()?;
        self.actors()
            .find(|(_, a)| a.kind == ActorKind::LichDragon)
            .map(|(id, _)| id)
    }

    /// The Wyrm is done with, one way: it is no more, and the story keeps
    /// how.
    fn wyrm_ends(&mut self, end: WyrmEnd, events: &mut Vec<Event>) {
        // A Wyrm left alive can still be killed after.
        if self.story.wyrm_end.is_some_and(|e| e != WyrmEnd::Alive) {
            return;
        }
        self.story.wyrm_end = Some(end);
        if let Some(id) = self.the_wyrm().filter(|id| self.actor(*id).alive) {
            let actor = &mut self.actors[id.0 as usize];
            actor.alive = false;
            events.push(Event::ActorDied(id));
        }
        // With the Wyrm gone the rite on her is gone too.
        if matches!(end, WyrmEnd::Slain | WyrmEnd::Buried | WyrmEnd::Unbound) {
            if let Some(d) = self.depths.as_mut() {
                d.wyrm.bound = false;
            }
        }
    }

    // ---- the roof --------------------------------------------------------

    /// One of the marked pillars broken. The last of them starts the
    /// roof coming down.
    pub(crate) fn pillar_broken(&mut self, id: StructureId, events: &mut Vec<Event>) {
        let at = self.structure(id).pos;
        self.structures[id.0 as usize].state = OpenState::Open;
        self.make_noise(
            at,
            crate::task::din::CAVE_IN,
            Sound::RubbleFall,
            ActorId::PLAYER,
            true,
            events,
        );
        let w = &words().ways;
        events.push(Event::Message(w.pillar_breaks.clone()));
        let left = self.pillars_standing();
        if left > 0 {
            if let Some(line) = w.pillars_left.get(left - 1) {
                events.push(Event::Message(line.clone()));
            }
            return;
        }
        let now = self.turn();
        let turns = rules().ways.roof_turns;
        if let Some(d) = self.depths.as_mut() {
            d.wyrm.roof_falls_at = Some(now + turns);
        }
        events.push(Event::Message(w.roof_groans.clone()));
        self.refresh_sight();
    }

    /// After every action: the roof, once it is going, comes down.
    pub(crate) fn roof_settle(&mut self, events: &mut Vec<Event>) {
        let Some(at) = self.depths.as_ref().and_then(|d| d.wyrm.roof_falls_at) else {
            return;
        };
        let now = self.turn();
        let half = rules().ways.roof_turns / 2;
        if now < at {
            let creaked = self.depths.as_ref().is_some_and(|d| d.wyrm.roof_creaked);
            if !creaked && now + half >= at {
                if let Some(d) = self.depths.as_mut() {
                    d.wyrm.roof_creaked = true;
                }
                if self.player().pos.level == self.deep_level().unwrap_or(usize::MAX) {
                    events.push(Event::Message(words().ways.roof_creaks.clone()));
                }
            }
            return;
        }
        self.roof_falls(events);
    }

    fn roof_falls(&mut self, events: &mut Vec<Event>) {
        let Some(d) = self.depths.clone() else {
            return;
        };
        if let Some(dd) = self.depths.as_mut() {
            dd.wyrm.roof_falls_at = None;
        }
        let (level, zone) = (d.level as usize, d.hall_zone());
        let (x, y, w, h) = d.hall;
        let w_ = &words().ways;
        let here = self.player().pos;
        if here.level == level {
            events.push(Event::Message(w_.roof_falls.clone()));
        }
        let wyrm_under = self
            .the_wyrm()
            .is_some_and(|id| self.actor(id).alive && self.zone_at(self.actor(id).pos) == zone);
        // Everything in the hall is under it.
        let under: Vec<ActorId> = self
            .actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.pos.level == level
                    && self.zone_at(a.pos) == zone
            })
            .map(|(id, _)| id)
            .collect();
        if wyrm_under {
            self.wyrm_ends(WyrmEnd::Buried, events);
            if here.level == level {
                events.push(Event::Message(w_.roof_buries.clone()));
            }
        }
        for id in under {
            if !self.actor(id).alive {
                continue;
            }
            let actor = &mut self.actors[id.0 as usize];
            actor.alive = false;
            actor.grabbing = false;
            events.push(Event::ActorDied(id));
        }
        for py in y - 1..=y + h {
            for px in x - 1..=x + w {
                let p = GridPos::new(level, px, py);
                if self.zone_at(p) != zone || !self.levels[level].tile(px, py).is_walkable() {
                    continue;
                }
                let (structures, items) = self.levels[level]
                    .cell(px, py)
                    .map_or((Vec::new(), Vec::new()), |c| {
                        (c.structures.clone(), c.items.clone())
                    });
                if p == here {
                    continue;
                }
                for s in structures {
                    self.remove_structure(s);
                }
                for i in items {
                    self.destroy_item(i);
                }
                self.levels[level].set_tile(px, py, Tile::Wall(WallPiece::Horizontal(0)));
            }
        }
        if here.level == level && self.zone_at(here) == zone {
            self.levels[level].set_tile(here.x, here.y, Tile::Wall(WallPiece::Horizontal(0)));
            self.last_harm = w_.crushed.clone();
            self.die(format!("Crushed under {}", w_.crushed), events);
        }
        crate::field::dress_walls(self, level);
        self.refresh_sight();
    }

    // ---- the rite --------------------------------------------------------

    /// A search in the hall looks for the anchors of the rite near by:
    /// Lore at Hard, once for each one in reach. Returns how many are
    /// found.
    pub(crate) fn anchor_search(&mut self, events: &mut Vec<Event>) -> u32 {
        let here = self.player().pos;
        let reach = rules().ways.anchor_reach;
        let near: Vec<StructureId> = self
            .in_hall_of_kind(StructureKind::RiteAnchor)
            .into_iter()
            .filter(|s| {
                let st = self.structure(*s);
                st.hidden && st.pos.level == here.level && st.pos.distance(here) <= reach
            })
            .collect();
        let mut found = 0;
        for anchor in near {
            let character = self.player().character.clone();
            let mut modifiers = Vec::new();
            let tongue = self.old_tongue();
            if tongue != 0 {
                modifiers.push(Modifier::new("the old tongue", tongue));
            }
            let result = check::check(
                &mut self.play_rng,
                &character,
                Skill::Lore,
                Difficulty::Hard,
                modifiers,
            );
            let ok = result.success;
            events.push(Event::Check(result));
            if ok {
                self.structures[anchor.0 as usize].hidden = false;
                events.push(Event::Message(words().ways.anchor_found.clone()));
                found += 1;
            }
        }
        found
    }

    /// Coming into the hall with the keepers' word of where the anchors
    /// are, or the Wyrm's own: all three are known.
    pub(crate) fn anchors_marked(&mut self, events: &mut Vec<Event>) {
        let keepers = self.story.has("keepers_anchors");
        if !keepers && !self.has_heard("wy_t_holds") {
            return;
        }
        let hidden: Vec<StructureId> = self
            .in_hall_of_kind(StructureKind::RiteAnchor)
            .into_iter()
            .filter(|s| self.structure(*s).hidden)
            .collect();
        if hidden.is_empty() {
            return;
        }
        for s in hidden {
            self.structures[s.0 as usize].hidden = false;
        }
        events.push(Event::Message(if keepers {
            words().ways.anchors_marked.clone()
        } else {
            crate::deep_talk::line("nails").into()
        }));
    }

    /// One of the anchors broken. The last of them undoes the Wyrm.
    pub(crate) fn anchor_broken(&mut self, id: StructureId, events: &mut Vec<Event>) {
        self.structures[id.0 as usize].state = OpenState::Open;
        let w = &words().ways;
        events.push(Event::Message(w.anchor_breaks.clone()));
        let left = self.anchors_holding();
        if left > 0 {
            if let Some(line) = w.anchors_left.get(left - 1) {
                events.push(Event::Message(line.clone()));
            }
            return;
        }
        events.push(Event::Message(w.unbound.clone()));
        if let Some(wyrm) = self.the_wyrm() {
            let at = self.actor(wyrm).pos;
            self.make_noise(at, 8, Sound::BoneCollapse, wyrm, false, events);
        }
        self.wyrm_ends(WyrmEnd::Unbound, events);
    }

    /// After every action: the Wyrm fallen in the fight is slain.
    pub(crate) fn slain_settle(&mut self, events: &mut Vec<Event>) {
        if self.story.wyrm_end.is_some_and(|e| e != WyrmEnd::Alive) {
            return;
        }
        let Some(wyrm) = self.the_wyrm() else {
            return;
        };
        if self.actor(wyrm).alive {
            return;
        }
        events.push(Event::Message(words().ways.slain.clone()));
        self.wyrm_ends(WyrmEnd::Slain, events);
    }

    /// For the test scripts: "pillars N" breaks all but N of the marked
    /// pillars; "anchors N" finds and breaks all but N anchors; "roof"
    /// brings the roof down now; "pillar" and "anchor" stand the looter
    /// beside one still standing.
    pub fn qa_ways(&mut self, what: &str) -> Option<Vec<Event>> {
        let mut events = Vec::new();
        let mut words = what.split_whitespace();
        match (
            words.next()?,
            words.next().and_then(|n| n.parse::<usize>().ok()),
        ) {
            ("pillars", Some(keep)) => {
                let standing: Vec<StructureId> = self
                    .in_hall_of_kind(StructureKind::MarkedPillar)
                    .into_iter()
                    .filter(|s| self.structure(*s).state == OpenState::Closed)
                    .collect();
                let n = standing.len().saturating_sub(keep);
                for s in standing.into_iter().take(n) {
                    self.pillar_broken(s, &mut events);
                }
            }
            ("anchors", Some(keep)) => {
                let holding: Vec<StructureId> = self
                    .in_hall_of_kind(StructureKind::RiteAnchor)
                    .into_iter()
                    .filter(|s| self.structure(*s).state == OpenState::Closed)
                    .collect();
                let n = holding.len().saturating_sub(keep);
                for s in holding.into_iter().take(n) {
                    self.structures[s.0 as usize].hidden = false;
                    self.anchor_broken(s, &mut events);
                }
            }
            ("roof", None) => {
                let now = self.turn();
                self.depths.as_mut()?.wyrm.roof_falls_at = Some(now);
                self.roof_settle(&mut events);
            }
            (kind @ ("pillar" | "anchor"), None) => {
                let kind = if kind == "pillar" {
                    StructureKind::MarkedPillar
                } else {
                    StructureKind::RiteAnchor
                };
                let target = self
                    .in_hall_of_kind(kind)
                    .into_iter()
                    .find(|s| self.structure(*s).state == OpenState::Closed)?;
                let pos = self.structure(target).pos;
                if kind == StructureKind::RiteAnchor {
                    self.structures[target.0 as usize].hidden = false;
                }
                let at = crate::field::free_beside(self, pos)?;
                self.player_mut().pos = at;
            }
            _ => return None,
        }
        self.refresh_sight();
        Some(events)
    }

    /// How the ways stand, for the test scripts.
    pub fn ways_line(&self) -> String {
        format!(
            "pillars {} anchors {} hidden {} roof {} end {}",
            self.pillars_standing(),
            self.anchors_holding(),
            self.in_hall_of_kind(StructureKind::RiteAnchor)
                .into_iter()
                .filter(|s| self.structure(*s).hidden)
                .count(),
            self.depths
                .as_ref()
                .and_then(|d| d.wyrm.roof_falls_at)
                .map_or("still".to_string(), |t| format!("falls at {t}")),
            self.story.wyrm_end.map_or("none", |e| e.key())
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::depths::tests::deep_field;
    use crate::entity::{EquipSlot, ItemKind, ItemLocation};
    use crate::task::Job;
    use crate::world::{Interaction, InteractionTarget};

    /// The next two d6 of play are these.
    fn dice(w: &mut World, want: (i32, i32)) {
        for seed in 0..100_000 {
            let mut rng = crate::rng::Rng::new(seed);
            if (rng.range(1, 6), rng.range(1, 6)) == want {
                w.play_rng = crate::rng::Rng::new(seed);
                return;
            }
        }
        panic!("no seed rolls {want:?}");
    }

    /// The Wyrm out of the way, on the surface, where it takes no turns.
    fn wyrm_away(w: &mut World) -> ActorId {
        let id = w.the_wyrm().unwrap();
        let actor = &mut w.actors[id.0 as usize];
        actor.pos = GridPos::new(0, 1, 1);
        actor.parked = true;
        id
    }

    fn in_hand(w: &mut World, kind: ItemKind) {
        let at = w.player().pos;
        let item = w.spawn_item(kind, ItemLocation::Ground(at)).unwrap();
        if let Some(old) = w.player().equipment[EquipSlot::MainHand.index()] {
            w.destroy_item(old);
        }
        assert!(w.equip(item, EquipSlot::MainHand));
    }

    fn said(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn the_hall_has_four_marked_pillars_and_three_hidden_anchors() {
        let w = deep_field(7);
        assert_eq!(w.pillars_standing(), 4);
        assert_eq!(w.anchors_holding(), 3);
        assert_eq!(
            w.ways_line(),
            "pillars 4 anchors 3 hidden 3 roof still end none"
        );
        // A hidden anchor offers nothing to do.
        let anchor = w.in_hall_of_kind(StructureKind::RiteAnchor)[0];
        let pos = w.structure(anchor).pos;
        assert!(w.interactions_at(pos).is_empty());
    }

    #[test]
    fn a_pickaxe_breaks_a_marked_pillar_while_the_wyrm_hunts() {
        let mut w = deep_field(7);
        wyrm_away(&mut w);
        w.qa_ways("pillar").unwrap();
        in_hand(&mut w, ItemKind::Pickaxe);
        let pillar = w
            .in_hall_of_kind(StructureKind::MarkedPillar)
            .into_iter()
            .find(|s| w.structure(*s).pos.is_adjacent(w.player().pos))
            .unwrap();
        let target = InteractionTarget::Structure(pillar);
        let work = Interaction::Work(Job::BreakPillar);
        w.refresh_sight();
        assert!(w
            .interactions_at(w.structure(pillar).pos)
            .contains(&(target, work)));
        let mut log = said(&w.perform(Action::Interact(target, work)));
        for _ in 0..400 {
            if w.structure(pillar).state == OpenState::Open {
                break;
            }
            w.player_mut().stamina = 20;
            log += &said(&w.perform(if w.task().is_some() {
                Action::Continue
            } else {
                Action::Interact(target, work)
            }));
        }
        assert_eq!(w.structure(pillar).state, OpenState::Open, "{log}");
        assert!(log.contains("Three marked pillars still stand."), "{log}");
        assert_eq!(w.pillars_standing(), 3);
        // A stump is no longer in the way.
        assert!(!w.structure(pillar).blocks_movement());
    }

    #[test]
    fn the_last_pillar_brings_the_roof_down_on_the_hall() {
        let mut w = deep_field(7);
        let wyrm = w.the_wyrm().unwrap();
        let her = w.depths.as_ref().unwrap().wyrm.princess.unwrap();
        // Outside the way in when it falls.
        w.qa_depths("hall").unwrap();
        let events = w.qa_ways("pillars 0").unwrap();
        assert!(said(&events).contains("Get out."));
        assert_eq!(w.pillars_standing(), 0);
        let falls = w.depths.as_ref().unwrap().wyrm.roof_falls_at.unwrap();
        assert_eq!(falls, w.turn() + rules().ways.roof_turns);
        // Not yet.
        let mut events = Vec::new();
        w.roof_settle(&mut events);
        assert!(w.actor(wyrm).alive);
        let events = w.qa_ways("roof").unwrap();
        let log = said(&events);
        assert!(log.contains("The roof of the hall comes down"), "{log}");
        assert_eq!(w.story.wyrm_end, Some(WyrmEnd::Buried));
        assert!(!w.actor(wyrm).alive);
        assert!(!w.actor(her).alive, "she was still chained in the hall");
        assert!(w.over.is_none(), "the looter was outside");
        let at = w.actor(wyrm).pos;
        assert!(!w.levels[at.level].tile(at.x, at.y).is_walkable());
    }

    #[test]
    fn a_looter_left_in_the_hall_is_under_the_roof_too() {
        let mut w = deep_field(7);
        w.qa_the_wyrm("hall 12").unwrap();
        w.qa_ways("pillars 0").unwrap();
        w.qa_ways("roof").unwrap();
        assert!(w.over.is_some());
        assert_eq!(w.story.wyrm_end, Some(WyrmEnd::Buried));
    }

    #[test]
    fn a_search_finds_an_anchor_and_witchcraft_breaks_it() {
        let mut w = deep_field(7);
        wyrm_away(&mut w);
        let anchor = w.in_hall_of_kind(StructureKind::RiteAnchor)[0];
        let pos = w.structure(anchor).pos;
        let at = crate::field::free_beside(&w, pos).unwrap();
        w.player_mut().pos = at;
        w.refresh_sight();
        // A poor search finds nothing; a good one finds it.
        let mut events = Vec::new();
        dice(&mut w, (1, 1));
        let _ = w.anchor_search(&mut events);
        assert!(w.structure(anchor).hidden);
        dice(&mut w, (6, 6));
        assert_eq!(w.anchor_search(&mut events), 1);
        assert!(!w.structure(anchor).hidden);
        let target = InteractionTarget::Structure(anchor);
        let work = Interaction::Work(Job::BreakAnchor);
        assert!(w.interactions_at(pos).contains(&(target, work)));
        let mut log = said(&w.perform(Action::Interact(target, work)));
        for _ in 0..100 {
            if w.structure(anchor).state == OpenState::Open {
                break;
            }
            log += &said(&w.perform(if w.task().is_some() {
                Action::Continue
            } else {
                Action::Interact(target, work)
            }));
        }
        assert_eq!(w.structure(anchor).state, OpenState::Open, "{log}");
        assert!(log.contains("Two anchors of the rite still hold."), "{log}");
    }

    #[test]
    fn the_last_anchor_undoes_the_wyrm_and_its_hold_on_her() {
        let mut w = deep_field(7);
        let wyrm = w.the_wyrm().unwrap();
        assert!(w.princess_bound());
        let log = said(&w.qa_ways("anchors 0").unwrap());
        assert!(log.contains("falls in on itself"), "{log}");
        assert_eq!(w.story.wyrm_end, Some(WyrmEnd::Unbound));
        assert!(!w.actor(wyrm).alive);
        assert!(!w.princess_bound());
        assert_eq!(w.anchors_holding(), 0);
    }

    #[test]
    fn the_keepers_word_shows_the_anchors_on_coming_in() {
        let mut w = deep_field(7);
        wyrm_away(&mut w);
        w.story.fired.push("keepers_anchors".into());
        let mut events = Vec::new();
        w.qa_ways("pillar").unwrap();
        w.depths_settle(&mut events);
        assert!(said(&events).contains("The keepers told you"));
        assert!(w.ways_line().contains("hidden 0"), "{}", w.ways_line());
    }

    #[test]
    fn the_wyrm_fallen_in_the_fight_is_slain() {
        let mut w = deep_field(7);
        let wyrm = w.the_wyrm().unwrap();
        let mut events = Vec::new();
        w.hurt_creature(wyrm, 60, &mut events);
        assert!(!w.actor(wyrm).alive);
        w.depths_settle(&mut events);
        assert_eq!(w.story.wyrm_end, Some(WyrmEnd::Slain));
        assert!(said(&events).contains("is dead"));
        assert!(!w.princess_bound());
    }
}
