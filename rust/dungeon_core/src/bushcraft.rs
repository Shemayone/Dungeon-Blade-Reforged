//! Living out in the open country: dead wood, fires, lean-tos, berries and
//! mushrooms, fishing, smoking meat, sleeping out, and the cold that makes
//! all of it worth the trouble.
//!
//! Everything here is done on the open ground of a hexagon
//! ([`World::on_open_land`]) and nowhere else: not in camp, not in the
//! village, not among the mounds of a burial field. The looter points at
//! the tile, and [`World::outdoor_acts`] says what can be done there. The
//! numbers are in `data/bushcraft.ron`, the words in
//! `data/text/bushcraft.ron`.
//!
//! What was picked or cut stays with the ground ([`Patch`]); how cold the
//! looter is and what they ate goes with them ([`Living`]).

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::action::{cost, Action};
use crate::actor::{ActorId, ActorKind};
use crate::brew::MakeRow;
use crate::check::{self, Difficulty, Modifier};
use crate::country::Hex;
use crate::entity::{ItemId, ItemKind, OpenState, StructureId, StructureKind};
use crate::field::SURFACE;
use crate::flora::Under;
use crate::geom::{Dir8, GridPos};
use crate::ground::{self, Crop};
use crate::light::{day_phase, DayPhase, DAY_TURNS, NIGHT_TURNS};
use crate::loot::Find;
use crate::noise::Sound;
use crate::road::Weather;
use crate::rules::Skill;
use crate::spots::Spot;
use crate::swim::{SwimWords, Swimming};
use crate::task::{Job, Task};
use crate::tile::{Cover, Growth, Tile};
use crate::tracks::Print;
use crate::treetop::{climbable, Climbing, TreeWords};
use crate::world::{Event, Interaction, InteractionTarget, World};
use crate::wound::{Location, Severity};

const DAY: u64 = DAY_TURNS + NIGHT_TURNS;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WoodRules {
    gather_turns: u32,
    gathered: u32,
    chop_turns: u32,
    chopped: u32,
    chop_stamina: i32,
    hew_turns: u32,
    hewn: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FireRules {
    wood: u32,
    turns: u32,
    burns: u32,
    most: u32,
    light: i32,
    warms: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShelterRules {
    wood: u32,
    turns: u32,
    days: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FishRules {
    turns: u32,
    a_day: u8,
    deep: i32,
    rain: i32,
    dusk: i32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SmokeRules {
    turns: u32,
    pieces: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ColdRules {
    night: i32,
    rain: i32,
    wind: i32,
    water: i32,
    eases: i32,
    hide: i32,
    blanket: i32,
    shelter: i32,
    fire: i32,
    cold: i32,
    freezing: i32,
    step: i32,
}

/// The numbers of `data/bushcraft.ron`.
/// Snares for small game (`tracks.rs`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Snaring {
    turns: u32,
    pub catches: u32,
    pub on_a_path: u32,
    pub by_cover: u32,
    pub apart: u32,
    pub crowded: u32,
}

/// Traps of willow for fish.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Trapping {
    weave: u32,
    turns: u32,
    catches: u32,
    deep: u32,
    reeds: u32,
    apart: u32,
    crowded: u32,
    holds: u32,
}

/// What is taken out of the fields.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pulling {
    turns: u32,
    opinion: i8,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    climbing: Climbing,
    swimming: Swimming,
    wood: WoodRules,
    fire: FireRules,
    lean_to: ShelterRules,
    again_days: u64,
    handfuls: u8,
    berries_keep: u64,
    false_cep: u32,
    roast_keeps: u64,
    fish: FishRules,
    smoke: SmokeRules,
    snare: Snaring,
    trap: Trapping,
    field: Pulling,
    cold: ColdRules,
    good_night: i32,
}

/// What a line of a menu says, and the note under it.
type Line = (String, String);

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    not_now: String,
    out_of_reach: String,
    no_room: String,
    gather_wood: Line,
    chop: Line,
    hew: Line,
    hewn: String,
    chop_no_axe: String,
    pick: Line,
    build_fire: Line,
    no_wood: String,
    build_shelter: Line,
    fish: Line,
    fished_out: String,
    fish_no_gear: String,
    feed: String,
    put_out: String,
    smoke: String,
    sleep: String,
    sleep_under: String,
    take_down: String,
    berries: [String; 4],
    gathered_wood: String,
    chopped: String,
    spent: String,
    picked: [String; 3],
    picked_poor: String,
    ceps: String,
    ceps_unsure: String,
    fire_built: String,
    fire_wet: String,
    fire_fed: String,
    fire_full: String,
    fire_out: String,
    fire_dies: String,
    shelter_built: String,
    shelter_down: String,
    caught: String,
    caught_two: String,
    speared: String,
    caught_none: String,
    smoked: String,
    smoke_nothing: String,
    smoke_spoiled: String,
    work_left: String,
    eat_berries: Line,
    ate_berries: String,
    ate_enough: String,
    eat_mushrooms: Line,
    mushrooms_no_fire: String,
    ate_mushrooms: String,
    mushroom_sick: String,
    eat_raw_fish: String,
    eat_roast_fish: String,
    ate_roast_fish: String,
    eat_smoked: Line,
    ate_smoked: String,
    eat_honey: (String, String),
    ate_honey: String,
    dawn_smoked: String,
    dawn_berries: String,
    dawn_greens: String,
    turned_fish: String,
    turned_roast: String,
    turned_berries: String,
    eaten: String,
    not_dark: String,
    banked: String,
    no_fire: String,
    fire_lasts: String,
    fire_short: String,
    nothing_comes: String,
    slept_warm: String,
    slept_well: String,
    slept_cold: String,
    broken: String,
    grows_cold: String,
    freezing: String,
    warm_again: String,
    pub(crate) cold_modifier: String,
    harm: String,
    fire_name: String,
    fire_look: String,
    ash_name: String,
    ash_look: String,
    lean_to_name: String,
    lean_to_look: String,
    set_snare: Line,
    no_snare: String,
    reset_snare: String,
    drink: String,
    drank: String,
    snare_set: String,
    snare_down: String,
    snare_name: String,
    snare_look: String,
    sprung_name: String,
    sprung_look: String,
    weave: Line,
    woven: String,
    set_trap: Line,
    trap_set: String,
    empty_trap: String,
    climb: Line,
    pull: Line,
    swim: Line,
    swimming: SwimWords,
    pulled: [String; 3],
    seen_pulling: String,
    eat_greens: Line,
    ate_greens: String,
    eat_stew: Line,
    ate_stew: String,
    crops: [String; 3],
    treetop: TreeWords,
    trap_emptied: String,
    trap_up: String,
    trap_name: String,
    trap_look: String,
    full_name: String,
    full_look: String,
    doing: [String; 12],
    willow_name: String,
    wood_name: String,
    log_name: String,
    tree_name: String,
    water_name: String,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/bushcraft.ron")).expect("data/bushcraft.ron")
});

static WORDS: LazyLock<Words> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/text/bushcraft.ron"))
        .expect("data/text/bushcraft.ron")
});

/// How snares do, for `tracks.rs`.
pub(crate) fn snare_rules() -> &'static Snaring {
    &RULES.snare
}

pub(crate) fn climbing() -> &'static Climbing {
    &RULES.climbing
}

pub(crate) fn swimming() -> &'static Swimming {
    &RULES.swimming
}

pub(crate) fn swim_words() -> &'static SwimWords {
    &WORDS.swimming
}

pub(crate) fn tree_words() -> &'static TreeWords {
    &WORDS.treetop
}

pub fn words() -> &'static Words {
    &WORDS
}

/// What the looter has put up in the open country. A fire is `Open` while
/// it burns, and its `base_turns` is the turn it burns down on; those of a
/// lean-to are the day it falls in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Raised {
    Fire,
    LeanTo,
    /// `Open` while it is set; its `base_turns` is the day it was last
    /// looked at (`tracks.rs`).
    Snare,
    /// A trap of willow in the shallows; its `base_turns` is the day it was
    /// set or last emptied. What is in it is worked out from that.
    Withy,
}

impl Raised {
    pub const ALL: [Raised; 4] = [Raised::Fire, Raised::LeanTo, Raised::Snare, Raised::Withy];

    pub fn name(self) -> &'static str {
        match self {
            Self::Fire => &WORDS.fire_name,
            Self::LeanTo => &WORDS.lean_to_name,
            Self::Snare => &WORDS.snare_name,
            Self::Withy => &WORDS.trap_name,
        }
    }

    pub fn examine(self) -> &'static str {
        match self {
            Self::Fire => &WORDS.fire_look,
            Self::LeanTo => &WORDS.lean_to_look,
            Self::Snare => &WORDS.snare_look,
            Self::Withy => &WORDS.trap_look,
        }
    }
}

/// Something done in the open country.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Work {
    /// Pick what lies or grows on the tile: wood, berries, mushrooms.
    Gather,
    /// Cut a tree or a fallen trunk up for the fire.
    Chop,
    Fish,
    BuildFire,
    BuildShelter,
    /// Wood on the fire.
    Feed,
    PutOut,
    Smoke,
    Sleep,
    TakeDown,
    SetSnare,
    /// A snare that has sprung, set again.
    Reset,
    /// From the brook, and the skins filled while the looter is at it.
    Drink,
    /// A trap for fish out of the rods of a willow, and what becomes of it.
    Weave,
    SetTrap,
    Empty,
    /// Up a tree, for a look round.
    Climb,
    /// Somebody else's cabbages.
    Pull,
    /// Through the deep water to the other side (`swim.rs`).
    Swim,
    /// Cut a tree into stakes for the palisade (`palisade.rs`).
    Hew,
}

impl Work {
    pub fn label(self) -> &'static str {
        let t = &*WORDS;
        match self {
            Self::Gather => &t.gather_wood.0,
            Self::Chop => &t.chop.0,
            Self::Fish => &t.fish.0,
            Self::BuildFire => &t.build_fire.0,
            Self::BuildShelter => &t.build_shelter.0,
            Self::Feed => &t.feed,
            Self::PutOut => &t.put_out,
            Self::Smoke => &t.smoke,
            Self::Sleep => &t.sleep,
            Self::TakeDown => &t.take_down,
            Self::SetSnare => &t.set_snare.0,
            Self::Reset => &t.reset_snare,
            Self::Drink => &t.drink,
            Self::Weave => &t.weave.0,
            Self::SetTrap => &t.set_trap.0,
            Self::Empty => &t.empty_trap,
            Self::Climb => &t.climb.0,
            Self::Pull => &t.pull.0,
            Self::Swim => &t.swim.0,
            Self::Hew => &t.hew.0,
        }
    }

    /// The work as the bar over the map names it.
    pub fn doing(self) -> &'static str {
        let n = match self {
            Self::Gather | Self::Pull => 0,
            Self::Chop | Self::Hew => 1,
            Self::Fish => 2,
            Self::BuildFire => 3,
            Self::BuildShelter => 4,
            Self::Smoke => 5,
            Self::SetSnare | Self::Reset => 7,
            Self::Weave => 8,
            Self::SetTrap | Self::Empty => 9,
            Self::Climb => 10,
            Self::Swim => 11,
            _ => 6,
        };
        &WORDS.doing[n]
    }

    fn turns(self) -> u32 {
        let r = &*RULES;
        match self {
            Self::Gather => r.wood.gather_turns,
            Self::Chop => r.wood.chop_turns,
            Self::Hew => r.wood.hew_turns,
            Self::Fish => r.fish.turns,
            Self::BuildFire => r.fire.turns,
            Self::BuildShelter => r.lean_to.turns,
            Self::Smoke => r.smoke.turns,
            Self::Feed | Self::PutOut | Self::Sleep | Self::TakeDown | Self::Drink => 5,
            Self::SetSnare | Self::Reset => r.snare.turns,
            Self::Weave => r.trap.weave,
            Self::Climb => r.climbing.turns,
            Self::Pull => r.field.turns,
            Self::Swim => r.swimming.turns,
            Self::SetTrap | Self::Empty => r.trap.turns,
        }
    }
}

/// What was taken from the ground in hand, by tile, and when.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patch {
    pub(crate) picked: BTreeMap<(i32, i32), u64>,
    /// The prints of the animals, by tile (`tracks.rs`), and the trail the
    /// looter was last told of.
    pub(crate) prints: BTreeMap<(i32, i32), Print>,
    pub(crate) noted: Option<(ActorKind, u32)>,
    /// The small places that stand here (`spots.rs`), and whether each has
    /// been told of. None until they have been set out.
    pub(crate) spots: Option<Vec<(StructureId, bool)>>,
    /// The household that was built here (`homes.rs`), who lives in it, and
    /// whether the looter has seen it.
    pub(crate) home: Option<(crate::homes::Home, StructureId, bool)>,
}

/// What goes with the looter wherever they are.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Living {
    /// How far the cold has got, in tenths.
    pub(crate) cold: i32,
    /// The day berries were last eaten on, and how many handfuls.
    handfuls: (u64, u8),
    /// The day each water was last fished, and what came out of it.
    fished: BTreeMap<Hex, (u64, u8)>,
    /// The small places and the beasts of prey the looter knows of, by
    /// hexagon, for the map of the country.
    pub(crate) places: BTreeMap<Hex, Vec<Spot>>,
    pub(crate) beasts: BTreeMap<Hex, Vec<ActorKind>>,
    /// How they stand with the households out there (`homes.rs`).
    pub(crate) homes: BTreeMap<crate::homes::Home, crate::homes::Acquaintance>,
}

/// Appended to the world: what living out has left behind.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bush {
    pub(crate) patch: Patch,
    pub(crate) living: Living,
}

/// Berries and mushrooms, by their place in the words.
fn fruit(what: Under) -> Option<usize> {
    match what {
        Under::Bilberry => Some(0),
        Under::Crowberry => Some(1),
        Under::Cloudberry => Some(2),
        Under::Cep => Some(3),
        _ => None,
    }
}

/// What is pulled up in one piece, by its place in the words.
fn pulled(crop: Crop) -> Option<usize> {
    match crop {
        Crop::Cabbage => Some(0),
        Crop::Onion => Some(1),
        Crop::Turnip => Some(2),
        _ => None,
    }
}

fn say(events: &mut Vec<Event>, text: impl Into<String>) {
    events.push(Event::Message(text.into()));
}

impl World {
    fn raised_at(&self, at: GridPos) -> Option<(StructureId, Raised)> {
        let cell = self.levels.get(at.level)?.cell(at.x, at.y)?;
        cell.structures.iter().find_map(|&s| {
            let st = self.structure(s);
            match st.kind {
                StructureKind::Raised(what) if !st.gone => Some((s, what)),
                _ => None,
            }
        })
    }

    /// Whether a fire of the looter's own is burning.
    pub fn fire_burns(&self, s: StructureId) -> bool {
        let st = self.structure(s);
        st.kind == StructureKind::Raised(Raised::Fire)
            && !st.gone
            && st.state == OpenState::Open
            && u64::from(st.base_turns) > self.turn()
    }

    /// How far such a fire is seen, if the structure is one that burns.
    pub(crate) fn camp_fire_light(&self, s: StructureId) -> Option<i32> {
        self.fire_burns(s).then_some(RULES.fire.light)
    }

    /// The nearest burning fire within so many tiles.
    fn fire_within(&self, reach: u32) -> Option<StructureId> {
        let here = self.player().pos;
        let r = reach as i32;
        (-r..=r)
            .flat_map(|dy| (-r..=r).map(move |dx| here.offset(dx, dy)))
            .filter_map(|p| self.raised_at(p))
            .find(|(s, _)| self.fire_burns(*s))
            .map(|(s, _)| s)
    }

    pub(crate) fn camp_fire_within(&self, reach: u32) -> bool {
        self.fire_within(reach).is_some()
    }

    /// Whether the looter stands beside a fire of their own, to cook on.
    pub(crate) fn camp_fire_beside(&self) -> bool {
        self.fire_within(1).is_some()
    }

    /// Whether the looter is under a lean-to, or a step from one.
    pub fn sheltered(&self) -> bool {
        let here = self.player().pos;
        Dir8::ALL
            .iter()
            .map(|d| {
                let (dx, dy) = d.delta();
                here.offset(dx, dy)
            })
            .chain([here])
            .any(|p| {
                matches!(self.raised_at(p), Some((_, Raised::LeanTo)))
                    || self.spot_at(p).is_some_and(|(_, spot)| spot.has_roof())
            })
    }

    /// Whether somebody could live off the land where they stand.
    fn out_in_the_open(&self) -> bool {
        self.open_place(self.player().pos).is_some()
    }

    /// What was picked on a tile and has not grown again.
    pub(crate) fn picked_bare(&self, at: GridPos) -> bool {
        self.bush
            .patch
            .picked
            .get(&(at.x, at.y))
            .is_some_and(|t| t + RULES.again_days * DAY > self.turn())
    }

    // ---- what can be done, and where ------------------------------------

    fn felling(&self, at: GridPos, out: &mut Vec<(InteractionTarget, Interaction)>) {
        if !choppable(self.levels[at.level].tile(at.x, at.y)) || self.axe().is_none() {
            return;
        }
        let ground = InteractionTarget::Ground(at);
        out.push((ground, Interaction::Outdoors(Work::Chop)));
        let (stand, all) = self.palisade();
        if stand < all {
            out.push((ground, Interaction::Outdoors(Work::Hew)));
        }
    }

    /// What the hands can do on a tile beside the looter or under them,
    /// in the order a menu gives it. Fires and shelters are not among
    /// them on bare ground: [`World::outdoor_rows`] has those.
    pub fn outdoor_acts(&self, at: GridPos) -> Vec<(InteractionTarget, Interaction)> {
        let here = self.player().pos;
        let mut out = Vec::new();
        if !(at == here || at.is_adjacent(here)) {
            return out;
        }
        if self.open_place(at).is_none() {
            // Between the tents of the camp there are trees to fell and
            // nothing else to live on.
            if self.camp_tile(at) == Some(' ') {
                self.felling(at, &mut out);
            }
            return out;
        }
        if let Some((s, what)) = self.raised_at(at) {
            let mut add = |w| out.push((InteractionTarget::Structure(s), Interaction::Outdoors(w)));
            match what {
                Raised::Fire => {
                    let burns = self.fire_burns(s);
                    if self.fuel_at_hand() > 0 {
                        add(Work::Feed);
                    }
                    if burns {
                        if self.raw_at_hand().next().is_some() {
                            add(Work::Smoke);
                        }
                        if self.country_night() {
                            add(Work::Sleep);
                        }
                        add(Work::PutOut);
                    }
                }
                Raised::LeanTo => {
                    if self.country_night() {
                        add(Work::Sleep);
                    }
                    add(Work::TakeDown);
                }
                Raised::Snare => {
                    if self.structure(s).state == OpenState::Closed {
                        add(Work::Reset);
                    }
                    add(Work::TakeDown);
                }
                Raised::Withy => {
                    if self.fish_in(s) > 0 {
                        add(Work::Empty);
                    }
                    add(Work::TakeDown);
                }
            }
            return out;
        }
        if let Some((s, spot)) = self.spot_at(at) {
            let target = InteractionTarget::Structure(s);
            if spot.has_water() && self.wants_water() {
                out.push((target, Interaction::Outdoors(Work::Drink)));
            }
            if spot.has_roof() && self.country_night() {
                out.push((target, Interaction::Outdoors(Work::Sleep)));
            }
            return out;
        }
        let ground = InteractionTarget::Ground(at);
        if self.pickable(at).is_some() {
            out.push((ground, Interaction::Outdoors(Work::Gather)));
        }
        if self.crop_on(at).and_then(pulled).is_some() {
            out.push((ground, Interaction::Outdoors(Work::Pull)));
        }
        let tile = self.levels[SURFACE].tile(at.x, at.y);
        self.felling(at, &mut out);
        if tile.growth() == Some(Growth::Willow) && !self.picked_bare(at) {
            out.push((ground, Interaction::Outdoors(Work::Weave)));
        }
        if climbable(tile) {
            out.push((ground, Interaction::Outdoors(Work::Climb)));
        }
        if self.carried_count(ItemKind::WithyTrap) > 0 && self.trap_goes_in(at) {
            out.push((ground, Interaction::Outdoors(Work::SetTrap)));
        }
        if matches!(tile, Tile::Water { .. }) && self.wants_water() {
            out.push((ground, Interaction::Outdoors(Work::Drink)));
        }
        if matches!(tile, Tile::Water { .. }) && self.fishing_gear(at).is_some() {
            out.push((ground, Interaction::Outdoors(Work::Fish)));
        }
        if self.far_bank(at).is_some() {
            out.push((ground, Interaction::Outdoors(Work::Swim)));
        }
        out
    }

    /// What there is to pick on a tile.
    fn pickable(&self, at: GridPos) -> Option<Under> {
        self.undergrowth(at)
            .map(|(what, _)| what)
            .filter(|what| *what == Under::Twigs || fruit(*what).is_some())
    }

    /// What a tile is called on a menu.
    pub fn ground_name(&self, at: GridPos) -> &'static str {
        let t = &*WORDS;
        if let Some(what) = self.pickable(at) {
            return fruit(what).map_or(&t.wood_name, |n| &t.berries[n]);
        }
        if let Some(n) = self.crop_on(at).and_then(pulled) {
            return &t.crops[n];
        }
        match self.levels[at.level].tile(at.x, at.y) {
            Tile::Water { .. } => &t.water_name,
            tile if tile.growth() == Some(Growth::Log) => &t.log_name,
            tile if tile.growth() == Some(Growth::Willow) => &t.willow_name,
            _ => &t.tree_name,
        }
    }

    /// Fires and shelters, for the menu over a tile and for the making
    /// list: where one could stand and what it wants.
    pub(crate) fn outdoor_rows(&self, at: GridPos) -> Vec<MakeRow> {
        let (r, t) = (&*RULES, &*WORDS);
        if !self.room_to_build(at) {
            return Vec::new();
        }
        let have = self.fuel_at_hand();
        let mut rows = Vec::new();
        for (work, wood, (label, note)) in [
            (Work::BuildFire, r.fire.wood, &t.build_fire),
            (Work::BuildShelter, r.lean_to.wood, &t.build_shelter),
        ] {
            let live = have >= wood;
            let turns = match work {
                Work::BuildFire => r.fire.wood * r.fire.burns,
                _ => r.lean_to.turns,
            };
            let note = if live { note } else { &t.no_wood };
            rows.push(MakeRow {
                label: label.clone(),
                price: format!("{} turns", work.turns()),
                note: note
                    .replace("{wood}", &wood.to_string())
                    .replace("{have}", &have.to_string())
                    .replace("{n}", &turns.to_string()),
                live,
                act: Action::Interact(InteractionTarget::Ground(at), Interaction::Outdoors(work)),
            });
        }
        if self.carried_count(ItemKind::Snare) > 0 {
            let (label, note) = &t.set_snare;
            rows.push(MakeRow {
                label: label.clone(),
                price: format!("{} turns", r.snare.turns),
                note: note.replace("{n}", &self.snare_chance(at).to_string()),
                live: true,
                act: Action::Interact(
                    InteractionTarget::Ground(at),
                    Interaction::Outdoors(Work::SetSnare),
                ),
            });
        }
        rows
    }

    /// The nearest place beside the looter where a fire could be laid.
    pub(crate) fn building_place(&self) -> Option<GridPos> {
        let here = self.player().pos;
        Dir8::ALL
            .iter()
            .map(|d| {
                let (dx, dy) = d.delta();
                here.offset(dx, dy)
            })
            .find(|p| self.room_to_build(*p))
    }

    fn room_to_build(&self, at: GridPos) -> bool {
        at.is_adjacent(self.player().pos)
            && self.open_place(at).is_some()
            && self.actor_at(at).is_none()
            && self.levels[SURFACE]
                .cell(at.x, at.y)
                .is_some_and(|c| c.structures.iter().all(|s| self.structure(*s).gone))
            && matches!(self.levels[SURFACE].tile(at.x, at.y),
                t @ Tile::Grass { .. } if t.cover() != Some(Cover::Plough))
    }

    /// Pieces of wood that would go on a fire.
    fn fuel_at_hand(&self) -> u32 {
        self.carried_count(ItemKind::Firewood) + self.carried_count(ItemKind::Plank)
    }

    /// Uses wood up, dead branches before sawn planks.
    fn burn_wood(&mut self, n: u32) {
        let branches = self.carried_count(ItemKind::Firewood).min(n);
        self.spend(ItemKind::Firewood, branches);
        self.spend(ItemKind::Plank, n - branches);
    }

    fn axe(&self) -> Option<ItemKind> {
        [ItemKind::Axe, ItemKind::Handaxe, ItemKind::TwoHandedAxe]
            .into_iter()
            .find(|k| self.carried_count(*k) > 0)
    }

    /// What the looter would fish a tile of water with: a line anywhere,
    /// a spear where the water can be waded.
    fn fishing_gear(&self, at: GridPos) -> Option<ItemKind> {
        let shallow = matches!(
            self.levels[SURFACE].tile(at.x, at.y),
            Tile::Water { deep: false }
        );
        if self.carried_count(ItemKind::FishingRod) > 0 {
            Some(ItemKind::FishingRod)
        } else {
            [ItemKind::Spear, ItemKind::Javelin]
                .into_iter()
                .find(|k| shallow && self.carried_count(*k) > 0)
        }
    }

    /// Raw meat and fish carried.
    fn raw_at_hand(&self) -> impl Iterator<Item = ItemId> + '_ {
        self.carried_items()
            .into_iter()
            .filter(|i| matches!(self.item(*i).kind, ItemKind::RawMeat | ItemKind::RawFish))
    }

    // ---- doing it --------------------------------------------------------

    /// Sets to something in the open country, on the ground or on what was
    /// put up there. What takes a while goes a turn at a time, like any
    /// other long work, and stops when something comes.
    pub(crate) fn outdoors(
        &mut self,
        target: InteractionTarget,
        work: Work,
        events: &mut Vec<Event>,
    ) -> u32 {
        let t = &*WORDS;
        let at = match target {
            InteractionTarget::Ground(at) => at,
            InteractionTarget::Structure(s) => self.structure(s).pos,
            _ => return cost::FREE,
        };
        if let Some(why) = self.cannot_do(at, work) {
            say(events, why);
            return cost::FREE;
        }
        match work {
            Work::Feed => return self.feed_fire(at, events),
            Work::PutOut => {
                if let Some((s, _)) = self.raised_at(at) {
                    self.structures[s.0 as usize].state = OpenState::Closed;
                }
                self.make_noise(at, 0, Sound::FlameOut, ActorId::PLAYER, false, events);
                say(events, &t.fire_out);
                return work.turns() * cost::STEP;
            }
            Work::TakeDown => return self.take_down(at, events),
            Work::Sleep => return self.sleep_out(events),
            _ => {}
        }
        self.task = Some(Task {
            job: Job::Outdoors {
                work,
                at,
                done: 0,
                total: self.paced(work.turns()),
            },
            target: None,
            tool: None,
            loudness: 0,
            sound: Sound::Step,
            stamina: 0,
        });
        self.continue_task(events)
    }

    /// Why something cannot be done on a tile now, if it cannot.
    fn cannot_do(&self, at: GridPos, work: Work) -> Option<String> {
        let (r, t) = (&*RULES, &*WORDS);
        if let Some(near) = self.hunter_in_view() {
            return Some(t.not_now.replace("{who}", self.actor_name(near)));
        }
        let lacks = |wood: u32| {
            let have = self.fuel_at_hand();
            (have < wood).then(|| {
                t.no_wood
                    .replace("{wood}", &wood.to_string())
                    .replace("{have}", &have.to_string())
            })
        };
        match work {
            Work::BuildFire | Work::BuildShelter => {
                if !self.room_to_build(at) {
                    return Some(t.no_room.clone());
                }
                lacks(if work == Work::BuildFire {
                    r.fire.wood
                } else {
                    r.lean_to.wood
                })
            }
            Work::SetSnare if !self.room_to_build(at) => Some(t.no_room.clone()),
            Work::SetSnare => {
                (self.carried_count(ItemKind::Snare) == 0).then(|| t.no_snare.clone())
            }
            Work::Chop | Work::Hew if self.player().stamina < r.wood.chop_stamina => {
                Some(t.spent.clone())
            }
            Work::Climb if self.cannot_climb().is_some() => self.cannot_climb(),
            Work::Swim if self.cannot_swim(at).is_some() => self.cannot_swim(at),
            Work::Fish if self.fish_left() == 0 => Some(t.fished_out.clone()),
            _ => {
                let can = self
                    .outdoor_acts(at)
                    .iter()
                    .any(|(_, i)| *i == Interaction::Outdoors(work));
                (!can).then(|| {
                    match work {
                        Work::Chop | Work::Hew => &t.chop_no_axe,
                        Work::Fish => &t.fish_no_gear,
                        Work::Smoke => &t.smoke_nothing,
                        Work::Sleep => &t.not_dark,
                        _ => &t.out_of_reach,
                    }
                    .clone()
                })
            }
        }
    }

    /// One more turn of work in the open country.
    pub(crate) fn outdoor_turn(&mut self, events: &mut Vec<Event>) -> u32 {
        let Some(Task {
            job:
                Job::Outdoors {
                    work,
                    at,
                    done,
                    total,
                },
            ..
        }) = self.task
        else {
            return cost::FREE;
        };
        if self.cannot_do(at, work).is_some() {
            self.task = None;
            say(events, &WORDS.work_left);
            return cost::FREE;
        }
        if matches!(work, Work::Chop | Work::Hew) && done % 10 == 0 {
            self.make_noise(at, 6, Sound::WoodBreak, ActorId::PLAYER, true, events);
        }
        let done = done + 1;
        if done < total {
            if let Some(task) = &mut self.task {
                task.job = Job::Outdoors {
                    work,
                    at,
                    done,
                    total,
                };
            }
            return cost::WAIT;
        }
        self.task = None;
        match work {
            Work::Gather => self.gather_growth(at, events),
            Work::Chop | Work::Hew => self.chop(at, work, events),
            Work::Fish => self.fish(at, events),
            Work::BuildFire => self.build_fire(at, events),
            Work::BuildShelter => {
                self.burn_wood(RULES.lean_to.wood);
                let s = self.spawn_structure(StructureKind::Raised(Raised::LeanTo), at);
                self.structures[s.0 as usize].base_turns =
                    (self.today() + RULES.lean_to.days) as u32;
                say(events, &WORDS.shelter_built);
            }
            Work::Smoke => self.smoke(events),
            Work::Drink => {
                self.fill_skins();
                self.drink_water();
                say(events, &WORDS.drank);
            }
            Work::SetSnare => {
                self.spend(ItemKind::Snare, 1);
                let s = self.spawn_structure(StructureKind::Raised(Raised::Snare), at);
                let today = self.today() as u32;
                let st = &mut self.structures[s.0 as usize];
                (st.state, st.base_turns) = (OpenState::Open, today);
                say(events, &WORDS.snare_set);
            }
            Work::Reset => {
                let today = self.today() as u32;
                if let Some((s, _)) = self.raised_at(at) {
                    let st = &mut self.structures[s.0 as usize];
                    (st.state, st.base_turns) = (OpenState::Open, today);
                }
                say(events, &WORDS.snare_set);
            }
            Work::Weave => {
                let now = self.turn();
                self.bush.patch.picked.insert((at.x, at.y), now);
                self.hand_some(ItemKind::WithyTrap, 1, events);
                say(events, &WORDS.woven);
            }
            Work::SetTrap => {
                self.spend(ItemKind::WithyTrap, 1);
                let s = self.spawn_structure(StructureKind::Raised(Raised::Withy), at);
                let today = self.today() as u32;
                let st = &mut self.structures[s.0 as usize];
                (st.state, st.base_turns) = (OpenState::Open, today);
                say(events, &WORDS.trap_set);
            }
            Work::Climb => self.climb_tree(at, events),
            Work::Pull => self.pull_up(at, events),
            Work::Swim => self.swim_over(at, events),
            Work::Empty => {
                if let Some((s, _)) = self.raised_at(at) {
                    self.empty_trap(s, events);
                }
            }
            _ => {}
        }
        cost::WAIT
    }

    /// Hands the looter so many of a kind, and says how many.
    pub(crate) fn hand_some(&mut self, kind: ItemKind, n: u32, events: &mut Vec<Event>) -> String {
        let day = self.today() as u32;
        for _ in 0..n {
            if let Some(id) = self.hand(Find::plain(kind), events) {
                if kind.turns_bad() {
                    self.items[id.0 as usize].fuel = day + 1;
                }
            }
        }
        kind.counted(n)
    }

    fn gather_growth(&mut self, at: GridPos, events: &mut Vec<Event>) {
        let (r, t) = (&*RULES, &*WORDS);
        let Some(what) = self.pickable(at) else {
            return;
        };
        let now = self.turn();
        self.bush.patch.picked.insert((at.x, at.y), now);
        let Some(n) = fruit(what) else {
            say(events, &t.gathered_wood);
            self.hand_some(ItemKind::Firewood, r.wood.gathered, events);
            return;
        };
        let result = self.gather_check(Skill::Lore, Difficulty::Easy, events);
        let count = 1 + u32::from(result.success) + u32::from(result.degrees >= 2);
        if what == Under::Cep {
            let line = if result.success {
                &t.ceps
            } else {
                &t.ceps_unsure
            };
            let got = self.hand_some(ItemKind::Mushrooms, count, events);
            say(events, line.replace("{what}", &got));
            if !result.success {
                // The one that will be eaten last is the wrong one.
                let picked = self
                    .carried_items()
                    .into_iter()
                    .rev()
                    .find(|i| self.item(*i).kind == ItemKind::Mushrooms);
                if let Some(id) = picked {
                    self.items[id.0 as usize].read = true;
                }
            }
            return;
        }
        let got = self.hand_some(ItemKind::Berries, count, events);
        say(
            events,
            if result.success {
                t.picked[n].replace("{what}", &got)
            } else {
                t.picked_poor.clone()
            },
        );
    }

    /// An armful out of somebody's field. By day somebody is always looking,
    /// and it is told in the village once a day.
    fn pull_up(&mut self, at: GridPos, events: &mut Vec<Event>) {
        let t = &*WORDS;
        let Some(n) = self.crop_on(at).and_then(pulled) else {
            return;
        };
        let (now, today) = (self.turn(), self.today());
        let known = self.bush.patch.picked.iter().any(|(&(x, y), &turn)| {
            let sown = self.levels[SURFACE].tile(x, y).cover() == Some(Cover::Plough);
            sown && turn / DAY == today && day_phase(turn) != DayPhase::Night
        });
        self.bush.patch.picked.insert((at.x, at.y), now);
        let got = self.hand_some(ItemKind::FieldGreens, 1, events);
        say(events, t.pulled[n].replace("{what}", &got));
        if !self.country_night() && !known {
            say(events, &t.seen_pulling);
            self.village_thinks(-RULES.field.opinion, events);
        }
    }

    fn chop(&mut self, at: GridPos, work: Work, events: &mut Vec<Event>) {
        let r = &RULES.wood;
        let tile = self.levels[at.level].tile(at.x, at.y);
        let p = self.player_mut();
        p.stamina = (p.stamina - r.chop_stamina).max(0);
        // A trunk is used up, and a tree leaves its stump.
        let whole = if work == Work::Hew { r.hewn } else { r.chopped };
        let (left, n) = match tile.growth() {
            Some(Growth::Log) => (Tile::Grass { variant: 0 }, whole),
            Some(Growth::Young) => (Tile::Grass { variant: 0 }, 1),
            _ => (
                Growth::Stump.tile((at.x + at.y).rem_euclid(8) as u32),
                whole,
            ),
        };
        self.levels[at.level].set_tile(at.x, at.y, left);
        let (kind, line) = match work {
            Work::Hew => (ItemKind::Stake, &WORDS.hewn),
            _ => (ItemKind::Firewood, &WORDS.chopped),
        };
        let got = self.hand_some(kind, n, events);
        say(events, line.replace("{what}", &got));
    }

    fn build_fire(&mut self, at: GridPos, events: &mut Vec<Event>) {
        let r = &RULES.fire;
        let wet = self.weather() == Weather::Rain && !self.sheltered();
        if wet {
            let resin = self.carried_count(ItemKind::PineResin) > 0;
            let mut modifiers = vec![Modifier::new("rain", -1)];
            if resin {
                modifiers.push(Modifier::new("pine resin", 3));
            }
            let character = self.player().character.clone();
            let result = check::check(
                &mut self.play_rng,
                &character,
                Skill::Crafting,
                Difficulty::Easy,
                modifiers,
            );
            let took = result.success;
            events.push(Event::Check(result));
            if !took {
                say(events, &WORDS.fire_wet);
                return;
            }
        }
        self.burn_wood(r.wood);
        let until = self.turn() as u32 + r.wood * r.burns;
        let s = self.spawn_structure(StructureKind::Raised(Raised::Fire), at);
        let st = &mut self.structures[s.0 as usize];
        (st.state, st.base_turns) = (OpenState::Open, until);
        self.make_noise(at, 1, Sound::FlameLit, ActorId::PLAYER, true, events);
        say(events, &WORDS.fire_built);
    }

    fn feed_fire(&mut self, at: GridPos, events: &mut Vec<Event>) -> u32 {
        let r = &RULES.fire;
        let Some((s, _)) = self.raised_at(at) else {
            return cost::FREE;
        };
        let now = self.turn() as u32;
        let burning = self.fire_burns(s);
        let left = if burning {
            self.structure(s).base_turns - now
        } else {
            0
        };
        if left + r.burns / 2 > r.most {
            say(events, &WORDS.fire_full);
            return cost::FREE;
        }
        self.burn_wood(1);
        let st = &mut self.structures[s.0 as usize];
        st.state = OpenState::Open;
        st.base_turns = now + (left + r.burns).min(r.most);
        if !burning {
            self.make_noise(at, 1, Sound::FlameLit, ActorId::PLAYER, true, events);
        }
        say(events, &WORDS.fire_fed);
        Work::Feed.turns() * cost::STEP
    }

    fn take_down(&mut self, at: GridPos, events: &mut Vec<Event>) -> u32 {
        let Some((s, what)) = self.raised_at(at) else {
            return cost::FREE;
        };
        if what == Raised::Withy {
            self.empty_trap(s, events);
            self.remove_structure(s);
            self.hand_some(ItemKind::WithyTrap, 1, events);
            say(events, &WORDS.trap_up);
            return Work::TakeDown.turns() * cost::STEP;
        }
        self.remove_structure(s);
        if what == Raised::Snare {
            self.hand_some(ItemKind::Snare, 1, events);
            say(events, &WORDS.snare_down);
            return Work::TakeDown.turns() * cost::STEP;
        }
        let got = self.hand_some(ItemKind::Firewood, RULES.lean_to.wood / 2, events);
        say(events, WORDS.shelter_down.replace("{what}", &got));
        Work::TakeDown.turns() * 4 * cost::STEP
    }

    // ---- fish and smoke ----------------------------------------------------

    /// Whether a trap of willow can be set on a tile: in water that can be
    /// waded, with nothing else in it.
    fn trap_goes_in(&self, at: GridPos) -> bool {
        self.levels[SURFACE].tile(at.x, at.y) == Tile::Water { deep: false }
            && self.actor_at(at).is_none()
            && self.levels[SURFACE]
                .cell(at.x, at.y)
                .is_some_and(|c| c.structures.iter().all(|s| self.structure(*s).gone))
    }

    /// How often in a hundred a trap on a tile takes a fish in a night:
    /// best beside deep water and reeds, and worse the more of them stand
    /// together.
    pub fn trap_chance(&self, at: GridPos) -> u32 {
        let r = &RULES.trap;
        let near = |reach: i32, what: &dyn Fn(GridPos) -> bool| {
            (-reach..=reach).any(|dy| (-reach..=reach).any(|dx| what(at.offset(dx, dy))))
        };
        let deep = near(2, &|p| {
            self.levels[SURFACE].tile(p.x, p.y) == Tile::Water { deep: true }
        });
        let reeds = near(1, &|p| {
            matches!(self.undergrowth(p), Some((Under::Reeds | Under::Lilies, _)))
        });
        let others = self
            .structures()
            .filter(|(_, s)| {
                s.kind == StructureKind::Raised(Raised::Withy)
                    && !s.gone
                    && s.pos != at
                    && s.pos.distance(at) <= r.apart
            })
            .count() as u32;
        (r.catches + if deep { r.deep } else { 0 } + if reeds { r.reeds } else { 0 })
            .saturating_sub(others * r.crowded)
    }

    /// The fish in a trap, one at the most for each night it has stood.
    pub fn fish_in(&self, s: StructureId) -> u32 {
        let st = self.structure(s);
        if st.kind != StructureKind::Raised(Raised::Withy) || st.gone {
            return 0;
        }
        let chance = self.trap_chance(st.pos) as f32 / 100.;
        let seed = self.region.as_ref().map_or(0, |r| r.seed);
        let place = self.hexagon().map_or((st.pos.x, st.pos.y), |h| {
            ground::place_of(h, st.pos.x, st.pos.y)
        });
        (u64::from(st.base_turns) + 1..=self.today())
            .filter(|day| ground::chance(seed ^ day << 32, 86, place.0, place.1) < chance)
            .take(RULES.trap.holds as usize)
            .count() as u32
    }

    fn empty_trap(&mut self, s: StructureId, events: &mut Vec<Event>) {
        let n = self.fish_in(s);
        self.structures[s.0 as usize].base_turns = self.today() as u32;
        if n > 0 {
            let got = self.hand_some(ItemKind::RawFish, n, events);
            say(events, WORDS.trap_emptied.replace("{what}", &got));
        }
    }

    /// What the water of this hexagon has left to give today.
    fn fish_left(&self) -> u8 {
        let today = self.today();
        let taken = self
            .hexagon()
            .and_then(|h| self.bush.living.fished.get(&h))
            .filter(|(day, _)| *day == today)
            .map_or(0, |(_, n)| *n);
        RULES.fish.a_day.saturating_sub(taken)
    }

    /// What helps and hinders a try at a tile of water.
    fn fishing_modifiers(&self, at: GridPos, gear: ItemKind) -> Vec<Modifier> {
        let r = &RULES.fish;
        let mut all: Vec<Modifier> = self.sight_modifier().into_iter().collect();
        let level = &self.levels[SURFACE];
        let deep = (-3..=3).any(|dy| {
            (-3..=3)
                .any(|dx| matches!(level.tile(at.x + dx, at.y + dy), Tile::Water { deep: true }))
        });
        if gear == ItemKind::FishingRod && deep {
            all.push(Modifier::new("deep water", r.deep));
        }
        if self.weather() == Weather::Rain {
            all.push(Modifier::new("rain on the water", r.rain));
        }
        let t = crate::light::turn_of_day(self.turn());
        if day_phase(self.turn()) == DayPhase::Dusk || t < DAY_TURNS / 6 {
            all.push(Modifier::new("the hour", r.dusk));
        }
        all
    }

    fn fishing_skill(gear: ItemKind) -> Skill {
        if gear != ItemKind::FishingRod {
            Skill::Stealth
        } else {
            Skill::Lore
        }
    }

    fn fish(&mut self, at: GridPos, events: &mut Vec<Event>) {
        let t = &*WORDS;
        let (Some(gear), Some(h)) = (self.fishing_gear(at), self.hexagon()) else {
            return;
        };
        let modifiers = self.fishing_modifiers(at, gear);
        let character = self.player().character.clone();
        let result = check::check(
            &mut self.play_rng,
            &character,
            Self::fishing_skill(gear),
            Difficulty::Standard,
            modifiers,
        );
        events.push(Event::Check(result.clone()));
        if !result.success {
            say(events, &t.caught_none);
            return;
        }
        let two = result.degrees >= 2 && gear == ItemKind::FishingRod && self.fish_left() > 1;
        let n = 1 + u8::from(two);
        let today = self.today();
        let taken = self.bush.living.fished.entry(h).or_default();
        if taken.0 != today {
            *taken = (today, 0);
        }
        taken.1 += n;
        say(
            events,
            match (gear, two) {
                (ItemKind::Spear | ItemKind::Javelin, _) => &t.speared,
                (_, true) => &t.caught_two,
                _ => &t.caught,
            },
        );
        self.hand_some(ItemKind::RawFish, u32::from(n), events);
    }

    fn smoke(&mut self, events: &mut Vec<Event>) {
        let t = &*WORDS;
        let raw: Vec<ItemId> = self
            .raw_at_hand()
            .take(RULES.smoke.pieces as usize)
            .collect();
        let n = raw.len() as u32;
        for id in raw {
            self.destroy_item(id);
        }
        let result = self.gather_check(Skill::Crafting, Difficulty::Easy, events);
        let (line, n) = if result.success {
            (&t.smoked, n)
        } else {
            (&t.smoke_spoiled, n.div_ceil(2))
        };
        let got = self.hand_some(ItemKind::SmokedMeat, n, events);
        say(events, line.replace("{what}", &got));
    }

    // ---- food --------------------------------------------------------------

    fn handfuls_today(&self) -> u8 {
        let (day, n) = self.bush.living.handfuls;
        if day == self.today() {
            n
        } else {
            0
        }
    }

    /// The line for food from the open country: what eating it would do.
    pub(crate) fn forage_label(&self, kind: ItemKind) -> Option<(String, String, bool)> {
        let (r, t) = (&*RULES, &*WORDS);
        let full = |label: &str| (label.to_string(), t.eaten.clone(), false);
        let n = crate::provisions::rules().ration_stamina.to_string();
        let line = match kind {
            ItemKind::Berries => &t.eat_berries,
            ItemKind::Mushrooms => &t.eat_mushrooms,
            ItemKind::FieldGreens if self.for_a_stew().is_some() => &t.eat_stew,
            ItemKind::FieldGreens => &t.eat_greens,
            ItemKind::SmokedMeat => &t.eat_smoked,
            ItemKind::Honeycomb => &t.eat_honey,
            _ => return None,
        };
        if self.has_eaten() {
            return Some(full(&line.0));
        }
        if kind == ItemKind::Mushrooms && !self.flame_beside() {
            return Some((line.0.clone(), t.mushrooms_no_fire.clone(), false));
        }
        let note = line
            .1
            .replace(
                "{n}",
                &if kind == ItemKind::Berries {
                    r.handfuls.to_string()
                } else {
                    n
                },
            )
            .replace("{had}", &self.handfuls_today().to_string());
        Some((line.0.clone(), note, true))
    }

    /// The words for a fish, raw or roast, where meat has its own.
    pub(crate) fn fish_words(raw: bool) -> &'static str {
        if raw {
            &WORDS.eat_raw_fish
        } else {
            &WORDS.eat_roast_fish
        }
    }

    pub(crate) fn ate_fish_words() -> &'static str {
        &WORDS.ate_roast_fish
    }

    pub(crate) fn eat_forage(&mut self, id: ItemId, events: &mut Vec<Event>) -> u32 {
        let t = &*WORDS;
        let item = self.item(id);
        let (kind, wrong) = (item.kind, item.read);
        self.use_up(id);
        match kind {
            ItemKind::SmokedMeat => {
                let gained = self.plain_meal();
                say(events, t.ate_smoked.replace("{n}", &gained.to_string()));
                return crate::provisions::rules().eat_turns * cost::STEP;
            }
            ItemKind::Honeycomb => {
                let gained = self.plain_meal();
                self.change_mood(1);
                say(events, t.ate_honey.replace("{n}", &gained.to_string()));
                return crate::provisions::rules().eat_turns * cost::STEP;
            }
            ItemKind::Mushrooms => {
                say(events, &t.ate_mushrooms);
                self.some_food(2, events);
                if wrong && self.play_rng.percent(RULES.false_cep) {
                    say(events, &t.mushroom_sick);
                    self.last_harm = "a wrong mushroom".into();
                    self.poison(false, events);
                }
            }
            ItemKind::FieldGreens if self.for_a_stew().is_some() => {
                if let Some(meat) = self.for_a_stew() {
                    self.spend(meat, 1);
                }
                let gained = self.plain_meal();
                self.change_mood(1);
                say(events, t.ate_stew.replace("{n}", &gained.to_string()));
                return crate::provisions::rules().eat_turns * cost::STEP;
            }
            ItemKind::FieldGreens => {
                say(events, &t.ate_greens);
                self.some_food(2, events);
            }
            _ => {
                say(events, &t.ate_berries);
                self.some_food(1, events);
            }
        }
        3 * cost::STEP
    }

    /// The meat or fish that would go into the pot with greens, where there
    /// is a flame to hang it over.
    fn for_a_stew(&self) -> Option<ItemKind> {
        [ItemKind::RawMeat, ItemKind::RawFish, ItemKind::SmokedMeat]
            .into_iter()
            .find(|k| self.carried_count(*k) > 0)
            .filter(|_| self.camp_fire_beside())
    }

    /// A handful or two toward the day's food.
    fn some_food(&mut self, n: u8, events: &mut Vec<Event>) {
        let had = self.handfuls_today() + n;
        self.bush.living.handfuls = (self.today(), had);
        if had >= RULES.handfuls && !self.has_eaten() {
            self.plain_meal();
            say(events, &WORDS.ate_enough);
        }
    }

    /// The day turns on a looter with no bread: smoked meat, and after it
    /// berries or greens, if there are enough of them.
    pub(crate) fn forage_at_dawn(&mut self, events: &mut Vec<Event>) -> bool {
        if self.carried_count(ItemKind::SmokedMeat) > 0 {
            self.spend(ItemKind::SmokedMeat, 1);
            say(events, &WORDS.dawn_smoked);
            return true;
        }
        let wants = u32::from(RULES.handfuls);
        if self.carried_count(ItemKind::Berries) >= wants {
            self.spend(ItemKind::Berries, wants);
            say(events, &WORDS.dawn_berries);
            return true;
        }
        if self.carried_count(ItemKind::FieldGreens) >= 2 {
            self.spend(ItemKind::FieldGreens, 2);
            say(events, &WORDS.dawn_greens);
            return true;
        }
        false
    }

    /// What does not keep, once a day. Roast meat from before there was a
    /// day on it keeps as it always did.
    pub(crate) fn forage_turns(&mut self, events: &mut Vec<Event>) {
        let (r, t) = (&*RULES, &*WORDS);
        let today = self.today();
        for (kinds, keeps, line) in [
            (&[ItemKind::RawFish][..], 2, &t.turned_fish),
            (
                &[ItemKind::RoastMeat, ItemKind::RoastFish],
                r.roast_keeps,
                &t.turned_roast,
            ),
            (
                &[
                    ItemKind::Berries,
                    ItemKind::Mushrooms,
                    ItemKind::FieldGreens,
                ],
                r.berries_keep,
                &t.turned_berries,
            ),
        ] {
            let old: Vec<ItemId> = self
                .carried_items()
                .into_iter()
                .filter(|i| {
                    let item = self.item(*i);
                    kinds.contains(&item.kind)
                        && item.fuel > 0
                        && u64::from(item.fuel) + keeps <= today
                })
                .collect();
            if !old.is_empty() {
                for id in old {
                    self.destroy_item(id);
                }
                say(events, line);
            }
        }
    }

    // ---- the cold ------------------------------------------------------------

    /// Tenths of a point of cold a turn brings where the looter stands,
    /// below nought where they are getting warm. A fire is not in it.
    fn chill(&self) -> i32 {
        let c = &RULES.cold;
        let here = self.player().pos;
        if !self.out_in_the_open() || self.at_camp() {
            return -c.eases;
        }
        let (night, weather) = (self.country_night(), self.weather());
        let roof = self.sheltered();
        let wet = weather == Weather::Rain && !roof;
        let mut n = if night { c.night } else { 0 };
        if wet {
            n += c.rain;
        }
        if night && weather == Weather::Wind && !roof {
            n += c.wind;
        }
        if matches!(
            self.levels[here.level].tile(here.x, here.y),
            Tile::Water { .. }
        ) {
            n += c.water;
        }
        if n == 0 {
            return -c.eases;
        }
        if night && roof {
            n -= c.shelter;
        }
        let hide = [
            ItemKind::DeerHide,
            ItemKind::BoarHide,
            ItemKind::FoxPelt,
            ItemKind::ElkHide,
            ItemKind::Fleece,
            ItemKind::WolfPelt,
            ItemKind::BearPelt,
        ]
        .iter()
        .any(|k| self.carried_count(*k) > 0);
        if self.carried_count(ItemKind::FurBlanket) > 0 {
            n -= c.blanket;
        } else if hide {
            n -= c.hide;
        }
        n -= self.worn_warm();
        if night {
            n -= self.dog_warms();
        }
        n.max(1)
    }

    /// Whether the cold tells on every check.
    pub fn is_cold(&self) -> bool {
        self.bush.living.cold >= RULES.cold.cold
    }

    /// Whether the cold is about to do harm.
    pub fn is_freezing(&self) -> bool {
        self.bush.living.cold >= (RULES.cold.cold + RULES.cold.freezing) / 2
    }

    pub(crate) fn refresh_cold(&mut self) {
        let cold = self.is_cold();
        self.player_mut().character.set_cold(cold);
    }

    /// Wet to the skin, all at once: as cold as can be without harm.
    pub(crate) fn is_soaked(&mut self, by: i32) {
        let c = &RULES.cold;
        let living = &mut self.bush.living;
        living.cold = living.cold.max((living.cold + by).min(c.freezing - 1));
        self.refresh_cold();
    }

    /// So many turns of it.
    fn suffer_cold(&mut self, by: i64, events: &mut Vec<Event>) {
        let c = &RULES.cold;
        let was = self.is_cold();
        let most = i64::from(c.freezing) * 4;
        let mut cold = (i64::from(self.bush.living.cold) + by).clamp(0, most) as i32;
        while cold >= c.freezing && self.over.is_none() {
            cold -= c.step;
            say(events, &WORDS.freezing);
            self.last_harm = WORDS.harm.clone();
            self.add_wound(Location::Body, Severity::Light, events);
        }
        self.bush.living.cold = cold;
        // Warm again only when it has let go for a good while.
        let is = self.is_cold();
        if is != was {
            say(
                events,
                if is {
                    &WORDS.grows_cold
                } else {
                    &WORDS.warm_again
                },
            );
        }
        self.refresh_cold();
    }

    /// After every action: how cold the looter has got, and whether a fire
    /// in sight has burned down.
    pub(crate) fn bush_settle(&mut self, spent: u32, events: &mut Vec<Event>) {
        let turns = i64::from(spent / cost::STEP);
        if turns == 0 || self.over.is_some() {
            return;
        }
        let mut by = self.chill();
        if self.out_in_the_open() {
            self.fires_burn_down(events);
            if self.fire_within(RULES.fire.warms).is_some() {
                by = -RULES.cold.fire;
            }
        }
        if by > 0 || self.bush.living.cold > 0 {
            self.suffer_cold(i64::from(by) * turns, events);
        }
    }

    /// Fires that have come to the end of their wood, and lean-tos that
    /// have stood their time.
    fn fires_burn_down(&mut self, events: &mut Vec<Event>) {
        let (now, today) = (self.turn(), self.today());
        let over: Vec<(StructureId, Raised)> = self
            .structures()
            .filter_map(|(id, s)| {
                let StructureKind::Raised(what) = s.kind else {
                    return None;
                };
                let done = match what {
                    Raised::Fire => s.state == OpenState::Open && u64::from(s.base_turns) <= now,
                    Raised::LeanTo => u64::from(s.base_turns) <= today,
                    Raised::Snare | Raised::Withy => false,
                };
                (!s.gone && done).then_some((id, what))
            })
            .collect();
        for (id, what) in over {
            match what {
                Raised::Fire => {
                    self.structures[id.0 as usize].state = OpenState::Closed;
                    if self.is_visible(self.structure(id).pos) {
                        say(events, &WORDS.fire_dies);
                    }
                }
                _ => self.remove_structure(id),
            }
        }
    }

    /// Pieces of wood the fire at hand is short of to last until the dawn,
    /// and how many of them are in the pack. None without a fire.
    fn short_for_the_night(&self) -> Option<(u32, u32)> {
        let r = &RULES.fire;
        let s = self.fire_within(r.warms)?;
        let left = u64::from(self.structure(s).base_turns).saturating_sub(self.turn()) as u32;
        let night = (DAY - crate::light::turn_of_day(self.turn())) as u32;
        let short = night.min(r.most).saturating_sub(left).div_ceil(r.burns);
        Some((short, short.min(self.fuel_at_hand())))
    }

    /// Whoever lies down by a fire with wood in the pack lays on what the
    /// night wants first.
    fn bank_the_fire(&mut self, events: &mut Vec<Event>) {
        let r = &RULES.fire;
        let Some(s) = self.fire_within(r.warms) else {
            return;
        };
        let Some((_, n @ 1..)) = self.short_for_the_night() else {
            return;
        };
        self.burn_wood(n);
        let now = self.turn() as u32;
        let st = &mut self.structures[s.0 as usize];
        st.base_turns = (st.base_turns + n * r.burns).min(now + r.most);
        say(
            events,
            WORDS.banked.replace(
                "{what}",
                &if n == 1 {
                    "a piece of wood".to_string()
                } else {
                    format!("{n} pieces of wood")
                },
            ),
        );
    }

    /// What a night here will be like, before anybody lies down to it.
    fn night_note(&self) -> String {
        let t = &*WORDS;
        match self.short_for_the_night() {
            None => t.no_fire.clone(),
            Some((short, have)) if have >= short => t.fire_lasts.clone(),
            Some((short, have)) => t.fire_short.replace("{n}", &(short - have).to_string()),
        }
    }

    /// Lies down by the fire or under the lean-to until the dawn, if
    /// nothing comes in the night.
    fn sleep_out(&mut self, events: &mut Vec<Event>) -> u32 {
        let t = &*WORDS;
        let before = events.len();
        self.risk_here(100, events);
        if self.country.met.is_some() {
            events.insert(before, Event::Message(t.broken.clone()));
            return cost::FREE;
        }
        if self.fire_within(RULES.fire.warms).is_none() && self.wolves_find_a_sleeper(events) {
            return cost::FREE;
        }
        self.bank_the_fire(events);
        say(events, &t.nothing_comes);
        let roof = self.sheltered();
        let turns = DAY - crate::light::turn_of_day(self.turn());
        let by_fire = self
            .fire_within(RULES.fire.warms)
            .map_or(0, |s| u64::from(self.structure(s).base_turns) - self.turn())
            .min(turns);
        // Asleep by a fire nobody gets warmer than warm, and what is left
        // of the night after it is as cold as any.
        let bitter = self.chill().max(0);
        self.bush.living.cold =
            0.max(self.bush.living.cold - (by_fire as i32).saturating_mul(RULES.cold.fire));
        let wounds = self.player().health.wounds.len();
        self.suffer_cold(i64::from(bitter) * (turns - by_fire) as i64, events);
        if self.over.is_some() {
            return cost::FREE;
        }
        let cold = self.is_cold() || self.player().health.wounds.len() > wounds;
        self.sleep(1, events);
        if self.over.is_some() {
            return cost::FREE;
        }
        self.fires_burn_down(&mut Vec::new());
        let p = self.player_mut();
        let full = p.stamina_max();
        if cold {
            p.stamina = p.stamina.max(full / 2);
            say(events, &t.slept_cold);
        } else {
            p.stamina = full;
            let good = roof && by_fire > 0;
            if good {
                p.dread = (p.dread - RULES.good_night).max(0);
                self.enjoy_lodging(crate::camp::Lodging::Fire);
            }
            say(events, if good { &t.slept_warm } else { &t.slept_well });
        }
        cost::FREE
    }

    // ---- for the test scripts --------------------------------------------------

    /// "wood N", "fish N", "berries N" and "rod" fill the pack; "berry",
    /// "twigs", "cep", "greens", "swim", "log" and "water" stand the looter beside the
    /// nearest of them; "fire" and "lean-to" put one up beside them;
    /// "night" and "cold" are what they say.
    pub fn qa_bushcraft(&mut self, what: &str) -> Vec<Event> {
        let mut events = Vec::new();
        let (word, n) = what.split_once(' ').unwrap_or((what, "1"));
        let n: u32 = n.parse().unwrap_or(1);
        let give = match word {
            "wood" => Some(ItemKind::Firewood),
            "fish" => Some(ItemKind::RawFish),
            "berries" => Some(ItemKind::Berries),
            "rod" => Some(ItemKind::FishingRod),
            "snare" => Some(ItemKind::Snare),
            "trap" => Some(ItemKind::WithyTrap),
            _ => None,
        };
        if let Some(kind) = give {
            self.hand_some(kind, n, &mut events);
            return events;
        }
        match word {
            "thirst" => self.larder.thirst = 1,
            "fire" | "lean-to" => {
                if let Some(at) = self.building_place() {
                    let (kind, until) = if word == "fire" {
                        (Raised::Fire, self.turn() + 5000)
                    } else {
                        (Raised::LeanTo, self.today() + 9)
                    };
                    let s = self.spawn_structure(StructureKind::Raised(kind), at);
                    let st = &mut self.structures[s.0 as usize];
                    (st.state, st.base_turns) = (OpenState::Open, until as u32);
                }
            }
            "night" => {
                let to = DAY_TURNS + 60;
                let t = crate::light::turn_of_day(self.turn());
                self.skip((to + DAY - t) % DAY, &mut events);
            }
            "morning" => {
                let t = crate::light::turn_of_day(self.turn());
                self.skip(DAY + 300 - t, &mut events);
            }
            "cold" => self.qa_cold(1),
            _ => {
                let here = self.player().pos;
                let wanted = |w: &World, p: GridPos| match word {
                    "berry" => matches!(w.pickable(p).and_then(fruit), Some(0..=2)),
                    "greens" => w.crop_on(p).and_then(pulled).is_some(),
                    "swim" => Dir8::ALL.iter().any(|d| {
                        let (dx, dy) = d.delta();
                        w.creature_can_enter(p) && w.bank_beyond(p, p.offset(dx, dy)).is_some()
                    }),
                    "cep" => w.pickable(p) == Some(Under::Cep),
                    "twigs" => w.pickable(p) == Some(Under::Twigs),
                    "log" => {
                        w.levels[SURFACE].tile(p.x, p.y).growth() == Some(Growth::Log)
                            && w.open_place(p).is_some()
                    }
                    "willow" => {
                        w.levels[SURFACE].tile(p.x, p.y).growth() == Some(Growth::Willow)
                            && w.open_place(p).is_some()
                    }
                    "tree" => {
                        climbable(w.levels[SURFACE].tile(p.x, p.y)) && w.open_place(p).is_some()
                    }
                    "shallows" => w.open_place(p).is_some() && w.trap_goes_in(p),
                    "logs" => w.on_the_logs(p),
                    "water" => {
                        matches!(w.levels[SURFACE].tile(p.x, p.y), Tile::Water { .. })
                            && w.open_place(p).is_some()
                    }
                    _ => false,
                };
                let (width, height) = (self.levels[SURFACE].width, self.levels[SURFACE].height);
                let found = (0..width * height)
                    .map(|n| GridPos::new(SURFACE, n % width, n / width))
                    .filter(|p| {
                        crate::ground::inside(p.x, p.y)
                            && wanted(self, *p)
                            && self.free_near(*p, 1).is_some()
                    })
                    .min_by_key(|p| p.distance(here));
                let stand = |p| match word {
                    "swim" => Some(p),
                    _ => self.free_near(p, 1),
                };
                if let Some(at) = found.and_then(stand) {
                    self.player_mut().pos = at;
                }
            }
        }
        self.refresh_sight();
        events
    }

    /// Warm, cold or freezing.
    pub(crate) fn qa_cold(&mut self, how: i32) {
        let c = &RULES.cold;
        self.bush.living.cold = [0, c.cold, c.freezing - 1][how as usize];
        self.refresh_cold();
    }

    /// Cold, fires, lean-tos and food, for the test scripts.
    pub fn bushcraft_line(&self) -> String {
        let standing = |what| {
            self.structures()
                .filter(|(_, s)| s.kind == StructureKind::Raised(what) && !s.gone)
                .count()
        };
        let fires = self
            .structures()
            .filter(|(id, _)| self.fire_burns(*id))
            .count();
        format!(
            "cold {} fires {fires} of {} lean-tos {} wood {} berries {} fish {} smoked {} eaten {} night {}",
            self.bush.living.cold,
            standing(Raised::Fire),
            standing(Raised::LeanTo),
            self.carried_count(ItemKind::Firewood),
            self.carried_count(ItemKind::Berries),
            self.carried_count(ItemKind::RawFish),
            self.carried_count(ItemKind::SmokedMeat),
            self.has_eaten(),
            self.country_night(),
        )
    }
}

/// Whether an axe makes firewood of what stands on a tile.
fn choppable(tile: Tile) -> bool {
    tile.growth().is_some_and(|g| {
        !matches!(
            g,
            Growth::Boulder | Growth::Hedge | Growth::Stump | Growth::Thorn
        )
    })
}

/// What a tile can be used for, as a line and a note, for the front end.
impl World {
    pub fn outdoor_note(&self, target: InteractionTarget, work: Work) -> String {
        let (r, t) = (&*RULES, &*WORDS);
        let turns = |s: &str| s.replace("{n}", &work.turns().to_string());
        match (work, target) {
            (Work::Gather, InteractionTarget::Ground(at)) => {
                turns(if self.pickable(at) == Some(Under::Twigs) {
                    &t.gather_wood.1
                } else {
                    &t.pick.1
                })
            }
            (Work::Weave, _) => turns(&t.weave.1),
            (Work::Sleep, _) => self.night_note(),
            (Work::Climb, _) => turns(&t.climb.1),
            (Work::Pull, _) => turns(&t.pull.1),
            (Work::Swim, InteractionTarget::Ground(at)) => {
                let wide = self.far_bank(at).map_or(0, |(_, wide)| wide);
                turns(&t.swim.1).replace("{wide}", &wide.to_string())
            }
            (Work::SetTrap, InteractionTarget::Ground(at)) => t
                .set_trap
                .1
                .replace("{n}", &self.trap_chance(at).to_string()),
            (Work::Chop | Work::Hew, _) => turns(if work == Work::Hew {
                &t.hew.1
            } else {
                &t.chop.1
            })
            .replace("{tool}", self.axe().map_or("axe", |k| k.name()))
            .replace("{stamina}", &r.wood.chop_stamina.to_string()),
            (Work::Fish, InteractionTarget::Ground(at)) => {
                if self.fish_left() == 0 {
                    return t.fished_out.clone();
                }
                let gear = self.fishing_gear(at).unwrap_or(ItemKind::FishingRod);
                let skill = Self::fishing_skill(gear);
                let chance = check::chance(
                    &self.player().character,
                    skill,
                    Difficulty::Standard,
                    &self.fishing_modifiers(at, gear),
                );
                turns(&t.fish.1).replace("{check}", &format!("{}, {chance}%", skill.name()))
            }
            _ => String::new(),
        }
    }

    /// The whole label of something done outdoors, as a menu gives it.
    pub fn outdoor_label(&self, target: InteractionTarget, work: Work) -> String {
        let t = &*WORDS;
        match target {
            InteractionTarget::Ground(at) => match work {
                Work::Gather if self.pickable(at) != Some(Under::Twigs) => {
                    t.pick.0.replace("{what}", self.ground_name(at))
                }
                Work::Pull => t.pull.0.replace("{what}", self.ground_name(at)),
                _ => work.label().to_string(),
            },
            InteractionTarget::Structure(s) => {
                let kind = self.structure(s).kind;
                let name = kind.name();
                match (work, kind) {
                    (Work::PutOut, _) => t.put_out.clone(),
                    (Work::Feed, _) => t.feed.clone(),
                    (Work::Sleep, StructureKind::Raised(Raised::LeanTo)) => {
                        format!("{} the {name}", t.sleep_under)
                    }
                    _ => format!("{} the {name}", work.label()),
                }
            }
            _ => work.label().to_string(),
        }
    }

    /// What is left of a fire, by name and to look at.
    pub fn raised_look(&self, s: StructureId) -> Option<(&'static str, &'static str)> {
        match self.structure(s).kind {
            StructureKind::Raised(Raised::Fire) if !self.fire_burns(s) => {
                Some((&WORDS.ash_name, &WORDS.ash_look))
            }
            StructureKind::Raised(Raised::Snare)
                if self.structure(s).state == OpenState::Closed =>
            {
                Some((&WORDS.sprung_name, &WORDS.sprung_look))
            }
            StructureKind::Raised(Raised::Withy) if self.fish_in(s) > 0 => {
                Some((&WORDS.full_name, &WORDS.full_look))
            }
            StructureKind::Raised(what) => Some((what.name(), what.examine())),
            _ => None,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::country::map;
    use crate::region::MemoryShelf;
    use crate::wild::{self, tests::abroad};

    /// A looter alone on the first hexagon of a kind of ground, by day.
    fn on(key: &str) -> World {
        walked(key).0
    }

    fn walked(key: &str) -> (World, MemoryShelf) {
        let m = map();
        let h = m
            .hexes()
            .find(|h| m.ground(*h).key == key && !m.is_place(*h) && !m.on_road(*h));
        out_on(h.unwrap())
    }

    fn out_on(h: Hex) -> (World, MemoryShelf) {
        let mut w = abroad(7, h);
        let mut shelf = MemoryShelf::default();
        w.no_wandering = true;
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        for a in w.actors.iter_mut().skip(1) {
            a.alive = false;
        }
        // In clothes that neither warm nor chill, for the bare numbers.
        let warm = |i: &ItemId| w.item(*i).kind.worn().warm != 0;
        let warm: Vec<ItemId> = w
            .player()
            .equipment
            .iter()
            .flatten()
            .copied()
            .filter(warm)
            .collect();
        for item in warm {
            w.destroy_item(item);
        }
        assert_eq!(w.worn_warm(), 0);
        (w, shelf)
    }

    fn said(events: &[Event]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" / ")
    }

    /// The clock put on, and nothing else.
    pub(crate) fn later(w: &mut World, turns: u64) {
        let by = turns * crate::schedule::TURN;
        w.time += by;
        for a in &mut w.actors {
            a.next_time += by;
        }
    }

    /// Begins some work and sees it through.
    fn work(w: &mut World, target: InteractionTarget, what: Work) -> String {
        let mut events = w.perform(Action::Interact(target, Interaction::Outdoors(what)));
        for _ in 0..2000 {
            if w.task.is_none() {
                break;
            }
            events.extend(w.perform(Action::Continue));
        }
        said(&events)
    }

    /// The tile beside the looter, or under them, that offers something.
    fn offering(w: &World, what: Work) -> InteractionTarget {
        let here = w.player().pos;
        Dir8::ALL
            .iter()
            .map(|d| d.delta())
            .chain([(0, 0)])
            .flat_map(|(dx, dy)| w.interactions_at(here.offset(dx, dy)))
            .find(|(_, i)| *i == Interaction::Outdoors(what))
            .map(|(t, _)| t)
            .unwrap_or_else(|| panic!("{what:?} is not to be had here"))
    }

    fn raised(w: &World, what: Raised) -> InteractionTarget {
        let (id, _) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Raised(what) && !s.gone)
            .unwrap();
        InteractionTarget::Structure(id)
    }

    fn nights(w: &mut World, weather: Weather) {
        let day = (w.today()..).find(|d| w.weather_on(*d) == weather).unwrap();
        let to = day * DAY + DAY_TURNS + 60;
        let mut none = Vec::new();
        w.larder.on_trail = true;
        w.skip(to - w.turn(), &mut none);
        w.player_mut().health = Default::default();
        w.bush.living.cold = 0;
        w.refresh_sight();
    }

    #[test]
    fn the_words_and_numbers_load() {
        assert!(RULES.cold.cold < RULES.cold.freezing);
        assert!(RULES.cold.step < RULES.cold.freezing);
        assert!(words().doing.iter().all(|d| !d.is_empty()));
        for what in Raised::ALL {
            assert!(!what.name().is_empty() && !what.examine().is_empty());
        }
    }

    #[test]
    fn wood_is_picked_up_once_and_cut_from_what_stands() {
        let mut w = on("pines");
        w.qa_bushcraft("twigs");
        let twigs = offering(&w, Work::Gather);
        work(&mut w, twigs, Work::Gather);
        assert_eq!(w.carried_count(ItemKind::Firewood), 1);
        let InteractionTarget::Ground(at) = twigs else {
            panic!()
        };
        assert!(w.undergrowth(at).is_none());
        later(&mut w, RULES.again_days * DAY);
        assert!(w.undergrowth(at).is_some(), "it is there again");

        w.qa_bushcraft("log");
        let here = w.player().pos;
        assert!(Dir8::ALL.iter().all(|d| {
            let (dx, dy) = d.delta();
            !w.outdoor_acts(here.offset(dx, dy))
                .iter()
                .any(|(_, i)| *i == Interaction::Outdoors(Work::Chop))
        }));
        w.give(ItemKind::Handaxe);
        let trunk = offering(&w, Work::Chop);
        let InteractionTarget::Ground(at) = trunk else {
            panic!()
        };
        let was = w.levels[SURFACE].tile(at.x, at.y).growth().unwrap();
        work(&mut w, trunk, Work::Chop);
        assert!(w.carried_count(ItemKind::Firewood) > 1);
        let now = w.levels[SURFACE].tile(at.x, at.y).growth();
        assert_ne!(now, Some(was));
    }

    #[test]
    fn a_brook_is_drunk_from_once_a_day_and_fills_the_skins() {
        let mut w = on("marsh");
        w.qa_bushcraft("water");
        w.larder.thirst = 1;
        let skin = w
            .hand(Find::plain(ItemKind::Waterskin), &mut Vec::new())
            .unwrap();
        w.items[skin.0 as usize].fuel = 0;
        let brook = offering(&w, Work::Drink);
        let said = work(&mut w, brook, Work::Drink);
        assert!(said.contains(&WORDS.drank), "{said}");
        assert_eq!(w.larder().thirst, 0);
        assert!(w.item(skin).fuel > 0);
        assert!(!w.wants_water());
    }

    #[test]
    fn a_fire_wants_wood_burns_down_and_is_lit_again() {
        let mut w = on("moor");
        let at = w.building_place().unwrap();
        assert!(w.outdoor_rows(at).iter().all(|r| !r.live));
        w.qa_bushcraft("wood 3");
        let row = w.outdoor_rows(at).remove(0);
        assert!(row.live);
        w.perform(row.act);
        while w.task.is_some() {
            w.perform(Action::Continue);
        }
        let fire = raised(&w, Raised::Fire);
        let InteractionTarget::Structure(id) = fire else {
            panic!()
        };
        assert!(w.fire_burns(id) && w.flame_beside());
        assert!(!w.is_passable(at), "nobody walks through it");
        assert_eq!(w.carried_count(ItemKind::Firewood), 1);
        let long = u64::from(RULES.fire.wood * RULES.fire.burns);
        later(&mut w, long + 1);
        assert!(!w.fire_burns(id) && !w.flame_beside());
        let said = said(&w.perform(Action::Wait));
        assert!(said.contains(&WORDS.fire_dies), "{said}");
        assert_eq!(w.raised_look(id).unwrap().0, WORDS.ash_name);
        assert!(w.is_passable(at));
        work(&mut w, fire, Work::Feed);
        assert!(w.fire_burns(id));
        assert_eq!(w.carried_count(ItemKind::Firewood), 0);
        work(&mut w, fire, Work::PutOut);
        assert!(!w.fire_burns(id));
    }

    #[test]
    fn a_dry_day_is_warm_and_a_night_without_a_fire_is_not() {
        let mut w = on("moor");
        w.perform(Action::Wait);
        assert_eq!(w.bush.living.cold, 0);
        nights(&mut w, Weather::Clear);
        assert_eq!(w.chill(), RULES.cold.night);
        for n in 1..=3000 {
            w.larder.drank = Some(w.today());
            w.perform(Action::Wait);
            assert_eq!(w.is_cold(), n >= 1500, "{n}");
        }
        assert!(
            check::standing_modifiers(&w.player().character, Skill::Lore)
                .iter()
                .any(|m| m.value == -1)
        );
        assert!(w.player().health.wounds.is_empty(), "not in half a night");
        // A lean-to keeps it from getting much worse, a fire ends it.
        w.qa_bushcraft("lean-to");
        assert!(w.chill() < RULES.cold.night);
        w.qa_bushcraft("fire");
        for _ in 0..500 {
            w.perform(Action::Wait);
        }
        assert!(!w.is_cold());
        // Nor does a dry night touch whoever lies under fur.
        let mut w = on("moor");
        nights(&mut w, Weather::Clear);
        let mut none = Vec::new();
        w.hand_some(ItemKind::DeerHide, 1, &mut none);
        let hide = w.chill();
        w.hand_some(ItemKind::FurBlanket, 1, &mut none);
        assert!(w.chill() < hide, "and the hide on top adds nothing");
        assert_eq!(w.chill(), RULES.cold.night - RULES.cold.blanket);
        assert!((w.chill() as u64 * NIGHT_TURNS) < RULES.cold.cold as u64);
        // Rain on top of the night does harm before it is over.
        let mut w = on("moor");
        nights(&mut w, Weather::Rain);
        for _ in 0..3000 {
            w.perform(Action::Wait);
        }
        assert!(!w.player().health.wounds.is_empty());
        w.qa_bushcraft("lean-to");
        assert!(w.chill() < RULES.cold.night, "it keeps the rain off");
    }

    #[test]
    fn a_night_out_goes_by_what_was_done_for_it() {
        let night = |camp: &[&str]| {
            let mut w = on("moor");
            nights(&mut w, Weather::Rain);
            w.player_mut().stamina = 0;
            for what in camp {
                w.qa_bushcraft(what);
            }
            let bed = if camp.contains(&"lean-to") {
                raised(&w, Raised::LeanTo)
            } else {
                raised(&w, Raised::Fire)
            };
            let day = w.today();
            let said = work(&mut w, bed, Work::Sleep);
            assert_eq!(w.today(), day + 1);
            (w, said)
        };
        let (w, said) = night(&["lean-to", "fire"]);
        assert!(said.contains(&WORDS.slept_warm), "{said}");
        assert_eq!(w.player().stamina, w.player().stamina_max());
        assert!(!w.is_cold());
        let (w, said) = night(&["lean-to"]);
        assert!(said.contains(&WORDS.slept_cold), "{said}");
        assert!(w.is_cold(), "{}", w.bush.living.cold);
        assert!(!said.contains(&WORDS.freezing), "{said}");
        let (_, said) = night(&["fire"]);
        assert!(!said.contains(&WORDS.slept_warm), "{said}");
        assert!(!said.contains(&WORDS.freezing), "{said}");
        // With wood in the pack the fire is banked to last, and what the
        // night does not want is still there in the morning.
        let mut w = on("moor");
        nights(&mut w, Weather::Rain);
        for what in ["lean-to", "fire", "wood 9"] {
            w.qa_bushcraft(what);
        }
        let InteractionTarget::Structure(fire) = raised(&w, Raised::Fire) else {
            unreachable!()
        };
        w.structures[fire.0 as usize].base_turns = w.turn() as u32 + RULES.fire.burns;
        let (short, have) = w.short_for_the_night().unwrap();
        assert!(short > 1 && have == short, "{have} of {short}");
        let bed = raised(&w, Raised::LeanTo);
        assert_eq!(w.outdoor_note(bed, Work::Sleep), WORDS.fire_lasts);
        let said = work(&mut w, bed, Work::Sleep);
        assert!(said.contains(&WORDS.slept_warm), "{said}");
        assert_eq!(w.fuel_at_hand(), 9 - short);
        // Nobody lies down in broad day.
        let mut w = on("moor");
        w.qa_bushcraft("lean-to");
        let bed = raised(&w, Raised::LeanTo);
        let day = w.today();
        assert!(work(&mut w, bed, Work::Sleep).contains(&WORDS.not_dark));
        assert_eq!(w.today(), day);
    }

    #[test]
    fn a_light_pack_can_be_swum_over_a_river() {
        let m = map();
        let h = m
            .hexes()
            .find(|h| ground::river_through(*h) && !m.is_place(*h) && !m.on_road(*h));
        let (mut w, _) = out_on(h.unwrap());
        w.qa_bushcraft("swim");
        let here = w.player().pos;
        let at = Dir8::ALL
            .iter()
            .map(|d| here.offset(d.delta().0, d.delta().1))
            .find(|p| w.far_bank(*p).is_some())
            .expect("a river to swim");
        let (bank, wide) = w.far_bank(at).unwrap();
        assert!(wide > 0 && here.distance(bank) as i32 == wide + 1);
        let row = InteractionTarget::Ground(at);
        w.player_mut().stamina = 1;
        assert!(work(&mut w, row, Work::Swim).contains("too tired"));
        // Sooner or later the river lets them over, wet to the skin.
        for _ in 0..20 {
            w.player_mut().stamina = 30;
            work(&mut w, row, Work::Swim);
            if w.player().pos == bank {
                break;
            }
            assert_eq!(w.player().pos, here);
        }
        assert_eq!(w.player().pos, bank);
        assert!(w.bush.living.cold >= RULES.swimming.cold / 2);
        assert!(w.bush.living.cold < RULES.cold.freezing);
        // Nobody goes in with a heavy pack.
        let back = InteractionTarget::Ground(
            bank.offset((here.x - bank.x).signum(), (here.y - bank.y).signum()),
        );
        w.qa_bushcraft("wood 60");
        if w.is_loaded() {
            w.player_mut().stamina = 30;
            assert!(work(&mut w, back, Work::Swim).contains("load"));
            assert_eq!(w.player().pos, bank);
        }
    }

    #[test]
    fn greens_out_of_a_field_are_seen_by_day_and_not_by_night() {
        let mut w = on("farmland");
        w.qa_bushcraft("greens");
        let word = w.village_word();
        let row = offering(&w, Work::Pull);
        let said = work(&mut w, row, Work::Pull);
        assert!(said.contains(&WORDS.seen_pulling), "{said}");
        assert_eq!(w.carried_count(ItemKind::FieldGreens), 1);
        let InteractionTarget::Ground(at) = row else {
            panic!("on the ground")
        };
        assert!(w.crop_on(at).is_none(), "bare earth");
        // Told once a day, and never of what was done in the dark.
        w.qa_bushcraft("greens");
        let row = offering(&w, Work::Pull);
        assert!(!work(&mut w, row, Work::Pull).contains(&WORDS.seen_pulling));
        w.qa_bushcraft("night");
        w.qa_bushcraft("greens");
        let row = offering(&w, Work::Pull);
        assert!(!work(&mut w, row, Work::Pull).contains(&WORDS.seen_pulling));
        assert_eq!(w.village_word(), word - RULES.field.opinion);
        // Two of them are a meal.
        w.larder.ate = None;
        w.bush.living.handfuls = (0, 0);
        for _ in 0..2 {
            let id = w
                .carried_items()
                .into_iter()
                .find(|i| w.item(*i).kind == ItemKind::FieldGreens)
                .unwrap();
            w.perform(Action::UseItem(id));
        }
        assert!(w.has_eaten());
    }

    #[test]
    fn greens_and_meat_over_a_fire_make_a_stew() {
        let mut w = on("moor");
        w.larder.ate = None;
        w.hand_some(ItemKind::FieldGreens, 1, &mut Vec::new());
        w.hand_some(ItemKind::RawMeat, 1, &mut Vec::new());
        let label = |w: &World| w.forage_label(ItemKind::FieldGreens).unwrap().0;
        assert_eq!(label(&w), WORDS.eat_greens.0);
        w.qa_bushcraft("fire");
        assert_eq!(label(&w), WORDS.eat_stew.0);
        let id = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::FieldGreens)
            .unwrap();
        w.perform(Action::UseItem(id));
        assert!(w.has_eaten());
        assert_eq!(w.carried_count(ItemKind::RawMeat), 0);
        assert_eq!(w.carried_count(ItemKind::FieldGreens), 0);
    }

    #[test]
    fn berries_make_a_meal_by_the_handful_and_do_not_keep() {
        let mut w = on("pines");
        w.qa_bushcraft("berry");
        let bush = offering(&w, Work::Gather);
        work(&mut w, bush, Work::Gather);
        assert!(w.carried_count(ItemKind::Berries) >= 1);
        w.qa_bushcraft("berries 5");
        w.larder.ate = None;
        let mut eaten = 0;
        while !w.has_eaten() {
            let id = w
                .carried_items()
                .into_iter()
                .find(|i| w.item(*i).kind == ItemKind::Berries)
                .unwrap();
            w.perform(Action::UseItem(id));
            eaten += 1;
        }
        assert_eq!(eaten, RULES.handfuls);
        assert!(w.carried_count(ItemKind::Berries) > 0);
        let mut events = Vec::new();
        w.skip((RULES.berries_keep + 1) * DAY, &mut events);
        assert_eq!(w.carried_count(ItemKind::Berries), 0);
    }

    #[test]
    fn a_mushroom_wants_a_flame_and_a_good_eye() {
        let mut w = on("oaks");
        w.qa_bushcraft("cep");
        let patch = offering(&w, Work::Gather);
        work(&mut w, patch, Work::Gather);
        let id = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Mushrooms)
            .unwrap();
        w.larder.ate = None;
        assert!(!w.use_label(id).unwrap().2, "not raw");
        w.qa_bushcraft("fire");
        assert!(w.use_label(id).unwrap().2);
        let mut sick = 0;
        for seed in 0..200 {
            let mut w = w.clone();
            w.items[id.0 as usize].read = seed % 2 == 0;
            w.play_rng = crate::rng::Rng::new(seed);
            w.perform(Action::UseItem(id));
            let ill = w.player().health.poison.is_some();
            assert!(!ill || seed % 2 == 0, "a sure one does no harm");
            sick += u32::from(ill);
        }
        assert!((25..70).contains(&sick), "{sick} in a hundred");
    }

    #[test]
    fn a_water_gives_so_many_fish_a_day() {
        let mut w = on("marsh");
        w.qa_bushcraft("water");
        let here = w.player().pos;
        let water = InteractionTarget::Ground(
            Dir8::ALL
                .iter()
                .map(|d| here.offset(d.delta().0, d.delta().1))
                .find(|p| matches!(w.levels[SURFACE].tile(p.x, p.y), Tile::Water { .. }))
                .unwrap(),
        );
        assert!(work(&mut w, water, Work::Fish).contains(&WORDS.fish_no_gear));
        w.qa_bushcraft("rod");
        let mut out = String::new();
        for _ in 0..80 {
            w.larder.drank = Some(w.today());
            out = work(&mut w, water, Work::Fish);
            if w.fish_left() == 0 {
                break;
            }
        }
        assert_eq!(w.fish_left(), 0, "{out}");
        assert!(work(&mut w, water, Work::Fish).contains(&WORDS.fished_out));
        let caught = w.structures().count().min(usize::from(RULES.fish.a_day));
        assert_eq!(caught, usize::from(RULES.fish.a_day));
        later(&mut w, DAY);
        assert!(w.fish_left() > 0);
    }

    #[test]
    fn smoked_meat_keeps_and_roast_meat_does_not() {
        let mut w = on("moor");
        w.qa_bushcraft("fire");
        w.qa_bushcraft("fish 3");
        let fire = offering(&w, Work::Smoke);
        work(&mut w, fire, Work::Smoke);
        assert_eq!(w.carried_count(ItemKind::RawFish), 0);
        let smoked = w.carried_count(ItemKind::SmokedMeat);
        assert!((2..=3).contains(&smoked), "{smoked}");
        let mut events = Vec::new();
        w.hand_some(ItemKind::RoastMeat, 1, &mut events);
        // From before there was a day on it.
        w.give(ItemKind::RoastMeat);
        w.larder.on_trail = true;
        for _ in 0..=RULES.roast_keeps {
            w.larder.ate = Some(w.today());
            w.skip(DAY, &mut events);
        }
        assert_eq!(w.carried_count(ItemKind::RoastMeat), 1);
        assert!(w.carried_count(ItemKind::SmokedMeat) >= smoked);
    }

    #[test]
    fn nothing_of_it_is_offered_among_the_mounds_or_in_the_village() {
        let w = crate::field::generate(7, &Default::default());
        let here = w.player().pos;
        for d in Dir8::ALL {
            let (dx, dy) = d.delta();
            let at = here.offset(dx, dy);
            assert!(w.outdoor_acts(at).is_empty());
            assert!(w.outdoor_rows(at).is_empty());
        }
        assert!(w.chill() < 0, "the cold is for the open country");
    }

    #[test]
    fn what_was_put_up_and_picked_is_still_there_and_the_cold_goes_along() {
        let (mut w, mut shelf) = walked("moor");
        w.qa_bushcraft("lean-to");
        w.qa_cold(1);
        wild::to_map(&mut w, &mut shelf).unwrap();
        assert!(w.is_cold() && w.player().character.cold());
        wild::enter(&mut w, &mut shelf, &mut |_| {}).unwrap();
        assert!(w.is_cold());
        raised(&w, Raised::LeanTo);
    }

    #[test]
    fn a_trap_of_willow_fills_by_the_night() {
        let mut w = on("marsh");
        for a in w.actors.iter_mut().skip(1) {
            a.alive = false;
        }
        // Forty days in, with the meals of all of them out of the way.
        w.larder.on_trail = true;
        w.skip(40 * DAY, &mut Vec::new());
        w.player_mut().health = Default::default();
        let act = |w: &mut World, work| {
            let here = w.player().pos;
            let (target, _) = Dir8::ALL
                .iter()
                .flat_map(|d| w.outdoor_acts(here.offset(d.delta().0, d.delta().1)))
                .find(|(_, i)| *i == Interaction::Outdoors(work))
                .unwrap_or_else(|| panic!("no {work:?} here"));
            assert!(!w.outdoor_label(target, work).is_empty());
            let mut events = w.perform(Action::Interact(target, Interaction::Outdoors(work)));
            while w.task.is_some() {
                events.extend(w.perform(Action::Continue));
            }
            events
        };
        w.qa_bushcraft("willow");
        act(&mut w, Work::Weave);
        assert_eq!(w.carried_count(ItemKind::WithyTrap), 1);
        let here = w.player().pos;
        let again = Dir8::ALL
            .iter()
            .map(|d| here.offset(d.delta().0, d.delta().1))
            .filter(|p| w.picked_bare(*p));
        assert_eq!(again.count(), 1, "one willow, one trap");
        w.qa_bushcraft("shallows");
        act(&mut w, Work::SetTrap);
        assert_eq!(w.carried_count(ItemKind::WithyTrap), 0);
        let (id, at) = w
            .structures()
            .find(|(_, s)| s.kind == StructureKind::Raised(Raised::Withy))
            .map(|(id, s)| (id, s.pos))
            .unwrap();
        let r = &RULES.trap;
        assert!(w.trap_chance(at) >= r.catches);
        assert_eq!(w.fish_in(id), 0, "nothing on the day it is set");
        w.structures[id.0 as usize].base_turns -= 40;
        assert_eq!(w.fish_in(id), r.holds, "no more than it holds");
        let events = act(&mut w, Work::Empty);
        assert_eq!(w.carried_count(ItemKind::RawFish), r.holds, "{events:?}");
        assert_eq!(w.fish_in(id), 0);
        act(&mut w, Work::TakeDown);
        assert_eq!(w.carried_count(ItemKind::WithyTrap), 1);
        assert!(w.structure(id).gone);
    }

    #[test]
    fn traps_of_willow_take_as_often_as_the_menu_says() {
        let mut w = on("marsh");
        w.qa_bushcraft("shallows");
        let here = w.player().pos;
        let at = Dir8::ALL
            .iter()
            .map(|d| here.offset(d.delta().0, d.delta().1))
            .find(|p| w.trap_goes_in(*p))
            .unwrap();
        let id = w.spawn_structure(StructureKind::Raised(Raised::Withy), at);
        let chance = w.trap_chance(at);
        let today = w.today() as u32;
        let took = (0..today + 400)
            .filter(|_| {
                later(&mut w, DAY);
                w.structures[id.0 as usize].base_turns = w.today() as u32 - 1;
                w.fish_in(id) == 1
            })
            .count() as u32;
        let often = took * 100 / (today + 400);
        assert!(often.abs_diff(chance) <= 8, "{often} for {chance}");
        // A second one close by makes both of them worse.
        w.spawn_structure(StructureKind::Raised(Raised::Withy), at.offset(2, 0));
        assert_eq!(w.trap_chance(at), chance - RULES.trap.crowded);
    }
}
