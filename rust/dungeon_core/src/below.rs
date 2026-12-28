//! The people below: [faction_hollow], who were left behind to keep the
//! lamps lit, and [faction_court], the ghouls who keep the manners of a
//! royal table and have begun to eat them.
//!
//! Both live in the maze of the first field whose maze the looter walks
//! into. Two rooms nobody has been in are furnished then: one with lamps,
//! a pallet and a long table, one with three skulls at its door and a king
//! at its head. Those who live there are structures ([`Dweller`]), spoken
//! to like the people of the camp; the king is one too until somebody
//! draws on him.
//!
//! The dead do not step into the lit room. Ghouls stand aside for a
//! looter who has left a body at the skulls. How it all stands travels
//! with the camp; the rooms and the truce stay with the field.
//!
//! Numbers are `below` in `data/leads.ron`, words in
//! `data/text/below.ron`, talk in `data/text/leads.ron`.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::combat::Family;
use crate::dialogue::{Dialogue, Next, Portrait, Reply};
use crate::entity::{ItemId, ItemKind, ItemLocation, Make, OpenState, StructureId, StructureKind};
use crate::geom::{Dir8, GridPos};
use crate::leads::{rules, Lead};
use crate::loot::Find;
use crate::maze::MAZE;
use crate::talk::{Does, Who};
use crate::tomb::PieceText;
use crate::world::{Event, World};
use crate::Trader;

/// `below` in `data/leads.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BelowRules {
    /// Bodies the king wants before he will write the letter.
    pub wants: u8,
    /// Turns the ghouls stand aside for one body, and turns they remember
    /// a blow.
    pub pass: u64,
    pub offended: u64,
    /// Silver, counted whole: oil and the ways from the lamplighter in
    /// camp, and the share for leading a crew to the lit room.
    pub oil: u32,
    pub ways: u32,
    pub share: u32,
    /// Regard for each grave good that goes back, and at most how many
    /// count.
    pub given: i8,
    /// How far a lamp of theirs shines, and the candles on the king's table.
    pub lamp: i32,
    pub candles: i32,
    /// Cells of light the looter's flame loses in a maze gone dark.
    pub gloom: i32,
    /// Mood for leaving one of the living at the skulls, and for the share.
    pub shame: i8,
    /// How near a hand of the lich the court comes to carve it.
    pub carve: u32,
}

/// How far it has come.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum People {
    #[default]
    Unmet,
    /// The looter has sat down in the lit room.
    Met,
    /// And has been told who is going missing.
    Hunted,
    /// The king will try the walking dead.
    Bargain,
    Peace,
    /// The king is dead.
    Slain,
    /// The looter sent a crew to the lit room.
    Sold,
}

/// Who and what stands in the two rooms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Dweller {
    Elder,
    Lighter,
    Child,
    /// Where whoever is out with the ladder sleeps.
    Pallet,
    /// A lamp on a hook. Nothing is in the way under it.
    Lamp,
    /// A length of the long table with a bowl for each who is to come back.
    Table,
    /// A length of the king's, with a cloth and candles.
    Board,
    Skulls,
    King,
    Courtier,
}

impl Dweller {
    pub fn name(self) -> &'static str {
        &text().things[&self.key()].0
    }

    pub fn examine(self) -> &'static str {
        &text().things[&self.key()].1
    }

    fn key(self) -> String {
        format!("{self:?}").to_lowercase()
    }

    pub fn talks(self) -> bool {
        matches!(
            self,
            Self::Elder | Self::Lighter | Self::Child | Self::King | Self::Courtier
        )
    }

    pub fn stands_in_the_way(self) -> bool {
        self.talks() || matches!(self, Self::Table | Self::Board)
    }

    fn of_the_court(self) -> bool {
        matches!(
            self,
            Self::Board | Self::Skulls | Self::King | Self::Courtier
        )
    }
}

/// What is done by hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BelowAct {
    /// Roll one of the fallen in its own cloak.
    Wrap,
    /// Leave a body at the three skulls.
    Leave,
    Sleep,
}

impl BelowAct {
    pub fn label(self) -> &'static str {
        match self {
            Self::Wrap => "Wrap up",
            Self::Leave => "Leave a body at",
            Self::Sleep => "Sleep on",
        }
    }
}

/// What travels with the camp.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BelowCamp {
    stage: People,
    /// The field they live under.
    place: Option<u16>,
    /// The three skulls have been seen.
    skulls: bool,
    /// Walking dead left there since the king agreed to try them.
    fed: u8,
    /// The court is in the looter's debt.
    owes: bool,
    /// The visit to camp during which it was settled, one way or another.
    settled: u32,
    /// The share is still to be signed for.
    share: bool,
    /// The last day the elder filled a flask.
    oiled: Option<u32>,
    /// The field whose passages the lamplighter has drawn.
    drawn: Option<u16>,
}

/// What stays with the field.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BelowField {
    /// The lit room and the king's, by their place in the record.
    rooms: Option<(u16, u16)>,
    /// It has been looked over for them.
    looked: bool,
    seen: (bool, bool),
    pass_until: u64,
    offended_until: u64,
    /// A ghoul has stood aside since the last body.
    stood_aside: bool,
    /// Something has stopped at the edge of the light.
    edge: bool,
    /// The elder has drawn the passages.
    shown: bool,
    king: Option<ActorId>,
    /// The lamps have gone out here.
    dark: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Below {
    pub(crate) camp: BelowCamp,
    pub(crate) field: BelowField,
}

/// `data/text/below.ron`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Text {
    title: String,
    giver: String,
    stages: BTreeMap<People, String>,
    skulls: String,
    fed: String,
    full: String,
    share: String,
    elder_title: String,
    king_title: String,
    lighter_title: String,
    no_body: String,
    pub(crate) king_falls: String,
    circlet: PieceText,
    /// Each speaker's first page, by how things stand.
    greetings: BTreeMap<Who, BTreeMap<String, String>>,
    /// Name and what is seen, by the kind of thing.
    things: BTreeMap<String, (String, String)>,
    lighter: Vec<String>,
    child: Vec<String>,
    courtier: Vec<String>,
    /// The name of a body in its wrapping, and what is seen of it.
    bodies: BTreeMap<String, (String, String)>,
    lines: BTreeMap<String, String>,
}

pub(crate) fn text() -> &'static Text {
    static TEXT: OnceLock<Text> = OnceLock::new();
    TEXT.get_or_init(|| {
        let source = crate::text::fill(include_str!("../../../data/text/below.ron"));
        ron::from_str(&source).expect("data/text/below.ron")
    })
}

fn say(events: &mut Vec<Event>, key: &str) {
    let line = text()
        .lines
        .get(key)
        .unwrap_or_else(|| panic!("data/text/below.ron: no line {key}"));
    events.push(Event::Message(line.clone()));
}

/// The king's circlet, as `Item::piece` names it.
const CIRCLET: &str = "kings_circlet";

pub(crate) fn piece_text(id: &str) -> Option<&'static PieceText> {
    (id == CIRCLET).then(|| &text().circlet)
}

/// What a wrapped body was, as `Item::fuel` holds it.
const OURS: u32 = 1;
const WALKED: u32 = 2;

impl crate::Item {
    /// The name of a wrapped body, and what is seen of it.
    pub(crate) fn body_words(&self) -> Option<&'static (String, String)> {
        (self.kind == ItemKind::WrappedBody).then(|| {
            let key = if self.fuel == WALKED {
                "walked"
            } else {
                "ours"
            };
            &text().bodies[key]
        })
    }
}

impl World {
    // ---- how it stands -------------------------------------------------------

    pub fn people(&self) -> People {
        self.below.camp.stage
    }

    fn is_their_field(&self) -> bool {
        self.below.camp.place == Some(self.here_slot()) && self.region.is_some()
    }

    fn below_room(&self, n: usize) -> Option<&crate::restock::Room> {
        let (home, court) = self.below.field.rooms?;
        self.rooms.get(if n == 0 { home } else { court } as usize)
    }

    /// The lit room, for as long as it is lit.
    fn lamplit(&self, p: GridPos) -> bool {
        self.people() != People::Sold && self.below_room(0).is_some_and(|r| r.holds(p))
    }

    /// Whether the dead stop at the edge of the light.
    pub(crate) fn below_barred(&self, id: ActorId, to: GridPos) -> bool {
        self.below.field.rooms.is_some()
            && self.lamplit(to)
            && self
                .actor(id)
                .kind
                .stats()
                .is_some_and(|s| s.family != Family::Living)
            && self.hand_of(id).is_none()
            && !self.necro_servant(id)
    }

    /// Whether the looter's flame has less reach here.
    pub(crate) fn maze_gloom(&self) -> i32 {
        let under = self.player().pos.level == MAZE
            && !self.districts.is_empty()
            && self.delve_here().is_none();
        if under && self.people() == People::Sold {
            rules().below.gloom
        } else {
            0
        }
    }

    /// How far one of their lamps shines.
    pub(crate) fn dweller_light(&self, kind: StructureKind) -> Option<i32> {
        match kind {
            StructureKind::Dweller(Dweller::Lamp) => Some(rules().below.lamp),
            StructureKind::Dweller(Dweller::Board) => Some(rules().below.candles),
            _ => None,
        }
    }

    /// Whether the ghouls stand aside for the looter.
    fn court_stands_aside(&self) -> bool {
        let (f, now) = (&self.below.field, self.turn());
        now >= f.offended_until
            && (now < f.pass_until || self.people() == People::Peace && self.is_their_field())
    }

    /// A ghoul under the truce lets the looter by.
    pub(crate) fn court_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> Option<u32> {
        if self.actor(id).kind != ActorKind::Ghoul || !self.court_stands_aside() {
            return None;
        }
        let at = self.actor(id).pos;
        let mind = &mut self.actors[id.0 as usize].mind;
        if mind.state != crate::ai::State::Dormant {
            mind.state = crate::ai::State::Idle;
            mind.last_known = None;
        }
        if !self.below.field.stood_aside && self.is_visible(at) {
            self.below.field.stood_aside = true;
            say(events, "aside");
        }
        Some(cost::WAIT)
    }

    /// The looter has raised a hand to one of the household.
    pub(crate) fn court_struck(&mut self, id: ActorId, events: &mut Vec<Event>) {
        if self.actor(id).kind == ActorKind::Ghoul && self.court_stands_aside() {
            let until = self.turn() + rules().below.offended;
            let f = &mut self.below.field;
            f.offended_until = until;
            f.pass_until = 0;
            say(events, "offended");
        }
    }

    pub(crate) fn below_lead(&self) -> Option<Lead> {
        let c = &self.below.camp;
        let t = text();
        let place = c.place?;
        let field = self.field_named(place);
        let mut clues = vec![t.stages[&c.stage].replace("{field}", &field)];
        if matches!(c.stage, People::Hunted | People::Bargain) && c.skulls {
            clues.push(t.skulls.clone());
        }
        if c.stage == People::Bargain {
            clues.push(if c.fed < rules().below.wants {
                self.below_words(&t.fed)
            } else {
                t.full.clone()
            });
        }
        if c.share {
            clues.push(t.share.clone());
        }
        Some(Lead {
            title: t.title.clone(),
            heard: crate::leads::heard_from(&t.giver),
            clues,
            open: matches!(c.stage, People::Hunted | People::Bargain) || c.share,
        })
    }

    /// Fills in what only this quest knows.
    pub(crate) fn below_words(&self, words: &str) -> String {
        if !words.contains('{') {
            return words.to_string();
        }
        let left = rules().below.wants.saturating_sub(self.below.camp.fed);
        let thing = self
            .grave_good()
            .map_or_else(String::new, |i| self.item(i).display_name());
        words
            .replace("{left}", crate::blade::count(left as usize))
            .replace("{thing}", &thing)
    }

    // ---- the two rooms -------------------------------------------------------

    /// Bare floor in a room of the maze.
    fn bare_in(&self, room: usize) -> Vec<GridPos> {
        let r = &self.rooms[room];
        let (x, y, w, h) = r.rect;
        (y..y + h)
            .flat_map(|cy| (x..x + w).map(move |cx| GridPos::new(r.level as usize, cx, cy)))
            .filter(|p| self.bare_floor(*p))
            .collect()
    }

    /// Rooms of the maze nobody has been in and nothing is in, the
    /// nearest first.
    fn empty_rooms(&self) -> Vec<usize> {
        let here = self.player().pos;
        let mut out: Vec<(u32, usize)> = self
            .rooms
            .iter()
            .enumerate()
            .filter(|(_, r)| r.level as usize == MAZE && !r.entered && !r.lair)
            .filter(|(_, r)| {
                !self.actors.iter().any(|a| a.alive && r.holds(a.pos))
                    && !self.traps.iter().any(|t| r.holds(t.pos))
                    && !self.tombs.sockets.iter().any(|s| {
                        let (x, y, w, h) = r.rect;
                        s.holds(GridPos::new(MAZE, x + w / 2, y + h / 2))
                            || r.holds(GridPos::new(s.level as usize, s.at.0 + 1, s.at.1 + 1))
                    })
                    && !self
                        .structures
                        .iter()
                        .any(|s| !s.gone && r.holds(s.pos) && s.kind.is_burial())
            })
            .map(|(i, r)| {
                let (x, y, w, h) = r.rect;
                let mid = GridPos::new(MAZE, x + w / 2, y + h / 2);
                (mid.distance(here), i)
            })
            .collect();
        out.sort_unstable();
        out.into_iter().map(|(_, i)| i).collect()
    }

    /// Three cells in a row with bare floor all round them.
    fn table_spot(bare: &[GridPos]) -> Option<GridPos> {
        let whole =
            |at: &GridPos| (-1..=1).all(|dy| (-1..=3).all(|dx| bare.contains(&at.offset(dx, dy))));
        let (n, sum) = bare
            .iter()
            .fold((0, (0, 0)), |(n, s), p| (n + 1, (s.0 + p.x, s.1 + p.y)));
        let mid = |p: &GridPos| {
            let (dx, dy) = ((p.x + 1) * n - sum.0, p.y * n - sum.1);
            dx * dx + dy * dy
        };
        bare.iter()
            .filter(|p| whole(p))
            .min_by_key(|p| (mid(p), p.y, p.x))
            .copied()
    }

    /// Whether everyone who stands there can be walked round.
    fn still_open(bare: &[GridPos], taken: &[GridPos]) -> bool {
        let free: Vec<GridPos> = bare
            .iter()
            .filter(|p| !taken.contains(p))
            .copied()
            .collect();
        let Some(first) = free.first() else {
            return false;
        };
        let mut seen = vec![*first];
        let mut next = 0;
        while let Some(p) = seen.get(next).copied() {
            next += 1;
            for d in Dir8::ALL {
                let (dx, dy) = d.delta();
                let q = p.offset(dx, dy);
                if (dx == 0 || dy == 0) && free.contains(&q) && !seen.contains(&q) {
                    seen.push(q);
                }
            }
        }
        seen.len() == free.len()
    }

    /// Where everything in one of the rooms goes, or `None` if it is too
    /// small for it.
    fn furnish(&self, room: usize, court: bool) -> Option<Vec<(Dweller, GridPos)>> {
        let bare = self.bare_in(room);
        let table = Self::table_spot(&bare)?;
        let top = if court {
            Dweller::Board
        } else {
            Dweller::Table
        };
        let mut out: Vec<(Dweller, GridPos)> =
            (0..3).map(|dx| (top, table.offset(dx, 0))).collect();
        let at_table: &[(Dweller, i32, i32)] = if court {
            &[
                (Dweller::King, -1, 0),
                (Dweller::Courtier, 1, -1),
                (Dweller::Courtier, 2, -1),
            ]
        } else {
            &[(Dweller::Elder, 1, -1)]
        };
        for (who, dx, dy) in at_table {
            out.push((*who, table.offset(*dx, *dy)));
        }
        let taken = |out: &[(Dweller, GridPos)]| -> Vec<GridPos> {
            out.iter()
                .filter(|(d, _)| d.stands_in_the_way())
                .map(|(_, p)| *p)
                .collect()
        };
        if !Self::still_open(&bare, &taken(&out)) {
            return None;
        }
        // The rest by the walls, as far apart as they can be.
        let walls = |p: &GridPos| {
            Dir8::ALL
                .into_iter()
                .filter(|d| {
                    let (dx, dy) = d.delta();
                    !bare.contains(&p.offset(dx, dy))
                })
                .count()
        };
        let rest: &[Dweller] = if court {
            &[Dweller::Skulls]
        } else {
            &[
                Dweller::Pallet,
                Dweller::Lighter,
                Dweller::Child,
                Dweller::Lamp,
                Dweller::Lamp,
                Dweller::Lamp,
            ]
        };
        for who in rest {
            let spot = bare
                .iter()
                .filter(|p| !out.iter().any(|(_, q)| q == *p))
                .filter(|p| {
                    let mut all = taken(&out);
                    if who.stands_in_the_way() {
                        all.push(**p);
                    }
                    Self::still_open(&bare, &all)
                })
                .max_by_key(|p| {
                    let near = out.iter().map(|(_, q)| q.distance(**p)).min().unwrap_or(0);
                    (near, walls(p), std::cmp::Reverse((p.y, p.x)))
                })?;
            out.push((*who, *spot));
        }
        Some(out)
    }

    /// The first maze the looter walks into is where they live.
    fn settle_them_in(&mut self, events: &mut Vec<Event>) {
        self.below.field.looked = true;
        let rooms = self.empty_rooms();
        let Some((home, inside)) = rooms
            .iter()
            .find_map(|r| Some((*r, self.furnish(*r, false)?)))
        else {
            return;
        };
        let Some((court, table)) = rooms
            .iter()
            .filter(|r| **r != home)
            .find_map(|r| Some((*r, self.furnish(*r, true)?)))
        else {
            return;
        };
        for (who, at) in inside.into_iter().chain(table) {
            self.spawn_structure(StructureKind::Dweller(who), at);
        }
        self.below.field.rooms = Some((home as u16, court as u16));
        self.below.camp.place = Some(self.here_slot());
        say(events, "arrive");
    }

    /// Everyone in one of the rooms is gone, and so is what was theirs.
    fn clear_room(&mut self, court: bool) {
        for s in &mut self.structures {
            if let StructureKind::Dweller(who) = s.kind {
                if who.of_the_court() == court && who != Dweller::Skulls {
                    s.gone = true;
                }
            }
        }
    }

    // ---- after every action --------------------------------------------------

    pub(crate) fn below_settle(&mut self, events: &mut Vec<Event>) {
        if self.over.is_some() || self.region.is_none() {
            return;
        }
        let here = self.player().pos;
        // The kept houses have their own keepers, and nobody moves in.
        if here.level == MAZE
            && !self.districts.is_empty()
            && !self.at_camp()
            && self.delve_here().is_none()
        {
            if self.below.camp.place.is_none() && !self.below.field.looked {
                self.settle_them_in(events);
            }
            if self.people() == People::Sold && !self.below.field.dark {
                self.lamps_go_out(events);
            }
            self.rooms_seen(here, events);
            self.court_carves(events);
        }
        if let Some(king) = self.below.field.king {
            if !self.actor(king).alive && self.people() < People::Peace {
                self.below.camp.stage = People::Slain;
                self.below.camp.settled = self.camp.visit;
                self.below.field.king = None;
            }
        }
    }

    fn rooms_seen(&mut self, here: GridPos, events: &mut Vec<Event>) {
        if self.below.field.rooms.is_none() {
            return;
        }
        if !self.below.field.seen.0 && self.lamplit(here) {
            self.below.field.seen.0 = true;
            say(events, "room");
            self.stop_travel(events);
        }
        if !self.below.field.seen.1 && self.below_room(1).is_some_and(|r| r.holds(here)) {
            self.below.field.seen.1 = true;
            say(events, "table");
            self.stop_travel(events);
        }
        if !self.below.camp.skulls {
            let seen = self.structures.iter().any(|s| {
                s.kind == StructureKind::Dweller(Dweller::Skulls) && self.is_visible(s.pos)
            });
            if seen {
                self.below.camp.skulls = true;
                say(events, "skulls");
            }
        }
        if !self.below.field.edge {
            let stopped = self.actors.iter().enumerate().skip(1).any(|(n, a)| {
                a.alive
                    && a.pos.level == here.level
                    && a.mind.state == crate::ai::State::Hunting
                    && self.is_visible(a.pos)
                    && Dir8::ALL.into_iter().any(|d| {
                        let (dx, dy) = d.delta();
                        self.below_barred(ActorId(n as u32), a.pos.offset(dx, dy))
                    })
            });
            if stopped && self.lamplit(here) {
                self.below.field.edge = true;
                say(events, "edge");
            }
        }
    }

    /// After a crew has been to the lit room, no lamp burns in the maze.
    fn lamps_go_out(&mut self, events: &mut Vec<Event>) {
        self.below.field.dark = true;
        self.clear_room(false);
        for n in 0..self.structures.len() {
            let s = &self.structures[n];
            if s.kind == StructureKind::Brazier
                && s.pos.level == MAZE
                && self.eternal_brazier(StructureId(n as u32)).is_none()
            {
                self.structures[n].state = OpenState::Closed;
            }
        }
        self.refresh_sight();
        say(events, "dark");
    }

    /// The court pays its debt: it sees one of the great dead served.
    fn court_carves(&mut self, events: &mut Vec<Event>) {
        if !self.below.camp.owes {
            return;
        }
        let here = self.player().pos;
        let r = &rules().below;
        let Some(hand) = self
            .hands()
            .iter()
            .filter(|h| h.stands())
            .map(|h| h.actor)
            .find(|a| {
                let at = self.actor(*a).pos;
                at.level == here.level && at.distance(here) <= r.carve && self.is_visible(at)
            })
        else {
            return;
        };
        self.below.camp.owes = false;
        say(events, "carve");
        let at = self.actor(hand).pos;
        for n in 1..self.actors.len() {
            let id = ActorId(n as u32);
            let near = {
                let a = &self.actors[n];
                a.alive && a.pos.level == at.level && a.pos.distance(at) <= r.carve
            };
            if !near || !(id == hand || self.under_command(id)) {
                continue;
            }
            let Some(stats) = self.actor(id).kind.stats() else {
                continue;
            };
            let hits = stats.hits;
            let a = &mut self.actors[n];
            a.hits_taken = if id == hand {
                a.hits_taken.max(hits / 2)
            } else {
                a.hits_taken.max(hits.saturating_sub(1))
            };
        }
    }

    // ---- by hand -------------------------------------------------------------

    /// What a body of the fallen would be at the king's table, if it is
    /// anything.
    fn meat(&self, id: StructureId) -> Option<u32> {
        let s = self.structure(id);
        if s.gone || s.hidden || self.magic.necro.is_spent(id) {
            return None;
        }
        let kind = match s.kind {
            StructureKind::DeadLooter => return Some(OURS),
            StructureKind::Remains => self.magic.necro.fell(id)?,
            _ => return None,
        };
        match kind {
            ActorKind::Shambler
            | ActorKind::BogDead
            | ActorKind::Bogwalker
            | ActorKind::NicheLurker
            | ActorKind::MaskedDead
            | ActorKind::CairnWalker
            | ActorKind::Keener
            | ActorKind::RisenLooter => Some(WALKED),
            k if k.stats().is_some_and(|s| s.family == Family::Living) => Some(OURS),
            ActorKind::ManAtArms | ActorKind::Porter => Some(OURS),
            _ => None,
        }
    }

    fn carried_body(&self) -> Option<ItemId> {
        // One that walked, before one of the living.
        self.carried_items()
            .into_iter()
            .filter(|i| self.item(*i).kind == ItemKind::WrappedBody)
            .max_by_key(|i| (self.item(*i).fuel, std::cmp::Reverse(*i)))
    }

    pub(crate) fn below_acts(&self, s: StructureId) -> Vec<BelowAct> {
        let st = self.structure(s);
        match st.kind {
            _ if st.gone => Vec::new(),
            StructureKind::Dweller(Dweller::Skulls) => vec![BelowAct::Leave],
            StructureKind::Dweller(Dweller::Pallet) => vec![BelowAct::Sleep],
            StructureKind::Remains | StructureKind::DeadLooter
                if self.below.camp.skulls && self.meat(s).is_some() =>
            {
                vec![BelowAct::Wrap]
            }
            _ => Vec::new(),
        }
    }

    pub(crate) fn below_act(
        &mut self,
        s: StructureId,
        act: BelowAct,
        events: &mut Vec<Event>,
    ) -> u32 {
        let near = self.player().pos.is_adjacent(self.structure(s).pos)
            || self.player().pos == self.structure(s).pos;
        if !near || !self.below_acts(s).contains(&act) {
            events.push(Event::Blocked);
            return cost::FREE;
        }
        match act {
            BelowAct::Wrap => {
                let was = self.meat(s).expect("checked above");
                self.use_body(s);
                say(events, "wrapped");
                if let Some(id) = self.hand(Find::plain(ItemKind::WrappedBody), events) {
                    self.items[id.0 as usize].fuel = was;
                }
                cost::TAKE * 3
            }
            BelowAct::Leave => {
                let Some(body) = self.carried_body() else {
                    events.push(Event::Message(text().no_body.clone()));
                    return cost::FREE;
                };
                let walked = self.item(body).fuel == WALKED;
                self.destroy_item(body);
                let r = &rules().below;
                let until = self.turn() + r.pass;
                let f = &mut self.below.field;
                f.pass_until = until;
                f.offended_until = 0;
                f.stood_aside = false;
                if walked {
                    if self.people() == People::Bargain {
                        self.below.camp.fed = (self.below.camp.fed + 1).min(r.wants);
                    }
                    let line = match self.below.camp.fed {
                        2 => "left_2",
                        3.. => "left_3",
                        _ => "left",
                    };
                    say(events, line);
                } else {
                    say(events, "left_ours");
                    self.change_mood(-r.shame);
                }
                cost::TAKE * 2
            }
            BelowAct::Sleep => {
                if self.player().health.is_down() || self.people() == People::Sold {
                    events.push(Event::Blocked);
                } else if self.player().health.is_bleeding() {
                    say(events, "bleeding");
                } else {
                    self.enjoy_lodging(crate::camp::Lodging::Bed);
                    self.sleep(1, events);
                    if self.death().is_none() {
                        self.player_mut().stamina = self.player().stamina_max();
                        say(events, "slept");
                    }
                }
                cost::FREE
            }
        }
    }

    // ---- talk ----------------------------------------------------------------

    fn dweller_near(&self, who: Dweller) -> bool {
        let here = self.player().pos;
        self.structures
            .iter()
            .any(|s| s.kind == StructureKind::Dweller(who) && !s.gone && s.pos.is_adjacent(here))
    }

    /// Where the lamplighter stands in camp: by day, once it is safe to
    /// leave the lamps to the others.
    pub fn lighter_position(&self) -> Option<GridPos> {
        let c = &self.below.camp;
        if !self.at_camp()
            || !matches!(c.stage, People::Peace | People::Slain)
            || c.settled >= self.camp.visit
            || crate::light::daylight_left(self.turn()) == 0
        {
            return None;
        }
        self.post_spot(&[5, -5, 6, -6, 7, -7, 4, -4])
    }

    pub(crate) fn within_below(&self, who: Who) -> bool {
        match who {
            Who::Elder => self.dweller_near(Dweller::Elder),
            Who::King => self.dweller_near(Dweller::King),
            Who::Lighter => self.lighter_position().is_some_and(|p| self.beside(p)),
            _ => false,
        }
    }

    pub(crate) fn below_speaker(&self, who: Who) -> (String, String, Portrait) {
        let t = text();
        let term = |k| crate::text::text().term(k).to_string();
        match who {
            Who::King => (term("court_king"), t.king_title.clone(), Portrait::Carver),
            Who::Lighter => (
                term("hollow_boy"),
                t.lighter_title.clone(),
                Portrait::Lighter,
            ),
            _ => (term("hollow_elder"), t.elder_title.clone(), Portrait::Elder),
        }
    }

    fn below_greeting(&self, who: Who) -> &'static str {
        let known = self
            .quests
            .camp
            .heard
            .contains_key(&crate::talk::Key::of("snuff_peg"));
        // She sees what the looter carries for light before anything else.
        let lit = self.carried_light().map(|i| self.item(i).kind);
        let key = match (who, self.people()) {
            (Who::Elder, People::Unmet) => match lit {
                None => "first_dark",
                Some(ItemKind::Torch) => "first_torch",
                Some(_) => "first",
            },
            (Who::Elder, People::Met | People::Sold)
                if matches!(lit, None | Some(ItemKind::Torch)) =>
            {
                "again_dark"
            }
            (Who::Elder, People::Peace) => "peace",
            (Who::Elder, People::Slain) => "slain",
            (Who::Elder, People::Bargain) => "bargain",
            (Who::Elder, People::Hunted) => "hunted",
            (Who::King, People::Peace) => "peace",
            (Who::King, People::Sold) => "sold",
            (Who::King, People::Bargain) => "bargain",
            (Who::King, _) if self.court_stands_aside() => "guest",
            (Who::King, _) => "first",
            (Who::Lighter, _) if !known => "first",
            _ => "again",
        };
        &text().greetings[&who][key]
    }

    /// The first page of one of them.
    pub(crate) fn below_page(&self, who: Who) -> Option<Dialogue> {
        if !self.within_talk(who) {
            return None;
        }
        let (name, place, portrait) = self.below_speaker(who);
        let mut replies = self.talk_roots(who);
        replies.push(Reply {
            words: crate::leads::text().leave.clone(),
            check: None,
            next: Next::Leave,
        });
        Some(Dialogue {
            name,
            place,
            portrait,
            line: self.below_words(self.below_greeting(who)),
            replies,
            detail: self.talk_refusals(who, None),
        })
    }

    /// The looter speaks to somebody who stands there.
    pub(crate) fn talk_below(&mut self, s: StructureId, events: &mut Vec<Event>) -> u32 {
        use crate::dialogue::Topic;
        let StructureKind::Dweller(who) = self.structure(s).kind else {
            return cost::FREE;
        };
        let turn = self.turn() as usize + s.0 as usize;
        let pick = |lines: &[String]| Event::Message(lines[turn % lines.len()].clone());
        let t = text();
        events.push(match who {
            Dweller::Elder => Event::Dialogue(Topic::Below(Who::Elder)),
            Dweller::King => Event::Dialogue(Topic::Below(Who::King)),
            Dweller::Lighter => pick(&t.lighter),
            Dweller::Child => pick(&t.child),
            Dweller::Courtier => pick(&t.courtier),
            _ => Event::Blocked,
        });
        cost::FREE
    }

    /// The cheapest thing in the pack that was somebody's grave good.
    pub(crate) fn grave_good(&self) -> Option<ItemId> {
        self.carried_items()
            .into_iter()
            .filter(|i| {
                let it = self.item(*i);
                it.notable && !matches!(it.location, ItemLocation::Equipped(_))
            })
            .min_by_key(|i| (self.item(*i).value(), *i))
    }

    pub(crate) fn below_condition(&self, c: &crate::talk::If) -> bool {
        use crate::talk::If;
        let b = &self.below;
        let day = self.day();
        match c {
            If::People(any) => any.contains(&b.camp.stage),
            If::OilDue => b.camp.oiled.is_none_or(|d| d < day),
            If::WaysUnknown => !b.field.shown,
            If::WaysUnsold => b.camp.drawn != Some(self.here_slot()),
            If::GraveGood => self.grave_good().is_some(),
            If::TableFull => b.camp.fed >= rules().below.wants,
            If::TableHungry => b.camp.fed < rules().below.wants,
            If::ShareDue => b.camp.share && self.camp.visit > b.camp.settled,
            _ => false,
        }
    }

    pub(crate) fn below_price(&self, does: Does) -> Option<u32> {
        match does {
            Does::BuyOil => Some(rules().below.oil * 10),
            Does::BuyWays => Some(rules().below.ways * 10),
            _ => None,
        }
    }

    pub(crate) fn below_pays(&self, does: Does) -> Option<u32> {
        (does == Does::TakeShare).then(|| rules().below.share * 10)
    }

    /// Does what a node of theirs promises. True when the king has got up
    /// from the table.
    pub(crate) fn below_deed(&mut self, does: Does, events: &mut Vec<Event>) -> bool {
        let r = &rules().below;
        let visit = self.camp.visit;
        match does {
            Does::SitDown => {
                if self.people() == People::Unmet {
                    self.below.camp.stage = People::Met;
                }
            }
            Does::HearCourt => self.below.camp.stage = People::Hunted,
            Does::ShowWays => {
                self.below.field.shown = true;
                self.draw_the_ways(false);
                say(events, "ways");
            }
            Does::OilGift => {
                self.below.camp.oiled = Some(self.day());
                self.hand(Find::plain(ItemKind::OilFlask), events);
            }
            Does::GiveBack => {
                if let Some(id) = self.grave_good() {
                    self.origins.retain(|o| o.item != id);
                    self.destroy_item(id);
                    self.warm(Who::Elder, r.given, events);
                    self.village_hears(crate::jobs::News::Given, events);
                }
            }
            Does::KingAgrees => {
                self.below.camp.stage = People::Bargain;
                self.below.camp.fed = 0;
            }
            Does::KingPleased => {
                self.below.camp.stage = People::Peace;
                self.below.camp.owes = true;
                self.below.camp.settled = visit;
            }
            Does::Duel => {
                self.king_gets_up(events);
                return true;
            }
            Does::TheirLamp => {
                if let Some(id) = self.hand(Find::plain(ItemKind::OilLamp), events) {
                    self.items[id.0 as usize].make_eternal();
                }
            }
            Does::SellThem => {
                self.below.camp.stage = People::Sold;
                self.below.camp.settled = visit;
                self.below.camp.share = true;
            }
            Does::TakeShare => {
                self.below.camp.share = false;
                self.earn(r.share * 10, events);
                events.push(Event::Paid);
                self.change_mood(-r.shame);
            }
            Does::BuyOil => {
                let paid = self.pay(r.oil * 10, events);
                if paid {
                    events.push(Event::Paid);
                    self.hand(Find::plain(ItemKind::OilFlask), events);
                }
            }
            Does::BuyWays => {
                let paid = self.pay(r.ways * 10, events);
                if paid {
                    events.push(Event::Paid);
                    self.below.camp.drawn = Some(self.here_slot());
                    self.draw_the_ways(true);
                }
            }
            _ => {}
        }
        false
    }

    /// Puts the passages of the maze on the map: all of them, or those of
    /// the district underfoot and the ones it opens on.
    fn draw_the_ways(&mut self, all: bool) {
        let zones: Vec<u16> = match self.district_at(self.player().pos) {
            _ if all => Vec::new(),
            None => return,
            Some(d) => std::iter::once(self.zone_at(self.player().pos))
                .chain(d.links.iter().map(|l| u16::from(*l) + 1))
                .collect(),
        };
        let Some(level) = self.levels.get_mut(MAZE) else {
            return;
        };
        for y in 0..level.height {
            for x in 0..level.width {
                if !level.tile(x, y).is_walkable() || !(all || zones.contains(&level.zone(x, y))) {
                    continue;
                }
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        level.remember_at(x + dx, y + dy);
                    }
                }
            }
        }
    }

    /// He folds his napkin.
    fn king_gets_up(&mut self, events: &mut Vec<Event>) {
        let seats: Vec<(Dweller, GridPos)> = self
            .structures
            .iter()
            .filter(|s| !s.gone)
            .filter_map(|s| match s.kind {
                StructureKind::Dweller(who @ (Dweller::King | Dweller::Courtier)) => {
                    Some((who, s.pos))
                }
                _ => None,
            })
            .collect();
        for s in &mut self.structures {
            if matches!(
                s.kind,
                StructureKind::Dweller(Dweller::King | Dweller::Courtier)
            ) {
                s.gone = true;
            }
        }
        let until = self.turn() + rules().below.offended;
        self.below.field.offended_until = until;
        self.below.field.pass_until = 0;
        for (who, at) in seats {
            let kind = if who == Dweller::King {
                ActorKind::GhoulKing
            } else {
                ActorKind::Ghoul
            };
            if let Some(id) = self.spawn_actor(kind, at) {
                if who == Dweller::King {
                    self.below.field.king = Some(id);
                }
                self.start_hunting(id, true, events);
            }
        }
    }

    /// The king's circlet goes to whoever is left standing.
    pub(crate) fn king_falls(&mut self, id: ActorId) {
        if self.below.field.king == Some(id) {
            let at = self.actor(id).pos;
            let circlet = Find::made(ItemKind::Torc, Make::Gold);
            if let Some(item) = self.put(circlet, ItemLocation::Ground(at)) {
                let it = &mut self.items[item.0 as usize];
                it.notable = true;
                it.piece = Some(CIRCLET.into());
            }
        }
    }

    // ---- for the test scripts ------------------------------------------------

    /// Moves a scripted run along: `maze` into the maze of this field,
    /// `home`, `court` and `skulls` beside what they name, `body` a
    /// wrapped shambler into the pack, `good` a grave good, `day` to the
    /// next visit to camp by daylight, `lighter` and `clerk` beside those
    /// in camp, `duel` has the king get up, and `sold` puts the lamps out.
    pub fn qa_below(&mut self, what: &str) -> Option<Vec<Event>> {
        let mut events = Vec::new();
        let dweller = |w: &World, who| {
            w.structures
                .iter()
                .find(|s| s.kind == StructureKind::Dweller(who) && !s.gone)
                .map(|s| s.pos)
        };
        let packed = match self.player_bag() {
            Some(bag) => ItemLocation::Container(bag),
            None => ItemLocation::Ground(self.player().pos),
        };
        match what {
            "maze" => {
                let room = self
                    .rooms
                    .iter()
                    .position(|r| r.level as usize == MAZE && !r.lair)?;
                let at = *self.bare_in(room).first()?;
                self.player_mut().pos = at;
            }
            "home" | "court" | "skulls" | "pallet" => {
                let who = match what {
                    "home" => Dweller::Elder,
                    "court" => Dweller::King,
                    "skulls" => Dweller::Skulls,
                    _ => Dweller::Pallet,
                };
                let at = dweller(self, who)?;
                // Out of reach of the rest of the household, so that a
                // script asking for the nearest talker gets this one.
                let crowd = |p: GridPos| {
                    self.structures
                        .iter()
                        .filter(|s| matches!(s.kind, StructureKind::Dweller(_)) && !s.gone)
                        .filter(|s| s.pos.is_adjacent(p))
                        .count()
                };
                let beside = Dir8::ALL
                    .into_iter()
                    .map(|d| at.offset(d.delta().0, d.delta().1))
                    .filter(|p| self.creature_can_enter(*p))
                    .min_by_key(|p| crowd(*p));
                self.player_mut().pos = beside?;
            }
            "body" => {
                let id = self.spawn_item(ItemKind::WrappedBody, packed)?;
                self.items[id.0 as usize].fuel = WALKED;
            }
            "good" => {
                let id = self.put(Find::made(ItemKind::Ring, Make::Silver), packed)?;
                self.items[id.0 as usize].notable = true;
            }
            "day" => {
                self.camp.visit += 1;
                self.sleep(1, &mut events);
            }
            "lighter" => {
                let at = self.lighter_position()?;
                self.player_mut().pos = self.free_near(at, 1)?;
            }
            "clerk" => {
                let at = self
                    .structures()
                    .find(|(_, s)| s.kind == StructureKind::CampFolk(Trader::Hiring) && !s.gone)?
                    .1
                    .pos;
                self.player_mut().pos = self.alone_beside(at)?;
            }
            "duel" => self.king_gets_up(&mut events),
            "sold" => {
                self.below.camp.stage = People::Sold;
                self.below.camp.share = true;
                self.below.camp.settled = self.camp.visit;
            }
            _ => return None,
        }
        self.refresh_sight();
        self.below_settle(&mut events);
        self.refresh_sight();
        Some(events)
    }

    /// A cell beside somebody in camp with the fewest others in reach of
    /// it, for the test scripts.
    pub(crate) fn alone_beside(&self, at: GridPos) -> Option<GridPos> {
        let mut others: Vec<GridPos> = self
            .camp_folk()
            .map(|(id, _)| self.structure(id).pos)
            .collect();
        others.extend(self.camp_walkers().iter().map(|w| w.pos));
        others.extend(
            [
                self.fighter_position(),
                self.vergevil_position(),
                self.lighter_position(),
            ]
            .into_iter()
            .flatten(),
        );
        Dir8::ALL
            .into_iter()
            .map(|d| at.offset(d.delta().0, d.delta().1))
            .filter(|p| self.is_passable(*p) && self.actor_at(*p).is_none())
            .filter(|p| self.camp_edge(*p, at))
            .min_by_key(|p| {
                others
                    .iter()
                    .filter(|o| **o != at && o.is_adjacent(*p))
                    .count()
            })
    }

    /// One line on the people below, for the test scripts.
    pub fn below_line(&self) -> String {
        let c = &self.below.camp;
        format!(
            "people {:?} placed {} skulls {} fed {} owes {} share {} aside {} dark {}",
            c.stage,
            self.below.field.rooms.is_some(),
            c.skulls,
            c.fed,
            c.owes,
            c.share,
            self.court_stands_aside(),
            self.below.field.dark,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::field::FieldParams;
    use crate::talk::Key;
    use crate::Blow;
    use crate::{Background, Interaction, InteractionTarget};

    fn field(seed: u64) -> World {
        let b = Background::Knight;
        let params = FieldParams {
            profile: "maze_field".into(),
            ring: "middle".into(),
            tombs_taken: vec!["mothers_ear".into(), "weighing_hall".into()],
            hand: None,
            ..Default::default()
        };
        let mut w = World::new_game_in(seed, "Ansa", b.character(), Some(b), &params, &mut |_| {});
        w.region = Some(crate::region::Region::new(seed));
        w.no_wandering = true;
        w.start_at_camp(4000);
        w
    }

    fn below(seed: u64) -> World {
        let mut w = field(seed);
        does(&mut w, "maze");
        assert!(w.below.field.rooms.is_some(), "seed {seed}: nobody home");
        w
    }

    fn does(w: &mut World, what: &str) -> Vec<Event> {
        w.qa_below(what).unwrap_or_else(|| panic!("no {what}"))
    }

    fn say_it(w: &mut World, id: &str) -> Vec<Event> {
        let events = w.perform(Action::Say(Key::of(id)));
        assert!(!events.contains(&Event::Blocked), "{id} was refused");
        events
    }

    fn told(events: &[Event], key: &str) -> bool {
        events.contains(&Event::Message(text().lines[key].clone()))
    }

    fn find(w: &World, who: Dweller) -> StructureId {
        w.structures()
            .find(|(_, s)| s.kind == StructureKind::Dweller(who) && !s.gone)
            .unwrap_or_else(|| panic!("no {who:?}"))
            .0
    }

    fn offered(w: &World, who: Who) -> Vec<String> {
        let page = w.below_page(who).expect("somebody to talk to");
        page.replies.iter().map(|r| r.words.clone()).collect()
    }

    fn act(w: &mut World, s: StructureId, act: BelowAct) -> Vec<Event> {
        w.perform(Action::Interact(
            InteractionTarget::Structure(s),
            Interaction::Below(act),
        ))
    }

    /// Everyone else out of the maze.
    fn alone(w: &mut World) {
        for a in w.actors.iter_mut().skip(1) {
            a.alive = false;
        }
    }

    #[test]
    #[ignore = "prints which rooms of a few mazes would do"]
    fn rooms_that_would_do() {
        for seed in 0..8 {
            let w = field(seed);
            let maze: Vec<usize> = (0..w.rooms.len())
                .filter(|i| w.rooms[*i].level as usize == MAZE)
                .collect();
            let quiet = w.empty_rooms();
            let table = |r: &usize| World::table_spot(&w.bare_in(*r)).is_some();
            println!(
                "seed {seed}: {} rooms, {} empty, {} with a table in all and {} in those, {} for the lamps, {} for the king",
                maze.len(),
                quiet.len(),
                maze.iter().filter(|r| table(r)).count(),
                quiet.iter().filter(|r| table(r)).count(),
                quiet.iter().filter(|r| w.furnish(**r, false).is_some()).count(),
                quiet.iter().filter(|r| w.furnish(**r, true).is_some()).count(),
            );
        }
    }

    #[test]
    fn two_empty_rooms_of_the_first_maze_are_furnished() {
        for seed in 0..4 {
            let mut w = below(seed);
            for (home, who) in [(0, Dweller::Elder), (1, Dweller::King)] {
                let room = w.below_room(home).unwrap().clone();
                let there: Vec<GridPos> = w
                    .structures
                    .iter()
                    .filter(|s| matches!(s.kind, StructureKind::Dweller(_)))
                    .filter(|s| room.holds(s.pos))
                    .map(|s| s.pos)
                    .collect();
                assert!(there.len() >= 7, "seed {seed}: {who:?} has {there:?}");
                let at = w.structure(find(&w, who)).pos;
                assert!(room.holds(at) && at.level == MAZE);
            }
            does(&mut w, "home");
            assert!(w.within_below(Who::Elder), "seed {seed}");
            let mut again = w.clone();
            again.below_settle(&mut Vec::new());
            assert_eq!(again.structures.len(), w.structures.len());
        }
    }

    #[test]
    fn the_dead_stop_where_the_lamplight_stops() {
        let mut w = below(0);
        alone(&mut w);
        does(&mut w, "home");
        let here = w.player().pos;
        let out = w.structure(find(&w, Dweller::King)).pos;
        let at = w.free_near(out, 2).unwrap();
        let dead = w.spawn_actor(ActorKind::Shambler, at).unwrap();
        let man = w
            .spawn_actor(ActorKind::Scavenger, w.free_near(out, 3).unwrap())
            .unwrap();
        assert!(w.below_barred(dead, here));
        assert!(!w.below_barred(dead, at));
        assert!(!w.below_barred(man, here));
        w.below.camp.stage = People::Sold;
        assert!(!w.below_barred(dead, here), "nobody keeps the lamps now");
    }

    #[test]
    fn a_body_at_the_skulls_buys_a_walk_and_a_blow_loses_it() {
        let mut w = below(0);
        alone(&mut w);
        does(&mut w, "skulls");
        assert!(w.below.camp.skulls);
        let skulls = find(&w, Dweller::Skulls);
        let events = act(&mut w, skulls, BelowAct::Leave);
        assert!(events.contains(&Event::Message(text().no_body.clone())));
        does(&mut w, "body");
        assert!(told(&act(&mut w, skulls, BelowAct::Leave), "left"));
        assert_eq!(w.carried_body(), None);
        let at = w.free_near(w.player().pos, 1).unwrap();
        let ghoul = w.spawn_actor(ActorKind::Ghoul, at).unwrap();
        w.refresh_sight();
        let mut events = Vec::new();
        w.start_hunting(ghoul, false, &mut events);
        assert_eq!(w.court_turn(ghoul, &mut events), Some(cost::WAIT));
        assert!(told(&events, "aside"));
        let events = w.perform(Action::Interact(
            InteractionTarget::Actor(ghoul),
            Interaction::Attack(Blow::Strike),
        ));
        assert!(told(&events, "offended"));
        assert_eq!(w.court_turn(ghoul, &mut Vec::new()), None);
        // Another body, and it is forgotten.
        does(&mut w, "body");
        act(&mut w, skulls, BelowAct::Leave);
        assert!(w.court_stands_aside());
        w.actors[ghoul.0 as usize].alive = false;
        w.below.field.pass_until = w.turn();
        assert!(!w.court_stands_aside(), "600 turns, and no more");
    }

    #[test]
    fn the_fallen_are_wrapped_and_the_king_can_tell_whose_they_were() {
        let mut w = below(0);
        alone(&mut w);
        does(&mut w, "home");
        w.below.camp.skulls = false;
        for (kind, was) in [
            (ActorKind::Shambler, Some(WALKED)),
            (ActorKind::Scavenger, Some(OURS)),
            (ActorKind::BoneWalker, None),
            (ActorKind::CryptSpider, None),
        ] {
            let at = w.free_near(w.player().pos, 1).unwrap();
            let id = w.spawn_actor(kind, at).unwrap();
            w.hurt_creature(id, 100, &mut Vec::new());
            let Some((body, _)) = w
                .structures()
                .filter(|(_, s)| s.kind == StructureKind::Remains && s.pos == at && !s.gone)
                .last()
            else {
                assert_eq!(was, None, "{kind:?} leaves nothing");
                continue;
            };
            assert!(w.below_acts(body).is_empty(), "not before the skulls");
            w.below.camp.skulls = true;
            assert_eq!(w.meat(body), was, "{kind:?}");
            assert_eq!(w.below_acts(body).is_empty(), was.is_none());
            if let Some(was) = was {
                act(&mut w, body, BelowAct::Wrap);
                let bundle = w
                    .items
                    .iter()
                    .rposition(|i| i.kind == ItemKind::WrappedBody && i.fuel == was)
                    .expect("a bundle");
                assert_eq!(w.meat(body), None, "nobody is wrapped twice");
                w.destroy_item(ItemId(bundle as u32));
            }
            w.below.camp.skulls = false;
        }
    }

    #[test]
    fn three_of_the_walking_dead_make_a_peace() {
        let mut w = below(0);
        alone(&mut w);
        does(&mut w, "home");
        assert_eq!(
            offered(&w, Who::Elder).len(),
            3,
            "sit down, ask for a lesson, or leave"
        );
        say_it(&mut w, "taper_who");
        assert_eq!(w.people(), People::Met);
        say_it(&mut w, "taper_court");
        assert_eq!(w.people(), People::Hunted);
        assert!(w.leads().iter().any(|l| l.title == text().title && l.open));
        does(&mut w, "court");
        say_it(&mut w, "king_dinner");
        say_it(&mut w, "king_walkers");
        if w.people() == People::Hunted {
            say_it(&mut w, "king_walkers_plain");
        }
        assert_eq!(w.people(), People::Bargain);
        let skulls = find(&w, Dweller::Skulls);
        for left in ["three", "two", "one"] {
            let said = w.below_words("{left}");
            assert_eq!(said, left);
            does(&mut w, "skulls");
            does(&mut w, "body");
            act(&mut w, skulls, BelowAct::Leave);
        }
        does(&mut w, "court");
        say_it(&mut w, "king_full");
        assert_eq!(w.people(), People::Peace);
        w.below.field.pass_until = 0;
        assert!(w.court_stands_aside(), "for good, under this field");
        does(&mut w, "home");
        say_it(&mut w, "taper_peace");
        let lamp = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::OilLamp && w.item(*i).eternal());
        assert!(lamp.is_some(), "it does not go out");
        assert!(w.leads().iter().any(|l| l.title == text().title && !l.open));
    }

    #[test]
    fn one_of_ours_is_taken_as_readily_and_counts_for_nothing() {
        let mut w = below(0);
        alone(&mut w);
        w.below.camp.stage = People::Bargain;
        does(&mut w, "skulls");
        does(&mut w, "body");
        let body = w.carried_body().unwrap();
        w.items[body.0 as usize].fuel = OURS;
        assert_ne!(w.item(body).display_name(), text().bodies["walked"].0);
        let mood = w.mood();
        let skulls = find(&w, Dweller::Skulls);
        assert!(told(&act(&mut w, skulls, BelowAct::Leave), "left_ours"));
        assert!(w.mood() < mood);
        assert_eq!(w.below.camp.fed, 0);
        assert!(w.court_stands_aside());
    }

    #[test]
    fn he_gets_up_when_he_is_drawn_on_and_his_circlet_is_left() {
        let mut w = below(0);
        alone(&mut w);
        does(&mut w, "court");
        say_it(&mut w, "king_duel");
        say_it(&mut w, "king_duel_yes");
        let king = w.below.field.king.expect("the king is up");
        assert_eq!(w.actor(king).kind, ActorKind::GhoulKing);
        let ghouls = w
            .actors
            .iter()
            .filter(|a| a.alive && a.kind == ActorKind::Ghoul)
            .count();
        assert_eq!(ghouls, 2);
        assert!(!w.court_stands_aside());
        let mut events = Vec::new();
        w.hurt_creature(king, 100, &mut events);
        w.below_settle(&mut events);
        assert_eq!(w.people(), People::Slain);
        assert!(events.contains(&Event::Message(text().king_falls.clone())));
        let circlet = w
            .items
            .iter()
            .find(|i| i.piece.as_deref() == Some(CIRCLET))
            .expect("a circlet");
        assert_eq!(circlet.display_name(), text().circlet.name);
    }

    #[test]
    fn a_crew_sent_to_the_lit_room_puts_the_lamps_out() {
        let mut w = below(0);
        alone(&mut w);
        w.below.camp.stage = People::Met;
        does(&mut w, "clerk");
        say_it(&mut w, "crake_room");
        say_it(&mut w, "crake_nobody");
        assert_eq!(w.people(), People::Sold);
        assert!(!w.below_condition(&crate::talk::If::ShareDue), "not yet");
        assert!(told(&does(&mut w, "maze"), "dark"));
        assert!(!w
            .structures
            .iter()
            .any(|s| s.kind == StructureKind::Dweller(Dweller::Elder) && !s.gone));
        assert!(!w.structures.iter().any(|s| {
            s.kind == StructureKind::Brazier && s.pos.level == MAZE && s.state == OpenState::Open
        }));
        assert_eq!(w.maze_gloom(), rules().below.gloom);
        w.camp.visit += 1;
        does(&mut w, "clerk");
        let hiring = crate::conversations::Speaker::Trader(Trader::Hiring);
        let page = w
            .dialogue(&crate::dialogue::Topic::Visit(
                hiring,
                crate::conversations::Subject::More,
            ))
            .expect("the clerk");
        assert!(page.replies.iter().any(|r| r.words.contains("a share")));
        let before = w.funds();
        let mood = w.mood();
        say_it(&mut w, "crake_share");
        assert_eq!(w.funds(), before + rules().below.share * 10);
        assert!(w.mood() < mood);
        assert!(!w.leads().iter().any(|l| l.title == text().title && l.open));
    }

    #[test]
    fn the_lamplighter_comes_up_by_day_and_sells() {
        let mut w = below(0);
        alone(&mut w);
        w.below.camp.stage = People::Peace;
        w.below.camp.settled = w.camp.visit;
        does(&mut w, "clerk");
        assert_eq!(w.lighter_position(), None, "not on the same visit");
        does(&mut w, "day");
        does(&mut w, "lighter");
        let before = w.funds();
        say_it(&mut w, "snuff_oil");
        assert_eq!(w.funds(), before - rules().below.oil * 10);
        say_it(&mut w, "snuff_ways");
        let maze = &w.levels[MAZE];
        for y in 0..maze.height {
            for x in 0..maze.width {
                assert!(!maze.tile(x, y).is_walkable() || maze.is_remembered(x, y));
            }
        }
        assert!(!w.below_condition(&crate::talk::If::WaysUnsold));
    }

    #[test]
    fn grave_goods_go_back_and_the_elder_shares_what_she_has() {
        let mut w = below(0);
        alone(&mut w);
        does(&mut w, "home");
        say_it(&mut w, "taper_who");
        let fond = w.fondness(Who::Elder);
        say_it(&mut w, "taper_goods");
        does(&mut w, "good");
        let ring = w.grave_good().expect("a storied ring");
        assert!(offered(&w, Who::Elder)
            .iter()
            .any(|r| r.contains(&w.item(ring).display_name())));
        say_it(&mut w, "taper_give");
        assert_eq!(w.grave_good(), None);
        assert_eq!(w.fondness(Who::Elder), fond + 1);
        say_it(&mut w, "taper_oil");
        assert!(!w.below_condition(&crate::talk::If::OilDue));
        let seen = |w: &World| {
            let l = &w.levels[MAZE];
            (0..l.height)
                .flat_map(|y| (0..l.width).map(move |x| (x, y)))
                .filter(|(x, y)| l.is_remembered(*x, *y))
                .count()
        };
        let before = seen(&w);
        say_it(&mut w, "taper_way");
        assert!(seen(&w) > before);
    }

    #[test]
    fn the_pallet_is_a_bed() {
        let mut w = below(0);
        alone(&mut w);
        does(&mut w, "pallet");
        let day = w.day();
        let bed = find(&w, Dweller::Pallet);
        assert!(told(&act(&mut w, bed, BelowAct::Sleep), "slept"));
        assert_eq!(w.day(), day + 1);
    }

    #[test]
    fn the_court_carves_one_of_the_great_dead_once() {
        let mut w = below(0);
        alone(&mut w);
        w.below.camp.stage = People::Peace;
        w.below.camp.owes = true;
        does(&mut w, "home");
        let at = w.free_near(w.player().pos, 2).unwrap();
        let hand = w.spawn_actor(ActorKind::HandOfTheLich, at).unwrap();
        w.hands.push(crate::hand::Hand {
            actor: hand,
            kind: crate::hand::HandKind::Marshal,
            home: at,
            district: (w.zone_at(at).max(1) - 1) as u8,
            vessel: None,
            vessel_district: 0,
            broken: false,
            fallen_at: None,
            holders: Vec::new(),
            rite_at: u64::MAX,
            rites: 0,
            roused: false,
        });
        w.refresh_sight();
        let mut events = Vec::new();
        w.below_settle(&mut events);
        assert!(told(&events, "carve"));
        let hits = ActorKind::HandOfTheLich.stats().unwrap().hits;
        assert_eq!(w.actor(hand).hits_taken, hits / 2);
        assert!(!w.below.camp.owes);
        let mut events = Vec::new();
        w.below_settle(&mut events);
        assert!(!told(&events, "carve"));
    }
}
