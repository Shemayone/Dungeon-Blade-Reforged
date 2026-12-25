//! The twelve artifacts, one in each of the kept houses (`delves.rs`).
//! Each does one thing, outright. The words are in
//! `data/text/artifacts.ron`.
//!
//! What an artifact has done today is kept on the thing itself: its `fuel`
//! is the day it was last used, and one, and at dawn it is ready again.
//! `bright` is a choice the looter has made with it: the helm shuttered,
//! the tally in hand.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::LazyLock;

use serde::Deserialize;

use crate::action::{cost, Action};
use crate::actor::ActorId;
use crate::check::{resolve_against, CheckResult, Modifier};
use crate::combat::Family;
use crate::entity::{
    EquipSlot, Item, ItemId, ItemKind, ItemLocation, OpenState, StructureId, StructureKind,
};
use crate::geom::GridPos;
use crate::noise::Sound;
use crate::rules::Character;
use crate::schedule::TURN;
use crate::tile::Tile;
use crate::world::{Event, Interaction, InteractionTarget, World};
use crate::wound::Severity;

/// All of them, from the least to the greatest.
pub const ARTIFACTS: [ItemKind; 12] = [
    ItemKind::TitheScales,
    ItemKind::OtterClasp,
    ItemKind::HearthRing,
    ItemKind::LampbearersHelm,
    ItemKind::ReedWhistle,
    ItemKind::SmithKingsNail,
    ItemKind::ReckonersTally,
    ItemKind::QuietHand,
    ItemKind::OldStandfast,
    ItemKind::GravewifesThimble,
    ItemKind::MournersHood,
    ItemKind::CrownOfTheLowDoor,
];

/// How far the dead hear the whistle.
const WHISTLE: i32 = 18;
/// Turns the weak dead kneel to the crown.
const KNEEL: u64 = 3;
/// The highest tier that the hood fools and the crown bends.
const LESSER: u32 = 2;
/// How far the helm lights brightly.
const HELM_LIGHT: i32 = 5;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    pub(crate) not_sold: String,
    pub price: String,
    spent: String,
    sew: String,
    sew_note: String,
    sew_nothing: String,
    sewn: String,
    cover: String,
    cover_note: String,
    uncover: String,
    uncover_note: String,
    covered: String,
    uncovered: String,
    pub shining: String,
    pub shuttered: String,
    blow: String,
    blow_note: String,
    blown: String,
    weigh: String,
    weigh_note: String,
    weigh_nothing: String,
    weighed: String,
    weighed_none: String,
    drive: String,
    drive_note: String,
    drive_nothing: String,
    driven: String,
    pulled: String,
    held: String,
    hold: String,
    hold_note: String,
    keep: String,
    keep_note: String,
    held_ready: String,
    put_away: String,
    recounted: String,
    recounted_twice: String,
    pub ready: String,
    resting: String,
    unhooded: String,
    kneels: String,
    swims: String,
    flame_drowns: String,
    pub(crate) hushed_lid: String,
}

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/artifacts.ron"))
        .expect("data/text/artifacts.ron")
});

pub fn words() -> &'static Words {
    &WORDS
}

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

impl ItemKind {
    /// One of the twelve.
    pub fn is_artifact(self) -> bool {
        ARTIFACTS.contains(&self)
    }
}

impl Item {
    /// Lit for good, by a rite or because it was made so.
    pub fn shines(&self) -> bool {
        self.eternal() || self.kind == ItemKind::LampbearersHelm && !self.bright
    }

    /// How far it shines, if it does so without oil.
    pub(crate) fn shine(&self) -> Option<i32> {
        self.eternal_radius()
            .or_else(|| self.shines().then_some(HELM_LIGHT))
    }

    /// A word on how an artifact stands, for the line under its name.
    pub fn artifact_state(&self, spent: bool) -> Option<&'static str> {
        match self.kind {
            ItemKind::ReedWhistle
            | ItemKind::GravewifesThimble
            | ItemKind::ReckonersTally
            | ItemKind::MournersHood
                if spent =>
            {
                Some(&WORDS.resting)
            }
            ItemKind::LampbearersHelm if self.bright => Some(&WORDS.shuttered),
            ItemKind::LampbearersHelm => Some(&WORDS.shining),
            ItemKind::ReckonersTally if self.bright => Some(&WORDS.ready),
            _ => None,
        }
    }
}

impl World {
    /// Whether an artifact is worn where it works.
    pub(crate) fn has_on(&self, kind: ItemKind) -> bool {
        [EquipSlot::Head, EquipSlot::Trinket]
            .into_iter()
            .filter_map(|s| self.player().equipment[s.index()])
            .any(|i| self.item(i).kind == kind)
    }

    /// It has done its work since dawn.
    pub fn spent_today(&self, id: ItemId) -> bool {
        self.item(id).fuel == self.day() + 1
    }

    fn spend_today(&mut self, id: ItemId) {
        self.items[id.0 as usize].fuel = self.day() + 1;
    }

    /// The traders' answer to an artifact.
    pub(crate) fn artifact_not_sold(&self, id: ItemId) -> Option<&'static str> {
        self.item(id)
            .kind
            .is_artifact()
            .then_some(WORDS.not_sold.as_str())
    }

    // ---- those that are used --------------------------------------------

    /// The line for it in the list of things to use, a note, and whether
    /// it can be done now.
    pub(crate) fn artifact_label(&self, id: ItemId) -> Option<(String, String, bool)> {
        let w = &*WORDS;
        let item = self.item(id);
        let spent = self.spent_today(id);
        let (label, note, live) = match item.kind {
            ItemKind::GravewifesThimble if spent => (&w.sew, &w.spent, false),
            ItemKind::GravewifesThimble if self.worst_serious().is_none() => {
                (&w.sew, &w.sew_nothing, false)
            }
            ItemKind::GravewifesThimble => (&w.sew, &w.sew_note, true),
            ItemKind::LampbearersHelm if item.bright => (&w.uncover, &w.uncover_note, true),
            ItemKind::LampbearersHelm => (&w.cover, &w.cover_note, true),
            ItemKind::ReedWhistle if spent => (&w.blow, &w.spent, false),
            ItemKind::ReedWhistle => (&w.blow, &w.blow_note, true),
            ItemKind::TitheScales if self.grave_to_weigh().is_none() => {
                (&w.weigh, &w.weigh_nothing, false)
            }
            ItemKind::TitheScales => (&w.weigh, &w.weigh_note, true),
            ItemKind::SmithKingsNail if self.door_to_nail().is_none() => {
                (&w.drive, &w.drive_nothing, false)
            }
            ItemKind::SmithKingsNail => (&w.drive, &w.drive_note, true),
            ItemKind::ReckonersTally if item.bright => (&w.keep, &w.keep_note, true),
            ItemKind::ReckonersTally if spent => (&w.hold, &w.spent, true),
            ItemKind::ReckonersTally => (&w.hold, &w.hold_note, true),
            _ => return None,
        };
        Some((label.clone(), note.clone(), live))
    }

    /// Uses one. `None` for what is not used but worn.
    pub(crate) fn use_artifact(&mut self, id: ItemId, events: &mut Vec<Event>) -> Option<u32> {
        let kind = self.item(id).kind;
        let (_, note, live) = self.artifact_label(id)?;
        if !live {
            say(events, note);
            return Some(cost::FREE);
        }
        let w = &*WORDS;
        Some(match kind {
            ItemKind::GravewifesThimble => {
                let at = self.worst_serious()?;
                let wound = self.remove_wound(at);
                self.spend_today(id);
                say(events, w.sewn.replace("{wound}", wound.location.name()));
                self.paced(3 * cost::STEP)
            }
            ItemKind::LampbearersHelm => {
                let shut = !self.item(id).bright;
                self.items[id.0 as usize].bright = shut;
                say(events, if shut { &w.covered } else { &w.uncovered });
                self.refresh_sight();
                cost::STEP
            }
            ItemKind::ReedWhistle => {
                self.spend_today(id);
                say(events, &w.blown);
                let here = self.player().pos;
                self.call_the_dead(here, WHISTLE, events);
                cost::STEP
            }
            ItemKind::TitheScales => {
                let grave = self.grave_to_weigh()?;
                let st = self.structure(grave);
                let (at, name) = (st.pos, st.kind.name());
                let worth = st.burial.map_or(0, |b| {
                    self.reckoned_at(b, at) * self.worth_of_rolls(at, b.tier) / 100
                });
                let line = match worth {
                    0..=2 => &w.weighed_none,
                    _ => &w.weighed,
                };
                let line = line.replace("{grave}", name);
                say(events, line.replace("{silver}", &rounded(worth)));
                self.paced(2 * cost::STEP)
            }
            ItemKind::SmithKingsNail => {
                let door = self.door_to_nail()?;
                let at = self.structure(door).pos;
                self.detach(id);
                self.reattach(id, ItemLocation::Ground(at), None);
                self.structures[door.0 as usize].spiked = true;
                say(events, &w.driven);
                cost::STEP
            }
            ItemKind::ReckonersTally => {
                let ready = !self.item(id).bright;
                self.items[id.0 as usize].bright = ready;
                say(events, if ready { &w.held_ready } else { &w.put_away });
                cost::STEP
            }
            _ => return None,
        })
    }

    fn worst_serious(&self) -> Option<usize> {
        let wounds = &self.player().health.wounds;
        let of = |treated| {
            wounds
                .iter()
                .position(|w| w.severity == Severity::Serious && w.treated == treated)
        };
        of(false).or_else(|| of(true))
    }

    /// The shut grave beside the looter with somebody still in it.
    fn grave_to_weigh(&self) -> Option<StructureId> {
        let here = self.player().pos;
        self.structures()
            .find(|(_, s)| {
                !s.gone
                    && !s.hidden
                    && s.kind.is_burial()
                    && s.state == OpenState::Closed
                    && s.burial.is_some()
                    && (s.pos == here || s.pos.is_adjacent(here))
            })
            .map(|(id, _)| id)
    }

    fn door_to_nail(&self) -> Option<StructureId> {
        let here = self.player().pos;
        self.structures()
            .find(|(_, s)| {
                !s.gone
                    && !s.hidden
                    && !s.spiked
                    && s.kind == StructureKind::Door
                    && s.state == OpenState::Closed
                    && s.pos.is_adjacent(here)
            })
            .map(|(id, _)| id)
    }

    /// The nail in a door, if it is there.
    pub(crate) fn nail_in(&self, door: StructureId) -> Option<ItemId> {
        let at = self.structure(door).pos;
        let cell = self.levels[at.level].cell(at.x, at.y)?;
        let nail = |i: &&ItemId| self.item(**i).kind == ItemKind::SmithKingsNail;
        cell.items.iter().find(nail).copied()
    }

    pub(crate) fn pull_nail(&mut self, nail: ItemId, events: &mut Vec<Event>) -> u32 {
        self.player_interact(InteractionTarget::Item(nail), Interaction::Take, events)
    }

    /// Something leans on a nailed door, for nothing.
    pub(crate) fn nail_holds(&mut self, door: StructureId, events: &mut Vec<Event>) {
        let at = self.structure(door).pos;
        if self.player().pos.distance(at) <= 8 && self.play_rng.percent(30) {
            say(events, &WORDS.held);
        }
    }

    /// An artifact has been picked up from somewhere: the nail comes out
    /// of the door it was in.
    pub(crate) fn artifact_moved(
        &mut self,
        id: ItemId,
        from: ItemLocation,
        events: &mut Vec<Event>,
    ) {
        let ItemLocation::Ground(from) = from else {
            return;
        };
        let item = self.item(id);
        if item.kind != ItemKind::SmithKingsNail || item.location == ItemLocation::Ground(from) {
            return;
        }
        let door = self
            .structures()
            .find(|(_, s)| s.pos == from && s.spiked && s.kind == StructureKind::Door)
            .map(|(id, _)| id);
        if let Some(door) = door {
            self.structures[door.0 as usize].spiked = false;
            say(events, &WORDS.pulled);
        }
    }

    // ---- those that are worn --------------------------------------------

    /// The quiet hand: what is forced open makes no sound.
    pub(crate) fn hushed(&self, by: ActorId, sound: Sound) -> bool {
        by == ActorId::PLAYER
            && matches!(
                sound,
                Sound::DoorBurst
                    | Sound::DoorStuck
                    | Sound::DoorOpen
                    | Sound::WoodBreak
                    | Sound::CrowbarPry
                    | Sound::LidOpen
                    | Sound::StoneLid
                    | Sound::LockTurn
            )
            && self.has_on(ItemKind::QuietHand)
    }

    /// Whether the looter can go there where others could not: with the
    /// clasp on, deep water is only water.
    pub(crate) fn can_swim(&self, to: GridPos) -> bool {
        let deep = self.levels[to.level].tile(to.x, to.y) == Tile::Water { deep: true };
        deep && self.has_on(ItemKind::OtterClasp) && !self.force_wall(to) && !self.past_the_edge(to)
    }

    /// What going under does to a flame in the hand.
    pub(crate) fn swum(&mut self, from: GridPos, events: &mut Vec<Event>) {
        let here = self.player().pos;
        let deep = |p: GridPos| self.levels[p.level].tile(p.x, p.y) == Tile::Water { deep: true };
        if !deep(here) {
            return;
        }
        if !deep(from) {
            say(events, &WORDS.swims);
        }
        let held: Vec<ItemId> = self.player().equipment.iter().flatten().copied().collect();
        let mut out = false;
        for id in held {
            let item = &mut self.items[id.0 as usize];
            if item.lit && !item.eternal() {
                item.lit = false;
                out = true;
            }
        }
        if out {
            say(events, &WORDS.flame_drowns);
            self.refresh_sight();
        }
    }

    /// One of the weak dead.
    fn is_lesser_dead(&self, id: ActorId) -> bool {
        self.actor(id)
            .kind
            .stats()
            .is_some_and(|s| matches!(s.family, Family::Risen | Family::Spirit) && s.tier <= LESSER)
    }

    /// Whether the hood still passes the looter off as a mourner.
    pub(crate) fn mourned_by(&self, id: ActorId) -> bool {
        let hood = self.player().equipment[EquipSlot::Head.index()]
            .filter(|i| self.item(*i).kind == ItemKind::MournersHood);
        hood.is_some_and(|i| !self.spent_today(i)) && self.is_lesser_dead(id)
    }

    /// The looter has struck one of the dead: the hood fools nobody till
    /// dawn.
    pub(crate) fn mourner_strikes(&mut self, target: ActorId, events: &mut Vec<Event>) {
        let dead = self
            .actor(target)
            .kind
            .stats()
            .is_some_and(|s| matches!(s.family, Family::Risen | Family::Spirit));
        let hood = self.player().equipment[EquipSlot::Head.index()]
            .filter(|i| self.item(*i).kind == ItemKind::MournersHood && !self.spent_today(*i));
        if let Some(hood) = hood.filter(|_| dead) {
            self.spend_today(hood);
            say(events, &WORDS.unhooded);
        }
    }

    /// One of the weak dead sees the crown for the first time.
    pub(crate) fn kneels(&mut self, id: ActorId, first: bool, events: &mut Vec<Event>) {
        if !first || !self.has_on(ItemKind::CrownOfTheLowDoor) || !self.is_lesser_dead(id) {
            return;
        }
        let now = self.time;
        let actor = &mut self.actors[id.0 as usize];
        actor.next_time = actor.next_time.max(now) + KNEEL * TURN;
        let (name, at) = (actor.kind.name(), actor.pos);
        if self.is_visible(at) {
            say(events, WORDS.kneels.replace("{name}", name));
        }
    }

    // ---- the tally ------------------------------------------------------

    fn tally_in_hand(&self) -> Option<ItemId> {
        self.carried_items().into_iter().find(|i| {
            let item = self.item(*i);
            item.kind == ItemKind::ReckonersTally && item.bright && !self.spent_today(*i)
        })
    }

    /// Before the looter sets about something: whether what they try may
    /// be tried twice. Walking about uses nothing up.
    pub(crate) fn hold_tally(&mut self, action: Action) {
        let afoot = matches!(
            action,
            Action::Move(_)
                | Action::StepBack(_)
                | Action::Sneak(_)
                | Action::Run(_)
                | Action::Wait
                | Action::Push
        );
        let ready = !afoot && self.tally_in_hand().is_some();
        let count = if ready { Count::Ready } else { Count::Away };
        self.player().character.tally.set(count);
    }

    /// After it: whether that was used up.
    pub(crate) fn settle_tally(&mut self, events: &mut Vec<Event>) {
        let tally = &self.player().character.tally;
        let won = tally.is(Count::Won);
        let used = won || tally.is(Count::Lost);
        tally.set(Count::Away);
        let Some(id) = self.tally_in_hand().filter(|_| used) else {
            return;
        };
        self.spend_today(id);
        let line = if won {
            &WORDS.recounted
        } else {
            &WORDS.recounted_twice
        };
        say(events, line);
    }
}

/// How the reckoner's tally stands while the looter does one thing. A
/// check only looks at who makes it, so this can be set through a shared
/// reference.
#[derive(Debug, Default)]
pub struct Tally(AtomicU8);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Count {
    Away,
    Ready,
    Lost,
    Won,
}

impl Tally {
    fn set(&self, count: Count) {
        self.0.store(count as u8, Ordering::Relaxed);
    }

    fn is(&self, count: Count) -> bool {
        self.0.load(Ordering::Relaxed) == count as u8
    }
}

impl Clone for Tally {
    fn clone(&self) -> Self {
        Self(AtomicU8::new(self.0.load(Ordering::Relaxed)))
    }
}

/// It is no part of who a looter is.
impl PartialEq for Tally {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Tally {}

/// What a check that was rolled again says of it.
const RECOUNTED: &str = "the tally, rolled again";

impl Character {
    /// A check that has failed is rolled once more, if the tally is in
    /// hand.
    pub(crate) fn recount(
        &self,
        first: CheckResult,
        mut roll: impl FnMut() -> (u8, u8),
    ) -> CheckResult {
        if first.success || !self.tally.is(Count::Ready) {
            return first;
        }
        let mut modifiers = first.modifiers;
        modifiers.push(Modifier::new(RECOUNTED, 0));
        let (target, difficulty) = (first.target, first.difficulty);
        let again = resolve_against(self, first.skill, target, difficulty, modifiers, roll());
        let count = if again.success {
            Count::Won
        } else {
            Count::Lost
        };
        self.tally.set(count);
        again
    }
}

/// "about" a sum: to two figures.
fn rounded(n: u32) -> String {
    let step = 10u32.pow(n.max(1).ilog10().saturating_sub(1));
    ((n + step / 2) / step * step).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::ItemDest;
    use crate::actor::ActorKind;
    use crate::ai::State;
    use crate::background::Background;
    use crate::camp::Trader;
    use crate::geom::Dir8;

    use crate::rng::Rng;
    use crate::wound::{Location, Wound};
    use ItemKind::*;

    fn hall(rows: &[&str]) -> World {
        World::from_rows(rows, Background::Thief, 3)
    }

    fn give(w: &mut World, kind: ItemKind) -> ItemId {
        let bag = w.player_bag().unwrap();
        w.spawn_item(kind, ItemLocation::Container(bag)).unwrap()
    }

    fn put_on(w: &mut World, kind: ItemKind) -> ItemId {
        let slot = kind.def().slots[0];
        if let Some(old) = w.player().equipment[slot.index()] {
            w.destroy_item(old);
        }
        let id = w.spawn_item(kind, ItemLocation::Equipped(slot)).unwrap();
        w.refresh_sight();
        id
    }

    fn told(events: &[Event]) -> String {
        let line = |e: &Event| match e {
            Event::Message(m) => Some(m.clone()),
            _ => None,
        };
        events
            .iter()
            .filter_map(line)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn thing(w: &World, x: i32, y: i32) -> StructureId {
        w.levels[1].cell(x, y).unwrap().structures[0]
    }

    fn next_day(w: &mut World) {
        let day = w.day();
        while w.day() == day {
            w.time += 100 * TURN;
            for a in &mut w.actors {
                a.next_time = a.next_time.saturating_add(100 * TURN);
            }
        }
    }

    const ROOM: &[&str] = &["##########", "#@.......#", "#........#", "##########"];

    #[test]
    fn each_of_the_twelve_lies_in_one_house_and_nobody_buys_it() {
        let kept: Vec<_> = crate::delves::Delve::ALL
            .iter()
            .map(|d| d.keeps())
            .collect();
        assert_eq!(kept, ARTIFACTS);
        let mut w = hall(ROOM);
        for kind in ARTIFACTS {
            let id = give(&mut w, kind);
            for trader in [Trader::Fence, Trader::Smith, Trader::Collector] {
                assert_eq!(w.bid(trader, id), None, "{kind:?}");
            }
            assert_eq!(w.item(id).value(), 0);
            let why = w.bid_refusal(Trader::Fence, id).unwrap();
            assert_eq!(why, WORDS.not_sold);
            assert!(!w.blade_is_taken(id), "left on a dead looter");
            w.destroy_item(id);
        }
    }

    #[test]
    fn the_thimble_closes_a_serious_wound_once_a_day() {
        let mut w = hall(ROOM);
        let thimble = give(&mut w, GravewifesThimble);
        assert!(!w.use_label(thimble).unwrap().2, "nothing to sew");
        for (location, treated) in [(Location::Legs, true), (Location::Body, false)] {
            w.record_wound(Wound {
                location,
                severity: Severity::Serious,
                treated,
            });
        }
        let day = w.day();
        w.perform(Action::UseItem(thimble));
        assert_eq!(w.day(), day);
        let left = &w.player().health.wounds;
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].location, Location::Legs, "the open one first");
        w.perform(Action::UseItem(thimble));
        assert_eq!(w.player().health.wounds.len(), 1, "once a day");
        assert!(w.spent_today(thimble));
        next_day(&mut w);
        assert!(!w.spent_today(thimble));
        assert!(w.use_label(thimble).unwrap().2);
    }

    #[test]
    fn the_helm_shines_without_oil_until_it_is_covered() {
        let mut w = hall(ROOM);
        for id in w.carried_items() {
            w.items[id.0 as usize].lit = false;
        }
        w.refresh_sight();
        assert_eq!(w.carried_light(), None);
        let helm = put_on(&mut w, LampbearersHelm);
        assert_eq!(w.carried_light(), Some(helm));
        assert_eq!(w.flame_radius(helm), Some(HELM_LIGHT));
        assert!(w.sight().brightness(at(4, 1)) > 0);
        next_day(&mut w);
        let now = w.time;
        w.burn(now, now + 500 * TURN);
        assert_eq!(w.carried_light(), Some(helm));
        assert_eq!(w.light_interaction(helm), None);
        w.perform(Action::UseItem(helm));
        assert_eq!(w.carried_light(), None);
        assert_eq!(w.sight().brightness(at(4, 1)), 0);
        w.perform(Action::UseItem(helm));
        assert_eq!(w.carried_light(), Some(helm));
    }

    #[test]
    fn the_whistle_calls_the_dead_and_only_the_dead() {
        let mut w = hall(&[
            "############",
            "#@...#.....#",
            "#..........#",
            "#....#..b.r#",
            "############",
        ]);
        let dead = w.find(ActorKind::BoneWalker);
        let rats = w.find(ActorKind::RatPack);
        for id in [dead, rats] {
            w.actors[id.0 as usize].mind.state = State::Idle;
        }
        w.actors[rats.0 as usize].next_time = u64::MAX;
        let whistle = give(&mut w, ReedWhistle);
        let mut events = Vec::new();
        w.use_item(whistle, &mut events);
        assert!(told(&events).contains(&WORDS.blown));
        assert_ne!(w.actor(dead).mind.state, State::Idle);
        assert_eq!(w.actor(rats).mind.state, State::Idle);
        assert!(!w.use_label(whistle).unwrap().2);
    }

    #[test]
    fn the_scales_weigh_a_shut_grave_and_wake_nobody() {
        let mut w = hall(&["#######", "#..K..#", "#@....#", "#######"]);
        let scales = give(&mut w, TitheScales);
        assert!(!w.use_label(scales).unwrap().2, "nothing beside the looter");
        let grave = thing(&w, 3, 1);
        w.structures[grave.0 as usize].burial = Some(crate::loot::Burial::new(
            crate::loot::Rank::Noble,
            3,
            crate::loot::TombState::Damp,
        ));
        w.player_mut().pos = at(3, 2);
        let events = w.perform(Action::UseItem(scales));
        assert!(told(&events).contains(" silver"), "{}", told(&events));
        assert_eq!(w.structure(grave).state, OpenState::Closed);
        assert!(w.use_label(scales).unwrap().2, "as often as wanted");
    }

    #[test]
    fn the_nail_holds_a_door_for_good_until_it_is_pulled() {
        let mut w = hall(&["########", "#@+...b#", "########"]);
        let door = thing(&w, 2, 1);
        let nail = give(&mut w, SmithKingsNail);
        w.perform(Action::UseItem(nail));
        assert!(w.structure(door).spiked);
        assert_eq!(w.nail_in(door), Some(nail));
        let walker = w.find(ActorKind::BoneWalker);
        let mut events = Vec::new();
        for _ in 0..500 {
            assert!(!w.creature_forces_spike(walker, door, &mut events));
        }
        w.actors[walker.0 as usize].alive = false;
        let target = InteractionTarget::Structure(door);
        w.perform(Action::Interact(target, Interaction::Open));
        assert_eq!(w.structure(door).state, OpenState::Closed);
        w.perform(Action::Interact(target, Interaction::Spike));
        assert!(!w.structure(door).spiked);
        assert!(w.carried_items().contains(&nail), "it comes back");
        // Picked up like anything else it lets go as well.
        w.perform(Action::UseItem(nail));
        assert!(w.structure(door).spiked);
        let take = Action::Interact(InteractionTarget::Item(nail), Interaction::Take);
        assert!(told(&w.perform(take)).contains(&WORDS.pulled));
        assert!(!w.structure(door).spiked);
        w.perform(Action::Interact(target, Interaction::Open));
        assert_eq!(w.structure(door).state, OpenState::Open);
    }

    /// The first pair of dice, and the second.
    fn dice(w: &mut World, first: i32, second: i32) {
        w.play_rng = (0..2_000_000)
            .map(Rng::new)
            .find(|r| {
                let mut r = r.clone();
                [first, first, second, second]
                    .iter()
                    .all(|f| r.range(1, 6) == *f)
            })
            .expect("a seed for it");
    }

    #[test]
    fn the_tally_rolls_a_failed_check_once_more_a_day() {
        let mut w = hall(ROOM);
        let tally = give(&mut w, ReckonersTally);
        let check = |w: &mut World| {
            let who = w.player().character.clone();
            let mut rng = w.play_rng.clone();
            let skill = crate::rules::Skill::Lore;
            let hard = crate::check::Difficulty::Standard;
            w.player_mut().character.tally = who.tally.clone();
            let me = &w.player().character;
            crate::check::check(&mut rng, me, skill, hard, vec![])
        };
        let open = Action::Listen;
        dice(&mut w, 1, 6);
        w.hold_tally(open);
        assert!(!check(&mut w).success, "it is not in hand");
        w.settle_tally(&mut Vec::new());
        w.perform(Action::UseItem(tally));
        assert!(w.item(tally).bright);
        dice(&mut w, 1, 6);
        w.hold_tally(Action::Move(Dir8::E));
        assert!(!check(&mut w).success, "walking uses nothing up");
        w.settle_tally(&mut Vec::new());
        assert!(!w.spent_today(tally));
        w.hold_tally(open);
        let result = check(&mut w);
        assert!(result.success);
        assert_eq!(result.dice, (6, 6));
        assert!(result.modifiers.iter().any(|m| m.label == RECOUNTED));
        assert!(!check(&mut w).success, "and only the one");
        let mut events = Vec::new();
        w.settle_tally(&mut events);
        assert!(told(&events).contains(&WORDS.recounted));
        assert!(w.spent_today(tally));
        w.hold_tally(open);
        assert!(!check(&mut w).success, "once a day");
        w.settle_tally(&mut Vec::new());
        next_day(&mut w);
        w.hold_tally(open);
        assert!(check(&mut w).success);
        // A check that succeeds by itself uses nothing.
        w.settle_tally(&mut Vec::new());
        next_day(&mut w);
        dice(&mut w, 6, 1);
        w.hold_tally(open);
        assert!(check(&mut w).success);
        w.settle_tally(&mut Vec::new());
        assert!(!w.spent_today(tally));
    }

    #[test]
    fn the_clasp_goes_through_deep_water_and_a_flame_does_not() {
        let mut w = hall(ROOM);
        for y in 1..3 {
            w.levels[1].set_tile(3, y, Tile::Water { deep: true });
        }
        w.player_mut().pos = at(2, 1);
        w.perform(Action::Move(Dir8::E));
        assert_eq!(w.player().pos, at(2, 1));
        put_on(&mut w, OtterClasp);
        let slot = EquipSlot::OffHand;
        if let Some(old) = w.player().equipment[slot.index()] {
            w.destroy_item(old);
        }
        let torch = w.spawn_item(Torch, ItemLocation::Equipped(slot)).unwrap();
        w.items[torch.0 as usize].lit = true;
        let events = w.perform(Action::Move(Dir8::E));
        assert_eq!(w.player().pos, at(3, 1));
        assert!(told(&events).contains(&WORDS.swims));
        assert!(!w.item(torch).lit);
        w.perform(Action::Move(Dir8::E));
        assert_eq!(w.player().pos, at(4, 1));
    }

    #[test]
    fn the_quiet_hand_breaks_a_chest_without_a_sound() {
        let mut w = hall(&["#######", "#@C...#", "#######"]);
        let sounds = |events: &[Event]| {
            let broke = |e: &&Event| {
                matches!(
                    e,
                    Event::Sound {
                        sound: Sound::WoodBreak,
                        ..
                    }
                )
            };
            events.iter().filter(broke).count()
        };
        let chest = InteractionTarget::Structure(thing(&w, 2, 1));
        let hand = EquipSlot::MainHand;
        if let Some(old) = w.player().equipment[hand.index()] {
            w.destroy_item(old);
        }
        w.spawn_item(Mace, ItemLocation::Equipped(hand)).unwrap();
        let mut loud = w.clone();
        assert!(sounds(&loud.perform(Action::Interact(chest, Interaction::Break))) > 0);
        assert!(loud.loudest >= 5);
        put_on(&mut w, QuietHand);
        assert_eq!(
            sounds(&w.perform(Action::Interact(chest, Interaction::Break))),
            0
        );
        assert_eq!(w.loudest, 0);
    }

    #[test]
    fn old_standfast_is_a_better_spear() {
        let (old, plain) = (OldStandfast.weapon().unwrap(), Spear.weapon().unwrap());
        assert_eq!(old.to_hit, plain.to_hit + 2);
        assert!(old.damage > plain.damage && old.reach);
        assert_eq!(
            crate::weapon_moves::moves_of(OldStandfast).len(),
            crate::weapon_moves::moves_of(Spear).len()
        );
    }

    #[test]
    fn the_hood_fools_the_lesser_dead_until_one_is_struck() {
        let mut w = hall(&["########", "#@..b.r#", "########"]);
        let dead = w.find(ActorKind::BoneWalker);
        let rats = w.find(ActorKind::RatPack);
        w.actors[dead.0 as usize].mind.state = State::Idle;
        assert!(!w.dead_ignore(dead));
        let hood = put_on(&mut w, MournersHood);
        assert!(w.dead_ignore(dead));
        assert!(!w.dead_ignore(rats), "the living are not fooled");
        let mut events = Vec::new();
        w.hurt_creature(rats, 1, &mut events);
        assert!(!w.spent_today(hood));
        w.hurt_creature(dead, 1, &mut events);
        assert!(told(&events).contains(&WORDS.unhooded));
        assert!(!w.dead_ignore(dead));
        let other = w.spawn_actor(ActorKind::BoneWalker, at(2, 1)).unwrap();
        w.actors[other.0 as usize].mind.state = State::Idle;
        assert!(!w.dead_ignore(other), "word gets round");
        next_day(&mut w);
        assert!(w.dead_ignore(other));
    }

    #[test]
    fn the_lesser_dead_kneel_to_the_crown_once() {
        let mut w = hall(&["#####", "#@.b#", "#####"]);
        let dead = w.find(ActorKind::BoneWalker);
        let torch = w.spawn_item(Torch, ItemLocation::Ground(at(2, 1))).unwrap();
        w.items[torch.0 as usize].lit = true;
        put_on(&mut w, CrownOfTheLowDoor);
        w.actors[dead.0 as usize].mind.state = State::Idle;
        w.time = 10 * TURN;
        w.actors[dead.0 as usize].next_time = w.time;
        let mut events = Vec::new();
        w.start_hunting(dead, false, &mut events);
        assert!(w.actor(dead).next_time >= w.time + KNEEL * TURN);
        let kneels = WORDS.kneels.replace("{name}", w.actor(dead).kind.name());
        assert!(told(&events).contains(&kneels), "{}", told(&events));
        w.actors[dead.0 as usize].mind.state = State::Idle;
        w.actors[dead.0 as usize].next_time = w.time;
        w.start_hunting(dead, false, &mut events);
        assert_eq!(w.actor(dead).next_time, w.time);
    }

    #[test]
    fn put_down_and_taken_up_they_are_what_they_were() {
        let mut w = hall(ROOM);
        let whistle = give(&mut w, ReedWhistle);
        w.perform(Action::UseItem(whistle));
        let bag = w.player_bag().unwrap();
        w.perform(Action::MoveItem(whistle, ItemDest::Ground));
        w.perform(Action::MoveItem(whistle, ItemDest::Container(bag, None)));
        assert!(w.spent_today(whistle));
    }

    #[test]
    fn about_a_sum_is_two_figures() {
        let said = [3, 47, 104, 1_234, 16_780].map(rounded);
        assert_eq!(said, ["3", "47", "100", "1200", "17000"]);
    }
}
