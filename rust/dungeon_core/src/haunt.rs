//! Whisperers: ghosts that cannot be fought, only borne or got rid of.
//!
//! One attaches itself on a wandering result, or to whoever carries off
//! a piece that its owner wants back. It keeps to the edge of the light
//! and comes close in the dark. About once in a hundred turns it says
//! something: a true thing about the place, a false one, its own name,
//! something about looters who died here before, or nothing. Dread rises
//! for as long as it follows. It leaves when its piece is laid back in
//! its tomb, when the looter leaves the district it haunts, or at camp,
//! though one in six follows even there.

use crate::check::{self, Difficulty};
use crate::entity::{ItemId, ItemLocation, StructureKind};
use crate::geom::{Dir8, GridPos};
use crate::light::DIM_LIGHT;
use crate::loot::Lying;
use crate::path;
use crate::rules::Skill;
use crate::text::{text, WhisperFact};
use crate::tile::Tile;
use crate::world::{Event, World};

/// Turns between whispers, by how the looter's nerve stands.
pub const WHISPER_EVERY: [u32; 3] = [100, 70, 40];
/// Turns of following for a point of dread.
pub const FOLLOW_DREAD_EVERY: u32 = 150;
/// One notable piece in this many is wanted back.
pub const WANTED_ONE_IN: u32 = 3;
/// One whisperer in this many follows to camp.
pub const TO_CAMP_ONE_IN: u32 = 6;
/// Dread taken off by laying a piece back in its tomb.
pub const RETURN_RELIEF: i32 = 2;
/// How far a whisperer knows the place it speaks of.
pub const KNOWS: u32 = 24;

/// The ghost that follows the looter.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Whisperer {
    /// Who it was.
    pub name: String,
    /// Where it stands: at the edge of the light.
    pub pos: GridPos,
    /// The piece it wants back, and the tomb it was taken from.
    pub piece: Option<(ItemId, GridPos)>,
    /// The district it haunts: zone number, for one that came wandering.
    pub zone: Option<(usize, u16)>,
    /// Turns since it last spoke, and since it last weighed on the nerve.
    pub quiet: u32,
    pub weighed: u32,
    /// It has followed the looter to camp and waits by the fire.
    pub at_camp: bool,
}

/// A notable piece and the tomb it came out of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Origin {
    pub item: ItemId,
    pub tomb: GridPos,
    /// Whether it is wanted back; `None` until someone carries it off.
    pub wanted: Option<bool>,
}

/// What a whisper was, for the test of whether to believe it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Said {
    /// A hint that is so as the field stands.
    True,
    /// A hint that is not.
    False,
    /// A name, the past, a murmur.
    Other,
    /// It kept silent.
    Nothing,
}

impl World {
    /// The whisperer that follows the looter, if one does.
    pub fn whisperer(&self) -> Option<&Whisperer> {
        self.haunt.as_ref()
    }

    /// Tells the world of the looters who died here before, for what
    /// the whisperers make of them: name and cause.
    pub fn remember_the_dead(&mut self, dead: Vec<(String, String)>) {
        self.past_dead = dead;
    }

    /// Notes where a notable piece was laid, so that it can be wanted
    /// back.
    pub(crate) fn note_origin(&mut self, item: ItemId, tomb: GridPos) {
        if self.item(item).notable && !self.origins.iter().any(|o| o.item == item) {
            self.origins.push(Origin {
                item,
                tomb,
                wanted: None,
            });
        }
    }

    /// Lays a piece of note on the floor of a tomb as one that is wanted
    /// back, whatever the dice would have said: for scripted runs.
    pub fn lay_wanted_piece(&mut self, find: crate::loot::Find, tomb: GridPos) -> Option<ItemId> {
        let item = self.put(find, ItemLocation::Ground(tomb))?;
        self.items[item.0 as usize].notable = true;
        self.origins.retain(|o| o.item != item);
        self.origins.push(Origin {
            item,
            tomb,
            wanted: Some(true),
        });
        Some(item)
    }

    fn dead_name(&mut self) -> String {
        let t = text();
        let given = if t.dead_given.is_empty() {
            "No-Name".to_string()
        } else {
            t.dead_given[self.play_rng.below_incl(t.dead_given.len() as u32 - 1) as usize].clone()
        };
        if !t.dead_epithets.is_empty() && self.play_rng.percent(50) {
            let n = self.play_rng.below_incl(t.dead_epithets.len() as u32 - 1) as usize;
            format!("{given} {}", t.dead_epithets[n])
        } else {
            given
        }
    }

    fn line(&mut self, lines: &[String]) -> String {
        if lines.is_empty() {
            return String::new();
        }
        lines[self.play_rng.below_incl(lines.len() as u32 - 1) as usize].clone()
    }

    /// A whisperer attaches itself: to a piece and its tomb, or to the
    /// district the looter is in.
    pub(crate) fn whisperer_comes(
        &mut self,
        piece: Option<(ItemId, GridPos)>,
        events: &mut Vec<Event>,
    ) -> bool {
        self.appear(piece, false, events)
    }
    pub(crate) fn appear(
        &mut self,
        piece: Option<(ItemId, GridPos)>,
        returning: bool,
        events: &mut Vec<Event>,
    ) -> bool {
        if self.haunt.is_some() || self.at_camp() || self.turn() < self.brew.salted_until {
            return false;
        }
        let here = self.player().pos;
        let zone = match piece {
            Some(_) => None,
            None => Some((here.level, self.zone_at(here))),
        };
        let name = self.dead_name();
        self.haunt = Some(Whisperer {
            name,
            pos: here,
            piece,
            zone,
            quiet: 0,
            weighed: 0,
            at_camp: false,
        });
        self.meet_voice(returning, None);
        self.place_whisperer();
        let line = self.line(&text().whispers.attach);
        events.push(Event::Message(line));
        true
    }

    /// A rite at camp sends away one that followed there.
    pub(crate) fn lay_whisperer(&mut self, events: &mut Vec<Event>) {
        if let Some((item, _)) = self.haunt.as_ref().and_then(|h| h.piece) {
            self.origins.retain(|o| o.item != item);
        }
        self.whisperer_goes(events);
    }

    pub(crate) fn whisperer_goes(&mut self, events: &mut Vec<Event>) {
        if self.haunt.take().is_some() {
            self.pause_voice();
            let line = self.line(&text().whispers.leave);
            events.push(Event::Message(line));
        }
    }

    /// Sets the whisperer at the edge of the light: the nearest tile in
    /// plain view that is not brightly lit, and of those the one nearest
    /// to where it stood. In the dark that is at the looter's shoulder.
    fn place_whisperer(&mut self) {
        let Some(was) = self.haunt.as_ref().map(|h| h.pos) else {
            return;
        };
        let here = self.player().pos;
        let close =
            self.fear() == crate::dread::Fear::Haunted && (self.turn() / 4).is_multiple_of(9);
        let mut best = None;
        for dy in -10..=10 {
            for dx in -10..=10 {
                let p = here.offset(dx, dy);
                if p == here || (!p.is_adjacent(here) && !self.is_visible(p)) {
                    continue;
                }
                let walkable = self.levels[p.level]
                    .cell(p.x, p.y)
                    .is_some_and(|c| c.tile.is_walkable());
                if !walkable || self.actor_at(p).is_some() {
                    continue;
                }
                // A sealed, fully lit room may have no dim tile. Stand at
                // its far edge instead of hiding underneath the looter.
                let bright = !close && self.sight().brightness(p) > DIM_LIGHT;
                let key = (
                    bright,
                    if bright {
                        u32::MAX - here.distance(p)
                    } else {
                        here.distance(p)
                    },
                    if was.level == p.level {
                        was.distance(p)
                    } else {
                        0
                    },
                );
                if best.is_some_and(|(k, _)| k <= key) {
                    continue;
                }
                let clear = path::line_clear((here.x, here.y), (p.x, p.y), |x, y| {
                    self.blocks_sight(GridPos::new(here.level, x, y))
                });
                if clear {
                    best = Some((key, p));
                }
            }
        }
        if let (Some((_, p)), Some(h)) = (best, self.haunt.as_mut()) {
            h.pos = p;
        }
    }

    /// One turn of being followed.
    pub(crate) fn haunt_turn(&mut self, events: &mut Vec<Event>) {
        let Some(h) = self.haunt.as_mut() else {
            return;
        };
        if h.at_camp {
            return;
        }
        h.quiet += 1;
        h.weighed += 1;
        let (quiet, weighed) = (h.quiet, h.weighed);
        if weighed >= FOLLOW_DREAD_EVERY && self.whisperers_are_company() {
            // Bound, or kin to the marked: it follows and weighs nothing.
            if let Some(h) = self.haunt.as_mut() {
                h.weighed = 0;
            }
        } else if weighed >= FOLLOW_DREAD_EVERY {
            if let Some(h) = self.haunt.as_mut() {
                h.weighed = 0;
            }
            events.push(Event::Message(
                "It is still there, a step beyond the light. It does not tire.".into(),
            ));
            self.add_dread(1, events);
        }
        if quiet >= WHISPER_EVERY[self.fear() as usize] {
            if let Some(h) = self.haunt.as_mut() {
                h.quiet = 0;
            }
            if !self.muted() && !self.volunteer(events) {
                self.whisper(events);
            }
        }
    }

    /// After every action: whether a carried piece is wanted, where the
    /// whisperer stands, and whether it has had what it wanted.
    pub(crate) fn haunt_settle(&mut self, events: &mut Vec<Event>) {
        if self.over.is_some() {
            return;
        }
        let carried = self.carried_items();
        // A piece carried off for the first time may be wanted back.
        let fresh: Vec<usize> = self
            .origins
            .iter()
            .enumerate()
            .filter(|(_, o)| o.wanted.is_none() && carried.contains(&o.item))
            .map(|(n, _)| n)
            .collect();
        for n in fresh {
            let wanted = self.play_rng.below_incl(WANTED_ONE_IN - 1) == 0;
            self.origins[n].wanted = Some(wanted);
        }
        if self.haunt.is_none() && !self.at_camp() {
            let wanted = self
                .origins
                .iter()
                .find(|o| o.wanted == Some(true) && carried.contains(&o.item))
                .copied();
            if let Some(o) = wanted {
                self.whisperer_comes(Some((o.item, o.tomb)), events);
            }
        }
        let Some(h) = self.haunt.clone() else {
            return;
        };
        let here = self.player().pos;
        if self.at_camp() {
            if !h.at_camp {
                if self.haunt_home() || self.play_rng.below_incl(TO_CAMP_ONE_IN - 1) == 0 {
                    let line = self.line(&text().whispers.follows_to_camp);
                    events.push(Event::Message(line));
                    if let Some(h) = self.haunt.as_mut() {
                        h.at_camp = true;
                        h.pos = here;
                    }
                    self.place_whisperer();
                } else {
                    // The fires and the living are too much for it, and
                    // what it wanted is no longer its to want.
                    if let Some((item, _)) = h.piece {
                        self.origins.retain(|o| o.item != item);
                    }
                    self.whisperer_goes(events);
                }
            }
            return;
        }
        if h.at_camp {
            if let Some(h) = self.haunt.as_mut() {
                h.at_camp = false;
                h.pos = here;
            }
        }
        match h.piece {
            Some((item, tomb)) => {
                let back = match self.item(item).location {
                    ItemLocation::Ground(p) => p.level == tomb.level && p.distance(tomb) <= 1,
                    ItemLocation::Container(c) => self
                        .structures()
                        .any(|(_, st)| st.pos == tomb && st.container == Some(c)),
                    _ => false,
                };
                if back && self.voices.in_home_field(self.here_slot(), item) {
                    self.origins.retain(|o| o.item != item);
                    events.push(Event::Message(format!(
                        "You lay the {} back where it was given.",
                        self.item(item).display_name()
                    )));
                    self.returned_goods();
                    self.whisperer_goes(events);
                    let p = self.player_mut();
                    p.dread = (p.dread - RETURN_RELIEF).max(0);
                    return;
                }
                if !carried.contains(&item) {
                    // It stays with what is its own.
                    self.whisperer_goes(events);
                    return;
                }
            }
            None => {
                // Passages between districts belong to no one: it keeps
                // to the first district it is led into, and stops at the
                // door of the next.
                let now = (here.level, self.zone_at(here));
                match h.zone {
                    Some(z) if z.0 != now.0 || (z.1 != 0 && now.1 != 0 && z.1 != now.1) => {
                        self.whisperer_goes(events);
                        return;
                    }
                    Some(z) if z.1 == 0 && now.1 != 0 => {
                        if let Some(h) = self.haunt.as_mut() {
                            h.zone = Some(now);
                        }
                    }
                    _ => {}
                }
            }
        }
        self.place_whisperer();
    }

    // ---- what it says ---------------------------------------------------

    fn dir_to(&self, to: GridPos) -> String {
        match Dir8::toward(self.player().pos, to) {
            Some(d) => format!("to the {}", d.name()),
            None => "under your feet".to_string(),
        }
    }

    fn wrong_dir(&mut self, to: GridPos) -> String {
        let right = Dir8::toward(self.player().pos, to);
        let n = Dir8::ALL
            .iter()
            .position(|d| Some(*d) == right)
            .unwrap_or(0);
        let turn = self.play_rng.range(3, 5) as usize;
        format!("to the {}", Dir8::ALL[(n + turn) % 8].name())
    }

    /// What there is to tell of within reach of the looter: the kind of
    /// fact, where it is, and the words for the slots.
    fn facts(&self) -> Vec<(WhisperFact, GridPos, &'static str, String)> {
        let here = self.player().pos;
        let near = |p: GridPos| p.level == here.level && p.distance(here) <= KNOWS && p != here;
        let mut out = Vec::new();
        if let Some(t) = self
            .traps
            .iter()
            .filter(|t| t.is_armed() && !t.found && near(t.pos))
            .min_by_key(|t| t.pos.distance(here))
        {
            out.push((
                WhisperFact::Trap,
                t.pos,
                "{trap}",
                format!("a {}", t.kind.name()),
            ));
        }
        if let Some((_, a)) = self
            .actors()
            .filter(|(id, a)| {
                *id != crate::actor::ActorId::PLAYER
                    && a.alive
                    && near(a.pos)
                    && !self.is_visible(a.pos)
            })
            .min_by_key(|(_, a)| a.pos.distance(here))
        {
            let name = a.kind.name();
            let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
                "an"
            } else {
                "a"
            };
            out.push((
                WhisperFact::NextRoom,
                a.pos,
                "{occupant}",
                format!("{article} {name}"),
            ));
        }
        if let Some((_, st)) = self
            .structures()
            .filter(|(_, st)| st.burial.is_some() && !st.gone && near(st.pos))
            .filter(|(_, st)| !self.is_visible(st.pos))
            .min_by_key(|(_, st)| st.pos.distance(here))
        {
            out.push((
                WhisperFact::NextRoom,
                st.pos,
                "{goods}",
                "silver in the dark".into(),
            ));
        }
        if let Some((_, st)) = self
            .structures()
            .filter(|(_, st)| {
                matches!(
                    st.kind,
                    StructureKind::Sarcophagus | StructureKind::PitGrave
                ) && !st.gone
                    && near(st.pos)
                    && st.burial.is_some_and(|b| b.lying.is_some())
            })
            .min_by_key(|(_, st)| st.pos.distance(here))
        {
            let awake = st.burial.is_some_and(|b| b.lying == Some(Lying::Restless));
            out.push((
                WhisperFact::Restless,
                st.pos,
                if awake { "awake" } else { "sleeps" },
                format!("The tomb {}", self.dir_to(st.pos)),
            ));
        }
        if let Some((_, st)) = self
            .structures()
            .filter(|(_, st)| st.hidden && !st.gone && near(st.pos))
            .min_by_key(|(_, st)| st.pos.distance(here))
        {
            let fact = match st.kind {
                StructureKind::Flagstone | StructureKind::Niche => WhisperFact::Cache,
                _ => WhisperFact::SecretDoor,
            };
            out.push((fact, st.pos, "", String::new()));
        }
        // The way up, if it is near enough to know.
        let level = &self.levels[here.level];
        let mut up: Option<GridPos> = None;
        for dy in -(KNOWS as i32)..=KNOWS as i32 {
            for dx in -(KNOWS as i32)..=KNOWS as i32 {
                let p = here.offset(dx, dy);
                if level
                    .cell(p.x, p.y)
                    .is_some_and(|c| c.tile == Tile::StairsUp)
                    && up.is_none_or(|u| p.distance(here) < u.distance(here))
                    && p != here
                {
                    up = Some(p);
                }
            }
        }
        if let Some(p) = up {
            out.push((WhisperFact::WayOut, p, "", String::new()));
        }
        out
    }

    /// A hint about the place: true as the field stands, or false.
    fn hint(&mut self, truly: bool) -> Option<String> {
        let facts = self.facts();
        if facts.is_empty() {
            return None;
        }
        let (fact, at, slot, word) =
            facts[self.play_rng.below_incl(facts.len() as u32 - 1) as usize].clone();
        if truly
            && matches!(
                fact,
                WhisperFact::Trap | WhisperFact::SecretDoor | WhisperFact::Cache
            )
        {
            self.warn_about(at);
        }
        let lines: Vec<&String> = text()
            .whispers
            .hints
            .iter()
            .filter(|h| h.fact == fact)
            .map(|h| &h.text)
            .filter(|t| match (fact, slot) {
                // A tomb that is awake is said to be awake, unless the
                // whisper is a lie.
                (WhisperFact::Restless, state) => {
                    let says_awake = t.contains("awake");
                    (state == "awake") == (says_awake == truly)
                }
                (WhisperFact::NextRoom, slot) => t.contains(slot),
                _ => true,
            })
            .collect();
        if lines.is_empty() {
            return None;
        }
        let line = lines[self.play_rng.below_incl(lines.len() as u32 - 1) as usize].clone();
        let dir = if truly || fact == WhisperFact::Restless {
            self.dir_to(at)
        } else {
            self.wrong_dir(at)
        };
        let word = if fact == WhisperFact::Trap {
            word
        } else if !truly && slot == "{occupant}" {
            "nothing at all".to_string()
        } else {
            word
        };
        Some(
            line.replace("{dir}", &dir)
                .replace("{trap}", word.trim_start_matches("a "))
                .replace("{occupant}", &capital(&word))
                .replace("{goods}", &word)
                .replace("{tomb}", &word),
        )
    }

    /// Something about a looter who died here before, if any did.
    fn of_the_dead(&mut self) -> Option<String> {
        if self.past_dead.is_empty() {
            return None;
        }
        let n = self.play_rng.below_incl(self.past_dead.len() as u32 - 1) as usize;
        let (name, cause) = self.past_dead[n].clone();
        let killer = cause.rsplit_once(" by ").map(|(_, k)| capital(k));
        let lines: Vec<&String> = text()
            .whispers
            .past_death
            .iter()
            .filter(|l| !l.contains("{place}") && (killer.is_some() || !l.contains("{killer}")))
            .collect();
        if lines.is_empty() {
            return None;
        }
        let line = lines[self.play_rng.below_incl(lines.len() as u32 - 1) as usize].clone();
        let dir = format!(
            "to the {}",
            Dir8::ALL[self.play_rng.below_incl(7) as usize].name()
        );
        Some(
            line.replace("{dead_pc}", &name)
                .replace("{killer}", killer.as_deref().unwrap_or(""))
                .replace("{dir}", &dir),
        )
    }

    /// The whisperer speaks, by a d6: a true thing, a false one, its
    /// name, the past, or nothing.
    pub fn whisper(&mut self, events: &mut Vec<Event>) -> Said {
        let Some(h) = self.haunt.clone() else {
            return Said::Nothing;
        };
        let haunted = self.fear() == crate::dread::Fear::Haunted;
        let roll = self.play_rng.range(1, 6);
        let (line, said) = match roll {
            1..=3 => {
                let truth = self.voice_truth(roll == 1 || (roll == 2 && !haunted));
                (
                    self.hint(truth),
                    if truth { Said::True } else { Said::False },
                )
            }
            4 => {
                let line = match h.piece {
                    Some((item, _)) if self.play_rng.percent(50) => self
                        .line(&text().whispers.stolen)
                        .replace("{item}", &self.item(item).plain_name()),
                    _ => self.voice_murmur(&text().whispers.owner),
                };
                (Some(line.replace("{dead}", &h.name)), Said::Other)
            }
            5 => (self.of_the_dead(), Said::Other),
            _ if haunted => (Some(self.line(&text().whispers.high_dread)), Said::Other),
            _ => (None, Said::Other),
        };
        // With nothing to tell of, it only murmurs; a six is silence.
        let (line, said) = match line {
            Some(line) => (line, said),
            None if roll == 6 => return Said::Nothing,
            None => (self.voice_murmur(&text().whispers.murmur), Said::Other),
        };
        events.push(Event::Whisper(line));
        self.voice_spoke(false, false);
        if said == Said::Other {
            return said;
        }
        // Voice for the dead: one who knows the dead's voice knows a lie.
        if self.perk(crate::perk::Perk::VoiceForTheDead) {
            self.voice_spoke(said == Said::False, true);
            let key = if said == Said::True {
                "whisper_true"
            } else {
                "whisper_false"
            };
            events.push(Event::Message(crate::perk::words().say(key, &[])));
            return said;
        }
        // Whether to believe it: the better of Lore and Empathy.
        let character = self.player().character.clone();
        let skill = if character.skill(Skill::Lore) >= character.skill(Skill::Empathy) {
            Skill::Lore
        } else {
            Skill::Empathy
        };
        let result = check::check(
            &mut self.play_rng,
            &character,
            skill,
            Difficulty::Standard,
            Vec::new(),
        );
        let knows = result.success;
        self.voice_spoke(said == Said::False, knows);
        events.push(Event::Check(result));
        events.push(Event::Message(
            match (knows, said) {
                (false, _) => "You cannot tell whether to believe it.",
                (true, Said::True) => "You judge that it spoke true.",
                (true, _) => "You judge that it lied.",
            }
            .into(),
        ));
        said
    }

    /// A whisper with no whisperer: what the shaken hear.
    pub(crate) fn faint_whisper(&mut self, events: &mut Vec<Event>) {
        let line = self.line(&text().whispers.murmur);
        events.push(Event::Whisper(line));
    }

    /// A sound that is not there, written like one that is.
    pub(crate) fn false_sound(&mut self, events: &mut Vec<Event>) {
        let dir = Dir8::ALL[self.play_rng.below_incl(7) as usize];
        let line = self.line(&text().whispers.false_sounds);
        events.push(Event::Message(
            line.replace("{dir}", &format!("to the {}", dir.name())),
        ));
    }

    /// Where the whisperer is to be seen, if it is: at the edge of the
    /// light, or at the shoulder in the dark.
    pub fn whisperer_in_view(&self) -> Option<GridPos> {
        self.haunt
            .as_ref()
            .filter(|h| h.pos.level == self.player().pos.level && h.pos != self.player().pos)
            .filter(|h| self.is_visible(h.pos) || h.pos.is_adjacent(self.player().pos))
            .map(|h| h.pos)
    }
}

fn capital(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::actor::ActorKind;
    use crate::ai::State;
    use crate::background::Background;
    use crate::entity::ItemKind;
    use crate::loot::Find;

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn hall() -> World {
        let rows: &[&str] = &[
            "####################",
            "#..................#",
            "#@.................#",
            "#..................#",
            "####################",
        ];
        let mut w = World::from_rows(rows, Background::Thief, 3);
        w.no_wandering = true;
        w
    }

    fn said(events: &[Event], what: &str) -> bool {
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(what)))
    }

    fn whispers(events: &[Event]) -> Vec<String> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Whisper(w) => Some(w.clone()),
                _ => None,
            })
            .collect()
    }

    fn light_up(w: &mut World) {
        let torch = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Torch)
            .expect("a thief carries a torch");
        w.perform(Action::Interact(
            crate::world::InteractionTarget::Item(torch),
            crate::world::Interaction::Light,
        ));
    }

    #[test]
    fn a_voice_for_the_dead_knows_its_lies_without_a_roll() {
        let mut w = hall();
        while w.player().character.skill(Skill::Empathy) < 6 {
            w.player_mut().character.raise_skill(Skill::Empathy);
        }
        light_up(&mut w);
        let ghoul = w.spawn_actor(ActorKind::Ghoul, at(17, 2)).unwrap();
        w.actors[ghoul.0 as usize].mind.state = State::Dormant;
        w.whisperer_comes(None, &mut Vec::new());
        let (mut truths, mut lies) = (0, 0);
        for _ in 0..60 {
            let mut events = Vec::new();
            let what = w.whisper(&mut events);
            assert!(!events.iter().any(|e| matches!(e, Event::Check(_))));
            match what {
                Said::True => {
                    assert!(said(&events, "That was true"));
                    truths += 1;
                }
                Said::False => {
                    assert!(said(&events, "That was a lie"));
                    lies += 1;
                }
                _ => {}
            }
        }
        assert!(truths > 3 && lies > 3, "{truths} true, {lies} false");
    }

    #[test]
    fn it_keeps_to_the_edge_of_the_light_and_comes_close_in_the_dark() {
        let mut w = hall();
        w.player_mut().pos = at(8, 2);
        w.refresh_sight();
        let mut events = Vec::new();
        assert!(w.whisperer_comes(None, &mut events));
        assert!(!events.is_empty());
        // In the dark it is at the looter's shoulder.
        assert!(w.whisperer().unwrap().pos.is_adjacent(at(8, 2)));
        light_up(&mut w);
        w.perform(Action::Wait);
        let pos = w.whisperer().unwrap().pos;
        assert!(!pos.is_adjacent(at(8, 2)), "it backs out of the light");
        assert!(w.sight().brightness(pos) <= DIM_LIGHT);
        // And it keeps its distance as the looter walks.
        let far = pos.distance(at(8, 2));
        for _ in 0..4 {
            w.perform(Action::Move(Dir8::E));
        }
        let now = w.whisperer().unwrap().pos;
        assert_eq!(now.distance(w.player().pos), far);
        assert_ne!(now, pos);
    }

    #[test]
    fn being_followed_weighs_on_the_nerve_and_it_speaks_about_every_hundred_turns() {
        let mut w = hall();
        light_up(&mut w);
        w.whisperer_comes(None, &mut Vec::new());
        let mut heard = 0;
        let turns = 1000;
        for _ in 0..turns {
            let events = w.perform(Action::Wait);
            heard += whispers(&events).len();
            w.player_mut().dread = w.player().dread.min(3);
            // Torches burn out; this is about the ghost.
            if let Some(torch) = w.carried_light() {
                w.items[torch.0 as usize].fuel = 300;
            }
        }
        // Ten chances, one in six of them silence.
        assert!(
            (5..=10).contains(&heard),
            "{heard} whispers in {turns} turns"
        );
        assert!(w.player().dread > 0);
    }

    #[test]
    fn its_hints_are_of_the_real_place_and_its_lies_point_elsewhere() {
        let mut w = hall();
        light_up(&mut w);
        w.player_mut().pos = at(2, 2);
        let ghoul = w.spawn_actor(ActorKind::Ghoul, at(17, 2)).unwrap();
        w.actors[ghoul.0 as usize].mind.state = State::Dormant;
        w.refresh_sight();
        assert!(!w.is_visible(at(17, 2)));
        w.whisperer_comes(None, &mut Vec::new());
        let mut truths = 0;
        let mut lies = 0;
        for _ in 0..40 {
            let t = w.hint(true).expect("there is a ghoul to tell of");
            assert!(!t.contains('{'), "{t}");
            if t.contains("ghoul") {
                assert!(t.contains("A ghoul"));
                if t.contains("to the") {
                    assert!(t.contains("to the east"), "{t}");
                    truths += 1;
                }
            }
            let f = w.hint(false).expect("and to lie about");
            assert!(!f.contains('{'), "{f}");
            assert!(!f.contains("to the east"), "{f}");
            lies += 1;
        }
        assert!(truths > 0 && lies > 0);
    }

    #[test]
    fn a_whisper_distinguishes_wall_caches_from_doors_without_opening_them() {
        for (kind, fact) in [
            (StructureKind::Niche, WhisperFact::Cache),
            (StructureKind::Flagstone, WhisperFact::Cache),
            (StructureKind::SecretDoor, WhisperFact::SecretDoor),
        ] {
            let mut w = hall();
            let id = w.spawn_structure(kind, at(1, 0));
            w.structures[id.0 as usize].hidden = true;
            assert_eq!(w.facts()[0].0, fact);
            assert!(w.hint(true).unwrap().contains("to the north"));
            assert!(w.structure(id).hidden);
        }
    }

    #[test]
    fn a_wanted_piece_brings_one_that_follows_until_it_is_laid_back() {
        let mut found = false;
        for seed in 0..30 {
            let mut w = hall();
            w.play_rng = crate::rng::Rng::new(seed);
            light_up(&mut w);
            let tomb = w.spawn_structure(StructureKind::Sarcophagus, at(3, 2));
            let mut torc = Find::plain(ItemKind::Torc);
            torc.notable = true;
            w.stock(tomb, vec![torc]);
            let piece = w.origins[0].item;
            assert_eq!(w.origins[0].tomb, at(3, 2));
            let pack = w.player_bag().unwrap();
            w.detach(piece);
            w.reattach(piece, ItemLocation::Container(pack), None);
            w.perform(Action::Wait);
            if w.whisperer().is_none() {
                assert_eq!(w.origins[0].wanted, Some(false));
                continue;
            }
            found = true;
            assert_eq!(w.whisperer().unwrap().piece, Some((piece, at(3, 2))));
            // It follows anywhere while the piece is carried.
            w.player_mut().pos = at(15, 2);
            w.perform(Action::Wait);
            assert!(w.whisperer().is_some());
            // Laid back by the tomb, it goes and takes some dread with it.
            w.player_mut().pos = at(4, 2);
            w.player_mut().dread = 5;
            w.detach(piece);
            w.reattach(piece, ItemLocation::Ground(at(4, 2)), None);
            let events = w.perform(Action::Wait);
            assert!(said(&events, "back where it was given"));
            assert!(w.whisperer().is_none());
            assert_eq!(w.player().dread, 5 - RETURN_RELIEF);
            // And the piece is no longer wanted by anyone.
            w.detach(piece);
            w.reattach(piece, ItemLocation::Container(pack), None);
            w.perform(Action::Wait);
            assert!(w.whisperer().is_none());
        }
        assert!(found, "one piece in three is wanted back");
    }

    #[test]
    fn one_that_came_wandering_stops_at_the_door_of_the_next_district() {
        let mut w = hall();
        light_up(&mut w);
        for y in 0..5 {
            for x in 0..20 {
                // A passage of no one's between two districts.
                let zone = match x {
                    0..=7 => 1,
                    8..=11 => 0,
                    _ => 2,
                };
                w.levels[1].set_zone(x, y, zone);
            }
        }
        w.whisperer_comes(None, &mut Vec::new());
        assert_eq!(w.whisperer().unwrap().zone, Some((1, 1)));
        for _ in 0..10 {
            w.perform(Action::Move(Dir8::E));
        }
        assert!(w.whisperer().is_some(), "it follows through the passage");
        let events = w.perform(Action::Move(Dir8::E));
        assert_eq!(w.zone_at(w.player().pos), 2);
        assert!(w.whisperer().is_none());
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if text().whispers.leave.contains(m))));
    }

    #[test]
    fn one_in_six_follows_to_camp_and_spoils_the_night_until_it_is_laid() {
        let mut stayed = 0;
        for seed in 0..120 {
            let mut w = hall();
            w.play_rng = crate::rng::Rng::new(seed);
            w.whisperer_comes(None, &mut Vec::new());
            // The trail home, for the purpose of this test.
            w.camp.level = Some(1);
            w.perform(Action::Wait);
            match w.whisperer() {
                None => {}
                Some(h) => {
                    assert!(h.at_camp);
                    stayed += 1;
                    let dread = w.player().dread;
                    for _ in 0..FOLLOW_DREAD_EVERY * 2 {
                        w.perform(Action::Wait);
                    }
                    assert_eq!(w.player().dread, dread, "it only waits there");
                    w.lay_whisperer(&mut Vec::new());
                    assert!(w.whisperer().is_none());
                }
            }
        }
        assert!(
            (8..=35).contains(&stayed),
            "{stayed} of 120 followed to camp"
        );
    }

    #[test]
    fn it_says_its_name_and_remembers_those_who_died_here() {
        let mut w = hall();
        light_up(&mut w);
        w.remember_the_dead(vec![(
            "Branwyn the Quiet".into(),
            "Bled out after being struck down by a ghoul".into(),
        )]);
        w.whisperer_comes(None, &mut Vec::new());
        let name = w.whisperer().unwrap().name.clone();
        assert!(text()
            .dead_given
            .iter()
            .any(|g| name.starts_with(g.as_str())));
        let mut named = false;
        let mut past = false;
        for _ in 0..200 {
            let mut events = Vec::new();
            w.whisper(&mut events);
            for line in whispers(&events) {
                assert!(!line.contains('{') && !line.contains('['), "{line}");
                named |= line.contains(&name);
                past |= line.contains("Branwyn the Quiet");
            }
        }
        assert!(named && past);
    }
}
