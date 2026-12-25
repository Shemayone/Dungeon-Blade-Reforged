//! The smaller grave goods that do something: a bell to call the dead to a
//! spot, papers with a piece of the story in them, a locked box, dice for
//! the alehouse, a game laid down in three handfuls, a toy horse that wants
//! to go back, and a small god that somebody still prays to. The words are
//! in `data/text/oddments.ron`. What they are worth and where they lie is
//! in `data/items.ron` and under `kinds` in `data/loot.ron`.
//!
//! Two marks of an [`Item`](crate::Item) are used here for what they are
//! not named for: `read` is anything opened and worth half for it, and
//! `bright` anything that has done the one thing it can do.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::action::cost;
use crate::actor::ActorId;
use crate::ai::State;
use crate::check::{self, Difficulty};
use crate::craft::beside;
use crate::entity::{GemKind, ItemId, ItemKind, ItemLocation, Make, StructureKind};
use crate::geom::GridPos;
use crate::loot::Find;
use crate::noise::Sound;
use crate::rules::Skill;
use crate::tile::Tile;
use crate::world::{Event, World};

/// How loud a bell is: it wakes what sleeps within five tiles, and what is
/// up and about hears it at eight.
pub const BELL: i32 = 10;
/// Turns it takes to read a bundle of papers, and to try a small lock.
const READ_TURNS: u32 = 20;
const PICK_TURNS: u32 = 10;
/// Dread that laying a toy horse in a grave takes away.
pub const HORSE_EASE: i32 = 3;
/// Handfuls to a game.
pub const HANDFULS: usize = 3;
/// How far from the first handful the others may lie on the floor.
const SCATTER: i32 = 4;
/// Marks the stream that says what stands on an altar, and how often in a
/// hundred it is a small god.
const ALTAR: u64 = 0x0A17_A260_D004;
const ON_ALTAR: u32 = 40;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    ring: String,
    ring_note: String,
    rang: String,
    papers: String,
    papers_note: String,
    papers_read: String,
    papers_dark: String,
    papers_untie: String,
    papers_story: String,
    papers_done: String,
    papers_nothing: String,
    box_pick: String,
    box_pick_note: String,
    box_force: String,
    box_force_note: String,
    box_bare: String,
    box_open: String,
    box_picked: String,
    box_failed: String,
    box_forced: String,
    box_holds: String,
    box_empty: String,
    game: String,
    horse: String,
    soaked: String,
    burnt: String,
    god_wakes: String,
    god_alone: String,
    dice: String,
    dice_kept: String,
}

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/oddments.ron")).expect("data/text/oddments.ron")
});

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

/// Lamps that burn oil from a flask.
pub(crate) fn is_lamp(kind: ItemKind) -> bool {
    matches!(kind, ItemKind::OilLamp | ItemKind::GraveLamp)
}

/// Jars with somebody's insides in them.
pub(crate) fn is_organ_jar(kind: ItemKind) -> bool {
    matches!(kind, ItemKind::OrganJar | ItemKind::LiddedJar)
}

/// What water takes the worth out of.
fn water_takes(kind: ItemKind) -> bool {
    matches!(kind, ItemKind::FamilyPapers | ItemKind::GraveCloth)
}

impl World {
    /// The line for it in the list of things to use, a note, and whether
    /// it can be done now.
    pub(crate) fn oddment_label(&self, id: ItemId) -> Option<(String, String, bool)> {
        let w = &*WORDS;
        let item = self.item(id);
        let (label, note, live) = match item.kind {
            ItemKind::HandBell => (&w.ring, &w.ring_note, true),
            ItemKind::FamilyPapers if item.read => (&w.papers, &w.papers_read, false),
            ItemKind::FamilyPapers if self.unlit() => (&w.papers, &w.papers_dark, false),
            ItemKind::FamilyPapers => (&w.papers, &w.papers_note, true),
            ItemKind::IvoryBox if item.bright => (&w.box_pick, &w.box_open, false),
            ItemKind::IvoryBox if self.best_tool(ItemKind::Lockpicks).is_some() => {
                (&w.box_pick, &w.box_pick_note, true)
            }
            ItemKind::IvoryBox if self.can_pry() => (&w.box_force, &w.box_force_note, true),
            ItemKind::IvoryBox => (&w.box_pick, &w.box_bare, false),
            _ => return None,
        };
        Some((label.clone(), note.clone(), live))
    }

    /// Something to put under a lid: a crowbar, or any edge.
    fn can_pry(&self) -> bool {
        self.best_tool(ItemKind::Crowbar).is_some()
            || self.carried_items().into_iter().any(|i| {
                matches!(
                    self.item(i).kind,
                    ItemKind::Knife
                        | ItemKind::Dagger
                        | ItemKind::Sword
                        | ItemKind::ShortSword
                        | ItemKind::LongSword
                        | ItemKind::Falchion
                        | ItemKind::Handaxe
                )
            })
    }

    /// Does it. `None` for what is no business of this module.
    pub(crate) fn use_oddment(&mut self, id: ItemId, events: &mut Vec<Event>) -> Option<u32> {
        Some(match self.item(id).kind {
            ItemKind::HandBell => {
                say(events, &WORDS.rang);
                let here = self.player().pos;
                self.make_noise(here, BELL, Sound::Bell, ActorId::PLAYER, true, events);
                cost::WAIT
            }
            ItemKind::FamilyPapers => self.read_papers(id, events),
            ItemKind::IvoryBox => self.open_box(id, events),
            _ => return None,
        })
    }

    fn read_papers(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let w = &*WORDS;
        say(events, &w.papers_untie);
        let read = self.lore_check(Difficulty::Standard, events).success;
        self.items[id.0 as usize].read = true;
        if !read {
            say(events, &w.papers_nothing);
        } else if self.find_fragment(false, events) {
            say(events, &w.papers_story);
        } else {
            say(events, &w.papers_done);
        }
        READ_TURNS * cost::STEP
    }

    fn open_box(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let w = &*WORDS;
        let here = self.player().pos;
        let picked = self.best_tool(ItemKind::Lockpicks).is_some();
        let turns = if picked {
            let character = self.player().character.clone();
            let modifiers = self.disarm_modifiers();
            let result = check::check(
                &mut self.play_rng,
                &character,
                Skill::Crafting,
                Difficulty::Standard,
                modifiers,
            );
            let open = result.success;
            events.push(Event::Check(result));
            self.make_noise(here, 1, Sound::LockTurn, ActorId::PLAYER, true, events);
            if !open {
                say(events, &w.box_failed);
                return self.paced(PICK_TURNS * cost::STEP);
            }
            say(events, &w.box_picked);
            PICK_TURNS
        } else {
            self.make_noise(here, 3, Sound::WoodBreak, ActorId::PLAYER, true, events);
            say(events, &w.box_forced);
            1
        };
        let lid = &mut self.items[id.0 as usize];
        lid.bright = true;
        lid.read = !picked;
        if self.play_rng.below_incl(2) < 2 {
            let find = match self.play_rng.range(1, 6) {
                1 | 2 => Find {
                    gem: Some(self.play_rng.choose(&[
                        GemKind::Amber,
                        GemKind::Moonstone,
                        GemKind::Garnet,
                    ])),
                    ..Find::plain(ItemKind::Gem)
                },
                3 => Find::made(ItemKind::SealRing, Make::Silver),
                4 => Find::made(ItemKind::Ring, Make::Silver),
                5 => Find::made(ItemKind::Hairpin, Make::Silver),
                _ => Find::made(ItemKind::Earring, Make::Gold),
            };
            let what = self.play_words(find);
            say(events, w.box_holds.replace("{thing}", &what));
            self.hand(find, events);
        } else {
            say(events, &w.box_empty);
        }
        self.paced(turns * cost::STEP)
    }

    /// A find as it is called before it is one.
    fn play_words(&self, find: Find) -> String {
        match (find.kind, find.make) {
            (ItemKind::Gem, _) => "an uncut stone".to_string(),
            (kind, Some(make)) => format!("a {}", kind.made_name(make)),
            (kind, None) => format!("a {}", kind.name()),
        }
    }

    /// A game is laid down in handfuls, all in one tomb: where one is put,
    /// the others are put somewhere near it.
    pub(crate) fn scatter_game(&mut self, laid: &[ItemId], at: GridPos) {
        for &first in laid {
            let item = self.item(first);
            if item.kind != ItemKind::GamingPieces || item.fuel != 0 {
                continue;
            }
            let game = first.0 + 1;
            self.items[first.0 as usize].fuel = game;
            let mut dice = beside(&self.rng, u64::from(game));
            let tomb = self.tomb_mark(at);
            let own = self.item(first).location;
            let mut places: Vec<ItemLocation> = self
                .structures()
                .filter(|(_, s)| !s.gone && s.pos.level == at.level && s.pos != at)
                .filter(|(_, s)| self.tomb_mark(s.pos) == tomb)
                .filter_map(|(_, s)| s.container.map(ItemLocation::Container))
                .filter(|p| *p != own)
                .collect();
            let reach = -SCATTER..=SCATTER;
            let mut floor: Vec<ItemLocation> = reach
                .clone()
                .flat_map(|dx| reach.clone().map(move |dy| at.offset(dx, dy)))
                .filter(|p| *p != at && self.is_passable(*p) && self.tomb_mark(*p) == tomb)
                .filter(|p| !self.is_water(*p))
                .map(ItemLocation::Ground)
                .collect();
            for _ in 1..HANDFULS {
                // In another grave if there is one, or dropped on the way.
                let mut spot = None;
                while spot.is_none() {
                    let from = if places.is_empty() {
                        &mut floor
                    } else {
                        &mut places
                    };
                    if from.is_empty() {
                        break;
                    }
                    let i = dice.below_incl(from.len() as u32 - 1) as usize;
                    let place = from.swap_remove(i);
                    spot = self.put(Find::plain(ItemKind::GamingPieces), place);
                }
                let here = ItemLocation::Ground(at);
                let more = spot.or_else(|| self.put(Find::plain(ItemKind::GamingPieces), here));
                if let Some(id) = more {
                    self.items[id.0 as usize].fuel = game;
                }
            }
        }
    }

    /// The last handful of a game goes in with the others.
    pub(crate) fn gather_game(&mut self, last: ItemId, events: &mut Vec<Event>) {
        let item = self.item(last);
        if item.kind != ItemKind::GamingPieces || item.fuel == 0 {
            return;
        }
        let game = item.fuel;
        let all: Vec<ItemId> = self
            .carried_items()
            .into_iter()
            .filter(|i| {
                let other = self.item(*i);
                other.kind == ItemKind::GamingPieces && other.fuel == game
            })
            .collect();
        if all.len() < HANDFULS || !all.contains(&last) {
            return;
        }
        for id in all.into_iter().filter(|i| *i != last) {
            self.destroy_item(id);
        }
        let set = &mut self.items[last.0 as usize];
        set.kind = ItemKind::GamingSet;
        set.fuel = 0;
        say(events, &WORDS.game);
    }

    /// Whether there is standing water on a cell.
    fn is_water(&self, p: GridPos) -> bool {
        self.levels[p.level]
            .cell(p.x, p.y)
            .is_some_and(|c| matches!(c.tile, Tile::Water { .. }))
    }

    /// What comes of putting a thing where it now is, or taking it from
    /// where it was.
    pub(crate) fn oddment_moved(
        &mut self,
        id: ItemId,
        from: ItemLocation,
        events: &mut Vec<Event>,
    ) {
        let item = self.item(id);
        let (kind, now) = (item.kind, item.location);
        if now == from {
            return;
        }
        let stands = |c| {
            self.structures
                .iter()
                .find(|s| s.container == Some(c))
                .map(|s| (s.kind, s.pos))
        };
        match (kind, from, now) {
            (_, _, ItemLocation::Ground(p)) if water_takes(kind) && self.is_water(p) => {
                let name = self.item(id).display_name();
                self.destroy_item(id);
                say(events, WORDS.soaked.replace("{name}", &name));
            }
            (ItemKind::ToyHorse, _, ItemLocation::Container(c))
                if !item.bright && stands(c).is_some_and(|(k, _)| k.is_burial()) =>
            {
                let ease = HORSE_EASE.min(self.player().dread).max(0);
                self.items[id.0 as usize].bright = true;
                self.player_mut().dread -= ease;
                say(events, WORDS.horse.replace("{ease}", &ease.to_string()));
            }
            (ItemKind::SmallGod, ItemLocation::Container(c), _) => {
                if let Some((StructureKind::Altar, at)) = stands(c) {
                    self.god_taken(at, events);
                }
            }
            _ => {}
        }
    }

    /// What stands on an altar: now and then the god it was built for, of
    /// the best metal that what would have stood there can pay for.
    pub(crate) fn god_for(&self, find: Find) -> Find {
        let mut dice = beside(&self.rng, ALTAR);
        if !dice.percent(ON_ALTAR) {
            return find;
        }
        crate::loot::best_make(ItemKind::SmallGod, find.value())
            .map_or(find, |make| Find::made(ItemKind::SmallGod, make))
    }

    /// The strongest of the sleeping dead in the tomb was praying to it.
    fn god_taken(&mut self, altar: GridPos, events: &mut Vec<Event>) {
        let tomb = self.tomb_mark(altar);
        let owner = self
            .actors()
            .filter(|(id, a)| *id != ActorId::PLAYER && a.alive && a.pos.level == altar.level)
            .filter(|(_, a)| a.mind.state == State::Dormant && self.tomb_mark(a.pos) == tomb)
            .max_by_key(|(id, a)| {
                (
                    a.kind.stats().map_or(0, |s| s.hits),
                    std::cmp::Reverse(id.0),
                )
            })
            .map(|(id, _)| id);
        match owner {
            Some(id) => {
                say(events, &WORDS.god_wakes);
                self.start_hunting(id, true, events);
            }
            None => say(events, &WORDS.god_alone),
        }
    }

    /// Cloth and papers lying where something burns.
    pub(crate) fn fire_takes(&mut self, events: &mut Vec<Event>) {
        let lit: Vec<GridPos> = self
            .items
            .iter()
            .filter(|i| water_takes(i.kind))
            .filter_map(|i| match i.location {
                ItemLocation::Ground(p) => Some(p),
                _ => None,
            })
            .filter(|p| {
                self.fires().iter().any(|f| f.covers(*p))
                    || self.small_fires().iter().any(|f| f.pos == *p)
            })
            .collect();
        for at in lit {
            let there = self.levels[at.level]
                .cell(at.x, at.y)
                .map_or(Vec::new(), |c| c.items.clone());
            for id in there {
                if water_takes(self.item(id).kind) {
                    let name = self.item(id).display_name();
                    self.destroy_item(id);
                    if self.is_visible(at) {
                        say(events, WORDS.burnt.replace("{name}", &name));
                    }
                }
            }
        }
    }

    /// What the looter's own dice make of a night that would have ended on
    /// the slate: the silver won, if they have any dice.
    pub(crate) fn grave_dice(&mut self, won: u32, events: &mut Vec<Event>) -> bool {
        let Some(dice) = self
            .carried_items()
            .into_iter()
            .find(|i| self.item(*i).kind == ItemKind::BoneDice)
        else {
            return false;
        };
        self.earn(won * 10, events);
        say(events, WORDS.dice.replace("{silver}", &won.to_string()));
        if self.play_rng.percent(25) {
            self.destroy_item(dice);
            say(events, &WORDS.dice_kept);
        }
        true
    }

    /// Whether there is nothing to read by, or nothing to read with.
    fn unlit(&self) -> bool {
        self.blinded() || self.sight().brightness(self.player().pos) == 0
    }

    /// For the test scripts: takes everything of one name from the looter.
    pub fn qa_take_away(&mut self, name: &str) {
        for id in self.carried_items() {
            if self.item(id).kind.name() == name {
                self.destroy_item(id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::{Action, ItemDest};
    use crate::actor::ActorKind;
    use crate::background::Background;
    use crate::restock::Room;
    use crate::rng::Rng;

    const HALL: &[&str] = &[
        "###############",
        "#..K...K...K..#",
        "#@............#",
        "#.............#",
        "###############",
    ];

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn hall(who: Background) -> World {
        let mut w = World::from_rows(HALL, who, 3);
        w.player_mut().dread = 0;
        w.rooms.push(Room {
            level: 1,
            rect: (0, 0, 15, 5),
            zone: 0,
            lair: false,
            entered: true,
            news: None,
        });
        w
    }

    fn told(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Both dice of the next check, sixes or ones.
    fn dice(w: &mut World, face: i32) {
        w.play_rng = (0..100_000)
            .map(Rng::new)
            .find(|r| {
                let mut r = r.clone();
                (r.range(1, 6), r.range(1, 6)) == (face, face)
            })
            .expect("a seed for it");
    }

    fn give(w: &mut World, find: Find) -> ItemId {
        w.hand(find, &mut Vec::new()).expect("it is handed over")
    }

    fn strip(w: &mut World, kinds: &[ItemKind]) {
        for id in w.carried_items() {
            if kinds.contains(&w.item(id).kind) {
                w.destroy_item(id);
            }
        }
    }

    fn coffin(w: &World, x: i32) -> crate::container::ContainerId {
        w.structures()
            .find(|(_, s)| s.pos == at(x, 1))
            .and_then(|(_, s)| s.container)
            .expect("a coffin")
    }

    #[test]
    fn a_bell_calls_the_dead_and_costs_a_turn() {
        let mut w = hall(Background::Thief);
        let bell = give(&mut w, Find::made(ItemKind::HandBell, Make::Bronze));
        let near = w.spawn_actor(ActorKind::Shambler, at(4, 3)).unwrap();
        let far = w.spawn_actor(ActorKind::Shambler, at(13, 3)).unwrap();
        for id in [near, far] {
            w.actors[id.0 as usize].mind.state = State::Dormant;
        }
        let events = w.perform(Action::UseItem(bell));
        assert!(told(&events).contains("ring it once"));
        assert_ne!(w.actor(near).mind.state, State::Dormant, "it came");
        assert_eq!(w.actor(far).mind.state, State::Dormant, "it did not hear");
        assert_eq!(w.item(bell).kind, ItemKind::HandBell, "the bell stays");
    }

    #[test]
    fn papers_are_read_once_and_then_sell_for_half() {
        let mut w = hall(Background::Mage);
        let papers = give(&mut w, Find::plain(ItemKind::FamilyPapers));
        let whole = w.item(papers).value();
        assert!(!w.use_label(papers).unwrap().2, "in the dark");
        w.light_the_hall();
        assert!(w.use_label(papers).unwrap().2);
        let known = w.lore.journal.len();
        dice(&mut w, 6);
        let events = w.perform(Action::UseItem(papers));
        assert!(
            told(&events).contains(&WORDS.papers_story),
            "{}",
            told(&events)
        );
        assert_eq!(w.lore.journal.len(), known + 1);
        assert_eq!(w.item(papers).value(), whole / 2);
        assert!(!w.use_label(papers).unwrap().2);
        assert!(w.item(papers).display_name().ends_with(", read"));
    }

    #[test]
    fn an_ivory_box_is_picked_whole_or_forced_for_half() {
        let boxed = || {
            let mut w = hall(Background::Thief);
            strip(
                &mut w,
                &[
                    ItemKind::Lockpicks,
                    ItemKind::Crowbar,
                    ItemKind::Knife,
                    ItemKind::Dagger,
                    ItemKind::Sword,
                    ItemKind::Handaxe,
                ],
            );
            let lid = give(&mut w, Find::plain(ItemKind::IvoryBox));
            (w, lid)
        };
        let (mut w, lid) = boxed();
        let whole = w.item(lid).value();
        assert!(!w.use_label(lid).unwrap().2, "bare hands do not open it");
        give(&mut w, Find::plain(ItemKind::Lockpicks));
        dice(&mut w, 1);
        w.perform(Action::UseItem(lid));
        assert!(!w.item(lid).bright, "a failure can be tried again");
        dice(&mut w, 6);
        w.perform(Action::UseItem(lid));
        assert!(w.item(lid).bright);
        assert_eq!(w.item(lid).value(), whole);
        assert!(!w.use_label(lid).unwrap().2, "it opens once");

        let mut held = 0;
        for seed in 0..60 {
            let (mut w, lid) = boxed();
            give(&mut w, Find::plain(ItemKind::Crowbar));
            w.play_rng = Rng::new(seed);
            let before = w.carried_items().len();
            w.perform(Action::UseItem(lid));
            assert!(w.item(lid).bright && w.item(lid).read);
            assert_eq!(w.item(lid).value(), whole / 2);
            held += usize::from(w.carried_items().len() > before);
        }
        assert!((28..=52).contains(&held), "{held} of 60 held something");
    }

    #[test]
    fn a_game_lies_in_three_handfuls_about_one_tomb() {
        let mut w = hall(Background::Thief);
        let first = coffin(&w, 3);
        let grave = w
            .structures()
            .find(|(_, s)| s.container == Some(first))
            .unwrap()
            .0;
        w.stock(grave, vec![Find::plain(ItemKind::GamingPieces)]);
        let all: Vec<ItemId> = (0..w.items.len() as u32)
            .map(ItemId)
            .filter(|i| w.item(*i).kind == ItemKind::GamingPieces)
            .collect();
        assert_eq!(all.len(), HANDFULS);
        let mark = w.item(all[0]).fuel;
        assert!(mark != 0 && all.iter().all(|i| w.item(*i).fuel == mark));
        let places: std::collections::BTreeSet<String> = all
            .iter()
            .map(|i| format!("{:?}", w.item(*i).location))
            .collect();
        assert_eq!(places.len(), HANDFULS, "each in its own grave: {places:?}");

        let apart: u32 = all.iter().map(|i| w.item(*i).value()).sum();
        let bag = w.player_bag().unwrap();
        let mut last = String::new();
        for id in &all {
            let ItemLocation::Container(c) = w.item(*id).location else {
                panic!("in a grave");
            };
            let pos = w
                .structures()
                .find(|(_, s)| s.container == Some(c))
                .unwrap()
                .1
                .pos;
            for s in w.structures.iter_mut().filter(|s| s.pos == pos) {
                s.state = crate::entity::OpenState::Open;
            }
            w.player_mut().pos = pos.offset(0, 1);
            w.refresh_sight();
            last = told(&w.perform(Action::MoveItem(*id, ItemDest::Container(bag, None))));
        }
        assert!(last.contains(&WORDS.game), "{last}");
        let sets: Vec<_> = w
            .carried_items()
            .into_iter()
            .filter(|i| w.item(*i).kind == ItemKind::GamingSet)
            .collect();
        assert_eq!(sets.len(), 1);
        assert_eq!(w.carried_count(ItemKind::GamingPieces), 0);
        assert!(w.item(sets[0]).value() > apart, "whole it is worth more");
    }

    #[test]
    fn a_toy_horse_laid_in_a_grave_eases_dread_once() {
        let mut w = hall(Background::Thief);
        let horse = give(&mut w, Find::plain(ItemKind::ToyHorse));
        let c = coffin(&w, 3);
        for s in w.structures.iter_mut().filter(|s| s.container == Some(c)) {
            s.state = crate::entity::OpenState::Open;
        }
        w.player_mut().pos = at(3, 2);
        w.refresh_sight();
        w.player_mut().dread = 10;
        let events = w.perform(Action::MoveItem(horse, ItemDest::Container(c, None)));
        assert!(told(&events).contains("3 dread less"), "{}", told(&events));
        let eased = w.player().dread;
        assert!(eased <= 10 - HORSE_EASE);
        let bag = w.player_bag().unwrap();
        w.perform(Action::MoveItem(horse, ItemDest::Container(bag, None)));
        let events = w.perform(Action::MoveItem(horse, ItemDest::Container(c, None)));
        assert!(!told(&events).contains("dread less"));
    }

    #[test]
    fn a_small_god_off_its_altar_wakes_the_strongest_sleeper_of_the_tomb() {
        let mut w = hall(Background::Thief);
        let altar = w.spawn_structure(StructureKind::Altar, at(3, 3));
        w.stock(altar, vec![Find::made(ItemKind::SmallGod, Make::Silver)]);
        let weak = w.spawn_actor(ActorKind::Shambler, at(9, 3)).unwrap();
        let strong = w.spawn_actor(ActorKind::Wight, at(11, 3)).unwrap();
        for id in [weak, strong] {
            w.actors[id.0 as usize].mind.state = State::Dormant;
        }
        let god = (0..w.items.len() as u32)
            .map(ItemId)
            .find(|i| w.item(*i).kind == ItemKind::SmallGod)
            .expect("on the altar");
        w.player_mut().pos = at(2, 3);
        w.refresh_sight();
        let mut events = Vec::new();
        let bag = w.player_bag().unwrap();
        let from = w.item(god).location;
        assert!(w.move_to_container(god, bag, None));
        w.oddment_moved(god, from, &mut events);
        assert!(told(&events).contains(&WORDS.god_wakes));
        assert_eq!(w.actor(strong).mind.state, State::Hunting);
        assert_eq!(w.actor(weak).mind.state, State::Dormant);
    }

    #[test]
    fn some_altars_hold_the_god_they_were_built_for() {
        let gods = (0..200)
            .filter(|seed| {
                let mut w = hall(Background::Thief);
                w.rng = Rng::new(*seed);
                let find = w.god_for(Find::made(ItemKind::Chalice, Make::Silver));
                find.kind == ItemKind::SmallGod
            })
            .count();
        assert!((60..=100).contains(&gods), "{gods} of 200");
    }

    #[test]
    fn water_and_fire_take_cloth_and_papers() {
        let mut w = hall(Background::Thief);
        w.levels[1].set_tile(1, 3, Tile::Water { deep: false });
        w.player_mut().pos = at(1, 3);
        let papers = give(&mut w, Find::plain(ItemKind::FamilyPapers));
        let events = w.perform(Action::MoveItem(papers, ItemDest::Ground));
        assert!(
            told(&events).contains("the water has it"),
            "{}",
            told(&events)
        );
        assert!(!w.carried_items().contains(&papers));

        let cloth = w
            .put(
                Find::plain(ItemKind::GraveCloth),
                ItemLocation::Ground(at(6, 2)),
            )
            .unwrap();
        w.ignite_at(at(6, 2), 5, &mut Vec::new());
        w.fire_takes(&mut Vec::new());
        assert_ne!(w.item(cloth).location, ItemLocation::Ground(at(6, 2)));
    }

    #[test]
    fn dice_of_ones_own_win_what_would_have_gone_on_the_slate() {
        let mut w = hall(Background::Thief);
        let mut events = Vec::new();
        assert!(!w.grave_dice(4, &mut events), "no dice, no luck");
        let before = w.purse();
        give(&mut w, Find::plain(ItemKind::BoneDice));
        assert!(w.grave_dice(4, &mut events));
        assert_eq!(w.purse(), before + 40);
        // One night in four they are kept.
        let kept = (0..200)
            .filter(|seed| {
                let mut w = hall(Background::Thief);
                let id = give(&mut w, Find::plain(ItemKind::BoneDice));
                w.play_rng = Rng::new(*seed);
                w.grave_dice(1, &mut Vec::new());
                !w.carried_items().contains(&id)
            })
            .count();
        assert!((30..=70).contains(&kept), "{kept} of 200");
    }

    #[test]
    fn a_grave_lamp_is_dry_until_it_is_filled_and_lights_less_than_a_lamp() {
        let mut w = hall(Background::Thief);
        strip(&mut w, &[ItemKind::OilLamp]);
        let lamp = give(&mut w, Find::plain(ItemKind::GraveLamp));
        assert_eq!(w.item(lamp).fuel, 0);
        give(&mut w, Find::plain(ItemKind::OilFlask));
        w.perform(Action::Interact(
            crate::world::InteractionTarget::Item(lamp),
            crate::world::Interaction::Refill,
        ));
        assert_eq!(w.item(lamp).fuel, ItemKind::GraveLamp.burn_turns());
        assert!(ItemKind::GraveLamp.light_radius() < ItemKind::OilLamp.light_radius());
    }

    #[test]
    fn the_metal_goes_where_the_tongue_puts_it() {
        let name = |kind: ItemKind, make| {
            let mut w = hall(Background::Thief);
            let id = give(&mut w, Find::made(kind, make));
            w.item(id).display_name()
        };
        for (kind, make, want) in [
            (ItemKind::Earrings, Make::Gold, "pair of gold earrings"),
            (ItemKind::Earring, Make::Silver, "single silver earring"),
            (ItemKind::WideCuff, Make::Bronze, "wide bronze cuff"),
            (ItemKind::Torc, Make::Gold, "gold torc"),
        ] {
            assert!(name(kind, make).ends_with(want), "{}", name(kind, make));
        }
        assert_eq!(ItemKind::Earrings.counted(2), "2 pairs of earrings");
        assert_eq!(
            ItemKind::ScabbardFittings.counted(3),
            "3 sets of scabbard fittings"
        );
    }

    #[test]
    fn a_bronze_mirror_looks_under_a_door() {
        let rows: &[&str] = &["##########", "#@+......#", "#.#......#", "##########"];
        let mut w = World::from_rows(rows, Background::Thief, 2);
        let mirror = give(&mut w, Find::plain(ItemKind::BronzeMirror));
        assert!(w.use_label(mirror).unwrap().2);
        assert!(told(&w.perform(Action::UseItem(mirror))).contains("under the door"));
    }

    impl World {
        fn light_the_hall(&mut self) {
            let torch = give(self, Find::plain(ItemKind::Torch));
            for slot in [
                crate::entity::EquipSlot::OffHand,
                crate::entity::EquipSlot::MainHand,
            ] {
                if self.player().equipment[slot.index()].is_none() {
                    assert!(self.equip(torch, slot));
                    break;
                }
            }
            self.items[torch.0 as usize].lit = true;
            self.refresh_sight();
        }
    }
}
