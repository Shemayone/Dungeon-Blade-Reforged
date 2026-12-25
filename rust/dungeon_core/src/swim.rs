//! Across the deep water without a bridge. A looter who carries little can
//! strip, tie the bundle on their head and swim for the far bank, straight
//! over from where they stand. It costs breath and warmth, puts out every
//! light, and the river does not always let them out where they meant to.
//!
//! The work itself is [`crate::bushcraft::Work::Swim`]. The numbers are in
//! `data/bushcraft.ron`, the words in `data/text/bushcraft.ron`. With the
//! otter clasp on there is no need for any of it (`artifacts.rs`).

use serde::Deserialize;

use crate::actor::ActorId;
use crate::check::Difficulty;
use crate::field::SURFACE;
use crate::geom::GridPos;
use crate::rules::Skill;
use crate::tile::Tile;
use crate::world::{Event, World};
use crate::wound::{Location, Severity};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Swimming {
    /// Turns it takes, whatever comes of it.
    pub(crate) turns: u32,
    /// Stamina to go in at all, and one more for each so many tiles.
    stamina: i32,
    each: i32,
    /// The widest water anybody would try, and from where on it is hard.
    reach: i32,
    wide: i32,
    /// Tenths of a point of cold.
    pub(crate) cold: i32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SwimWords {
    loaded: String,
    spent: String,
    over: String,
    back: String,
    knocked: String,
}

impl World {
    /// Where somebody would come out who swam from where the looter stands
    /// through a tile of deep water, and how wide the water is there.
    pub(crate) fn far_bank(&self, at: GridPos) -> Option<(GridPos, i32)> {
        self.bank_beyond(self.player().pos, at)
    }

    pub(crate) fn bank_beyond(&self, here: GridPos, at: GridPos) -> Option<(GridPos, i32)> {
        let level = &self.levels[SURFACE];
        let deep = |p: GridPos| level.tile(p.x, p.y) == Tile::Water { deep: true };
        if at.level != SURFACE || !here.is_adjacent(at) || !deep(at) {
            return None;
        }
        let (dx, dy) = (at.x - here.x, at.y - here.y);
        let wide = (1..=crate::bushcraft::swimming().reach + 1)
            .find(|n| !deep(here.offset(dx * n, dy * n)))?;
        let bank = here.offset(dx * wide, dy * wide);
        let free = level.in_bounds(bank.x, bank.y)
            && self.creature_can_enter(bank)
            && self.open_place(bank).is_some();
        free.then_some((bank, wide - 1))
    }

    fn swim_costs(&self, wide: i32) -> i32 {
        let r = crate::bushcraft::swimming();
        r.stamina + wide / r.each
    }

    /// Why nobody goes in now, if nobody does.
    pub(crate) fn cannot_swim(&self, at: GridPos) -> Option<String> {
        let t = crate::bushcraft::swim_words();
        let (_, wide) = self.far_bank(at)?;
        let why = if self.is_loaded() {
            &t.loaded
        } else if self.player().stamina < self.swim_costs(wide) {
            &t.spent
        } else {
            return None;
        };
        Some(why.clone())
    }

    pub(crate) fn swim_over(&mut self, at: GridPos, events: &mut Vec<Event>) {
        let (r, t) = (crate::bushcraft::swimming(), crate::bushcraft::swim_words());
        let Some((bank, wide)) = self.far_bank(at) else {
            return;
        };
        self.player_mut().stamina -= self.swim_costs(wide);
        let hard = if wide > r.wide {
            Difficulty::Standard
        } else {
            Difficulty::Easy
        };
        let result = self.gather_check(Skill::Stamina, hard, events);
        self.put_out_lights();
        self.is_soaked(r.cold);
        if !result.success {
            events.push(Event::Message(t.back.clone()));
            if result.fumble {
                events.push(Event::Message(t.knocked.clone()));
                self.add_wound(Location::Body, Severity::Light, events);
            }
            self.refresh_sight();
            return;
        }
        let from = self.player().pos;
        self.player_mut().pos = bank;
        events.push(Event::ActorMoved {
            actor: ActorId::PLAYER,
            from,
            to: bank,
        });
        events.push(Event::Message(t.over.clone()));
        self.refresh_sight();
    }
}
