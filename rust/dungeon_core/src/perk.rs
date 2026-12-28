//! Perks: what a skill at rating 4 and at rating 6 lets a looter do
//! beyond making its rolls easier (Rules reference, the skill tables).
//!
//! A perk is had while the skill stands at its rating; there is nothing
//! to choose or buy. The rules ask [`Character::has`] or
//! [`World::perk`] where a perk changes what happens. Names, texts and
//! the lines the perks put in the log are in `data/text/perks.ron`.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::entity::{EquipSlot, ItemId, ItemKind, StructureKind};
use crate::field::CRYPTS;
use crate::geom::GridPos;
use crate::rules::{Character, Skill};
use crate::task::Job;
use crate::tile::Tile;
use crate::world::{Event, World};

/// Every perk of every skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Perk {
    BruteEntry,
    Heave,
    Riposte,
    Cleave,
    SteadyHands,
    Sapper,
    SoftStep,
    Ghost,
    QuickNock,
    Pin,
    Sidestep,
    Catlike,
    TightPack,
    Mule,
    ThickBlood,
    IronGut,
    SecondWind,
    Tireless,
    ReadTheKerb,
    KnowTheName,
    FieldRepair,
    TrapSmith,
    SteadyRite,
    SecondPrice,
    EyeForStone,
    SixthSense,
    FieldSurgeon,
    StitchTheDying,
    LastingCoat,
    NoseForIt,
    FencesFriend,
    NameYourPrice,
    Steady,
    Unbroken,
    ReadTheRoom,
    VoiceForTheDead,
}

/// The rating of a skill that brings its first perk.
pub const FIRST: u8 = 4;
/// The rating of a skill that brings its second perk.
pub const SECOND: u8 = 6;

impl Perk {
    /// In the order of the skills, the first perk of each before its
    /// second.
    pub const ALL: [Perk; 36] = [
        Self::BruteEntry,
        Self::Heave,
        Self::Riposte,
        Self::Cleave,
        Self::SteadyHands,
        Self::Sapper,
        Self::SoftStep,
        Self::Ghost,
        Self::QuickNock,
        Self::Pin,
        Self::Sidestep,
        Self::Catlike,
        Self::TightPack,
        Self::Mule,
        Self::ThickBlood,
        Self::IronGut,
        Self::SecondWind,
        Self::Tireless,
        Self::ReadTheKerb,
        Self::KnowTheName,
        Self::FieldRepair,
        Self::TrapSmith,
        Self::SteadyRite,
        Self::SecondPrice,
        Self::EyeForStone,
        Self::SixthSense,
        Self::FieldSurgeon,
        Self::StitchTheDying,
        Self::LastingCoat,
        Self::NoseForIt,
        Self::FencesFriend,
        Self::NameYourPrice,
        Self::Steady,
        Self::Unbroken,
        Self::ReadTheRoom,
        Self::VoiceForTheDead,
    ];

    /// The skill whose rating brings it.
    pub fn skill(self) -> Skill {
        let i = Self::ALL.iter().position(|p| *p == self).expect("listed");
        Skill::ALL[i / 2]
    }

    /// The rating it comes at.
    pub fn rating(self) -> u8 {
        let i = Self::ALL.iter().position(|p| *p == self).expect("listed");
        if i % 2 == 0 {
            FIRST
        } else {
            SECOND
        }
    }

    /// Its id in `data/text/perks.ron`.
    pub fn id(self) -> &'static str {
        match self {
            Self::BruteEntry => "brute_entry",
            Self::Heave => "heave",
            Self::Riposte => "riposte",
            Self::Cleave => "cleave",
            Self::SteadyHands => "steady_hands",
            Self::Sapper => "sapper",
            Self::SoftStep => "soft_step",
            Self::Ghost => "ghost",
            Self::QuickNock => "quick_nock",
            Self::Pin => "pin",
            Self::Sidestep => "sidestep",
            Self::Catlike => "catlike",
            Self::TightPack => "tight_pack",
            Self::Mule => "mule",
            Self::ThickBlood => "thick_blood",
            Self::IronGut => "iron_gut",
            Self::SecondWind => "second_wind",
            Self::Tireless => "tireless",
            Self::ReadTheKerb => "read_the_kerb",
            Self::KnowTheName => "know_the_name",
            Self::FieldRepair => "field_repair",
            Self::TrapSmith => "trap_smith",
            Self::SteadyRite => "steady_rite",
            Self::SecondPrice => "second_price",
            Self::EyeForStone => "eye_for_stone",
            Self::SixthSense => "sixth_sense",
            Self::FieldSurgeon => "field_surgeon",
            Self::StitchTheDying => "stitch_the_dying",
            Self::LastingCoat => "lasting_coat",
            Self::NoseForIt => "nose_for_it",
            Self::FencesFriend => "fences_friend",
            Self::NameYourPrice => "name_your_price",
            Self::Steady => "steady",
            Self::Unbroken => "unbroken",
            Self::ReadTheRoom => "read_the_room",
            Self::VoiceForTheDead => "voice_for_the_dead",
        }
    }

    /// Its name, as the sheet shows it.
    pub fn name(self) -> &'static str {
        &words().row(self).name
    }

    /// What it does, in a sentence.
    pub fn text(self) -> &'static str {
        &words().row(self).text
    }

    /// The perks a skill brings, the first and the second.
    pub fn of(skill: Skill) -> [Perk; 2] {
        let i = Skill::ALL.iter().position(|s| *s == skill).expect("listed");
        [Self::ALL[2 * i], Self::ALL[2 * i + 1]]
    }
}

impl Character {
    /// Whether the skill behind a perk stands at its rating.
    pub fn has(&self, perk: Perk) -> bool {
        self.skill(perk.skill()) >= perk.rating()
    }

    /// The perks this looter has, in the order of the skills.
    pub fn perks(&self) -> Vec<Perk> {
        Perk::ALL.into_iter().filter(|p| self.has(*p)).collect()
    }
}

impl World {
    /// Whether the looter has a perk.
    pub fn perk(&self, perk: Perk) -> bool {
        self.player().character.has(perk)
    }
}

/// What the perks keep track of between turns. All of it but `nocked`
/// lasts an expedition and is forgotten in camp.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PerkState {
    /// Second wind has come this expedition.
    pub wind: bool,
    /// What has been mended in the field this expedition (Field repair).
    pub mended: Vec<ItemId>,
    /// An arrow was loosed with Quick nock: a step straight after it
    /// takes no time.
    pub nocked: bool,
    /// Turns bled since the bleeding began (Thick blood).
    pub bled: u32,
    /// Mounds whose kerbs have been read this expedition, by number.
    pub kerbs: Vec<u16>,
}

/// Turns a mending in the field takes.
pub const REPAIR_TURNS: u32 = 20;
/// The best a thing is mended to away from the forge.
pub const REPAIR_BEST: crate::entity::Condition = crate::entity::Condition::Good;

/// Turns of bleeding before Thick blood stops it.
pub const THICK_BLOOD_TURNS: u32 = 10;
/// Turns a tunnel tile takes a sapper, before the Toil roll.
pub const SAPPER_TURNS: u32 = 40;
/// How close to a vault or a hand-made tomb a sapper will not dig.
pub const SAPPER_CLEAR: i32 = 2;
/// How much more a mule carries before overloaded: the burdened band
/// runs to seven quarters of the limit, not six.
pub const MULE_QUARTERS: u32 = 7;

impl World {
    /// Forgets what the perks counted this expedition, once home.
    pub(crate) fn perks_home(&mut self) {
        if self.at_camp() && self.perks != PerkState::default() {
            self.perks = PerkState::default();
        }
    }

    /// Read the kerb and Know the name: standing at a mound's mouth, the
    /// looter reads whom it was raised for and how they lie.
    pub(crate) fn read_kerbs(&mut self, events: &mut Vec<Event>) {
        let ch = &self.player().character;
        let (kerb, name) = (ch.has(Perk::ReadTheKerb), ch.has(Perk::KnowTheName));
        let here = self.player().pos;
        if !(kerb || name) || here.level != crate::field::SURFACE {
            return;
        }
        let near: Vec<usize> = (0..self.mounds.len().min(self.mound_info.len()))
            .filter(|m| {
                let at = self.mounds[*m].0;
                at.level == here.level
                    && (at == here || at.is_adjacent(here))
                    && !self.perks.kerbs.contains(&(*m as u16))
            })
            .collect();
        for m in near {
            self.perks.kerbs.push(m as u16);
            if kerb {
                let rank = self.mound_info[m].rank.name();
                events.push(Event::Message(words().say("kerb", &[("rank", rank)])));
            }
            if name {
                let key = if self.mound_restless(m) {
                    "name_restless"
                } else {
                    "name_quiet"
                };
                events.push(Event::Message(words().say(key, &[])));
            }
        }
    }

    /// Whether anything of the dead is up, or waiting to get up, in a
    /// mound's crypt: risen things or spirits about, or a coffin whose
    /// occupant lies restless.
    pub fn mound_restless(&self, m: usize) -> bool {
        let zone = self.zone_at(self.mounds[m].0);
        if zone == 0 {
            return false;
        }
        let ours = |p: GridPos| self.is_crypt_level(p.level) && self.zone_at(p) == zone;
        let dead = self.actors().any(|(id, a)| {
            id != crate::actor::ActorId::PLAYER
                && a.alive
                && ours(a.pos)
                && a.kind.stats().is_some_and(|s| {
                    matches!(
                        s.family,
                        crate::combat::Family::Risen | crate::combat::Family::Spirit
                    )
                })
        });
        dead || self.structures().any(|(_, st)| {
            ours(st.pos)
                && st
                    .burial
                    .is_some_and(|b| b.lying == Some(crate::loot::Lying::Restless))
        })
    }

    /// What Field repair could mend now: carried things of metal below
    /// good, not yet mended this expedition.
    pub fn mendable(&self) -> Vec<ItemId> {
        if !self.perk(Perk::FieldRepair) || self.at_camp() {
            return Vec::new();
        }
        self.carried_items()
            .into_iter()
            .filter(|i| {
                self.item(*i)
                    .quality
                    .is_some_and(|q| q.condition < REPAIR_BEST)
                    && !self.perks.mended.contains(i)
            })
            .collect()
    }

    /// Field repair's lines on the making screen.
    pub(crate) fn repair_rows(&self) -> Vec<crate::brew::MakeRow> {
        self.mendable()
            .into_iter()
            .map(|i| {
                let item = self.item(i);
                let next = item.quality.map_or(REPAIR_BEST, |q| {
                    crate::entity::Condition::ALL[q.condition as usize + 1]
                });
                crate::brew::MakeRow {
                    label: format!("Mend your {}", item.display_name()),
                    price: format!("{REPAIR_TURNS} turns"),
                    note: format!(
                        "Up a step, to {}. Once for each thing, each expedition.",
                        next.name()
                    ),
                    live: true,
                    act: crate::action::Action::Mend(i),
                }
            })
            .collect()
    }

    /// Field repair: twenty turns' work with what is carried takes a
    /// thing a step back toward sound, once an expedition.
    pub(crate) fn field_repair(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let free = crate::action::cost::FREE;
        let name = self.item(id).display_name();
        if self.perks.mended.contains(&id) {
            events.push(Event::Message(
                words().say("repaired_already", &[("item", &name)]),
            ));
            return free;
        }
        if !self.mendable().contains(&id) {
            events.push(Event::Message(
                "There is nothing you can do for that out here.".into(),
            ));
            return free;
        }
        if let Some(near) = self.hunter_in_view() {
            events.push(Event::Message(format!(
                "Not with the {} coming for you.",
                self.actor_name(near)
            )));
            return free;
        }
        let item = &mut self.items[id.0 as usize];
        let Some(q) = item.quality.as_mut() else {
            return free;
        };
        q.condition = crate::entity::Condition::ALL[q.condition as usize + 1];
        let condition = q.condition.name();
        self.perks.mended.push(id);
        let name = self.item(id).kind.name();
        events.push(Event::Message(
            words().say("repaired", &[("item", name), ("condition", condition)]),
        ));
        REPAIR_TURNS * 100
    }

    /// Second wind: once an expedition, spent stamina comes half back.
    pub(crate) fn second_wind(&mut self, events: &mut Vec<Event>) {
        let p = self.player();
        if self.perks.wind
            || p.stamina > 0
            || !p.character.has(Perk::SecondWind)
            || p.health.is_down()
            || self.at_camp()
        {
            return;
        }
        let back = (p.stamina_max() / 2).max(1);
        self.perks.wind = true;
        self.player_mut().stamina = back;
        events.push(Event::Message(
            words().say("second_wind", &[("stamina", &back.to_string())]),
        ));
    }
}

impl World {
    /// Sapper: walking into the earth of the crypts with a pickaxe or a
    /// shovel in hand starts a tunnel there. `None` when the perk has
    /// nothing to say about it and the way is simply blocked.
    pub(crate) fn sap(&mut self, at: GridPos, events: &mut Vec<Event>) -> Option<u32> {
        let p = self.player();
        let tool = p.equipment[EquipSlot::MainHand.index()]
            .filter(|i| matches!(self.item(*i).kind, ItemKind::Pickaxe | ItemKind::Shovel));
        if tool.is_none() || !p.character.has(Perk::Sapper) || at.level != CRYPTS {
            return None;
        }
        if self.at_camp() || p.health.is_down() {
            return None;
        }
        let level = &self.levels[at.level];
        let earth = level
            .cell(at.x, at.y)
            .is_some_and(|c| matches!(c.tile, Tile::Void | Tile::Wall(_)) && !c.has_entities());
        if !earth {
            return None;
        }
        let edge = at.x < 1 || at.y < 1 || at.x >= level.width - 1 || at.y >= level.height - 1;
        if edge || self.built_close(at) {
            events.push(Event::Message(words().say("sapper_refused", &[])));
            return Some(crate::action::cost::FREE);
        }
        if let Some(near) = self.hunter_in_view() {
            events.push(Event::Message(format!(
                "Not with the {} coming for you.",
                self.actor_name(near)
            )));
            return Some(crate::action::cost::FREE);
        }
        if self.player().stamina <= 0 {
            events.push(Event::Message(
                "You are too spent to begin. Rest first.".into(),
            ));
            return Some(crate::action::cost::FREE);
        }
        // The face of the tunnel is earth to be cleared like any fall.
        self.levels[at.level].set_tile(at.x, at.y, Tile::EarthFloor);
        let face = self.spawn_structure(StructureKind::Rubble, at);
        self.structures[face.0 as usize].base_turns = SAPPER_TURNS;
        events.push(Event::Message(words().say("sapper_start", &[])));
        Some(self.start_task(face, Job::ClearRubble, events))
    }

    /// Whether dressed stone is close: a vault of the puzzles or a tomb
    /// cut by hand, which no tunnel may come at from the side.
    fn built_close(&self, at: GridPos) -> bool {
        let near = |(x, y, w, h): (i32, i32, i32, i32)| {
            at.x >= x - SAPPER_CLEAR
                && at.y >= y - SAPPER_CLEAR
                && at.x < x + w + SAPPER_CLEAR
                && at.y < y + h + SAPPER_CLEAR
        };
        self.puzzles
            .iter()
            .any(|p| p.level as usize == at.level && near(p.room))
            || self
                .tombs
                .sockets
                .iter()
                .any(|s| s.level as usize == at.level && near(s.rect()))
    }
}

/// One perk's words.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerkRow {
    pub id: String,
    pub name: String,
    pub text: String,
}

/// The words of `data/text/perks.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerkText {
    pub perks: Vec<PerkRow>,
    pub said: BTreeMap<String, String>,
}

impl PerkText {
    fn row(&self, perk: Perk) -> &PerkRow {
        self.perks
            .iter()
            .find(|r| r.id == perk.id())
            .expect("checked when loaded")
    }

    /// A line the perks put in the log, with its slots filled.
    pub fn say(&self, key: &str, slots: &[(&str, &str)]) -> String {
        let mut line = self
            .said
            .get(key)
            .unwrap_or_else(|| panic!("data/text/perks.ron has no line {key}"))
            .clone();
        for (slot, value) in slots {
            line = line.replace(&format!("{{{slot}}}"), value);
        }
        crate::text::fill(&line)
    }
}

/// The lines every part of the rules asks for.
const LINES: [&str; 24] = [
    "kerb",
    "name_quiet",
    "name_restless",
    "heave",
    "riposte",
    "cleave",
    "steady_hands",
    "sapper_start",
    "sapper_refused",
    "quick_nock",
    "pin",
    "catlike",
    "thick_blood",
    "iron_gut",
    "second_wind",
    "steady_rite",
    "second_price_blood",
    "second_price_nerve",
    "sixth_sense",
    "nose_for_it",
    "repaired",
    "repaired_already",
    "whisper_true",
    "whisper_false",
];

/// Reads the perks' words and checks that every perk and line is there.
pub fn parse(source: &str) -> Result<PerkText, String> {
    let t: PerkText = ron::from_str(source).map_err(|e| {
        format!(
            "data/text/perks.ron: line {}, column {}: {}",
            e.span.start.line, e.span.start.col, e.code
        )
    })?;
    for perk in Perk::ALL {
        let rows = t.perks.iter().filter(|r| r.id == perk.id()).count();
        if rows != 1 {
            return Err(format!(
                "data/text/perks.ron: {} rows for {}",
                rows,
                perk.id()
            ));
        }
    }
    if t.perks.len() != Perk::ALL.len() {
        return Err("data/text/perks.ron: a row for a perk that does not exist".into());
    }
    for line in LINES {
        if !t.said.contains_key(line) {
            return Err(format!("data/text/perks.ron: no line {line}"));
        }
    }
    Ok(t)
}

static WORDS: OnceLock<PerkText> = OnceLock::new();

/// The perks' words.
pub fn words() -> &'static PerkText {
    WORDS.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/text/perks.ron");
        let built_in = include_str!("../../../data/text/perks.ron");
        let source = if cfg!(debug_assertions) && root.exists() {
            std::fs::read_to_string(&root).unwrap_or_else(|_| built_in.to_string())
        } else {
            built_in.to_string()
        };
        parse(&source).unwrap_or_else(|e| panic!("The game's data does not load. {e}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::actor::{ActorId, ActorKind};
    use crate::ai::State;
    use crate::entity::ItemLocation;
    use crate::fight::Blow;
    use crate::geom::Dir8;
    use crate::noise::Sound;
    use crate::schedule::TURN;
    use crate::world::{Interaction, InteractionTarget};
    use crate::wound::{Location, Severity, Wound};

    const HERE: GridPos = GridPos::new(0, 36, 16);

    /// A plain looter with one skill raised to a rating.
    fn looter(skills: &[(Skill, u8)]) -> Character {
        let mut c = Character::default();
        for (skill, rating) in skills {
            while c.skill(*skill) < *rating {
                c.raise_skill(*skill);
            }
        }
        c
    }

    /// The looter alone in open grass by day, nothing else alive.
    fn arena(seed: u64, skills: &[(Skill, u8)]) -> World {
        let mut w = World::new_practice(seed, "Tester", looter(skills), None);
        for actor in w.actors.iter_mut().skip(1) {
            actor.alive = false;
        }
        w.player_mut().pos = HERE;
        w.refresh_sight();
        w
    }

    fn foe(w: &mut World, kind: ActorKind, dx: i32, dy: i32) -> ActorId {
        let id = w.spawn_actor(kind, HERE.offset(dx, dy)).unwrap();
        let (now, at) = (w.time, w.player().pos);
        let a = &mut w.actors[id.0 as usize];
        a.mind.state = State::Hunting;
        a.mind.seen_at = now;
        a.mind.last_known = Some(at);
        a.revealed = true;
        id
    }

    fn said(events: &[Event], key: &str) -> bool {
        // Both ends of it: more than one line begins with "The {name}".
        let line = &words().said[key];
        let start = line.split('{').next().unwrap();
        let end = line.rsplit('}').next().unwrap();
        events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.starts_with(start) && m.ends_with(end)))
    }

    fn arm(w: &mut World, kind: ItemKind) -> ItemId {
        let id = w.spawn_item(kind, ItemLocation::Ground(HERE)).unwrap();
        w.detach(id);
        assert!(w.equip(id, EquipSlot::MainHand), "{kind:?} in hand");
        id
    }

    #[test]
    fn a_heave_sends_the_target_two_paces_and_down() {
        let mut heaved = 0;
        for seed in 0..40 {
            let mut w = arena(seed, &[(Skill::Might, 6)]);
            let walker = foe(&mut w, ActorKind::BoneWalker, 1, 0);
            let before = w.actor(walker).next_time;
            let events = w.perform(Action::Interact(
                InteractionTarget::Actor(walker),
                Interaction::Shove,
            ));
            if said(&events, "heave") {
                assert_eq!(w.actor(walker).pos, HERE.offset(3, 0));
                assert!(w.actor(walker).next_time >= before + TURN);
                heaved += 1;
            } else {
                assert_ne!(w.actor(walker).pos, HERE.offset(3, 0));
            }
        }
        assert!(heaved > 5, "{heaved} heaves in 40");
    }

    #[test]
    fn a_fumble_beside_a_riposte_is_struck_through() {
        let (mut fumbles, mut struck) = (0, 0);
        for seed in 0..600 {
            let mut w = arena(seed, &[(Skill::Melee, 4)]);
            arm(&mut w, ItemKind::Sword);
            let rats = foe(&mut w, ActorKind::BoneWalker, 1, 0);
            let mut events = Vec::new();
            w.creature_attack(rats, false, &mut events);
            let fumbled = events
                .iter()
                .any(|e| matches!(e, Event::Attack(r) if r.fumble && !r.label.starts_with("You")));
            let back = events
                .iter()
                .any(|e| matches!(e, Event::Attack(r) if r.label.starts_with("You strike")));
            assert_eq!(fumbled, back, "{events:?}");
            fumbles += fumbled as u32;
            struck += back as u32;
        }
        assert!(fumbles > 3 && struck == fumbles);
        // Without the perk, a fumble is only a miss.
        for seed in 0..200 {
            let mut w = arena(seed, &[(Skill::Melee, 3)]);
            let walker = foe(&mut w, ActorKind::BoneWalker, 1, 0);
            let mut events = Vec::new();
            w.creature_attack(walker, false, &mut events);
            assert!(!said(&events, "riposte"));
        }
    }

    #[test]
    fn a_killing_blow_cleaves_into_the_next() {
        let mut cleaved = 0;
        for seed in 0..80 {
            let mut w = arena(seed, &[(Skill::Melee, 6)]);
            arm(&mut w, ItemKind::Sword);
            let first = foe(&mut w, ActorKind::RatPack, 1, 0);
            let second = foe(&mut w, ActorKind::RatPack, 0, 1);
            for id in [first, second] {
                w.actors[id.0 as usize].next_time = u64::MAX / 2;
            }
            let hits = w.actor(first).kind.stats().unwrap().hits;
            w.actors[first.0 as usize].hits_taken = hits - 1;
            let events = w.perform(Action::Interact(
                InteractionTarget::Actor(first),
                Interaction::Attack(Blow::Strike),
            ));
            if w.actor(first).alive {
                assert!(!said(&events, "cleave"));
                continue;
            }
            assert!(said(&events, "cleave"), "{events:?}");
            let at_second = events
                .iter()
                .filter(|e| matches!(e, Event::Attack(_)))
                .count();
            assert_eq!(at_second, 2);
            cleaved += 1;
        }
        assert!(cleaved > 10);
    }

    #[test]
    fn steady_hands_spare_the_tool() {
        let mut w = arena(1, &[(Skill::Toil, 4)]);
        let pick = arm(&mut w, ItemKind::Pickaxe);
        let was = w.item(pick).quality;
        let mut events = Vec::new();
        w.task_setback(Some(pick), &mut events);
        assert_eq!(w.item(pick).quality, was);
        assert!(said(&events, "steady_hands"));
        let mut w = arena(1, &[(Skill::Toil, 3)]);
        let pick = arm(&mut w, ItemKind::Pickaxe);
        let was = w.item(pick).quality;
        w.task_setback(Some(pick), &mut Vec::new());
        assert_ne!(w.item(pick).quality, was);
    }

    #[test]
    fn a_sapper_tunnels_through_the_earth_of_the_crypts() {
        let mut w = World::new_practice(3, "Tester", looter(&[(Skill::Toil, 6)]), None);
        for actor in w.actors.iter_mut().skip(1) {
            actor.alive = false;
        }
        // A floor tile of the crypts with earth to its east, clear of
        // anything built.
        let level = &w.levels[CRYPTS];
        let spot = (2..level.width - 3)
            .flat_map(|x| (2..level.height - 3).map(move |y| (x, y)))
            .map(|(x, y)| GridPos::new(CRYPTS, x, y))
            .find(|p| {
                w.is_passable(*p)
                    && level.cell(p.x + 1, p.y).is_some_and(|c| {
                        matches!(c.tile, Tile::Void | Tile::Wall(_)) && !c.has_entities()
                    })
                    && !w.built_close(p.offset(1, 0))
            })
            .expect("earth beside a floor");
        w.player_mut().pos = spot;
        w.refresh_sight();
        let face = spot.offset(1, 0);
        // Without a tool in hand, the earth is only in the way.
        let events = w.perform(Action::Move(Dir8::E));
        assert!(events.contains(&Event::Blocked));
        arm(&mut w, ItemKind::Pickaxe);
        let events = w.perform(Action::Move(Dir8::E));
        assert!(said(&events, "sapper_start"), "{events:?}");
        assert!(w.task().is_some());
        for _ in 0..400 {
            if w.task().is_none() {
                break;
            }
            w.player_mut().stamina = 10;
            w.perform(Action::Continue);
        }
        assert!(w.is_passable(face), "the tunnel is through");
        w.perform(Action::Move(Dir8::E));
        assert_eq!(w.player().pos, face);
    }

    #[test]
    fn a_ghost_walks_past_the_dormant_dead() {
        for (stealth, wakes) in [(5, true), (6, false)] {
            let mut w = arena(2, &[(Skill::Stealth, stealth)]);
            let walker = w
                .spawn_actor(ActorKind::BoneWalker, HERE.offset(2, 0))
                .unwrap();
            assert_eq!(w.actor(walker).mind.state, State::Dormant);
            let mut events = Vec::new();
            w.make_noise(HERE, 12, Sound::Step, ActorId::PLAYER, true, &mut events);
            assert_eq!(w.actor(walker).mind.state != State::Dormant, wakes);
            // Anything louder than feet still wakes it.
            w.make_noise(HERE, 12, Sound::Swing, ActorId::PLAYER, true, &mut events);
            assert_ne!(w.actor(walker).mind.state, State::Dormant);
        }
    }

    #[test]
    fn a_quick_nock_steps_in_the_same_turn_and_a_pin_holds() {
        let mut w = arena(4, &[(Skill::Marksmanship, 4)]);
        arm(&mut w, ItemKind::Bow);
        let bag = w.player_bag().unwrap();
        let arrows = w
            .spawn_item(ItemKind::Arrows, ItemLocation::Container(bag))
            .unwrap();
        w.items[arrows.0 as usize].count = 20;
        let rats = foe(&mut w, ActorKind::RatPack, 6, 0);
        w.actors[rats.0 as usize].next_time = u64::MAX / 2;
        w.perform(Action::Interact(
            InteractionTarget::Actor(rats),
            Interaction::Attack(Blow::Shot),
        ));
        let shot = w.time();
        let events = w.perform(Action::Move(Dir8::W));
        assert!(said(&events, "quick_nock"));
        assert_eq!(w.time(), shot);
        // Only the one step.
        w.perform(Action::Move(Dir8::W));
        assert!(w.time() > shot);

        let mut pinned = 0;
        for seed in 0..80 {
            let mut w = arena(seed, &[(Skill::Marksmanship, 6)]);
            arm(&mut w, ItemKind::Bow);
            let bag = w.player_bag().unwrap();
            let arrows = w
                .spawn_item(ItemKind::Arrows, ItemLocation::Container(bag))
                .unwrap();
            w.items[arrows.0 as usize].count = 20;
            let walker = foe(&mut w, ActorKind::Shambler, 5, 0);
            let before = w.actor(walker).next_time;
            let events = w.perform(Action::Interact(
                InteractionTarget::Actor(walker),
                Interaction::Attack(Blow::Shot),
            ));
            if said(&events, "pin") {
                assert!(w.actor(walker).next_time >= before + TURN);
                pinned += 1;
            }
        }
        assert!(pinned > 5, "{pinned}");
    }

    #[test]
    fn a_catlike_fall_does_half_the_harm() {
        let mut w = arena(5, &[(Skill::Dodge, 6)]);
        let mut events = Vec::new();
        w.trap_harm(
            crate::trap::TrapKind::Blade,
            9,
            Location::Legs,
            false,
            &mut events,
        );
        assert!(said(&events, "catlike"));
        let halved = w.player().health.wound_points();
        let mut w = arena(5, &[(Skill::Dodge, 5)]);
        w.trap_harm(
            crate::trap::TrapKind::Blade,
            9,
            Location::Legs,
            false,
            &mut Vec::new(),
        );
        assert!(w.player().health.wound_points() > halved);
    }

    #[test]
    fn a_tight_pack_holds_twice_the_coin_to_a_cell() {
        let w = arena(1, &[(Skill::Packing, 4)]);
        assert_eq!(
            w.cell_holds(ItemKind::Coins, true),
            2 * ItemKind::Coins.stack_limit()
        );
        assert_eq!(
            w.cell_holds(ItemKind::Coins, false),
            ItemKind::Coins.stack_limit()
        );
        assert_eq!(
            w.cell_holds(ItemKind::Arrows, true),
            ItemKind::Arrows.stack_limit()
        );
        let mut w = arena(1, &[(Skill::Packing, 4)]);
        let bag = w.player_bag().unwrap();
        let purse = w
            .spawn_item(ItemKind::Coins, ItemLocation::Container(bag))
            .unwrap();
        w.items[purse.0 as usize].count = 100;
        let more = w
            .spawn_item(ItemKind::Coins, ItemLocation::Ground(HERE))
            .unwrap();
        w.items[more.0 as usize].count = 100;
        assert_eq!(w.pour(more, purse), 100);
        assert_eq!(w.item(purse).count, 200);
    }

    #[test]
    fn thick_blood_stops_the_bleeding_in_ten_turns() {
        for (brawn, stops) in [(4, true), (3, false)] {
            let mut w = arena(2, &[(Skill::Brawn, brawn)]);
            w.player_mut().health.wounds.push(Wound {
                location: Location::Body,
                severity: Severity::Serious,
                treated: false,
            });
            let mut events = Vec::new();
            for _ in 0..THICK_BLOOD_TURNS {
                events.extend(w.perform(Action::Wait));
            }
            assert_eq!(!w.player().health.is_bleeding(), stops);
            assert_eq!(said(&events, "thick_blood"), stops);
        }
    }

    #[test]
    fn an_iron_gut_turns_weak_venom_and_not_strong() {
        let mut w = arena(2, &[(Skill::Brawn, 6)]);
        let mut events = Vec::new();
        w.poison(false, &mut events);
        assert!(w.player().health.poison.is_none() && said(&events, "iron_gut"));
        w.poison(true, &mut events);
        assert!(w.player().health.poison.is_some());
    }

    #[test]
    fn a_lasting_coat_doubles_the_venom() {
        let base = crate::brew::recipes().venom_doses;
        assert_eq!(arena(1, &[(Skill::Poisons, 4)]).venom_doses(), base * 2);
        assert_eq!(arena(1, &[(Skill::Poisons, 3)]).venom_doses(), base);
    }

    #[test]
    fn a_sixth_sense_says_from_where() {
        let mut w = arena(1, &[(Skill::Detection, 6)]);
        let mut events = Vec::new();
        w.forewarned(HERE.offset(6, 0), &mut events);
        assert!(said(&events, "sixth_sense"));
        assert!(matches!(&events[0], Event::Message(m) if m.contains("from the east")));
        let mut w = arena(1, &[(Skill::Detection, 5)]);
        let mut events = Vec::new();
        w.forewarned(HERE.offset(6, 0), &mut events);
        assert!(events.is_empty());
    }

    #[test]
    fn the_kerb_and_the_name_are_read_at_a_mound_mouth_once() {
        let field = |lore: u8| {
            let mut w = crate::field::generate(3, &crate::field::FieldParams::default());
            w.player_mut().character = looter(&[(Skill::Lore, lore)]);
            w
        };
        let mut w = field(6);
        assert!(!w.mounds.is_empty() && w.mounds.len() == w.mound_info.len());
        let mouth = w.mounds[0].0;
        let stand = Dir8::ALL
            .into_iter()
            .map(|d| mouth.offset(d.delta().0, d.delta().1))
            .find(|p| w.is_passable(*p))
            .expect("ground by the mouth");
        w.player_mut().pos = stand;
        let mut events = Vec::new();
        w.read_kerbs(&mut events);
        let rank = w.mound_info[0].rank.name();
        assert!(said(&events, "kerb"));
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains(rank))));
        let key = if w.mound_restless(0) {
            "name_restless"
        } else {
            "name_quiet"
        };
        assert!(said(&events, key));
        let mut again = Vec::new();
        w.read_kerbs(&mut again);
        assert!(again.is_empty(), "once an expedition");
        // Lore 4 reads the kerb and not the name.
        let mut w = field(4);
        w.player_mut().pos = stand;
        let mut events = Vec::new();
        w.read_kerbs(&mut events);
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn a_field_repair_mends_a_step_once_an_expedition() {
        let mut w = arena(1, &[(Skill::Crafting, 4)]);
        let sword = arm(&mut w, ItemKind::Sword);
        w.items[sword.0 as usize]
            .quality
            .as_mut()
            .unwrap()
            .condition = crate::entity::Condition::Damaged;
        assert!(w.repair_rows().iter().any(|r| r.act == Action::Mend(sword)));
        let time = w.time();
        let events = w.perform(Action::Mend(sword));
        assert!(said(&events, "repaired"), "{events:?}");
        assert_eq!(
            w.item(sword).quality.unwrap().condition,
            crate::entity::Condition::Average
        );
        assert_eq!(w.time() - time, REPAIR_TURNS as u64 * TURN);
        let events = w.perform(Action::Mend(sword));
        assert!(said(&events, "repaired_already"));
        assert!(w.repair_rows().is_empty());
        let mut w = arena(1, &[(Skill::Crafting, 3)]);
        let sword = arm(&mut w, ItemKind::Sword);
        w.items[sword.0 as usize]
            .quality
            .as_mut()
            .unwrap()
            .condition = crate::entity::Condition::Damaged;
        assert!(w.repair_rows().is_empty());
    }

    #[test]
    fn a_second_wind_comes_once_an_expedition() {
        let mut w = arena(2, &[(Skill::Stamina, 4)]);
        w.player_mut().stamina = 0;
        let events = w.perform(Action::Wait);
        assert!(said(&events, "second_wind"));
        let back = w.player().stamina;
        assert!(back >= w.player().stamina_max() / 2);
        w.player_mut().stamina = 0;
        let events = w.perform(Action::Wait);
        assert!(!said(&events, "second_wind"));
        assert!(w.player().stamina < back);
        let mut w = arena(2, &[(Skill::Stamina, 3)]);
        w.player_mut().stamina = 0;
        assert!(!said(&w.perform(Action::Wait), "second_wind"));
    }

    #[test]
    fn every_skill_has_a_perk_at_four_and_at_six() {
        for skill in Skill::ALL {
            let [first, second] = Perk::of(skill);
            assert_eq!((first.skill(), first.rating()), (skill, FIRST));
            assert_eq!((second.skill(), second.rating()), (skill, SECOND));
        }
        assert_eq!(Perk::ALL.len(), 2 * Skill::ALL.len());
    }

    #[test]
    fn the_words_load_and_name_every_perk() {
        let t = words();
        for perk in Perk::ALL {
            assert!(!perk.name().is_empty() && perk.text().ends_with('.'));
        }
        assert!(t.say("pin", &[("name", "ghoul")]).contains("ghoul"));
    }

    #[test]
    fn every_skill_article_lists_its_perks() {
        use crate::codex::{codex, skill_id};
        for perk in Perk::ALL {
            // The article runs the text on after a colon, in small letters.
            let article = codex()
                .get(&skill_id(perk.skill()))
                .unwrap()
                .plain()
                .to_lowercase();
            let line = format!("{} (at {}): {}", perk.name(), perk.rating(), perk.text());
            assert!(
                article.contains(&line.to_lowercase()),
                "the codex lacks \"{line}\""
            );
        }
    }

    #[test]
    fn the_table_matches_the_rules_reference() {
        // Spot checks against the skill tables of the Rules reference.
        assert_eq!(Perk::BruteEntry.skill(), Skill::Might);
        assert_eq!(Perk::Sapper.skill(), Skill::Toil);
        assert_eq!(Perk::Catlike.skill(), Skill::Dodge);
        assert_eq!(Perk::Tireless.skill(), Skill::Stamina);
        assert_eq!(Perk::TrapSmith.skill(), Skill::Crafting);
        assert_eq!(Perk::SixthSense.skill(), Skill::Detection);
        assert_eq!(Perk::NoseForIt.skill(), Skill::Poisons);
        assert_eq!(Perk::VoiceForTheDead.skill(), Skill::Empathy);
    }
}
