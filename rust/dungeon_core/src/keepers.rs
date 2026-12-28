//! The Sealkeepers (part 13b): three in grey who come to camp with the
//! second act, hand out seal-stones, and trust the looter as far as the
//! looter shuts what was opened and shows them the sorceress's letters.
//!
//! Numbers are in `data/keepers.ron`, words in `data/text/keepers.ron`.
//! What they know of the looter goes with the story, in `Story.keepers`.

use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::camp::{Deal, Offer, Trader};
use crate::entity::{ItemId, ItemKind, OpenState, StructureId, StructureKind};
#[cfg(test)]
use crate::field::CRYPTS;
use crate::field::SURFACE;
use crate::gen::MoundState;
use crate::geom::GridPos;
use crate::task::Job;
use crate::world::{Event, World};

/// The numbers of `data/keepers.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeepersRules {
    pub stones_per_visit: u8,
    pub most_sealed: u8,
    pub most_letters: u8,
    pub broken_cost: u8,
    pub letter_strength: u8,
    pub seal_turns: u32,
    pub seal_stamina: u32,
    pub mark_trust: u8,
}

/// The words of `data/text/keepers.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeepersText {
    pub trust: Vec<Vec<String>>,
    pub stones_label: String,
    pub stones_offer: String,
    pub stones_none: String,
    pub stones_done: String,
    pub letter_label: String,
    pub letter_offer: String,
    pub letter_costs: String,
    pub letter_none: String,
    pub letter_done: Vec<String>,
    pub letter_felt: String,
    pub seal_use: String,
    pub seal_here: String,
    pub seal_where: String,
    pub seal_begin: String,
    pub seal_done: String,
    pub seal_broken: String,
    pub seal_name: String,
    pub seal_examine: String,
    pub seal_unfinished: String,
    pub false_tomb: String,
    pub marked: String,
}

impl KeepersText {
    fn fill(&mut self) {
        let fix = |s: &mut String| *s = crate::text::fill(s);
        for list in &mut self.trust {
            list.iter_mut().for_each(fix);
        }
        self.letter_done.iter_mut().for_each(fix);
        for s in [
            &mut self.stones_offer,
            &mut self.stones_done,
            &mut self.letter_offer,
            &mut self.letter_costs,
            &mut self.seal_here,
            &mut self.seal_done,
            &mut self.seal_examine,
        ] {
            fix(s);
        }
    }
}

/// What the keepers know of the looter. It goes with the story.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keepers {
    /// The mounds sealed with their stones: the field, and the mound's
    /// place in it.
    pub sealed: Vec<(u16, u16)>,
    /// Their seals the looter has broken.
    pub broken: u8,
    /// Her letters shown to them, by fragment id.
    pub letters: Vec<String>,
    /// The visit to camp they last gave stones on, and how many.
    pub stones_visit: u32,
    pub stones_given: u8,
    /// The fields whose robbed mounds they have marked on the map.
    pub marked: Vec<u16>,
    /// Her letters they gave the looter, which are theirs already, and the
    /// visit they last gave one on.
    pub handed: Vec<String>,
    pub letter_visit: Option<u32>,
    /// How often the looter has asked them about her.
    pub spoken: u8,
}

pub fn parse(rules: &str, words: &str) -> Result<(KeepersRules, KeepersText), String> {
    let at = |file: &str, e: ron::error::SpannedError| {
        format!(
            "{file}, line {}, column {}: {}",
            e.span.start.line, e.span.start.col, e.code
        )
    };
    let r: KeepersRules = ron::from_str(rules).map_err(|e| at("data/keepers.ron", e))?;
    let t: KeepersText = ron::from_str(words).map_err(|e| at("data/text/keepers.ron", e))?;
    if r.stones_per_visit == 0 || r.seal_turns == 0 {
        return Err("data/keepers.ron: they must give stones, and setting one takes time".into());
    }
    if r.most_sealed + r.most_letters != 6 {
        return Err("data/keepers.ron: sealing and letters must make up a trust of six".into());
    }
    if t.trust.len() != 4 || t.trust.iter().any(|l| l.is_empty()) || t.letter_done.is_empty() {
        return Err(
            "data/text/keepers.ron: four greetings by trust, each with words, and words for a letter handed over"
                .into(),
        );
    }
    Ok((r, t))
}

static KEEPERS: OnceLock<(KeepersRules, KeepersText)> = OnceLock::new();

fn keepers_data() -> &'static (KeepersRules, KeepersText) {
    KEEPERS.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let from_disk = cfg!(debug_assertions) && root.join("keepers.ron").exists();
        let read = |name: &str, built_in: &str| {
            if from_disk {
                std::fs::read_to_string(root.join(name)).unwrap_or_else(|_| built_in.to_string())
            } else {
                built_in.to_string()
            }
        };
        let rules = read("keepers.ron", include_str!("../../../data/keepers.ron"));
        let words = read(
            "text/keepers.ron",
            include_str!("../../../data/text/keepers.ron"),
        );
        let (r, mut t) =
            parse(&rules, &words).unwrap_or_else(|e| panic!("The game's data does not load. {e}"));
        t.fill();
        (r, t)
    })
}

pub fn rules() -> &'static KeepersRules {
    &keepers_data().0
}

pub fn words() -> &'static KeepersText {
    &keepers_data().1
}

impl World {
    /// Whether the Sealkeepers have come to camp.
    pub fn keepers_here(&self) -> bool {
        self.tells_story() && self.story.has("counter_offer") && self.keepers_stay()
    }

    /// Pitches their tent and seats them, once they have come. Safe to
    /// call again.
    pub(crate) fn pitch_keepers_tent(&mut self) {
        if !self.keepers_here() {
            return;
        }
        let Some(level) = self.camp.level else {
            return;
        };
        if self
            .structures()
            .any(|(_, s)| s.kind == StructureKind::CampFolk(Trader::Keepers) && !s.gone)
        {
            return;
        }
        let Some(plot) = crate::data::data()
            .camp
            .plots
            .iter()
            .find(|p| p.site == crate::settlement::Site::Keepers)
        else {
            return;
        };
        // A story beat can fire with the player on the pitch. Wait until
        // the next clear turn, so canvas never closes around an occupant.
        let here = self.player().pos;
        if here.level == level && crate::camp::keepers_tile(here.x, here.y) {
            return;
        }
        for (dy, row) in plot.plan().rows.iter().enumerate() {
            for (dx, ch) in row.chars().enumerate() {
                let kind = match ch {
                    'G' => StructureKind::Building(crate::camp::Building::GreyTent),
                    'g' => StructureKind::CampFolk(Trader::Keepers),
                    '.' => continue,
                    _ => StructureKind::BuildingPart,
                };
                self.spawn_structure(
                    kind,
                    GridPos::new(level, plot.x + dx as i32, plot.y + dy as i32),
                );
            }
        }
    }

    /// Their trust, worked out again from what the looter has done.
    pub(crate) fn reckon_trust(&mut self) {
        let r = rules();
        let k = &self.story.keepers;
        let earned = (k.sealed.len() as i32).min(r.most_sealed as i32)
            + (k.letters.len() as i32).min(r.most_letters as i32)
            - k.broken as i32 * r.broken_cost as i32;
        // Nothing is owed to one who fought them in the last hall.
        self.story.trust = if self.keepers_fought() {
            0
        } else {
            earned.clamp(0, 6) as u8
        };
    }

    /// Their greeting, by how far they trust the looter.
    pub(crate) fn keepers_greeting(&mut self) -> String {
        let band = match self.story.trust {
            0..=1 => 0,
            2..=3 => 1,
            4..=5 => 2,
            _ => 3,
        };
        let lines = &words().trust[band];
        lines[self.play_rng.below_incl(lines.len() as u32 - 1) as usize].clone()
    }

    /// The letters of hers the looter has read and not yet shown them.
    fn letters_unshown(&self) -> Vec<String> {
        let k = &self.story.keepers;
        crate::threads::fragments_of(crate::threads::Thread::Letters)
            .map(|f| &f.id)
            .filter(|id| self.lore.journal.contains(id))
            .filter(|id| !k.letters.contains(id) && !k.handed.contains(id))
            .cloned()
            .collect()
    }

    fn stones_left(&self) -> u8 {
        let k = &self.story.keepers;
        let given = if k.stones_visit == self.camp.visit {
            k.stones_given
        } else {
            0
        };
        rules().stones_per_visit.saturating_sub(given)
    }

    /// Their list in the grey tent.
    pub(crate) fn keeper_offers(&self) -> Vec<Offer> {
        if !self.keepers_here() {
            return Vec::new();
        }
        let t = words();
        let left = self.stones_left();
        let mut out = vec![Offer {
            label: t.stones_label.clone(),
            price: None,
            deal: Deal::SealStones,
            live: left > 0,
            note: if left > 0 {
                t.stones_offer.replace("{n}", &left.to_string())
            } else {
                t.stones_none.clone()
            },
        }];
        let unshown = !self.letters_unshown().is_empty();
        out.push(Offer {
            label: t.letter_label.clone(),
            price: None,
            deal: Deal::Letter,
            live: unshown,
            note: if !unshown {
                t.letter_none.clone()
            } else if self.story.open.is_some() {
                t.letter_costs.clone()
            } else {
                t.letter_offer.clone()
            },
        });
        out
    }

    /// They hand over this visit's stones.
    pub(crate) fn take_seal_stones(&mut self, events: &mut Vec<Event>) -> bool {
        let left = self.stones_left();
        if !self.keepers_here() || left == 0 {
            return false;
        }
        let mut given = 0;
        for _ in 0..left {
            let mut find = crate::loot::Find::plain(ItemKind::SealStone);
            find.count = 1;
            if self.hand(find, events).is_some() {
                given += 1;
            }
        }
        if given == 0 {
            return false;
        }
        let visit = self.camp.visit;
        let k = &mut self.story.keepers;
        if k.stones_visit != visit {
            k.stones_visit = visit;
            k.stones_given = 0;
        }
        k.stones_given += given;
        events.push(Event::Message(
            words().stones_done.replace("{n}", &given.to_string()),
        ));
        true
    }

    /// The looter shows them one of her letters.
    pub(crate) fn hand_over_letter(&mut self, events: &mut Vec<Event>) -> bool {
        if !self.keepers_here() {
            return false;
        }
        let Some(letter) = self.letters_unshown().into_iter().next() else {
            return false;
        };
        let t = words();
        let n = self.story.keepers.letters.len() % t.letter_done.len();
        events.push(Event::Message(t.letter_done[n].clone()));
        self.story.keepers.letters.push(letter);
        // She knows, while the looter still runs her errands.
        if self.story.open.is_some() {
            let s = &mut self.story.strength;
            *s = s.saturating_sub(rules().letter_strength);
            events.push(Event::Message(t.letter_felt.clone()));
            let by = crate::leads::rules().buyer.letter;
            self.warm(crate::talk::Who::Sorceress, by, events);
        }
        self.reckon_trust();
        true
    }

    // ---- seals -------------------------------------------------------------

    /// Whether a mound of the field in hand is sealed with their stone.
    pub fn keeper_sealed(&self, m: usize) -> bool {
        let slot = self.here_slot();
        self.story
            .keepers
            .sealed
            .iter()
            .any(|(s, n)| *s == slot && *n as usize == m)
    }

    /// Whether a place lies in the crypt of a mound sealed with their
    /// stone.
    pub(crate) fn in_sealed_mound(&self, pos: GridPos) -> bool {
        if !self.is_crypt_level(pos.level) || self.story.keepers.sealed.is_empty() {
            return false;
        }
        self.zone_sealed(self.zone_at(pos))
    }

    /// Whether a zone of the crypts is a mound sealed with their stone.
    pub(crate) fn zone_sealed(&self, zone: u16) -> bool {
        zone != 0
            && (0..self.mounds.len())
                .any(|m| self.keeper_sealed(m) && self.zone_at(self.mounds[m].0) == zone)
    }

    /// The mound whose mouth a seal stands in.
    fn mound_at_mouth(&self, at: GridPos) -> Option<usize> {
        self.mounds.iter().position(|(mouth, _)| *mouth == at)
    }

    /// Whether a seal stands finished.
    pub(crate) fn seal_is_set(&self, id: StructureId) -> bool {
        self.mound_at_mouth(self.structure(id).pos)
            .is_some_and(|m| self.keeper_sealed(m))
    }

    /// The open mound whose mouth the looter stands at or beside, that a
    /// seal-stone could shut.
    pub fn seal_spot(&self) -> Option<usize> {
        let here = self.player().pos;
        if here.level != SURFACE {
            return None;
        }
        (0..self.mounds.len()).find(|m| {
            let (mouth, state) = self.mounds[*m];
            (mouth == here || mouth.is_adjacent(here))
                && state != MoundState::Collapsed
                && !self.keeper_sealed(*m)
                && self.levels[SURFACE]
                    .cell(mouth.x, mouth.y)
                    .is_some_and(|c| c.structures.iter().all(|s| self.structure(*s).gone))
                && self.actors().all(|(_, a)| !a.alive || a.pos != mouth)
        })
    }

    /// The row a seal-stone shows on the list of things to use.
    pub(crate) fn seal_label(&self) -> (String, String, bool) {
        let t = words();
        match self.seal_spot() {
            Some(_) => (t.seal_use.clone(), t.seal_here.clone(), true),
            None => (t.seal_use.clone(), t.seal_where.clone(), false),
        }
    }

    /// Sets a seal-stone in the mouth beside the looter and starts the
    /// work of seating it.
    pub(crate) fn set_seal(&mut self, stone: ItemId, events: &mut Vec<Event>) -> u32 {
        let Some(m) = self.seal_spot() else {
            events.push(Event::Message(words().seal_where.clone()));
            return cost::FREE;
        };
        let mouth = self.mounds[m].0;
        if self.player().pos == mouth {
            // Out of the mouth first: the stone goes where they stood.
            let Some(out) = crate::geom::Dir8::ALL
                .iter()
                .map(|d| mouth.offset(d.delta().0, d.delta().1))
                .find(|p| self.is_passable(*p) && self.actor_at(*p).is_none())
            else {
                events.push(Event::Message(words().seal_where.clone()));
                return cost::FREE;
            };
            self.player_mut().pos = out;
        }
        self.use_up(stone);
        let seal = self.spawn_structure(StructureKind::KeepersSeal, mouth);
        self.structures[seal.0 as usize].state = OpenState::Closed;
        events.push(Event::Message(words().seal_begin.clone()));
        self.start_task(seal, Job::SetSeal, events)
    }

    /// The stone is seated: the mound sleeps.
    pub(crate) fn seal_finished(&mut self, id: StructureId, events: &mut Vec<Event>) {
        let st = &mut self.structures[id.0 as usize];
        st.state = OpenState::Closed;
        st.work_done = 0;
        st.work_total = 0;
        let at = st.pos;
        if let Some(m) = self.mound_at_mouth(at) {
            let slot = self.here_slot();
            if !self.keeper_sealed(m) {
                self.story.keepers.sealed.push((slot, m as u16));
            }
        }
        events.push(Event::Message(words().seal_done.clone()));
        self.reckon_trust();
    }

    /// A seal of theirs broken open: they will know.
    pub(crate) fn seal_broken(&mut self, id: StructureId, events: &mut Vec<Event>) {
        let at = self.structure(id).pos;
        let was_set = self.seal_is_set(id);
        crate::noise::cue(events, crate::noise::Sound::Unseal, at);
        self.remove_structure(id);
        if let Some(m) = self.mound_at_mouth(at) {
            let slot = self.here_slot();
            self.story
                .keepers
                .sealed
                .retain(|(s, n)| !(*s == slot && *n as usize == m));
        }
        if was_set {
            self.story.keepers.broken = self.story.keepers.broken.saturating_add(1);
            events.push(Event::Message(words().seal_broken.clone()));
            self.reckon_trust();
        }
    }

    /// Once they trust the looter enough, they mark on the map the
    /// mounds of this field that robbers emptied long ago.
    pub(crate) fn keepers_mark_the_map(&mut self, events: &mut Vec<Event>) {
        if !self.keepers_here() || self.story.trust < rules().mark_trust {
            return;
        }
        let slot = self.here_slot();
        if self.story.keepers.marked.contains(&slot) {
            return;
        }
        self.story.keepers.marked.push(slot);
        let note = words().false_tomb.clone();
        let robbed: Vec<GridPos> = self
            .mounds
            .iter()
            .filter(|(_, state)| *state == MoundState::Plundered)
            .map(|(mouth, _)| *mouth)
            .collect();
        for pos in &robbed {
            self.marks.retain(|m| m.chalk || m.pos != *pos);
            self.marks.push(crate::travel::Mark {
                pos: *pos,
                chalk: false,
                text: note.clone(),
            });
        }
        if !robbed.is_empty() {
            events.push(Event::Message(words().marked.clone()));
        }
    }

    /// For the test scripts: "mouth" stands the looter beside the open
    /// mouth of the nearest mound a stone could seal; "letter" has the
    /// looter read the next of her letters. Says whether it could.
    pub fn qa_keepers(&mut self, what: &str) -> bool {
        match what {
            "mouth" => {
                let here = self.player().pos;
                let mut open: Vec<(u32, usize)> = (0..self.mounds.len())
                    .filter(|m| {
                        let (mouth, state) = self.mounds[*m];
                        state != MoundState::Collapsed
                            && !self.keeper_sealed(*m)
                            && self.levels[SURFACE]
                                .cell(mouth.x, mouth.y)
                                .is_some_and(|c| c.structures.is_empty())
                    })
                    .map(|m| {
                        let mouth = self.mounds[m].0;
                        (mouth.distance(here), m)
                    })
                    .collect();
                open.sort();
                for (_, m) in open {
                    let mouth = self.mounds[m].0;
                    let spot = crate::geom::Dir8::ALL
                        .iter()
                        .map(|d| mouth.offset(d.delta().0, d.delta().1))
                        .find(|p| {
                            self.is_passable(*p)
                                && self.actor_at(*p).is_none()
                                && self.levels[p.level]
                                    .cell(p.x, p.y)
                                    .is_some_and(|c| c.structures.is_empty())
                        });
                    if let Some(spot) = spot {
                        self.player_mut().pos = spot;
                        self.refresh_sight();
                        return true;
                    }
                }
                false
            }
            "letter" => self.qa_thread("Letters"),
            _ => false,
        }
    }

    /// How the keepers stand, for the test scripts.
    pub fn keepers_line(&self) -> String {
        let k = &self.story.keepers;
        format!(
            "here {} trust {} sealed {} broken {} letters {} stones {} strength {}",
            self.keepers_here(),
            self.story.trust,
            k.sealed.len(),
            k.broken,
            k.letters.len(),
            self.carried_count(ItemKind::SealStone),
            self.story.strength,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::camp::Trader;

    fn data_files() -> (String, String) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        (
            std::fs::read_to_string(root.join("keepers.ron")).unwrap(),
            std::fs::read_to_string(root.join("text/keepers.ron")).unwrap(),
        )
    }

    /// A practice field told as part of a region, with the keepers come.
    fn with_keepers() -> World {
        let bg = crate::background::Background::Gravedigger;
        keepers_come(World::new_practice(7, "Tess", bg.character(), Some(bg)))
    }

    /// A generated field, whose mounds have crypts of their own.
    fn field_with_keepers() -> World {
        let bg = crate::background::Background::Gravedigger;
        keepers_come(World::new_game(7, "Tess", bg.character(), Some(bg)))
    }

    fn keepers_come(mut w: World) -> World {
        w.region = Some(crate::region::Region::new(7));
        w.no_wandering = true;
        w.perform(Action::Wait);
        for b in ["buyer_unveils", "counter_offer"] {
            w.story.fired.push(b.to_string());
        }
        w.story.act = 2;
        w.perform(Action::Wait);
        w
    }

    fn deal(w: &mut World, deal: Deal) -> Vec<Event> {
        let (_, st) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::CampFolk(Trader::Keepers))
            .expect("their tent is pitched");
        let at = st.pos;
        let free = crate::geom::Dir8::ALL
            .iter()
            .map(|d| at.offset(d.delta().0, d.delta().1))
            .find(|p| w.is_passable(*p))
            .expect("somewhere to stand");
        w.player_mut().pos = free;
        w.refresh_sight();
        w.perform(Action::Deal(deal))
    }

    /// Seals the nearest open mound with a stone from the pack.
    fn seal_one(w: &mut World) -> StructureId {
        assert!(w.qa_keepers("mouth"), "an open mound");
        let stone = *w
            .carried_items()
            .iter()
            .find(|i| w.item(**i).kind == ItemKind::SealStone)
            .expect("a stone");
        let (_, _, live) = w.seal_label();
        assert!(live);
        w.perform(Action::UseItem(stone));
        let mut guard = 0;
        while w.task().is_some() && guard < 500 {
            w.perform(Action::Continue);
            guard += 1;
        }
        let m = w
            .mounds
            .iter()
            .position(|(mouth, _)| {
                w.levels[SURFACE].cell(mouth.x, mouth.y).is_some_and(|c| {
                    c.structures
                        .iter()
                        .any(|s| w.structure(*s).kind == StructureKind::KeepersSeal)
                })
            })
            .expect("a seal stands");
        let mouth = w.mounds[m].0;
        *w.levels[SURFACE]
            .cell(mouth.x, mouth.y)
            .unwrap()
            .structures
            .last()
            .unwrap()
    }

    #[test]
    fn the_keepers_files_load_and_agree() {
        let (r, t) = data_files();
        let (rules, words) = parse(&r, &t).unwrap();
        assert_eq!(rules.most_sealed + rules.most_letters, 6);
        assert_eq!(words.trust.len(), 4);
        assert!(parse(&r.replace("most_letters: 3", "most_letters: 4"), &t).is_err());
        // There are letters enough to earn their whole trust from them.
        let letters = crate::threads::fragments_of(crate::threads::Thread::Letters).count();
        assert!(letters >= rules.most_letters as usize);
    }

    #[test]
    fn they_pitch_their_tent_only_once_they_have_come() {
        let bg = crate::background::Background::Gravedigger;
        let mut w = World::new_practice(7, "Tess", bg.character(), Some(bg));
        w.region = Some(crate::region::Region::new(7));
        w.perform(Action::Wait);
        assert!(!w.keepers_here());
        assert!(!w.camp_folk().any(|(_, t)| t == Trader::Keepers));
        assert!(w.offers(Trader::Keepers).is_empty());
        let w = with_keepers();
        assert!(w.keepers_here());
        assert_eq!(
            w.camp_folk().filter(|(_, t)| *t == Trader::Keepers).count(),
            1
        );
        assert!(w
            .structures()
            .any(|(_, s)| s.kind == StructureKind::Building(crate::camp::Building::GreyTent)));
    }

    #[test]
    fn the_grey_tent_has_one_flap_and_waits_for_a_clear_pitch() {
        let bg = crate::background::Background::Gravedigger;
        let mut w = World::new_practice(7, "Tess", bg.character(), Some(bg));
        let level = w.camp().level.unwrap();
        let plot = crate::data::data()
            .camp
            .plots
            .iter()
            .find(|p| p.site == crate::settlement::Site::Keepers)
            .unwrap();
        let (x, y) = plot.outside();
        let outside = GridPos::new(level, x, y);
        let door = outside.offset(0, -1);
        w.player_mut().pos = door;
        let mut w = keepers_come(w);
        assert!(w.camp_plot(door).is_none());
        w.perform(Action::Move(crate::geom::Dir8::S));
        assert_eq!(w.player().pos, outside);
        assert!(w.covered(door));
        assert!(!w.camp_edge(outside.offset(1, 0), door));
        w.perform(Action::Move(crate::geom::Dir8::N));
        assert_eq!(w.player().pos, door);
        assert!(w.person_in_reach(Trader::Keepers));
    }

    #[test]
    fn three_stones_a_visit_and_three_more_the_next() {
        let mut w = with_keepers();
        let said = deal(&mut w, Deal::SealStones);
        assert!(said
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains("closed eye"))));
        assert_eq!(w.carried_count(ItemKind::SealStone), 3);
        let row = w
            .offers(Trader::Keepers)
            .into_iter()
            .find(|o| o.deal == Deal::SealStones)
            .unwrap();
        assert!(!row.live);
        deal(&mut w, Deal::SealStones);
        assert_eq!(w.carried_count(ItemKind::SealStone), 3);
        w.camp.visit += 1;
        deal(&mut w, Deal::SealStones);
        assert_eq!(w.carried_count(ItemKind::SealStone), 6);
        // The fence gives nothing for them.
        let stone = *w
            .carried_items()
            .iter()
            .find(|i| w.item(**i).kind == ItemKind::SealStone)
            .unwrap();
        assert!(w.bid(Trader::Fence, stone).is_none());
    }

    #[test]
    fn her_letters_earn_trust_and_cost_her_while_her_errands_are_open() {
        let mut w = with_keepers();
        let row = |w: &World| {
            w.offers(Trader::Keepers)
                .into_iter()
                .find(|o| o.deal == Deal::Letter)
                .unwrap()
        };
        assert!(!row(&w).live);
        assert!(w.qa_keepers("letter"));
        assert!(row(&w).live);
        w.story.strength = 4;
        w.story.open = None;
        deal(&mut w, Deal::Letter);
        assert_eq!(w.story().trust, 1);
        assert_eq!(w.story().strength, 4);
        assert!(!row(&w).live);
        // One of her errands open: she feels it.
        w.story.open = Some(5);
        assert!(w.qa_keepers("letter"));
        assert_eq!(row(&w).note, words().letter_costs);
        let said = deal(&mut w, Deal::Letter);
        assert!(said
            .iter()
            .any(|e| matches!(e, Event::Message(m) if *m == words().letter_felt)));
        assert_eq!(w.story().strength, 3);
        assert_eq!(w.story().trust, 2);
        // A fourth letter counts no further than three.
        assert!(w.qa_keepers("letter") && w.qa_keepers("letter"));
        deal(&mut w, Deal::Letter);
        deal(&mut w, Deal::Letter);
        assert_eq!(w.story().keepers.letters.len(), 4);
        assert_eq!(w.story().trust, 3);
        // Six letters in her thread, and no more.
        assert!(w.qa_keepers("letter") && w.qa_keepers("letter"));
        assert!(!w.qa_keepers("letter"));
    }

    #[test]
    fn a_sealed_mound_is_shut_left_alone_and_breaking_it_costs_their_trust() {
        let mut w = field_with_keepers();
        deal(&mut w, Deal::SealStones);
        let seal = seal_one(&mut w);
        let m = w
            .mounds
            .iter()
            .position(|(mouth, _)| *mouth == w.structure(seal).pos)
            .unwrap();
        assert!(w.keeper_sealed(m));
        assert!(w.seal_is_set(seal));
        assert_eq!(w.story().trust, 1);
        assert_eq!(w.carried_count(ItemKind::SealStone), 2);
        // It shuts the way in.
        assert!(w.structure(seal).blocks_movement());
        // Once set, it is only broken: not set again.
        assert!(!w.jobs_for(seal).contains(&Job::SetSeal));
        // Its crypt is never filled again, and no gang will go for it.
        let zone = w.zone_at(w.mounds[m].0);
        assert!(w.zone_sealed(zone));
        w.rooms.push(crate::restock::Room {
            level: CRYPTS as u8,
            rect: (0, 0, 3, 3),
            zone,
            lair: false,
            entered: true,
            news: None,
        });
        let mut events = Vec::new();
        w.restock(&mut events);
        assert!(!w.rooms.last().unwrap().entered);
        if !w.rivals.is_empty() {
            assert!(!w.rival_targets(0).contains(&m));
        }
        // A second and third seal, as far as the field has open mounds:
        // trust from sealing stops at three.
        let mut sealed = 1;
        while w.carried_count(ItemKind::SealStone) > 0 && w.qa_keepers("mouth") {
            seal_one(&mut w);
            sealed += 1;
        }
        assert_eq!(w.story().trust, sealed.min(3));
        // Broken with a pickaxe: three of their trust gone.
        let before = w.story().trust;
        let pick = w.player_bag().unwrap();
        w.spawn_item(
            ItemKind::Pickaxe,
            crate::entity::ItemLocation::Container(pick),
        )
        .unwrap();
        let at = w.structure(seal).pos;
        let by = crate::geom::Dir8::ALL
            .iter()
            .map(|d| at.offset(d.delta().0, d.delta().1))
            .find(|p| w.is_passable(*p) && w.actor_at(*p).is_none())
            .unwrap();
        w.player_mut().pos = by;
        w.refresh_sight();
        assert!(w.jobs_for(seal).contains(&Job::BreakCapstone));
        let mut said = Vec::new();
        said.extend(w.perform(Action::Interact(
            crate::world::InteractionTarget::Structure(seal),
            crate::world::Interaction::Work(Job::BreakCapstone),
        )));
        let mut guard = 0;
        while w.task().is_some() && guard < 500 {
            said.extend(w.perform(Action::Continue));
            guard += 1;
        }
        assert!(said
            .iter()
            .any(|e| matches!(e, Event::Message(m) if *m == words().seal_broken)));
        assert!(!w.keeper_sealed(m));
        assert_eq!(w.story().keepers.broken, 1);
        let left = w.story().keepers.sealed.len().min(3) as i32;
        assert_eq!(w.story().trust as i32, (left - 3).max(0));
        assert!(w.story().trust < before);
        assert!(w.story().trust <= 6);
    }

    #[test]
    fn at_two_they_mark_robbed_mounds_and_the_trust_beats_fire() {
        let mut w = with_keepers();
        let robbed = w
            .mounds
            .iter()
            .filter(|(_, s)| *s == MoundState::Plundered)
            .count();
        for _ in 0..2 {
            assert!(w.qa_keepers("letter"));
            deal(&mut w, Deal::Letter);
        }
        assert_eq!(w.story().trust, 2);
        w.perform(Action::Wait);
        assert!(w.story().has("keepers_mark"));
        assert!(!w.story().has("keepers_anchors"));
        let notes = w
            .marks
            .iter()
            .filter(|m| m.text == words().false_tomb)
            .count();
        assert_eq!(notes, robbed);
        // Trust of six fires the rest.
        w.story.keepers.letters.push("x".into());
        w.story.keepers.sealed = vec![(0, 0), (0, 1), (0, 2)];
        w.reckon_trust();
        assert_eq!(w.story().trust, 6);
        w.perform(Action::Wait);
        assert!(w.story().has("keepers_anchors") && w.story().has("keepers_hold"));
    }
}
