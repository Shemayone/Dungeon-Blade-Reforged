//! The whole game state and the rules that change it.

use crate::action::Action;
use crate::actor::{Actor, ActorId, ActorKind};
use crate::ai::{Heard, Mind, State};
use crate::background::{Background, KitPlace};
use crate::check::{self, CheckResult, Difficulty, Modifier};
use crate::combat::AttackRoll;
use crate::container::{Container, ContainerId};
use crate::entity::Quality;
use crate::entity::{
    EquipSlot, Item, ItemId, ItemKind, ItemLocation, OpenState, Structure, StructureId,
    StructureKind, Stuck,
};
use crate::fight::{Blow, DeathReport, Pending};
use crate::gen;
use crate::gen::MoundState;
use crate::geom::{Dir8, GridPos};
use crate::light::Sight;
use crate::map::{Level, MAP_HEIGHT, MAP_WIDTH};
use crate::noise::Sound;
use crate::rng::Rng;
use crate::rules::{Character, Skill};
use crate::task::{Job, Pace, Task};
use crate::wound::Location;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MoveOutcome {
    Blocked,
    Moved,
    /// Moved onto stairs and ended up on another level.
    ChangedLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum InteractionTarget {
    Structure(StructureId),
    Item(ItemId),
    Actor(ActorId),
    /// Every item on a cell ("Take all").
    ItemsAt(GridPos),
    /// A trap the looter has found, by its number.
    Trap(u32),
    /// A passing burglar, checked against the road again on interaction.
    Walker(GridPos),
    /// Bare ground of the open country, or what grows on it
    /// (`bushcraft.rs`).
    Ground(GridPos),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Interaction {
    Examine,
    Open,
    Close,
    Take,
    TakeAll,
    /// Set a torch or lamp burning.
    Light,
    /// Put a flame out.
    Snuff,
    /// Fill a lamp from an oil flask.
    Refill,
    /// Put a shoulder or a crowbar to a stuck door.
    Force,
    /// Strike, swing hard, aim or shoot at a creature.
    Attack(Blow),
    /// Might against Might to push a creature back or tear free of it.
    Shove,
    /// Smash a chest open with something heavy.
    Break,
    /// Set to a long job on something in the way.
    Work(Job),
    /// Tie a rope off at a shaft.
    TieRope,
    /// Take a tied rope up again.
    Untie,
    /// Go down a roped shaft, or up from its foot.
    Climb,
    /// Take a standing urn up whole.
    Lift,
    /// Break a standing urn where it stands.
    Smash,
    /// Go over what lies on or in a thing: a niche, an altar, a statue.
    Rummage,
    /// Read what is cut or painted on a stone.
    Read,
    /// Make a found trap safe.
    Disarm,
    /// Turn a key in a lock, or pick it.
    Unlock,
    /// Drive a spike under a shut door, or knock it out.
    Spike,
    /// Greet one of the camp's people and see what they offer.
    Talk,
    /// Take the trail between the camp and the barrows.
    Travel,
    /// Hold a flame to grave mold until it is gone.
    BurnMold,
    /// Ask one cut loose from the thread what they remember.
    Question,
    /// Say a barrow lord's true name to its face.
    SpeakName,
    /// Lift the mask from the face of the masked dead.
    TakeMask,
    /// Work a part of a puzzle: a lever, an altar, a painted wall.
    Puzzle(crate::puzzle::PuzzleAct),
    /// Work a part of a hand-made tomb: an ear, a scale.
    Tomb(crate::tomb::TombAct),
    /// Pull the lever that lifts a fallen slab.
    Pull,
    /// Set a made-safe trap again, for whatever walks next.
    Reset,
    /// Take a made-safe crossbow out of its niche.
    Salvage,
    /// Lay out the body of a looter of this camp, under stones.
    LayOut,
    /// Copy the name cut beside the door of the buyer's marked mound.
    CopyName,
    /// Take the freed princess up on the looter's back.
    Carry,
    /// Set her down again.
    SetDown,
    /// Meet the sorceress's bargain at the end.
    Bargain(crate::gathering::BargainAct),
    /// Speak with one of the dead that claims what the looter carries.
    Parley,
    /// Throw a grapnel on a rope up a shaft, from its foot.
    ThrowGrapnel,
    /// Climb a shaft with no rope in it, by hands and feet.
    FreeClimb,
    SleepHome,
    /// Work at one of the coffins of the couple's tomb.
    Bed(crate::vergevil::BedAct),
    /// Put the pieces of the Dungeon Blade in a burning brazier.
    Reforge,
    /// Wrap a body, leave one at the three skulls, or lie down in the lit
    /// room.
    Below(crate::below::BelowAct),
    /// Go through the pockets of one who died over the castle gate.
    SearchFallen,
    /// Take a dead animal apart for its meat and hide.
    Butcher,
    /// Gather what grows there (`wayside.rs`).
    Pick,
    /// Count the stones, climb the tower and so on (`landmarks.rs`).
    Landmark(crate::landmarks::LandmarkAct),
    /// What is done at a small place of the open country (`spots.rs`).
    Spot(crate::spots::SpotAct),
    /// Tie somebody's bones up to be carried (`remains.rs`).
    GatherBones,
    /// Pick, cut, build, fish or sleep in the open country
    /// (`bushcraft.rs`).
    Outdoors(crate::bushcraft::Work),
    /// Take a shift on the palisade, or bring wood for it.
    Palisade(crate::palisade::PaleAct),
}

impl Interaction {
    pub fn label(self) -> &'static str {
        match self {
            Self::Examine => "Examine",
            Self::Open => "Open",
            Self::Close => "Close",
            Self::Take => "Take",
            Self::TakeAll => "Take all",
            Self::Light => "Light",
            Self::Snuff => "Put out",
            Self::Refill => "Refill",
            Self::Force => "Force",
            Self::Attack(Blow::Strike | Blow::Reach | Blow::Opening) => "Strike",
            Self::Attack(Blow::Heavy) => "Heavy blow",
            Self::Attack(Blow::Aimed(Location::Head)) => "Aim for the head",
            Self::Attack(Blow::Aimed(Location::Body)) => "Aim for the body",
            Self::Attack(Blow::Aimed(Location::Legs)) => "Aim for the legs",
            Self::Attack(Blow::Aimed(Location::Arms)) => "Aim for the arms",
            Self::Attack(Blow::Shot) => "Shoot",
            Self::Attack(Blow::Move(m)) => m.name(),
            Self::Shove => "Shove",
            Self::Break => "Break open",
            Self::Work(job) => job.label(),
            Self::TieRope => "Tie a rope off at",
            Self::Untie => "Take up the rope at",
            Self::Climb => "Climb the rope at",
            Self::Lift => "Lift",
            Self::Smash => "Smash",
            Self::Rummage => "Look over",
            Self::Read => "Read",
            Self::Disarm => "Disarm",
            Self::Unlock => "Unlock",
            Self::Spike => "Spike",
            Self::Talk => "Talk to",
            Self::Travel => "Take the trail at",
            Self::BurnMold => "Burn the mold off",
            Self::TakeMask => "Take the mask from",
            Self::Puzzle(act) => act.label(),
            Self::Tomb(act) => act.label(),
            Self::Bed(act) => act.label(),
            Self::Reforge => "Work the pieces of the Blade at",
            Self::Below(act) => act.label(),
            Self::SearchFallen => "Search",
            Self::Butcher => "Butcher",
            Self::Pick => &crate::wayside::words().pick,
            Self::Landmark(act) => act.label(),
            Self::Spot(act) => act.label(),
            Self::Outdoors(work) => work.label(),
            Self::Palisade(act) => act.label(),
            Self::GatherBones => &crate::remains::words().gather,
            Self::Pull => "Pull",
            Self::Reset => "Set it again",
            Self::Salvage => "Take the crossbow out",
            Self::LayOut => "Heap stones over",
            Self::CopyName => "Copy the name over the door",
            Self::Question => "Question",
            Self::SpeakName => "Speak the true name of",
            Self::Carry => "Carry",
            Self::SetDown => "Set her down",
            Self::Bargain(act) => act.label(),
            Self::Parley => "Speak with",
            Self::ThrowGrapnel => "Throw the grapnel up",
            Self::FreeClimb => "Climb bare-handed at",
            Self::SleepHome => &crate::text::text().camp.bedroll[0],
        }
    }
}

/// Something that happened as a result of an action, for the front end.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Event {
    Message(String),
    /// A storage was opened and should be shown.
    ContainerOpened(ContainerId),
    /// A storage was closed and should be hidden.
    ContainerClosed(ContainerId),
    /// An actor walked from one cell to another on the same level.
    ActorMoved {
        actor: ActorId,
        from: GridPos,
        to: GridPos,
    },
    /// The player took stairs and is now on another level.
    LevelChanged {
        down: bool,
    },
    /// The player walked into something solid. No time passed.
    Blocked,
    /// Dice were rolled. The log prints the check in full.
    Check(CheckResult),
    /// A blow was rolled, by the looter or at them.
    Attack(AttackRoll),
    /// A creature was destroyed.
    ActorDied(ActorId),
    /// The looter is dead, and of what. The expedition is over.
    Died(String),
    /// A sound the looter made or saw made, for the front end to play.
    Sound {
        sound: Sound,
        at: GridPos,
    },
    /// A sound that reached the looter from out of sight.
    Heard(Heard),
    /// A gang has hailed the looter, or been walked up to: there is
    /// something to be said.
    Parley,
    /// Something a ghost said, for the log's whisper colour.
    Whisper(String),
    /// A creature has seen the looter and is coming.
    Spotted(ActorId),
    /// A hunter has given up.
    Lost(ActorId),
    /// One of the camp's people is ready to deal.
    Trade(crate::camp::Trader),
    /// The trail has been walked, to the camp or away from it.
    Travelled {
        to_camp: bool,
    },
    /// A step would leave the ground of the open country for the hexagon
    /// beside it, at a place of the whole country: [`crate::wild::cross`].
    Edge(crate::country::Hex, crate::ground::Place),
    /// The looter stands their ground against what they met on the map: the
    /// front end goes down onto the hexagon with them
    /// ([`crate::wild::take_stand`]).
    Stand(crate::road::Trouble),
    /// Silver changed hands.
    Paid,
    /// A rating went up.
    Advanced,
    /// The looter means to give the barrows up: whoever comes next is
    /// to be made, and then [`World::retire`] called.
    Retiring,
    /// The story has reached its ending: show it (`World::ending_sheet`).
    Ending,
    /// A beat of the story has fired, by its id in `data/story.ron`: for
    /// the music that marks the great ones.
    Beat(String),
    /// A word for a new looter, once per world (part 14e): shown only
    /// when hints are on.
    Hint(String),
    /// One contact in attack order. Carries the tiles and result even if
    /// the participants move or die before perform returns.
    Strike(crate::fight::Strike),
    /// What a rite or scroll did, before the clock gives other actors a turn.
    Cast(Box<crate::rite::Cast>),
    /// Open a conversation or show the speaker's answer to a roll.
    Dialogue(crate::dialogue::Topic),
    /// A poltergeist threw a loose item, or a stone or bone if none lay near.
    Hurled {
        actor: ActorId,
        from: GridPos,
        to: GridPos,
        item: Option<ItemId>,
        bone: bool,
    },
}

/// The travelling guide and the fighter's permanent place on the hiring roll.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CampGuests {
    pub(crate) tutorial: crate::tutorial::Tutorial,
    pub(crate) fighter: Option<usize>,
}

/// What travels with this looter and starts afresh for a successor.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Personal {
    pub(crate) met: std::collections::BTreeSet<String>,
    pub(crate) mood: i8,
    pub(crate) comforts: crate::provisions::Comforts,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct World<
    Deals = crate::burglars::Dealings,
    V = crate::voices::Voices,
    Shares = std::collections::BTreeMap<usize, u32>,
    Silver = crate::silver::Ledger,
    Guests = CampGuests,
    Goods = crate::goods::Goods,
    Meetings = Personal,
    Raids = crate::raids::Reports,
    Dug = Vec<GridPos>,
    Crown = Option<(GridPos, u32)>,
    Burials = Vec<crate::burials::Profile>,
    Cairns = crate::disturbance::Cairns,
    Magic = crate::spells::Magic,
    Rituals = crate::ritual::Rituals,
    Recovery = Vec<Option<u64>>,
    Expeditions = crate::expedition::Expeditions,
    Leads = crate::leads::Quests,
    Elven = crate::elven::ElvenCups,
    Sword = crate::blade::Blade,
    Below = crate::below::Below,
    Gate = crate::gate::GateState,
    DeepTalk = crate::deep_talk::DeepTalk,
    Country = crate::country::Abroad,
    Open = crate::wild::Wild,
    Setting = crate::wild::Setting,
    Herds = crate::wildlife::Wildlife,
    Way = crate::wayside::Wayside,
    Hamlet = crate::village::Village,
    Fray = crate::melee::Melee,
    Marks = crate::landmarks::Landmarks,
    Errands = crate::jobs::Jobs,
    Lessons = crate::trainer::Training,
    Bones = crate::remains::Remains,
    Houses = crate::delves::Delves,
    Teacher = crate::odrun::Odrun,
    Wilds = crate::bushcraft::Bush,
    Hound = crate::dog::Kennel,
    Yard = crate::homes::Yard,
    Stalls = crate::beasts::Stable,
    Works = crate::engines::Engines,
    Pales = crate::palisade::Palisade,
    Diggers = crate::wanderers::Wanderers,
    Appearance = crate::look::Looks,
    Draughts = crate::potions::Potions,
    Companies = crate::crews::Crews,
> {
    pub levels: Vec<Level>,
    /// Random stream for map generation.
    pub rng: Rng,
    /// Random stream for play (creature decisions, later dice), kept apart
    /// so that a map looks the same whatever happened before it was made.
    pub(crate) play_rng: Rng,
    /// What the traders took this visit and still have on the table:
    /// who, what, and what was paid. Not saved: a trader's table is
    /// cleared when the game is left, as when the camp is.
    #[serde(skip)]
    pub(crate) kept: crate::camp::Table,
    /// The one of a gang at peace the looter last walked into, who stands
    /// aside if the looter goes their way. Not saved.
    #[serde(skip)]
    pub(crate) hailed: Option<ActorId>,
    /// One of the dead being spoken with. Not saved.
    #[serde(skip)]
    pub(crate) talking_dead: Option<ActorId>,
    /// The dead that will not hear the looter again. Not saved.
    #[serde(skip)]
    pub(crate) unheeding: Vec<ActorId>,
    /// The dead laid to rest by words, going home. Not saved.
    #[serde(skip)]
    pub(crate) rested: Vec<ActorId>,
    /// Where the caged finch has already fallen quiet. Not saved.
    #[serde(skip)]
    pub(crate) finch_hushed: Vec<GridPos>,
    /// A light the looter carried went out this turn: long work stops.
    #[serde(skip)]
    pub(crate) light_failed: bool,
    /// The furniture that may be squeezed past. Not saved.
    #[serde(skip)]
    pub(crate) squeeze: crate::furniture::Squeeze,
    /// How high the ground stands inside each mound. Not saved.
    #[serde(skip)]
    pub(crate) hills: crate::furniture::Derived<Vec<f32>>,
    /// The clock, in ticks. See [`crate::schedule`].
    pub(crate) time: u64,
    pub(crate) actors: Vec<Actor>,
    pub(crate) structures: Vec<Structure>,
    pub(crate) items: Vec<Item>,
    pub(crate) containers: Vec<Container>,
    pub(crate) sight: Sight,
    /// The last failed roll, while it can still be pushed.
    pub(crate) pending: Option<Pending>,
    /// Set once the looter is dead.
    pub(crate) over: Option<DeathReport>,
    /// What last hurt the looter, for the death report: a small-lettered
    /// noun phrase that reads after "struck down by".
    pub(crate) last_harm: String,
    /// The looter's last action was a quiet one: a sneaking step, or
    /// keeping still.
    pub(crate) quiet: bool,
    /// The loudest sound the looter made during the current action.
    pub(crate) loudest: i32,
    /// Where the looter last made a sound of 5 or more.
    pub(crate) last_loud: Option<GridPos>,
    /// Blows have been traded and the fight is not yet over.
    pub(crate) fight_on: bool,
    /// Alarm of each level, in hundredths: that of the mound or district
    /// the looter is in. The alarm of places they have left waits in
    /// `alarm_parked`.
    pub(crate) alarm_x100: Vec<u32>,
    /// The level and zone `alarm_x100` speaks of.
    pub(crate) alarm_zone: (usize, u16),
    /// Level, zone, alarm in hundredths and the turn it was left at.
    pub(crate) alarm_parked: Vec<(usize, u16, u32, u64)>,
    /// The turn the parked last took their coarse step.
    pub(crate) coarse_turn: u64,
    /// Turns in a row with nothing louder than 3.
    pub(crate) quiet_turns: u32,
    /// Turns spent underground since the last wandering check.
    pub(crate) under_turns: u32,
    /// Turns underground since a draught last tried the looter's flame.
    pub(crate) gutter_turns: u32,
    /// Hundredths of a turn of fuel owed by a place that burns it
    /// faster or slower than the open air.
    pub(crate) burn_carry: u32,
    /// Nothing wanders in: for tests that are about something else.
    pub(crate) no_wandering: bool,
    /// The long job in hand.
    pub(crate) task: Option<Task>,
    /// Places where something lies in wait.
    pub(crate) lurks: Vec<crate::roster::Lurk>,
    /// Goods with grave mold on them, by where they lie.
    pub(crate) molds: Vec<GridPos>,
    /// Goods a flame has been held to: linen and scrolls there are ash.
    pub(crate) scorched: Vec<GridPos>,
    /// The looter is taken unawares: a flat Defence of 6.
    pub(crate) surprised: bool,
    /// What the guarding dead will come for.
    pub(crate) claims: Vec<crate::guardian::Claim>,
    /// The gangs of the living under this field.
    pub(crate) gangs: Vec<crate::faction::Gang>,
    /// What the gangs make of the looter, -3 to 3.
    pub(crate) repute: i32,
    /// The gang being spoken with.
    pub(crate) talking: Option<usize>,
    /// What the cult makes of the looter, -3 to 3.
    pub(crate) cult_standing: i32,
    /// Hired help: who is out, who is on the roll, what is owed.
    pub(crate) hire: crate::hire::Hire,
    /// Wraiths gone into the stone, and the clock time each comes back.
    pub(crate) withdrawn: Vec<(ActorId, u64)>,
    /// The creature journal: a page for each kind seen. It belongs to the
    /// world and outlives the looter.
    pub(crate) pages: Vec<crate::pages::Page>,
    /// How far the spread has come in this field (13d). It stays with
    /// the field.
    pub(crate) spread: crate::spread::Spread,
    /// The deep under a deep field (13e), as it was cut.
    pub(crate) depths: Option<crate::depths::Depths>,
    /// The barrow lords of the field, each with its name and its bane.
    pub(crate) lords: Vec<crate::lord::Lord>,
    /// The chambers that are drawn whole from one picture.
    pub(crate) pictures: Vec<crate::picture::Picture>,
    /// What the looter was before they came to the barrows, if they
    /// chose a background.
    pub(crate) background: Option<Background>,
    /// The hand of the lich that commands the dead of this field.
    pub(crate) hands: Vec<crate::hand::Hand>,
    /// The vaults that open to an answer, and their parts.
    pub(crate) puzzles: Vec<crate::puzzle::Puzzle>,
    /// What the looter has read, and what reading did to them.
    pub(crate) lore: crate::testament::Lore,
    /// Rooms filling with water, and the levers that lift fallen slabs.
    pub(crate) snares: crate::snare::Snares,
    /// The fields round the camp, and which one this is. None on a
    /// field that stands alone, as the practice field does.
    pub(crate) region: Option<crate::region::Region>,
    /// The looters of this camp who died in this field.
    pub(crate) legacy: crate::legacy::Legacy,
    /// What rumour has done for the looter in this field.
    pub(crate) heard: crate::rumour::Heard,
    /// The sockets kept for tombs made by hand, and what is in them.
    pub(crate) tombs: crate::tomb::Tombs,
    /// What the looter has eaten and drunk.
    pub(crate) larder: crate::provisions::Larder,
    /// How the story stands: its act, its beats and the buyer's errands.
    pub(crate) story: crate::story::Story,
    /// The chambers of the field as they were cut, for restocking.
    pub(crate) rooms: Vec<crate::restock::Room>,
    /// The other gangs that work this field out of the camp.
    pub(crate) rivals: Vec<crate::restock::Rival>,
    /// Times the field has been restocked.
    pub(crate) restocks: u32,
    /// The ghost that follows the looter.
    pub(crate) haunt: Option<crate::haunt::Whisperer>,
    /// The rites the looter knows, their marks, and what sorcery has
    /// left standing.
    pub(crate) sorcery: crate::rite::Sorcery,
    /// What gathering has used up, and the batch half made.
    pub(crate) brew: crate::brew::Brewing,
    /// Notable pieces and the tombs they were laid in.
    pub(crate) origins: Vec<crate::haunt::Origin>,
    /// Looters who died here before: name and cause.
    pub(crate) past_dead: Vec<(String, String)>,
    /// Turns with no light at all, toward the next point of dread.
    pub(crate) dark_turns: u32,
    /// Turns of daylight, toward the next point of dread gone.
    pub(crate) day_turns: u32,
    /// Turns of running in panic still to come.
    pub(crate) panic_left: u32,
    /// The panic is one frozen turn (Guts 6).
    pub(crate) frozen: bool,
    /// Panics this expedition; the second scars.
    pub(crate) panics: u8,
    /// Nerve scarred off for good.
    pub(crate) nerve_lost: u8,
    /// Where the looter came onto this level.
    pub(crate) last_entrance: Option<GridPos>,
    pub(crate) was_level: usize,
    /// The state of fear last told to the player.
    pub(crate) fear_was: crate::dread::Fear,
    /// The walk in hand.
    pub(crate) travel: Option<crate::travel::Travel>,
    /// Chalk on the stone and notes on the map.
    pub(crate) marks: Vec<crate::travel::Mark>,
    /// Marks made with the stick of chalk in use.
    pub(crate) chalk_used: u8,
    /// What the next chalk mark is to say.
    pub(crate) chalk_text: String,
    pub(crate) pace: Pace,
    /// This action was a turn of rest, or of toil.
    pub(crate) resting: bool,
    pub(crate) toiling: bool,
    /// The mounds of the field: where each is entered, and its state.
    pub(crate) mounds: Vec<(GridPos, MoundState)>,
    /// More about each mound of a generated field, in the same order.
    /// Empty on the practice field.
    pub(crate) mound_info: Vec<crate::field::MoundInfo>,
    /// The districts of the maze under the field. Empty where there is
    /// no maze.
    pub(crate) districts: Vec<crate::maze::District>,
    /// The ways between the districts and what stands in each.
    pub(crate) gates: Vec<crate::maze::Gate>,
    /// Steps taken overloaded since the last point of stamina they cost.
    pub(crate) haul_steps: u32,
    pub(crate) traps: Vec<crate::trap::Trap>,
    pub(crate) clouds: Vec<crate::trap::Cloud>,
    /// The pit the looter is at the bottom of.
    pub(crate) in_pit: Option<usize>,
    /// Clock time until which the looter sleeps, unless hurt.
    pub(crate) asleep_until: u64,
    /// The two cells at the belt.
    pub(crate) belt: ContainerId,
    /// The turn something was last drawn from the belt for nothing.
    pub(crate) belt_drawn: Option<u64>,
    /// The camp and what it remembers of the looter.
    pub(crate) camp: crate::camp::CampState,
    /// Where a new looter wakes in camp.
    pub(crate) camp_bed: Option<GridPos>,
    pub(crate) settlement: crate::settlement::Settlement,
    /// What the perks count between turns.
    pub(crate) perks: crate::perk::PerkState,
    /// What the later rites leave running, and the witch's lessons.
    pub(crate) later: crate::later::Later,
    /// A forgiving world: a looter who goes down wakes in camp at the
    /// next dawn instead of dying (decision 9.5). Chosen when the world
    /// starts and kept for it.
    pub(crate) forgiving: bool,
    /// Which of the first expedition's words have been said.
    pub(crate) hints: crate::hints::Hints,
    /// Old replay readers use () for each missing field at the end of the world.
    pub(crate) dealings: Deals,
    pub(crate) voices: V,
    /// Percent of sales by hired hand. Hire::sharing records who made it back.
    pub(crate) loot_shares: Shares,
    pub(crate) silver: Silver,
    pub(crate) guests: Guests,
    pub(crate) goods: Goods,
    /// First meetings, mood and the day's comforts.
    pub(crate) meetings: Meetings,
    /// What happened on this field stays here when the looter moves on.
    pub(crate) raids: Raids,
    pub(crate) dug: Dug,
    /// Center and radius of the hill. Older fields keep their original terrain.
    pub(crate) crown: Crown,
    /// One profile per mound, absent on fields made before version 60.
    pub(crate) burial_profiles: Burials,
    /// Passive wall checks and the disturbance clock of each crypt on this field.
    pub(crate) cairns: Cairns,
    pub(crate) magic: Magic,
    pub(crate) rituals: Rituals,
    /// Absolute tick of natural recovery, indexed by the looter's wounds.
    pub(crate) recovery: Recovery,
    /// Rival crews at work in this field. They stay when the looter leaves.
    pub(crate) expeditions: Expeditions,
    /// The quests of the camp, and what they have laid in this field.
    pub(crate) quests: Leads,
    /// Radnar's quest and the cups of this field (`elven.rs`).
    pub(crate) elven: Elven,
    /// The Dungeon Blade, and what it has done in this field (`blade.rs`).
    pub(crate) blade: Sword,
    /// The people below, and their two rooms if this is their field
    /// (`below.rs`).
    pub(crate) below: Below,
    /// Who opened the castle gate, and the last of her (`gate.rs`).
    pub(crate) gate: Gate,
    /// What the Wyrm has said in this field, and how long it will wait
    /// for an answer (`deep_talk.rs`).
    pub(crate) deep_talk: DeepTalk,
    /// Where the looter is in the country, and what they have seen of it
    /// (`country.rs`).
    pub(crate) country: Country,
    /// The hexagon of open country this world is, if it is no field, and
    /// what the looter has found out there (`wild.rs`).
    pub(crate) wild: Open,
    /// The hexagon round a field, and where on it the field's own ground
    /// lies (`wild.rs`). Fields made before there was one have none.
    pub(crate) setting: Setting,
    /// The wild animals of this ground: when they were last made up, and
    /// what has been killed of them (`wildlife.rs`).
    pub(crate) wildlife: Herds,
    /// What grows on this ground, and the lone tombs and herbs the
    /// looter knows of (`wayside.rs`).
    pub(crate) wayside: Way,
    /// What the looter has had to do with the village.
    pub(crate) village: Hamlet,
    /// What the creatures here have taken and what they are about to do,
    /// and the moves the looter knows by sight (`melee.rs`).
    pub(crate) melee: Fray,
    /// The stone circle or the tower on the ground in hand, and what the
    /// looter knows of both (`landmarks.rs`).
    pub(crate) landmarks: Marks,
    /// What the village has asked for, and what it thinks of the looter
    /// (`jobs.rs`).
    pub(crate) jobs: Errands,
    /// What makes the looter's next lesson cheaper or opens one
    /// (`trainer.rs`).
    pub(crate) training: Lessons,
    /// Whose bones lie where in this field, and which of its cairns are
    /// of the Bronze Age (`remains.rs`).
    pub(crate) remains: Bones,
    /// The kept house under the ground in hand, and what the looter knows
    /// of all twelve (`delves.rs`).
    pub(crate) delves: Houses,
    /// The dead master of melee (`odrun.rs`).
    pub(crate) odrun: Teacher,
    /// Living out in the open country (`bushcraft.rs`).
    pub(crate) bush: Wilds,
    /// The looter's dog (`dog.rs`).
    pub(crate) kennel: Hound,
    /// What the household on this ground has made of it (`homes.rs`).
    pub(crate) yard: Yard,
    /// The looter's horses and mules (`beasts.rs`).
    pub(crate) stable: Stalls,
    /// The builders' engines (`engines.rs`), and the burials nothing on
    /// the surface tells of (`unmarked.rs`).
    pub(crate) engines: Works,
    /// How far the palisade round the camp has got. It goes with the looter.
    pub(crate) pales: Pales,
    /// What the burglars out on this field have done on this visit
    /// (`wanderers.rs`).
    pub(crate) wanderers: Diggers,
    /// What the looter looks like (`look.rs`). It goes with them.
    pub(crate) looks: Appearance,
    /// What the looter knows of potions, and what is at work in them
    /// (`potions.rs`). It goes with them.
    pub(crate) potions: Draughts,
    /// Persistent rivals, their current expedition and terms on this field.
    pub(crate) crews: Companies,
}

impl World {
    /// Two blank levels and a player at (5, 5) on the surface.
    pub fn empty(seed: u64) -> Self {
        Self {
            levels: vec![
                Level::new(MAP_WIDTH, MAP_HEIGHT),
                Level::new(MAP_WIDTH, MAP_HEIGHT),
            ],
            rng: Rng::new(seed),
            play_rng: Rng::new(seed ^ 0x0005_EED0_FA10_07E4),
            kept: crate::camp::Table::default(),
            time: 0,
            actors: vec![Actor::new(ActorKind::Looter, GridPos::new(0, 5, 5), 0)],
            structures: Vec::new(),
            items: Vec::new(),
            containers: vec![Container::new(2, 1)],
            sight: Sight::default(),
            pending: None,
            over: None,
            last_harm: String::new(),
            quiet: false,
            loudest: 0,
            last_loud: None,
            fight_on: false,
            alarm_x100: vec![0; 2],
            alarm_zone: (0, 0),
            alarm_parked: Vec::new(),
            coarse_turn: 0,
            mound_info: Vec::new(),
            districts: Vec::new(),
            gates: Vec::new(),
            quiet_turns: 0,
            under_turns: 0,
            gutter_turns: 0,
            burn_carry: 0,
            lurks: Vec::new(),
            molds: Vec::new(),
            scorched: Vec::new(),
            surprised: false,
            claims: Vec::new(),
            gangs: Vec::new(),
            repute: 0,
            talking: None,
            hailed: None,
            talking_dead: None,
            unheeding: Vec::new(),
            rested: Vec::new(),
            finch_hushed: Vec::new(),
            light_failed: false,
            squeeze: Default::default(),
            hills: Default::default(),
            cult_standing: 0,
            hire: crate::hire::Hire::default(),
            withdrawn: Vec::new(),
            pages: Vec::new(),
            spread: crate::spread::Spread::default(),
            depths: None,
            lords: Vec::new(),
            pictures: Vec::new(),
            background: None,
            hands: Vec::new(),
            puzzles: Vec::new(),
            lore: Default::default(),
            snares: Default::default(),
            region: None,
            legacy: crate::legacy::Legacy::default(),
            heard: crate::rumour::Heard::default(),
            tombs: crate::tomb::Tombs::default(),
            larder: crate::provisions::Larder::default(),
            story: crate::story::Story::default(),
            rooms: Vec::new(),
            rivals: Vec::new(),
            restocks: 0,
            haunt: None,
            sorcery: crate::rite::Sorcery::default(),
            brew: crate::brew::Brewing::default(),
            origins: Vec::new(),
            past_dead: Vec::new(),
            dark_turns: 0,
            day_turns: 0,
            panic_left: 0,
            frozen: false,
            panics: 0,
            nerve_lost: 0,
            last_entrance: None,
            was_level: usize::MAX,
            fear_was: crate::dread::Fear::Steady,
            travel: None,
            marks: Vec::new(),
            chalk_used: 0,
            chalk_text: String::new(),
            no_wandering: false,
            task: None,
            pace: Pace::Usual,
            resting: false,
            toiling: false,
            mounds: Vec::new(),
            haul_steps: 0,
            traps: Vec::new(),
            clouds: Vec::new(),
            in_pit: None,
            asleep_until: 0,
            belt: ContainerId(0),
            belt_drawn: None,
            camp: crate::camp::CampState::default(),
            camp_bed: None,
            settlement: Default::default(),
            perks: Default::default(),
            later: Default::default(),
            forgiving: false,
            hints: Default::default(),
            dealings: Default::default(),
            voices: Default::default(),
            loot_shares: Default::default(),
            silver: Default::default(),
            guests: Default::default(),
            goods: Default::default(),
            meetings: Default::default(),
            raids: Default::default(),
            dug: Vec::new(),
            crown: None,
            burial_profiles: Vec::new(),
            cairns: Default::default(),
            magic: Default::default(),
            rituals: Default::default(),
            recovery: Vec::new(),
            expeditions: Default::default(),
            quests: Default::default(),
            elven: Default::default(),
            blade: Default::default(),
            below: Default::default(),
            gate: Default::default(),
            deep_talk: Default::default(),
            country: Default::default(),
            wild: Default::default(),
            setting: Default::default(),
            wildlife: Default::default(),
            wayside: Default::default(),
            village: Default::default(),
            melee: Default::default(),
            landmarks: Default::default(),
            jobs: Default::default(),
            training: Default::default(),
            remains: Default::default(),
            delves: Default::default(),
            odrun: Default::default(),
            bush: Default::default(),
            kennel: Default::default(),
            yard: Default::default(),
            stable: Default::default(),
            engines: Default::default(),
            pales: Default::default(),
            wanderers: Default::default(),
            looks: Default::default(),
            potions: crate::potions::Potions::default(),
            crews: Default::default(),
        }
    }

    /// The test scene the original set up on start: a grass field, four
    /// barrows, a chest with a sword and chainmail, some loot on the ground,
    /// and a player carrying a sword and a bag.
    pub fn new_demo(seed: u64) -> Self {
        let mut w = Self::demo_map(seed);
        w.spawn_item(ItemKind::Sword, ItemLocation::Equipped(EquipSlot::MainHand));
        w.spawn_item(ItemKind::Bag, ItemLocation::Equipped(EquipSlot::Bag));
        // Light for the dark below: two torches and a filled lamp with a
        // spare flask of oil.
        let pack = w.player_bag().expect("the bag was just equipped");
        for kind in [
            ItemKind::Torch,
            ItemKind::Torch,
            ItemKind::OilLamp,
            ItemKind::OilFlask,
        ] {
            w.spawn_item(kind, ItemLocation::Container(pack));
        }
        w.refresh_sight();
        w
    }

    /// A new looter on a generated field: about a hundred mounds, each
    /// with its crypt, and the trail to camp at the southern edge.
    pub fn new_game(
        seed: u64,
        name: &str,
        character: Character,
        background: Option<Background>,
    ) -> Self {
        Self::new_game_watched(seed, name, character, background, &mut |_| {})
    }

    /// As [`World::new_game`], telling `watch` what stage the field is
    /// at, for a front end that makes it on another thread and has the
    /// looter wait on the trail meanwhile.
    pub fn new_game_watched(
        seed: u64,
        name: &str,
        character: Character,
        background: Option<Background>,
        watch: &mut dyn FnMut(&'static str),
    ) -> Self {
        let params = crate::field::FieldParams::default();
        Self::new_game_in(seed, name, character, background, &params, watch)
    }

    /// As [`World::new_game_watched`], on a field of the caller's
    /// choosing: the far rings hold what the near one does not.
    pub fn new_game_in(
        seed: u64,
        name: &str,
        character: Character,
        background: Option<Background>,
        params: &crate::field::FieldParams,
        watch: &mut dyn FnMut(&'static str),
    ) -> Self {
        let mut w = crate::field::generate_watched(seed, params, watch);
        w.outfit(name, character, background);
        w.refresh_sight();
        w
    }

    /// The small fixed field the first builds were made on: four barrows
    /// a short walk apart, with one of everything in them. Tests and the
    /// scripted runs use it, because every step on it is known.
    pub fn new_practice(
        seed: u64,
        name: &str,
        character: Character,
        background: Option<Background>,
    ) -> Self {
        let mut w = Self::demo_map(seed);
        w.outfit(name, character, background);
        // The trail to camp begins a few paces from where the looter stands.
        w.build_camp(GridPos::new(0, 3, 4));

        // The side room of the first barrow has not been opened in an age.
        if let Some(door) = w
            .structures
            .iter_mut()
            .find(|s| s.kind == StructureKind::Door)
        {
            door.stuck = Stuck::Unknown;
        }
        w.refresh_sight();
        w
    }

    /// Makes the looter who they are and hands them their kit.
    pub(crate) fn outfit(
        &mut self,
        name: &str,
        character: Character,
        background: Option<Background>,
    ) {
        let w = self;
        w.player_mut().name = name.to_string();
        w.player_mut().set_character(character);
        w.background = background;

        // The pack first, so there is somewhere to put things; then the
        // background's gear, which takes a slot before common gear does.
        w.looks.own = crate::look::Look::of(background);
        for (kind, place) in crate::background::whole_kit(background) {
            let location = match place {
                KitPlace::Worn(slot) => ItemLocation::Equipped(slot),
                KitPlace::Pack => match w.player_bag() {
                    Some(bag) => ItemLocation::Container(bag),
                    None => ItemLocation::Ground(w.player().pos),
                },
            };
            // The metal that a new looter wears has seen better days.
            let quality = if kind.is_metal_armour() {
                Quality {
                    condition: crate::entity::Condition::Damaged,
                    ..Quality::PLAIN
                }
            } else {
                Quality::PLAIN
            };
            w.spawn_item_with(kind, location, quality);
        }
        w.dye_the_kit();

        // A new looter has made no bargains yet, but for the sorcerer,
        // who made one before they came: a mark, and the rite it bought.
        w.sorcery = crate::rite::Sorcery::default();
        w.brew = crate::brew::Brewing::default();
        w.start_school(background);
        w.rituals.reset_looter();
        if background == Some(Background::Sorcerer) {
            w.sorcery.marks = 1;
            w.teach(crate::rite::RiteId::BloodMend);
            // The scroll in their pack is one they have still to learn.
            let scrolls: Vec<ItemId> = w
                .carried_items()
                .into_iter()
                .filter(|i| w.item(*i).rite == Some(crate::rite::RiteId::BloodMend))
                .collect();
            for scroll in scrolls {
                w.items[scroll.0 as usize].rite = Some(crate::rite::RiteId::CorpseLight);
            }
        }
    }

    /// The test field the original set up: grass, four barrows, a chest
    /// with a sword and chainmail, loose loot, and two rats.
    fn demo_map(seed: u64) -> Self {
        let mut w = Self::empty(seed);
        gen::fill_grass(&mut w);

        w.spawn_item(ItemKind::Sword, ItemLocation::Ground(GridPos::new(0, 5, 5)));
        for _ in 0..3 {
            w.spawn_item(ItemKind::Sword, ItemLocation::Ground(GridPos::new(0, 6, 6)));
        }
        w.spawn_item(ItemKind::Torch, ItemLocation::Ground(GridPos::new(0, 6, 6)));

        let chest = w.spawn_structure(StructureKind::Chest, GridPos::new(0, 4, 4));
        let chest_storage = w.structure(chest).container.expect("chests have storage");
        w.spawn_item(ItemKind::Sword, ItemLocation::Container(chest_storage));
        w.spawn_item(
            ItemKind::ChainmailCoat,
            ItemLocation::Container(chest_storage),
        );

        // A looter's kit lying about, from the design sheet's tools.
        for (kind, x) in [
            (ItemKind::Pickaxe, 7),
            (ItemKind::Shovel, 8),
            (ItemKind::LeatherCap, 9),
        ] {
            w.spawn_item(kind, ItemLocation::Ground(GridPos::new(0, x, 4)));
        }

        gen::make_barrow(&mut w, 8, 8, 6, 6);
        gen::make_barrow(&mut w, 7, 20, 10, 10);
        gen::make_barrow(&mut w, 10, 40, 6, 12);
        gen::make_barrow(&mut w, 40, 40, 14, 8);

        // Mounds as looters find them: one sealed, one buried, one whose
        // stair has fallen in, and one that others reached first. Three
        // of them keep a vault shut behind bricks, rubble or a grate.
        use gen::{MoundState, VaultSeal};
        gen::make_barrow_as(
            &mut w,
            22,
            6,
            8,
            7,
            MoundState::Sealed,
            Some(VaultSeal::Bricked),
        );
        gen::make_barrow_as(
            &mut w,
            24,
            22,
            8,
            8,
            MoundState::Buried,
            Some(VaultSeal::Rubble),
        );
        gen::make_barrow_as(
            &mut w,
            60,
            8,
            8,
            8,
            MoundState::Collapsed,
            Some(VaultSeal::Portcullis),
        );
        gen::make_barrow_as(&mut w, 62, 26, 8, 7, MoundState::Plundered, None);

        w.furnish_demo();

        // What lives here, and what does not but moves anyway. Rats in
        // the grass and in two of the halls; a bone-walker shut in the
        // side room of the first barrow; a shambler in the side room of
        // the second; three bone-walkers standing watch in the largest.
        w.spawn_actor(ActorKind::RatPack, GridPos::new(0, 12, 6));
        w.spawn_actor(ActorKind::RatPack, GridPos::new(1, 10, 11));
        w.spawn_actor(ActorKind::RatPack, GridPos::new(1, 13, 48));
        let doors: Vec<GridPos> = w
            .structures
            .iter()
            .filter(|s| s.kind == StructureKind::Door)
            .map(|s| s.pos)
            .collect();
        for (door, kind) in doors
            .iter()
            .zip([ActorKind::BoneWalker, ActorKind::Shambler])
        {
            // Side rooms lie west of their door.
            if let Some(pos) = (1..=4)
                .map(|d| door.offset(-d, 0))
                .find(|p| w.is_passable(*p) && w.cell_is_bare(*p))
            {
                w.spawn_actor(kind, pos);
            }
        }
        // In the largest barrow one walks a round of the hall, one stands
        // guard over the sarcophagus, and one lies where it was laid.
        let at = |x, y| GridPos::new(1, x, y);
        if let Some(id) = w.spawn_actor(ActorKind::BoneWalker, at(44, 42)) {
            let actor = &mut w.actors[id.0 as usize];
            actor.mind = Mind::new(State::Patrolling, actor.pos);
            actor.mind.route = vec![at(43, 42), at(51, 42), at(51, 45), at(43, 45)];
            actor.revealed = true;
        }
        if let Some(id) = w.spawn_actor(ActorKind::BoneWalker, at(47, 43)) {
            let actor = &mut w.actors[id.0 as usize];
            actor.mind = Mind::new(State::Guarding, actor.pos);
            actor.revealed = true;
        }
        w.spawn_actor(ActorKind::BoneWalker, at(50, 43));
        w
    }

    /// Grave furniture for the first two barrows, so that every way of
    /// getting at goods is a short walk from the start: a statue
    /// wearing a necklace and an urn in the first, a coffin, a niche,
    /// an offering table, an altar and a dead looter in the second.
    fn furnish_demo(&mut self) {
        use crate::entity::Make;
        use crate::loot::{Burial, Find, Rank, TombState};
        let at = |x, y| GridPos::new(1, x, y);
        let made = |kind: ItemKind, make: Make| Find {
            make: Some(make),
            ..Find::plain(kind)
        };
        let place = |w: &mut World, kind: StructureKind, pos: GridPos| {
            (w.is_passable(pos) && w.cell_is_bare(pos)).then(|| w.spawn_structure(kind, pos))
        };
        let damp = |rank| Burial::new(rank, 1, TombState::Damp);
        if let Some(statue) = place(self, StructureKind::Statue, at(9, 12)) {
            self.stock(statue, vec![made(ItemKind::Necklace, Make::Silver)]);
        }
        if let Some(urn) = place(self, StructureKind::Urn, at(12, 12)) {
            self.bury(urn, damp(Rank::Freeholder));
        }
        if let Some(coffin) = place(self, StructureKind::Coffin, at(14, 27)) {
            self.bury(coffin, damp(Rank::Warrior));
        }
        if let Some(niche) = place(self, StructureKind::Niche, at(15, 23)) {
            self.bury(niche, damp(Rank::Commoner));
        }
        if let Some(niche) = place(self, StructureKind::Niche, at(15, 25)) {
            self.bury(niche, damp(Rank::Freeholder));
            self.structures[niche.0 as usize].hidden = true;
        }
        if let Some(table) = place(self, StructureKind::OfferingTable, at(12, 22)) {
            self.stock(
                table,
                vec![
                    made(ItemKind::Bowl, Make::Copper),
                    made(ItemKind::Goblet, Make::Bronze),
                ],
            );
        }
        if let Some(altar) = place(self, StructureKind::Altar, at(9, 22)) {
            self.stock(altar, vec![made(ItemKind::Chalice, Make::Silver)]);
        }
        if let Some(body) = place(self, StructureKind::DeadLooter, at(9, 27)) {
            let mut kit = vec![
                Find::plain(ItemKind::Rope),
                Find::plain(ItemKind::Torch),
                Find::plain(ItemKind::OilFlask),
                Find::plain(ItemKind::Spikes),
            ];
            kit.extend(crate::loot::coins(14));
            self.stock(body, kit);
            // What they came for, and the key they had found for it.
            if let Some(chest) = place(self, StructureKind::Chest, at(14, 22)) {
                self.structures[chest.0 as usize].locked = true;
                let burial = Burial::new(Rank::Freeholder, 1, TombState::Damp);
                for _ in 0..3 {
                    let budget = self.rng.range(20, 120);
                    let kind = crate::loot::Good::roll(&mut self.rng);
                    let finds = crate::loot::good(&mut self.rng, kind, budget, burial);
                    self.stock(chest, finds);
                }
                let storage = self.structure(body).container;
                let key = storage
                    .and_then(|c| self.spawn_item(ItemKind::Key, ItemLocation::Container(c)));
                if let Some(key) = key {
                    self.items[key.0 as usize].opens = Some(chest);
                }
            }
        }
        // And what killed them, perhaps: darts in the second barrow, a
        // pit on the way into the third.
        use crate::trap::TrapKind;
        for (kind, pos) in [(TrapKind::Darts, at(10, 24)), (TrapKind::Pit, at(12, 48))] {
            if self.is_passable(pos) && self.cell_is_bare(pos) {
                self.add_trap(kind, pos, 1);
            }
        }
    }

    /// True if nothing stands on a cell: no structure and no actor.
    fn cell_is_bare(&self, pos: GridPos) -> bool {
        self.actor_at(pos).is_none()
            && self.levels[pos.level]
                .cell(pos.x, pos.y)
                .is_some_and(|c| c.structures.is_empty())
    }

    /// A world from rows of text, for tests: one underground level with
    /// `#` wall, `.` floor, `+` a shut door, `C` a chest, `S` a
    /// sarcophagus, `U` an urn, `K` a coffin, `N` a niche, `T` a statue,
    /// `@` the looter, `b` a bone-walker, `s` a shambler
    /// and `r` a rat pack. Nothing wanders in.
    pub(crate) fn from_rows(rows: &[&str], background: Background, seed: u64) -> Self {
        use crate::tile::{Tile, WallPiece};
        let mut w = Self::empty(seed);
        w.no_wandering = true;
        let mut start = GridPos::new(1, 1, 1);
        let mut actors = Vec::new();
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                let (x, y) = (x as i32, y as i32);
                let pos = GridPos::new(1, x, y);
                let tile = match c {
                    '#' => Tile::Wall(WallPiece::Horizontal(0)),
                    ' ' => Tile::Void,
                    '+' => Tile::Doorway,
                    _ => Tile::StoneFloor { variant: 0 },
                };
                w.levels[1].set_tile(x, y, tile);
                match c {
                    '+' => {
                        w.spawn_structure(StructureKind::Door, pos);
                    }
                    'C' => {
                        w.spawn_structure(StructureKind::Chest, pos);
                    }
                    'S' => {
                        w.spawn_structure(StructureKind::Sarcophagus, pos);
                    }
                    'U' => {
                        w.spawn_structure(StructureKind::Urn, pos);
                    }
                    'K' => {
                        w.spawn_structure(StructureKind::Coffin, pos);
                    }
                    'N' => {
                        w.spawn_structure(StructureKind::Niche, pos);
                    }
                    'T' => {
                        w.spawn_structure(StructureKind::Statue, pos);
                    }
                    '@' => start = pos,
                    'b' => actors.push((ActorKind::BoneWalker, pos)),
                    's' => actors.push((ActorKind::Shambler, pos)),
                    'r' => actors.push((ActorKind::RatPack, pos)),
                    _ => {}
                }
            }
        }
        w.player_mut().pos = start;
        w.outfit("Tester", background.character(), Some(background));
        for (kind, pos) in actors {
            w.spawn_actor(kind, pos);
        }
        w.refresh_sight();
        w
    }

    /// The first living creature of a kind, for tests.
    #[cfg(test)]
    pub(crate) fn find(&self, kind: ActorKind) -> ActorId {
        self.actors()
            .find(|(_, a)| a.alive && a.kind == kind)
            .map(|(id, _)| id)
            .expect("the map has one")
    }

    // ---- lookups -------------------------------------------------------

    pub fn structure(&self, id: StructureId) -> &Structure {
        &self.structures[id.0 as usize]
    }

    /// Every structure with its id.
    pub fn structures(&self) -> impl Iterator<Item = (StructureId, &Structure)> {
        self.structures
            .iter()
            .enumerate()
            .map(|(i, s)| (StructureId(i as u32), s))
    }

    pub fn item(&self, id: ItemId) -> &Item {
        &self.items[id.0 as usize]
    }

    pub fn container(&self, id: ContainerId) -> &Container {
        &self.containers[id.0 as usize]
    }

    /// The looter the player controls.
    pub fn player(&self) -> &Actor {
        &self.actors[ActorId::PLAYER.0 as usize]
    }

    pub fn player_mut(&mut self) -> &mut Actor {
        &mut self.actors[ActorId::PLAYER.0 as usize]
    }

    pub fn actor(&self, id: ActorId) -> &Actor {
        &self.actors[id.0 as usize]
    }

    /// One actor to change by hand, as tests and measures set a scene.
    pub fn actor_mut(&mut self, id: ActorId) -> &mut Actor {
        &mut self.actors[id.0 as usize]
    }

    /// Every actor with its id, the player first.
    pub fn actors(&self) -> impl Iterator<Item = (ActorId, &Actor)> {
        self.actors
            .iter()
            .enumerate()
            .map(|(i, a)| (ActorId(i as u32), a))
    }

    /// The living actor standing on a cell, if any.
    pub fn actor_at(&self, pos: GridPos) -> Option<ActorId> {
        self.actors()
            .find(|(_, a)| a.alive && a.pos == pos)
            .map(|(id, _)| id)
    }

    /// Clock time in ticks.
    pub fn time(&self) -> u64 {
        self.time
    }

    /// Whole turns passed since the start.
    pub fn turn(&self) -> u64 {
        crate::schedule::turn_number(self.time)
    }

    pub fn current_level(&self) -> &Level {
        &self.levels[self.player().pos.level]
    }

    /// The two cells at the belt: small things, drawn without digging
    /// in the pack.
    pub fn belt(&self) -> ContainerId {
        self.belt
    }

    /// What hangs at the belt, left cell first.
    pub fn belt_items(&self) -> Vec<ItemId> {
        let mut items = self.container(self.belt).items();
        items.sort_by_key(|(_, x, y)| (*y, *x));
        items.into_iter().map(|(i, _, _)| i).collect()
    }

    /// What hangs in one cell of the belt, counted from the left.
    pub fn belt_slot(&self, n: usize) -> Option<ItemId> {
        self.container(self.belt)
            .items()
            .into_iter()
            .find(|(_, x, _)| *x as usize == n)
            .map(|(i, _, _)| i)
    }

    /// What a belt key does with the thing at that place on the belt:
    /// use it if it has a use, else draw it into the main hand.
    pub fn belt_action(&self, n: usize) -> Option<crate::action::Action> {
        use crate::action::{Action, ItemDest};
        let item = self.belt_slot(n)?;
        if self.can_use(item) {
            return Some(Action::UseItem(item));
        }
        // An empty hand it fits first, else the first hand it fits.
        let hands: Vec<EquipSlot> = self
            .item(item)
            .kind
            .equip_slots()
            .iter()
            .copied()
            .filter(|s| matches!(s, EquipSlot::MainHand | EquipSlot::OffHand))
            .collect();
        hands
            .iter()
            .find(|s| self.player().equipment[s.index()].is_none())
            .or(hands.first())
            .map(|s| Action::MoveItem(item, ItemDest::Equip(*s)))
    }

    /// For the test scripts: a knife and a healing draught hung at the
    /// belt, where they fit.
    pub fn qa_fill_belt(&mut self) {
        for kind in [ItemKind::Knife, ItemKind::HealingDraught] {
            let _ = self.spawn_item(kind, ItemLocation::Container(self.belt));
        }
    }

    /// The cells an item takes up as it lies: its kind's, or those
    /// turned on their side.
    pub fn item_size(&self, id: ItemId) -> (u32, u32) {
        let item = self.item(id);
        let (w, h) = item.kind.grid_size();
        if item.rotated {
            (h, w)
        } else {
            (w, h)
        }
    }

    /// Storage of the bag the player has equipped, if any.
    pub fn player_bag(&self) -> Option<ContainerId> {
        let bag = self.player().equipment[EquipSlot::Bag.index()]?;
        self.item(bag).container
    }

    // ---- spawning ------------------------------------------------------

    pub(crate) fn new_container(&mut self, size: Option<(u32, u32)>) -> Option<ContainerId> {
        let (w, h) = size?;
        self.containers.push(Container::new(w, h));
        Some(ContainerId(self.containers.len() as u32 - 1))
    }

    /// Puts a creature on the map, ready to act from now on. Returns
    /// `None` if the cell is solid or taken.
    pub fn spawn_actor(&mut self, kind: ActorKind, pos: GridPos) -> Option<ActorId> {
        if !self.is_passable(pos) || self.actor_at(pos).is_some() {
            return None;
        }
        self.actors.push(Actor::new(kind, pos, self.time));
        Some(ActorId(self.actors.len() as u32 - 1))
    }

    pub fn spawn_structure(&mut self, kind: StructureKind, pos: GridPos) -> StructureId {
        let container = self.new_container(kind.container_size());
        self.place_structure(kind, pos, container)
    }

    pub(crate) fn place_structure(
        &mut self,
        kind: StructureKind,
        pos: GridPos,
        container: Option<ContainerId>,
    ) -> StructureId {
        if crate::furniture::is_furniture(kind) {
            self.squeeze.forget();
        }
        let id = StructureId(self.structures.len() as u32);
        self.structures.push(Structure {
            kind,
            state: OpenState::Closed,
            damage: 0,
            pos,
            container,
            stuck: Stuck::No,
            broken: false,
            work_done: 0,
            work_total: 0,
            base_turns: 0,
            rope: None,
            hidden: false,
            gone: false,
            burial: None,
            cache: None,
            locked: false,
            spiked: false,
        });
        if let Some(cell) = self.levels[pos.level].cell_mut(pos.x, pos.y) {
            cell.structures.push(id);
        }
        id
    }

    /// Creates an item at the given place, of plain iron in average
    /// condition where that applies. Returns `None` if it does not fit
    /// there (full container, taken slot, off the map).
    pub fn spawn_item(&mut self, kind: ItemKind, location: ItemLocation) -> Option<ItemId> {
        self.spawn_item_with(kind, location, Quality::PLAIN)
    }

    /// Like [`World::spawn_item`] with a chosen metal and condition, which
    /// is ignored for kinds that have none.
    pub fn spawn_item_with(
        &mut self,
        kind: ItemKind,
        location: ItemLocation,
        quality: Quality,
    ) -> Option<ItemId> {
        let id = ItemId(self.items.len() as u32);
        match location {
            ItemLocation::Ground(pos) => self.levels[pos.level]
                .cell_mut(pos.x, pos.y)?
                .items
                .push(id),
            ItemLocation::Container(c) => {
                let (w, h) = kind.grid_size();
                self.containers[c.0 as usize].place_first_fit(id, w, h)?;
            }
            ItemLocation::Equipped(slot) => {
                if !kind.equip_slots().contains(&slot)
                    || self.player().equipment[slot.index()].is_some()
                {
                    return None;
                }
                self.player_mut().equipment[slot.index()] = Some(id);
            }
            ItemLocation::Gone => return None,
        }
        let container = self.new_container(kind.container_size());
        let quality = kind.has_quality().then(|| kind.cast(quality));
        // A scroll has one rite on it, settled by which scroll it is and
        // how deep a place it lies in.
        let rite = (kind == ItemKind::Scroll).then(|| {
            let lies = match location {
                ItemLocation::Ground(pos) => Some(pos),
                ItemLocation::Container(c) => self.storage_pos(c),
                _ => None,
            };
            let tier = lies.map_or(1, |pos| self.tier_at(pos));
            crate::rite::RiteId::of_scroll_in(id.0, tier)
        });
        let mut blank = Item::blank(kind);
        if kind == ItemKind::SpellScroll {
            let at = match location {
                ItemLocation::Ground(pos) => Some(pos),
                ItemLocation::Container(c) => self.storage_pos(c),
                _ => None,
            };
            blank.fuel =
                crate::spells::Spell::on_scroll(id, at.map_or(1, |p| self.tier_at(p))) as u32;
        }
        if let Some(dye) = self.cloth_colour(id, kind) {
            blank.fuel = dye as u32;
        }
        self.items.push(Item {
            location,
            container,
            quality,
            rite,
            ..blank
        });
        if kind.is_vessel() {
            let at = match location {
                ItemLocation::Ground(pos) => Some(pos),
                ItemLocation::Container(c) => self.storage_pos(c),
                _ => None,
            };
            self.fill_vessel(id, at.map_or(1, |p| self.tier_at(p)));
        }
        Some(id)
    }

    /// Where the structure that owns a storage stands.
    pub fn storage_pos(&self, id: ContainerId) -> Option<GridPos> {
        self.structures
            .iter()
            .find(|s| s.container == Some(id))
            .map(|s| s.pos)
            .or_else(|| self.pack_pos(id))
    }

    pub(crate) fn is_wall_cache(&self, id: StructureId) -> bool {
        let st = self.structure(id);
        let p = st.pos;
        matches!(st.kind, StructureKind::Flagstone | StructureKind::Niche)
            && matches!(self.levels[p.level].tile(p.x, p.y), crate::Tile::Wall(_))
    }

    /// Loose wall stones use the same storage as floor flagstones.
    /// The wall stays solid when the stone is removed.
    pub fn is_wall_stone(&self, id: StructureId) -> bool {
        self.structure(id).kind == StructureKind::Flagstone && self.is_wall_cache(id)
    }

    /// The name for the Use list, context menu and storage window.
    pub fn structure_name(&self, id: StructureId) -> &'static str {
        let st = self.structure(id);
        if st.hidden && self.is_wall_cache(id) {
            &crate::text::text().secrets.wall
        } else if self.is_wall_stone(id) {
            let words = &crate::text::text().secrets;
            match st.state {
                OpenState::Closed => &words.stone,
                OpenState::Open => &words.hollow,
            }
        } else if let Some((name, _)) = self.raised_look(id) {
            name
        } else {
            st.kind.name()
        }
    }

    /// What rummaging does to a discovered wall stone.
    pub fn masonry_command(&self, id: StructureId) -> Option<&'static str> {
        let st = self.structure(id);
        if st.hidden || st.gone || !self.is_wall_stone(id) {
            return None;
        }
        let words = &crate::text::text().secrets;
        Some(match st.state {
            OpenState::Closed => &words.remove,
            OpenState::Open => &words.look,
        })
    }

    /// Name of the structure a storage belongs to, for window titles.
    pub fn storage_name(&self, id: ContainerId) -> &'static str {
        if id == self.belt {
            return "belt";
        }
        if self.bags_of(id).is_some() {
            return &crate::beasts::words().bags;
        }
        if self.pack_pos(id).is_some() {
            return "hired hand's pack";
        }
        self.structures()
            .find(|(_, s)| s.container == Some(id))
            .map(|(s, _)| self.structure_name(s))
            .or_else(|| {
                self.items
                    .iter()
                    .find(|i| i.container == Some(id))
                    .map(|i| i.kind.name())
            })
            .unwrap_or("container")
    }

    // ---- movement ------------------------------------------------------

    pub fn is_passable(&self, pos: GridPos) -> bool {
        if self.force_wall(pos) || self.past_the_edge(pos) {
            return false;
        }
        let Some(cell) = self
            .levels
            .get(pos.level)
            .and_then(|l| l.cell(pos.x, pos.y))
        else {
            return false;
        };
        cell.tile.is_walkable()
            && self.camp_tile(pos) != Some('x')
            && !self.rig_on(pos)
            && !cell.structures.iter().any(|s| {
                let st = self.structure(*s);
                st.blocks_movement()
                    && !(crate::furniture::is_furniture(st.kind) && self.squeezed(pos))
            })
    }

    /// Walks the player one step and lets the world react. A convenience
    /// over [`World::perform`] for callers that only care where they ended up.
    pub fn try_move(&mut self, dir: Dir8) -> MoveOutcome {
        let events = self.perform(Action::Move(dir));
        if events
            .iter()
            .any(|e| matches!(e, Event::LevelChanged { .. }))
        {
            MoveOutcome::ChangedLevel
        } else if events
            .iter()
            .any(|e| matches!(e, Event::ActorMoved { actor, .. } if *actor == ActorId::PLAYER))
        {
            MoveOutcome::Moved
        } else {
            MoveOutcome::Blocked
        }
    }

    // ---- interactions --------------------------------------------------

    /// What the player can do with the things on a cell, in menu order.
    /// Hands-on actions are only offered when standing next to it.
    pub fn interactions_at(&self, pos: GridPos) -> Vec<(InteractionTarget, Interaction)> {
        let mut out = Vec::new();
        let Some(cell) = self
            .levels
            .get(pos.level)
            .and_then(|l| l.cell(pos.x, pos.y))
        else {
            return out;
        };
        // What cannot be seen in the dark can still be answered.
        if self.player().pos == pos && self.within_deep(crate::talk::Who::Wyrm) {
            if let Some(wyrm) = self.the_wyrm().filter(|_| !self.at_the_slab()) {
                out.push((InteractionTarget::Actor(wyrm), Interaction::Talk));
            }
        }
        // Nothing can be done with what cannot be seen.
        if !self.is_visible(pos)
            || self.covered(pos)
            || (self.player().pos.is_adjacent(pos) && !self.camp_edge(self.player().pos, pos))
        {
            return out;
        }
        let near = self.player().pos.is_adjacent(pos);

        if self.villager_at(pos).is_some() {
            out.push((InteractionTarget::Walker(pos), Interaction::Talk));
        }
        if near
            && (self.walker_at(pos).is_some()
                || self.fighter_position() == Some(pos)
                || self.vergevil_position() == Some(pos)
                || self.lighter_position() == Some(pos)
                || self.chamberlain_position() == Some(pos)
                || self.odrun_position() == Some(pos)
                || self.riders_in_camp().contains(&pos)
                || self.pavilion_guard_at(pos).is_some()
                || self.radnar_at_alehouse() == Some(pos)
                || self.camp_hails(pos))
        {
            out.push((InteractionTarget::Walker(pos), Interaction::Talk));
        }
        if near && self.forewoman() == Some(pos) {
            out.extend(crate::palisade::offers(
                self,
                InteractionTarget::Walker(pos),
                pos,
            ));
        }

        if near && cell.items.len() > 1 {
            out.push((InteractionTarget::ItemsAt(pos), Interaction::TakeAll));
        }
        for &s in &cell.structures {
            let target = InteractionTarget::Structure(s);
            let st = self.structure(s);
            // What is plastered over is not there until it is found.
            if st.hidden {
                continue;
            }
            if near
                && (self.table_talk(pos)
                    || matches!(
                        st.kind,
                        StructureKind::CampFolk(_) | StructureKind::OldHand(_)
                    )
                    || matches!(st.kind, StructureKind::Dweller(d) if d.talks() && !st.gone)
                    || (matches!(st.kind, StructureKind::Sought(_)) && self.boy_near())
                    || self.home_talks(s).is_some()
                    || self.slab_talks(s))
            {
                out.push((target, Interaction::Talk));
            }
            if near || self.player().pos == pos {
                out.extend(
                    self.below_acts(s)
                        .into_iter()
                        .map(|act| (target, Interaction::Below(act))),
                );
                out.extend(
                    self.landmark_acts(s)
                        .into_iter()
                        .map(|act| (target, Interaction::Landmark(act))),
                );
                out.extend(
                    self.spot_acts(s)
                        .into_iter()
                        .map(|act| (target, Interaction::Spot(act))),
                );
                if matches!(st.kind, StructureKind::Raised(_) | StructureKind::Spot(_)) {
                    out.extend(self.outdoor_acts(pos));
                }
                if self.plant_of(s).is_some() {
                    out.push((target, Interaction::Pick));
                }
                if self.can_search_fallen(s) || self.can_search_sought(s) {
                    out.push((target, Interaction::SearchFallen));
                }
                if self.can_butcher(s) {
                    out.push((target, Interaction::Butcher));
                }
            }
            if near && matches!(st.kind, StructureKind::Prop(crate::camp::Prop::Timber)) {
                out.extend(crate::palisade::offers(self, target, pos));
            }
            if near && st.kind == StructureKind::Signpost && self.camp.level.is_some() {
                out.push((target, Interaction::Travel));
            }
            if near && self.is_home_bed(s) {
                out.push((target, Interaction::SleepHome));
            }
            if near && st.kind.is_surface() && st.container.is_some() {
                out.push((target, Interaction::Rummage));
            }
            if near
                && st.kind == StructureKind::PitGrave
                && st.state == OpenState::Open
                && st.container.is_some()
            {
                out.push((target, Interaction::Rummage));
            }
            if near && self.can_read_stone(s) {
                out.push((target, Interaction::Read));
            }
            if near && self.can_lay_out(s) {
                out.push((target, Interaction::LayOut));
            }
            if near && self.can_copy_name(s) {
                out.push((target, Interaction::CopyName));
            }
            if (near || self.player().pos == pos) && self.slab_lever(s).is_some() {
                out.push((target, Interaction::Pull));
            }
            // What already stands open is looked into before it is shut.
            if near
                && st.kind.is_openable()
                && st.state == OpenState::Open
                && st.container.is_some()
            {
                out.push((target, Interaction::Rummage));
            }
            if self.can_gather(s) {
                out.push((target, Interaction::GatherBones));
            }
            // A stone lid worked off lies on the floor, and a coffin
            // lid comes off in pieces: neither goes back on.
            let lid_gone =
                st.state == OpenState::Open && (st.broken || st.kind == StructureKind::Sarcophagus);
            // Nobody shuts a door they are standing in.
            let in_the_way = st.kind == StructureKind::Door
                && st.pos == self.player().pos
                && st.state == OpenState::Open;
            if near && st.kind.is_openable() && !lid_gone && !in_the_way {
                out.push((
                    target,
                    if st.stuck == Stuck::Known {
                        Interaction::Force
                    } else if st.state == OpenState::Closed {
                        Interaction::Open
                    } else {
                        Interaction::Close
                    },
                ));
            }
            if near && st.kind == StructureKind::Chest && st.state == OpenState::Closed {
                out.push((target, Interaction::Break));
            }
            if near && st.locked {
                out.push((target, Interaction::Unlock));
            }
            if near
                && st.kind == StructureKind::Door
                && st.state == OpenState::Closed
                && (st.spiked || self.best_tool(ItemKind::Spikes).is_some())
            {
                out.push((target, Interaction::Spike));
            }
            if near && self.mold_at(st.pos) && self.carried_light().is_some() {
                out.push((target, Interaction::BurnMold));
            }
            if near && st.kind == StructureKind::Urn {
                out.push((target, Interaction::Lift));
                out.push((target, Interaction::Smash));
            }
            if near {
                out.extend(
                    self.puzzle_acts(s)
                        .into_iter()
                        .map(|act| (target, Interaction::Puzzle(act))),
                );
                out.extend(
                    self.tomb_acts(s)
                        .into_iter()
                        .map(|act| (target, Interaction::Tomb(act))),
                );
                out.extend(
                    self.bed_acts(s)
                        .into_iter()
                        .map(|act| (target, Interaction::Bed(act))),
                );
            }
            if near
                && st.kind == StructureKind::Reliquary
                && st.state == OpenState::Open
                && st.container.is_some()
            {
                out.push((target, Interaction::Rummage));
            }
            if near && st.kind == StructureKind::Phylactery {
                out.push((target, Interaction::Smash));
                if self.may_lift_vessel() {
                    out.push((target, Interaction::Lift));
                }
            }
            if near && st.kind == StructureKind::Brazier && !st.gone {
                if self.may_reforge(s) {
                    out.push((target, Interaction::Reforge));
                }
                out.push((
                    target,
                    if st.state == OpenState::Open {
                        Interaction::Snuff
                    } else {
                        Interaction::Light
                    },
                ));
            }
            if near && st.is_obstacle() {
                out.extend(
                    self.jobs_for(s)
                        .into_iter()
                        .map(|job| (target, Interaction::Work(job))),
                );
            }
            if near && st.kind == StructureKind::Shaft {
                if st.rope.is_some() {
                    out.push((target, Interaction::Climb));
                    out.push((target, Interaction::Untie));
                } else if self.best_tool(ItemKind::Rope).is_some() {
                    out.push((target, Interaction::TieRope));
                }
            }
            if st.kind == StructureKind::ShaftFoot
                && (near || self.player().pos == pos)
                && self.rope_at(s)
            {
                out.push((target, Interaction::Climb));
            }
            if (near || self.player().pos == pos) && self.can_throw_grapnel(s) {
                out.push((target, Interaction::ThrowGrapnel));
            }
            if (near || self.player().pos == pos) && self.can_free_climb(s) {
                out.push((target, Interaction::FreeClimb));
            }
            out.push((target, Interaction::Examine));
        }
        for trap in self.found_traps_at(pos) {
            let target = InteractionTarget::Trap(trap as u32);
            if near && self.traps[trap].is_armed() {
                out.push((target, Interaction::Disarm));
            }
            if near && self.can_reset(trap) {
                out.push((target, Interaction::Reset));
            }
            if near && self.can_salvage(trap) {
                out.push((target, Interaction::Salvage));
            }
            out.push((target, Interaction::Examine));
        }
        if let Some(a) = self.actor_at(pos).filter(|a| *a != ActorId::PLAYER) {
            let target = InteractionTarget::Actor(a);
            if near && (self.can_hail(a) || matches!(self.at_the_end(a), Some(Some(_)))) {
                out.push((target, Interaction::Talk));
            }
            if self.can_speak_name(a) || self.can_speak_wyrm_name(a) {
                out.push((target, Interaction::SpeakName));
            }
            if self.can_parley_dead(a) {
                out.push((target, Interaction::Parley));
            }
            if near && self.actor(a).freed && self.actor(a).alive {
                out.push((target, Interaction::Question));
            }
            let it = self.actor(a);
            if near && it.kind == ActorKind::MaskedDead && it.masked && it.alive {
                out.push((target, Interaction::TakeMask));
            }
            if near && self.actor(a).kind == ActorKind::Princess && self.princess_free() {
                out.push((target, Interaction::Carry));
            }
            if self.actor(a).kind == ActorKind::LichDragon
                && self.within_deep(crate::talk::Who::Wyrm)
            {
                out.push((target, Interaction::Talk));
            }
            for act in self.bargain_acts(a) {
                out.push((target, Interaction::Bargain(act)));
            }
            if self.actor(a).kind.stats().is_some() {
                let bow = self.wielded().1.ranged;
                if !bow && self.in_melee_reach(a) {
                    out.push((target, Interaction::Attack(Blow::Strike)));
                    out.push((target, Interaction::Attack(Blow::Heavy)));
                    for location in self.parts_to_aim_at(a) {
                        out.push((target, Interaction::Attack(Blow::Aimed(location))));
                    }
                }
                if self.can_shoot(a) || (self.could_load() && self.can_aim_at(a)) {
                    out.push((target, Interaction::Attack(Blow::Shot)));
                }
                for m in self.moves_against(a) {
                    out.push((target, Interaction::Attack(Blow::Move(m))));
                }
                if near {
                    out.push((target, Interaction::Shove));
                }
            }
            out.push((target, Interaction::Examine));
        }
        if pos == self.player().pos && self.carrying_princess() {
            if let Some(her) = self.the_princess() {
                out.push((InteractionTarget::Actor(her), Interaction::SetDown));
            }
        }
        // Topmost item first.
        for &i in cell.items.iter().rev() {
            let target = InteractionTarget::Item(i);
            if near {
                out.push((target, Interaction::Take));
                out.extend(self.light_interaction(i).map(|a| (target, a)));
            }
            out.push((target, Interaction::Examine));
        }
        if !matches!(self.actor_at(pos), Some(a) if a != ActorId::PLAYER) {
            out.extend(
                self.outdoor_acts(pos)
                    .into_iter()
                    .filter(|(t, _)| matches!(t, InteractionTarget::Ground(_))),
            );
        }
        out
    }

    /// What a plain left click does: open/close the structure if it is in
    /// reach, otherwise look at it.
    pub fn default_interaction(&self, pos: GridPos) -> Option<(InteractionTarget, Interaction)> {
        let available = self.interactions_at(pos);
        if let Some(&talk) = available.iter().find(|(_, a)| *a == Interaction::Talk) {
            return Some(talk);
        }
        let cell = self.levels.get(pos.level)?.cell(pos.x, pos.y)?;
        let top = *cell
            .structures
            .iter()
            .rev()
            .find(|s| !self.structure(**s).hidden)?;
        available
            .into_iter()
            .find(|(t, _)| *t == InteractionTarget::Structure(top))
    }

    /// Shorthand for `perform(Action::Interact(..))`.
    pub fn interact(&mut self, target: InteractionTarget, action: Interaction) -> Vec<Event> {
        self.perform(Action::Interact(target, action))
    }

    /// Opens or closes a structure. The flag says whether it happened.
    pub(crate) fn set_open(&mut self, id: StructureId, action: Interaction) -> (Vec<Event>, bool) {
        let player = self.player().pos;
        let st = &mut self.structures[id.0 as usize];
        if !st.kind.is_openable() || !player.is_adjacent(st.pos) {
            return (vec![Event::Message("You can't reach that.".into())], false);
        }
        if action == Interaction::Close && st.pos == player {
            return (
                vec![Event::Message("You are standing in the way.".into())],
                false,
            );
        }
        let name = st.kind.name();
        if action == Interaction::Close && st.broken {
            return (
                vec![Event::Message(format!(
                    "The {name} is in pieces. It will not shut again."
                ))],
                false,
            );
        }
        if action == Interaction::Open && st.spiked {
            return (
                vec![Event::Message(
                    "The door is spiked shut. Knock the spike out first.".into(),
                )],
                false,
            );
        }
        if action == Interaction::Open && st.locked {
            return (
                vec![Event::Message(format!(
                    "The {name} is locked. It wants its key, a set of picks, or breaking."
                ))],
                true,
            );
        }
        if action == Interaction::Open && st.stuck != Stuck::No {
            // Trying it is how the looter finds out.
            st.stuck = Stuck::Known;
            return (
                vec![Event::Message(format!(
                    "The {name} is stuck fast. It will have to be forced."
                ))],
                true,
            );
        }
        if action == Interaction::Open {
            st.state = OpenState::Open;
            let mut events = vec![Event::Message(format!("You open the {name}."))];
            events.extend(st.container.map(Event::ContainerOpened));
            (events, true)
        } else {
            st.state = OpenState::Closed;
            let mut events = vec![Event::Message(format!("You close the {name}."))];
            events.extend(st.container.map(Event::ContainerClosed));
            (events, true)
        }
    }

    /// Picks an item off the ground into the bag. The flag says whether
    /// it happened.
    pub(crate) fn take(&mut self, id: ItemId) -> (Event, bool) {
        let name = self.item(id).display_name();
        let fail = |text: String| (Event::Message(text), false);
        let ItemLocation::Ground(pos) = self.item(id).location else {
            return fail("That is not lying on the ground.".into());
        };
        if !self.player().pos.is_adjacent(pos)
            || !self.camp_edge(self.player().pos, pos)
            || self.covered(pos)
        {
            return fail("You can't reach that.".into());
        }
        if self.item(id).kind == ItemKind::BurialCup {
            return fail(crate::elven::line("full").into());
        }
        let storages = self.carried_storages();
        if storages.is_empty() {
            return fail("You have nothing to put it in.".into());
        }
        if storages
            .into_iter()
            .any(|c| self.move_to_container(id, c, None))
        {
            // Some pieces of note have the article in their name.
            let name = name.strip_prefix("the ").unwrap_or(&name);
            (Event::Message(format!("You take the {name}.")), true)
        } else {
            fail(format!("The {name} does not fit in what you carry."))
        }
    }

    // ---- moving items around (drag and drop) ---------------------------

    pub(crate) fn detach(&mut self, id: ItemId) {
        match self.item(id).location {
            ItemLocation::Ground(pos) => {
                if let Some(cell) = self.levels[pos.level].cell_mut(pos.x, pos.y) {
                    cell.items.retain(|i| *i != id);
                }
            }
            ItemLocation::Container(c) => {
                self.containers[c.0 as usize].remove(id);
            }
            ItemLocation::Equipped(slot) => self.player_mut().equipment[slot.index()] = None,
            ItemLocation::Gone => {}
        }
    }

    /// Puts the item back where `location` says, after a `detach`.
    pub(crate) fn reattach(&mut self, id: ItemId, location: ItemLocation, at: Option<(u32, u32)>) {
        let (w, h) = self.item_size(id);
        match location {
            ItemLocation::Ground(pos) => {
                if let Some(cell) = self.levels[pos.level].cell_mut(pos.x, pos.y) {
                    cell.items.push(id);
                }
            }
            ItemLocation::Container(c) => {
                let cont = &mut self.containers[c.0 as usize];
                let placed = at.is_some_and(|(x, y)| cont.place_at(id, x, y, w, h));
                if !placed {
                    cont.place_first_fit(id, w, h);
                }
            }
            ItemLocation::Equipped(slot) => self.player_mut().equipment[slot.index()] = Some(id),
            ItemLocation::Gone => {}
        }
        self.items[id.0 as usize].location = location;
    }

    /// True if `container` is the item's own storage or nested inside it.
    pub(crate) fn is_inside_own_storage(&self, id: ItemId, container: ContainerId) -> bool {
        let Some(own) = self.item(id).container else {
            return false;
        };
        if own == container {
            return true;
        }
        self.container(own)
            .items()
            .iter()
            .any(|(inner, _, _)| self.is_inside_own_storage(*inner, container))
    }

    pub(crate) fn storage_accepts(&self, id: ItemId, dest: ContainerId) -> bool {
        !self.is_inside_own_storage(id, dest)
            && (dest != self.belt || self.item(id).kind.grid_size() == (1, 1))
    }

    /// Preview a drop without touching a stack, advancing time or rolling
    /// a hand's reply. A partial pour counts as a successful move.
    pub fn can_place_at(&self, id: ItemId, dest: ContainerId, x: u32, y: u32) -> bool {
        if !self.storage_accepts(id, dest)
            || !self.item_in_reach(id)
            || !self.storage_in_reach(dest)
            || self.exceeds_pack_limit(dest, id)
        {
            return false;
        }
        let grid = self.container(dest);
        let (w, h) = self.item_size(id);
        grid.get(x, y)
            .is_some_and(|other| self.stack_room(id, other) > 0)
            || grid.fits_at_ignoring(x, y, w, h, id)
    }

    /// Moves an item into a container, at a given cell or the first free
    /// spot. On failure nothing changes.
    pub fn move_to_container(
        &mut self,
        id: ItemId,
        dest: ContainerId,
        at: Option<(u32, u32)>,
    ) -> bool {
        if !self.storage_accepts(id, dest) {
            return false;
        }
        let old = self.item(id).location;
        let old_at = match old {
            ItemLocation::Container(c) => self
                .container(c)
                .items()
                .iter()
                .find(|(i, _, _)| *i == id)
                .map(|(_, x, y)| (*x, *y)),
            _ => None,
        };
        // Like goes with like: coin onto coin, stone onto stone.
        if old != ItemLocation::Container(dest) || at.is_some() {
            let before = self.item(id).count;
            if self.merge_into(id, dest, at) {
                return true;
            }
            // Dropped on a full stack of its like: what fitted went.
            let onto_other =
                at.is_some_and(|(x, y)| self.container(dest).get(x, y).is_some_and(|o| o != id));
            if onto_other {
                return self.item(id).count < before;
            }
        }
        let (w, h) = self.item_size(id);
        self.detach(id);
        let cont = &mut self.containers[dest.0 as usize];
        let ok = match at {
            Some((x, y)) => cont.place_at(id, x, y, w, h),
            None => cont.place_first_fit(id, w, h).is_some(),
        };
        if ok {
            // A flame does not go into a pack or a chest alive.
            self.items[id.0 as usize].lit = false;
            self.items[id.0 as usize].location = ItemLocation::Container(dest);
        } else {
            self.reattach(id, old, old_at);
        }
        ok
    }

    /// Puts an item into an equipment slot. Fails if the slot is taken or
    /// the item does not belong there.
    pub fn equip(&mut self, id: ItemId, slot: EquipSlot) -> bool {
        if self.player().equipment[slot.index()].is_some()
            || !self.item(id).kind.equip_slots().contains(&slot)
        {
            return false;
        }
        self.detach(id);
        self.reattach(id, ItemLocation::Equipped(slot), None);
        true
    }

    /// Makes a door stuck, as yet untried.
    pub fn set_stuck(&mut self, id: StructureId) {
        self.structures[id.0 as usize].stuck = Stuck::Unknown;
    }

    /// Everything the looter has on them: worn or held, and loose in the
    /// pack.
    pub fn carried_items(&self) -> Vec<ItemId> {
        let mut out: Vec<ItemId> = self.player().equipment.iter().flatten().copied().collect();
        for storage in self.carried_storages() {
            out.extend(
                self.container(storage)
                    .items()
                    .into_iter()
                    .map(|(i, _, _)| i),
            );
        }
        out
    }

    /// The best carried tool of a kind with its quality modifier.
    pub fn best_tool(&self, kind: ItemKind) -> Option<(ItemId, i32)> {
        self.carried_items()
            .into_iter()
            .filter(|i| self.item(*i).kind == kind)
            .map(|i| (i, self.item(i).quality.map_or(0, |q| q.modifier())))
            .max_by_key(|(_, m)| *m)
    }

    /// What helps or hinders forcing a stuck door: a crowbar with its
    /// quality, or bare hands at -4 unless Might is 4 or more.
    pub fn force_modifiers(&self) -> Vec<Modifier> {
        let mut modifiers = if let Some((_, quality)) = self.best_tool(ItemKind::Crowbar) {
            vec![Modifier::new("crowbar", quality)]
        } else if self.perk(crate::perk::Perk::BruteEntry) {
            Vec::new()
        } else {
            vec![Modifier::new("bare hands", -4)]
        };
        modifiers.extend(self.pace_modifier());
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            modifiers.push(Modifier::new("wounds", -hurt));
        }
        modifiers
    }

    /// Where an item is in the world: on the ground, with the looter, or
    /// in something that stands somewhere.
    pub fn item_pos(&self, id: ItemId) -> Option<GridPos> {
        match self.item(id).location {
            ItemLocation::Ground(pos) => Some(pos),
            ItemLocation::Equipped(_) => Some(self.player().pos),
            ItemLocation::Container(c) => self.storage_pos(c).or(Some(self.player().pos)),
            ItemLocation::Gone => None,
        }
    }

    /// The alarm of a level: how stirred up it is by the noise made there.
    /// The mound or district a cell belongs to; 0 for none.
    pub fn zone_at(&self, pos: GridPos) -> u16 {
        self.levels
            .get(pos.level)
            .map_or(0, |l| l.zone(pos.x, pos.y))
    }

    /// Brings `alarm_x100` in line with where the looter stands: the
    /// alarm of the place they left is set aside, and that of the place
    /// they are in now is taken up, less what quiet has worn off it.
    pub(crate) fn follow_alarm(&mut self) {
        let here = self.player().pos;
        let now = (here.level, self.zone_at(here));
        if now == self.alarm_zone || here.level >= self.alarm_x100.len() {
            return;
        }
        let (level, zone) = self.alarm_zone;
        let turn = self.turn();
        if let Some(left) = self.alarm_x100.get_mut(level) {
            if *left > 0 {
                self.alarm_parked.push((level, zone, *left, turn));
            }
            *left = 0;
        }
        self.alarm_zone = now;
        if let Some(i) = self
            .alarm_parked
            .iter()
            .position(|(l, z, _, _)| (*l, *z) == now)
        {
            let (_, _, alarm, since) = self.alarm_parked.swap_remove(i);
            // One point for every hundred turns it was left alone.
            let settled = ((turn - since) / 100) as u32 * 100;
            self.alarm_x100[here.level] = alarm.saturating_sub(settled);
        }
    }

    pub fn alarm(&self, level: usize) -> f32 {
        self.alarm_x100.get(level).copied().unwrap_or(0) as f32 / 100.0
    }

    /// True while the looter's last action was a quiet one.
    pub fn is_quiet(&self) -> bool {
        self.quiet
    }

    /// How the expedition ended, once the looter is dead.
    /// The background the looter was made with, if any.
    pub fn background(&self) -> Option<Background> {
        self.background
    }

    pub fn death(&self) -> Option<&DeathReport> {
        self.over.as_ref()
    }

    /// How a mound looks from outside, by the cell of its entrance: its
    /// state, and whether the way in has since been opened.
    pub fn mound_at(&self, pos: GridPos) -> Option<(MoundState, bool)> {
        let (_, state) = self.mounds.iter().find(|(at, _)| *at == pos)?;
        let opened = self.is_passable(pos);
        Some((*state, opened))
    }

    /// Chance in percent of forcing a stuck door right now.
    pub fn force_chance(&self) -> u32 {
        check::chance(
            &self.player().character,
            Skill::Might,
            Difficulty::Standard,
            &self.force_modifiers(),
        )
    }

    /// Takes an item out of the world for good.
    pub(crate) fn destroy_item(&mut self, id: ItemId) {
        self.silver.counted.remove(&id.0);
        self.detach(id);
        let item = &mut self.items[id.0 as usize];
        item.location = ItemLocation::Gone;
        item.lit = false;
    }

    /// What can be done with an item as a light source right now: light
    /// it, put it out, or refill it if it is empty and oil is at hand.
    pub fn light_interaction(&self, id: ItemId) -> Option<Interaction> {
        let item = self.item(id);
        if item.eternal() {
            return None;
        }
        item.kind.light_radius()?;
        // It has no handle: it is set down to be lit (`potions.rs`).
        if item.kind == ItemKind::WatchCandle && !matches!(item.location, ItemLocation::Ground(_)) {
            return None;
        }
        if item.lit {
            Some(Interaction::Snuff)
        } else if item.fuel > 0 {
            Some(Interaction::Light)
        } else if self.oil_at_hand().is_some() {
            Some(Interaction::Refill)
        } else {
            None
        }
    }

    /// A flask of oil in the looter's pack.
    pub(crate) fn oil_at_hand(&self) -> Option<ItemId> {
        let bag = self.player_bag()?;
        self.container(bag)
            .items()
            .iter()
            .map(|(i, _, _)| *i)
            .find(|i| self.item(*i).kind == ItemKind::OilFlask)
    }

    /// What the light key does: put out the flame in hand, or else light
    /// what is in hand, or else the first light source in the pack.
    pub fn light_command(&self) -> Option<(ItemId, Interaction)> {
        let hands = [EquipSlot::OffHand, EquipSlot::MainHand];
        let held: Vec<ItemId> = hands
            .iter()
            .filter_map(|s| self.player().equipment[s.index()])
            .collect();
        let packed: Vec<ItemId> = self
            .player_bag()
            .map(|bag| {
                let mut items = self.container(bag).items();
                items.sort_by_key(|(_, x, y)| (*y, *x));
                items.into_iter().map(|(i, _, _)| i).collect()
            })
            .unwrap_or_default();
        let find = |items: &[ItemId], wanted: Interaction| {
            items
                .iter()
                .copied()
                .find(|i| self.light_interaction(*i) == Some(wanted))
                .map(|i| (i, wanted))
        };
        find(&held, Interaction::Snuff)
            .or_else(|| find(&held, Interaction::Light))
            .or_else(|| find(&packed, Interaction::Light))
            .or_else(|| find(&held, Interaction::Refill))
            .or_else(|| find(&packed, Interaction::Refill))
    }

    /// Drops an item on the ground under the player.
    pub fn drop_item(&mut self, id: ItemId) {
        self.detach(id);
        self.reattach(id, ItemLocation::Ground(self.player().pos), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::Tile;

    fn demo() -> World {
        World::new_demo(1234)
    }

    #[test]
    fn demo_world_starts_as_the_original_did() {
        let w = demo();
        assert_eq!(w.player().pos, GridPos::new(0, 5, 5));
        assert!(w.player().equipment[EquipSlot::MainHand.index()].is_some());
        assert!(w.player_bag().is_some());
        assert_eq!(w.levels[0].cell(6, 6).unwrap().items.len(), 4);
        assert_eq!(w.levels[0].cell(4, 4).unwrap().structures.len(), 1);
    }

    #[test]
    fn movement_and_walls() {
        let mut w = demo();
        assert_eq!(w.try_move(Dir8::W), MoveOutcome::Moved);
        assert_eq!(w.player().pos, GridPos::new(0, 4, 5));
        assert!(!w.player().facing_right);
        // Walk to the map edge and bump into it.
        for _ in 0..4 {
            assert_eq!(w.try_move(Dir8::W), MoveOutcome::Moved);
        }
        assert_eq!(w.try_move(Dir8::W), MoveOutcome::Blocked);
        // Mound walls block.
        w.player_mut().pos = GridPos::new(0, 7, 10);
        assert_eq!(w.try_move(Dir8::E), MoveOutcome::Blocked);
    }

    #[test]
    fn barrow_entrance_goes_down_and_stairs_come_back_up() {
        let mut w = demo();
        // First barrow: (8,8) 6x6, entrance at x = 8 + 3 - 1 = 10, y = 13.
        w.player_mut().pos = GridPos::new(0, 10, 14);
        assert_eq!(w.try_move(Dir8::N), MoveOutcome::ChangedLevel);
        assert_eq!(w.player().pos, GridPos::new(1, 10, 13));
        assert_eq!(w.current_level().tile(10, 13), Tile::StairsUp);
        // Step into the hall and back onto the stairs.
        assert_eq!(w.try_move(Dir8::N), MoveOutcome::Moved);
        assert_eq!(w.try_move(Dir8::S), MoveOutcome::ChangedLevel);
        assert_eq!(w.player().pos, GridPos::new(0, 10, 13));
    }

    #[test]
    fn closed_door_blocks_until_opened() {
        let mut w = demo();
        let door_y = (8..14)
            .find(|&y| w.levels[1].tile(8, y) == Tile::Doorway)
            .unwrap();
        let door_pos = GridPos::new(1, 8, door_y);
        let door = w.levels[1].cell(8, door_y).unwrap().structures[0];
        // Nothing behind the door for this one.
        for actor in w.actors.iter_mut().skip(1) {
            actor.alive = false;
        }
        w.player_mut().pos = GridPos::new(1, 9, door_y);
        w.refresh_sight();
        assert!(!w.is_passable(door_pos));
        assert_eq!(
            w.default_interaction(door_pos),
            Some((InteractionTarget::Structure(door), Interaction::Open))
        );
        // Walking into it opens it, at the cost of a turn, without moving.
        assert_eq!(w.try_move(Dir8::W), MoveOutcome::Blocked);
        assert_eq!(w.structure(door).state, OpenState::Open);
        assert_eq!(w.turn(), 1);
        assert_eq!(w.try_move(Dir8::W), MoveOutcome::Moved);
        // Can't close it on yourself.
        w.interact(InteractionTarget::Structure(door), Interaction::Close);
        assert_eq!(w.structure(door).state, OpenState::Open);
    }

    #[test]
    fn far_away_only_examine() {
        let w = demo();
        let far = GridPos::new(0, 6, 6).offset(3, 3);
        assert!(w.interactions_at(far).is_empty());
        let mut w = w;
        w.player_mut().pos = GridPos::new(0, 20, 5);
        let actions = w.interactions_at(GridPos::new(0, 4, 4));
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].1, Interaction::Examine);
    }

    #[test]
    fn opening_chest_reveals_storage() {
        let mut w = demo();
        let chest = w.levels[0].cell(4, 4).unwrap().structures[0];
        let events = w.interact(InteractionTarget::Structure(chest), Interaction::Open);
        let storage = w.structure(chest).container.unwrap();
        assert!(events.contains(&Event::ContainerOpened(storage)));
        assert_eq!(w.container(storage).items().len(), 2);
    }

    #[test]
    fn take_all_fills_the_bag_and_clears_the_ground() {
        let mut w = demo();
        let pos = GridPos::new(0, 6, 6);
        assert_eq!(w.interactions_at(pos)[0].1, Interaction::TakeAll);
        let events = w.interact(InteractionTarget::ItemsAt(pos), Interaction::TakeAll);
        let messages = events
            .iter()
            .filter(|e| matches!(e, Event::Message(_)))
            .count();
        assert_eq!(messages, 4);
        assert!(w.levels[0].cell(6, 6).unwrap().items.is_empty());
        let bag = w.player_bag().unwrap();
        // Four from the pile on top of the four light items packed at the start.
        assert_eq!(w.container(bag).items().len(), 8);
    }

    #[test]
    fn full_bag_leaves_item_on_ground() {
        let mut w = demo();
        let bag = w.player_bag().unwrap();
        // Bag is 6x5; ten swords (1x3) fill columns' top 3 rows... keep adding until full.
        while w
            .spawn_item(ItemKind::ChainmailCoat, ItemLocation::Container(bag))
            .is_some()
        {}
        while w
            .spawn_item(ItemKind::Sword, ItemLocation::Container(bag))
            .is_some()
        {}
        let sword = *w.levels[0].cell(5, 5).unwrap().items.last().unwrap();
        w.interact(InteractionTarget::Item(sword), Interaction::Take);
        assert_eq!(
            w.item(sword).location,
            ItemLocation::Ground(GridPos::new(0, 5, 5))
        );
        assert_eq!(w.levels[0].cell(5, 5).unwrap().items, vec![sword]);
    }

    #[test]
    fn equip_rules_and_drop() {
        let mut w = demo();
        let sword = *w.levels[0].cell(5, 5).unwrap().items.last().unwrap();
        assert!(!w.equip(sword, EquipSlot::MainHand), "slot is taken");
        assert!(!w.equip(sword, EquipSlot::Body), "wrong slot");
        assert!(w.equip(sword, EquipSlot::OffHand));
        assert!(w.levels[0].cell(5, 5).unwrap().items.is_empty());
        w.drop_item(sword);
        assert_eq!(w.player().equipment[EquipSlot::OffHand.index()], None);
        assert_eq!(w.levels[0].cell(5, 5).unwrap().items, vec![sword]);
    }

    #[test]
    fn failed_container_move_restores_position() {
        let mut w = demo();
        let bag = w.player_bag().unwrap();
        let a = w
            .spawn_item(ItemKind::Sword, ItemLocation::Container(bag))
            .unwrap();
        let b = w
            .spawn_item(ItemKind::Sword, ItemLocation::Container(bag))
            .unwrap();
        let spot = |w: &World, id: ItemId| {
            w.container(bag)
                .items()
                .into_iter()
                .find(|(i, _, _)| *i == id)
                .map(|(_, x, y)| (x, y))
                .unwrap()
        };
        let (ax, ay) = spot(&w, a);
        let before = spot(&w, b);
        assert!(
            !w.move_to_container(b, bag, Some((ax, ay + 1))),
            "overlaps a"
        );
        assert_eq!(spot(&w, b), before);
        assert!(w.move_to_container(b, bag, Some((5, 2))));
        assert_eq!(w.container(bag).get(5, 4), Some(b));
    }

    #[test]
    fn bag_cannot_go_into_itself() {
        let mut w = demo();
        let bag_item = w.player().equipment[EquipSlot::Bag.index()].unwrap();
        let storage = w.player_bag().unwrap();
        assert!(!w.move_to_container(bag_item, storage, None));
        assert_eq!(
            w.item(bag_item).location,
            ItemLocation::Equipped(EquipSlot::Bag)
        );
    }

    #[test]
    fn the_belt_keys_use_a_draught_and_draw_a_knife_into_a_free_hand() {
        use crate::action::{Action, ItemDest};
        let mut w = demo();
        w.qa_fill_belt();
        let knife = w.belt_slot(0).expect("a knife at the belt");
        let draught = w.belt_slot(1).expect("a draught at the belt");
        assert_eq!(w.item(knife).kind, ItemKind::Knife);
        assert_eq!(w.belt_items(), vec![knife, draught]);
        // The draught has a use; the knife goes to the hand that is free.
        assert_eq!(w.belt_action(1), Some(Action::UseItem(draught)));
        assert!(w.player().equipment[EquipSlot::OffHand.index()].is_none());
        assert_eq!(
            w.belt_action(0),
            Some(Action::MoveItem(knife, ItemDest::Equip(EquipSlot::OffHand)))
        );
        w.perform(w.belt_action(0).unwrap());
        assert_eq!(
            w.player().equipment[EquipSlot::OffHand.index()],
            Some(knife)
        );
        assert_eq!(w.belt_slot(0), None);
        assert_eq!(w.belt_action(0), None);
    }
}
