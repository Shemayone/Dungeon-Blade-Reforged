//! Light: what burns, how far it shines, the sun, and what the looter can
//! see by it.
//!
//! Underground there is no light but what is carried in. A light source
//! lights the cells it can see within its radius, brightest next to it.
//! On the surface the sun lights everything by day and nothing by night.
//! The looter sees a cell when it is in their line of sight and lit, and
//! always sees the cells right next to them.

use crate::entity::{ItemId, ItemKind, ItemLocation};
use crate::fov;
use crate::geom::GridPos;
use crate::schedule::TURN;
use crate::world::World;

/// Turns of daylight in a day.
pub const DAY_TURNS: u64 = 1200;
/// Turns of darkness that follow.
pub const NIGHT_TURNS: u64 = 600;
/// Turns at the end of the day over which the light fails.
pub const DUSK_TURNS: u64 = 120;
/// Brightness of full daylight, and the top of the brightness scale.
pub const FULL_LIGHT: u8 = 10;
/// How far the looter can make things out, however bright it is.
pub const SIGHT_RADIUS: i32 = 24;

impl ItemKind {
    /// How many cells a burning item of this kind lights, or `None` if it
    /// is not a light source.
    pub fn light_radius(self) -> Option<i32> {
        match self {
            ItemKind::Torch => Some(5),
            ItemKind::OilLamp => Some(6),
            _ => None,
        }
    }

    /// Turns a fresh or freshly filled light source burns.
    pub fn burn_turns(self) -> u32 {
        match self {
            ItemKind::Torch => 300,
            ItemKind::OilLamp => 600,
            _ => 0,
        }
    }

    /// True if it burns up and is gone, false if it can be refilled.
    pub fn burns_away(self) -> bool {
        self == ItemKind::Torch
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayPhase {
    Morning,
    Midday,
    Afternoon,
    Dusk,
    Night,
}

impl DayPhase {
    pub fn name(self) -> &'static str {
        match self {
            Self::Morning => "Morning",
            Self::Midday => "Midday",
            Self::Afternoon => "Afternoon",
            Self::Dusk => "Dusk",
            Self::Night => "Night",
        }
    }
}

/// Turn within the current day, counted from dawn.
pub fn turn_of_day(turn: u64) -> u64 {
    turn % (DAY_TURNS + NIGHT_TURNS)
}

pub fn day_phase(turn: u64) -> DayPhase {
    let t = turn_of_day(turn);
    if t >= DAY_TURNS {
        DayPhase::Night
    } else if t >= DAY_TURNS - DUSK_TURNS {
        DayPhase::Dusk
    } else if t >= DAY_TURNS * 2 / 3 {
        DayPhase::Afternoon
    } else if t >= DAY_TURNS / 3 {
        DayPhase::Midday
    } else {
        DayPhase::Morning
    }
}

/// Turns until the sun is gone, 0 at night.
pub fn daylight_left(turn: u64) -> u64 {
    DAY_TURNS.saturating_sub(turn_of_day(turn))
}

/// Brightness of the open sky, 0 (night) to [`FULL_LIGHT`].
pub fn daylight(turn: u64) -> u8 {
    let left = daylight_left(turn);
    if left >= DUSK_TURNS {
        FULL_LIGHT
    } else {
        // Fails evenly through dusk, and is 0 only once night has come.
        (left * FULL_LIGHT as u64).div_ceil(DUSK_TURNS) as u8
    }
}

/// What the looter sees right now on the level they are on, and how
/// bright each cell is. Rebuilt after every action.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sight {
    pub level: usize,
    width: i32,
    height: i32,
    visible: Vec<bool>,
    light: Vec<u8>,
}

impl Sight {
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.width && y < self.height)
            .then(|| (y * self.width + x) as usize)
    }

    /// True if the looter sees this cell now.
    pub fn is_visible(&self, pos: GridPos) -> bool {
        pos.level == self.level && self.index(pos.x, pos.y).is_some_and(|i| self.visible[i])
    }

    /// Brightness of a cell, 0 (dark) to [`FULL_LIGHT`].
    pub fn brightness(&self, pos: GridPos) -> u8 {
        if pos.level != self.level {
            return 0;
        }
        self.index(pos.x, pos.y).map_or(0, |i| self.light[i])
    }
}

impl World {
    /// True if a cell stops sight: rock, walls, mounds and shut doors.
    pub fn blocks_sight(&self, pos: GridPos) -> bool {
        let Some(cell) = self
            .levels
            .get(pos.level)
            .and_then(|l| l.cell(pos.x, pos.y))
        else {
            return true;
        };
        !cell.tile.is_walkable()
            || cell
                .structures
                .iter()
                .any(|s| self.structure(*s).blocks_movement())
    }

    /// Brightness of the sky over a level: the sun on the surface, nothing
    /// below ground.
    pub fn ambient_light(&self, level: usize) -> u8 {
        if level == 0 {
            daylight(self.turn())
        } else {
            0
        }
    }

    /// Every burning item that is out in the open, with the cell it is on:
    /// in the looter's hands or lying on the ground.
    pub fn light_sources(&self) -> Vec<(ItemId, GridPos)> {
        self.items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.lit)
            .filter_map(|(i, item)| {
                let pos = match item.location {
                    ItemLocation::Ground(pos) => pos,
                    ItemLocation::Equipped(_) => self.player().pos,
                    ItemLocation::Container(_) | ItemLocation::Gone => return None,
                };
                Some((ItemId(i as u32), pos))
            })
            .collect()
    }

    /// The burning item the looter carries with the most turns left.
    pub fn carried_light(&self) -> Option<ItemId> {
        self.player()
            .equipment
            .iter()
            .flatten()
            .copied()
            .filter(|i| self.item(*i).lit)
            .max_by_key(|i| self.item(*i).fuel)
    }

    /// Rebuilds what the looter sees and marks it as remembered.
    pub fn refresh_sight(&mut self) {
        let here = self.player().pos;
        let level = &self.levels[here.level];
        let (width, height) = (level.width, level.height);
        let cells = (width * height) as usize;
        let index = |x: i32, y: i32| {
            (x >= 0 && y >= 0 && x < width && y < height).then(|| (y * width + x) as usize)
        };
        let opaque = |x: i32, y: i32| self.blocks_sight(GridPos::new(here.level, x, y));

        // Light: the sky everywhere, then each flame over what it can see.
        let mut light = vec![self.ambient_light(here.level); cells];
        for (item, pos) in self.light_sources() {
            if pos.level != here.level {
                continue;
            }
            let Some(radius) = self.item(item).kind.light_radius() else {
                continue;
            };
            fov::field_of_view((pos.x, pos.y), radius, opaque, |x, y| {
                if let Some(i) = index(x, y) {
                    let far = GridPos::new(pos.level, x, y).distance(pos) as i32;
                    let level = (radius - far + 1).clamp(1, FULL_LIGHT as i32) as u8;
                    light[i] = light[i].max(level);
                }
            });
        }

        let mut visible = vec![false; cells];
        fov::field_of_view((here.x, here.y), SIGHT_RADIUS, opaque, |x, y| {
            if let Some(i) = index(x, y) {
                let near = (x - here.x).abs() <= 1 && (y - here.y).abs() <= 1;
                visible[i] = near || light[i] > 0;
            }
        });

        let level = &mut self.levels[here.level];
        for (i, seen) in visible.iter().enumerate() {
            if *seen {
                level.remember(i);
            }
        }
        self.sight = Sight {
            level: here.level,
            width,
            height,
            visible,
            light,
        };
    }

    /// True if the looter sees this cell now.
    pub fn is_visible(&self, pos: GridPos) -> bool {
        self.sight.is_visible(pos)
    }

    /// True if the looter has ever seen this cell.
    pub fn is_remembered(&self, pos: GridPos) -> bool {
        self.levels
            .get(pos.level)
            .is_some_and(|l| l.is_remembered(pos.x, pos.y))
    }

    pub fn sight(&self) -> &Sight {
        &self.sight
    }

    /// Burns every lit item for the time between two clock readings.
    /// Returns the items that went out.
    pub(crate) fn burn(&mut self, from: u64, to: u64) -> Vec<ItemId> {
        let turns = (to / TURN - from / TURN) as u32;
        let mut out = Vec::new();
        if turns == 0 {
            return out;
        }
        for (i, item) in self.items.iter_mut().enumerate() {
            if !item.lit {
                continue;
            }
            item.fuel = item.fuel.saturating_sub(turns);
            if item.fuel == 0 {
                item.lit = false;
                out.push(ItemId(i as u32));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_has_light_dusk_and_night() {
        assert_eq!(day_phase(0), DayPhase::Morning);
        assert_eq!(day_phase(500), DayPhase::Midday);
        assert_eq!(day_phase(900), DayPhase::Afternoon);
        assert_eq!(day_phase(1100), DayPhase::Dusk);
        assert_eq!(day_phase(1200), DayPhase::Night);
        assert_eq!(day_phase(1799), DayPhase::Night);
        assert_eq!(day_phase(1800), DayPhase::Morning);

        assert_eq!(daylight(0), FULL_LIGHT);
        assert_eq!(daylight(1080), FULL_LIGHT);
        assert_eq!(daylight(1140), 5);
        assert_eq!(daylight(1199), 1);
        assert_eq!(daylight(1200), 0);
        assert_eq!(daylight(1500), 0);
        assert_eq!(daylight_left(200), 1000);
        assert_eq!(daylight_left(1300), 0);
        // It only ever gets darker through the day.
        for t in 1..1800 {
            assert!(daylight(t) <= daylight(t - 1));
        }
    }

    use crate::action::{Action, ItemDest};
    use crate::entity::EquipSlot;
    use crate::geom::Dir8;
    use crate::world::{Event, Interaction, InteractionTarget};

    /// The demo world with the looter standing in the hall of the first
    /// barrow, two steps in from the stairs at (10, 13).
    fn in_the_barrow() -> World {
        let mut w = World::new_demo(5);
        w.player_mut().pos = GridPos::new(1, 10, 11);
        // The rat that lives here would be in the way.
        let rat = w.actor_at(GridPos::new(1, 10, 11));
        assert!(rat.is_some());
        w.player_mut().pos = GridPos::new(1, 10, 12);
        w.refresh_sight();
        w
    }

    fn visible_count(w: &World) -> usize {
        let level = w.current_level();
        let l = w.player().pos.level;
        (0..level.height)
            .flat_map(|y| (0..level.width).map(move |x| GridPos::new(l, x, y)))
            .filter(|p| w.is_visible(*p))
            .count()
    }

    fn light_up(w: &mut World) -> ItemId {
        let (item, what) = w.light_command().expect("something to light");
        assert_eq!(what, Interaction::Light);
        w.perform(Action::Interact(InteractionTarget::Item(item), what));
        assert!(w.item(item).lit);
        item
    }

    fn messages(events: &[Event]) -> Vec<&str> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_surface_is_bright_by_day() {
        let w = World::new_demo(5);
        assert_eq!(w.ambient_light(0), FULL_LIGHT);
        assert!(w.is_visible(GridPos::new(0, 5, 20)));
        assert_eq!(w.sight().brightness(GridPos::new(0, 5, 20)), FULL_LIGHT);
        // Not beyond the limit of sight, and not through a mound.
        assert!(!w.is_visible(GridPos::new(0, 5, 40)));
        assert!(
            w.is_visible(GridPos::new(0, 8, 8)),
            "the near face of a mound"
        );
        assert!(!w.is_visible(GridPos::new(0, 11, 11)), "inside the mound");
    }

    #[test]
    fn underground_is_black_without_a_light() {
        let w = in_the_barrow();
        assert_eq!(w.ambient_light(1), 0);
        // Only what is within arm's reach.
        assert_eq!(visible_count(&w), 9);
        assert!(w.is_visible(GridPos::new(1, 10, 11)));
        assert!(!w.is_visible(GridPos::new(1, 10, 10)));
        // And nothing can be done with what is not seen.
        assert!(w.interactions_at(GridPos::new(1, 10, 9)).is_empty());
    }

    #[test]
    fn a_torch_from_the_pack_lights_the_hall() {
        let mut w = in_the_barrow();
        let torch = light_up(&mut w);
        assert_eq!(w.item(torch).kind, ItemKind::Torch);
        assert_eq!(
            w.item(torch).location,
            ItemLocation::Equipped(EquipSlot::OffHand)
        );
        assert_eq!(w.carried_light(), Some(torch));
        assert_eq!(w.turn(), 1, "striking a light takes a turn");
        assert!(visible_count(&w) > 20);
        assert!(w.is_visible(GridPos::new(1, 10, 9)));
        // Brightest at the looter's feet, dimmer further off.
        let here = w.sight().brightness(w.player().pos);
        let there = w.sight().brightness(GridPos::new(1, 10, 9));
        assert!(here > there && there > 0, "{here} then {there}");
        // Nothing beyond the torch's reach.
        assert!(!w.is_visible(GridPos::new(1, 10, 1)));
    }

    #[test]
    fn what_was_seen_is_remembered_in_the_dark() {
        let mut w = in_the_barrow();
        let far = GridPos::new(1, 10, 9);
        assert!(!w.is_remembered(far));
        let torch = light_up(&mut w);
        assert!(w.is_remembered(far));
        w.perform(Action::Interact(
            InteractionTarget::Item(torch),
            Interaction::Snuff,
        ));
        assert!(!w.item(torch).lit);
        assert!(!w.is_visible(far));
        assert!(w.is_remembered(far));
        assert!(!w.is_remembered(GridPos::new(1, 50, 50)));
    }

    #[test]
    fn a_shut_door_stops_light_and_an_open_one_lets_it_through() {
        let mut w = in_the_barrow();
        let door_y = (8..14)
            .find(|&y| w.levels[1].tile(8, y) == crate::tile::Tile::Doorway)
            .unwrap();
        let door = w.levels[1].cell(8, door_y).unwrap().structures[0];
        w.player_mut().pos = GridPos::new(1, 9, door_y);
        light_up(&mut w);
        let beyond = GridPos::new(1, 7, door_y);
        assert!(w.is_visible(GridPos::new(1, 8, door_y)), "the door itself");
        assert!(!w.is_visible(beyond));
        w.interact(InteractionTarget::Structure(door), Interaction::Open);
        assert!(w.is_visible(beyond));
    }

    #[test]
    fn a_torch_burns_out_and_another_is_lit_from_the_pack() {
        let mut w = in_the_barrow();
        let first = light_up(&mut w);
        // The turn spent lighting it has already burnt one off.
        assert_eq!(w.item(first).fuel, 299);
        for _ in 0..298 {
            w.perform(Action::Wait);
        }
        assert_eq!(w.item(first).fuel, 1);
        assert!(w.item(first).lit);
        let events = w.perform(Action::Wait);
        assert!(messages(&events).contains(&"Your torch gutters and burns out."));
        assert_eq!(w.item(first).location, ItemLocation::Gone);
        assert_eq!(w.player().equipment[EquipSlot::OffHand.index()], None);
        assert_eq!(visible_count(&w), 9, "dark again");

        let second = light_up(&mut w);
        assert_ne!(second, first);
        assert_eq!(w.item(second).kind, ItemKind::Torch);
        assert!(visible_count(&w) > 20);
    }

    #[test]
    fn a_flame_goes_out_when_packed_and_burns_on_when_dropped() {
        let mut w = in_the_barrow();
        let torch = light_up(&mut w);
        w.perform(Action::MoveItem(torch, ItemDest::Ground));
        assert!(w.item(torch).lit);
        // Walk away from it: the cell it lies on stays lit and in view.
        let lit_cell = w.player().pos;
        w.perform(Action::Move(Dir8::N));
        w.perform(Action::Move(Dir8::N));
        assert!(w.sight().brightness(lit_cell) >= 5);
        assert_eq!(w.item(torch).fuel, 300 - 3, "it burns on the ground too");
        // Back, and into the pack with it.
        w.perform(Action::Move(Dir8::S));
        let bag = w.player_bag().unwrap();
        w.perform(Action::MoveItem(torch, ItemDest::Container(bag, None)));
        assert!(!w.item(torch).lit);
        assert_eq!(w.light_sources(), vec![]);
    }

    #[test]
    fn a_lamp_runs_dry_and_is_refilled_from_a_flask() {
        let mut w = in_the_barrow();
        let bag = w.player_bag().unwrap();
        let find = |w: &World, kind: ItemKind| {
            w.container(bag)
                .items()
                .into_iter()
                .map(|(i, _, _)| i)
                .find(|i| w.item(*i).kind == kind)
        };
        let lamp = find(&w, ItemKind::OilLamp).unwrap();
        let flask = find(&w, ItemKind::OilFlask).unwrap();
        w.perform(Action::Interact(
            InteractionTarget::Item(lamp),
            Interaction::Light,
        ));
        assert!(w.item(lamp).lit);
        let mut dry = false;
        for _ in 0..600 {
            let events = w.perform(Action::Wait);
            dry |= messages(&events).contains(&"The oil lamp runs dry and goes out.");
        }
        assert!(dry);
        assert!(!w.item(lamp).lit);
        assert_eq!(
            w.item(lamp).location,
            ItemLocation::Equipped(EquipSlot::OffHand),
            "an empty lamp is kept"
        );
        assert_eq!(w.light_interaction(lamp), Some(Interaction::Refill));
        w.perform(Action::Interact(
            InteractionTarget::Item(lamp),
            Interaction::Refill,
        ));
        assert_eq!(w.item(flask).location, ItemLocation::Gone);
        assert_eq!(w.item(lamp).fuel, 600);
        assert_eq!(w.light_interaction(lamp), Some(Interaction::Light));
        assert_eq!(find(&w, ItemKind::OilFlask), None);
    }

    #[test]
    fn lighting_needs_a_free_hand() {
        let mut w = in_the_barrow();
        // Sword in the main hand already; fill the other one.
        let bag = w.player_bag().unwrap();
        let lamp = w
            .container(bag)
            .items()
            .into_iter()
            .map(|(i, _, _)| i)
            .find(|i| w.item(*i).kind == ItemKind::OilLamp)
            .unwrap();
        assert!(w.equip(lamp, EquipSlot::OffHand));
        let torch = w
            .container(bag)
            .items()
            .into_iter()
            .map(|(i, _, _)| i)
            .find(|i| w.item(*i).kind == ItemKind::Torch)
            .unwrap();
        let events = w.perform(Action::Interact(
            InteractionTarget::Item(torch),
            Interaction::Light,
        ));
        assert_eq!(
            messages(&events),
            vec!["You need a free hand to hold the torch."]
        );
        assert_eq!(w.turn(), 0);
        // The light key prefers what is already in hand.
        assert_eq!(w.light_command(), Some((lamp, Interaction::Light)));
    }

    #[test]
    fn night_falls_on_the_surface() {
        let mut w = World::new_demo(5);
        let far = GridPos::new(0, 5, 20);
        let mut log = Vec::new();
        for _ in 0..DAY_TURNS {
            log.extend(w.perform(Action::Wait));
        }
        let log = messages(&log);
        assert!(log.contains(&"The sun is low. Dusk is coming on."));
        assert!(log.contains(&"Night falls over the barrows."));
        assert_eq!(w.ambient_light(0), 0);
        assert!(!w.is_visible(far));
        assert!(w.is_remembered(far));
        assert_eq!(visible_count(&w), 9);
        // A torch works up here too.
        light_up(&mut w);
        assert!(visible_count(&w) > 60);
    }
}
