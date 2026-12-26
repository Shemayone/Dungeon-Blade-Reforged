//! Light: what burns, how far it shines, the sun, and what the looter can
//! see by it.
//!
//! Underground there is no light but what is carried in. A light source
//! lights the cells it can see within its radius, brightest next to it.
//! On the surface the sun lights everything by day and nothing by night.
//! The looter sees a cell when it is in their line of sight and lit, and
//! always sees the cells right next to them.

use crate::entity::{ItemId, ItemKind, ItemLocation, OpenState, StructureKind};
use crate::fov;
use crate::geom::GridPos;
use crate::schedule::TURN;
use crate::tile::Tile;
use crate::world::World;

/// Turns of daylight in a day.
pub const DAY_TURNS: u64 = 3600;
/// Turns of darkness that follow.
pub const NIGHT_TURNS: u64 = 5040;
/// Turns at the end of the day over which the light fails.
pub const DUSK_TURNS: u64 = 120;
/// Brightness of full daylight, and the top of the brightness scale.
pub const FULL_LIGHT: u8 = 10;
/// Cells of dim light beyond a flame's bright radius.
pub const DIM_RING: i32 = 2;

/// Cells a burning brazier lights brightly.
pub const BRAZIER_LIGHT: i32 = 4;
/// Brightness at or below this is dim: enough to see by, not to see well.
pub const DIM_LIGHT: u8 = DIM_RING as u8;
/// How far the looter makes things out on the surface on a dark night.
pub const NIGHT_SIGHT: i32 = 2;
/// Fuel left at which the looter is warned, in turns.
pub const FUEL_WARNINGS: [u32; 2] = [60, 20];
/// How far the looter can make things out, however bright it is.
pub const SIGHT_RADIUS: i32 = 24;

impl ItemKind {
    /// How many cells a burning item of this kind lights brightly, or
    /// `None` if it is not a light source. Dim light reaches
    /// [`DIM_RING`] cells further.
    pub fn light_radius(self) -> Option<i32> {
        match self {
            ItemKind::Torch => Some(5),
            ItemKind::OilLamp => Some(4),
            ItemKind::GraveLamp => Some(3),
            ItemKind::WatchCandle => Some(2),
            _ => None,
        }
    }

    /// Turns a fresh or freshly filled light source burns.
    pub fn burn_turns(self) -> u32 {
        match self {
            ItemKind::Torch => 360,
            ItemKind::OilLamp => 1440,
            ItemKind::GraveLamp => 720,
            ItemKind::WatchCandle => 150,
            _ => 0,
        }
    }

    /// True if it burns up and is gone, false if it can be refilled.
    pub fn burns_away(self) -> bool {
        matches!(self, ItemKind::Torch | ItemKind::WatchCandle)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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

/// The source of a local light, including its dim outer ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Light {
    pub pos: GridPos,
    pub reach: i32,
    pub kind: LightKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightKind {
    Flame,
    Lamp,
    Corpse,
}

impl Light {
    /// Brightness at a cell reached by this light.
    pub fn brightness(self, cell: GridPos) -> u8 {
        (self.reach - cell.distance(self.pos) as i32 + 1).clamp(1, FULL_LIGHT as i32) as u8
    }
}

/// What the looter sees right now on the level they are on, and how
/// bright each cell is. Rebuilt after every action.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sight {
    pub level: usize,
    width: i32,
    height: i32,
    visible: Vec<bool>,
    light: Vec<u8>,
}

impl Sight {
    /// How many cells are seen.
    pub fn seen(&self) -> usize {
        self.visible.iter().filter(|v| **v).count()
    }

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
        cell.tile.is_opaque()
            || self.smoky(pos)
            || self.village_hides(pos).unwrap_or_else(|| {
                cell.structures
                    .iter()
                    .any(|s| self.structure(*s).blocks_sight())
            })
    }

    /// Brightness of the sky over a level: the sun on the surface, nothing
    /// below ground.
    pub fn ambient_light(&self, level: usize) -> u8 {
        if self.is_open_sky(level) {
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
            .filter(|(_, item)| item.lit || item.shines())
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
            .filter(|i| self.item(*i).lit || self.item(*i).shines())
            .max_by_key(|i| self.item(*i).fuel)
    }

    /// Cast the local lights on the current level. Sight and sprite shading
    /// share exactly the same shadows. A cell can be visited more than once
    /// by the same light where shadowcasting quadrants meet.
    pub fn cast_lights(&self, mut mark: impl FnMut(GridPos, Light)) {
        let here = self.player().pos;
        if self.darkened() && !self.is_open_sky(here.level) {
            return;
        }
        let mut cast = |pos: GridPos, radius: i32, kind| {
            let light = Light {
                pos,
                reach: radius + DIM_RING,
                kind,
            };
            fov::field_of_view(
                (pos.x, pos.y),
                light.reach,
                |x, y| self.blocks_sight(GridPos::new(here.level, x, y)),
                |x, y| {
                    let cell = GridPos::new(here.level, x, y);
                    if !self.arcane_dark(cell) {
                        mark(cell, light);
                    }
                },
            );
        };

        for (item, pos) in self.light_sources() {
            if pos.level != here.level {
                continue;
            }
            if let Some(radius) = self.flame_radius(item) {
                let kind = if crate::oddments::is_lamp(self.item(item).kind)
                    || self.item(item).kind == ItemKind::LampbearersHelm
                {
                    LightKind::Lamp
                } else {
                    LightKind::Flame
                };
                cast(pos, radius, kind);
            }
        }
        if self.corpse_light() {
            cast(here, crate::rite::rites().light_radius, LightKind::Corpse);
        }
        if let Some(radius) = self.orb_radius() {
            cast(here, radius, LightKind::Corpse);
        }
        for fire in self.fires().iter().chain(self.small_fires()) {
            if fire.pos.level == here.level {
                cast(
                    fire.pos,
                    crate::brew::recipes().fire_light,
                    LightKind::Flame,
                );
            }
        }
        for (pos, radius, kind) in self.village_lights() {
            if pos.distance(here) as i32 <= SIGHT_RADIUS + radius + DIM_RING {
                cast(pos, radius, kind);
            }
        }
        if let Some(pos) = self.home_light().filter(|p| p.distance(here) < 40) {
            cast(pos, 2, LightKind::Lamp);
        }
        if let Some((pos, radius)) = self.guest_light().filter(|l| l.0.level == here.level) {
            cast(pos, radius, LightKind::Flame);
        }
        for (pos, radius) in self.wanderers_fires() {
            if pos.distance(here) as i32 <= SIGHT_RADIUS + radius + DIM_RING {
                cast(pos, radius, LightKind::Flame);
            }
        }
        // Only nearby braziers and torchbearers can affect sight.
        let nearby = |pos: GridPos, radius| {
            let limit = SIGHT_RADIUS + radius + DIM_RING;
            pos.level == here.level
                && (pos.x - here.x).abs() <= limit
                && (pos.y - here.y).abs() <= limit
        };
        for (pos, radius) in self.walking_fires() {
            if nearby(pos, radius) {
                cast(pos, radius, LightKind::Flame);
            }
        }
        for (index, st) in self.structures.iter().enumerate() {
            if let Some(radius) = self.dweller_light(st.kind).filter(|_| !st.gone) {
                if nearby(st.pos, radius) {
                    cast(st.pos, radius, LightKind::Lamp);
                }
            }
            if let Some(radius) = self.camp_fire_light(crate::StructureId(index as u32)) {
                if nearby(st.pos, radius) {
                    cast(st.pos, radius, LightKind::Flame);
                }
            }
            if st.kind == StructureKind::Brazier && !st.gone {
                let enchantment = self.eternal_brazier(crate::StructureId(index as u32));
                let radius = enchantment.unwrap_or(BRAZIER_LIGHT);
                if (enchantment.is_some() || st.state == OpenState::Open) && nearby(st.pos, radius)
                {
                    cast(st.pos, radius, LightKind::Flame);
                }
            }
        }
        if let Some(radius) = ItemKind::Torch.light_radius() {
            for pos in self.gang_lights().into_iter().chain(self.hired_lights()) {
                if nearby(pos, radius) {
                    cast(pos, radius, LightKind::Flame);
                }
            }
        }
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
        if let Some((at, _)) = self.arcane().dark {
            let radius = crate::arcane::dark_radius();
            for y in at.y - radius..=at.y + radius {
                for x in at.x - radius..=at.x + radius {
                    if let Some(i) = index(x, y) {
                        if self.arcane_dark(GridPos::new(here.level, x, y)) {
                            light[i] = 0;
                        }
                    }
                }
            }
        }
        self.cast_lights(|cell, source| {
            if let Some(i) = index(cell.x, cell.y) {
                light[i] = light[i].max(source.brightness(cell));
            }
        });

        let open_sky = self.is_open_sky(here.level);
        let reach_of_eye = self.sight_reach(here.level);
        let mut visible = vec![false; cells];
        fov::field_of_view((here.x, here.y), reach_of_eye, opaque, |x, y| {
            if let Some(i) = index(x, y) {
                let reach = if open_sky { NIGHT_SIGHT } else { 1 };
                let near = (x - here.x).abs() <= reach && (y - here.y).abs() <= reach;
                visible[i] = near || light[i] > 0;
            }
        });

        // A mound is a hill, not a wall: once any of it is in view its
        // whole shape is, though not what lies behind it. Fog hides the
        // rest of the hill.
        if open_sky && reach_of_eye == SIGHT_RADIUS {
            let level = &self.levels[here.level];
            let mut edge: Vec<(i32, i32)> = (0..cells)
                .filter(|&i| visible[i] && matches!(level.cells[i].tile, Tile::Mound(_)))
                .map(|i| (i as i32 % width, i as i32 / width))
                .collect();
            while let Some((x, y)) = edge.pop() {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let Some(i) = index(x + dx, y + dy) else {
                        continue;
                    };
                    if !visible[i] && matches!(level.cells[i].tile, Tile::Mound(_)) {
                        visible[i] = true;
                        edge.push((x + dx, y + dy));
                    }
                }
            }
        }

        // Grave-sight: what lies behind one course of stone is seen, lit
        // or not.
        if self.grave_sight() {
            let reach = crate::rite::rites().grave_reach as i32;
            for y in (here.y - reach)..=(here.y + reach) {
                for x in (here.x - reach)..=(here.x + reach) {
                    let Some(i) = index(x, y) else {
                        continue;
                    };
                    if visible[i] || !fov::in_radius(x - here.x, y - here.y, reach) {
                        continue;
                    }
                    let walls = line_between((here.x, here.y), (x, y))
                        .filter(|&(lx, ly)| opaque(lx, ly))
                        .count();
                    if walls <= 1 {
                        visible[i] = true;
                    }
                }
            }
        }

        // An owl's eyes find the floor and the walls with no light on them.
        // What the looter is seen by is another matter: `no_light_on_looter`.
        let owl = self.owl_reach();
        if owl > 0 {
            fov::field_of_view((here.x, here.y), owl, opaque, |x, y| {
                if let Some(i) = index(x, y) {
                    if !self.arcane_dark(GridPos::new(here.level, x, y)) {
                        visible[i] = true;
                        light[i] = light[i].max(DIM_LIGHT);
                    }
                }
            });
        }

        self.necro_sight(&mut visible);

        // The camp is home: all of it is known, and nothing in it hides.
        if self.at_camp() {
            visible.fill(true);
        }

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

    /// Whether no light falls on the looter, whatever their own eyes make
    /// of the dark.
    pub(crate) fn no_light_on_looter(&self) -> bool {
        let here = self.player().pos;
        if self.sight.brightness(here) == 0 {
            return true;
        }
        if self.owl_reach() == 0
            || self.sight.brightness(here) > DIM_LIGHT
            || self.ambient_light(here.level) > 0
        {
            return false;
        }
        let mut lit = false;
        self.cast_lights(|cell, _| lit |= cell == here);
        !lit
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
        // Damp or foul air burns a flame faster or slower.
        let rate = self
            .theme_rules_at(self.player().pos)
            .map_or(100, |r| r.light_burn);
        self.burn_carry += turns * rate;
        let turns = self.burn_carry / 100;
        self.burn_carry %= 100;
        if turns == 0 {
            return out;
        }
        // Wind on the open sky eats a bare flame; a lantern's is shut in.
        let windy = self.weather_at(self.player().pos, crate::road::Weather::Wind);
        let gust = crate::road::rules().wind_torch_percent;
        for (i, item) in self.items.iter_mut().enumerate() {
            if !item.lit || item.shines() {
                continue;
            }
            let burnt = if windy && item.kind == ItemKind::Torch {
                turns * gust / 100
            } else {
                turns
            };
            item.fuel = item.fuel.saturating_sub(burnt);
            if item.fuel == 0 {
                item.lit = false;
                out.push(ItemId(i as u32));
            }
        }
        out
    }
}

/// The cells strictly between two cells on a straight line.
fn line_between(from: (i32, i32), to: (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let steps = dx.abs().max(dy.abs());
    (1..steps).map(move |k| {
        let t = k as f32 / steps as f32;
        (
            from.0 + (dx as f32 * t).round() as i32,
            from.1 + (dy as f32 * t).round() as i32,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_has_light_dusk_and_night() {
        let (day, whole) = (DAY_TURNS, DAY_TURNS + NIGHT_TURNS);
        assert_eq!(day_phase(0), DayPhase::Morning);
        assert_eq!(day_phase(day / 2), DayPhase::Midday);
        assert_eq!(day_phase(day * 3 / 4), DayPhase::Afternoon);
        assert_eq!(day_phase(day - 100), DayPhase::Dusk);
        assert_eq!(day_phase(day), DayPhase::Night);
        assert_eq!(day_phase(whole - 1), DayPhase::Night);
        assert_eq!(day_phase(whole), DayPhase::Morning);

        assert_eq!(daylight(0), FULL_LIGHT);
        assert_eq!(daylight(day - DUSK_TURNS), FULL_LIGHT);
        assert_eq!(daylight(day - DUSK_TURNS / 2), 5);
        assert_eq!(daylight(day - 1), 1);
        assert_eq!(daylight(day), 0);
        assert_eq!(daylight(day + 300), 0);
        assert_eq!(daylight_left(200), day - 200);
        assert_eq!(daylight_left(day + 100), 0);
        // It only ever gets darker through the day.
        for t in 1..whole {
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
        assert!(
            w.is_visible(GridPos::new(0, 11, 11)),
            "the whole shape of a mound that is in view"
        );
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
        assert_eq!(w.turn(), 3, "striking a light with flint takes three turns");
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
    fn cast_light_follows_a_dropped_torch_and_respects_darkness() {
        let mut w = in_the_barrow();
        let torch = light_up(&mut w);
        let floor = w.player().pos;
        w.perform(Action::MoveItem(torch, ItemDest::Ground));
        w.perform(Action::Move(Dir8::N));
        let here = w.player().pos;
        assert_ne!(here, floor);
        let mut found = false;
        w.cast_lights(|cell, source| {
            if cell == here {
                assert_eq!(source.pos, floor);
                assert_eq!(source.kind, LightKind::Flame);
                assert_eq!(source.brightness(cell), w.sight().brightness(cell));
                found = true;
            }
        });
        assert!(found);
        w.sorcery.dark_until = w.turn() + 1;
        w.refresh_sight();
        w.cast_lights(|_, _| panic!("the reversal should suppress every source"));
        assert_eq!(w.sight().brightness(here), 0);
    }

    #[test]
    fn a_torch_burns_out_and_another_is_lit_from_the_pack() {
        let mut w = in_the_barrow();
        let first = light_up(&mut w);
        // The turns spent lighting it have already burnt three off.
        assert_eq!(w.item(first).fuel, 357);
        let mut log = Vec::new();
        for _ in 0..356 {
            log.extend(w.perform(Action::Wait));
        }
        let log = messages(&log);
        assert!(log.contains(&"Your torch is burning low: 60 turns left."));
        assert!(log.contains(&"Your torch is burning low: 20 turns left."));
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
        assert_eq!(w.item(torch).fuel, 360 - 5, "it burns on the ground too");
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
        for _ in 0..1440 {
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
        assert_eq!(w.item(lamp).fuel, 1440);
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
        assert_eq!(visible_count(&w), 25, "two cells around on a dark night");
        // A torch works up here too.
        light_up(&mut w);
        assert!(visible_count(&w) > 60);
    }
}
