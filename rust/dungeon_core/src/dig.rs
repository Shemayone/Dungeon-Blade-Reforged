//! Deliberate shovel work. A mound shares its entrance's job from every
//! side. A patch of ground can yield a find only once in this field.
use crate::entity::{ItemKind, ItemLocation, Make, OpenState, StructureId, StructureKind};
use crate::field::SURFACE;
use crate::loot::Find;
use crate::task::{Job, JobSpec};
use crate::tile::{Tile, MOUND_ENTRANCE};
use crate::{ActorId, Dir8, Event, GridPos, World};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Rules {
    pub job: JobSpec,
    chance: u32,
    finds: Vec<((ItemKind, Make), u32)>,
}

pub(crate) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let r: Rules = ron::from_str(include_str!("../../../data/dig.ron")).expect("data/dig.ron");
        assert!(r.job.base_turns > 0 && r.chance <= 100 && !r.finds.is_empty());
        assert!(r
            .finds
            .iter()
            .all(|((k, _), n)| *n > 0 && (k.has_make() || *k == ItemKind::Coins)));
        r
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Words {
    command: String,
    prompt: String,
    ground: String,
    mound: String,
    pub doing: String,
    pub start: String,
    pub stop: String,
    reach: String,
    camp: String,
    pub shovel: String,
    blocked: String,
    spent: String,
    empty: String,
    found: String,
    opened: String,
}

pub(crate) fn words() -> &'static Words {
    static WORDS: OnceLock<Words> = OnceLock::new();
    WORDS.get_or_init(|| {
        ron::from_str(&crate::text::fill(include_str!(
            "../../../data/text/dig.ron"
        )))
        .expect("data/text/dig.ron")
    })
}

pub fn dig_command() -> &'static str {
    &words().command
}

pub fn dig_prompt() -> &'static str {
    &words().prompt
}

impl World {
    /// Generated mounds are numbered by zone. The old practice mounds
    /// have no zones, but all their mouths are on the southern edge.
    fn buried_door(&self, at: GridPos) -> Option<StructureId> {
        if at.level != SURFACE {
            return None;
        }
        let level = &self.levels[SURFACE];
        let mound = |x, y| matches!(level.tile(x, y), Tile::Mound(_));
        if !mound(at.x, at.y) {
            return None;
        }
        let zone = self.zone_at(at);
        let mouth = if zone > 0 {
            self.mounds.get(zone as usize - 1)?.0
        } else {
            let (mut x, mut y) = (at.x, at.y);
            while mound(x, y + 1) {
                y += 1;
            }
            while mound(x - 1, y) {
                x -= 1;
            }
            while mound(x, y) && level.tile(x, y) != Tile::Mound(MOUND_ENTRANCE) {
                x += 1;
            }
            GridPos::new(SURFACE, x, y)
        };
        level
            .cell(mouth.x, mouth.y)?
            .structures
            .iter()
            .copied()
            .find(|&id| {
                let st = self.structure(id);
                !st.gone
                    && st.kind == StructureKind::BuriedEntrance
                    && st.state == OpenState::Closed
            })
    }

    pub(crate) fn beside_buried_mound(&self, id: StructureId) -> bool {
        let here = self.player().pos;
        self.buried_door(here) == Some(id)
            || Dir8::ALL.into_iter().any(|d| {
                let (x, y) = d.delta();
                let p = here.offset(x, y);
                self.is_visible(p) && self.buried_door(p) == Some(id)
            })
    }

    /// A valid target is either the real entrance under the clicked
    /// mound or a fresh patch of earth without a structure on it.
    fn dig_site(&self, at: GridPos) -> Result<Option<StructureId>, &'static str> {
        let t = words();
        if self.at_camp() {
            return Err(&t.camp);
        }
        if self.village_tile(at).is_some() {
            return Err(&crate::village::words().no_digging);
        }
        if !self.is_visible(at) || !self.player().pos.is_adjacent(at) || self.in_pit() {
            return Err(&t.reach);
        }
        if self.best_tool(ItemKind::Shovel).is_none() {
            return Err(&t.shovel);
        }
        if let Some(id) = self.buried_door(at) {
            return Ok(Some(id));
        }
        let cell = self
            .current_level()
            .cell(at.x, at.y)
            .ok_or(t.reach.as_str())?;
        if !matches!(
            cell.tile,
            Tile::Grass { .. } | Tile::Path | Tile::EarthFloor
        ) || !self.is_passable(at)
            || cell.structures.iter().any(|&s| !self.structure(s).gone)
            || self.actor_at(at).is_some_and(|a| a != ActorId::PLAYER)
            || self.walker_at(at).is_some()
        {
            return Err(&t.blocked);
        }
        if let Some(taken) = self.dug_by_others(at) {
            return Err(taken);
        }
        if self.dug.contains(&at) {
            return Err(&t.spent);
        }
        Ok(None)
    }

    pub fn dig_label(&self, at: GridPos) -> Option<&'static str> {
        Some(match self.dig_site(at).ok()? {
            Some(_) => &words().mound,
            None => &words().ground,
        })
    }

    pub fn can_dig(&self, at: GridPos) -> bool {
        self.dig_label(at).is_some()
    }

    pub(crate) fn start_dig(&mut self, at: GridPos, events: &mut Vec<Event>) -> u32 {
        match self.dig_site(at) {
            Ok(Some(id)) => self.begin_work(Some(id), Job::DigOut, events),
            Ok(None) => self.begin_work(
                None,
                Job::DigGround {
                    at,
                    done: 0,
                    total: 0,
                },
                events,
            ),
            Err(reason) => {
                events.push(Event::Message(reason.into()));
                crate::action::cost::FREE
            }
        }
    }

    pub(crate) fn finish_dig(&mut self, at: GridPos, events: &mut Vec<Event>) {
        self.dug.push(at);
        if self.dig_into_unmarked(at, events) || self.open_odd_grave(at, events) {
            return;
        }
        let r = rules();
        let text = if self.play_rng.percent(r.chance) {
            let (kind, metal) = crate::data::pick(&mut self.play_rng, &r.finds);
            let mut find = Find::plain(kind);
            find.make = Some(metal);
            let id = self.put(find, ItemLocation::Ground(at)).expect("dig site");
            words()
                .found
                .replace("{item}", &self.item(id).display_name())
        } else {
            words().empty.clone()
        };
        events.push(Event::Message(text));
    }

    pub(crate) fn mark_dug_entrance(&mut self, at: GridPos, events: &mut Vec<Event>) {
        self.levels[at.level].remember_at(at.x, at.y);
        events.push(Event::Message(
            words()
                .opened
                .replace("{x}", &at.x.to_string())
                .replace("{y}", &at.y.to_string()),
        ));
    }

    /// Smoke fixture. Keep the generated hill and its barrows. Cut the
    /// depth of one entrance so a single spell of work will finish it.
    pub fn qa_shovel(&mut self, what: &str) -> bool {
        let level = &self.levels[SURFACE];
        let clear = |p: GridPos| {
            self.is_passable(p)
                && self.actor_at(p).is_none()
                && level.cell(p.x, p.y).is_some_and(|c| !c.has_entities())
        };
        let at = match what {
            "side" => {
                let target = self.mounds.iter().find_map(|&(mouth, _)| {
                    let id = self.buried_door(mouth)?;
                    let mut p = mouth;
                    while matches!(level.tile(p.x, p.y), Tile::Mound(_)) {
                        p = p.offset(0, -1);
                    }
                    clear(p).then_some((id, p))
                });
                let Some((id, p)) = target else {
                    return false;
                };
                self.structures[id.0 as usize].base_turns = 100;
                self.no_wandering = true;
                p
            }
            "mouth" => {
                let side = self.player().pos.offset(0, 1);
                let Some(index) = self.zone_at(side).checked_sub(1) else {
                    return false;
                };
                let mouth = self.mounds[index as usize].0;
                if !self.is_remembered(mouth) || !self.is_passable(mouth) {
                    return false;
                }
                mouth.offset(0, 1)
            }
            "hill" => {
                let Some((center, radius)) = self.crown() else {
                    return false;
                };
                let Some(p) = (-12..=12)
                    .map(|dx| center.offset(dx, radius as i32))
                    .find(|&p| clear(p))
                else {
                    return false;
                };
                p
            }
            "survey" => {
                let surface = &mut self.levels[SURFACE];
                for i in 0..surface.cells.len() {
                    surface.remember(i);
                }
                return true;
            }
            _ => return false,
        };
        self.player_mut().pos = at;
        self.refresh_sight();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{gen::MoundState, Action};

    fn ready() -> World {
        let mut w = World::new_demo(7);
        w.no_wandering = true;
        for a in w.actors.iter_mut().skip(1) {
            a.alive = false;
        }
        w.spawn_item(
            ItemKind::Shovel,
            ItemLocation::Container(w.player_bag().unwrap()),
        )
        .unwrap();
        stand(&mut w, GridPos::new(SURFACE, 12, 17));
        w
    }

    fn stand(w: &mut World, at: GridPos) {
        w.player_mut().pos = at;
        w.refresh_sight();
    }

    #[test]
    fn every_edge_reaches_the_same_buried_door_and_marks_its_real_location() {
        let mut w = ready();
        // Clear weather reveals the whole hill as soon as one edge is
        // visible. In fog the far side is genuinely out of sight.
        let day = (1..)
            .find(|&d| w.weather_on(d) == crate::road::Weather::Fog)
            .unwrap();
        w.time = (day * (crate::light::DAY_TURNS + crate::light::NIGHT_TURNS) + 200)
            * crate::schedule::TURN;
        for actor in &mut w.actors {
            actor.next_time = w.time;
        }
        let (index, &(mouth, _)) = w
            .mounds
            .iter()
            .enumerate()
            .find(|(_, (_, state))| *state == MoundState::Buried)
            .unwrap();
        let id = w.buried_door(mouth).unwrap();
        // The practice mound is unnumbered. Test the generated field's
        // numbered zones on the same mound for the second half of the job.
        let edges = [
            (mouth.offset(-3, -4), (-1, 0)),
            (mouth.offset(4, -4), (1, 0)),
            (mouth.offset(2, 0), (0, 1)),
            (mouth.offset(0, -7), (0, -1)),
        ];
        let mut total = 0;
        for (i, (piece, (dx, dy))) in edges.into_iter().enumerate() {
            if i == 2 {
                for y in mouth.y - 7..=mouth.y {
                    for x in mouth.x - 3..=mouth.x + 4 {
                        w.levels[SURFACE].set_zone(x, y, (index + 1) as u16);
                    }
                }
            }
            stand(&mut w, piece.offset(dx, dy));
            assert_eq!(w.dig_label(piece), Some(words().mound.as_str()));
            let events = w.perform(Action::Dig(piece));
            assert_eq!(events.iter().any(|e| matches!(e, Event::Check(_))), i == 0);
            assert_eq!(w.task().unwrap().target, Some(id));
            assert_eq!(w.task().unwrap().job, Job::DigOut);
            let progress = w.task_progress().unwrap();
            if i == 0 {
                total = progress.total;
            }
            assert_eq!((progress.done, progress.total), (i as u32 + 1, total));
            w.perform(Action::Stop);
        }
        // Complete the last turn at the far side, behind the mound.
        let north = mouth.offset(0, -7);
        assert!(!w.is_visible(mouth));
        w.structures[id.0 as usize].work_done = total - 1;
        w.perform(Action::Dig(north));
        assert!(w.task().is_none() && w.is_passable(mouth) && w.is_remembered(mouth));
        assert!(!w.is_passable(north) && !w.can_dig(north));
        assert!(w.dug.is_empty());
    }

    #[test]
    fn earth_work_can_be_stopped_and_saved_and_each_square_pays_at_most_once() {
        let mut w = ready();
        let at = w.player().pos;
        assert!(w.interactions_at(at).is_empty());
        assert!(w.can_dig(at));
        let action = Action::Dig(at);
        w.perform(action);
        assert_eq!(w.task_progress().unwrap().done, 1);
        w.perform(Action::Stop);
        assert!(w.task().is_none() && w.dug.is_empty() && w.can_dig(at));
        let stamina = w.player().stamina;
        w.perform(action);
        let saved = postcard::to_allocvec(&w).unwrap();
        let mut resumed: World = postcard::from_bytes(&saved).unwrap();
        resumed.refresh_sight();
        assert_eq!(resumed.task_progress(), w.task_progress());
        for _ in 0..100 {
            if w.task().is_none() {
                break;
            }
            assert_eq!(
                resumed.perform(Action::Continue),
                w.perform(Action::Continue)
            );
        }
        assert!(w.task().is_none() && w.player().stamina < stamina);
        assert_eq!(w.dug, [at]);
        assert_eq!(resumed.dug, w.dug);
        assert!(!w.can_dig(at));
        let before = (w.turn(), w.play_rng.clone(), w.items.len());
        assert!(w
            .perform(action)
            .contains(&Event::Message(words().spent.clone())));
        assert_eq!(before, (w.turn(), w.play_rng.clone(), w.items.len()));
    }

    #[test]
    fn a_rare_find_lies_on_the_ground_for_normal_pickup() {
        let mut w = ready();
        let at = w.player().pos;
        w.play_rng = (0..10_000)
            .map(crate::rng::Rng::new)
            .find(|r| r.clone().percent(rules().chance))
            .unwrap();
        let carried = w.carried_items();
        w.finish_dig(at, &mut Vec::new());
        let cell = w.current_level().cell(at.x, at.y).unwrap();
        assert_eq!(cell.items.len(), 1);
        let item = w.item(cell.items[0]);
        assert!(rules()
            .finds
            .iter()
            .any(|((k, m), _)| *k == item.kind && Some(*m) == item.make));
        assert_eq!(carried, w.carried_items());
        assert!(!w.can_dig(at));
    }

    #[test]
    fn shovel_reach_terrain_and_camp_limit_the_command_without_spending_time() {
        let mut w = ready();
        let here = w.player().pos;
        let near = here.offset(1, 0);
        let start = w.turn();
        for p in [here.offset(2, 0), GridPos::new(1, here.x, here.y)] {
            assert!(!w.can_dig(p));
            w.perform(Action::Dig(p));
        }
        for tile in [
            Tile::Water { deep: false },
            Tile::StairsDown,
            Tile::StoneFloor { variant: 1 },
        ] {
            w.levels[here.level].set_tile(near.x, near.y, tile);
            assert!(!w.can_dig(near));
            w.perform(Action::Dig(near));
        }
        w.levels[here.level].set_tile(near.x, near.y, Tile::EarthFloor);
        assert!(w.can_dig(near));
        w.spawn_structure(StructureKind::Chest, near);
        assert!(!w.can_dig(near));
        w.build_camp(here.offset(0, 2));
        w.start_at_camp(0);
        assert!(!w.can_dig(w.player().pos));
        stand(&mut w, here);
        let shovel = w.best_tool(ItemKind::Shovel).unwrap().0;
        w.destroy_item(shovel);
        assert!(!w.can_dig(here));
        assert!(w
            .perform(Action::Dig(here))
            .contains(&Event::Message(words().shovel.clone())));
        assert_eq!(w.turn(), start);
        assert!(w.dug.is_empty());
    }
}
