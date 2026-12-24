//! For [lover]: the quest of Varashi's lover, who went into a tomb cut
//! for a married couple and hid in the wife's empty coffin.
//!
//! The tomb is made when the looter agrees to go, in the field in hand,
//! so that a camp from before the quest existed can have it too: two
//! coffins are set side by side in the furthest chamber of a sealed
//! mound nobody has entered. The bride's own grave is made the same way,
//! under another hill, when the old diggers tell of it. Both stay with
//! their field; how the quest stands travels with the camp
//! ([`crate::leads`]).
//!
//! The dead husband gets up when somebody comes near his wife's coffin,
//! and again some turns after he is struck down. He does not touch one
//! who carries her bones. Four things end it: her bones in her coffin,
//! her coffin broken while he lies in pieces, the looter lying down in
//! it, or the red thread. A looter who took the place can still be freed
//! by one of the first two.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use crate::actor::{ActorId, ActorKind};
use crate::ai::State;
use crate::entity::{ItemKind, OpenState, StructureId, StructureKind};
use crate::field::CRYPTS;
use crate::geom::{Dir8, GridPos};
use crate::hire::{Lot, Trade};
use crate::leads::{line, rules, text, Known, Place, Stage};
use crate::loot::Find;
use crate::noise::Sound;
use crate::talk::Does;
use crate::tile::Tile;
use crate::world::{Event, World};
use crate::MoundState;

/// `vergevil` in `data/leads.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VergevilRules {
    pub walks: u32,
    pub quiet: u32,
    /// Silver, counted whole.
    pub salve: u32,
    pub last_chance: u32,
    pub down: u64,
    pub break_turns: u32,
    pub lay_turns: u32,
    pub wakes_within: u32,
    pub thread_seen: u32,
    pub thread_strength: u8,
    pub awaited_dread: i32,
    pub awaited_mood: i8,
    pub step: i32,
    pub pair: u32,
}

/// One of the three coffins of the quest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Bed {
    His,
    Hers,
    /// The four planks she was really buried in.
    Planks,
}

/// What can be done at one of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BedAct {
    Open,
    LayHer,
    LieDown,
    Break,
}

impl BedAct {
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::LayHer => "Lay her bones in",
            Self::LieDown => "Lie down in",
            Self::Break => "Break up",
        }
    }
}

/// How the quest stands.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vergevil {
    pub(crate) stage: Stage,
    pub(crate) known: BTreeSet<Known>,
    /// The couple's tomb and the bride's grave.
    places: [Option<Place>; 2],
    /// Where he is on the roll of the hired.
    hand: Option<usize>,
    /// The day the stage runs out.
    until: u32,
    /// The last dawn that was counted.
    dawn: u32,
    /// He has set foot in the camp since he was found.
    home: bool,
    /// Varashi has trained the looter, or somebody before them.
    trained: bool,
    /// It ended out in the field, and the camp has yet to feast.
    feast: bool,
}

/// The couple's tomb, as it stands in this field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Couple {
    pub(crate) his: StructureId,
    pub(crate) hers: StructureId,
    groom: Option<ActorId>,
    /// The turn his bones have found each other again.
    mends: Option<u64>,
    /// The looter has been told that he is waiting.
    waits: bool,
    /// Varashi has joined the looter there.
    joined: bool,
    at_rest: bool,
}

fn say(events: &mut Vec<Event>, key: &str) {
    events.push(Event::Message(line(key).to_string()));
}

impl World {
    // ---- how it stands ---------------------------------------------------

    /// The stage as talk sees it: none while she has no reason to speak
    /// of it. She does to one she has trained or gone out with, and only
    /// on a field that has such a tomb.
    pub(crate) fn vergevil_stage(&self) -> Option<Stage> {
        let v = &self.quests.camp.vergevil;
        if v.stage != Stage::Unasked {
            return Some(v.stage);
        }
        let known = v.trained || self.guests.fighter.is_some();
        (known && self.couple_mound().is_some()).then_some(Stage::Unasked)
    }

    /// Varashi has come to know the looter.
    pub(crate) fn fighter_knows(&mut self) {
        self.quests.camp.vergevil.trained = true;
    }

    /// She is not at her post, and cannot be hired from it.
    pub(crate) fn fighter_away(&self) -> bool {
        matches!(
            self.quests.camp.vergevil.stage,
            Stage::Gone | Stage::Lost | Stage::Widowed
        )
    }

    pub(crate) fn fighter_dead(&self) -> bool {
        self.guests
            .fighter
            .is_some_and(|h| matches!(self.hire.hands[h].lot, Lot::Dead | Lot::Gone | Lot::Lost))
    }

    /// Whether a hand on the roll is him.
    pub(crate) fn is_vergevil_hand(&self, h: usize) -> bool {
        self.quests.camp.vergevil.hand == Some(h)
    }

    pub fn is_vergevil(&self, id: ActorId) -> bool {
        self.quests
            .camp
            .vergevil
            .hand
            .is_some_and(|h| self.hire.hands[h].actor == Some(id))
    }

    fn vergevil_out(&self) -> bool {
        self.quests
            .camp
            .vergevil
            .hand
            .is_some_and(|h| self.hire.hands[h].lot == Lot::Out)
    }

    pub(crate) fn vergevil_learned(&self) -> impl Iterator<Item = Known> + '_ {
        let v = &self.quests.camp.vergevil;
        let last = if !matches!(v.stage, Stage::Cursed | Stage::Gone | Stage::Yours) {
            None
        } else if self.carries_bride() {
            Some(Known::Bones)
        } else {
            [Known::Grave, Known::Name]
                .into_iter()
                .find(|k| v.known.contains(k))
        };
        last.into_iter()
    }

    /// Days left before he walks, where somebody is counting.
    pub(crate) fn vergevil_days(&self) -> Option<u32> {
        let v = &self.quests.camp.vergevil;
        matches!(v.stage, Stage::Cursed | Stage::Gone)
            .then(|| v.until.saturating_sub(self.day()).max(1))
    }

    /// The places that matter now: 0 is the tomb, 1 the grave.
    pub(crate) fn vergevil_places(&self) -> Vec<(usize, Place)> {
        let v = &self.quests.camp.vergevil;
        let tomb = matches!(
            v.stage,
            Stage::Search | Stage::Cursed | Stage::Gone | Stage::Yours
        );
        let grave = tomb && v.stage != Stage::Search && !v.known.contains(&Known::Bones);
        [tomb, grave]
            .into_iter()
            .enumerate()
            .filter(|(_, on)| *on)
            .filter_map(|(i, _)| Some((i, v.places[i]?)))
            .collect()
    }

    /// Where he sits in camp: by the hiring post, near her.
    pub fn vergevil_position(&self) -> Option<GridPos> {
        let v = &self.quests.camp.vergevil;
        if !self.at_camp()
            || !matches!(
                v.stage,
                Stage::Home
                    | Stage::Cursed
                    | Stage::Yours
                    | Stage::Cured
                    | Stage::Cold
                    | Stage::Thread
                    | Stage::Parted
                    | Stage::Taken
            )
            || self.fighter_dead()
            || v.hand
                .is_some_and(|h| !matches!(self.hire.hands[h].lot, Lot::Roll | Lot::Gone))
        {
            return None;
        }
        self.post_spot(&[2, -2, 3, -3])
    }

    // ---- the tomb and the grave -----------------------------------------

    /// Chambers under a mound, the furthest from its stair first.
    pub(crate) fn chambers_of(&self, m: usize) -> Vec<usize> {
        let mouth = self.mounds[m].0;
        let zone = self.zone_at(mouth);
        if zone == 0 {
            return Vec::new();
        }
        let mut rooms: Vec<(u32, usize)> = self
            .rooms
            .iter()
            .enumerate()
            .filter(|(_, r)| r.level as usize == CRYPTS && r.zone == zone)
            .map(|(i, r)| {
                let (x, y, w, h) = r.rect;
                let mid = GridPos::new(CRYPTS, x + w / 2, y + h / 2);
                (mid.distance(GridPos::new(CRYPTS, mouth.x, mouth.y)), i)
            })
            .collect();
        rooms.sort_by_key(|(far, i)| (std::cmp::Reverse(*far), *i));
        rooms.into_iter().map(|(_, i)| i).collect()
    }

    /// Bare floor that something heavy can stand on.
    pub(crate) fn bare_floor(&self, p: GridPos) -> bool {
        self.levels[p.level].cell(p.x, p.y).is_some_and(|c| {
            matches!(c.tile, Tile::StoneFloor { .. } | Tile::EarthFloor) && !c.has_entities()
        }) && self.actor_at(p).is_none()
            && !self.traps.iter().any(|t| t.pos == p)
    }

    /// Cells for `n` coffins in a row in a chamber, with room to walk
    /// round them. The second pass takes any that can be stood beside.
    pub(crate) fn coffin_spot(&self, room: usize, n: i32) -> Option<GridPos> {
        let (x, y, w, h) = self.rooms[room].rect;
        let ring = |at: GridPos| {
            (-1..=1)
                .flat_map(move |dy| (-1..=n).map(move |dx| (dx, dy)))
                .filter(move |(dx, dy)| *dy != 0 || *dx < 0 || *dx >= n)
                .map(move |(dx, dy)| at.offset(dx, dy))
        };
        let fits = |at: GridPos, whole: bool| {
            (0..n).all(|dx| self.bare_floor(at.offset(dx, 0)))
                && if whole {
                    ring(at).all(|p| self.bare_floor(p))
                } else {
                    // One free cell below each, which is where the
                    // looter stands and the dead climb out.
                    (0..n).all(|dx| self.bare_floor(at.offset(dx, 1)))
                }
        };
        [true, false].into_iter().find_map(|whole| {
            (y..y + h)
                .flat_map(|cy| (x..x + w).map(move |cx| GridPos::new(CRYPTS, cx, cy)))
                .find(|at| fits(*at, whole))
        })
    }

    pub(crate) fn mound_for(
        &self,
        n: i32,
        wanted: impl Fn(usize) -> Option<u32>,
    ) -> Option<(usize, usize)> {
        let trail = self.camp.trailhead;
        let mut mounds: Vec<(u32, u32, usize)> = (0..self.mounds.len())
            .filter(|m| !self.keeper_sealed(*m))
            .filter_map(|m| {
                let far = trail.map_or(0, |t| t.distance(self.mounds[m].0));
                Some((wanted(m)?, far, m))
            })
            .collect();
        mounds.sort_unstable();
        mounds.into_iter().find_map(|(_, _, m)| {
            self.chambers_of(m)
                .into_iter()
                .find(|r| self.coffin_spot(*r, n).is_some())
                .map(|r| (m, r))
        })
    }

    /// A sealed mound of the lower tiers that nobody has been in.
    fn couple_mound(&self) -> Option<(usize, usize)> {
        self.mound_for(2, |m| {
            let tier = self.mound_info.get(m).map_or(1, |i| u32::from(i.tier));
            let lair = self.mound_info.get(m).is_some_and(|i| i.lair);
            let entered = self.chambers_of(m).iter().any(|r| self.rooms[*r].entered);
            (self.mounds[m].1 == MoundState::Sealed && !lair && !entered && tier <= 2)
                .then_some(tier)
        })
    }

    /// An open one, that somebody has had the use of already.
    fn grave_mound(&self) -> Option<(usize, usize)> {
        let slot = self.here_slot();
        let couple = self.quests.camp.vergevil.places[0].filter(|p| p.slot == slot);
        let hers = self.odrun_place().filter(|p| p.slot == slot);
        self.mound_for(1, |m| {
            let taken = [couple, hers]
                .into_iter()
                .flatten()
                .any(|p| p.mound as usize == m);
            let tier = self.mound_info.get(m).map_or(1, |i| u32::from(i.tier));
            (!taken && matches!(self.mounds[m].1, MoundState::Open | MoundState::Plundered))
                .then_some(tier)
        })
    }

    fn lay_couple(&mut self) -> Option<Place> {
        let (m, room) = self.couple_mound()?;
        let at = self.coffin_spot(room, 2)?;
        let his = self.spawn_structure(StructureKind::Bridal(Bed::His), at);
        let hers = self.spawn_structure(StructureKind::Bridal(Bed::Hers), at.offset(1, 0));
        self.quests.field.couple = Some(Couple {
            his,
            hers,
            groom: None,
            mends: None,
            waits: false,
            joined: false,
            at_rest: false,
        });
        // The crew broke the seal nine days ago.
        let mouth = self.mounds[m].0;
        let stones: Vec<StructureId> = self.levels[mouth.level]
            .cell(mouth.x, mouth.y)
            .map(|c| c.structures.clone())
            .unwrap_or_default();
        for s in stones {
            if self.structure(s).kind == StructureKind::Capstone {
                self.structures[s.0 as usize].state = OpenState::Open;
                self.structures[s.0 as usize].gone = true;
            }
        }
        Some(Place {
            slot: self.here_slot(),
            mound: m as u16,
        })
    }

    fn lay_grave(&mut self) -> Option<Place> {
        let (m, room) = self.grave_mound()?;
        let at = self.coffin_spot(room, 1)?;
        self.quests.field.grave =
            Some(self.spawn_structure(StructureKind::Bridal(Bed::Planks), at));
        Some(Place {
            slot: self.here_slot(),
            mound: m as u16,
        })
    }

    // ---- what is said and done in camp ----------------------------------

    /// What a deed of talk costs, in tenths of silver.
    pub(crate) fn deed_price(&self, does: Does) -> Option<u32> {
        let r = &rules().vergevil;
        match does {
            Does::Salve => Some(r.salve * 10),
            Does::Pair => Some(self.fighter_wage() * r.pair / 100),
            _ => self
                .village_price(does)
                .or_else(|| self.odrun_price(does))
                .or_else(|| self.below_price(does)),
        }
    }

    /// Why a deed cannot be done now.
    pub(crate) fn deed_refusal(&self, does: Does) -> Option<String> {
        let t = text();
        if self
            .deed_price(does)
            .is_some_and(|price| price > self.funds())
        {
            return Some(t.cannot_pay.clone());
        }
        match does {
            Does::Take | Does::TeachPour => self.leads_full().then(|| t.full.clone()),
            Does::SetOut | Does::Pair => self.contract_refusal(Trade::ManAtArms, false),
            Does::HearGrave => self.grave_mound().is_none().then(|| t.no_grave.clone()),
            _ => self
                .blade_refusal(does)
                .or_else(|| self.odrun_refusal(does))
                .or_else(|| self.jobs_refusal(does)),
        }
    }

    /// Does what a node of talk promises. True when the speaker is no
    /// longer where they were spoken to.
    pub(crate) fn do_deed(&mut self, does: Does, events: &mut Vec<Event>) -> bool {
        let r = &rules().vergevil;
        let day = self.day();
        match does {
            Does::Take => {
                if let Some(place) = self.lay_couple() {
                    let v = &mut self.quests.camp.vergevil;
                    v.places[0] = Some(place);
                    v.stage = Stage::Search;
                }
            }
            Does::SetOut => {
                if self.hire_fighter(0, events) {
                    say(events, "joined");
                    return true;
                }
                events.push(Event::Message(text().no_room.clone()));
            }
            Does::Pair => {
                let price = self.deed_price(does).unwrap_or(0);
                let room = self.hire_fighter(price, events);
                if room && self.vergevil_sets_out(false, events) {
                    say(events, "joined_both");
                } else if !room {
                    events.push(Event::Message(text().no_room.clone()));
                }
                return room;
            }
            Does::HearName => {
                self.quests.camp.vergevil.known.insert(Known::Name);
            }
            Does::HearGrave => {
                if let Some(place) = self.lay_grave() {
                    let v = &mut self.quests.camp.vergevil;
                    v.places[1] = Some(place);
                    v.known.insert(Known::Grave);
                }
            }
            Does::Salve => {
                if self.pay(r.salve * 10, events) {
                    events.push(Event::Paid);
                    let v = &mut self.quests.camp.vergevil;
                    v.known.insert(Known::Salve);
                    v.until += r.quiet;
                    say(events, "salved");
                }
            }
            Does::Thread => {
                let v = &mut self.quests.camp.vergevil;
                v.stage = Stage::Thread;
                v.until = day + r.thread_seen;
                self.story.strength = (self.story.strength + r.thread_strength).min(6);
            }
            Does::Lesson => {
                self.quests.camp.vergevil.known.insert(Known::Step);
                events.push(Event::Advanced);
            }
            Does::TeachPour
            | Does::GiveElf
            | Does::GiveFalse
            | Does::FalseCaught
            | Does::SellHer
            | Does::Search
            | Does::SearchFails
            | Does::LearnSpells => self.elven_deed(does, events),
            Does::ReadPiece
            | Does::TakeHild
            | Does::ImbueBlood
            | Does::ImbueElf
            | Does::ListenThrough
            | Does::FreeHim => return self.blade_deed(does, events),
            Does::SellPaper
            | Does::Face
            | Does::TakeSilver
            | Does::GiveHer
            | Does::StandWithHer
            | Does::Refuse
            | Does::LetBy
            | Does::BarTheWay => return self.gate_deed(does, events),
            Does::Right
            | Does::Wrong
            | Does::Tell
            | Does::TellNails
            | Does::Stump
            | Does::Begin
            | Does::Steady => return self.deep_deed(does, events),
            Does::OdrunAsk | Does::OdrunHill | Does::OdrunHillPaid | Does::OdrunRaise => {
                self.odrun_deed(does, events)
            }
            Does::WeightCheap | Does::WeightFair => {
                self.village_deed(does, events);
                return false;
            }
            _ => {
                return match self.jobs_deed(does, events) {
                    Some(away) => away,
                    None => self.below_deed(does, events),
                }
            }
        }
        false
    }

    /// He falls in beside the looter: out of the coffin, hurt and with
    /// nothing in his hands, or well and armed.
    fn vergevil_sets_out(&mut self, rescued: bool, events: &mut Vec<Event>) -> bool {
        let h = match self.quests.camp.vergevil.hand {
            Some(h) => h,
            None => {
                let name = crate::text::text().term("lover").to_string();
                let h = self.new_hand(name, Trade::ManAtArms, 0);
                self.quests.camp.vergevil.hand = Some(h);
                h
            }
        };
        if !self.muster_hand(h) {
            return false;
        }
        self.start_contract(h, 0, events);
        self.hire.hands[h].stray = rescued;
        if let Some(id) = self.hire.hands[h].actor.filter(|_| rescued) {
            self.actors[id.0 as usize].hits_taken = 1;
        }
        true
    }

    /// The rite that cuts such threads, worked anywhere: it holds as
    /// long as the witch's salve does.
    pub(crate) fn sever_vergevil(&mut self, events: &mut Vec<Event>) {
        let v = &mut self.quests.camp.vergevil;
        if v.stage == Stage::Cursed && v.known.insert(Known::Severed) {
            v.until += rules().vergevil.quiet;
            say(events, "severed");
        }
    }

    // ---- at the coffins --------------------------------------------------

    pub(crate) fn carries_bride(&self) -> bool {
        self.quests.camp.vergevil.stage != Stage::Unasked
            && self.carried_count(ItemKind::BrideBones) > 0
    }

    pub(crate) fn bed_acts(&self, s: StructureId) -> Vec<BedAct> {
        let st = self.structure(s);
        let StructureKind::Bridal(bed) = st.kind else {
            return Vec::new();
        };
        let stage = self.quests.camp.vergevil.stage;
        let closed = st.state == OpenState::Closed;
        let settled = self.quests.field.couple.as_ref().is_some_and(|c| c.at_rest);
        let mut acts = Vec::new();
        match bed {
            Bed::His => {}
            Bed::Planks if closed => acts.push(BedAct::Open),
            Bed::Planks => {}
            Bed::Hers if settled || st.broken => {}
            Bed::Hers => {
                if closed {
                    acts.push(BedAct::Open);
                }
                if matches!(stage, Stage::Cursed | Stage::Gone | Stage::Yours) {
                    if self.carries_bride() {
                        acts.push(BedAct::LayHer);
                    }
                    acts.push(BedAct::Break);
                    if stage != Stage::Yours {
                        acts.push(BedAct::LieDown);
                    }
                }
            }
        }
        acts
    }

    /// What is seen of a coffin of the quest.
    pub(crate) fn bed_note(&self, s: StructureId) -> Option<&'static str> {
        let st = self.structure(s);
        let StructureKind::Bridal(bed) = st.kind else {
            return None;
        };
        let open = st.state == OpenState::Open;
        let settled = self.quests.field.couple.as_ref().is_some_and(|c| c.at_rest);
        Some(line(match bed {
            Bed::His => "his_lid",
            Bed::Hers if st.broken => "her_broken",
            Bed::Hers if settled => "her_laid",
            Bed::Hers if open => "her_open",
            Bed::Hers => "her_lid",
            Bed::Planks if open => "grave_open",
            Bed::Planks => "grave_lid",
        }))
    }

    pub(crate) fn work_bed(&mut self, s: StructureId, act: BedAct, events: &mut Vec<Event>) -> u32 {
        if !self.bed_acts(s).contains(&act) {
            events.push(Event::Blocked);
            return 0;
        }
        let r = &rules().vergevil;
        let planks = self.structure(s).kind == StructureKind::Bridal(Bed::Planks);
        match act {
            BedAct::Open if planks => {
                self.structures[s.0 as usize].state = OpenState::Open;
                self.creak(s, Sound::CrowbarPry, events);
                self.quests.camp.vergevil.known.insert(Known::Bones);
                say(events, "bones");
                self.hand(Find::plain(ItemKind::BrideBones), events);
                r.break_turns * 100
            }
            BedAct::Open => self.open_hers(s, events),
            BedAct::LayHer => {
                let bones = self
                    .carried_items()
                    .into_iter()
                    .find(|i| self.item(*i).kind == ItemKind::BrideBones);
                if let Some(bones) = bones {
                    self.destroy_item(bones);
                }
                self.structures[s.0 as usize].state = OpenState::Closed;
                say(events, "laid");
                self.creak(s, Sound::StoneLid, events);
                self.end_claim(Stage::Cured, events);
                r.lay_turns * 100
            }
            BedAct::Break => {
                let tool = [
                    ItemKind::Pickaxe,
                    ItemKind::Crowbar,
                    ItemKind::TwoHandedMace,
                    ItemKind::Mace,
                ]
                .into_iter()
                .any(|k| self.best_tool(k).is_some());
                if !tool {
                    say(events, "no_tool");
                    return 0;
                }
                if !self.groom_in_pieces() {
                    self.groom_rises(events);
                    say(events, "wont_break");
                    return 100;
                }
                let bed = &mut self.structures[s.0 as usize];
                bed.state = OpenState::Open;
                bed.broken = true;
                self.creak(s, Sound::PickStrike, events);
                say(events, "broken");
                self.end_claim(Stage::Cold, events);
                r.break_turns * 100
            }
            BedAct::LieDown => {
                self.structures[s.0 as usize].state = OpenState::Open;
                say(events, "lay_down");
                self.end_claim(Stage::Yours, events);
                r.lay_turns * 100
            }
        }
    }

    fn creak(&mut self, s: StructureId, sound: Sound, events: &mut Vec<Event>) {
        let at = self.structure(s).pos;
        let loud = if sound == Sound::PickStrike {
            crate::task::din::PICKAXE
        } else {
            crate::task::din::CROWBAR
        };
        self.make_noise(at, loud, sound, ActorId::PLAYER, false, events);
    }

    fn open_hers(&mut self, s: StructureId, events: &mut Vec<Event>) -> u32 {
        match self.quests.camp.vergevil.stage {
            Stage::Gone => {
                say(events, "wont_open");
                return 100;
            }
            Stage::Search => {
                if !self.vergevil_sets_out(true, events) {
                    events.push(Event::Message(text().no_room.clone()));
                    return 0;
                }
                self.quests.camp.vergevil.stage = Stage::Found;
                self.structures[s.0 as usize].state = OpenState::Open;
                self.creak(s, Sound::StoneLid, events);
                say(events, "found");
                self.groom_rises(events);
            }
            _ => {
                self.structures[s.0 as usize].state = OpenState::Open;
                self.creak(s, Sound::StoneLid, events);
                say(events, "her_open");
            }
        }
        200
    }

    /// The dead man's claim is settled, or passes to the looter.
    fn end_claim(&mut self, stage: Stage, events: &mut Vec<Event>) {
        let was = self.quests.camp.vergevil.stage;
        if was == Stage::Gone {
            say(events, "wakes");
            if !self.vergevil_sets_out(true, events) {
                events.push(Event::Message(text().no_room.clone()));
            }
        } else if was == Stage::Yours {
            say(events, "released");
        } else {
            say(events, "free");
        }
        let day = self.day();
        let v = &mut self.quests.camp.vergevil;
        v.stage = stage;
        v.dawn = day;
        v.feast = stage != Stage::Yours;
        v.home = was != Stage::Gone;
        self.groom_lies_down();
        if stage != Stage::Yours {
            if let Some(c) = &mut self.quests.field.couple {
                c.at_rest = true;
            }
        }
    }

    // ---- the husband -----------------------------------------------------

    fn groom_up(&self) -> Option<ActorId> {
        let id = self.quests.field.couple.as_ref()?.groom?;
        self.actor(id).alive.then_some(id)
    }

    fn groom_in_pieces(&self) -> bool {
        self.quests
            .field
            .couple
            .as_ref()
            .is_some_and(|c| c.mends.is_some())
    }

    fn groom_lies_down(&mut self) {
        if let Some(id) = self.groom_up() {
            self.actors[id.0 as usize].alive = false;
        }
        if let Some(c) = &mut self.quests.field.couple {
            c.mends = None;
            self.structures[c.his.0 as usize].state = OpenState::Closed;
        }
    }

    /// He gets up, beside his own coffin or where he fell.
    fn groom_rises(&mut self, events: &mut Vec<Event>) {
        let Some(c) = self.quests.field.couple.clone() else {
            return;
        };
        if c.at_rest || self.groom_up().is_some() {
            return;
        }
        let mended = c.mends.is_some();
        let from = match c.groom.filter(|_| mended) {
            Some(id) => self.actor(id).pos,
            None => self.structure(c.his).pos,
        };
        let free = |w: &World, p: GridPos| w.is_passable(p) && w.actor_at(p).is_none();
        let Some(at) = Some(from)
            .filter(|p| mended && free(self, *p))
            .or_else(|| {
                Dir8::ALL.into_iter().find_map(|d| {
                    let (dx, dy) = d.delta();
                    Some(from.offset(dx, dy)).filter(|p| free(self, *p))
                })
            })
            .or_else(|| self.free_near(from, 3))
        else {
            return;
        };
        let id = match c.groom {
            Some(id) => id,
            None => {
                let Some(id) = self.spawn_actor(ActorKind::WaitingHusband, at) else {
                    return;
                };
                id
            }
        };
        let now = self.time;
        let player = self.player().pos;
        let actor = &mut self.actors[id.0 as usize];
        actor.alive = true;
        actor.pos = at;
        actor.hits_taken = 0;
        actor.revealed = true;
        actor.next_time = now + crate::schedule::TURN;
        actor.mind.state = State::Hunting;
        actor.mind.home = at;
        actor.mind.last_known = Some(player);
        actor.mind.seen_at = now;
        let c = self.quests.field.couple.as_mut().expect("a tomb");
        c.groom = Some(id);
        c.mends = None;
        self.structures[c.his.0 as usize].state = OpenState::Open;
        say(events, if mended { "groom_again" } else { "groom_rises" });
        self.make_noise(at, 0, Sound::StoneLid, id, false, events);
        self.stop_travel(events);
    }

    /// Struck down, he lies in pieces for a while. True if it was he.
    pub(crate) fn groom_falls(&mut self, id: ActorId) -> bool {
        let turn = self.turn();
        let Some(c) = &mut self.quests.field.couple else {
            return false;
        };
        if c.groom != Some(id) {
            return false;
        }
        c.mends = Some(turn + rules().vergevil.down);
        true
    }

    /// He stands still before one who carries his wife.
    pub(crate) fn groom_turn(&mut self, id: ActorId) -> Option<u32> {
        (self.actor(id).kind == ActorKind::WaitingHusband && self.carries_bride()).then_some(100)
    }

    /// He took this one for his wife once, and does not strike at him.
    pub(crate) fn groom_spares(&self, id: ActorId, h: usize) -> bool {
        self.actor(id).kind == ActorKind::WaitingHusband && self.is_vergevil_hand(h)
    }

    /// The turns of the tomb: who hears whom.
    fn tomb_settle(&mut self, events: &mut Vec<Event>) {
        let Some(c) = self.quests.field.couple.clone() else {
            return;
        };
        if c.at_rest {
            return;
        }
        let stage = self.quests.camp.vergevil.stage;
        let here = self.player().pos;
        let bed = self.structure(c.hers).pos;
        // Left alone, he goes back to bed.
        if here.level != bed.level {
            self.groom_lies_down();
            if let Some(c) = &mut self.quests.field.couple {
                c.waits = false;
            }
            self.structures[c.his.0 as usize].state = OpenState::Closed;
            return;
        }
        if c.mends.is_some_and(|t| t <= self.turn()) {
            self.groom_rises(events);
            return;
        }
        let near = here.distance(bed) <= rules().vergevil.wakes_within
            && (self.is_visible(bed) || self.is_visible(self.structure(c.his).pos));
        if !near {
            return;
        }
        if stage == Stage::Gone && !c.joined && !self.fighter_dead() {
            self.fighter_joins(events);
        }
        if !matches!(stage, Stage::Found | Stage::Cursed | Stage::Gone)
            || self.groom_up().is_some()
            || c.mends.is_some()
        {
            return;
        }
        if !self.carries_bride() {
            self.groom_rises(events);
        } else if !c.waits {
            self.quests.field.couple.as_mut().expect("a tomb").waits = true;
            say(events, "groom_stays");
        }
    }

    /// Varashi is there before the looter.
    fn fighter_joins(&mut self, events: &mut Vec<Event>) {
        if self.hire_fighter(0, events) {
            self.quests.field.couple.as_mut().expect("a tomb").joined = true;
            say(events, "she_waits");
        }
    }

    // ---- days ------------------------------------------------------------

    /// Everything that follows by itself, once an action is over.
    pub(crate) fn vergevil_settle(&mut self, events: &mut Vec<Event>) {
        if self.quests.camp.vergevil.stage == Stage::Unasked || self.over.is_some() {
            return;
        }
        self.lid_shuts();
        self.tomb_settle(events);
        self.vergevil_lives(events);
        self.awaited_dawns(events);
        if self.at_camp() {
            self.vergevil_in_camp(events);
        }
    }

    /// He has gone back to lie in her place, with the lid drawn over.
    fn lid_shuts(&mut self) {
        if self.quests.camp.vergevil.stage != Stage::Gone {
            return;
        }
        if let Some(c) = &self.quests.field.couple {
            let bed = &mut self.structures[c.hers.0 as usize];
            if !bed.broken {
                bed.state = OpenState::Closed;
            }
        }
    }

    /// Whether he came through it.
    fn vergevil_lives(&mut self, events: &mut Vec<Event>) {
        let v = &self.quests.camp.vergevil;
        let dead = v
            .hand
            .is_some_and(|h| matches!(self.hire.hands[h].lot, Lot::Dead | Lot::Lost));
        if !dead || matches!(v.stage, Stage::Died | Stage::Fell | Stage::Widowed) {
            return;
        }
        // The camp hears of it when somebody comes home to tell it.
        if !self.at_camp() {
            return;
        }
        let home = v.home;
        self.quests.camp.vergevil.stage = if home { Stage::Fell } else { Stage::Died };
        self.quests.camp.vergevil.feast = false;
        if !self.fighter_dead() {
            say(events, if home { "fell" } else { "died" });
        }
    }

    /// Dawns for one who lay down in the coffin.
    fn awaited_dawns(&mut self, events: &mut Vec<Event>) {
        let day = self.day();
        let v = &mut self.quests.camp.vergevil;
        if v.stage != Stage::Yours || day <= v.dawn {
            return;
        }
        v.dawn = day;
        let r = &rules().vergevil;
        say(events, "awaited");
        self.add_dread(r.awaited_dread, events);
        self.change_mood(-r.awaited_mood);
    }

    fn vergevil_in_camp(&mut self, events: &mut Vec<Event>) {
        let r = &rules().vergevil;
        let day = self.day();
        // Out of the tomb with nothing settled, she turns back to it.
        if let Some(c) = &mut self.quests.field.couple {
            c.joined = false;
        }
        if self.vergevil_out() {
            return;
        }
        let stage = self.quests.camp.vergevil.stage;
        let v = &mut self.quests.camp.vergevil;
        match stage {
            Stage::Found => {
                v.stage = Stage::Home;
                v.home = true;
                v.until = day + 1;
                if !self.fighter_dead() {
                    say(events, "came_home");
                }
            }
            Stage::Home if day >= v.until => {
                v.stage = Stage::Cursed;
                v.until = day + r.walks;
                if !self.fighter_dead() {
                    say(events, "turns_cold");
                }
            }
            Stage::Cursed if day >= v.until => {
                v.stage = Stage::Gone;
                v.until = day + r.last_chance;
                say(events, "walks");
            }
            Stage::Gone if day >= v.until => {
                v.stage = Stage::Lost;
                self.fighter_is_gone();
                say(events, "lost");
            }
            Stage::Thread if day >= v.until => {
                v.stage = Stage::Parted;
                say(events, "parted");
            }
            Stage::Cured | Stage::Cold if v.feast => {
                v.feast = false;
                v.home = true;
                self.camp.feast = true;
                self.change_mood(2);
                if !self.fighter_dead() {
                    say(events, "feast");
                }
            }
            _ => {}
        }
        // Nobody walks for one who has nobody left to walk away from.
        if self.fighter_dead()
            && matches!(
                self.quests.camp.vergevil.stage,
                Stage::Home | Stage::Cursed | Stage::Gone
            )
        {
            self.quests.camp.vergevil.stage = Stage::Widowed;
            say(events, "widowed");
        }
    }

    /// Varashi will not be back.
    fn fighter_is_gone(&mut self) {
        let h = match self.guests.fighter {
            Some(h) => h,
            None => {
                let name = crate::text::text().term("fighter").to_string();
                let h = self.new_hand(name, Trade::ManAtArms, 0);
                self.guests.fighter = Some(h);
                h
            }
        };
        self.hire.hands[h].lot = Lot::Gone;
    }

    // ---- one looter after another ---------------------------------------

    /// The looter is down and the hands are scattered. These two make
    /// their own way: she home, and he back into the coffin if that is
    /// where he came from.
    pub(crate) fn couple_scatters(&mut self, out: &[usize]) {
        if let Some(h) = self.guests.fighter.filter(|h| out.contains(h)) {
            self.hire.hands[h].lot = Lot::Roll;
        }
        let v = &self.quests.camp.vergevil;
        let Some(h) = v.hand.filter(|h| out.contains(h)) else {
            return;
        };
        self.hire.hands[h].lot = Lot::Roll;
        if v.stage == Stage::Found {
            self.quests.camp.vergevil.stage = Stage::Search;
            if let Some(c) = &self.quests.field.couple {
                self.structures[c.hers.0 as usize].state = OpenState::Closed;
            }
        }
    }

    pub(crate) fn vergevil_passes_on(&mut self) {
        let v = &mut self.quests.camp.vergevil;
        v.known.remove(&Known::Step);
        if v.stage == Stage::Yours {
            v.stage = Stage::Taken;
            if let Some(c) = &mut self.quests.field.couple {
                c.at_rest = true;
            }
        }
    }

    pub(crate) fn knows_the_step(&self) -> bool {
        self.quests.camp.vergevil.known.contains(&Known::Step)
    }

    /// The step, for one who learned it and has steel in hand.
    pub(crate) fn step_bonus(&self) -> i32 {
        if self.knows_the_step() && self.wielded().0.is_some() {
            rules().vergevil.step
        } else {
            0
        }
    }

    /// For the scripted runs: sets the looter down where the quest wants
    /// them, or moves a part of it on. "ready" (known to [fighter], and
    /// beside her), "him", "mound" (its mouth on the moor), "tomb" (below the wife's coffin, with a torch
    /// and a pick), "grave", "down" (the husband struck to pieces),
    /// "home" and "night".
    #[doc(hidden)]
    pub fn qa_vergevil(&mut self, what: &str) -> Option<Vec<Event>> {
        let mut events = Vec::new();
        let field = self.quests.field.clone();
        let bed = match what {
            "tomb" => field.couple.map(|c| c.hers),
            "grave" => field.grave,
            _ => None,
        };
        let to = match what {
            "ready" => {
                self.fighter_knows();
                self.fighter_position()
            }
            "him" => self.vergevil_position(),
            "mound" => self.lead_pins().first().map(|p| p.at),
            _ => bed.map(|b| self.structure(b).pos),
        };
        match (what, to) {
            ("ready" | "him" | "mound" | "tomb" | "grave", Some(to)) => {
                let her = self.fighter_position();
                let free = |p: &GridPos| {
                    self.is_passable(*p)
                        && self.actor_at(*p).is_none()
                        && (what != "him" || her.is_none_or(|h| h.distance(*p) > 1))
                };
                let at = [(0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (-1, 1)]
                    .into_iter()
                    .map(|(x, y)| to.offset(x, y))
                    .find(free)?;
                self.player_mut().pos = at;
                if bed.is_some() {
                    self.hand(Find::plain(ItemKind::Pickaxe), &mut events);
                    let off = crate::ItemLocation::Equipped(crate::entity::EquipSlot::OffHand);
                    let held = self
                        .items
                        .iter()
                        .position(|i| i.kind == ItemKind::Torch && i.location == off);
                    let torch = held
                        .or_else(|| self.spawn_item(ItemKind::Torch, off).map(|t| t.0 as usize));
                    if let Some(t) = torch {
                        self.items[t].lit = true;
                    }
                }
            }
            ("down", _) => self.hurt_creature(self.groom_up()?, 99, &mut events),
            ("home", _) => {
                let at = self.camp.trailhead?;
                self.player_mut().pos = at;
                self.refresh_sight();
                self.travel(&mut events);
            }
            ("night", _) => {
                self.skip(
                    crate::light::DAY_TURNS + crate::light::NIGHT_TURNS,
                    &mut events,
                );
            }
            _ => return None,
        }
        self.refresh_sight();
        self.vergevil_settle(&mut events);
        Some(events)
    }

    /// Where the quest stands, for the scripted runs.
    #[doc(hidden)]
    pub fn vergevil_line(&self) -> String {
        let v = &self.quests.camp.vergevil;
        format!(
            "stage {:?} known {:?} groom {} pins {} bones {} hands {}",
            v.stage,
            v.known,
            self.groom_up().is_some(),
            self.lead_pins().len(),
            self.carries_bride(),
            self.hands_out().len(),
        )
    }

    /// For [`World::qa_statuses`]: the place taken and the step learned,
    /// or neither.
    pub(crate) fn qa_awaited(&mut self, on: bool) {
        let v = &mut self.quests.camp.vergevil;
        if on {
            v.stage = Stage::Yours;
            v.known.insert(Known::Step);
        } else if v.stage == Stage::Yours {
            *v = Vergevil::default();
        }
    }

    /// The looter lay down in the coffin, and is expected back.
    pub fn is_awaited(&self) -> bool {
        self.quests.camp.vergevil.stage == Stage::Yours
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialogue::{Next, Topic};
    use crate::talk::{Key, Who};
    use crate::{Action, Background, Interaction, InteractionTarget, ItemLocation, Skill};

    /// A looter in camp who has trained with Varashi and stands by her.
    fn camp() -> World {
        let b = Background::Knight;
        let mut w = World::new_region_game(11, "Ansa", b.character(), Some(b), &mut |_| {});
        w.no_wandering = true;
        w.start_at_camp(400);
        w.answer_guide(crate::tutorial::Choice::Refuse, &mut Vec::new());
        w.fighter_knows();
        by_post(&mut w);
        w
    }

    /// Beside both of them, if they are there.
    fn by_post(w: &mut World) {
        let p = w
            .fighter_position()
            .or_else(|| w.vergevil_position())
            .expect("somebody at the post");
        w.player_mut().pos = p.offset(1, 1);
        w.refresh_sight();
    }

    fn say_it(w: &mut World, id: &str) -> Vec<Event> {
        w.perform(Action::Say(Key::of(id)))
    }

    fn said(events: &[Event], key: &str) -> bool {
        events.contains(&Event::Message(line(key).to_string()))
    }

    fn offered(w: &World, topic: &Topic, id: &str) -> bool {
        let n = crate::talk::node(Key::of(id)).unwrap();
        w.dialogue(topic).is_some_and(|d| {
            d.replies.iter().any(|r| match r.next {
                Next::Act(Action::Say(k)) | Next::Page(Topic::Talk(k)) => k == Key::of(id),
                _ => r.words == n.ask,
            })
        })
    }

    fn stage(w: &World) -> Stage {
        w.quests.camp.vergevil.stage
    }

    fn couple(w: &World) -> Couple {
        w.quests.field.couple.clone().expect("a tomb")
    }

    /// Stands the looter below the wife's coffin with a light.
    fn at_tomb(w: &mut World) -> Vec<Event> {
        let hers = w.structure(couple(w).hers).pos;
        w.player_mut().pos = hers.offset(0, 1);
        w.refresh_sight();
        w.settle_for_test()
    }

    fn home(w: &mut World) -> Vec<Event> {
        w.player_mut().pos = w.camp.trailhead.unwrap();
        // Whatever else woke in the tomb is left behind in it.
        w.fight_on = false;
        w.refresh_sight();
        let mut events = Vec::new();
        w.travel(&mut events);
        w.vergevil_settle(&mut events);
        events
    }

    fn sleep(w: &mut World, days: u32) -> Vec<Event> {
        let mut events = Vec::new();
        for _ in 0..days {
            w.skip(
                crate::light::DAY_TURNS + crate::light::NIGHT_TURNS,
                &mut events,
            );
            w.vergevil_settle(&mut events);
        }
        events
    }

    /// The clock alone moves on.
    fn later(w: &mut World, turns: u64) {
        w.time += turns * crate::schedule::TURN;
        let now = w.time;
        for a in &mut w.actors {
            a.next_time = a.next_time.max(now);
        }
    }

    fn act(w: &mut World, act: BedAct) -> Vec<Event> {
        let hers = couple(w).hers;
        w.perform(Action::Interact(
            InteractionTarget::Structure(hers),
            Interaction::Bed(act),
        ))
    }

    impl World {
        fn settle_for_test(&mut self) -> Vec<Event> {
            let mut events = Vec::new();
            self.vergevil_settle(&mut events);
            events
        }
    }

    /// Promised, found, and home, on the day he turns cold.
    fn cursed() -> World {
        let mut w = camp();
        say_it(&mut w, "hills_take");
        at_tomb(&mut w);
        act(&mut w, BedAct::Open);
        home(&mut w);
        sleep(&mut w, 1);
        assert_eq!(stage(&w), Stage::Cursed);
        w
    }

    fn give_light(w: &mut World) {
        let torch = w
            .spawn_item(
                ItemKind::Torch,
                ItemLocation::Equipped(crate::entity::EquipSlot::OffHand),
            )
            .or_else(|| w.carried_items().first().copied());
        if let Some(t) = torch {
            w.items[t.0 as usize].lit = true;
        }
    }

    fn take_bones(w: &mut World) {
        let here = w.player().pos;
        w.quests.camp.vergevil.known.insert(Known::Bones);
        w.hand(Find::plain(ItemKind::BrideBones), &mut Vec::new());
        assert_eq!(w.player().pos, here);
        assert!(w.carries_bride());
    }

    #[test]
    fn she_asks_only_one_she_knows_and_the_tomb_is_sound() {
        let mut w = camp();
        w.quests.camp.vergevil.trained = false;
        assert!(!offered(&w, &Topic::Fighter, "hills"));
        assert!(w.leads().is_empty());
        w.fighter_knows();
        assert!(offered(&w, &Topic::Fighter, "hills"));
        // The offer is a page like any other until it is taken.
        assert!(w.quests.field.couple.is_none());
        say_it(&mut w, "hills_take");
        assert_eq!(stage(&w), Stage::Search);
        let c = couple(&w);
        let (his, hers) = (w.structure(c.his).pos, w.structure(c.hers).pos);
        assert_eq!(his.offset(1, 0), hers);
        let place = w.quests.camp.vergevil.places[0].unwrap();
        let mouth = w.mounds[place.mound as usize].0;
        assert_eq!(w.zone_at(mouth), w.zone_at(his));
        assert!(w.is_passable(mouth), "the crew broke the seal");
        assert_eq!(w.lead_pins().len(), 1);
        assert_eq!(w.lead_pins()[0].at, mouth);
        let leads = w.leads();
        assert!(leads[0].open && leads[0].clues.len() == 2, "{leads:?}");
    }

    #[test]
    fn she_comes_for_nothing_and_he_walks_home_behind_the_looter() {
        let mut w = camp();
        say_it(&mut w, "hills_take");
        let funds = w.funds();
        let events = say_it(&mut w, "set_out");
        assert!(said(&events, "joined"));
        let f = w.guests.fighter.unwrap();
        assert_eq!((w.hire.hands[f].lot, w.hand_share(f)), (Lot::Out, 0));
        assert_eq!(w.funds(), funds);

        at_tomb(&mut w);
        assert!(w.groom_up().is_none(), "nobody has touched a lid yet");
        let events = act(&mut w, BedAct::Open);
        assert!(said(&events, "found") && said(&events, "groom_rises"));
        assert_eq!(stage(&w), Stage::Found);
        let id = w.groom_up().unwrap();
        assert!(w.actor(id).pos.level == w.player().pos.level);
        let h = w.quests.camp.vergevil.hand.unwrap();
        assert!(w.is_vergevil(w.hire.hands[h].actor.unwrap()));
        assert!(w.groom_spares(id, h) && !w.groom_spares(id, f));

        let events = home(&mut w);
        assert!(said(&events, "came_home"));
        assert_eq!(stage(&w), Stage::Home);
        assert!(w.groom_up().is_none(), "he goes back to bed");
        assert_eq!(w.hire.owed, 0);
        assert_eq!(w.funds(), funds, "she takes nothing");
        by_post(&mut w);
        assert!(w.vergevil_position().is_some());
        let events = sleep(&mut w, 1);
        assert!(said(&events, "turns_cold"));
    }

    #[test]
    fn he_puts_himself_together_until_her_coffin_is_broken() {
        let mut w = cursed();
        give_light(&mut w);
        let events = at_tomb(&mut w);
        assert!(said(&events, "groom_rises"));
        w.hand(Find::plain(ItemKind::Pickaxe), &mut Vec::new());
        let events = act(&mut w, BedAct::Break);
        assert!(said(&events, "wont_break"));
        let id = w.groom_up().unwrap();
        w.hurt_creature(id, 99, &mut Vec::new());
        assert!(w.groom_up().is_none() && w.groom_in_pieces());
        let down = rules().vergevil.down;
        later(&mut w, down);
        assert!(said(&w.settle_for_test(), "groom_again"));
        assert_eq!(w.groom_up(), Some(id), "the same man");
        w.hurt_creature(id, 99, &mut Vec::new());
        let events = act(&mut w, BedAct::Break);
        assert!(said(&events, "broken") && said(&events, "free"));
        assert_eq!(stage(&w), Stage::Cold);
        later(&mut w, 2 * down);
        assert!(w.settle_for_test().is_empty() && w.groom_up().is_none());
        let events = home(&mut w);
        assert!(said(&events, "feast") && w.camp.feast);
        assert!(!w.leads()[0].open);
    }

    #[test]
    fn the_name_leads_to_the_grave_and_her_bones_end_it() {
        let mut w = cursed();
        by_post(&mut w);
        w.player_mut().pos = w.vergevil_position().unwrap().offset(0, 1);
        w.refresh_sight();
        assert!(!offered(&w, &Topic::Lover, "grave"));
        say_it(&mut w, "him_name");
        assert!(w.quests.camp.vergevil.known.contains(&Known::Name));
        assert!(!offered(&w, &Topic::Lover, "him_name"), "said once");
        w.do_deed(Does::HearGrave, &mut Vec::new());
        assert_eq!(w.lead_pins().len(), 2);
        let grave = w.quests.field.grave.unwrap();
        w.player_mut().pos = w.structure(grave).pos.offset(0, 1);
        w.refresh_sight();
        let events = w.perform(Action::Interact(
            InteractionTarget::Structure(grave),
            Interaction::Bed(BedAct::Open),
        ));
        assert!(said(&events, "bones") && w.carries_bride());
        assert_eq!(w.lead_pins().len(), 1);
        // He waits for one who carries her.
        give_light(&mut w);
        let events = at_tomb(&mut w);
        assert!(said(&events, "groom_stays") && w.groom_up().is_none());
        assert!(!said(&w.settle_for_test(), "groom_stays"), "told once");
        let events = act(&mut w, BedAct::LayHer);
        assert!(said(&events, "laid"));
        assert!(!w.carries_bride());
        assert_eq!(stage(&w), Stage::Cured);
        assert!(w.bed_acts(couple(&w).hers).is_empty());
    }

    #[test]
    fn the_place_taken_is_felt_each_dawn_and_can_be_given_back() {
        let mut w = cursed();
        at_tomb(&mut w);
        act(&mut w, BedAct::LieDown);
        assert!(w.is_awaited() && w.groom_up().is_none());
        home(&mut w);
        let (dread, mood) = (w.player().dread, w.mood());
        let mut events = Vec::new();
        later(&mut w, crate::light::DAY_TURNS + crate::light::NIGHT_TURNS);
        w.vergevil_settle(&mut events);
        assert!(said(&events, "awaited"));
        assert!(w.player().dread > dread && w.mood() < mood);
        assert!(!said(&w.settle_for_test(), "awaited"), "once a dawn");
        take_bones(&mut w);
        at_tomb(&mut w);
        let events = act(&mut w, BedAct::LayHer);
        assert!(said(&events, "released"));
        assert!(!w.is_awaited());
    }

    #[test]
    fn left_too_long_he_walks_and_can_still_be_fetched_once() {
        let mut w = cursed();
        let r = &rules().vergevil;
        w.do_deed(Does::Salve, &mut Vec::new());
        w.sever_vergevil(&mut Vec::new());
        w.sever_vergevil(&mut Vec::new());
        assert_eq!(w.vergevil_days(), Some(r.walks + 2 * r.quiet));
        let events = sleep(&mut w, r.walks + 2 * r.quiet);
        assert!(said(&events, "walks"));
        assert!(w.fighter_position().is_none() && w.vergevil_position().is_none());
        let mut late = w.clone();
        let events = sleep(&mut late, r.last_chance);
        assert!(said(&events, "lost") && late.fighter_position().is_none());

        give_light(&mut w);
        let events = at_tomb(&mut w);
        assert!(said(&events, "she_waits"));
        assert!(said(&act(&mut w, BedAct::Open), "wont_open"));
        w.hand(Find::plain(ItemKind::Pickaxe), &mut Vec::new());
        let id = w.groom_up().unwrap();
        w.hurt_creature(id, 99, &mut Vec::new());
        let events = act(&mut w, BedAct::Break);
        assert!(said(&events, "wakes") && said(&events, "broken"));
        assert_eq!(w.hands_out().len(), 2, "both walk home with the looter");
        let events = home(&mut w);
        assert!(said(&events, "feast"));
        assert!(w.fighter_position().is_some() && w.vergevil_position().is_some());
    }

    #[test]
    fn the_red_thread_works_at_once_and_she_finds_it() {
        let mut w = cursed();
        let strength = w.story.strength;
        w.do_deed(Does::Thread, &mut Vec::new());
        assert_eq!((stage(&w), w.story.strength), (Stage::Thread, strength + 1));
        let events = sleep(&mut w, rules().vergevil.thread_seen);
        assert!(said(&events, "parted"));
        by_post(&mut w);
        let page = w.dialogue(&Topic::Fighter).unwrap();
        assert!(matches!(page.replies[0].next, Next::Unavailable));
        assert!(!offered(&w, &Topic::Fighter, "lesson"));
    }

    #[test]
    fn she_teaches_the_step_and_the_pair_can_be_hired() {
        let mut w = cursed();
        w.quests.camp.vergevil.stage = Stage::Cured;
        w.quests.camp.vergevil.home = true;
        by_post(&mut w);
        w.hand(Find::plain(ItemKind::Sword), &mut Vec::new());
        w.spawn_item(
            ItemKind::Sword,
            ItemLocation::Equipped(crate::entity::EquipSlot::MainHand),
        );
        w.surprised = false;
        let before = w.defence(false).0;
        say_it(&mut w, "lesson");
        assert_eq!(w.defence(false).0, before + rules().vergevil.step);
        assert_eq!(w.defence(true).0, w.defence(true).0);
        assert!(!offered(&w, &Topic::Fighter, "lesson"));
        w.player_mut()
            .character
            .set_skill(Skill::Empathy, 1, 100_000);
        let (funds, price) = (w.funds(), w.deed_price(Does::Pair).unwrap());
        let events = say_it(&mut w, "pair");
        assert!(said(&events, "joined_both"), "{events:?}");
        assert_eq!(w.funds(), funds - price);
        assert_eq!(
            w.hands_out().len(),
            2,
            "he does not count against the limit"
        );
        // He can die out there like anybody.
        let h = w.quests.camp.vergevil.hand.unwrap();
        let mut events = Vec::new();
        w.hand_dies(h, &mut events);
        assert_eq!(w.hire.owed, 0);
        w.vergevil_settle(&mut events);
        assert_eq!(stage(&w), Stage::Fell);
        assert!(said(&events, "fell"));
    }

    #[test]
    fn the_next_looter_goes_on_with_it() {
        let mut w = camp();
        say_it(&mut w, "hills_take");
        say_it(&mut w, "set_out");
        at_tomb(&mut w);
        act(&mut w, BedAct::Open);
        w.quests.camp.vergevil.known.insert(Known::Step);
        w.quests.camp.regard.insert(Who::Fighter, 9);
        w.over = Some(crate::DeathReport {
            cause: "a test".into(),
            turn: 0,
        });
        let b = Background::Thief;
        w.next_looter("Bern", b.character(), Some(b));
        assert_eq!(stage(&w), Stage::Search, "he hid again");
        assert_eq!(w.structure(couple(&w).hers).state, OpenState::Closed);
        assert!(w.fighter_position().is_some(), "she made her own way");
        assert!(!w.knows_the_step());
        assert_eq!(w.fondness(Who::Fighter), rules().regard[&Who::Fighter]);

        let mut w = cursed();
        at_tomb(&mut w);
        act(&mut w, BedAct::LieDown);
        w.over = Some(crate::DeathReport {
            cause: "a test".into(),
            turn: 0,
        });
        w.next_looter("Bern", b.character(), Some(b));
        assert_eq!(stage(&w), Stage::Taken);
        assert!(!w.is_awaited());
    }

    #[test]
    fn a_save_in_the_middle_of_it_goes_on_where_it_was() {
        let mut w = camp();
        say_it(&mut w, "hills_who");
        say_it(&mut w, "hills_take");
        at_tomb(&mut w);
        act(&mut w, BedAct::Open);
        assert!(w.groom_up().is_some());
        let dir =
            std::env::temp_dir().join(format!("dungeon-blade-vergevil-{}", std::process::id()));
        crate::save::save(&dir, &w).unwrap();
        let mut again = crate::save::load(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(again, w);
        assert_eq!(home(&mut again), home(&mut w));
        assert_eq!(sleep(&mut again, 1), sleep(&mut w, 1));
        assert_eq!(stage(&again), Stage::Cursed);
        assert_eq!(again.leads(), w.leads());
    }

    #[test]
    fn the_promise_goes_to_another_field_and_the_tomb_stays() {
        let mut w = camp();
        say_it(&mut w, "hills_take");
        let left = w.quests.field.clone();
        let mut shelf = crate::region::MemoryShelf::default();
        for slot in &mut w.region.as_mut().unwrap().slots {
            slot.known = true;
        }
        let to = (0..w.region().unwrap().slots.len())
            .find(|i| *i != w.region().unwrap().here && w.cannot_leave(*i).is_none())
            .expect("a second field");
        crate::region::move_field(&mut w, to, &mut shelf, &mut |_| {}).unwrap();
        assert_eq!(stage(&w), Stage::Search);
        assert!(w.quests.field.couple.is_none() && w.lead_pins().is_empty());
        assert_eq!(w.leads()[0].clues.len(), 2, "the page still says where");
        assert!(left.couple.is_some());
    }

    #[test]
    fn every_stage_has_its_words_and_nobody_is_left_without_a_way_out() {
        let mut w = camp();
        say_it(&mut w, "hills_take");
        for s in [
            Stage::Search,
            Stage::Found,
            Stage::Home,
            Stage::Cursed,
            Stage::Gone,
            Stage::Yours,
            Stage::Cured,
            Stage::Cold,
            Stage::Thread,
            Stage::Parted,
            Stage::Lost,
            Stage::Died,
            Stage::Fell,
            Stage::Widowed,
            Stage::Taken,
        ] {
            w.quests.camp.vergevil.stage = s;
            let leads = w.leads();
            assert_eq!(leads[0].open, s.open());
            for clue in &leads[0].clues {
                assert!(!clue.contains(['[', '{', '\u{2014}']), "{clue}");
            }
            if w.vergevil_position().is_some() {
                assert!(w.talk_greeting(Who::Lover).is_some(), "{s:?}");
            }
        }
    }

    /// Every page of the two of them, at every stage, for a stranger and
    /// for one who has heard it all.
    #[test]
    fn their_first_pages_never_run_out_of_keys() {
        let mut w = camp();
        for stage in [
            Stage::Unasked,
            Stage::Search,
            Stage::Home,
            Stage::Cursed,
            Stage::Yours,
            Stage::Cured,
            Stage::Cold,
            Stage::Thread,
            Stage::Parted,
            Stage::Fell,
            Stage::Died,
            Stage::Taken,
        ] {
            for heard in [false, true] {
                w.quests.camp.vergevil.stage = stage;
                w.quests.camp.heard.clear();
                if heard {
                    for n in &text().talk {
                        w.quests.camp.heard.insert(Key::of(&n.id), 0);
                    }
                }
                by_post(&mut w);
                let page = w.dialogue(&Topic::Fighter).unwrap();
                assert!(page.replies.len() <= 9, "{stage:?} {}", page.replies.len());
                if let Some(p) = w.vergevil_position() {
                    w.player_mut().pos = p.offset(0, 1);
                    w.refresh_sight();
                    let page = w.dialogue(&Topic::Lover).unwrap();
                    assert!((2..=9).contains(&page.replies.len()), "{stage:?}");
                }
            }
        }
    }

    #[test]
    fn a_kindness_by_the_fire_is_remembered_and_so_is_an_insult() {
        let mut w = camp();
        assert!(offered(&w, &Topic::Fighter, "fire"));
        let mut rude = w.clone();
        say_it(&mut rude, "fire_rude");
        assert_eq!(rude.fondness(Who::Fighter), w.fondness(Who::Fighter) - 2);
        assert!(!offered(&rude, &Topic::Fighter, "fire"));
        assert!(!offered(&rude, &Topic::Fighter, "fire_again"));

        say_it(&mut w, "fire_gristle");
        assert!(!offered(&w, &Topic::Fighter, "fire"));
        assert!(offered(&w, &Topic::Fighter, "fire_again"));
        let again = Topic::Talk(Key::of("fire_again"));
        assert!(!offered(&w, &again, "fire_name"), "she is not sure yet");
        say_it(&mut w, "hills_take");
        assert!(offered(&w, &again, "fire_name"));
        say_it(&mut w, "fire_name");
        assert!(w.lore.journal.contains(&"fire_name".to_string()));
    }
}
