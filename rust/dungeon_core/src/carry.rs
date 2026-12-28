//! Carrying things: what it all weighs, what that does to the one
//! carrying it, how like goes with like in a cell, and the ways of
//! getting at grave goods that are not a lid on a hinge: urns lifted or
//! smashed, coffins pried, niches gone through, a necklace taken off a
//! statue.

use std::collections::BTreeMap;

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::check::{self, Difficulty, Modifier};
use crate::container::ContainerId;
use crate::entity::{
    EquipSlot, ItemId, ItemKind, ItemLocation, OpenState, StructureId, StructureKind,
};
use crate::geom::GridPos;
use crate::loot::{self, Good};
use crate::noise::{loud, Sound};
use crate::rules::Skill;
use crate::world::{Event, World};

/// How much the load slows the looter down.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Burden {
    /// Within the carry limit.
    Unburdened,
    /// Up to half as much again: slow, loud and clumsy.
    Burdened,
    /// Up to twice the limit: every step is work.
    Overloaded,
    /// More than twice the limit: not going anywhere.
    Pinned,
}

impl Burden {
    pub fn name(self) -> &'static str {
        match self {
            Self::Unburdened => "unburdened",
            Self::Burdened => "burdened",
            Self::Overloaded => "overloaded",
            Self::Pinned => "pinned by the load",
        }
    }

    /// What a step costs, in percent of an easy one.
    pub fn step_percent(self) -> u32 {
        match self {
            Self::Unburdened => 100,
            Self::Burdened => 150,
            Self::Overloaded | Self::Pinned => 200,
        }
    }

    /// A careful first step on stone needs no balance check at this load.
    /// A blow on the bridge or a change of gait can still cost a fall.
    pub fn can_creep_stone(self) -> bool {
        self == Self::Unburdened
    }

    /// What it takes off anything done with Agility.
    pub fn penalty(self) -> i32 {
        match self {
            Self::Unburdened => 0,
            Self::Burdened => 2,
            Self::Overloaded | Self::Pinned => 4,
        }
    }
}

/// Steps an overloaded looter takes for each point of stamina.
pub const HAUL_STEPS: u32 = 5;
/// How loud a burdened step is.
pub const BURDENED_STEP: i32 = 3;
/// Smashing an urn, and an urn let fall.
pub const SMASH: i32 = 6;
/// Prying a coffin lid, with a crowbar and without.
pub const PRY_COFFIN: i32 = 6;
pub const COFFIN_TURNS: u32 = 10;
/// Going through one burial niche.
pub const NICHE_TURNS: u32 = 2;

/// A packing estimate, before any breakage, identification or passing time.
/// A stack that fits without adding any weight still counts as a pickup.
pub(crate) struct PickupLoad {
    pub weight: Option<u32>,
    pub partial: bool,
    pub fragile: bool,
    pub may_identify: bool,
}

impl World {
    // ---- weight --------------------------------------------------------

    /// Weight of an item with all that is in it, in tenths of a stone.
    pub fn loaded_weight(&self, id: ItemId) -> u32 {
        let item = self.item(id);
        let inside: u32 = item.container.map_or(0, |c| {
            self.container(c)
                .items()
                .into_iter()
                .map(|(i, _, _)| self.loaded_weight(i))
                .sum()
        });
        item.weight() + inside
    }

    /// Everything worn, held and packed, in tenths of a stone.
    pub fn carried_weight(&self) -> u32 {
        let worn: u32 = self
            .player()
            .equipment
            .iter()
            .flatten()
            .map(|i| self.loaded_weight(*i))
            .sum();
        let belt: u32 = self
            .container(self.belt)
            .items()
            .into_iter()
            .map(|(i, _, _)| self.loaded_weight(i))
            .sum();
        worn + belt + self.princess_weight()
    }

    /// What the looter carries without penalty, in tenths of a stone:
    /// 16 stones, and 4 more for each point of Strength and of Packing.
    pub fn carry_limit(&self) -> u32 {
        let own = self.player().character.carry_limit().max(0) as u32 * 10;
        // Whoever weighs nothing carries half as much again.
        if self.under(crate::potions::Potion::Thistledown) {
            own * 3 / 2
        } else {
            own
        }
    }

    /// How far the burdened band runs, in quarters of the carry limit:
    /// six, or seven for a mule.
    fn burdened_quarters(&self) -> u32 {
        if self.perk(crate::perk::Perk::Mule) {
            crate::perk::MULE_QUARTERS
        } else {
            6
        }
    }

    /// How many of a kind share one cell of the looter's own pack: twice
    /// as many coins, gems and lengths of cloth for one who packs tight.
    pub fn cell_holds(&self, kind: ItemKind, carried: bool) -> u32 {
        let tight = matches!(
            kind,
            ItemKind::Coins | ItemKind::Gem | ItemKind::BurialCloth
        );
        if carried && tight && self.perk(crate::perk::Perk::TightPack) {
            kind.stack_limit() * 2
        } else {
            kind.stack_limit()
        }
    }

    /// Whether an item is in a storage the looter carries.
    fn in_the_pack(&self, id: ItemId) -> bool {
        match self.item(id).location {
            ItemLocation::Container(c) => self.carried_storages().contains(&c),
            _ => false,
        }
    }

    pub fn burden(&self) -> Burden {
        self.burden_at(self.carried_weight())
    }

    pub(crate) fn burden_at(&self, load: u32) -> Burden {
        let limit = self.carry_limit();
        if load <= limit {
            Burden::Unburdened
        } else if u64::from(load) * 4 <= u64::from(limit) * u64::from(self.burdened_quarters()) {
            Burden::Burdened
        } else if load <= limit * 2 {
            Burden::Overloaded
        } else {
            Burden::Pinned
        }
    }

    /// The load's penalty on Agility checks, when there is one.
    pub fn burden_modifier(&self) -> Option<Modifier> {
        let burden = self.burden();
        (burden != Burden::Unburdened).then(|| Modifier::new(burden.name(), -burden.penalty()))
    }

    /// Whether the load lets the looter take a step, and what the step
    /// costs them beyond time. False means they stay where they are.
    pub(crate) fn haul(&mut self, events: &mut Vec<Event>) -> bool {
        match self.burden() {
            Burden::Unburdened | Burden::Burdened => true,
            Burden::Pinned => {
                events.push(Event::Message(
                    "You cannot move under this load. Something has to be put down.".into(),
                ));
                false
            }
            Burden::Overloaded => {
                if self.player().stamina <= 0 {
                    events.push(Event::Message(
                        "You are too spent to drag this load another step. Rest, or put something down."
                            .into(),
                    ));
                    return false;
                }
                self.haul_steps += 1;
                if self.haul_steps >= HAUL_STEPS {
                    self.haul_steps = 0;
                    self.player_mut().stamina -= 1;
                    events.push(Event::Message("The load drags at you (1 stamina).".into()));
                }
                true
            }
        }
    }

    // ---- what the looter has about them --------------------------------

    /// The storages the looter carries, pack first, then a sack in hand.
    /// An urn in the arms is not somewhere to put things.
    pub fn carried_storages(&self) -> Vec<ContainerId> {
        let slots = [EquipSlot::Bag, EquipSlot::OffHand, EquipSlot::MainHand];
        slots
            .into_iter()
            .filter_map(|s| self.player().equipment[s.index()])
            .filter(|i| self.item(*i).kind != ItemKind::Urn)
            .filter_map(|i| self.item(i).container)
            .chain([self.belt])
            .collect()
    }

    /// Project external goods into carried storage, in the order the command
    /// uses. Copy only those grids. Counts on their cells can change several
    /// times, even for an item that started out on the floor. A partial pour
    /// stays put when the rest of the stack has to try the next storage.
    pub(crate) fn pickup_load(
        &self,
        ids: &[ItemId],
        destinations: &[ContainerId],
        at: Option<(u32, u32)>,
        armful: bool,
    ) -> PickupLoad {
        let mut grids: Vec<_> = destinations
            .iter()
            .map(|&c| (c, self.container(c).clone()))
            .collect();
        let mut counts = BTreeMap::new();
        let mut load = self.carried_weight();
        let mut moved = false;
        let mut partial = false;
        let mut fragile = false;
        let mut gems = 0;
        let mut may_identify = false;
        for &id in ids {
            let item = self.item(id);
            fragile |= armful && item.kind.is_fragile();
            // A successful Lore check between transfers can change which
            // gems stack. Never roll it or disclose which stones match.
            if item.kind == ItemKind::Gem {
                gems += 1;
                may_identify |= (armful || matches!(item.location, ItemLocation::Container(_)))
                    && item.gem.is_some()
                    && !item.identified
                    && !item.studied;
            }
            if item.kind == ItemKind::BurialCup {
                partial = true;
                continue;
            }
            let mut left = item.count;
            for (dest, grid) in &mut grids {
                if !self.storage_accepts(id, *dest) {
                    continue;
                }
                if item.kind.stack_limit() > 1 {
                    for target in stack_targets(grid, at) {
                        if !self.stacks_with(id, target) {
                            continue;
                        }
                        let mut stack = self.item(target).clone();
                        let count = counts.entry(target).or_insert(stack.count);
                        let taken =
                            left.min(self.cell_holds(item.kind, true).saturating_sub(*count));
                        stack.count = *count;
                        let before = stack.weight();
                        *count += taken;
                        stack.count = *count;
                        load += stack.weight() - before;
                        left -= taken;
                        if left == 0 {
                            break;
                        }
                    }
                    if left == 0 {
                        break;
                    }
                }
                let (w, h) = self.item_size(id);
                let fits = match at {
                    Some((x, y)) => grid.place_at(id, x, y, w, h),
                    None => grid.place_first_fit(id, w, h).is_some(),
                };
                if fits {
                    let mut rest = item.clone();
                    rest.count = left;
                    load += self.loaded_weight(id) - item.weight() + rest.weight();
                    counts.insert(id, left);
                    left = 0;
                    break;
                }
            }
            moved |= left < item.count;
            partial |= left > 0;
        }
        PickupLoad {
            weight: moved.then_some(load),
            partial,
            fragile,
            may_identify: may_identify && gems > 1,
        }
    }

    // ---- turning and splitting -----------------------------------------

    /// Turns an item on its side where it lies, if there is room for it
    /// that way round. Costs nothing.
    pub(crate) fn rotate_item(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let (w, h) = self.item(id).kind.grid_size();
        if w == h || !self.item_in_reach(id) {
            return cost::FREE;
        }
        let location = self.item(id).location;
        let ItemLocation::Container(c) = location else {
            let item = &mut self.items[id.0 as usize];
            item.rotated = !item.rotated;
            return cost::FREE;
        };
        let at = self
            .container(c)
            .items()
            .into_iter()
            .find(|(i, _, _)| *i == id)
            .map(|(_, x, y)| (x, y));
        self.detach(id);
        self.items[id.0 as usize].rotated ^= true;
        let (w, h) = self.item_size(id);
        let cont = &mut self.containers[c.0 as usize];
        let placed = at.is_some_and(|(x, y)| cont.place_at(id, x, y, w, h))
            || cont.place_first_fit(id, w, h).is_some();
        if !placed {
            self.items[id.0 as usize].rotated ^= true;
            self.reattach(id, location, at);
            events.push(Event::Message("There is no room to turn it there.".into()));
        }
        cost::FREE
    }

    /// Halves a stack: the smaller half goes beside it, or at the
    /// looter's feet if there is no room. Costs nothing.
    pub(crate) fn split_stack(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let item = self.item(id).clone();
        if item.count < 2 || item.kind.stack_limit() <= 1 || !self.item_in_reach(id) {
            return cost::FREE;
        }
        let part = item.count / 2;
        let here = self.player().pos;
        let new = ItemId(self.items.len() as u32);
        let placed = match item.location {
            ItemLocation::Container(c) => self.containers[c.0 as usize]
                .place_first_fit(new, 1, 1)
                .map(|_| ItemLocation::Container(c)),
            _ => None,
        };
        let location = placed.unwrap_or(ItemLocation::Ground(here));
        if location == ItemLocation::Ground(here) {
            if let Some(cell) = self.levels[here.level].cell_mut(here.x, here.y) {
                cell.items.push(new);
            }
        }
        self.items.push(crate::entity::Item {
            count: part,
            location,
            container: None,
            ..item
        });
        self.move_counted_units(id, new, part);
        self.items[id.0 as usize].count -= part;
        events.push(Event::Message(format!(
            "You count off {part} and set them apart."
        )));
        cost::FREE
    }

    /// As with dragging inside one bag, this costs no time. Keep split
    /// stacks separate and leave every item's orientation alone. First
    /// fit can lose to a hand-packed layout, so build a spare grid first.
    pub(crate) fn tidy_bag(&mut self, events: &mut Vec<Event>) -> u32 {
        let Some(bag) = self.player_bag() else {
            return cost::FREE;
        };
        let old = self.container(bag);
        let mut packed = crate::container::Container::new(old.width, old.height);
        let mut items = old.items();
        items.sort_by_key(|&(id, _, _)| {
            let (w, h) = self.item_size(id);
            (std::cmp::Reverse((w * h, h)), self.item(id).kind.name(), id)
        });
        for (id, _, _) in items {
            let (w, h) = self.item_size(id);
            if packed.place_first_fit(id, w, h).is_none() {
                events.push(Event::Message(crate::hints::words().pack.tight.clone()));
                return cost::FREE;
            }
        }
        self.containers[bag.0 as usize] = packed;
        cost::FREE
    }

    // ---- stacks --------------------------------------------------------

    /// Whether two items are the same thing and go in one cell.
    pub fn stacks_with(&self, a: ItemId, b: ItemId) -> bool {
        let (x, y) = (self.item(a), self.item(b));
        a != b
            && x.kind == y.kind
            && x.kind.stack_limit() > 1
            && x.make == y.make
            && x.gem == y.gem
            && x.identified == y.identified
            && !x.notable
            && !y.notable
    }

    pub(crate) fn stack_room(&self, from: ItemId, into: ItemId) -> u32 {
        if !self.stacks_with(from, into) {
            return 0;
        }
        let limit = self.cell_holds(self.item(from).kind, self.in_the_pack(into));
        limit.saturating_sub(self.item(into).count)
    }

    /// Pours as much of `from` into `into` as the cell holds. Returns
    /// how many went over. An emptied stack is gone.
    pub(crate) fn pour(&mut self, from: ItemId, into: ItemId) -> u32 {
        let moved = self.stack_room(from, into).min(self.item(from).count);
        if moved == 0 {
            return 0;
        }
        self.move_counted_units(from, into, moved);
        self.items[into.0 as usize].count += moved;
        self.items[from.0 as usize].count -= moved;
        if self.item(from).count == 0 {
            self.destroy_item(from);
        }
        moved
    }

    /// Adds an item to the stacks of its like in a storage, at a cell or
    /// anywhere. Returns true if all of it went.
    pub(crate) fn merge_into(
        &mut self,
        id: ItemId,
        dest: ContainerId,
        at: Option<(u32, u32)>,
    ) -> bool {
        if self.item(id).kind.stack_limit() <= 1 {
            return false;
        }
        for target in stack_targets(self.container(dest), at) {
            self.pour(id, target);
            if self.item(id).location == ItemLocation::Gone {
                return true;
            }
        }
        false
    }

    // ---- knowing what it is -------------------------------------------

    /// The looter's one look at a stone: Lore at Standard names it.
    /// Failing leaves it an uncut stone until someone at camp is paid
    /// to say.
    pub(crate) fn study(&mut self, id: ItemId, events: &mut Vec<Event>) {
        let item = self.item(id);
        if item.identified
            || item.studied
            || item.gem.is_none()
            || item.location == ItemLocation::Gone
        {
            return;
        }
        self.items[id.0 as usize].studied = true;
        let character = self.player().character.clone();
        let mut modifiers: Vec<Modifier> = self.sight_modifier().into_iter().collect();
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        modifiers.extend(self.lore_modifier());
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Lore,
            Difficulty::Standard,
            modifiers,
        );
        let known = result.success;
        events.push(Event::Check(result));
        if known {
            self.items[id.0 as usize].identified = true;
            events.push(Event::Message(format!(
                "You turn it to the light and know it: {}.",
                self.item(id).display_name()
            )));
        } else {
            events.push(Event::Message(
                "A stone, and you cannot say which. Someone at camp will know, for a share.".into(),
            ));
        }
    }

    // ---- urns ----------------------------------------------------------

    pub(crate) fn remove_structure(&mut self, id: StructureId) {
        let pos = self.structure(id).pos;
        if let Some(cell) = self.levels[pos.level].cell_mut(pos.x, pos.y) {
            cell.structures.retain(|s| *s != id);
        }
        let st = &mut self.structures[id.0 as usize];
        st.gone = true;
        st.container = None;
    }

    /// Takes a standing urn up whole, ash, goods and all. It goes in
    /// the arms, and it is heavy.
    pub(crate) fn lift_urn(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let (kind, at, storage) = (st.kind, st.pos, st.container);
        if kind != StructureKind::Urn || st.gone || !self.player().pos.is_adjacent(at) {
            events.push(Event::Message("You can't reach that.".into()));
            return cost::FREE;
        }
        let hand = [EquipSlot::OffHand, EquipSlot::MainHand]
            .into_iter()
            .find(|s| self.player().equipment[s.index()].is_none());
        let Some(hand) = hand else {
            events.push(Event::Message(
                "You need a free hand to take up an urn.".into(),
            ));
            return cost::FREE;
        };
        // What is in it was always in it.
        self.unseal(id, events, false);
        let ash = self.settle_dead(id);
        let Some(item) = self.spawn_item(ItemKind::Urn, ItemLocation::Equipped(hand)) else {
            return cost::FREE;
        };
        self.items[item.0 as usize].container = storage;
        if let Some(dead) = ash {
            self.items[item.0 as usize].fuel = dead.code();
        }
        self.remove_structure(id);
        events.extend(storage.map(Event::ContainerClosed));
        events.push(Event::Message(format!(
            "You take the urn up in your arms. It weighs {}.",
            stones(self.loaded_weight(item))
        )));
        self.handled(Some(at), Sound::ItemTake, events);
        cost::TAKE
    }

    /// Breaks a standing urn where it stands. What was in it lies in
    /// the shards, less whatever was as breakable as the urn.
    pub(crate) fn smash_urn(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        if st.kind != StructureKind::Urn || st.gone || !self.player().pos.is_adjacent(st.pos) {
            events.push(Event::Message("You can't reach that.".into()));
            return cost::FREE;
        }
        self.shatter_urn(
            id,
            "You put your boot through the urn. Ash goes up, and the shards ring on the stone.",
            events,
        );
        cost::OPEN_CLOSE
    }

    /// Breaking a standing urn at range still trips its trap and reveals
    /// any burial goods exactly as a kick would.
    pub(crate) fn shatter_urn(&mut self, id: StructureId, message: &str, events: &mut Vec<Event>) {
        let st = self.structure(id);
        let (at, storage) = (st.pos, st.container);
        self.spring_attached(id, events);
        self.unseal(id, events, false);
        self.remove_structure(id);
        events.extend(storage.map(Event::ContainerClosed));
        events.push(Event::Message(message.into()));
        self.spill(storage, at, events);
        self.cairn_damage(at, events);
        self.make_noise(at, SMASH, Sound::PotBreak, ActorId::PLAYER, true, events);
        self.disturb(at, events);
    }

    /// An urn carried and let fall: it does not survive the floor.
    pub(crate) fn drop_urn(&mut self, item: ItemId, events: &mut Vec<Event>) {
        self.break_carried_urn(item, self.player().pos, events);
    }

    pub(crate) fn break_carried_urn(
        &mut self,
        item: ItemId,
        here: GridPos,
        events: &mut Vec<Event>,
    ) {
        let storage = self.item(item).container;
        self.destroy_item(item);
        events.extend(storage.map(Event::ContainerClosed));
        events.push(Event::Message(
            "The urn breaks on the stone, and what it held rolls out of the ash.".into(),
        ));
        self.spill(storage, here, events);
        self.cairn_damage(here, events);
        self.make_noise(here, SMASH, Sound::PotBreak, ActorId::PLAYER, true, events);
    }

    /// Tips a storage out onto the floor. Pottery does not survive it.
    fn spill(&mut self, storage: Option<ContainerId>, at: GridPos, events: &mut Vec<Event>) {
        let Some(storage) = storage else { return };
        let mut broken = 0;
        let mut whole = Vec::new();
        for (item, _, _) in self.container(storage).items() {
            if self.item(item).kind == ItemKind::Amphora {
                self.shatter_amphora(item, at, events);
                broken += 1;
            } else if self.item(item).kind.is_fragile() {
                self.destroy_item(item);
                broken += 1;
            } else {
                whole.push(self.item(item).display_name());
                self.detach(item);
                self.reattach(item, ItemLocation::Ground(at), None);
            }
        }
        if broken > 0 {
            events.push(Event::Message(format!(
                "{broken} thing{} of fired clay broke with it.",
                if broken == 1 { "" } else { "s" }
            )));
        }
        if !whole.is_empty() {
            events.push(Event::Message(format!(
                "In the shards: {}.",
                whole.join(", ")
            )));
        } else if broken == 0 {
            events.push(Event::Message("Ash and bone, and nothing else.".into()));
        }
    }

    /// Snatching up a whole pile is quick and careless: each breakable
    /// thing in it is an Agility check at Easy, or it breaks.
    pub(crate) fn fumbles(&mut self, id: ItemId, events: &mut Vec<Event>) -> bool {
        if !self.item(id).kind.is_fragile() {
            return false;
        }
        let character = self.player().character.clone();
        let mut modifiers: Vec<Modifier> = self.burden_modifier().into_iter().collect();
        modifiers.extend(self.sight_modifier());
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Dodge,
            Difficulty::Easy,
            modifiers,
        );
        let kept = result.success;
        events.push(Event::Check(result));
        if kept {
            return false;
        }
        let name = self.item(id).display_name();
        let here = self.player().pos;
        if self.item(id).kind == ItemKind::Amphora {
            self.shatter_amphora(id, here, events);
            return true;
        }
        let jar = crate::oddments::is_organ_jar(self.item(id).kind);
        self.destroy_item(id);
        events.push(Event::Message(format!(
            "The {name} slips out of your hands and breaks."
        )));
        self.cairn_damage(here, events);
        self.make_noise(here, 4, Sound::PotBreak, ActorId::PLAYER, true, events);
        if jar {
            self.break_jar(here, events);
        }
        true
    }

    // ---- coffins, niches and things with goods on them ------------------

    /// Pries the pegged lid off a wooden coffin: ten turns with a
    /// crowbar, twice that with a blade and bare hands.
    pub(crate) fn pry_coffin(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let at = st.pos;
        if st.state == OpenState::Open || !self.player().pos.is_adjacent(at) {
            events.push(Event::Message("You can't reach that.".into()));
            return cost::FREE;
        }
        let crowbar = self.best_tool(ItemKind::Crowbar).is_some();
        let turns = if crowbar {
            COFFIN_TURNS
        } else {
            COFFIN_TURNS * 2
        };
        if self.player().stamina < 1 {
            events.push(Event::Message(
                "You are too spent to work a lid loose. Rest first.".into(),
            ));
            return cost::FREE;
        }
        self.player_mut().stamina -= 1;
        self.toiling = true;
        let st = &mut self.structures[id.0 as usize];
        st.state = OpenState::Open;
        st.broken = true;
        let storage = st.container;
        let lid_at = st.pos;
        self.wood_from(lid_at, events);
        events.push(Event::Message(if crowbar {
            "You set the crowbar under the lid and lean. The pegs let go one at a time (1 stamina)."
                .into()
        } else {
            "With no crowbar you work the lid loose a finger's width at a time. It takes twice as long (1 stamina)."
                .into()
        }));
        let (loudness, sound) = if crowbar {
            (PRY_COFFIN, Sound::CrowbarPry)
        } else {
            (loud::DRAG, Sound::LidOpen)
        };
        self.make_noise(at, loudness, sound, ActorId::PLAYER, true, events);
        self.spring_attached(id, events);
        self.unseal(id, events, true);
        events.extend(storage.map(Event::ContainerOpened));
        self.disturb(at, events);
        self.paced(turns * 100)
    }

    /// Looks over what lies on or in something open to the hand. A
    /// niche takes two turns to go through the first time. A loose
    /// wall stone takes one turn to slide out.
    pub(crate) fn rummage(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let (kind, at, storage) = (st.kind, st.pos, st.container);
        // A lid already off, or a chest left open, is looked into the
        // same way as what lies on an altar.
        let lidless = (kind.is_openable()
            || matches!(kind, StructureKind::Reliquary | StructureKind::PitGrave))
            && st.state == OpenState::Open
            && storage.is_some();
        if kind == StructureKind::Reliquary && !lidless {
            let line = self
                .reliquary_shut(id)
                .unwrap_or_else(|| "It will not open.".into());
            events.push(Event::Message(line));
            return cost::FREE;
        }
        if !(kind.is_surface() || lidless)
            || st.hidden
            || st.gone
            || !self.player().pos.is_adjacent(at)
        {
            events.push(Event::Message("You can't reach that.".into()));
            return cost::FREE;
        }
        let first = st.state == OpenState::Closed;
        // A grave opened by Unseal can still hold a cocked bow. The rite
        // lifted the lid from afar. This is the first hand to reach inside.
        if lidless && matches!(kind, StructureKind::Coffin | StructureKind::Sarcophagus) {
            self.spring_attached(id, events);
            if self.over.is_some() || self.player().health.is_down() {
                return cost::OPEN_CLOSE;
            }
        }
        self.structures[id.0 as usize].state = OpenState::Open;
        let mut spent = cost::FREE;
        let wall_stone = self.is_wall_stone(id);
        if first && wall_stone {
            events.push(Event::Message(crate::text::text().secrets.removed.clone()));
            self.make_noise(
                at,
                loud::DRAG,
                Sound::StoneLid,
                ActorId::PLAYER,
                true,
                events,
            );
            self.disturb(at, events);
            spent = cost::OPEN_CLOSE;
        } else if first && kind == StructureKind::Niche {
            events.push(Event::Message(
                "You go through the niche: bones, cloth gone to dust, and what was laid with them."
                    .into(),
            ));
            self.make_noise(
                at,
                loud::HANDLE,
                Sound::ItemTake,
                ActorId::PLAYER,
                true,
                events,
            );
            self.unseal(id, events, true);
            self.disturb(at, events);
            spent = self.paced(NICHE_TURNS * 100);
        }
        let empty = storage.is_none_or(|c| self.container(c).is_empty());
        if let Some(clue) = self.decoy_clue(id) {
            events.push(Event::Message(clue));
        } else if empty && wall_stone {
            events.push(Event::Message(crate::text::text().secrets.empty.clone()));
        } else if empty && lidless {
            events.push(Event::Message(format!(
                "There is nothing left in the {}.",
                kind.name()
            )));
        } else if empty && kind != StructureKind::Niche {
            events.push(Event::Message(format!(
                "There is nothing on the {}.",
                kind.name()
            )));
        }
        events.extend(storage.map(Event::ContainerOpened));
        spent
    }

    /// What a destroyed creature leaves on the floor: bones and rags
    /// that can be gone through, and now and then something it was
    /// buried wearing.
    pub(crate) fn leave_remains(&mut self, at: GridPos, kind: ActorKind) -> Option<StructureId> {
        let chance = match kind {
            ActorKind::BoneWalker | ActorKind::BarrowBowman => 25,
            ActorKind::Shambler
            | ActorKind::CairnWalker
            | ActorKind::Keener
            | ActorKind::Oathman => 40,
            _ => return None,
        };
        // Bodies without goods must not suppress a later burial roll on this tile.
        let bare = self.levels[at.level].cell(at.x, at.y).is_some_and(|c| {
            c.structures.iter().all(|&id| {
                let s = self.structure(id);
                s.kind == StructureKind::Remains && s.container.is_none()
            })
        });
        if !bare {
            return None;
        }
        let id = self.spawn_structure(StructureKind::Remains, at);
        if self.play_rng.percent(chance) {
            let burial = loot::Burial::new(loot::Rank::Commoner, 1, loot::TombState::Damp);
            let (low, high) = loot::Rank::Commoner.value();
            let budget = self.play_rng.range(low, high);
            let good = match self.play_rng.range(1, 3) {
                1 => Good::Coins,
                2 => Good::Jewellery,
                _ => Good::Weapon,
            };
            let finds = loot::good(&mut self.play_rng, good, budget, burial);
            self.stock(id, finds);
        }
        Some(id)
    }
}

/// The same order for a real pour and for its preview.
fn stack_targets(grid: &crate::container::Container, at: Option<(u32, u32)>) -> Vec<ItemId> {
    match at {
        Some((x, y)) => grid.get(x, y).into_iter().collect(),
        None => grid.items().into_iter().map(|(i, _, _)| i).collect(),
    }
}

/// A weight in tenths of a stone, written out: "4 stones", "2.5 stones".
pub fn stones(tenths: u32) -> String {
    let unit = if tenths == 10 { "stone" } else { "stones" };
    if tenths.is_multiple_of(10) {
        format!("{} {unit}", tenths / 10)
    } else {
        format!("{}.{} {unit}", tenths / 10, tenths % 10)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::{Action, ItemDest};
    use crate::background::Background;
    use crate::entity::{GemKind, Make};
    use crate::geom::Dir8;
    use crate::loot::{Burial, Find, Rank, TombState};
    use crate::world::{Interaction, InteractionTarget};

    const HALL: [&str; 5] = [
        "####################",
        "#@.................#",
        "#..................#",
        "#..................#",
        "####################",
    ];

    fn hall(background: Background) -> World {
        World::from_rows(&HALL, background, 5)
    }

    fn bag(w: &World) -> ContainerId {
        w.player_bag().expect("a bag")
    }

    /// Dead weight in the pack: coin by the stone, all in one cell.
    fn ballast(w: &mut World, tenths: u32) -> ItemId {
        let id = w
            .spawn_item(ItemKind::Coins, ItemLocation::Container(bag(w)))
            .expect("room for a purse");
        w.items[id.0 as usize].count = tenths * 10;
        id
    }

    /// Loads the looter to a burden.
    fn load_to(w: &mut World, burden: Burden) {
        let limit = w.carry_limit();
        let want = match burden {
            Burden::Unburdened => return,
            Burden::Burdened => limit + limit / 4,
            Burden::Overloaded => limit * 2 - 5,
            Burden::Pinned => limit * 2 + 10,
        };
        let short = want - w.carried_weight();
        ballast(w, short);
        assert_eq!(w.burden(), burden);
    }

    #[test]
    fn pickup_at_each_boundary_matches_actual_burden_and_footing() {
        for (quarters, expected) in [
            (4, Burden::Unburdened),
            (6, Burden::Burdened),
            (8, Burden::Overloaded),
            (9, Burden::Pinned),
        ] {
            let mut w = hall(Background::Thief);
            let item = w
                .spawn_item(ItemKind::Axe, ItemLocation::Ground(w.player().pos))
                .unwrap();
            let goal = w.carry_limit() * quarters / 4;
            let ballast_weight = goal - w.loaded_weight(item) - w.carried_weight();
            ballast(&mut w, ballast_weight);
            let before = w.carried_weight();
            let preview = w.pickup_load(&[item], &w.carried_storages(), None, false);
            assert_eq!(preview.weight, Some(goal));
            assert_eq!(w.carried_weight(), before);
            assert_eq!(w.burden_at(goal), expected);
            assert_eq!(expected.can_creep_stone(), quarters == 4);
            assert!(w.take(item).1);
            assert_eq!(w.carried_weight(), goal);
            assert_eq!(w.burden(), expected);
        }
    }

    #[test]
    fn pickup_predicts_per_stack_weights_and_partial_pours_without_moving_anything() {
        let mut w = hall(Background::Thief);
        let bag = bag(&w);
        let here = ItemLocation::Ground(w.player().pos);
        let coins = w
            .spawn_item(ItemKind::Coins, ItemLocation::Container(bag))
            .unwrap();
        let id = w.spawn_item(ItemKind::Coins, here).unwrap();
        w.items[coins.0 as usize].count = w.cell_holds(ItemKind::Coins, true) - 1;
        w.items[id.0 as usize].count = 5;
        let at = w
            .container(bag)
            .items()
            .into_iter()
            .find_map(|(i, x, y)| (i == coins).then_some((x, y)));
        let before = w.carried_weight();
        let preview = w.pickup_load(&[id], &[bag], at, false);
        assert!(preview.partial);
        // The last coin fills an already counted tenth of a stone.
        assert_eq!(preview.weight, Some(before));
        assert_eq!(w.item(id).count, 5);
        assert!(w.move_to_container(id, bag, at));
        assert_eq!(w.item(id).count, 4);
        assert_eq!(preview.weight, Some(w.carried_weight()));
        assert_eq!(w.pickup_load(&[id], &[bag], at, false).weight, None);
    }

    #[test]
    fn taking_a_pile_accounts_for_stacks_created_by_earlier_items() {
        let mut w = hall(Background::Thief);
        let here = ItemLocation::Ground(w.player().pos);
        let ids = [
            ItemKind::Arrows,
            ItemKind::Arrows,
            ItemKind::Coins,
            ItemKind::Coins,
        ]
        .map(|kind| w.spawn_item(kind, here).unwrap());
        for i in ids {
            w.items[i.0 as usize].count = 1;
        }
        let preview = w.pickup_load(&ids, &w.carried_storages(), None, true);
        assert!(!preview.fragile && !preview.partial);
        for i in ids {
            assert!(w.take(i).1);
        }
        assert_eq!(preview.weight, Some(w.carried_weight()));
    }

    fn made(kind: ItemKind, make: Make) -> Find {
        Find {
            make: Some(make),
            ..Find::plain(kind)
        }
    }

    fn structure_at(w: &World, x: i32, y: i32) -> StructureId {
        *w.levels[1]
            .cell(x, y)
            .and_then(|c| c.structures.first())
            .expect("a structure there")
    }

    fn act(w: &mut World, id: StructureId, how: Interaction) -> Vec<Event> {
        w.perform(Action::Interact(InteractionTarget::Structure(id), how))
    }

    #[test]
    fn a_mule_is_burdened_where_others_are_overloaded() {
        let mut w = hall(Background::Gravedigger);
        while w.player().character.skill(Skill::Packing) < 6 {
            w.player_mut().character.raise_skill(Skill::Packing);
        }
        let limit = w.carry_limit();
        let short = limit * 8 / 5 - w.carried_weight();
        ballast(&mut w, short);
        let load = w.carried_weight();
        assert!(load * 2 > limit * 3, "past the burdened band of others");
        assert_eq!(w.burden(), Burden::Burdened);
        ballast(&mut w, limit / 4);
        assert_eq!(w.burden(), Burden::Overloaded);
    }

    #[test]
    fn the_load_is_everything_carried_and_everything_in_it() {
        let mut w = hall(Background::Warrior);
        let by_hand: u32 = w
            .player()
            .equipment
            .iter()
            .flatten()
            .map(|i| w.loaded_weight(*i))
            .sum();
        assert_eq!(w.carried_weight(), by_hand);
        let before = w.carried_weight();
        w.spawn_item(ItemKind::Sword, ItemLocation::Container(bag(&w)));
        assert_eq!(w.carried_weight(), before + 30);
        // A hundred coins weigh a stone; a sack of them weighs what is
        // in it and a little more.
        ballast(&mut w, 10);
        assert_eq!(w.carried_weight(), before + 40);
        // Sixteen stones, and four for each point of Strength and Packing.
        let ch = &w.player().character;
        let want = crate::rules::CARRY_BASE as u32
            + 4 * ch.attribute(crate::rules::Attribute::Strength) as u32
            + 4 * ch.skill(Skill::Packing) as u32;
        assert_eq!(w.carry_limit(), want * 10);
        assert_eq!(stones(25), "2.5 stones");
        assert_eq!(stones(10), "1 stone");
    }

    #[test]
    fn a_burdened_step_is_slow_and_loud_and_gives_nothing_back() {
        let mut w = hall(Background::Warrior);
        let t = w.time();
        w.perform(Action::Move(Dir8::E));
        assert_eq!(w.time() - t, 100);

        load_to(&mut w, Burden::Burdened);
        w.player_mut().stamina = 3;
        let t = w.time();
        let events = w.perform(Action::Move(Dir8::E));
        assert_eq!(w.time() - t, 150);
        assert!(w.loudest >= BURDENED_STEP);
        assert!(events.iter().any(|e| matches!(e, Event::ActorMoved { .. })));
        for _ in 0..12 {
            w.perform(Action::Move(Dir8::E));
        }
        assert_eq!(w.player().stamina, 3, "walking under a load is no rest");
        assert_eq!(w.burden_modifier().map(|m| m.value), Some(-2));
    }

    #[test]
    fn an_overloaded_looter_pays_for_every_five_steps_and_a_pinned_one_stays() {
        let mut w = hall(Background::Warrior);
        load_to(&mut w, Burden::Overloaded);
        let stamina = w.player().stamina;
        let t = w.time();
        for _ in 0..10 {
            w.perform(Action::Move(Dir8::E));
        }
        assert_eq!(w.time() - t, 2000);
        assert_eq!(w.player().stamina, stamina - 2);
        assert_eq!(w.burden_modifier().map(|m| m.value), Some(-4));
        // Spent, they cannot drag it further.
        w.player_mut().stamina = 0;
        let at = w.player().pos;
        w.perform(Action::Move(Dir8::E));
        assert_eq!(w.player().pos, at);

        let mut w = hall(Background::Warrior);
        load_to(&mut w, Burden::Pinned);
        let (at, t) = (w.player().pos, w.time());
        let events = w.perform(Action::Move(Dir8::E));
        assert_eq!((w.player().pos, w.time()), (at, t));
        assert!(matches!(&events[0], Event::Message(m) if m.contains("cannot move")));
        // Dropping the pack is free and sets them loose.
        let pack = w.player().equipment[EquipSlot::Bag.index()].expect("a pack");
        w.perform(Action::MoveItem(pack, ItemDest::Ground));
        assert_eq!(w.burden(), Burden::Unburdened);
        w.perform(Action::Move(Dir8::E));
        assert_ne!(w.player().pos, at);
    }

    #[test]
    fn tidy_keeps_rotations_and_split_stacks_without_spending_a_turn() {
        let mut w = hall(Background::Thief);
        let pack = bag(&w);
        for (id, _, _) in w.container(pack).items() {
            w.drop_item(id);
        }
        let blade = w
            .spawn_item(ItemKind::Sword, ItemLocation::Ground(w.player().pos))
            .unwrap();
        w.perform(Action::Rotate(blade));
        assert!(w.move_to_container(blade, pack, Some((3, 4))));
        let coins = ballast(&mut w, 4);
        w.perform(Action::Split(coins));
        let before = w.items.clone();
        let turn = w.turn();
        w.perform(Action::TidyBag);
        assert_eq!(w.turn(), turn);
        assert_eq!(w.items, before);
        for x in 0..3 {
            assert_eq!(w.container(pack).get(x, 0), Some(blade));
        }
        let tidy = w.container(pack).clone();
        w.perform(Action::TidyBag);
        assert_eq!(w.container(pack), &tidy);
    }

    #[test]
    fn a_tighter_hand_packed_bag_is_left_alone() {
        let mut w = hall(Background::Thief);
        let pack = bag(&w);
        for (id, _, _) in w.container(pack).items() {
            w.drop_item(id);
        }
        // The coifs must go after the first sword to fit in a 6 by 5 bag.
        use ItemKind::*;
        for kind in [
            TwoHandedAxe,
            Spear,
            Sword,
            ChainmailCoif,
            ChainmailCoif,
            Sword,
        ] {
            w.spawn_item(kind, ItemLocation::Container(pack)).unwrap();
        }
        let tight = w.container(pack).clone();
        let feedback = w.perform(Action::TidyBag);
        assert!(feedback
            .iter()
            .any(|e| matches!(e, Event::Message(s) if *s == crate::hints::words().pack.tight)));
        assert_eq!(w.container(pack), &tight);
    }

    #[test]
    fn drop_preview_obeys_stack_capacity_belt_and_nesting() {
        let mut w = hall(Background::Thief);
        let pack = bag(&w);
        let coins = ballast(&mut w, 10);
        let more = ballast(&mut w, 1);
        let (_, x, y) = w
            .container(pack)
            .items()
            .into_iter()
            .find(|i| i.0 == coins)
            .unwrap();
        assert!(!w.can_place_at(more, pack, x, y));
        w.items[coins.0 as usize].count -= 1;
        assert!(w.can_place_at(more, pack, x, y));
        assert_eq!(w.item(coins).count, 99);
        let bag = w.player().equipment[EquipSlot::Bag.index()].unwrap();
        assert!(!w.can_place_at(bag, pack, 5, 4));
        let axe = w
            .spawn_item(ItemKind::Axe, ItemLocation::Ground(w.player().pos))
            .unwrap();
        w.perform(Action::Rotate(axe));
        assert!(!w.can_place_at(axe, w.belt(), 0, 0));
        assert!(w.can_place_at(axe, pack, 4, 4));
    }

    #[test]
    fn like_goes_with_like_up_to_what_a_cell_holds() {
        let mut w = hall(Background::Thief);
        let here = w.player().pos;
        let pack = bag(&w);
        let silver = |w: &mut World, n: u32, place| {
            w.put(
                Find {
                    count: n,
                    ..made(ItemKind::Coins, Make::Silver)
                },
                place,
            )
            .expect("placed")
        };
        let first = silver(&mut w, 60, ItemLocation::Container(pack));
        let second = silver(&mut w, 70, ItemLocation::Ground(here));
        w.perform(Action::Interact(
            InteractionTarget::Item(second),
            Interaction::Take,
        ));
        // A hundred to the cell; the rest takes a cell of its own.
        assert_eq!(w.item(first).count, 100);
        assert_eq!(w.item(second).count, 30);
        assert_eq!(w.item(second).location, ItemLocation::Container(pack));
        // A small purse goes into the other and is gone.
        let third = silver(&mut w, 20, ItemLocation::Ground(here));
        w.perform(Action::Interact(
            InteractionTarget::Item(third),
            Interaction::Take,
        ));
        assert_eq!(w.item(second).count, 50);
        assert_eq!(w.item(third).location, ItemLocation::Gone);
        // Gold does not go with silver, nor one stone with another.
        let gold = w
            .put(
                made(ItemKind::Coins, Make::Gold),
                ItemLocation::Ground(here),
            )
            .expect("placed");
        assert!(!w.stacks_with(gold, second));
        let stone = |w: &mut World, gem| {
            w.put(
                Find {
                    gem: Some(gem),
                    ..Find::plain(ItemKind::Gem)
                },
                ItemLocation::Ground(here),
            )
            .expect("placed")
        };
        let (a, b, c) = (
            stone(&mut w, GemKind::Amber),
            stone(&mut w, GemKind::Amber),
            stone(&mut w, GemKind::Ruby),
        );
        assert!(w.stacks_with(a, b));
        assert!(!w.stacks_with(a, c));
        // Swords never share.
        let s1 = w
            .spawn_item(ItemKind::Sword, ItemLocation::Ground(here))
            .unwrap();
        let s2 = w
            .spawn_item(ItemKind::Sword, ItemLocation::Ground(here))
            .unwrap();
        assert!(!w.stacks_with(s1, s2));
        // Dragged onto a stack at its cell, it pours in.
        let (x, y) = w
            .container(pack)
            .items()
            .into_iter()
            .find(|(i, _, _)| *i == second)
            .map(|(_, x, y)| (x, y))
            .expect("in the pack");
        let fourth = silver(&mut w, 10, ItemLocation::Ground(here));
        w.perform(Action::MoveItem(
            fourth,
            ItemDest::Container(pack, Some((x, y))),
        ));
        assert_eq!(w.item(second).count, 60);
    }

    #[test]
    fn nothing_ever_shares_a_cell_however_things_are_moved() {
        let mut w = World::from_rows(
            &["#####", "#@C.#", "#...#", "#####"],
            Background::Gravedigger,
            9,
        );
        let chest = structure_at(&w, 2, 1);
        act(&mut w, chest, Interaction::Open);
        let storage = w.structure(chest).container.expect("storage");
        let pack = bag(&w);
        let here = w.player().pos;
        for kind in [
            ItemKind::Sword,
            ItemKind::Shield,
            ItemKind::BurialMask,
            ItemKind::Amphora,
            ItemKind::Coins,
            ItemKind::Coins,
            ItemKind::Gem,
            ItemKind::Spear,
            ItemKind::Bowl,
            ItemKind::ChainmailCoat,
        ] {
            w.spawn_item(kind, ItemLocation::Container(storage));
            w.spawn_item(kind, ItemLocation::Ground(here));
        }
        let mut rng = crate::rng::Rng::new(77);
        for _ in 0..600 {
            let item = ItemId(rng.below_incl(w.items.len() as u32 - 1));
            let dest = match rng.below_incl(4) {
                0 => ItemDest::Ground,
                1 => ItemDest::Container(pack, None),
                2 => ItemDest::Container(storage, None),
                3 => ItemDest::Container(pack, Some((rng.below_incl(6), rng.below_incl(5)))),
                _ => ItemDest::Container(storage, Some((rng.below_incl(8), rng.below_incl(6)))),
            };
            if w.item(item).location == ItemLocation::Gone || w.item(item).kind == ItemKind::Bag {
                continue;
            }
            w.perform(Action::MoveItem(item, dest));
            for c in [pack, storage] {
                let cont = w.container(c);
                let taken = (0..cont.width)
                    .flat_map(|x| (0..cont.height).map(move |y| (x, y)))
                    .filter(|(x, y)| cont.get(*x, *y).is_some())
                    .count() as u32;
                let area: u32 = cont
                    .items()
                    .iter()
                    .map(|(i, _, _)| {
                        let (iw, ih) = w.item(*i).kind.grid_size();
                        iw * ih
                    })
                    .sum();
                assert_eq!(taken, area, "cells taken match the items lying in them");
                for (i, x, y) in cont.items() {
                    assert_eq!(w.item(i).location, ItemLocation::Container(c));
                    let (iw, ih) = w.item(i).kind.grid_size();
                    assert!(x + iw <= cont.width && y + ih <= cont.height);
                    assert!(w.item(i).count <= w.item(i).kind.stack_limit().max(20));
                }
            }
        }
    }

    #[test]
    fn a_necklace_comes_off_a_statue_without_opening_anything() {
        let mut w = World::from_rows(&["#####", "#@T.#", "#####"], Background::Thief, 3);
        let statue = structure_at(&w, 2, 1);
        w.stock(statue, vec![made(ItemKind::Necklace, Make::Silver)]);
        let storage = w.structure(statue).container.expect("a neck to hang it on");
        let necklace = w.container(storage).items()[0].0;
        assert_eq!(w.item(necklace).display_name(), "silver necklace");
        // It is offered, and looking it over shows what it wears.
        let offered = w.interactions_at(w.structure(statue).pos);
        assert_eq!(
            offered[0],
            (InteractionTarget::Structure(statue), Interaction::Rummage)
        );
        let events = act(&mut w, statue, Interaction::Rummage);
        assert!(events.contains(&Event::ContainerOpened(storage)));
        let t = w.turn();
        w.perform(Action::MoveItem(
            necklace,
            ItemDest::Equip(EquipSlot::Trinket),
        ));
        assert_eq!(
            w.item(necklace).location,
            ItemLocation::Equipped(EquipSlot::Trinket)
        );
        assert_eq!(w.turn() - t, 1);
        assert!(w.container(storage).is_empty());
        // From across the room it cannot be had.
        let mut far = World::from_rows(&["######", "#@.T.#", "######"], Background::Thief, 3);
        let statue = structure_at(&far, 3, 1);
        far.stock(statue, vec![made(ItemKind::Necklace, Make::Gold)]);
        let storage = far.structure(statue).container.unwrap();
        let necklace = far.container(storage).items()[0].0;
        far.perform(Action::MoveItem(
            necklace,
            ItemDest::Equip(EquipSlot::Trinket),
        ));
        assert_eq!(
            far.item(necklace).location,
            ItemLocation::Container(storage)
        );
    }

    fn urn_room() -> (World, StructureId) {
        let mut w = World::from_rows(
            &["########", "#@U....#", "#......#", "########"],
            Background::Thief,
            4,
        );
        let urn = structure_at(&w, 2, 1);
        w.stock(
            urn,
            vec![
                made(ItemKind::Ring, Make::Gold),
                Find::plain(ItemKind::OrganJar),
            ],
        );
        // Hands free for it.
        for slot in [EquipSlot::MainHand, EquipSlot::OffHand] {
            if let Some(held) = w.player().equipment[slot.index()] {
                w.destroy_item(held);
            }
        }
        (w, urn)
    }

    #[test]
    fn an_urn_can_be_carried_out_whole() {
        let (mut w, urn) = urn_room();
        let before = w.carried_weight();
        let events = act(&mut w, urn, Interaction::Lift);
        assert!(w.structure(urn).gone);
        assert!(w.levels[1].cell(2, 1).unwrap().structures.is_empty());
        let carried = w.player().equipment[EquipSlot::OffHand.index()].expect("in the arms");
        assert_eq!(w.item(carried).kind, ItemKind::Urn);
        // Five stones of urn, and what is in it.
        assert_eq!(w.carried_weight() - before, 50 + 20);
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains("7 stones"))));
        // It walks out with them, and what is in it can be had.
        for _ in 0..4 {
            w.perform(Action::Move(Dir8::E));
        }
        let inside = w.item(carried).container.expect("the urn's own hollow");
        assert_eq!(w.container(inside).items().len(), 2);
        assert!(w.storage_in_reach(inside));
        // Let fall, it breaks: the ring rolls out, the jar breaks too.
        let events = w.perform(Action::MoveItem(carried, ItemDest::Ground));
        assert_eq!(w.item(carried).location, ItemLocation::Gone);
        assert!(events.iter().any(|e| matches!(
            e,
            Event::Sound {
                sound: Sound::PotBreak,
                ..
            }
        )));
        let here = w.player().pos;
        let floor = &w.levels[1].cell(here.x, here.y).unwrap().items;
        assert_eq!(floor.len(), 1);
        assert_eq!(w.item(floor[0]).display_name(), "gold ring");
        assert!(w.loudest >= SMASH);
    }

    #[test]
    fn what_stands_open_can_be_looked_into_again() {
        let mut w = World::from_rows(
            &["########", "#U@U...#", "#.S....#", "########"],
            Background::Thief,
            4,
        );
        let (left, right) = (structure_at(&w, 1, 1), structure_at(&w, 3, 1));
        for urn in [left, right] {
            w.stock(urn, vec![made(ItemKind::Ring, Make::Gold)]);
        }
        let offered = |w: &World, id: StructureId| -> Vec<Interaction> {
            w.interactions_at(w.structure(id).pos)
                .into_iter()
                .filter(|(t, _)| *t == InteractionTarget::Structure(id))
                .map(|(_, a)| a)
                .collect()
        };
        // A shut urn is opened, not looked over.
        assert!(!offered(&w, left).contains(&Interaction::Rummage));
        act(&mut w, left, Interaction::Open);
        act(&mut w, right, Interaction::Open);

        // The first urn still stands open, with the second one shown.
        // Looking into it comes before shutting it, and a plain click
        // looks.
        let first = offered(&w, left);
        let look = first.iter().position(|a| *a == Interaction::Rummage);
        let shut = first.iter().position(|a| *a == Interaction::Close);
        assert!(look.is_some() && look < shut, "{first:?}");
        assert_eq!(
            w.default_interaction(w.structure(left).pos),
            Some((InteractionTarget::Structure(left), Interaction::Rummage))
        );
        let storage = w.structure(left).container.unwrap();
        let t = w.turn();
        let events = act(&mut w, left, Interaction::Rummage);
        assert!(events.contains(&Event::ContainerOpened(storage)));
        assert_eq!(w.turn(), t, "a look costs nothing");
        assert_eq!(w.structure(left).state, OpenState::Open);

        // An emptied one says so, and is still shown.
        for (item, ..) in w.container(storage).items() {
            w.destroy_item(item);
        }
        let events = act(&mut w, left, Interaction::Rummage);
        assert!(events.contains(&Event::Message("There is nothing left in the urn.".into())));
        assert!(events.contains(&Event::ContainerOpened(storage)));

        // A sarcophagus with its lid off is looked into the same way.
        let tomb = structure_at(&w, 2, 2);
        w.stock(tomb, vec![made(ItemKind::Ring, Make::Gold)]);
        assert!(!offered(&w, tomb).contains(&Interaction::Rummage));
        w.structures[tomb.0 as usize].state = OpenState::Open;
        assert_eq!(offered(&w, tomb)[0], Interaction::Rummage);
        assert!(
            !offered(&w, tomb).contains(&Interaction::Close),
            "the lid is on the floor"
        );
        let storage = w.structure(tomb).container.unwrap();
        let events = act(&mut w, tomb, Interaction::Rummage);
        assert!(events.contains(&Event::ContainerOpened(storage)));
    }

    #[test]
    fn an_urn_can_be_opened_or_smashed_where_it_stands() {
        let (mut w, urn) = urn_room();
        let storage = w.structure(urn).container.unwrap();
        let events = act(&mut w, urn, Interaction::Open);
        assert!(events.contains(&Event::ContainerOpened(storage)));
        assert!(w.storage_in_reach(storage));

        let (mut w, urn) = urn_room();
        let t = w.turn();
        act(&mut w, urn, Interaction::Smash);
        assert_eq!(w.turn() - t, 1);
        assert!(w.loudest >= SMASH);
        assert!(w.structure(urn).gone);
        let floor = &w.levels[1].cell(2, 1).unwrap().items;
        assert_eq!(floor.len(), 1, "the ring; the jar went with the urn");
        // An urn nobody has opened holds what its dead were sent with.
        let mut w = World::from_rows(&["#####", "#@U.#", "#####"], Background::Thief, 21);
        let urn = structure_at(&w, 2, 1);
        w.bury(urn, Burial::new(Rank::Noble, 1, TombState::SealedDry));
        act(&mut w, urn, Interaction::Smash);
        assert!(!w.levels[1].cell(2, 1).unwrap().items.is_empty());
    }

    #[test]
    fn a_coffin_is_pried_in_ten_turns_with_a_crowbar_and_twenty_without() {
        let rows = ["#####", "#@K.#", "#####"];
        let mut w = World::from_rows(&rows, Background::Gravedigger, 6);
        w.spawn_item(ItemKind::Crowbar, ItemLocation::Container(bag(&w)));
        assert!(w.best_tool(ItemKind::Crowbar).is_some());
        let coffin = structure_at(&w, 2, 1);
        w.bury(coffin, Burial::new(Rank::Warrior, 1, TombState::SealedDry));
        let t = w.turn();
        let events = act(&mut w, coffin, Interaction::Open);
        assert_eq!(w.turn() - t, 10);
        assert!(w.loudest >= PRY_COFFIN);
        let storage = w.structure(coffin).container.unwrap();
        assert!(events.contains(&Event::ContainerOpened(storage)));
        assert!(w.structure(coffin).burial.is_none());

        // A warrior has arms, unless someone got there first. What is
        // too long for the box lies along the body, on top.
        let with_goods = (0..20)
            .filter(|seed| {
                let mut w = World::from_rows(&rows, Background::Gravedigger, *seed);
                let coffin = structure_at(&w, 2, 1);
                w.bury(coffin, Burial::new(Rank::Warrior, 1, TombState::SealedDry));
                act(&mut w, coffin, Interaction::Open);
                let storage = w.structure(coffin).container.unwrap();
                let beside = &w.levels[1].cell(2, 1).unwrap().items;
                !w.container(storage).is_empty() || !beside.is_empty()
            })
            .count();
        assert!(with_goods >= 14, "{with_goods} of 20");

        let mut w = World::from_rows(&rows, Background::Mage, 6);
        assert!(w.best_tool(ItemKind::Crowbar).is_none());
        let coffin = structure_at(&w, 2, 1);
        let t = w.turn();
        act(&mut w, coffin, Interaction::Open);
        assert_eq!(w.turn() - t, 20);
    }

    #[test]
    fn a_niche_takes_two_turns_and_a_plastered_one_must_be_found() {
        let mut w = World::from_rows(&["#####", "#@N.#", "#.N.#", "#####"], Background::Thief, 8);
        let open = structure_at(&w, 2, 1);
        let walled = structure_at(&w, 2, 2);
        w.bury(open, Burial::new(Rank::Noble, 1, TombState::Damp));
        w.bury(walled, Burial::new(Rank::Noble, 1, TombState::Damp));
        w.structures[walled.0 as usize].hidden = true;
        let storage = w.structure(open).container.unwrap();
        assert!(
            !w.storage_in_reach(storage),
            "not before it is gone through"
        );
        let t = w.turn();
        act(&mut w, open, Interaction::Rummage);
        assert_eq!(w.turn() - t, 2);
        assert!(w.storage_in_reach(storage));
        assert!(!w.container(storage).is_empty());
        let t = w.turn();
        act(&mut w, open, Interaction::Rummage);
        assert_eq!(w.turn(), t, "a second look is free");
        // The walled niche is not there to be used until a search
        // finds it.
        assert!(w.interactions_at(w.structure(walled).pos).is_empty());
        for _ in 0..40 {
            if !w.structure(walled).hidden {
                break;
            }
            w.perform(Action::Search);
        }
        assert!(!w.structure(walled).hidden);
        assert!(!w.interactions_at(w.structure(walled).pos).is_empty());
    }

    #[test]
    fn searching_a_wall_exposes_its_cache_but_only_rummaging_opens_it() {
        let words = &crate::text::text().secrets;
        for (kind, message, turns) in [
            (StructureKind::Flagstone, &words.found_stone, 1),
            (StructureKind::Niche, &words.found_niche, 2),
        ] {
            let mut w = hall(Background::Thief);
            let here = w.player().pos;
            let at = here.offset(0, -1);
            let id = w.spawn_structure(kind, at);
            w.structures[id.0 as usize].hidden = true;
            let storage = w.structure(id).container.unwrap();
            let ring = w
                .put(
                    made(ItemKind::Ring, Make::Silver),
                    ItemLocation::Container(storage),
                )
                .unwrap();
            let take = Action::MoveItem(ring, ItemDest::Container(bag(&w), None));
            let search = |w: &mut World, die| {
                w.play_rng = (0..1000)
                    .map(crate::rng::Rng::new)
                    .find(|r| {
                        let mut r = r.clone();
                        (r.range(1, 6), r.range(1, 6)) == (die, die)
                    })
                    .unwrap();
                w.perform(Action::Search)
            };
            search(&mut w, 1);
            assert!(w.structure(id).hidden && w.interactions_at(at).is_empty());
            assert_eq!(w.masonry_command(id), None);
            assert_eq!(w.storage_name(storage), words.wall);
            assert!(act(&mut w, id, Interaction::Examine).contains(&Event::Blocked));
            assert!(w
                .interact(InteractionTarget::Item(ring), Interaction::Examine)
                .contains(&Event::Blocked));
            let t = w.turn();
            act(&mut w, id, Interaction::Rummage);
            w.perform(take);
            assert_eq!(w.turn(), t);
            assert_eq!(w.item(ring).location, ItemLocation::Container(storage));

            assert!(search(&mut w, 6).contains(&Event::Message(message.clone())));
            assert_eq!(
                w.default_interaction(at),
                Some((InteractionTarget::Structure(id), Interaction::Rummage))
            );
            assert!(!w.storages_in_reach().contains(&storage));
            if kind == StructureKind::Flagstone {
                assert_eq!(w.masonry_command(id), Some(words.remove.as_str()));
                assert!(act(&mut w, id, Interaction::Examine)
                    .contains(&Event::Message(words.examine_stone.clone())));
            }
            let t = w.turn();
            w.perform(take);
            assert_eq!(w.item(ring).location, ItemLocation::Container(storage));
            w.player_mut().pos = here.offset(3, 0);
            w.refresh_sight();
            act(&mut w, id, Interaction::Rummage);
            assert_eq!(w.structure(id).state, OpenState::Closed);
            w.player_mut().pos = here;
            w.refresh_sight();
            assert!(
                act(&mut w, id, Interaction::Rummage).contains(&Event::ContainerOpened(storage))
            );
            assert_eq!(w.turn() - t, turns);
            assert!(w.item_in_reach(ring));
            w.player_mut().pos = here.offset(3, 0);
            w.refresh_sight();
            w.perform(take);
            assert_eq!(w.item(ring).location, ItemLocation::Container(storage));
            w.player_mut().pos = here;
            w.refresh_sight();
            w.perform(take);
            assert_eq!(w.item(ring).location, ItemLocation::Container(bag(&w)));

            let mut w: World = postcard::from_bytes(&postcard::to_allocvec(&w).unwrap()).unwrap();
            w.refresh_sight();
            assert!(!w.is_passable(at) && !w.structure(id).hidden);
            assert!(w.storage_in_reach(storage));
            if kind == StructureKind::Flagstone {
                assert_eq!(w.masonry_command(id), Some(words.look.as_str()));
                assert_eq!(w.storage_name(storage), words.hollow);
                assert!(act(&mut w, id, Interaction::Examine)
                    .contains(&Event::Message(words.examine_hollow.clone())));
            }
            let t = w.turn();
            act(&mut w, id, Interaction::Rummage);
            assert!(w.container(storage).is_empty());
            assert_eq!(w.turn(), t);
        }
    }

    #[test]
    fn a_loose_flagstone_in_the_floor_still_opens_on_discovery() {
        let mut w = hall(Background::Thief);
        let id = w.spawn_structure(StructureKind::Flagstone, w.player().pos.offset(1, 0));
        w.structures[id.0 as usize].hidden = true;
        assert_eq!(w.find_caches(&mut Vec::new()), 1);
        assert_eq!(w.masonry_command(id), None);
        assert_eq!(w.structure_name(id), StructureKind::Flagstone.name());
        assert!(w.storage_in_reach(w.structure(id).container.unwrap()));
        let t = w.turn();
        act(&mut w, id, Interaction::Rummage);
        assert_eq!(w.turn(), t);
    }

    #[test]
    fn a_stone_is_named_by_lore_once_or_not_at_all() {
        let mut named = 0;
        for seed in 0..40 {
            let mut w = World::from_rows(&["####", "#@.#", "####"], Background::Mage, seed);
            let here = w.player().pos;
            let stone = w
                .put(
                    Find {
                        gem: Some(GemKind::Sapphire),
                        ..Find::plain(ItemKind::Gem)
                    },
                    ItemLocation::Ground(here),
                )
                .unwrap();
            assert_eq!(w.item(stone).display_name(), "uncut stone");
            // Unnamed, it is priced as the cheapest it could be.
            assert_eq!(w.item(stone).value(), 200);
            let events = w.perform(Action::Interact(
                InteractionTarget::Item(stone),
                Interaction::Take,
            ));
            assert!(events
                .iter()
                .any(|e| matches!(e, Event::Check(c) if c.skill == Skill::Lore)));
            assert!(w.item(stone).studied);
            if w.item(stone).identified {
                named += 1;
                assert_eq!(w.item(stone).display_name(), "sapphire");
                assert_eq!(w.item(stone).value(), 2000);
            }
            // There is no second look.
            w.perform(Action::MoveItem(stone, ItemDest::Ground));
            let events = w.perform(Action::Interact(
                InteractionTarget::Item(stone),
                Interaction::Take,
            ));
            assert!(!events.iter().any(|e| matches!(e, Event::Check(_))));
        }
        assert!(named > 5 && named < 40, "{named} of 40");
    }

    #[test]
    fn what_falls_leaves_remains_that_can_be_gone_through() {
        let mut w = World::from_rows(&["#####", "#@..#", "#####"], Background::Warrior, 2);
        let at = GridPos::new(1, 2, 1);
        w.leave_remains(at, ActorKind::BoneWalker);
        let remains = structure_at(&w, 2, 1);
        assert_eq!(w.structure(remains).kind, StructureKind::Remains);
        let storage = w.structure(remains).container.unwrap();
        assert!(w.storage_in_reach(storage));
        // Rats leave nothing, and nothing piles on a thing already there.
        w.leave_remains(at, ActorKind::Shambler);
        assert_eq!(w.levels[1].cell(2, 1).unwrap().structures.len(), 1);
        w.leave_remains(GridPos::new(1, 3, 1), ActorKind::RatPack);
        assert!(w.levels[1].cell(3, 1).unwrap().structures.is_empty());
    }

    /// The milestone's done line, third part: a looter who could have
    /// walked away from a shambler is caught by it under a load.
    #[test]
    fn an_overloaded_looter_is_caught_by_something_they_could_have_outrun() {
        let rows = [
            "########################################",
            "#s...@.................................#",
            "########################################",
        ];
        let flee = |burden: Burden| {
            let mut w = World::from_rows(&rows, Background::Warrior, 12);
            load_to(&mut w, burden);
            let shambler = w.find(ActorKind::Shambler);
            let mut events = Vec::new();
            w.start_hunting(shambler, false, &mut events);
            let mut struck = false;
            for _ in 0..30 {
                let events = w.perform(Action::Move(Dir8::E));
                struck |= events.iter().any(|e| matches!(e, Event::Attack(_)));
                if w.death().is_some() {
                    break;
                }
            }
            let gap = w.actor(shambler).pos.distance(w.player().pos);
            (struck, gap)
        };
        let (struck, gap) = flee(Burden::Unburdened);
        assert!(!struck && gap > 4, "walked away: gap {gap}");
        let (struck, gap) = flee(Burden::Overloaded);
        assert!(struck, "caught: gap {gap}");
    }
}
