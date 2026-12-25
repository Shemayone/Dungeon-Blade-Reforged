//! Who lies in the ground: the skeletons in coffins, niches and pits and
//! the ash in urns, what they say when they are spoken to, and what
//! becomes of them when somebody takes them away.
//!
//! Every burial holds one person ([`Dead`]): what they did, what killed
//! them, who buried them and what they are afraid of. Nothing of it is
//! rolled when a field is made. It follows from the field's seed and the
//! place of the grave ([`World::dead_in`]) until the grave is opened or
//! spoken to, and is written down then ([`Remains`]), because from that
//! moment the bones can go somewhere else. A person packs into the one
//! number an item carries, so a bundle of bones goes from field to camp
//! and back like any other thing.
//!
//! A few have a name and a life of their own ([`Named`]). Their bones are
//! never sold, cut up, raised or burst. Whoever needs somebody's bones
//! asks [`World::carries_bones_of`]. Bones a fallen creature leaves
//! become somebody's with [`World::name_remains`].
//!
//! Some of the cairns are older than the rest ([`choose_first_cairns`]).
//! Nobody in them was burned, and in a quarter of them the grave is a pit that
//! has to be dug out ([`StructureKind::PitGrave`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::entity::{ItemId, ItemKind, Material, OpenState, StructureId, StructureKind};
use crate::field::{stage_rng, CRYPTS};
use crate::geom::GridPos;
use crate::loot::{Find, Lying, Rank};
use crate::noise::{loud, Sound};
use crate::task::JobSpec;
use crate::wayside::Tomb;
use crate::world::{Event, World};

/// Those whose names are known. Saved by place: add at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Named {
    /// The first of the Long Howe.
    Averil,
    /// The host of the Leaning Table.
    Brand,
    /// She of the Reed Ring.
    SedgeMother,
    /// Walled up behind the Shut Door.
    Hedda,
    /// The master of melee (`odrun.rs`).
    Odrun,
}

impl Named {
    pub const ALL: [Named; 5] = [
        Self::Averil,
        Self::Brand,
        Self::SedgeMother,
        Self::Hedda,
        Self::Odrun,
    ];

    fn words(self) -> &'static NamedWords {
        &words().named[&self]
    }

    pub fn name(self) -> &'static str {
        &self.words().name
    }
}

/// One person's remains, in one number: the item that carries them keeps
/// it as its `fuel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Dead(u32);

/// The bit that is set on everybody, so that no person is number 0.
const SOMEBODY: u32 = 1;
const ASH: u32 = 1 << 1;
/// Laid in the Bronze Age.
const FIRST: u32 = 1 << 2;
/// Has given the one answer the dead give.
const SPOKEN: u32 = 1 << 3;
/// Has said who they were.
const KNOWN: u32 = 1 << 4;
/// Where each part starts. Five bits each, and the last seven only set
/// two people of one life apart by name.
const TRADE: u32 = 5;
const DEATH: u32 = 10;
const BURIED: u32 = 15;
const FEAR: u32 = 20;
const LOT: u32 = 25;
const FIVE: u32 = 31;
/// The trade of those with a name: which of them it is stands where the
/// death would.
const NAMED: u32 = FIVE;

impl Dead {
    /// Nobody was ever in it.
    const NOBODY: Dead = Dead(0);
    /// Somebody was, and is not any more.
    const GONE: Dead = Dead(1 << 1);

    pub fn named(who: Named) -> Dead {
        Dead(SOMEBODY | KNOWN | NAMED << TRADE | (who as u32) << DEATH)
    }

    fn read(code: u32) -> Option<Dead> {
        let d = Dead(code);
        let there = code & SOMEBODY != 0
            && if d.part(TRADE) == NAMED as usize {
                d.part(DEATH) < Named::ALL.len()
            } else {
                let f = d.folk();
                d.part(TRADE) < f.trades.len()
                    && d.part(DEATH) < f.deaths.len()
                    && d.part(BURIED) < f.buried.len()
                    && d.part(FEAR) < f.fears.len()
            };
        there.then_some(d)
    }

    /// The person a hash falls on, of the lives that fit a rank.
    fn cast(mut hash: u64, rank: Rank, first: bool, ash: bool) -> Dead {
        let f = if first {
            &rules().first
        } else {
            &rules().later
        };
        let mut next = |weights: &mut dyn Iterator<Item = (usize, u32)>| {
            hash = hash.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (hash >> 29);
            let rows: Vec<_> = weights.collect();
            let all: u32 = rows.iter().map(|r| r.1).sum();
            let mut roll = ((hash >> 32) % u64::from(all)) as u32;
            for (n, weight) in rows {
                if roll < weight {
                    return n as u32;
                }
                roll -= weight;
            }
            unreachable!("the weights add up")
        };
        let mut trades = f.trades.iter().enumerate();
        let trade = next(
            &mut trades
                .by_ref()
                .filter(|(_, t)| t.2.contains(&rank))
                .map(|(n, t)| (n, t.1)),
        );
        let death = next(&mut f.deaths.iter().map(|d| d.1).enumerate());
        let buried = next(&mut f.buried.iter().map(|d| d.1).enumerate());
        let fear = next(&mut f.fears.iter().map(|d| d.1).enumerate());
        let lot = next(&mut (0..128).map(|n| (n, 1)));
        Dead(
            SOMEBODY
                | if ash { ASH } else { 0 }
                | if first { FIRST } else { 0 }
                | trade << TRADE
                | death << DEATH
                | buried << BURIED
                | fear << FEAR
                | lot << LOT,
        )
    }

    fn part(self, at: u32) -> usize {
        (self.0 >> at & FIVE) as usize
    }

    fn folk(self) -> &'static Folk {
        if self.0 & FIRST != 0 {
            &rules().first
        } else {
            &rules().later
        }
    }

    fn said(self) -> &'static FolkWords {
        if self.0 & FIRST != 0 {
            &words().first
        } else {
            &words().later
        }
    }

    /// What an item carries of them.
    pub fn code(self) -> u32 {
        self.0
    }

    pub fn who(self) -> Option<Named> {
        (self.0 & SOMEBODY != 0 && self.part(TRADE) == NAMED as usize)
            .then(|| Named::ALL[self.part(DEATH)])
    }

    /// As [`Self::code`], without what they have said since.
    pub(crate) fn lasting(self) -> u32 {
        self.0 & !(SPOKEN | KNOWN)
    }

    /// Burned, and kept in an urn: there is nothing to raise.
    pub fn is_ash(self) -> bool {
        self.0 & ASH != 0
    }

    /// One of the Bronze Age dead.
    pub fn is_first(self) -> bool {
        self.0 & FIRST != 0
    }

    /// Has given an answer already, and gives no other.
    pub fn has_spoken(self) -> bool {
        self.0 & SPOKEN != 0
    }

    /// The looter has heard the name.
    pub fn is_known(self) -> bool {
        self.0 & KNOWN != 0
    }

    pub fn name(self) -> String {
        if let Some(who) = self.who() {
            return who.name().to_string();
        }
        // All of the life goes into the name, so that two people of one
        // trade seldom share it.
        let mixed =
            (u64::from(self.lasting()) ^ 0x51_7CC1).wrapping_mul(0x2545_F491_4F6C_DD1D) >> 24;
        let one = |list: &'static [String], n: u64| list[(n % list.len() as u64) as usize].as_str();
        if self.is_first() {
            return one(&words().first_names, mixed).to_string();
        }
        let t = crate::text::text();
        format!(
            "{} {}",
            one(&t.dead_given, mixed),
            one(&t.dead_epithets, mixed >> 16)
        )
    }

    fn trade(self) -> &'static Said {
        &self.said().trades[&self.folk().trades[self.part(TRADE)].0]
    }

    fn death(self) -> &'static Said {
        &self.said().deaths[&self.folk().deaths[self.part(DEATH)].0]
    }

    /// "Who were you?"
    pub fn tells_who(self) -> String {
        match self.who() {
            Some(who) => who.words().was.clone(),
            None => words()
                .who
                .replace("{name}", &self.name())
                .replace("{was}", &self.trade().said),
        }
    }

    /// "What killed you?"
    pub fn tells_death(self) -> &'static str {
        match self.who() {
            Some(who) => &who.words().died,
            None => &self.death().said,
        }
    }

    /// "Who buried you?"
    pub fn tells_burial(self) -> &'static str {
        match self.who() {
            Some(who) => &who.words().buried,
            None => &self.said().buried[&self.folk().buried[self.part(BURIED)].0],
        }
    }

    /// "What do you fear?"
    pub fn tells_fear(self) -> &'static str {
        match self.who() {
            Some(who) => &who.words().fears,
            None => &self.said().fears[&self.folk().fears[self.part(FEAR)].0],
        }
    }

    /// What the bones themselves show of the life and of the death.
    pub fn bones(self) -> String {
        if self.is_ash() {
            return words().ash.clone();
        }
        match self.who() {
            Some(who) => who.words().bones.clone(),
            None => format!("{} {}", self.trade().bones, self.death().bones),
        }
    }

    /// The line that opens an answer.
    pub(crate) fn asked(self, question: &str) -> String {
        let t = words();
        if self.is_ash() {
            &t.ask_ash
        } else {
            &t.ask_bones
        }
        .replace("{question}", question)
    }
}

/// What the looter does with somebody's bones in hand.
enum Rest {
    /// Into an empty grave beside them.
    Grave(StructureId),
    /// On the ground at their feet.
    Ground,
}

/// Who speaks: something that stands in the field, or something that can
/// be picked up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Speaker {
    Body(StructureId),
    Thing(ItemId),
}

/// Whose bones lie where in this field, as far as that is settled, and
/// which of its cairns are the first ones.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Remains {
    lain: BTreeMap<StructureId, Dead>,
    first: BTreeSet<u16>,
}

// ---- the files -----------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    bronze: u32,
    pits: u32,
    dig: JobSpec,
    gather: u32,
    lay_out: u32,
    dread: i32,
    later: Folk,
    first: Folk,
    tombs: BTreeMap<Tomb, Named>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Folk {
    trades: Vec<(String, u32, Vec<Rank>)>,
    deaths: Vec<(String, u32)>,
    buried: Vec<(String, u32)>,
    fears: Vec<(String, u32)>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Words {
    ask_bones: String,
    ask_ash: String,
    who: String,
    pub(crate) near: String,
    pub(crate) traps_one: String,
    pub(crate) traps: String,
    later: FolkWords,
    first: FolkWords,
    first_names: Vec<String>,
    ash: String,
    named: BTreeMap<Named, NamedWords>,
    taken_before: String,
    niche_before: String,
    pub(crate) gather: String,
    gathering: String,
    first_gathering: String,
    named_gathering: String,
    bundle: String,
    bundle_look: String,
    urn: String,
    use_ground: String,
    use_ground_note: String,
    use_grave: String,
    use_grave_note: String,
    use_camp: String,
    use_full: String,
    laid: String,
    buried_again: String,
    pub(crate) not_sold: String,
    pub(crate) dig: String,
    pub(crate) digging: String,
    pub(crate) no_shovel: String,
    pub(crate) dug: String,
    pub(crate) riser: String,
    pub(crate) pit_name: String,
    pub(crate) pit_look: String,
    pub(crate) cairn: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FolkWords {
    lie: String,
    shelf: String,
    trades: BTreeMap<String, Said>,
    deaths: BTreeMap<String, Said>,
    buried: BTreeMap<String, String>,
    fears: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Said {
    said: String,
    bones: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NamedWords {
    name: String,
    was: String,
    died: String,
    buried: String,
    fears: String,
    bones: String,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let r: Rules =
            ron::from_str(include_str!("../../../data/remains.ron")).expect("data/remains.ron");
        assert!(r.bronze <= 100 && r.pits <= 100 && r.dig.base_turns > 0);
        assert!(r.gather > 0 && r.lay_out > 0);
        for f in [&r.later, &r.first] {
            // The last number of five bits is taken by the named.
            assert!(f.trades.len() < NAMED as usize);
            for list in [&f.deaths, &f.buried, &f.fears] {
                assert!(!list.is_empty() && list.len() <= FIVE as usize + 1);
                assert!(list.iter().all(|(_, weight)| *weight > 0));
            }
            assert!(Rank::ALL
                .iter()
                .all(|r| f.trades.iter().any(|t| t.1 > 0 && t.2.contains(r))));
        }
        r
    })
}

pub(crate) fn words() -> &'static Words {
    static WORDS: OnceLock<Words> = OnceLock::new();
    WORDS.get_or_init(|| {
        let t: Words = ron::from_str(&crate::text::fill(include_str!(
            "../../../data/text/remains.ron"
        )))
        .expect("data/text/remains.ron");
        for (f, w) in [(&rules().later, &t.later), (&rules().first, &t.first)] {
            assert!(f.trades.iter().all(|r| w.trades.contains_key(&r.0)));
            assert!(f.deaths.iter().all(|r| w.deaths.contains_key(&r.0)));
            assert!(f.buried.iter().all(|r| w.buried.contains_key(&r.0)));
            assert!(f.fears.iter().all(|r| w.fears.contains_key(&r.0)));
        }
        assert!(Named::ALL.iter().all(|n| t.named.contains_key(n)));
        assert!(!t.first_names.is_empty());
        t
    })
}

/// What it takes to dig a pit grave out.
pub(crate) fn dig_spec() -> JobSpec {
    rules().dig
}

// ---- when a field is made ------------------------------------------------

/// Which cairns are of the Bronze Age, and which of their graves is a
/// pit. Comes after the decoys, on a stream of its own, and changes no
/// burial's goods: a field is as rich as it was.
pub(crate) fn choose_first_cairns(w: &mut World, seed: u64, chiefs: &[Option<StructureId>]) {
    let mut rng = stage_rng(seed, "first cairns");
    let r = rules();
    for (n, &chief) in chiefs.iter().enumerate() {
        let zone = n as u16 + 1;
        // Both are drawn for every mound, so that one cairn more or less
        // leaves the others what they were.
        let (old, pit) = (rng.percent(r.bronze), rng.percent(r.pits));
        if !old || w.mound_info[n].size != 0 || w.burns_its_dead(zone) {
            continue;
        }
        w.remains.first.insert(zone);
        let Some(id) = chief.filter(|_| pit) else {
            continue;
        };
        let st = w.structure(id);
        let whole = st.kind == StructureKind::Sarcophagus
            && st.state == OpenState::Closed
            && !st.hidden
            && !st.gone
            && st
                .burial
                .is_some_and(|b| !matches!(b.lying, Some(Lying::TrappedLid | Lying::Odd)))
            && !w.is_false_grave(id)
            && !w.traps.iter().any(|t| t.on == Some(id));
        if whole {
            w.structures[id.0 as usize].kind = StructureKind::PitGrave;
            w.squeeze.forget();
        }
    }
}

/// Names the one a lone tomb was raised for.
pub(crate) fn name_the_chief(w: &mut World, tomb: Tomb, chief: Option<StructureId>) {
    if let (Some(id), Some(&who)) = (chief, rules().tombs.get(&tomb)) {
        w.name_remains(id, who);
    }
}

impl World {
    /// Whether anybody in a mound was burned.
    fn burns_its_dead(&self, zone: u16) -> bool {
        self.structures().any(|(_, s)| {
            s.kind == StructureKind::Urn && s.pos.level == CRYPTS && self.zone_at(s.pos) == zone
        }) || self.actors().any(|(_, a)| {
            a.kind == ActorKind::UrnSwarm && a.pos.level == CRYPTS && self.zone_at(a.pos) == zone
        })
    }

    /// Whether a place is in one of the Bronze Age cairns.
    pub fn is_first_cairn(&self, pos: GridPos) -> bool {
        pos.level <= CRYPTS && self.remains.first.contains(&self.zone_at(pos))
    }

    /// Grave goods of the first cairns are older than iron.
    pub(crate) fn age_of_goods(&self, pos: GridPos, finds: &mut [Find]) {
        if self.is_first_cairn(pos) {
            for q in finds.iter_mut().filter_map(|f| f.quality.as_mut()) {
                if q.material > Material::Bronze {
                    q.material = Material::Bronze;
                }
            }
        }
    }

    // ---- who lies where ------------------------------------------------

    /// Whoever lies in a grave, or whose bones a heap on the ground is.
    /// Nobody for a false grave, or one whose dead have got up, been
    /// raised or been carried off.
    pub fn dead_in(&self, id: StructureId) -> Option<Dead> {
        let st = self.structure(id);
        if st.gone || self.magic.necro.is_spent(id) {
            return None;
        }
        if let Some(d) = self.remains.lain.get(&id) {
            return Dead::read(d.0);
        }
        if !st.kind.is_burial()
            || self.is_false_grave(id)
            || st.burial.is_some_and(|b| b.lying == Some(Lying::Odd))
        {
            return None;
        }
        let rank = match st.burial {
            Some(b) => b.rank,
            None if st.pos.level == CRYPTS => (self.zone_at(st.pos) as usize)
                .checked_sub(1)
                .and_then(|n| self.mound_info(n))
                .map_or(Rank::Commoner, |m| m.rank),
            None => Rank::Commoner,
        };
        Some(Dead::cast(
            self.grave_number(st.pos, id),
            rank,
            self.is_first_cairn(st.pos),
            st.kind == StructureKind::Urn,
        ))
    }

    /// A number that is one grave's own in every game.
    fn grave_number(&self, at: GridPos, id: StructureId) -> u64 {
        let seed = self.region.as_ref().map_or(0, |r| r.slots[r.here].seed);
        let place = (at.level as u64) << 48 ^ (at.x as u64) << 32 ^ (at.y as u64) << 16;
        let x = (seed ^ place ^ u64::from(id.0)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let x = (x ^ x >> 30).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^ x >> 31
    }

    /// Writes down who lies in a grave, before anything about the grave
    /// changes that they follow from.
    pub(crate) fn settle_dead(&mut self, id: StructureId) -> Option<Dead> {
        let d = self.dead_in(id)?;
        self.remains.lain.insert(id, d);
        Some(d)
    }

    /// The lid is off. `up` says that what lay there has climbed out.
    pub(crate) fn dead_unsealed(&mut self, id: StructureId, dead: Option<Dead>, up: bool) {
        let d = match dead {
            Some(_) if up => Dead::GONE,
            Some(d) => d,
            None => Dead::NOBODY,
        };
        self.remains.lain.insert(id, d);
    }

    /// The true coffin takes over from the false grave.
    pub(crate) fn move_dead(&mut self, from: StructureId, to: StructureId) {
        if let Some(d) = self.remains.lain.remove(&from) {
            self.remains.lain.insert(to, d);
        }
    }

    /// Makes the bones in a grave, or the remains a fallen creature has
    /// left, those of somebody with a name.
    pub fn name_remains(&mut self, id: StructureId, who: Named) {
        // Somebody with a name is there, and stays there.
        if let Some(b) = self.structures[id.0 as usize].burial.as_mut() {
            if matches!(b.lying, Some(Lying::Restless | Lying::Odd)) {
                b.lying = Some(Lying::Quiet);
            }
        }
        self.remains.lain.insert(id, Dead::named(who));
    }

    pub(crate) fn is_named_body(&self, id: StructureId) -> bool {
        self.dead_in(id).is_some_and(|d| d.who().is_some())
    }

    /// Whose bones or ash a thing is.
    pub fn dead_of_item(&self, id: ItemId) -> Option<Dead> {
        self.item(id).dead()
    }

    /// The bundle with somebody's bones in it, if the looter has it on
    /// them.
    pub fn carries_bones_of(&self, who: Named) -> Option<ItemId> {
        self.carried_items()
            .into_iter()
            .find(|&i| self.dead_of_item(i).and_then(Dead::who) == Some(who))
    }

    /// Bones with a name are not for sale, nor is the sword of one of them.
    pub fn bones_not_sold(&self, id: ItemId) -> Option<&'static str> {
        self.dead_of_item(id)
            .and_then(Dead::who)
            .map(|_| words().not_sold.as_str())
            .or_else(|| self.odrun_not_sold(id))
    }

    /// Whether a skeleton is to be seen in an open grave, for the
    /// picture.
    pub fn shows_bones(&self, id: StructureId) -> bool {
        self.dead_in(id).is_some_and(|d| !d.is_ash())
    }

    /// What Examine adds about whoever lies in an open grave.
    pub(crate) fn bones_note(&self, id: StructureId) -> Option<String> {
        let st = self.structure(id);
        let t = words();
        let laid = st.kind == StructureKind::Remains;
        if !laid && !(st.kind.is_burial() && (st.state == OpenState::Open || st.broken)) {
            return None;
        }
        let written = self.remains.lain.get(&id).copied();
        let Some(d) = self.dead_in(id) else {
            return (!laid && (written == Some(Dead::GONE) || self.magic.necro.is_spent(id))).then(
                || {
                    if st.kind == StructureKind::Niche {
                        t.niche_before.clone()
                    } else {
                        t.taken_before.clone()
                    }
                },
            );
        };
        if laid && written.is_none() {
            return None;
        }
        if d.is_ash() || d.who().is_some() || laid {
            return Some(d.bones());
        }
        let lie = if st.kind == StructureKind::Niche {
            &d.said().shelf
        } else {
            &d.said().lie
        };
        Some(format!("{lie} {}", d.bones()))
    }

    // ---- speaking ------------------------------------------------------

    /// Who would answer from a place: whoever lies there, or bones and
    /// ash set down there, or carried by the looter who stands there.
    pub(crate) fn speaker_at(&self, at: GridPos) -> Option<Speaker> {
        if let Some(b) = self.body_that_speaks(at) {
            return Some(Speaker::Body(b));
        }
        let silent = |i: &ItemId| self.dead_of_item(*i).is_some_and(|d| !d.has_spoken());
        let cell = self.levels.get(at.level)?.cell(at.x, at.y)?;
        let lying = cell.items.iter().rev().copied().find(silent);
        lying
            .or_else(|| {
                (at == self.player().pos)
                    .then(|| self.carried_items().into_iter().find(silent))
                    .flatten()
            })
            .map(Speaker::Thing)
    }

    /// The one answer has been given. `name` says that it was who they
    /// were.
    pub(crate) fn has_answered(&mut self, who: Speaker, name: bool) {
        let bits = SPOKEN | if name { KNOWN } else { 0 };
        match who {
            Speaker::Body(id) => {
                if let Some(d) = self.settle_dead(id) {
                    self.remains.lain.insert(id, Dead(d.0 | bits));
                }
            }
            Speaker::Thing(id) => self.items[id.0 as usize].fuel |= bits,
        }
    }

    /// A name has come up out of a shut grave. They can still be asked.
    pub(crate) fn name_is_known(&mut self, id: StructureId) {
        if let Some(d) = self.settle_dead(id) {
            self.remains.lain.insert(id, Dead(d.0 | KNOWN));
        }
    }

    pub(crate) fn dead_of(&self, who: Speaker) -> Option<Dead> {
        match who {
            Speaker::Body(id) => self.dead_in(id),
            Speaker::Thing(id) => self.dead_of_item(id),
        }
    }

    pub(crate) fn speaker_pos(&self, who: Speaker) -> GridPos {
        match who {
            Speaker::Body(id) => self.structure(id).pos,
            Speaker::Thing(id) => self.item_pos(id).unwrap_or(self.player().pos),
        }
    }

    // ---- taking them away ----------------------------------------------

    /// Whether the bones of somebody can be gathered up from here.
    pub(crate) fn can_gather(&self, id: StructureId) -> bool {
        let st = self.structure(id);
        let open = match st.kind {
            StructureKind::Remains => self.remains.lain.contains_key(&id),
            StructureKind::Sarcophagus
            | StructureKind::Coffin
            | StructureKind::Niche
            | StructureKind::PitGrave => st.state == OpenState::Open || st.broken,
            _ => false,
        };
        open && !st.hidden
            && self.player().pos.level == st.pos.level
            && self.player().pos.distance(st.pos) <= 1
            && self.dead_in(id).is_some_and(|d| !d.is_ash())
    }

    /// Ties somebody's bones up in a cloth to be carried.
    pub(crate) fn gather_bones(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let dead = self.can_gather(id).then(|| self.settle_dead(id)).flatten();
        let Some(mut dead) = dead else {
            events.push(Event::Message("You can't reach that.".into()));
            return cost::FREE;
        };
        // A lid a rite has lifted from afar may still have its bow.
        self.spring_attached(id, events);
        if self.over.is_some() || self.player().health.is_down() {
            return cost::OPEN_CLOSE;
        }
        if self.magic.necro.has_spoken(id) {
            dead.0 |= SPOKEN;
        }
        let (kind, at) = (self.structure(id).kind, self.structure(id).pos);
        let t = words();
        let line = match dead.who() {
            Some(who) => t.named_gathering.replace("{name}", who.name()),
            None if dead.is_first() => t.first_gathering.clone(),
            None => t.gathering.clone(),
        };
        events.push(Event::Message(line));
        self.remains.lain.insert(id, Dead::GONE);
        self.odrun_taken_up(dead.who());
        if kind == StructureKind::Remains {
            if let Some(c) = self.structure(id).container {
                events.push(Event::ContainerClosed(c));
                self.drop_cargo(c, at);
            }
            self.structures[id.0 as usize].gone = true;
        }
        if let Some(item) = self.hand(Find::plain(ItemKind::Bones), events) {
            self.items[item.0 as usize].fuel = dead.0;
        }
        self.make_noise(
            at,
            loud::HANDLE,
            Sound::ItemTake,
            ActorId::PLAYER,
            true,
            events,
        );
        if kind.is_burial() {
            self.add_dread(rules().dread, events);
            self.cairn_plunder(at, events);
            self.disturb(at, events);
        }
        self.paced(rules().gather * 100)
    }

    fn resting_place(&self) -> Option<Rest> {
        let here = self.player().pos;
        if self.at_camp() || self.in_village() {
            return None;
        }
        let grave = self
            .structures()
            .find(|(id, s)| {
                matches!(
                    s.kind,
                    StructureKind::Sarcophagus
                        | StructureKind::Coffin
                        | StructureKind::Niche
                        | StructureKind::PitGrave
                ) && s.pos.level == here.level
                    && s.pos.distance(here) <= 1
                    && !s.hidden
                    && !s.gone
                    && (s.state == OpenState::Open || s.broken)
                    && self.dead_in(*id).is_none()
            })
            .map(|(id, _)| id);
        Some(grave.map_or(Rest::Ground, Rest::Grave))
    }

    /// What Use says of a bundle of bones.
    pub(crate) fn bones_label(&self) -> (String, String, bool) {
        let t = words();
        match self.resting_place() {
            None => (t.use_ground.clone(), t.use_camp.clone(), false),
            Some(Rest::Grave(id)) => (
                t.use_grave.replace("{grave}", self.structure_name(id)),
                t.use_grave_note.clone(),
                true,
            ),
            Some(Rest::Ground) => {
                let here = self.player().pos;
                let free = self.levels[here.level]
                    .cell(here.x, here.y)
                    .is_some_and(|c| c.structures.iter().all(|s| self.structure(*s).gone));
                let note = if free {
                    &t.use_ground_note
                } else {
                    &t.use_full
                };
                (t.use_ground.clone(), note.clone(), free)
            }
        }
    }

    /// Lays a bundle of bones in an empty grave, or on the ground where
    /// they are remains like any others.
    pub(crate) fn lay_bones(&mut self, item: ItemId, events: &mut Vec<Event>) -> u32 {
        let Some(rest) = self.resting_place() else {
            return cost::FREE;
        };
        // Bones that came from no grave were still somebody's.
        let dead = self.dead_of_item(item).unwrap_or_else(|| {
            let here = self.player().pos;
            Dead::cast(
                self.grave_number(here, StructureId(item.0)),
                Rank::Commoner,
                false,
                false,
            )
        });
        let here = self.player().pos;
        let t = words();
        let buried = matches!(rest, Rest::Grave(_));
        let (body, line) = match rest {
            Rest::Grave(id) => {
                let line = t.buried_again.replace("{grave}", self.structure_name(id));
                self.magic.necro.forget_body(id);
                let looter = self.player_mut();
                looter.dread = (looter.dread - rules().dread).max(0);
                (id, line)
            }
            Rest::Ground => {
                let id = self.place_structure(StructureKind::Remains, here, None);
                (id, t.laid.clone())
            }
        };
        self.destroy_item(item);
        self.remains.lain.insert(body, dead);
        if dead.has_spoken() {
            self.magic.necro.silence(body);
        }
        events.push(Event::Message(line));
        if buried {
            self.odrun_laid(dead.who(), events);
        }
        self.make_noise(
            here,
            loud::HANDLE,
            Sound::ItemDrop,
            ActorId::PLAYER,
            true,
            events,
        );
        self.paced(rules().lay_out * 100)
    }
}

impl World {
    /// Opens a grave with nobody getting up, for tests and scripts.
    #[doc(hidden)]
    pub fn open_grave_for_test(&mut self, id: StructureId) {
        let st = &mut self.structures[id.0 as usize];
        st.hidden = false;
        st.state = OpenState::Open;
        if let Some(b) = st.burial.as_mut() {
            b.lying = Some(Lying::Quiet);
        }
        self.unseal(id, &mut Vec::new(), false);
    }

    /// For the test scripts: puts the looter by the nearest grave of a
    /// kind ("pit", "tomb", "coffin", "niche", "urn", or "chief" for the
    /// largest barrow's), with a shovel and nothing about to wake, or
    /// opens it ("open"). Says who lies in the last grave asked for.
    #[doc(hidden)]
    pub fn qa_remains(&mut self, what: &str) -> String {
        let here = self.player().pos;
        let kind = match what {
            "pit" => Some(StructureKind::PitGrave),
            "tomb" | "chief" => Some(StructureKind::Sarcophagus),
            "coffin" => Some(StructureKind::Coffin),
            "niche" => Some(StructureKind::Niche),
            "urn" => Some(StructureKind::Urn),
            _ => None,
        };
        if let Some(kind) = kind {
            let beside = |w: &World, p: GridPos| {
                crate::geom::Dir8::ALL
                    .into_iter()
                    .map(|d| p.offset(d.delta().0, d.delta().1))
                    .find(|q| w.is_passable(*q) && w.actor_at(*q).is_none())
            };
            let size = |w: &World, p: GridPos| {
                w.mound_info((w.zone_at(p) as usize).wrapping_sub(1))
                    .map_or(0, |m| m.size)
            };
            let found = self
                .structures()
                .filter(|(id, s)| {
                    s.kind == kind
                        && s.pos.level == CRYPTS
                        && s.state == OpenState::Closed
                        && !s.hidden
                        && !s.gone
                        && s.burial.is_some()
                        && !self.is_false_grave(*id)
                        && !self.traps.iter().any(|t| t.on == Some(*id))
                        && (what != "chief" || size(self, s.pos) == 2)
                        && beside(self, s.pos).is_some()
                })
                .min_by_key(|(id, s)| {
                    let far = (s.pos.x - here.x).abs().max((s.pos.y - here.y).abs());
                    (far, id.0)
                })
                .map(|(id, s)| (id, s.pos));
            let Some((id, pos)) = found else {
                return "none".into();
            };
            if let Some(b) = self.structures[id.0 as usize].burial.as_mut() {
                b.lying = Some(Lying::Quiet);
            }
            let stand = beside(self, pos).unwrap_or(pos);
            self.player_mut().pos = stand;
            self.no_wandering = true;
            for a in self.actors.iter_mut().skip(1) {
                if a.pos.level == CRYPTS && a.pos.distance(pos) < 30 {
                    a.alive = false;
                }
            }
            if self.best_tool(ItemKind::Shovel).is_none() {
                self.hand(Find::plain(ItemKind::Shovel), &mut Vec::new());
            }
            self.refresh_sight();
        }
        let near = self
            .structures()
            .filter(|(_, s)| {
                (s.kind.is_burial() || s.kind == StructureKind::Remains)
                    && !s.gone
                    && s.pos.level == self.player().pos.level
                    && s.pos.distance(self.player().pos) <= 1
            })
            .min_by_key(|(id, s)| (s.kind == StructureKind::Remains, id.0))
            .map(|(id, _)| id);
        let Some(id) = near else {
            return "none".into();
        };
        if what == "open" {
            self.open_grave_for_test(id);
        }
        let st = self.structure(id);
        let bones = self.carried_kind(ItemKind::Bones);
        format!(
            "{} open {} bones {} first {} carried {} who {}",
            st.kind.name(),
            st.state == OpenState::Open,
            self.shows_bones(id),
            self.is_first_cairn(st.pos),
            bones.map_or("nobody".into(), |i| self.item(i).display_name()),
            self.dead_in(id).map_or("nobody".into(), Dead::name),
        )
    }
}

impl crate::entity::Item {
    /// Whose bones or ash it is.
    pub fn dead(&self) -> Option<Dead> {
        matches!(self.kind, ItemKind::Bones | ItemKind::Urn)
            .then(|| Dead::read(self.fuel))
            .flatten()
    }

    /// What it is called once the dead have said their name.
    pub(crate) fn dead_name(&self) -> Option<String> {
        let d = self.dead().filter(|d| d.is_known())?;
        let t = words();
        let form = if d.is_ash() { &t.urn } else { &t.bundle };
        Some(form.replace("{name}", &d.name()))
    }

    /// What Examine adds about whoever it is.
    pub(crate) fn dead_look(&self) -> Option<String> {
        let d = self.dead()?;
        Some(if d.is_ash() {
            d.bones()
        } else {
            words().bundle_look.replace("{bones}", &d.bones())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::loot::{Burial, TombState};
    use crate::spells::{Aim, Spell};
    use crate::task::Job;
    use crate::world::{Interaction, InteractionTarget};

    fn room() -> World {
        let mut w = World::from_rows(
            &[
                "#########",
                "#.......#",
                "#...@...#",
                "#.......#",
                "#########",
            ],
            Background::Necromancer,
            5,
        );
        w.no_wandering = true;
        w
    }

    fn beside(w: &World, dx: i32) -> GridPos {
        w.player().pos.offset(dx, 0)
    }

    fn act(w: &mut World, id: StructureId, what: Interaction) -> String {
        said(&w.perform(Action::Interact(InteractionTarget::Structure(id), what)))
    }

    fn said(events: &[Event]) -> String {
        let lines: Vec<&str> = events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) | Event::Whisper(m) => Some(m.as_str()),
                _ => None,
            })
            .collect();
        lines.join("\n")
    }

    fn ask(w: &mut World, at: GridPos, option: u8) -> String {
        let mut events = Vec::new();
        let aim = Aim {
            option,
            ..Aim::new(at)
        };
        assert_eq!(w.necro_valid(Spell::SpeakWithTheDead, aim), Ok(()));
        let who = w.speaker_at(at).unwrap();
        w.answer_for_test(who, option, &mut events);
        said(&events)
    }

    fn grave(w: &mut World, kind: StructureKind, dx: i32, lying: Lying) -> StructureId {
        let at = beside(w, dx);
        let id = w.spawn_structure(kind, at);
        let mut b = Burial::new(Rank::Warrior, 1, TombState::SealedDry);
        b.lying = Some(lying);
        w.bury(id, b);
        id
    }

    #[test]
    fn a_life_survives_being_packed_and_every_row_can_be_met() {
        let mut names = BTreeSet::new();
        for first in [false, true] {
            for rank in Rank::ALL {
                for n in 0..400u64 {
                    let d = Dead::cast(n.wrapping_mul(0x9e37_79b9_7f4a_7c15), rank, first, false);
                    assert_eq!(Dead::read(d.code()), Some(d));
                    assert!(d.who().is_none() && !d.is_known() && !d.has_spoken());
                    assert!(d.folk().trades[d.part(TRADE)].2.contains(&rank));
                    for line in [
                        d.tells_who(),
                        d.tells_death().into(),
                        d.tells_burial().into(),
                        d.tells_fear().into(),
                        d.bones(),
                    ] {
                        assert!(
                            !line.contains(['{', '[']) && line.ends_with('.')
                                || line.ends_with('?'),
                            "{line}"
                        );
                    }
                    names.insert(d.name());
                    let known = Dead(d.0 | SPOKEN | KNOWN);
                    assert_eq!(known.name(), d.name(), "asking changes nobody's name");
                }
            }
        }
        assert!(names.len() > 400, "{}", names.len());
        for who in Named::ALL {
            let d = Dead::named(who);
            assert_eq!(Dead::read(d.code()).and_then(Dead::who), Some(who));
            assert_eq!(d.name(), who.name());
        }
        assert_eq!(Dead::read(0), None);
        assert_eq!(Dead::read(u32::MAX), None);
    }

    #[test]
    fn an_opened_coffin_shows_its_bones_and_they_can_be_carried_off_and_laid_out() {
        let mut w = room();
        let id = grave(&mut w, StructureKind::Coffin, 1, Lying::Quiet);
        let who = w.dead_in(id).unwrap();
        assert!(!w.can_gather(id), "not through the lid");
        w.structures[id.0 as usize].state = OpenState::Open;
        w.unseal(id, &mut Vec::new(), true);
        assert_eq!(w.dead_in(id), Some(who), "the same one as before");
        assert!(w.shows_bones(id));
        assert!(act(&mut w, id, Interaction::Examine).contains(&who.bones()));
        let dread = w.player().dread;
        act(&mut w, id, Interaction::GatherBones);
        let item = w.carried_kind(ItemKind::Bones).expect("in the pack");
        assert_eq!(w.dead_of_item(item), Some(who));
        assert!(w.player().dread > dread);
        assert!(!w.shows_bones(id) && w.dead_in(id).is_none());
        assert!(act(&mut w, id, Interaction::Examine).contains(&words().taken_before));
        assert!(!w
            .interactions_at(w.structure(id).pos)
            .iter()
            .any(|(_, i)| *i == Interaction::GatherBones));

        // With an empty grave beside the looter they go back into it.
        let (label, _, live) = w.bones_label();
        assert!(live && label.contains("coffin"), "{label}");
        w.perform(Action::UseItem(item));
        assert_eq!(w.dead_in(id), Some(who));
        assert!(w.carried_kind(ItemKind::Bones).is_none());

        // Without one they are laid out on the ground, and taken up again.
        act(&mut w, id, Interaction::GatherBones);
        w.structures[id.0 as usize].gone = true;
        let item = w.carried_kind(ItemKind::Bones).unwrap();
        w.perform(Action::UseItem(item));
        let here = w.player().pos;
        let (heap, _) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Remains && s.pos == here)
            .expect("remains at the looter's feet");
        assert_eq!(w.dead_in(heap), Some(who));
        act(&mut w, heap, Interaction::GatherBones);
        let item = w.carried_kind(ItemKind::Bones).unwrap();
        assert_eq!(w.dead_of_item(item), Some(who));
        assert!(w.structure(heap).gone);
    }

    #[test]
    fn who_gets_up_and_what_was_nobody_leave_no_bones() {
        let mut w = room();
        let up = grave(&mut w, StructureKind::PitGrave, 1, Lying::Restless);
        let odd = grave(&mut w, StructureKind::Coffin, -1, Lying::Odd);
        assert!(w.dead_in(up).is_some() && w.dead_in(odd).is_none());
        for id in [up, odd] {
            w.structures[id.0 as usize].state = OpenState::Open;
            w.unseal(id, &mut Vec::new(), true);
            assert_eq!(w.dead_in(id), None);
        }
        assert_eq!(
            w.bones_note(up).as_deref(),
            Some(words().taken_before.as_str())
        );
        assert_eq!(w.bones_note(odd), None);
        assert!(w.actors().any(|(_, a)| a.kind == ActorKind::BoneWalker));
    }

    #[test]
    fn the_dead_answer_as_themselves_and_once() {
        let mut w = room();
        let id = grave(&mut w, StructureKind::Sarcophagus, 1, Lying::Quiet);
        let at = w.structure(id).pos;
        let who = w.dead_in(id).unwrap();
        let told = ask(&mut w, at, 4);
        assert!(told.contains(&who.name()), "{told}");
        assert!(w.dead_in(id).unwrap().is_known());
        assert_eq!(w.speaker_at(at), None, "one answer each");

        // The bones say no more when they are taken elsewhere.
        w.structures[id.0 as usize].state = OpenState::Open;
        w.unseal(id, &mut Vec::new(), true);
        act(&mut w, id, Interaction::GatherBones);
        let item = w.carried_kind(ItemKind::Bones).unwrap();
        assert!(w.item(item).display_name().contains(&who.name()));
        assert_eq!(w.speaker_at(w.player().pos), None);
        w.structures[id.0 as usize].gone = true;
        w.perform(Action::UseItem(item));
        assert_eq!(w.speaker_at(w.player().pos), None);

        for (option, line) in [
            (0, who.tells_death()),
            (5, who.tells_burial()),
            (7, who.tells_fear()),
        ] {
            let mut w = room();
            let id = grave(&mut w, StructureKind::Sarcophagus, 1, Lying::Quiet);
            let at = w.structure(id).pos;
            assert!(ask(&mut w, at, option).contains(line), "{option}");
        }
    }

    #[test]
    fn an_urn_holds_ash_that_speaks_and_does_not_get_up() {
        let mut w = room();
        let urn = grave(&mut w, StructureKind::Urn, 1, Lying::Quiet);
        let who = w.dead_in(urn).unwrap();
        assert!(who.is_ash() && !w.shows_bones(urn) && !w.can_gather(urn));
        w.structures[urn.0 as usize].state = OpenState::Open;
        assert_eq!(w.bones_note(urn), Some(words().ash.clone()));
        w.player_mut().equipment = Default::default();
        act(&mut w, urn, Interaction::Lift);
        let item = w.carried_kind(ItemKind::Urn).expect("in the arms");
        assert_eq!(w.dead_of_item(item), Some(who));
        let here = w.player().pos;
        assert!(ask(&mut w, here, 0).contains(who.tells_death()));
        assert!(w.dead_of_item(item).unwrap().has_spoken());
        assert!(w.necro_valid(Spell::RaiseDead, Aim::new(here)).is_err());
    }

    #[test]
    fn bones_with_a_name_are_not_raised_cut_up_or_sold() {
        let mut w = room();
        let at = beside(&w, 1);
        let heap = w.place_structure(StructureKind::Remains, at, None);
        let aim = Aim::new(at);
        assert_eq!(w.necro_valid(Spell::RaiseDead, aim), Ok(()));
        w.name_remains(heap, Named::Hedda);
        assert!(w.necro_valid(Spell::RaiseDead, aim).is_err());
        assert!(w.necro_valid(Spell::CorpseExplosion, aim).is_err());
        assert_eq!(w.necro_valid(Spell::SpeakWithTheDead, aim), Ok(()));
        assert_eq!(w.carries_bones_of(Named::Hedda), None);
        act(&mut w, heap, Interaction::GatherBones);
        let item = w.carries_bones_of(Named::Hedda).unwrap();
        assert_eq!(w.item(item).display_name(), "bones of Hedda Wall-Maker");
        assert!(!w.blade_is_taken(item), "left on a dead looter");

        let mut camp = World::new_practice(
            7,
            "Ansa",
            Background::Thief.character(),
            Some(Background::Thief),
        );
        camp.start_at_camp(30);
        for (who, sold) in [(Dead::named(Named::Hedda), false), (who_ever(), true)] {
            let item = camp
                .hand(Find::plain(ItemKind::Bones), &mut Vec::new())
                .unwrap();
            camp.items[item.0 as usize].fuel = who.code();
            let bid = camp.bid(crate::camp::Trader::Witch, item);
            assert_eq!(bid.is_some(), sold);
            assert!(!camp.bones_label().2, "not in camp");
        }
    }

    fn who_ever() -> Dead {
        Dead::cast(99, Rank::Commoner, false, false)
    }

    #[test]
    fn the_lone_tombs_with_no_floors_under_them_hold_somebody_with_a_name() {
        for (tomb, who) in &rules().tombs {
            let mut w = room();
            let id = grave(&mut w, StructureKind::Sarcophagus, 1, Lying::Restless);
            name_the_chief(&mut w, *tomb, Some(id));
            let coffin = grave(&mut w, StructureKind::Coffin, -1, Lying::Quiet);
            w.move_dead(id, coffin);
            assert_eq!(w.dead_in(coffin).and_then(Dead::who), Some(*who));
            assert_eq!(w.structure(id).burial.unwrap().lying, Some(Lying::Quiet));
        }
        let level = Tomb::ALL.into_iter().filter(|t| !t.is_sunk());
        assert_eq!(rules().tombs.len(), level.count());
    }

    #[test]
    fn a_pit_is_dug_out_with_a_shovel_and_with_nothing_else() {
        let mut w = room();
        let pit = grave(&mut w, StructureKind::PitGrave, 1, Lying::Quiet);
        for i in w.carried_items() {
            if w.item(i).kind == ItemKind::Shovel {
                w.destroy_item(i);
            }
        }
        assert!(w.jobs_for(pit).is_empty());
        assert!(act(&mut w, pit, Interaction::Work(Job::DigGrave)).contains("shovel"));
        assert!(w
            .hand(Find::plain(ItemKind::Shovel), &mut Vec::new())
            .is_some());
        assert_eq!(w.jobs_for(pit), vec![Job::DigGrave]);
        act(&mut w, pit, Interaction::Work(Job::DigGrave));
        for _ in 0..400 {
            if w.structure(pit).state == OpenState::Open {
                break;
            }
            if w.task().is_some() {
                w.perform(Action::Continue);
            } else {
                act(&mut w, pit, Interaction::Work(Job::DigGrave));
            }
        }
        assert_eq!(w.structure(pit).state, OpenState::Open);
        assert!(w.structure(pit).burial.is_none() && w.shows_bones(pit));
        assert!(w
            .interactions_at(w.structure(pit).pos)
            .iter()
            .any(|(_, i)| *i == Interaction::Rummage));
        assert!(w.is_passable(w.structure(pit).pos));
    }

    #[test]
    fn some_cairns_are_of_the_bronze_age_and_burned_nobody() {
        let (mut cairns, mut first, mut pits, mut urns) = (0, 0, 0, 0);
        for seed in 1..=6 {
            let w = crate::field::roll_field_for_test(seed);
            for (n, info) in w.mound_info.iter().enumerate() {
                let zone = n as u16 + 1;
                let old = w.remains.first.contains(&zone);
                cairns += usize::from(info.size == 0);
                first += usize::from(old);
                assert!(!old || info.size == 0 && !w.burns_its_dead(zone));
                urns += usize::from(w.burns_its_dead(zone));
            }
            for (id, s) in w.structures() {
                if s.kind == StructureKind::PitGrave {
                    pits += 1;
                    assert!(w.is_first_cairn(s.pos) && s.burial.is_some());
                    assert!(w.dead_in(id).unwrap().is_first());
                    assert!(w.burial_note(id).unwrap().contains("Bronze Age"));
                } else if s.kind == StructureKind::Urn && s.burial.is_some() {
                    assert!(w.dead_in(id).is_some_and(|d| d.is_ash() && !d.is_first()));
                }
            }
        }
        println!(
            "{cairns} cairns, {first} of the Bronze Age, {pits} pits, {urns} mounds with urns"
        );
        assert!(first * 5 >= cairns, "{first} of {cairns}");
        assert!(pits * 8 >= first, "{pits} of {first}");
    }
}
