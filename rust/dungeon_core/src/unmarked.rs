//! Burials nothing on the surface tells of. Most mounds were raised to be
//! seen. A few of the dead were put down in level ground and the turf laid
//! back over them, by people who did not want them found: a field has two
//! or three such.
//!
//! They are on no map and in nobody's count of the mounds. The grass over
//! one is a shade greener, and somebody with an eye for it may notice in
//! passing, best when the sun is low; a search beside it finds it more
//! surely. A shovel opens it, whether it was found or only struck by luck.
//!
//! [`place`] cuts them under a finished field, on a stream of its own.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::actor::ActorKind;
use crate::check::{self, Difficulty, Modifier};
use crate::field::{
    self, dress_walls, hang, index, populate, stage_rng, FieldParams, Fill, Opening, Site, CARVED,
    CRYPTS, SURFACE,
};
use crate::geom::GridPos;
use crate::light::{day_phase, turn_of_day, DayPhase};
use crate::loot::{Rank, TombState};
use crate::map::Level;
use crate::rules::Skill;
use crate::stamp::{content, Grid, Role, Stamp};
use crate::tile::Tile;
use crate::world::{Event, World};

/// One of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unmarked {
    /// On the surface, over the foot of its steps.
    pub at: GridPos,
    pub found: bool,
    pub open: bool,
    /// The one glance in passing has been taken.
    pub(crate) glanced: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Data {
    /// How many to a field, least and most.
    count: (i32, i32),
    /// From how far off one may be noticed in passing.
    glance: u32,
    /// What a low sun adds to that.
    low_sun: i32,
    /// Turns after dawn, and before dark, that the sun is low.
    low_turns: u64,
    /// Chambers besides the first.
    chambers: (i32, i32),
    noticed: String,
    searched: String,
    opened: String,
    pub name: String,
    pub look: String,
}

static DATA: LazyLock<Data> = LazyLock::new(|| {
    ron::from_str(&crate::text::fill(include_str!(
        "../../../data/text/unmarked.ron"
    )))
    .expect("data/text/unmarked.ron")
});

/// What the map and the pointer call one.
pub fn name() -> &'static str {
    &DATA.name
}

/// What there is to see of one that is found and not dug.
pub fn look() -> &'static str {
    &DATA.look
}

/// Cuts them under the level ground of a new burial field.
pub(crate) fn place(w: &mut World, seed: u64, params: &FieldParams) {
    if params.lone.is_some() || w.mounds.is_empty() {
        return;
    }
    let before = std::mem::replace(&mut w.rng, stage_rng(seed, "unmarked"));
    let mut taken: Vec<u16> = {
        let l = &w.levels[CRYPTS];
        l.cells
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let zone = l.zone(i as i32 % l.width, i as i32 / l.width);
                if c.tile != Tile::Void || zone != 0 {
                    CARVED
                } else {
                    0
                }
            })
            .collect()
    };
    let (x0, y0, x1, y1) = w
        .mounds
        .iter()
        .fold((i32::MAX, i32::MAX, 0, 0), |(a, b, c, d), (m, _)| {
            (a.min(m.x), b.min(m.y), c.max(m.x), d.max(m.y))
        });
    let deeper = content()
        .ring(&params.ring)
        .map_or(0, |r| r.crypt_tier_bonus);
    let want = w.rng.range(DATA.count.0, DATA.count.1);
    let mut laid: Vec<GridPos> = Vec::new();
    for _ in 0..400 {
        if laid.len() as i32 >= want {
            break;
        }
        let at = GridPos::new(SURFACE, w.rng.range(x0, x1), w.rng.range(y0, y1));
        let bare = |p: GridPos| {
            w.levels[SURFACE]
                .cell(p.x, p.y)
                .is_some_and(|c| matches!(c.tile, Tile::Grass { .. }) && !c.has_entities())
        };
        let clear = (-1..=1).all(|dy| (-1..=1).all(|dx| bare(at.offset(dx, dy))))
            && w.zone_at(at) == 0
            && laid.iter().all(|o| o.distance(at) > 30)
            && w.camp.trailhead.is_none_or(|t| t.distance(at) > 15);
        if clear && cut(w, &mut taken, at, deeper) {
            laid.push(at);
        }
    }
    w.engines.unmarked = laid
        .into_iter()
        .map(|at| Unmarked {
            at,
            found: false,
            open: false,
            glanced: false,
        })
        .collect();
    dress_walls(w, CRYPTS);
    w.rng = before;
}

/// Where an entry can be set with its steps under a place, if anywhere.
fn seat(level: &Level, taken: &[u16], stamp: &Stamp, at: GridPos) -> Option<(Grid, i32, i32)> {
    (0..4u8).find_map(|quarter| {
        let grid = stamp.grid().transformed(quarter, false);
        let &(fx, fy) = grid.find('<').first()?;
        let (ox, oy) = (at.x - fx, at.y - fy);
        field::stamp_fits(level, taken, 0, &grid, ox, oy).then_some((grid, ox, oy))
    })
}

fn cut(w: &mut World, taken: &mut [u16], at: GridPos, deeper: u8) -> bool {
    let site = Site {
        level: CRYPTS,
        zone: 0,
    };
    let tier = w.rng.range(1, 2) as u8 + deeper;
    let stamps = &content().crypts.stamps;
    let fits = |s: &&Stamp, role: Role| {
        s.role == role
            && s.tiers.0 <= tier
            && !s.has_tag("great_barrow")
            && !s.has_tag("collapsed_mound")
            && !s.has_tag("authored_tomb")
    };
    let entries: Vec<&Stamp> = stamps.iter().filter(|s| fits(s, Role::Entry)).collect();
    let entry = w.rng.choose(&entries);
    let Some((grid, ox, oy)) = seat(&w.levels[CRYPTS], taken, entry, at) else {
        return false;
    };
    let (first, mut open): (_, Vec<Opening>) =
        field::carve(w, taken, site, entry, &grid, ox, oy, false);
    // Nobody inside goes up by it while the turf lies over it.
    w.levels[CRYPTS].set_tile(at.x, at.y, Tile::StoneFloor { variant: 0 });
    debug_assert_eq!(taken[index(&w.levels[CRYPTS], at.x, at.y)], CARVED);
    let mut chambers = vec![first];
    let more = w.rng.range(DATA.chambers.0, DATA.chambers.1);
    let rooms: Vec<&Stamp> = stamps
        .iter()
        .filter(|s| fits(s, Role::Cell) || fits(s, Role::Tomb) || fits(s, Role::Chamber))
        .collect();
    for _ in 0..30 {
        if chambers.len() as i32 > more || open.is_empty() {
            break;
        }
        let from = w.rng.below_incl(open.len() as u32 - 1) as usize;
        let stamp = w.rng.choose(&rooms);
        if let Some(c) = hang(w, taken, site, &mut open, from, stamp, &[1, 2, 0, 3]) {
            chambers.push(c);
        }
    }
    let rank = if w.rng.percent(40) {
        Rank::Priest
    } else {
        Rank::Warrior
    };
    let fill = Fill {
        tier,
        chief: rank,
        ranks: &[(Rank::Freeholder, 60), (Rank::Warrior, 40)],
        tombs: (60, 40),
        tomb_state: TombState::SealedDry,
        robbed: false,
        traps_armed: true,
        goods: 45,
        trap: 40,
        guards: &[(ActorKind::BoneWalker, 100)],
        boss: ActorKind::Shambler,
    };
    populate(w, &chambers, &fill);
    true
}

impl World {
    /// The burials nothing marks that the looter knows of.
    pub fn unmarked_found(&self) -> impl Iterator<Item = &Unmarked> {
        self.engines.unmarked.iter().filter(|u| u.found)
    }

    /// The one the turf of a place lies over, found and not yet dug.
    pub fn unmarked_at(&self, at: GridPos) -> bool {
        self.unmarked_found().any(|u| u.at == at && !u.open)
    }

    fn find_unmarked(&mut self, n: usize, line: &str, events: &mut Vec<Event>) {
        self.engines.unmarked[n].found = true;
        let at = self.engines.unmarked[n].at;
        self.levels[at.level].remember_at(at.x, at.y);
        events.push(Event::Message(line.into()));
    }

    /// One look in passing at each that comes near enough.
    pub(crate) fn glance_for_unmarked(&mut self, events: &mut Vec<Event>) {
        let here = self.player().pos;
        if here.level != SURFACE || self.engines.unmarked.is_empty() {
            return;
        }
        let near = (0..self.engines.unmarked.len()).find(|n| {
            let u = &self.engines.unmarked[*n];
            !u.found && !u.glanced && u.at.distance(here) <= DATA.glance && self.is_visible(u.at)
        });
        let Some(n) = near else {
            return;
        };
        self.engines.unmarked[n].glanced = true;
        let turn = self.turn();
        let mut modifiers: Vec<Modifier> = self.sight_modifier().into_iter().collect();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new("wounds", -hurt));
        }
        let low = turn_of_day(turn) < DATA.low_turns
            || crate::light::daylight_left(turn) < DATA.low_turns;
        if low && day_phase(turn) != DayPhase::Night {
            modifiers.push(Modifier::new("a low sun", DATA.low_sun));
        }
        let character = self.player().character.clone();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Detection,
            Difficulty::Hard,
            modifiers,
        );
        // Nobody is told of what they walked past.
        if result.success {
            events.push(Event::Check(result));
            self.find_unmarked(n, &DATA.noticed, events);
        }
    }

    /// A search that went well, within two tiles of one.
    pub(crate) fn search_for_unmarked(&mut self, events: &mut Vec<Event>) -> u32 {
        let here = self.player().pos;
        let near = (0..self.engines.unmarked.len()).find(|n| {
            let u = &self.engines.unmarked[*n];
            !u.found && u.at.level == here.level && u.at.distance(here) <= 2
        });
        let Some(n) = near else {
            return 0;
        };
        self.find_unmarked(n, &DATA.searched, events);
        1
    }

    /// A hole has been dug. True if it went through into one of them.
    pub(crate) fn dig_into_unmarked(&mut self, at: GridPos, events: &mut Vec<Event>) -> bool {
        let hit = self
            .engines
            .unmarked
            .iter()
            .position(|u| !u.open && u.at.level == at.level && u.at.distance(at) <= 1);
        let Some(n) = hit else {
            return false;
        };
        let u = &mut self.engines.unmarked[n];
        u.open = true;
        u.found = true;
        let at = u.at;
        self.levels[SURFACE].set_tile(at.x, at.y, Tile::StairsDown);
        self.levels[SURFACE].remember_at(at.x, at.y);
        self.levels[CRYPTS].set_tile(at.x, at.y, Tile::StairsUp);
        events.push(Event::Message(DATA.opened.clone()));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;

    fn field(seed: u64) -> World {
        let mut w = field::generate(seed, &FieldParams::default());
        w.no_wandering = true;
        w
    }

    #[test]
    fn a_field_has_two_or_three_and_nothing_says_so() {
        for seed in [5, 7] {
            let w = field(seed);
            let n = w.engines.unmarked.len();
            assert!((2..=3).contains(&n), "{seed}: {n}");
            assert_eq!(w.unmarked_found().count(), 0);
            for u in &w.engines.unmarked {
                assert_eq!(w.zone_at(u.at), 0);
                assert!(w.mounds().iter().all(|(m, _)| *m != u.at));
                assert!(matches!(
                    w.levels[0].tile(u.at.x, u.at.y),
                    Tile::Grass { .. }
                ));
                assert!(w.levels[1].tile(u.at.x, u.at.y).is_walkable());
            }
        }
    }

    #[test]
    fn a_search_finds_it_and_a_spade_goes_in() {
        let mut w = field(5);
        let at = w.engines.unmarked[0].at;
        w.player_mut().pos = at.offset(1, 0);
        w.refresh_sight();
        for _ in 0..40 {
            if w.unmarked_at(at) {
                break;
            }
            w.perform(Action::Search);
        }
        assert!(w.unmarked_at(at));
        let mut log = Vec::new();
        w.finish_dig(at, &mut log);
        assert!(!w.unmarked_at(at));
        assert_eq!(w.levels[0].tile(at.x, at.y), Tile::StairsDown);
        w.perform(Action::Move(crate::geom::Dir8::W));
        assert_eq!(w.player().pos, GridPos::new(1, at.x, at.y));
        let graves = w.structures().filter(|(_, s)| {
            s.pos.level == 1 && s.pos.distance(w.player().pos) < 24 && s.burial.is_some()
        });
        assert!(graves.count() >= 1);
    }

    #[test]
    fn a_hole_dug_by_luck_goes_through_too() {
        let mut w = field(7);
        let at = w.engines.unmarked[1].at;
        assert!(w.dig_into_unmarked(at.offset(1, 1), &mut Vec::new()));
        assert!(!w.dig_into_unmarked(at, &mut Vec::new()), "only once");
    }

    #[test]
    fn the_country_ground_has_none() {
        let seed = 3;
        let h = *crate::wayside::all_tombs(seed).keys().next().unwrap();
        assert!(crate::wild::generate(seed, h).engines.unmarked.is_empty());
    }
}
