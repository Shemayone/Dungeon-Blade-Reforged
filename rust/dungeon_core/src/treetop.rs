//! Up a tree. In the woods nobody sees further than the next trunk, so a
//! looter goes up one: an oak or a pine, by day, with no more on the back
//! than they can climb with. From the top they see over the crowns the
//! small places round about, roofs, water and what is feeding in the open,
//! and late in the day what the sky says of tomorrow.
//!
//! The work itself is [`crate::bushcraft::Work::Climb`]. The numbers are
//! in `data/bushcraft.ron`, the words in `data/text/bushcraft.ron`.

use crate::actor::ActorKind;
use crate::camp::compass;
use crate::check::Difficulty;
use crate::entity::StructureKind;
use crate::field::SURFACE;
use crate::geom::GridPos;
use crate::homes::HomePart;
use crate::light::{day_phase, DayPhase};
use crate::road::Weather;
use crate::rules::Skill;
use crate::tile::{Growth, Tile};
use crate::world::{Event, World};
use crate::wound::{Location, Severity};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Climbing {
    pub(crate) turns: u32,
    pub(crate) stamina: i32,
    /// Tiles from the trunk that can be made out from the top.
    sees: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TreeWords {
    dark: String,
    fog: String,
    loaded: String,
    spent: String,
    slip: String,
    fall: String,
    seen: String,
    seen_none: String,
    at: String,
    roof: String,
    water: String,
    /// More than one of each of [`BEASTS`].
    several: [String; 6],
    tomorrow: Signs,
}

/// How the next day's weather shows in the sky.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Signs {
    clear: String,
    rain: String,
    fog: String,
    wind: String,
}

/// The animals that are told of from up there.
const BEASTS: [ActorKind; 6] = [
    ActorKind::Wolf,
    ActorKind::Bear,
    ActorKind::Boar,
    ActorKind::Elk,
    ActorKind::Deer,
    ActorKind::Sheep,
];

/// Whether a tree has branches to go up by.
pub(crate) fn climbable(tile: Tile) -> bool {
    matches!(tile.growth(), Some(Growth::Oak | Growth::Pine))
}

impl World {
    /// Why nobody goes up a tree now, if nobody does.
    pub(crate) fn cannot_climb(&self) -> Option<String> {
        let (r, t) = (crate::bushcraft::climbing(), crate::bushcraft::tree_words());
        let why = if self.country_night() {
            &t.dark
        } else if self.weather() == Weather::Fog {
            &t.fog
        } else if self.is_loaded() {
            &t.loaded
        } else if self.player().stamina < r.stamina {
            &t.spent
        } else {
            return None;
        };
        Some(why.clone())
    }

    pub(crate) fn climb_tree(&mut self, at: GridPos, events: &mut Vec<Event>) {
        let (r, t) = (crate::bushcraft::climbing(), crate::bushcraft::tree_words());
        self.player_mut().stamina -= r.stamina;
        let result = self.gather_check(Skill::Dodge, Difficulty::Easy, events);
        if result.fumble {
            events.push(Event::Message(t.fall.clone()));
            self.add_wound(Location::Legs, Severity::Light, events);
        } else if !result.success {
            events.push(Event::Message(t.slip.clone()));
        } else {
            self.look_from_a_tree(at, r.sees, events);
        }
    }

    /// Tells of what lies round a tree, the nearest of each kind, and marks
    /// the small places as known.
    fn look_from_a_tree(&mut self, at: GridPos, sees: u32, events: &mut Vec<Event>) {
        let t = crate::bushcraft::tree_words();
        let reach = sees as i32;
        let level = &self.levels[SURFACE];
        let mut water: Option<GridPos> = None;
        for y in at.y - reach..=at.y + reach {
            for x in at.x - reach..=at.x + reach {
                let p = GridPos::new(SURFACE, x, y);
                if !crate::fov::in_radius(x - at.x, y - at.y, reach) || !level.in_bounds(x, y) {
                    continue;
                }
                if matches!(level.tile(x, y), Tile::Water { .. })
                    && water.is_none_or(|w| at.distance(p) < at.distance(w))
                {
                    water = Some(p);
                }
            }
        }

        let mut told: Vec<(String, GridPos)> = Vec::new();
        told.extend(self.spots_from_above(at, sees));
        let roof = self
            .structures()
            .find(|(_, s)| matches!(s.kind, StructureKind::Home(HomePart::Door(_))));
        told.extend(roof.map(|(_, s)| (t.roof.clone(), s.pos)));
        told.extend(water.map(|p| (t.water.clone(), p)));
        for (kind, several) in BEASTS.into_iter().zip(&t.several) {
            let near = |p: GridPos| p.level == SURFACE && at.distance(p) <= sees;
            let herd: Vec<GridPos> = self
                .actors()
                .filter(|(_, a)| a.alive && a.kind == kind && near(a.pos))
                .map(|(_, a)| a.pos)
                .collect();
            let Some(first) = herd.iter().min_by_key(|p| at.distance(**p)) else {
                continue;
            };
            let name = match herd.len() {
                1 => crate::band::with_article(kind.name()),
                _ => several.clone(),
            };
            told.push((name, *first));
            if matches!(kind, ActorKind::Wolf | ActorKind::Bear) {
                self.note_beast(kind);
            }
        }

        // What is under the tree needs no telling.
        let mut lines: Vec<String> = told
            .into_iter()
            .filter(|(_, p)| at.distance(*p) > 3 && at.distance(*p) <= sees)
            .map(|(what, p)| {
                t.at.replace("{what}", &what)
                    .replace("{way}", compass(p.x - at.x, p.y - at.y))
            })
            .collect();
        let line = match lines.pop() {
            None => t.seen_none.clone(),
            Some(last) if lines.is_empty() => t.seen.replace("{what}", &last),
            Some(last) => t
                .seen
                .replace("{what}", &format!("{} and {last}", lines.join(", "))),
        };
        events.push(Event::Message(line));
        events.extend(self.signs_of_tomorrow().map(Event::Message));
    }

    /// What the sky says of the next day, once this one is far enough gone.
    fn signs_of_tomorrow(&self) -> Option<String> {
        if !matches!(day_phase(self.turn()), DayPhase::Afternoon | DayPhase::Dusk) {
            return None;
        }
        let t = &crate::bushcraft::tree_words().tomorrow;
        let sign = match self.weather_on(self.today() + 1) {
            Weather::Clear => &t.clear,
            Weather::Rain => &t.rain,
            Weather::Fog => &t.fog,
            Weather::Wind => &t.wind,
        };
        Some(sign.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::bushcraft::Work;
    use crate::region::MemoryShelf;
    use crate::schedule::TURN;
    use crate::wild::{self, tests::abroad};
    use crate::world::{Interaction, InteractionTarget};
    use crate::Dir8;

    /// Beside a tree that can be climbed, in the wood of a household.
    fn wood() -> World {
        let homes = crate::homes::homes(7);
        let (h, _) = homes
            .into_iter()
            .find(|(_, home)| *home == crate::homes::Home::ALL[1])
            .unwrap();
        let mut w = abroad(7, h);
        w.no_wandering = true;
        wild::enter(&mut w, &mut MemoryShelf::default(), &mut |_| {}).unwrap();
        for a in w.actors.iter_mut().skip(1) {
            a.alive = false;
        }
        w.qa_bushcraft("tree");
        w
    }

    fn tree(w: &World) -> Option<(InteractionTarget, Interaction)> {
        Dir8::ALL
            .iter()
            .flat_map(|d| {
                let (dx, dy) = d.delta();
                w.outdoor_acts(w.player().pos.offset(dx, dy))
            })
            .find(|(_, act)| *act == Interaction::Outdoors(Work::Climb))
    }

    fn climb(w: &mut World) -> String {
        let (target, act) = tree(w).expect("a tree to climb");
        let mut events = w.perform(Action::Interact(target, act));
        while w.task.is_some() {
            events.extend(w.perform(Action::Continue));
        }
        let lines = events.into_iter().filter_map(|e| match e {
            Event::Message(line) => Some(line),
            _ => None,
        });
        lines.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn from_a_treetop_the_country_lies_open() {
        let mut w = wood();
        let here = w.player().pos;
        let deer = (10..30)
            .flat_map(|d| Dir8::ALL.map(|dir| here.offset(dir.delta().0 * d, dir.delta().1 * d)))
            .find_map(|p| w.spawn_actor(ActorKind::Deer, p));
        assert!(deer.is_some());
        let mut told = String::new();
        for _ in 0..12 {
            w.player_mut().stamina = 30;
            told = climb(&mut w);
            if told.contains("You make out") {
                break;
            }
        }
        assert!(told.contains("a deer to the "), "{told}");
        // Every small place near enough is told of, and is on the map.
        let near = w.spots_from_above(here, crate::bushcraft::climbing().sees - 2);
        for (what, p) in near.iter().filter(|(_, p)| here.distance(*p) > 5) {
            assert!(told.contains(what.as_str()), "{what} at {p:?}: {told}");
        }
    }

    #[test]
    fn an_afternoon_sky_tells_of_tomorrow() {
        let mut w = wood();
        let t = &crate::bushcraft::tree_words().tomorrow;
        let signs = [&t.clear, &t.rain, &t.fog, &t.wind];
        assert_eq!(w.signs_of_tomorrow(), None, "too early to say");
        let mut seen = std::collections::BTreeSet::new();
        for day in 1..60 {
            let day_long = crate::light::DAY_TURNS + crate::light::NIGHT_TURNS;
            w.time = (day * day_long - crate::light::NIGHT_TURNS - 600) * TURN;
            let told = w.signs_of_tomorrow().expect("late in the day");
            // What it says is what comes.
            w.time = (day * day_long + 60) * TURN;
            let kind = Weather::ALL.iter().position(|k| *k == w.weather()).unwrap();
            assert_eq!(&told, signs[kind], "day {day}");
            seen.insert(kind);
        }
        assert_eq!(seen.len(), 4, "every kind of weather has its sign");
    }

    #[test]
    fn nobody_goes_up_in_the_dark_or_under_a_load() {
        let mut w = wood();
        assert!(w.cannot_climb().is_none());
        w.player_mut().stamina = 1;
        assert!(w.cannot_climb().is_some());
        w.player_mut().stamina = 30;
        w.qa_bushcraft("night");
        let words = crate::bushcraft::tree_words();
        assert_eq!(w.cannot_climb().as_ref(), Some(&words.dark));
        let turn = w.turn();
        if tree(&w).is_some() {
            assert!(climb(&mut w).contains(&words.dark));
            assert_eq!(w.turn(), turn, "being told so takes no time");
        }
    }
}
