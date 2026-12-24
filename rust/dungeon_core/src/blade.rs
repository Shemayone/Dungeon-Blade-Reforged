//! The Dungeon Blade: the sword the Hesk made for the Wyrm, broke in
//! three and buried with the three great dead who are its hands now.
//!
//! A hand that falls gives up its piece. Hild the smith comes down to
//! the Smith-King's forge to put the three together, or the looter tries
//! it alone. What comes out is the Nordic blade, and it can be changed
//! once: by the red tent, into one that is bound to the looter and has
//! to taste blood, or by Radnar, whose rite goes wrong every time and
//! leaves him in the steel. The three are items of their own, so that
//! what each is good for stands in `data/items.ron`.
//!
//! The talk is in `data/text/leads.ron`, the rest of the words in
//! `data/text/blade.ron`, the numbers under `blade` in `data/leads.ron`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::{cost, Action};
use crate::actor::{ActorId, ActorKind};
use crate::check;
use crate::combat::Family;
use crate::dialogue::{Dialogue, Next, Portrait, Reply, Topic};
use crate::entity::{Item, ItemId, ItemKind, ItemLocation, OpenState, StructureId, StructureKind};
use crate::geom::GridPos;
use crate::hand::HandKind;
use crate::hire::{Lot, Trade};
use crate::leads::rules;
use crate::light::{DAY_TURNS, NIGHT_TURNS};
use crate::maze::MAZE;
use crate::menu::MenuLine;
use crate::noise::Sound;
use crate::talk::{Does, Who};
use crate::world::{Event, World};
use crate::wound::{Location, Severity};
use crate::{Difficulty, Skill, Trader};

const FORGE: &str = "smith_kings_forge";
const HAMMER: &str = "smith_kings_hammer";
const DAY: u64 = DAY_TURNS + NIGHT_TURNS;

/// How far the sword has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Steel {
    /// No piece has been seen.
    Unfound,
    Pieces,
    /// Hild has had one in her hands.
    Read,
    Nordic,
    Blood,
    Elven,
    Broken,
}

/// Where the forge that can do it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Site {
    Field(u8),
    /// In a field nobody has walked yet.
    Unmet,
    /// In no field of this country: any fire deep enough will do.
    Nowhere,
}

/// What can be done with a piece of it, or with the whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BladeAct {
    Speak,
    Listen,
    /// Blood out of a cup or a skin.
    Feed(ItemId),
    Cut,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BladeRules {
    pub heats: (u8, u8),
    pub heat_turns: u32,
    pub heat_noise: i32,
    pub alone: Difficulty,
    pub least_hits: (u32, u32, u32),
    /// Days without blood: low spirits, clumsy, a light wound a night, a
    /// serious one.
    pub hunger: (u32, u32, u32, u32),
    pub hears: u32,
    pub hears_doors: u32,
    pub listen_turns: u32,
    pub sulks_below: i8,
    pub shouts_every: u64,
    pub shout_noise: i32,
    pub chatter_every: u64,
    pub chatter_noise: i32,
    pub freed_relief: i32,
}

/// What travels with the camp.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BladeCamp {
    /// The pieces that have come out of a hand of the lich.
    found: [bool; 3],
    /// Hild has had one in her hands.
    read: bool,
    /// Hild on the roll of the hired.
    hild: Option<usize>,
    /// What has been made of it, and whether it is no more.
    forged: Option<ItemKind>,
    broken: bool,
    /// It is on the looter: the bound one cannot leave them after that.
    held: bool,
    /// The turn it last had blood, and the nights it has taken its own.
    fed: u64,
    nights: u32,
    /// What a crew took off a dead looter.
    taken: Option<ItemKind>,
    /// Radnar is in the steel, or gone out of it.
    gone: bool,
    /// The next turn he may shout, and Hild may talk.
    shouts_at: u64,
    talks_at: u64,
    said: u32,
    /// The camp has seen that she is not coming back.
    mourned: bool,
}

/// What stays with the field.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BladeField {
    /// Those with a wound from it, which does not close.
    open: BTreeSet<ActorId>,
    /// Hollow places he has spoken of, and doors, with the turn.
    told: BTreeSet<StructureId>,
    doors: BTreeMap<StructureId, u64>,
    /// How far the work at the fire has come.
    heats: u8,
    /// Hild has seen the forge.
    awed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blade {
    pub(crate) camp: BladeCamp,
    pub(crate) field: BladeField,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Text {
    title: String,
    giver: String,
    stages: BTreeMap<Steel, String>,
    /// With each of the three hands, in the order of [`HandKind::ALL`].
    pieces: [(String, String); 3],
    missing: String,
    forge_at: String,
    forge_unmet: String,
    forge_nowhere: String,
    crew: String,
    sold: String,
    pub inside: String,
    greetings: BTreeMap<String, String>,
    chatter: Vec<String>,
    shouts: Vec<String>,
    lines: BTreeMap<String, String>,
    menu: BTreeMap<String, (String, String)>,
}

pub(crate) fn text() -> &'static Text {
    static TEXT: OnceLock<Text> = OnceLock::new();
    TEXT.get_or_init(|| {
        let source = crate::text::fill(include_str!("../../../data/text/blade.ron"));
        ron::from_str(&source).expect("data/text/blade.ron")
    })
}

pub(crate) fn line(key: &str) -> &'static str {
    text()
        .lines
        .get(key)
        .unwrap_or_else(|| panic!("data/text/blade.ron: no line {key}"))
}

pub(crate) fn count(n: usize) -> &'static str {
    ["none", "one", "two", "three", "four", "five", "six"]
        .get(n)
        .copied()
        .unwrap_or("a crowd")
}

fn say(events: &mut Vec<Event>, key: &str) {
    events.push(Event::Message(line(key).to_string()));
}

impl ItemKind {
    /// One of the three swords the pieces can become.
    pub fn is_dungeon_blade(self) -> bool {
        matches!(
            self,
            Self::DungeonBlade | Self::HungryBlade | Self::SpeakingBlade
        )
    }
}

impl Item {
    /// The name of a piece, by the hand that kept it.
    pub(crate) fn piece_name(&self) -> Option<String> {
        (self.kind == ItemKind::BladePiece)
            .then(|| text().pieces[self.fuel.min(2) as usize].0.clone())
    }

    /// What is cut along a piece.
    pub(crate) fn piece_words(&self) -> Option<&'static str> {
        (self.kind == ItemKind::BladePiece)
            .then(|| text().pieces[self.fuel.min(2) as usize].1.as_str())
    }
}

impl World {
    // ---- how it stands ---------------------------------------------------

    pub(crate) fn steel(&self) -> Steel {
        let c = &self.blade.camp;
        match c.forged {
            _ if c.broken => Steel::Broken,
            Some(ItemKind::HungryBlade) => Steel::Blood,
            Some(ItemKind::SpeakingBlade) => Steel::Elven,
            Some(_) => Steel::Nordic,
            None if c.read => Steel::Read,
            None if c.found.contains(&true) => Steel::Pieces,
            None => Steel::Unfound,
        }
    }

    /// The first of a kind on the looter.
    pub(crate) fn carried_kind(&self, kind: ItemKind) -> Option<ItemId> {
        self.carried_items()
            .into_iter()
            .find(|i| self.item(*i).kind == kind)
    }

    /// How many of the three pieces are on the looter.
    pub(crate) fn pieces_carried(&self) -> u8 {
        let mut which = [false; 3];
        for i in self.carried_items() {
            let it = self.item(i);
            if it.kind == ItemKind::BladePiece {
                which[it.fuel.min(2) as usize] = true;
            }
        }
        which.into_iter().filter(|b| *b).count() as u8
    }

    pub(crate) fn has_kings_hammer(&self) -> bool {
        self.carried_items()
            .into_iter()
            .any(|i| self.item(i).piece.as_deref() == Some(HAMMER))
    }

    /// What anybody says who is asked to buy a piece of it, or one of the
    /// two that cannot change hands. The Nordic one is a sword like another.
    pub(crate) fn blade_not_sold(&self, id: ItemId) -> Option<&'static str> {
        if !self.carried_items().contains(&id) {
            return None;
        }
        Some(line(match self.item(id).kind {
            ItemKind::BladePiece => "sell_piece",
            ItemKind::HungryBlade => "sell_hungry",
            ItemKind::SpeakingBlade => "sell_speaking",
            _ => return None,
        }))
    }

    /// Whether a hand on the roll is the smith.
    pub(crate) fn is_hild_hand(&self, h: usize) -> bool {
        self.blade.camp.hild == Some(h)
    }

    pub fn is_hild(&self, id: ActorId) -> bool {
        self.blade
            .camp
            .hild
            .is_some_and(|h| self.hire.hands[h].actor == Some(id))
    }

    fn hild_lot(&self) -> Option<Lot> {
        self.blade.camp.hild.map(|h| self.hire.hands[h].lot)
    }

    /// Her place in camp is empty: she is out with the looter, or dead.
    pub(crate) fn hild_away(&self) -> bool {
        self.hild_lot().is_some_and(|l| l != Lot::Roll)
    }

    /// Radnar has gone into the steel, and is not at the alehouse.
    pub fn guide_gone(&self) -> bool {
        self.blade.camp.gone
    }

    pub(crate) fn forge_site(&self) -> Site {
        let Some(region) = &self.region else {
            return if self.tombs().placed.iter().any(|p| p.id == FORGE) {
                Site::Field(0)
            } else {
                Site::Nowhere
            };
        };
        if let Some((_, slot)) = region.tombs.iter().find(|(id, _)| id == FORGE) {
            Site::Field(*slot)
        } else if region
            .maze_slots()
            .into_iter()
            .any(|s| !region.slots[s].visited)
        {
            Site::Unmet
        } else {
            Site::Nowhere
        }
    }

    /// The quest on the Leads page.
    pub(crate) fn blade_lead(&self) -> Option<crate::leads::Lead> {
        let (t, c, steel) = (text(), &self.blade.camp, self.steel());
        let mut clues = vec![t.stages.get(&steel)?.clone()];
        if matches!(steel, Steel::Pieces | Steel::Read) {
            let left: Vec<&str> = HandKind::ALL
                .into_iter()
                .filter(|k| !c.found[*k as usize])
                .map(HandKind::title)
                .collect();
            if !left.is_empty() {
                clues.push(t.missing.replace("{who}", &left.join(", ")));
            }
        }
        if steel == Steel::Read {
            clues.push(match self.forge_site() {
                Site::Field(s) => t
                    .forge_at
                    .replace("{field}", &self.field_named(u16::from(s))),
                Site::Unmet => t.forge_unmet.clone(),
                Site::Nowhere => t.forge_nowhere.clone(),
            });
        }
        if c.taken.is_some() {
            clues.push(t.crew.clone());
        } else if steel == Steel::Nordic
            && !self
                .items
                .iter()
                .any(|i| i.kind == ItemKind::DungeonBlade && i.location != ItemLocation::Gone)
        {
            clues.push(t.sold.clone());
        }
        Some(crate::leads::Lead {
            title: t.title.clone(),
            heard: crate::leads::heard_from(&t.giver),
            clues,
            open: matches!(steel, Steel::Pieces | Steel::Read) || c.taken.is_some(),
        })
    }

    // ---- the pieces --------------------------------------------------------

    /// The piece a fallen hand gives up: its own, or one whose hand no
    /// field of this country has.
    fn piece_of(&self, kind: HandKind) -> Option<HandKind> {
        let found = &self.blade.camp.found;
        if !found[kind as usize] {
            return Some(kind);
        }
        HandKind::ALL.into_iter().find(|k| {
            !found[*k as usize]
                && !self.region.as_ref().is_some_and(|r| {
                    r.maze_slots()
                        .into_iter()
                        .any(|s| r.hand_kind(s) == Some(*k) && r.slots[s].made_hand != Some(false))
                })
        })
    }

    fn give_up_pieces(&mut self, events: &mut Vec<Event>) {
        if self.blade.camp.found == [true; 3] || self.hands.iter().all(|h| h.stands()) {
            return;
        }
        for i in 0..self.hands.len() {
            let h = &self.hands[i];
            if h.stands() || self.blade.camp.found[h.kind as usize] {
                continue;
            }
            let (kind, home, fell) = (h.kind, h.home, self.actor(h.actor).pos);
            let at = if fell.level == home.level { fell } else { home };
            self.lay_blade_piece(kind, at, events);
        }
    }

    fn lay_blade_piece(&mut self, kind: HandKind, at: GridPos, events: &mut Vec<Event>) {
        let Some(id) = self.spawn_item(ItemKind::BladePiece, ItemLocation::Ground(at)) else {
            return;
        };
        self.items[id.0 as usize].fuel = kind as u32;
        self.blade.camp.found[kind as usize] = true;
        if self.is_visible(at) {
            say(events, "piece");
        }
    }

    /// A hand of the lich has come apart, whether for the first time or
    /// not.
    pub(crate) fn hand_gives_piece(&mut self, i: usize, events: &mut Vec<Event>) {
        let h = &self.hands[i];
        let (kind, at) = (h.kind, self.actor(h.actor).pos);
        if let Some(piece) = self.piece_of(kind) {
            self.lay_blade_piece(piece, at, events);
        }
        if self.blade.field.open.contains(&self.hands[i].actor) && !self.hands[i].broken {
            say(events, "hand_stays");
        }
        self.blade_minds(1, "minds_hand", events);
    }

    // ---- the fire ----------------------------------------------------------

    fn hild_near(&self) -> bool {
        self.blade.camp.hild.is_some_and(|h| {
            self.hire.hands[h].lot == Lot::Out && self.hand_within(h, crate::hire::AT_HAND)
        })
    }

    fn in_lit_forge(&self, brazier: StructureId) -> bool {
        self.tombs()
            .placed
            .iter()
            .any(|p| p.id == FORGE && p.solved && p.has_brazier(brazier))
    }

    /// Whether the pieces can be put to a burning brazier, or why not.
    fn fire_bar(&self, brazier: StructureId) -> Option<&'static str> {
        let st = self.structure(brazier);
        let here = self.player().pos;
        if st.kind != StructureKind::Brazier || st.gone || !here.is_adjacent(st.pos) {
            return Some("no_fire");
        }
        if self.pieces_carried() < 3 {
            return Some("short");
        }
        if st.state != OpenState::Open {
            return Some("cold");
        }
        let right = self.in_lit_forge(brazier)
            || (self.forge_site() == Site::Nowhere && st.pos.level >= MAZE);
        (!right).then_some("wrong_fire")
    }

    /// The pieces can be set to this fire: offered only to one who has
    /// all three.
    pub(crate) fn may_reforge(&self, brazier: StructureId) -> bool {
        self.pieces_carried() == 3 && self.structure(brazier).state == OpenState::Open
    }

    pub(crate) fn reforge(&mut self, brazier: StructureId, events: &mut Vec<Event>) -> u32 {
        if let Some(why) = self.fire_bar(brazier) {
            say(events, why);
            return cost::FREE;
        }
        let r = &rules().blade;
        let (hild, hammer) = (self.hild_near(), self.has_kings_hammer());
        let need = if hammer { r.heats.0 } else { r.heats.1 };
        let spent = r.heat_turns * cost::STEP;
        self.make_noise(
            self.player().pos,
            r.heat_noise,
            Sound::SpikeDriven,
            ActorId::PLAYER,
            true,
            events,
        );
        self.blade.field.heats += 1;
        let n = self.blade.field.heats;
        if n < need {
            let key = match (hild, n % 3) {
                (true, 1) => "heat_1",
                (true, 2) => "heat_2",
                (true, _) => "heat_3",
                (false, _) => "heat_alone",
            };
            let line = line(key).replace("{left}", &(need - n).to_string());
            events.push(Event::Message(line));
            return spent;
        }
        if !hild {
            let c = self.player().character.clone();
            let mods = self.dialogue_modifiers();
            let roll = check::check(&mut self.play_rng, &c, Skill::Crafting, r.alone, mods);
            let held = roll.success;
            events.push(Event::Check(roll));
            if !held {
                self.blade.field.heats = need / 2;
                say(events, "seam_opens");
                return spent;
            }
        }
        self.blade.field.heats = 0;
        for i in self.carried_items() {
            if self.item(i).kind == ItemKind::BladePiece {
                self.destroy_item(i);
            }
        }
        self.blade.camp.forged = Some(ItemKind::DungeonBlade);
        self.hand_the_blade(ItemKind::DungeonBlade);
        say(events, if hild { "forged" } else { "forged_alone" });
        if hild {
            self.quests.camp.regard.insert(Who::Smith, 8);
        }
        events.push(Event::Advanced);
        spent
    }

    /// Puts the sword in an empty hand, else in the pack, else down.
    fn hand_the_blade(&mut self, kind: ItemKind) -> Option<ItemId> {
        let id = self.spawn_item(kind, ItemLocation::Ground(self.player().pos))?;
        self.take_blade_up(id);
        Some(id)
    }

    fn take_blade_up(&mut self, id: ItemId) {
        let main = crate::EquipSlot::MainHand;
        if self.player().equipment[main.index()].is_none() {
            self.detach(id);
            self.reattach(id, ItemLocation::Equipped(main), None);
            return;
        }
        let packed = self
            .carried_storages()
            .into_iter()
            .any(|c| self.move_to_container(id, c, None));
        if !packed {
            self.detach(id);
            self.reattach(id, ItemLocation::Ground(self.player().pos), None);
        }
    }

    /// Makes one kind of the sword into another where it is.
    fn make_of_it(&mut self, into: ItemKind) -> bool {
        let Some(id) = self.carried_kind(ItemKind::DungeonBlade) else {
            return false;
        };
        self.items[id.0 as usize].kind = into;
        self.blade.camp.forged = Some(into);
        true
    }

    // ---- what is said and done in camp ------------------------------------

    pub(crate) fn blade_refusal(&self, does: Does) -> Option<String> {
        match does {
            Does::TakeHild => self.contract_refusal(Trade::ManAtArms, false).or_else(|| {
                self.free_near(self.player().pos, 4)
                    .is_none()
                    .then(|| crate::leads::text().no_room.clone())
            }),
            _ => None,
        }
    }

    pub(crate) fn blade_deed(&mut self, does: Does, events: &mut Vec<Event>) -> bool {
        match does {
            Does::ReadPiece => self.blade.camp.read = true,
            Does::TakeHild => {
                let h = match self.blade.camp.hild {
                    Some(h) => h,
                    None => {
                        let name = Trader::Smith.person().name.clone();
                        let h = self.new_hand(name, Trade::ManAtArms, 0);
                        self.blade.camp.hild = Some(h);
                        h
                    }
                };
                if self.muster_hand(h) {
                    self.start_contract(h, 0, events);
                    self.blade.camp.talks_at = 0;
                    self.hild_at_her_place();
                    say(events, "joined");
                    return true;
                }
            }
            Does::ImbueBlood => {
                if self.make_of_it(ItemKind::HungryBlade) {
                    self.blade.camp.fed = self.turn();
                    self.blade.camp.nights = 0;
                    self.add_wound(Location::Body, Severity::Light, events);
                    self.bound_stays(events);
                }
            }
            Does::ImbueElf => {
                let skin = self.blood_skin(Some(crate::elven::Blood::Elf));
                if let Some(skin) = skin.filter(|_| self.make_of_it(ItemKind::SpeakingBlade)) {
                    self.destroy_item(skin);
                    let fond = self.fondness(Who::Guide);
                    self.quests.camp.regard.insert(Who::Blade, fond);
                    self.blade.camp.gone = true;
                    self.guide_leaves();
                    say(events, "mug");
                }
            }
            Does::ListenThrough => {
                self.listen_through(events);
            }
            Does::FreeHim => {
                if let Some(id) = self.carried_kind(ItemKind::SpeakingBlade) {
                    self.destroy_item(id);
                    self.blade.camp.broken = true;
                    let p = self.player_mut();
                    p.dread = (p.dread - rules().blade.freed_relief).max(0);
                    self.make_noise(
                        self.player().pos,
                        rules().blade.heat_noise,
                        Sound::SpikeDriven,
                        ActorId::PLAYER,
                        true,
                        events,
                    );
                }
            }
            _ => {}
        }
        false
    }

    /// Hild's place at the smithy is filled or empty.
    pub(crate) fn hild_at_her_place(&mut self) {
        if !self.at_camp() {
            return;
        }
        let away = self.hild_away();
        let here = self.player().pos.level;
        for st in &mut self.structures {
            if st.kind == StructureKind::CampFolk(Trader::Smith) && st.pos.level == here {
                st.gone = away;
            }
        }
    }

    // ---- after every action ------------------------------------------------

    pub(crate) fn blade_settle(&mut self, before: GridPos, events: &mut Vec<Event>) {
        if self.over.is_some() {
            return;
        }
        self.give_up_pieces(events);
        self.hild_settles(events);
        self.bound_stays(events);
        self.hunger_grows(events);
        self.he_speaks_up(before, events);
    }

    fn hild_settles(&mut self, events: &mut Vec<Event>) {
        let Some(h) = self.blade.camp.hild else {
            return;
        };
        self.hild_at_her_place();
        if self.at_camp() && self.hire.hands[h].lot == Lot::Dead && !self.blade.camp.mourned {
            self.blade.camp.mourned = true;
            say(events, "smithy_cold");
        }
        if self.hire.hands[h].lot != Lot::Out || self.at_camp() {
            return;
        }
        let here = self.player().pos;
        if self.is_open_sky(here.level) || !self.hild_near() {
            return;
        }
        let r = &rules().blade;
        let forge = self
            .tombs()
            .placed
            .iter()
            .position(|p| p.id == FORGE && p.solved);
        if forge.is_some_and(|n| self.stands_in_tomb(n)) && !self.blade.field.awed {
            self.blade.field.awed = true;
            say(events, "awed");
        }
        let now = self.turn();
        if now < self.blade.camp.talks_at || self.adjacent_enemies().len() > 1 {
            return;
        }
        self.blade.camp.talks_at = now + r.chatter_every;
        let t = &text().chatter;
        let n = self.blade.camp.said as usize % t.len();
        self.blade.camp.said += 1;
        events.push(Event::Message(t[n].clone()));
        let at = self.hire.hands[h].actor.map_or(here, |a| self.actor(a).pos);
        self.make_noise(
            at,
            r.chatter_noise,
            Sound::SneakStep,
            ActorId::PLAYER,
            false,
            events,
        );
    }

    /// The bound sword does not leave the one it is bound to: put down,
    /// thrown, taken or stowed away, it is in the hand again.
    fn bound_stays(&mut self, events: &mut Vec<Event>) {
        if self.carried_kind(ItemKind::HungryBlade).is_some() {
            if !self.blade.camp.held {
                self.blade.camp.held = true;
                self.blade.camp.fed = self.turn();
                self.blade.camp.nights = 0;
                say(events, "bound");
            }
            return;
        }
        if !self.blade.camp.held {
            return;
        }
        let Some(id) = (0..self.items.len())
            .filter(|n| self.items[*n].kind == ItemKind::HungryBlade)
            .max_by_key(|n| (self.items[*n].location != ItemLocation::Gone, *n))
            .map(|n| ItemId(n as u32))
        else {
            self.blade.camp.held = false;
            return;
        };
        self.take_blade_up(id);
        if self.carried_kind(ItemKind::HungryBlade).is_none() {
            // No hand and no room: something else goes down instead.
            let main = crate::EquipSlot::MainHand;
            if let Some(other) = self.player().equipment[main.index()] {
                self.drop_item(other);
            }
            self.take_blade_up(id);
        }
        say(events, "returns");
    }

    /// Whole days the bound sword has gone without.
    pub fn blade_hunger(&self) -> u32 {
        if !self.blade.camp.held || self.carried_kind(ItemKind::HungryBlade).is_none() {
            return 0;
        }
        let days = (self.turn().saturating_sub(self.blade.camp.fed) / DAY) as u32;
        days.max(self.blade.camp.nights)
    }

    fn hunger_grows(&mut self, events: &mut Vec<Event>) {
        let days = self.blade_hunger();
        while self.blade.camp.nights < days && self.over.is_none() {
            self.night_without_blood(events);
        }
        self.refresh_blade_hunger();
    }

    fn night_without_blood(&mut self, events: &mut Vec<Event>) {
        let r = rules().blade.hunger;
        self.blade.camp.nights += 1;
        let n = self.blade.camp.nights;
        let place = [Location::Body, Location::Legs][n as usize % 2];
        if n >= r.3 {
            say(events, "starves");
            self.add_wound(place, Severity::Serious, events);
        } else if n >= r.2 {
            say(events, "bites");
            self.add_wound(place, Severity::Light, events);
        } else if n >= r.1 {
            say(events, "clumsy");
        } else if n >= r.0 {
            say(events, "hungry");
            self.change_mood(-1);
        }
    }

    /// Every check knows how hungry the sword is.
    pub(crate) fn refresh_blade_hunger(&mut self) {
        let off = self.blade_hunger() >= rules().blade.hunger.1;
        self.player_mut().character.set_blade_hunger(off);
    }

    fn blade_is_fed(&mut self, key: &str, events: &mut Vec<Event>) {
        let hungry = self.blade_hunger() > 0;
        self.blade.camp.fed = self.turn();
        self.blade.camp.nights = 0;
        self.refresh_blade_hunger();
        if hungry || key != "fed" {
            say(events, key);
        }
    }

    // ---- in the fight --------------------------------------------------------

    /// What a wound from it is worth, and what else it does. A graze is
    /// not a wound.
    pub(crate) fn blade_wounds(
        &mut self,
        target: ActorId,
        item: Option<ItemId>,
        hits: u32,
        events: &mut Vec<Event>,
    ) -> u32 {
        let Some(kind) = item
            .map(|i| self.item(i).kind)
            .filter(|k| k.is_dungeon_blade() && hits > 0)
        else {
            return hits;
        };
        let who = self.actor(target).kind;
        let family = who.stats().map(|s| s.family);
        if self.blade.field.open.insert(target)
            && matches!(who, ActorKind::LichDragon | ActorKind::HandOfTheLich)
        {
            say(events, "will_not_close");
        }
        if kind == ItemKind::HungryBlade && family.is_some_and(Family::is_flesh) {
            self.blade_is_fed("fed", events);
        }
        if !matches!(who, ActorKind::LichDragon | ActorKind::HandOfTheLich) {
            return hits;
        }
        let least = rules().blade.least_hits;
        hits.max(match kind {
            ItemKind::HungryBlade => least.1,
            ItemKind::SpeakingBlade => least.2,
            _ => least.0,
        })
    }

    /// A wound from the sword does not close.
    pub(crate) fn wound_stays_open(&self, id: ActorId) -> bool {
        self.blade.field.open.contains(&id)
    }

    // ---- the one that speaks -------------------------------------------------

    /// He thinks better or worse of the looter, and says so.
    pub(crate) fn blade_minds(&mut self, by: i8, key: &str, events: &mut Vec<Event>) {
        if self.carried_kind(ItemKind::SpeakingBlade).is_none() {
            return;
        }
        let now = (self.fondness(Who::Blade) + by).clamp(0, 10);
        self.quests.camp.regard.insert(Who::Blade, now);
        say(events, key);
    }

    fn hollow(&self, reach: u32) -> Option<(StructureId, GridPos, bool)> {
        let here = self.player().pos;
        self.structures()
            .filter(|(id, s)| {
                s.hidden
                    && !s.gone
                    && s.pos.level == here.level
                    && s.pos.distance(here) <= reach
                    && !self.blade.field.told.contains(id)
            })
            .filter_map(|(id, s)| match s.kind {
                StructureKind::SecretDoor => Some((id, s.pos, true)),
                StructureKind::Niche | StructureKind::Flagstone | StructureKind::Phylactery => {
                    Some((id, s.pos, false))
                }
                _ => None,
            })
            .min_by_key(|(id, p, _)| (p.distance(here), *id))
    }

    fn tells_hollow(&mut self, reach: u32, events: &mut Vec<Event>) -> bool {
        let here = self.player().pos;
        let Some((id, at, room)) = self.hollow(reach) else {
            return false;
        };
        self.blade.field.told.insert(id);
        let way = crate::camp::compass(at.x - here.x, at.y - here.y);
        let far = at.distance(here).max(1);
        events.push(Event::Message(
            line(if room { "hears_room" } else { "hears_cache" })
                .replace("{way}", way)
                .replace("{n}", &far.to_string()),
        ));
        true
    }

    /// Who is behind a shut door beside the looter.
    fn tells_door(&mut self, again: bool, events: &mut Vec<Event>) -> bool {
        let here = self.player().pos;
        let now = self.turn();
        let door = self
            .structures()
            .find(|(id, s)| {
                s.kind == StructureKind::Door
                    && s.state == OpenState::Closed
                    && !s.gone
                    && !s.hidden
                    && s.pos.is_adjacent(here)
                    && (again
                        || self
                            .blade
                            .field
                            .doors
                            .get(id)
                            .is_none_or(|t| now >= t + DAY / 4))
            })
            .map(|(id, s)| (id, s.pos));
        let Some((id, at)) = door else {
            return false;
        };
        let reach = rules().blade.hears_doors;
        let (dx, dy) = (at.x - here.x, at.y - here.y);
        let behind: Vec<bool> = self
            .actors()
            .filter(|(a, k)| {
                *a != ActorId::PLAYER
                    && k.alive
                    && k.pos.level == at.level
                    && k.pos.distance(at) <= reach
                    && (k.pos.x - at.x) * dx + (k.pos.y - at.y) * dy >= 0
                    && !self.is_visible(k.pos)
            })
            .filter_map(|(_, k)| Some(k.kind.stats()?.family))
            .map(Family::is_flesh)
            .collect();
        self.blade.field.doors.insert(id, now);
        let breathing = behind.iter().filter(|b| **b).count();
        let key = match (behind.len(), breathing) {
            (0, _) if again => "door_none",
            (0, _) => return false,
            (1, 0) => "door_dead",
            (1, _) => "door_live",
            (_, 0) => "doors_dead",
            (_, _) => "doors_live",
        };
        events.push(Event::Message(
            line(key)
                .replace("{n}", count(behind.len()))
                .replace("{m}", count(breathing)),
        ));
        true
    }

    fn he_speaks_up(&mut self, before: GridPos, events: &mut Vec<Event>) {
        if self.carried_kind(ItemKind::SpeakingBlade).is_none() || self.at_camp() {
            return;
        }
        let here = self.player().pos;
        if self.is_open_sky(here.level) {
            return;
        }
        let r = &rules().blade;
        let now = self.turn();
        if self.fondness(Who::Blade) < r.sulks_below {
            if now >= self.blade.camp.shouts_at {
                self.blade.camp.shouts_at = now + r.shouts_every;
                let t = &text().shouts;
                let n = self.blade.camp.said as usize % t.len();
                self.blade.camp.said += 1;
                events.push(Event::Message(t[n].clone()));
                self.make_noise(
                    here,
                    r.shout_noise,
                    Sound::SwordShout,
                    ActorId::PLAYER,
                    true,
                    events,
                );
            }
            return;
        }
        if before != here {
            let told = self.tells_door(false, events) | self.tells_hollow(r.hears, events);
            if told {
                self.stop_travel(events);
            }
        }
    }

    /// Held still against the wall, he hears further than on the march.
    fn listen_through(&mut self, events: &mut Vec<Event>) -> u32 {
        let r = &rules().blade;
        if self.fondness(Who::Blade) < r.sulks_below {
            say(events, "will_not");
            return cost::FREE;
        }
        self.blade.field.told.clear();
        let door = self.tells_door(true, events);
        let hollow = self.tells_hollow(r.hears * 2, events);
        if !door && !hollow {
            say(events, "hears_nothing");
        }
        r.listen_turns * cost::STEP
    }

    /// The page he answers on, anywhere the sword is carried.
    pub(crate) fn blade_page(&self) -> Option<Dialogue> {
        if !self.within_talk(Who::Blade) {
            return None;
        }
        let t = text();
        let r = &rules().blade;
        let key = if !self.quests.camp.regard.contains_key(&Who::Blade) {
            "stranger"
        } else if self.fondness(Who::Blade) < r.sulks_below {
            "angry"
        } else if self.at_camp() {
            "camp"
        } else {
            "below"
        };
        let mut replies = self.talk_roots(Who::Blade);
        replies.push(Reply {
            words: crate::leads::text().leave.clone(),
            check: None,
            next: Next::Leave,
        });
        Some(Dialogue {
            name: crate::tutorial::title().0.to_string(),
            place: t.inside.clone(),
            portrait: Portrait::Blade,
            line: t.greetings[key].clone(),
            replies,
            detail: String::new(),
        })
    }

    // ---- by hand -------------------------------------------------------------

    /// What a right click on a piece or on the sword offers.
    pub(crate) fn blade_lines(&self, id: ItemId) -> Vec<MenuLine> {
        let t = text();
        if !self.carried_items().contains(&id) {
            return Vec::new();
        }
        let row = |key: &str, act| {
            let (label, note) = &t.menu[key];
            MenuLine::new(label, note, true, Action::Blade(act))
        };
        match self.item(id).kind {
            ItemKind::SpeakingBlade => vec![
                row("speak", BladeAct::Speak),
                row("listen", BladeAct::Listen),
            ],
            ItemKind::HungryBlade => {
                let mut rows: Vec<MenuLine> = self
                    .blood_in_reach()
                    .into_iter()
                    .map(|b| {
                        let mut l = row("feed", BladeAct::Feed(b));
                        l.label = l.label.replace("{vessel}", &self.item(b).display_name());
                        l
                    })
                    .collect();
                rows.push(row("cut", BladeAct::Cut));
                rows
            }
            _ => Vec::new(),
        }
    }

    pub(crate) fn blade_act(&mut self, act: BladeAct, events: &mut Vec<Event>) -> u32 {
        let need = match act {
            BladeAct::Speak | BladeAct::Listen => ItemKind::SpeakingBlade,
            BladeAct::Feed(_) | BladeAct::Cut => ItemKind::HungryBlade,
        };
        if self.carried_kind(need).is_none() {
            events.push(Event::Blocked);
            return cost::FREE;
        }
        match act {
            BladeAct::Speak => {
                events.push(Event::Dialogue(Topic::Blade));
                cost::FREE
            }
            BladeAct::Listen => self.listen_through(events),
            BladeAct::Feed(id) => {
                if !self.blood_in_reach().contains(&id) {
                    events.push(Event::Blocked);
                    return cost::FREE;
                }
                self.empty_vessel(id);
                self.blade_is_fed("drinks", events);
                cost::STEP
            }
            BladeAct::Cut => {
                self.add_wound(Location::Body, Severity::Light, events);
                self.blade_is_fed("cut", events);
                cost::STEP
            }
        }
    }

    // ---- one looter after another ---------------------------------------

    /// The looter is dead: nothing binds the sword, and Hild walks home
    /// by herself.
    pub(crate) fn blade_scatters(&mut self, out: &[usize]) {
        self.blade.camp.held = false;
        if let Some(h) = self.blade.camp.hild.filter(|h| out.contains(h)) {
            self.hire.hands[h].lot = Lot::Roll;
        }
    }

    /// A body is gone through. The pieces are left, for they look like
    /// scrap; the sword is taken.
    pub(crate) fn blade_is_taken(&mut self, item: ItemId) -> bool {
        let kind = self.item(item).kind;
        if self.bones_not_sold(item).is_some() || kind.is_artifact() {
            return false;
        }
        if kind.is_dungeon_blade() {
            self.blade.camp.taken = Some(kind);
        }
        kind != ItemKind::BladePiece
    }

    /// The last of a crew of looters is down, and had it.
    pub(crate) fn crew_gives_blade(&mut self, at: GridPos) {
        if let Some(kind) = self.blade.camp.taken.take() {
            self.spawn_item(kind, ItemLocation::Ground(at));
        }
    }

    // ---- for the scripted runs -----------------------------------------------

    /// Moves a scripted run along: `pieces` puts the three in the pack,
    /// `hammer` the king's hammer, `forge` stands the looter and Hild by
    /// a lit brazier of the forge (or of the maze), `nordic`, `hungry`
    /// and `speaking` put that sword in hand, `smith`, `tent` and `guide`
    /// stand the looter by the one who can change it, `last` skips to the
    /// end of Radnar's quest with a skin in the pack, `starve N` skips
    /// that many days of the sword's hunger, `hollow` stands beside a
    /// hidden place and `door` before a shut door with something behind.
    #[doc(hidden)]
    pub fn qa_blade(&mut self, what: &str) -> Option<Vec<Event>> {
        let mut events = Vec::new();
        let packed = match self.player_bag() {
            Some(bag) => ItemLocation::Container(bag),
            None => ItemLocation::Ground(self.player().pos),
        };
        let (verb, rest) = what.split_once(' ').unwrap_or((what, ""));
        match verb {
            "pieces" => {
                for k in HandKind::ALL {
                    let id = self.spawn_item(ItemKind::BladePiece, packed)?;
                    self.items[id.0 as usize].fuel = k as u32;
                    self.blade.camp.found[k as usize] = true;
                }
            }
            "hammer" => {
                let id = self.spawn_item(ItemKind::Mace, packed)?;
                self.items[id.0 as usize].piece = Some(HAMMER.into());
            }
            "forge" => {
                for p in &mut self.tombs.placed {
                    p.solved |= p.id == FORGE;
                }
                let site = self.forge_site();
                let found = self
                    .structures()
                    .find(|(id, s)| {
                        s.kind == StructureKind::Brazier
                            && !s.gone
                            && if matches!(site, Site::Field(_)) {
                                self.in_lit_forge(*id)
                            } else {
                                s.pos.level >= MAZE
                            }
                    })
                    .map(|(id, s)| (id, s.pos));
                let (id, at) = found?;
                self.structures[id.0 as usize].state = OpenState::Open;
                self.player_mut().pos = self.free_near(at, 1)?;
                if let Some(h) = self.blade.camp.hild {
                    let by = self.free_near(self.player().pos, 2)?;
                    if let Some(a) = self.hire.hands[h].actor {
                        self.actors[a.0 as usize].pos = by;
                    }
                }
            }
            "nordic" | "hungry" | "speaking" => {
                let kind = match verb {
                    "nordic" => ItemKind::DungeonBlade,
                    "hungry" => ItemKind::HungryBlade,
                    _ => ItemKind::SpeakingBlade,
                };
                let main = crate::EquipSlot::MainHand;
                if let Some(old) = self.player().equipment[main.index()] {
                    self.drop_item(old);
                }
                self.hand_the_blade(kind)?;
                self.blade.camp.forged = Some(kind);
                self.blade.camp.gone |= kind == ItemKind::SpeakingBlade;
            }
            "smith" | "tent" => {
                let who = if verb == "smith" {
                    Trader::Smith
                } else {
                    Trader::Patron
                };
                let at = self
                    .structures()
                    .find(|(_, s)| s.kind == StructureKind::CampFolk(who) && !s.gone)?
                    .1
                    .pos;
                // Some of them stand behind a counter.
                let by = (-2..=2)
                    .flat_map(|dy| (-2..=2).map(move |dx| at.offset(dx, dy)))
                    .filter(|p| self.is_passable(*p) && self.actor_at(*p).is_none())
                    .collect::<Vec<_>>()
                    .into_iter()
                    .find(|p| {
                        self.player_mut().pos = *p;
                        self.person_in_reach(who)
                    })?;
                self.player_mut().pos = by;
            }
            "guide" => {
                let at = self.radnar_at_alehouse()?;
                self.player_mut().pos = self.free_near(at, 1)?;
            }
            "last" => {
                self.elven.camp.stage = crate::elven::Elven::Last;
                let skin = self.spawn_item(ItemKind::BloodSkin, packed)?;
                self.items[skin.0 as usize].fuel =
                    (self.turn() as u32) << 2 | crate::elven::Blood::Elf as u32;
            }
            "starve" => {
                for _ in 0..rest.parse().ok()? {
                    self.night_without_blood(&mut events);
                }
            }
            "hollow" | "door" => {
                let here = self
                    .structures()
                    .filter(|(_, s)| {
                        s.pos.level >= MAZE
                            && !s.gone
                            && if verb == "door" {
                                s.kind == StructureKind::Door
                                    && s.state == OpenState::Closed
                                    && !s.hidden
                            } else {
                                s.kind == StructureKind::SecretDoor && s.hidden
                            }
                    })
                    .find_map(|(_, s)| self.free_near(s.pos, 1))?;
                self.player_mut().pos = here;
                self.blade.field.doors.clear();
            }
            _ => return None,
        }
        self.refresh_sight();
        self.blade_settle(GridPos::new(0, -1, -1), &mut events);
        Some(events)
    }

    /// The bound sword in the pack, `days` hungry. For the state icons.
    pub(crate) fn qa_blade_hunger(&mut self, days: u32) {
        if days == 0 {
            if let Some(id) = self.carried_kind(ItemKind::HungryBlade) {
                self.destroy_item(id);
            }
            self.blade = Blade::default();
            self.refresh_blade_hunger();
            return;
        }
        self.give(ItemKind::HungryBlade);
        let c = &mut self.blade.camp;
        c.forged = Some(ItemKind::HungryBlade);
        c.held = true;
        c.nights = days;
        self.blade.camp.fed = self.turn();
        self.refresh_blade_hunger();
    }

    /// The way to the next maze field nobody has walked, with the looter
    /// by the signpost of the camp: `None` once the forge is in this one,
    /// or when there is no other. For the scripted runs.
    #[doc(hidden)]
    pub fn qa_seek_forge(&mut self) -> Option<usize> {
        if self.tombs().placed.iter().any(|p| p.id == FORGE) {
            return None;
        }
        let region = self.region.as_mut()?;
        let next = region
            .maze_slots()
            .into_iter()
            .find(|s| !region.slots[*s].visited)?;
        region.slots[next].known = true;
        let camp = self.camp.level?;
        let post = self
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Signpost && s.pos.level == camp)?
            .1
            .pos;
        self.player_mut().pos = self.free_near(post, 1)?;
        // Whoever came along is standing there too.
        for h in self.hands_out() {
            let at = self.free_near(post, 5)?;
            if let Some(a) = self.hire.hands[h].actor {
                self.actors[a.0 as usize].pos = at;
            }
        }
        self.refresh_sight();
        Some(next)
    }

    /// One line on the quest, for the test scripts.
    pub fn blade_line(&self) -> String {
        format!(
            "steel {:?} pieces {} hild {:?} hunger {} held {} gone {} trust {} heats {}",
            self.steel(),
            self.pieces_carried(),
            self.hild_lot(),
            self.blade_hunger(),
            self.blade.camp.held,
            self.blade.camp.gone,
            self.fondness(Who::Blade),
            self.blade.field.heats,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::FieldParams;
    use crate::fight::Blow;
    use crate::talk::Key;
    use crate::{Background, ContainerId, Interaction, InteractionTarget, ItemDest};

    fn camp() -> World {
        let b = Background::Knight;
        let mut w = World::new_region_game(11, "Ansa", b.character(), Some(b), &mut |_| {});
        w.no_wandering = true;
        w.start_at_camp(400);
        w.answer_guide(crate::tutorial::Choice::Refuse, &mut Vec::new());
        w
    }

    /// A camp by a field that has the Smith-King's forge under it.
    fn country() -> World {
        let b = Background::Knight;
        let params = FieldParams {
            profile: "maze_field".into(),
            ring: "middle".into(),
            tombs_taken: vec!["mothers_ear".into(), "weighing_hall".into()],
            hand: None,
            ..Default::default()
        };
        let mut w = World::new_game_in(0, "Ansa", b.character(), Some(b), &params, &mut |_| {});
        w.no_wandering = true;
        w.start_at_camp(400);
        assert_eq!(w.forge_site(), Site::Field(0));
        w
    }

    /// A far field with one of the three great dead in it.
    fn far(seed: u64) -> World {
        let params = FieldParams {
            profile: "maze_field".to_string(),
            ring: "far".to_string(),
            tombs_taken: vec!["tithe_gate".to_string()],
            hand: None,
            ..Default::default()
        };
        let mut w = crate::field::roll(seed, &params);
        w.no_wandering = true;
        w
    }

    fn does(w: &mut World, what: &str) -> Vec<Event> {
        w.qa_blade(what).unwrap_or_else(|| panic!("no {what}"))
    }

    fn say_it(w: &mut World, id: &str) -> Vec<Event> {
        w.perform(Action::Say(Key::of(id)))
    }

    fn said(events: &[Event], key: &str) -> bool {
        events.contains(&Event::Message(line(key).to_string()))
    }

    fn told(events: &[Event], part: &str) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(part)))
    }

    fn bag(w: &World) -> ContainerId {
        w.player_bag().unwrap()
    }

    fn held(w: &World) -> Option<ItemKind> {
        w.player().equipment[crate::EquipSlot::MainHand.index()].map(|i| w.item(i).kind)
    }

    /// The burning brazier beside the looter.
    fn fire(w: &World) -> StructureId {
        let here = w.player().pos;
        w.structures()
            .find(|(_, s)| s.kind == StructureKind::Brazier && !s.gone && s.pos.is_adjacent(here))
            .expect("a fire")
            .0
    }

    fn strike(w: &mut World) -> Vec<Event> {
        let at = InteractionTarget::Structure(fire(w));
        w.player_mut().stamina = w.player().stamina_max();
        w.perform(Action::Interact(at, Interaction::Reforge))
    }

    fn die(w: &mut World) {
        w.over = Some(crate::DeathReport {
            cause: "a test".into(),
            turn: 0,
        });
        let b = Background::Thief;
        w.next_looter("Bern", b.character(), Some(b));
    }

    #[test]
    fn a_hand_that_falls_gives_up_its_piece_once() {
        let mut w = far(7);
        let h = w.hands()[0].clone();
        w.actors[h.actor.0 as usize].alive = false;
        let mut events = Vec::new();
        w.hand_falls(h.actor, &mut events);
        let piece = w
            .items
            .iter()
            .find(|i| i.kind == ItemKind::BladePiece)
            .expect("a piece");
        assert_eq!(piece.fuel, h.kind as u32);
        assert!(piece.display_name().contains("of a broken blade"));
        assert_eq!(w.steel(), Steel::Pieces);
        assert_eq!(w.blade_lead().unwrap().clues.len(), 2, "two are left");
        // It comes back, and has no other.
        for _ in 0..3 {
            w.restocks += 1;
            w.hands_restock(&mut Vec::new());
        }
        let back = w.hands()[0].actor;
        assert_ne!(back, h.actor);
        w.actors[back.0 as usize].alive = false;
        w.blade.camp.found = [true; 3];
        w.hand_falls(back, &mut Vec::new());
        let pieces = w.items.iter().filter(|i| i.kind == ItemKind::BladePiece);
        assert_eq!(pieces.count(), 1);
    }

    #[test]
    fn a_hand_that_fell_before_the_sword_was_known_gives_up_its_piece_too() {
        let mut w = far(7);
        let h = w.hands()[0].clone();
        w.actors[h.actor.0 as usize].alive = false;
        w.hands[0].fallen_at = Some(0);
        w.perform(Action::Wait);
        let piece = w.items.iter().find(|i| i.kind == ItemKind::BladePiece);
        assert!(matches!(piece.unwrap().location, ItemLocation::Ground(_)));
        w.perform(Action::Wait);
        let pieces = w.items.iter().filter(|i| i.kind == ItemKind::BladePiece);
        assert_eq!(pieces.count(), 1);
    }

    /// The pieces shown to Hild, and Hild asked along.
    fn with_hild() -> World {
        let mut w = country();
        does(&mut w, "pieces");
        does(&mut w, "smith");
        assert_eq!(w.steel(), Steel::Pieces);
        say_it(&mut w, "hild_piece");
        assert_eq!(w.steel(), Steel::Read);
        assert_eq!(w.blade_lead().unwrap().clues.len(), 2, "and where to go");
        let events = say_it(&mut w, "hild_come");
        assert!(said(&events, "joined"));
        w
    }

    #[test]
    fn hild_leaves_the_smithy_and_the_work_beside_her_cannot_fail() {
        let mut w = with_hild();
        assert!(w.hild_away());
        let place = w
            .structures
            .iter()
            .find(|s| s.kind == StructureKind::CampFolk(Trader::Smith))
            .unwrap();
        assert!(place.gone, "nobody at the anvil");
        assert!(w.actors().any(|(id, _)| w.is_hild(id)));

        does(&mut w, "forge");
        let r = rules().blade.clone();
        for n in 1..=r.heats.1 {
            assert_eq!(w.pieces_carried(), 3, "heat {n}");
            assert!(!strike(&mut w).is_empty());
        }
        assert_eq!(w.steel(), Steel::Nordic);
        assert_eq!(w.pieces_carried(), 0);
        assert!(w.carried_kind(ItemKind::DungeonBlade).is_some());
        assert_eq!(w.fondness(Who::Smith), 8);
    }

    #[test]
    fn the_kings_hammer_halves_the_work() {
        let mut w = with_hild();
        does(&mut w, "hammer");
        does(&mut w, "forge");
        for _ in 0..rules().blade.heats.0 {
            strike(&mut w);
        }
        assert_eq!(w.steel(), Steel::Nordic);
    }

    #[test]
    fn alone_it_can_go_wrong_and_can_be_tried_again() {
        let mut w = country();
        does(&mut w, "pieces");
        does(&mut w, "hammer");
        does(&mut w, "forge");
        let mut opened = 0;
        for _ in 0..200 {
            if w.steel() == Steel::Nordic {
                break;
            }
            opened += said(&strike(&mut w), "seam_opens") as u32;
        }
        assert_eq!(w.steel(), Steel::Nordic);
        assert!(
            opened > 0,
            "a severe check is not passed the first time here"
        );
    }

    #[test]
    fn a_cold_brazier_and_two_pieces_are_not_enough() {
        let mut w = country();
        does(&mut w, "pieces");
        does(&mut w, "forge");
        let id = fire(&w);
        w.structures[id.0 as usize].state = OpenState::Closed;
        assert!(!w.may_reforge(id));
        assert!(said(&strike(&mut w), "cold"));
        w.structures[id.0 as usize].state = OpenState::Open;
        assert!(w.may_reforge(id));
        let piece = w.carried_kind(ItemKind::BladePiece).unwrap();
        w.destroy_item(piece);
        assert!(!w.may_reforge(id));
        assert!(said(&strike(&mut w), "short"));
    }

    #[test]
    fn hild_cannot_be_quiet_below() {
        let mut w = with_hild();
        does(&mut w, "forge");
        let mut heard = 0;
        for _ in 0..rules().blade.chatter_every * 3 {
            let events = w.perform(Action::Wait);
            heard += told(&events, "says Hild") as u32;
        }
        assert!((2..=4).contains(&heard), "{heard}");
    }

    #[test]
    fn if_hild_dies_the_smithy_stays_shut() {
        let mut w = with_hild();
        let h = w.blade.camp.hild.unwrap();
        w.hire.hands[h].lot = Lot::Dead;
        w.hire.hands[h].actor = None;
        let events = w.perform(Action::Wait);
        assert!(said(&events, "smithy_cold"));
        assert!(!said(&w.perform(Action::Wait), "smithy_cold"));
        die(&mut w);
        assert!(w.hild_away(), "nor for the next looter");
    }

    #[test]
    fn hild_goes_home_when_the_looter_dies() {
        let mut w = with_hild();
        die(&mut w);
        assert!(!w.hild_away());
        assert!(w
            .structures
            .iter()
            .any(|s| s.kind == StructureKind::CampFolk(Trader::Smith) && !s.gone));
        assert_eq!(w.steel(), Steel::Read);
    }

    #[test]
    fn only_the_nordic_one_can_be_sold() {
        let mut w = camp();
        does(&mut w, "pieces");
        does(&mut w, "nordic");
        let whole = w.carried_kind(ItemKind::DungeonBlade).unwrap();
        assert!(Trader::ALL.iter().any(|t| w.bid(*t, whole).is_some()));
        assert_eq!(w.blade_lead().unwrap().clues.len(), 1);
        w.destroy_item(whole);
        assert_eq!(w.blade_lead().unwrap().clues.len(), 2, "sold");
        does(&mut w, "hungry");
        does(&mut w, "speaking");
        for kind in [
            ItemKind::BladePiece,
            ItemKind::HungryBlade,
            ItemKind::SpeakingBlade,
        ] {
            let id = w.carried_kind(kind).unwrap();
            for t in Trader::ALL {
                assert!(w.bid(t, id).is_none(), "{kind:?} {t:?}");
                assert!(w.bid_refusal(t, id).is_some(), "{kind:?} {t:?}");
            }
        }
    }

    // ---- the one that was fed ------------------------------------------------

    fn bound() -> World {
        let mut w = camp();
        does(&mut w, "nordic");
        does(&mut w, "tent");
        let events = say_it(&mut w, "her_bind");
        assert_eq!(w.steel(), Steel::Blood);
        assert!(said(&events, "bound"));
        assert_eq!(w.player().health.wounds.len(), 1, "her price");
        w
    }

    #[test]
    fn the_bound_sword_cannot_be_put_down_or_put_away() {
        let mut w = bound();
        let id = w.carried_kind(ItemKind::HungryBlade).unwrap();
        let events = w.perform(Action::MoveItem(id, ItemDest::Ground));
        assert!(said(&events, "returns"));
        assert!(w.carried_items().contains(&id));
        // Snatched, or gone from the world altogether.
        w.detach(id);
        w.items[id.0 as usize].location = ItemLocation::Gone;
        assert!(said(&w.perform(Action::Wait), "returns"));
        assert_eq!(held(&w), Some(ItemKind::HungryBlade));
        // With both hands and the pack full something else goes down.
        let bag = bag(&w);
        w.perform(Action::MoveItem(id, ItemDest::Container(bag, None)));
        assert!(w.carried_items().contains(&id), "it may ride in the pack");
    }

    #[test]
    fn days_without_blood_cost_more_and_more() {
        let mut w = bound();
        w.player_mut().health.wounds.clear();
        let mood = w.mood();
        let wounds = |w: &World| w.player().health.wounds.len();
        assert!(said(&does(&mut w, "starve 1"), "hungry"));
        assert!(w.mood() < mood);
        assert_eq!(wounds(&w), 0);
        assert!(said(&does(&mut w, "starve 1"), "clumsy"));
        let off = |w: &World| {
            check::standing_modifiers(&w.player().character, Skill::Stealth)
                .into_iter()
                .any(|m| m.label == "the hungry sword" && m.value == -1)
        };
        assert!(off(&w), "every check knows it");
        assert!(said(&does(&mut w, "starve 1"), "bites"));
        assert_eq!(wounds(&w), 1);
        let events = does(&mut w, "starve 2");
        assert!(said(&events, "starves"));
        assert_eq!(w.blade_hunger(), 5);

        w.perform(Action::Blade(BladeAct::Cut));
        assert_eq!(w.blade_hunger(), 0);
        assert!(!off(&w));
    }

    #[test]
    fn time_makes_it_hungry_and_only_the_living_feed_it() {
        let mut w = bound();
        w.time += (DAY + 10) * crate::schedule::TURN;
        assert_eq!(w.blade_hunger(), 1);
        let id = w.carried_kind(ItemKind::HungryBlade);
        let at = w.free_near(w.player().pos, 3).unwrap();
        let bones = w.spawn_actor(ActorKind::BoneWalker, at).unwrap();
        w.blade_wounds(bones, id, 1, &mut Vec::new());
        assert_eq!(w.blade_hunger(), 1);
        let at = w.free_near(w.player().pos, 3).unwrap();
        let rat = w.spawn_actor(ActorKind::RatPack, at).unwrap();
        let mut events = Vec::new();
        w.blade_wounds(rat, id, 0, &mut events);
        assert_eq!(w.blade_hunger(), 1, "a graze is not a drink");
        w.blade_wounds(rat, id, 1, &mut events);
        assert_eq!(w.blade_hunger(), 0);
        assert!(said(&events, "fed"));
    }

    #[test]
    fn blood_from_a_skin_feeds_it() {
        let mut w = bound();
        does(&mut w, "starve 1");
        let fuel = (w.turn() as u32) << 2 | crate::elven::Blood::Human as u32;
        let at = ItemLocation::Container(bag(&w));
        let skin = w.spawn_item(ItemKind::BloodSkin, at).unwrap();
        w.items[skin.0 as usize].fuel = fuel;
        let sword = w.carried_kind(ItemKind::HungryBlade).unwrap();
        let feed = Action::Blade(BladeAct::Feed(skin));
        assert!(w.blade_lines(sword).iter().any(|l| l.act == feed));
        w.perform(feed);
        assert_eq!(w.blade_hunger(), 0);
        assert_eq!(w.item(skin).kind, ItemKind::FoulSkin);
    }

    // ---- the one that speaks ---------------------------------------------------

    fn speaking() -> World {
        let mut w = camp();
        does(&mut w, "nordic");
        does(&mut w, "last");
        does(&mut w, "guide");
        let events = say_it(&mut w, "rad_do");
        assert_eq!(w.steel(), Steel::Elven);
        assert!(said(&events, "mug"));
        w
    }

    #[test]
    fn radnar_leaves_his_bench_for_the_sword_and_talks_from_it() {
        let mut w = speaking();
        assert!(w.guide_gone() && w.guide_position().is_none());
        assert!(w.radnar_at_alehouse().is_none());
        let events = w.perform(Action::Blade(BladeAct::Speak));
        assert!(events.contains(&Event::Dialogue(Topic::Blade)));
        let page = w.dialogue(&Topic::Blade).expect("a page");
        assert!(matches!(page.portrait, Portrait::Blade));
        assert!(page.replies.len() >= 3);
        // It can be done only once.
        does(&mut w, "tent");
        let node = crate::talk::node(Key::of("her_bind")).unwrap();
        say_it(&mut w, "her_bind");
        assert_eq!(w.steel(), Steel::Elven, "{}", node.ask);
        // And the next looter does not find him at the alehouse.
        die(&mut w);
        assert!(w.radnar_at_alehouse().is_none());
    }

    #[test]
    fn he_hears_what_is_behind_a_door() {
        let mut w = far(7);
        does(&mut w, "speaking");
        does(&mut w, "door");
        let here = w.player().pos;
        let door = w
            .structures()
            .find(|(_, s)| {
                s.kind == StructureKind::Door
                    && s.state == OpenState::Closed
                    && s.pos.is_adjacent(here)
            })
            .unwrap()
            .1
            .pos;
        let there = door.offset(door.x - here.x, door.y - here.y);
        let others: Vec<usize> = (1..w.actors.len()).collect();
        for i in others {
            w.actors[i].alive = false;
        }
        assert!(said(
            &w.perform(Action::Blade(BladeAct::Listen)),
            "door_none"
        ));
        if w.actor_at(there).is_none() && w.is_passable(there) {
            w.spawn_actor(ActorKind::BoneWalker, there).unwrap();
            let events = w.perform(Action::Blade(BladeAct::Listen));
            assert!(said(&events, "door_dead"));
        }
    }

    #[test]
    fn he_hears_a_hollow_wall_once() {
        let mut w = (7..20)
            .map(far)
            .find_map(|mut w| {
                w.qa_blade("speaking")?;
                w.qa_blade("hollow").map(|_| w)
            })
            .expect("a hidden door somewhere");
        w.blade.field.told.clear();
        let mut events = Vec::new();
        assert!(w.tells_hollow(6, &mut events));
        assert!(told(&events, "room behind the stone"));
        let first = w.blade.field.told.len();
        w.tells_hollow(1, &mut events);
        assert!(w.blade.field.told.len() <= first + 1);
        assert_eq!(first, 1);
    }

    #[test]
    fn an_angry_sword_warns_of_nothing_and_shouts() {
        let mut w = far(7);
        does(&mut w, "speaking");
        does(&mut w, "door");
        w.quests.camp.regard.insert(Who::Blade, 4);
        let mut events = Vec::new();
        w.blade_minds(-2, "minds_betrayed", &mut events);
        assert!(said(&events, "minds_betrayed"));
        assert_eq!(w.fondness(Who::Blade), 2);
        let events = w.perform(Action::Blade(BladeAct::Listen));
        assert!(said(&events, "will_not"));
        let shouted = text().shouts.iter().any(|s| told(&events, s));
        assert!(shouted, "{events:?}");
        assert!(say_it(&mut w, "in_mend")
            .iter()
            .any(|e| matches!(e, Event::Check(_))));
    }

    #[test]
    fn breaking_it_lets_him_out_for_good() {
        let mut w = speaking();
        say_it(&mut w, "in_how");
        w.player_mut().dread = 6;
        say_it(&mut w, "in_break");
        assert_eq!(w.steel(), Steel::Broken);
        assert!(w.carried_kind(ItemKind::SpeakingBlade).is_none());
        assert_eq!(w.player().dread, 6 - rules().blade.freed_relief);
        assert!(!w.blade_lead().unwrap().open);
        assert!(w.guide_gone(), "he is not coming back to the bench");
    }

    // ---- what it is for ----------------------------------------------------------

    #[test]
    fn a_hand_killed_with_it_never_stands_again() {
        let mut w = far(7);
        does(&mut w, "nordic");
        let h = w.hands()[0].clone();
        let sword = w.carried_kind(ItemKind::DungeonBlade);
        let mut events = Vec::new();
        assert_eq!(
            w.blade_wounds(h.actor, sword, 1, &mut events),
            rules().blade.least_hits.0
        );
        assert!(said(&events, "will_not_close"));
        w.actors[h.actor.0 as usize].alive = false;
        let mut events = Vec::new();
        w.hand_falls(h.actor, &mut events);
        assert!(said(&events, "hand_stays"));
        assert!(!told(&events, "it will be back"));
        for _ in 0..6 {
            w.restocks += 1;
            w.hands_restock(&mut Vec::new());
        }
        assert!(!w.hands()[0].stands());
    }

    /// Blows a knight lands on the Wyrm before it is dead.
    fn blows(what: Option<&str>) -> u32 {
        let mut w = crate::depths::tests::deep_field(7);
        match what {
            Some(what) => drop(does(&mut w, what)),
            None => {
                does(&mut w, "nordic");
                let id = w.carried_kind(ItemKind::DungeonBlade).unwrap();
                w.items[id.0 as usize].kind = ItemKind::Sword;
            }
        }
        let wyrm = w
            .actors()
            .find(|(_, a)| a.kind == ActorKind::LichDragon)
            .unwrap()
            .0;
        let at = w.free_near(w.actor(wyrm).pos, 1).unwrap();
        w.actors[wyrm.0 as usize].mind.state = crate::ai::State::Hunting;
        let mut landed = 0;
        let mut last = Vec::new();
        for _ in 0..5000 {
            if !w.actor(wyrm).alive {
                break;
            }
            // Only the looter's arm is on trial here.
            let p = w.player_mut();
            p.pos = at;
            p.stamina = p.stamina_max();
            let before = w.actor(wyrm).hits_taken;
            last.clear();
            w.player_attack(wyrm, Blow::Strike, &mut last);
            landed += (w.actor(wyrm).hits_taken > before) as u32;
        }
        assert!(!w.actor(wyrm).alive, "{landed} landed, {last:?}");
        landed
    }

    #[test]
    fn the_wyrm_falls_to_it_in_a_third_of_the_blows() {
        let (sword, nordic, blood) = (blows(None), blows(Some("nordic")), blows(Some("hungry")));
        assert!(nordic * 2 <= sword, "sword {sword} nordic {nordic}");
        assert!(blood < nordic, "blood {blood} nordic {nordic}");
        assert!(blood >= 3, "still a fight: {blood}");
    }

    #[test]
    fn a_crew_that_strips_the_dead_carries_it_until_the_last_falls() {
        let mut w = camp();
        does(&mut w, "nordic");
        does(&mut w, "pieces");
        let sword = w.carried_kind(ItemKind::DungeonBlade).unwrap();
        let piece = w.carried_kind(ItemKind::BladePiece).unwrap();
        assert!(w.blade_is_taken(sword));
        assert!(!w.blade_is_taken(piece), "scrap");
        w.destroy_item(sword);
        assert!(w.blade_lead().unwrap().open);
        let at = w.player().pos;
        w.crew_gives_blade(at);
        assert!(w
            .items
            .iter()
            .any(|i| i.kind == ItemKind::DungeonBlade && i.location == ItemLocation::Ground(at)));
        w.crew_gives_blade(at);
        let all = w
            .items
            .iter()
            .filter(|i| i.kind == ItemKind::DungeonBlade && i.location == ItemLocation::Ground(at));
        assert_eq!(all.count(), 1);
    }

    #[test]
    fn a_save_keeps_the_sword_and_the_man_in_it() {
        let w = speaking();
        let dir = std::env::temp_dir().join(format!("dungeon-blade-steel-{}", std::process::id()));
        crate::save::save(&dir, &w).unwrap();
        let back = crate::save::load(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(back, w);
        assert_eq!(back.blade, w.blade);
        assert_eq!(back.blade_line(), w.blade_line());
    }
}
