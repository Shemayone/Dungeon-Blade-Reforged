//! What creatures know and what they do about it.
//!
//! Every creature is in one [`State`]. Sound and sight move it between
//! them: a creature that hears something walks to the sound, not to the
//! looter, and hunts only what it has seen.

use crate::action::cost;
use crate::actor::{ActorId, ActorKind};
use crate::check::{self, Modifier};
use crate::entity::{ItemKind, OpenState, StructureKind, Stuck};
use crate::geom::{Dir8, GridPos};
use crate::noise::{self, loud, Distance, NoiseMap, Passage, Sound};
use crate::path;
use crate::rules::Skill;
use crate::schedule::TURN;
use crate::world::{Event, World};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum State {
    /// Lying still. Sees nothing; a sound of 5 wakes it.
    Dormant,
    /// Awake with nothing in mind. Vermin wander.
    #[default]
    Idle,
    /// Walking its round.
    Patrolling,
    /// Standing at a post. Sounds do not move it.
    Guarding,
    /// Walking to a sound.
    Investigating,
    /// After the looter.
    Hunting,
    /// Running from the looter.
    Fleeing,
    /// Going back to where it belongs.
    Returning,
}

/// Turns a hunter keeps looking after losing sight of the looter.
pub const GIVE_UP_TURNS: u64 = 30;
/// Turns an investigator stays at the spot.
pub const LINGER_TURNS: u64 = 60;
/// Turns out of sight before a broken creature stops running.
pub const FLEE_TURNS: u64 = 100;
/// Turns a successful Stealth check holds against one creature.
pub const UNNOTICED_TURNS: u64 = 20;
/// How close something must come before a guard leaves its post.
pub const GUARD_RADIUS: u32 = 3;
/// How far the dead are woken when their goods are touched.
pub const DISTURB_RADIUS: u32 = 4;
/// How close a shambler is smelled.
pub const SMELL_RADIUS: u32 = 3;
/// Most nodes a creature's pathfinding may expand before it gives up.
pub const PATH_LIMIT: usize = 2000;

impl State {
    /// The loudness that gets this listener's attention, if any does.
    pub fn hearing(self) -> Option<i32> {
        match self {
            Self::Dormant => Some(5),
            Self::Idle | Self::Patrolling | Self::Returning => Some(2),
            Self::Investigating | Self::Hunting => Some(1),
            Self::Guarding | Self::Fleeing => None,
        }
    }

    /// What a sneaking looter's Stealth is rolled against. `None` for
    /// a hunter, which cannot be sneaked past while it can see.
    pub fn alertness(self) -> Option<i32> {
        match self {
            Self::Dormant => Some(8),
            Self::Idle | Self::Returning => Some(10),
            Self::Patrolling | Self::Investigating => Some(12),
            Self::Guarding => Some(14),
            Self::Hunting | Self::Fleeing => None,
        }
    }

    /// True for a creature that has not noticed the looter.
    pub fn is_unaware(self) -> bool {
        !matches!(self, Self::Hunting | Self::Fleeing)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Dormant => "dormant",
            Self::Idle => "idle",
            Self::Patrolling => "patrolling",
            Self::Guarding => "guarding",
            Self::Investigating => "investigating",
            Self::Hunting => "hunting",
            Self::Fleeing => "fleeing",
            Self::Returning => "returning",
        }
    }
}

/// A creature's state and what it knows.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Mind {
    pub state: State,
    /// What it does when nothing is going on.
    pub rest: State,
    /// Its post or tomb.
    pub home: GridPos,
    /// The round it walks when patrolling, and the next stop on it.
    pub route: Vec<GridPos>,
    pub leg: usize,
    /// Where it last saw or heard something.
    pub last_known: Option<GridPos>,
    /// How loud the sound it is following was when it heard it.
    pub heard: i32,
    /// Clock time at which it last saw the looter.
    pub seen_at: u64,
    /// Clock time at which it reached the spot it is investigating.
    pub arrived_at: Option<u64>,
    /// Clock time until which the looter's last Stealth success holds.
    pub unnoticed_until: u64,
}

impl Mind {
    pub fn new(rest: State, home: GridPos) -> Self {
        Self {
            state: rest,
            rest,
            home,
            ..Self::default()
        }
    }
}

impl ActorKind {
    /// What this kind does when left alone.
    pub fn rest_state(self) -> State {
        match self {
            Self::BoneWalker
            | Self::MaskedDead
            | Self::StoneWarden
            | Self::Wight
            | Self::BarrowHound
            | Self::BarrowBowman
            | Self::CairnWalker
            | Self::Oathman => State::Dormant,
            _ => State::Idle,
        }
    }

    /// True for creatures with hands for a door.
    pub fn opens_doors(self) -> bool {
        use crate::combat::Family;
        match self.stats() {
            None => true,
            Some(stats) => {
                matches!(stats.family, Family::Risen | Family::Living)
                    && !stats.swarm
                    && self != Self::BarrowHound
            }
        }
    }

    /// The sound of it moving, and how loud.
    pub fn step_sound(self) -> (Sound, i32) {
        match self {
            Self::RatPack => (Sound::RatScurry, loud::WALK),
            Self::BoneWalker => (Sound::BoneRattle, loud::WALK),
            Self::Shambler
            | Self::BogDead
            | Self::Bogwalker
            | Self::WaitingHusband
            | Self::BoneHeap
            | Self::PyreDead => (Sound::ShamblerDrag, loud::DRAG),
            Self::GraveBeetle => (Sound::BeetleClick, loud::WALK),
            Self::CryptSpider => (Sound::SpiderSkitter, loud::WALK),
            Self::StoneWarden => (Sound::WardenStep, loud::WALK),
            Self::CairnWalker => (Sound::WardenStep, loud::DRAG),
            Self::Deer | Self::Boar | Self::Elk | Self::Bear | Self::Sheep => {
                (Sound::Hooves, loud::WALK)
            }
            Self::Ghoul
            | Self::GhoulKing
            | Self::HalfHand
            | Self::NicheLurker
            | Self::Wight
            | Self::MaskedDead
            | Self::BarrowLord
            | Self::HandOfTheLich
            | Self::BarrowHound
            | Self::BarrowBowman
            | Self::Oathman => (Sound::BoneRattle, loud::WALK),
            _ => (Sound::Step, loud::WALK),
        }
    }

    /// The sound it makes when it finds the looter.
    pub fn call_sound(self) -> Sound {
        match self {
            Self::RatPack => Sound::RatSqueak,
            Self::BoneWalker => Sound::BoneRattle,
            Self::Shambler
            | Self::BogDead
            | Self::Bogwalker
            | Self::WaitingHusband
            | Self::BoneHeap => Sound::ShamblerGroan,
            Self::Ghoul | Self::GhoulKing => Sound::GhoulSnarl,
            Self::GraveBeetle => Sound::BeetleClick,
            Self::CryptSpider => Sound::SpiderSkitter,
            Self::MourningShade | Self::Poltergeist => Sound::ShadeMoan,
            Self::Wraith => Sound::WraithShriek,
            Self::StoneWarden | Self::CairnWalker => Sound::WardenWake,
            Self::BarrowHound => Sound::HoundHowl,
            Self::Keener => Sound::ShadeMoan,
            Self::PyreDead => Sound::EmberHiss,
            Self::Deer => Sound::DeerBark,
            Self::Rabbit => Sound::RabbitThump,
            Self::Fox => Sound::FoxYelp,
            Self::Boar => Sound::BoarSqueal,
            Self::Elk => Sound::DeerBark,
            Self::Wolf => Sound::WolfSnarl,
            Self::Bear => Sound::BearRoar,
            Self::Grouse | Self::Duck => Sound::WingBeat,
            Self::Sheep => Sound::Bleat,
            Self::NicheLurker
            | Self::HalfHand
            | Self::Wight
            | Self::MaskedDead
            | Self::BarrowLord
            | Self::HandOfTheLich
            | Self::BarrowBowman
            | Self::Oathman => Sound::BoneRattle,
            _ => Sound::Hurt,
        }
    }
}

impl Dir8 {
    pub fn name(self) -> &'static str {
        match self {
            Self::N => "north",
            Self::NE => "north-east",
            Self::E => "east",
            Self::SE => "south-east",
            Self::S => "south",
            Self::SW => "south-west",
            Self::W => "west",
            Self::NW => "north-west",
        }
    }

    /// The direction that best points from one cell to another, or
    /// `None` when they are the same cell.
    pub fn toward(from: GridPos, to: GridPos) -> Option<Dir8> {
        let (dx, dy) = ((to.x - from.x) as f64, (to.y - from.y) as f64);
        if dx == 0.0 && dy == 0.0 {
            return None;
        }
        // Eight sectors of 45 degrees, north at the top of the map.
        let angle = dy.atan2(dx).to_degrees();
        let sector = (((angle + 360.0 + 22.5) % 360.0) / 45.0) as usize;
        Some(
            [
                Dir8::E,
                Dir8::SE,
                Dir8::S,
                Dir8::SW,
                Dir8::W,
                Dir8::NW,
                Dir8::N,
                Dir8::NE,
            ][sector.min(7)],
        )
    }
}

/// A sound the looter heard without seeing what made it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Heard {
    pub sound: Sound,
    /// `None` when it comes from where the looter stands, or from
    /// another level.
    pub dir: Option<Dir8>,
    pub distance: Distance,
    /// From the level above or below.
    pub above: Option<bool>,
}

impl Heard {
    /// The line for the log: "You hear the rattle of bone to the
    /// north-east, near."
    pub fn describe(&self) -> String {
        let where_ = match (self.above, self.dir) {
            (Some(true), _) => "somewhere above".to_string(),
            (Some(false), _) => "somewhere below".to_string(),
            (None, Some(dir)) => format!("to the {}", dir.name()),
            (None, None) => "close by".to_string(),
        };
        format!(
            "You hear {} {where_}, {}.",
            self.sound.heard_as(),
            self.distance.name()
        )
    }
}

impl World {
    // ---- noise ---------------------------------------------------------

    fn passage(&self, level: usize, x: i32, y: i32) -> Passage {
        let Some(cell) = self.levels[level].cell(x, y) else {
            return Passage::Wall;
        };
        let shut = |kinds: &[StructureKind]| {
            cell.structures.iter().any(|s| {
                let st = self.structure(*s);
                st.blocks_movement() && kinds.contains(&st.kind)
            })
        };
        if !cell.tile.is_walkable() || shut(&[StructureKind::BrickedWall]) {
            Passage::Wall
        } else if shut(&[
            StructureKind::Door,
            StructureKind::Capstone,
            StructureKind::BuriedEntrance,
            StructureKind::Rubble,
        ]) {
            // A grate and a hole let sound through as if they were not
            // there.
            Passage::Door
        } else {
            Passage::Open
        }
    }

    /// Where a noise carries: its own level, and the next one by any
    /// stair it reaches.
    pub fn noise_maps(&self, at: GridPos, loudness: i32) -> Vec<(usize, NoiseMap)> {
        let here = noise::flood((at.x, at.y), loudness, |x, y| self.passage(at.level, x, y));
        let mut out = Vec::new();
        for ((x, y), left) in here.cells() {
            let Some(change) = self.levels[at.level].tile(x, y).level_change() else {
                continue;
            };
            let other = at.level as i32 + change;
            if left <= noise::STAIR_LOSS
                || other < 0
                || other as usize >= self.levels.len()
                || self.camp.level == Some(other as usize)
            {
                continue;
            }
            let other = other as usize;
            let map = noise::flood((x, y), left - noise::STAIR_LOSS, |x, y| {
                self.passage(other, x, y)
            });
            out.push((other, map));
        }
        out.insert(0, (at.level, here));
        out
    }

    fn loudness_at(maps: &[(usize, NoiseMap)], pos: GridPos) -> i32 {
        maps.iter()
            .filter(|(level, _)| *level == pos.level)
            .map(|(_, map)| map.at(pos.x, pos.y))
            .max()
            .unwrap_or(0)
    }

    /// Makes a noise. The front end gets it as a sound if the looter
    /// made it or can see where it came from, and as something heard if
    /// it reaches them out of sight. With `alerts`, creatures in earshot
    /// react to it.
    pub(crate) fn make_noise(
        &mut self,
        at: GridPos,
        loudness: i32,
        sound: Sound,
        by: ActorId,
        alerts: bool,
        events: &mut Vec<Event>,
    ) {
        if self.hushed(by, sound) {
            return;
        }
        let player = self.player().pos;
        let own = by == ActorId::PLAYER;
        if own {
            self.loudest = self.loudest.max(loudness);
            if loudness >= 5 {
                self.last_loud = Some(at);
            }
        }
        if own || (at.level == player.level && self.is_visible(at)) {
            events.push(Event::Sound { sound, at });
            if !alerts || loudness <= 0 {
                return;
            }
        }
        if loudness <= 0 {
            return;
        }
        // Some places carry sound further than others.
        let carried = self
            .theme_rules_at(at)
            .map_or(loudness, |r| (loudness * r.noise_carry as i32 + 50) / 100);
        // Rain muffles a sound on the open sky; wind carries it.
        let carried = (carried + self.weather_noise(at)).max(1);
        let maps = self.noise_maps(at, carried);
        if !own && !(at.level == player.level && self.is_visible(at)) {
            let left = Self::loudness_at(&maps, player);
            // One line for a run of the same sound, not one a step.
            let recent = self.actor(by).heard_at;
            let fresh = recent == 0 || self.time.saturating_sub(recent) >= 5 * TURN;
            if left >= noise::PLAYER_HEARING && fresh {
                self.actors[by.0 as usize].heard_at = self.time.max(1);
                self.page_heard(by, events);
                let above = match at.level.cmp(&player.level) {
                    std::cmp::Ordering::Less => Some(true),
                    std::cmp::Ordering::Greater => Some(false),
                    std::cmp::Ordering::Equal => None,
                };
                events.push(Event::Heard(Heard {
                    sound,
                    dir: Dir8::toward(player, at).filter(|_| above.is_none()),
                    distance: Distance::from_loudness(left),
                    above,
                }));
            }
        }
        if !alerts {
            return;
        }
        // Ghost: the dormant dead do not wake to the looter's feet alone.
        let ghost = own
            && matches!(sound, Sound::Step | Sound::SneakStep)
            && self.perk(crate::perk::Perk::Ghost);
        // Only a noise in the world counts. Cues, muffled footsteps and
        // the dead's own cries cannot call up more defenders.
        if !ghost && (own || self.hand_of(by).is_some()) {
            self.cairn_noise(at, carried, events);
        }
        let listeners: Vec<(ActorId, i32)> = self
            .actors()
            .filter(|(id, a)| *id != by && *id != ActorId::PLAYER && a.alive)
            .filter(|(_, a)| !(ghost && a.mind.state == State::Dormant))
            .map(|(id, a)| (id, Self::loudness_at(&maps, a.pos)))
            .filter(|(_, left)| *left > 0)
            .collect();
        for (id, left) in listeners {
            self.hears(id, at, left, events);
        }
    }

    /// A sound only the dead hear: a rite paid for in attention. Every
    /// risen thing and spirit it reaches takes it for a noise there.
    pub(crate) fn call_the_dead(&mut self, at: GridPos, loudness: i32, events: &mut Vec<Event>) {
        if loudness <= 0 {
            return;
        }
        let maps = self.noise_maps(at, loudness);
        let listeners: Vec<(ActorId, i32)> = self
            .actors()
            .filter(|(id, a)| {
                *id != ActorId::PLAYER
                    && a.alive
                    && a.kind.stats().is_some_and(|s| {
                        matches!(
                            s.family,
                            crate::combat::Family::Risen | crate::combat::Family::Spirit
                        )
                    })
            })
            .map(|(id, a)| (id, Self::loudness_at(&maps, a.pos)))
            .filter(|(_, left)| *left > 0)
            .collect();
        for (id, left) in listeners {
            self.actors[id.0 as usize].parked = false;
            self.hears(id, at, left, events);
        }
    }

    /// A creature takes in a sound that reached it.
    fn hears(&mut self, id: ActorId, source: GridPos, left: i32, events: &mut Vec<Event>) {
        if self.necro_servant(id) || self.necro_shrouded(id) {
            return;
        }
        if self.actor(id).kind.way().is_some() {
            return self.beast_hears(id, source, left, events);
        }
        let state = self.actor(id).mind.state;
        // The marked are half the barrow's own: what sleeps there
        // sleeps a little deeper for them.
        let hush = if state == State::Dormant {
            self.mark_hush()
        } else {
            0
        };
        if state
            .hearing()
            .is_none_or(|threshold| left < threshold + hush)
        {
            return;
        }
        if state == State::Dormant && self.sleeps_through(id) {
            return;
        }
        // A hired hand goes where they are told, not where the noise is.
        if self.hand_of(id).is_some() {
            return;
        }
        // A gang about its own business does not go to look at sounds.
        if self
            .gang_of(id)
            .is_some_and(|g| self.gangs[g].standing != crate::faction::Standing::Foes)
        {
            return;
        }
        let sees = state != State::Dormant && self.creature_sees_player(id);
        let seen = self.is_visible(self.actor(id).pos);
        let kind = self.actor(id).kind;
        let actor = &mut self.actors[id.0 as usize];
        let mind = &mut actor.mind;
        match state {
            State::Dormant | State::Idle | State::Patrolling | State::Returning => {
                mind.state = State::Investigating;
                mind.last_known = Some(source);
                mind.heard = left;
                mind.arrived_at = None;
                if state == State::Dormant {
                    actor.revealed = true;
                    if seen {
                        events.push(Event::Message(match kind {
                            ActorKind::BoneWalker => {
                                "Bone scrapes on stone. The heap of bones stands up.".into()
                            }
                            _ => crate::barrow_dead::stirs(kind)
                                .unwrap_or_else(|| format!("The {} stirs.", kind.name())),
                        }));
                    }
                }
            }
            // It goes to the loudest thing it has heard, or to anything
            // new once it has reached the last.
            State::Investigating => {
                if left >= mind.heard || mind.arrived_at.is_some() {
                    mind.last_known = Some(source);
                    mind.heard = left;
                    mind.arrived_at = None;
                }
            }
            State::Hunting => {
                if !sees {
                    mind.last_known = Some(source);
                }
            }
            State::Guarding | State::Fleeing => {}
        }
    }

    /// Touching the goods of the dead wakes those that lie near.
    pub(crate) fn disturb(&mut self, at: GridPos, events: &mut Vec<Event>) {
        self.cairn_plunder(at, events);
        self.touch_goods(at, events);
        let sleepers: Vec<ActorId> = self
            .actors()
            .filter(|(_, a)| {
                a.alive
                    && a.mind.state == State::Dormant
                    && a.pos.level == at.level
                    && a.pos.distance(at) <= DISTURB_RADIUS
                    && path::line_clear((a.pos.x, a.pos.y), (at.x, at.y), |x, y| {
                        self.blocks_sight(GridPos::new(at.level, x, y))
                    })
            })
            .map(|(id, _)| id)
            .filter(|id| !self.sleeps_through(*id))
            .collect();
        for id in sleepers {
            self.start_hunting(id, false, events);
        }
    }

    // ---- noticing ------------------------------------------------------

    /// Pieces of chainmail the looter wears: each is a point of noise
    /// on every step and a point off Stealth.
    pub fn mail_worn(&self) -> i32 {
        self.player()
            .equipment
            .iter()
            .flatten()
            .filter(|i| {
                matches!(
                    self.item(**i).kind,
                    ItemKind::ChainmailCoat | ItemKind::ChainmailCoif | ItemKind::ChainmailLegs
                )
            })
            .count() as i32
    }

    /// Whether the looter has a shield in either hand.
    pub fn shield_held(&self) -> bool {
        self.player()
            .equipment
            .iter()
            .flatten()
            .any(|i| self.item(*i).kind.shield_bonus() > 0)
    }

    /// What helps or hinders sneaking past a creature right now.
    pub fn stealth_modifiers(&self, id: ActorId) -> Vec<Modifier> {
        let mut out = Vec::new();
        if self.carried_light().is_some() {
            out.push(Modifier::new("carrying a light", -2));
        } else if self.sight().brightness(self.player().pos) == 0 {
            out.push(Modifier::new("no light at all", 2));
        }
        if self.leaves_no_mark() {
            let bonus = crate::leads::rules().elven.no_mark_stealth;
            out.push(Modifier::new(
                crate::spells::Spell::LeaveNoMark.name(),
                bonus,
            ));
        }
        let mail = self.mail_worn();
        if mail > 0 {
            out.push(Modifier::new("chainmail", -mail));
        }
        out.extend(self.burden_modifier());
        if self.actor(id).mind.state == State::Investigating {
            out.push(Modifier::new("it is distracted", 2));
        }
        let hurt = self.player().health.penalty();
        if hurt > 0 {
            out.push(Modifier::new(self.player().health.penalty_label(), -hurt));
        }
        out
    }

    /// Whether a creature that can see the looter takes notice. A looter
    /// moving quietly rolls Stealth against its alertness, once every
    /// 20 turns for each creature.
    fn notices(&mut self, id: ActorId, events: &mut Vec<Event>) -> bool {
        let state = self.actor(id).mind.state;
        let far = self.actor(id).pos.distance(self.player().pos);
        if state == State::Guarding && far > GUARD_RADIUS {
            return false;
        }
        let Some(target) = state.alertness() else {
            return true;
        };
        if !self.quiet {
            return true;
        }
        if self.time < self.actor(id).mind.unnoticed_until {
            return false;
        }
        let character = self.player().character.clone();
        let modifiers = self.stealth_modifiers(id);
        let result = check::check_against(
            &mut self.play_rng,
            &character,
            Skill::Stealth,
            target,
            modifiers,
        );
        let name = self.actor_name(id);
        let (success, fumble) = (result.success, result.fumble);
        events.push(Event::Check(result));
        if success {
            self.actors[id.0 as usize].mind.unnoticed_until = self.time + UNNOTICED_TURNS * TURN;
            events.push(Event::Message(format!("The {name} has not noticed you.")));
            false
        } else if fumble {
            events.push(Event::Message(format!(
                "You kick something that rings on the stone. The {name} looks straight at you."
            )));
            true
        } else {
            events.push(Event::Message(format!(
                "The {name} has heard something and comes to look."
            )));
            let here = self.player().pos;
            let mind = &mut self.actors[id.0 as usize].mind;
            mind.state = State::Investigating;
            mind.last_known = Some(here);
            mind.heard = 1;
            mind.arrived_at = None;
            mind.unnoticed_until = self.time + UNNOTICED_TURNS * TURN;
            false
        }
    }

    /// A creature turns on the looter. `delayed` holds it back by its
    /// Initiative, as at the start of a fight.
    pub(crate) fn start_hunting(&mut self, id: ActorId, delayed: bool, events: &mut Vec<Event>) {
        if self.necro_servant(id) || self.necro_shrouded(id) {
            return;
        }
        let kind = self.actor(id).kind;
        let Some(stats) = kind.stats() else { return };
        let was = self.actor(id).mind.state;
        if was == State::Hunting || self.actor(id).freed || self.spook(id, events) {
            return;
        }
        // A gang hunts when the gang is at war, and not before.
        if self
            .gang_of(id)
            .is_some_and(|g| self.gangs[g].standing != crate::faction::Standing::Foes)
        {
            return;
        }
        let seen = self.is_visible(self.actor(id).pos);
        let first = self.actor(id).mind.seen_at == 0;
        let (now, target) = (self.time, self.player().pos);
        let reaction = self.reaction(&stats);
        let actor = &mut self.actors[id.0 as usize];
        actor.mind.state = State::Hunting;
        actor.mind.seen_at = now;
        actor.mind.last_known = Some(target);
        actor.mind.arrived_at = None;
        actor.revealed = true;
        if delayed {
            actor.next_time += reaction;
        }
        let at = actor.pos;
        events.push(Event::Spotted(id));
        if seen {
            events.push(Event::Message(match (kind, was) {
                (ActorKind::RatPack, _) => {
                    "The rats have smelled your blood. They come on in a rush.".into()
                }
                (ActorKind::BoneWalker, State::Dormant) => {
                    "Bone scrapes on stone. The bone-walker stands, and turns its skull to you."
                        .into()
                }
                (ActorKind::BoneWalker, _) => "The bone-walker has seen you.".into(),
                (ActorKind::Shambler, _) => {
                    "Something heavy turns toward you. The shambler is coming.".into()
                }
                (ActorKind::Boar | ActorKind::Wolf | ActorKind::Bear, _) => {
                    Self::beast_comes(kind).into()
                }
                (ActorKind::HalfHand, _) => crate::odrun::stirs().into(),
                (ActorKind::Looter, _) => String::new(),
                (other, _) => crate::barrow_dead::finds(other, was == State::Dormant)
                    .unwrap_or_else(|| format!("The {} has seen you.", other.name())),
            }));
        }
        self.kneels(id, first, events);
        // Those placed with it hear it and come to look.
        let loudness = crate::barrow_dead::call(kind).unwrap_or(loud::CALL);
        self.make_noise(at, loudness, kind.call_sound(), id, true, events);
    }

    fn stop_hunting(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let actor = &mut self.actors[id.0 as usize];
        actor.grabbing = false;
        actor.mind.state = State::Returning;
        actor.mind.last_known = None;
        events.push(Event::Lost(id));
    }

    // ---- one decision --------------------------------------------------

    /// One creature senses, changes its mind and acts. Returns the cost
    /// of what it did.
    pub(crate) fn creature_turn(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let kind = self.actor(id).kind;
        if kind == ActorKind::Princess {
            return self.princess_turn(id, events);
        }
        let Some(stats) = kind.stats() else {
            return cost::WAIT;
        };
        let here = self.actor(id).pos;
        let player = self.player().pos;
        let same_level = here.level == player.level;
        let near = here.is_adjacent(player);

        // Rot carries further than the sight of it.
        if kind == ActorKind::Shambler
            && same_level
            && !self.actor(id).smelled
            && here.distance(player) <= SMELL_RADIUS
            && !self.is_visible(here)
        {
            self.actors[id.0 as usize].smelled = true;
            events.push(Event::Message(
                "The air turns sweet and foul. Something rotten is very close.".into(),
            ));
        }
        // The living do nothing in thick smoke but cough.
        if self.choking(id) {
            return cost::WAIT;
        }
        // One of the risen bound by the looter's rite goes by its leash.
        if let Some(spent) = self.bound_turn(id, events) {
            return spent;
        }
        // A heavy move that was shown comes down before anything else.
        if let Some(spent) = self.move_lands(id, events) {
            return spent;
        }
        // The animals of the woods know nothing of all this.
        if let Some(spent) = self.beast_turn(id, events) {
            return spent;
        }
        // What it guards may decide the turn for it, and spirits go by
        // their own rules altogether.
        if let Some(spent) = self.guardian_turn(id, events) {
            return spent;
        }
        if let Some(spent) = self.spirit_turn(id, events) {
            return spent;
        }
        if let Some(spent) = self.lord_turn(id, events) {
            return spent;
        }
        if let Some(spent) = self.deep_turn(id, events) {
            return spent;
        }
        if let Some(spent) = self.wyrm_turn(id, events) {
            return spent;
        }
        if let Some(spent) = self.gathering_turn(id, events) {
            return spent;
        }
        if let Some(spent) = self.hand_turn(id, events) {
            return spent;
        }
        if let Some(spent) = self.hired_turn(id, events) {
            return spent;
        }
        if let Some(spent) = self.groom_turn(id) {
            return spent;
        }
        if let Some(spent) = self.court_turn(id, events) {
            return spent;
        }
        if let Some(spent) = self.gang_turn(id, events) {
            return spent;
        }
        // Six of the dead go by something beside the looter.
        if let Some(spent) = self.barrow_dead_turn(id, events) {
            return spent;
        }
        // Away from the level of its home: back the way it came, and
        // the dead out of the daylight.
        if let Some(spent) = self.way_back(id, events) {
            return spent;
        }
        let state = self.actor(id).mind.state;
        if state == State::Dormant {
            return cost::WAIT;
        }
        let sees = self.creature_sees_player(id)
            && (kind != ActorKind::Bogwalker || near || self.bogwalker_ground(player));

        if state.is_unaware() {
            // Vermin go by blood, not by sight.
            let roused = match kind {
                ActorKind::RatPack => {
                    self.player().health.wound_points() > 0
                        && same_level
                        && here.distance(player) <= 6
                }
                // Beetles go to light and to nothing else.
                _ if stats.traits.drawn_to_light => sees && self.light_to_go_to(),
                _ => sees && self.notices(id, events),
            };
            if roused {
                self.start_hunting(id, true, events);
                return 1;
            }
        }
        // The nearest of the living will do, whoever it is.
        if let Some(spent) = self.strife_turn(id, sees, events) {
            return spent;
        }
        // Noticing may have changed its mind.
        let state = self.actor(id).mind.state;
        match state {
            State::Dormant | State::Guarding => cost::WAIT,
            State::Idle => match kind {
                ActorKind::RatPack => self.wander(id, events),
                ActorKind::Bogwalker => {
                    if let Some(to) = self.bogwalker_step(id) {
                        self.move_creature(id, to, events);
                        cost::STEP
                    } else {
                        cost::WAIT
                    }
                }
                _ => cost::WAIT,
            },
            State::Patrolling => {
                let mind = &self.actor(id).mind;
                let Some(stop) = mind.route.get(mind.leg).copied() else {
                    return cost::WAIT;
                };
                if here.distance(stop) <= 1 {
                    let mind = &mut self.actors[id.0 as usize].mind;
                    mind.leg = (mind.leg + 1) % mind.route.len();
                    return cost::WAIT;
                }
                self.step_toward(id, stop, events).unwrap_or(cost::WAIT)
            }
            State::Investigating => {
                let mind = &self.actor(id).mind;
                let Some(spot) = mind.last_known else {
                    self.actors[id.0 as usize].mind.state = State::Returning;
                    return cost::WAIT;
                };
                if let Some(since) = mind.arrived_at {
                    if self.time.saturating_sub(since) > LINGER_TURNS * TURN {
                        self.actors[id.0 as usize].mind.state = State::Returning;
                    }
                    return cost::WAIT;
                }
                let step = if here.distance(spot) <= 1 {
                    None
                } else {
                    self.step_toward(id, spot, events)
                };
                step.unwrap_or_else(|| {
                    // There, or as near as it can get.
                    self.actors[id.0 as usize].mind.arrived_at = Some(self.time);
                    cost::WAIT
                })
            }
            State::Returning => {
                let home = self.actor(id).mind.home;
                let step = if here == home {
                    None
                } else {
                    self.step_toward(id, home, events)
                };
                step.unwrap_or_else(|| {
                    let mind = &mut self.actors[id.0 as usize].mind;
                    mind.state = mind.rest;
                    mind.heard = 0;
                    cost::WAIT
                })
            }
            State::Hunting => {
                // Gone up or down a stair: after them, if it takes stairs.
                if !same_level {
                    if let Some(spent) = self.follow_by_stair(id, events) {
                        return spent;
                    }
                }
                // A light gone out is nothing to a beetle, and the
                // bog-dead will not go far from its water.
                let lost_light = stats.traits.drawn_to_light && !self.light_to_go_to();
                let bound = stats.traits.water_bound as u32;
                let too_far = bound > 0 && player.distance(self.actor(id).mind.home) > bound;
                if lost_light || (too_far && !near) {
                    self.actors[id.0 as usize].grabbing = false;
                    self.stop_hunting(id, events);
                    return cost::WAIT;
                }
                if stats.traits.chews {
                    self.chew_rope(id, events);
                }
                if sees {
                    let mind = &mut self.actors[id.0 as usize].mind;
                    mind.seen_at = self.time;
                    mind.last_known = Some(player);
                } else if self.hides_from(id, events) {
                    self.stop_hunting(id, events);
                    return cost::WAIT;
                }
                let lost = self.time.saturating_sub(self.actor(id).mind.seen_at);
                if lost > GIVE_UP_TURNS * TURN && !self.still_coming(id) {
                    self.stop_hunting(id, events);
                    return cost::WAIT;
                }
                // A hired hand in the way, or carrying the light, may
                // take the blow meant for the looter.
                if let Some(spent) = self.goes_for_hand(id, events) {
                    return spent;
                }
                if self.strike_blocking_dead(id, events) {
                    return cost::STEP;
                }
                if near {
                    // Fire in the hand unnerves vermin.
                    if let (crate::combat::Family::Vermin, Some(morale), true) =
                        (stats.family, stats.morale, self.carried_light().is_some())
                    {
                        self.morale_check(id, morale, events);
                        if self.actor(id).mind.state == State::Fleeing {
                            return cost::WAIT;
                        }
                    }
                    self.creature_attack(id, false, events);
                    return cost::STEP;
                }
                self.actors[id.0 as usize].grabbing = false;
                if sees && self.readies_leap(id, events) {
                    return cost::STEP;
                }
                if let Some(spent) = self.keeps_its_distance(id, sees, events) {
                    return spent;
                }
                let goal = if sees || kind == ActorKind::RatPack {
                    Some(player)
                } else {
                    self.actor(id).mind.last_known
                };
                let Some(goal) = goal.filter(|g| g.level == here.level && *g != here) else {
                    return cost::WAIT;
                };
                let spent = match self.flank_step(id).filter(|_| stats.traits.flanks) {
                    Some(side) => {
                        self.move_creature(id, side, events);
                        cost::STEP
                    }
                    None => self.step_toward(id, goal, events).unwrap_or(cost::WAIT),
                };
                // A levelled spear meets whatever steps up to it, and a pike
                // whatever comes a tile inside its point.
                let tiles = self.wielded().1.tiles();
                let (now, me) = (self.actor(id).pos, self.player().pos);
                let met = now.is_adjacent(me)
                    || (tiles > 2 && now.distance(me) < tiles as u32 && self.in_melee_reach(id));
                if met && self.player().reach_ready && tiles > 1 {
                    self.player_mut().reach_ready = false;
                    let health = &self.player().health;
                    if !health.is_down() && !health.stabilised {
                        self.player_attack(id, crate::fight::Blow::Reach, events);
                    }
                }
                spent
            }
            State::Fleeing => {
                if sees {
                    self.actors[id.0 as usize].mind.seen_at = self.time;
                }
                let unseen = self.time.saturating_sub(self.actor(id).mind.seen_at);
                if unseen > FLEE_TURNS * TURN {
                    self.actors[id.0 as usize].mind.state = State::Returning;
                    return cost::WAIT;
                }
                if same_level && here.distance(player) <= 12 {
                    self.step_away_from_player(id, events)
                } else {
                    cost::WAIT
                }
            }
        }
    }

    /// A hunted looter out of the hunter's sight and moving quietly may
    /// shake it off: Stealth at Hard, once every 20 turns.
    fn hides_from(&mut self, id: ActorId, events: &mut Vec<Event>) -> bool {
        if self.knows_where(id) {
            return false;
        }
        if !self.quiet || self.time < self.actor(id).mind.unnoticed_until {
            return false;
        }
        let character = self.player().character.clone();
        let mut modifiers = self.stealth_modifiers(id);
        modifiers.retain(|m| m.label != "it is distracted");
        let result = check::check(
            &mut self.play_rng,
            &character,
            Skill::Stealth,
            check::Difficulty::Hard,
            modifiers,
        );
        let success = result.success;
        events.push(Event::Check(result));
        self.actors[id.0 as usize].mind.unnoticed_until = self.time + UNNOTICED_TURNS * TURN;
        if success {
            events.push(Event::Message(format!(
                "You are still, and the dark holds. The {} has lost you.",
                self.actor_name(id)
            )));
        }
        success
    }

    // ---- moving --------------------------------------------------------

    pub(crate) fn move_creature(&mut self, id: ActorId, to: GridPos, events: &mut Vec<Event>) {
        if self.grasped(id) {
            return;
        }
        // A warded threshold is a wall to what it was laid against.
        if self.stopped_by_ward(id, to, events) {
            return;
        }
        // Salt stops a spirit, and what has the wit to fear fire will
        // not walk into it.
        if self.barred(id, to) {
            return;
        }
        let from = self.actor(id).pos;
        let kind = self.actor(id).kind;
        let actor = &mut self.actors[id.0 as usize];
        actor.pos = to;
        if to.x != from.x {
            actor.facing_right = to.x > from.x;
        }
        events.push(Event::ActorMoved {
            actor: id,
            from,
            to,
        });
        if !self.treads_softly(id) {
            let (sound, loudness) = kind.step_sound();
            self.make_noise(to, loudness, sound, id, false, events);
        }
        self.trip_line(id, to, events);
        self.servant_treads(id, to, events);
        self.creature_treads(id, to, events);
    }

    pub(crate) fn creature_can_enter(&self, pos: GridPos) -> bool {
        self.is_passable(pos)
            && !self.reserved_entrance(pos)
            && self.actor_at(pos).is_none()
            && self.levels[pos.level]
                .tile(pos.x, pos.y)
                .level_change()
                .is_none()
    }

    /// A shut door that is not stuck, on a cell.
    pub(crate) fn door_to_open(&self, pos: GridPos) -> Option<crate::entity::StructureId> {
        self.levels[pos.level]
            .cell(pos.x, pos.y)?
            .structures
            .iter()
            .copied()
            .find(|s| {
                let st = self.structure(*s);
                st.kind == StructureKind::Door
                    && st.state == OpenState::Closed
                    && st.stuck == Stuck::No
                    && !st.locked
            })
    }

    /// One step along the shortest way to a cell, opening a door if one
    /// is in the way and the creature has hands. `None` if there is no
    /// way.
    pub(crate) fn step_toward(
        &mut self,
        id: ActorId,
        goal: GridPos,
        events: &mut Vec<Event>,
    ) -> Option<u32> {
        let from = self.actor(id).pos;
        if from.level != goal.level {
            return None;
        }
        let hands = self.actor(id).kind.opens_doors();
        let on_rim = self.actor(id).kind == ActorKind::Bogwalker;
        if on_rim && !self.bogwalker_ground(goal) {
            return None;
        }
        // Who stands where on this level, gathered once: the search asks
        // of thousands of cells, and asking the actors one by one each
        // time was most of a crowded turn. One bit for each cell.
        let level = &self.levels[from.level];
        let bit = |x: i32, y: i32| level.index(x, y).map(|i| (i / 64, 1u64 << (i % 64)));
        let mut taken = vec![0u64; level.cells.len().div_ceil(64)];
        for a in &self.actors {
            if a.alive && a.pos.level == from.level {
                if let Some((at, bit)) = bit(a.pos.x, a.pos.y) {
                    taken[at] |= bit;
                }
            }
        }
        let open = |x: i32, y: i32| {
            let cell = GridPos::new(from.level, x, y);
            if bit(x, y).is_none_or(|(at, bit)| taken[at] & bit != 0)
                || (on_rim && !self.bogwalker_ground(cell))
            {
                return false;
            }
            (self.is_passable(cell)
                && !self.reserved_entrance(cell)
                && self.levels[from.level].tile(x, y).level_change().is_none())
                || (hands && self.door_to_open(cell).is_some())
        };
        // The path stops beside its goal, as it must for a foe; a free
        // cell next door is simply stepped onto.
        let (x, y) = if from.distance(goal) == 1 && open(goal.x, goal.y) {
            (goal.x, goal.y)
        } else {
            path::first_step((from.x, from.y), (goal.x, goal.y), PATH_LIMIT, open)?
        };
        let next = GridPos::new(from.level, x, y);
        if let Some(door) = self.door_to_open(next) {
            // A spike under it has to be beaten first.
            if self.structure(door).spiked && !self.creature_forces_spike(id, door, events) {
                return Some(cost::OPEN_CLOSE);
            }
            self.structures[door.0 as usize].state = OpenState::Open;
            if self.is_visible(next) {
                events.push(Event::Message(format!(
                    "The door opens. The {} is behind it.",
                    self.actor_name(id)
                )));
            }
            self.make_noise(next, loud::DOOR, Sound::DoorOpen, id, false, events);
            return Some(cost::OPEN_CLOSE);
        }
        if !self.creature_can_enter(next) {
            return None;
        }
        self.move_creature(id, next, events);
        Some(cost::STEP)
    }

    /// A step toward a place, or a turn spent if there is no way.
    pub(crate) fn walk_creature_toward(
        &mut self,
        id: ActorId,
        goal: GridPos,
        events: &mut Vec<Event>,
    ) -> u32 {
        self.step_toward(id, goal, events).unwrap_or(cost::WAIT)
    }

    pub(crate) fn step_away_from_player(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let (from, threat) = (self.actor(id).pos, self.player().pos);
        let far = |p: GridPos| (p.x - threat.x).pow(2) + (p.y - threat.y).pow(2);
        let best = Dir8::ALL
            .into_iter()
            .map(|d| {
                let (dx, dy) = d.delta();
                from.offset(dx, dy)
            })
            .filter(|p| self.creature_can_enter(*p))
            .max_by_key(|p| far(*p));
        match best {
            Some(to) if far(to) > far(from) => {
                self.move_creature(id, to, events);
                cost::STEP
            }
            _ => cost::WAIT,
        }
    }

    /// Steps to a random free neighbouring cell, or sits still.
    pub(crate) fn wander(&mut self, id: ActorId, events: &mut Vec<Event>) -> u32 {
        let roll = self.play_rng.below_incl(9) as usize;
        let Some(dir) = Dir8::ALL.get(roll).copied() else {
            return cost::WAIT;
        };
        let (dx, dy) = dir.delta();
        let to = self.actor(id).pos.offset(dx, dy);
        if !self.creature_can_enter(to) {
            return cost::WAIT;
        }
        self.move_creature(id, to, events);
        cost::STEP
    }

    /// What the log calls a creature: a bone-walker that has not moved
    /// and has not been found out is only a heap of bones.
    pub fn actor_name(&self, id: ActorId) -> &'static str {
        let actor = self.actor(id);
        actor
            .kind
            .lies_as()
            .filter(|_| !actor.revealed)
            .unwrap_or(actor.kind.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::background::Background;
    use crate::entity::{EquipSlot, ItemLocation};
    use crate::world::{Interaction, InteractionTarget};

    fn at(x: i32, y: i32) -> GridPos {
        GridPos::new(1, x, y)
    }

    fn state(w: &World, id: ActorId) -> State {
        w.actor(id).mind.state
    }

    fn wait(w: &mut World, turns: u32) -> Vec<Event> {
        (0..turns).flat_map(|_| w.perform(Action::Wait)).collect()
    }

    fn bang(w: &mut World, at: GridPos, loudness: i32) -> Vec<Event> {
        let mut events = Vec::new();
        w.make_noise(
            at,
            loudness,
            Sound::WoodBreak,
            ActorId::PLAYER,
            true,
            &mut events,
        );
        events
    }

    /// Lights a torch and puts it in the looter's hand.
    fn light_up(w: &mut World) {
        let torch = w
            .carried_items()
            .into_iter()
            .find(|i| w.item(*i).kind == ItemKind::Torch)
            .unwrap();
        // A full pair of hands gives up what is in the left.
        if let (Some(_), Some(left)) = (
            w.player().equipment[EquipSlot::MainHand.index()],
            w.player().equipment[EquipSlot::OffHand.index()],
        ) {
            w.destroy_item(left);
        }
        for slot in [EquipSlot::OffHand, EquipSlot::MainHand] {
            if w.player().equipment[slot.index()].is_none() {
                assert!(w.equip(torch, slot));
                break;
            }
        }
        w.items[torch.0 as usize].lit = true;
        assert!(matches!(w.item(torch).location, ItemLocation::Equipped(_)));
        w.refresh_sight();
    }

    const CORRIDOR: &[&str] = &["################", "#@.............#", "################"];

    #[test]
    fn each_state_has_its_hearing_threshold() {
        // A sound of 7 at the looter's end of a corridor is 5 two tiles
        // on, 2 five tiles on and 1 six tiles on.
        let listener = |x: i32, set: State| {
            let mut w = World::from_rows(CORRIDOR, Background::Thief, 1);
            let id = w.spawn_actor(ActorKind::BoneWalker, at(x, 1)).unwrap();
            w.actors[id.0 as usize].mind = Mind::new(set, at(x, 1));
            if set == State::Hunting {
                w.actors[id.0 as usize].mind.last_known = Some(at(14, 1));
            }
            bang(&mut w, at(1, 1), 7);
            (state(&w, id), w.actor(id).mind.last_known)
        };
        // Dormant: 5.
        assert_eq!(listener(3, State::Dormant).0, State::Investigating);
        assert_eq!(listener(4, State::Dormant).0, State::Dormant);
        // Idle, patrolling and returning: 2.
        for rest in [State::Idle, State::Patrolling, State::Returning] {
            assert_eq!(listener(6, rest), (State::Investigating, Some(at(1, 1))));
            assert_eq!(listener(7, rest).0, rest);
        }
        // Investigating: 1, and it goes to the new sound.
        assert_eq!(listener(7, State::Investigating).1, Some(at(1, 1)));
        assert_eq!(listener(8, State::Investigating).1, None);
        // A guard does not leave its post for a noise, nor does one that
        // is running come back for it.
        assert_eq!(listener(2, State::Guarding).0, State::Guarding);
        assert_eq!(listener(2, State::Fleeing).0, State::Fleeing);
    }

    #[test]
    fn a_hunter_out_of_sight_goes_to_what_it_hears() {
        let rows: &[&str] = &[
            "#########",
            "#@..#...#",
            "#...#.b.#",
            "#.......#",
            "#########",
        ];
        let mut w = World::from_rows(rows, Background::Thief, 1);
        let walker = w.find(ActorKind::BoneWalker);
        let mind = &mut w.actors[walker.0 as usize].mind;
        mind.state = State::Hunting;
        mind.last_known = Some(at(7, 1));
        assert!(!w.creature_sees_player(walker));
        bang(&mut w, at(1, 1), 8);
        assert_eq!(w.actor(walker).mind.last_known, Some(at(1, 1)));
    }

    /// Two rooms joined along the bottom, so that the shambler in the
    /// east room cannot see the chest in the west one but can hear it.
    const TWO_ROOMS: &[&str] = &[
        "#########",
        "#...#...#",
        "#.C@#.s.#",
        "#...#...#",
        "#.......#",
        "#########",
    ];

    #[test]
    fn breaking_a_chest_brings_the_shambler_from_the_next_room() {
        let mut w = World::from_rows(TWO_ROOMS, Background::Barbarian, 4);
        let shambler = w.find(ActorKind::Shambler);
        let home = w.actor(shambler).pos;
        assert_eq!(state(&w, shambler), State::Idle);
        assert!(!w.creature_sees_player(shambler));
        // Standing about does not bring it.
        wait(&mut w, 30);
        assert_eq!(
            (state(&w, shambler), w.actor(shambler).pos),
            (State::Idle, home)
        );

        let chest = w.levels[1].cell(2, 2).unwrap().structures[0];
        let events = w.interact(InteractionTarget::Structure(chest), Interaction::Break);
        assert!(events.iter().any(|e| matches!(
            e,
            Event::Sound {
                sound: Sound::WoodBreak,
                ..
            }
        )));
        // It heard that, and it is on its way to the chest.
        assert_ne!(state(&w, shambler), State::Idle);
        // (By the end of ten turns of hammering it may already have seen
        // who is doing it.)
        assert!(w
            .actor(shambler)
            .mind
            .last_known
            .is_some_and(|p| p.distance(at(2, 2)) <= 1));
        let mut came = false;
        for _ in 0..30 {
            w.perform(Action::Wait);
            if w.actor(shambler).pos.x <= 4 {
                came = true;
                break;
            }
        }
        assert!(came, "the shambler is still at {:?}", w.actor(shambler).pos);
    }

    #[test]
    fn creeping_past_the_shambler_does_not_bring_it() {
        // Along the bottom passage, under the shambler's eyes, in the dark.
        let walk = |quiet: bool| {
            let mut w = World::from_rows(TWO_ROOMS, Background::Thief, 4);
            let shambler = w.find(ActorKind::Shambler);
            // This is about soft feet, not about nerve.
            w.actors[shambler.0 as usize].met = true;
            w.player_mut().pos = at(1, 4);
            w.refresh_sight();
            let mut checks = 0;
            for _ in 0..6 {
                let action = if quiet {
                    Action::Sneak(Dir8::E)
                } else {
                    Action::Move(Dir8::E)
                };
                for e in w.perform(action) {
                    if matches!(&e, Event::Check(c) if c.skill == Skill::Stealth) {
                        checks += 1;
                    }
                }
            }
            // Stamping along, the shambler may fall on them from the
            // dark and take hold before the end of the passage.
            if quiet {
                assert_eq!(w.player().pos, at(7, 4));
            }
            (state(&w, shambler), w.actor(shambler).pos, checks, w.turn())
        };
        let (crept, stayed, checks, turns) = walk(true);
        assert_eq!((crept, stayed), (State::Idle, at(6, 2)));
        assert!(checks >= 1, "Stealth was rolled");
        // Soft step: a thief sneaks at a turn and a half a tile.
        assert_eq!(turns, 9);
        let (walked, _, checks, turns) = walk(false);
        assert_eq!(walked, State::Hunting);
        assert_eq!((checks, turns), (0, 6));
    }

    #[test]
    fn an_investigator_goes_to_the_sound_lingers_and_goes_home() {
        let mut w = World::from_rows(TWO_ROOMS, Background::Thief, 2);
        let shambler = w.find(ActorKind::Shambler);
        // A thrown urn, as it were: a noise in the far corner, and the
        // looter nowhere near it.
        w.player_mut().pos = at(7, 1);
        w.actors[shambler.0 as usize].pos = at(1, 1);
        w.actors[shambler.0 as usize].mind.home = at(1, 1);
        w.refresh_sight();
        assert!(!w.creature_sees_player(shambler));
        bang(&mut w, at(1, 4), 6);
        assert_eq!(state(&w, shambler), State::Investigating);
        w.quiet = true;
        let mut reached = false;
        for _ in 0..20 {
            w.perform(Action::Wait);
            reached |= w.actor(shambler).pos.distance(at(1, 4)) <= 1;
        }
        assert!(reached);
        assert_eq!(state(&w, shambler), State::Investigating);
        assert!(w.actor(shambler).mind.arrived_at.is_some());
        // Sixty turns at the spot, then home, then as it was.
        wait(&mut w, 100);
        assert_eq!(state(&w, shambler), State::Idle);
        assert_eq!(w.actor(shambler).pos, at(1, 1));
    }

    #[test]
    fn a_patrol_walks_its_round() {
        let rows: &[&str] = &[
            "##########",
            "#........#",
            "#........#",
            "#........#",
            "#######.##",
            "      #@# ",
            "      ### ",
        ];
        let mut w = World::from_rows(rows, Background::Thief, 1);
        let id = w.spawn_actor(ActorKind::BoneWalker, at(1, 1)).unwrap();
        let actor = &mut w.actors[id.0 as usize];
        actor.mind = Mind::new(State::Patrolling, at(1, 1));
        actor.mind.route = vec![at(8, 1), at(8, 3), at(1, 3), at(1, 1)];
        let mut visited = std::collections::HashSet::new();
        // Out of its sight, down the side passage.
        w.player_mut().pos = at(7, 5);
        w.refresh_sight();
        for _ in 0..60 {
            w.perform(Action::Wait);
            let pos = w.actor(id).pos;
            for (n, stop) in w.actor(id).mind.route.iter().enumerate() {
                if pos.distance(*stop) <= 1 {
                    visited.insert(n);
                }
            }
            if state(&w, id) != State::Patrolling {
                break;
            }
        }
        assert_eq!(visited.len(), 4, "it went round all four corners");
    }

    #[test]
    fn a_guard_keeps_its_post_until_something_comes_close() {
        let mut w = World::from_rows(CORRIDOR, Background::Thief, 1);
        let id = w.spawn_actor(ActorKind::BoneWalker, at(10, 1)).unwrap();
        w.actors[id.0 as usize].mind = Mind::new(State::Guarding, at(10, 1));
        light_up(&mut w);
        assert!(w.creature_sees_player(id));
        wait(&mut w, 5);
        assert_eq!(
            (state(&w, id), w.actor(id).pos),
            (State::Guarding, at(10, 1))
        );
        // Up to four tiles off it lets the looter be; at three it comes.
        for _ in 0..5 {
            w.perform(Action::Move(Dir8::E));
        }
        assert_eq!(w.player().pos, at(6, 1));
        assert_eq!(state(&w, id), State::Guarding);
        w.perform(Action::Move(Dir8::E));
        assert_eq!(state(&w, id), State::Hunting);
    }

    #[test]
    fn a_hunter_gives_up_after_thirty_turns_and_lies_down_again() {
        let rows: &[&str] = &["###########", "#b...+...@#", "###########"];
        let mut w = World::from_rows(rows, Background::Thief, 1);
        let walker = w.find(ActorKind::BoneWalker);
        let door = w.levels[1].cell(5, 1).unwrap().structures[0];
        // A stuck door between them: it knows where the looter was and
        // cannot get there.
        w.set_stuck(door);
        let mut events = Vec::new();
        w.start_hunting(walker, false, &mut events);
        assert!(events.contains(&Event::Spotted(walker)));
        // Standing guard is not keeping quiet, so this is not hiding.
        let guard = |w: &mut World, turns: u32| -> Vec<Event> {
            (0..turns).flat_map(|_| w.perform(Action::Guard)).collect()
        };
        let events = guard(&mut w, 29);
        assert_eq!(state(&w, walker), State::Hunting);
        assert!(!events.contains(&Event::Lost(walker)));
        let events = guard(&mut w, 12);
        assert!(events.contains(&Event::Lost(walker)));
        assert_eq!(state(&w, walker), State::Dormant);
        assert_eq!(w.actor(walker).pos, at(1, 1));
        // Having seen it stand, the looter knows what that heap is.
        assert_eq!(w.actor_name(walker), "bone-walker");
    }

    #[test]
    fn the_dead_open_doors_that_are_not_stuck() {
        let rows: &[&str] = &["###########", "#b...+...@#", "###########"];
        let mut w = World::from_rows(rows, Background::Thief, 1);
        let walker = w.find(ActorKind::BoneWalker);
        let door = w.levels[1].cell(5, 1).unwrap().structures[0];
        // One that is up and about hears a slammed slab through the door:
        // 9, less 8 tiles and 3 for the door... no. A collapse: 12.
        w.actors[walker.0 as usize].mind = Mind::new(State::Idle, at(1, 1));
        w.actors[walker.0 as usize].pos = at(3, 1);
        bang(&mut w, at(9, 1), 12);
        assert_eq!(state(&w, walker), State::Investigating);
        let events = wait(&mut w, 8);
        assert_eq!(w.structure(door).state, OpenState::Open);
        // A door is too soft a sound to carry down the passage, but the
        // looter hears a slab thrown down beside it, and from where.
        assert!(!events
            .iter()
            .any(|e| matches!(e, Event::Heard(h) if h.sound == Sound::DoorOpen)));
        let mut events = Vec::new();
        w.make_noise(at(5, 1), 6, Sound::StoneLid, walker, false, &mut events);
        let heard = events.iter().find_map(|e| match e {
            Event::Heard(h) => Some(*h),
            _ => None,
        });
        let heard = heard.expect("the slab was heard");
        assert_eq!(heard.dir, Some(Dir8::W));
        assert_eq!(heard.distance, Distance::Faint);
        // Rats have no hands.
        let mut w = World::from_rows(rows, Background::Thief, 1);
        let door = w.levels[1].cell(5, 1).unwrap().structures[0];
        let rats = w.spawn_actor(ActorKind::RatPack, at(2, 1)).unwrap();
        w.player_mut().health.wounds.push(crate::wound::Wound {
            location: crate::wound::Location::Legs,
            severity: crate::wound::Severity::Light,
            treated: true,
        });
        wait(&mut w, 12);
        assert_eq!(state(&w, rats), State::Hunting);
        assert_eq!(w.structure(door).state, OpenState::Closed);
    }

    #[test]
    fn the_dormant_dead_wake_when_their_goods_are_touched() {
        let rows: &[&str] = &["##########", "#b......b#", "#.S@.....#", "##########"];
        let mut w = World::from_rows(rows, Background::Thief, 1);
        light_up(&mut w);
        let near = w.actor_at(at(1, 1)).unwrap();
        let far = w.actor_at(at(8, 1)).unwrap();
        // No lucky glance in this one.
        w.actors[near.0 as usize].glanced = true;
        // Walking about beside it does not wake it.
        w.perform(Action::Move(Dir8::N));
        w.perform(Action::Move(Dir8::S));
        assert_eq!(state(&w, near), State::Dormant);
        assert_eq!(w.actor_name(near), "heap of bones");
        let tomb = w.levels[1].cell(2, 2).unwrap().structures[0];
        // Prying the lid off is twenty turns or so of work, and the dead
        // lie still through all of it. They stand when it comes away.
        let mut events = w.interact(InteractionTarget::Structure(tomb), Interaction::Open);
        while w.task().is_some() {
            assert_eq!(state(&w, near), State::Dormant);
            events.extend(w.perform(Action::Continue));
        }
        assert!(events.contains(&Event::Spotted(near)));
        assert_eq!(state(&w, near), State::Hunting);
        // The one across the room is out of reach of the disturbance, but
        // the first one's rattle carries: 6, less 7 tiles, is not enough
        // to wake the dormant.
        assert_eq!(state(&w, far), State::Dormant);
    }

    #[test]
    fn those_placed_together_come_when_one_calls() {
        let rows: &[&str] = &["##########", "#s.s.....#", "#@.......#", "##########"];
        let mut w = World::from_rows(rows, Background::Thief, 1);
        let first = w.actor_at(at(1, 1)).unwrap();
        let second = w.actor_at(at(3, 1)).unwrap();
        let mut events = Vec::new();
        w.start_hunting(first, false, &mut events);
        // The groan is 6 where it is made and 4 two tiles off: enough
        // for one that is awake.
        assert_eq!(state(&w, second), State::Investigating);
        assert_eq!(w.actor(second).mind.last_known, Some(at(1, 1)));
    }

    #[test]
    fn a_blow_at_something_unaware_is_against_a_flat_six() {
        let rows: &[&str] = &["#####", "#@b.#", "#####"];
        let mut w = World::from_rows(rows, Background::Thief, 3);
        light_up(&mut w);
        let walker = w.find(ActorKind::BoneWalker);
        w.actors[walker.0 as usize].next_time = u64::MAX / 2;
        let events = w.perform(Action::Move(Dir8::E));
        let Some(Event::Attack(roll)) = events.first() else {
            panic!("no attack in {events:?}")
        };
        assert_eq!(roll.defence, 6);
        assert!(roll.label.contains("heap of bones"), "{}", roll.label);
        // Struck or not, it is awake now and known for what it is.
        assert_eq!(state(&w, walker), State::Hunting);
        let events = w.perform(Action::Move(Dir8::E));
        if w.actor(walker).alive {
            let Some(Event::Attack(roll)) = events.first() else {
                panic!("no attack in {events:?}")
            };
            assert_eq!(roll.defence, 9);
            assert!(roll.label.contains("bone-walker"));
        }
    }

    #[test]
    fn stealth_is_harder_with_a_light_and_in_mail() {
        let mut w = World::from_rows(CORRIDOR, Background::Knight, 1);
        let id = w.spawn_actor(ActorKind::Shambler, at(8, 1)).unwrap();
        let total = |w: &World| w.stealth_modifiers(id).iter().map(|m| m.value).sum::<i32>();
        // In the dark, in a mail coat.
        assert_eq!(w.mail_worn(), 1);
        assert_eq!(total(&w), 2 - 1);
        light_up(&mut w);
        assert_eq!(total(&w), -2 - 1);
        w.actors[id.0 as usize].mind.state = State::Investigating;
        assert_eq!(total(&w), -2 - 1 + 2);
    }

    #[test]
    fn noise_goes_up_and_down_stairs() {
        let w = World::new_demo(5);
        // The stairs of the first barrow: (10, 13) on both levels.
        let below = GridPos::new(1, 10, 12);
        let maps = w.noise_maps(below, 8);
        assert_eq!(maps[0].0, 1);
        let above = maps
            .iter()
            .find(|(level, _)| *level == 0)
            .expect("it reaches the surface");
        // One tile to the stair, two for the stair itself.
        assert_eq!(above.1.at(10, 13), 8 - 1 - noise::STAIR_LOSS);
        assert!(above.1.at(10, 15) > 0);
    }

    #[test]
    fn directions_point_the_way() {
        let here = at(5, 5);
        assert_eq!(Dir8::toward(here, at(5, 1)), Some(Dir8::N));
        assert_eq!(Dir8::toward(here, at(9, 1)), Some(Dir8::NE));
        assert_eq!(Dir8::toward(here, at(9, 6)), Some(Dir8::E));
        assert_eq!(Dir8::toward(here, at(1, 9)), Some(Dir8::SW));
        assert_eq!(Dir8::toward(here, here), None);
    }

    #[test]
    fn a_turn_with_150_creatures_awake_is_quick() {
        let mut w = World::new_demo(3);
        w.no_wandering = true;
        let mut placed = 0;
        'fill: for y in (60..100).step_by(2) {
            for x in (20..100).step_by(2) {
                if let Some(id) = w.spawn_actor(ActorKind::BoneWalker, GridPos::new(0, x, y)) {
                    let mind = &mut w.actors[id.0 as usize].mind;
                    mind.state = State::Investigating;
                    mind.last_known = Some(GridPos::new(0, 5, 5));
                    placed += 1;
                    if placed == 150 {
                        break 'fill;
                    }
                }
            }
        }
        assert_eq!(placed, 150);
        let started = std::time::Instant::now();
        for _ in 0..10 {
            w.perform(Action::Wait);
        }
        let each = started.elapsed() / 10;
        println!("one turn with 150 creatures on the move: {each:?}");
        // Generous: this runs unoptimised on a shared machine. The
        // budget proper is checked from milestone 9.
        assert!(each.as_millis() < 250, "{each:?} a turn");
    }
}
