//! Long tasks: work that takes many turns, and the obstacles it answers.
//!
//! A task is begun with one check, which sets how long it will really
//! take, and then runs a turn at a time until it is done or something
//! stops it. The work done is kept on the thing worked on, so a capstone
//! half broken today is half broken tomorrow. Skill shortens the work and
//! spares stamina. It never makes the work quieter.

use crate::action::cost;
use crate::actor::ActorId;
use crate::check::{self, Difficulty, Modifier};
use crate::entity::{Condition, ItemId, ItemKind, ItemLocation, OpenState};
use crate::entity::{StructureId, StructureKind};
use crate::geom::{Dir8, GridPos};
use crate::light::DIM_LIGHT;
use crate::noise::Sound;
use crate::rules::Skill;
use crate::world::{Event, World};
use crate::wound::{Location, Severity, Wound};

/// A kind of long work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Job {
    /// Lever the lid off a sarcophagus.
    PryLid,
    /// Heave a portcullis up and jam it.
    LiftGate,
    /// Break a capstone with a pickaxe.
    BreakCapstone,
    /// Work a capstone loose with a crowbar: quieter, and harder.
    PryCapstone,
    /// Knock a bricked wall through.
    BreakWall,
    ClearRubble,
    /// Dig out a buried entrance.
    DigOut,
    /// Sit and get the breath back.
    Rest,
    /// Knock out the post that holds a bad roof up.
    BreakProp,
    /// Heave a fallen slab up out of a doorway and wedge it.
    LiftSlab,
    /// Sit over a batch of something until it is made.
    Make,
    /// Heave the grate of a vault up against its counterweights.
    LiftVault,
    /// Seat a Sealkeepers' stone in a mound's mouth.
    SetSeal,
    /// Break one of the marked pillars of the Wyrm's hall.
    BreakPillar,
    /// Break an anchor of the Wyrm's rite.
    BreakAnchor,
    /// Strike the princess's chains off the rock.
    StrikeChains,
    /// There is no structure to hold progress on a patch of bare ground.
    DigGround {
        at: GridPos,
        done: u32,
        total: u32,
    },
    Ritual {
        rite: crate::ritual::Ritual,
        attribute: Option<crate::rules::Attribute>,
        done: u32,
    },
    /// Dig out one of the pits the Bronze Age dead lie in.
    DigGrave,
    /// Something in the open country that takes a while (`bushcraft.rs`).
    Outdoors {
        work: crate::bushcraft::Work,
        at: GridPos,
        done: u32,
        total: u32,
    },
}

/// What a job asks, before the looter's skill and tools come into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct JobSpec {
    pub base_turns: u32,
    pub skill: Skill,
    pub difficulty: Difficulty,
    /// Stamina over the whole job.
    pub stamina: u32,
}

impl Job {
    pub fn label(self) -> &'static str {
        match self {
            Self::PryLid => "Pry the lid off",
            Self::LiftGate | Self::LiftVault => "Lift",
            Self::BreakCapstone | Self::BreakWall => "Break through",
            Self::PryCapstone => "Pry loose",
            Self::ClearRubble => "Clear",
            Self::DigOut => "Dig out",
            Self::DigGround { .. } => crate::dig::dig_command(),
            Self::Rest => "Rest",
            Self::BreakProp => "Knock out",
            Self::LiftSlab => "Heave up",
            Self::Make => "Make",
            Self::Ritual { rite, .. } => rite.name(),
            Self::SetSeal => "Seat the stone",
            Self::BreakPillar => "Break the pillar",
            Self::BreakAnchor => "Break the rite",
            Self::StrikeChains => "Strike off the chains",
            Self::DigGrave => &crate::remains::words().dig,
            Self::Outdoors { work, .. } => work.label(),
        }
    }

    /// Lifting that a block and tackle does quietly in twice the time.
    pub fn tackled(self) -> bool {
        matches!(self, Self::PryLid | Self::PryCapstone)
    }

    /// Work that goes on with something coming for the looter: there is
    /// no waiting for a quiet moment to do it.
    pub fn desperate(self) -> bool {
        matches!(
            self,
            Self::BreakProp | Self::BreakPillar | Self::BreakAnchor | Self::StrikeChains
        )
    }

    /// The work as the log names it: "prying at the lid".
    pub fn doing(self) -> &'static str {
        match self {
            Self::PryLid => "prying at the lid",
            Self::LiftGate => "heaving at the portcullis",
            Self::LiftVault => "heaving at the grate",
            Self::BreakCapstone => "breaking the capstone",
            Self::PryCapstone => "working the capstone loose",
            Self::BreakWall => "breaking through the wall",
            Self::ClearRubble => "clearing rubble",
            Self::DigOut => "digging",
            Self::DigGround { .. } => &crate::dig::words().doing,
            Self::Rest => "resting",
            Self::BreakProp => "knocking out the prop",
            Self::LiftSlab => "heaving at the slab",
            Self::Make => "making",
            Self::Ritual { rite, .. } => rite.name(),
            Self::SetSeal => "seating the keepers' stone",
            Self::BreakPillar => "breaking the pillar",
            Self::BreakAnchor => "unpicking the rite",
            Self::StrikeChains => "striking at her chains",
            Self::DigGrave => &crate::remains::words().digging,
            Self::Outdoors { work, .. } => work.doing(),
        }
    }

    /// The numbers from the long task table. A buried entrance has its
    /// own depth, between 900 and 1,800 turns, and costs a point of
    /// stamina for every 25.
    pub fn spec(self) -> JobSpec {
        let row = |base_turns, skill, difficulty, stamina| JobSpec {
            base_turns,
            skill,
            difficulty,
            stamina,
        };
        match self {
            Self::PryLid => row(20, Skill::Might, Difficulty::Standard, 2),
            Self::LiftGate => row(20, Skill::Might, Difficulty::Hard, 4),
            Self::BreakCapstone => row(120, Skill::Toil, Difficulty::Standard, 8),
            Self::PryCapstone => row(120, Skill::Might, Difficulty::Hard, 8),
            Self::BreakWall => row(180, Skill::Toil, Difficulty::Standard, 12),
            Self::ClearRubble => row(240, Skill::Toil, Difficulty::Hard, 16),
            Self::DigOut => row(900, Skill::Toil, Difficulty::Standard, 36),
            Self::DigGround { .. } => crate::dig::rules().job,
            Self::DigGrave => crate::remains::dig_spec(),
            Self::Ritual { rite, .. } => row(rite.turns(), Skill::Witchcraft, rite.difficulty(), 0),
            Self::Rest | Self::Make | Self::Outdoors { .. } => {
                row(0, Skill::Stamina, Difficulty::Easy, 0)
            }
            Self::BreakProp => row(20, Skill::Toil, Difficulty::Standard, 3),
            Self::LiftSlab => row(40, Skill::Might, Difficulty::Hard, 6),
            Self::LiftVault => row(20, Skill::Might, Difficulty::Severe, 6),
            Self::BreakPillar => {
                let r = &crate::depths::rules().ways;
                row(
                    r.pillar_turns,
                    Skill::Toil,
                    Difficulty::Standard,
                    r.pillar_stamina,
                )
            }
            Self::BreakAnchor => {
                let r = &crate::depths::rules().ways;
                row(r.anchor_turns, Skill::Witchcraft, Difficulty::Severe, 2)
            }
            Self::StrikeChains => {
                let r = &crate::depths::rules().steal;
                row(
                    r.chain_turns,
                    Skill::Might,
                    Difficulty::Hard,
                    r.chain_stamina,
                )
            }
            Self::SetSeal => {
                let r = crate::keepers::rules();
                row(
                    r.seal_turns,
                    Skill::Crafting,
                    Difficulty::Standard,
                    r.seal_stamina,
                )
            }
        }
    }
}

/// Every way past each kind of obstacle, best known first.
pub fn answers(kind: StructureKind) -> &'static [Job] {
    match kind {
        StructureKind::Sarcophagus => &[Job::PryLid],
        StructureKind::Portcullis => &[Job::LiftGate],
        StructureKind::Capstone => &[Job::BreakCapstone, Job::PryCapstone],
        StructureKind::BrickedWall => &[Job::BreakWall],
        StructureKind::Rubble => &[Job::ClearRubble],
        StructureKind::BuriedEntrance => &[Job::DigOut],
        StructureKind::CeilingProp => &[Job::BreakProp],
        StructureKind::Slab => &[Job::LiftSlab],
        StructureKind::VaultSeal => &[Job::BreakWall],
        StructureKind::VaultGate => &[Job::LiftVault],
        // Seated while it is being set; broken like a capstone once it is.
        StructureKind::KeepersSeal => &[Job::SetSeal, Job::BreakCapstone, Job::PryCapstone],
        StructureKind::MarkedPillar => &[Job::BreakPillar],
        StructureKind::RiteAnchor => &[Job::BreakAnchor],
        StructureKind::Chains => &[Job::StrikeChains],
        StructureKind::PitGrave => &[Job::DigGrave],
        _ => &[],
    }
}

/// How loud a digger's own work at a job is, and what it sounds like.
pub(crate) fn din_of(job: Job) -> (i32, Sound) {
    match job {
        Job::ClearRubble | Job::DigOut | Job::DigGrave | Job::DigGround { .. } => {
            (din::SHOVEL, Sound::ShovelDig)
        }
        _ => (din::PICKAXE, Sound::PickStrike),
    }
}

/// How the looter goes about things when nothing is trying to kill them.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum Pace {
    /// +2, and twice the time.
    Careful,
    #[default]
    Usual,
    /// -2, and half the time.
    Hasty,
}

impl Pace {
    pub fn name(self) -> &'static str {
        match self {
            Self::Careful => "careful",
            Self::Usual => "usual",
            Self::Hasty => "hasty",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Usual => Self::Careful,
            Self::Careful => Self::Hasty,
            Self::Hasty => Self::Usual,
        }
    }
}

/// The work in hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Task {
    pub job: Job,
    pub target: Option<StructureId>,
    pub(crate) tool: Option<ItemId>,
    pub(crate) loudness: i32,
    pub(crate) sound: Sound,
    /// Stamina the whole job costs this looter.
    pub(crate) stamina: u32,
}

/// How far the work in hand has got (see [`World::task_progress`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskProgress {
    pub doing: String,
    pub done: u32,
    pub total: u32,
    pub stamina: u32,
    pub loudness: i32,
}

/// What the looter brings to a job: the tool, what it adds or takes, how
/// loud the work is and what it sounds like.
struct Kit {
    tool: Option<ItemId>,
    modifiers: Vec<Modifier>,
    improvised: bool,
    loudness: i32,
    sound: Sound,
}

/// How loud each tool is at work.
pub(crate) mod din {
    pub const SHOVEL: i32 = 3;
    pub const CROWBAR: i32 = 5;
    pub const GATE: i32 = 8;
    pub const PICKAXE: i32 = 10;
    pub const ROPE: i32 = 1;
    pub const TACKLE: i32 = 1;
    pub const CLIMB: i32 = 2;
    pub const CAVE_IN: i32 = 9;
}

/// Turns to tie a rope off, to take it up again, and to climb it.
/// Turns of work under a bright sky from which the looter puts a torch or a
/// lamp out before they begin.
const SPARES_THE_TORCH: u32 = 20;

const TIE_ROPE: u32 = 500;
const UNTIE_ROPE: u32 = 300;
const CLIMB: u32 = 1000;

impl World {
    // ---- pace ------------------------------------------------------------

    /// The pace in force: the chosen one, unless there is a fight on.
    pub fn pace(&self) -> Pace {
        if self.fight_on {
            Pace::Usual
        } else {
            self.pace
        }
    }

    /// The pace the looter has chosen for when there is time to choose.
    pub fn chosen_pace(&self) -> Pace {
        self.pace
    }

    pub(crate) fn set_pace(&mut self, pace: Pace, events: &mut Vec<Event>) -> u32 {
        self.pace = pace;
        events.push(Event::Message(
            match pace {
                Pace::Careful => {
                    "You will take your time: +2 to what you attempt, at twice as long."
                }
                Pace::Usual => "You will go about things at your usual pace.",
                Pace::Hasty => "You will hurry: -2 to what you attempt, in half the time.",
            }
            .into(),
        ));
        cost::FREE
    }

    pub(crate) fn pace_modifier(&self) -> Option<Modifier> {
        match self.pace() {
            Pace::Careful => Some(Modifier::new("careful", 2)),
            Pace::Usual => None,
            Pace::Hasty => Some(Modifier::new("hasty", -2)),
        }
    }

    /// A length of time at the pace in force.
    pub(crate) fn paced(&self, time: u32) -> u32 {
        match self.pace() {
            Pace::Careful => time * 2,
            Pace::Usual => time,
            Pace::Hasty => time.div_ceil(2),
        }
    }

    /// What poor light takes off work that needs eyes.
    pub(crate) fn sight_modifier(&self) -> Option<Modifier> {
        if self.blinded() {
            return Some(Modifier::new("blinded", -3));
        }
        match self.sight().brightness(self.player().pos) {
            0 => Some(Modifier::new("darkness", -3)),
            b if b <= DIM_LIGHT => Some(Modifier::new("dim light", -1)),
            _ => None,
        }
    }

    /// Nobody burns a torch down by broad day while they have both hands on
    /// a stone.
    fn spare_the_torch(&mut self, events: &mut Vec<Event>) {
        if !self.is_open_sky(self.player().pos.level)
            || crate::light::daylight(self.turn()) < crate::light::FULL_LIGHT
        {
            return;
        }
        let lit = self.lit_carried();
        for light in &lit {
            self.items[light.0 as usize].lit = false;
        }
        if let Some(light) = lit.first() {
            let here = self.player().pos;
            self.make_noise(here, 0, Sound::FlameOut, ActorId::PLAYER, false, events);
            events.push(Event::Message(format!(
                "You put out the {} first. There is daylight enough.",
                self.item(*light).kind.name()
            )));
        }
    }

    // ---- what can be done ------------------------------------------------

    fn kit(&self, job: Job) -> Result<Kit, String> {
        let with = |kind: ItemKind, bonus: i32, loudness: i32, sound: Sound| {
            self.best_tool(kind).map(|(tool, quality)| {
                let mut modifiers = Vec::new();
                if bonus + quality != 0 {
                    modifiers.push(Modifier::new(kind.name(), bonus + quality));
                }
                Kit {
                    tool: Some(tool),
                    modifiers,
                    improvised: false,
                    loudness,
                    sound,
                }
            })
        };
        let pickaxe = || with(ItemKind::Pickaxe, 0, din::PICKAXE, Sound::PickStrike);
        let shovel = || with(ItemKind::Shovel, 0, din::SHOVEL, Sound::ShovelDig);
        let bare = |loudness| Kit {
            tool: None,
            modifiers: Vec::new(),
            improvised: false,
            loudness,
            sound: Sound::CrowbarPry,
        };
        // A mace will break stone, badly, and is the worse for it.
        let improvised = || {
            [ItemKind::TwoHandedMace, ItemKind::Mace]
                .into_iter()
                .find_map(|kind| self.best_tool(kind))
                .map(|(tool, quality)| Kit {
                    tool: Some(tool),
                    modifiers: vec![Modifier::new("improvised tool", quality - 2)],
                    improvised: true,
                    loudness: din::PICKAXE,
                    sound: Sound::PickStrike,
                })
        };
        // A block and tackle lifts a lid or a capstone quietly, slowly.
        if job.tackled() && self.carried_count(ItemKind::BlockAndTackle) > 0 {
            let mut modifiers = vec![Modifier::new("block and tackle", 2)];
            if let Some((_, quality)) = self.best_tool(ItemKind::Crowbar) {
                if quality != 0 {
                    modifiers.push(Modifier::new("crowbar", quality));
                }
            }
            return Ok(Kit {
                tool: None,
                modifiers,
                improvised: false,
                loudness: din::TACKLE,
                sound: Sound::StoneLid,
            });
        }
        match job {
            Job::PryLid => Ok(with(ItemKind::Crowbar, 2, din::CROWBAR, Sound::CrowbarPry)
                .unwrap_or(bare(din::CROWBAR))),
            Job::LiftGate | Job::LiftSlab | Job::LiftVault => {
                Ok(
                    with(ItemKind::Crowbar, 2, din::GATE, Sound::GateLift).unwrap_or(Kit {
                        sound: Sound::GateLift,
                        ..bare(din::GATE)
                    }),
                )
            }
            Job::BreakCapstone | Job::BreakWall => pickaxe()
                .or_else(improvised)
                .ok_or_else(|| "That is work for a pickaxe.".to_string()),
            Job::PryCapstone => with(ItemKind::Crowbar, 2, din::CROWBAR, Sound::CrowbarPry)
                .ok_or_else(|| "You would need a crowbar to shift it.".to_string()),
            Job::ClearRubble => shovel()
                .or_else(pickaxe)
                .ok_or_else(|| "That is work for a shovel or a pickaxe.".to_string()),
            Job::DigOut => shovel().ok_or_else(|| "That is work for a shovel.".to_string()),
            Job::DigGrave => shovel().ok_or_else(|| crate::remains::words().no_shovel.clone()),
            Job::DigGround { .. } => shovel().ok_or_else(|| crate::dig::words().shovel.clone()),
            Job::Rest | Job::Make | Job::Ritual { .. } | Job::Outdoors { .. } => Ok(bare(0)),
            Job::SetSeal => Ok(bare(din::CROWBAR / 2)),
            Job::BreakAnchor => Ok(bare(0)),
            Job::StrikeChains => Ok(with(ItemKind::Crowbar, 2, din::CROWBAR, Sound::CrowbarPry)
                .unwrap_or(Kit {
                    sound: Sound::PickStrike,
                    ..bare(din::CROWBAR)
                })),
            Job::BreakPillar => pickaxe()
                .or_else(improvised)
                .ok_or_else(|| "That is work for a pickaxe.".to_string()),
            Job::BreakProp => pickaxe()
                .or_else(|| with(ItemKind::Crowbar, 0, din::CROWBAR, Sound::CrowbarPry))
                .or_else(improvised)
                .ok_or_else(|| {
                    "You would need a pickaxe, a crowbar or a mace to shift that post.".to_string()
                }),
        }
    }

    /// The ways past a structure that the looter has the tools for.
    pub fn jobs_for(&self, id: StructureId) -> Vec<Job> {
        let st = self.structure(id);
        if st.state != OpenState::Closed {
            return Vec::new();
        }
        let set = st.kind == StructureKind::KeepersSeal && self.seal_is_set(id);
        answers(st.kind)
            .iter()
            .copied()
            .filter(|job| st.kind != StructureKind::KeepersSeal || (*job == Job::SetSeal) != set)
            .filter(|job| self.kit(*job).is_ok())
            .collect()
    }

    /// What stands in the way and what would shift it, for the looter who
    /// walks into it.
    pub(crate) fn obstacle_hint(&self, id: StructureId) -> String {
        let st = self.structure(id);
        let jobs = self.jobs_for(id);
        let lead = match st.kind {
            StructureKind::Capstone => "A capstone seals the way in.",
            StructureKind::BuriedEntrance => "The entrance is buried under earth and turf.",
            StructureKind::BrickedWall => "The doorway is bricked shut.",
            StructureKind::Rubble => "Rubble chokes the way.",
            StructureKind::Portcullis => "A portcullis bars the way.",
            StructureKind::VaultSeal => {
                "A door of one stone shuts a vault here. It has no latch and no keyhole."
            }
            StructureKind::VaultGate => "A grate of black iron shuts a vault here.",
            StructureKind::MarkedPillar => {
                "A great pillar, marked in red: one of the four the roof leans on."
            }
            StructureKind::Shaft if st.rope.is_some() => {
                return "A rope hangs down the shaft. Climb it to go down.".into()
            }
            StructureKind::Shaft => {
                return if self.best_tool(ItemKind::Rope).is_some() {
                    "A shaft drops into the dark. Tie your rope off to climb down.".into()
                } else {
                    "A shaft drops into the dark. Without a rope there is no way down that \
                     you would walk away from."
                        .into()
                }
            }
            _ => "Something is in the way.",
        };
        let rest = match (jobs.first(), answers(st.kind).first()) {
            (Some(job), _) => format!("You could set to {}.", job.doing()),
            (None, Some(job)) => self.kit(*job).err().unwrap_or_default(),
            (None, None) => String::new(),
        };
        format!("{lead} {rest}")
    }

    /// Everything that bears on the opening check of a job.
    pub fn task_modifiers(&self, job: Job) -> Vec<Modifier> {
        let mut out = self.kit(job).map(|k| k.modifiers).unwrap_or_default();
        out.extend(self.pace_modifier());
        out.extend(self.sight_modifier());
        out.extend(self.helper_modifier());
        if job == Job::StrikeChains {
            out.extend(self.cuff_modifier());
        }
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            out.push(Modifier::new("wounds", -hurt));
        }
        out
    }

    /// Chance in percent that the opening check of a job succeeds.
    pub fn task_chance(&self, job: Job) -> u32 {
        let spec = job.spec();
        check::chance(
            &self.player().character,
            spec.skill,
            spec.difficulty,
            &self.task_modifiers(job),
        )
    }

    /// Base turns of a job on a given structure.
    pub fn task_base_turns(&self, job: Job, id: StructureId) -> u32 {
        let base = match self.structure(id).base_turns {
            0 => job.spec().base_turns,
            own => own,
        };
        let base = if job.tackled() && self.carried_count(ItemKind::BlockAndTackle) > 0 {
            base * 2
        } else {
            base
        };
        // Rain makes mud of the earth on the open sky.
        let earth = matches!(job, Job::DigOut | Job::ClearRubble);
        if earth && self.weather_at(self.structure(id).pos, crate::road::Weather::Rain) {
            base * crate::road::rules().rain_dig_percent / 100
        } else {
            base
        }
    }

    /// The work in hand, if any.
    pub fn task(&self) -> Option<&Task> {
        self.task.as_ref()
    }

    /// For the test scripts: bricks up a free cell beside the looter and
    /// sets to breaking it with a pickaxe (given if none is carried).
    /// Whether the work began.
    pub fn qa_start_work(&mut self) -> bool {
        let here = self.player().pos;
        let Some(cell) = crate::geom::Dir8::ALL.into_iter().find_map(|d| {
            let (dx, dy) = d.delta();
            let p = here.offset(dx, dy);
            (self.is_passable(p) && self.actor_at(p).is_none()).then_some(p)
        }) else {
            return false;
        };
        if !self
            .carried_items()
            .iter()
            .any(|i| self.item(*i).kind == ItemKind::Pickaxe)
        {
            if let Some(bag) = self.player_bag() {
                let _ = self.spawn_item(ItemKind::Pickaxe, ItemLocation::Container(bag));
            }
        }
        let id = self.spawn_structure(StructureKind::BrickedWall, cell);
        self.refresh_sight();
        self.perform(crate::action::Action::Interact(
            crate::world::InteractionTarget::Structure(id),
            crate::world::Interaction::Work(Job::BreakWall),
        ));
        self.task.is_some()
    }

    /// How far the work in hand has got, for the bar over the map:
    /// what is being done, turns done and turns it takes, the stamina the
    /// whole job costs and how loud it is. Rest counts stamina back.
    pub fn task_progress(&self) -> Option<TaskProgress> {
        let task = self.task.as_ref()?;
        let (doing, done, total) = match (task.target, task.job) {
            (Some(id), job) => {
                let st = self.structure(id);
                (job.doing().to_string(), st.work_done, st.work_total)
            }
            (None, Job::Ritual { rite, done, .. }) => (rite.name().into(), done, rite.turns()),
            (None, Job::Make) => {
                let (name, done, total) = self.batch_progress()?;
                (format!("making {name}"), done, total)
            }
            (None, Job::DigGround { done, total, .. } | Job::Outdoors { done, total, .. }) => {
                (task.job.doing().into(), done, total)
            }
            (None, Job::Rest) => {
                let p = self.player();
                (
                    "resting".to_string(),
                    p.stamina.max(0) as u32,
                    p.stamina_max().max(0) as u32,
                )
            }
            (None, job) => (job.doing().to_string(), 0, 0),
        };
        Some(TaskProgress {
            doing,
            done,
            total,
            stamina: if task.job == Job::Rest {
                0
            } else {
                task.stamina
            },
            loudness: task.loudness,
        })
    }

    // ---- doing it --------------------------------------------------------

    /// Stamina a job costs this looter: a tenth less for each rating of
    /// the Stamina skill above 1.
    fn job_stamina(&self, job: Job, total_turns: u32) -> u32 {
        let base = match job {
            Job::DigOut => total_turns / 25,
            other => other.spec().stamina,
        };
        let rating = self.player().character.skill(Skill::Stamina) as u32;
        let tenths = 10u32.saturating_sub(rating.saturating_sub(1));
        (base * tenths).div_ceil(10)
    }

    /// Sets to a job on a structure: the opening check if the work is
    /// new, then the first turn of it.
    pub(crate) fn start_task(&mut self, id: StructureId, job: Job, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let mut fail = |text: String| {
            events.push(Event::Message(text));
            cost::FREE
        };
        if st.state != OpenState::Closed || !answers(st.kind).contains(&job) {
            return fail("There is nothing there to work at.".into());
        }
        if !self.player().pos.is_adjacent(st.pos) {
            return fail("You can't reach that.".into());
        }
        self.begin_work(Some(id), job, events)
    }

    /// The caller has checked that a structure or patch of earth is in reach.
    pub(crate) fn begin_work(
        &mut self,
        target: Option<StructureId>,
        mut job: Job,
        events: &mut Vec<Event>,
    ) -> u32 {
        let mut fail = |text: String| {
            events.push(Event::Message(text));
            cost::FREE
        };
        let kit = match self.kit(job) {
            Ok(kit) => kit,
            Err(why) => return fail(why),
        };
        if self.player().health.is_down() {
            return fail("You are in no state for it.".into());
        }
        if self.player().stamina <= 0 {
            return fail("You are too spent to begin. Rest first.".into());
        }
        if let Some(near) = self.hunter_in_view().filter(|_| !job.desperate()) {
            return fail(format!(
                "Not with the {} coming for you.",
                self.actor_name(near)
            ));
        }
        // The last pillar under a roof: told what it means, and the first
        // time not struck yet.
        if let Some(id) = target {
            if let Some(warning) = self.roof_warning(id) {
                events.extend(warning);
                if self.tell_once(crate::depths::ROOF_TOLD) {
                    events.push(Event::Message(
                        crate::depths::words().ways.roof_sure.clone(),
                    ));
                    return cost::FREE;
                }
            }
        }
        let total = if let Some(st) = target
            .map(|id| self.structure(id))
            .filter(|st| st.work_total > 0)
        {
            events.push(Event::Message(format!(
                "You take up where the work was left: {} of {} turns done.",
                st.work_done, st.work_total
            )));
            st.work_total
        } else {
            let spec = job.spec();
            let base = match (target, job) {
                (Some(id), _) => self.task_base_turns(job, id),
                (None, Job::DigGround { at, .. })
                    if self.weather_at(at, crate::road::Weather::Rain) =>
                {
                    spec.base_turns * crate::road::rules().rain_dig_percent / 100
                }
                _ => spec.base_turns,
            };
            let character = self.player().character.clone();
            let modifiers = self.task_modifiers(job);
            let result = check::check(
                &mut self.play_rng,
                &character,
                spec.skill,
                spec.difficulty,
                modifiers,
            );
            let turns = if result.critical {
                base / 2
            } else if result.success {
                base * (10 - result.degrees.min(5)) / 10
            } else {
                base * 3 / 2
            };
            let turns = self.paced(turns).max(1);
            let outcome = if result.critical {
                "You see just where to put your weight."
            } else if result.success {
                "You set to it."
            } else {
                "It is going to be slow work."
            };
            let (failed, fumbled) = (!result.success, result.fumble);
            events.push(Event::Check(result));
            if let Some(id) = target {
                let name = self.structure(id).kind.name();
                events.push(Event::Message(format!(
                    "{outcome} The {name} will take about {turns} turns."
                )));
                self.structures[id.0 as usize].work_total = turns;
            } else if let Job::DigGround { total, .. } = &mut job {
                *total = turns;
                events.push(Event::Message(
                    crate::dig::words()
                        .start
                        .replace("{turns}", &turns.to_string()),
                ));
            }
            if fumbled || (failed && kit.improvised) {
                self.task_setback(kit.tool, events);
            }
            turns
        };
        if total >= SPARES_THE_TORCH {
            self.spare_the_torch(events);
        }
        self.task = Some(Task {
            job,
            target,
            tool: kit.tool,
            loudness: kit.loudness,
            sound: kit.sound,
            stamina: self.job_stamina(job, total),
        });
        self.continue_task(events)
    }

    /// A fumble at the start of a job: the tool is the worse for it, or
    /// the looter is.
    pub(crate) fn task_setback(&mut self, tool: Option<ItemId>, events: &mut Vec<Event>) {
        // Steady hands: the tool skids, and the grip saves it.
        if let Some(t) = tool.filter(|_| self.perk(crate::perk::Perk::SteadyHands)) {
            let item = self.item(t).display_name();
            events.push(Event::Message(
                crate::perk::words().say("steady_hands", &[("item", &item)]),
            ));
            return;
        }
        let worn = tool.and_then(|t| {
            let item = &mut self.items[t.0 as usize];
            let quality = item.quality.as_mut()?;
            let step = Condition::ALL
                .iter()
                .position(|c| *c == quality.condition)?
                .checked_sub(1)?;
            quality.condition = Condition::ALL[step];
            Some(self.item(t).display_name())
        });
        match worn {
            Some(name) => events.push(Event::Message(format!(
                "Something gives that should not have. It is a {name} now."
            ))),
            None => {
                self.record_wound(Wound {
                    location: Location::Body,
                    severity: Severity::Light,
                    treated: false,
                });
                self.last_harm = "the strain of heavy work".into();
                events.push(Event::Message(
                    "You wrench something in your back: a light wound.".into(),
                ));
            }
        }
    }

    /// A creature in view that is after the looter.
    pub(crate) fn hunter_in_view(&self) -> Option<ActorId> {
        self.actors()
            .find(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.mind.state == crate::ai::State::Hunting
                    && self.is_visible(a.pos)
            })
            .map(|(id, _)| id)
    }

    /// Sits down to rest until rested or disturbed.
    pub(crate) fn start_rest(&mut self, events: &mut Vec<Event>) -> u32 {
        let player = self.player();
        if player.stamina >= player.stamina_max() {
            events.push(Event::Message("You are as rested as you will get.".into()));
            return cost::FREE;
        }
        if player.health.is_down() || player.health.is_bleeding() {
            events.push(Event::Message(
                "There is no rest to be had while you bleed.".into(),
            ));
            return cost::FREE;
        }
        if let Some(near) = self.hunter_in_view() {
            events.push(Event::Message(format!(
                "Not with the {} coming for you.",
                self.actor_name(near)
            )));
            return cost::FREE;
        }
        events.push(Event::Message(
            "You sit with your back to something solid and get your breath.".into(),
        ));
        self.task = Some(Task {
            job: Job::Rest,
            target: None,
            tool: None,
            loudness: 0,
            sound: Sound::Step,
            stamina: 0,
        });
        self.continue_task(events)
    }

    /// One more turn of the work in hand.
    pub(crate) fn continue_task(&mut self, events: &mut Vec<Event>) -> u32 {
        let Some(task) = self.task else {
            events.push(Event::Message("You have no work in hand.".into()));
            return cost::FREE;
        };
        if task.job == Job::Rest {
            self.resting = true;
            let player = self.player();
            // The turn about to pass may bring the last point back.
            if player.stamina >= player.stamina_max() {
                self.task = None;
                events.push(Event::Message("You are rested.".into()));
                return cost::FREE;
            }
            return cost::WAIT;
        }
        if let Job::Ritual {
            rite,
            attribute,
            done,
        } = task.job
        {
            return self.prepare_turn(rite, attribute, done, events);
        }
        if task.job == Job::Make {
            return self.make_turn(events);
        }
        if let Job::Outdoors { .. } = task.job {
            return self.outdoor_turn(events);
        }
        let mut stop = |world: &mut World, text: &str| {
            world.task = None;
            events.push(Event::Message(text.to_string()));
            cost::FREE
        };
        let (done, total) = match (task.target, task.job) {
            (Some(id), job) => {
                let st = self.structure(id);
                let reached = self.player().pos.is_adjacent(st.pos)
                    || (job == Job::DigOut && self.beside_buried_mound(id));
                if st.state != OpenState::Closed || !reached {
                    return stop(self, "You leave the work.");
                }
                (st.work_done, st.work_total.max(1))
            }
            (None, Job::DigGround { at, done, total }) if self.can_dig(at) && done < total => {
                (done, total)
            }
            _ => return stop(self, "You leave the work."),
        };
        if task
            .tool
            .is_some_and(|t| !self.carried_items().contains(&t))
        {
            return stop(self, "You have put down what you were working with.");
        }
        // The noise is made where the looter swings, this side of it.
        let at = self.player().pos;
        // The cost of the job is spread evenly over its turns.
        let due = (done + 1) * task.stamina / total - done * task.stamina / total;
        if self.player().stamina < due as i32 {
            return stop(
                self,
                "You are spent. The work will keep; rest before you go on.",
            );
        }
        self.player_mut().stamina -= due as i32;
        self.toiling = true;
        // A digger alongside does half as much again.
        let step = 1 + self.digger_lends(task.job);
        self.make_noise(at, task.loudness, task.sound, ActorId::PLAYER, true, events);
        if let Some(id) = task.target {
            self.structures[id.0 as usize].work_done = done + step;
            if done + step >= total {
                self.task = None;
                self.finish_job(id, task.job, events);
            }
        } else if let Job::DigGround { at, .. } = task.job {
            if done + step >= total {
                self.task = None;
                self.finish_dig(at, events);
            } else {
                self.task = Some(Task {
                    job: Job::DigGround {
                        at,
                        done: done + step,
                        total,
                    },
                    ..task
                });
            }
        }
        cost::WAIT
    }

    /// Lays the work down. Costs nothing.
    pub(crate) fn stop_task(&mut self, events: &mut Vec<Event>) -> u32 {
        if let Some(task) = self.task.take() {
            events.push(Event::Message(match task.target {
                Some(id) => {
                    let st = self.structure(id);
                    format!(
                        "You stop {}: {} of {} turns done.",
                        task.job.doing(),
                        st.work_done,
                        st.work_total
                    )
                }
                None if matches!(task.job, Job::Ritual { .. }) => {
                    crate::ritual::line("stop").into()
                }
                None if matches!(task.job, Job::DigGround { .. }) => {
                    crate::dig::words().stop.clone()
                }
                None => "You get up.".to_string(),
            }));
        }
        cost::FREE
    }

    /// Whether what just happened takes the looter's mind off the work.
    pub(crate) fn interrupt_task(&mut self, events: &mut Vec<Event>) {
        let failed = std::mem::take(&mut self.light_failed);
        if self.task.is_none() {
            return;
        }
        let why = events.iter().find_map(|e| match e {
            Event::Spotted(_) => Some("You have been seen."),
            Event::Attack(_) => Some("You are attacked."),
            Event::Heard(_) => Some("You stop to listen."),
            _ => None,
        });
        // Nobody knocks a prop out for the quiet of it: that work goes
        // on until the blows land.
        let desperate = self.task.is_some_and(|t| t.job.desperate());
        let why = why.filter(|w| !desperate || *w == "You are attacked.");
        let why = why.or_else(|| {
            self.hunter_in_view()
                .filter(|_| !desperate)
                .map(|_| "Something is coming for you.")
        });
        let why = why.or_else(|| {
            let health = &self.player().health;
            (health.is_down() || health.is_bleeding()).then_some("You are bleeding.")
        });
        // Work does not go on in the dark once the light has failed
        // (resting does).
        let resting = self.task.is_some_and(|t| t.job == Job::Rest);
        let why = why.or_else(|| {
            let here = self.player().pos;
            (failed
                && !resting
                && self.carried_light().is_none()
                && !self.corpse_light()
                && self.ambient_light(here.level) == 0)
                .then_some("Your light is out.")
        });
        if let Some(why) = why {
            let job = self.task.take().map(|t| t.job);
            events.push(Event::Message(match job {
                Some(Job::Ritual { .. }) => format!("{why} {}", crate::ritual::line("stop")),
                Some(Job::Rest) => format!("{why} You are on your feet."),
                _ => format!("{why} You leave the work where it is."),
            }));
        }
    }

    pub(crate) fn finish_job(&mut self, id: StructureId, job: Job, events: &mut Vec<Event>) {
        if job == Job::BreakProp {
            return self.bring_down(id, events);
        }
        if job == Job::SetSeal {
            return self.seal_finished(id, events);
        }
        if job == Job::BreakPillar {
            return self.pillar_broken(id, events);
        }
        if job == Job::BreakAnchor {
            return self.anchor_broken(id, events);
        }
        if job == Job::StrikeChains {
            return self.chains_struck(id, events);
        }
        let at = self.structure(id).pos;
        self.structures[id.0 as usize].state = OpenState::Open;
        let (sound, loudness, text) = match job {
            Job::PryLid => (
                Sound::StoneLid,
                din::CROWBAR,
                "The lid grinds aside and tips to the floor.",
            ),
            Job::LiftGate => (
                Sound::GateLift,
                din::GATE,
                "The portcullis comes up, shrieking in its grooves, and you jam it there.",
            ),
            Job::BreakCapstone => (
                Sound::CapstoneCrack,
                din::PICKAXE,
                "The capstone splits and falls inward. Cold air comes up out of the dark.",
            ),
            Job::PryCapstone => (
                Sound::StoneLid,
                din::CROWBAR,
                "The capstone tips out of its seat and slides aside.",
            ),
            Job::LiftSlab => (
                Sound::StoneLid,
                din::GATE,
                "The slab comes up a hand at a time, and you wedge it in its slot with broken stone. The doorway is open.",
            ),
            Job::LiftVault => (
                Sound::GateLift,
                din::GATE,
                "The grate comes up against the weight of everything hung on it, a finger at a time, and you jam it there.",
            ),
            Job::BreakWall if self.structure(id).kind == StructureKind::VaultSeal => (
                Sound::WallBreak,
                din::PICKAXE,
                "The stone door cracks across and comes down in three pieces. The vault is open, and everything in the barrow has heard it.",
            ),
            Job::BreakWall => (
                Sound::WallBreak,
                din::PICKAXE,
                "The bricks give all at once. There is a way through.",
            ),
            Job::ClearRubble => (
                Sound::RubbleFall,
                din::CAVE_IN - 3,
                "The last of the rubble is out of the way.",
            ),
            Job::DigOut => (
                Sound::ShovelDig,
                din::SHOVEL,
                "Your shovel rings on stone: the lintel. The way in is open.",
            ),
            Job::DigGrave => (
                Sound::ShovelDig,
                din::SHOVEL,
                crate::remains::words().dug.as_str(),
            ),
            Job::Rest
            | Job::DigGround { .. }
            | Job::BreakProp
            | Job::Make
            | Job::Outdoors { .. }
            | Job::Ritual { .. }
            | Job::SetSeal
            | Job::BreakPillar
            | Job::BreakAnchor
            | Job::StrikeChains => return,
        };
        self.make_noise(at, loudness, sound, ActorId::PLAYER, true, events);
        events.push(Event::Message(text.into()));
        if matches!(job, Job::BreakWall | Job::BreakCapstone) {
            self.cairn_damage(at, events);
        }
        if job == Job::DigOut {
            self.mark_dug_entrance(at, events);
        }
        if matches!(job, Job::BreakWall | Job::ClearRubble | Job::DigOut) {
            self.shake_the_roof(at, events);
        }
        if self.structure(id).kind == StructureKind::KeepersSeal {
            return self.seal_broken(id, events);
        }
        self.spring_attached(id, events);
        self.vault_forced(id);
        if matches!(job, Job::PryLid | Job::DigGrave) {
            self.story.opened += 1;
            self.unseal(id, events, true);
            if let Some(storage) = self.structure(id).container {
                events.push(Event::ContainerOpened(storage));
            }
            // Lifting the lid of a tomb is touching the goods of the dead.
            self.disturb(at, events);
        }
    }

    /// Breaking and digging where the roof is bad may bring more of it
    /// down: on the far side of the work, never between the looter and
    /// the way they came.
    fn shake_the_roof(&mut self, at: GridPos, events: &mut Vec<Event>) {
        let chance = self.theme_rules_at(at).map_or(0, |r| r.collapse_chance);
        if chance == 0 || !self.play_rng.percent(chance) {
            return;
        }
        let from = self.player().pos;
        let beyond = at.offset((at.x - from.x).signum(), (at.y - from.y).signum());
        let clear = beyond != at
            && self.levels[beyond.level]
                .cell(beyond.x, beyond.y)
                .is_some_and(|c| c.tile.is_walkable() && !c.has_entities())
            && self.actor_at(beyond).is_none();
        if !clear {
            return;
        }
        let rubble = self.spawn_structure(StructureKind::Rubble, beyond);
        self.structures[rubble.0 as usize].base_turns = 120;
        self.make_noise(
            beyond,
            din::CAVE_IN,
            Sound::RubbleFall,
            ActorId::PLAYER,
            true,
            events,
        );
        events.push(Event::Message(
            "The work has shaken something loose. More of the roof comes down beyond, and the way on is choked with rubble."
                .into(),
        ));
        self.refresh_sight();
    }

    // ---- rope ------------------------------------------------------------

    /// The shaft a foot belongs to: straight up, through however many
    /// levels the hole goes.
    pub(crate) fn shaft_over(&self, foot: GridPos) -> Option<StructureId> {
        (0..foot.level).rev().find_map(|level| {
            self.levels[level]
                .cell(foot.x, foot.y)?
                .structures
                .iter()
                .copied()
                .find(|s| self.structure(*s).kind == StructureKind::Shaft)
        })
    }

    /// Where a shaft comes out below: at its foot if one is marked
    /// further down, else on the level under it.
    pub(crate) fn shaft_foot(&self, top: GridPos) -> GridPos {
        (top.level + 1..self.levels.len())
            .find(|level| {
                self.levels[*level].cell(top.x, top.y).is_some_and(|c| {
                    c.structures
                        .iter()
                        .any(|s| self.structure(*s).kind == StructureKind::ShaftFoot)
                })
            })
            .map_or(GridPos::new(top.level + 1, top.x, top.y), |level| {
                GridPos::new(level, top.x, top.y)
            })
    }

    /// Parts a tied rope: gnawed through, it falls to the foot of the
    /// shaft in two lengths that can be spliced.
    pub(crate) fn cut_rope(&mut self, id: StructureId) {
        let top = match self.structure(id).kind {
            StructureKind::Shaft => Some(id),
            StructureKind::ShaftFoot => self.shaft_over(self.structure(id).pos),
            _ => None,
        };
        if let Some(top) = top {
            if let Some(rope) = self.structures[top.0 as usize].rope.take() {
                // It comes down the shaft in two lengths, to be spliced.
                self.destroy_item(rope);
                let foot = self.shaft_foot(self.structure(top).pos);
                if self.levels.get(foot.level).is_some() && self.is_passable(foot) {
                    self.spawn_item(ItemKind::PartedRope, ItemLocation::Ground(foot));
                }
            }
        }
    }

    /// Whether a rope hangs where the looter could climb it: at a shaft,
    /// or at the foot of one.
    pub fn rope_at(&self, id: StructureId) -> bool {
        let st = self.structure(id);
        match st.kind {
            StructureKind::Shaft => st.rope.is_some(),
            StructureKind::ShaftFoot => self
                .shaft_over(st.pos)
                .is_some_and(|top| self.structure(top).rope.is_some()),
            _ => false,
        }
    }

    /// Carrying enough that a climb is hard work: over the carry limit.
    pub fn is_loaded(&self) -> bool {
        self.burden() >= crate::carry::Burden::Burdened
    }

    pub(crate) fn tie_rope(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let mut fail = |text: &str| {
            events.push(Event::Message(text.to_string()));
            cost::FREE
        };
        if st.kind != StructureKind::Shaft || st.rope.is_some() {
            return fail("There is nothing there to tie a rope to.");
        }
        if !self.player().pos.is_adjacent(st.pos) {
            return fail("You can't reach that.");
        }
        let Some((rope, _)) = self.best_tool(ItemKind::Rope) else {
            return fail("You have no rope.");
        };
        let at = st.pos;
        // The deep is the bottom: what looks like a way further down
        // there goes nowhere.
        if self.deep_level() == Some(at.level) {
            return fail(&crate::depths::words().shaft_blind);
        }
        self.detach(rope);
        self.items[rope.0 as usize].location = ItemLocation::Gone;
        self.structures[id.0 as usize].rope = Some(rope);
        self.make_noise(
            at,
            din::ROPE,
            Sound::RopeDrop,
            ActorId::PLAYER,
            true,
            events,
        );
        events.push(Event::Message(
            "You tie the rope off and let it down. It does not go taut: there is a floor \
             down there."
                .into(),
        ));
        TIE_ROPE
    }

    pub(crate) fn untie_rope(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let (kind, at) = (st.kind, st.pos);
        let Some(rope) = st.rope.filter(|_| kind == StructureKind::Shaft) else {
            events.push(Event::Message("There is no rope there.".into()));
            return cost::FREE;
        };
        if !self.player().pos.is_adjacent(at) {
            events.push(Event::Message("You can't reach that.".into()));
            return cost::FREE;
        }
        self.structures[id.0 as usize].rope = None;
        let here = self.player().pos;
        let stowed = self
            .player_bag()
            .is_some_and(|bag| self.move_to_container(rope, bag, None));
        if !stowed {
            self.reattach(rope, ItemLocation::Ground(here), None);
        }
        events.push(Event::Message(
            if stowed {
                "You haul the rope up and coil it into your pack."
            } else {
                "You haul the rope up. It will not fit in your pack, and lies at your feet."
            }
            .into(),
        ));
        UNTIE_ROPE
    }

    /// Down a roped shaft, or up from its foot.
    /// Where a climb at a shaft comes out: at its foot going down, or on
    /// free ground beside the lip going up.
    pub(crate) fn climb_arrival(&self, kind: StructureKind, at: GridPos) -> Option<GridPos> {
        if kind == StructureKind::Shaft {
            let foot = self.shaft_foot(at);
            (self.levels.get(foot.level).is_some()
                && self.is_passable(foot)
                && self.actor_at(foot).is_none())
            .then_some(foot)
        } else {
            // Out at the lip: the nearest free ground beside the hole.
            let top = self
                .shaft_over(at)
                .map_or(GridPos::new(at.level - 1, at.x, at.y), |s| {
                    self.structure(s).pos
                });
            [
                Dir8::S,
                Dir8::N,
                Dir8::E,
                Dir8::W,
                Dir8::SE,
                Dir8::SW,
                Dir8::NE,
                Dir8::NW,
            ]
            .into_iter()
            .map(|d| {
                let (dx, dy) = d.delta();
                top.offset(dx, dy)
            })
            .find(|p| self.is_passable(*p) && self.actor_at(*p).is_none())
        }
    }

    pub(crate) fn climb(&mut self, id: StructureId, events: &mut Vec<Event>) -> u32 {
        let st = self.structure(id);
        let (kind, at) = (st.kind, st.pos);
        let mut fail = |text: &str| {
            events.push(Event::Message(text.to_string()));
            cost::FREE
        };
        let here = self.player().pos;
        if !(here == at || here.is_adjacent(at)) {
            return fail("You can't reach that.");
        }
        if !self.rope_at(id) {
            return fail(match kind {
                StructureKind::ShaftFoot => "No rope hangs here. There is no climbing that.",
                _ => "There is no rope to climb.",
            });
        }
        if self.held_by().is_some() {
            return fail("Not while something has hold of you.");
        }
        // A block and tackle hauls the pack on the rope, after or before.
        let hauled = self.is_loaded() && self.carried_count(ItemKind::BlockAndTackle) > 0;
        if self.burden() >= crate::carry::Burden::Overloaded && !hauled {
            return fail("Not under this load. The rope would hold; your arms would not.");
        }
        let loaded = self.is_loaded() && !hauled;
        let effort = if loaded { 2 } else { 1 };
        if self.player().stamina < effort {
            return fail("You are too spent to trust your arms on a rope. Rest first.");
        }
        let down = kind == StructureKind::Shaft;
        let arrival = self.climb_arrival(kind, at);
        let Some(arrival) = arrival else {
            return fail("Something is in the way at the other end.");
        };
        self.player_mut().stamina -= effort;
        self.toiling = true;
        self.make_noise(
            here,
            din::CLIMB,
            Sound::RopeClimb,
            ActorId::PLAYER,
            true,
            events,
        );
        self.player_mut().pos = arrival;
        events.push(Event::LevelChanged { down });
        events.push(Event::Message(
            match (down, loaded) {
                _ if hauled => {
                    "You hang the block and tackle off the rope and climb light; the load follows on the line."
                }
                (true, false) => "You go down the rope hand under hand.",
                (true, true) => "You go down the rope slowly, the pack dragging at you.",
                (false, false) => "You climb the rope and haul yourself over the lip.",
                (false, true) => {
                    "You climb with the pack dragging at you, and lie a moment at the top."
                }
            }
            .into(),
        ));
        self.glance_about(events);
        if loaded || hauled {
            CLIMB * 2
        } else {
            CLIMB
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::entity::EquipSlot;
    use crate::world::{Interaction, InteractionTarget};

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    /// A corridor with something in the way two tiles east of the looter.
    fn blocked_by(kind: StructureKind, background: Background) -> (World, StructureId) {
        let rows: &[&str] = &["########", "#@.....#", "########"];
        let mut w = World::from_rows(rows, background, 3);
        let id = w.spawn_structure(kind, at(2, 1));
        w.refresh_sight();
        (w, id)
    }

    fn give(w: &mut World, kind: ItemKind) -> ItemId {
        let bag = w.player_bag().expect("a bag");
        w.spawn_item(kind, ItemLocation::Container(bag))
            .expect("room in the bag")
    }

    /// Takes away every tool the background came with.
    fn strip_tools(w: &mut World) {
        for id in w.carried_items() {
            if matches!(
                w.item(id).kind,
                ItemKind::Pickaxe
                    | ItemKind::Shovel
                    | ItemKind::Crowbar
                    | ItemKind::Rope
                    | ItemKind::Mace
                    | ItemKind::TwoHandedMace
            ) {
                w.destroy_item(id);
            }
        }
    }

    fn work(w: &mut World, id: StructureId, job: Job) -> Vec<Event> {
        let mut events = w.perform(Action::Interact(
            InteractionTarget::Structure(id),
            Interaction::Work(job),
        ));
        let mut guard = 0;
        while w.task().is_some() {
            events.extend(w.perform(Action::Continue));
            guard += 1;
            assert!(guard < 10_000, "the work never ends");
        }
        events
    }

    #[test]
    fn a_torch_is_put_out_for_long_work_by_daylight_and_not_below() {
        for (level, burns) in [(0, false), (1, true)] {
            let (mut w, id) = blocked_by(StructureKind::Capstone, Background::Gravedigger);
            let hand = ItemLocation::Equipped(crate::entity::EquipSlot::OffHand);
            if let Some(held) = w.player().equipment[EquipSlot::OffHand.index()] {
                w.destroy_item(held);
            }
            let torch = w.spawn_item(ItemKind::Torch, hand).unwrap();
            w.items[torch.0 as usize].lit = true;
            if level == 0 {
                w.levels[0] = w.levels[1].clone();
                w.player_mut().pos.level = 0;
                w.structures[id.0 as usize].pos.level = 0;
            }
            w.refresh_sight();
            assert_eq!(w.lit_carried().len(), 1);
            w.perform(Action::Interact(
                InteractionTarget::Structure(id),
                Interaction::Work(Job::BreakCapstone),
            ));
            assert!(w.task().is_some(), "the work is on");
            assert_eq!(!w.lit_carried().is_empty(), burns, "on level {level}");
        }
    }

    /// Works, resting whenever spent, until the thing is open.
    fn work_through(w: &mut World, id: StructureId, job: Job) {
        for _ in 0..200 {
            work(w, id, job);
            if w.structure(id).state == OpenState::Open {
                return;
            }
            w.perform(Action::Rest);
            while w.task().is_some() {
                w.perform(Action::Continue);
            }
        }
        panic!("never got through");
    }

    #[test]
    fn every_obstacle_has_its_tool_and_no_way_past_without_it() {
        let table = [
            (
                StructureKind::Capstone,
                Job::BreakCapstone,
                ItemKind::Pickaxe,
            ),
            (StructureKind::Capstone, Job::PryCapstone, ItemKind::Crowbar),
            (
                StructureKind::BrickedWall,
                Job::BreakWall,
                ItemKind::Pickaxe,
            ),
            (StructureKind::Rubble, Job::ClearRubble, ItemKind::Shovel),
            (StructureKind::Rubble, Job::ClearRubble, ItemKind::Pickaxe),
            (StructureKind::BuriedEntrance, Job::DigOut, ItemKind::Shovel),
        ];
        for (kind, job, tool) in table {
            let (mut w, id) = blocked_by(kind, Background::Warrior);
            strip_tools(&mut w);
            let target = InteractionTarget::Structure(id);
            // Nothing to do it with: no verb, no way through, a reason.
            assert!(w.jobs_for(id).is_empty(), "{kind:?} without a tool");
            assert!(!w
                .interactions_at(at(2, 1))
                .iter()
                .any(|(_, i)| matches!(i, Interaction::Work(_))));
            let events = w.perform(Action::Move(Dir8::E));
            assert_eq!(w.player().pos, at(1, 1));
            assert!(events.iter().any(|e| matches!(e, Event::Message(_))));
            let events = w.perform(Action::Interact(target, Interaction::Work(job)));
            assert_eq!(w.turn(), 0, "refused work costs nothing");
            assert!(w.task().is_none() && !events.is_empty());
            // With it: the verb is offered and the work gets through.
            give(&mut w, tool);
            assert!(w.jobs_for(id).contains(&job), "{kind:?} with {tool:?}");
            assert!(w
                .interactions_at(at(2, 1))
                .contains(&(target, Interaction::Work(job))));
            work_through(&mut w, id, job);
            assert!(w.is_passable(at(2, 1)));
            w.perform(Action::Move(Dir8::E));
            assert_eq!(w.player().pos, at(2, 1));
        }
    }

    #[test]
    fn lids_and_gates_yield_to_bare_hands_and_sooner_to_a_crowbar() {
        for (kind, job) in [
            (StructureKind::Sarcophagus, Job::PryLid),
            (StructureKind::Portcullis, Job::LiftGate),
        ] {
            let (mut w, id) = blocked_by(kind, Background::Warrior);
            strip_tools(&mut w);
            assert_eq!(w.jobs_for(id), vec![job]);
            let bare = w.task_chance(job);
            give(&mut w, ItemKind::Crowbar);
            assert!(w.task_chance(job) > bare);
            assert!(w
                .task_modifiers(job)
                .iter()
                .any(|m| m.label == "crowbar" && m.value == 2));
            work_through(&mut w, id, job);
            assert_eq!(w.structure(id).state, OpenState::Open);
        }
        // A grate is seen through, and heard through; bricks are neither.
        let (w, _) = blocked_by(StructureKind::Portcullis, Background::Thief);
        assert!(!w.is_passable(at(2, 1)) && !w.blocks_sight(at(2, 1)));
        let (w, _) = blocked_by(StructureKind::BrickedWall, Background::Thief);
        assert!(!w.is_passable(at(2, 1)) && w.blocks_sight(at(2, 1)));
    }

    #[test]
    fn the_opening_check_sets_the_length_of_the_work() {
        let mut seen = std::collections::HashSet::new();
        for seed in 0..40 {
            let rows: &[&str] = &["########", "#@.....#", "########"];
            let mut w = World::from_rows(rows, Background::Gravedigger, seed);
            let id = w.spawn_structure(StructureKind::Capstone, at(2, 1));
            let events = w.perform(Action::Interact(
                InteractionTarget::Structure(id),
                Interaction::Work(Job::BreakCapstone),
            ));
            let roll = events
                .iter()
                .find_map(|e| match e {
                    Event::Check(c) => Some(c.clone()),
                    _ => None,
                })
                .expect("an opening check");
            let total = w.structure(id).work_total;
            let expect = if roll.critical {
                60
            } else if roll.success {
                120 * (10 - roll.degrees.min(5)) / 10
            } else {
                180
            };
            assert_eq!(total, expect);
            assert_eq!(w.structure(id).work_done, 1);
            seen.insert(total);
        }
        assert!(seen.len() >= 3, "durations seen: {seen:?}");
    }

    #[test]
    fn work_stops_when_something_comes_and_is_kept() {
        let rows: &[&str] = &["############", "#..@......b#", "############"];
        let mut w = World::from_rows(rows, Background::Gravedigger, 5);
        let id = w.spawn_structure(StructureKind::Rubble, at(2, 1));
        let walker = w.find(crate::actor::ActorKind::BoneWalker);
        w.perform(Action::Interact(
            InteractionTarget::Structure(id),
            Interaction::Work(Job::ClearRubble),
        ));
        let total = w.structure(id).work_total;
        assert!(w.task().is_some());
        for _ in 0..10 {
            w.perform(Action::Continue);
        }
        let done = w.structure(id).work_done;
        assert_eq!(done, 11);
        // The walker stands and makes itself heard. The looter stops.
        let mut events = Vec::new();
        w.start_hunting(walker, false, &mut events);
        let mut events = Vec::new();
        for _ in 0..30 {
            events.extend(w.perform(Action::Continue));
            if w.task().is_none() {
                break;
            }
        }
        assert!(w.task().is_none(), "{events:?}");
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Message(m) if m.contains("leave the work"))));
        assert!(w.structure(id).work_done < total);
        // Later, with the thing dealt with, the work is where it was left
        // and no new check is made.
        w.actors[walker.0 as usize].alive = false;
        let kept = w.structure(id).work_done;
        assert!(kept >= done);
        let events = w.perform(Action::Interact(
            InteractionTarget::Structure(id),
            Interaction::Work(Job::ClearRubble),
        ));
        assert!(!events.iter().any(|e| matches!(e, Event::Check(_))));
        assert_eq!(w.structure(id).work_total, total);
        assert_eq!(w.structure(id).work_done, kept + 1);
        // Any other act lays the work down.
        w.perform(Action::Wait);
        assert!(w.task().is_none());
    }

    #[test]
    fn work_stops_when_the_light_burns_out_in_the_dark() {
        let (mut w, id) = blocked_by(StructureKind::BrickedWall, Background::Gravedigger);
        let (torch, what) = w.light_command().expect("something to light");
        w.perform(Action::Interact(InteractionTarget::Item(torch), what));
        assert!(w.item(torch).lit);
        w.items[torch.0 as usize].fuel = 3;
        let events = work(&mut w, id, Job::BreakWall);
        let said: Vec<&str> = events
            .iter()
            .filter_map(|e| match e {
                Event::Message(m) => Some(m.as_str()),
                _ => None,
            })
            .collect();
        assert!(
            said.iter().any(|m| m.contains("Your light is out.")),
            "{said:?}"
        );
        assert_ne!(w.structure(id).state, OpenState::Open);
        assert!(w.carried_light().is_none());
    }

    #[test]
    fn work_costs_stamina_spread_over_its_turns_and_stops_when_spent() {
        let (mut w, id) = blocked_by(StructureKind::BrickedWall, Background::Gravedigger);
        let before = w.player().stamina;
        work(&mut w, id, Job::BreakWall);
        let rating = w.player().character.skill(Skill::Stamina) as u32;
        let cost = (12 * (10 - (rating - 1))).div_ceil(10) as i32;
        if w.structure(id).state == OpenState::Open {
            assert_eq!(w.player().stamina, before - cost);
        } else {
            assert_eq!(w.player().stamina, 0);
        }
        // Toil does not rest: nothing came back while working.
        assert!(w.player().stamina <= before - cost.min(before));
        // Rest brings it back, a point every five turns, and ends itself.
        w.player_mut().stamina = 0;
        w.perform(Action::Rest);
        let mut turns = 1;
        while w.task().is_some() {
            w.perform(Action::Continue);
            turns += 1;
        }
        let pool = w.player().stamina_max();
        assert_eq!(w.player().stamina, pool);
        assert!((pool * 5 - 5..=pool * 5 + 5).contains(&turns), "{turns}");
    }

    #[test]
    fn the_pace_trades_time_for_odds() {
        let (mut w, id) = blocked_by(StructureKind::Capstone, Background::Gravedigger);
        let usual = w.task_chance(Job::BreakCapstone);
        w.perform(Action::SetPace(Pace::Careful));
        assert_eq!(w.turn(), 0);
        assert!(w.task_chance(Job::BreakCapstone) > usual);
        w.perform(Action::Interact(
            InteractionTarget::Structure(id),
            Interaction::Work(Job::BreakCapstone),
        ));
        let careful = w.structure(id).work_total;
        assert!(
            [120, 240, 216, 192, 168, 144, 360].contains(&careful),
            "{careful}"
        );
        w.perform(Action::SetPace(Pace::Hasty));
        assert!(w.task_chance(Job::BreakCapstone) < usual);
        // In a fight there is no choosing.
        w.fight_on = true;
        assert_eq!(w.pace(), Pace::Usual);
        assert_eq!(w.task_chance(Job::BreakCapstone), usual);
    }

    #[test]
    fn working_blind_is_harder() {
        let (mut w, _) = blocked_by(StructureKind::Capstone, Background::Gravedigger);
        assert!(w
            .task_modifiers(Job::BreakCapstone)
            .iter()
            .any(|m| m.label == "darkness" && m.value == -3));
        let torch = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Torch)
            .expect("a torch");
        w.perform(Action::MoveItem(
            torch,
            crate::action::ItemDest::Equip(EquipSlot::OffHand),
        ));
        w.perform(Action::Interact(
            InteractionTarget::Item(torch),
            Interaction::Light,
        ));
        assert!(!w
            .task_modifiers(Job::BreakCapstone)
            .iter()
            .any(|m| m.label == "darkness"));
    }

    #[test]
    fn a_pickaxe_is_heard_far_off_and_a_shovel_is_not() {
        let rows: &[&str] = &["#############", "#..@...b....#", "#############"];
        for (kind, job, hears) in [
            (StructureKind::Capstone, Job::BreakCapstone, true),
            (StructureKind::BuriedEntrance, Job::DigOut, false),
        ] {
            let mut w = World::from_rows(rows, Background::Gravedigger, 2);
            let id = w.spawn_structure(kind, at(2, 1));
            let sleeper = w.find(crate::actor::ActorKind::BoneWalker);
            w.perform(Action::Interact(
                InteractionTarget::Structure(id),
                Interaction::Work(job),
            ));
            let roused = w.actor(sleeper).mind.state != crate::ai::State::Dormant;
            assert_eq!(roused, hears, "{job:?}");
        }
    }

    #[test]
    fn the_field_has_a_mound_for_the_pickaxe_the_shovel_and_the_rope() {
        use crate::gen::MoundState;
        let cases = [
            (
                MoundState::Sealed,
                ItemKind::Pickaxe,
                Some(Job::BreakCapstone),
            ),
            (MoundState::Buried, ItemKind::Shovel, Some(Job::DigOut)),
            (MoundState::Collapsed, ItemKind::Rope, None),
        ];
        for (state, tool, job) in cases {
            let warrior = Background::Warrior;
            let mut w = World::new_practice(7, "Tester", warrior.character(), Some(warrior));
            w.no_wandering = true;
            for actor in w.actors.iter_mut().skip(1) {
                actor.alive = false;
            }
            let entrance = w
                .mounds
                .iter()
                .find(|(_, s)| *s == state)
                .map(|(at, _)| *at)
                .unwrap_or_else(|| panic!("no {state:?} mound in the field"));
            assert_eq!(w.mound_at(entrance), Some((state, false)));
            let outside = entrance.offset(0, 1);
            w.player_mut().pos = outside;
            w.refresh_sight();
            strip_tools(&mut w);
            // Without the tool there is no way in, and nothing to try.
            w.perform(Action::Move(Dir8::N));
            assert_eq!(w.player().pos, outside, "{state:?} without {tool:?}");
            assert!(!w.interactions_at(entrance).iter().any(|(_, i)| matches!(
                i,
                Interaction::Work(_) | Interaction::TieRope | Interaction::Climb
            )));
            // With it there is.
            give(&mut w, tool);
            let blocker = w.levels[0].cell(entrance.x, entrance.y).unwrap().structures[0];
            match job {
                Some(job) => {
                    work_through(&mut w, blocker, job);
                    assert_eq!(w.mound_at(entrance), Some((state, true)));
                    w.perform(Action::Move(Dir8::N));
                }
                None => {
                    let target = InteractionTarget::Structure(blocker);
                    w.perform(Action::Interact(target, Interaction::TieRope));
                    w.perform(Action::Interact(target, Interaction::Climb));
                }
            }
            assert_eq!(w.player().pos.level, 1, "{state:?} with {tool:?}");
        }
        // The plundered mound stands open, with little left in it.
        let w = World::new_demo(7);
        let (at, _) = w
            .mounds
            .iter()
            .find(|(_, s)| *s == MoundState::Plundered)
            .expect("a plundered mound");
        assert!(w.is_passable(*at));
    }

    #[test]
    fn a_rope_is_the_way_down_a_shaft_and_back() {
        let mut w = World::new_demo(11);
        let top = GridPos::new(0, 30, 30);
        let shaft = w.spawn_structure(StructureKind::Shaft, top);
        let foot_at = GridPos::new(1, 30, 30);
        for y in 29..=31 {
            for x in 29..=31 {
                w.levels[1].set_tile(x, y, crate::tile::Tile::StoneFloor { variant: 0 });
            }
        }
        let foot = w.spawn_structure(StructureKind::ShaftFoot, foot_at);
        w.player_mut().pos = GridPos::new(0, 30, 31);
        w.refresh_sight();
        strip_tools(&mut w);
        let target = InteractionTarget::Structure(shaft);
        // No rope: no walking onto it, no climbing, nothing offered.
        w.perform(Action::Move(Dir8::N));
        assert_eq!(w.player().pos, GridPos::new(0, 30, 31));
        let offered = w.interactions_at(top);
        assert!(!offered.contains(&(target, Interaction::TieRope)));
        w.perform(Action::Interact(target, Interaction::Climb));
        assert_eq!(w.player().pos.level, 0);
        // With one: tie it, and it is out of the pack and on the shaft.
        let rope = give(&mut w, ItemKind::Rope);
        assert!(w
            .interactions_at(top)
            .contains(&(target, Interaction::TieRope)));
        w.perform(Action::Interact(target, Interaction::TieRope));
        assert!(!w.carried_items().contains(&rope));
        assert!(w.rope_at(shaft) && w.rope_at(foot));
        let before = w.turn();
        w.perform(Action::Interact(target, Interaction::Climb));
        assert_eq!(w.player().pos, foot_at);
        assert_eq!(w.turn() - before, 10);
        // The rope stays where it is tied. Up again, and out beside the hole.
        w.perform(Action::Move(Dir8::E));
        w.perform(Action::Move(Dir8::W));
        assert_eq!(w.player().pos, foot_at);
        w.perform(Action::Interact(
            InteractionTarget::Structure(foot),
            Interaction::Climb,
        ));
        assert_eq!(w.player().pos, GridPos::new(0, 30, 31));
        // A full pack makes the climb twice the work.
        while !w.is_loaded() {
            give(&mut w, ItemKind::Amphora);
        }
        let (before, stamina) = (w.turn(), w.player().stamina);
        w.perform(Action::Interact(target, Interaction::Climb));
        assert_eq!(w.turn() - before, 20);
        assert_eq!(w.player().stamina, stamina - 2);
        w.perform(Action::Interact(
            InteractionTarget::Structure(foot),
            Interaction::Climb,
        ));
        // Taken up again, the rope is the looter's, and the way is shut.
        let bag = w.player_bag().expect("a bag");
        for (i, _, _) in w.container(bag).items() {
            if w.item(i).kind == ItemKind::Shovel {
                w.destroy_item(i);
            }
        }
        w.perform(Action::Interact(target, Interaction::Untie));
        assert!(w.carried_items().contains(&rope));
        assert!(!w.rope_at(foot));
    }
}
