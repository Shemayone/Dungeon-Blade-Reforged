//! The menu a right click opens over a thing: what it is good for first,
//! then where it can be put. Every line is an [`Action`] the rules
//! already know, with a note on what it does or why it cannot be done
//! now. The words are in `data/text/menu.ron`.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::action::{Action, ItemDest};
use crate::camp::Prop;
use crate::carry::{Burden, PickupLoad};
use crate::check;
use crate::container::ContainerId;
use crate::entity::{EquipSlot, ItemId, ItemKind, ItemLocation, OpenState, StructureKind};
use crate::geom::GridPos;
use crate::liquids::LiquidAction;
use crate::ritual::RitualAction;
use crate::ritual_kit::KitAction;
use crate::rules::Skill;
use crate::tile::Tile;
use crate::world::{Interaction, InteractionTarget, World};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MenuWords {
    main_hand: String,
    off_hand: String,
    wear: String,
    sling: String,
    bag: String,
    no_room: String,
    belt: String,
    belt_note: String,
    storage: String,
    split: String,
    turn: String,
    drop: String,
    examine: String,
    load: LoadWords,
    light: String,
    light_note: String,
    snuff: String,
    snuff_note: String,
    refill: String,
    refill_note: String,
    pour_oil: String,
    pour_oil_note: String,
    no_lamp: String,
    bandage: String,
    treat_note: String,
    unhurt: String,
    poisoned: String,
    pressed: String,
    too_few: String,
    judge: String,
    judge_note: String,
    judged: String,
    open: String,
    open_note: String,
    study: String,
    study_note: String,
    pub yourself: String,
    pub water: String,
    pub ground: String,
    pub nothing: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LoadWords {
    line: String,
    now: String,
    take: String,
    all: String,
    bag: String,
    sack: String,
    belt: String,
    equip: String,
    drop: String,
    partial: String,
    intact: String,
    estimate: String,
    no_room: String,
    easy: String,
    slow: String,
    haul: String,
    pinned: String,
    agility: String,
    steady: String,
    check: String,
}

static WORDS: LazyLock<MenuWords> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/menu.ron")).expect("data/text/menu.ron")
});

pub fn words() -> &'static MenuWords {
    &WORDS
}

/// One line of the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuLine {
    pub label: String,
    /// What it does, or why it cannot be done now.
    pub note: String,
    pub live: bool,
    pub act: Action,
}

impl MenuLine {
    pub(crate) fn new(
        label: impl Into<String>,
        note: impl Into<String>,
        live: bool,
        act: Action,
    ) -> Self {
        Self {
            label: label.into(),
            note: note.into(),
            live,
            act,
        }
    }
}

/// What is eaten or drunk where it lies, without packing it first.
fn taken_on_the_spot(kind: ItemKind) -> bool {
    matches!(
        kind,
        ItemKind::Rations
            | ItemKind::RawMeat
            | ItemKind::RoastMeat
            | ItemKind::RawFish
            | ItemKind::RoastFish
            | ItemKind::Berries
            | ItemKind::Mushrooms
            | ItemKind::FieldGreens
            | ItemKind::SmokedMeat
            | ItemKind::Honeycomb
            | ItemKind::Waterskin
            | ItemKind::WoodenMug
            | ItemKind::BeerSkin
            | ItemKind::HealingDraught
            | ItemKind::Antidote
            | ItemKind::FlaskOfSpirits
            | ItemKind::CalmingDraught
            | ItemKind::Vial
            | ItemKind::PotionFlask
    )
}

/// The one thing an action is done with, where it names one. A row of
/// the B or Z list whose action is about a thing shows on that thing's
/// menu. An action between two vessels belongs here under the one poured
/// from, with a row for each vessel it could go into.
fn about(act: Action) -> Option<ItemId> {
    match act {
        Action::Mend(i)
        | Action::StudySpell(i, _)
        | Action::Liquid(LiquidAction::Fill(i, _))
        | Action::Liquid(LiquidAction::Pour(i))
        | Action::Liquid(LiquidAction::Throw(i, _))
        | Action::Ritual(RitualAction::Kit(KitAction::Salvage(i))) => Some(i),
        Action::Potion(act) => Some(act.item()),
        _ => None,
    }
}

impl World {
    /// Whether a thing can be used from where it is: anything carried,
    /// and food and drink within reach.
    pub(crate) fn usable_here(&self, id: ItemId) -> bool {
        self.carried_items().contains(&id)
            || (taken_on_the_spot(self.item(id).kind) && self.item_in_reach(id))
    }

    /// Everything that can be done with a thing in reach. `beside` is
    /// the storage shown next to the pack, if any.
    pub fn item_menu(&self, id: ItemId, beside: Option<ContainerId>) -> Vec<MenuLine> {
        let mut lines = self.item_uses(id);
        if self.item_in_reach(id) {
            self.places_for(id, beside, &mut lines);
        }
        lines.push(MenuLine::new(
            &WORDS.examine,
            "",
            true,
            Action::Interact(InteractionTarget::Item(id), Interaction::Examine),
        ));
        lines
    }

    /// What a thing in reach is good for: to eat, drink, light, read,
    /// throw. A use that is barred now is kept, with the reason.
    pub fn item_uses(&self, id: ItemId) -> Vec<MenuLine> {
        let t = &*WORDS;
        let item = self.item(id);
        let carried = self.carried_items().contains(&id);
        let mut lines = Vec::new();
        if self.usable_here(id) {
            if let Some((label, note, live)) = self.use_label(id) {
                lines.push(MenuLine::new(label, note, live, Action::UseItem(id)));
            }
        }
        if self.item_in_reach(id) {
            if let Some(what) = self.light_interaction(id) {
                let (label, note) = match what {
                    Interaction::Light => (&t.light, &t.light_note),
                    Interaction::Snuff => (&t.snuff, &t.snuff_note),
                    _ => (&t.refill, &t.refill_note),
                };
                lines.push(MenuLine::new(
                    label,
                    note.replace("{turns}", &item.fuel.to_string()),
                    true,
                    Action::Interact(InteractionTarget::Item(id), what),
                ));
            }
        }
        lines.extend(self.pouring_lines(id));
        lines.extend(self.blade_lines(id));
        lines.extend(self.potion_lines(id));
        if !carried {
            return lines;
        }
        match item.kind {
            ItemKind::Bandage => lines.push(self.bandage_line()),
            ItemKind::OilFlask => {
                let lamp = self
                    .carried_items()
                    .into_iter()
                    .find(|&i| self.light_interaction(i) == Some(Interaction::Refill));
                let act = |i| Action::Interact(InteractionTarget::Item(i), Interaction::Refill);
                lines.push(match lamp {
                    Some(lamp) => MenuLine::new(&t.pour_oil, &t.pour_oil_note, true, act(lamp)),
                    None => MenuLine::new(&t.pour_oil, &t.no_lamp, false, act(id)),
                });
            }
            ItemKind::Testament if !item.read => {
                let judged = self.seal_judged(id);
                let rules = crate::testament::rules();
                lines.push(MenuLine::new(
                    &t.judge,
                    if judged { &t.judged } else { &t.judge_note }
                        .replace("{turns}", &rules.judge_turns.to_string()),
                    !judged,
                    Action::Judge(id),
                ));
                lines.push(MenuLine::new(
                    &t.open,
                    t.open_note
                        .replace("{turns}", &rules.read_turns.to_string()),
                    true,
                    Action::ReadTestament(id),
                ));
            }
            _ => {}
        }
        if let Some(rite) = item.rite {
            let bar = self.study_bar(id, rite);
            let live = bar.is_none();
            let note = bar.unwrap_or_else(|| {
                t.study_note
                    .replace("{difficulty}", rite.def().study().name())
            });
            lines.push(MenuLine::new(&t.study, note, live, Action::Study(id)));
        }
        // The lists behind B and Z know the rest of what a thing is for.
        let made = self.making_rows().into_iter().map(|r| {
            let wanted = about(r.act) == Some(id)
                || (r.act == Action::LaySalt && item.kind == ItemKind::GhostSalt);
            (wanted, r.label, r.note, r.live, r.act)
        });
        let magic = self
            .liquid_rows()
            .into_iter()
            .chain(self.magic_rows())
            .chain(self.kit_rows())
            .map(|r| (about(r.act) == Some(id), r.label, r.note, r.live, r.act));
        for (wanted, label, note, live, act) in made.chain(magic) {
            if wanted && !lines.iter().any(|l| l.act == act) {
                lines.push(MenuLine::new(label, note, live, act));
            }
        }
        lines
    }

    /// What a bandage would do now, and the odds of it.
    fn bandage_line(&self) -> MenuLine {
        let t = &*WORDS;
        let health = &self.player().health;
        let Some((job, difficulty, modifiers, turns, need)) = self.treatment() else {
            return MenuLine::new(&t.bandage, &t.unhurt, false, Action::Treat);
        };
        let have = self.bandages().len();
        let count = |n: usize| ItemKind::Bandage.counted(n as u32);
        let note = if health.poison.is_some()
            && !health.is_down()
            && self.best_tool(ItemKind::Antidote).is_some()
        {
            t.poisoned.clone()
        } else if !self.adjacent_enemies().is_empty() && !health.is_down() {
            t.pressed.clone()
        } else if have < need {
            t.too_few
                .replace("{need}", &count(need))
                .replace("{have}", &have.to_string())
        } else {
            let chance = check::chance(
                &self.player().character,
                Skill::Healing,
                difficulty,
                &modifiers,
            );
            let note = t
                .treat_note
                .replace("{difficulty}", difficulty.name())
                .replace("{chance}", &chance.to_string())
                .replace("{turns}", &turns.to_string())
                .replace("{need}", &count(need));
            return MenuLine::new(job, note, true, Action::Treat);
        };
        MenuLine::new(job, note, false, Action::Treat)
    }

    /// Only the effect of this load on foot. Wounds, terrain and gait can
    /// also change step time. Never promise that a bridge is safe to run on.
    fn load_line(&self, when: &str, load: u32) -> String {
        let t = &WORDS.load;
        let band = self.burden_at(load);
        let agility = match band.penalty() {
            0 => String::new(),
            penalty => t.agility.replace("{n}", &penalty.to_string()),
        };
        let pace = match band {
            Burden::Unburdened => &t.easy,
            Burden::Burdened => &t.slow,
            Burden::Overloaded => &t.haul,
            Burden::Pinned => &t.pinned,
        }
        .replace("{extra}", &(band.step_percent() - 100).to_string());
        let crossing = if band == Burden::Pinned {
            ""
        } else if band.can_creep_stone() {
            &t.steady
        } else {
            &t.check
        };
        let weight = |n: u32| (f64::from(n) / 10.).to_string();
        t.line
            .replace("{when}", when)
            .replace("{weight}", &weight(load))
            .replace("{limit}", &weight(self.carry_limit()))
            .replace("{band}", band.name())
            .replace("{pace}", &pace)
            .replace("{agility}", &agility)
            .replace("{bridge}", crossing)
            .trim_end()
            .to_owned()
    }

    pub fn current_load_note(&self) -> String {
        self.load_line(&WORDS.load.now, self.carried_weight())
    }

    fn pickup_note(&self, when: &str, projection: PickupLoad) -> String {
        let t = &WORDS.load;
        let Some(weight) = projection.weight else {
            return t.no_room.replace("{when}", when);
        };
        let mut when = when.to_string();
        if projection.partial {
            when = t.partial.replace("{when}", &when);
        }
        if projection.fragile {
            when = t.intact.replace("{when}", &when);
        }
        if projection.may_identify {
            when = t.estimate.replace("{when}", &when);
        }
        self.load_line(&when, weight)
    }

    /// The right-click menu only supplies items already offered by
    /// interactions_at. The ground command takes the topmost item first.
    pub fn ground_pickup_note(
        &self,
        target: InteractionTarget,
        action: Interaction,
    ) -> Option<String> {
        let t = &WORDS.load;
        match (target, action) {
            (InteractionTarget::Item(id), Interaction::Take)
                if matches!(self.item(id).location, ItemLocation::Ground(_))
                    && self.item_in_reach(id) =>
            {
                if self.item(id).kind == ItemKind::BurialCup {
                    return Some(crate::elven::line("full").into());
                }
                Some(self.pickup_note(
                    &t.take,
                    self.pickup_load(&[id], &self.carried_storages(), None, false),
                ))
            }
            (InteractionTarget::ItemsAt(pos), Interaction::TakeAll) => {
                let cell = self.levels.get(pos.level)?.cell(pos.x, pos.y)?;
                let ids: Vec<_> = cell.items.iter().rev().copied().collect();
                if !self.item_in_reach(*ids.first()?) {
                    return None;
                }
                Some(self.pickup_note(
                    &t.all,
                    self.pickup_load(&ids, &self.carried_storages(), None, true),
                ))
            }
            _ => None,
        }
    }

    /// The pack's Take all command transfers the open grid in order, or
    /// the ground from the bottom up, into the bag alone.
    pub fn pack_pickups(&self, storage: Option<ContainerId>) -> Vec<ItemId> {
        match storage {
            Some(c) => self
                .container(c)
                .items()
                .into_iter()
                .map(|(i, _, _)| i)
                .collect(),
            None => {
                let here = self.player().pos;
                self.current_level()
                    .cell(here.x, here.y)
                    .map(|cell| cell.items.clone())
                    .unwrap_or_default()
            }
        }
    }

    /// An urn in hand counts towards the load, even though automatic
    /// pickups never try to fill it. This also covers nested containers.
    fn carrying_container(&self, c: ContainerId) -> bool {
        c == self.belt()
            || self
                .carried_items()
                .into_iter()
                .any(|id| self.is_inside_own_storage(id, c))
    }

    pub fn pack_all_note(&self, storage: Option<ContainerId>) -> Option<String> {
        let bag = self.player_bag()?;
        if storage.is_some_and(|c| !self.storage_in_reach(c) || self.carrying_container(c)) {
            return None;
        }
        let ids = self.pack_pickups(storage);
        if ids.is_empty() || (storage.is_none() && !self.item_in_reach(ids[0])) {
            return None;
        }
        Some(self.pickup_note(&WORDS.load.all, self.pickup_load(&ids, &[bag], None, false)))
    }

    /// Placement and removal are useful forecasts. Reordering the pack
    /// adds no weight. Do not guess where a displaced piece will end up.
    pub fn move_load_note(&self, id: ItemId, dest: ItemDest) -> Option<String> {
        let item = self.item(id);
        if item.kind == ItemKind::BurialCup || !self.item_in_reach(id) {
            return None;
        }
        let t = &WORDS.load;
        let carried = match item.location {
            ItemLocation::Equipped(_) => true,
            ItemLocation::Container(c) => self.carrying_container(c),
            _ => false,
        };
        match dest {
            ItemDest::Ground if carried => {
                Some(self.load_line(&t.drop, self.carried_weight() - self.loaded_weight(id)))
            }
            ItemDest::Container(c, at) if !carried && self.carried_storages().contains(&c) => {
                let when = if c == self.belt() {
                    &t.belt
                } else if Some(c) == self.player_bag() {
                    &t.bag
                } else {
                    &t.sack
                };
                Some(self.pickup_note(when, self.pickup_load(&[id], &[c], at, false)))
            }
            ItemDest::Equip(slot)
                if !carried
                    && item.kind.equip_slots().contains(&slot)
                    && self.player().equipment[slot.index()].is_none() =>
            {
                Some(self.load_line(&t.equip, self.carried_weight() + self.loaded_weight(id)))
            }
            _ => None,
        }
    }

    /// Where a thing in reach can be put.
    fn places_for(&self, id: ItemId, beside: Option<ContainerId>, lines: &mut Vec<MenuLine>) {
        let t = &*WORDS;
        let item = self.item(id);
        let at = item.location;
        let mut put = |label: String, note: &str, live: bool, dest: ItemDest| {
            let mut note = note.to_owned();
            if live {
                if let Some(load) = self.move_load_note(id, dest) {
                    if !note.is_empty() {
                        note.push(' ');
                    }
                    note.push_str(&load);
                }
            }
            lines.push(MenuLine::new(label, note, live, Action::MoveItem(id, dest)));
        };
        for &slot in item.kind.equip_slots() {
            if at != ItemLocation::Equipped(slot) {
                let label = match slot {
                    EquipSlot::MainHand => &t.main_hand,
                    EquipSlot::OffHand => &t.off_hand,
                    EquipSlot::Bag => &t.sling,
                    _ => &t.wear,
                };
                put(label.clone(), "", true, ItemDest::Equip(slot));
            }
        }
        if let Some(bag) = self.player_bag() {
            if at != ItemLocation::Container(bag) && item.container != Some(bag) {
                let fits = self.room_in(id, bag);
                let note = if fits { "" } else { &t.no_room };
                put(t.bag.clone(), note, fits, ItemDest::Container(bag, None));
            }
        }
        let belt = self.belt();
        if at != ItemLocation::Container(belt) && self.room_in(id, belt) {
            put(
                t.belt.clone(),
                &t.belt_note,
                true,
                ItemDest::Container(belt, None),
            );
        }
        if let Some(store) = beside.filter(|&c| {
            Some(c) != self.player_bag()
                && at != ItemLocation::Container(c)
                && item.container != Some(c)
        }) {
            let fits = self.room_in(id, store);
            let note = if fits { "" } else { &t.no_room };
            let label = t.storage.replace("{place}", self.storage_name(store));
            put(label, note, fits, ItemDest::Container(store, None));
        }
        if !matches!(at, ItemLocation::Ground(p) if p == self.player().pos) {
            put(t.drop.clone(), "", true, ItemDest::Ground);
        }
        if item.count > 1 && item.kind.stack_limit() > 1 {
            let label = t.split.replace("{n}", &(item.count / 2).to_string());
            lines.push(MenuLine::new(label, "", true, Action::Split(id)));
        }
        let (w, h) = item.kind.grid_size();
        if w != h && matches!(at, ItemLocation::Container(_)) {
            lines.push(MenuLine::new(&t.turn, "", true, Action::Rotate(id)));
        }
    }

    /// Whether a storage takes the thing somewhere, whole or in part.
    fn room_in(&self, id: ItemId, dest: ContainerId) -> bool {
        let grid = self.container(dest);
        (0..grid.height).any(|y| (0..grid.width).any(|x| self.can_place_at(id, dest, x, y)))
    }

    /// The uses of what lies on a tile in reach, for the menu over the
    /// map: food and drink on the ground or on a table already looked
    /// over, water to fill a skin at, and on the looter's own tile
    /// whatever they carry that is of use now.
    pub fn uses_at(&self, pos: GridPos) -> Vec<MenuLine> {
        let here = self.player().pos;
        let Some(cell) = self
            .levels
            .get(pos.level)
            .and_then(|l| l.cell(pos.x, pos.y))
        else {
            return Vec::new();
        };
        if !self.is_visible(pos) || self.covered(pos) {
            return Vec::new();
        }
        if here != pos && !(here.is_adjacent(pos) && self.camp_edge(here, pos)) {
            // A beast that follows comes up at a word.
            return self.beast_lines(pos);
        }
        let mut lines: Vec<MenuLine> = cell
            .items
            .iter()
            .rev()
            .flat_map(|&i| self.item_uses(i))
            // Lighting what lies here is already among the interactions.
            .filter(|l| !matches!(l.act, Action::Interact(..)))
            .collect();
        if let Some(label) = self.dog_line(pos) {
            lines.push(MenuLine::new(label, self.dog_look(), true, Action::Scratch));
        }
        lines.extend(self.beast_lines(pos));
        let mut well = false;
        for &s in &cell.structures {
            let st = self.structure(s);
            well |= !st.gone && st.kind == StructureKind::Prop(Prop::Well);
            // Only what the looter has gone over: no peeking at an altar.
            if let Some(c) = st.container.filter(|&c| {
                st.kind.is_surface() && st.state == OpenState::Open && self.storage_in_reach(c)
            }) {
                let items = self.container(c).items();
                lines.extend(
                    items
                        .into_iter()
                        .flat_map(|(i, _, _)| self.item_uses(i))
                        .filter(|l| matches!(l.act, Action::UseItem(_))),
                );
            }
        }
        if well || matches!(cell.tile, Tile::Water { .. } | Tile::Bog { .. }) {
            let skin = self
                .carried_items()
                .into_iter()
                .find(|&i| self.item(i).kind == ItemKind::Waterskin);
            lines.extend(skin.map(|i| self.item_uses(i)).unwrap_or_default());
        }
        lines.extend(
            self.outdoor_rows(pos)
                .into_iter()
                .map(|r| MenuLine::new(r.label, r.note, r.live, r.act)),
        );
        if pos == here {
            lines.extend(
                self.carried_items()
                    .into_iter()
                    .flat_map(|i| self.item_uses(i))
                    .filter(|l| l.live && matches!(l.act, Action::UseItem(_) | Action::Treat)),
            );
        }
        // Three rations are one line.
        let mut seen: Vec<String> = Vec::new();
        lines.retain(|l| {
            let new = !seen.contains(&l.label);
            if new {
                seen.push(l.label.clone());
            }
            new
        });
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background::Background;
    use crate::world::Event;
    use crate::wound::{Location, Severity};

    fn field() -> World {
        let b = Background::Thief;
        World::new_practice(9, "Ada", b.character(), Some(b))
    }

    fn carried(w: &World, kind: ItemKind) -> ItemId {
        w.carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == kind)
            .unwrap_or_else(|| panic!("no {kind:?}"))
    }

    fn bag(w: &World) -> ItemLocation {
        ItemLocation::Container(w.player_bag().unwrap())
    }

    fn line(lines: &[MenuLine], act: Action) -> MenuLine {
        lines
            .iter()
            .find(|l| l.act == act)
            .unwrap_or_else(|| panic!("{act:?} is not among {lines:#?}"))
            .clone()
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
    fn a_ration_in_the_pack_is_eaten_from_its_menu_when_there_is_hunger_for_it() {
        let mut w = field();
        w.perform(Action::Wait);
        let ration = carried(&w, ItemKind::Rations);
        let eat = Action::UseItem(ration);
        let before = line(&w.item_menu(ration, None), eat);
        assert!(!before.live, "the day began on a meal");
        assert!(before.note.contains("eaten today"), "{}", before.note);
        w.larder.ate = None;
        w.larder.hunger = 1;
        w.player_mut().stamina = 2;
        let lines = w.item_menu(ration, None);
        assert_eq!(lines[0].act, eat, "what it is for comes first");
        assert!(lines[0].live);
        w.perform(lines[0].act);
        assert_eq!(w.larder.hunger, 0);
        assert!(w.player().stamina > 2);
        assert_eq!(w.item(ration).location, ItemLocation::Gone);
    }

    #[test]
    fn beer_and_bread_are_taken_where_they_lie() {
        let mut w = field();
        let here = w.player().pos;
        let mug = w
            .spawn_item(ItemKind::WoodenMug, ItemLocation::Ground(here))
            .unwrap();
        let drink = line(&w.uses_at(here), Action::UseItem(mug));
        assert!(drink.live, "{drink:?}");
        let mood = w.mood();
        w.perform(drink.act);
        assert_eq!(w.mood(), mood + 1);
        assert_eq!(w.item(mug).fuel, 0);
        assert_eq!(w.item(mug).location, ItemLocation::Ground(here));
        assert!(!line(&w.uses_at(here), Action::UseItem(mug)).live);
        // Beyond arm's reach there is nothing to offer, and nothing to drink.
        let far = here.offset(4, 0);
        let mug = w
            .spawn_item(ItemKind::WoodenMug, ItemLocation::Ground(far))
            .unwrap();
        assert!(w.uses_at(far).is_empty());
        let words = said(&w.perform(Action::UseItem(mug)));
        assert!(words.contains("to hand"), "{words}");
        assert_eq!(w.item(mug).fuel, 1);
    }

    #[test]
    fn only_food_and_drink_are_used_off_the_ground() {
        let mut w = field();
        let here = w.player().pos;
        let pot = w
            .spawn_item(ItemKind::FirePot, ItemLocation::Ground(here))
            .unwrap();
        assert!(w
            .uses_at(here)
            .iter()
            .all(|l| l.act != Action::UseItem(pot)));
        w.perform(Action::UseItem(pot));
        assert_eq!(w.item(pot).location, ItemLocation::Ground(here));
    }

    #[test]
    fn the_skin_under_the_pointer_is_the_one_used() {
        let mut w = field();
        let here = w.player().pos;
        let own = carried(&w, ItemKind::Waterskin);
        let other = w
            .spawn_item(ItemKind::Waterskin, ItemLocation::Ground(here))
            .unwrap();
        w.larder.drank = None;
        w.larder.thirst = 1;
        let full = w.item(own).fuel;
        w.perform(line(&w.item_menu(other, None), Action::UseItem(other)).act);
        assert_eq!(w.larder.thirst, 0);
        assert_eq!((w.item(own).fuel, w.item(other).fuel), (full, full - 1));
    }

    #[test]
    fn water_offers_to_fill_a_skin_with_room_in_it() {
        let mut w = field();
        w.qa_provisions("water");
        let here = w.player().pos;
        let skin = carried(&w, ItemKind::Waterskin);
        w.items[skin.0 as usize].fuel = 0;
        let pool = crate::geom::Dir8::ALL
            .into_iter()
            .map(|d| here.offset(d.delta().0, d.delta().1))
            .find(|p| {
                matches!(
                    w.current_level().tile(p.x, p.y),
                    Tile::Water { .. } | Tile::Bog { .. }
                )
            })
            .expect("a pool beside the looter");
        w.refresh_sight();
        let fill = line(&w.uses_at(pool), Action::UseItem(skin));
        assert!(fill.live && fill.label.contains("Fill"), "{fill:?}");
        w.perform(fill.act);
        assert_eq!(w.item(skin).fuel, crate::provisions::rules().skin_drinks);
    }

    #[test]
    fn a_bandage_says_what_it_would_do_and_does_it() {
        let mut w = field();
        let bandage = w.spawn_item(ItemKind::Bandage, bag(&w)).unwrap();
        let idle = line(&w.item_menu(bandage, None), Action::Treat);
        assert!(!idle.live);
        assert_eq!(idle.note, WORDS.unhurt);
        w.add_wound(Location::Legs, Severity::Light, &mut Vec::new());
        let ready = line(&w.item_menu(bandage, None), Action::Treat);
        assert!(ready.live && ready.note.contains('%'), "{ready:?}");
        assert!(!ready.note.contains('{'), "{ready:?}");
        // The looter's own square offers it too.
        assert!(w
            .uses_at(w.player().pos)
            .iter()
            .any(|l| l.act == Action::Treat));
        let had = w.bandages().len();
        w.perform(ready.act);
        assert!(w.bandages().len() < had);
    }

    #[test]
    fn a_closed_chest_gives_nothing_away_and_a_visible_item_matches_the_pack() {
        let mut w = field();
        let chest = w.spawn_structure(StructureKind::Chest, w.player().pos.offset(1, 0));
        let c = w.structure(chest).container.unwrap();
        let id = w
            .spawn_item(ItemKind::Axe, ItemLocation::Container(c))
            .unwrap();
        let dest = ItemDest::Container(w.player_bag().unwrap(), None);
        assert!(w.pack_all_note(Some(c)).is_none());
        assert!(w.move_load_note(id, dest).is_none());
        w.structures[chest.0 as usize].state = OpenState::Open;
        let before = w.time();
        let preview = w.move_load_note(id, dest).unwrap();
        let put = line(&w.item_menu(id, Some(c)), Action::MoveItem(id, dest));
        assert_eq!(put.note, preview);
        assert!(put.live && put.note.contains("stone bridge"));
        assert_eq!(
            w.pack_all_note(Some(c)).unwrap(),
            preview.replace("In bag", "Take all")
        );
        assert_eq!(w.time(), before);
        w.perform(put.act);
        assert_eq!(preview.replace("In bag", "Now"), w.current_load_note());
        assert!(w.move_load_note(id, dest).is_none(), "already carried");
        assert!(w.pack_all_note(Some(c)).is_none());
    }

    #[test]
    fn an_urn_and_its_contents_are_counted_once() {
        let mut w = field();
        let here = w.player().pos;
        let urn = w
            .spawn_item(ItemKind::Urn, ItemLocation::Ground(here))
            .unwrap();
        let inside = w.item(urn).container.unwrap();
        let item = w
            .spawn_item(ItemKind::Axe, ItemLocation::Container(inside))
            .unwrap();
        let equip = ItemDest::Equip(EquipSlot::OffHand);
        let note = w.move_load_note(urn, equip).unwrap();
        w.perform(Action::MoveItem(urn, equip));
        assert_eq!(note.replace("Equipped", "Now"), w.current_load_note());
        assert!(w.pack_all_note(Some(inside)).is_none());
        assert!(w
            .move_load_note(item, ItemDest::Container(w.player_bag().unwrap(), None))
            .is_none());
    }

    #[test]
    fn taking_a_fragile_pile_is_conditional_but_packing_one_item_is_not() {
        let mut w = field();
        let here = w.player().pos;
        let id = w
            .spawn_item(ItemKind::Amphora, ItemLocation::Ground(here))
            .unwrap();
        w.spawn_item(ItemKind::Ring, ItemLocation::Ground(here))
            .unwrap();
        let all = w
            .ground_pickup_note(InteractionTarget::ItemsAt(here), Interaction::TakeAll)
            .unwrap();
        assert!(all.contains("if intact"));
        let one = w
            .ground_pickup_note(InteractionTarget::Item(id), Interaction::Take)
            .unwrap();
        assert!(!one.contains("if intact"));
        assert!(!w.pack_all_note(None).unwrap().contains("if intact"));
        assert!(w
            .ground_pickup_note(InteractionTarget::Item(id), Interaction::Examine)
            .is_none());
        assert!(w.take(id).1);
        assert_eq!(one.replace("Take", "Now"), w.current_load_note());
    }

    #[test]
    fn a_lore_roll_between_transfers_can_change_how_many_cells_the_gems_need() {
        let mut w = field();
        let chest = w.spawn_structure(StructureKind::Chest, w.player().pos.offset(1, 0));
        w.structures[chest.0 as usize].state = OpenState::Open;
        let c = w.structure(chest).container.unwrap();
        let mut stone = || {
            w.put(
                crate::Find {
                    gem: Some(crate::entity::GemKind::Amber),
                    ..crate::Find::plain(ItemKind::Gem)
                },
                ItemLocation::Container(c),
            )
            .unwrap()
        };
        let (a, b) = (stone(), stone());
        w.spawn_item(ItemKind::Axe, ItemLocation::Container(c))
            .unwrap();
        assert!(w.stacks_with(a, b));
        let before = postcard::to_allocvec(&w).unwrap();
        assert!(w.pack_all_note(Some(c)).unwrap().contains("est."));
        assert_eq!(postcard::to_allocvec(&w).unwrap(), before);
        w.items[a.0 as usize].identified = true;
        assert!(!w.stacks_with(a, b));
        w.items[b.0 as usize].studied = true;
        assert!(!w.pack_all_note(Some(c)).unwrap().contains("est."));
    }

    #[test]
    fn load_words_follow_the_rules_up_to_a_standstill() {
        let w = field();
        let limit = w.carry_limit();
        let at = |load| w.load_line("Now", load);
        assert!(at(limit).contains("without a roll"));
        assert!(!at(limit).contains("Agility"));
        assert!(at(limit + 1).contains("Roll to sneak"));
        assert!(at(limit + 1).contains("+50%"));
        assert!(at(limit + 1).contains("Agility rolls -2"));
        assert!(at(2 * limit).contains("+100%, costs stamina"));
        assert!(at(2 * limit).contains("Agility rolls -4"));
        assert!(at(2 * limit + 1).contains("cannot step"));
        assert!(!at(2 * limit + 1).contains("bridge"));
    }

    #[test]
    fn the_menu_knows_where_a_thing_can_go() {
        let mut w = field();
        let ration = carried(&w, ItemKind::Rations);
        let menu = w.item_menu(ration, None);
        let goes =
            |menu: &[MenuLine], dest| menu.iter().any(|l| l.act == Action::MoveItem(ration, dest));
        let pack = w.player_bag().unwrap();
        let belt = ItemDest::Container(w.belt(), None);
        assert!(goes(&menu, ItemDest::Ground));
        assert!(!goes(&menu, ItemDest::Container(pack, None)), "it is there");
        assert!(goes(&menu, belt));
        w.perform(Action::MoveItem(ration, belt));
        let menu = w.item_menu(ration, None);
        assert!(goes(&menu, ItemDest::Container(pack, None)));
        assert!(!goes(&menu, belt));
        assert!(menu.iter().all(|l| !matches!(l.act, Action::Rotate(_))));
        w.perform(Action::MoveItem(ration, ItemDest::Ground));
        assert!(!goes(&w.item_menu(ration, None), ItemDest::Ground));
    }

    #[test]
    fn a_testament_and_an_amphora_carry_their_own_lines() {
        let mut w = field();
        let id = w.hand_testament(10).unwrap();
        let menu = w.item_menu(id, None);
        assert!(line(&menu, Action::Judge(id)).live);
        assert!(line(&menu, Action::ReadTestament(id)).live);
        let jar = w.spawn_item(ItemKind::Amphora, bag(&w)).unwrap();
        let menu = w.item_menu(jar, None);
        assert!(menu
            .iter()
            .any(|l| matches!(l.act, Action::Liquid(LiquidAction::Throw(i, _)) if i == jar)));
        assert!(menu.iter().all(|l| about(l.act).is_none_or(|i| i == jar)));
    }

    /// No live line may be a dead end: every kind of thing the game has,
    /// carried, offers something, and what a live use promises happens.
    #[test]
    fn every_kind_has_a_menu_and_no_live_use_is_refused() {
        for &kind in ItemKind::ALL.iter() {
            let mut w = field();
            let here = w.player().pos;
            let Some(id) = w.spawn_item(kind, ItemLocation::Ground(here)) else {
                continue;
            };
            w.move_to_container(id, w.player_bag().unwrap(), None);
            let menu = w.item_menu(id, None);
            assert!(!menu.is_empty(), "{kind:?}");
            for l in &menu {
                assert!(
                    !l.label.is_empty() && !l.label.contains('{'),
                    "{kind:?} {l:?}"
                );
                assert!(!l.note.contains('{'), "{kind:?} {l:?}");
                assert!(
                    l.live || !l.note.is_empty(),
                    "{kind:?} says no without a reason: {l:?}"
                );
            }
            for l in menu.iter().filter(|l| l.live) {
                if let Action::UseItem(_) = l.act {
                    let mut w = w.clone();
                    let before = w.time();
                    let events = w.perform(l.act);
                    assert!(w.time() > before, "{kind:?} {l:?}: {}", said(&events));
                }
            }
        }
    }
}
